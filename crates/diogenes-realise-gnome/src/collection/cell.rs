//! The widget in one cell of the view.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use diogenes_plan::gnome::{GnomeColumnPlan, GnomeColumnWidth};
use diogenes_store::EntryId;
use diogenes_ui_model::{CellValueType, ColumnAlignment, ColumnDeclaration};
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::format;
use super::{GnomeCellFormat, GnomeCollectionModel, GnomeRowObject};

/// What all cells of one column have in common.
#[derive(Debug, Clone)]
pub(super) struct GnomeColumnCells {
    /// Weak: the view holds its columns, these their factories, these the closures
    /// that hold this, and the view holds the model as well. A cell without
    /// a model is one of a view that is being taken down.
    pub model: glib::WeakRef<GnomeCollectionModel>,
    pub column: &'static ColumnDeclaration,
    /// The column a row is known by: it has the row's icon, and its text is not dimmed.
    pub names_the_row: bool,
    pub format: Rc<Cell<GnomeCellFormat>>,
    pub room: Rc<GnomeColumnRoom>,
    pub emblem: GnomeDoubtEmblem,
}

/// What stands on the icon of a row that is in doubt: `GnomeRowInDoubtPlan`, in words.
#[derive(Debug, Clone)]
pub(super) struct GnomeDoubtEmblem {
    pub icon: String,
    pub meaning: String,
}

impl GnomeColumnCells {
    pub fn new(
        model: &GnomeCollectionModel,
        column: &'static ColumnDeclaration,
        plan: &GnomeColumnPlan,
        format: Rc<Cell<GnomeCellFormat>>,
        room: Rc<GnomeColumnRoom>,
        emblem: GnomeDoubtEmblem,
    ) -> Self {
        Self { model: model.downgrade(), column, names_the_row: plan.shows_icon, format, room, emblem }
    }
}

/// How much room the cells of one column ask for. From that GTK makes the column's width: it adds the padding, takes the
/// header into account, and has the list scroll sideways where the sum does not fit (0043 section 3).
///
/// Nothing in it depends on what the rows say, so the column holds still while one scrolls.
#[derive(Debug)]
pub(super) struct GnomeColumnRoom {
    planned: GnomeColumnWidth,
    value: CellValueType,
    /// In pixels, once it is measured. For [`GnomeColumnWidth::WidestOfFormat`] alone.
    widest: Cell<i32>,
    /// Somebody has dragged the column's edge. The cells ask for nothing then: one that did would not be made narrower,
    /// and would be cut off without "…".
    has_the_persons_width: Cell<bool>,
    labels: RefCell<Vec<glib::WeakRef<gtk::Label>>>,
}

impl GnomeColumnRoom {
    pub fn new(planned: GnomeColumnWidth, value: CellValueType) -> Self {
        Self { planned, value, widest: Cell::new(NO_REQUEST), has_the_persons_width: Cell::new(false), labels: RefCell::default() }
    }

    fn join(&self, label: &gtk::Label) {
        self.ask(label);
        let mut labels = self.labels.borrow_mut();
        labels.retain(|label| label.upgrade().is_some());
        labels.push(label.downgrade());
    }

    pub fn is_the_persons(&self, width_is_the_persons: bool) {
        if self.has_the_persons_width.replace(width_is_the_persons) != width_is_the_persons {
            self.ask_all();
        }
    }

    /// Finds the widest text that `format` writes, in the font that `view` has now.
    pub fn measure(&self, view: &gtk::ColumnView, format: GnomeCellFormat) {
        if self.planned != GnomeColumnWidth::WidestOfFormat {
            return;
        }
        let Some(samples) = format.widest_samples(self.value) else {
            glib::g_critical!(
                "diogenes",
                "the plan wants a column as wide as the widest {:?}, and there is no widest one; it has room for {WITHOUT_A_WIDEST} characters. Mend the rule and regenerate the plan.",
                self.value
            );
            return;
        };
        // Drawn as a cell's label is, and in the view for as long as this takes, since what is around it has a say in the font.
        let probe = gtk::Label::builder().single_line_mode(true).css_classes(VALUE_CLASSES).build();
        probe.set_parent(view);
        let widths = samples.iter().map(|sample| {
            probe.set_text(sample);
            probe.measure(gtk::Orientation::Horizontal, -1).1
        });
        self.widest.set(widths.max().unwrap_or(NO_REQUEST));
        probe.unparent();
        self.ask_all();
    }

    fn ask_all(&self) {
        // Out of the borrow: GTK may make a cell at any time.
        let labels: Vec<_> = self.labels.borrow().iter().filter_map(glib::WeakRef::upgrade).collect();
        labels.iter().for_each(|label| self.ask(label));
    }

    fn ask(&self, label: &gtk::Label) {
        let characters = |count: u32| i32::try_from(count).unwrap_or(i32::MAX);
        let (pixels, at_least, at_most) = match self.planned {
            _ if self.has_the_persons_width.get() => (NO_REQUEST, NO_REQUEST, NO_REQUEST),
            GnomeColumnWidth::Expand { least_characters } => (NO_REQUEST, characters(least_characters), NO_REQUEST),
            GnomeColumnWidth::Characters(count) => (NO_REQUEST, characters(count), characters(count)),
            GnomeColumnWidth::WidestOfFormat if self.widest.get() == NO_REQUEST => (NO_REQUEST, WITHOUT_A_WIDEST, WITHOUT_A_WIDEST),
            // One character at most, which the request then overrules: or a text wider than every sample would want more, and
            // the column would move with its rows.
            GnomeColumnWidth::WidestOfFormat => (self.widest.get(), NO_REQUEST, 1),
        };
        label.set_size_request(pixels, -1);
        label.set_width_chars(at_least);
        label.set_max_width_chars(at_most);
    }
}

/// What GTK takes for "as you like" in all three.
const NO_REQUEST: i32 = -1;
/// For a plan that asks for something there is not (0043 section 3).
const WITHOUT_A_WIDEST: i32 = 16;
/// As Files' other columns (nautilus-label-cell.c).
const VALUE_CLASSES: [&str; 2] = ["dim-label", "numeric"];

mod imp {
    use std::cell::{OnceCell, RefCell};

    use gtk::glib;
    use gtk::subclass::prelude::*;

    use super::{GnomeColumnCells, GnomeRowObject};

    #[derive(Debug, Default)]
    pub struct GnomeCollectionCell {
        pub(super) column: OnceCell<GnomeColumnCells>,
        pub(super) icon: OnceCell<gtk::Image>,
        /// Over it, while the row is in doubt.
        pub(super) emblem: OnceCell<gtk::Image>,
        pub(super) label: OnceCell<gtk::Label>,
        /// What it shows, while GTK has it show something, and what is to be
        /// disconnected when it no longer does.
        pub(super) bound: RefCell<Option<(GnomeRowObject, glib::SignalHandlerId)>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for GnomeCollectionCell {
        const NAME: &'static str = "DiogenesGnomeCollectionCell";
        type Type = super::GnomeCollectionCell;
        type ParentType = gtk::Box;
    }

    impl ObjectImpl for GnomeCollectionCell {}
    impl WidgetImpl for GnomeCollectionCell {}
    impl BoxImpl for GnomeCollectionCell {}
}

glib::wrapper! {
    /// An icon, perhaps, and a label. A type of its own only so that it knows which
    /// entry it shows: from that the adapter learns which one has the focus.
    pub struct GnomeCollectionCell(ObjectSubclass<imp::GnomeCollectionCell>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl GnomeCollectionCell {
    pub(super) fn new(column: GnomeColumnCells) -> Self {
        let cell: Self = glib::Object::builder().property("spacing", ICON_SPACING).build();
        if column.names_the_row {
            // The row is named after its entry already.
            let icon = gtk::Image::builder().accessible_role(gtk::AccessibleRole::Presentation).build();
            let GnomeDoubtEmblem { icon: emblem, meaning } = &column.emblem;
            let emblem = gtk::Image::builder()
                .icon_name(emblem)
                .pixel_size(EMBLEM_SIZE)
                .halign(gtk::Align::End)
                .valign(gtk::Align::End)
                .css_classes(["warning"])
                .tooltip_text(meaning)
                .visible(false)
                .build();
            emblem.update_property(&[gtk::accessible::Property::Label(meaning)]);
            let both = gtk::Overlay::builder().child(&icon).build();
            both.add_overlay(&emblem);
            cell.append(&both);
            cell.imp().icon.set(icon).expect("the cell is new");
            cell.imp().emblem.set(emblem).expect("the cell is new");
        }

        let trailing = column.column.alignment == ColumnAlignment::Trailing;
        let label = gtk::Label::builder()
            .xalign(if trailing { 1.0 } else { 0.0 })
            .hexpand(true)
            .single_line_mode(true)
            // A name's end is worth as much as its beginning: Files cuts the middle.
            .ellipsize(if column.names_the_row { gtk::pango::EllipsizeMode::Middle } else { gtk::pango::EllipsizeMode::End })
            .build();
        if !column.names_the_row {
            VALUE_CLASSES.iter().for_each(|class| label.add_css_class(class));
        }
        column.room.join(&label);
        cell.append(&label);
        cell.imp().label.set(label).expect("the cell is new");
        cell.imp().column.set(column).expect("the cell is new");
        cell
    }

    /// The entry it shows, if it shows one.
    pub fn entry(&self) -> Option<EntryId> {
        self.imp().bound.borrow().as_ref().map(|(row, _)| row.entry())
    }

    pub fn bind(&self, row: &GnomeRowObject) {
        self.unbind();
        // Weak: the row's handler would otherwise keep the cell that keeps the row.
        let cell = self.downgrade();
        let handler = row.connect_values_changed(move || {
            if let Some(cell) = cell.upgrade() {
                cell.read_again();
            }
        });
        self.imp().bound.replace(Some((row.clone(), handler)));
        self.read_again();
    }

    pub fn unbind(&self) {
        if let Some((row, handler)) = self.imp().bound.take() {
            row.disconnect(handler);
        }
    }

    fn read_again(&self) {
        let imp = self.imp();
        let (Some(column), Some(label), Some(entry)) = (imp.column.get(), imp.label.get(), self.entry()) else { return };
        // No snapshot: the list is between two, and this cell is about to be unbound.
        let Some(snapshot) = column.model.upgrade().and_then(|model| model.shown_snapshot()) else { return };
        label.set_text(&column.format.get().text(snapshot.cell(entry, column.column.id)));
        if let Some(icon) = imp.icon.get() {
            // It is in the snapshot shown, being a row of it; or the snapshot is of a later listing,
            // and this cell is about to be unbound.
            if let Some(kind) = snapshot.kind(entry) {
                icon.set_from_gicon(&format::icon(kind));
            }
        }
        if let Some(emblem) = imp.emblem.get() {
            emblem.set_visible(snapshot.is_in_doubt(entry));
        }
    }
}

/// Of the 16 pixels that the icon has. The plan says that it is on the icon, and in which corner.
const EMBLEM_SIZE: i32 = 10;
/// Between icon and name in Files (`nautilus-name-cell.blp`).
const ICON_SPACING: i32 = 6;
