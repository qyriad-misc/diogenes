//! The header of the list.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;
use std::time::{Duration, Instant};

use diogenes_kde_toolkit::{KdeApplication, KdeItemModel, KdeQtObjectGone, KdeQtParented, KdeSortOrder, KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, qt};
use diogenes_plan::kde::{KdeColumnPlan, KdeColumnWidth, KdeRowsLookedAt};
use diogenes_plan::{ColumnThere, KeptColumns};
use diogenes_store::SortSpec;
use diogenes_ui_model::{CollectionDeclaration, ColumnId, ColumnSort, SortDirection};

use super::KdeCellFormat;
use super::rows::KdeCollectionRows;
use crate::wording::report;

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

/// What a measurement of the names does with the one before it (0062 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum KdeNamesMeasured {
    /// The greater of the two holds: a folder was opened, and what is beside it is not to jump back and forth.
    OnlyWider,
    /// It counts for nothing.
    Anew,
}

/// The planned columns, and the header.
///
/// The column of the names is as wide as the greatest of what the names ask for, which is `asked`, and what the others leave. The others are as wide as
/// the widest text of their kind. One that somebody has dragged is as they made it, whatever the others are (0062 sections 3 and 4).
///
/// Nothing in here is borrowed across a call into the toolkit, which calls back.
#[derive(Debug)]
pub(super) struct KdeCollectionColumns {
    declaration: &'static CollectionDeclaration,
    planned: Vec<KdeColumnPlan>,
    there: Rc<KdeColumnsThere>,
    view: KdeQtParented<qt::QTreeView>,
    model: Rc<KdeItemModel>,
    rows: Rc<KdeCollectionRows>,
    /// Every column, those that are not there too, in the order that somebody has made of the plan's.
    order: RefCell<Vec<usize>>,
    /// The widest texts of the columns that are to be as wide as those. Of any other there are none.
    widest: Vec<Vec<String>>,
    /// How wide somebody has made each. Those that they have not touched are the plan's.
    dragged: RefCell<Vec<Option<i32>>>,
    /// What each asks for: a column of names what was measured last, and any other what its values take in the view's font, once that has been worked
    /// out. If somebody has dragged the names, what the rows in view cannot do without.
    asked: RefCell<Vec<Option<i32>>>,
    /// Somebody has an edge in their hand, as far as is known.
    is_being_dragged: Cell<bool>,
    /// How often the names were measured, and how long that took the last time.
    measured: Cell<(usize, Duration)>,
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
        model: Rc<KdeItemModel>,
        declaration: &'static CollectionDeclaration,
        planned: &[KdeColumnPlan],
        there: Rc<KdeColumnsThere>,
        rows: Rc<KdeCollectionRows>,
    ) -> Result<Rc<Self>, KdeQtObjectGone> {
        let columns = Rc::new(Self {
            widest: planned.iter().map(|planned| widest_texts(declaration, planned, rows.format())).collect(),
            declaration,
            planned: planned.to_vec(),
            there,
            view,
            model,
            rows,
            order: RefCell::new((0..planned.len()).collect()),
            dragged: RefCell::new(vec![None; planned.len()]),
            asked: RefCell::new(vec![None; planned.len()]),
            is_being_dragged: Cell::new(false),
            measured: Cell::default(),
            asserting: Cell::new(false),
            changed: RefCell::default(),
        });
        let view = &columns.view;
        // Otherwise the last column takes what the plan gives to another.
        view.set_last_column_stretches(ui, false)?;
        columns.lay_out(ui)?;

        let weak = Rc::downgrade(&columns);
        view.on_viewport_resized(ui, move |ui| {
            if let Some(columns) = weak.upgrade() {
                // Gone: the view is being deleted, and its widths with it.
                let _ = columns.lay_out(ui);
            }
        })?;
        let weak = Rc::downgrade(&columns);
        view.on_column_resized(ui, move |ui, column, width| {
            if let Some(columns) = weak.upgrade().filter(|columns| !columns.asserting.get()) {
                columns.was_dragged(ui, column, width);
            }
        })?;
        let weak = Rc::downgrade(&columns);
        view.on_edge_double_clicked(ui, move |ui, column| {
            if let Some(columns) = weak.upgrade() {
                let _ = columns.give_back(ui, column); // Gone: as above.
            }
        })?;
        let weak = Rc::downgrade(&columns);
        view.on_look_changed(ui, move |ui| {
            if let Some(columns) = weak.upgrade() {
                let _ = columns.look_changed(ui); // Gone: as above.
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

    /// The one that says which entry a row is, and so is always there. Which column identifies an entry is a hint, which a realiser cannot read; its icon is
    /// what the plan made of it. `None`: the plan has no column.
    pub(super) fn identifying(&self) -> Option<ColumnId> {
        self.planned.iter().find(|planned| planned.shows_icon).or(self.planned.first()).map(|planned| planned.column)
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

    /// Every column, those that are not there too, as somebody has left them. Only one that they have dragged has a width, which is the one that they
    /// gave it, also while it is wider for the sake of a row deep in a tree.
    pub(super) fn as_they_stand(&self) -> Vec<ColumnThere> {
        let dragged = self.dragged.borrow();
        let width = |planned: usize| dragged[planned].and_then(|width| u32::try_from(width).ok()).filter(|width| *width > 0);
        self.order.borrow().iter().map(|&planned| ColumnThere { column: self.planned[planned].column, is_there: self.there.number(planned).is_some(), width: width(planned) }).collect()
    }

    /// How often the names were measured, and how long that took the last time: for who looks at what one event costs.
    pub(super) fn names_measured(&self) -> (usize, Duration) {
        self.measured.get()
    }

    /// The person's from now on, and only that one. Nothing is laid out, or the edge would go from under the pointer.
    fn was_dragged(&self, ui: KdeUiThread, number: usize, width: i32) {
        let Some(planned) = self.there.planned(number) else { return };
        self.dragged.borrow_mut()[planned] = Some(width);
        if self.is_of_names(planned) {
            // What the rows in view need beside that is seen at the next occasion.
            self.asked.borrow_mut()[planned] = None;
        }
        self.is_being_dragged.set(KdeApplication::is_pointer_pressed(ui));
        self.say_that_they_changed(ui);
    }

    /// The plan's again: a double click on its edge. Qt has just made it as wide as what is in it, and that was no drag.
    fn give_back(&self, ui: KdeUiThread, number: usize) -> Result<(), KdeQtObjectGone> {
        let Some(planned) = self.there.planned(number) else { return Ok(()) };
        self.dragged.borrow_mut()[planned] = None;
        self.is_being_dragged.set(false);
        let laid_out = if self.is_of_names(planned) { self.measure_names(ui, KdeNamesMeasured::Anew) } else { self.lay_out(ui) };
        self.say_that_they_changed(ui);
        laid_out
    }

    /// Another font: every text has another width. What somebody has dragged is a distance on their screen, and stays.
    fn look_changed(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.asked.borrow_mut().fill(None);
        self.measure_names(ui, KdeNamesMeasured::Anew)
    }

    /// Has them be what was kept of others, or with nothing kept what the plan says. `complain` is told what in it makes no sense.
    /// The model has nothing selected meanwhile, as for [`put`](Self::put).
    pub(super) fn begin_with(&self, ui: KdeUiThread, kept: &KeptColumns, complain: impl Fn(&dyn fmt::Display)) -> Result<(), KdeQtObjectGone> {
        let planned: Vec<(ColumnId, bool)> = self.planned.iter().map(|planned| (planned.column, planned.initially_visible)).collect();
        let Some(identifying) = self.identifying() else { return Ok(()) };
        let (wanted, problems) = kept.against(&planned, identifying);
        problems.iter().for_each(|problem| complain(problem));

        let places: Vec<usize> = wanted.iter().filter_map(|wanted| self.planned.iter().position(|planned| planned.column == wanted.column)).collect();
        for (&planned, wanted) in places.iter().zip(&wanted) {
            self.put_in_or_take_out(ui, planned, wanted.is_there);
            self.dragged.borrow_mut()[planned] = wanted.width.and_then(|width| i32::try_from(width).ok());
        }
        *self.order.borrow_mut() = places;
        self.stand_in_order(ui)?;
        self.measure_names(ui, KdeNamesMeasured::Anew)
    }

    /// One more, or one fewer. The model has nothing selected meanwhile ([`KdeItemModel::insert_column`]). One that comes back
    /// stands where it stood.
    pub(super) fn put(&self, ui: KdeUiThread, planned: usize, there: bool) -> Result<(), KdeQtObjectGone> {
        if self.there.number(planned).is_some() == there {
            return Ok(());
        }
        self.put_in_or_take_out(ui, planned, there);
        self.stand_in_order(ui)?;
        self.measure_names(ui, KdeNamesMeasured::Anew)?;
        self.say_that_they_changed(ui);
        Ok(())
    }

    /// In the model it goes by the plan's order, so that the first column stays the first: `stand_in_order` has the header say
    /// otherwise.
    fn put_in_or_take_out(&self, ui: KdeUiThread, planned: usize, there: bool) {
        // A header that gets a section or loses one says of others that they were resized, and moved.
        self.asserting.set(true);
        match (self.there.number(planned), there) {
            (Some(number), false) => self.model.remove_column(ui, number, || {
                self.there.0.borrow_mut().remove(number);
            }),
            (None, true) => {
                let number = self.there.0.borrow().iter().filter(|other| **other < planned).count();
                self.model.insert_column(ui, number, || self.there.0.borrow_mut().insert(number, planned));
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

    fn is_of_names(&self, planned: usize) -> bool {
        matches!(self.planned[planned].width, KdeColumnWidth::Contents { .. })
    }

    /// Asks Qt how wide the names are, and lays the columns out. This is what costs something, and it is done once for each change of the rows by
    /// whoever makes them.
    pub(super) fn measure_names(&self, ui: KdeUiThread, how: KdeNamesMeasured) -> Result<(), KdeQtObjectGone> {
        for (planned, column) in self.planned.iter().enumerate() {
            let (KdeColumnWidth::Contents { rows_looked_at, least_characters }, Some(number)) = (column.width, self.there.number(planned)) else { continue };
            let dragged = self.dragged.borrow()[planned];
            let now = match dragged {
                Some(dragged) => self.needed_in_view(ui, number, least_characters, Some(dragged))?,
                None => {
                    let at_most = match rows_looked_at {
                        KdeRowsLookedAt::ToolkitsDefault => None,
                        KdeRowsLookedAt::AtMost { rows } => Some(rows),
                    };
                    let begun = Instant::now();
                    let widest = self.rows.all_alike_while(|| -> Result<_, KdeQtObjectGone> {
                        // Qt leaves out the last row of a list that is longer than what it looks at and stands at its end, and that is where `End` leads
                        // (`docs/research/kde-idiom-rules.md`).
                        let in_view = self.view.cells_in_view(ui, &self.model, number)?.into_iter().map(|cell| cell.indentation + cell.around_the_text + cell.text);
                        Ok(self.view.width_of_contents(ui, number, at_most)?.max(in_view.max()))
                    })?;
                    self.measured.set((self.measured.get().0 + 1, begun.elapsed()));
                    widest
                }
            };
            let mut asked = self.asked.borrow_mut();
            asked[planned] = match how {
                KdeNamesMeasured::Anew => now,
                KdeNamesMeasured::OnlyWider => now.max(asked[planned]),
            };
        }
        self.lay_out(ui)
    }

    /// Nobody has scrolled for a while. A row in view that has no room for as much of its name as the plan wants gets it, and only then is anything
    /// measured: a name that is merely long never moves a column under who scrolls. Says whether that was so.
    pub(super) fn scrolling_has_come_to_rest(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        for (planned, column) in self.planned.iter().enumerate() {
            let (KdeColumnWidth::Contents { least_characters, .. }, Some(number)) = (column.width, self.there.number(planned)) else { continue };
            let dragged = self.dragged.borrow()[planned];
            if self.needed_in_view(ui, number, least_characters, dragged)? > Some(self.view.column_width(ui, number)?) {
                self.measure_names(ui, KdeNamesMeasured::OnlyWider)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The greatest width without which a row in view is left with less of its name than so many characters, or than somebody's drag leaves to a row of
    /// the top level. So a drag holds exactly in a flat list, however narrow it is, and in a tree each level gets its indentation beside.
    fn needed_in_view(&self, ui: KdeUiThread, number: usize, least_characters: u32, dragged: Option<i32>) -> Result<Option<i32>, KdeQtObjectGone> {
        let least = self.view.characters(ui, least_characters)?;
        let top_level = self.view.indentation_of_the_top_level(ui)?;
        let needs = self.view.cells_in_view(ui, &self.model, number)?.into_iter().map(|cell| {
            let left_by_the_drag = dragged.map_or(i32::MAX, |dragged| dragged - top_level - cell.around_the_text);
            cell.indentation + cell.around_the_text + cell.text.min(least).min(left_by_the_drag)
        });
        Ok(needs.max())
    }

    /// How wide the plan has a column that is not of names, or its title if that is wider. What its values take is worked out once for each font.
    fn planned_width(&self, ui: KdeUiThread, planned: usize, number: usize) -> Result<i32, KdeQtObjectGone> {
        // Never kept: a title is wider from when the list says by what it is sorted.
        let title = self.view.width_of_title(ui, number)?;
        let known = self.asked.borrow()[planned];
        if let Some(known) = known {
            return Ok(known.max(title));
        }
        let of_its_values = match self.planned[planned].width {
            KdeColumnWidth::Characters(characters) => self.view.width_of_characters(ui, characters)?,
            KdeColumnWidth::WidestOfFormat if !self.widest[planned].is_empty() => self.view.width_of_widest_text(ui, &self.widest[planned])?,
            // A plan that C22 has refused. It was reported, and there is no number for it here.
            KdeColumnWidth::WidestOfFormat | KdeColumnWidth::Contents { .. } => 0,
        };
        self.asked.borrow_mut()[planned] = Some(of_its_values);
        Ok(of_its_values.max(title))
    }

    /// Gives every column its width. Asks no row for anything, so that the window can be resized without a cost.
    ///
    /// Nothing happens while somebody has an edge in their hand: it would go from under the pointer. The next occasion does it.
    fn lay_out(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        if self.is_being_dragged.get() && KdeApplication::is_pointer_pressed(ui) {
            return Ok(());
        }
        self.is_being_dragged.set(false);
        let was_asserting = self.asserting.replace(true);
        let laid_out = self.give_widths(ui);
        self.asserting.set(was_asserting);
        laid_out
    }

    fn give_widths(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let mut left = self.view.viewport_width(ui)?;
        let mut takes_what_is_left = None;
        let there: Vec<(usize, usize)> = (0..self.planned.len()).filter_map(|planned| Some((planned, self.there.number(planned)?))).collect();
        for (planned, number) in there {
            let dragged = self.dragged.borrow()[planned];
            let width = match (dragged, self.is_of_names(planned)) {
                (Some(dragged), true) => dragged.max(self.asked.borrow()[planned].unwrap_or(0)),
                (Some(dragged), false) => dragged,
                (None, true) if takes_what_is_left.is_none() => {
                    takes_what_is_left = Some((planned, number));
                    continue;
                }
                (None, true) => self.asked.borrow()[planned].unwrap_or(0).max(self.view.width_of_title(ui, number)?),
                (None, false) => self.planned_width(ui, planned, number)?,
            };
            self.view.set_column_width(ui, number, width)?;
            left -= self.view.column_width(ui, number)?;
        }
        let Some((planned, number)) = takes_what_is_left else { return Ok(()) };
        let asked = self.asked.borrow()[planned].unwrap_or(0).max(self.view.width_of_title(ui, number)?);
        self.view.set_column_width(ui, number, asked.max(left))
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

/// None if the plan does not want the column as wide as those.
fn widest_texts(declaration: &CollectionDeclaration, planned: &KdeColumnPlan, format: &KdeCellFormat) -> Vec<String> {
    let declared = declaration.columns.iter().find(|declared| declared.id == planned.column);
    let Some(declared) = declared.filter(|_| planned.width == KdeColumnWidth::WidestOfFormat) else { return Vec::new() };
    format.widest_samples(declared.value).unwrap_or_else(|| {
        report(format_args!(
            "the plan wants the column `{}` of `{}` as wide as the widest text of a `{:?}`, and there is none; it is as wide as its title. Have the plan \
             say `Characters(n)`.",
            planned.column.0, declaration.id.0, declared.value
        ));
        Vec::new()
    })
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
