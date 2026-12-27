//! Frames: their bands and parts.

use diogenes_plan::windows::{
    WindowsActionPlan, WindowsBandPlan, WindowsCaption, WindowsCollectionBandPlan, WindowsCollectionExtent, WindowsColumnPlan, WindowsCountWording,
    WindowsEmptyListPlan, WindowsListWithoutRowsPlan, WindowsFramePlan, WindowsGlyph, WindowsInDoubtPlan, WindowsInfoBarPlan, WindowsPartPlan, WindowsPartRealisation, WindowsPlaceholderButton, WindowsPlaceholderPlan, WindowsUnreadablePlan,
    WindowsWindowHousingPlan, WindowsScenePlan, WindowsStatusBandPlan,
};
use diogenes_plan::{Because, PlanLabel, PlanTold};
use diogenes_ui_hints::{CollectionShape, StandardActionRole};
use diogenes_ui_model::{
    ActionEffect, BrowserSceneDeclaration, CollectionDeclaration, CollectionPart, ColumnDeclaration, DeclaredRef, DetailDescribes, FactSheetSceneDeclaration, PartId,
    PlaceholderPart, Presentable, SceneDeclaration,
};

use super::{WindowsResolver, filter_of, is_offered, lists, role_of};
use crate::rules::WindowsRule;
use crate::wording;

impl<'a> WindowsResolver<'a> {
    pub(super) fn scenes(&mut self, actions: &[WindowsActionPlan]) -> Vec<WindowsScenePlan> {
        let mut scenes = Vec::new();
        for scene in self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())) {
            scenes.push(match scene {
                SceneDeclaration::Browser(browser) => self.browser_scene(browser, actions),
                SceneDeclaration::FactSheet(sheet) => self.fact_sheet_scene(sheet, actions),
            });
        }
        scenes
    }

    fn browser_scene(&mut self, scene: &'a BrowserSceneDeclaration, actions: &[WindowsActionPlan]) -> WindowsScenePlan {
        let subject = DeclaredRef::Scene(scene.id);
        let (frame, bands_rule) = (self.rules.browser_frame, self.rules.bands);
        self.record(subject, &frame.rule);
        self.record(subject, &bands_rule);

        let mut bands = vec![WindowsBandPlan::Commands(self.command_band(scene, actions))];
        if is_offered(scene.collection.offered_on) {
            match self.definition.collections.iter().find(|collection| collection.id == scene.collection.collection) {
                Some(collection) => {
                    bands.push(WindowsBandPlan::Collection(self.collection_band(&scene.collection, collection, actions)));
                    bands.push(WindowsBandPlan::Status(self.status_band(collection)));
                    self.record(subject, &self.rules.status.rule);
                }
                None => self.unanswered(DeclaredRef::Part(scene.collection.id), "the collection it shows is not declared: declare it"),
            }
        }

        WindowsScenePlan {
            scene: scene.id,
            caption: WindowsCaption::DocumentAndApplication,
            default_width: frame.width,
            default_height: frame.height,
            frame: WindowsFramePlan { bands: bands.into(), classic_menu_bar: self.classic_menu_bar(scene).into(), because: bands_rule.because() },
            parts: self.browser_parts(scene).into(),
            housing: self.housing(scene),
            because: frame.rule.because(),
        }
    }

    fn housing(&mut self, scene: &BrowserSceneDeclaration) -> Option<WindowsWindowHousingPlan> {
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
        Some(WindowsWindowHousingPlan { housing: row.housing, because: row.rule.because() })
    }

    // ---- bands --------------------------------------------------------------------------

    fn collection_band(&mut self, part: &CollectionPart, collection: &CollectionDeclaration, actions: &[WindowsActionPlan]) -> WindowsCollectionBandPlan {
        let list = DeclaredRef::Part(part.id);
        if collection.shape == CollectionShape::Hierarchical {
            self.record(list, &self.rules.hierarchy.rule);
        }
        let columns: Vec<_> =
            collection.columns.iter().filter(|column| is_offered(column.offered_on)).filter_map(|column| self.column(list, column)).collect();
        let (says, empty_rule) = self.rules.empty_folder;
        let unread_rule = self.rules.not_all_was_read;
        for rule in [empty_rule, unread_rule] {
            self.record(list, &rule);
        }
        let empty = || PlanTold::Told(WindowsEmptyListPlan { text: wording::platform_tells(says), because: empty_rule.because() });
        WindowsCollectionBandPlan {
            empty: WindowsListWithoutRowsPlan { document_is_empty: empty(), folder_is_empty: empty(), not_all_was_read: PlanTold::NotTold(unread_rule.because()) },
            part: part.id,
            collection: collection.id,
            shows: self.extent(collection),
            columns: columns.into(),
            activation: part.activation,
            context_flyout: self.context_flyout(part, actions),
            sort_offer: self.rules.sorting.offer,
            column_memory: self.column_memory(part, collection),
        }
    }

    fn extent(&self, collection: &CollectionDeclaration) -> WindowsCollectionExtent {
        match collection.shape {
            CollectionShape::Flat => WindowsCollectionExtent::Whole,
            CollectionShape::Hierarchical => self.rules.hierarchy.shows,
        }
    }

    /// `list` is the part the column is in: a column is no subject of its own.
    fn column(&mut self, list: DeclaredRef, column: &ColumnDeclaration) -> Option<WindowsColumnPlan> {
        let Some(row) = self.rules.columns.iter().find(|row| row.standing == column.standing).copied() else {
            self.unanswered(list, "the table of columns has no row for how much one of its columns matters: restore the row");
            return None;
        };
        let by_value = self.rules.column_widths.iter().find(|width| width.value == column.value).map(|width| width.width);
        let Some(width) = row.width.or(by_value) else {
            self.unanswered(list, "the table of column widths has no row for what one of its columns holds: restore the row");
            return None;
        };
        // The width is all that is decided about a column that is simply shown.
        let is_plain = row.width.is_none() && row.initially_visible;
        let rule = if is_plain { self.rules.column_width } else { row.rule };
        self.record(list, &rule);
        Some(WindowsColumnPlan {
            column: column.id,
            title: self.label(column.title),
            width,
            shows_icon: row.shows_icon,
            initially_visible: row.initially_visible,
            because: rule.because(),
        })
    }

    fn status_band(&self, collection: &CollectionDeclaration) -> WindowsStatusBandPlan {
        let row = self.rules.status;
        let counted = |(one, other): (&'static str, &'static str)| WindowsCountWording { one: wording::words(one), other: wording::words(other) };
        WindowsStatusBandPlan {
            items: counted(row.items),
            selected: counted(row.selected),
            selected_total: collection.columns.iter().find(|column| column.summable && is_offered(column.offered_on)).map(|column| column.id),
            because: row.rule.because(),
        }
    }

    // ---- parts --------------------------------------------------------------------------

    fn browser_parts(&mut self, scene: &'a BrowserSceneDeclaration) -> Vec<WindowsPartPlan> {
        let mut parts = Vec::new();
        let collection = self.definition.collections.iter().find(|collection| collection.id == scene.collection.collection);

        if is_offered(scene.collection.offered_on) && collection.is_some() {
            parts.push(self.part(scene.collection.id, WindowsPartRealisation::CollectionBand, self.rules.collection));
        }
        if let Some(location) = scene.location.filter(|part| is_offered(part.offered_on)) {
            // With nothing to go into there is nowhere else to be.
            let goes_into_folders = collection.is_some_and(|collection| self.extent(collection) == WindowsCollectionExtent::OneFolder);
            let realised_as = if goes_into_folders { WindowsPartRealisation::BreadcrumbBar } else { WindowsPartRealisation::NotRealisedHere };
            parts.push(self.part(location.id, realised_as, self.rules.location));
        }
        if let Some(filter) = filter_of(scene) {
            let items = collection.map(|collection| diogenes_plan::render_label(&self.label(collection.item.many), self.definition.phrases));
            let placeholder = wording::words(format!("Search {}", items.unwrap_or_default()));
            let rule = self.rules.filter;
            let nothing_found = |(says, rule): (&'static str, WindowsRule)| WindowsEmptyListPlan { text: wording::platform_tells(says), because: rule.because() };
            self.record(DeclaredRef::Part(filter), &rule.case);
            let search_box = WindowsPartRealisation::SearchBox {
                placeholder,
                ignoring_case: rule.ignoring_case,
                nothing_found: nothing_found(rule.nothing_found),
                nothing_found_in_what_was_read: PlanTold::Told(nothing_found(rule.nothing_found_in_what_was_read)),
            };
            parts.push(self.part(filter, search_box, rule.rule));
        }
        if let Some(detail) = scene.detail.filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.detail_in_browser;
            let pane = WindowsPartRealisation::DetailsPane {
                shown_at_first: rule.shown_at_first,
                several_selected: (detail.describes_now(true) == DetailDescribes::TheSelection).then(|| wording::words(rule.several_selected)),
                shown_when: rule.shown_when,
            };
            parts.push(self.part(detail.id, pane, rule.rule));
        }
        for placeholder in scene.placeholders.iter().filter(|part| is_offered(part.offered_on)) {
            parts.push(self.placeholder(placeholder));
        }
        if let Some(unreadable) = scene.unreadable.filter(|part| is_offered(part.offered_on)) {
            let bar = WindowsUnreadablePlan {
                heading: self.label(unreadable.heading),
                button: unreadable.way_out,
                way_past: unreadable.way_past.inspect(|action| {
                    let rule = self.rules.way_past;
                    self.record(DeclaredRef::Action(*action), &rule);
                }),
                incomplete: self.label(unreadable.incomplete),
            };
            parts.push(self.part(unreadable.id, WindowsPartRealisation::Unreadable(bar), self.rules.unreadable));
        }
        if let Some(in_doubt) = scene.in_doubt.filter(|part| is_offered(part.offered_on)) {
            let bar = WindowsInDoubtPlan {
                described_in_more_than_one_way: wording::told(in_doubt.described_in_more_than_one_way),
                opened_though_damaged: wording::told(in_doubt.opened_though_damaged),
            };
            parts.push(self.part(in_doubt.id, WindowsPartRealisation::InDoubt(bar), self.rules.in_doubt));
        }
        for notice in scene.notices.iter().filter(|part| is_offered(part.offered_on)) {
            let rule = self.rules.notice;
            let bar = WindowsInfoBarPlan {
                shown_when: notice.shown_when.id(),
                severity: rule.severity,
                message: wording::told(notice.message),
                closable: rule.closable,
                button: notice.remedy,
            };
            parts.push(self.part(notice.id, WindowsPartRealisation::InfoBar(bar), rule.rule));
        }
        for region in scene.hand_written.iter().filter(|part| is_offered(part.offered_on)) {
            parts.push(WindowsPartPlan {
                part: region.id,
                realised_as: WindowsPartRealisation::HandWritten,
                because: Because::Authored { reason: region.purpose },
            });
        }
        parts
    }

    fn placeholder(&mut self, placeholder: &PlaceholderPart) -> WindowsPartPlan {
        let glyph = self.glyph(DeclaredRef::Part(placeholder.id), placeholder.icon).unwrap_or(' ');
        let button = placeholder.way_out.map(|action| {
            let rule = self.rules.placeholder_way_out;
            self.record(DeclaredRef::Action(action), &rule);
            WindowsPlaceholderButton { action, accent: true, because: rule.because() }
        });
        let page = WindowsPlaceholderPlan {
            shown_when: placeholder.shown_when.into(),
            glyph: WindowsGlyph(glyph),
            heading: self.label(placeholder.heading),
            explanation: placeholder.explanation.map(wording::told),
            button,
        };
        self.part(placeholder.id, WindowsPartRealisation::Placeholder(page), self.rules.placeholder)
    }

    fn part(&mut self, part: PartId, realised_as: WindowsPartRealisation, rule: WindowsRule) -> WindowsPartPlan {
        self.record(DeclaredRef::Part(part), &rule);
        WindowsPartPlan { part, realised_as, because: rule.because() }
    }

    // ---- fact sheets ----------------------------------------------------------------------------

    fn fact_sheet_scene(&mut self, scene: &FactSheetSceneDeclaration, actions: &[WindowsActionPlan]) -> WindowsScenePlan {
        // Its frame has no commands but its Close button. What it lists has to be in
        // another frame as well.
        for relevance in scene.actions {
            let Some(declared) = self.action(relevance.action) else { continue };
            let is_elsewhere = lists(self.definition.app_actions, declared.id)
                || self.browsers().any(|browser| lists(browser.actions, declared.id) || lists(browser.collection.selection_actions, declared.id));
            if role_of(declared) != Some(StandardActionRole::Close) && !is_elsewhere {
                self.unanswered(
                    DeclaredRef::Action(declared.id),
                    "it is relevant only in a fact sheet scene, whose frame on Windows has no commands: \
                     list it in the browser scene as well, or withhold it here",
                );
            }
        }

        // A scene has no name of its own. If it is what the platform calls the properties of a thing, it is called as
        // the platform calls that; else what the command is called that brings it up, or after the document.
        let presenter = self.offered_actions().find(|action| action.effect == ActionEffect::Presents(Presentable::Scene(scene.id)));
        let is_properties = presenter.is_some_and(|action| role_of(action) == Some(StandardActionRole::Properties));
        let (caption, caption_rule) = self.rules.properties_caption;
        if is_properties {
            self.record(DeclaredRef::Scene(scene.id), &caption_rule);
        }
        let title: PlanLabel = is_properties.then(|| wording::words(caption)).or_else(|| presenter
            .and_then(|declared| actions.iter().find(|planned| planned.placed.action == declared.id))
            .map(|planned| wording::without_ellipsis(&planned.label)))
            .or_else(|| self.definition.documents.iter().find(|kind| kind.id == scene.document).map(|kind| self.noun(kind.noun.one)))
            .unwrap_or_else(|| wording::words(self.definition.identity.display_name));

        let rule = self.rules.fact_sheet_frame;
        self.record(DeclaredRef::Scene(scene.id), &rule.rule);
        let parts = if is_offered(scene.detail.offered_on) {
            vec![self.part(scene.detail.id, WindowsPartRealisation::FactRows, self.rules.detail_in_fact_sheet)]
        } else {
            Vec::new()
        };
        WindowsScenePlan {
            scene: scene.id,
            caption: WindowsCaption::Fixed(title),
            default_width: rule.width,
            default_height: rule.height,
            frame: WindowsFramePlan {
                bands: vec![WindowsBandPlan::WholeClient].into(),
                classic_menu_bar: Vec::new().into(),
                because: rule.rule.because(),
            },
            parts: parts.into(),
            housing: None,
            because: rule.rule.because(),
        }
    }
}
