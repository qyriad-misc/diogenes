//! The header of the list.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use diogenes_kde_toolkit::{KdeItemModel, KdeQtObjectGone, KdeQtParented, KdeSortOrder, KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, qt};
use diogenes_plan::kde::{KdeColumnPlan, KdeColumnWidth};
use diogenes_plan::{ColumnThere, KeptColumns};
use diogenes_store::SortSpec;
use diogenes_ui_model::{CollectionDeclaration, ColumnId, ColumnSort, SortDirection};

/// Which of the planned columns are there, in the plan's order, which is not the one in which somebody sees them. Those that are not are not in the model either: Qt's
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
    /// Every column, those that are not there too, in the order that somebody has made of the plan's.
    order: RefCell<Vec<usize>>,
    /// How wide each was when it was put away, from when somebody has dragged an edge.
    put_away_at: RefCell<Vec<Option<u32>>>,
    /// Nobody has dragged a header yet, so the widths are the plan's.
    widths_are_the_plans: Cell<bool>,
    /// This module is changing a width, a place or the arrow itself.
    asserting: Cell<bool>,
    /// Is told what somebody did to them.
    changed: RefCell<Option<KdeColumnsFollower>>,
}

struct KdeColumnsFollower(Rc<dyn Fn(KdeUiThread)>);

impl fmt::Debug for KdeColumnsFollower {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KdeColumnsFollower(…)")
    }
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
        let columns = Rc::new(Self {
            declaration,
            planned: planned.to_vec(),
            there,
            view,
            order: RefCell::new((0..planned.len()).collect()),
            put_away_at: RefCell::new(vec![None; planned.len()]),
            widths_are_the_plans: Cell::new(true),
            asserting: Cell::new(false),
            changed: RefCell::default(),
        });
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
        view.on_column_resized(ui, move |ui, _column, _width| {
            if let Some(columns) = weak.upgrade().filter(|columns| !columns.asserting.get()) {
                columns.widths_are_the_plans.set(false);
                columns.say_that_they_changed(ui);
            }
        })?;
        let weak = Rc::downgrade(&columns);
        view.on_column_moved(ui, move |ui| {
            if let Some(columns) = weak.upgrade().filter(|columns| !columns.asserting.get()) {
                let _ = columns.take_the_order_over(ui); // Gone: as above.
                columns.say_that_they_changed(ui);
            }
        })?;
        Ok(columns)
    }

    /// The columns that somebody may put away or ask for, by their place in the plan, each with whether it is there. Not the
    /// one that has the icon (`KdeColumnPlan::initially_visible`).
    pub(super) fn on_offer(&self) -> impl Iterator<Item = (usize, &KdeColumnPlan, bool)> {
        self.planned.iter().enumerate().filter(|(_, planned)| !planned.shows_icon).map(|(at, planned)| (at, planned, self.there.number(at).is_some()))
    }

    /// Runs `changed` whenever somebody has put one away or asked for it, moved it, or made it wider or narrower.
    pub(super) fn follow(&self, changed: impl Fn(KdeUiThread) + 'static) {
        *self.changed.borrow_mut() = Some(KdeColumnsFollower(Rc::new(changed)));
    }

    fn say_that_they_changed(&self, ui: KdeUiThread) {
        let changed = self.changed.borrow().as_ref().map(|follower| Rc::clone(&follower.0));
        if let Some(changed) = changed {
            changed(ui);
        }
    }

    /// Every column, those that are not there too, as somebody has left them. None has a width before one was given to any.
    pub(super) fn as_they_stand(&self, ui: KdeUiThread) -> Result<Vec<ColumnThere>, KdeQtObjectGone> {
        let order = self.order.borrow().clone();
        let stand = order.into_iter().map(|planned| {
            let number = self.there.number(planned);
            let width = match number {
                _ if self.widths_are_the_plans.get() => None,
                Some(number) => u32::try_from(self.view.column_width(ui, number)?).ok().filter(|width| *width > 0),
                None => self.put_away_at.borrow()[planned],
            };
            Ok(ColumnThere { column: self.planned[planned].column, is_there: number.is_some(), width })
        });
        stand.collect()
    }

    /// Has them be what was kept of others, or with nothing kept what the plan says. `complain` is told what in it makes no sense.
    /// The model has nothing selected meanwhile, as for [`put`](Self::put).
    pub(super) fn begin_with(&self, ui: KdeUiThread, model: &KdeItemModel, kept: &KeptColumns, complain: impl Fn(&dyn fmt::Display)) -> Result<(), KdeQtObjectGone> {
        let planned: Vec<(ColumnId, bool)> = self.planned.iter().map(|planned| (planned.column, planned.initially_visible)).collect();
        // Which column identifies an entry is a hint, which a realiser cannot read; its icon is what the plan made of it.
        let Some(identifying) = self.planned.iter().find(|planned| planned.shows_icon).or(self.planned.first()) else { return Ok(()) };
        let (wanted, problems) = kept.against(&planned, identifying.column);
        problems.iter().for_each(|problem| complain(problem));

        let places: Vec<usize> = wanted.iter().filter_map(|wanted| self.planned.iter().position(|planned| planned.column == wanted.column)).collect();
        for (&planned, wanted) in places.iter().zip(&wanted) {
            self.put_in_or_take_out(ui, model, planned, wanted.is_there);
            self.put_away_at.borrow_mut()[planned] = wanted.width;
        }
        self.widths_are_the_plans.set(wanted.iter().all(|wanted| wanted.width.is_none()));
        *self.order.borrow_mut() = places;
        self.stand_in_order(ui)?;
        self.asserting.set(true);
        let laid_out = (0..self.planned.len()).try_for_each(|planned| self.take_its_width(ui, planned));
        self.asserting.set(false);
        laid_out?;
        self.share_out(ui)
    }

    /// One more, or one fewer. The model has nothing selected meanwhile ([`KdeItemModel::insert_column`]). One that comes back
    /// stands where it stood.
    pub(super) fn put(&self, ui: KdeUiThread, model: &KdeItemModel, planned: usize, there: bool) -> Result<(), KdeQtObjectGone> {
        let number = self.there.number(planned);
        if number.is_some() == there {
            return Ok(());
        }
        if let Some(number) = number.filter(|_| !self.widths_are_the_plans.get()) {
            self.put_away_at.borrow_mut()[planned] = u32::try_from(self.view.column_width(ui, number)?).ok().filter(|width| *width > 0);
        }
        self.put_in_or_take_out(ui, model, planned, there);
        self.asserting.set(true);
        let laid_out = self.take_its_width(ui, planned);
        self.asserting.set(false);
        laid_out?;
        self.stand_in_order(ui)?;
        self.share_out(ui)?;
        self.say_that_they_changed(ui);
        Ok(())
    }

    /// In the model it goes by the plan's order, so that the first column stays the first: `stand_in_order` has the header say
    /// otherwise.
    fn put_in_or_take_out(&self, ui: KdeUiThread, model: &KdeItemModel, planned: usize, there: bool) {
        // A header that gets a section or loses one says of others that they were resized, and moved.
        self.asserting.set(true);
        match (self.there.number(planned), there) {
            (Some(number), false) => model.remove_column(ui, number, || {
                self.there.0.borrow_mut().remove(number);
            }),
            (None, true) => {
                let number = self.there.0.borrow().iter().filter(|other| **other < planned).count();
                model.insert_column(ui, number, || self.there.0.borrow_mut().insert(number, planned));
            }
            _ => {}
        }
        self.asserting.set(false);
    }

    /// Has the header show those that are there in the order that is somebody's.
    fn stand_in_order(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let numbers: Vec<usize> = self.order.borrow().iter().filter_map(|planned| self.there.number(*planned)).collect();
        self.asserting.set(true);
        let moved = numbers.into_iter().enumerate().try_for_each(|(place, number)| self.view.move_column(ui, number, place));
        self.asserting.set(false);
        moved
    }

    /// Somebody has dragged one. Those that are not there stay behind the one that they stood behind.
    fn take_the_order_over(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let shown: Vec<usize> = self.view.columns_as_they_stand(ui)?.into_iter().filter_map(|number| self.there.planned(number)).collect();
        let order = moved_among_the_shown(&self.order.borrow(), &shown);
        *self.order.borrow_mut() = order;
        Ok(())
    }

    /// The one that somebody gave it, or else the plan's.
    fn take_its_width(&self, ui: KdeUiThread, planned: usize) -> Result<(), KdeQtObjectGone> {
        let given = self.put_away_at.borrow()[planned].filter(|_| !self.widths_are_the_plans.get());
        match (self.there.number(planned), given, self.planned[planned].width) {
            (Some(number), Some(width), _) | (Some(number), None, KdeColumnWidth::Pixels(width)) => {
                self.view.set_column_width(ui, number, i32::try_from(width).unwrap_or(i32::MAX))
            }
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

/// `order` has all, and those of them in `shown` stand like that now. Another stays behind the one that it stood behind.
fn moved_among_the_shown(order: &[usize], shown: &[usize]) -> Vec<usize> {
    let mut moved: Vec<usize> = order.iter().copied().take_while(|column| !shown.contains(column)).collect();
    for column in shown {
        moved.push(*column);
        let after = order.iter().skip_while(|other| *other != column).skip(1);
        moved.extend(after.take_while(|other| !shown.contains(other)));
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::moved_among_the_shown;

    #[test]
    fn a_column_that_is_not_there_stays_behind_the_one_it_stood_behind() {
        // 1 and 4 are not there, and 3 was dragged before 2.
        assert_eq!(moved_among_the_shown(&[0, 1, 2, 3, 4, 5], &[0, 3, 2, 5]), [0, 1, 3, 4, 2, 5]);
        assert_eq!(moved_among_the_shown(&[1, 0, 2], &[2, 0]), [1, 2, 0], "nothing was before it");
        assert_eq!(moved_among_the_shown(&[0, 1, 2], &[0, 1, 2]), [0, 1, 2]);
    }
}
