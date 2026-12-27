//! The menu bar that classic chrome shows: a complete one (0005 D5.5), for Wine, Server
//! Core and diagnosis.

use diogenes_plan::PlanLabel;
use diogenes_plan::windows::{WindowsClassicMenu, WindowsClassicMenuItem};
use diogenes_ui_model::{ActionDeclaration, ActionGroupDeclaration, ActionId, BrowserSceneDeclaration, DeclaredRef, PhraseKey};

use super::{WindowsResolver, is_offered};
use crate::rules::{WindowsMenuEntry, WindowsRule, WindowsStandardMenu};
use crate::wording;

/// Where the actions of a group go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Home {
    Standard(WindowsStandardMenu),
    /// A menu of the app's own, titled with this.
    Own(PhraseKey),
}

type Homes<'a> = [(&'a ActionGroupDeclaration, Home, WindowsRule)];

impl<'a> WindowsResolver<'a> {
    /// An action whose role has a place in the standard menus is there, whatever its
    /// group; the others are where their group is.
    pub(super) fn classic_menu_bar(&mut self, scene: &BrowserSceneDeclaration) -> Vec<WindowsClassicMenu> {
        let homes = self.homes();
        let by_role: Vec<ActionId> = (self.rules.classic_menus.iter())
            .flat_map(|menu| menu.sections.iter().flat_map(|section| section.iter()))
            .filter_map(|entry| match entry {
                WindowsMenuEntry::Role(role) => self.action_with_role(*role),
                WindowsMenuEntry::Supplied(_) | WindowsMenuEntry::Groups | WindowsMenuEntry::ListColumns => None,
            })
            .map(|action| action.id)
            .collect();

        let mut own_menus = self.own_menus(&homes, &by_role);
        let mut menus = Vec::new();
        for row in self.rules.classic_menus.iter() {
            let mut sections: Vec<Vec<WindowsClassicMenuItem>> = Vec::new();
            for entries in row.sections.iter() {
                let mut section = Vec::new();
                for entry in entries.iter() {
                    match entry {
                        WindowsMenuEntry::Role(role) => {
                            if let Some(action) = self.action_with_role(*role) {
                                self.record(DeclaredRef::Action(action.id), &row.rule);
                                section.push(item(action.id));
                            }
                        }
                        WindowsMenuEntry::Supplied(command) if self.has_supplied(*command) => {
                            section.push(WindowsClassicMenuItem::Catalog { command: *command, access_key: None });
                        }
                        WindowsMenuEntry::Supplied(_) => {}
                        WindowsMenuEntry::ListColumns => section.extend(self.classic_column_menus(scene)),
                        WindowsMenuEntry::Groups => {
                            for (group, _, rule) in homes.iter().filter(|(_, home, _)| *home == Home::Standard(row.menu)) {
                                sections.push(std::mem::take(&mut section));
                                section = self.actions_of(group, &by_role, rule);
                            }
                        }
                    }
                }
                sections.push(section);
            }
            let items = with_separators(sections);
            if !items.is_empty() {
                let title = PlanLabel { access_key: Some(row.access_key), ..wording::words(row.title) };
                menus.push(WindowsClassicMenu { title, items: items.into(), because: row.rule.because() });
            }
            if row.menu == WindowsStandardMenu::View {
                menus.append(&mut own_menus);
            }
        }
        // Only if the table has lost its View menu.
        menus.append(&mut own_menus);
        menus
    }

    fn homes(&mut self) -> Vec<(&'a ActionGroupDeclaration, Home, WindowsRule)> {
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
            let title = match home {
                Home::Own(noun) => Some(self.noun(noun)),
                Home::Standard(menu) => {
                    let menu = self.rules.classic_menus.iter().find(|row| row.menu == menu && row.sections.iter().any(|section| section.contains(&WindowsMenuEntry::Groups)));
                    menu.map(|row| wording::words(row.title))
                }
            };
            match title {
                Some(title) => self.group_menus.push((group.id, title)),
                None => self.unanswered(subject, "the table of menus has no place for groups in the menu it belongs in: restore the row"),
            }
            self.record(subject, &rule);
            homes.push((group, home, rule));
        }
        homes
    }

    /// The standard menu that is called what the app would call one of its own. This
    /// compares two titles and asks nothing about what they mean: two menus of one
    /// name are the problem.
    fn standard_menu_titled(&self, noun: PhraseKey) -> Option<WindowsStandardMenu> {
        let title = diogenes_plan::render_label(&self.noun(noun), self.definition.phrases);
        self.rules.classic_menus.iter().find(|row| row.title == title).map(|row| row.menu)
    }

    fn own_menus(&mut self, homes: &Homes<'a>, by_role: &[ActionId]) -> Vec<WindowsClassicMenu> {
        let mut nouns: Vec<PhraseKey> = Vec::new();
        for (_, home, _) in homes {
            if let Home::Own(noun) = home
                && !nouns.contains(noun)
            {
                nouns.push(*noun);
            }
        }

        let mut menus = Vec::new();
        for noun in nouns {
            let here: Vec<_> = homes.iter().filter(|(_, home, _)| *home == Home::Own(noun)).collect();
            let sections = here.iter().map(|(group, _, rule)| self.actions_of(group, by_role, rule)).collect();
            let items = with_separators(sections);
            // All of them may have a place by their role.
            if let (Some((_, _, rule)), false) = (here.first(), items.is_empty()) {
                let title = PlanLabel { access_key: self.phrase_access_key(noun), ..self.noun(noun) };
                menus.push(WindowsClassicMenu { title, items: items.into(), because: rule.because() });
            }
        }
        menus
    }

    fn actions_of(&mut self, group: &ActionGroupDeclaration, by_role: &[ActionId], rule: &WindowsRule) -> Vec<WindowsClassicMenuItem> {
        // What is only the way past a refusal is on the bar that refuses (0024 item 3).
        let is_here = |action: &&ActionDeclaration| action.group == group.id && !by_role.contains(&action.id) && !self.definition.is_only_a_way_past(action.id);
        let here: Vec<ActionId> = self.offered_actions().filter(is_here).map(|action| action.id).collect();
        for action in &here {
            self.record(DeclaredRef::Action(*action), rule);
        }
        here.into_iter().map(item).collect()
    }
}

/// Its letter is settled at the end.
const fn item(action: ActionId) -> WindowsClassicMenuItem {
    WindowsClassicMenuItem::Action { action, access_key: None }
}

/// The items of all sections, a line between one and the next. Their letters are
/// settled at the end.
fn with_separators(sections: Vec<Vec<WindowsClassicMenuItem>>) -> Vec<WindowsClassicMenuItem> {
    let mut items = Vec::new();
    for section in sections.into_iter().filter(|section| !section.is_empty()) {
        if !items.is_empty() {
            items.push(WindowsClassicMenuItem::Separator);
        }
        items.extend(section);
    }
    items
}
