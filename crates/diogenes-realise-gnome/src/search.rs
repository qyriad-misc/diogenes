//! Narrowing a list by typing: `GnomePartRealisation::SearchBar`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use diogenes_store::{DocumentId, FilterSpec, Intent, StoreHandle};
use diogenes_ui_model::CollectionId;
use gtk::glib;
use gtk::prelude::*;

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
    pub(crate) fn new(placeholder: &str, ignoring_case: bool, collection: CollectionId, store: StoreHandle) -> Self {
        let entry = gtk::SearchEntry::builder().placeholder_text(placeholder).hexpand(true).build();
        entry.update_property(&[gtk::accessible::Property::Label(placeholder)]);
        let room = adw::Clamp::builder().maximum_size(WIDEST).child(&entry).build();
        let bar = gtk::SearchBar::builder().child(&room).show_close_button(false).build();
        bar.connect_entry(&entry);

        let looks_through = Rc::<GnomeSearched>::default();
        let through = Rc::clone(&looks_through);
        // And not `search-changed`, which waits: the store has its own patience.
        entry.connect_changed(move |entry| {
            if let Some(document) = through.document.get() {
                let filter = FilterSpec { text: entry.text().into(), ignoring_case };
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
        Self { bar, entry, looks_through }
    }

    /// From now on it is `list` of `document` that is narrowed. Typing in `around` opens the bar.
    pub(crate) fn look_through(&self, document: DocumentId, list: &gtk::ColumnView, around: &impl IsA<gtk::Widget>) {
        // The one before has gone, and its filter with it.
        self.looks_through.document.set(None);
        self.bar.set_search_mode(false);
        self.entry.set_text("");
        self.looks_through.document.set(Some(document));
        self.looks_through.list.replace(list.downgrade());
        self.bar.set_key_capture_widget(Some(around));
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

/// As wide as Files' search entry becomes, more or less: the plan does not say, and an entry as wide as a wide window is hard to read.
const WIDEST: i32 = 500;

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diogenes_store::testing::{COLLECTION, CountingWaker, RecordingApplication, RecordingExecutor, RecordingSettingStorage, SYNTHETIC_APP};
    use diogenes_store::{AppState, DocumentLocation, RequestOrigin, Store, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning};
    use diogenes_ui_model::Platform;

    use super::*;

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
            let search = GnomeSearch::new("Search", ignoring_case, COLLECTION, store.clone());
            let list = gtk::ColumnView::builder().build();
            search.look_through(first, &list, &list);
            search.reveal();
            for typed in ["R", "RE", "REA"] {
                search.entry.set_text(typed);
                assert_eq!(filter(first), FilterSpec { text: typed.to_owned(), ignoring_case });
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
}
