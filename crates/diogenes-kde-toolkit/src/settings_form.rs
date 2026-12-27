//! `KConfigDialog`: a form for settings, with KDE's own buttons, and what a page of it is made of.
//!
//! It compares its controls with the items of a `KCoreConfigSkeleton`, and is told by it what "Defaults" makes of them. Here
//! that is in memory: who writes a setting, and where, is nothing the dialog knows (0045 section 5).

use std::cell::Cell;
use std::ffi::{CString, c_int};
use std::fmt;
use std::rc::Rc;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::{KdeQtDeletable, KdeUpcastsTo};
use crate::lifetime;
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::page::{KdeColumnMethods, KdeRowFill, lay_out_as_column, refuse_a_circle};
use crate::string::lent;
use crate::thread::KdeUiThread;

/// `KPageDialog::FaceType`: how a dialog's pages are chosen between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeConfigDialogFace {
    /// A list of them only if there are several.
    Auto,
    /// The list also for one.
    List,
}

/// `new KConfigDialog(parent, name, skeleton)`, not shown, and the skeleton, which goes with it. It is deleted once it has
/// closed. Without "Help", which KDE's class makes by itself, unless `has_help`.
pub fn new_config_dialog<W>(ui: KdeUiThread, parent: &W, name: &str, face: KdeConfigDialogFace, has_help: bool) -> Result<(KdeQtParented<sys::KConfigDialog>, KdeQtParented<sys::KCoreConfigSkeleton>), KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    const DELETE_ON_CLOSE: c_int = sys::QT_WIDGETATTRIBUTE_WA_DELETEONCLOSE as c_int;
    const HELP: c_int = sys::QDIALOGBUTTONBOX_STANDARDBUTTON_HELP as c_int;
    let parent: *mut sys::QWidget = parent.raw(ui)?.as_ptr().cast();
    // SAFETY: alive, on its thread, and a QWidget at this address (`KdeUpcastsTo`), which is the dialog's parent; the dialog
    // becomes the skeleton's. The name is copied. A KConfigDialog starts with its KPageDialog, that with its QWidget and its
    // QObject, and the skeleton and a QPushButton with theirs (upcasts.rs). Its button box is its own, and gives up a button that is
    // removed, which is then nobody's but its parent's.
    unsafe {
        let skeleton = sys::dio_kde_config_skeleton_in_memory(parent.cast());
        let dialog = sys::KConfigDialog_New(parent, lent(name), skeleton);
        sys::QObject_SetParent(skeleton.cast(), dialog.cast());
        sys::QWidget_SetAttribute(dialog.cast(), DELETE_ON_CLOSE);
        let face = match face {
            KdeConfigDialogFace::Auto => sys::KPAGEDIALOG_FACETYPE_AUTO,
            KdeConfigDialogFace::List => sys::KPAGEDIALOG_FACETYPE_LIST,
        };
        sys::KPageDialog_SetFaceType(dialog.cast(), face as c_int);
        if !has_help {
            let help: *mut sys::QPushButton = sys::KPageDialog_Button(dialog.cast(), HELP);
            if !help.is_null() {
                sys::QDialogButtonBox_RemoveButton(sys::KConfigDialog_ButtonBox(dialog), help.cast());
                sys::QObject_DeleteLater(help.cast());
            }
        }
        Ok((KdeQtParented::from_raw(ui, dialog), KdeQtParented::from_raw(ui, skeleton)))
    }
}

/// What an item of the form is now, as the dialog last took it from its control or was given it. C++ reads and writes it in
/// place, so it lives as long as the skeleton does, whoever still holds this.
#[derive(Debug, Clone)]
pub struct KdeFormValue<T: Copy>(Rc<Cell<T>>);

impl<T: Copy> KdeFormValue<T> {
    pub fn get(&self) -> T {
        self.0.get()
    }

    /// The dialog compares its control with this from now on. It is not told, and does not move the control.
    pub fn set(&self, value: T) {
        self.0.set(value);
    }
}

/// `KCoreConfigSkeleton`'s methods. A control is found by the name of its item ([`KdeFormControlMethods::be_the_control_of`]).
/// Add the items before the page that has the controls.
pub trait KdeConfigSkeletonMethods: KdeQtHandle<Class = sys::KCoreConfigSkeleton> {
    /// `addItemBool(name, reference, default)`
    fn add_flag(&self, ui: KdeUiThread, name: &str, value: bool, default: bool) -> Result<KdeFormValue<bool>, KdeQtObjectGone> {
        let skeleton = self.raw(ui)?.as_ptr();
        let item = kept_with(ui, self, default)?;
        // SAFETY: alive, on its thread; the name is copied. The reference is kept, and what it refers to lives until the skeleton
        // is destroyed (`kept_with`), in a `Cell`, which may change behind a shared reference.
        unsafe { sys::KCoreConfigSkeleton_AddItemBool3(skeleton, lent(name), item.0.as_ptr(), default) };
        // Adding it has read the default into it.
        item.set(value);
        Ok(item)
    }

    /// `addItemInt(name, reference, default)`: which of several, counted from 0, and -1 for none.
    fn add_position(&self, ui: KdeUiThread, name: &str, value: i32, default: i32) -> Result<KdeFormValue<i32>, KdeQtObjectGone> {
        let skeleton = self.raw(ui)?.as_ptr();
        let item = kept_with(ui, self, default)?;
        // SAFETY: as in `add_flag`.
        unsafe { sys::KCoreConfigSkeleton_AddItemInt3(skeleton, lent(name), item.0.as_ptr(), default) };
        item.set(value);
        Ok(item)
    }
}

impl<H: KdeQtHandle<Class = sys::KCoreConfigSkeleton>> KdeConfigSkeletonMethods for H {}

/// A value that lives at least until `object` is destroyed.
fn kept_with<T: Copy + 'static, H>(ui: KdeUiThread, object: &H, value: T) -> Result<KdeFormValue<T>, KdeQtObjectGone>
where
    H: KdeQtHandle<Class: KdeUpcastsTo<sys::QObject>> + ?Sized,
{
    let value = Rc::new(Cell::new(value));
    let kept = Rc::clone(&value);
    lifetime::when_destroyed(ui, object, move || drop(kept))?;
    Ok(KdeFormValue(value))
}

/// `KConfigDialog`'s methods.
pub trait KdeConfigDialogMethods: KdeQtHandle<Class = sys::KConfigDialog> {
    /// `addPage(page, name, icon, header)`: the dialog adopts it, and finds the controls in it.
    ///
    /// # Panics
    ///
    /// If the dialog is somewhere inside `page`.
    fn add_settings_page(&self, ui: KdeUiThread, page: KdeQtOwned<sys::QWidget>, name: &str, icon: &str, header: &str) -> Result<KdeQtParented<sys::QWidget>, KdeQtObjectGone> {
        let dialog = self.raw(ui)?.as_ptr();
        // SAFETY: both alive, on their thread; a KConfigDialog starts with its QWidget (upcasts.rs).
        unsafe { refuse_a_circle(page.as_ptr(), dialog.cast()) };
        // SAFETY: alive, on its thread; the strings are copied. A scroll area in the dialog becomes the parent.
        Ok(unsafe {
            page.adopted(ui, |page| {
                sys::KConfigDialog_AddPage4(dialog, page, lent(name), lent(icon), lent(header));
            })
        })
    }

    /// `button(which)->click()`, if it can be pressed, and whether it could.
    ///
    /// For tests: nobody is there to press it.
    fn press_settings_button(&self, ui: KdeUiThread, which: KdeSettingsButton) -> Result<bool, KdeQtObjectGone> {
        let which = match which {
            KdeSettingsButton::Apply => sys::QDIALOGBUTTONBOX_STANDARDBUTTON_APPLY,
            KdeSettingsButton::Ok => sys::QDIALOGBUTTONBOX_STANDARDBUTTON_OK,
            KdeSettingsButton::Defaults => sys::QDIALOGBUTTONBOX_STANDARDBUTTON_RESTOREDEFAULTS,
            KdeSettingsButton::Help => sys::QDIALOGBUTTONBOX_STANDARDBUTTON_HELP,
        };
        let which = c_int::try_from(which).expect("StandardButton's values are small");
        // SAFETY: alive, on its thread, and starts with its KPageDialog, as a QPushButton does with its QAbstractButton and its
        // QWidget (upcasts.rs). A button it does not have is null.
        unsafe {
            let button = sys::KPageDialog_Button(self.raw(ui)?.as_ptr().cast(), which);
            if button.is_null() || !sys::QWidget_IsEnabled(button.cast()) {
                return Ok(false);
            }
            sys::QAbstractButton_Click(button.cast());
        }
        Ok(true)
    }

    /// Runs `applied` once "Apply" or "OK" has put what the controls show into the items, if anything in them is another by that:
    /// `settingsChanged`.
    fn on_settings_applied(&self, ui: KdeUiThread, applied: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let raw = self.raw(ui)?.as_ptr();
        let table = callback::table(&APPLIED);
        let already_connected = table.get::<sys::KConfigDialog>(raw).is_some();
        table.insert(ui, self, OnApplied(Box::new(applied)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::KConfigDialog_Connect_SettingsChanged(raw, settings_changed) };
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::KConfigDialog>> KdeConfigDialogMethods for H {}

/// `QDialogButtonBox::StandardButton`, those of a `KConfigDialog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeSettingsButton {
    Apply,
    Ok,
    Defaults,
    Help,
}

/// `new QCheckBox(text)`: `&` stands before its access key.
pub fn new_check_box(ui: KdeUiThread, text: &str) -> KdeQtOwned<sys::QCheckBox> {
    // SAFETY: the application object exists (`ui`); a new object without a parent. The text is copied.
    unsafe { KdeQtOwned::from_raw_object(ui, sys::QCheckBox_New3(lent(text))) }
}

/// A flat `QGroupBox` without a title, and in it a `QRadioButton` for each of these, one under the other. `&` stands before each
/// access key. One is on at a time.
pub fn new_radio_buttons(ui: KdeUiThread, texts: &[String]) -> Result<(KdeQtOwned<sys::QGroupBox>, Vec<KdeQtParented<sys::QRadioButton>>), KdeQtObjectGone> {
    // SAFETY: as in `new_check_box`.
    let group: KdeQtOwned<sys::QGroupBox> = unsafe {
        let group = KdeQtOwned::from_raw_object(ui, sys::QGroupBox_New2());
        sys::QGroupBox_SetFlat(group.as_ptr(), true);
        group
    };
    let column = lay_out_as_column(ui, &group)?;
    column.set_margins(ui, 0)?;
    let button = |text: &String| {
        // SAFETY: as in `new_check_box`.
        let button: KdeQtOwned<sys::QRadioButton> = unsafe { KdeQtOwned::from_raw_object(ui, sys::QRadioButton_New3(lent(text))) };
        column.add_row(ui, button, 0, KdeRowFill::FullWidth)
    };
    let buttons = texts.iter().map(button).collect::<Result<_, _>>()?;
    Ok((group, buttons))
}

/// Whether a check box or a radio button is on.
pub trait KdeButtonMethods: KdeQtHandle<Class: KdeUpcastsTo<sys::QAbstractButton>> {
    /// `isChecked()`
    fn is_on(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and a QAbstractButton at this address (`KdeUpcastsTo`).
        Ok(unsafe { sys::QAbstractButton_IsChecked(self.raw(ui)?.as_ptr().cast()) })
    }

    /// `setChecked(bool)`
    fn set_on(&self, ui: KdeUiThread, on: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `is_on`.
        unsafe { sys::QAbstractButton_SetChecked(self.raw(ui)?.as_ptr().cast(), on) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class: KdeUpcastsTo<sys::QAbstractButton>>> KdeButtonMethods for H {}

/// A control of a form.
pub trait KdeFormControlMethods: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>> {
    /// `setObjectName("kcfg_" + item)`, by which `KConfigDialogManager` finds it.
    ///
    /// # Panics
    ///
    /// If there is a NUL in the name.
    fn be_the_control_of(&self, ui: KdeUiThread, item: &str) -> Result<(), KdeQtObjectGone> {
        let name = CString::new(format!("kcfg_{item}")).expect("the name of an item holds no NUL");
        // SAFETY: alive, on its thread; a QWidget starts with its QObject (upcasts.rs). The name is copied.
        unsafe { sys::QObject_SetObjectName(self.raw(ui)?.as_ptr().cast(), name.as_ptr()) };
        Ok(())
    }

    /// `setAccessibleName(const QString&)`: for a control that has no words of its own.
    fn set_accessible_name(&self, ui: KdeUiThread, name: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above; the text is copied.
        unsafe { sys::QWidget_SetAccessibleName(self.raw(ui)?.as_ptr().cast(), lent(name)) };
        Ok(())
    }

    /// `QWidget::setEnabled(bool)`: it, and everything in it.
    fn set_usable(&self, ui: KdeUiThread, usable: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as above.
        unsafe { sys::QWidget_SetEnabled(self.raw(ui)?.as_ptr().cast(), usable) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>> KdeFormControlMethods for H {}

/// `new QFormLayout(widget)`, its rows in the middle: `setFormAlignment(Qt::AlignHCenter)`.
///
/// # Panics
///
/// As [`lay_out_as_column`](crate::lay_out_as_column).
#[track_caller]
pub fn lay_out_as_form<W>(ui: KdeUiThread, widget: &W) -> Result<KdeQtParented<sys::QFormLayout>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    const IN_THE_MIDDLE: c_int = sys::QT_ALIGNMENTFLAG_ALIGNHCENTER as c_int;
    let widget: *mut sys::QWidget = widget.raw(ui)?.as_ptr().cast();
    // SAFETY: as in `lay_out_as_column`.
    unsafe {
        assert!(sys::QWidget_Layout(widget).is_null(), "the widget is to be laid out as a form, and has a layout already");
        let form = sys::QFormLayout_New(widget);
        sys::QFormLayout_SetFormAlignment(form, IN_THE_MIDDLE);
        Ok(KdeQtParented::from_raw(ui, form))
    }
}

/// What a form can do.
pub trait KdeFormMethods: KdeQtHandle<Class = sys::QFormLayout> {
    /// `setFieldGrowthPolicy(QFormLayout::AllNonFixedFieldsGrow)`: each field is as wide as the labels leave it, and as high as it has to be at that
    /// width. Else the style decides, and Breeze has only fields grow that ask for it, which a label does not.
    fn let_fields_take_the_width(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        const ALL_BUT_FIXED: c_int = sys::QFORMLAYOUT_FIELDGROWTHPOLICY_ALLNONFIXEDFIELDSGROW as c_int;
        // SAFETY: alive, on its thread.
        unsafe { sys::QFormLayout_SetFieldGrowthPolicy(self.raw(ui)?.as_ptr(), ALL_BUT_FIXED) };
        Ok(())
    }

    /// `setRowVisible(field, visible)`: with its label, and without a gap where it was.
    fn set_row_visible<W>(&self, ui: KdeUiThread, field: &KdeQtParented<W>, visible: bool) -> Result<(), KdeQtObjectGone>
    where
        W: KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        // SAFETY: both alive, on their thread. A widget that is in no row of it changes nothing.
        unsafe { sys::QFormLayout_SetRowVisible2(self.raw(ui)?.as_ptr(), field.raw(ui)?.as_ptr().cast(), visible) };
        Ok(())
    }

    /// `addRow(label, field)`: the form's widget adopts both. Without a label the field stands in its own column all the same.
    ///
    /// # Panics
    ///
    /// If the form is somewhere inside `field`.
    fn add_field<W>(&self, ui: KdeUiThread, label: Option<KdeQtOwned<sys::QLabel>>, field: KdeQtOwned<W>) -> Result<(Option<KdeQtParented<sys::QLabel>>, KdeQtParented<W>), KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let form = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread, and starts with its QLayout (upcasts.rs). The layout has a widget (`lay_out_as_form`), which
        // becomes the parent of both.
        unsafe { refuse_a_circle(field.as_ptr().cast(), sys::QLayout_ParentWidget(form.cast())) };
        let words = std::ptr::null_mut();
        // SAFETY: as above. A label that is null is none.
        Ok(unsafe {
            match label {
                None => (None, field.adopted(ui, |field| sys::QFormLayout_AddRow(form, words, field.cast()))),
                Some(label) => {
                    let mut adopted = None;
                    let field = field.adopted(ui, |field| {
                        adopted = Some(label.adopted(ui, |label| {
                            sys::QLabel_SetBuddy(label, field.cast());
                            sys::QFormLayout_AddRow(form, label.cast(), field.cast());
                        }));
                    });
                    (adopted, field)
                }
            }
        })
    }

    /// `addRow(widget)`: across both columns.
    fn add_across<W>(&self, ui: KdeUiThread, widget: KdeQtOwned<W>) -> Result<KdeQtParented<W>, KdeQtObjectGone>
    where
        W: KdeQtDeletable + KdeUpcastsTo<sys::QWidget> + KdeUpcastsTo<sys::QObject>,
    {
        let form = self.raw(ui)?.as_ptr();
        // SAFETY: as in `add_field`.
        unsafe { refuse_a_circle(widget.as_ptr().cast(), sys::QLayout_ParentWidget(form.cast())) };
        // SAFETY: as in `add_field`.
        Ok(unsafe { widget.adopted(ui, |widget| sys::QFormLayout_AddRow5(form, widget.cast())) })
    }
}

impl<H: KdeQtHandle<Class = sys::QFormLayout>> KdeFormMethods for H {}

struct OnApplied(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnApplied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnApplied(…)")
    }
}

thread_local! {
    static APPLIED: KdeCallbackState<OnApplied> = const { KdeCallbackState::new() };
}

unsafe extern "C" fn settings_changed(dialog: *mut sys::KConfigDialog, _name: *const std::ffi::c_char) {
    callback::enter("the slot of KConfigDialog::settingsChanged", |ui| {
        if let Some(applied) = callback::state_of::<sys::KConfigDialog, _>(&APPLIED, dialog) {
            (applied.0)(ui);
        }
    });
}
