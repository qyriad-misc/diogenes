//! Which columns a list has and in what order: what a person makes of the plan's (0056).

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use diogenes_plan::gnome::GnomeColumnViewPlan;
use diogenes_plan::{ColumnThere, KeptColumns, PlannedSortOffer};
use diogenes_store::{Intent, SortSpec};
use diogenes_ui_model::{CollectionDeclaration, ColumnId, SortDirection};
use gtk::glib;
use gtk::prelude::*;

use super::columns::columns_of;
use super::model::GnomeCollectionSource;

/// The columns of one view.
///
/// Whoever changes them, the menu of a title, a drag, or the dialog, it is heard of here and nowhere else. A width is not: GNOME keeps none.
pub struct GnomeListColumns {
    view: glib::WeakRef<gtk::ColumnView>,
    source: GnomeCollectionSource,
    /// Each with whether it is there at first, in the plan's order.
    planned: Vec<(ColumnId, bool)>,
    /// The one that says which entry a row is, and so is always there. Which column identifies an entry is a hint, which a realiser
    /// cannot read; its icon is what the plan made of it.
    identifying: ColumnId,
    default_sort: SortSpec,
    offer: PlannedSortOffer,
    last: RefCell<Vec<ColumnThere>>,
    /// While several things are done of which only the outcome is meant.
    is_arranging: Cell<bool>,
    changed: RefCell<Vec<GnomeColumnsFollower>>,
}

type GnomeColumnsFollower = Rc<dyn Fn(&[ColumnThere])>;

impl GnomeListColumns {
    /// Of a view that has its columns.
    pub(super) fn of(view: &gtk::ColumnView, source: GnomeCollectionSource, declaration: &CollectionDeclaration, plan: &GnomeColumnViewPlan) -> Rc<Self> {
        let columns = columns_of(view);
        let is_in_the_view = |id: ColumnId| columns.iter().any(|column| column.id().as_deref() == Some(id.0));
        let planned: Vec<_> = plan.columns.iter().filter(|planned| is_in_the_view(planned.column)).map(|planned| (planned.column, planned.initially_visible)).collect();
        let identifying = plan.columns.iter().find(|planned| planned.shows_icon).or(plan.columns.first()).map_or(ColumnId(""), |planned| planned.column);
        let (column, direction) = declaration.default_sort;
        let this = Rc::new(Self {
            view: view.downgrade(),
            source,
            planned,
            identifying,
            default_sort: SortSpec { column, direction },
            offer: plan.sort_offer,
            last: RefCell::default(),
            is_arranging: Cell::new(false),
            changed: RefCell::default(),
        });
        this.last.replace(this.read().unwrap_or_default());

        for column in &columns {
            let weak = Rc::downgrade(&this);
            column.connect_visible_notify(move |_| {
                if let Some(this) = weak.upgrade() {
                    this.look();
                }
            });
        }
        let weak = Rc::downgrade(&this);
        view.columns().connect_items_changed(move |_, _, _, _| {
            if let Some(this) = weak.upgrade() {
                this.look();
            }
        });
        this
    }

    /// Every column, those that are not there too, in the order in which they stand.
    pub fn there(&self) -> Vec<ColumnThere> {
        self.last.borrow().clone()
    }

    /// Whether the list has the column now.
    pub fn is_there(&self, column: ColumnId) -> bool {
        self.last.borrow().iter().any(|there| there.column == column && there.is_there)
    }

    /// The one that nobody can put away.
    pub fn identifying(&self) -> ColumnId {
        self.identifying
    }

    /// Whether a command may sort by the column.
    pub fn can_be_sorted_by(&self, column: ColumnId) -> bool {
        match self.offer {
            PlannedSortOffer::ShownColumns => self.is_there(column),
            PlannedSortOffer::EverySortable => true,
        }
    }

    /// Begins with what was kept, which was read under `key`.
    pub fn begin_with(&self, kept: &[String], key: &str) {
        let (kept, mut problems) = KeptColumns::read(kept);
        let (there, more) = kept.against(&self.planned, self.identifying);
        problems.extend(more);
        for problem in problems {
            glib::g_warning!("diogenes", "of the columns that are remembered as `{key}`: {problem}");
        }
        self.arrange(&there);
    }

    /// As the plan has them.
    pub fn as_planned(&self) {
        let (there, _) = KeptColumns::default().against(&self.planned, self.identifying);
        self.arrange(&there);
    }

    /// Shows or hides one.
    pub fn show(&self, column: ColumnId, is_there: bool) {
        if let Some(column) = self.column(column) {
            column.set_visible(is_there);
        }
    }

    /// Has the column change places with the next one before or after it, that is not there or is. The identifying one stays where
    /// it is.
    pub fn step(&self, column: ColumnId, towards_the_end: bool) {
        let mut there = self.there();
        let others: Vec<usize> = (0..there.len()).filter(|&at| there[at].column != self.identifying).collect();
        let Some(place) = others.iter().position(|&at| there[at].column == column) else { return };
        let other = if towards_the_end { place + 1 } else { place.wrapping_sub(1) };
        if let Some(&other) = others.get(other) {
            there.swap(others[place], other);
            self.arrange(&there);
        }
    }

    /// Calls it whenever they are others, or stand otherwise.
    pub fn follow(&self, changed: impl Fn(&[ColumnThere]) + 'static) {
        self.changed.borrow_mut().push(Rc::new(changed));
    }

    fn column(&self, id: ColumnId) -> Option<gtk::ColumnViewColumn> {
        columns_of(&self.view.upgrade()?).into_iter().find(|column| column.id().as_deref() == Some(id.0))
    }

    fn arrange(&self, wanted: &[ColumnThere]) {
        let Some(view) = self.view.upgrade() else { return };
        self.is_arranging.set(true);
        for (place, wanted) in (0..).zip(wanted) {
            let Some(column) = self.column(wanted.column) else { continue };
            column.set_visible(wanted.is_there);
            if view.columns().item(place).as_ref() != Some(column.upcast_ref()) {
                view.insert_column(place, &column);
            }
        }
        self.is_arranging.set(false);
        self.look();
    }

    /// `None`: GTK is moving one, and has taken it out for the time being.
    fn read(&self) -> Option<Vec<ColumnThere>> {
        let columns = columns_of(&self.view.upgrade()?);
        let there: Vec<_> = columns
            .iter()
            .filter_map(|column| {
                let id = column.id()?;
                let (planned, _) = self.planned.iter().find(|(planned, _)| planned.0 == id)?;
                Some(ColumnThere { column: *planned, is_there: column.is_visible(), width: None })
            })
            .collect();
        (there.len() == self.planned.len()).then_some(there)
    }

    fn look(&self) {
        if self.is_arranging.get() {
            return;
        }
        let Some(there) = self.read() else { return };
        if *self.last.borrow() == there {
            return;
        }
        self.last.replace(there.clone());
        self.sort_by_what_is_there();
        let changed = self.changed.borrow().clone();
        changed.iter().for_each(|changed| changed(&there));
    }

    /// A list that is sorted by a column that is not there is sorted anew, since nothing would say any more by what it is (0043 section 5).
    fn sort_by_what_is_there(&self) {
        let GnomeCollectionSource { store, document, collection } = &self.source;
        let Some(sorted_by) = store.with(|store| store.view().sort_requested(*document, *collection).map(|sort| sort.column)) else { return };
        if self.can_be_sorted_by(sorted_by) {
            return;
        }
        let sort = if self.can_be_sorted_by(self.default_sort.column) { self.default_sort } else { SortSpec { column: self.identifying, direction: SortDirection::Ascending } };
        store.dispatch(Intent::SortRequested { document: *document, collection: *collection, sort });
    }
}

impl fmt::Debug for GnomeListColumns {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GnomeListColumns").field("planned", &self.planned).field("last", &self.last).finish_non_exhaustive()
    }
}
