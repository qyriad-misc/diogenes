//! What somebody would read in a widget, asked of Qt's own widgets and not of whoever filled them.
//!
//! A value that is right in our own books and stands beside the wrong label is still wrong.

use std::ffi::c_int;

use diogenes_kde_qt6c_sys as sys;

use crate::callback;
use crate::class::{KdeQtClass, KdeUpcastsTo};
use crate::list::KdeReturnedList;
use crate::ownership::{KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::KdeReturnedString;
use crate::thread::KdeUiThread;

/// Something that a person can tell of a widget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KdeSeen {
    /// A `QLabel`. Both as they were set: `text` may be markup if the label reads it, and `tool_tip` is markup if it looks like that. `width` is
    /// that of the widget, in logical pixels, once it has been laid out.
    Label { text: String, tool_tip: String, width: i32 },
    /// A `QTextEdit`. Its plain text, the whole of it even if it scrolls.
    TextInLines { text: String, width: i32 },
    /// Any button. With its access key as `&` has it, or empty if it has an icon alone.
    Button { text: String },
    /// Any flat list: what each item says.
    List { items: Vec<String> },
    /// The bar of something that does not fit into the room it has.
    ScrollBar,
}

/// Everything of that kind in `widget`, in the order in which it was put there. What is hidden is left out with all that is in it;
/// that a window is not on a screen yet hides nothing.
///
/// For tests: what somebody reads, and beside what.
pub fn what_is_seen_in<W>(ui: KdeUiThread, widget: &KdeQtParented<W>) -> Result<Vec<KdeSeen>, KdeQtObjectGone>
where
    W: KdeQtClass + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
{
    let mut seen = Vec::new();
    for shown in what_is_shown_in(ui, widget)? {
        match shown {
            KdeShownWidget::Label(label) => {
                let raw = label.as_ptr_now(ui)?;
                // SAFETY: alive, on its thread, and starts with its QWidget; two of the calls return a string for us to free.
                let (text, tool_tip, width) = unsafe {
                    (KdeReturnedString::from_raw(sys::QLabel_Text(raw)), KdeReturnedString::from_raw(sys::QWidget_ToolTip(raw.cast())), sys::QWidget_Width(raw.cast()))
                };
                // One that shows a picture has none.
                if !text.as_str().is_empty() {
                    seen.push(KdeSeen::Label { text: text.as_str().into_owned(), tool_tip: tool_tip.as_str().into_owned(), width });
                }
            }
            KdeShownWidget::TextInLines(field) => {
                let raw = field.as_ptr_now(ui)?;
                // SAFETY: as above; one of the calls returns a string for us to free.
                let (text, width) = unsafe { (KdeReturnedString::from_raw(sys::QTextEdit_ToPlainText(raw)), sys::QWidget_Width(raw.cast())) };
                seen.push(KdeSeen::TextInLines { text: text.as_str().into_owned(), width });
            }
            KdeShownWidget::Button(button) => seen.push(KdeSeen::Button { text: text_of(ui, &button)? }),
            KdeShownWidget::ScrollBar => seen.push(KdeSeen::ScrollBar),
            KdeShownWidget::List(list) => seen.push(KdeSeen::List { items: items_of(ui, &list)? }),
        }
    }
    Ok(seen)
}

/// The text of the button that is the default in `widget`, but for its access key: what Return presses while the keyboard is on no other button. `None`: none is.
///
/// For tests: Return is a key, and what it would do is not in the tree.
pub fn what_return_presses<W>(ui: KdeUiThread, widget: &KdeQtParented<W>) -> Result<Option<String>, KdeQtObjectGone>
where
    W: KdeQtClass + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
{
    for shown in what_is_shown_in(ui, widget)? {
        if let KdeShownWidget::Button(button) = shown
            && let Some(push_button) = button.upcast::<sys::QObject>().downcast::<sys::QPushButton>(ui)?
            // SAFETY: alive, on its thread.
            && unsafe { sys::QPushButton_IsDefault(push_button.as_ptr_now(ui)?) }
        {
            return Ok(Some(text_of(ui, &button)?.replace('&', "")));
        }
    }
    Ok(None)
}

/// `click()` of the button in `widget` that has this text, but for its access key. `false`: none is seen there.
///
/// For tests: nobody is there to press it.
pub fn press_seen_button<W>(ui: KdeUiThread, widget: &KdeQtParented<W>, text: &str) -> Result<bool, KdeQtObjectGone>
where
    W: KdeQtClass + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
{
    for shown in what_is_shown_in(ui, widget)? {
        if let KdeShownWidget::Button(button) = shown
            && text_of(ui, &button)?.replace('&', "") == text
        {
            // SAFETY: alive, on its thread.
            unsafe { sys::QAbstractButton_Click(button.as_ptr_now(ui)?) };
            return Ok(true);
        }
    }
    Ok(false)
}

#[derive(Debug)]
enum KdeShownWidget {
    Label(KdeQtParented<sys::QLabel>),
    TextInLines(KdeQtParented<sys::QTextEdit>),
    Button(KdeQtParented<sys::QAbstractButton>),
    List(KdeQtParented<sys::QAbstractItemView>),
    ScrollBar,
}

fn what_is_shown_in<W>(ui: KdeUiThread, widget: &KdeQtParented<W>) -> Result<Vec<KdeShownWidget>, KdeQtObjectGone>
where
    W: KdeQtClass + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
{
    callback::refuse_while_answering();
    let mut found = Vec::new();
    look_into(ui, &widget.upcast(), &mut found)?;
    Ok(found)
}

fn look_into(ui: KdeUiThread, object: &KdeQtParented<sys::QObject>, found: &mut Vec<KdeShownWidget>) -> Result<(), KdeQtObjectGone> {
    // SAFETY: alive, on its thread; the list is ours to free, and what is in it is not.
    let children: KdeReturnedList<sys::QObject> = unsafe { KdeReturnedList::from_raw(sys::QObject_Children(object.as_ptr_now(ui)?)) };
    for child in children.pointers() {
        // SAFETY: a child that Qt has just named, alive, on its thread.
        let child = unsafe { KdeQtParented::<sys::QObject>::from_raw(ui, *child) };
        let Some(widget) = child.downcast::<sys::QWidget>(ui)? else { continue };
        // SAFETY: alive, on its thread.
        if unsafe { sys::QWidget_IsHidden(widget.as_ptr_now(ui)?) } {
            continue;
        }
        if let Some(label) = child.downcast(ui)? {
            found.push(KdeShownWidget::Label(label));
        } else if let Some(field) = child.downcast(ui)? {
            found.push(KdeShownWidget::TextInLines(field));
        } else if let Some(button) = child.downcast(ui)? {
            found.push(KdeShownWidget::Button(button));
        } else if child.downcast::<sys::QScrollBar>(ui)?.is_some() {
            found.push(KdeShownWidget::ScrollBar);
        } else if let Some(list) = child.downcast(ui)? {
            found.push(KdeShownWidget::List(list));
        } else {
            look_into(ui, &child, found)?;
        }
    }
    Ok(())
}

fn text_of(ui: KdeUiThread, button: &KdeQtParented<sys::QAbstractButton>) -> Result<String, KdeQtObjectGone> {
    // SAFETY: alive, on its thread; returns a string for us to free.
    let text = unsafe { KdeReturnedString::from_raw(sys::QAbstractButton_Text(button.as_ptr_now(ui)?)) };
    Ok(text.as_str().into_owned())
}

fn items_of(ui: KdeUiThread, list: &KdeQtParented<sys::QAbstractItemView>) -> Result<Vec<String>, KdeQtObjectGone> {
    const DISPLAY: c_int = sys::QT_ITEMDATAROLE_DISPLAYROLE as c_int;
    // SAFETY: alive, on its thread; its model is null or lives as long. Every index and value is ours to delete, and alive for the
    // call that it is given to; an index that is made like this is the root's.
    unsafe {
        let model = sys::QAbstractItemView_Model(list.as_ptr_now(ui)?);
        if model.is_null() {
            return Ok(Vec::new());
        }
        let root: KdeQtOwned<sys::QModelIndex> = KdeQtOwned::from_raw(sys::QModelIndex_New3());
        let text_of = |row| {
            let index: KdeQtOwned<sys::QModelIndex> = KdeQtOwned::from_raw(sys::QAbstractItemModel_Index(model, row, 0, root.as_ptr()));
            let value: KdeQtOwned<sys::QVariant> = KdeQtOwned::from_raw(sys::QAbstractItemModel_Data(model, index.as_ptr(), DISPLAY));
            KdeReturnedString::from_raw(sys::QVariant_ToString(value.as_ptr())).as_str().into_owned()
        };
        Ok((0..sys::QAbstractItemModel_RowCount(model, root.as_ptr())).map(text_of).collect())
    }
}
