//! Narrowing a list by typing: `GnomePartRealisation::SearchBar`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use diogenes_plan::gnome::{GnomeFirstFind, GnomeFoundRowsPlan};
use diogenes_store::{DocumentId, EntryId, FilterSpec, FirstFind, FoundRowsLayout, Intent, StoreHandle, StoreView};
use diogenes_ui_model::CollectionId;
use adw::prelude::*;
use gtk::{gdk, gio, glib};

use crate::collection::GnomeCollectionAdapter;

/// A `GtkSearchBar` with a `GtkSearchEntry`. Every letter goes to the store, which has the filter; closing the bar empties the entry, and so
/// takes the filter away.
#[derive(Debug)]
pub(crate) struct GnomeSearch {
    pub(crate) bar: gtk::SearchBar,
    entry: gtk::SearchEntry,
    looks_through: Rc<GnomeSearched>,
}

/// What is looked through, the window's list, whichever that is; and what somebody wants done with what is found there.
#[derive(Debug)]
struct GnomeSearched {
    store: StoreHandle,
    collection: CollectionId,
    document: Cell<Option<DocumentId>>,
    list: RefCell<Weak<GnomeCollectionAdapter>>,
    /// Goes from a find to where it is.
    show_find: Option<gio::SimpleAction>,
    /// What was asked for before the finds of the text that is typed were there (0073 section 4). The list still has those of an earlier
    /// text then, and nobody means one of them.
    awaits: Cell<Option<GnomeFindAct>>,
}

/// What a key in the entry does with what is found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GnomeFindAct {
    /// Return: into a folder, or what the list does with a file, or to the list with the keyboard.
    GoOn,
    /// Ctrl+Alt+O, which works anywhere in the window: to the folder that it is in.
    ShowInItsFolder,
}

impl GnomeSearch {
    /// `show_find` is the command for [`GnomeFindAct::ShowInItsFolder`], if the plan has it. It is enabled here.
    pub(crate) fn new(placeholder: &str, ignoring_case: bool, found: &GnomeFoundRowsPlan, collection: CollectionId, store: StoreHandle, show_find: Option<gio::SimpleAction>) -> Self {
        let entry = gtk::SearchEntry::builder().placeholder_text(placeholder).hexpand(true).build();
        entry.update_property(&[gtk::accessible::Property::Label(placeholder)]);
        let room = adw::Clamp::builder().maximum_size(WIDEST).child(&entry).build();
        let bar = gtk::SearchBar::builder().child(&room).show_close_button(false).build();
        bar.connect_entry(&entry);

        let looks_through = Rc::new(GnomeSearched { store, collection, document: Cell::default(), list: RefCell::default(), show_find, awaits: Cell::default() });
        let through = Rc::clone(&looks_through);
        let first_find = match found.first_find {
            GnomeFirstFind::IsNotSelected => FirstFind::IsNotSelected,
            GnomeFirstFind::IsSelectedUntilSomebodyChooses => FirstFind::IsSelectedUntilSomebodyChooses,
        };
        let found_rows = FoundRowsLayout::InOneList { nearest_first: found.nearest_first, first_find };
        // And not `search-changed`, which waits: the store has its own patience.
        entry.connect_changed(move |entry| {
            // It was asked for of another text.
            through.awaits.set(None);
            if let Some(document) = through.document.get() {
                let filter = FilterSpec { text: entry.text().into(), ignoring_case, found_rows };
                through.store.dispatch(Intent::FilterEdited { document, collection, filter });
                // The next key may come before the next turn.
                through.store.with(|store| through.enable_show_find(store.view()));
            }
        });
        // Whoever is done typing goes on with what was found, by Return; in the list, by Down; or without a search, by Escape, which closes the bar.
        let through = Rc::clone(&looks_through);
        entry.connect_activate(move |_| through.ask(GnomeFindAct::GoOn));
        let through = Rc::clone(&looks_through);
        entry.add_controller(on_down(move || through.go_to_the_list()));
        let through = Rc::clone(&looks_through);
        let keyboard = gtk::EventControllerFocus::new();
        keyboard.connect_leave(move |_| through.awaits.set(None));
        entry.add_controller(keyboard);
        let through = Rc::clone(&looks_through);
        bar.connect_search_mode_enabled_notify(move |bar| {
            if !bar.is_search_mode() {
                through.awaits.set(None);
                // What was selected is for the store to say, and nobody has taken it by leaving.
                if let Some(list) = through.list() {
                    list.column_view().grab_focus();
                }
            }
        });
        take_letters_until_it_is_drawn(&bar, &entry);
        Self { bar, entry, looks_through }
    }

    /// From now on it is `list` of `document` that is narrowed. Typing in `around` opens the bar.
    pub(crate) fn look_through(&self, document: DocumentId, list: Weak<GnomeCollectionAdapter>, around: &impl IsA<gtk::Widget>) {
        // The one before has gone, and its filter with it.
        self.looks_through.document.set(None);
        self.put_away();
        self.bar.set_search_mode(false);
        self.looks_through.document.set(Some(document));
        self.looks_through.list.replace(list);
        self.bar.set_key_capture_widget(Some(around));
    }

    /// The store has ended the search: somebody went into a folder that was found, or up, or to where a find is. If the bar still has what was
    /// typed, it closes, and says nothing to the store, which knows.
    pub(crate) fn put_away(&self) {
        self.looks_through.awaits.set(None);
        if self.entry.text().is_empty() {
            return;
        }
        let document = self.looks_through.document.take();
        self.entry.set_text("");
        self.bar.set_search_mode(false);
        self.looks_through.document.set(document);
    }

    /// Escape in `window` closes the bar, wherever the keyboard is there. Whatever is over the list hears of the key first, but for a dialog
    /// that does not close by it.
    pub(crate) fn end_by_escape_in(&self, window: &adw::ApplicationWindow) {
        let keys = gtk::EventControllerKey::new();
        let (bar, within) = (self.bar.downgrade(), window.downgrade());
        keys.connect_key_pressed(move |_, key, _, held| {
            let with_others = held.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SHIFT_MASK);
            let (Some(bar), Some(within)) = (bar.upgrade(), within.upgrade()) else { return glib::Propagation::Proceed };
            if key != gdk::Key::Escape || with_others || !bar.is_search_mode() || within.visible_dialog().is_some() {
                return glib::Propagation::Proceed;
            }
            bar.set_search_mode(false);
            glib::Propagation::Stop
        });
        window.add_controller(keys);
    }

    pub(crate) fn reveal(&self) {
        self.bar.set_search_mode(true);
        self.entry.grab_focus();
    }

    pub(crate) fn has_focus(&self) -> bool {
        self.bar.root().and_then(|root| root.focus()).is_some_and(|focus| focus.is_ancestor(&self.bar))
    }
}

impl GnomeSearch {
    /// Does this with what was found for the text that is typed: now, or as soon as that is shown. One thing waits, and the last that was asked
    /// for is that.
    pub(crate) fn ask(&self, act: GnomeFindAct) {
        self.looks_through.ask(act);
    }

    /// Says whether there is something to go to. In every turn, once the list is up to date.
    pub(crate) fn enable_show_find(&self, view: StoreView<'_>) {
        self.looks_through.enable_show_find(view);
    }

    /// In every turn, once the list is up to date and is what is shown.
    pub(crate) fn do_what_waits(&self, view: StoreView<'_>) {
        let through = &self.looks_through;
        if through.document.get().is_some_and(|document| view.shows_what_was_asked_for(document, through.collection))
            && let Some(act) = through.awaits.take()
        {
            through.carry_out(act);
        }
    }
}

impl GnomeSearched {
    fn list(&self) -> Option<Rc<GnomeCollectionAdapter>> {
        self.list.borrow().upgrade()
    }

    fn ask(&self, act: GnomeFindAct) {
        let is_there = |document| self.store.with(|store| store.view().shows_what_was_asked_for(document, self.collection));
        if self.document.get().is_some_and(is_there) {
            self.awaits.set(None);
            self.carry_out(act);
        } else {
            self.awaits.set(Some(act));
        }
    }

    /// What is shown is what was found for the text that is typed. In a turn too: the store does then what it is told once that is over.
    fn carry_out(&self, act: GnomeFindAct) {
        match act {
            GnomeFindAct::GoOn => {
                let searches = |document| self.store.with(|store| store.view().filter_requested(document, self.collection).is_some_and(FilterSpec::is_one_list));
                // Of an entry with nothing in it Return says nothing of what is selected.
                let is_done = self.document.get().is_some_and(searches) && self.list().is_some_and(|list| list.act_on_the_selection());
                if !is_done {
                    self.go_to_the_list();
                }
            }
            GnomeFindAct::ShowInItsFolder => {
                if let Some((document, entry)) = self.store.with(|store| self.find_selected(store.view())) {
                    self.store.dispatch(Intent::FoundEntryShownInFolder { document, collection: self.collection, entry });
                }
            }
        }
    }

    /// `false`: there is no list to go to, as where nothing is found.
    fn go_to_the_list(&self) -> bool {
        self.list().is_some_and(|list| list.take_the_keyboard())
    }

    /// While a search shows in one list what it found for the text that is typed, and one of it is selected alone: that.
    fn find_selected(&self, view: StoreView<'_>) -> Option<(DocumentId, EntryId)> {
        let document = self.document.get().filter(|document| view.shows_what_was_asked_for(*document, self.collection))?;
        let snapshot = view.snapshot(document, self.collection).filter(|snapshot| snapshot.filter().is_one_list())?;
        let selection = view.collection_selection(document, self.collection).filter(|selection| selection.summary.rows == 1)?;
        let row = selection.by_parent.get(&None)?.iter().next()?.start;
        Some((document, snapshot.child_at(None, row)))
    }

    fn enable_show_find(&self, view: StoreView<'_>) {
        let Some(show_find) = &self.show_find else { return };
        // Whoever is on the way out of a search has asked for something else, and awaits no finds.
        let awaits_finds = self.document.get().is_some_and(|document| {
            view.filter_requested(document, self.collection).is_some_and(FilterSpec::is_one_list) && !view.shows_what_was_asked_for(document, self.collection)
        });
        show_find.set_enabled(awaits_finds || self.find_selected(view).is_some());
    }
}

/// Down in the entry, when whatever composes letters has no use for it.
fn on_down(does: impl Fn() -> bool + 'static) -> gtk::ShortcutController {
    let [down, on_the_number_pad] = [gdk::Key::Down, gdk::Key::KP_Down].map(|key| gtk::KeyvalTrigger::new(key, gdk::ModifierType::empty()));
    let shortcut = gtk::Shortcut::new(Some(gtk::AlternativeTrigger::new(down, on_the_number_pad)), Some(gtk::CallbackAction::new(move |_, _| does().into())));
    let keys = gtk::ShortcutController::new();
    keys.add_shortcut(shortcut);
    keys
}

/// A dialog over `window` has closed that nobody had asked for. Whoever was typing in the search has the keyboard there again, with all of the text selected, as GTK
/// does it, and the next letter would replace it. They go on at its end (0058 section 2).
pub(crate) fn go_on_typing(window: &adw::ApplicationWindow) {
    let entry = gtk::prelude::RootExt::focus(window).and_then(|focus| focus.ancestor(gtk::SearchEntry::static_type())).and_downcast::<gtk::SearchEntry>();
    if let Some(entry) = entry {
        entry.set_position(-1);
    }
}

/// Whoever types into the list is given the entry with the first letter, but what is in the bar is realized and mapped only with the next picture,
/// and over a long list that is a quarter of a second later. Until then GTK has no key for it: what goes to a widget that is not realized counts as
/// handled, and one that is not mapped is passed over (`gtk_propagate_event_internal` and `gtk_widget_event`, 4.24.1). The letters typed meanwhile
/// were lost. The bar is there, so it puts them into the entry, and so it does with Return, which would be the last of them.
fn take_letters_until_it_is_drawn(bar: &gtk::SearchBar, entry: &gtk::SearchEntry) {
    let letters = gtk::IMMulticontext::new();
    let into = entry.downgrade();
    letters.connect_commit(move |_, typed| {
        if let Some(entry) = into.upgrade() {
            let mut place = entry.position();
            entry.insert_text(typed, &mut place);
            entry.set_position(place);
        }
    });
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let entry = entry.downgrade();
    keys.connect_key_pressed(move |keys, key, _, _| {
        let Some(entry) = entry.upgrade().filter(|entry| !entry.is_mapped()) else { return glib::Propagation::Proceed };
        if keys.current_event().is_some_and(|key| letters.filter_keypress(&key)) {
            return glib::Propagation::Stop;
        }
        let is_done_typing = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter);
        if is_done_typing {
            entry.emit_activate();
        }
        is_done_typing.into()
    });
    bar.add_controller(keys);
}

/// As wide as Files' search entry becomes, more or less: the plan does not say, and an entry as wide as a wide window is hard to read.
const WIDEST: i32 = 500;

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use diogenes_store::testing::{COLLECTION, COLUMN_NAME, DETAILS_SHOWN, CountingWaker, RecordingApplication, RecordingExecutor, RecordingSettingStorage, RecordingSink, SYNTHETIC_APP};
    use diogenes_store::{AppState, CellValue, ChangeSink, DocumentLocation, RequestOrigin, SelectionMadeBy, Store, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning, StoreTurn};
    use diogenes_plan::gnome::{GnomeFoundHeadings, GnomeFoundPlace};
    use diogenes_plan::{Because, PlanMessage, PlanMessageText};
    use diogenes_ui_model::{ActionId, Platform};

    use super::*;
    use crate::common;
    use crate::common::listed::ListedArchive;

    const FOUND: GnomeFoundRowsPlan = {
        const HEADING: PlanMessage = PlanMessage { text: PlanMessageText::Platform { text: std::borrow::Cow::Borrowed("Found") }, shows_final_full_stop: false };
        GnomeFoundRowsPlan {
            nearest_first: true,
            first_find: GnomeFirstFind::IsSelectedUntilSomebodyChooses,
            first_find_because: Because::Authored { reason: "a test has no definition a plan could be resolved from" },
            place: GnomeFoundPlace::UnderTheName,
            headings: GnomeFoundHeadings { near: HEADING, elsewhere: HEADING },
            because: Because::Authored { reason: "a test has no definition a plan could be resolved from" },
        }
    };

    fn store_with_two_documents() -> (StoreHandle, Vec<DocumentId>) {
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)), application: RecordingApplication::default() };
        let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
        let executor = RecordingExecutor::default();
        executor.find_places_for(inbox.clone());
        let store = StoreHandle::new(Store::new(state, Box::new(executor), Box::new(RecordingSettingStorage::default()), inbox, StoreTuning::default()));
        let locations = ["/a.zip", "/b.zip"].map(|path| DocumentLocation::File(path.into())).to_vec();
        store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
        // In which it is heard that they are two files.
        store.run_turn(&mut RecordingSink::default());
        let documents = store.with(|store| store.view().documents().collect());
        (store, documents)
    }

    /// 0047 item 9: the store takes a capital for another letter unless it is told, and whoever forgets to tell it is found here.
    #[gtk::test]
    fn what_is_typed_goes_to_the_store_with_what_the_plan_says_of_capitals() {
        let (store, documents) = store_with_two_documents();
        let [first, second] = documents[..] else { panic!("{documents:?}") };
        let filter = |document| store.with(|store| store.view().filter_requested(document, COLLECTION).cloned()).unwrap();

        for ignoring_case in [true, false] {
            let search = GnomeSearch::new("Search", ignoring_case, &FOUND, COLLECTION, store.clone(), None);
            let list = gtk::ColumnView::builder().build();
            search.look_through(first, Weak::new(), &list);
            search.reveal();
            for typed in ["R", "RE", "REA"] {
                search.entry.set_text(typed);
                assert_eq!(filter(first), FilterSpec { text: typed.to_owned(), ignoring_case, found_rows: FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsSelectedUntilSomebodyChooses } });
            }

            // The window has another document now. Its list is whole, and the bar is closed.
            search.look_through(second, Weak::new(), &list);
            assert_eq!((filter(second).text.as_str(), search.bar.is_search_mode()), ("", false));
            assert_eq!(filter(first).text, "REA", "nobody has touched the other's");
            search.reveal();
            search.entry.set_text("X");
            search.bar.set_search_mode(false);
            assert_eq!(filter(second).text, "", "with the bar the filter goes");
        }
    }

    /// Somebody has gone into a folder that was found. The store has no filter any more, and is not asked for another one: that would take back where they go.
    #[gtk::test]
    fn a_search_that_the_store_has_ended_is_put_away_and_nothing_is_asked_for() {
        let (store, documents) = store_with_two_documents();
        let filter = |document| store.with(|store| store.view().filter_requested(document, COLLECTION).unwrap().clone());
        let search = GnomeSearch::new("Search", true, &FOUND, COLLECTION, store.clone(), None);
        let list = gtk::ColumnView::builder().build();
        search.look_through(documents[0], Weak::new(), &list);
        search.reveal();
        search.put_away();
        assert!(search.bar.is_search_mode(), "who has only opened it has not looked for anything yet");

        search.entry.set_text("X");
        let asked = filter(documents[0]);
        search.put_away();
        assert_eq!((search.entry.text().as_str(), search.bar.is_search_mode()), ("", false));
        assert_eq!(filter(documents[0]), asked, "here the store has not ended it, and hears of nothing");
        search.reveal();
        search.entry.set_text("Y");
        assert_eq!(filter(documents[0]).text, "Y", "it goes on with the same document");
    }

    /// The keyboard is in the list after Return, and `GtkSearchBar` hears of Escape in its entry alone.
    #[gtk::test]
    fn escape_anywhere_in_the_window_ends_the_search_and_with_another_key_it_does_not() {
        let (store, documents) = store_with_two_documents();
        let search = GnomeSearch::new("Search", true, &FOUND, COLLECTION, store.clone(), None);
        let (window, list) = (adw::ApplicationWindow::builder().build(), gtk::ColumnView::builder().build());
        let before: Vec<_> = window.observe_controllers().iter::<glib::Object>().filter_map(Result::ok).collect();
        search.end_by_escape_in(&window);
        let after = window.observe_controllers();
        let ours = after.iter::<glib::Object>().filter_map(|one| one.ok().filter(|one| !before.contains(one)).and_downcast::<gtk::EventControllerKey>()).next().unwrap();
        let press = |key: gdk::Key, held: gdk::ModifierType| ours.emit_by_name::<bool>("key-pressed", &[&gtk::glib::translate::IntoGlib::into_glib(key), &0_u32, &held]);

        search.look_through(documents[0], Weak::new(), &list);
        let none = gdk::ModifierType::empty();
        assert!(!press(gdk::Key::Escape, none), "nothing is searched for, so the key is somebody else's");
        search.reveal();
        search.entry.set_text("X");
        assert!(!press(gdk::Key::Escape, gdk::ModifierType::CONTROL_MASK) && !press(gdk::Key::Return, none) && search.bar.is_search_mode());
        assert!(press(gdk::Key::Escape, none) && !search.bar.is_search_mode());
        assert_eq!(search.entry.text(), "");
        window.destroy();
    }

    /// The search of a window whose list is laid out by the store's own threads. What a window does in each turn, `turn` does.
    #[derive(Debug)]
    struct Searching {
        archive: ListedArchive,
        search: Rc<GnomeSearch>,
        show_find: gio::SimpleAction,
        elsewhere: gtk::Button,
        window: gtk::Window,
    }

    impl Drop for Searching {
        fn drop(&mut self) {
            self.window.destroy();
        }
    }

    #[derive(Debug)]
    struct WindowSink<'a>(&'a Searching);

    impl ChangeSink for WindowSink<'_> {
        fn apply(&mut self, store: &Store, turn: &StoreTurn) {
            self.0.archive.adapter.apply(store, turn);
            self.0.search.enable_show_find(store.view());
            self.0.search.do_what_waits(store.view());
        }
    }

    impl Searching {
        /// With `can_open`, the list has an action for a file that can be used.
        fn over(paths: &[&str], can_open: bool) -> Self {
            let mut plan = common::plan();
            if !can_open {
                plan.activation = ActionId("nothing-declares-this");
            }
            let archive = ListedArchive::planned(StoreTuning { listing_cadence: Duration::ZERO, ..StoreTuning::default() }, &plan);
            let show_find = gio::SimpleAction::new("show-find", None);
            let search = Rc::new(GnomeSearch::new("Search", true, &FOUND, COLLECTION, archive.store.clone(), Some(show_find.clone())));
            search.look_through(archive.document, Rc::downgrade(&archive.adapter), archive.adapter.widget());
            let elsewhere = gtk::Button::with_label("Elsewhere");
            let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
            all.append(&search.bar);
            all.append(archive.adapter.widget());
            all.append(&elsewhere);
            let window = gtk::Window::builder().default_width(700).default_height(400).child(&all).build();
            window.present();
            let searching = Self { archive, search, show_find, elsewhere, window };
            searching.list(0, paths);
            searching.search.reveal();
            searching
        }

        fn list(&self, first: u64, paths: &[&str]) {
            self.archive.send(first, paths);
            let last = EntryId::new(first as u32 + paths.len() as u32 - 1);
            self.until("the listing", |searching| searching.archive.shown().kind(last).is_some());
        }

        fn turn(&self) {
            self.archive.store.run_turn(&mut WindowSink(self));
            while glib::MainContext::default().iteration(false) {}
        }

        fn until(&self, what: &str, holds: impl Fn(&Self) -> bool) {
            let began = Instant::now();
            while !holds(self) {
                assert!(began.elapsed() < Duration::from_secs(60), "never came: {what}");
                self.turn();
                std::thread::sleep(Duration::from_millis(1));
            }
        }

        /// Types this and waits for nothing.
        fn type_in(&self, text: &str) {
            self.search.entry.set_text(text);
        }

        fn is_current(&self) -> bool {
            self.archive.store.with(|store| store.view().shows_what_was_asked_for(self.archive.document, COLLECTION))
        }

        fn finds(&self, text: &str) {
            self.type_in(text);
            self.until("the finds", Self::is_current);
        }

        fn press(&self, act: GnomeFindAct) {
            match act {
                GnomeFindAct::GoOn => self.search.entry.emit_activate(),
                GnomeFindAct::ShowInItsFolder => self.search.ask(act),
            }
        }

        /// The folder that one is in, once there is no search; `None` is the top.
        fn is_in(&self) -> Option<String> {
            let shown = self.archive.shown();
            self.archive.folder().map(|folder| match shown.cell(folder, COLUMN_NAME) {
                CellValue::Text(name) => name.to_owned(),
                other => panic!("{other:?}"),
            })
        }

        fn searches(&self) -> bool {
            self.archive.shown().filter().narrows()
        }

        fn made_by(&self) -> SelectionMadeBy {
            self.archive.store.with(|store| store.view().collection_selection(self.archive.document, COLLECTION).unwrap().made_by)
        }

        fn selected(&self) -> Vec<u32> {
            let model = self.archive.adapter.model();
            (0..model.n_items()).filter(|row| model.is_selected(*row)).collect()
        }

        fn keyboard_is_in_the_entry(&self) -> bool {
            gtk::prelude::GtkWindowExt::focus(&self.window).is_some_and(|focus| focus.is_ancestor(&self.search.bar))
        }
    }

    /// 0073 section 4. "d" has selected `data`, and that is still what the list shows when Return comes.
    #[gtk::test]
    fn a_key_that_comes_before_the_finds_acts_on_them_and_not_on_the_last() {
        for act in [GnomeFindAct::GoOn, GnomeFindAct::ShowInItsFolder] {
            let searching = Searching::over(&["data/", "data/x", "docs/", "docs/b", "other/docs/", "zz/only.txt"], false);
            searching.finds("d");
            assert_eq!((searching.selected(), searching.made_by()), (vec![0], SelectionMadeBy::TheSearch));
            let text = if act == GnomeFindAct::GoOn { "docs" } else { "only" };
            searching.type_in(text);
            searching.press(act);
            assert!(!searching.is_current() && searching.searches(), "nothing is done yet");
            searching.until("the way out of the search", |searching| !searching.searches());
            assert_eq!(searching.is_in().as_deref(), Some(if act == GnomeFindAct::GoOn { "docs" } else { "zz" }));
        }
    }

    #[gtk::test]
    fn what_waits_is_dropped_by_another_letter_the_end_of_the_search_and_a_keyboard_that_leaves() {
        type Meanwhile = fn(&Searching);
        let cases: [(&str, Meanwhile, &str); 4] = [
            ("another letter", |searching| searching.type_in("doc"), "doc"),
            ("the keyboard leaves", |searching| assert!(searching.elsewhere.grab_focus()), "docs"),
            ("the search ends", |searching| searching.search.bar.set_search_mode(false), ""),
            ("another document", |searching| searching.search.look_through(searching.archive.document, Weak::new(), &searching.elsewhere), "docs"),
        ];
        // The filter of a document that has gone from the window is that document's own.
        for (what, meanwhile, text) in cases {
            let searching = Searching::over(&["data/", "docs/"], false);
            searching.finds("d");
            searching.type_in("docs");
            searching.press(GnomeFindAct::GoOn);
            assert_eq!(searching.search.looks_through.awaits.get(), Some(GnomeFindAct::GoOn));
            meanwhile(&searching);
            assert_eq!(searching.search.looks_through.awaits.get(), None, "{what}");
            searching.until("what was asked for", |searching| searching.is_current());
            for _ in 0..20 {
                searching.turn();
            }
            assert_eq!((searching.is_in(), searching.archive.shown().filter().text.as_str()), (None, text), "{what}");
        }
        // The later key takes the place of the earlier, and only one is done.
        let searching = Searching::over(&["data/", "docs/"], false);
        searching.type_in("docs");
        searching.press(GnomeFindAct::GoOn);
        searching.press(GnomeFindAct::ShowInItsFolder);
        searching.until("the way out of the search", |searching| !searching.searches() && searching.is_current());
        assert_eq!((searching.is_in(), searching.selected()), (None, vec![1]), "shown where it is, and not gone into");
    }

    /// The command can be used before the next turn: the key may come first.
    #[gtk::test]
    fn the_way_to_a_find_is_there_while_finds_are_awaited_and_does_nothing_if_there_is_not_one() {
        let searching = Searching::over(&["data/", "docs/"], false);
        assert!(!searching.show_find.is_enabled(), "nothing is searched for");
        searching.type_in("zzz");
        assert!(searching.show_find.is_enabled());
        searching.press(GnomeFindAct::ShowInItsFolder);
        searching.until("the finds", Searching::is_current);
        searching.turn();
        assert_eq!((searching.show_find.is_enabled(), searching.searches()), (false, true), "nothing was found, and the search stays");
        searching.finds("d");
        assert!(searching.show_find.is_enabled(), "the search has selected one");
        searching.archive.adapter.model().select_all();
        searching.turn();
        assert!(!searching.show_find.is_enabled(), "nobody can say where two are");
        searching.search.bar.set_search_mode(false);
        assert!(!searching.show_find.is_enabled(), "on the way out");
    }

    /// Return on a file where nothing can be done with one, and Down: the row is theirs, and no batch moves it.
    #[gtk::test]
    fn whoever_goes_to_the_list_has_taken_the_find() {
        for by_return in [true, false] {
            let searching = Searching::over(&["m.txt", "n.txt"], false);
            searching.finds("txt");
            if by_return {
                searching.press(GnomeFindAct::GoOn);
            } else {
                assert!(searching.search.looks_through.go_to_the_list());
            }
            searching.turn();
            assert_eq!((searching.made_by(), searching.selected(), searching.keyboard_is_in_the_entry()), (SelectionMadeBy::Somebody, vec![0], false));
            searching.list(2, &["a.txt"]);
            assert_eq!((searching.selected(), searching.archive.adapter.row_with_focus().map(|(row, _)| row)), (vec![1], Some(1)), "by Return: {by_return}");
        }
        // Down does not wait, and nobody has taken what belongs to an earlier text.
        let searching = Searching::over(&["m.txt", "n.txt"], false);
        searching.finds("txt");
        searching.type_in("n.t");
        assert!(searching.search.looks_through.go_to_the_list());
        assert_eq!((searching.made_by(), searching.keyboard_is_in_the_entry()), (SelectionMadeBy::TheSearch, false));
    }

    #[gtk::test]
    fn return_goes_into_no_folder_if_several_are_selected() {
        let searching = Searching::over(&["data/", "docs/"], false);
        searching.finds("d");
        searching.archive.adapter.model().select_all();
        searching.turn();
        searching.press(GnomeFindAct::GoOn);
        searching.turn();
        assert_eq!((searching.searches(), searching.selected(), searching.keyboard_is_in_the_entry()), (true, vec![0, 1], false));
    }

    /// So many that the rows are all replaced. In the app GTK also loses the chain to the row here, and in this window it does not.
    #[gtk::test]
    fn the_keyboard_stays_on_the_find_when_most_of_the_archive_comes_after_it() {
        let searching = Searching::over(&["m.txt", "n.txt"], false);
        searching.finds("txt");
        searching.press(GnomeFindAct::GoOn);
        searching.turn();
        let many: Vec<String> = (0..60_000).map(|number| format!("{}{number}.txt", if number % 2 == 0 { "a" } else { "z" })).collect();
        searching.list(2, &many.iter().map(String::as_str).collect::<Vec<_>>());
        searching.until("all of them", |searching| searching.archive.adapter.model().n_items() == 60_002);
        assert_eq!(searching.archive.adapter.row_with_focus().map(|(row, _)| row), Some(30_000));
        assert_eq!(searching.archive.adapter.focused_entry(), Some(EntryId::new(0)));
    }

    #[gtk::test]
    fn return_does_with_a_file_what_the_list_does_if_that_can_be_done() {
        let searching = Searching::over(&["m.txt", "n.txt"], true);
        let shows_details = || searching.archive.store.with(|store| store.view().get(DETAILS_SHOWN, None));
        let before = shows_details();
        searching.archive.adapter.model().select_item(0, true);
        searching.press(GnomeFindAct::GoOn);
        searching.turn();
        assert_eq!((shows_details(), searching.keyboard_is_in_the_entry()), (before, false), "nothing is typed, and Return goes to the list, whatever is selected there");
        searching.search.reveal();
        searching.finds("n.t");
        searching.press(GnomeFindAct::GoOn);
        searching.turn();
        assert_eq!((shows_details(), searching.keyboard_is_in_the_entry()), (!before, true));
    }
}
