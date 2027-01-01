//! The rules that make the raw Qt/KF6 ABI usable from Rust: who owns an
//! object, how strings and lists cross, where callback state lives, and
//! proof of being on the GUI thread (0004 D3).
//!
//! It is app-independent and plan-independent: it depends on
//! `diogenes-kde-qt6c-sys` and on nothing else of ours, which
//! `cargo xtask layout --check` enforces.
//!
//! What a reader needs to know before changing anything here:
//!
//! - **Thread.** Every call takes a [`KdeUiThread`], which exists only on the
//!   thread that made the application object.
//! - **Ownership.** [`KdeQtOwned`] is deleted by Rust, [`KdeQtParented`] by
//!   Qt. An object changes from the first to the second by being given to a
//!   function that adopts it, which consumes the first.
//! - **A Qt-owned object can be gone.** So calls on one return
//!   [`KdeQtObjectGone`] instead of touching freed memory.
//! - **Casts** go through [`KdeUpcastsTo`] and its table, `upcasts.rs`; the
//!   object is asked, in every build, whether the table is right about it.
//! - **Callbacks** run in `callback::enter`, which stops a panic from
//!   unwinding into C++: **a panic in a callback ends the process.** They hold
//!   no `RefCell` borrow of this crate's while they or anything else call
//!   into Qt, because Qt calls back.
//!
//! What a realiser may not do, and what happens if it does. None of it is
//! undefined behaviour, and most of it ends the process with a sentence
//! (`tests/hazards_of_safe_code.rs` does each):
//!
//! - use the toolkit from a [`KdeItemModelSource`], which may only answer
//!   ([`KdeLocaleFormat`] and [`KdeMimeDatabase`] are there for that);
//! - change a model, or give a view another, from a callback that runs while
//!   a model is being changed: a selection callback does, when a selected row
//!   is removed. Wake a [`KdeUiThreadWaker`] and do it then;
//! - change what a source answers without a change of its [`KdeItemModel`];
//! - hold a mutable borrow of its own across a call into this crate, if a
//!   callback or a source borrows the same.
//!
//! Dropping a [`KdeQtOwned`] or [`KdeItemModel`] is allowed anywhere; inside
//! a callback the object goes a little later.

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

mod action;
mod application;
mod bus;
mod callback;
mod class;
mod config_file;
mod dialog;
mod fact_rows;
mod file_dialog;
mod folder;
mod format;
mod item_model;
mod job;
mod job_questions;
mod lifetime;
mod line_edit;
mod list;
mod log;
mod menu;
mod message_dialog;
mod ownership;
mod page;
mod panel;
mod runtime_versions;
mod seen;
mod settings_form;
mod string;
mod tabs;
mod text_in_lines;
mod theme_icon;
mod thread;
mod tree_columns;
mod tree_view;
mod upcasts;
mod waker;
mod widget;
mod window;

pub use action::{KdeActionCategoryMethods, KdeActionCollectionMethods, KdeActionMenuMethods, KdeActionMethods, KdeMenuButtonOpens, KdeStandardKeys, new_action_within, one_of_them_checked};
pub use application::{KdeApplication, KdeApplicationHold, KdeApplicationIdentity, KdeStartError};
pub use bus::{KdeActivation, KdeBusError, KdeBusHandlers, KdeBusName, KdeInstancePolicy};
pub use callback::KdeCallbackTable;
pub use config_file::{KdeConfigEntries, KdeConfigEntry, KdeConfigFile, KdeConfigNotWritten};
pub use class::{KdeQtClass, KdeQtDeletable, KdeUpcastsTo};
pub use dialog::{KdeDialogMethods, KdeDialogParent, new_close_button, new_dialog_to_read, when_dialog_closed};
pub use file_dialog::{KdeFileChoice, KdeFileDialogMethods, new_file_dialog};
pub use folder::show_folder;
pub use format::{KdeLocaleFormat, KdeMimeDatabase, KdeMimeType};
pub use item_model::{KdeCellValue, KdeItemModel, KdeItemModelSource, KdeRowId, KdeRowPlace};
pub use job::{KdeJobAmount, KdeJobHandlers, KdeJobMethods, KdeJobProgress, new_job, new_job_row, new_window_job_tracker};
pub use job_questions::{KdeIncomingFile, KdeNameHolder, KdeRenameDialogResult, KdeSkipDialogResult, new_password_dialog, new_rename_dialog, new_skip_dialog, scheme_of_archives};
pub use line_edit::{KdeLineEditMethods, new_line_edit};
pub use log::KdeLogCategory;
pub use list::{KdeReturnedList, KdeReturnedValues};
pub use menu::{KdeHamburgerMenuMethods, KdeMenuMethods, KdeWindowMenuMethods, new_menu};
pub use message_dialog::{
    KdeGuiItemOf, KdeGuiItemText, KdeMessageDialogAnswer, KdeMessageDialogButtons, KdeMessageDialogKind, KdeMessageDialogMethods, KdeMessageDialogReturn, KdeNoticeKind, KdeNoticeTitle, is_still_to_be_asked,
    never_ask_again, new_message_dialog, new_notice_dialog,
};
pub use ownership::{KdeQtHandle, KdeQtObjectGone, KdeQtOwned, KdeQtParented};
pub use page::{
    KdeColumnMethods, KdeLabelMethods, KdeMessageKind, KdeMessagePosition, KdeMessageWidgetMethods, KdeRowFill, KdeRowMethods, KdeStackedWidgetMethods, KdeToolButtonMethods, lay_out_as_column,
    lay_out_as_row, new_action_button, new_centred_label, new_centred_title, new_flat_icon_button, new_label, new_squeezed_label, KdeSqueezedLabelMethods, new_message_widget, new_picture, new_stacked_widget, new_widget,
};
pub use fact_rows::{KdeFactRowsMethods, lay_out_as_fact_rows};
pub use panel::{KdeSidePanelMethods, new_scrolled, new_side_panel};
pub use runtime_versions::{KdeRuntimeVersions, KdeVersionMismatch};
pub use seen::{KdeSeen, press_seen_button, what_is_seen_in, what_return_presses};
pub use settings_form::{
    KdeButtonMethods, KdeConfigDialogFace, KdeConfigDialogMethods, KdeConfigSkeletonMethods, KdeFormControlMethods, KdeFormMethods, KdeFormValue, KdeSettingsButton, lay_out_as_form, new_check_box, new_config_dialog,
    new_radio_buttons,
};
pub use string::KdeReturnedString;
pub use tabs::{KdeScreenPlace, KdeTabWidgetMethods, new_tab_widget};
pub use text_in_lines::{KdeTextInLinesMethods, new_text_in_lines};
pub use thread::KdeUiThread;
pub use tree_columns::{KdeCellExtent, KdeSortOrder, KdeTreeViewColumnMethods};
pub use tree_view::{KdeRowGesture, KdeSelectedRows, KdeTextElideMode, KdeTreeViewMethods, new_tree_view};
pub use waker::KdeUiThreadWaker;
pub use widget::KdeWidgetMethods;
pub use window::{KdeMainWindowMethods, KdeStandardWindowOptions, KdeXmlGuiWindowMethods, new_xml_gui_window};

/// The C++ classes handles are parameterised by, and the enum constants
/// calls take, under upstream's names. The functions of the raw ABI are not
/// here: a missing one is wrapped in this crate, once (0004 D3.5).
pub mod qt {
    pub use diogenes_kde_qt6c_sys::{
        KActionCategory, KActionCollection, KActionMenu, KConfigDialog, KCoreConfigSkeleton, KDBusService, KHamburgerMenu, KJob, KMainWindow, KMessageDialog, KMessageWidget, KSqueezedTextLabel, KStatusBarJobTracker, KTitleWidget, KXmlGuiWindow, QAbstractItemModel,
        QAbstractItemView, QAction, QApplication, QCheckBox, QCoreApplication, QDialog, QDockWidget, QFileDialog, QFormLayout, QGridLayout, QGroupBox, QItemSelectionModel, QHBoxLayout, QLabel, QLineEdit, QMainWindow, QMenu, QMenuBar,
        QObject, QRadioButton, QStackedWidget, QTabWidget, QTextEdit, QToolButton, QTreeView, QVBoxLayout, QWidget,
    };

    pub use diogenes_kde_qt6c_sys::{
        QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION, QABSTRACTITEMVIEW_SELECTIONMODE_NOSELECTION,
        QABSTRACTITEMVIEW_SELECTIONMODE_SINGLESELECTION, QAbstractItemView__SelectionMode,
    };

    pub use diogenes_kde_qt6c_sys::{
        QT_ALIGNMENTFLAG_ALIGNLEFT, QT_ALIGNMENTFLAG_ALIGNRIGHT, QT_ALIGNMENTFLAG_ALIGNVCENTER, Qt__AlignmentFlag,
    };

    pub use diogenes_kde_qt6c_sys::{
        QT_ITEMDATAROLE_ACCESSIBLEDESCRIPTIONROLE, QT_ITEMDATAROLE_ACCESSIBLETEXTROLE, QT_ITEMDATAROLE_DECORATIONROLE, QT_ITEMDATAROLE_DISPLAYROLE,
        QT_ITEMDATAROLE_TEXTALIGNMENTROLE, QT_ITEMDATAROLE_TOOLTIPROLE, Qt__ItemDataRole,
    };

    /// For [`press_key`](crate::KdeWidgetMethods::press_key).
    pub use diogenes_kde_qt6c_sys::{QT_KEY_Key_Down, QT_KEY_Key_Left, QT_KEY_Key_Minus, QT_KEY_Key_Right, QT_KEY_Key_Up, Qt__Key};

    /// The standard roles, for `add_standard_action`.
    pub use diogenes_kde_qt6c_sys::{
        KSTANDARDACTION_STANDARDACTION_ACTIONNONE, KSTANDARDACTION_STANDARDACTION_NEW,
        KSTANDARDACTION_STANDARDACTION_OPEN, KSTANDARDACTION_STANDARDACTION_OPENRECENT,
        KSTANDARDACTION_STANDARDACTION_SAVE, KSTANDARDACTION_STANDARDACTION_SAVEAS,
        KSTANDARDACTION_STANDARDACTION_REVERT, KSTANDARDACTION_STANDARDACTION_CLOSE,
        KSTANDARDACTION_STANDARDACTION_PRINT, KSTANDARDACTION_STANDARDACTION_PRINTPREVIEW,
        KSTANDARDACTION_STANDARDACTION_MAIL, KSTANDARDACTION_STANDARDACTION_QUIT,
        KSTANDARDACTION_STANDARDACTION_UNDO, KSTANDARDACTION_STANDARDACTION_REDO,
        KSTANDARDACTION_STANDARDACTION_CUT, KSTANDARDACTION_STANDARDACTION_COPY,
        KSTANDARDACTION_STANDARDACTION_PASTE, KSTANDARDACTION_STANDARDACTION_SELECTALL,
        KSTANDARDACTION_STANDARDACTION_DESELECT, KSTANDARDACTION_STANDARDACTION_FIND,
        KSTANDARDACTION_STANDARDACTION_FINDNEXT, KSTANDARDACTION_STANDARDACTION_FINDPREV,
        KSTANDARDACTION_STANDARDACTION_REPLACE, KSTANDARDACTION_STANDARDACTION_ACTUALSIZE,
        KSTANDARDACTION_STANDARDACTION_FITTOPAGE, KSTANDARDACTION_STANDARDACTION_FITTOWIDTH,
        KSTANDARDACTION_STANDARDACTION_FITTOHEIGHT, KSTANDARDACTION_STANDARDACTION_ZOOMIN,
        KSTANDARDACTION_STANDARDACTION_ZOOMOUT, KSTANDARDACTION_STANDARDACTION_ZOOM,
        KSTANDARDACTION_STANDARDACTION_REDISPLAY, KSTANDARDACTION_STANDARDACTION_UP,
        KSTANDARDACTION_STANDARDACTION_BACK, KSTANDARDACTION_STANDARDACTION_FORWARD,
        KSTANDARDACTION_STANDARDACTION_HOME, KSTANDARDACTION_STANDARDACTION_PRIOR,
        KSTANDARDACTION_STANDARDACTION_NEXT, KSTANDARDACTION_STANDARDACTION_GOTO,
        KSTANDARDACTION_STANDARDACTION_GOTOPAGE, KSTANDARDACTION_STANDARDACTION_GOTOLINE,
        KSTANDARDACTION_STANDARDACTION_FIRSTPAGE, KSTANDARDACTION_STANDARDACTION_LASTPAGE,
        KSTANDARDACTION_STANDARDACTION_DOCUMENTBACK, KSTANDARDACTION_STANDARDACTION_DOCUMENTFORWARD,
        KSTANDARDACTION_STANDARDACTION_ADDBOOKMARK, KSTANDARDACTION_STANDARDACTION_EDITBOOKMARKS,
        KSTANDARDACTION_STANDARDACTION_SPELLING, KSTANDARDACTION_STANDARDACTION_SHOWMENUBAR,
        KSTANDARDACTION_STANDARDACTION_SHOWTOOLBAR, KSTANDARDACTION_STANDARDACTION_SHOWSTATUSBAR,
        KSTANDARDACTION_STANDARDACTION_KEYBINDINGS, KSTANDARDACTION_STANDARDACTION_PREFERENCES,
        KSTANDARDACTION_STANDARDACTION_CONFIGURETOOLBARS, KSTANDARDACTION_STANDARDACTION_HELPCONTENTS,
        KSTANDARDACTION_STANDARDACTION_WHATSTHIS, KSTANDARDACTION_STANDARDACTION_REPORTBUG,
        KSTANDARDACTION_STANDARDACTION_ABOUTAPP, KSTANDARDACTION_STANDARDACTION_ABOUTKDE,
        KSTANDARDACTION_STANDARDACTION_CONFIGURENOTIFICATIONS, KSTANDARDACTION_STANDARDACTION_FULLSCREEN,
        KSTANDARDACTION_STANDARDACTION_CLEAR, KSTANDARDACTION_STANDARDACTION_SWITCHAPPLICATIONLANGUAGE,
        KSTANDARDACTION_STANDARDACTION_DELETEFILE, KSTANDARDACTION_STANDARDACTION_RENAMEFILE,
        KSTANDARDACTION_STANDARDACTION_MOVETOTRASH, KSTANDARDACTION_STANDARDACTION_DONATE,
        KSTANDARDACTION_STANDARDACTION_HAMBURGERMENU, KStandardAction__StandardAction,
    };
}
