//! The GNOME composition root: joins the definition, the checked-in
//! GNOME plan, the store and the GNOME realiser into the
//! program a user runs, and holds this app's hand-written regions for that
//! platform (0001 D7; 0009 D4.1).
//!
//! Cargo calls the executable `archiver-gnome`; `cargo xtask stage` installs it
//! as `diogenes`, because KDE and GNOME share a target triple and two
//! executables of one name would collide in Cargo's output (0009 D4.2).
//!
//! It decides nothing and shows nothing. What the window is like is in
//! `plans/gnome/`, what the app does in `archiver-core`.

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::sync::Arc;

    use archiver_core::{ArchiverComposition, sweep_into};
    use archiver_definition::ARCHIVER;
    use archiver_plans::GNOME_PLAN;
    use diogenes_job_host::{JobHostConfig, WorkerProcessJobHost};
    use diogenes_realise_gnome::{GnomeUiThreadWaker, gnome_name_collations, realise_gnome};
    use diogenes_store::{NoSettingStorage, SettingDefaults};
    use diogenes_ui_model::Platform;

    let jobs = JobHostConfig::default();
    // Until roadmap package M3.G writes the storage: every setting is at its default, and the log says so.
    let settings = NoSettingStorage::new("this version of the app cannot remember them on GNOME yet");
    // The plan's, and not the definition's: GNOME may have a habit of its own (0048 section 3). They hold as well where the
    // schema of the settings is not installed.
    let planned = GNOME_PLAN.setting_defaults.iter().map(|default| (default.setting, default.value));
    let defaults = SettingDefaults::new(&ARCHIVER, Platform::Gnome, planned)
        .unwrap_or_else(|problem| panic!("the plan for GNOME does not say what the settings are: {problem}. Run `cargo xtask plan --write`, and build again."));
    let mut composition = ArchiverComposition::new(Platform::Gnome, defaults, Arc::new(GnomeUiThreadWaker), Arc::new(WorkerProcessJobHost::with(jobs.clone())), Box::new(settings));
    composition.presentation.collations = gnome_name_collations(&GNOME_PLAN);
    let store = composition.start();
    sweep_into(store.inbox(), &jobs);
    realise_gnome(&GNOME_PLAN, &ARCHIVER, store).run()
}

/// What this program is when it has been compiled for an OS GNOME does
/// not run on (0009 D4.5): it says which platform it is for and how to build
/// for it, and exits 2. The crate still compiles there so that an editor's
/// whole-workspace check is clean on any host.
#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!(
        "archiver-gnome is Diogenes for GNOME, and this executable was compiled for {}, where it \
         has nothing to run.",
        std::env::consts::OS
    );
    eprintln!("To build it for GNOME:");
    eprintln!("    cargo xtask build gnome");
    eprintln!("To build Diogenes for the platform you are on, name that platform instead:");
    eprintln!("    cargo xtask build <macos|windows|kde>");
    ExitCode::from(EXIT_BUILT_FOR_THE_WRONG_OS)
}

/// The exit status 0009 D4.5 rules for a product binary built for the wrong OS.
#[cfg(not(target_os = "linux"))]
const EXIT_BUILT_FOR_THE_WRONG_OS: u8 = 2;
