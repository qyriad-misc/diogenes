//! The GNOME realiser: executes a GNOME plan against the
//! platform's own toolkit, and holds the UI-thread waker, the change sink
//! and the collection adapter (0001 D4; 0003 D9).
//!
//! It makes no idiom decision. It may not depend on an idiom crate or on
//! `diogenes-ui-hints`, so it cannot name a rule or a hint to branch on; if
//! it seems to need one, the plan is missing a noun (0001 D4.4).
//!
//! Its toolkit is the `gtk4` and `libadwaita` crates, and every widget is built
//! in Rust (0010 D1).
//!
//! | Module | What it does |
//! |---|---|
//! | `shell` | the application; what happens in a turn; which document is in which window |
//! | `window`, `header` | one window, from its `GnomeWindowPlan` |
//! | `width` | which of a window's parts wait for how much room |
//! | `location`, `search` | the way out of a folder, and what narrows a list |
//! | `facts` | what is known of a document: the pane beside its list, and its properties |
//! | `context_menu` | the menu of what is selected in a list |
//! | `job` | the places where a job shows, with a window and without, and what keeps the process for it |
//! | `actions` | the plan's actions as `GAction`s, their keys, and what they make the toolkit do |
//! | `prompt`, `gather` | what asks |
//! | `refusal` | what was not done, told to whoever asked for it |
//! | `dialogs` | what only shows |
//! | `settings` | the dialog in which settings are changed |
//! | [`setting_storage`](GnomeSettingStorage) | where they are remembered |
//! | [`name_order`](gnome_name_collations) | by what names are compared |
//! | `unwritten` | what the plan has and no code here does yet |
//! | [`waker`](GnomeUiThreadWaker) | how a worker's thread has the loop run a turn |
//! | [`collection`] | the list (roadmap M1.L) |
//!
//! A noun of the plan that has no code here yet is reported in the log when it is met, and
//! never passed over in silence.

// Empty when built for another OS, so that a whole-workspace check is clean
// on any host (0009 D4.5).
#![cfg(target_os = "linux")]

mod actions;
pub mod collection;
mod column_commands;
mod context_menu;
mod dialogs;
mod facts;
mod gather;
mod header;
mod job;
mod location;
mod name_order;
mod prompt;
mod refusal;
mod search;
mod setting_storage;
mod settings;
mod shell;
mod tooltip;
mod unwritten;
mod waker;
mod width;
mod window;
mod wording;

#[cfg(test)]
#[path = "../../diogenes-plan/tests/toy_plans/mod.rs"]
mod toy_plans;

/// What the tests in `tests/` have for a list, which call this crate by its name.
#[cfg(test)]
extern crate self as diogenes_realise_gnome;
#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::process::ExitCode;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::GnomePlan;
use diogenes_store::{StoreHandle, legible_text};
use diogenes_ui_model::AppDefinition;
use gtk::glib;

pub use name_order::gnome_name_collations;
pub use setting_storage::{GnomeSettingStorage, GnomeWindowMemory};
pub use waker::GnomeUiThreadWaker;

use shell::{GnomeChangeSink, GnomeShell};
use waker::GnomeTurnRegistration;

/// Joins a plan, the definition it was resolved from, and a store that runs that definition
/// and was given a [`GnomeUiThreadWaker`] (0001 D4.1). Shows nothing yet.
///
/// `memory` is that of the [`GnomeSettingStorage`] which the store was made with.
///
/// To be called on the thread that made the store, which must be the main thread, as GTK
/// asks.
///
/// # Panics
///
/// If this thread has a [`GnomeRealisedApp`] already.
pub fn realise_gnome(plan: &'static GnomePlan, definition: &'static AppDefinition, store: StoreHandle, memory: GnomeWindowMemory) -> GnomeRealisedApp {
    unwritten::warn_what_is_not_written(plan);
    let shell = GnomeShell::new(plan, definition, store, memory);
    let for_turns = Rc::downgrade(&shell);
    let turns = GnomeTurnRegistration::new(move || {
        if let Some(shell) = for_turns.upgrade() {
            let store = shell.store.clone();
            store.run_turn(&mut GnomeChangeSink(shell));
        }
    });
    GnomeRealisedApp { turns, shell }
}

/// The app, ready to run.
#[derive(Debug)]
pub struct GnomeRealisedApp {
    // First, so that no turn runs while the rest is taken apart.
    turns: GnomeTurnRegistration,
    shell: Rc<GnomeShell>,
}

impl GnomeRealisedApp {
    /// Runs until the last window has closed and the last job that outlives windows has ended. What
    /// the process was started with is read from the command line by `GApplication`, which also hands
    /// it to an instance that is running already.
    pub fn run(self) -> ExitCode {
        let code = self.shell.app.run();
        // Nobody waits for a window any more, and a setting may still be on its way (0045 section 8).
        for lost in self.shell.store.finish_settings() {
            glib::g_warning!("diogenes", "{}", legible_text(&lost.to_string()));
        }
        drop(self.turns);
        code.into()
    }
}
