//! Actions, and the collection the window keeps them in (0004 D1.2, D5.1).

use std::ffi::c_int;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::callback::{self, KdeCallbackState};
use crate::class::KdeUpcastsTo;
use crate::list::{KdeReturnedList, KdeReturnedValues};
use crate::ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
use crate::string::{KdeReturnedString, lent};
use crate::thread::KdeUiThread;

/// `KActionCollection`'s methods.
pub trait KdeActionCollectionMethods: KdeQtHandle<Class = sys::KActionCollection> {
    /// `addAction(const QString& name)`: a new, empty action.
    ///
    /// `name` is what the `.rc` file, D-Bus and the accessibility tree know
    /// it by. An action that had the name leaves the collection and is not
    /// deleted: it stays a child of the collection, handler and all, until
    /// that goes. So change an action rather than adding it again.
    fn add_action(&self, ui: KdeUiThread, name: &str) -> Result<KdeQtParented<sys::QAction>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the name is copied. The collection is
        // the new action's parent.
        Ok(unsafe { KdeQtParented::from_raw(ui, sys::KActionCollection_AddAction5(self.raw(ui)?.as_ptr(), lent(name))) })
    }

    /// `addAction(const QString& name, QAction*)`: an action that something else has made and keeps, such as a panel's own.
    fn add_action_of_another(&self, ui: KdeUiThread, name: &str, action: &KdeQtParented<sys::QAction>) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread; the name is copied. The collection forgets the action when that is deleted.
        unsafe { sys::KActionCollection_AddAction(self.raw(ui)?.as_ptr(), lent(name), action.as_ptr_now(ui)?) };
        Ok(())
    }

    /// `addAction(name, new KToolBarPopupAction(…))`: a new, empty action that is a button with an
    /// arrow beside it on a toolbar, and that button's menu, which is the action's. Everywhere
    /// else it is an action like any other.
    fn add_popup_action(&self, ui: KdeUiThread, name: &str) -> Result<(KdeQtParented<sys::QAction>, KdeQtParented<sys::QMenu>), KdeQtObjectGone> {
        let collection = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread, and starts with its QObject (upcasts.rs), which is the new
        // action's parent. The icon is a value for us to delete, and is copied; the name is too.
        // The menu lives as long as its action.
        unsafe {
            let no_icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_New());
            let action = KdeQtParented::<sys::KToolBarPopupAction>::from_raw(ui, sys::KToolBarPopupAction_New(no_icon.as_ptr(), lent(""), collection.cast()));
            let menu = KdeQtParented::from_raw(ui, sys::KToolBarPopupAction_PopupMenu(action.as_ptr_now(ui)?));
            // addAction(const QString& name, QAction* action)
            sys::KActionCollection_AddAction(collection, lent(name), action.as_ptr_now(ui)?.cast());
            Ok((action.upcast(), menu))
        }
    }

    /// `addAction(name, new KActionMenu(…))`: a new action without a text, whose menu is empty.
    ///
    /// It stands in a menu by its name, as any action does, and is a menu there. KDE's command bar titles what is in it by
    /// its text, and KDE's dialog for shortcuts leaves it out. On a toolbar it is a button, and `opens` says how: `setPopupMode`. That is asked
    /// when a toolbar makes the button, so it cannot be changed later.
    fn add_action_menu(&self, ui: KdeUiThread, name: &str, opens: KdeMenuButtonOpens) -> Result<KdeQtParented<sys::KActionMenu>, KdeQtObjectGone> {
        let collection = self.raw(ui)?.as_ptr();
        // SAFETY: alive, on its thread, and starts with its QObject (upcasts.rs), which is the new action's parent; the name is
        // copied.
        unsafe {
            let action = KdeQtParented::<sys::KActionMenu>::from_raw(ui, sys::KActionMenu_New(collection.cast()));
            sys::KActionMenu_SetPopupMode(action.as_ptr_now(ui)?, opens.popup_mode());
            // addAction(const QString& name, QAction* action)
            sys::KActionCollection_AddAction(collection, lent(name), action.as_ptr_now(ui)?.cast());
            Ok(action)
        }
    }

    /// `new KActionCategory(text, collection)`: a heading in the dialog for shortcuts.
    fn add_category(&self, ui: KdeUiThread, text: &str) -> Result<KdeQtParented<sys::KActionCategory>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread, and the new category's parent; the text is copied.
        Ok(unsafe { KdeQtParented::from_raw(ui, sys::KActionCategory_New2(lent(text), self.raw(ui)?.as_ptr())) })
    }

    /// `KStandardAction::create(id, nullptr, nullptr, collection)`: KDE's own
    /// action for a standard role, with its name, text, icon and shortcut,
    /// added to the collection by its being the parent.
    ///
    /// `None` for `ActionNone` and for an id this version does not know.
    fn add_standard_action(
        &self,
        ui: KdeUiThread,
        id: sys::KStandardAction__StandardAction,
    ) -> Result<Option<KdeQtParented<sys::QAction>>, KdeQtObjectGone> {
        let id = c_int::try_from(id).expect("KStandardAction's ids are small");
        let collection = self.raw(ui)?.as_ptr();
        // SAFETY: the collection is alive, on its thread, and starts with its
        // QObject (upcasts.rs). With no receiver, no slot is looked at.
        let action = unsafe { sys::KStandardAction_Create(id, std::ptr::null(), std::ptr::null(), collection.cast()) };
        if action.is_null() {
            return Ok(None);
        }
        // SAFETY: just constructed, with the collection as its parent.
        Ok(Some(unsafe { KdeQtParented::from_raw(ui, action) }))
    }

    /// `action(const QString& name)`
    fn action(&self, ui: KdeUiThread, name: &str) -> Result<Option<KdeQtParented<sys::QAction>>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        let action = unsafe { sys::KActionCollection_Action2(self.raw(ui)?.as_ptr(), lent(name)) };
        // SAFETY: an action in a collection is alive (the collection drops
        // one that is destroyed), and is deleted by its parent.
        Ok((!action.is_null()).then(|| unsafe { KdeQtParented::from_raw(ui, action) }))
    }

    /// The names of `actions()`, in the collection's order.
    fn action_names(&self, ui: KdeUiThread) -> Result<Vec<String>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; returns `QList<QAction*>`.
        let actions: KdeReturnedList<sys::QAction> =
            unsafe { KdeReturnedList::from_raw(sys::KActionCollection_Actions(self.raw(ui)?.as_ptr())) };
        let names = actions.pointers().iter().map(|&action| {
            // SAFETY: actions of the collection just asked are alive, and
            // reading a name runs nothing that could delete one. A QAction
            // starts with its QObject (upcasts.rs).
            unsafe { read_object_name(action.cast()) }
        });
        Ok(names.collect())
    }
}

impl<H: KdeQtHandle<Class = sys::KActionCollection>> KdeActionCollectionMethods for H {}

/// `QToolButton::ToolButtonPopupMode`, for a button that has a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeMenuButtonOpens {
    /// `InstantPopup`
    OnAClick,
    /// `DelayedPopup`: a click triggers the action, and holding the button opens the menu.
    IfHeld,
}

impl KdeMenuButtonOpens {
    fn popup_mode(self) -> c_int {
        let mode = match self {
            Self::OnAClick => sys::QTOOLBUTTON_TOOLBUTTONPOPUPMODE_INSTANTPOPUP,
            Self::IfHeld => sys::QTOOLBUTTON_TOOLBUTTONPOPUPMODE_DELAYEDPOPUP,
        };
        c_int::try_from(mode).expect("ToolButtonPopupMode's values are small")
    }
}

/// `KActionMenu`'s methods.
pub trait KdeActionMenuMethods: KdeQtHandle<Class = sys::KActionMenu> {
    /// `popupMode() == InstantPopup`
    ///
    /// For tests: a toolbar that somebody has edited is what shows it.
    fn opens_on_a_click(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: alive, on its thread.
        Ok(unsafe { sys::KActionMenu_PopupMode(self.raw(ui)?.as_ptr()) } == sys::QTOOLBUTTON_TOOLBUTTONPOPUPMODE_INSTANTPOPUP as c_int)
    }

    /// `addAction(action)`: as the last of its menu. It stays whose it was.
    fn add_to_menu(&self, ui: KdeUiThread, action: &KdeQtParented<sys::QAction>) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread.
        unsafe { sys::KActionMenu_AddAction(self.raw(ui)?.as_ptr(), action.as_ptr_now(ui)?) };
        Ok(())
    }

    /// `addSeparator()`
    fn add_line_to_menu(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the action returned is the menu's.
        unsafe { sys::KActionMenu_AddSeparator(self.raw(ui)?.as_ptr()) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::KActionMenu>> KdeActionMenuMethods for H {}

/// `KActionCategory`'s methods.
pub trait KdeActionCategoryMethods: KdeQtHandle<Class = sys::KActionCategory> {
    /// `addAction(name, action)`: an action that its collection has under this name already.
    fn take_action(&self, ui: KdeUiThread, name: &str, action: &KdeQtParented<sys::QAction>) -> Result<(), KdeQtObjectGone> {
        // SAFETY: both alive, on their thread; the name is copied.
        unsafe { sys::KActionCategory_AddAction(self.raw(ui)?.as_ptr(), lent(name), action.as_ptr_now(ui)?) };
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::KActionCategory>> KdeActionCategoryMethods for H {}

/// `new QActionGroup(collection)` with these: of which one is checked at a time, and which a menu shows as radio buttons.
pub fn one_of_them_checked<H>(ui: KdeUiThread, collection: &H, actions: &[KdeQtParented<sys::QAction>]) -> Result<(), KdeQtObjectGone>
where
    H: KdeQtHandle<Class = sys::KActionCollection>,
{
    // SAFETY: all alive, on their thread. The collection starts with its QObject (upcasts.rs) and owns the group, which forgets an
    // action that is deleted.
    unsafe {
        let group = sys::QActionGroup_New(collection.raw(ui)?.as_ptr().cast());
        for action in actions {
            sys::QActionGroup_AddAction(group, action.as_ptr_now(ui)?);
        }
    }
    Ok(())
}

/// # Safety
///
/// `object` is alive, on this thread.
unsafe fn read_object_name(object: *mut sys::QObject) -> String {
    // SAFETY: the caller's promise; returns a string for us to free.
    let name = unsafe { KdeReturnedString::from_raw(sys::QObject_ObjectName(object)) };
    name.as_str().into_owned()
}

/// `KStandardShortcut::StandardShortcut`, for an action that is none of `KStandardAction`'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdeStandardKeys {
    /// `TabNext`: Ctrl+PgDown and Ctrl+], unless the person has others.
    NextTab,
    /// `TabPrev`: Ctrl+PgUp and Ctrl+[.
    PreviousTab,
}

/// `QAction`'s methods.
pub trait KdeActionMethods: KdeQtHandle<Class = sys::QAction> {
    /// `setText(const QString&)`: with `&` before the mnemonic letter.
    fn set_text(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: alive, on its thread; the text is copied.
        unsafe { sys::QAction_SetText(self.raw(ui)?.as_ptr(), lent(text)) };
        Ok(())
    }

    /// `text()`
    ///
    /// For tests: the words of a direction are those of what is sorted by, and this is what came of it.
    fn text(&self, ui: KdeUiThread) -> Result<String, KdeQtObjectGone> {
        // SAFETY: as for `set_text`; returns a string for us to free.
        Ok(unsafe { KdeReturnedString::from_raw(sys::QAction_Text(self.raw(ui)?.as_ptr())) }.as_str().into_owned())
    }

    /// `setToolTip(const QString&)`
    fn set_tool_tip(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `set_text`.
        unsafe { sys::QAction_SetToolTip(self.raw(ui)?.as_ptr(), lent(text)) };
        Ok(())
    }

    /// `setWhatsThis(const QString&)`: what "What's This?" (Shift+F1) says of it. KXmlGui's
    /// tool tips offer it with Shift, unless it says the same as the tool tip.
    fn set_whats_this(&self, ui: KdeUiThread, text: &str) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `set_text`.
        unsafe { sys::QAction_SetWhatsThis(self.raw(ui)?.as_ptr(), lent(text)) };
        Ok(())
    }

    /// `setIcon(QIcon::fromTheme(name))`: a freedesktop icon name.
    fn set_icon_name(&self, ui: KdeUiThread, name: &str) -> Result<(), KdeQtObjectGone> {
        let action = self.raw(ui)?.as_ptr();
        // SAFETY: `fromTheme` returns a value for us to delete; `setIcon`
        // copies it, and the action is alive, on its thread.
        unsafe {
            let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_FromTheme(lent(name)));
            sys::QAction_SetIcon(action, icon.as_ptr());
        }
        Ok(())
    }

    /// `setEnabled(bool)`
    fn set_enabled(&self, ui: KdeUiThread, enabled: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `set_text`.
        unsafe { sys::QAction_SetEnabled(self.raw(ui)?.as_ptr(), enabled) };
        Ok(())
    }

    /// `isEnabled()`
    ///
    /// For tests: whether an action can be chosen is the store's to say, and this is what came of it.
    fn is_enabled(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as for `set_text`.
        Ok(unsafe { sys::QAction_IsEnabled(self.raw(ui)?.as_ptr()) })
    }

    /// `setCheckable(bool)`: whether it has a check mark, and is checked or not.
    fn set_checkable(&self, ui: KdeUiThread, checkable: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `set_text`.
        unsafe { sys::QAction_SetCheckable(self.raw(ui)?.as_ptr(), checkable) };
        Ok(())
    }

    /// `isChecked()`
    fn is_checked(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        // SAFETY: as for `set_text`.
        Ok(unsafe { sys::QAction_IsChecked(self.raw(ui)?.as_ptr()) })
    }

    /// `setChecked(bool)`: emits `toggled`, not `triggered`.
    fn set_checked(&self, ui: KdeUiThread, checked: bool) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `set_text`.
        unsafe { sys::QAction_SetChecked(self.raw(ui)?.as_ptr(), checked) };
        Ok(())
    }

    /// `KActionCollection::setDefaultShortcuts(action, …)`, each read by
    /// `QKeySequence::fromString` in Qt's portable form: `Ctrl+Shift+E`. The first is shown in
    /// menus; none leaves the action without. Not `QAction::setShortcuts`, after which the
    /// shortcut editor would have no default to go back to.
    fn set_default_shortcuts(&self, ui: KdeUiThread, portable: &[&str]) -> Result<(), KdeQtObjectGone> {
        let action = self.raw(ui)?.as_ptr();
        // SAFETY: as for `set_icon_name`; the list holds pointers to live values,
        // which are copied.
        unsafe {
            let keys: Vec<KdeQtOwned<sys::QKeySequence>> = portable.iter().map(|text| KdeQtOwned::from_raw(sys::QKeySequence_FromString(lent(text)))).collect();
            let mut pointers: Vec<*mut sys::QKeySequence> = keys.iter().map(KdeQtOwned::as_ptr).collect();
            let list = sys::libqt_list { len: pointers.len(), data: sys::libqt_list__bindgen_ty_1 { ptr: pointers.as_mut_ptr().cast() } };
            sys::KActionCollection_SetDefaultShortcuts(action, list);
        }
        Ok(())
    }

    /// The same, beginning with the keys that KDE has for this everywhere, which the person may
    /// have changed in System Settings: `KStandardShortcut::shortcut(id)`.
    fn set_default_shortcuts_like(&self, ui: KdeUiThread, standard: KdeStandardKeys, more: &[&str]) -> Result<(), KdeQtObjectGone> {
        let action = self.raw(ui)?.as_ptr();
        // SAFETY: returns `QList<QKeySequence>` as values for us to delete; otherwise as for
        // `set_default_shortcuts`.
        unsafe {
            let standard: KdeReturnedValues<sys::QKeySequence> = KdeReturnedValues::from_raw(match standard {
                KdeStandardKeys::NextTab => sys::KStandardShortcut_TabNext(),
                KdeStandardKeys::PreviousTab => sys::KStandardShortcut_TabPrev(),
            });
            let more: Vec<KdeQtOwned<sys::QKeySequence>> = more.iter().map(|text| KdeQtOwned::from_raw(sys::QKeySequence_FromString(lent(text)))).collect();
            let mut pointers: Vec<*mut sys::QKeySequence> = standard.pointers().iter().copied().chain(more.iter().map(KdeQtOwned::as_ptr)).collect();
            let list = sys::libqt_list { len: pointers.len(), data: sys::libqt_list__bindgen_ty_1 { ptr: pointers.as_mut_ptr().cast() } };
            sys::KActionCollection_SetDefaultShortcuts(action, list);
        }
        Ok(())
    }

    /// `shortcuts()`, in Qt's portable form.
    ///
    /// For tests: that KDE's own keys come first in what `set_default_shortcuts_like` sets.
    fn shortcuts(&self, ui: KdeUiThread) -> Result<Vec<String>, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; returns values for us to delete, each alive until then.
        let keys: KdeReturnedValues<sys::QKeySequence> = unsafe { KdeReturnedValues::from_raw(sys::QAction_Shortcuts(self.raw(ui)?.as_ptr())) };
        let texts = keys.pointers().iter().map(|&keys| {
            // SAFETY: as above; returns a string for us to free.
            unsafe { KdeReturnedString::from_raw(sys::QKeySequence_ToString(keys)) }.as_str().into_owned()
        });
        Ok(texts.collect())
    }

    /// `objectName()`: the name it has in its collection.
    fn name(&self, ui: KdeUiThread) -> Result<String, KdeQtObjectGone> {
        // SAFETY: alive, on its thread; a QAction starts with its QObject (upcasts.rs).
        Ok(unsafe { read_object_name(self.raw(ui)?.as_ptr().cast()) })
    }

    /// `trigger()`: as if it had been chosen from a menu.
    ///
    /// For tests: nobody is there to choose it.
    fn trigger(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // SAFETY: as for `set_text`.
        unsafe { sys::QAction_Trigger(self.raw(ui)?.as_ptr()) };
        Ok(())
    }

    /// Runs `chosen` whenever the action is triggered: by menu, toolbar,
    /// shortcut, command bar or D-Bus. An action has one; giving it another
    /// replaces the first.
    fn on_triggered(&self, ui: KdeUiThread, chosen: impl Fn(KdeUiThread) + 'static) -> Result<(), KdeQtObjectGone> {
        let action = self.raw(ui)?.as_ptr();
        let table = callback::table(&TRIGGERED);
        let already_connected = table.get::<sys::QAction>(action).is_some();
        table.insert(ui, self, OnTriggered(Box::new(chosen)))?;
        if !already_connected {
            // SAFETY: alive, on its thread; the slot captures nothing.
            unsafe { sys::QAction_Connect_Triggered(action, action_triggered) };
        }
        Ok(())
    }
}

impl<H: KdeQtHandle<Class = sys::QAction>> KdeActionMethods for H {}

/// `widget->addAction(QIcon::fromTheme(icon), text)` with these keys and
/// `Qt::WidgetWithChildrenShortcut`: an action of the widget's own, in no collection, whose keys count while the keyboard is
/// in the widget or in something inside it. An action that is disabled has no keys.
pub fn new_action_within<W>(ui: KdeUiThread, widget: &W, text: &str, icon: &str, portable_keys: &str) -> Result<KdeQtParented<sys::QAction>, KdeQtObjectGone>
where
    W: KdeQtHandle<Class: KdeUpcastsTo<sys::QWidget>>,
{
    const WITHIN: c_int = sys::QT_SHORTCUTCONTEXT_WIDGETWITHCHILDRENSHORTCUT as c_int;
    let widget: *mut sys::QWidget = widget.raw(ui)?.as_ptr().cast();
    // SAFETY: alive, on its thread, and a QWidget at this address (`KdeUpcastsTo`), which is the new action's parent. The icon
    // and the keys are values for us to delete, and are copied.
    unsafe {
        let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_FromTheme(lent(icon)));
        let keys: KdeQtOwned<sys::QKeySequence> = KdeQtOwned::from_raw(sys::QKeySequence_FromString(lent(portable_keys)));
        // addAction(const QIcon& icon, const QString& text)
        let action = sys::QWidget_AddAction3(widget, icon.as_ptr(), lent(text));
        sys::QAction_SetShortcut(action, keys.as_ptr());
        sys::QAction_SetShortcutContext(action, WITHIN);
        Ok(KdeQtParented::from_raw(ui, action))
    }
}

struct OnTriggered(Box<dyn Fn(KdeUiThread)>);

impl fmt::Debug for OnTriggered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnTriggered(…)")
    }
}

thread_local! {
    static TRIGGERED: KdeCallbackState<OnTriggered> = const { KdeCallbackState::new() };
}

/// Slot of `QAction::triggered`, for every action.
unsafe extern "C" fn action_triggered(action: *mut sys::QAction) {
    callback::enter("the slot of QAction::triggered", |ui| {
        if let Some(chosen) = callback::state_of::<sys::QAction, _>(&TRIGGERED, action) {
            (chosen.0)(ui);
        }
    });
}
