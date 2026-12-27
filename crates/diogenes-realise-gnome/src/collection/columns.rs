//! The view's columns, from the plan and the declaration.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use diogenes_plan::gnome::{GnomeColumnPlan, GnomeColumnViewPlan, GnomeColumnWidth};
use diogenes_plan::render_label;
use diogenes_store::{CellValue, Intent, SortSpec, legible_text};
use diogenes_ui_model::{CollectionDeclaration, ColumnDeclaration, ColumnSort, PhraseDeclaration, SortDirection};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::cell::{GnomeCollectionCell, GnomeColumnCells, GnomeColumnRoom, GnomeDoubtEmblem};
use super::model::GnomeCollectionSource;
use super::format::{CLOCK_FORMAT_KEY, desktop_interface_settings};
use super::{GnomeCellFormat, GnomeClockFormat, GnomeCollectionModel, GnomeRowObject};

/// The header menu's actions are `columns.<wire id>`.
const COLUMN_ACTIONS: &str = "columns";

/// Puts the planned columns in the view.
#[expect(clippy::too_many_arguments, reason = "one call, and each is something else of what a column is made of")]
pub(super) fn append_columns(
    view: &gtk::ColumnView,
    source: &GnomeCollectionSource,
    model: &GnomeCollectionModel,
    declaration: &'static CollectionDeclaration,
    plan: &GnomeColumnViewPlan,
    phrases: &[PhraseDeclaration],
    emblem: &GnomeDoubtEmblem,
    format: &Rc<Cell<GnomeCellFormat>>,
) {
    let mut rooms = Vec::new();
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
        let room = Rc::new(GnomeColumnRoom::new(planned.width, declared.value));
        let cells = GnomeColumnCells::new(model, declared, planned, Rc::clone(format), Rc::clone(&room), emblem.clone());
        let column = column(planned, declared, cells, phrases);
        let of_the_column = Rc::clone(&room);
        column.connect_fixed_width_notify(move |column| of_the_column.is_the_persons(column.fixed_width() != NOBODYS_WIDTH));
        view.append_column(&column);
        rooms.push(room);
    }
    measure_rooms(view, rooms, format.get());
    offer_columns(view, source, declaration, plan, phrases);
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
    // Every other width is what the cells ask for (`GnomeColumnRoom`). `fixed-width` is the person's.
    column.set_expand(matches!(planned.width, GnomeColumnWidth::Expand { .. }));
    if declared.sort != ColumnSort::NotSortable {
        column.set_sorter(Some(&token_sorter()));
    }
    column
}

/// GTK's word for a column whose edge nobody has dragged. A double click on the edge sets it again.
const NOBODYS_WIDTH: i32 = -1;

/// Measures what is to be measured now, and again when the font, the size of text or the clock's format is another
/// (0043 section 3).
fn measure_rooms(view: &gtk::ColumnView, rooms: Vec<Rc<GnomeColumnRoom>>, format: GnomeCellFormat) {
    let rooms: Rc<[Rc<GnomeColumnRoom>]> = rooms.into();
    let measure = |view: &gtk::ColumnView, rooms: &[Rc<GnomeColumnRoom>], format: GnomeCellFormat| {
        rooms.iter().for_each(|room| room.measure(view, format));
    };
    measure(view, &rooms, format);

    // GTK's settings and the desktop's outlive every window, so each closure goes when the view does.
    let desktop = desktop_interface_settings();
    let clock = Rc::new(Cell::new(format));
    for setting in ["notify::gtk-xft-dpi", "notify::gtk-font-name"] {
        let (rooms, clock) = (Rc::clone(&rooms), Rc::clone(&clock));
        view.settings().connect_closure(setting, false, glib::closure_local!(
            #[watch]
            view,
            move |_: gtk::Settings, _: glib::ParamSpec| measure(view, &rooms, clock.get())
        ));
    }
    if let Some(desktop) = desktop {
        desktop.connect_closure(&format!("changed::{CLOCK_FORMAT_KEY}"), false, glib::closure_local!(
            #[watch]
            view,
            move |desktop: gio::Settings, _: &str| {
                clock.set(GnomeCellFormat { clock: GnomeClockFormat::of(Some(&desktop)) });
                measure(view, &rooms, clock.get());
            }
        ));
        // It tells of a change only while somebody holds it.
        view.connect_destroy(move |_| {
            let _held_until_now = &desktop;
        });
    }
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

/// Every column but the one with the icon is in the menu of every header, with a check mark while it is there: so whoever
/// finds the list too wide can put one away (0043 section 5). A list that was sorted by one that is put away is
/// sorted anew, since nothing would say any more by what it is.
fn offer_columns(view: &gtk::ColumnView, source: &GnomeCollectionSource, declaration: &'static CollectionDeclaration, plan: &GnomeColumnViewPlan, phrases: &[PhraseDeclaration]) {
    let menu = gio::Menu::new();
    let actions = gio::SimpleActionGroup::new();
    let columns = columns_of(view);
    let by_name = plan.columns.iter().find(|planned| planned.shows_icon).map(|planned| planned.column);
    for planned in plan.columns.iter().filter(|planned| !planned.shows_icon) {
        let Some(column) = columns.iter().find(|column| column.id().as_deref() == Some(planned.column.0)) else { continue };
        actions.add_action(&gio::PropertyAction::new(planned.column.0, column, "visible"));
        menu.append(Some(&render_label(&planned.title, phrases)), Some(&format!("{COLUMN_ACTIONS}.{}", planned.column.0)));

        let (store, document, collection, column_id) = (source.store.clone(), source.document, source.collection, planned.column);
        let (default_column, default_direction) = declaration.default_sort;
        let instead = if default_column == column_id {
            by_name.map(|column| SortSpec { column, direction: SortDirection::Ascending })
        } else {
            Some(SortSpec { column: default_column, direction: default_direction })
        };
        column.connect_visible_notify(move |column| {
            let is_sorted_by_it = || store.with(|store| store.view().sort_requested(document, collection).is_some_and(|sort| sort.column == column_id));
            if let Some(sort) = instead.filter(|_| !column.is_visible() && is_sorted_by_it()) {
                store.dispatch(Intent::SortRequested { document, collection, sort });
            }
        });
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
pub(super) fn row_factory(model: &GnomeCollectionModel, plan: &GnomeColumnViewPlan, emblem: &GnomeDoubtEmblem) -> gtk::SignalListItemFactory {
    let named_by = plan.columns.iter().find(|column| column.shows_icon).or(plan.columns.first()).map(|column| column.column);
    let model = model.downgrade();
    let in_doubt: Rc<str> = emblem.meaning.as_str().into();
    let factory = gtk::SignalListItemFactory::new();
    let bound: Rc<RefCell<HashMap<gtk::ColumnViewRow, (GnomeRowObject, glib::SignalHandlerId)>>> = Rc::default();

    let binding = Rc::clone(&bound);
    factory.connect_bind(move |_, item| {
        let Some((view_row, row)) = item.downcast_ref::<gtk::ColumnViewRow>().and_then(|item| Some((item, item.item().and_downcast::<GnomeRowObject>()?)))
        else {
            return;
        };
        let (weak, model, entry, in_doubt) = (view_row.downgrade(), model.clone(), row.entry(), Rc::clone(&in_doubt));
        let name = move || {
            let snapshot = model.upgrade().and_then(|model| model.shown_snapshot());
            if let (Some(view_row), Some(snapshot), Some(column)) = (weak.upgrade(), snapshot, named_by)
                && let CellValue::Text(name) = snapshot.cell(entry, column)
            {
                view_row.set_accessible_label(&legible_text(name));
                view_row.set_accessible_description(if snapshot.is_in_doubt(entry) { &in_doubt } else { "" });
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
