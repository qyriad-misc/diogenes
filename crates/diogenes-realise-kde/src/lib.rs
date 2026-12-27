//! The KDE Plasma realiser: executes a KDE Plasma plan against the
//! platform's own toolkit, and holds the UI-thread waker, the change sink
//! and the collection adapter (0001 D4; 0003 D9).
//!
//! It makes no idiom decision. It may not depend on an idiom crate or on
//! `diogenes-ui-hints`, so it cannot name a rule or a hint to branch on; if
//! it seems to need one, the plan is missing a noun (0001 D4.4).
//!
//! Its toolkit is `diogenes-kde-toolkit`, and only that: the raw binding
//! beneath it, `diogenes-kde-qt6c-sys`, is not a dependency of this crate
//! (0004 D2.3), so that every Qt object the realiser holds is held under the
//! toolkit crate's ownership and threading rules (0004 D3).
//!
//! | Module | What it does |
//! |---|---|
//! | `started`, `arrivals` | the application object, its name on the bus, and what it was started with |
//! | `shell` | what happens in a turn; which windows there are, and which takes a document |
//! | `window`, `actions`, `menu_bar` | one window, from its `KdeWindowPlan`, and its tabs; KXmlGui builds its menus and toolbars |
//! | `page` | what is shown of one document, in a tab of some window |
//! | `prompt`, `gather` | what asks, and what each answer means |
//! | `refusal` | what was not done, told to whoever asked for it |
//! | `job` | a job where KDE shows jobs, what keeps the process for one, and what is said of its end |
//! | `context_menu` | the menu of a right click |
//! | `failure` | what is said over the list: of an archive that could not be read, and of what is so of one |
//! | `settings` | where the settings are kept, and the dialog for them |
//! | `search` | the line that narrows the list |
//! | `unwritten` | what the plan has and no code here does yet |
//! | `rc_file` | whether the installed `.rc` is this program's |
//! | [`collection`] | the list |
//!
//! A noun of the plan that has no code here yet is reported on stderr when it is met, and
//! never passed over in silence.

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]
// What needs `unsafe` belongs into `diogenes-kde-toolkit`, behind a safe function (0038 item 5.1).
#![forbid(unsafe_code)]

mod actions;
mod arrivals;
pub mod collection;
mod column_commands;
mod context_menu;
mod facts;
mod failure;
mod gather;
mod job;
mod leftovers;
mod menu_bar;
mod page;
mod prompt;
mod rc_file;
mod refusal;
mod search;
mod settings;
mod shell;
mod started;
mod unwritten;
mod window;
mod wording;

#[cfg(test)]
#[path = "../../diogenes-plan/tests/toy_plans/mod.rs"]
mod toy_plans;

use std::process::ExitCode;
use std::rc::Rc;

use diogenes_kde_toolkit::{KdeApplication, KdeQtParented, KdeUiThread, qt};
use diogenes_plan::PlanDigest;
use diogenes_plan::kde::{KdePlan, KdeWindowFrame};
use diogenes_store::{DocumentId, StoreHandle};
use diogenes_ui_model::{AppDefinition, FactId, SettingId};

pub use diogenes_kde_toolkit::KdeStartError;
pub use settings::{KdeSettingControls, KdeSettingStorage};
pub use started::{KdeStartedApplication, KdeStoreWaker, start_kde};

use collection::KdeCollectionAdapter;
use shell::KdeShell;

/// Joins a plan, the definition it was resolved from, and a store that runs that definition
/// and was given [`KdeStartedApplication::waker`] (0001 D4.1; 0004 D5). Shows nothing yet.
///
/// `xmlgui_rc_digest` is that of the `.rc` file emitted with the plan (0018 item 5.3).
///
/// # Panics
///
/// If `application` has been realised already.
pub fn realise_kde(
    plan: &'static KdePlan,
    definition: &'static AppDefinition,
    store: StoreHandle,
    application: KdeStartedApplication,
    xmlgui_rc_digest: &PlanDigest,
) -> KdeRealisedApp {
    for window in &*plan.windows {
        if let KdeWindowFrame::XmlGuiWindow(gui) = &window.frame {
            rc_file::check_installed(definition.component, &gui.xml_file, xmlgui_rc_digest);
        }
    }
    unwritten::report_what_is_not_written(plan);
    let shell = KdeShell::new(plan, definition, store);
    application.shell.set(shell.weak()).expect("an application is realised once");
    let asked_to_quit = shell.weak();
    KdeApplication::on_quit_from_outside(application.application.ui(), move |ui| {
        if let Some(shell) = asked_to_quit.upgrade() {
            shell.quit_from_outside(ui);
        }
    });
    shell.open_files(application.files);
    KdeRealisedApp { application: application.application, shell }
}

/// A window as it is now, for whoever drives the app from its own process.
#[derive(Debug)]
pub struct KdeWindowAndTabs {
    /// The window.
    pub widget: KdeQtParented<qt::KXmlGuiWindow>,
    /// Its tabs, whose bar is hidden while there is one.
    pub tabs: KdeQtParented<qt::QTabWidget>,
    /// Its documents, in the order of their tabs.
    pub documents: Vec<DocumentId>,
    /// The one it shows, and is about.
    pub current: Option<DocumentId>,
    /// The list of that one.
    pub list: Option<Rc<KdeCollectionAdapter>>,
    /// The line that narrows it, while it is there.
    pub search: Option<KdeQtParented<qt::QLineEdit>>,
    /// The panel with facts at its side, whether or not it is in view.
    pub panel: Option<KdeSideFacts>,
    /// What its current page says of a job that has ended, while it says something.
    pub job_ended: Option<KdeQtParented<qt::KMessageWidget>>,
    /// What asks whether to close all tabs.
    pub question: Option<KdeQtParented<qt::KMessageDialog>>,
}

/// The facts at the side of a window as they are now.
#[derive(Debug)]
pub struct KdeSideFacts {
    /// What they are in.
    pub panel: KdeQtParented<qt::QDockWidget>,
    /// The name of the icon above them.
    pub icon: String,
    /// The facts, and their values as they read.
    pub shown: Vec<(FactId, String)>,
}

/// A window with facts about a document, as it is now.
#[derive(Debug)]
pub struct KdeOpenFacts {
    /// It.
    pub dialog: KdeQtParented<qt::QDialog>,
    /// What it is about.
    pub document: DocumentId,
    /// The facts that it shows, and their values as they read.
    pub shown: Vec<(FactId, String)>,
}

/// The dialog for the settings as it is now.
#[derive(Debug)]
pub struct KdeOpenSettings {
    /// It.
    pub dialog: KdeQtParented<qt::KConfigDialog>,
    /// What each setting on it is set with.
    pub controls: Vec<(SettingId, KdeSettingControls)>,
}

/// The app, ready to run.
#[derive(Debug)]
pub struct KdeRealisedApp {
    application: KdeApplication,
    shell: Rc<KdeShell>,
}

impl KdeRealisedApp {
    /// The windows there are, oldest first. For whoever drives the app from its own process,
    /// as a test does.
    pub fn windows(&self) -> Vec<KdeQtParented<qt::KXmlGuiWindow>> {
        self.shell.windows().iter().map(|window| window.widget.clone()).collect()
    }

    /// The same, with what is in them.
    pub fn windows_and_tabs(&self) -> Vec<KdeWindowAndTabs> {
        let Some(ui) = KdeUiThread::current() else { return Vec::new() };
        let shown = self.shell.windows().into_iter().map(|window| KdeWindowAndTabs {
            documents: window.documents(ui),
            current: window.current_document(ui),
            list: window.current_page(ui).and_then(|page| page.collection()),
            search: window.current_page(ui).and_then(|page| page.search_line(ui)),
            panel: window.panel.as_ref().map(|panel| KdeSideFacts { panel: panel.panel.clone(), icon: panel.pictured(), shown: panel.shown() }),
            job_ended: window.current_page(ui).and_then(|page| page.job_ended.shown()),
            question: window.question(),
            widget: window.widget.clone(),
            tabs: window.tabs.clone(),
        });
        shown.collect()
    }

    /// What asks something now, oldest question first, each with the window it is in, if it is in
    /// any: what an action needs, what is asked before something is done, and what jobs ask.
    pub fn questions(&self) -> Vec<(KdeQtParented<qt::QDialog>, Option<KdeQtParented<qt::KXmlGuiWindow>>)> {
        self.shell.asked.dialogs()
    }

    /// What tells that something was not done, oldest first, until it has been read; each with the window
    /// it is over, if it is over any.
    pub fn refusals(&self) -> Vec<(KdeQtParented<qt::QDialog>, Option<KdeQtParented<qt::KXmlGuiWindow>>)> {
        self.shell.refusals.dialogs()
    }

    /// The boxes that tell how a job ended and that nobody has read yet.
    pub fn told(&self) -> Vec<KdeQtParented<qt::QDialog>> {
        KdeUiThread::current().map(|ui| self.shell.jobs.told(ui)).unwrap_or_default()
    }

    /// What the first window says of the leftovers of earlier runs.
    pub fn leftovers(&self) -> Vec<KdeQtParented<qt::KMessageWidget>> {
        self.shell.leftovers.borrow().iter().map(|told| told.message.clone()).collect()
    }

    /// The windows with facts about a document that are open.
    pub fn facts(&self) -> Vec<KdeOpenFacts> {
        self.shell.facts.borrow().iter().map(|open| KdeOpenFacts { dialog: open.dialog.clone(), document: open.document, shown: open.shown() }).collect()
    }

    /// The dialog for the settings, while it is open.
    pub fn settings(&self) -> Option<KdeOpenSettings> {
        self.shell.settings_dialog().map(|open| KdeOpenSettings { dialog: open.dialog.clone(), controls: open.controls() })
    }

    /// Runs until the last window has closed, or an action ends the app where the plan has
    /// one that does.
    pub fn run(self) -> ExitCode {
        let status = self.application.run();
        // Nobody waits for a window any more, and a setting may still be on its way (0045 section 8).
        for lost in self.shell.store.finish_settings() {
            wording::report(lost);
        }
        drop(self.shell);
        status
    }
}
