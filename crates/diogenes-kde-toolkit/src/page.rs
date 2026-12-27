//! The few widgets a page of text and one button is made of, and what holds them.
//!
//! Every text is shown as it is, never read as markup: Qt guesses by default, and
//! what is shown may quote a file's name.

use std::borrow::Cow;
use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::{KdeQtClass, KdeQtDeletable, KdeUpcastsTo};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{KdeReturnedString, escaped, lent, shown_as_it_is};
use crate::theme_icon::icon_of_a_type;
use crate::thread::KdeUiThread;
use crate::widget::every_below;

const PLAIN_TEXT: c_int = sys::QT_TEXTFORMAT_PLAINTEXT as c_int;
const CENTRED: c_int = sys::QT_ALIGNMENTFLAG_ALIGNHCENTER as c_int;
const WHERE_IT_FITS: c_int = 0;

/// `new QWidget()`: an area to put others in.
pub fn new_widget(ui: KdeUiThread) -> KdeQtOwned<sys::QWidget> {
    // SAFETY: the application object exists (`ui`); a new object without a parent.
    unsafe { KdeQtOwned::from_raw_object(ui, sys::QWidget_New2()) }
}

/// `new QLabel(text)`, centred, in as many lines as it needs.
pub fn new_centred_label(ui: KdeUiThread, text: &str) -> KdeQtOwned<sys::QLabel> {
    // SAFETY: as in `new_widget`; then alive, on its thread, and the text is copied.
    unsafe {
        let label: KdeQtOwned<sys::QLabel> = KdeQtOwned::from_raw_object(ui, sys::QLabel_New2());
        sys::QLabel_SetTextFormat(label.as_ptr(), PLAIN_TEXT);
        sys::QLabel_SetAlignment(label.as_ptr(), CENTRED);
        sys::QLabel_SetWordWrap(label.as_ptr(), true);
        sys::QLabel_SetText(label.as_ptr(), lent(text));
        label
    }
}

/// `new QLabel(text)` as far left as its language begins, in one line.
pub fn new_label(ui: KdeUiThread, text: &str) -> KdeQtOwned<sys::QLabel> {
    // SAFETY: as in `new_centred_label`.
    unsafe {
        let label: KdeQtOwned<sys::QLabel> = KdeQtOwned::from_raw_object(ui, sys::QLabel_New2());
        sys::QLabel_SetTextFormat(label.as_ptr(), PLAIN_TEXT);
        sys::QLabel_SetText(label.as_ptr(), lent(text));
        label
    }
}

/// `new KSqueezedTextLabel()`, empty: one line, as narrow as it has to be, with "…" in its middle where the text is longer. All of that
/// is in its tool tip then, and is what is copied from it. Neither is ever read as markup.
pub fn new_squeezed_label(ui: KdeUiThread) -> KdeQtOwned<sys::KSqueezedTextLabel> {
    // SAFETY: as in `new_widget`; it starts with its QLabel (upcasts.rs).
    unsafe {
        let label: KdeQtOwned<sys::KSqueezedTextLabel> = KdeQtOwned::from_raw_object(ui, sys::KSqueezedTextLabel_New2());
        sys::QLabel_SetTextFormat(label.as_ptr().cast(), PLAIN_TEXT);
        keep_tool_tip_as_it_is(label.as_ptr());
        label
    }
}

/// From now on, and now, a label that KDE has squeezed has the whole text for its tool tip and never markup.
///
/// # Safety
///
/// The label is alive, on its thread.
pub(crate) unsafe fn keep_tool_tip_as_it_is(label: *mut sys::KSqueezedTextLabel) {
    // SAFETY: the caller's promise. The label becomes the filter's parent, and deletes it.
    unsafe {
        let filter = sys::QObject_New2(label.cast());
        sys::QObject_OnEventFilter(filter, show_tool_tip_as_it_is);
        sys::QObject_InstallEventFilter(label.cast(), filter);
        make_tool_tip_as_it_is(label);
    }
}

/// # Safety
///
/// As above.
unsafe fn make_tool_tip_as_it_is(label: *mut sys::KSqueezedTextLabel) {
    // SAFETY: the caller's promise; a label starts with its QWidget. Each call returns a string for us to free, or copies one.
    unsafe {
        let tool_tip = KdeReturnedString::from_raw(sys::QWidget_ToolTip(label.cast()));
        let text = KdeReturnedString::from_raw(sys::KSqueezedTextLabel_FullText(label));
        // What is set here is not the text any more, so the change that it is ends there.
        if let Cow::Owned(markup) = shown_as_it_is(&text.as_str())
            && tool_tip.as_str() == text.as_str()
        {
            sys::QWidget_SetToolTip(label.cast(), lent(&markup));
        }
    }
}

/// `QObject::eventFilter` of a `KSqueezedTextLabel`. That class makes its whole text its tool tip whenever it is squeezed anew
/// (`squeezeTextToLabel`, KWidgetsAddons 6.33.0), and Qt reads a tool tip that looks like markup as that. No format can be set for one.
unsafe extern "C" fn show_tool_tip_as_it_is(_filter: *mut sys::QObject, label: *mut sys::QObject, event: *mut sys::QEvent) -> bool {
    const TOOL_TIP_CHANGE: c_int = sys::QEVENT_TYPE_TOOLTIPCHANGE as c_int;
    // SAFETY: Qt passes a live event.
    if unsafe { sys::QEvent_Type(event) } != TOOL_TIP_CHANGE {
        return false;
    }
    callback::enter("the event filter for a label's tool tip", |_ui| {
        // SAFETY: the filter is installed on labels of this class alone, and Qt passes the one whose event it is, alive, whose QObject
        // is at its beginning.
        unsafe { make_tool_tip_as_it_is(label.cast()) };
        false
    })
}

/// `KSqueezedTextLabel`'s methods.
pub trait KdeSqueezedLabelMethods: KdeQtHandle<Class = sys::KSqueezedTextLabel> {
    /// `setText(const QString&)`: all of it, which is also what a screen reader is given.
    ///
    /// It is no virtual function of `QLabel`'s: that one of the same name shows a text without squeezing it.
    fn set_full_text(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        let label = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread, and starts with its QWidget; the text is copied.
        unsafe {
            sys::KSqueezedTextLabel_SetText(label, lent(text));
            sys::QWidget_SetAccessibleName(label.cast(), lent(text));
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::KSqueezedTextLabel>> KdeSqueezedLabelMethods for H {}

/// `QLabel`'s methods.
pub trait KdeLabelMethods: KdeQtHandle<Class = sys::QLabel> {
    /// `setText(const QString&)`: read as the label was told to when it was made.
    fn set_label_text(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::QLabel_SetText(self.raw(ui)?.as_ptr(), lent(text)) };
        Ok(())
    }

    /// `setWordWrap(true)`
    fn break_lines(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::QLabel_SetWordWrap(self.raw(ui)?.as_ptr(), true) };
        Ok(())
    }

    /// People can select it, with the mouse and then with the keyboard, and copy it.
    fn let_it_be_copied(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        const SELECTABLE: c_int = (sys::QT_TEXTINTERACTIONFLAG_TEXTSELECTABLEBYMOUSE | sys::QT_TEXTINTERACTIONFLAG_TEXTSELECTABLEBYKEYBOARD) as c_int;
        // SAFETY: alive, on its thread.
        unsafe { sys::QLabel_SetTextInteractionFlags(self.raw(ui)?.as_ptr(), SELECTABLE) };
        Ok(())
    }

    /// Shows the icon of this name, or if the theme has none, of the other, or if it has neither, its picture for any file: as [`new_picture`],
    /// and as a list shows a [`ThemeIconOr`](crate::KdeCellValue::ThemeIconOr).
    fn set_picture(&self, ui: KdeUiThread, name: &str, otherwise: &str, extent: i32) -> Result<(), KdeQtObjectGone> {
        let label = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread; the names are only read. As in `new_picture`.
        unsafe {
            let icon = icon_of_a_type(name, otherwise);
            let pixmap: KdeQtOwned<sys::QPixmap> = KdeQtOwned::from_raw(sys::QIcon_Pixmap3(icon.as_ptr(), extent));
            sys::QLabel_SetPixmap(label, pixmap.as_ptr());
        }
        Ok(())
    }

    /// `text()`
    fn label_text(&self, ui: KdeUiThread) -> Result<String, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; returns a string for us to free.
        let text = unsafe { KdeReturnedString::from_raw(sys::QLabel_Text(self.raw(ui)?.as_ptr())) };
        Ok(text.as_str().into_owned())
    }
}

impl<H: KdeQtHandle<Class = sys::QLabel>> KdeLabelMethods for H {}

/// `new QLabel()` with the pixmap of `QIcon::fromTheme(name)`, centred, `extent`
/// device-independent pixels wide and high.
pub fn new_picture(ui: KdeUiThread, name: &str, extent: i32) -> KdeQtOwned<sys::QLabel> {
    // SAFETY: as in `new_centred_label`; the icon and the pixmap are values for us to
    // delete, and `setPixmap` copies.
    unsafe {
        let label: KdeQtOwned<sys::QLabel> = KdeQtOwned::from_raw_object(ui, sys::QLabel_New2());
        let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_FromTheme(lent(name)));
        // pixmap(int extent)
        let pixmap: KdeQtOwned<sys::QPixmap> = KdeQtOwned::from_raw(sys::QIcon_Pixmap3(icon.as_ptr(), extent));
        sys::QLabel_SetPixmap(label.as_ptr(), pixmap.as_ptr());
        sys::QLabel_SetAlignment(label.as_ptr(), CENTRED);
        label
    }
}

/// `new KTitleWidget()` with this text, centred.
///
/// `KTitleWidget` reads markup if it finds any, and has no way to be told not to; so
/// give it an app's own words and no file's name.
pub fn new_centred_title(ui: KdeUiThread, text: &str) -> KdeQtOwned<sys::KTitleWidget> {
    // SAFETY: as in `new_centred_label`.
    unsafe {
        let title: KdeQtOwned<sys::KTitleWidget> = KdeQtOwned::from_raw_object(ui, sys::KTitleWidget_New2());
        // setText(const QString& text, Qt::Alignment)
        sys::KTitleWidget_SetText22(title.as_ptr(), lent(text), CENTRED);
        title
    }
}

/// `new QToolButton()` whose default action is `action`, whose text, icon, shortcut
/// hint and enablement it follows; its text beside its icon.
pub fn new_action_button<A>(ui: KdeUiThread, action: &A) -> Result<KdeQtOwned<sys::QToolButton>, KdeQtObjectGone>
where
    A: KdeQtHandle<Class = sys::QAction>,
{
    const BESIDE: c_int = sys::QT_TOOLBUTTONSTYLE_TOOLBUTTONTEXTBESIDEICON as c_int;
    let action = action.raw(ui)?.as_ptr();
    // SAFETY: as in `new_centred_label`. The button does not own the action, and
    // forgets one that is destroyed.
    unsafe {
        let button: KdeQtOwned<sys::QToolButton> = KdeQtOwned::from_raw_object(ui, sys::QToolButton_New2());
        sys::QToolButton_SetToolButtonStyle(button.as_ptr(), BESIDE);
        sys::QToolButton_SetDefaultAction(button.as_ptr(), action);
        Ok(button)
    }
}

/// The same with nothing but its icon, and flat until the pointer is on it: `setAutoRaise(true)`. Its text is its tool tip,
/// and what a screen reader calls it.
pub fn new_flat_icon_button<A>(ui: KdeUiThread, action: &A) -> Result<KdeQtOwned<sys::QToolButton>, KdeQtObjectGone>
where
    A: KdeQtHandle<Class = sys::QAction>,
{
    const ICON_ONLY: c_int = sys::QT_TOOLBUTTONSTYLE_TOOLBUTTONICONONLY as c_int;
    let button = new_action_button(ui, action)?;
    // SAFETY: just made, on this thread.
    unsafe {
        sys::QToolButton_SetToolButtonStyle(button.as_ptr(), ICON_ONLY);
        sys::QToolButton_SetAutoRaise(button.as_ptr(), true);
    }
    Ok(button)
}

/// `QToolButton`'s methods.
pub trait KdeToolButtonMethods: KdeQtHandle<Class = sys::QToolButton> {
    /// `setDefaultAction(action)`: follows this one from now on, and not the one before.
    fn set_default_action<A: KdeQtHandle<Class = sys::QAction>>(&self, ui: KdeUiThread, action: &A) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread; as for `new_action_button`.
        unsafe { sys::QToolButton_SetDefaultAction(self.raw(ui)?.as_ptr(), action.raw(ui)?.as_ptr()) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QToolButton>> KdeToolButtonMethods for H {}

/// Where a widget goes in its row of a [`KdeColumnMethods`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeRowFill {
    /// The whole width.
    FullWidth,
    /// As wide as it wants to be, in the middle.
    Centred,
}

/// `new QVBoxLayout(widget)`: the widgets added are below one another in `widget`,
/// which owns the layout.
///
/// # Panics
///
/// If the widget has a layout, as some have from birth: it would keep that, and nothing
/// would own what is added to the second.
#[track_caller]
pub fn lay_out_as_column<W>(ui: KdeUiThread, widget: &W) -> Result<KdeQtParented<sys::QVBoxLayout>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    let widget: *mut sys::QWidget = widget.raw(ui)?.as_ptr().cast();
    // SAFETY: the widget is alive, on its thread, and a QWidget at this address
    // (`KdeUpcastsTo`); it becomes the layout's parent.
    unsafe {
        assert!(sys::QWidget_Layout(widget).is_null(), "the widget is to be laid out as a column, and has a layout already");
        Ok(KdeQtParented::from_raw(ui, sys::QVBoxLayout_New(widget)))
    }
}

/// What a column of widgets can do.
pub trait KdeColumnMethods: KdeQtHandle<Class = sys::QVBoxLayout> {
    /// `addWidget(widget, stretch, alignment)`: the column's widget adopts it. Of the
    /// height nobody needs it gets `stretch` parts.
    ///
    /// # Panics
    ///
    /// If the column is somewhere inside `widget`.
    fn add_row<W>(&self, ui: KdeUiThread, widget: KdeQtOwned<W>, stretch: i32, fill: KdeRowFill) -> Result<KdeQtParented<W>, KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let column: *mut sys::QBoxLayout = self.raw(ui)?.as_ptr().cast();
        let alignment = match fill {
            KdeRowFill::FullWidth => WHERE_IT_FITS,
            KdeRowFill::Centred => CENTRED,
        };
        // SAFETY: alive, on its thread, and starts with its QBoxLayout (upcasts.rs).
        // The layout has a widget (`lay_out_as_column`), which becomes the parent.
        unsafe { refuse_a_circle(widget.as_ptr().cast(), sys::QLayout_ParentWidget(column.cast())) };
        // SAFETY: as above.
        Ok(unsafe { widget.adopted(ui, |widget| sys::QBoxLayout_AddWidget3(column, widget.cast(), stretch, alignment)) })
    }

    /// `addStretch(stretch)`: empty height.
    fn add_empty(&self, ui: KdeUiThread, stretch: i32) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `add_row`.
        unsafe { sys::QBoxLayout_AddStretch1(self.raw(ui)?.as_ptr().cast(), stretch) };
        Ok(())
    }

    /// `activate()`: gives each row its place now, and not once the event loop is reached. Until then nothing is painted, so
    /// whoever asks where something is, and moves something else by the answer, does it before anybody sees either.
    fn lay_out_now(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and starts with its QLayout (upcasts.rs).
        unsafe { sys::QLayout_Activate(self.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }

    /// `setContentsMargins` with the same on every side: the rows keep their distance from each other.
    fn set_margins(&self, ui: KdeUiThread, margin: i32) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and starts with its QLayout (upcasts.rs).
        unsafe { sys::QLayout_SetContentsMargins(self.raw(ui)?.as_ptr().cast(), margin, margin, margin, margin) };
        Ok(())
    }

    /// `setContentsMargins(0, 0, 0, 0)` and `setSpacing(0)`: the rows touch each other
    /// and the edges.
    fn set_seamless(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        let column = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread, and starts with its QLayout (upcasts.rs).
        unsafe {
            sys::QLayout_SetContentsMargins(column.cast(), 0, 0, 0, 0);
            sys::QVBoxLayout_SetSpacing(column, 0);
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QVBoxLayout>> KdeColumnMethods for H {}

/// `new QHBoxLayout(widget)`: the widgets added are beside one another in `widget`, which owns the layout, with `margin`
/// device-independent pixels around them all.
///
/// # Panics
///
/// As [`lay_out_as_column`].
#[track_caller]
pub fn lay_out_as_row<W>(ui: KdeUiThread, widget: &W, margin: i32) -> Result<KdeQtParented<sys::QHBoxLayout>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    let widget: *mut sys::QWidget = widget.raw(ui)?.as_ptr().cast();
    // SAFETY: as in `lay_out_as_column`; a QHBoxLayout starts with its QLayout (upcasts.rs).
    unsafe {
        assert!(sys::QWidget_Layout(widget).is_null(), "the widget is to be laid out as a row, and has a layout already");
        let row = sys::QHBoxLayout_New(widget);
        sys::QLayout_SetContentsMargins(row.cast(), margin, margin, margin, margin);
        Ok(KdeQtParented::from_raw(ui, row))
    }
}

/// What a row of widgets can do.
pub trait KdeRowMethods: KdeQtHandle<Class = sys::QHBoxLayout> {
    /// `addWidget(widget, stretch)`: the row's widget adopts it. Of the width nobody needs it gets `stretch` parts.
    ///
    /// # Panics
    ///
    /// If the row is somewhere inside `widget`.
    fn add_beside<W>(&self, ui: KdeUiThread, widget: KdeQtOwned<W>, stretch: i32) -> Result<KdeQtParented<W>, KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let row: *mut sys::QBoxLayout = self.raw(ui)?.as_ptr().cast();
        // SAFETY: as in `KdeColumnMethods::add_row`.
        unsafe { refuse_a_circle(widget.as_ptr().cast(), sys::QLayout_ParentWidget(row.cast())) };
        // SAFETY: as above.
        Ok(unsafe { widget.adopted(ui, |widget| sys::QBoxLayout_AddWidget3(row, widget.cast(), stretch, WHERE_IT_FITS)) })
    }
}

impl<H: KdeQtHandle<Class = sys::QHBoxLayout>> KdeRowMethods for H {}

/// Panics if `widget` is `parent` or has it inside. Qt does not check, and walks up from a
/// widget to its window for ever, or until the stack ends.
///
/// # Safety
///
/// Both are alive, on this thread.
pub(crate) unsafe fn refuse_a_circle(widget: *mut sys::QWidget, parent: *mut sys::QWidget) {
    // SAFETY: the caller's promise.
    let inside = widget == parent || unsafe { sys::QWidget_IsAncestorOf(widget, parent) };
    assert!(!inside, "a widget cannot be put into itself, or into what is inside it");
}

/// `new QStackedWidget()`: several pages in one place.
pub fn new_stacked_widget(ui: KdeUiThread) -> KdeQtOwned<sys::QStackedWidget> {
    // SAFETY: as in `new_widget`.
    unsafe { KdeQtOwned::from_raw_object(ui, sys::QStackedWidget_New2()) }
}

/// `QStackedWidget`'s methods.
pub trait KdeStackedWidgetMethods: KdeQtHandle<Class = sys::QStackedWidget> {
    /// `addWidget(widget)`: the stack adopts it, and shows the first it gets.
    ///
    /// # Panics
    ///
    /// If the stack is somewhere inside `widget`.
    fn add_page<W>(&self, ui: KdeUiThread, widget: KdeQtOwned<W>) -> Result<KdeQtParented<W>, KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let stack = self.raw(ui)?.as_ptr();
        // SAFETY: both alive, on their thread; a QStackedWidget starts with its QWidget.
        unsafe { refuse_a_circle(widget.as_ptr().cast(), stack.cast()) };
        // SAFETY: alive, on its thread; the stack becomes the parent.
        Ok(unsafe {
            widget.adopted(ui, |widget| {
                sys::QStackedWidget_AddWidget(stack, widget.cast());
            })
        })
    }

    /// `removeWidget(page)`, and `page->deleteLater()`: it is not shown any more, and is
    /// deleted when the event loop is reached, so that a callback of the page's own may ask
    /// for this. Handles to it then find it gone.
    fn remove_page<W>(&self, ui: KdeUiThread, page: &KdeQtParented<W>) -> Result<(), KdeQtObjectGone>
    where
        W: KdeQtClass + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let (stack, page) = (self.raw(ui)?.as_ptr(), page.raw(ui)?.as_ptr());
        // SAFETY: both alive, on their thread, and the page a QWidget and a QObject at this
        // address. For a widget that is no page of the stack, `removeWidget` does nothing. The
        // object is Qt's to delete (`KdeQtParented`), and is deleted from the event loop.
        unsafe {
            sys::QStackedWidget_RemoveWidget(stack, page.cast());
            sys::QObject_DeleteLater(page.cast());
        }
        Ok(())
    }

    /// `setCurrentWidget(widget)`: one of its pages; Qt says so and does nothing for
    /// any other.
    fn show_page<W>(&self, ui: KdeUiThread, page: &W) -> Result<(), KdeQtObjectGone>
    where
        W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
    {
        // SAFETY: both alive, on their thread, and the page a QWidget at this address.
        unsafe { sys::QStackedWidget_SetCurrentWidget(self.raw(ui)?.as_ptr(), page.raw(ui)?.as_ptr().cast()) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QStackedWidget>> KdeStackedWidgetMethods for H {}

/// `KMessageWidget::MessageType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeMessageKind {
    Positive,
    Information,
    Warning,
    Error,
}

/// `KMessageWidget::Position`: where in the window it is, which says which of its edges
/// has a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeMessagePosition {
    Inline,
    Header,
    Footer,
}

/// `new KMessageWidget()`, hidden, without a button that closes it.
pub fn new_message_widget(ui: KdeUiThread, position: KdeMessagePosition) -> KdeQtOwned<sys::KMessageWidget> {
    let position = match position {
        KdeMessagePosition::Inline => sys::KMESSAGEWIDGET_POSITION_INLINE,
        KdeMessagePosition::Header => sys::KMESSAGEWIDGET_POSITION_HEADER,
        KdeMessagePosition::Footer => sys::KMESSAGEWIDGET_POSITION_FOOTER,
    };
    // SAFETY: as in `new_centred_label`; a KMessageWidget starts with its QWidget
    // (upcasts.rs).
    unsafe {
        let message: KdeQtOwned<sys::KMessageWidget> = KdeQtOwned::from_raw_object(ui, sys::KMessageWidget_New2());
        sys::KMessageWidget_SetTextFormat(message.as_ptr(), PLAIN_TEXT);
        sys::KMessageWidget_SetWordWrap(message.as_ptr(), true);
        sys::KMessageWidget_SetCloseButtonVisible(message.as_ptr(), false);
        sys::KMessageWidget_SetPosition(message.as_ptr(), c_int::try_from(position).expect("Position's values are small"));
        sys::QWidget_SetVisible(message.as_ptr().cast(), false);
        message
    }
}

/// `KMessageWidget`'s methods.
pub trait KdeMessageWidgetMethods: KdeQtHandle<Class = sys::KMessageWidget> {
    /// `setMessageType(kind)` and `setText(const QString&)`, with a first line that stands out
    /// if there is a `heading`. KDE's class has no heading of its own; its apps make the words
    /// that matter bold (Okular's `part.cpp`, 26.12.0). Both are shown as they are, never read as
    /// markup.
    fn set_message(&self, ui: KdeUiThread, kind: KdeMessageKind, heading: Option<&str>, text: &str) -> Result<(), KdeQtObjectGone> {
        const RICH_TEXT: c_int = sys::QT_TEXTFORMAT_RICHTEXT as c_int;
        let kind = match kind {
            KdeMessageKind::Positive => sys::KMESSAGEWIDGET_MESSAGETYPE_POSITIVE,
            KdeMessageKind::Information => sys::KMESSAGEWIDGET_MESSAGETYPE_INFORMATION,
            KdeMessageKind::Warning => sys::KMESSAGEWIDGET_MESSAGETYPE_WARNING,
            KdeMessageKind::Error => sys::KMESSAGEWIDGET_MESSAGETYPE_ERROR,
        };
        let message = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread; the text is copied.
        unsafe {
            sys::KMessageWidget_SetMessageType(message, c_int::try_from(kind).expect("MessageType's values are small"));
            match heading {
                None => {
                    sys::KMessageWidget_SetTextFormat(message, PLAIN_TEXT);
                    sys::KMessageWidget_SetText(message, lent(text));
                }
                Some(heading) => {
                    sys::KMessageWidget_SetTextFormat(message, RICH_TEXT);
                    sys::KMessageWidget_SetText(message, lent(&format!("<b>{}</b><br/>{}", escaped(heading), escaped(text))));
                }
            }
        }
        Ok(())
    }

    /// Gives it KDE's close button, and runs `closed` each time somebody has closed it with that and it is out of sight
    /// (`hideAnimationFinished`). Not if it is hidden otherwise. It is there still, and can be shown again.
    fn let_it_be_closed(&self, ui: KdeUiThread, closed: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&CLOSED);
        let already_connected = table.get::<sys::KMessageWidget>(raw).is_some();
        table.insert(ui, self, OnClosed(Box::new(closed)))?;
        // SAFETY: alive, on its thread; the slot captures nothing.
        unsafe {
            sys::KMessageWidget_SetCloseButtonVisible(raw, true);
            if !already_connected {
                sys::KMessageWidget_Connect_HideAnimationFinished(raw, message_closed);
            }
        }
        Ok(())
    }

    /// `isHideAnimationRunning()`: somebody has closed it, and it is going out of sight.
    fn is_being_closed(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        Ok(unsafe { sys::KMessageWidget_IsHideAnimationRunning(self.raw(ui)?.as_ptr()) })
    }

    /// `text()`, as it was set.
    ///
    /// For tests: what somebody reads in it.
    fn message_text(&self, ui: KdeUiThread) -> Result<String, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; returns a string for us to free.
        let text = unsafe { KdeReturnedString::from_raw(sys::KMessageWidget_Text(self.raw(ui)?.as_ptr())) };
        Ok(text.as_str().into_owned())
    }

    /// `messageType()`: its colour and its icon.
    ///
    /// `None`: a type that KDE has added since.
    ///
    /// For tests: that what is missing is told as a warning.
    fn message_kind(&self, ui: KdeUiThread) -> Result<Option<KdeMessageKind>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        let kind = unsafe { sys::KMessageWidget_MessageType(self.raw(ui)?.as_ptr()) };
        Ok(match u32::try_from(kind) {
            Ok(sys::KMESSAGEWIDGET_MESSAGETYPE_POSITIVE) => Some(KdeMessageKind::Positive),
            Ok(sys::KMESSAGEWIDGET_MESSAGETYPE_INFORMATION) => Some(KdeMessageKind::Information),
            Ok(sys::KMESSAGEWIDGET_MESSAGETYPE_WARNING) => Some(KdeMessageKind::Warning),
            Ok(sys::KMESSAGEWIDGET_MESSAGETYPE_ERROR) => Some(KdeMessageKind::Error),
            _ => None,
        })
    }

    /// `animatedHide()`, as its close button does.
    ///
    /// For tests: nobody is there to press it.
    fn close_message(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        unsafe { sys::KMessageWidget_AnimatedHide(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// `clearActions()`, then `addAction(action)` for each: these are its buttons, in this order.
    /// The actions stay whose they were.
    fn set_buttons<'a, A: KdeQtHandle<Class = sys::QAction> + 'a>(
        &self,
        ui: KdeUiThread,
        actions: impl IntoIterator<Item = &'a A>,
    ) -> Result<(), KdeQtObjectGone> {
        let message = self.raw(ui)?.as_ptr();
        // SAFETY: both alive, on their thread. The widget forgets an action that is destroyed.
        unsafe {
            sys::KMessageWidget_ClearActions(message);
            for action in actions {
                sys::KMessageWidget_AddAction(message, action.raw(ui)?.as_ptr());
            }
        }
        Ok(())
    }

    /// `setFocus()` of the button that it has for this action, if it has one: whether it has. Left to Qt, the text gets the keyboard, which
    /// is something that can be copied from.
    fn focus_on_button_for(&self, ui: KdeUiThread, action: &KdeQtParented<sys::QAction>) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and starts with its QObject (upcasts.rs).
        let message = unsafe { KdeQtParented::<sys::QObject>::from_raw(ui, self.raw(ui)?.as_ptr().cast()) };
        let action = action.as_ptr_now(ui)?;
        for button in every_below::<sys::QToolButton>(ui, &message)? {
            let button = button.as_ptr_now(ui)?;
            // SAFETY: just found, alive, on its thread, and starts with its QWidget (upcasts.rs).
            unsafe {
                if sys::QToolButton_DefaultAction(button) == action {
                    sys::QWidget_SetFocus(button.cast());
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

impl<H: KdeQtHandle<Class = sys::KMessageWidget>> KdeMessageWidgetMethods for H {}

struct OnClosed(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnClosed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnClosed(…)")
    }
}

thread_local! {
    static CLOSED: KdeCallbackState<OnClosed> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn message_closed(message: *mut sys::KMessageWidget) {
    callback::enter("the slot of KMessageWidget::hideAnimationFinished", |ui| {
        if let Some(closed) = callback::state_of::<sys::KMessageWidget, _>(&CLOSED, message) {
            (closed.0)(ui);
        }
    });
}
