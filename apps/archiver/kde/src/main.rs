//! The KDE Plasma composition root: joins the definition, the checked-in
//! KDE Plasma plan, the store and the KDE Plasma realiser into the
//! program a user runs, and holds this app's hand-written regions for that
//! platform (0001 D7; 0009 D4.1).
//!
//! Cargo calls the executable `archiver-kde`; `cargo xtask stage` installs it
//! as `diogenes`, because KDE and GNOME share a target triple and two
//! executables of one name would collide in Cargo's output (0009 D4.2).
//!
//! It decides nothing and shows nothing. What the window is like is in
//! `plans/kde/`, what the app does in `archiver-core`.

// What needs `unsafe` belongs into `diogenes-kde-toolkit`, behind a safe function (0038 item 5.1).
#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::sync::Arc;

    use archiver_core::{ArchiverComposition, sweep_into};
    use archiver_definition::ARCHIVER;
    use archiver_plans::{KDE_PLAN, KDE_XMLGUI_RC_DIGEST};
    use diogenes_job_host::{JobHostConfig, WorkerProcessJobHost};
    use diogenes_realise_kde::{realise_kde, start_kde};
    use diogenes_store::{NoSettingStorage, SettingDefaults};
    use diogenes_ui_model::Platform;

    // Before anything that has threads: if the app is running already, this ends here.
    let application = match start_kde(&ARCHIVER, std::env::args_os()) {
        Ok(application) => application,
        Err(problem) => {
            eprintln!("{}: {problem}", ARCHIVER.component);
            return ExitCode::FAILURE;
        }
    };
    let jobs = JobHostConfig::default();
    // Until roadmap package M3.H writes the storage: every setting is at its default, and the log says so.
    let settings = NoSettingStorage::new("this version of the app cannot remember them on KDE Plasma yet");
    let planned = KDE_PLAN.setting_defaults.iter().map(|default| (default.setting, default.value));
    let defaults = SettingDefaults::new(&ARCHIVER, Platform::Kde, planned)
        .unwrap_or_else(|problem| panic!("the plan for KDE does not say what the settings are: {problem}. Run `cargo xtask plan --write`, and build again."));
    let store = ArchiverComposition::new(Platform::Kde, defaults, Arc::new(application.waker()), Arc::new(WorkerProcessJobHost::with(jobs.clone())), Box::new(settings)).start();
    sweep_into(store.inbox(), &jobs);
    realise_kde(&KDE_PLAN, &ARCHIVER, store, application, &KDE_XMLGUI_RC_DIGEST).run()
}

/// What this program is when it has been compiled for an OS KDE Plasma does
/// not run on (0009 D4.5): it says which platform it is for and how to build
/// for it, and exits 2. The crate still compiles there so that an editor's
/// whole-workspace check is clean on any host.
#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!(
        "archiver-kde is Diogenes for KDE Plasma, and this executable was compiled for {}, where it \
         has nothing to run.",
        std::env::consts::OS
    );
    eprintln!("To build it for KDE Plasma:");
    eprintln!("    cargo xtask build kde");
    eprintln!("To build Diogenes for the platform you are on, name that platform instead:");
    eprintln!("    cargo xtask build <macos|windows|gnome>");
    ExitCode::from(EXIT_BUILT_FOR_THE_WRONG_OS)
}

/// The exit status 0009 D4.5 rules for a product binary built for the wrong OS.
#[cfg(not(target_os = "linux"))]
const EXIT_BUILT_FOR_THE_WRONG_OS: u8 = 2;
