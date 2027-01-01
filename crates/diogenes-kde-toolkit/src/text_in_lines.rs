//! A text to be read of which nothing may be missing: in as many lines as it takes, and one of them may end inside a word.
//!
//! No `QLabel` can do that. It ends a line where a word ends, and is as wide as its longest word. Dolphin's panel has a `QTextEdit` for the name of a file
//! (`InformationPanelContent`, 26.12.0), and so is this one. Nothing is put into the text for it, as Dolphin does (`KStringHandler::preProcessWrap`).

use std::ffi::c_int;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{KdeReturnedString, lent};
use crate::thread::KdeUiThread;
use crate::widget::{measures_of_its_font, whole_pixels};

/// `new QTextEdit()`, empty and to be read: its lines end anywhere if they have to, and it is as high as they are, up to so many. With more it scrolls.
///
/// It is as wide as there is room, and makes nothing wider. It looks like a label; the Tab key stops at it, since people can select in it and copy.
pub fn new_text_in_lines(ui: KdeUiThread, most_lines_in_sight: u32) -> KdeQtOwned<sys::QTextEdit> {
    const SELECTABLE: c_int = (sys::QT_TEXTINTERACTIONFLAG_TEXTSELECTABLEBYMOUSE | sys::QT_TEXTINTERACTIONFLAG_TEXTSELECTABLEBYKEYBOARD) as c_int;
    // SAFETY: the application object exists (`ui`); a new object without a parent, which starts with its QFrame, its QAbstractScrollArea and its QWidget
    // (upcasts.rs). `New2` makes the overridable subclass. Its viewport, its document and what lays that out are its own and always there. The slots
    // capture nothing.
    unsafe {
        let field: KdeQtOwned<sys::QTextEdit> = KdeQtOwned::from_raw_object(ui, sys::QTextEdit_New2());
        let raw = field.as_ptr();
        sys::QTextEdit_SetReadOnly(raw, true);
        sys::QTextEdit_SetTextInteractionFlags(raw, SELECTABLE);
        // Tab goes on from it. It would be a character otherwise.
        sys::QTextEdit_SetTabChangesFocus(raw, true);
        // Inside a word only where no line could end otherwise.
        sys::QTextEdit_SetWordWrapMode(raw, sys::QTEXTOPTION_WRAPMODE_WRAPATWORDBOUNDARYORANYWHERE as c_int);

        sys::QFrame_SetFrameShape(raw.cast(), sys::QFRAME_SHAPE_NOFRAME as c_int);
        // It has the colour of a field to write in, which nobody can do here.
        sys::QWidget_SetAutoFillBackground(sys::QAbstractScrollArea_Viewport(raw.cast()), false);
        sys::QAbstractScrollArea_SetHorizontalScrollBarPolicy(raw.cast(), sys::QT_SCROLLBARPOLICY_SCROLLBARALWAYSOFF as c_int);
        sys::QAbstractScrollArea_SetVerticalScrollBarPolicy(raw.cast(), sys::QT_SCROLLBARPOLICY_SCROLLBARASNEEDED as c_int);
        sys::QWidget_SetSizePolicy2(raw.cast(), sys::QSIZEPOLICY_POLICY_IGNORED as c_int, sys::QSIZEPOLICY_POLICY_FIXED as c_int);

        sys::QTextEdit_OnCreateMimeDataFromSelection(raw, what_is_copied);
        sys::QTextEdit_OnWheelEvent(raw, wheel_turned);

        let document = sys::QTextEdit_Document(raw);
        let layout: KdeQtParented<sys::QAbstractTextDocumentLayout> = KdeQtParented::from_raw(ui, sys::QTextDocument_DocumentLayout(document));
        let of = KdeFieldOfLines { field: KdeQtParented::from_raw(ui, raw), most_lines_in_sight };
        callback::table(&LAID_OUT).insert(ui, &layout, of).expect("what lays out a new document is there");
        sys::QAbstractTextDocumentLayout_Connect_DocumentSizeChanged(layout.as_ptr_now(ui).expect("as above"), lines_changed);
        // After the slot, which gives it the height of one line by this.
        sys::QTextDocument_SetDocumentMargin(document, 0.0);
        field
    }
}

/// What a text in lines can do.
pub trait KdeTextInLinesMethods: KdeQtHandle<Class = sys::QTextEdit> {
    /// `setPlainText(const QString&)`: never read as markup. What was selected is not any more.
    fn set_text_in_lines(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::QTextEdit_SetPlainText(self.raw(ui)?.as_ptr(), lent(text)) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QTextEdit>> KdeTextInLinesMethods for H {}

/// Whose lines they are that a layout lays out.
#[derive(Debug)]
struct KdeFieldOfLines {
    field: KdeQtParented<sys::QTextEdit>,
    most_lines_in_sight: u32,
}

impl KdeFieldOfLines {
    /// `setFixedHeight`. How far a line is from the next is asked each time, since the font can have changed: that changes the height too, and so this
    /// is called.
    fn be_as_high_as(&self, ui: KdeUiThread, lines: f64) -> Result<(), KdeQtObjectGone> {
        let field: *mut sys::QWidget = self.field.as_ptr_now(ui)?.cast();
        // SAFETY: alive, on its thread, and starts with its QWidget (upcasts.rs).
        unsafe {
            let most = sys::QFontMetricsF_LineSpacing(measures_of_its_font(field).as_ptr()) * f64::from(self.most_lines_in_sight.max(1));
            sys::QWidget_SetFixedHeight(field, whole_pixels(lines.min(most)));
        }
        Ok(())
    }
}

thread_local! {
    static LAID_OUT: KdeCallbackState<KdeFieldOfLines> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn lines_changed(layout: *mut sys::QAbstractTextDocumentLayout, size: *mut sys::QSizeF) {
    callback::enter("the slot of QAbstractTextDocumentLayout::documentSizeChanged", |ui| {
        if let Some(of) = callback::state_of::<sys::QAbstractTextDocumentLayout, _>(&LAID_OUT, layout) {
            // SAFETY: Qt passes a size that is there until the slot returns.
            let lines = unsafe { sys::QSizeF_Height(size) };
            let _ = of.be_as_high_as(ui, lines); // Gone: its document goes last.
        }
    });
}

/// `QTextEdit::createMimeDataFromSelection`, for Ctrl+C, the menu, what the middle button pastes and what is dragged out of it: the text, and nothing of how
/// it looks. Qt's own has a space for every U+00A0 (`QTextDocument::toPlainText`, 6.12.1), and is not asked.
unsafe extern "C" fn what_is_copied(field: *const sys::QTextEdit) -> *mut sys::QMimeData {
    /// `QTextCursor::selectedText` has it where a paragraph ends.
    const END_OF_A_PARAGRAPH: char = '\u{2029}';
    callback::enter("QTextEdit::createMimeDataFromSelection", |_ui| {
        // SAFETY: Qt passes the field, alive. The cursor is a value for us to delete, and its text a string for us to free. Whoever asked becomes the owner
        // of what is returned.
        unsafe {
            let cursor: KdeQtOwned<sys::QTextCursor> = KdeQtOwned::from_raw(sys::QTextEdit_TextCursor(field));
            let selected = KdeReturnedString::from_raw(sys::QTextCursor_SelectedText(cursor.as_ptr()));
            let copied = sys::QMimeData_New();
            sys::QMimeData_SetText(copied, lent(&selected.as_str().replace(END_OF_A_PARAGRAPH, "\n")));
            copied
        }
    })
}

/// `QTextEdit::wheelEvent`. With Ctrl, Qt makes the letters of a text larger that is only to be read, and those of nothing around it.
unsafe extern "C" fn wheel_turned(field: *mut sys::QTextEdit, event: *mut sys::QWheelEvent) {
    const CTRL: c_int = sys::QT_KEYBOARDMODIFIER_CONTROLMODIFIER as c_int;
    callback::enter("QTextEdit::wheelEvent", |_ui| {
        // SAFETY: Qt passes the field and a live event, which starts with its QInputEvent and its QEvent (upcasts.rs). Otherwise this is what `wheelEvent`
        // does when not overridden.
        unsafe {
            if sys::QInputEvent_Modifiers(event.cast()) & CTRL != 0 {
                sys::QEvent_Ignore(event.cast());
            } else {
                sys::QTextEdit_SuperWheelEvent(field, event);
            }
        }
    });
}
