//! Where in a document's folders one is: `GnomePartRealisation::PathBar`.
//!
//! Neither GTK nor libadwaita has a path bar. Files makes its own of buttons in a `GtkScrolledWindow` (`nautilus-pathbar.c`, 51.1), and so does this,
//! without the style sheet that Files has for it.

use std::cell::RefCell;

use diogenes_store::{CellValue, CollectionSnapshot, DocumentId, EntryId, Intent, StoreHandle, legible_text};
use diogenes_ui_model::{CollectionId, ColumnId};
use gtk::prelude::*;
use gtk::{gdk, glib, pango};

/// So many folders are named, from the one that is shown upwards. An archive can say that there are ten thousand, and each here is widgets. The
/// others are reached through the first that is named.
const FOLDERS_NAMED: usize = 32;
/// A name is not cut shorter than this (`NAUTILUS_PATH_BAR_BUTTON_ELLIPSIZE_MINIMUM_CHARS`).
const LEAST_CHARACTERS: i32 = 7;

/// The folders from the document down to the one that is shown.
#[derive(Debug)]
pub(crate) struct GnomePathBar {
    /// What a screen reader is told of. It would call a `GtkScrolledWindow` a "scroll pane", whatever role that is given.
    widget: gtk::Box,
    steps: gtk::Box,
    store: StoreHandle,
    collection: CollectionId,
    shown: RefCell<Vec<GnomePathStep>>,
}

/// A folder in the bar, or what stands for the document itself.
#[derive(Debug, Clone, PartialEq, Eq)]
struct GnomePathStep {
    document: DocumentId,
    folder: Option<EntryId>,
    name: String,
    /// There are more between this and the one before.
    is_after_more: bool,
}

impl GnomePathBar {
    pub(crate) fn new(name: &str, store: StoreHandle, collection: CollectionId) -> Self {
        let steps = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        // It has no scroll bar: the end is what is shown, and the wheel, a swipe and the focus lead to the rest.
        let scrolled = gtk::ScrolledWindow::builder()
            .child(&steps)
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_width(true)
            .focusable(false)
            .build();
        let widget = gtk::Box::builder().valign(gtk::Align::Center).accessible_role(gtk::AccessibleRole::Navigation).build();
        widget.append(&scrolled);
        widget.update_property(&[gtk::accessible::Property::Label(name)]);
        // When there is another path, and when there is another width for it. Later, as Files does it: in the middle of a layout the
        // buttons have no place yet, and the bar would stop short of the last.
        let last = steps.downgrade();
        scrolled.hadjustment().connect_changed(move |_| {
            let last = last.clone();
            glib::idle_add_local_once(move || {
                let last = last.upgrade().and_then(|steps| steps.last_child());
                if let Some((last, viewport)) = last.and_then(|last| Some((last.clone(), last.ancestor(gtk::Viewport::static_type()).and_downcast::<gtk::Viewport>()?))) {
                    viewport.scroll_to(&last, None);
                }
            });
        });

        let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        let along = scrolled.hadjustment();
        wheel.connect_scroll(move |wheel, _, notches| {
            let step = if wheel.unit() == gdk::ScrollUnit::Wheel { along.page_size().powf(2.0 / 3.0) } else { 1.0 };
            along.set_value(along.value() + notches * step);
            glib::Propagation::Stop
        });
        scrolled.add_controller(wheel);
        Self { widget, steps, store, collection, shown: RefCell::default() }
    }

    pub(crate) fn widget(&self) -> &gtk::Box {
        &self.widget
    }

    /// Shows the way to `folder` in `document`, which is called `title`. `true`: the button that had the keyboard has gone with it.
    pub(crate) fn show(&self, document: DocumentId, title: &str, snapshot: &CollectionSnapshot, named_by: ColumnId, folder: Option<EntryId>) -> bool {
        let mut above = std::iter::successors(folder, |folder| snapshot.folder_of(*folder));
        let mut next: Vec<_> = above.by_ref().take(FOLDERS_NAMED).map(|folder| GnomePathStep { document, folder: Some(folder), name: name_of(snapshot, folder, named_by), is_after_more: false }).collect();
        if let (true, Some(last)) = (above.next().is_some(), next.last_mut()) {
            last.is_after_more = true;
        }
        next.push(GnomePathStep { document, folder: None, name: title.to_owned(), is_after_more: false });
        next.reverse();
        if *self.shown.borrow() == next {
            return false;
        }

        let had_focus = self.widget.root().and_then(|root| root.focus()).is_some_and(|focus| focus.is_ancestor(&self.widget));
        while let Some(before) = self.steps.first_child() {
            self.steps.remove(&before);
        }
        let last = next.len() - 1;
        for (at, step) in next.iter().enumerate() {
            if step.is_after_more {
                self.steps.append(&between("/"));
                self.steps.append(&between("…"));
            }
            if at > 0 {
                self.steps.append(&between("/"));
            }
            self.steps.append(&self.button(step, at == last));
        }
        self.shown.replace(next);
        had_focus
    }

    /// `is_here`: it is the folder that is shown, and there is nowhere to go.
    fn button(&self, step: &GnomePathStep, is_here: bool) -> gtk::Button {
        let label = gtk::Label::builder().label(&step.name).single_line_mode(true).build();
        // A label that may be cut can become a single "…". Files gives it no less than this, and leaves alone what is shorter.
        if step.name.chars().count() > LEAST_CHARACTERS as usize {
            label.set_ellipsize(pango::EllipsizeMode::Middle);
            label.set_width_chars(LEAST_CHARACTERS);
        }
        label.add_css_class(if is_here { "heading" } else { "dim-label" });
        let button = gtk::Button::builder().child(&label).css_classes(["flat"]).tooltip_text(&step.name).build();
        button.update_property(&[gtk::accessible::Property::Label(&step.name)]);
        if !is_here {
            let (store, collection, GnomePathStep { document, folder, .. }) = (self.store.clone(), self.collection, step.clone());
            button.connect_clicked(move |_| store.dispatch(Intent::LocationRequested { document, collection, parent: folder }));
        }
        button
    }
}

fn between(sign: &str) -> gtk::Label {
    gtk::Label::builder().label(sign).css_classes(["dim-label"]).accessible_role(gtk::AccessibleRole::Presentation).build()
}

fn name_of(snapshot: &CollectionSnapshot, folder: EntryId, named_by: ColumnId) -> String {
    match snapshot.cell(folder, named_by) {
        CellValue::Text(name) => legible_text(name).into_owned(),
        _ => String::new(),
    }
}
