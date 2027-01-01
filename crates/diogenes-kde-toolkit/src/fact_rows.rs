//! Rows of a word and what is to be read beside it or below it, which may take several lines.
//!
//! In a `QGridLayout`, as those in Dolphin's panel (`FileMetaDataWidget` of baloo-widgets), and not in a `QFormLayout` like a page of settings. Of Qt 6.12.1
//! that one knows how high its rows are at two widths and keeps the rows of one: if it is laid out before what it is in, a value of two lines gets the
//! height of one, and the second is not to be seen (`QFormLayoutPrivate::haveHfwCached` and `hfwLayouts`).

use std::ffi::c_int;

use diogenes_kde_qt6c_sys as sys;

use crate::class::{KdeQtDeletable, KdeUpcastsTo};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::page::refuse_a_circle;
use crate::thread::KdeUiThread;

const LABELS: c_int = 0;
const VALUES: c_int = 1;
const BOTH: c_int = 2;

/// `new QGridLayout(widget)`: the values have the width that the longest of the labels leaves them.
///
/// # Panics
///
/// As [`lay_out_as_column`](crate::lay_out_as_column).
#[track_caller]
pub fn lay_out_as_fact_rows<W>(ui: KdeUiThread, widget: &W) -> Result<KdeQtParented<sys::QGridLayout>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    let widget: *mut sys::QWidget = widget.raw(ui)?.as_ptr().cast();
    // SAFETY: as in `lay_out_as_column`.
    unsafe {
        assert!(sys::QWidget_Layout(widget).is_null(), "the widget is to have rows of facts, and has a layout already");
        let rows = sys::QGridLayout_New(widget);
        sys::QGridLayout_SetColumnStretch(rows, VALUES, 1);
        Ok(KdeQtParented::from_raw(ui, rows))
    }
}

/// What rows of facts can do.
pub trait KdeFactRowsMethods: KdeQtHandle<Class = sys::QGridLayout> {
    /// `addWidget` for each of the two, below all that is there: the widget of the rows adopts both. The label is at the right of its column, beside the
    /// first line of the value.
    ///
    /// Neither has a place while it is hidden, nor has the space between two rows.
    ///
    /// # Panics
    ///
    /// If the rows are somewhere inside `value`.
    fn add_fact<W>(&self, ui: KdeUiThread, label: KdeQtOwned<sys::QLabel>, value: KdeQtOwned<W>) -> Result<(KdeQtParented<sys::QLabel>, KdeQtParented<W>), KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        const AT_THE_FIRST_LINE: c_int = (sys::QT_ALIGNMENTFLAG_ALIGNRIGHT | sys::QT_ALIGNMENTFLAG_ALIGNTOP) as c_int;
        let rows = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread, and starts with its QLayout (upcasts.rs). The layout has a widget (`lay_out_as_fact_rows`), which becomes the
        // parent of both.
        unsafe {
            refuse_a_circle(value.as_ptr().cast(), sys::QLayout_ParentWidget(rows.cast()));
            let row = sys::QGridLayout_RowCount(rows);
            // In this order: a screen reader reads them as they were adopted.
            let label_raw = label.as_ptr();
            let label = label.adopted(ui, |label| sys::QGridLayout_AddWidget4(rows, label.cast(), row, LABELS, AT_THE_FIRST_LINE));
            let value = value.adopted(ui, |value| {
                sys::QGridLayout_AddWidget2(rows, value.cast(), row, VALUES);
                sys::QLabel_SetBuddy(label_raw, value.cast());
            });
            Ok((label, value))
        }
    }

    /// The same, with the value below its label: each of the two has a row of its own and is as wide as both columns, and the label begins where they do. So no
    /// other value has less room because of this label.
    ///
    /// # Panics
    ///
    /// As [`add_fact`](Self::add_fact).
    fn add_fact_below<W>(&self, ui: KdeUiThread, label: KdeQtOwned<sys::QLabel>, value: KdeQtOwned<W>) -> Result<(KdeQtParented<sys::QLabel>, KdeQtParented<W>), KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let rows = self.raw(ui)?.as_ptr();
        // SAFETY: as in `add_fact`.
        unsafe {
            refuse_a_circle(value.as_ptr().cast(), sys::QLayout_ParentWidget(rows.cast()));
            let row = sys::QGridLayout_RowCount(rows);
            let label_raw = label.as_ptr();
            let label = label.adopted(ui, |label| sys::QGridLayout_AddWidget3(rows, label.cast(), row, LABELS, 1, BOTH));
            let value = value.adopted(ui, |value| {
                sys::QGridLayout_AddWidget3(rows, value.cast(), row + 1, LABELS, 1, BOTH);
                sys::QLabel_SetBuddy(label_raw, value.cast());
            });
            Ok((label, value))
        }
    }

    /// `setRowStretch` for a row below all of them: whatever height nobody needs is there, and not between them.
    fn end_with_empty(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let rows = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread.
        unsafe { sys::QGridLayout_SetRowStretch(rows, sys::QGridLayout_RowCount(rows), 1) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QGridLayout>> KdeFactRowsMethods for H {}
