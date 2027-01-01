//! The widget in one cell of the view.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use diogenes_plan::gnome::{GnomeColumnPlan, GnomeColumnWidth, GnomeRowMarkPlace};
use diogenes_store::{CellValue, EntryId};
use diogenes_ui_model::{CellValueType, ColumnAlignment, ColumnDeclaration};
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::format;
use super::found::place_of;
use super::spelled::tooltip_of_a_name;
use super::{GnomeCellFormat, GnomeCollectionModel, GnomeRowObject};
use crate::tooltip::has_tooltip;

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
    pub mark: GnomeDoubtMark,
}

/// How a row is marked that is in doubt: `GnomeRowInDoubtPlan`, in words.
#[derive(Debug, Clone)]
pub(super) struct GnomeDoubtMark {
    pub icon: String,
    pub place: GnomeRowMarkPlace,
    pub meaning: String,
    /// That ends with its full stop.
    pub meaning_is_closed: bool,
}

impl GnomeColumnCells {
    pub fn new(
        model: &GnomeCollectionModel,
        column: &'static ColumnDeclaration,
        plan: &GnomeColumnPlan,
        format: Rc<Cell<GnomeCellFormat>>,
        room: Rc<GnomeColumnRoom>,
        mark: GnomeDoubtMark,
    ) -> Self {
        Self { model: model.downgrade(), column, names_the_row: plan.shows_icon, format, room, mark }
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
    /// In pixels, once it is measured: of the widest text for [`GnomeColumnWidth::WidestOfFormat`], and of the least characters for
    /// [`GnomeColumnWidth::Expand`].
    measured: Cell<i32>,
    /// Somebody has dragged the column's edge. The cells ask for nothing then: one that did would not be made narrower,
    /// and would be cut off without "…".
    has_the_persons_width: Cell<bool>,
    /// What asks, in each cell: its label, or, in the column that expands, all that is beside the icon. So a mark there has its room from the name, and
    /// the column does not move when one comes (0050).
    asks: RefCell<Vec<glib::WeakRef<gtk::Widget>>>,
}

impl GnomeColumnRoom {
    pub fn new(planned: GnomeColumnWidth, value: CellValueType) -> Self {
        Self { planned, value, measured: Cell::new(NO_REQUEST), has_the_persons_width: Cell::new(false), asks: RefCell::default() }
    }

    fn join(&self, asks: &gtk::Widget) {
        self.ask(asks);
        let mut all = self.asks.borrow_mut();
        all.retain(|one| one.upgrade().is_some());
        all.push(asks.downgrade());
    }

    pub fn is_the_persons(&self, width_is_the_persons: bool) {
        if self.has_the_persons_width.replace(width_is_the_persons) != width_is_the_persons {
            self.ask_all();
        }
    }

    /// Finds how wide the widest text is that `format` writes, or so many characters, in the font that `view` has now.
    pub fn measure(&self, view: &gtk::ColumnView, format: GnomeCellFormat) {
        match self.planned {
            GnomeColumnWidth::WidestOfFormat => self.measure_the_widest(view, format),
            GnomeColumnWidth::Expand { least_characters } => {
                // As a name is, which has no least width of its own but this.
                let probe = gtk::Label::builder().single_line_mode(true).ellipsize(NAMES_ARE_CUT).width_chars(characters(least_characters)).build();
                probe.set_parent(view);
                self.measured.set(probe.measure(gtk::Orientation::Horizontal, -1).0);
                probe.unparent();
                self.ask_all();
            }
            GnomeColumnWidth::Characters(_) => {}
        }
    }

    fn measure_the_widest(&self, view: &gtk::ColumnView, format: GnomeCellFormat) {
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
        self.measured.set(widths.max().unwrap_or(NO_REQUEST));
        probe.unparent();
        self.ask_all();
    }

    fn ask_all(&self) {
        // Out of the borrow: GTK may make a cell at any time.
        let all: Vec<_> = self.asks.borrow().iter().filter_map(glib::WeakRef::upgrade).collect();
        all.iter().for_each(|asks| self.ask(asks));
    }

    fn ask(&self, asks: &gtk::Widget) {
        let (pixels, at_least, at_most) = match self.planned {
            _ if self.has_the_persons_width.get() => (NO_REQUEST, NO_REQUEST, NO_REQUEST),
            GnomeColumnWidth::Expand { .. } => (self.measured.get(), NO_REQUEST, NO_REQUEST),
            GnomeColumnWidth::Characters(count) => (NO_REQUEST, characters(count), characters(count)),
            GnomeColumnWidth::WidestOfFormat if self.measured.get() == NO_REQUEST => (NO_REQUEST, WITHOUT_A_WIDEST, WITHOUT_A_WIDEST),
            // One character at most, which the request then overrules: or a text wider than every sample would want more, and
            // the column would move with its rows.
            GnomeColumnWidth::WidestOfFormat => (self.measured.get(), NO_REQUEST, 1),
        };
        asks.set_size_request(pixels, -1);
        if let Some(label) = asks.downcast_ref::<gtk::Label>() {
            label.set_width_chars(at_least);
            label.set_max_width_chars(at_most);
        }
    }
}

fn characters(count: u32) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

/// What GTK takes for "as you like" in all three.
const NO_REQUEST: i32 = -1;
/// For a plan that asks for something there is not (0043 section 3).
const WITHOUT_A_WIDEST: i32 = 16;
/// As Files' other columns (nautilus-label-cell.c).
const VALUE_CLASSES: [&str; 2] = ["dim-label", "numeric"];
const PLACE_CLASSES: [&str; 2] = ["caption", "dim-label"];

mod imp {
    use std::cell::{OnceCell, RefCell};

    use gtk::glib;
    use gtk::subclass::prelude::*;

    use super::{GnomeColumnCells, GnomeRowObject};

    #[derive(Debug, Default)]
    pub struct GnomeCollectionCell {
        pub(super) column: OnceCell<GnomeColumnCells>,
        pub(super) icon: OnceCell<gtk::Image>,
        /// Seen while the row is in doubt.
        pub(super) mark: OnceCell<gtk::Image>,
        pub(super) label: OnceCell<gtk::Label>,
        /// Under the name, while a search shows what is in other folders.
        pub(super) place: OnceCell<gtk::Label>,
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
    /// A label; or an icon and a box with the name, and the mark of a row in doubt in that box or before it, and under the two where the entry is. A type of its own only so that it knows which
    /// entry it shows: from that the adapter learns which one has the focus.
    pub struct GnomeCollectionCell(ObjectSubclass<imp::GnomeCollectionCell>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl GnomeCollectionCell {
    pub(super) fn new(column: GnomeColumnCells) -> Self {
        let cell: Self = glib::Object::builder().property("spacing", SPACING).build();
        let trailing = column.column.alignment == ColumnAlignment::Trailing;
        let label = gtk::Label::builder().xalign(if trailing { 1.0 } else { 0.0 }).single_line_mode(true).build();
        if column.names_the_row {
            label.set_ellipsize(NAMES_ARE_CUT);
            // Not the label's: one of three blanks is a few pixels wide, and nobody would find it (0071 section 4).
            has_tooltip(&cell, Self::says_of_its_name);
            // The row is named after its entry already.
            let icon = gtk::Image::builder().accessible_role(gtk::AccessibleRole::Presentation).build();
            // The label in it is as wide as its text, so that what comes after it follows the last letter.
            let named = gtk::Box::builder().spacing(SPACING).hexpand(true).halign(if trailing { gtk::Align::End } else { gtk::Align::Fill }).build();
            let mark = mark_of(&column.mark);
            cell.append(&icon);
            named.append(&label);
            match column.mark.place {
                GnomeRowMarkPlace::AfterName => named.append(&mark),
                GnomeRowMarkPlace::InPlaceOfTypeIcon => cell.append(&mark),
            }
            // `GnomeFoundPlace::UnderTheName`. Files has it so, and cuts it at its start (`nautilus-name-cell.blp`).
            let place = gtk::Label::builder().xalign(if trailing { 1.0 } else { 0.0 }).single_line_mode(true).ellipsize(gtk::pango::EllipsizeMode::Start).css_classes(PLACE_CLASSES).visible(false).build();
            // As in Files (`on_label_query_tooltip` in nautilus-name-cell.c).
            has_tooltip(&place, |place| place.layout().is_ellipsized().then(|| place.text().to_string()));
            let lines = gtk::Box::builder().orientation(gtk::Orientation::Vertical).valign(gtk::Align::Center).hexpand(true).build();
            lines.append(&named);
            lines.append(&place);
            cell.append(&lines);
            column.room.join(lines.upcast_ref());
            cell.imp().place.set(place).expect("the cell is new");
            cell.imp().icon.set(icon).expect("the cell is new");
            cell.imp().mark.set(mark).expect("the cell is new");
        } else {
            label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            label.set_hexpand(true);
            VALUE_CLASSES.iter().for_each(|class| label.add_css_class(class));
            column.room.join(label.upcast_ref());
            cell.append(&label);
        }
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

    /// What the name does not show here: the whole of it if it is cut, as in Files (`on_label_query_tooltip` in nautilus-name-cell.c), and what is
    /// hidden in it, a line each. A mark can cut a name that would fit without.
    ///
    /// GTK asks the innermost widget first, so the sign of a row in doubt and the line under a name say what is theirs.
    fn says_of_its_name(&self) -> Option<String> {
        let imp = self.imp();
        let (column, label, entry) = (imp.column.get()?, imp.label.get()?, self.entry()?);
        let whole = label.layout().is_ellipsized().then(|| label.text().to_string());
        let snapshot = column.model.upgrade()?.shown_snapshot()?;
        match snapshot.cell(entry, column.column.id) {
            CellValue::Text(name) => tooltip_of_a_name(name, whole),
            _ => whole,
        }
    }

    fn read_again(&self) {
        let imp = self.imp();
        let (Some(column), Some(label), Some(entry)) = (imp.column.get(), imp.label.get(), self.entry()) else { return };
        // No snapshot: the list is between two, and this cell is about to be unbound.
        let Some(model) = column.model.upgrade() else { return };
        let Some(snapshot) = model.shown_snapshot() else { return };
        if let Some(place) = imp.place.get() {
            let way = place_of(&snapshot, entry, column.column.id, &model.document_name());
            place.set_visible(way.is_some());
            place.set_text(&way.unwrap_or_default());
        }
        label.set_text(&column.format.get().text(snapshot.cell(entry, column.column.id)));
        if let Some(icon) = imp.icon.get() {
            // It is in the snapshot shown, being a row of it; or the snapshot is of a later listing,
            // and this cell is about to be unbound.
            if let Some(kind) = snapshot.kind(entry) {
                icon.set_from_gicon(&format::icon(kind));
            }
        }
        if let Some(mark) = imp.mark.get() {
            let is_in_doubt = snapshot.is_in_doubt(entry);
            mark.set_visible(is_in_doubt);
            if let Some(icon) = imp.icon.get().filter(|_| column.mark.place == GnomeRowMarkPlace::InPlaceOfTypeIcon) {
                icon.set_visible(!is_in_doubt);
            }
        }
    }
}

fn mark_of(mark: &GnomeDoubtMark) -> gtk::Image {
    let GnomeDoubtMark { icon, place, meaning, meaning_is_closed: _ } = mark;
    let image = gtk::Image::builder().icon_name(icon).pixel_size(MARK_SIZE).css_classes(["warning"]).tooltip_text(meaning).visible(false);
    match place {
        GnomeRowMarkPlace::AfterName => {
            let image = image.build();
            image.update_property(&[gtk::accessible::Property::Label(meaning)]);
            image
        }
        // Else the sentence would be said before the name. The row's description says it.
        GnomeRowMarkPlace::InPlaceOfTypeIcon => image.accessible_role(gtk::AccessibleRole::Presentation).build(),
    }
}

/// What symbolic icons are drawn for, and the least at which the sign can be read.
const MARK_SIZE: i32 = 16;
/// Between icon and name, and between name and what stands after it, in Files (`nautilus-name-cell.blp`).
const SPACING: i32 = 6;
/// A name's end is worth as much as its beginning, and Files cuts the middle too.
const NAMES_ARE_CUT: gtk::pango::EllipsizeMode = gtk::pango::EllipsizeMode::Middle;
