//! What the test programs of this crate share: an identity, rows to show, a
//! window that shows them.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use diogenes_kde_toolkit::{
    KdeApplication, KdeApplicationIdentity, KdeCellValue, KdeItemModel, KdeItemModelSource, KdeMainWindowMethods, KdeQtHandle,
    KdeQtParented, KdeRowId, KdeRowPlace, KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods, new_tree_view, new_xml_gui_window, qt,
};

pub const IDENTITY: KdeApplicationIdentity<'static> = KdeApplicationIdentity {
    component_name: "toolkit-against-qt",
    translation_domain: "toolkit-against-qt",
    display_name: "Toolkit Against Qt",
    version: "0.0.0",
    short_description: "The tests of diogenes-kde-toolkit",
    licence: "EUPL-1.2",
    copyright: "",
    homepage: "",
    authors: &[],
    organization_domain: "example.org",
    desktop_file_name: "org.example.toolkit-against-qt",
    bug_address: "https://example.org/bugs",
};

/// A liveness probe spelled as what it means here.
pub trait Alive: KdeQtHandle {
    fn is_alive(&self, ui: KdeUiThread) -> bool {
        self.raw(ui).is_ok()
    }
}
impl<H: KdeQtHandle> Alive for H {}

pub fn counting(counter: &Rc<Cell<u32>>) -> impl Fn(KdeUiThread) + 'static {
    let counter = Rc::clone(counter);
    move |_ui| counter.set(counter.get() + 1)
}

/// Rows as a list of children per parent, changed in place.
#[derive(Debug, Default)]
pub struct Rows {
    pub below: RefCell<HashMap<KdeRowId, Vec<KdeRowId>>>,
}

impl Rows {
    pub fn new(below: impl IntoIterator<Item = (usize, Vec<usize>)>) -> Rc<Self> {
        let below = below.into_iter().map(|(parent, rows)| (KdeRowId(parent), rows.into_iter().map(KdeRowId).collect()));
        Rc::new(Rows { below: RefCell::new(below.collect()) })
    }

    pub fn edit(&self, parent: KdeRowId, edit: impl FnOnce(&mut Vec<KdeRowId>)) {
        edit(self.below.borrow_mut().entry(parent).or_default());
    }
}

impl KdeItemModelSource for Rows {
    fn row_count(&self, parent: KdeRowId) -> usize {
        self.below.borrow().get(&parent).map_or(0, Vec::len)
    }

    fn column_count(&self) -> usize {
        2
    }

    fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId> {
        self.below.borrow().get(&parent)?.get(row).copied()
    }

    fn place_of(&self, wanted: KdeRowId) -> Option<KdeRowPlace> {
        self.below
            .borrow()
            .iter()
            .find_map(|(&parent, rows)| Some(KdeRowPlace { parent, row: rows.iter().position(|&row| row == wanted)? }))
    }

    fn cell(&self, row: KdeRowId, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
        match role {
            qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(format!("Muschel {} · {column}", row.0)),
            qt::QT_ITEMDATAROLE_DECORATIONROLE if column == 0 => KdeCellValue::ThemeIcon("folder".to_owned()),
            _ => KdeCellValue::Unset,
        }
    }

    fn heading(&self, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
        match role {
            qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(["Name", "Size"][column].to_owned()),
            _ => KdeCellValue::Unset,
        }
    }
}

/// Shown once, so that the view has laid out and painted: that is when Qt asks for everything.
pub fn view_of(ui: KdeUiThread, model: &KdeItemModel) -> KdeQtParented<qt::QTreeView> {
    let window = new_xml_gui_window(ui);
    let view = window.set_central_widget(ui, new_tree_view(ui)).unwrap();
    view.set_uniform_row_heights(ui, true).unwrap();
    view.set_selection_mode(ui, qt::QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION).unwrap();
    view.set_model(ui, model).unwrap();
    window.show(ui).unwrap();
    KdeApplication::process_events(ui);
    view
}
