//! The columns of a `QTreeView`, which are its `QHeaderView`'s: how wide they
//! are, in what order, and the click that asks for another order.

use std::ffi::c_int;
use std::fmt;
use std::path::Path;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::item_model::{self, KdeItemModel, KdeRowId};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{KdeReturnedString, lent};
use crate::tabs::KdeScreenPlace;
use crate::thread::KdeUiThread;
use crate::widget::{changes_the_look, measures_of_its_font, whole_pixels};

/// `Qt::SortOrder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeSortOrder {
    Ascending,
    Descending,
}

impl KdeSortOrder {
    const fn for_abi(self) -> c_int {
        match self {
            Self::Ascending => sys::QT_SORTORDER_ASCENDINGORDER as c_int,
            Self::Descending => sys::QT_SORTORDER_DESCENDINGORDER as c_int,
        }
    }

    fn from_abi(order: c_int) -> Self {
        if order == Self::Descending.for_abi() { Self::Descending } else { Self::Ascending }
    }
}

/// What one cell takes, in device-independent pixels. All three together are what it needs to be whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdeCellExtent {
    /// What stands before it in the column that has the tree. 0 in every other.
    pub indentation: i32,
    /// The icon, and the margins of both: what the delegate asks for beyond the text.
    pub around_the_text: i32,
    pub text: i32,
}

/// `QTreeView`'s methods about its columns, and its header's.
pub trait KdeTreeViewColumnMethods: KdeQtHandle<Class = sys::QTreeView> {
    /// Clicks on the header move its arrow and run `asked`; nothing is sorted.
    ///
    /// `header()->setSectionsClickable(true)`, `setSortIndicatorShown(true)` and
    /// `sortIndicatorChanged`. Not `QTreeView::setSortingEnabled`, which calls
    /// `QAbstractItemModel::sort` as well, at once and at every click: here an
    /// order is asked for, and comes as a change of the model.
    ///
    /// `asked` runs for every change of the arrow, also one by
    /// [`set_sort_indicator`](Self::set_sort_indicator).
    fn on_sort_asked(&self, ui: KdeUiThread, asked: impl Fn(KdeUiThread, usize, KdeSortOrder) + 'static) -> Result<(), KdeQtObjectGone> {
        let header = header(ui, self)?;
        let raw = header.raw(ui)?.as_ptr();
        let table = callback::table(&SORT_ASKED);
        let already_connected = table.get::<sys::QHeaderView>(raw).is_some();
        table.insert(ui, &header, OnSortAsked(Box::new(asked)))?;
        // SAFETY: alive, on its thread; the slot captures nothing.
        unsafe {
            sys::QHeaderView_SetSectionsClickable(raw, true);
            sys::QHeaderView_SetSortIndicatorShown(raw, true);
            if !already_connected {
                sys::QHeaderView_Connect_SortIndicatorChanged(raw, sort_indicator_changed);
            }
        }
        Ok(())
    }

    /// `header()->setSortIndicator(column, order)`: puts the arrow there, or on no column. Says
    /// `sortIndicatorChanged` if it was elsewhere.
    fn set_sort_indicator(&self, ui: KdeUiThread, arrow: Option<(usize, KdeSortOrder)>) -> Result<(), KdeQtObjectGone> {
        let (section, order) = arrow.map_or((-1, KdeSortOrder::Ascending), |(column, order)| (to_section(column), order));
        // SAFETY: alive, on its thread; -1 is Qt's word for none.
        unsafe { sys::QHeaderView_SetSortIndicator(header(ui, self)?.raw(ui)?.as_ptr(), section, order.for_abi()) };
        Ok(())
    }

    /// Runs `asked` when a menu is asked for on the header, with the place on the screen: `customContextMenuRequested`.
    fn on_header_menu_asked(&self, ui: KdeUiThread, asked: impl Fn(KdeUiThread, KdeScreenPlace) + 'static) -> Result<(), KdeQtObjectGone> {
        const CUSTOM: c_int = sys::QT_CONTEXTMENUPOLICY_CUSTOMCONTEXTMENU as c_int;
        let header = header(ui, self)?;
        let raw = header.raw(ui)?.as_ptr();
        let table = callback::table(&HEADER_MENU_ASKED);
        let already_connected = table.get::<sys::QHeaderView>(raw).is_some();
        table.insert(ui, &header, OnHeaderMenuAsked(Box::new(asked)))?;
        if !already_connected {
            // SAFETY: alive, on its thread, and starts with its QWidget (upcasts.rs); the slot captures nothing.
            unsafe {
                sys::QWidget_SetContextMenuPolicy(raw.cast(), CUSTOM);
                sys::QWidget_Connect_CustomContextMenuRequested(raw.cast(), header_menu_requested);
            }
        }
        Ok(())
    }

    /// Where the arrow is. `None`: on no column.
    fn sort_indicator(&self, ui: KdeUiThread) -> Result<Option<(usize, KdeSortOrder)>, KdeQtObjectGone> {
        let header = header(ui, self)?.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread.
        let (section, order) = unsafe { (sys::QHeaderView_SortIndicatorSection(header), sys::QHeaderView_SortIndicatorOrder(header)) };
        Ok(usize::try_from(section).ok().map(|column| (column, KdeSortOrder::from_abi(order))))
    }

    /// `columnWidth(int)`
    fn column_width(&self, ui: KdeUiThread, column: usize) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        Ok(unsafe { sys::QTreeView_ColumnWidth(self.raw(ui)?.as_ptr(), to_section(column)) })
    }

    /// `header()->setStretchLastSection(bool)`. A tree view begins with it on,
    /// and the last column then takes what is left whatever width it is given.
    fn set_last_column_stretches(&self, ui: KdeUiThread, stretches: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QHeaderView_SetStretchLastSection(header(ui, self)?.raw(ui)?.as_ptr(), stretches) };
        Ok(())
    }

    /// `header()->sectionResized(logicalIndex, oldSize, newSize)`: runs `resized`
    /// with the column and its new width, whoever changed it.
    fn on_column_resized(&self, ui: KdeUiThread, resized: impl Fn(KdeUiThread, usize, i32) + 'static) -> Result<(), KdeQtObjectGone> {
        let header = header(ui, self)?;
        let raw = header.raw(ui)?.as_ptr();
        let table = callback::table(&COLUMN_RESIZED);
        let already_connected = table.get::<sys::QHeaderView>(raw).is_some();
        table.insert(ui, &header, OnColumnResized(Box::new(resized)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QHeaderView_Connect_SectionResized(raw, section_resized) };
        }
        Ok(())
    }

    /// `header()->sectionHandleDoubleClicked(logicalIndex)`: runs `asked` with the column whose edge that is, after Qt has made it as wide as
    /// what is in it (`resizeColumnToContents`), which a tree view does at every such click.
    fn on_edge_double_clicked(&self, ui: KdeUiThread, asked: impl Fn(KdeUiThread, usize) + 'static) -> Result<(), KdeQtObjectGone> {
        let header = header(ui, self)?;
        let raw = header.raw(ui)?.as_ptr();
        let table = callback::table(&EDGE_DOUBLE_CLICKED);
        let already_connected = table.get::<sys::QHeaderView>(raw).is_some();
        table.insert(ui, &header, OnEdgeDoubleClicked(Box::new(asked)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QHeaderView_Connect_SectionHandleDoubleClicked(raw, edge_double_clicked) };
        }
        Ok(())
    }

    /// Emits `sectionHandleDoubleClicked` of the header, as such a click would.
    ///
    /// For tests: nobody is there to click.
    fn double_click_edge(&self, ui: KdeUiThread, column: usize) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QHeaderView_SectionHandleDoubleClicked(header(ui, self)?.raw(ui)?.as_ptr(), to_section(column)) };
        Ok(())
    }

    /// `sizeHintForColumn(int)`: how wide the widest cell is, with its indentation, of the rows in view and then of those above and below by
    /// turns, until `resizeContentsPrecision()` of them have been looked at. `at_most` stands in for that number, for this once; `None`: Qt's own.
    /// `None` is what comes back if there are no rows.
    fn width_of_contents(&self, ui: KdeUiThread, column: usize, at_most: Option<u32>) -> Result<Option<i32>, KdeQtObjectGone> {
        let header = header(ui, self)?.raw(ui)?.as_ptr();
        // SAFETY: both alive, on their thread.
        let width = unsafe {
            let qts_own = sys::QHeaderView_ResizeContentsPrecision(header);
            if let Some(rows) = at_most {
                sys::QHeaderView_SetResizeContentsPrecision(header, c_int::try_from(rows).unwrap_or(c_int::MAX));
            }
            let width = sys::QTreeView_SizeHintForColumn(self.raw(ui)?.as_ptr(), to_section(column));
            if at_most.is_some() {
                sys::QHeaderView_SetResizeContentsPrecision(header, qts_own);
            }
            width
        };
        Ok(Some(width).filter(|width| *width >= 0))
    }

    /// `header()->sectionSizeHint(logicalIndex)`: what the column's title needs, with the arrow.
    fn width_of_title(&self, ui: KdeUiThread, column: usize) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; 0 for a column that there is not.
        Ok(unsafe { sys::QHeaderView_SectionSizeHint(header(ui, self)?.raw(ui)?.as_ptr(), to_section(column)) })
    }

    /// How wide a column has to be for each of these texts to be whole in it, in the view's font and in whichever place among the columns: what the
    /// style asks for, as a delegate asks it in `sizeHintForIndex`. They need not be in any row.
    ///
    /// Not what the text takes and the margins of `QCommonStyle`. Breeze puts something of its own around those, and takes it from a cell that lacks
    /// some of it as well, by so much that a text which takes a part of a pixel is cut (`docs/research/kde-idiom-rules.md`, "Why Breeze cuts a text
    /// that has room").
    fn width_of_widest_text(&self, ui: KdeUiThread, texts: &[String]) -> Result<i32, KdeQtObjectGone> {
        let mut widest = 0;
        for text in texts {
            widest = widest.max(width_the_style_wants(ui, self, text)?);
        }
        Ok(widest)
    }

    /// The same for so many characters, `QFontMetricsF::averageCharWidth` each.
    fn width_of_characters(&self, ui: KdeUiThread, characters: u32) -> Result<i32, KdeQtObjectGone> {
        Ok(self.characters(ui, characters)? + width_the_style_wants(ui, self, "")?)
    }

    /// So many characters alone, without a cell's margins.
    fn characters(&self, ui: KdeUiThread, characters: u32) -> Result<i32, KdeQtObjectGone> {
        let measures = measures(ui, self)?;
        // SAFETY: alive.
        Ok(whole_pixels(unsafe { sys::QFontMetricsF_AverageCharWidth(measures.as_ptr()) } * f64::from(characters)))
    }

    /// What the cells of this column take in the rows that can be seen, from the top on. The cost is theirs alone.
    fn cells_in_view(&self, ui: KdeUiThread, model: &KdeItemModel, column: usize) -> Result<Vec<KdeCellExtent>, KdeQtObjectGone> {
        let view = self.raw(ui)?.as_ptr();
        let measures = measures(ui, self)?;
        let mut cells = Vec::new();
        // SAFETY: alive, on its thread, and starts with its QAbstractItemView and its QAbstractScrollArea (upcasts.rs). Points, indexes and
        // rectangles are values for us to delete, and alive for the calls that read them.
        unsafe {
            let height = sys::QWidget_Height(sys::QAbstractScrollArea_Viewport(view.cast()));
            let corner: KdeQtOwned<sys::QPoint> = KdeQtOwned::from_raw(sys::QPoint_New4(0, 0));
            let mut at: KdeQtOwned<sys::QModelIndex> = KdeQtOwned::from_raw(sys::QTreeView_IndexAt(view, corner.as_ptr()));
            while let Some(row) = item_model::row_named_by(&at) {
                let cell = model.index_of(ui, row, column);
                let place: KdeQtOwned<sys::QRect> = KdeQtOwned::from_raw(sys::QTreeView_VisualRect(view, cell.as_ptr()));
                if sys::QRect_Y(place.as_ptr()) >= height {
                    break;
                }
                let asked = width_asked(view, &cell);
                let text = KdeReturnedString::from_raw(sys::QVariant_ToString(shown_in(model, ui, &cell)?.as_ptr()));
                let text = whole_pixels(sys::QFontMetricsF_HorizontalAdvance(measures.as_ptr(), lent(&text.as_str())));
                cells.push(KdeCellExtent {
                    indentation: sys::QTreeView_ColumnWidth(view, to_section(column)) - sys::QRect_Width(place.as_ptr()),
                    around_the_text: asked - text,
                    text,
                });
                at = KdeQtOwned::from_raw(sys::QTreeView_IndexBelow(view, at.as_ptr()));
            }
        }
        Ok(cells)
    }

    /// `rootIsDecorated() ? indentation() : 0`: what stands before a row of the top level.
    fn indentation_of_the_top_level(&self, ui: KdeUiThread) -> Result<i32, KdeQtObjectGone> {
        let view = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread.
        Ok(unsafe { if sys::QTreeView_RootIsDecorated(view) { sys::QTreeView_Indentation(view) } else { 0 } })
    }

    /// `viewport()->grab(rectangle).save(file)`: paints so much of this cell from its end on, and writes that as a picture. Says whether it could.
    ///
    /// For tests: whether a text is whole is in what is painted, and nowhere else. Breeze moves a text aside before it cuts it.
    fn save_picture_of_cell(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId, column: usize, from_its_end: i32, file: &Path) -> Result<bool, KdeQtObjectGone> {
        let view = self.raw(ui)?.as_ptr();
        let cell = model.index_of(ui, row, column);
        // SAFETY: as for `cells_in_view`; the name is read during the call.
        unsafe {
            let place: KdeQtOwned<sys::QRect> = KdeQtOwned::from_raw(sys::QTreeView_VisualRect(view, cell.as_ptr()));
            let begins = sys::QRect_X(place.as_ptr()) + sys::QRect_Width(place.as_ptr()) - from_its_end;
            let part: KdeQtOwned<sys::QRect> = KdeQtOwned::from_raw(sys::QRect_New6(begins, sys::QRect_Y(place.as_ptr()), from_its_end, sys::QRect_Height(place.as_ptr())));
            let picture: KdeQtOwned<sys::QPixmap> = KdeQtOwned::from_raw(sys::QWidget_Grab1(sys::QAbstractScrollArea_Viewport(view.cast()), part.as_ptr()));
            Ok(sys::QPixmap_Save(picture.as_ptr(), lent(&file.to_string_lossy())))
        }
    }

    /// Scrolls sideways by as little as brings what is in this cell into view, its icon and its text. If that is wider than the view, its
    /// beginning is. `scrollTo` brings the beginning of the *column* there, which in a deep tree is far from the name.
    ///
    /// Nothing happens if the row is out of sight above or below, or in a folder that is closed, or not there, or if the column is so narrow that
    /// the row begins behind its end.
    fn reveal_cell(&self, ui: KdeUiThread, model: &KdeItemModel, row: KdeRowId, column: usize) -> Result<(), KdeQtObjectGone> {
        let view = self.raw(ui)?.as_ptr();
        let cell = model.index_of(ui, row, column);
        // SAFETY: as for `cells_in_view`; a QScrollBar starts with its QAbstractSlider (upcasts.rs), and is always there.
        unsafe {
            // Else the scroll bar knows of a column's new width only after the next round of the event loop.
            sys::QTreeView_UpdateGeometries(view);
            let place: KdeQtOwned<sys::QRect> = KdeQtOwned::from_raw(sys::QTreeView_VisualRect(view, cell.as_ptr()));
            let (top, below) = (sys::QRect_Y(place.as_ptr()), sys::QWidget_Height(sys::QAbstractScrollArea_Viewport(view.cast())));
            if top >= below || top + sys::QRect_Height(place.as_ptr()) <= 0 {
                return Ok(());
            }
            // The rectangle leaves the indentation out, and is as wide as what is left of the column.
            let (left, width) = (sys::QRect_X(place.as_ptr()), sys::QRect_Width(place.as_ptr()));
            if width <= 0 {
                return Ok(());
            }
            let room = self.viewport_width(ui)?;
            // From the side at which one begins to read. The scroll bar counts from there too.
            let begins = if sys::QWidget_IsRightToLeft(view.cast()) { room - (left + width) } else { left };
            let ends = begins + width_asked(view, &cell).min(width);
            let by = if begins < 0 || ends - begins > room { begins } else { (ends - room).max(0) };
            if by != 0 {
                let bar: *mut sys::QAbstractSlider = sys::QAbstractScrollArea_HorizontalScrollBar(view.cast()).cast();
                sys::QAbstractSlider_SetValue(bar, sys::QAbstractSlider_Value(bar) + by);
            }
        }
        Ok(())
    }

    /// `horizontalScrollBar()->setValue(value)`, once it knows how wide the columns are. As far as there is something to scroll to.
    fn scroll_sideways_to(&self, ui: KdeUiThread, value: i32) -> Result<(), KdeQtObjectGone> {
        let view = self.raw(ui)?.as_ptr();
        // SAFETY: as for `reveal_cell`.
        unsafe {
            sys::QTreeView_UpdateGeometries(view);
            sys::QAbstractSlider_SetValue(sys::QAbstractScrollArea_HorizontalScrollBar(view.cast()).cast(), value);
        }
        Ok(())
    }

    /// `horizontalScrollBar()->value()`: how far it is scrolled sideways, from the side at which one begins to read.
    fn scrolled_sideways_by(&self, ui: KdeUiThread) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: as for `reveal_cell`.
        Ok(unsafe { sys::QAbstractSlider_Value(sys::QAbstractScrollArea_HorizontalScrollBar(self.raw(ui)?.as_ptr().cast()).cast()) })
    }

    /// Runs `changed` after the view has another font, another style or another locale: `changeEvent` with `FontChange`, `StyleChange` or
    /// `LocaleChange`. Its header has its own by then, for Qt goes to what is inside first.
    fn on_look_changed(&self, ui: KdeUiThread, changed: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        callback::table(&LOOK_CHANGED).insert(ui, self, OnLookChanged(Box::new(changed)))?;
        // SAFETY: as for `on_viewport_resized`.
        unsafe { sys::QTreeView_OnChangeEvent(raw, tree_view_changed) };
        Ok(())
    }

    /// `header()->logicalIndex(…)` of each place: which columns the user sees, from the first on. A column that was moved is still
    /// known by the number that the model has for it.
    fn columns_as_they_stand(&self, ui: KdeUiThread) -> Result<Vec<usize>, KdeQtObjectGone> {
        let header = header(ui, self)?.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread; -1 for a place that there is not.
        Ok((0..).map_while(|place| usize::try_from(unsafe { sys::QHeaderView_LogicalIndex(header, place) }).ok()).collect())
    }

    /// `header()->moveSection(visualIndex(column), place)`: has the column stand there, and the others make room. Says
    /// `sectionMoved` if it stood elsewhere. Nothing happens if there is no such column or place.
    fn move_column(&self, ui: KdeUiThread, column: usize, place: usize) -> Result<(), KdeQtObjectGone> {
        let header = header(ui, self)?.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread. Qt ignores a place that there is not, and says -1 for a column that there is not.
        unsafe { sys::QHeaderView_MoveSection(header, sys::QHeaderView_VisualIndex(header, to_section(column)), to_section(place)) };
        Ok(())
    }

    /// `header()->sectionMoved(…)`: runs `moved` when a column stands elsewhere, whoever moved it.
    fn on_column_moved(&self, ui: KdeUiThread, moved: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let header = header(ui, self)?;
        let raw = header.raw(ui)?.as_ptr();
        let table = callback::table(&COLUMN_MOVED);
        let already_connected = table.get::<sys::QHeaderView>(raw).is_some();
        table.insert(ui, &header, OnColumnMoved(Box::new(moved)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QHeaderView_Connect_SectionMoved(raw, section_moved) };
        }
        Ok(())
    }

    /// `viewport()->width()`: what the columns share, without scroll bars.
    fn viewport_width(&self, ui: KdeUiThread) -> Result<i32, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a QTreeView starts with its
        // QAbstractScrollArea (upcasts.rs), which always has a viewport.
        Ok(unsafe { sys::QWidget_Width(sys::QAbstractScrollArea_Viewport(self.raw(ui)?.as_ptr().cast())) })
    }

    /// Runs `resized` after the viewport has another size: the window's, or a
    /// scroll bar came or went. An override of `resizeEvent`, which
    /// `QAbstractScrollArea` passes its viewport's resizing to.
    fn on_viewport_resized(&self, ui: KdeUiThread, resized: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        callback::table(&VIEWPORT_RESIZED).insert(ui, self, OnViewportResized(Box::new(resized)))?;
        // SAFETY: alive, on its thread, and made by `QTreeView_New2`, the only
        // constructor this crate uses, which makes the overridable subclass.
        unsafe { sys::QTreeView_OnResizeEvent(raw, tree_view_resized) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QTreeView>> KdeTreeViewColumnMethods for H {}

/// `header()`
fn header<H>(ui: KdeUiThread, view: &H) -> Result<KdeQtParented<sys::QHeaderView>, KdeQtObjectGone>
where
    H: KdeQtHandle<Class = sys::QTreeView> + ?Sized,
{
    // SAFETY: alive, on its thread. A tree view always has a header, whose
    // parent it is.
    Ok(unsafe { KdeQtParented::from_raw(ui, sys::QTreeView_Header(view.raw(ui)?.as_ptr())) })
}

fn measures<H>(ui: KdeUiThread, view: &H) -> Result<KdeQtOwned<sys::QFontMetricsF>, KdeQtObjectGone>
where
    H: KdeQtHandle<Class = sys::QTreeView> + ?Sized,
{
    // SAFETY: alive, on its thread, and starts with its QWidget (upcasts.rs).
    Ok(unsafe { measures_of_its_font(view.raw(ui)?.as_ptr().cast()) })
}

/// `style()->sizeFromContents(CT_ItemViewItem, …).width()` of a cell with this text and nothing else in it, in the view's font.
///
/// The option says of no place among the columns where the cell is, and Breeze then allows for the widest margins that it has in any.
fn width_the_style_wants<H>(ui: KdeUiThread, view: &H, text: &str) -> Result<i32, KdeQtObjectGone>
where
    H: KdeQtHandle<Class = sys::QTreeView> + ?Sized,
{
    const OF_A_CELL: c_int = sys::QSTYLE_CONTENTSTYPE_CT_ITEMVIEWITEM as c_int;
    const HAS_TEXT: c_int = sys::QSTYLEOPTIONVIEWITEM_VIEWITEMFEATURE_HASDISPLAY as c_int;
    let view = view.raw(ui)?.as_ptr();
    // SAFETY: the view is alive, on its thread, has a style and starts with its QWidget (upcasts.rs), as the option does with its QStyleOption. The
    // text is copied; the option and both sizes are values for us to delete, and alive for the calls that read them.
    unsafe {
        sys::QWidget_EnsurePolished(view.cast());
        let option: KdeQtOwned<sys::QStyleOptionViewItem> = KdeQtOwned::from_raw(sys::QStyleOptionViewItem_New());
        sys::QTreeView_InitViewItemOption(view, option.as_ptr());
        sys::QStyleOptionViewItem_SetFeatures(option.as_ptr(), HAS_TEXT);
        sys::QStyleOptionViewItem_SetText(option.as_ptr(), lent(text));
        let none: KdeQtOwned<sys::QSize> = KdeQtOwned::from_raw(sys::QSize_New3());
        let wanted: KdeQtOwned<sys::QSize> = KdeQtOwned::from_raw(sys::QStyle_SizeFromContents(sys::QWidget_Style(view.cast()), OF_A_CELL, option.as_ptr().cast(), none.as_ptr(), view.cast()));
        Ok(sys::QSize_Width(wanted.as_ptr()))
    }
}

/// `sizeHintForIndex(index).width()`: what the delegate asks for, without the indentation.
///
/// # Safety
///
/// The view is alive, on its thread.
unsafe fn width_asked(view: *const sys::QTreeView, cell: &KdeQtOwned<sys::QModelIndex>) -> i32 {
    // SAFETY: the caller's promise; it starts with its QAbstractItemView (upcasts.rs). The size is a value for us to delete.
    unsafe {
        let asked: KdeQtOwned<sys::QSize> = KdeQtOwned::from_raw(sys::QAbstractItemView_SizeHintForIndex(view.cast(), cell.as_ptr()));
        sys::QSize_Width(asked.as_ptr())
    }
}

fn shown_in(model: &KdeItemModel, ui: KdeUiThread, cell: &KdeQtOwned<sys::QModelIndex>) -> Result<KdeQtOwned<sys::QVariant>, KdeQtObjectGone> {
    const DISPLAY: c_int = sys::QT_ITEMDATAROLE_DISPLAYROLE as c_int;
    // SAFETY: both alive, on their thread; returns a value for us to delete.
    Ok(unsafe { KdeQtOwned::from_raw(sys::QAbstractItemModel_Data(model.raw(ui)?.as_ptr(), cell.as_ptr(), DISPLAY)) })
}

fn to_section(column: usize) -> c_int {
    c_int::try_from(column).unwrap_or(c_int::MAX)
}

struct OnHeaderMenuAsked(Box<dyn Fn(KdeUiThread, KdeScreenPlace)>);
struct OnSortAsked(Box<dyn Fn(KdeUiThread, usize, KdeSortOrder)>);
struct OnColumnMoved(Box<dyn Fn(KdeUiThread)>);
struct OnColumnResized(Box<dyn Fn(KdeUiThread, usize, i32)>);
struct OnViewportResized(Box<dyn Fn(KdeUiThread)>);
struct OnEdgeDoubleClicked(Box<dyn Fn(KdeUiThread, usize)>);
struct OnLookChanged(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnEdgeDoubleClicked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnEdgeDoubleClicked(…)")
    }
}

impl fmt::Debug for OnLookChanged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnLookChanged(…)")
    }
}

impl fmt::Debug for OnHeaderMenuAsked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnHeaderMenuAsked(…)")
    }
}

impl fmt::Debug for OnSortAsked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnSortAsked(…)")
    }
}

impl fmt::Debug for OnColumnMoved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnColumnMoved(…)")
    }
}

impl fmt::Debug for OnColumnResized {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnColumnResized(…)")
    }
}

impl fmt::Debug for OnViewportResized {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnViewportResized(…)")
    }
}

thread_local! {
    static HEADER_MENU_ASKED: KdeCallbackState<OnHeaderMenuAsked> = const { KdeCallbackState::new() };
    static SORT_ASKED: KdeCallbackState<OnSortAsked> = const { KdeCallbackState::new() };
    static COLUMN_MOVED: KdeCallbackState<OnColumnMoved> = const { KdeCallbackState::new() };
    static COLUMN_RESIZED: KdeCallbackState<OnColumnResized> = const { KdeCallbackState::new() };
    static VIEWPORT_RESIZED: KdeCallbackState<OnViewportResized> = const { KdeCallbackState::new() };
    static EDGE_DOUBLE_CLICKED: KdeCallbackState<OnEdgeDoubleClicked> = const { KdeCallbackState::new() };
    static LOOK_CHANGED: KdeCallbackState<OnLookChanged> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn sort_indicator_changed(header: *mut sys::QHeaderView, section: c_int, order: c_int) {
    callback::enter("the slot of QHeaderView::sortIndicatorChanged", |ui| {
        // -1: the arrow was taken away.
        if let (Ok(column), Some(asked)) = (usize::try_from(section), callback::state_of::<sys::QHeaderView, _>(&SORT_ASKED, header)) {
            (asked.0)(ui, column, KdeSortOrder::from_abi(order));
        }
    });
}

unsafe extern "C" fn header_menu_requested(header: *mut sys::QWidget, place: *mut sys::QPoint) {
    callback::enter("the slot of QHeaderView::customContextMenuRequested", |ui| {
        // Only `on_header_menu_asked` connects this, to headers.
        let header: *mut sys::QHeaderView = header.cast();
        let Some(asked) = callback::state_of::<sys::QHeaderView, _>(&HEADER_MENU_ASKED, header) else { return };
        // SAFETY: Qt passes the header that was asked, alive, and a point that outlives this call, which for a scroll area is
        // one of its viewport's.
        let on_screen = unsafe { KdeScreenPlace::of_viewport(header.cast(), place) };
        (asked.0)(ui, on_screen);
    });
}

unsafe extern "C" fn section_resized(header: *mut sys::QHeaderView, section: c_int, _old: c_int, new: c_int) {
    callback::enter("the slot of QHeaderView::sectionResized", |ui| {
        if let (Ok(column), Some(resized)) = (usize::try_from(section), callback::state_of::<sys::QHeaderView, _>(&COLUMN_RESIZED, header)) {
            (resized.0)(ui, column, new);
        }
    });
}

unsafe extern "C" fn section_moved(header: *mut sys::QHeaderView, _section: c_int, _old: c_int, _new: c_int) {
    callback::enter("the slot of QHeaderView::sectionMoved", |ui| {
        if let Some(moved) = callback::state_of::<sys::QHeaderView, _>(&COLUMN_MOVED, header) {
            (moved.0)(ui);
        }
    });
}

unsafe extern "C" fn tree_view_resized(view: *mut sys::QTreeView, event: *mut sys::QResizeEvent) {
    callback::enter("QTreeView::resizeEvent", |ui| {
        // SAFETY: Qt passes the view and a live event; this is what `resizeEvent`
        // does when not overridden.
        unsafe { sys::QTreeView_SuperResizeEvent(view, event) };
        if let Some(resized) = callback::state_of::<sys::QTreeView, _>(&VIEWPORT_RESIZED, view) {
            (resized.0)(ui);
        }
    });
}

unsafe extern "C" fn edge_double_clicked(header: *mut sys::QHeaderView, section: c_int) {
    callback::enter("the slot of QHeaderView::sectionHandleDoubleClicked", |ui| {
        if let (Ok(column), Some(asked)) = (usize::try_from(section), callback::state_of::<sys::QHeaderView, _>(&EDGE_DOUBLE_CLICKED, header)) {
            (asked.0)(ui, column);
        }
    });
}

unsafe extern "C" fn tree_view_changed(view: *mut sys::QTreeView, event: *mut sys::QEvent) {
    callback::enter("QTreeView::changeEvent", |ui| {
        // SAFETY: Qt passes the view and a live event; this is what `changeEvent` does when not overridden.
        let what = unsafe {
            sys::QTreeView_SuperChangeEvent(view, event);
            sys::QEvent_Type(event)
        };
        if changes_the_look(what)
            && let Some(changed) = callback::state_of::<sys::QTreeView, _>(&LOOK_CHANGED, view)
        {
            (changed.0)(ui);
        }
    });
}
