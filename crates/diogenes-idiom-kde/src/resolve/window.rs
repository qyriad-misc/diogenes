//! Windows: their menus, toolbar and parts.

use std::borrow::Cow;

use diogenes_plan::kde::{KdeFactPlan, KdeFactValueLines, KdeFactValuePlace,
    KdeActionName, KdeActionPlan, KdeBeforeClosingSeveral, KdeCatalogActionPlan, KdeCloseSeveralPlan, KdeCollectionExtent, KdeColumnPlan, KdeColumnWidth, KdeHamburgerMenuItem, KdeHamburgerMenuPlan, KdeHousing, KdeTabNamesPlan, KdeTabsPlan,
    KdeActionMaker, KdeIconName, KdeMenuEntry, KdeMenuItem, KdeMenuPlan, KdeMessageWidgetPlan, KdePartPlan, KdeFilesNotShownCell, KdePartlyShownPlan, KdePartRealisation, KdePlan, KdePlanCondition, KdeRcFile, KdeInDoubtPlan, KdeUnreadablePlan, KdeViewPlaceholderPlan, KdeViewWithoutRowsPlan,
    KdeToolBarEntry, KdeToolBarItem, KdeToolBarMenuPlan, KdeToolBarPlan, KdeToolBarPriority, KdeTreeViewPlan, KdeWelcomePagePlan, KdeWindowFrame, KdeWindowHousingPlan, KdeWindowPlan,
    KdeXmlGuiPlan,
};
use diogenes_plan::{Because, PlanLabel, render_label, PlanTold};
use diogenes_ui_hints::{CollectionShape, ColumnStanding, StandardActionRole};
use diogenes_ui_model::{
    FactDeclaration, FactSheetId,
    ActionEffect, ActionGroupDeclaration, ActionId, ActionRelevance, BrowserSceneDeclaration, CollectionDeclaration, CollectionPart, ColumnDeclaration,
    DeclaredRef, DetailDescribes, FactSheetSceneDeclaration, PartId, Presentable, SceneDeclaration,
};

use super::{KdeResolver, collection_of, is_offered, role_of};
use crate::rules::{KdeClosingSeveralRule, KdeColumnRule, KdeFactFormRule, KdeHousingRule, KdePartlyShownRule, KdeRule};
use crate::standards::{KdeRowEntry, merge, tidy};
use crate::wording;

/// The `name` of the context menu in the `.rc`: Ark's.
const CONTEXT_MENU: &str = "context_menu";

impl<'a> KdeResolver<'a> {
    pub(super) fn windows(&mut self, actions: &[KdeActionPlan], catalog: &[KdeCatalogActionPlan]) -> Vec<KdeWindowPlan> {
        for browser in self.browsers().skip(1) {
            self.unanswered(
                DeclaredRef::Scene(browser.id),
                "it is a second kind of window with menus, and there is one `.rc` for each component: withhold it here until two can be emitted",
            );
        }
        let mut windows = Vec::new();
        for scene in self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())) {
            windows.push(match scene {
                SceneDeclaration::Browser(browser) => self.browser_window(browser, actions, catalog),
                SceneDeclaration::FactSheet(sheet) => self.fact_sheet_window(sheet, actions),
            });
        }
        windows
    }

    fn browser_window(&mut self, scene: &'a BrowserSceneDeclaration, actions: &[KdeActionPlan], catalog: &[KdeCatalogActionPlan]) -> KdeWindowPlan {
        let subject = DeclaredRef::Scene(scene.id);
        let (window, setup_gui, menu_bar_at_first) = (self.rules.browser_window, self.rules.setup_gui, self.rules.menu_bar_at_first);
        for rule in [window.rule, setup_gui.rule, menu_bar_at_first.rule] {
            self.record(subject, &rule);
        }

        let collection = collection_of(actions, catalog);
        let mut own_menus = self.own_menus(actions);
        self.add_catalog_entries(&mut own_menus, &collection);
        self.add_column_menus(&mut own_menus, &collection);
        let menu_bar = self.rules.standards.merged_menu_bar(&own_menus, &collection);
        for action in actions.iter().filter(|action| self.rules.standards.puts_in_a_menu(&action.name)) {
            let rule = self.rules.standards.placed;
            self.record(DeclaredRef::Action(action.action), &rule);
        }

        let gui = KdeXmlGuiPlan {
            xml_file: format!("{}ui.rc", self.definition.component).into(),
            setup_gui: setup_gui.options,
            menu_bar_initially_visible: menu_bar_at_first.is_visible,
            // Again once the overrides are in: `settle_hamburger_menus`.
            hamburger_menu: self.hamburger_menu(scene, actions, &menu_bar),
            menu_bar: menu_bar.into(),
            tool_bars: vec![self.tool_bar(scene, actions, &collection)].into(),
            because: setup_gui.rule.because(),
        };
        KdeWindowPlan {
            scene: scene.id,
            frame: KdeWindowFrame::XmlGuiWindow(gui),
            default_width: window.width,
            default_height: window.height,
            parts: self.browser_parts(scene, actions).into(),
            housing: self.housing(scene),
            because: window.rule.because(),
        }
    }

    fn housing(&mut self, scene: &BrowserSceneDeclaration) -> Option<KdeWindowHousingPlan> {
        let subject = DeclaredRef::Scene(scene.id);
        if !self.definition.documents.iter().any(|kind| kind.id == scene.document) {
            self.unanswered(subject, "the kind of document it shows is not declared: declare it");
            return None;
        }
        let Some(row) = self.housing_row(scene) else {
            self.unanswered(subject, "the table of housings has no row for whether its documents may share a window: restore the row");
            return None;
        };
        self.record(subject, &row.rule);
        if let Some(tabs) = &row.tabs {
            self.record(subject, &tabs.names.rule);
        }
        let housing = match &row.tabs {
            None => KdeHousing::OneDocument,
            Some(tabs) => KdeHousing::Tabs(KdeTabsPlan {
                placement: tabs.placement,
                detach: KdeActionName(tabs.detach.into()),
                merge_all: KdeActionName(tabs.merge_all.into()),
                tab_menu: tabs.tab_menu.clone(),
                names: KdeTabNamesPlan {
                    longest: tabs.names.longest,
                    elides: tabs.names.elides,
                    have_access_keys: tabs.names.have_access_keys,
                    because: tabs.names.rule.because(),
                },
                before_closing_several: self.before_closing_several(subject, tabs.before_closing_several.as_ref()),
            }),
        };
        Some(KdeWindowHousingPlan { housing, because: row.rule.because() })
    }

    pub(super) fn housing_row(&self, scene: &BrowserSceneDeclaration) -> Option<&'a KdeHousingRule> {
        let kind = self.definition.documents.iter().find(|kind| kind.id == scene.document)?;
        self.rules.housing.iter().find(|row| row.sharing == kind.window_sharing)
    }

    fn before_closing_several(&mut self, subject: DeclaredRef, asks: Option<&KdeClosingSeveralRule>) -> KdeBeforeClosingSeveral {
        let Some(asks) = asks else { return KdeBeforeClosingSeveral::Proceed };
        self.record(subject, &asks.rule);
        KdeBeforeClosingSeveral::Ask(KdeCloseSeveralPlan {
            title: wording::words(asks.title),
            message: wording::platform_tells(asks.message),
            close_window: asks.close_window.clone(),
            close_tab: asks.close_tab.clone(),
            do_not_ask_again: wording::words(asks.do_not_ask_again),
            remembered_as: asks.remembered_as.into(),
            because: asks.rule.because(),
        })
    }

    // ---- the menu bar ----------------------------------------------------------------

    /// The menus our file adds to or makes: every action KXmlGui does not place by
    /// itself, by group.
    fn own_menus(&mut self, actions: &[KdeActionPlan]) -> Vec<KdeMenuPlan> {
        let mut menus: Vec<KdeMenuPlan> = Vec::new();
        for group in self.definition.groups.iter().filter(|group| is_offered(group.offered_on)) {
            let members: Vec<&KdeActionPlan> = actions
                .iter()
                .filter(|planned| self.action(planned.action).is_some_and(|declared| declared.group == group.id))
                .filter(|planned| !self.rules.standards.puts_in_a_menu(&planned.name))
                .filter(|planned| !self.definition.is_only_a_way_past(planned.action))
                .collect();
            if members.is_empty() {
                continue;
            }
            let Some((name, title, rule)) = self.menu_of(group) else { continue };

            let entries = members.iter().map(|planned| {
                self.record(DeclaredRef::Action(planned.action), &rule);
                our_menu_entry(planned.name.clone(), rule.because())
            });
            let entries: Vec<KdeMenuEntry> = entries.collect();
            match menus.iter_mut().find(|menu| menu.name == name) {
                Some(menu) => {
                    menu.entries.to_mut().push(KdeMenuEntry::separator(KdeRcFile::Ours, self.rules.groups_apart.because()));
                    menu.entries.to_mut().extend(entries);
                }
                None => menus.push(KdeMenuPlan { name: name.into(), title, entries: entries.into(), because: rule.because() }),
            }
        }
        menus
    }

    /// Puts the commands that KDE has and its file does not place into the menus of that file,
    /// after what the app has there.
    fn add_catalog_entries(&self, menus: &mut Vec<KdeMenuPlan>, collection: &[KdeActionName]) {
        for row in self.rules.catalog.iter() {
            let name = KdeActionName(Cow::Borrowed(row.name));
            let Some(place) = row.in_menu.filter(|_| collection.contains(&name)) else { continue };
            let because = row.rule.because();
            let placed_by = place.at.map_or(KdeRcFile::Ours, KdeRcFile::OursAt);
            let is_ours_already = |entry: &KdeMenuEntry| matches!(&entry.item, KdeMenuItem::Action(other) if self.rules.catalog.iter().any(|row| row.name == other.0));
            let menu = match menus.iter().position(|menu| menu.name == place.menu) {
                Some(index) => &mut menus[index],
                None => {
                    menus.push(KdeMenuPlan { name: place.menu.into(), title: None, entries: Cow::Borrowed(&[]), because });
                    menus.last_mut().expect("it was put there just now")
                }
            };
            let entries = menu.entries.to_mut();
            if entries.iter().rfind(|entry| entry.placed_by == placed_by).is_some_and(|last| place.begins_a_group || !is_ours_already(last)) {
                entries.push(KdeMenuEntry::separator(placed_by, self.rules.groups_apart.because()));
            }
            entries.push(KdeMenuEntry { placed_by, ..our_menu_entry(name, because) });
        }
    }

    /// The name and title of the menu a group is in; no title for one of KDE's.
    fn menu_of(&mut self, group: &ActionGroupDeclaration) -> Option<(&'static str, Option<PlanLabel>, KdeRule)> {
        let subject = DeclaredRef::Group(group.id);
        let Some(row) = self.rules.groups.iter().find(|row| row.about == group.about).copied() else {
            self.unanswered(subject, "the table of groups has no row for what it is about, so its actions are in no menu: restore the row");
            return None;
        };
        let mut rule = row.rule;
        if let Some(noun) = group.noun.filter(|_| row.own_menu_if_noun) {
            let title = self.title(noun);
            let text = render_label(&title, self.definition.phrases);
            if self.rules.standards.menu(group.id.0).is_some() {
                self.unanswered(subject, "its wire id is the name of one of KDE's menus, which its own menu would be merged into: give it another");
            } else if self.rules.standards.menus.iter().any(|menu| menu.title == text) {
                rule = self.rules.own_title_is_taken;
            } else {
                self.record(subject, &row.own_menu);
                return Some((group.id.0, Some(title), row.own_menu));
            }
        }
        self.record(subject, &rule);
        Some((row.menu, None, rule))
    }

    // ---- the toolbar and the hamburger menu ---------------------------------------------

    /// What matters in this window, in order: for the app and the scene, and to the
    /// selection.
    fn relevances(&self, scene: &BrowserSceneDeclaration) -> [Vec<ActionRelevance>; 2] {
        let mut seen: Vec<ActionId> = Vec::new();
        let mut first_mentions = |relevances: &mut dyn Iterator<Item = &ActionRelevance>| {
            let mut kept = Vec::new();
            for relevance in relevances {
                if self.action(relevance.action).is_some() && !seen.contains(&relevance.action) {
                    seen.push(relevance.action);
                    kept.push(*relevance);
                }
            }
            kept
        };
        let of_the_window = first_mentions(&mut self.definition.app_actions.iter().chain(scene.actions));
        let shows_a_list = is_offered(scene.collection.offered_on);
        let to_the_selection = first_mentions(&mut scene.collection.selection_actions.iter().filter(|_| shows_a_list));
        [of_the_window, to_the_selection]
    }

    /// Gives a button on the toolbar a menu of the actions that would stand there with its
    /// icon and nothing else. It has to be one that says in words what the icon is for, and
    /// in the same section: what is done to the selection does not drop from what is done to
    /// the whole.
    pub(super) fn drop_twins_down(&mut self, actions: &mut [KdeActionPlan]) {
        let rule = self.rules.tool_bar_twins;
        for scene in self.browsers() {
            for section in self.relevances(scene) {
                let with = |wanted: KdeToolBarPriority| {
                    let priority_of = |relevance: &ActionRelevance| self.rules.tool_bar.iter().find(|row| row.prominence == relevance.prominence)?.on_tool_bar;
                    section.iter().filter(|relevance| priority_of(relevance) == Some(wanted)).map(|relevance| relevance.action).collect::<Vec<_>>()
                };
                let (worded, bare) = (with(KdeToolBarPriority::Normal), with(KdeToolBarPriority::Low));
                for twin in bare {
                    let Some(planned) = actions.iter().find(|planned| planned.action == twin) else { continue };
                    let (name, Some(icon)) = (planned.name.clone(), own_icon(planned).cloned()) else { continue };
                    let button = worded.iter().find_map(|id| actions.iter().position(|planned| planned.action == *id && own_icon(planned) == Some(&icon)));
                    let Some(KdeActionMaker::Custom(button)) = button.map(|index| &mut actions[index].made_by) else { continue };
                    let menu = button.tool_bar_menu.get_or_insert_with(|| KdeToolBarMenuPlan { actions: Vec::new().into(), because: rule.because() });
                    if !menu.actions.contains(&name) {
                        menu.actions.to_mut().push(name);
                    }
                    self.record(DeclaredRef::Action(twin), &rule);
                }
            }
        }
    }

    fn tool_bar(&mut self, scene: &BrowserSceneDeclaration, actions: &[KdeActionPlan], collection: &[KdeActionName]) -> KdeToolBarPlan {
        let [of_the_window, to_the_selection] = self.relevances(scene);
        let placed_by_kde = self.rules.standards.placed;

        let mut ours: Vec<KdeToolBarEntry> = Vec::new();
        // KDE's file puts some actions here whether or not they matter; how much
        // they do still says whether they have text.
        let mut priorities: Vec<(KdeActionName, KdeToolBarPriority)> = Vec::new();
        let in_a_menu: Vec<&KdeActionName> = actions.iter().filter_map(tool_bar_menu).flat_map(|menu| menu.actions.iter()).collect();
        let relevant: Vec<ActionId> = of_the_window.iter().chain(&to_the_selection).map(|relevance| relevance.action).collect();
        for (relevances, set_off) in [(of_the_window, false), (to_the_selection, true)] {
            if set_off {
                ours.push(KdeToolBarEntry::separator(KdeRcFile::Ours, self.rules.tool_bar_selection.because()));
            }
            for relevance in relevances {
                let subject = DeclaredRef::Action(relevance.action);
                let Some(planned) = actions.iter().find(|planned| planned.action == relevance.action) else { continue };
                let Some(row) = self.rules.tool_bar.iter().find(|row| row.prominence == relevance.prominence).copied() else {
                    self.unanswered(subject, "the table of prominences has no row for how much it matters: restore the row");
                    continue;
                };
                self.record(subject, &row.rule);
                if let Some(mut priority) = row.on_tool_bar.filter(|_| !in_a_menu.contains(&&planned.name)) {
                    let mut rule = row.rule;
                    // It found no button to drop from, so it says itself what it is.
                    let is_on_the_tool_bar = |id: &ActionId| self.is_on_the_tool_bar(scene, *id);
                    let has_a_twin = own_icon(planned).is_some()
                        && relevant.iter().filter(|id| **id != planned.action && is_on_the_tool_bar(id)).any(|id| {
                            actions.iter().any(|other| other.action == *id && own_icon(other) == own_icon(planned))
                        });
                    if priority == KdeToolBarPriority::Low && has_a_twin {
                        (priority, rule) = (KdeToolBarPriority::Normal, self.rules.tool_bar_twins);
                        self.record(subject, &rule);
                    }
                    priorities.push((planned.name.clone(), priority));
                    if !self.rules.standards.puts_on_the_tool_bar(&planned.name) {
                        ours.push(our_tool_bar_action(planned.name.clone(), priority, rule.because()));
                    }
                }
            }
        }
        ours = tidy(ours);
        ours.extend(self.hamburger_button(collection));

        let mut entries = merge(&self.rules.standards.tool_bar, &ours, collection, placed_by_kde.because());
        for entry in entries.iter_mut().filter(|entry| entry.placed_by == KdeRcFile::Standards) {
            if let KdeToolBarItem::Action { name, priority } = &mut entry.item {
                *priority = priorities.iter().find(|(other, _)| other == name).map_or(KdeToolBarPriority::Normal, |(_, wanted)| *wanted);
                if let Some(planned) = actions.iter().find(|planned| planned.name == *name) {
                    self.record(DeclaredRef::Action(planned.action), &placed_by_kde);
                }
            }
        }
        KdeToolBarPlan {
            name: self.rules.standards.tool_bar.name.into(),
            title: None,
            entries: entries.into(),
            because: placed_by_kde.because(),
        }
    }

    /// Whether an action matters enough to be there on our account.
    fn is_on_the_tool_bar(&self, scene: &BrowserSceneDeclaration, id: ActionId) -> bool {
        let relevances = self.relevances(scene);
        let relevance = relevances.iter().flatten().find(|relevance| relevance.action == id);
        relevance.is_some_and(|relevance| self.rules.tool_bar.iter().any(|row| row.prominence == relevance.prominence && row.on_tool_bar.is_some()))
    }

    fn hamburger_button(&self, collection: &[KdeActionName]) -> Vec<KdeToolBarEntry> {
        let because = self.rules.tool_bar_hamburger.because();
        let name = KdeActionName(Cow::Borrowed("hamburger_menu"));
        if !collection.contains(&name) {
            return Vec::new();
        }
        vec![
            KdeToolBarEntry { item: KdeToolBarItem::Spacer, placed_by: KdeRcFile::Ours, shown_when: KdePlanCondition::Always, because },
            KdeToolBarEntry {
                shown_when: KdePlanCondition::MenuBarHidden,
                // `KStandardAction` makes it so: three lines need no text.
                ..our_tool_bar_action(name, KdeToolBarPriority::Low, because)
            },
        ]
    }

    /// Makes the hamburger menus once more, now that the menu bar is final. One in a
    /// window that was written by hand is left alone.
    pub(crate) fn settle_hamburger_menus(&mut self, plan: &mut KdePlan) {
        for window in plan.windows.to_mut() {
            let is_by_hand = matches!(window.because, Because::Authored { .. });
            let Some(scene) = self.browsers().find(|browser| browser.id == window.scene).filter(|_| !is_by_hand) else { continue };
            if let KdeWindowFrame::XmlGuiWindow(gui) = &mut window.frame {
                gui.hamburger_menu = self.hamburger_menu(scene, &plan.actions, &gui.menu_bar);
            }
        }
    }

    /// What would be on the toolbar, for when the toolbar is not there; then the
    /// app's own menus and Settings.
    fn hamburger_menu(&mut self, scene: &BrowserSceneDeclaration, actions: &[KdeActionPlan], menu_bar: &[KdeMenuPlan]) -> KdeHamburgerMenuPlan {
        let rule = &self.rules.hamburger_menu;
        let [of_the_window, _] = self.relevances(scene);
        let mut items: Vec<KdeHamburgerMenuItem> = Vec::new();
        for relevance in of_the_window {
            let matters = self.rules.tool_bar.iter().any(|row| row.prominence == relevance.prominence && row.on_tool_bar.is_some());
            let is_omitted = self.action(relevance.action).and_then(role_of).is_some_and(|role| rule.omits.contains(&role));
            if matters && !is_omitted {
                items.extend(actions.iter().find(|planned| planned.action == relevance.action).map(|planned| KdeHamburgerMenuItem::Action(planned.name.clone())));
            }
        }
        let menus: Vec<_> = menu_bar
            .iter()
            .filter(|menu| self.rules.standards.menu(&menu.name).is_none() || rule.standard_menus.contains(&&*menu.name))
            .map(|menu| KdeHamburgerMenuItem::MenuOfMenuBar(menu.name.clone()))
            .collect();
        if !items.is_empty() && !menus.is_empty() {
            items.push(KdeHamburgerMenuItem::Separator);
        }
        items.extend(menus);
        self.record(DeclaredRef::Scene(scene.id), &rule.rule);
        KdeHamburgerMenuPlan { items: items.into(), because: rule.rule.because() }
    }

    // ---- the context menu ------------------------------------------------------------------

    /// Opening by itself, and then the rest in the definition's order.
    fn context_menu(&mut self, part: &CollectionPart, actions: &[KdeActionPlan]) -> Option<KdeMenuPlan> {
        let (mut opening, mut rest) = (Vec::new(), Vec::new());
        for relevance in part.selection_actions {
            let Some(planned) = actions.iter().find(|planned| planned.action == relevance.action) else { continue };
            let (section, rule) = if planned.action == part.activation {
                (&mut opening, self.rules.context_activation_first)
            } else {
                (&mut rest, self.rules.context_by_relevance)
            };
            section.push(our_menu_entry(planned.name.clone(), rule.because()));
            self.record(DeclaredRef::Action(planned.action), &rule);
        }
        let line = KdeMenuEntry::separator(KdeRcFile::Ours, self.rules.context_activation_first.because());
        let entries = tidy(opening.into_iter().chain([line]).chain(rest).collect());
        if entries.is_empty() {
            return None;
        }
        let rule = self.rules.context_menu;
        self.record(DeclaredRef::Part(part.id), &rule);
        Some(KdeMenuPlan { name: CONTEXT_MENU.into(), title: None, entries: entries.into(), because: rule.because() })
    }

    // ---- the parts of a browser ------------------------------------------------------------

    fn browser_parts(&mut self, scene: &'a BrowserSceneDeclaration, actions: &[KdeActionPlan]) -> Vec<KdePartPlan> {
        let mut parts = Vec::new();
        let collection = self.definition.collections.iter().find(|collection| collection.id == scene.collection.collection);
        let shows = collection.map_or(KdeCollectionExtent::Flat, |collection| self.extent(collection));

        if is_offered(scene.collection.offered_on) {
            match collection {
                Some(collection) => parts.push(self.collection_part(scene, collection, shows, actions)),
                None => self.unanswered(DeclaredRef::Part(scene.collection.id), "the collection it shows is not declared: declare it"),
            }
        }
        if let Some(location) = scene.location.filter(|part| is_offered(part.offered_on)) {
            // A tree shows where everything is, and in a flat list there is nowhere
            // else to be.
            let realised_as = if shows == KdeCollectionExtent::OneFolder { KdePartRealisation::Breadcrumb } else { KdePartRealisation::NotRealisedHere };
            parts.push(self.part(location.id, realised_as, self.rules.location));
        }
        if let Some(filter) = scene.filter.filter(|part| is_offered(part.offered_on)) {
            let rule = &self.rules.filter;
            let partly_shown = collection.filter(|_| shows == KdeCollectionExtent::Tree).map(|collection| {
                let KdePartlyShownRule { stands_for, text, text_of_one, in_a_cell, rule } = &rule.partly_shown;
                self.record(DeclaredRef::Part(filter.id), rule);
                let column = collection.columns.iter().filter(|column| is_offered(column.offered_on)).find(|column| column.value == in_a_cell.in_the_column_of);
                let in_a_cell = column.map(|column| {
                    self.record(DeclaredRef::Part(filter.id), &in_a_cell.rule);
                    KdeFilesNotShownCell { column: column.id, text: in_a_cell.text.clone(), because: in_a_cell.rule.because() }
                });
                KdePartlyShownPlan { stands_for: *stands_for, text: text.clone(), text_of_one: text_of_one.clone(), in_a_cell, because: rule.because() }
            });
            let bar = KdePartRealisation::FilterBar {
                placeholder: wording::words(rule.placeholder),
                close: wording::words(rule.close),
                leads_to_the_view: rule.leads_to_the_view.clone(),
                ignoring_case: rule.ignoring_case,
                opens_folders_up_to: rule.opens_folders_up_to.filter(|_| shows == KdeCollectionExtent::Tree),
                partly_shown,
                nothing_found: rule.nothing_found.node.clone(),
                nothing_found_in_what_was_read: rule.nothing_found_in_what_was_read.node.clone(),
            };
            for reason in [rule.keys, rule.case, rule.folders] {
                self.record(DeclaredRef::Part(filter.id), &reason);
            }
            parts.push(self.part(filter.id, bar, rule.rule));
        }
        if let Some(detail) = scene.detail.filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.detail_in_browser;
            let named_after = collection.and_then(|collection| collection.columns.iter().find(|column| column.standing == ColumnStanding::Identifying)).map(|column| column.title);
            let is_a_name = |fact: &FactDeclaration| named_after == Some(fact.label);
            let is_a_form_of_one = |fact: &FactDeclaration| self.declared_facts(detail.facts).any(|other| fact.another_form_of == Some(other.id) && is_a_name(other));
            let beside = KdeFactValuePlace::BesideItsLabel;
            let (value, place) = (rule.other_form_of_the_name.value, rule.other_form_of_the_name.place);
            let stands = |fact: &FactDeclaration| if is_a_form_of_one(fact) { (value, place) } else if is_a_name(fact) { (rule.name, beside) } else { (rule.values, beside) };
            let panel = KdePartRealisation::InfoPanel {
                title: wording::words(rule.title),
                shown_at_first: rule.shown_at_first,
                characters_at_first: rule.characters_at_first,
                icon_size: rule.icon_size,
                several_selected: (detail.describes_now(true) == DetailDescribes::TheSelection).then(|| wording::words(rule.several_selected)),
                icon_of_several: KdeIconName(rule.icon_of_several.into()),
                values: rule.values,
                facts: self.facts(detail.facts, |fact| {
                    let (value, place) = stands(fact);
                    (Some(value).filter(|value| *value != rule.values), place)
                }),
            };
            if self.declared_facts(detail.facts).any(is_a_form_of_one) {
                self.record(DeclaredRef::Part(detail.id), &rule.other_form_of_the_name.rule);
            }
            for reason in [rule.at_first, rule.lines] {
                self.record(DeclaredRef::Part(detail.id), &reason);
            }
            parts.push(self.part(detail.id, panel, rule.rule));
        }
        for placeholder in scene.placeholders.iter().filter(|part| is_offered(part.offered_on)) {
            let icon = self.icon(DeclaredRef::Part(placeholder.id), placeholder.icon).unwrap_or_default();
            let button = placeholder.way_out.and_then(|action| {
                let rule = self.rules.placeholder.way_out;
                self.record(DeclaredRef::Action(action), &rule);
                name_of(actions, action)
            });
            let page = KdeWelcomePagePlan {
                shown_when: placeholder.shown_when.into(),
                icon: KdeIconName(icon.into()),
                heading: PlanLabel::phrase(placeholder.heading, self.rules.wording.labels.0),
                explanation: placeholder.explanation.map(wording::told),
                button,
            };
            parts.push(self.part(placeholder.id, KdePartRealisation::WelcomePage(page), self.rules.placeholder.page));
        }
        if let Some(unreadable) = scene.unreadable.filter(|part| is_offered(part.offered_on)) {
            let line = |phrase| PlanLabel::phrase(phrase, self.rules.wording.labels.0);
            let widget = KdeUnreadablePlan {
                heading: line(unreadable.heading),
                incomplete: line(unreadable.incomplete),
                button: unreadable.way_out.and_then(|action| name_of(actions, action)),
                way_past: unreadable.way_past.and_then(|action| {
                    let rule = self.rules.way_past;
                    self.record(DeclaredRef::Action(action), &rule);
                    name_of(actions, action)
                }),
            };
            parts.push(self.part(unreadable.id, KdePartRealisation::Unreadable(widget), self.rules.unreadable));
        }
        if let Some(in_doubt) = scene.in_doubt.filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.in_doubt;
            let widget = KdeInDoubtPlan {
                message_type: rule.message_type,
                described_in_more_than_one_way: wording::told(in_doubt.described_in_more_than_one_way),
                opened_though_damaged: wording::told(in_doubt.opened_though_damaged),
                closable: rule.closable,
            };
            parts.push(self.part(in_doubt.id, KdePartRealisation::InDoubt(widget), rule.rule));
        }
        for notice in scene.notices.iter().filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.notice;
            let widget = KdeMessageWidgetPlan {
                shown_when: notice.shown_when.id(),
                message_type: rule.message_type,
                text: wording::told(notice.message),
                closable: rule.closable,
                button: notice.remedy.and_then(|action| name_of(actions, action)),
            };
            parts.push(self.part(notice.id, KdePartRealisation::MessageWidget(widget), rule.rule));
        }
        for region in scene.hand_written.iter().filter(|part| is_offered(part.offered_on)) {
            parts.push(KdePartPlan {
                part: region.id,
                realised_as: KdePartRealisation::HandWritten,
                because: Because::Authored { reason: region.purpose },
            });
        }
        parts
    }

    fn part(&mut self, part: PartId, realised_as: KdePartRealisation, rule: KdeRule) -> KdePartPlan {
        self.record(DeclaredRef::Part(part), &rule);
        KdePartPlan { part, realised_as, because: rule.because() }
    }

    fn extent(&self, collection: &CollectionDeclaration) -> KdeCollectionExtent {
        match collection.shape {
            CollectionShape::Flat => KdeCollectionExtent::Flat,
            CollectionShape::Hierarchical => self.rules.hierarchy.shows,
        }
    }

    fn collection_part(
        &mut self,
        scene: &BrowserSceneDeclaration,
        collection: &CollectionDeclaration,
        shows: KdeCollectionExtent,
        actions: &[KdeActionPlan],
    ) -> KdePartPlan {
        let part = &scene.collection;
        let subject = DeclaredRef::Part(part.id);
        self.record(subject, &self.rules.activation.rule);
        if collection.shape == CollectionShape::Hierarchical {
            self.record(subject, &self.rules.hierarchy.rule);
        }
        let columns: Vec<_> =
            collection.columns.iter().filter(|column| is_offered(column.offered_on)).filter_map(|column| self.column(subject, column)).collect();
        let view = KdeTreeViewPlan {
            collection: collection.id,
            shows,
            columns: columns.into(),
            activation: part.activation,
            activation_gesture: self.rules.activation.gesture,
            context_menu: self.context_menu(part, actions),
            elides: self.rules.elides.elides,
            scrolls_by: self.rules.scrolls.by,
            reveals: self.rules.reveals.reveals,
            outward_arrow_on_open_folder: self.rules.outward_arrow.on_open_folder,
            opens_a_lone_folder: self.rules.opens_a_lone_folder.0 && shows == KdeCollectionExtent::Tree,
            empty: self.empty_view(scene),
            sort_offer: self.rules.sorting.offer,
            column_memory: self.column_memory(scene, collection),
        };
        for rule in [self.rules.elides.rule, self.rules.scrolls.rule, self.rules.reveals.rule, self.rules.outward_arrow.rule, self.rules.opens_a_lone_folder.1, self.rules.empty.rule, self.rules.empty.folder, self.rules.empty.not_all_was_read] {
            self.record(subject, &rule);
        }
        self.part(part.id, KdePartRealisation::TreeView(view), self.rules.collection)
    }

    /// What it says if there is nothing in it.
    fn empty_view(&self, scene: &BrowserSceneDeclaration) -> KdeViewWithoutRowsPlan {
        let rule = self.rules.empty;
        let kind = self.definition.documents.iter().find(|kind| kind.id == scene.document);
        // It begins the sentence, and a noun written as in the middle of one may be small.
        let noun = kind.map_or_else(|| rule.noun.to_owned(), |kind| self.text(kind.noun.one, self.rules.wording.titles.0));
        KdeViewWithoutRowsPlan {
            document_is_empty: PlanTold::Told(KdeViewPlaceholderPlan { text: wording::words(format!("{noun} {}", rule.is_empty)), because: rule.rule.because() }),
            folder_is_empty: PlanTold::NotTold(rule.folder.because()),
            not_all_was_read: PlanTold::NotTold(rule.not_all_was_read.because()),
        }
    }

    /// `list` is the part the column is in: a column is no subject of its own.
    fn column(&mut self, list: DeclaredRef, column: &ColumnDeclaration) -> Option<KdeColumnPlan> {
        let fits = |row: &&KdeColumnRule| row.standing == column.standing && row.value.is_none_or(|value| value == column.value);
        let Some(row) = self.rules.columns.iter().find(fits).copied() else {
            self.unanswered(list, "the table of columns has no row for how much one of its columns matters: restore the row");
            return None;
        };
        let by_value = || self.rules.column_widths.iter().find(|width| width.value == column.value).map(|width| width.width);
        let width = row.width.or_else(by_value).unwrap_or_else(|| {
            self.unanswered(list, "the table of column widths has no row for what one of its columns holds: restore the row");
            KdeColumnWidth::Characters(16)
        });
        // The width is all that is decided about a column that is simply shown.
        let is_plain = row.width.is_none() && row.initially_visible;
        let rule = if is_plain { self.rules.column_width } else { row.rule };
        self.record(list, &rule);
        let sort_words = self.sort_words(list, column);
        Some(KdeColumnPlan {
            column: column.id,
            title: self.plain_title(column.title),
            width,
            shows_icon: row.shows_icon,
            initially_visible: row.initially_visible,
            sort_words,
            because: rule.because(),
        })
    }

    // ---- fact sheets ----------------------------------------------------------------------------

    fn fact_sheet_window(&mut self, scene: &FactSheetSceneDeclaration, actions: &[KdeActionPlan]) -> KdeWindowPlan {
        // A dialog has a Close button and no menu. Anything else it lists has to be
        // in a window with menus, or there is no way to it.
        if self.browsers().next().is_none() {
            for relevance in scene.actions {
                let Some(declared) = self.action(relevance.action) else { continue };
                if role_of(declared) != Some(StandardActionRole::Close) {
                    self.unanswered(
                        DeclaredRef::Action(declared.id),
                        "it is relevant only in a fact sheet scene, which on KDE is a dialog without menus: \
                         offer a browser scene as well, or withhold it here",
                    );
                }
            }
        }

        // It is called what the command is called that opens it, and failing that after
        // the document. Of "Properties" there may be several, so it says of what.
        let presenter = self.offered_actions().find(|action| action.effect == ActionEffect::Presents(Presentable::Scene(scene.id)));
        let is_of_a_document = presenter.and_then(role_of) == Some(StandardActionRole::Properties);
        let title = presenter
            .and_then(|declared| actions.iter().find(|planned| planned.action == declared.id))
            .and_then(|planned| match &planned.made_by {
                KdeActionMaker::Custom(custom) => Some(wording::without_ellipsis(&custom.label)),
                _ => None,
            })
            .or_else(|| {
                let kind = self.definition.documents.iter().find(|kind| kind.id == scene.document)?;
                Some(self.plain_title(kind.noun.one))
            })
            .unwrap_or_else(|| wording::words(self.definition.identity.display_name));
        let title = match presenter {
            Some(declared) if is_of_a_document => {
                let rule = self.rules.dialog_names_its_document;
                self.record(DeclaredRef::Scene(scene.id), &rule);
                wording::words(format!("{} for {{document}}", self.verb(declared)))
            }
            _ => title,
        };

        let window = self.rules.fact_sheet_window;
        for rule in [window.rule, self.rules.dialog_title] {
            self.record(DeclaredRef::Scene(scene.id), &rule);
        }
        let mut parts = Vec::new();
        if is_offered(scene.detail.offered_on) {
            let KdeFactFormRule { values, rule } = self.rules.detail_in_fact_sheet;
            parts.push(self.part(scene.detail.id, KdePartRealisation::FormRows { values, facts: self.facts(scene.detail.facts, |_| (None, KdeFactValuePlace::BesideItsLabel)) }, rule));
        }
        KdeWindowPlan {
            scene: scene.id,
            frame: KdeWindowFrame::Dialog { title },
            default_width: window.width,
            default_height: window.height,
            parts: parts.into(),
            housing: None,
            because: window.rule.because(),
        }
    }
}

impl<'a> KdeResolver<'a> {
    fn declared_facts(&self, sheet: FactSheetId) -> impl Iterator<Item = &'a FactDeclaration> + use<'a> {
        let sheet = self.definition.fact_sheets.iter().find(|declared| declared.id == sheet && is_offered(declared.offered_on));
        sheet.into_iter().flat_map(|sheet| sheet.facts).filter(|fact| is_offered(fact.offered_on))
    }

    /// The facts of a sheet that there are on KDE, in its order.
    fn facts(&self, sheet: FactSheetId, stands: impl Fn(&FactDeclaration) -> (Option<KdeFactValueLines>, KdeFactValuePlace)) -> Cow<'static, [KdeFactPlan]> {
        let planned = |fact: &FactDeclaration| {
            let (value, place) = stands(fact);
            KdeFactPlan { fact: fact.id, label: PlanLabel::phrase(fact.label, self.rules.wording.labels.0), value, place }
        };
        self.declared_facts(sheet).map(planned).collect()
    }
}

pub(crate) fn our_menu_entry(name: KdeActionName, because: Because) -> KdeMenuEntry {
    KdeMenuEntry { item: KdeMenuItem::Action(name), placed_by: KdeRcFile::Ours, because }
}

pub(crate) fn our_tool_bar_action(name: KdeActionName, priority: KdeToolBarPriority, because: Because) -> KdeToolBarEntry {
    KdeToolBarEntry {
        item: KdeToolBarItem::Action { name, priority },
        placed_by: KdeRcFile::Ours,
        shown_when: KdePlanCondition::Always,
        because,
    }
}

/// The icon of an action that is ours. That of a standard one is KDE's, and no two have
/// the same.
fn own_icon(planned: &KdeActionPlan) -> Option<&KdeIconName> {
    match &planned.made_by {
        KdeActionMaker::Custom(custom) => custom.icon.as_ref(),
        KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
    }
}

fn tool_bar_menu(planned: &KdeActionPlan) -> Option<&KdeToolBarMenuPlan> {
    match &planned.made_by {
        KdeActionMaker::Custom(custom) => custom.tool_bar_menu.as_ref(),
        KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
    }
}

fn name_of(actions: &[KdeActionPlan], id: ActionId) -> Option<KdeActionName> {
    actions.iter().find(|planned| planned.action == id).map(|planned| planned.name.clone())
}
