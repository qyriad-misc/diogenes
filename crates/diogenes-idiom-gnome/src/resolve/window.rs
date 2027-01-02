//! Windows: their header bars, menus and parts.

use std::borrow::Cow;

use diogenes_plan::gnome::{
    GnomeActionPlan, GnomeBannerPlan, GnomeCatalogAction, GnomeCatalogActionPlan, GnomeCollectionExtent, GnomeColumnPlan, GnomeColumnViewPlan,
    GnomeColumnWidth, GnomeListTabPlan, GnomeCommand, GnomeEmptyListPlan, GnomeEntryTransferPlan, GnomeFactRowPlan, GnomeHeaderBarPlan, GnomeHeaderControl, GnomeHeaderFace, GnomeHeaderItem, GnomeIconName,
    GnomeMenuEntry, GnomeMenuItem, GnomeMenuPlan, GnomeMenuSection, GnomePartPlan, GnomePartRealisation, GnomePlanCondition, GnomeStatusPageButton, GnomeStatusPagePlan,
    GnomeInDoubtPlan, GnomeUnreadablePlan, GnomeWhenDisabled, GnomeWindowHousingPlan, GnomeWindowPlan, GnomeWindowShape, GnomeWindowTitle,
};
use diogenes_plan::{Because, PlanLabel, PlanTold};
use diogenes_ui_hints::{ActionGroupAbout, CollectionShape, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, BrowserSceneDeclaration, CollectionDeclaration, CollectionPart, ColumnDeclaration, DeclaredRef, DetailDescribes,
    FactSheetId, FactSheetSceneDeclaration, PartId, Presentable, SceneDeclaration,
};

use super::{GnomeResolver, is_offered, lists, role_of, takes_out};
use crate::rules::{GnomeColumnRule, GnomeFactValuesRule, GnomeRule, GnomeTailItem};
use crate::wording;

impl<'a> GnomeResolver<'a> {
    pub(super) fn windows(&mut self, actions: &[GnomeActionPlan], catalog: &[GnomeCatalogActionPlan], has_jobs: bool) -> Vec<GnomeWindowPlan> {
        let mut windows = Vec::new();
        for scene in self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())) {
            windows.push(match scene {
                SceneDeclaration::Browser(browser) => self.browser_window(browser, actions, catalog, has_jobs),
                SceneDeclaration::FactSheet(sheet) => self.fact_sheet_window(sheet, actions),
            });
        }
        windows
    }

    fn browser_window(
        &mut self,
        scene: &'a BrowserSceneDeclaration,
        actions: &[GnomeActionPlan],
        catalog: &[GnomeCatalogActionPlan],
        has_jobs: bool,
    ) -> GnomeWindowPlan {
        let rule = self.rules.browser_window;
        self.record(DeclaredRef::Scene(scene.id), &rule.rule);
        GnomeWindowPlan {
            scene: scene.id,
            shape: GnomeWindowShape::ApplicationWindow,
            default_width: rule.width,
            default_height: rule.height,
            header_bar: self.header_bar(scene, actions, has_jobs),
            primary_menu: Some(self.primary_menu(scene, actions, catalog)),
            parts: self.browser_parts(scene, actions, catalog).into(),
            housing: self.housing(scene),
            because: rule.rule.because(),
        }
    }

    fn housing(&mut self, scene: &BrowserSceneDeclaration) -> Option<GnomeWindowHousingPlan> {
        let subject = DeclaredRef::Scene(scene.id);
        let Some(kind) = self.definition.documents.iter().find(|kind| kind.id == scene.document) else {
            self.unanswered(subject, "the kind of document it shows is not declared: declare it");
            return None;
        };
        let Some(row) = self.rules.housing.iter().find(|row| row.sharing == kind.window_sharing).cloned() else {
            self.unanswered(subject, "the table of housings has no row for whether its documents may share a window: restore the row");
            return None;
        };
        self.record(subject, &row.rule);
        Some(GnomeWindowHousingPlan { housing: row.housing, because: row.rule.because() })
    }

    // ---- the header bar -------------------------------------------------------------

    fn header_bar(&mut self, scene: &BrowserSceneDeclaration, actions: &[GnomeActionPlan], has_jobs: bool) -> GnomeHeaderBarPlan {
        let mut start = Vec::new();
        let mut search = None;

        let mut seen: Vec<ActionId> = Vec::new();
        for relevance in self.definition.app_actions.iter().chain(scene.actions) {
            let Some(declared) = self.action(relevance.action) else { continue };
            if seen.contains(&relevance.action) {
                continue;
            }
            seen.push(relevance.action);

            let subject = DeclaredRef::Action(relevance.action);
            let Some(row) = self.rules.header.iter().find(|row| row.prominence == relevance.prominence).copied() else {
                self.unanswered(subject, "the table of prominences has no row for how much it matters: restore the row");
                continue;
            };
            let Some(shown_when) = row.in_header_when else {
                self.record(subject, &row.rule);
                continue;
            };
            let Some(planned) = actions.iter().find(|action| action.name.id == relevance.action) else { continue };
            let Some(mut item) = self.header_item(planned, shown_when, row.rule.because()) else {
                let rule = self.rules.header_icons;
                self.record(subject, &rule);
                continue;
            };

            match scene.filter.filter(|filter| is_offered(filter.offered_on)) {
                Some(filter) if role_of(declared) == Some(StandardActionRole::Find) => {
                    let rule = self.rules.header_search;
                    self.record(subject, &rule);
                    item.control = GnomeHeaderControl::SearchToggle { action: planned.name, part: filter.id };
                    item.because = rule.because();
                    search = Some(item);
                }
                _ => {
                    self.record(subject, &row.rule);
                    start.push(item);
                }
            }
        }

        // Outermost first.
        let mut end = vec![self.platform_control(GnomeHeaderControl::PrimaryMenuButton, self.rules.primary_menu_button)];
        end.extend(search);
        if has_jobs {
            end.push(self.platform_control(GnomeHeaderControl::JobsButton, self.rules.jobs.button));
        }

        let rule = self.rules.header_title;
        self.record(DeclaredRef::Scene(scene.id), &rule);
        GnomeHeaderBarPlan { title: GnomeWindowTitle::DocumentElseApplication, start: start.into(), end: end.into(), because: rule.because() }
    }

    /// A button for an action, if it has an icon to be one with.
    pub(crate) fn header_item(&self, action: &GnomeActionPlan, shown_when: GnomePlanCondition, because: Because) -> Option<GnomeHeaderItem> {
        let icon = action.icon.clone()?;
        let is_known = self.action(action.name.id).is_some_and(|declared| self.icon_is_known(declared));
        Some(GnomeHeaderItem {
            control: GnomeHeaderControl::ActionButton(action.name),
            icon,
            face: if is_known { GnomeHeaderFace::Icon } else { GnomeHeaderFace::IconAndLabel },
            tooltip: wording::without_ellipsis(&action.label),
            shown_when,
            when_disabled: self.context_rule(action.name.id).map_or(GnomeWhenDisabled::Insensitive, |row| row.in_header_when_disabled),
            because,
        })
    }

    fn platform_control(&self, control: GnomeHeaderControl, rule: crate::rules::GnomeControlRule) -> GnomeHeaderItem {
        GnomeHeaderItem {
            control,
            icon: GnomeIconName(Cow::Borrowed(rule.icon)),
            face: GnomeHeaderFace::Icon,
            tooltip: wording::words(rule.tooltip),
            shown_when: GnomePlanCondition::Always,
            when_disabled: GnomeWhenDisabled::Insensitive,
            because: rule.rule.because(),
        }
    }

    // ---- menus --------------------------------------------------------------------------

    pub(crate) fn menu_item(&self, command: GnomeCommand, because: Because) -> GnomeMenuItem {
        GnomeMenuItem { command, when_disabled: self.rules.menu_when_disabled.does, because }
    }

    /// Everything a person can do in this window but for what is done to the
    /// selection: a section for each group, and the standard items at the end.
    fn primary_menu(&mut self, scene: &BrowserSceneDeclaration, actions: &[GnomeActionPlan], catalog: &[GnomeCatalogActionPlan]) -> GnomeMenuPlan {
        let ways_out = scene.placeholders.iter().filter(|part| is_offered(part.offered_on)).filter_map(|part| part.way_out);
        let ways_out = ways_out.chain(scene.unreadable.filter(|part| is_offered(part.offered_on)).and_then(|part| part.way_out));
        let remedies = scene.notices.iter().filter(|part| is_offered(part.offered_on)).filter_map(|part| part.remedy);
        let on_buttons: Vec<ActionId> = ways_out.chain(remedies).collect();
        let belongs_here =
            |action: ActionId| lists(self.definition.app_actions, action) || lists(scene.actions, action) || on_buttons.contains(&action);

        let mut tail = Vec::new();
        let mut in_tail = Vec::new();
        for item in self.rules.menu_tail.items.iter() {
            let command = match *item {
                GnomeTailItem::Role(role) => self.action_with_role(role).filter(|action| belongs_here(action.id)).and_then(|declared| {
                    in_tail.push(declared.id);
                    actions.iter().find(|action| action.name.id == declared.id).map(|action| GnomeCommand::Action(action.name))
                }),
                GnomeTailItem::Catalog(wanted) => catalog.iter().find(|action| action.action == wanted).map(|action| GnomeCommand::Catalog(action.action)),
            };
            tail.extend(command.map(|command| self.menu_item(command, self.rules.menu_tail.rule.because())));
        }

        // A section of its own if the app has no group for opening.
        let new_window = catalog.iter().find(|action| action.action == GnomeCatalogAction::NewWindow);
        let mut new_window = new_window.map(|action| self.menu_item(GnomeCommand::Catalog(action.action), self.rules.menu_new_window_first.because()));

        let mut sections = Vec::new();
        let mut decided: Vec<(ActionId, GnomeRule)> = in_tail.iter().map(|&action| (action, self.rules.menu_tail.rule)).collect();
        for group in self.definition.groups.iter().filter(|group| is_offered(group.offered_on)) {
            let mut items = Vec::new();
            if group.about == ActionGroupAbout::DocumentLifecycle {
                items.extend(new_window.take());
            }
            for planned in actions {
                let Some(declared) = self.action(planned.name.id).filter(|declared| declared.group == group.id) else { continue };
                if in_tail.contains(&declared.id) || self.definition.is_only_a_way_past(declared.id) {
                    continue;
                }
                if role_of(declared).is_some_and(|role| self.rules.menu_omits.roles.contains(&role)) {
                    decided.push((declared.id, self.rules.menu_omits.rule));
                    continue;
                }
                if !belongs_here(declared.id) {
                    decided.push((declared.id, self.rules.menu_leaves_out_selection));
                    continue;
                }
                decided.push((declared.id, self.rules.menu_by_group));
                items.push(self.menu_item(GnomeCommand::Action(planned.name), self.rules.menu_by_group.because()));
            }
            if group.about == ActionGroupAbout::Presentation {
                let side_pane = catalog.iter().find(|action| action.action == GnomeCatalogAction::ToggleUtilityPane);
                items.extend(side_pane.map(|action| self.menu_item(GnomeCommand::Catalog(action.action), action.because)));
            }
            push_section(&mut sections, items);
        }
        // The app may have no group for it.
        let side_pane = GnomeCommand::Catalog(GnomeCatalogAction::ToggleUtilityPane);
        let has_side_pane = |section: &GnomeMenuSection| section.items.iter().filter_map(GnomeMenuEntry::as_item).any(|item| item.command == side_pane);
        let has_it = sections.iter().any(has_side_pane);
        if let Some(action) = catalog.iter().find(|action| action.action == GnomeCatalogAction::ToggleUtilityPane).filter(|_| !has_it) {
            push_section(&mut sections, vec![self.menu_item(side_pane, action.because)]);
        }
        // How the list is arranged, before what stands beside it.
        let arranges = self.column_menu(scene, catalog);
        if !arranges.is_empty() {
            let place = sections.iter().position(has_side_pane).unwrap_or(sections.len());
            sections.insert(place, GnomeMenuSection { label: None, items: arranges.into() });
        }
        push_section(&mut sections, tail);
        if let Some(item) = new_window {
            sections.insert(0, GnomeMenuSection { label: None, items: vec![GnomeMenuEntry::Item(item)].into() });
        }

        for (action, rule) in decided {
            self.record(DeclaredRef::Action(action), &rule);
        }
        let rule = self.rules.primary_menu;
        self.record(DeclaredRef::Scene(scene.id), &rule);
        GnomeMenuPlan { sections: sections.into(), because: rule.because() }
    }

    /// Opening by itself, whether or not the definition names it among what is done to the
    /// selection; then where a find is, as in Files' menu; then the rest in the definition's order, then what destroys something.
    fn context_menu(&mut self, part: &CollectionPart, actions: &[GnomeActionPlan], copies: Option<&GnomeCatalogActionPlan>, shows_where: Option<&GnomeCatalogActionPlan>) -> Option<GnomeMenuPlan> {
        let (mut opening, mut middle, mut destroying) = (Vec::new(), Vec::new(), Vec::new());
        let is_listed = lists(part.selection_actions, part.activation);
        let unlisted = (!is_listed).then_some(part.activation);
        for id in unlisted.into_iter().chain(part.selection_actions.iter().map(|relevance| relevance.action)) {
            let Some(declared) = self.action(id) else { continue };
            let Some(planned) = actions.iter().find(|action| action.name.id == declared.id) else { continue };

            let (section, rule) = if declared.id == part.activation {
                (&mut opening, self.rules.context_activation_first)
            } else if self.is_destructive(declared) {
                (&mut destroying, self.rules.context_destructive_last)
            } else {
                (&mut middle, self.rules.context_by_relevance)
            };
            section.push(self.menu_item(GnomeCommand::Action(planned.name), rule.because()));
            self.record(DeclaredRef::Action(declared.id), &rule);
        }
        opening.extend(shows_where.map(|location| GnomeMenuItem {
            when_disabled: GnomeWhenDisabled::Hidden,
            ..self.menu_item(GnomeCommand::Catalog(location.action), location.because)
        }));
        middle.extend(copies.map(|copy| self.menu_item(GnomeCommand::Catalog(copy.action), copy.because)));

        let mut sections = Vec::new();
        for items in [opening, middle, destroying] {
            push_section(&mut sections, items);
        }
        if sections.is_empty() {
            return None;
        }
        let rule = self.rules.context_menu;
        self.record(DeclaredRef::Part(part.id), &rule);
        Some(GnomeMenuPlan { sections: sections.into(), because: rule.because() })
    }

    fn is_destructive(&self, action: &ActionDeclaration) -> bool {
        let ActionEffect::Performs { operation, .. } = action.effect else { return false };
        self.operation(operation).is_some_and(|operation| operation.is_destructive())
    }

    // ---- the parts of a browser ------------------------------------------------------------

    fn browser_parts(
        &mut self,
        scene: &'a BrowserSceneDeclaration,
        actions: &[GnomeActionPlan],
        catalog: &[GnomeCatalogActionPlan],
    ) -> Vec<GnomePartPlan> {
        let mut parts = Vec::new();
        let collection = self.definition.collections.iter().find(|collection| collection.id == scene.collection.collection);

        if is_offered(scene.collection.offered_on) {
            match collection {
                Some(collection) => parts.push(self.collection_part(scene, collection, actions, catalog)),
                None => self.unanswered(DeclaredRef::Part(scene.collection.id), "the collection it shows is not declared: declare it"),
            }
        }
        if let Some(location) = scene.location.filter(|part| is_offered(part.offered_on)) {
            // With nothing to go into there is nowhere else to be.
            let realised_as = if self.goes_into_folders(scene) { GnomePartRealisation::PathBar { name: wording::words("Location") } } else { GnomePartRealisation::NotRealisedHere };
            parts.push(self.part(location.id, realised_as, self.rules.location));
        }
        if let Some(filter) = scene.filter.filter(|part| is_offered(part.offered_on)) {
            let items = collection.map(|collection| self.heading_text(collection.item.many)).unwrap_or_default();
            let placeholder = wording::words(format!("Search {items}"));
            let rules = &self.rules.filter;
            let bar = GnomePartRealisation::SearchBar { placeholder, ignoring_case: rules.ignoring_case, nothing_found: rules.nothing_found.node.clone(), nothing_found_in_what_was_read: rules.nothing_found_in_what_was_read.node.clone(), escape: rules.escape.node.clone(), found: rules.found.node.clone() };
            for rule in [rules.case, rules.escape.rule, rules.found.rule, rules.first_find] {
                self.record(DeclaredRef::Part(filter.id), &rule);
            }
            parts.push(self.part(filter.id, bar, rules.rule));
        }
        if let Some(detail) = scene.detail.filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.detail_in_browser;
            let pane = GnomePartRealisation::UtilityPane {
                rows: self.fact_rows(detail.id, detail.facts),
                shown_at_first: rule.shown_at_first,
                remembered_as: Cow::Borrowed(rule.remembered_as),
                several_selected: (detail.describes_now(true) == DetailDescribes::TheSelection).then(|| wording::words(rule.several_selected)),
                beside_content_when: rule.beside_content_when,
            };
            parts.push(self.part(detail.id, pane, rule.rule));
        }
        for placeholder in scene.placeholders.iter().filter(|part| is_offered(part.offered_on)) {
            let subject = DeclaredRef::Part(placeholder.id);
            let icon = self.icon(subject, placeholder.icon).map_or("", |row| row.icon);
            let button = placeholder.way_out.map(|action| self.way_out(action));
            let page = GnomeStatusPagePlan {
                shown_when: placeholder.shown_when.into(),
                icon: GnomeIconName(Cow::Borrowed(icon)),
                title: PlanLabel { access_key: None, ..self.heading(placeholder.heading) },
                description: placeholder.explanation.map(|message| wording::told(message, self.definition.messages)),
                button,
            };
            parts.push(self.part(placeholder.id, GnomePartRealisation::StatusPage(page), self.rules.placeholder));
        }
        if let Some(unreadable) = scene.unreadable.filter(|part| is_offered(part.offered_on)) {
            let heading = |phrase| PlanLabel { access_key: None, ..self.heading(phrase) };
            let page = GnomeUnreadablePlan {
                icon: GnomeIconName(Cow::Borrowed(self.rules.unreadable.icon)),
                title: heading(unreadable.heading),
                incomplete: heading(unreadable.incomplete),
                button: unreadable.way_out.map(|action| self.way_out(action)),
                way_past: unreadable.way_past.map(|action| {
                    let rule = self.rules.way_past;
                    self.record(DeclaredRef::Action(action), &rule);
                    GnomeStatusPageButton { action: self.action_name(action), suggested: false, because: rule.because() }
                }),
            };
            parts.push(self.part(unreadable.id, GnomePartRealisation::Unreadable(page), self.rules.unreadable.rule));
        }
        if let Some(in_doubt) = scene.in_doubt.filter(|part| is_offered(part.offered_on)) {
            let told = |message| wording::told(message, self.definition.messages);
            let banner = GnomeInDoubtPlan {
                described_in_more_than_one_way: told(in_doubt.described_in_more_than_one_way),
                opened_though_damaged: told(in_doubt.opened_though_damaged),
            };
            parts.push(self.part(in_doubt.id, GnomePartRealisation::InDoubt(banner), self.rules.in_doubt));
        }
        for notice in scene.notices.iter().filter(|part| is_offered(part.offered_on)) {
            let banner = GnomeBannerPlan {
                shown_when: notice.shown_when.id(),
                message: wording::told(notice.message, self.definition.messages),
                button: notice.remedy.map(|action| self.action_name(action)),
            };
            parts.push(self.part(notice.id, GnomePartRealisation::Banner(banner), self.rules.notice));
        }
        for region in scene.hand_written.iter().filter(|part| is_offered(part.offered_on)) {
            parts.push(GnomePartPlan {
                part: region.id,
                realised_as: GnomePartRealisation::HandWritten,
                because: Because::Authored { reason: region.purpose },
            });
        }
        parts
    }

    /// The button of a page that stands in for content, whatever the reason.
    fn way_out(&mut self, action: ActionId) -> GnomeStatusPageButton {
        let rule = self.rules.placeholder_way_out;
        self.record(DeclaredRef::Action(action), &rule);
        GnomeStatusPageButton { action: self.action_name(action), suggested: true, because: rule.because() }
    }

    fn part(&mut self, part: diogenes_ui_model::PartId, realised_as: GnomePartRealisation, rule: GnomeRule) -> GnomePartPlan {
        self.record(DeclaredRef::Part(part), &rule);
        GnomePartPlan { part, realised_as, because: rule.because() }
    }

    /// One folder at a time is shown there, and where that is.
    pub(crate) fn goes_into_folders(&self, scene: &BrowserSceneDeclaration) -> bool {
        let collection = self.definition.collections.iter().find(|collection| collection.id == scene.collection.collection);
        scene.location.is_some_and(|location| is_offered(location.offered_on)) && collection.is_some_and(|collection| self.extent(collection) == GnomeCollectionExtent::OneFolder)
    }

    /// Whether a search shows what is not in the folder that is shown.
    pub(crate) fn finds_elsewhere(&self, scene: &BrowserSceneDeclaration) -> bool {
        self.goes_into_folders(scene) && scene.filter.is_some_and(|filter| is_offered(filter.offered_on))
    }

    fn extent(&self, collection: &CollectionDeclaration) -> GnomeCollectionExtent {
        match collection.shape {
            CollectionShape::Flat => GnomeCollectionExtent::Whole,
            CollectionShape::Hierarchical => self.rules.hierarchy.shows,
        }
    }

    fn collection_part(
        &mut self,
        scene: &BrowserSceneDeclaration,
        collection: &CollectionDeclaration,
        actions: &[GnomeActionPlan],
        catalog: &[GnomeCatalogActionPlan],
    ) -> GnomePartPlan {
        let part = &scene.collection;
        let subject = DeclaredRef::Part(part.id);

        let transfer = self.rules.entry_transfer;
        let entry_transfer = takes_out(scene).map(|drag| GnomeEntryTransferPlan {
            performs: drag.performs,
            destination: drag.destination,
            entries: drag.entries,
            drag: transfer.drag,
            copy: transfer.copy,
            because: transfer.rule.because(),
        });
        if entry_transfer.is_some() {
            self.record(subject, &transfer.rule);
        }
        let shows_where = catalog.iter().find(|action| action.action == GnomeCatalogAction::OpenItemLocation).filter(|_| self.finds_elsewhere(scene));
        let copies = catalog.iter().find(|action| action.action == GnomeCatalogAction::CopyEntries).filter(|_| entry_transfer.is_some());

        let columns: Vec<_> =
            collection.columns.iter().filter(|column| is_offered(column.offered_on)).filter_map(|column| self.column(subject, column)).collect();
        for rule in [self.rules.activation.rule, self.rules.selection.rule, self.rules.list_tab.rule] {
            self.record(subject, &rule);
        }
        if collection.shape == CollectionShape::Hierarchical {
            self.record(subject, &self.rules.hierarchy.rule);
        }
        let empty = self.rules.empty_list;
        self.record(subject, &empty.rule);
        self.record(subject, &empty.not_all_was_read);
        let noun = self.definition.documents.iter().find(|kind| kind.id == scene.document).map(|kind| self.heading_text(kind.noun.one));
        let is_empty = |noun: &str| wording::words(format!("{noun} {}", empty.is_empty));
        let (chooser, column_memory) = self.chosen_columns(scene, collection);
        let view = GnomeColumnViewPlan {
            sort_offer: self.rules.sorting.offer,
            chooser,
            column_memory,
            collection: collection.id,
            shows: self.extent(collection),
            columns: columns.into(),
            activation: part.activation,
            activation_gesture: self.rules.activation.gesture,
            selection: self.rules.selection.idiom,
            tab: GnomeListTabPlan { leads: self.rules.list_tab.leads, because: self.rules.list_tab.rule.because() },
            context_menu: self.context_menu(part, actions, copies, shows_where),
            entry_transfer,
            empty: GnomeEmptyListPlan {
                icon: GnomeIconName(Cow::Borrowed(empty.icon)),
                document_is_empty: PlanTold::Told(is_empty(noun.as_deref().unwrap_or(empty.folder))),
                folder_is_empty: PlanTold::Told(is_empty(empty.folder)),
                not_all_was_read: PlanTold::NotTold(empty.not_all_was_read.because()),
                because: empty.rule.because(),
            },
        };
        self.part(part.id, GnomePartRealisation::ColumnView(view), self.rules.collection)
    }

    /// `list` is the part the column is in: a column is no subject of its own.
    fn column(&mut self, list: DeclaredRef, column: &ColumnDeclaration) -> Option<GnomeColumnPlan> {
        let fits = |row: &&GnomeColumnRule| row.standing == column.standing && row.value.is_none_or(|value| value == column.value);
        let Some(row) = self.rules.columns.iter().find(fits).copied() else {
            self.unanswered(list, "the table of columns has no row for how much one of its columns matters: restore the row");
            return None;
        };
        let width = if row.expands {
            GnomeColumnWidth::Expand { least_characters: row.least_characters }
        } else {
            match self.rules.column_widths.iter().find(|width| width.value == column.value) {
                Some(width) => width.width,
                None => {
                    self.unanswered(list, "the table of column widths has no row for what one of its columns holds: restore the row");
                    GnomeColumnWidth::Characters(0)
                }
            }
        };
        // The width is all that is decided about a column that is simply shown.
        let is_plain = !row.expands && row.initially_visible;
        let rule = if is_plain { self.rules.column_width } else { row.rule };
        self.record(list, &rule);
        Some(GnomeColumnPlan {
            column: column.id,
            title: PlanLabel { access_key: None, ..self.heading(column.title) },
            width,
            shows_icon: row.shows_icon,
            initially_visible: row.initially_visible,
            because: rule.because(),
        })
    }

    // ---- fact sheets ----------------------------------------------------------------------------

    /// The facts of a sheet that there are on GNOME, in its order: the same for both places that show some.
    fn fact_rows(&mut self, part: PartId, sheet: FactSheetId) -> Cow<'static, [GnomeFactRowPlan]> {
        let GnomeFactValuesRule { without_their_middle_if_longer_than_a_tooltip, rule } = self.rules.fact_values;
        self.record(DeclaredRef::Part(part), &rule);
        let sheet = self.definition.fact_sheets.iter().find(|declared| declared.id == sheet && is_offered(declared.offered_on));
        let facts = sheet.into_iter().flat_map(|sheet| sheet.facts).filter(|fact| is_offered(fact.offered_on));
        let rows = facts.map(|fact| GnomeFactRowPlan {
            fact: fact.id,
            title: PlanLabel { access_key: None, ..self.heading(fact.label) },
            without_its_middle_if_longer_than_a_tooltip: without_their_middle_if_longer_than_a_tooltip,
        });
        rows.collect::<Vec<_>>().into()
    }

    fn fact_sheet_window(&mut self, scene: &FactSheetSceneDeclaration, actions: &[GnomeActionPlan]) -> GnomeWindowPlan {
        let subject = DeclaredRef::Scene(scene.id);
        // A dialog has no menu and nothing of ours in its header bar. What it lists
        // has to be reachable in another window, or be what every dialog has.
        for relevance in scene.actions {
            let Some(declared) = self.action(relevance.action) else { continue };
            let is_elsewhere = lists(self.definition.app_actions, declared.id) || self.browsers().any(|browser| lists(browser.actions, declared.id));
            if role_of(declared) != Some(StandardActionRole::Close) && !is_elsewhere {
                self.unanswered(
                    DeclaredRef::Action(declared.id),
                    "it is relevant only in a fact sheet scene, which on GNOME is a dialog without menus: \
                     list it in the browser scene as well, or withhold it here",
                );
            }
        }

        // A scene has no name of its own. It is called what the command is called
        // that brings it up, or else after the document.
        let presenter = self.offered_actions().find(|action| action.effect == ActionEffect::Presents(Presentable::Scene(scene.id)));
        let title = presenter
            .and_then(|declared| actions.iter().find(|action| action.name.id == declared.id))
            .map(|action| wording::without_ellipsis(&action.label))
            .or_else(|| {
                let kind = self.definition.documents.iter().find(|kind| kind.id == scene.document)?;
                Some(PlanLabel { access_key: None, ..self.heading(kind.noun.one) })
            })
            .unwrap_or_else(|| wording::words(self.definition.identity.display_name));

        let (window, header) = (self.rules.fact_sheet_window, self.rules.dialog_header);
        self.record(subject, &window.rule);
        self.record(subject, &header);
        let parts = if is_offered(scene.detail.offered_on) {
            let rows = self.fact_rows(scene.detail.id, scene.detail.facts);
            vec![self.part(scene.detail.id, GnomePartRealisation::PropertyRows { rows }, self.rules.detail_in_fact_sheet)]
        } else {
            Vec::new()
        };
        GnomeWindowPlan {
            scene: scene.id,
            shape: GnomeWindowShape::Dialog,
            default_width: window.width,
            default_height: window.height,
            header_bar: GnomeHeaderBarPlan {
                title: GnomeWindowTitle::OverTheDocument { title, subtitle: wording::words(self.rules.fact_sheet_subtitle) },
                start: Vec::new().into(),
                end: Vec::new().into(),
                because: header.because(),
            },
            primary_menu: None,
            parts: parts.into(),
            housing: None,
            because: window.rule.because(),
        }
    }
}

/// An empty section would be a line with nothing between it and the next.
fn push_section(sections: &mut Vec<GnomeMenuSection>, items: Vec<GnomeMenuItem>) {
    if !items.is_empty() {
        sections.push(GnomeMenuSection { label: None, items: items.into_iter().map(GnomeMenuEntry::Item).collect() });
    }
}
