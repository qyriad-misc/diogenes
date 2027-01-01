//! Windows: their toolbars, context menus and parts.

use std::borrow::Cow;

use diogenes_plan::{Because, PlanTold};
use diogenes_plan::macos::{
    MacosActionPlan, MacosCollectionExtent, MacosColumnPlan, MacosEmptyStart, MacosEmptyStartPlan, MacosMenuItemPlan, MacosNoticePlan, MacosPartPlan, MacosPartlyShownPlan,
    MacosInDoubtPlan, MacosPartRealisation, MacosPlaceholderPlan, MacosUnreadablePlan, MacosPlanCondition, MacosSymbolName, MacosTablePlan, MacosTableWithoutRowsPlan, MacosToolbarControl, MacosToolbarItemIdentifier,
    MacosToolbarItemPlan, MacosToolbarPlan, MacosVisibilityPriority, MacosWindowKind, MacosWindowHousingPlan, MacosWindowPlan,
};
use diogenes_ui_hints::{CollectionShape, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionGroupId, ActionId, BrowserSceneDeclaration, CollectionDeclaration, CollectionPart, ColumnDeclaration, DeclaredRef, DetailDescribes,
    FactSheetSceneDeclaration, OperationDeclaration, PartId, PlaceholderCondition, PlaceholderPart, Presentable, SceneDeclaration,
};

use super::menu_bar::menu_item;
use super::{MacosResolver, filter_of, is_offered, role_of};
use crate::rules::{MacosPartlyShownRule, MacosRule};
use crate::wording;

impl<'a> MacosResolver<'a> {
    pub(super) fn windows(&mut self, actions: &[MacosActionPlan], start: &MacosEmptyStartPlan) -> Vec<MacosWindowPlan> {
        let mut windows = Vec::new();
        for scene in self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())) {
            windows.push(match scene {
                SceneDeclaration::Browser(browser) => self.browser_window(browser, actions, start),
                SceneDeclaration::FactSheet(sheet) => self.fact_sheet_window(sheet, actions),
            });
        }
        if windows.is_empty() {
            self.diagnostics.push(diogenes_plan::IdiomDiagnostic::NoWindow);
        }
        windows
    }

    fn browser_window(&mut self, scene: &'a BrowserSceneDeclaration, actions: &[MacosActionPlan], start: &MacosEmptyStartPlan) -> MacosWindowPlan {
        let rule = self.rules.browser_window;
        self.record(DeclaredRef::Scene(scene.id), &rule.rule);
        MacosWindowPlan {
            scene: scene.id,
            kind: MacosWindowKind::Document,
            default_width: rule.width,
            default_height: rule.height,
            toolbar: self.toolbar(scene, actions),
            parts: self.browser_parts(scene, actions, start).into(),
            housing: self.housing(scene),
            because: rule.rule.because(),
        }
    }

    fn housing(&mut self, scene: &BrowserSceneDeclaration) -> Option<MacosWindowHousingPlan> {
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
        Some(MacosWindowHousingPlan { housing: row.housing, because: row.rule.because() })
    }

    // ---- the toolbar ------------------------------------------------------------------

    /// What is relevant in the window or to its selection, and the search field. None
    /// if that is nothing: a window needs no empty bar.
    fn toolbar(&mut self, scene: &BrowserSceneDeclaration, actions: &[MacosActionPlan]) -> Option<MacosToolbarPlan> {
        for relevance in self.definition.app_actions {
            if let Some(declared) = self.action(relevance.action) {
                let rule = self.rules.toolbar_is_about_content;
                self.record(DeclaredRef::Action(declared.id), &rule);
            }
        }

        let filter = filter_of(scene);
        let mut allowed_items: Vec<MacosToolbarItemPlan> = Vec::new();
        let mut default_items = Vec::new();
        let mut last_group: Option<ActionGroupId> = None;
        let mut seen: Vec<ActionId> = Vec::new();
        let mut symbols_shown: Vec<MacosSymbolName> = Vec::new();

        let of_selection = if is_offered(scene.collection.offered_on) { scene.collection.selection_actions } else { &[] };
        for relevance in scene.actions.iter().chain(of_selection) {
            let Some(declared) = self.action(relevance.action) else { continue };
            // The search field is what Find would be here.
            let is_the_search_field = filter.is_some() && role_of(declared) == Some(StandardActionRole::Find);
            if seen.contains(&declared.id) || is_the_search_field {
                continue;
            }
            seen.push(declared.id);

            let subject = DeclaredRef::Action(declared.id);
            let Some(row) = self.rules.toolbar.iter().find(|row| row.prominence == relevance.prominence).copied() else {
                self.unanswered(subject, "the table of prominences has no row for how much it matters: restore the row");
                continue;
            };
            let Some(planned) = actions.iter().find(|planned| planned.action == declared.id) else { continue };
            // The first to have a symbol matters most: the window's before the selection's, and
            // each list in the definition's order.
            let is_a_twin = row.in_default_set && planned.symbol.as_ref().is_some_and(|symbol| symbols_shown.contains(symbol));
            let rule = if is_a_twin { self.rules.toolbar_twins } else { row.rule };
            let Some(item) = toolbar_item(planned, row.visibility, rule.because()) else {
                let rule = self.rules.toolbar_symbols;
                self.record(subject, &rule);
                continue;
            };
            self.record(subject, &rule);

            if row.in_default_set && !is_a_twin {
                symbols_shown.extend(planned.symbol.clone());
                // "Group toolbar items logically by function."
                if last_group.is_some_and(|last| last != declared.group) {
                    default_items.push(MacosToolbarItemIdentifier::Space);
                }
                last_group = Some(declared.group);
                default_items.push(item.identifier.clone());
            }
            allowed_items.push(item);
        }

        if let Some(part) = filter {
            let rule = self.rules.toolbar_search;
            self.record(DeclaredRef::Part(part), &rule);
            let identifier = MacosToolbarItemIdentifier::Own(Cow::Borrowed(part.0));
            default_items.extend([MacosToolbarItemIdentifier::FlexibleSpace, identifier.clone()]);
            allowed_items.push(MacosToolbarItemPlan {
                identifier,
                control: MacosToolbarControl::SearchField(part),
                label: wording::words("Search"),
                symbol: None,
                // "Important items that need to remain available", search among them.
                visibility_priority: MacosVisibilityPriority::High,
                shown_when: MacosPlanCondition::Always,
                because: rule.because(),
            });
        }

        if let Some(detail) = scene.detail.filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.toolbar_inspector;
            self.record(DeclaredRef::Part(detail.id), &rule);
            if filter.is_none() {
                default_items.push(MacosToolbarItemIdentifier::FlexibleSpace);
            }
            default_items.push(MacosToolbarItemIdentifier::ToggleInspector);
        }

        let rule = self.rules.toolbar_shape;
        self.record(DeclaredRef::Scene(scene.id), &rule.rule);
        if allowed_items.is_empty() && default_items.is_empty() {
            return None;
        }
        Some(MacosToolbarPlan {
            identifier: Cow::Borrowed(scene.id.0),
            default_items: default_items.into(),
            allowed_items: allowed_items.into(),
            user_can_customize: rule.user_can_customize,
            style: rule.style,
            because: rule.rule.because(),
        })
    }

    // ---- the parts of a browser ------------------------------------------------------------

    fn browser_parts(&mut self, scene: &'a BrowserSceneDeclaration, actions: &[MacosActionPlan], start: &MacosEmptyStartPlan) -> Vec<MacosPartPlan> {
        let mut parts = Vec::new();

        if is_offered(scene.collection.offered_on) {
            match self.definition.collections.iter().find(|collection| collection.id == scene.collection.collection) {
                Some(collection) => parts.push(self.collection_part(&scene.collection, collection, actions)),
                None => self.unanswered(DeclaredRef::Part(scene.collection.id), "the collection it shows is not declared: declare it"),
            }
        }
        if let Some(location) = scene.location.filter(|part| is_offered(part.offered_on)) {
            // The outline shows all of the hierarchy, and where each thing is in it.
            parts.push(self.part(location.id, MacosPartRealisation::NotRealisedHere, self.rules.location));
        }
        if let Some(filter) = filter_of(scene) {
            let rules = &self.rules.filter;
            let collection = self.definition.collections.iter().find(|collection| collection.id == scene.collection.collection);
            let partly_shown = collection.filter(|collection| collection.shape == CollectionShape::Hierarchical).map(|collection| {
                let MacosPartlyShownRule { stands_for, in_the_column_of, text, rule } = &rules.partly_shown;
                self.record(DeclaredRef::Part(filter), rule);
                let column = collection.columns.iter().filter(|column| is_offered(column.offered_on)).find(|column| column.value == *in_the_column_of);
                MacosPartlyShownPlan { stands_for: *stands_for, column: column.map(|column| column.id), text: text.clone(), because: rule.because() }
            });
            let field = MacosPartRealisation::ToolbarSearchField {
                ignoring_case: rules.ignoring_case,
                partly_shown,
                nothing_found: rules.nothing_found.node.clone(),
                nothing_found_in_what_was_read: rules.nothing_found_in_what_was_read.node.clone(),
            };
            self.record(DeclaredRef::Part(filter), &rules.case);
            parts.push(self.part(filter, field, rules.rule));
        }
        if let Some(detail) = scene.detail.filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.detail_in_browser;
            let several_selected = (detail.describes_now(true) == DetailDescribes::TheSelection).then(|| wording::words(rule.several_selected));
            let inspector = MacosPartRealisation::Inspector { shown_at_first: rule.shown_at_first, several_selected };
            parts.push(self.part(detail.id, inspector, rule.rule));
        }
        for placeholder in scene.placeholders.iter().filter(|part| is_offered(part.offered_on)) {
            parts.push(self.placeholder(placeholder, start));
        }
        if let Some(unreadable) = scene.unreadable.filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.unreadable;
            let alert = MacosUnreadablePlan {
                heading: self.title(unreadable.heading),
                close: wording::words(rule.close),
                way_past: unreadable.way_past.inspect(|action| {
                    let rule = self.rules.way_past;
                    self.record(DeclaredRef::Action(*action), &rule);
                }),
                sheet_prevents_termination: rule.sheet_prevents_termination,
                incomplete: self.title(unreadable.incomplete),
            };
            parts.push(self.part(unreadable.id, MacosPartRealisation::Unreadable(alert), rule.rule));
        }
        if let Some(in_doubt) = scene.in_doubt.filter(|part| is_offered(part.offered_on)) {
            let line = MacosInDoubtPlan {
                described_in_more_than_one_way: wording::told(in_doubt.described_in_more_than_one_way),
                opened_though_damaged: wording::told(in_doubt.opened_though_damaged),
            };
            parts.push(self.part(in_doubt.id, MacosPartRealisation::InDoubt(line), self.rules.in_doubt));
        }
        for notice in scene.notices.iter().filter(|part| is_offered(part.offered_on)) {
            let line = MacosNoticePlan { shown_when: notice.shown_when.id(), message: wording::told(notice.message), button: notice.remedy };
            parts.push(self.part(notice.id, MacosPartRealisation::Notice(line), self.rules.notice));
        }
        for region in scene.hand_written.iter().filter(|part| is_offered(part.offered_on)) {
            parts.push(MacosPartPlan {
                part: region.id,
                realised_as: MacosPartRealisation::HandWritten,
                because: Because::Authored { reason: region.purpose },
            });
        }
        parts
    }

    /// Without a document there is no window for it to be in, unless an empty start
    /// makes one: an app with nothing to open begins with its window (0025
    /// "Amendments").
    fn placeholder(&mut self, placeholder: &PlaceholderPart, start: &MacosEmptyStartPlan) -> MacosPartPlan {
        let has_window = matches!(start.shows, MacosEmptyStart::Window(_));
        if placeholder.shown_when == PlaceholderCondition::NoDocument && !has_window {
            return self.part(placeholder.id, MacosPartRealisation::NotRealisedHere, self.rules.placeholder_without_window);
        }
        let symbol = self.symbol(DeclaredRef::Part(placeholder.id), placeholder.icon).unwrap_or_default();
        let page = MacosPlaceholderPlan {
            shown_when: placeholder.shown_when.into(),
            symbol: MacosSymbolName(Cow::Borrowed(symbol)),
            heading: self.title(placeholder.heading),
            explanation: placeholder.explanation.map(wording::told),
            button: placeholder.way_out,
        };
        self.part(placeholder.id, MacosPartRealisation::Placeholder(page), self.rules.placeholder)
    }

    fn part(&mut self, part: PartId, realised_as: MacosPartRealisation, rule: MacosRule) -> MacosPartPlan {
        self.record(DeclaredRef::Part(part), &rule);
        MacosPartPlan { part, realised_as, because: rule.because() }
    }

    fn collection_part(&mut self, part: &CollectionPart, collection: &CollectionDeclaration, actions: &[MacosActionPlan]) -> MacosPartPlan {
        let list = DeclaredRef::Part(part.id);
        let columns: Vec<_> =
            collection.columns.iter().filter(|column| is_offered(column.offered_on)).filter_map(|column| self.column(list, column)).collect();
        let empty = self.rules.empty;
        for rule in [empty.says_nothing, empty.not_all_was_read] {
            self.record(DeclaredRef::Part(part.id), &rule);
        }
        let table = MacosTablePlan {
            collection: collection.id,
            shows: match collection.shape {
                CollectionShape::Flat => MacosCollectionExtent::Flat,
                CollectionShape::Hierarchical => MacosCollectionExtent::Outline,
            },
            sort_offer: self.rules.sorting.offer,
            column_memory: self.column_memory(part, collection),
            columns: columns.into(),
            empty: MacosTableWithoutRowsPlan {
                document_is_empty: PlanTold::NotTold(empty.says_nothing.because()),
                folder_is_empty: PlanTold::NotTold(empty.says_nothing.because()),
                not_all_was_read: PlanTold::NotTold(empty.not_all_was_read.because()),
            },
            activation: part.activation,
            context_menu: self.context_menu(part, actions).into(),
        };
        self.part(part.id, MacosPartRealisation::Table(table), self.rules.collection)
    }

    /// `list` is the part the column is in: a column is no subject of its own.
    fn column(&mut self, list: DeclaredRef, column: &ColumnDeclaration) -> Option<MacosColumnPlan> {
        let Some(row) = self.rules.columns.iter().find(|row| row.standing == column.standing).copied() else {
            self.unanswered(list, "the table of columns has no row for how much one of its columns matters: restore the row");
            return None;
        };
        let by_value = self.rules.column_widths.iter().find(|width| width.value == column.value).map(|width| width.width);
        let Some(width) = row.takes_extra_width_from.or(by_value) else {
            self.unanswered(list, "the table of column widths has no row for what one of its columns holds: restore the row");
            return None;
        };
        // The width is all that is decided about a column that is simply shown.
        let is_plain = row.takes_extra_width_from.is_none() && row.initially_visible;
        let rule = if is_plain { self.rules.column_width } else { row.rule };
        self.record(list, &rule);
        Some(MacosColumnPlan {
            column: column.id,
            title: self.title(column.title),
            width,
            takes_extra_width: row.takes_extra_width_from.is_some(),
            shows_icon: row.shows_icon,
            initially_visible: row.initially_visible,
            because: rule.because(),
        })
    }

    /// Opening by itself, whether or not the definition names it among what is done to the
    /// selection; then the rest in the definition's order, then what destroys something.
    fn context_menu(&mut self, part: &CollectionPart, actions: &[MacosActionPlan]) -> Vec<MacosMenuItemPlan> {
        let (mut opening, mut middle, mut destroying) = (Vec::new(), Vec::new(), Vec::new());
        let listed = part.selection_actions.iter().map(|relevance| relevance.action);
        let unlisted = (!listed.clone().any(|id| id == part.activation)).then_some(part.activation);
        for id in unlisted.into_iter().chain(listed) {
            let Some(declared) = self.action(id) else { continue };
            let Some(planned) = actions.iter().find(|planned| planned.action == declared.id) else { continue };
            let (section, rule) = if declared.id == part.activation {
                (&mut opening, self.rules.context_activation_first)
            } else if self.is_destructive(declared) {
                (&mut destroying, self.rules.context_destructive_last)
            } else {
                (&mut middle, self.rules.context_by_relevance)
            };
            section.push(menu_item(planned, &rule));
            self.record(DeclaredRef::Action(declared.id), &rule);
        }
        let items = self.with_separators(vec![opening, middle, destroying]);
        if !items.is_empty() {
            let rule = self.rules.context_menu;
            self.record(DeclaredRef::Part(part.id), &rule);
        }
        items
    }

    fn is_destructive(&self, action: &ActionDeclaration) -> bool {
        self.performed(action).is_some_and(OperationDeclaration::is_destructive)
    }

    // ---- fact sheets ----------------------------------------------------------------------------

    fn fact_sheet_window(&mut self, scene: &FactSheetSceneDeclaration, actions: &[MacosActionPlan]) -> MacosWindowPlan {
        // A scene has no name of its own. If it is what the platform calls the properties of a thing, it is called as
        // the platform calls that; else what the command is called that brings it up, or after the document.
        let presenter = self.offered_actions().find(|action| action.effect == ActionEffect::Presents(Presentable::Scene(scene.id)));
        let is_info = presenter.is_some_and(|action| role_of(action) == Some(StandardActionRole::Properties));
        let (info, info_rule) = self.rules.info_window_title;
        if is_info {
            self.record(DeclaredRef::Scene(scene.id), &info_rule);
        }
        let title = is_info.then(|| wording::words(info)).or_else(|| presenter
            .and_then(|declared| actions.iter().find(|planned| planned.action == declared.id))
            .map(|planned| wording::without_ellipsis(&planned.label)))
            .or_else(|| self.definition.documents.iter().find(|kind| kind.id == scene.document).map(|kind| self.title(kind.noun.one)))
            .unwrap_or_else(|| wording::words(self.definition.identity.display_name));

        let rule = self.rules.fact_sheet_window;
        self.record(DeclaredRef::Scene(scene.id), &rule.rule);
        let parts = if is_offered(scene.detail.offered_on) {
            vec![self.part(scene.detail.id, MacosPartRealisation::FactGrid, self.rules.detail_in_fact_sheet)]
        } else {
            Vec::new()
        };
        MacosWindowPlan {
            scene: scene.id,
            kind: MacosWindowKind::Auxiliary { title },
            default_width: rule.width,
            default_height: rule.height,
            toolbar: None,
            parts: parts.into(),
            housing: None,
            because: rule.rule.because(),
        }
    }
}

/// Whether it has an inspector to show and hide.
pub(crate) fn has_inspector(window: &MacosWindowPlan) -> bool {
    window.parts.iter().any(|part| matches!(part.realised_as, MacosPartRealisation::Inspector { .. }))
}

/// A button for an action, if it has a symbol to be one with.
pub(crate) fn toolbar_item(planned: &MacosActionPlan, visibility_priority: MacosVisibilityPriority, because: Because) -> Option<MacosToolbarItemPlan> {
    Some(MacosToolbarItemPlan {
        identifier: MacosToolbarItemIdentifier::Own(Cow::Borrowed(planned.action.0)),
        control: MacosToolbarControl::Button(planned.action),
        label: wording::without_ellipsis(&planned.label),
        symbol: Some(planned.symbol.clone()?),
        visibility_priority,
        shown_when: MacosPlanCondition::Always,
        because,
    })
}
