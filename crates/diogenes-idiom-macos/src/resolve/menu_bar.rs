//! The menu bar.

use diogenes_plan::PlanLabel;
use diogenes_plan::macos::{
    MacosActionEffect, MacosActionPlan, MacosCatalogItem, MacosCatalogItemPlan, MacosMenuBarPlan, MacosMenuItem, MacosMenuItemMaker, MacosMenuItemPlan,
    MacosMenuPlan, MacosMenuRole, MacosWindowKind, MacosWindowPlan,
};
use diogenes_ui_hints::StandardActionRole;
use diogenes_ui_model::{ActionGroupDeclaration, ActionId, DeclaredRef, PhraseKey};

use super::window::has_inspector;
use super::{MacosResolver, is_offered, role_of};
use crate::rules::{MacosCatalogOccasion, MacosMenuEntry, MacosRule, MacosStandardMenu};

/// Where the actions of a group go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Home {
    Standard(MacosStandardMenu),
    /// A menu of the app's own, titled with this.
    Own(PhraseKey),
}

/// A run of items with a line around it.
type Section = Vec<MacosMenuItemPlan>;

impl<'a> MacosResolver<'a> {
    /// Everything the app can do and everything the platform supplies. An action
    /// whose role has a place in the standard menus is there, whatever its group;
    /// the others are where their group is.
    pub(super) fn menu_bar(&mut self, actions: &[MacosActionPlan], windows: &[MacosWindowPlan]) -> MacosMenuBarPlan {
        let homes = self.homes();
        let by_role: Vec<ActionId> = (self.rules.menus.iter())
            .flat_map(|menu| menu.sections.iter().flat_map(|section| section.iter()))
            .filter_map(|entry| match entry {
                MacosMenuEntry::Role(role) | MacosMenuEntry::RoleElse(role, _) => self.action_with_role(*role),
                MacosMenuEntry::Supplied(_) | MacosMenuEntry::Groups | MacosMenuEntry::ListColumns => None,
            })
            .map(|action| action.id)
            .collect();

        let mut menus = Vec::new();
        let mut own_menus = self.own_menus(&homes, actions, &by_role);
        for row in self.rules.menus.iter() {
            let mut sections: Vec<Section> = Vec::new();
            for entries in row.sections.iter() {
                let mut section = Section::new();
                for entry in entries.iter() {
                    match *entry {
                        MacosMenuEntry::Role(role) => section.extend(self.item_with_role(role, actions, &row.rule)),
                        MacosMenuEntry::RoleElse(role, item) => {
                            section.extend(self.item_with_role(role, actions, &row.rule).or_else(|| self.supplied(item, windows)));
                        }
                        MacosMenuEntry::Supplied(item) => section.extend(self.supplied(item, windows)),
                        MacosMenuEntry::ListColumns => section.extend(self.column_menus()),
                        MacosMenuEntry::Groups => {
                            let here = homes.iter().filter(|(_, home, _)| *home == Home::Standard(row.menu));
                            for (index, (group, _, rule)) in here.enumerate() {
                                if index > 0 {
                                    sections.push(std::mem::take(&mut section));
                                }
                                section.extend(self.items_of(group, actions, &by_role, rule));
                            }
                        }
                    }
                }
                sections.push(section);
            }
            menus.push(MacosMenuPlan {
                role: row.role,
                title: self.words(row.title),
                items: self.with_separators(sections).into(),
                because: row.rule.because(),
            });
            if row.menu == MacosStandardMenu::View {
                menus.append(&mut own_menus);
            }
        }
        // Only if the table has lost its View menu.
        menus.append(&mut own_menus);

        MacosMenuBarPlan { menus: menus.into(), because: self.rules.menu_bar.because() }
    }

    fn homes(&mut self) -> Vec<(&'a ActionGroupDeclaration, Home, MacosRule)> {
        let mut homes = Vec::new();
        for group in self.definition.groups.iter().filter(|group| is_offered(group.offered_on)) {
            let subject = DeclaredRef::Group(group.id);
            let Some(row) = self.rules.groups.iter().find(|row| row.about == group.about).copied() else {
                self.unanswered(subject, "the table of groups has no row for what it is about, so its actions are in no menu: restore the row");
                continue;
            };
            let (home, rule) = match group.noun.filter(|_| row.own_menu) {
                None => (Home::Standard(row.otherwise), row.rule),
                Some(noun) => match self.standard_menu_titled(noun) {
                    Some(menu) => (Home::Standard(menu), self.rules.menu_title_is_taken),
                    None => (Home::Own(noun), row.rule),
                },
            };
            if let Home::Standard(menu) = home
                && !self.rules.menus.iter().any(|row| row.menu == menu && row.sections.iter().any(|section| section.contains(&MacosMenuEntry::Groups)))
            {
                self.unanswered(subject, "the table of menus has no place for groups in the menu it belongs in: restore the row");
            }
            self.record(subject, &rule);
            homes.push((group, home, rule));
        }
        homes
    }

    /// The standard menu that is called what the app would call one of its own. This
    /// compares two titles and asks nothing about what they mean: two menus of one
    /// name are the problem. The app's menu does not count: it "lists items that apply
    /// to your app … as a whole, rather than to a specific task, document, or window",
    /// and is told apart by being bold.
    fn standard_menu_titled(&self, noun: PhraseKey) -> Option<MacosStandardMenu> {
        let title = diogenes_plan::render_label(&self.title(noun), self.definition.phrases);
        let is_it = |label: &PlanLabel| diogenes_plan::render_label(label, self.definition.phrases) == title;
        self.rules.menus.iter().filter(|row| row.menu != MacosStandardMenu::Application).find(|row| is_it(&self.words(row.title))).map(|row| row.menu)
    }

    fn own_menus(&mut self, homes: &[(&'a ActionGroupDeclaration, Home, MacosRule)], actions: &[MacosActionPlan], by_role: &[ActionId]) -> Vec<MacosMenuPlan> {
        let mut titles: Vec<PhraseKey> = Vec::new();
        for (_, home, _) in homes {
            if let Home::Own(noun) = home
                && !titles.contains(noun)
            {
                titles.push(*noun);
            }
        }

        let mut menus = Vec::new();
        for noun in titles {
            let here: Vec<_> = homes.iter().filter(|(_, home, _)| *home == Home::Own(noun)).collect();
            let sections: Vec<Section> = here.iter().map(|(group, _, rule)| self.items_of(group, actions, by_role, rule)).collect();
            let items = self.with_separators(sections);
            // All of them may have a place by their role.
            if let (Some((_, _, rule)), false) = (here.first(), items.is_empty()) {
                menus.push(MacosMenuPlan { role: MacosMenuRole::Ordinary, title: self.title(noun), items: items.into(), because: rule.because() });
            }
        }
        menus
    }

    fn items_of(&mut self, group: &ActionGroupDeclaration, actions: &[MacosActionPlan], by_role: &[ActionId], rule: &MacosRule) -> Section {
        let mut items = Section::new();
        // What is only the way past a refusal is on the alert that refuses (0024 item 3).
        for planned in actions.iter().filter(|planned| !by_role.contains(&planned.action) && !self.definition.is_only_a_way_past(planned.action)) {
            if self.action(planned.action).is_some_and(|declared| declared.group == group.id) {
                self.record(DeclaredRef::Action(planned.action), rule);
                items.push(menu_item(planned, rule));
            }
        }
        items
    }

    fn item_with_role(&mut self, role: StandardActionRole, actions: &[MacosActionPlan], rule: &MacosRule) -> Option<MacosMenuItemPlan> {
        let declared = self.action_with_role(role)?;
        let planned = actions.iter().find(|planned| planned.action == declared.id)?;
        // AppKit's own reason, if it is AppKit that puts it there.
        let rule = match role_of(declared) {
            Some(StandardActionRole::OpenRecent) => {
                self.rules.catalog.iter().find(|row| row.item == MacosCatalogItem::OpenRecent).map_or(*rule, |row| row.rule)
            }
            _ => *rule,
        };
        self.record(DeclaredRef::Action(declared.id), &rule);
        Some(menu_item(planned, &rule))
    }

    fn supplied(&self, item: MacosCatalogItem, windows: &[MacosWindowPlan]) -> Option<MacosMenuItemPlan> {
        let row = self.rules.catalog.iter().find(|row| row.item == item)?;
        let is_there = match row.supplied {
            MacosCatalogOccasion::Always => true,
            MacosCatalogOccasion::WhereThereIsOpen => self.action_with_role(StandardActionRole::Open).is_some(),
            MacosCatalogOccasion::WhereThereIsADocumentWindow => windows.iter().any(|window| window.kind == MacosWindowKind::Document),
            MacosCatalogOccasion::WhereThereIsAToolbar => windows.iter().any(|window| window.toolbar.is_some()),
            MacosCatalogOccasion::WhereThereIsAnInspector => windows.iter().any(has_inspector),
            MacosCatalogOccasion::NotYet => false,
        };
        is_there.then(|| MacosMenuItemPlan {
            item: MacosMenuItem::Catalog(MacosCatalogItemPlan {
                item,
                label: PlanLabel { ellipsis: row.ellipsis, ..self.words(row.words) },
                key_equivalent: row.key,
            }),
            made_by: row.made_by,
            because: row.rule.because(),
        })
    }

    /// The items of all sections, a line between one and the next.
    pub(crate) fn with_separators(&self, sections: Vec<Section>) -> Vec<MacosMenuItemPlan> {
        let mut items = Vec::new();
        for section in sections.into_iter().filter(|section| !section.is_empty()) {
            if !items.is_empty() {
                items.push(MacosMenuItemPlan {
                    item: MacosMenuItem::Separator,
                    made_by: MacosMenuItemMaker::Realiser,
                    because: self.rules.menu_separators.because(),
                });
            }
            items.extend(section);
        }
        items
    }
}

pub(crate) fn menu_item(planned: &MacosActionPlan, rule: &MacosRule) -> MacosMenuItemPlan {
    MacosMenuItemPlan {
        item: MacosMenuItem::Action(planned.action),
        made_by: match planned.effect {
            MacosActionEffect::OpenRecentMenu => MacosMenuItemMaker::AppKit,
            _ => MacosMenuItemMaker::Realiser,
        },
        because: rule.because(),
    }
}
