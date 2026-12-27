//! What a pointer does to the titles of a list's columns, by commands: sorting, and choosing columns in a dialog (0056).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use adw::prelude::*;
use diogenes_plan::ColumnThere;
use diogenes_plan::gnome::{GnomeCatalogAction, GnomeColumnChooserPlan, GnomeColumnViewPlan};
use diogenes_store::{DocumentId, Intent, SortSpec, StoreHandle, StoreView};
use diogenes_ui_model::ColumnId;
use gtk::{gio, glib};

use crate::collection::GnomeListColumns;
use crate::setting_storage::GnomeWindowMemory;
use crate::wording::GnomeWording;

/// The `GAction`s of one window with which its list is sorted and its columns are chosen.
///
/// What they show follows the store and the list, and is never kept here: the marked item is the column that is sorted by, whoever
/// asked for it.
#[derive(Debug)]
pub(crate) struct GnomeColumnCommands {
    actions: Vec<(GnomeCatalogAction, gio::SimpleAction)>,
    /// Of the list that the window shows.
    columns: RefCell<Weak<GnomeListColumns>>,
}

impl GnomeColumnCommands {
    pub(crate) fn of(catalog: &[(GnomeCatalogAction, gio::SimpleAction)]) -> Rc<Self> {
        let is_ours = |action| matches!(action, GnomeCatalogAction::SortBy(..) | GnomeCatalogAction::SortDirection(..) | GnomeCatalogAction::ChooseColumns(_));
        let actions: Vec<_> = catalog.iter().filter(|(action, _)| is_ours(*action)).cloned().collect();
        actions.iter().for_each(|(_, action)| action.set_enabled(false));
        Rc::new(Self { actions, columns: RefCell::default() })
    }

    /// The window has another list, which is of this document.
    pub(crate) fn take(self: &Rc<Self>, columns: &Rc<GnomeListColumns>, store: &StoreHandle, document: DocumentId) {
        self.columns.replace(Rc::downgrade(columns));
        let (weak, store) = (Rc::downgrade(self), store.clone());
        columns.follow(move |_| {
            if let Some(this) = weak.upgrade() {
                store.with(|store| this.show(store.view(), Some(document)));
            }
        });
    }

    pub(crate) fn show(&self, view: StoreView<'_>, document: Option<DocumentId>) {
        let columns = self.columns.borrow().upgrade();
        // One that could not be read has a page in place of the list, and nothing there to sort.
        let document = document.filter(|document| view.has_a_list(*document));
        for (command, action) in &self.actions {
            let sort = |collection| view.sort_requested(document?, collection).copied();
            let state = match *command {
                GnomeCatalogAction::SortBy(collection, column) => {
                    let sort = sort(collection);
                    action.set_enabled(sort.is_some() && columns.as_ref().is_some_and(|columns| columns.can_be_sorted_by(column)));
                    sort.map(|sort| sort.column.0)
                }
                GnomeCatalogAction::SortDirection(collection, _) => {
                    let sort = sort(collection);
                    action.set_enabled(sort.is_some());
                    sort.and_then(|sort| GnomeCatalogAction::SortDirection(collection, sort.direction).target())
                }
                _ => {
                    action.set_enabled(columns.is_some() && document.is_some());
                    None
                }
            };
            if let Some(state) = state {
                action.set_state(&state.to_variant());
            }
        }
    }

    /// Sorts by the column in the direction that is in force, or in the direction by the column that is.
    pub(crate) fn sort(command: GnomeCatalogAction, store: &StoreHandle, document: DocumentId) {
        let (GnomeCatalogAction::SortBy(collection, _) | GnomeCatalogAction::SortDirection(collection, _)) = command else { return };
        let Some(now) = store.with(|store| store.view().sort_requested(document, collection).copied()) else { return };
        let wanted = match command {
            GnomeCatalogAction::SortBy(_, column) => SortSpec { column, ..now },
            GnomeCatalogAction::SortDirection(_, direction) => SortSpec { direction, ..now },
            _ => now,
        };
        if wanted != now {
            store.dispatch(Intent::SortRequested { document, collection, sort: wanted });
        }
    }
}

/// The dialog of [`GnomeColumnChooserPlan`].
///
/// It keeps nothing of its own: a switch or a button changes the list, and the rows follow the list.
#[derive(Debug)]
struct GnomeColumnChooser {
    columns: Weak<GnomeListColumns>,
    list: gtk::ListBox,
    rows: Vec<GnomeColumnRow>,
}

#[derive(Debug)]
struct GnomeColumnRow {
    column: ColumnId,
    row: adw::ActionRow,
    is_there: gtk::Switch,
    up: gtk::Button,
    down: gtk::Button,
    /// Where it stands among the rows.
    place: Rc<Cell<usize>>,
}

/// Presents it on `window`, for the list that has `columns`. Whoever takes the list away closes it.
pub(crate) fn choose_columns(
    window: &adw::ApplicationWindow,
    list: &'static GnomeColumnViewPlan,
    chooser: &'static GnomeColumnChooserPlan,
    columns: &Rc<GnomeListColumns>,
    memory: &GnomeWindowMemory,
    wording: GnomeWording,
) -> adw::Dialog {
    let rows: Vec<_> = (list.columns.iter().filter(|planned| planned.column != columns.identifying()))
        .map(|planned| GnomeColumnRow::new(planned.column, &wording.plain(&planned.title), chooser, wording))
        .collect();
    let boxed = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).css_classes(["boxed-list"]).build();
    rows.iter().for_each(|row| boxed.append(&row.row));

    boxed.set_margin_top(12);
    boxed.set_margin_bottom(12);
    boxed.set_margin_start(12);
    boxed.set_margin_end(12);
    boxed.set_valign(gtk::Align::Start);
    let scrolled = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).child(&boxed).build();
    let content = adw::ToolbarView::builder().content(&scrolled).build();
    content.add_top_bar(&adw::HeaderBar::new());
    if let Some(kept) = &list.column_memory {
        // In a bar, because the rows are higher than the dialog: at the end of what scrolls nobody would know of it.
        let reset = gtk::Button::builder().label(wording.plain(&kept.reset)).halign(gtk::Align::Center).margin_top(12).margin_bottom(12).build();
        let (of_the_list, memory) = (Rc::downgrade(columns), memory.clone());
        reset.connect_clicked(move |_| {
            if let Some(columns) = of_the_list.upgrade() {
                memory.reset_columns(&columns, kept);
            }
        });
        content.add_bottom_bar(&reset);
    }
    let this = Rc::new(GnomeColumnChooser { columns: Rc::downgrade(columns), list: boxed, rows });
    let dialog = adw::Dialog::builder().title(wording.plain(&chooser.title)).content_width(400).child(&content).build();

    this.connect();
    this.show(&columns.there());
    let weak = Rc::downgrade(&this);
    columns.follow(move |there| {
        if let Some(this) = weak.upgrade() {
            this.show(there);
        }
    });
    // It lasts as long as the dialog.
    dialog.connect_closed(move |_| {
        let _held_until_now = &this;
    });
    dialog.present(Some(window));
    dialog
}

impl GnomeColumnRow {
    fn new(column: ColumnId, title: &str, chooser: &GnomeColumnChooserPlan, wording: GnomeWording) -> Self {
        let button = |icon: &str, words: String| {
            let button = gtk::Button::builder().icon_name(icon).tooltip_text(&words).valign(gtk::Align::Center).css_classes(["flat"]).build();
            button.update_property(&[gtk::accessible::Property::Label(&words)]);
            button
        };
        let is_there = gtk::Switch::builder().valign(gtk::Align::Center).build();
        let up = button("go-up-symbolic", wording.plain(&chooser.move_up));
        let down = button("go-down-symbolic", wording.plain(&chooser.move_down));
        let row = adw::ActionRow::builder().title(title).use_markup(false).activatable_widget(&is_there).build();
        is_there.update_property(&[gtk::accessible::Property::Label(title)]);
        row.add_suffix(&up);
        row.add_suffix(&down);
        row.add_suffix(&is_there);
        Self { column, row, is_there, up, down, place: Rc::default() }
    }
}

impl GnomeColumnChooser {
    fn connect(self: &Rc<Self>) {
        let places: Vec<(adw::ActionRow, Rc<Cell<usize>>)> = self.rows.iter().map(|row| (row.row.clone(), Rc::clone(&row.place))).collect();
        self.list.set_sort_func(move |one, other| {
            let place = |row: &gtk::ListBoxRow| places.iter().find(|(other, _)| other.upcast_ref::<gtk::ListBoxRow>() == row).map(|(_, place)| place.get());
            place(one).cmp(&place(other)).into()
        });
        for (index, row) in self.rows.iter().enumerate() {
            let (columns, column) = (self.columns.clone(), row.column);
            row.is_there.connect_active_notify(move |switch| {
                if let Some(columns) = columns.upgrade() {
                    columns.show(column, switch.is_active());
                }
            });
            for (button, towards_the_end) in [(&row.up, false), (&row.down, true)] {
                let weak = Rc::downgrade(self);
                button.connect_clicked(move |_| {
                    if let Some(this) = weak.upgrade() {
                        this.step(index, towards_the_end);
                    }
                });
            }
        }
    }

    /// Whoever moves a row has the keyboard on the button, and goes on pressing it.
    fn step(&self, index: usize, towards_the_end: bool) {
        let (Some(columns), Some(GnomeColumnRow { column, row, up, down, .. })) = (self.columns.upgrade(), self.rows.get(index)) else { return };
        columns.step(*column, towards_the_end);
        let (pressed, other) = if towards_the_end { (down, up) } else { (up, down) };
        if !pressed.is_sensitive() {
            other.grab_focus();
        }
        // Its new place is known once the list has been laid out.
        let row = row.downgrade();
        glib::idle_add_local_once(move || {
            if let Some(row) = row.upgrade()
                && let Some(viewport) = row.ancestor(gtk::Viewport::static_type()).and_downcast::<gtk::Viewport>()
            {
                viewport.scroll_to(&row, None);
            }
        });
    }

    fn show(&self, there: &[ColumnThere]) {
        let in_order: Vec<_> = there.iter().filter(|there| self.rows.iter().any(|row| row.column == there.column)).collect();
        for row in &self.rows {
            let Some(place) = in_order.iter().position(|there| there.column == row.column) else { continue };
            row.place.set(place);
            row.is_there.set_active(in_order[place].is_there);
            row.up.set_sensitive(place > 0);
            row.down.set_sensitive(place + 1 < in_order.len());
        }
        self.list.invalidate_sort();
    }
}
