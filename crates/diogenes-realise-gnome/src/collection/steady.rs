//! A list whose rows stay where they are on the screen while something comes above it (0047 item 1).

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use std::cell::{Cell, OnceCell};

    use super::*;

    #[derive(Debug, Default)]
    pub struct GnomeSteadyList {
        pub(super) list: OnceCell<gtk::ScrolledWindow>,
        pub(super) pointer: OnceCell<gtk::EventControllerMotion>,
        /// Whether the next change of its height is one that the rows are not to follow.
        pub(super) is_held: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GnomeSteadyList {
        const NAME: &'static str = "DiogenesGnomeSteadyList";
        type Type = super::GnomeSteadyList;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for GnomeSteadyList {
        fn dispose(&self) {
            if let Some(list) = self.list.get() {
                list.unparent();
            }
        }
    }

    impl WidgetImpl for GnomeSteadyList {
        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            self.list.get().map_or((0, 0, -1, -1), |list| list.measure(orientation, for_size))
        }

        /// The list's bottom stays where it is and its top moves, so a row stays if as much is scrolled as the height loses. That has to be done here,
        /// in the very frame in which the height is another: from outside it could only come before, when the list cannot be scrolled so far yet, or
        /// a frame later, which would be seen.
        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            let Some(list) = self.list.get() else { return };
            let along = list.vadjustment();
            let (scrolled, before) = (along.value(), list.height());
            allocate(list, width, height, baseline);
            if before != 0 && before != height && self.is_held.take() {
                // As far as it can be. Where it cannot, its rows go down.
                along.set_value(scrolled + f64::from(before - height));
                allocate(list, width, height, baseline);
            }
        }

        fn grab_focus(&self) -> bool {
            self.list.get().is_some_and(|list| list.grab_focus())
        }
    }

    fn allocate(list: &gtk::ScrolledWindow, width: i32, height: i32, baseline: i32) {
        // GTK complains of a widget that is given a size without having been asked for one since it last wanted another.
        list.measure(gtk::Orientation::Vertical, width);
        list.allocate(width, height, baseline, None);
    }
}

glib::wrapper! {
    /// Holds a list. While the pointer is over it, its rows can be [held](Self::hold) where they are when its height changes.
    pub struct GnomeSteadyList(ObjectSubclass<imp::GnomeSteadyList>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl GnomeSteadyList {
    /// Around this list.
    pub fn new(list: &gtk::ScrolledWindow) -> Self {
        let steady: Self = glib::Object::builder().property("hexpand", true).property("vexpand", true).property("overflow", gtk::Overflow::Hidden).build();
        list.set_parent(&steady);
        let pointer = gtk::EventControllerMotion::new();
        steady.add_controller(pointer.clone());
        steady.imp().list.set(list.clone()).expect("it is new");
        steady.imp().pointer.set(pointer).expect("it is new");
        steady
    }

    /// To be called in the frame in which something comes above it, or goes, that nobody has asked for. If the pointer is over the list, the row under it is
    /// still under it afterwards, where the list can be scrolled so far. If not, the rows follow the list.
    pub fn hold(&self) {
        let imp = self.imp();
        if imp.pointer.get().is_some_and(|pointer| pointer.contains_pointer()) {
            self.hold_as_if_the_pointer_were_over_it();
        }
    }

    /// The same wherever the pointer is. For a test, which has none.
    #[doc(hidden)]
    pub fn hold_as_if_the_pointer_were_over_it(&self) {
        self.imp().is_held.set(true);
        // The layout of this frame comes after this callback, and before the next. A later change of the height is another matter.
        let is_laid_out = std::cell::Cell::new(false);
        self.add_tick_callback(move |steady, _| {
            if is_laid_out.replace(true) {
                steady.imp().is_held.set(false);
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
    }
}
