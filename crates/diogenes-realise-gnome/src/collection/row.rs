//! What GTK is given for a row.

use diogenes_store::EntryId;
use gtk::glib;
use gtk::glib::subclass::prelude::*;
use gtk::prelude::*;

mod imp {
    use std::cell::Cell;
    use std::sync::OnceLock;

    use diogenes_store::EntryId;
    use gtk::glib;
    use gtk::glib::subclass::Signal;
    use gtk::glib::subclass::prelude::*;

    #[derive(Debug, Default)]
    pub struct GnomeRowObject {
        /// Set once, before anyone else has the object.
        pub(super) entry: Cell<Option<EntryId>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GnomeRowObject {
        const NAME: &'static str = "DiogenesGnomeRowObject";
        type Type = super::GnomeRowObject;
    }

    impl ObjectImpl for GnomeRowObject {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| vec![Signal::builder(super::VALUES_CHANGED).build()])
        }
    }
}

const VALUES_CHANGED: &str = "values-changed";

glib::wrapper! {
    /// One entry, for as long as GTK shows it (0003 D5.6).
    ///
    /// It holds who the entry is and nothing about it: no values, no position, no
    /// snapshot and no model. So it is cheap when GTK asks for a million of them
    /// in a row, it cannot go stale, and it is in no reference cycle: a view holds
    /// row objects, and they hold nothing.
    pub struct GnomeRowObject(ObjectSubclass<imp::GnomeRowObject>);
}

impl GnomeRowObject {
    pub(super) fn new(entry: EntryId) -> Self {
        let row: Self = glib::Object::new();
        row.imp().entry.set(Some(entry));
        row
    }

    /// Which entry.
    pub fn entry(&self) -> EntryId {
        self.imp().entry.get().expect("`new`, the only constructor, sets it")
    }

    /// Whoever shows this entry should read it again.
    pub(super) fn say_values_changed(&self) {
        self.emit_by_name::<()>(VALUES_CHANGED, &[]);
    }

    pub(super) fn connect_values_changed(&self, read_again: impl Fn() + 'static) -> glib::SignalHandlerId {
        self.connect_local(VALUES_CHANGED, false, move |_| {
            read_again();
            None
        })
    }
}
