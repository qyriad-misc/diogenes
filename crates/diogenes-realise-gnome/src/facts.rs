//! What is known of a document, or of what is selected in it: the rows, and the two places that have them. A pane beside the list
//! (`GnomePartRealisation::UtilityPane`), and a dialog (`PropertyRows`), from one function (0025 item 5).
//!
//! The store works facts out for as long as somebody looks, on a thread of its own. Whoever shows them here says so when it comes into view and when
//! it goes (`Intent::FactsWatched`), and shows what the store has got so far.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeFactRowPlan, GnomePartRealisation, GnomePlanCondition, GnomeWindowPlan, GnomeWindowTitle};
use diogenes_plan::{PlanArgument, PlanLabel};
use diogenes_store::{DocumentId, Intent, StoreHandle, StoreTurn, StoreView, StoredCellValue, fit_for_a_tooltip};
use diogenes_ui_model::{CollectionId, FactId, PartId};
use gtk::{gio, glib};

use crate::collection::GnomeCellFormat;
use crate::job::count;
use crate::setting_storage::GnomeWindowMemory;
use crate::shell::GnomeShell;
use crate::width::GnomeWindowWidth;
use crate::wording::{GnomeWording, fill, name_of};

/// Rows of a name and a value, in the order of the plan. One without a value is not there.
#[derive(Debug)]
struct GnomeFactRows {
    group: adw::PreferencesGroup,
    rows: Vec<GnomeFactRow>,
}

#[derive(Debug)]
struct GnomeFactRow {
    fact: FactId,
    row: adw::ActionRow,
    /// As `GnomeFactRowPlan` has it.
    without_its_middle_if_longer_than_a_tooltip: bool,
}

impl GnomeFactRows {
    /// Both places have theirs from here.
    fn new(planned: &[GnomeFactRowPlan], wording: GnomeWording) -> Self {
        let group = adw::PreferencesGroup::new();
        let row = |planned: &GnomeFactRowPlan| {
            // Not markup: a value may be a name from an archive.
            let row = adw::ActionRow::builder().title(wording.plain(&planned.title)).use_markup(false).subtitle_selectable(true).css_classes(["property"]).visible(false).build();
            group.add(&row);
            GnomeFactRow { fact: planned.fact, row, without_its_middle_if_longer_than_a_tooltip: planned.without_its_middle_if_longer_than_a_tooltip }
        };
        let rows = planned.iter().map(row).collect();
        Self { group, rows }
    }

    fn show(&self, facts: &[(FactId, StoredCellValue)]) {
        let format = GnomeCellFormat::of_the_desktop();
        for GnomeFactRow { fact, row, without_its_middle_if_longer_than_a_tooltip } in &self.rows {
            let text = facts.iter().find(|(known, _)| known == fact).map(|(_, value)| format.text(value.as_cell())).unwrap_or_default();
            let text = if *without_its_middle_if_longer_than_a_tooltip { fit_for_a_tooltip(&text) } else { text.as_str().into() };
            row.set_visible(!text.is_empty());
            row.set_subtitle(&text);
        }
    }

    fn is_headed(&self, heading: &str) {
        self.group.set_title(&glib::markup_escape_text(heading));
    }
}

/// `watched`: whether a part shows facts of `document` from now on.
fn watch(store: &StoreHandle, document: DocumentId, part: PartId, watched: bool) {
    // What was known of a document that has closed has gone with it.
    if store.with(|store| store.view().location(document).is_some()) {
        store.dispatch(Intent::FactsWatched { document, part, watched });
    }
}

// ---- the pane ------------------------------------------------------------------

/// An `AdwOverlaySplitView` with what the window shows in it, and the facts at its end.
///
/// Whether it is there is the window's, and no other window follows, as in Files. A new one begins as the last was left (0025 item 4.4 and Deferred 2).
#[derive(Debug)]
pub(crate) struct GnomeFactsPane {
    pub(crate) split: adw::OverlaySplitView,
    rows: GnomeFactRows,
    several_selected: Option<String>,
    /// Whose selection it tells of.
    collection: Option<CollectionId>,
    /// How many are selected, as the heading says it.
    headed: Cell<Option<u64>>,
    state: Rc<GnomePaneState>,
}

#[derive(Debug)]
struct GnomePaneState {
    part: PartId,
    store: StoreHandle,
    memory: GnomeWindowMemory,
    action: Option<gio::SimpleAction>,
    document: Cell<Option<DocumentId>>,
    /// Whether it is to be there where it has room beside the list.
    is_wanted: Cell<bool>,
    /// It is being put as it should be, and nobody has asked for it.
    is_arranged: Cell<bool>,
    /// Of what the store is working out facts for it.
    watched: Cell<Option<DocumentId>>,
    /// Its rows show something else than the store has now.
    is_stale: Cell<bool>,
}

impl GnomeFactsPane {
    /// `None`: the plan has none. `action` is its command.
    pub(crate) fn new(plan: &GnomeWindowPlan, wording: GnomeWording, store: &StoreHandle, memory: &GnomeWindowMemory, collection: Option<CollectionId>, action: Option<gio::SimpleAction>, width: &GnomeWindowWidth) -> Option<Self> {
        let (part, rows, shown_at_first, several_selected, beside) = plan.parts.iter().find_map(|part| match &part.realised_as {
            GnomePartRealisation::UtilityPane { rows, shown_at_first, remembered_as: _, several_selected, beside_content_when } => Some((part.part, rows, *shown_at_first, several_selected, *beside_content_when)),
            _ => None,
        })?;
        let rows = GnomeFactRows::new(rows, wording);
        rows.group.set_margin_top(12);
        rows.group.set_margin_bottom(12);
        rows.group.set_margin_start(12);
        rows.group.set_margin_end(12);
        let scrolled = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).child(&rows.group).build();
        // Pinned, which is to say that libadwaita does not show it by itself whenever there is room again.
        let split = adw::OverlaySplitView::builder().sidebar(&scrolled).sidebar_position(gtk::PackType::End).pin_sidebar(true).show_sidebar(false).build();
        if let Some(action) = &action {
            action.set_enabled(false);
        }
        let state = Rc::new(GnomePaneState {
            part,
            store: store.clone(),
            is_wanted: Cell::new(memory.pane_is_shown().unwrap_or(shown_at_first)),
            memory: memory.clone(),
            action,
            document: Cell::new(None),
            is_arranged: Cell::new(false),
            watched: Cell::new(None),
            is_stale: Cell::new(false),
        });

        // Whoever shows or hides it, a key, a swipe, Escape or a click beside it, this is where it is heard of.
        let heard = Rc::clone(&state);
        split.connect_show_sidebar_notify(move |split| heard.is_shown_or_hidden(split));
        let (arranged, weak) = (Rc::clone(&state), split.downgrade());
        width.follow(move |width| {
            if let Some(split) = weak.upgrade() {
                arranged.arrange(&split, Some(!width.holds(beside)));
            }
        });
        Some(Self { split, rows, several_selected: several_selected.as_ref().map(|heading| wording.plain(heading)), collection, headed: Cell::new(None), state })
    }

    /// `GnomeCatalogAction::ToggleUtilityPane`.
    pub(crate) fn toggle(&self) {
        if self.state.document.get().is_some() {
            self.split.set_show_sidebar(!self.split.shows_sidebar());
        }
    }

    /// The window has another document. The one before is not in the store any more.
    pub(crate) fn take_document(&self, document: DocumentId) {
        self.state.document.set(Some(document));
        self.state.watched.set(None);
        self.state.is_stale.set(true);
        if let Some(action) = &self.state.action {
            action.set_enabled(true);
        }
        self.state.arrange(&self.split, None);
        self.state.watch_what_is_seen(&self.split);
    }

    pub(crate) fn show(&self, view: StoreView<'_>, turn: &StoreTurn) {
        let Some(document) = self.state.watched.get() else { return };
        if self.state.is_stale.take() || turn.facts_changed.contains(&(document, self.state.part)) {
            self.rows.show(view.facts(document, self.state.part).unwrap_or_default());
        }
        let selected = self.collection.map_or(0, |collection| view.selection_summary(document, collection).rows);
        if self.headed.replace(Some(selected)) != Some(selected) {
            let heading = self.several_selected.as_ref().filter(|_| selected > 1).map(|heading| how_many_are_selected(heading, selected));
            self.rows.is_headed(&heading.unwrap_or_default());
        }
    }
}

impl GnomePaneState {
    /// Puts it as it should be. Over the list it is only when somebody asks for it there, so it goes when the window becomes narrow, and
    /// comes back with the room.
    fn arrange(&self, split: &adw::OverlaySplitView, collapsed: Option<bool>) {
        self.is_arranged.set(true);
        let was_collapsed = split.is_collapsed();
        let collapsed = collapsed.unwrap_or(was_collapsed);
        let is_over_the_list = collapsed && was_collapsed && split.shows_sidebar();
        split.set_collapsed(collapsed);
        split.set_show_sidebar(self.document.get().is_some() && if collapsed { is_over_the_list } else { self.is_wanted.get() });
        self.is_arranged.set(false);
    }

    fn is_shown_or_hidden(&self, split: &adw::OverlaySplitView) {
        let is_shown = split.shows_sidebar();
        if let Some(action) = &self.action {
            action.set_state(&is_shown.to_variant());
        }
        if !self.is_arranged.get() && !split.is_collapsed() {
            self.is_wanted.set(is_shown);
            self.memory.remember_pane(is_shown);
        }
        self.watch_what_is_seen(split);
    }

    /// Has the store work facts out, or stop.
    fn watch_what_is_seen(&self, split: &adw::OverlaySplitView) {
        let seen = self.document.get().filter(|_| split.shows_sidebar());
        let before = self.watched.replace(seen);
        if before == seen {
            return;
        }
        self.is_stale.set(true);
        if let Some(before) = before {
            watch(&self.store, before, self.part, false);
        }
        if let Some(seen) = seen {
            watch(&self.store, seen, self.part, true);
        }
    }
}

/// All that a pane waits for in the width of its window.
pub(crate) fn pane_conditions(plan: &GnomeWindowPlan) -> impl Iterator<Item = GnomePlanCondition> + '_ {
    plan.parts.iter().filter_map(|part| match &part.realised_as {
        GnomePartRealisation::UtilityPane { beside_content_when, .. } => Some(*beside_content_when),
        _ => None,
    })
}

// ---- the dialog ----------------------------------------------------------------

/// The dialogs that show the facts of a document, while they are open: one on a window.
///
/// As in the shell, no cell is borrowed while GTK is called.
#[derive(Debug, Default)]
pub(crate) struct GnomeFactDialogs {
    open: Rc<RefCell<Vec<Rc<GnomeFactDialog>>>>,
}

#[derive(Debug)]
struct GnomeFactDialog {
    dialog: adw::Dialog,
    rows: GnomeFactRows,
    window: adw::ApplicationWindow,
    document: DocumentId,
    part: PartId,
}

impl GnomeFactDialogs {
    /// `GnomeActionEffect::PresentWindow` of a fact sheet: a `GnomeWindowPlan` that is a dialog.
    pub(crate) fn present(&self, shell: &GnomeShell, plan: &'static GnomeWindowPlan, document: DocumentId) {
        // It may have closed since it was asked for.
        let Some(window) = shell.window_of(document) else { return };
        let sheet = plan.parts.iter().find_map(|part| if let GnomePartRealisation::PropertyRows { rows } = &part.realised_as { Some((part.part, rows)) } else { None });
        let Some((part, rows)) = sheet else {
            glib::g_critical!("diogenes", "the plan has no rows for the scene `{}`; it is not shown. This is a mistake in the resolver.", plan.scene.0);
            return;
        };
        let already = self.open.borrow().iter().find(|open| open.document == document && open.part == part).map(|open| open.dialog.clone());
        if let Some(dialog) = already {
            dialog.grab_focus();
            return;
        }

        let rows = GnomeFactRows::new(rows, shell.wording);
        let page = adw::PreferencesPage::new();
        page.add(&rows.group);
        let content = adw::ToolbarView::builder().content(&page).build();
        let (title, subtitle) = match &plan.header_bar.title {
            GnomeWindowTitle::Fixed(title) => (shell.wording.plain(title), String::new()),
            GnomeWindowTitle::OverTheDocument { title, subtitle } => {
                let name = shell.store.with(|store| store.view().location(document).and_then(name_of));
                let subtitle = name.map(|name| about_which_document(subtitle, shell.wording, &name));
                (shell.wording.plain(title), subtitle.unwrap_or_default())
            }
            GnomeWindowTitle::DocumentElseApplication => (window.title().unwrap_or_default().into(), String::new()),
        };
        content.add_top_bar(&adw::HeaderBar::builder().title_widget(&adw::WindowTitle::new(&title, &subtitle)).build());
        let size = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
        let dialog = adw::Dialog::builder().title(title).child(&content).content_width(size(plan.default_width)).content_height(size(plan.default_height)).build();

        let (open, store) = (Rc::downgrade(&self.open), shell.store.clone());
        dialog.connect_closed(move |closed| {
            let Some(open) = open.upgrade() else { return };
            let gone: Vec<_> = open.borrow_mut().extract_if(.., |open| open.dialog == *closed).collect();
            for gone in gone {
                watch(&store, gone.document, gone.part, false);
            }
        });
        self.open.borrow_mut().push(Rc::new(GnomeFactDialog { dialog: dialog.clone(), rows, window: window.clone(), document, part }));
        watch(&shell.store, document, part, true);
        dialog.present(Some(&window));
    }

    pub(crate) fn apply(&self, view: StoreView<'_>, turn: &StoreTurn) {
        let open = self.open.borrow().clone();
        for open in open {
            if view.location(open.document).is_none() {
                // Its window has another one now.
                open.dialog.force_close();
            } else if turn.facts_changed.contains(&(open.document, open.part)) {
                open.rows.show(view.facts(open.document, open.part).unwrap_or_default());
            }
        }
    }

    /// `window` is about to go, and what is on it with it.
    pub(crate) fn leave(&self, window: &adw::ApplicationWindow) {
        let gone: Vec<_> = self.open.borrow_mut().extract_if(.., |open| open.window == *window).collect();
        drop(gone);
    }
}

fn how_many_are_selected(heading: &str, selected: u64) -> String {
    fill(heading, &[(PlanArgument::Count, &count(selected))])
}

fn about_which_document(subtitle: &PlanLabel, wording: GnomeWording, name: &str) -> String {
    fill(&wording.plain(subtitle), &[(PlanArgument::Document, name)])
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diogenes_store::testing::{CountingWaker, RecordingApplication, RecordingExecutor, RecordingSettingStorage, SYNTHETIC_APP};
    use diogenes_store::{AppState, DocumentLocation, RequestOrigin, Store, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning};
    use diogenes_ui_model::Platform;

    use super::*;
    use crate::toy_plans::ids::{FACT_CURATOR, FACT_TOTAL_SIZE};
    use crate::toy_plans::written::GNOME_PLAN as PLAN;

    const WORDING: GnomeWording = GnomeWording { phrases: &[], messages: &[] };

    fn store_with_a_document() -> (StoreHandle, DocumentId) {
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)), application: RecordingApplication::default() };
        let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
        let store = StoreHandle::new(Store::new(state, Box::new(RecordingExecutor::default()), Box::new(RecordingSettingStorage::default()), inbox, StoreTuning::default()));
        store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File("/a.zip".into())], origin: RequestOrigin::FileManager, beside: None });
        let document = store.with(|store| store.view().documents().next()).unwrap();
        (store, document)
    }

    /// A pane in a window without a document, and the width of that.
    fn pane(store: &StoreHandle, memory: &GnomeWindowMemory) -> (GnomeFactsPane, GnomeWindowWidth) {
        let plan = &PLAN.windows[0];
        let width = GnomeWindowWidth::of(&adw::ApplicationWindow::builder().build(), pane_conditions(plan));
        let action = gio::SimpleAction::new_stateful("side-pane", None, &false.to_variant());
        (GnomeFactsPane::new(plan, WORDING, store, memory, None, Some(action), &width).expect("the toy has one"), width)
    }

    fn is_ticked(pane: &GnomeFactsPane) -> bool {
        pane.state.action.as_ref().unwrap().state().unwrap().get().unwrap()
    }

    #[gtk::test]
    fn a_pane_is_there_when_it_is_asked_for_and_a_new_window_has_it_too() {
        let (store, document) = store_with_a_document();
        let memory = GnomeWindowMemory::default();
        let (first, _) = pane(&store, &memory);
        first.toggle();
        assert!(!first.split.shows_sidebar(), "of no document there is nothing to say");
        first.take_document(document);
        assert_eq!((first.split.shows_sidebar(), is_ticked(&first), first.state.watched.get()), (false, false, None));

        first.toggle();
        assert_eq!((first.split.shows_sidebar(), is_ticked(&first), first.state.watched.get()), (true, true, Some(document)));
        let (second, _) = pane(&store, &memory);
        assert!(!second.split.shows_sidebar());
        second.take_document(document);
        assert!(second.split.shows_sidebar());

        second.toggle();
        assert_eq!((second.state.watched.get(), first.split.shows_sidebar()), (None, true), "each window has its own");
        assert_eq!(memory.pane_is_shown(), Some(false), "as the last was left");
    }

    /// Whoever drags a window's edge has not asked for the list to be covered, nor for the pane to go for good.
    #[gtk::test]
    fn in_a_narrow_window_a_pane_goes_and_comes_back_with_the_room() {
        const NARROW: Option<u32> = Some(700);
        let (store, document) = store_with_a_document();
        let memory = GnomeWindowMemory::default();
        let (pane, width) = pane(&store, &memory);
        pane.take_document(document);
        pane.toggle();
        width.pretend(NARROW);
        assert_eq!((pane.split.is_collapsed(), pane.split.shows_sidebar(), pane.state.watched.get()), (true, false, None));
        assert_eq!(memory.pane_is_shown(), Some(true));

        pane.toggle();
        assert!(pane.split.shows_sidebar(), "over the list, since somebody asks");
        // Another width that something else waits for.
        width.pretend(Some(550));
        assert!(pane.split.shows_sidebar());
        pane.toggle();
        assert_eq!(memory.pane_is_shown(), Some(true), "what is done over the list says nothing of the next window");
        width.pretend(None);
        assert_eq!((pane.split.is_collapsed(), pane.split.shows_sidebar(), is_ticked(&pane)), (false, true, true));
    }

    #[gtk::test]
    fn a_fact_that_is_not_known_has_no_row_and_a_name_is_no_markup() {
        let rows = GnomeFactRows::new(
            PLAN.windows.iter().flat_map(|window| window.parts.iter()).find_map(|part| if let GnomePartRealisation::PropertyRows { rows } = &part.realised_as { Some(rows) } else { None }).unwrap(),
            WORDING,
        );
        let shown = || rows.rows.iter().filter(|row| row.row.get_visible()).map(|row| (row.fact, row.row.subtitle().unwrap().to_string())).collect::<Vec<_>>();
        assert_eq!(shown(), []);
        rows.show(&[(FACT_CURATOR, StoredCellValue::Text("<b>A & B".to_owned())), (FACT_TOTAL_SIZE, StoredCellValue::ByteCount(12))]);
        assert_eq!(shown(), [(FACT_CURATOR, "<b>A & B".to_owned()), (FACT_TOTAL_SIZE, "12 bytes".to_owned())]);
        assert!(!rows.rows[0].row.uses_markup());
        rows.show(&[(FACT_TOTAL_SIZE, StoredCellValue::ByteCount(12)), (FACT_CURATOR, StoredCellValue::Text(String::new()))]);
        assert_eq!(shown().len(), 1);
    }

    /// GTK looked for the lines of one with 65,000 letters for minutes, and nothing else went on. Whatever a disk can hold is there whole, spelled out too.
    #[gtk::test]
    fn a_value_that_is_longer_than_any_tooltip_has_lost_its_middle() {
        let planned = |without_its_middle_if_longer_than_a_tooltip| [GnomeFactRowPlan { fact: FACT_CURATOR, title: PlanLabel::platform("Curator"), without_its_middle_if_longer_than_a_tooltip }];
        let shown = |rows: &GnomeFactRows, text: &str| {
            rows.show(&[(FACT_CURATOR, StoredCellValue::Text(text.to_owned()))]);
            rows.rows[0].row.subtitle().unwrap().to_string()
        };
        let rows = GnomeFactRows::new(&planned(true), WORDING);
        let endless = format!("{}.exe", "b".repeat(65_000));
        let short = shown(&rows, &endless);
        assert!(short.chars().count() <= 2048 && short.starts_with("bb") && short.contains("b…b") && short.ends_with("b.exe"), "{} letters", short.chars().count());
        for whole in ["b".repeat(255), "⟨U+200F⟩".repeat(255)] {
            assert_eq!(shown(&rows, &whole), whole);
        }
        assert_eq!(shown(&GnomeFactRows::new(&planned(false), WORDING), &endless), endless, "an app that would rather wait says so in its plan");
    }

    /// 0065 section 4.
    #[test]
    fn whatever_the_headings_of_facts_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;
        use crate::wording::in_slots::{assert_filled, label_of};

        assert_filled(&Slot::SEVERAL_SELECTED, &how_many_are_selected(&Slot::SEVERAL_SELECTED.text_with_all(), 2));
        let slot = Slot::GNOME_SUBTITLE_OF_A_DOCUMENTS_FACTS;
        assert_filled(&slot, &about_which_document(&label_of(&slot), WORDING, "a.zip"));
    }
}
