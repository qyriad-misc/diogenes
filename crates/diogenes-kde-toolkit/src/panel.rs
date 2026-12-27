//! `QDockWidget`: a panel at the side of a main window, which people can close, move to the other side and make wider.
//!
//! Whether it is there, where and how wide is kept with the window's state (`KMainWindow::saveMainWindowSettings`), under its
//! name. So make it before [`setup_gui`](crate::KdeXmlGuiWindowMethods::setup_gui), which reads that.

use std::ffi::{CString, c_int};
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::{KdeQtDeletable, KdeUpcastsTo};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::lent;
use crate::thread::KdeUiThread;

/// `new QDockWidget(title, window)` with this in it, at the right, and so wide until somebody makes it otherwise. `name` is what the window's state knows it by.
///
/// It cannot be torn off: on Wayland a window cannot be dragged back into another.
///
/// # Panics
///
/// If `name` has a NUL in it.
pub fn new_side_panel<M, W>(ui: KdeUiThread, window: &M, name: &str, title: &str, width: i32, content: KdeQtOwned<W>) -> Result<KdeQtParented<sys::QDockWidget>, KdeQtObjectGone>
where
    M: KdeQtHandle<Class: KdeUpcastsTo<sys::QMainWindow>>,
    W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
{
    const AT_THE_RIGHT: c_int = sys::QT_DOCKWIDGETAREA_RIGHTDOCKWIDGETAREA as c_int;
    const AT_A_SIDE: c_int = AT_THE_RIGHT | sys::QT_DOCKWIDGETAREA_LEFTDOCKWIDGETAREA as c_int;
    const FEATURES: c_int = (sys::QDOCKWIDGET_DOCKWIDGETFEATURE_DOCKWIDGETCLOSABLE | sys::QDOCKWIDGET_DOCKWIDGETFEATURE_DOCKWIDGETMOVABLE) as c_int;
    let name = CString::new(name).expect("a panel's name holds no NUL");
    let window: *mut sys::QMainWindow = window.raw(ui)?.as_ptr().cast();
    // SAFETY: alive, on its thread, and a QMainWindow at this address (`KdeUpcastsTo`), which starts with its QWidget and becomes
    // the panel's parent. The strings are copied, the lists are read during the call, and the panel becomes the content's parent. The content is new to it and has no
    // parent, so it holds neither.
    unsafe {
        let panel = sys::QDockWidget_New4(lent(title), window.cast());
        sys::QObject_SetObjectName(panel.cast(), name.as_ptr());
        sys::QDockWidget_SetAllowedAreas(panel, AT_A_SIDE);
        sys::QDockWidget_SetFeatures(panel, FEATURES);
        // KDE would put an access key in its title, which nobody can press there, and Qt takes each new title for the text of the
        // panel's action too (`KAcceleratorManagerPrivate::calculateAccelerators`, `QDockWidget::changeEvent`).
        sys::KAcceleratorManager_SetNoAccel(panel.cast());
        content.adopted(ui, |content| sys::QDockWidget_SetWidget(panel, content.cast()));
        sys::QMainWindow_AddDockWidget(window, AT_THE_RIGHT, panel);
        let (mut panels, mut widths) = ([panel], [width]);
        let panels = sys::libqt_list { len: panels.len(), data: sys::libqt_list__bindgen_ty_1 { ptr: panels.as_mut_ptr().cast() } };
        let widths = sys::libqt_list { len: widths.len(), data: sys::libqt_list__bindgen_ty_1 { ints: widths.as_mut_ptr() } };
        sys::QMainWindow_ResizeDocks(window, panels, widths, sys::QT_ORIENTATION_HORIZONTAL as c_int);
        Ok(KdeQtParented::from_raw(ui, panel))
    }
}

/// `new QScrollArea()` without a frame, and in it this, as wide as there is room and wider if it has to be.
///
/// The Tab key stops at it only while there is something to scroll. Qt would have it stop always, and then nothing shows where the keyboard is: Breeze
/// shows it on the handle of the scroll bar.
pub fn new_scrolled<W>(ui: KdeUiThread, content: KdeQtOwned<W>) -> Result<(KdeQtOwned<sys::QScrollArea>, KdeQtParented<W>), KdeQtObjectGone>
where
    W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
{
    // SAFETY: the application object exists (`ui`); a new object without a parent, which becomes the content's parent. Its scroll bars are its
    // own, and each starts with its QAbstractSlider (upcasts.rs); the slot captures nothing.
    unsafe {
        let area: KdeQtOwned<sys::QScrollArea> = KdeQtOwned::from_raw_object(ui, sys::QScrollArea_New2());
        sys::QScrollArea_SetWidgetResizable(area.as_ptr(), true);
        sys::QFrame_SetFrameShape(area.as_ptr().cast(), sys::QFRAME_SHAPE_NOFRAME as c_int);
        be_a_stop_if_it_scrolls(ui, &KdeQtParented::from_raw(ui, area.as_ptr()))?;
        for bar in [sys::QAbstractScrollArea_VerticalScrollBar(area.as_ptr().cast()), sys::QAbstractScrollArea_HorizontalScrollBar(area.as_ptr().cast())] {
            let bar: KdeQtParented<sys::QAbstractSlider> = KdeQtParented::from_raw(ui, bar.cast());
            callback::table(&SCROLLED).insert(ui, &bar, KdeQtParented::from_raw(ui, area.as_ptr()))?;
            sys::QAbstractSlider_Connect_RangeChanged(bar.as_ptr_now(ui)?, range_changed);
        }
        let content = content.adopted(ui, |content| sys::QScrollArea_SetWidget(area.as_ptr(), content.cast()));
        Ok((area, content))
    }
}

fn be_a_stop_if_it_scrolls(ui: KdeUiThread, area: &KdeQtParented<sys::QScrollArea>) -> Result<(), KdeQtObjectGone> {
    let area = area.as_ptr_now(ui)?;
    // SAFETY: alive, on its thread, and starts with its QAbstractScrollArea and its QWidget (upcasts.rs). Its bars are always there.
    unsafe {
        let bars = [sys::QAbstractScrollArea_VerticalScrollBar(area.cast()), sys::QAbstractScrollArea_HorizontalScrollBar(area.cast())];
        let scrolls = bars.iter().any(|bar| sys::QAbstractSlider_Maximum(bar.cast()) > sys::QAbstractSlider_Minimum(bar.cast()));
        let policy = if scrolls { sys::QT_FOCUSPOLICY_STRONGFOCUS } else { sys::QT_FOCUSPOLICY_NOFOCUS };
        sys::QWidget_SetFocusPolicy(area.cast(), policy as c_int);
    }
    Ok(())
}

/// `QDockWidget`'s methods.
pub trait KdeSidePanelMethods: KdeQtHandle<Class = sys::QDockWidget> {
    /// `toggleViewAction()`: the panel's own action, which has a check mark while it is there. Its text is the panel's title until
    /// it is given another.
    fn toggle_action(&self, ui: KdeUiThread) -> Result<KdeQtParented<sys::QAction>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the action is the panel's child.
        Ok(unsafe { KdeQtParented::from_raw(ui, sys::QDockWidget_ToggleViewAction(self.raw(ui)?.as_ptr())) })
    }

    /// `visibilityChanged(bool)`: it has come into view or gone out of it, whoever did it, and with its window too. Whether it is
    /// *meant* to be there is [`is_wanted_visible`](crate::KdeWidgetMethods::is_wanted_visible).
    fn on_shown_or_hidden(&self, ui: KdeUiThread, changed: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&SHOWN_OR_HIDDEN);
        let already_connected = table.get::<sys::QDockWidget>(raw).is_some();
        table.insert(ui, self, OnShownOrHidden(Box::new(changed)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QDockWidget_Connect_VisibilityChanged(raw, visibility_changed) };
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QDockWidget>> KdeSidePanelMethods for H {}

struct OnShownOrHidden(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnShownOrHidden {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnShownOrHidden(…)")
    }
}

thread_local! {
    static SCROLLED: KdeCallbackState<KdeQtParented<sys::QScrollArea>> = const { KdeCallbackState::new() };
    static SHOWN_OR_HIDDEN: KdeCallbackState<OnShownOrHidden> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn visibility_changed(panel: *mut sys::QDockWidget, _is_visible: bool) {
    callback::enter("the slot of QDockWidget::visibilityChanged", |ui| {
        if let Some(changed) = callback::state_of::<sys::QDockWidget, _>(&SHOWN_OR_HIDDEN, panel) {
            (changed.0)(ui);
        }
    });
}

unsafe extern "C" fn range_changed(bar: *mut sys::QAbstractSlider, _least: c_int, _most: c_int) {
    callback::enter("the slot of QAbstractSlider::rangeChanged", |ui| {
        if let Some(area) = callback::state_of::<sys::QAbstractSlider, _>(&SCROLLED, bar) {
            let _ = be_a_stop_if_it_scrolls(ui, &area); // Gone: its bars go last.
        }
    });
}
