//! The view's columns, from the plan and the declaration.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use diogenes_plan::gnome::{GnomeColumnPlan, GnomeColumnViewPlan, GnomeColumnWidth};
use diogenes_plan::render_label;
use diogenes_store::{CellValue, SortSpec, legible_text};
use diogenes_ui_model::{CollectionDeclaration, ColumnDeclaration, ColumnSort, PhraseDeclaration, SortDirection};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::cell::{GnomeCollectionCell, GnomeColumnCells};
use super::{GnomeCellFormat, GnomeCollectionModel, GnomeRowObject};

/// The header menu's actions are `columns.<wire id>`.
const COLUMN_ACTIONS: &str = "columns";

/// Puts the planned columns in the view.
pub(super) fn append_columns(
    view: &gtk::ColumnView,
    model: &GnomeCollectionModel,
    declaration: &'static CollectionDeclaration,
    plan: &GnomeColumnViewPlan,
    phrases: &[PhraseDeclaration],
    format: &Rc<Cell<GnomeCellFormat>>,
) {
    for planned in &*plan.columns {
        let Some(declared) = declaration.columns.iter().find(|column| column.id == planned.column) else {
            glib::g_critical!(
                "diogenes",
                "the plan has a column `{}` that the collection `{}` does not declare; it is left out. Regenerate the plan.",
                planned.column.0,
                declaration.id.0
            );
            continue;
        };
        let cells = GnomeColumnCells::new(model, declaration, declared, planned, Rc::clone(format));
        view.append_column(&column(planned, declared, cells, phrases));
    }
    offer_hidden_columns(view, plan, phrases);
}

fn column(
    planned: &GnomeColumnPlan,
    declared: &ColumnDeclaration,
    cells: GnomeColumnCells,
    phrases: &[PhraseDeclaration],
) -> gtk::ColumnViewColumn {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(move |_, item| view_cell(item).set_child(Some(&GnomeCollectionCell::new(cells.clone()))));
    factory.connect_bind(|_, item| {
        let item = view_cell(item);
        if let (Some(cell), Some(row)) = (item.child().and_downcast::<GnomeCollectionCell>(), item.item().and_downcast::<GnomeRowObject>()) {
            cell.bind(&row);
        }
    });
    factory.connect_unbind(|_, item| {
        if let Some(cell) = view_cell(item).child().and_downcast::<GnomeCollectionCell>() {
            cell.unbind();
        }
    });

    let column = gtk::ColumnViewColumn::builder()
        .id(planned.column.0)
        .title(render_label(&planned.title, phrases))
        .factory(&factory)
        .resizable(true)
        .visible(planned.initially_visible)
        .build();
    match planned.width {
        GnomeColumnWidth::Expand => column.set_expand(true),
        GnomeColumnWidth::Fixed(pixels) => column.set_fixed_width(i32::try_from(pixels).unwrap_or(i32::MAX)),
    }
    if declared.sort != ColumnSort::NotSortable {
        column.set_sorter(Some(&token_sorter()));
    }
    column
}

fn view_cell(item: &glib::Object) -> &gtk::ColumnViewCell {
    item.downcast_ref().expect("the factory of a GtkColumnViewColumn is given GtkColumnViewCells")
}

/// Makes a header clickable, which GTK does for a column with a sorter, and is
/// never asked to compare: no `GtkSortListModel` exists (0010 D4.6).
fn token_sorter() -> gtk::CustomSorter {
    gtk::CustomSorter::new(|_, _| {
        glib::g_critical!(
            "diogenes",
            "GTK was made to sort a collection. The store sorts, and a header only asks it to; look for a GtkSortListModel over the adapter's model."
        );
        gtk::Ordering::Equal
    })
}

/// A column that is not there from the start is offered in the menu of every
/// header, and can be put away again there.
fn offer_hidden_columns(view: &gtk::ColumnView, plan: &GnomeColumnViewPlan, phrases: &[PhraseDeclaration]) {
    let menu = gio::Menu::new();
    let actions = gio::SimpleActionGroup::new();
    let columns = columns_of(view);
    for planned in plan.columns.iter().filter(|planned| !planned.initially_visible) {
        let Some(column) = columns.iter().find(|column| column.id().as_deref() == Some(planned.column.0)) else { continue };
        actions.add_action(&gio::PropertyAction::new(planned.column.0, column, "visible"));
        menu.append(Some(&render_label(&planned.title, phrases)), Some(&format!("{COLUMN_ACTIONS}.{}", planned.column.0)));
    }
    if menu.n_items() > 0 {
        view.insert_action_group(COLUMN_ACTIONS, Some(&actions));
        columns.iter().for_each(|column| column.set_header_menu(Some(&menu)));
    }
}

fn columns_of(view: &gtk::ColumnView) -> Vec<gtk::ColumnViewColumn> {
    view.columns().iter::<gtk::ColumnViewColumn>().filter_map(Result::ok).collect()
}

/// Names each row after its entry for a screen reader, which otherwise hears of a row
/// without a name. Files does it the same way (`setup_row`, nautilus-list-view.c).
///
/// A row is named by the column that has its icon. Which column identifies an entry is a
/// hint, which a realiser cannot read; the icon is what the plan made of it.
pub(super) fn row_factory(model: &GnomeCollectionModel, plan: &GnomeColumnViewPlan) -> gtk::SignalListItemFactory {
    let named_by = plan.columns.iter().find(|column| column.shows_icon).or(plan.columns.first()).map(|column| column.column);
    let model = model.downgrade();
    let factory = gtk::SignalListItemFactory::new();
    let bound: Rc<RefCell<HashMap<gtk::ColumnViewRow, (GnomeRowObject, glib::SignalHandlerId)>>> = Rc::default();

    let binding = Rc::clone(&bound);
    factory.connect_bind(move |_, item| {
        let Some((view_row, row)) = item.downcast_ref::<gtk::ColumnViewRow>().and_then(|item| Some((item, item.item().and_downcast::<GnomeRowObject>()?)))
        else {
            return;
        };
        let (weak, model, entry) = (view_row.downgrade(), model.clone(), row.entry());
        let name = move || {
            let snapshot = model.upgrade().and_then(|model| model.shown_snapshot());
            if let (Some(view_row), Some(snapshot), Some(column)) = (weak.upgrade(), snapshot, named_by)
                && let CellValue::Text(name) = snapshot.cell(entry, column)
            {
                view_row.set_accessible_label(&legible_text(name));
            }
        };
        name();
        let handler = row.connect_values_changed(name);
        binding.borrow_mut().insert(view_row.clone(), (row, handler));
    });
    factory.connect_unbind(move |_, item| {
        let gone = item.downcast_ref::<gtk::ColumnViewRow>().and_then(|item| bound.borrow_mut().remove(item));
        if let Some((row, handler)) = gone {
            row.disconnect(handler);
        }
    });
    factory
}

/// What the header says the order is.
pub(super) fn header_sort(view: &gtk::ColumnView, declaration: &CollectionDeclaration) -> Option<SortSpec> {
    let sorter = view.sorter().and_downcast::<gtk::ColumnViewSorter>()?;
    let id = sorter.primary_sort_column()?.id()?;
    let column = declaration.columns.iter().find(|column| column.id.0 == id)?.id;
    let direction = match sorter.primary_sort_order() {
        gtk::SortType::Descending => SortDirection::Descending,
        _ => SortDirection::Ascending,
    };
    Some(SortSpec { column, direction })
}

/// Puts the arrow where `sort` says.
pub(super) fn show_sort(view: &gtk::ColumnView, sort: SortSpec) {
    let column = columns_of(view).into_iter().find(|column| column.id().as_deref() == Some(sort.column.0));
    let direction = match sort.direction {
        SortDirection::Ascending => gtk::SortType::Ascending,
        SortDirection::Descending => gtk::SortType::Descending,
    };
    view.sort_by_column(column.as_ref(), direction);
}
