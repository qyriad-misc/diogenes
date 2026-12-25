//! The header of the list.

use std::cell::Cell;
use std::rc::Rc;

use diogenes_kde_toolkit::{KdeQtObjectGone, KdeQtParented, KdeSortOrder, KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, qt};
use diogenes_plan::kde::{KdeColumnPlan, KdeColumnWidth};
use diogenes_store::SortSpec;
use diogenes_ui_model::{CollectionDeclaration, ColumnSort, SortDirection};

/// The planned columns, by the number Qt knows them by.
#[derive(Debug)]
pub(super) struct KdeCollectionColumns {
    declaration: &'static CollectionDeclaration,
    planned: Vec<KdeColumnPlan>,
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
    ) -> Result<Rc<Self>, KdeQtObjectGone> {
        let columns = Rc::new(Self { declaration, planned: planned.to_vec(), view, widths_are_the_plans: Cell::new(true), asserting: Cell::new(false) });
        let view = &columns.view;
        // Otherwise the last column takes what the plan gives to another.
        view.set_last_column_stretches(ui, false)?;
        for (number, planned) in columns.planned.iter().enumerate() {
            view.set_column_hidden(ui, number, !planned.initially_visible)?;
            if let KdeColumnWidth::Pixels(width) = planned.width {
                view.set_column_width(ui, number, i32::try_from(width).unwrap_or(i32::MAX))?;
            }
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
        for (number, planned) in self.planned.iter().enumerate() {
            match planned.width {
                _ if self.view.is_column_hidden(ui, number)? => {}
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
        let column = self.planned.get(column)?.column;
        let declared = self.declaration.columns.iter().find(|declared| declared.id == column)?;
        let direction = match order {
            KdeSortOrder::Ascending => SortDirection::Ascending,
            KdeSortOrder::Descending => SortDirection::Descending,
        };
        (!self.asserting.get() && declared.sort != ColumnSort::NotSortable).then_some(SortSpec { column, direction })
    }

    /// Has the arrow say this.
    pub(super) fn show_sort(&self, ui: KdeUiThread, sort: SortSpec) -> Result<(), KdeQtObjectGone> {
        // A column that is sorted by and is not in the plan has no place for an arrow.
        let Some(column) = self.planned.iter().position(|planned| planned.column == sort.column) else { return Ok(()) };
        let order = match sort.direction {
            SortDirection::Ascending => KdeSortOrder::Ascending,
            SortDirection::Descending => KdeSortOrder::Descending,
        };
        if self.view.sort_indicator(ui)? != Some((column, order)) {
            self.asserting.set(true);
            let shown = self.view.set_sort_indicator(ui, column, order);
            self.asserting.set(false);
            shown?;
        }
        Ok(())
    }
}
