//! Between the store's turns and GTK's view.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use diogenes_plan::gnome::{GnomeActivationGesture, GnomeCollectionExtent, GnomeColumnViewPlan, GnomeFoundRowsPlan, GnomeListTab, GnomeRowInDoubtPlan, GnomeSelectionIdiom, GnomeSpelledNamePlan};
use diogenes_plan::render_message;
use diogenes_store::{
    ActionContext, CollectionChange, CollectionSelection, CollectionTransition, DocumentId, EntryId, Intent, SelectionMadeBy, SnapshotRow, Store, StoreHandle, StoreTurn,
};
use diogenes_ui_model::{ActionId, CollectionDeclaration, ColumnId, MessageDeclaration, PhraseDeclaration};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::cell::{GnomeCollectionCell, GnomeDoubtMark};
use super::arrangement::GnomeListColumns;
use super::columns::{append_columns, header_sort, row_factory, show_sort};
use super::found::{GnomeFoundHeadingWords, GnomeFoundHeadings, with_the_border};
use super::format::{CLOCK_FORMAT_KEY, desktop_interface_settings, knows_content_types};
use super::spelled::GnomeSpelledNameWords;
use super::model::{GnomeCollectionSource, GnomeShownFolder};
use super::{GnomeCellFormat, GnomeClockFormat, GnomeCollectionModel};
use crate::wording::name_of;

/// Above this many inserted rows, a splice that also removes some is replayed in two signals
/// (0020 item 4).
///
/// If a row that GTK keeps track of is among the removed, it asks for every inserted one in
/// search of it, at 0.63 µs each; to empty the list and fill it costs some 65 ms, whatever its
/// length (docs/research/gnome.md §8). The two are equal at about this number. Below it one signal
/// is cheaper, and it keeps the widgets and the focus.
pub const LONGEST_SPLICE_IN_ONE_SIGNAL: u32 = 100_000;

/// About as many rows as GTK has widgets for, in view and around that (docs/research/gnome.md §8).
const ROWS_KEPT_READY: u32 = 200;

/// What an adapter is made from.
#[derive(Debug)]
pub struct GnomeCollectionAdapterParts<'a> {
    /// The store.
    pub store: StoreHandle,
    /// The document whose collection it is.
    pub document: DocumentId,
    /// The collection, as declared.
    pub declaration: &'static CollectionDeclaration,
    /// The view, as planned.
    pub plan: &'a GnomeColumnViewPlan,
    /// The words the plan's labels name: `AppDefinition::phrases`.
    pub phrases: &'a [PhraseDeclaration],
    /// How a row says that it is in doubt: `GnomePlan::row_in_doubt`.
    pub row_in_doubt: &'a GnomeRowInDoubtPlan,
    /// How a row says what is hidden in its name: `GnomePlan::spelled_name`.
    pub spelled_name: &'a GnomeSpelledNamePlan,
    /// What a search shows in place of a folder's rows: `GnomePartRealisation::SearchBar::found`. `None`: nothing searches this list.
    pub found: Option<&'a GnomeFoundRowsPlan>,
    /// The words that messages may name: `AppDefinition::messages`.
    pub messages: &'a [MessageDeclaration],
}

/// Shows one collection of one document in a `GtkColumnView`, and is the only thing
/// that makes its model signal (0003 D9; 0010 D4).
///
/// What it does with a transition, in the order it does it:
///
/// | Change | Signals |
/// |---|---|
/// | another folder than before, or from a folder's rows to what a search found, or back | as `Rebuilt`, whatever the change claims |
/// | `CellsChanged` | `values-changed` of the row objects concerned |
/// | `Spliced` | one `items-changed`, of this folder's splice if it has one; as `Rebuilt` if that puts more than [`LONGEST_SPLICE_IN_ONE_SIGNAL`] rows in the place of others, or if another text finds other rows than fit into the window |
/// | `Permuted`, `Rebuilt` | `items-changed` to empty, then `items-changed` to full; then focus and scroll position are restored |
///
/// The place that is restored is one that a person has chosen: a row that they have selected, or one that they moved the
/// focus to; not one that a search has selected by itself. A list that nobody has touched shows its beginning, whatever comes there, also while rows are added; and so does what a search found, with
/// each letter that changes it.
///
/// Then `selection-changed` over every row, because nothing is claimed of the selection. That costs
/// what the rows with a widget cost.
#[derive(Debug)]
pub struct GnomeCollectionAdapter {
    state: Rc<GnomeAdapterState>,
    widget: gtk::ScrolledWindow,
    columns: Rc<GnomeListColumns>,
    /// Kept for its signal.
    _desktop: Option<gio::Settings>,
}

/// What the view's handlers need. They hold it weakly: it holds the view.
#[derive(Debug)]
struct GnomeAdapterState {
    source: GnomeCollectionSource,
    declaration: &'static CollectionDeclaration,
    /// The column that a row is known by.
    named_by: ColumnId,
    /// What stands over the two parts of what a search found, and as it reads now.
    heading_words: Option<GnomeFoundHeadingWords>,
    headings: RefCell<Option<GnomeFoundHeadings>>,
    shows: GnomeCollectionExtent,
    activation: ActionId,
    model: GnomeCollectionModel,
    view: gtk::ColumnView,
    format: Rc<Cell<GnomeCellFormat>>,
    /// While the adapter moves the header's arrow itself.
    asserting_sort: Cell<bool>,
    /// The entry last given the keyboard's place in the list. GTK forgets the place when
    /// its row goes, and while the list does not have the focus nothing in the view shows
    /// where it was.
    place: Cell<Option<EntryId>>,
    /// Whether that place is a person's: they went there by a key or a click, or came out of the folder that has it. GTK gives the focus to whatever row is first
    /// when the list gets it, and where that row is later says nothing of who put it there (0047 item 11).
    is_chosen: Cell<bool>,
    /// The list is to be at its very beginning once it has been laid out (`show_the_top`).
    holds_the_top: Cell<bool>,
    /// Somebody has looked further down without a place in the list when a search selected another first row. The view stays, and the keyboard
    /// goes on from that row once it comes to the list.
    is_behind: Cell<bool>,
    /// How much of the list was in view when it last moved, and whether that began at its very beginning.
    stood_at: Cell<(f64, bool)>,
    this: std::rc::Weak<Self>,
}

impl GnomeCollectionAdapter {
    /// Makes the view and shows what the store has now.
    pub fn new(parts: GnomeCollectionAdapterParts<'_>) -> Self {
        let GnomeCollectionAdapterParts { store, document, declaration, plan, phrases, row_in_doubt, spelled_name, found, messages } = parts;
        let source = || GnomeCollectionSource { store: store.clone(), document, collection: declaration.id };

        let desktop = desktop_interface_settings();
        if desktop.is_none() {
            glib::g_warning!(
                "diogenes",
                "the schema org.gnome.desktop.interface is not installed, so times are shown in the 24-hour format; it comes with gsettings-desktop-schemas"
            );
        }
        // Once, and not for every window.
        static CONTENT_TYPES_LOOKED_FOR: std::sync::Once = std::sync::Once::new();
        CONTENT_TYPES_LOOKED_FOR.call_once(|| {
            if !knows_content_types() {
                glib::g_warning!(
                    "diogenes",
                    "there is no database of content types in XDG_DATA_DIRS, so every file has the same icon; it comes with shared-mime-info"
                );
            }
        });
        let format = Rc::new(Cell::new(GnomeCellFormat { clock: GnomeClockFormat::of(desktop.as_ref()) }));

        let model = GnomeCollectionModel::new(source());
        let view = gtk::ColumnView::builder()
            .enable_rubberband(plan.selection == GnomeSelectionIdiom::Extended)
            .single_click_activate(plan.activation_gesture == GnomeActivationGesture::SingleClick)
            .tab_behavior(match plan.tab.leads {
                GnomeListTab::OutOfTheList => gtk::ListTabBehavior::Item,
                GnomeListTab::ThroughEveryRow => gtk::ListTabBehavior::All,
            })
            .build();
        if plan.selection == GnomeSelectionIdiom::SelectionMode {
            glib::g_warning!("diogenes", "the plan wants a selection mode for `{}`, which is not written; Ctrl and Shift select", declaration.id.0);
        }
        let mark = GnomeDoubtMark { icon: row_in_doubt.icon.0.clone().into_owned(), place: row_in_doubt.place, meaning: render_message(&row_in_doubt.description, messages), meaning_is_closed: row_in_doubt.description.shows_final_full_stop };
        view.set_row_factory(Some(&row_factory(&model, plan, &mark, GnomeSpelledNameWords::of(spelled_name, phrases))));
        append_columns(&view, &model, declaration, plan, phrases, &mark, &format);

        let columns = GnomeListColumns::of(&view, source(), declaration, plan);

        let state = Rc::new_cyclic(|this| GnomeAdapterState {
            source: source(),
            declaration,
            named_by: plan.columns.iter().find(|column| column.shows_icon).or(plan.columns.first()).map_or(ColumnId(""), |column| column.column),
            heading_words: found.map(|found| GnomeFoundHeadingWords {
                near: render_message(&found.headings.near, messages),
                elsewhere: render_message(&found.headings.elsewhere, messages),
            }),
            headings: RefCell::default(),
            shows: plan.shows,
            activation: plan.activation,
            model,
            view,
            format,
            asserting_sort: Cell::new(false),
            place: Cell::new(None),
            is_chosen: Cell::new(false),
            holds_the_top: Cell::new(false),
            is_behind: Cell::new(false),
            stood_at: Cell::new((0.0, true)),
            this: this.clone(),
        });
        store.with(|store| state.show_as_it_is(store));
        // Only now, so that GTK's first questions are about the rows there are.
        state.view.set_model(Some(&state.model));
        state.connect();

        if let Some(desktop) = &desktop {
            let weak = Rc::downgrade(&state);
            desktop.connect_changed(Some(CLOCK_FORMAT_KEY), move |settings, _| {
                if let Some(state) = weak.upgrade() {
                    state.format.set(GnomeCellFormat { clock: GnomeClockFormat::of(Some(settings)) });
                    state.model.say_values_changed(|_| true);
                }
            });
        }

        // The list has the keyboard, and never what scrolls it: there no key does anything. GTK would give it that after a menu.
        // The shadow is at an edge beyond which there is more, and nowhere else.
        let more_to_the_side = ["undershoot-start", "undershoot-end"];
        let widget = gtk::ScrolledWindow::builder().child(&state.view).hexpand(true).vexpand(true).focusable(false).css_classes(more_to_the_side).build();
        // Only now: the view has had another adjustment until it was put in there.
        state.keep_the_first_heading(&widget.vadjustment());
        Self { state, widget, columns, _desktop: desktop }
    }

    /// What to put in the window.
    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.widget
    }

    /// The view itself, for a context menu, a drag source, or to give it the focus.
    pub fn column_view(&self) -> &gtk::ColumnView {
        &self.state.view
    }

    /// Which columns it has, for whoever changes them by keys and whoever remembers them.
    pub fn columns(&self) -> &Rc<GnomeListColumns> {
        &self.columns
    }

    /// What the view shows.
    pub fn model(&self) -> &GnomeCollectionModel {
        &self.state.model
    }

    /// Which document's collection it shows.
    pub fn document(&self) -> DocumentId {
        self.state.source.document
    }

    /// The entry the keyboard would act on, whether or not the list has the focus.
    pub fn focused_entry(&self) -> Option<EntryId> {
        self.state.focused_entry()
    }

    /// Somebody goes from the entry of a search to the list, by a key. What the search had selected they have taken by that: it is theirs, and no
    /// batch of the listing moves it from under the keyboard. Not if the rows are still those of an earlier text, which nobody has seen an
    /// answer in. `false`: the list cannot have the keyboard.
    pub fn take_the_keyboard(&self) -> bool {
        self.state.take_the_find();
        self.state.view.grab_focus()
    }

    /// Return in the entry of a search: into the one folder that is selected, or the list's own action on whatever is. `false`: nothing is
    /// selected, or that action cannot be used.
    pub fn act_on_the_selection(&self) -> bool {
        self.state.act_on_the_selection()
    }

    /// The row at this point of the [view](Self::column_view). `None` for its header, and where there
    /// is no row.
    pub fn row_at(&self, x: f64, y: f64) -> Option<u32> {
        self.state.row_at(x, y)
    }

    /// The row that the keyboard acts on, and where it is in the [view](Self::column_view), if the list
    /// has the keyboard.
    pub fn row_with_focus(&self) -> Option<(u32, gtk::gdk::Rectangle)> {
        let entry = self.state.focused_entry()?;
        let focus = self.state.view.root().and_then(|root| root.focus()).filter(|focus| focus.is_ancestor(&self.state.view))?;
        // As long as nobody has moved it, the list as a whole has the focus and none of its rows: it had it before it had rows.
        let row = cell_in(&focus).and_then(|cell| row_around(&cell)).unwrap_or(focus);
        let bounds = row.compute_bounds(&self.state.view)?;
        let place = gtk::gdk::Rectangle::new(bounds.x() as i32, bounds.y() as i32, 1, bounds.height() as i32);
        Some((self.state.position_of(entry)?, place))
    }

    /// Brings the view up to date. To be called from
    /// [`ChangeSink::apply`](diogenes_store::ChangeSink::apply) in every turn, whatever
    /// is in it; `store` is what that was given.
    ///
    /// It does nothing if the document has closed.
    pub fn apply(&self, store: &Store, turn: &StoreTurn) {
        self.state.apply(store, turn);
    }
}

impl GnomeAdapterState {
    /// The view's gestures become intents. Nothing here changes what is shown.
    fn connect(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.view.connect_activate(move |_, position| {
            if let Some(state) = weak.upgrade() {
                state.activated(position);
            }
        });

        let sorter = self.view.sorter().expect("a GtkColumnView makes its own sorter");
        let weak = Rc::downgrade(self);
        sorter.connect_changed(move |_, _| {
            if let Some(state) = weak.upgrade() {
                state.header_clicked();
            }
        });

        // Before the view hears of it, and whoever moves the focus then is a person. A key that does something else moves nothing.
        let keys = gtk::EventControllerKey::builder().propagation_phase(gtk::PropagationPhase::Capture).build();
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, _, _, _| {
            if let Some(before) = weak.upgrade().map(|state| state.focused_entry()) {
                let weak = weak.clone();
                // When the key has been dealt with, and before anything else happens to the list.
                glib::idle_add_local_full(glib::Priority::HIGH, move || {
                    if let Some(state) = weak.upgrade().filter(|state| state.focused_entry() != before) {
                        state.is_chosen.set(true);
                    }
                    glib::ControlFlow::Break
                });
            }
            glib::Propagation::Proceed
        });
        self.view.add_controller(keys);
        let clicks = gtk::GestureClick::builder().propagation_phase(gtk::PropagationPhase::Capture).button(0).build();
        let weak = Rc::downgrade(self);
        clicks.connect_pressed(move |_, _, x, y| {
            if let Some(state) = weak.upgrade().filter(|state| state.row_at(x, y).is_some()) {
                state.is_chosen.set(true);
            }
        });
        self.view.add_controller(clicks);
        let focus = gtk::EventControllerFocus::new();
        let weak = Rc::downgrade(self);
        focus.connect_enter(move |_| {
            if weak.upgrade().is_some_and(|state| state.is_behind.get()) {
                let weak = weak.clone();
                // GTK is in the middle of moving the focus.
                glib::idle_add_local_full(glib::Priority::HIGH, move || {
                    if let Some(state) = weak.upgrade() {
                        state.catch_up();
                    }
                    glib::ControlFlow::Break
                });
            }
        });
        self.view.add_controller(focus);
    }

    /// Clicked, but only if we did not move the arrow ourselves and it says
    /// something new: GTK may say `changed` more than once for a click.
    fn header_clicked(&self) {
        if self.asserting_sort.get() {
            return;
        }
        let GnomeCollectionSource { store, document, collection } = &self.source;
        let Some(sort) = header_sort(&self.view, self.declaration) else { return };
        if store.with(|store| store.view().sort_requested(*document, *collection).copied()) != Some(sort) {
            store.dispatch(Intent::SortRequested { document: *document, collection: *collection, sort });
        }
    }

    /// A folder is gone into, where one folder is shown at a time. For anything else the
    /// planned action is invoked, and that acts on the selection. A double click has
    /// selected its row; Return may be pressed on one that is not selected, and
    /// means that one.
    fn activated(&self, position: u32) {
        let Some(shown) = self.model.shown().filter(|shown| position < shown.count()) else { return };
        if self.goes_into(&shown, position) {
            return;
        }
        if !self.model.is_selected(position) {
            self.model.select_item(position, true);
        }
        self.invoke_activation();
    }

    /// `false`: what is in this row is not gone into here.
    fn goes_into(&self, shown: &GnomeShownFolder, position: u32) -> bool {
        let entry = shown.snapshot.child_at(shown.parent(), SnapshotRow::new(position));
        let goes = self.shows == GnomeCollectionExtent::OneFolder && shown.snapshot.is_expandable(entry);
        if goes {
            let GnomeCollectionSource { store, document, collection } = &self.source;
            store.dispatch(Intent::LocationRequested { document: *document, collection: *collection, parent: Some(entry) });
        }
        goes
    }

    fn invoke_activation(&self) {
        let GnomeCollectionSource { store, document, .. } = &self.source;
        let context = ActionContext { document: Some(*document), locations: Vec::new() };
        store.dispatch(Intent::ActionInvoked { action: self.activation, context });
    }

    fn act_on_the_selection(&self) -> bool {
        let Some(shown) = self.model.shown() else { return false };
        let (rows, first) = self.of_the_selection(|selection| (selection.summary.rows, first_row_of(selection, &shown))).unwrap_or_default();
        if rows == 1 && first.is_some_and(|row| self.goes_into(&shown, row.get())) {
            return true;
        }
        let GnomeCollectionSource { store, document, .. } = &self.source;
        let can_act = rows > 0 && store.with(|store| store.view().is_available(self.activation, Some(*document)));
        if can_act {
            self.invoke_activation();
        }
        can_act
    }

    fn take_the_find(&self) {
        self.catch_up();
        let GnomeCollectionSource { store, document, collection } = &self.source;
        if self.search_has_selected() && store.with(|store| store.view().shows_what_was_asked_for(*document, *collection)) {
            // The one row that it selects. Selected once more it is somebody's.
            self.model.select_item(0, true);
        }
    }

    fn of_the_selection<R>(&self, read: impl FnOnce(&CollectionSelection) -> R) -> Option<R> {
        let GnomeCollectionSource { store, document, collection } = &self.source;
        store.with(|store| store.view().collection_selection(*document, *collection).map(read))
    }

    /// Whether what is selected is the first row, because a search has selected it and nobody has chosen since.
    fn search_has_selected(&self) -> bool {
        self.of_the_selection(|selection| selection.made_by == SelectionMadeBy::TheSearch && selection.summary.rows > 0).unwrap_or(false)
    }

    /// The keyboard comes to a list whose first row has become another while somebody looked further down.
    fn catch_up(&self) {
        if self.is_behind.take() && !self.is_chosen.get() && self.search_has_selected() {
            self.show_the_top();
        }
    }

    fn show_as_it_is(&self, store: &Store) {
        let (view, GnomeCollectionSource { document, collection, .. }) = (store.view(), &self.source);
        if let Some(snapshot) = view.shared_snapshot(*document, *collection) {
            self.call_document(store);
            let next = GnomeShownFolder { snapshot, folder: view.current_folder(*document, *collection) };
            let headings = self.headings_for(&next);
            self.model.replace(next, || self.show_headings(headings));
            self.model.refresh_selection(false);
        }
        self.show_requested_sort(store);
    }

    fn apply(&self, store: &Store, turn: &StoreTurn) {
        let (view, GnomeCollectionSource { document, collection, .. }) = (store.view(), &self.source);
        let Some(snapshot) = view.shared_snapshot(*document, *collection) else { return };
        let folder = view.current_folder(*document, *collection);
        let transition = turn.transitions.iter().find(|next| next.document == *document && next.collection == *collection);
        // An adapter made between the store's update and this turn began with the
        // snapshot that the turn now brings.
        let transition = transition.filter(|next| self.model.shown_snapshot().is_none_or(|shown| shown.generation() != next.to.generation()));

        let has_another_name = self.call_document(store);
        let next = GnomeShownFolder { snapshot: transition.map_or(snapshot, |next| next.to.clone()), folder };
        let was_one_list = self.model.shown().is_some_and(|shown| shown.is_one_list());
        if folder != self.model.shown_folder() || next.is_one_list() != was_one_list {
            self.go_to(next);
        } else if let Some(transition) = transition {
            self.replay(transition, folder);
        }

        let set_by_store = turn.selections_set_by_store.contains(&(*document, *collection));
        self.model.refresh_selection(transition.is_some() || set_by_store);
        if has_another_name {
            self.show_headings(self.model.shown().and_then(|shown| self.headings_for(&shown)));
            self.model.say_values_changed(|_| true);
        }
        self.show_requested_sort(store);
    }

    fn replay(&self, transition: &CollectionTransition, folder: Option<EntryId>) {
        let CollectionTransition { from, to, change, .. } = transition;
        let shown = self.model.shown_snapshot().map(|shown| shown.generation());
        if shown != Some(*from) {
            // Never guess (0003 D5.4).
            glib::g_warning!(
                "diogenes",
                "the collection `{}` shows {shown:?} and was given a step from {from:?}; it is shown anew. This is a mistake in the store or in who calls the adapter: it must be called in every turn.",
                self.source.collection.0
            );
            return self.replace_keeping_place(GnomeShownFolder { snapshot: to.clone(), folder });
        }

        // What was typed is another question, and its answer begins at the top (0061 section 6), whoever has a place in this one.
        let next = GnomeShownFolder { snapshot: to.clone(), folder };
        let before = self.model.shown();
        if before.as_ref().is_some_and(|before| before.snapshot.nearest_rows().is_some() != to.nearest_rows().is_some()) {
            // Headings come and go with the whole list.
            return self.replace_keeping_place(next);
        }
        let answers_anew = next.is_one_list() && before.as_ref().is_some_and(|before| before.snapshot.filter() != to.filter());
        match change {
            CollectionChange::CellsChanged(spans) => {
                self.model.step(to.clone(), (0, 0, 0));
                self.model.say_values_changed(|entry| {
                    to.locate(entry).is_some_and(|(parent, row)| spans.iter().any(|span| span.parent == parent && span.rows.contains(&row)))
                });
            }
            CollectionChange::Spliced(splices) => {
                // At most one is of this folder, and the others are none of its business.
                let splice = splices.iter().find(|splice| splice.parent == next.parent());
                // A filter may hide the very folder one is in, and find it again. What was in it goes and comes with it, and of that no splice
                // says anything: GTK would go on with rows that are not there.
                let (removed, inserted) = splice.map_or((0, 0), |splice| (splice.removed, splice.inserted));
                let is_told_all = u64::from(self.model.n_items()) + u64::from(inserted) == u64::from(next.count()) + u64::from(removed);
                if !is_told_all || (removed > 0 && inserted > LONGEST_SPLICE_IN_ONE_SIGNAL) {
                    return if answers_anew { self.replace(next, None) } else { self.replace_keeping_place(next) };
                }
                // Nothing of what is in view stays there, and to have GTK find that out takes longer than to begin anew.
                if answers_anew && removed.min(inserted) > ROWS_KEPT_READY {
                    return self.replace(next, None);
                }
                // GTK would keep the row in view that has been first so far, and go down with it.
                let shows_its_beginning = !self.has_a_place() && self.scrolled() == 0.0;
                let near = (before.as_ref().and_then(|before| before.snapshot.nearest_rows()), to.nearest_rows());
                let splice_told = splice.map_or((0, 0, 0), |splice| (splice.at.get(), splice.removed, splice.inserted));
                self.model.step(to.clone(), with_the_border(splice_told, near, self.model.n_items()));
                if !answers_anew && splice.is_some_and(|splice| splice.at.get() == 0) && self.model.n_items() > 0 {
                    if shows_its_beginning {
                        self.show_the_top();
                    } else if !self.has_a_place() && self.search_has_selected() {
                        // They have scrolled, and a batch that comes is no reason to take them back.
                        if self.has_focus() { self.show_the_top() } else { self.is_behind.set(true) }
                    }
                }
            }
            CollectionChange::Permuted | CollectionChange::Rebuilt => {
                return if answers_anew { self.replace(next, None) } else { self.replace_keeping_place(next) };
            }
        }
        if answers_anew && self.model.n_items() > 0 {
            self.place.set(None);
            self.is_chosen.set(false);
            self.show_the_top();
        }
    }

    /// The first row, with the heading over it, and that row is where the keyboard goes on from.
    ///
    /// `scroll_to` brings the row to the edge and leaves its heading beyond it, and before the list has been laid out nobody knows how high
    /// that is. So the list is held at its very beginning until it has been.
    fn show_the_top(&self) {
        self.is_behind.set(false);
        if self.search_has_selected() {
            // From which row Shift+click goes on GTK keeps for itself. It takes this one for that whether or not the model takes the edit
            // (`gtk_list_base_select_item`), and the model takes none now: the selection stays the search's.
            self.model.while_replaying(|| self.view.scroll_to(0, None, gtk::ListScrollFlags::FOCUS | gtk::ListScrollFlags::SELECT, None));
        } else {
            self.view.scroll_to(0, None, gtk::ListScrollFlags::FOCUS, None);
        }
        // Without headings the first row *is* the top, and GTK sees to it.
        if self.headings.borrow().is_some() && !self.holds_the_top.replace(true) {
            let layouts = Cell::new(0);
            let weak = self.this.clone();
            self.view.add_tick_callback(move |view, _| {
                let Some(state) = weak.upgrade() else { return glib::ControlFlow::Break };
                // The first is called before the layout that there is to wait for.
                layouts.set(layouts.get() + 1);
                if layouts.get() < 2 {
                    return glib::ControlFlow::Continue;
                }
                state.holds_the_top.set(false);
                if let Some(along) = view.vadjustment() {
                    along.set_value(0.0);
                    // It may have been there without the list having been told why: from this it takes which row stays where it is.
                    along.emit_by_name::<()>("value-changed", &[]);
                }
                glib::ControlFlow::Break
            });
        }
    }

    /// In the middle of a layout, so that the list is never painted without its first heading. What sets the value there is
    /// `gtk_list_base_set_adjustment_values`, and the places of the rows are made from it afterwards.
    fn keep_the_first_heading(self: &Rc<Self>, along: &gtk::Adjustment) {
        let hold = |weak: &std::rc::Weak<Self>, along: &gtk::Adjustment| {
            let Some(state) = weak.upgrade() else { return };
            let (height, was_at_the_top) = state.stood_at.get();
            // GTK keeps the first row at the same *part* of the height. That is the edge if nothing is over it, and with a heading there a
            // window that becomes higher or lower would push some of that out.
            let is_pushed = was_at_the_top && height != along.page_size() && state.headings.borrow().is_some();
            if along.value() != 0.0 && (is_pushed || state.holds_the_top.get()) {
                along.set_value(0.0);
                if is_pushed {
                    state.view.add_tick_callback(|view, _| {
                        // Unless somebody has gone on meanwhile.
                        if let Some(along) = view.vadjustment().filter(|along| along.value() == 0.0) {
                            along.emit_by_name::<()>("value-changed", &[]);
                        }
                        glib::ControlFlow::Break
                    });
                }
            }
            state.stood_at.set((along.page_size(), along.value() == 0.0));
        };
        let (moved, resized) = (Rc::downgrade(self), Rc::downgrade(self));
        along.connect_value_changed(move |along| hold(&moved, along));
        along.connect_changed(move |along| hold(&resized, along));
    }

    /// `true`: the open document has another name than when it was last asked.
    fn call_document(&self, store: &Store) -> bool {
        // One that is in another archive has none yet (`name_of`). It is there as the top of itself.
        let name = store.view().location(self.source.document).and_then(name_of).unwrap_or_else(|| "/".to_owned());
        self.model.call_document(&name)
    }

    fn headings_for(&self, shown: &GnomeShownFolder) -> Option<GnomeFoundHeadings> {
        let words = self.heading_words.as_ref()?;
        GnomeFoundHeadings::of(words, &shown.snapshot, shown.folder, self.named_by, &self.model.document_name())
    }

    /// A list has a factory for headings only while it is divided: GTK would show one for a list in one piece too.
    fn show_headings(&self, headings: Option<GnomeFoundHeadings>) {
        if *self.headings.borrow() != headings {
            self.view.set_header_factory(headings.clone().map(|headings| headings.factory(&self.model)).as_ref());
            self.headings.replace(headings);
        }
    }

    /// 0010 D4.5. The focus does not survive the list being empty, and `scroll_to` alone
    /// leaves it outside.
    fn replace_keeping_place(&self, next: GnomeShownFolder) {
        let place = self.focused_entry().filter(|_| self.has_a_place());
        self.replace(next, place);
    }

    /// Whether a person has a place in the list: they went to one, or selected something, by whatever way. What a search has selected is no
    /// place of theirs, or each search would have one and go down with the row that was first. A list without is
    /// untouched, and to follow the row that GTK has given the focus would lead to wherever a sort takes that, the
    /// far end for one (0010 amendment 7). It shows its new beginning.
    fn has_a_place(&self) -> bool {
        // Of the store and not of the model: the selection has gone on to the snapshot that is about
        // to be shown, and of that the model says nothing yet.
        self.is_chosen.get() || self.of_the_selection(|selection| selection.made_by == SelectionMadeBy::Somebody && selection.summary.rows > 0).unwrap_or(false)
    }

    fn scrolled(&self) -> f64 {
        self.view.vadjustment().map_or(0.0, |along| along.value())
    }

    /// Into a folder: its first row. Out of one: the folder one was in, as in Files; or, if that was further down, the one that leads to it.
    ///
    /// Into a search: the first that was found. Out of one: what is selected, which the store has left or put there; else the row that one
    /// was at, if it is in this folder.
    fn go_to(&self, next: GnomeShownFolder) {
        let before = self.model.shown();
        let left_a_search = before.as_ref().is_some_and(GnomeShownFolder::is_one_list);
        let place = if next.is_one_list() {
            None
        } else if let Some(selected) = self.first_selected_in(&next).filter(|_| left_a_search) {
            Some(selected)
        } else if left_a_search && before.is_some_and(|before| before.folder == next.folder) {
            self.focused_entry().filter(|entry| self.has_a_place() && next.position_of(*entry).is_some())
        } else {
            std::iter::successors(self.model.shown_folder(), |left| next.snapshot.folder_of(*left)).find(|left| next.position_of(*left).is_some())
        };
        self.replace(next, place);
    }

    fn first_selected_in(&self, next: &GnomeShownFolder) -> Option<EntryId> {
        let row = self.of_the_selection(|selection| first_row_of(selection, next)).flatten()?;
        Some(next.snapshot.child_at(next.parent(), row))
    }

    fn replace(&self, next: GnomeShownFolder, place: Option<EntryId>) {
        let had_focus = self.has_focus();
        let at = place.and_then(|entry| next.position_of(entry));
        let is_one_list = next.is_one_list();
        let headings = self.headings_for(&next);
        self.is_behind.set(false);
        self.model.replace(next, || self.show_headings(headings));
        self.place.set(place.filter(|_| at.is_some()));
        self.is_chosen.set(at.is_some());

        if let Some(at) = at {
            // `FOCUS` moves the place from which arrow keys go on. It takes the
            // focus only within the list, which by now does not have it.
            self.view.scroll_to(at, None, gtk::ListScrollFlags::FOCUS, None);
        } else if self.model.n_items() > 0 && is_one_list {
            self.show_the_top();
        } else if self.model.n_items() > 0 {
            // Its beginning. GTK remembers where in the page something was, also while there was nothing, and would be a few pixels off.
            self.view.scroll_to(0, None, gtk::ListScrollFlags::NONE, None);
        }
        if had_focus {
            // To the first row, if the one it was on has gone.
            self.view.grab_focus();
        }
    }

    fn show_requested_sort(&self, store: &Store) {
        let requested = store.view().sort_requested(self.source.document, self.source.collection).copied();
        if let Some(sort) = requested.filter(|sort| header_sort(&self.view, self.declaration) != Some(*sort)) {
            self.asserting_sort.set(true);
            show_sort(&self.view, sort);
            self.asserting_sort.set(false);
        }
    }

    fn row_at(&self, x: f64, y: f64) -> Option<u32> {
        let under = self.view.pick(x, y, gtk::PickFlags::DEFAULT)?;
        // Of a row there is more than its cells: the space between them, and its end.
        let mut at = Some(under);
        while let Some(widget) = at.filter(|widget| widget != self.view.upcast_ref::<gtk::Widget>()) {
            // The list has every row in it, and a cell of the first is not what was meant.
            if widget.is::<gtk::ListView>() || widget.css_name() == "listview" {
                return None;
            }
            if let Some(entry) = cell_in(&widget).and_then(|cell| cell.entry()) {
                return self.position_of(entry);
            }
            at = widget.parent();
        }
        None
    }

    fn position_of(&self, entry: EntryId) -> Option<u32> {
        self.model.shown().and_then(|shown| shown.position_of(entry))
    }

    fn has_focus(&self) -> bool {
        self.widget_with_focus().is_some()
    }

    /// The list itself, or what in it has the keyboard.
    fn widget_with_focus(&self) -> Option<gtk::Widget> {
        let view = self.view.upcast_ref::<gtk::Widget>();
        self.view.root()?.focus().filter(|focus| focus.is_ancestor(view) || focus == view)
    }

    fn focused_entry(&self) -> Option<EntryId> {
        // The window knows who has the keyboard. Who had it last is known only along the chain to the row or something in it, and GTK can leave that
        // chain empty while the row has the keyboard: it does when the keyboard has come from the entry of the search.
        let at = self.widget_with_focus().unwrap_or_else(|| {
            let mut at: gtk::Widget = self.view.clone().upcast();
            while let Some(next) = at.focus_child() {
                at = next;
            }
            at
        });
        cell_in(&at).or_else(|| at.ancestor(GnomeCollectionCell::static_type()).and_downcast()).and_then(|cell| cell.entry()).or(self.place.get())
    }
}

/// `None`: nothing in what is shown is selected, or the selection is of another snapshot.
fn first_row_of(selection: &CollectionSelection, shown: &GnomeShownFolder) -> Option<SnapshotRow> {
    let rows = selection.by_parent.get(&shown.parent()).filter(|_| selection.generation == shown.snapshot.generation())?;
    Some(rows.iter().next()?.start)
}

/// The widget of the whole row that this cell is in.
fn row_around(cell: &GnomeCollectionCell) -> Option<gtk::Widget> {
    let mut at = cell.parent();
    while let Some(widget) = at.filter(|widget| widget.css_name() != "listview") {
        if widget.css_name() == "row" {
            return Some(widget);
        }
        at = widget.parent();
    }
    None
}

fn cell_in(widget: &gtk::Widget) -> Option<GnomeCollectionCell> {
    // The view itself: nothing in it had the focus, and its first cell says nothing.
    if widget.is::<gtk::ColumnView>() {
        return None;
    }
    if let Some(cell) = widget.downcast_ref() {
        return Some(GnomeCollectionCell::clone(cell));
    }
    let mut child = widget.first_child();
    while let Some(next) = child {
        if let Some(cell) = cell_in(&next) {
            return Some(cell);
        }
        child = next.next_sibling();
    }
    None
}

