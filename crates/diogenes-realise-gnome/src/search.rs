//! Narrowing a list by typing: `GnomePartRealisation::SearchBar`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use diogenes_plan::gnome::{GnomeFirstFind, GnomeFoundRowsPlan};
use diogenes_store::{DocumentId, FilterSpec, FirstFind, FoundRowsLayout, Intent, StoreHandle};
use diogenes_ui_model::CollectionId;
use adw::prelude::*;
use gtk::{gdk, glib};

/// A `GtkSearchBar` with a `GtkSearchEntry`. Every letter goes to the store, which has the filter; closing the bar empties the entry, and so
/// takes the filter away.
#[derive(Debug)]
pub(crate) struct GnomeSearch {
    pub(crate) bar: gtk::SearchBar,
    entry: gtk::SearchEntry,
    looks_through: Rc<GnomeSearched>,
}

/// What is looked through: the window's list, whichever that is.
#[derive(Debug, Default)]
struct GnomeSearched {
    document: Cell<Option<DocumentId>>,
    list: RefCell<glib::WeakRef<gtk::ColumnView>>,
}

impl GnomeSearch {
    pub(crate) fn new(placeholder: &str, ignoring_case: bool, found: &GnomeFoundRowsPlan, collection: CollectionId, store: StoreHandle) -> Self {
        let entry = gtk::SearchEntry::builder().placeholder_text(placeholder).hexpand(true).build();
        entry.update_property(&[gtk::accessible::Property::Label(placeholder)]);
        let room = adw::Clamp::builder().maximum_size(WIDEST).child(&entry).build();
        let bar = gtk::SearchBar::builder().child(&room).show_close_button(false).build();
        bar.connect_entry(&entry);

        let looks_through = Rc::<GnomeSearched>::default();
        let through = Rc::clone(&looks_through);
        let first_find = match found.first_find {
            GnomeFirstFind::IsNotSelected => FirstFind::IsNotSelected,
            GnomeFirstFind::IsSelectedUntilSomebodyChooses => FirstFind::IsSelectedUntilSomebodyChooses,
        };
        let found_rows = FoundRowsLayout::InOneList { nearest_first: found.nearest_first, first_find };
        // And not `search-changed`, which waits: the store has its own patience.
        entry.connect_changed(move |entry| {
            if let Some(document) = through.document.get() {
                let filter = FilterSpec { text: entry.text().into(), ignoring_case, found_rows };
                store.dispatch(Intent::FilterEdited { document, collection, filter });
            }
        });
        // Whoever is done typing goes on in the list, by Return, or by Escape, which closes the bar.
        let through = Rc::clone(&looks_through);
        entry.connect_activate(move |_| through.focus_list());
        let through = Rc::clone(&looks_through);
        bar.connect_search_mode_enabled_notify(move |bar| {
            if !bar.is_search_mode() {
                through.focus_list();
            }
        });
        take_letters_until_it_is_drawn(&bar, &entry);
        Self { bar, entry, looks_through }
    }

    /// From now on it is `list` of `document` that is narrowed. Typing in `around` opens the bar.
    pub(crate) fn look_through(&self, document: DocumentId, list: &gtk::ColumnView, around: &impl IsA<gtk::Widget>) {
        // The one before has gone, and its filter with it.
        self.looks_through.document.set(None);
        self.put_away();
        self.bar.set_search_mode(false);
        self.looks_through.document.set(Some(document));
        self.looks_through.list.replace(list.downgrade());
        self.bar.set_key_capture_widget(Some(around));
    }

    /// The store has ended the search: somebody went into a folder that was found, or up, or to where a find is. If the bar still has what was
    /// typed, it closes, and says nothing to the store, which knows.
    pub(crate) fn put_away(&self) {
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

impl GnomeSearched {
    fn focus_list(&self) {
        let list = self.list.borrow().upgrade();
        if let Some(list) = list {
            list.grab_focus();
        }
    }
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
/// were lost. The bar is there, so it puts them into the entry.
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
    keys.connect_key_pressed(move |keys, _, _, _| {
        let not_drawn = entry.upgrade().is_some_and(|entry| !entry.is_mapped());
        (not_drawn && keys.current_event().is_some_and(|key| letters.filter_keypress(&key))).into()
    });
    bar.add_controller(keys);
}

/// As wide as Files' search entry becomes, more or less: the plan does not say, and an entry as wide as a wide window is hard to read.
const WIDEST: i32 = 500;

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diogenes_store::testing::{COLLECTION, CountingWaker, RecordingApplication, RecordingExecutor, RecordingSettingStorage, SYNTHETIC_APP};
    use diogenes_store::{AppState, DocumentLocation, RequestOrigin, Store, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning};
    use diogenes_plan::gnome::{GnomeFoundHeadings, GnomeFoundPlace};
    use diogenes_plan::{Because, PlanMessage, PlanMessageText};
    use diogenes_ui_model::Platform;

    use super::*;

    const FOUND: GnomeFoundRowsPlan = {
        const HEADING: PlanMessage = PlanMessage { text: PlanMessageText::Platform { text: std::borrow::Cow::Borrowed("Found") }, shows_final_full_stop: false };
        GnomeFoundRowsPlan {
            nearest_first: true,
            first_find: GnomeFirstFind::IsNotSelected,
            first_find_because: Because::Authored { reason: "a test has no definition a plan could be resolved from" },
            place: GnomeFoundPlace::UnderTheName,
            headings: GnomeFoundHeadings { near: HEADING, elsewhere: HEADING },
            because: Because::Authored { reason: "a test has no definition a plan could be resolved from" },
        }
    };

    fn store_with_two_documents() -> (StoreHandle, Vec<DocumentId>) {
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)), application: RecordingApplication::default() };
        let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
        let store = StoreHandle::new(Store::new(state, Box::new(RecordingExecutor::default()), Box::new(RecordingSettingStorage::default()), inbox, StoreTuning::default()));
        let locations = ["/a.zip", "/b.zip"].map(|path| DocumentLocation::File(path.into())).to_vec();
        store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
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
            let search = GnomeSearch::new("Search", ignoring_case, &FOUND, COLLECTION, store.clone());
            let list = gtk::ColumnView::builder().build();
            search.look_through(first, &list, &list);
            search.reveal();
            for typed in ["R", "RE", "REA"] {
                search.entry.set_text(typed);
                assert_eq!(filter(first), FilterSpec { text: typed.to_owned(), ignoring_case, found_rows: FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsNotSelected } });
            }

            // The window has another document now. Its list is whole, and the bar is closed.
            search.look_through(second, &list, &list);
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
        let search = GnomeSearch::new("Search", true, &FOUND, COLLECTION, store.clone());
        let list = gtk::ColumnView::builder().build();
        search.look_through(documents[0], &list, &list);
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
        let search = GnomeSearch::new("Search", true, &FOUND, COLLECTION, store.clone());
        let (window, list) = (adw::ApplicationWindow::builder().build(), gtk::ColumnView::builder().build());
        let before: Vec<_> = window.observe_controllers().iter::<glib::Object>().filter_map(Result::ok).collect();
        search.end_by_escape_in(&window);
        let after = window.observe_controllers();
        let ours = after.iter::<glib::Object>().filter_map(|one| one.ok().filter(|one| !before.contains(one)).and_downcast::<gtk::EventControllerKey>()).next().unwrap();
        let press = |key: gdk::Key, held: gdk::ModifierType| ours.emit_by_name::<bool>("key-pressed", &[&gtk::glib::translate::IntoGlib::into_glib(key), &0_u32, &held]);

        search.look_through(documents[0], &list, &list);
        let none = gdk::ModifierType::empty();
        assert!(!press(gdk::Key::Escape, none), "nothing is searched for, so the key is somebody else's");
        search.reveal();
        search.entry.set_text("X");
        assert!(!press(gdk::Key::Escape, gdk::ModifierType::CONTROL_MASK) && !press(gdk::Key::Return, none) && search.bar.is_search_mode());
        assert!(press(gdk::Key::Escape, none) && !search.bar.is_search_mode());
        assert_eq!(search.entry.text(), "");
        window.destroy();
    }
}
