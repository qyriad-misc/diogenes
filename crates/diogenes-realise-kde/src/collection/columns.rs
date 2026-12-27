//! The header of the list.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use diogenes_kde_toolkit::{KdeItemModel, KdeQtObjectGone, KdeQtParented, KdeSortOrder, KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, qt};
use diogenes_plan::kde::{KdeColumnPlan, KdeColumnWidth};
use diogenes_store::SortSpec;
use diogenes_ui_model::{CollectionDeclaration, ColumnSort, SortDirection};

/// Which of the planned columns are there, in the plan's order. Those that are not are not in the model either: Qt's
/// accessibility tells a screen reader of a hidden column as if it were there (`docs/research/kde-first-window.md`).
///
/// Never borrowed across a call into the toolkit, which asks back.
#[derive(Debug)]
pub(super) struct KdeColumnsThere(RefCell<Vec<usize>>);

impl KdeColumnsThere {
    /// Those that are there until somebody says otherwise.
    pub(super) fn at_first(planned: &[KdeColumnPlan]) -> Rc<Self> {
        Rc::new(Self(RefCell::new((0..planned.len()).filter(|column| planned[*column].initially_visible).collect())))
    }

    pub(super) fn count(&self) -> usize {
        self.0.borrow().len()
    }

    /// Which of the plan's Qt means by this number.
    pub(super) fn planned(&self, number: usize) -> Option<usize> {
        self.0.borrow().get(number).copied()
    }

    /// By which number Qt knows this one of the plan's.
    pub(super) fn number(&self, planned: usize) -> Option<usize> {
        self.0.borrow().iter().position(|column| *column == planned)
    }
}

/// The planned columns, and the header.
#[derive(Debug)]
pub(super) struct KdeCollectionColumns {
    declaration: &'static CollectionDeclaration,
    planned: Vec<KdeColumnPlan>,
    there: Rc<KdeColumnsThere>,
    view: KdeQtParented<qt::QTreeView>,
    /// Nobody has dragged a header yet, so the widths are the plan's.
    widths_are_the_plans: Cell<bool>,
    /// This module is changing a width or the arrow itself.
    asserting: Cell<bool>,
}

impl KdeCollectionColumns {
    /// Lays the columns out as planned. The view has its model by now.
    pub(super) fn new(
        ui: KdeUiThread,
        view: KdeQtParented<qt::QTreeView>,
        declaration: &'static CollectionDeclaration,
        planned: &[KdeColumnPlan],
        there: Rc<KdeColumnsThere>,
    ) -> Result<Rc<Self>, KdeQtObjectGone> {
        let columns = Rc::new(Self { declaration, planned: planned.to_vec(), there, view, widths_are_the_plans: Cell::new(true), asserting: Cell::new(false) });
        let view = &columns.view;
        // Otherwise the last column takes what the plan gives to another.
        view.set_last_column_stretches(ui, false)?;
        for planned in 0..columns.planned.len() {
            columns.take_its_width(ui, planned)?;
        }
        columns.share_out(ui)?;

        let weak = Rc::downgrade(&columns);
        view.on_viewport_resized(ui, move |ui| {
            if let Some(columns) = weak.upgrade() {
                // Gone: the view is being deleted, and its widths with it.
                let _ = columns.share_out(ui);
            }
        })?;
        let weak = Rc::downgrade(&columns);
        view.on_column_resized(ui, move |_ui, _column, _width| {
            if let Some(columns) = weak.upgrade().filter(|columns| !columns.asserting.get()) {
                columns.widths_are_the_plans.set(false);
            }
        })?;
        Ok(columns)
    }

    /// The columns that somebody may put away or ask for, by their place in the plan, each with whether it is there. Not the
    /// one that has the icon (`KdeColumnPlan::initially_visible`).
    pub(super) fn on_offer(&self) -> impl Iterator<Item = (usize, &KdeColumnPlan, bool)> {
        self.planned.iter().enumerate().filter(|(_, planned)| !planned.shows_icon).map(|(at, planned)| (at, planned, self.there.number(at).is_some()))
    }

    /// One more, or one fewer. The model has nothing selected meanwhile ([`KdeItemModel::insert_column`]).
    pub(super) fn put(&self, ui: KdeUiThread, model: &KdeItemModel, planned: usize, there: bool) -> Result<(), KdeQtObjectGone> {
        if self.there.number(planned).is_some() == there {
            return Ok(());
        }
        // A header that gets a section or loses one says of others that they were resized.
        self.asserting.set(true);
        match self.there.number(planned) {
            Some(number) => model.remove_column(ui, number, || {
                self.there.0.borrow_mut().remove(number);
            }),
            None => {
                let number = self.there.0.borrow().iter().filter(|other| **other < planned).count();
                model.insert_column(ui, number, || self.there.0.borrow_mut().insert(number, planned));
            }
        }
        let laid_out = self.take_its_width(ui, planned);
        self.asserting.set(false);
        laid_out?;
        self.share_out(ui)
    }

    fn take_its_width(&self, ui: KdeUiThread, planned: usize) -> Result<(), KdeQtObjectGone> {
        match (self.there.number(planned), self.planned[planned].width) {
            (Some(number), KdeColumnWidth::Pixels(width)) => self.view.set_column_width(ui, number, i32::try_from(width).unwrap_or(i32::MAX)),
            _ => Ok(()),
        }
    }

    /// `Remaining` is what the others leave, and goes on being that while the window
    /// changes, "until the user changes it". From then on all widths are the user's,
    /// as in Dolphin: a column that went on taking the rest would move the edge away
    /// from under the pointer.
    fn share_out(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        if !self.widths_are_the_plans.get() {
            return Ok(());
        }
        let mut left = self.view.viewport_width(ui)?;
        let mut takes_the_rest = Vec::new();
        for (number, planned) in self.planned.iter().enumerate().filter_map(|(at, planned)| Some((self.there.number(at)?, planned))) {
            match planned.width {
                KdeColumnWidth::Pixels(_) => left -= self.view.column_width(ui, number)?,
                KdeColumnWidth::Remaining => takes_the_rest.push(number),
            }
        }

        let share = left / i32::try_from(takes_the_rest.len()).unwrap_or(i32::MAX).max(1);
        self.asserting.set(true);
        for number in takes_the_rest {
            if share > 0 {
                self.view.set_column_width(ui, number, share)?;
            }
        }
        self.asserting.set(false);
        Ok(())
    }

    /// What a click on this column asks for. `None` for a column that is not
    /// declared sortable, and when it was not a click.
    pub(super) fn sort_asked(&self, column: usize, order: KdeSortOrder) -> Option<SortSpec> {
        let column = self.planned[self.there.planned(column)?].column;
        let declared = self.declaration.columns.iter().find(|declared| declared.id == column)?;
        let direction = match order {
            KdeSortOrder::Ascending => SortDirection::Ascending,
            KdeSortOrder::Descending => SortDirection::Descending,
        };
        (!self.asserting.get() && declared.sort != ColumnSort::NotSortable).then_some(SortSpec { column, direction })
    }

    /// Has the arrow say this.
    pub(super) fn show_sort(&self, ui: KdeUiThread, sort: SortSpec) -> Result<(), KdeQtObjectGone> {
        // A column that is sorted by and is not there has no place for an arrow.
        let column = self.planned.iter().position(|planned| planned.column == sort.column).and_then(|planned| self.there.number(planned));
        let order = match sort.direction {
            SortDirection::Ascending => KdeSortOrder::Ascending,
            SortDirection::Descending => KdeSortOrder::Descending,
        };
        let arrow = column.map(|column| (column, order));
        if self.view.sort_indicator(ui)? != arrow {
            self.asserting.set(true);
            let shown = self.view.set_sort_indicator(ui, arrow);
            self.asserting.set(false);
            shown?;
        }
        Ok(())
    }
}
