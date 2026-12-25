//! The widget in one cell of the view.

use diogenes_plan::gnome::GnomeColumnPlan;
use diogenes_ui_model::{CellValueType, CollectionDeclaration, ColumnAlignment, ColumnDeclaration, ColumnId};
use diogenes_store::{CellKind, CellValue, CollectionSnapshot, EntryId};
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
    pub declaration: &'static CollectionDeclaration,
    pub column: &'static ColumnDeclaration,
    /// The column a row is known by: it has the row's icon, and its text is not dimmed.
    pub names_the_row: bool,
    pub format: std::rc::Rc<std::cell::Cell<GnomeCellFormat>>,
}

impl GnomeColumnCells {
    pub fn new(
        model: &GnomeCollectionModel,
        declaration: &'static CollectionDeclaration,
        column: &'static ColumnDeclaration,
        plan: &GnomeColumnPlan,
        format: std::rc::Rc<std::cell::Cell<GnomeCellFormat>>,
    ) -> Self {
        Self { model: model.downgrade(), declaration, column, names_the_row: plan.shows_icon, format }
    }

    fn icon(&self, snapshot: &CollectionSnapshot, entry: EntryId) -> gtk::gio::Icon {
        format::icon(kind_of(snapshot, self.declaration, self.column.id, entry))
    }
}

/// What sort of thing an entry is. A snapshot says so only in a cell of a declared
/// `Kind` column. Without one, a folder is what can be gone into, and the rest are taken
/// for files of their name: a symbolic link then has a file's icon.
fn kind_of<'s>(snapshot: &'s CollectionSnapshot, declaration: &CollectionDeclaration, named_by: ColumnId, entry: EntryId) -> CellKind<'s> {
    let column = declaration.columns.iter().find(|column| column.value == CellValueType::Kind);
    if let Some(CellValue::Kind(kind)) = column.map(|column| snapshot.cell(entry, column.id)) {
        return kind;
    }
    match snapshot.cell(entry, named_by) {
        _ if snapshot.is_expandable(entry) => CellKind::Directory,
        CellValue::Text(name) => CellKind::File { name },
        _ => CellKind::File { name: "" },
    }
}

mod imp {
    use std::cell::{OnceCell, RefCell};

    use gtk::glib;
    use gtk::subclass::prelude::*;

    use super::{GnomeColumnCells, GnomeRowObject};

    #[derive(Debug, Default)]
    pub struct GnomeCollectionCell {
        pub(super) column: OnceCell<GnomeColumnCells>,
        pub(super) icon: OnceCell<gtk::Image>,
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
            cell.append(&icon);
            cell.imp().icon.set(icon).expect("the cell is new");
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
            // As Files' other columns (nautilus-label-cell.c).
            label.add_css_class("dim-label");
            label.add_css_class("numeric");
        }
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
            icon.set_from_gicon(&column.icon(&snapshot, entry));
        }
    }
}

/// Between icon and name in Files (`nautilus-name-cell.blp`).
const ICON_SPACING: i32 = 6;
