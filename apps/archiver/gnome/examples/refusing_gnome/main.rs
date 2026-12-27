//! The archiver on GNOME, as `archiver-gnome` puts it together, brought to refuse what a person asks for
//! (`arranged.rs` says how), to see what they are shown then (0030 item 4). `cargo xtask verify gnome` runs it. By hand:
//!
//! ```sh
//! DIOGENES_REFUSES=EveryFileFromOutside tools/headless-run --desktop gnome -- \
//!     cargo run -p archiver-gnome --example refusing_gnome -- tests/corpus/zip/plain.zip
//! ```

use std::process::ExitCode;

#[cfg(target_os = "linux")]
mod arranged;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::sync::Arc;
    use std::time::Duration;

    use archiver_core::ArchiverComposition;
    use archiver_definition::ARCHIVER;
    use archiver_plans::{GNOME_GSETTINGS_SCHEMA_DIGEST, GNOME_PLAN};
    use arranged::Arranged;
    use diogenes_job_host::{JobHostConfig, WorkerProcessJobHost};
    use diogenes_realise_gnome::{GnomeSettingStorage, GnomeUiThreadWaker, gnome_name_collations, realise_gnome};
    use diogenes_store::SettingDefaults;
    use diogenes_ui_model::Platform;
    use gtk::glib;

    let arranged = match Arranged::from_environment() {
        Ok(arranged) => arranged,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::FAILURE;
        }
    };
    // The plan's, as in the program itself (0048 section 3).
    let planned = GNOME_PLAN.setting_defaults.iter().map(|default| (default.setting, default.value));
    let defaults = SettingDefaults::new(&ARCHIVER, Platform::Gnome, planned).expect("the plan says of every setting what it is: `cargo xtask plan --check`");
    let settings = GnomeSettingStorage::new(&GNOME_PLAN, GNOME_GSETTINGS_SCHEMA_DIGEST);
    let windows = settings.window_memory();
    let mut composition = ArchiverComposition::new(Platform::Gnome, defaults, Arc::new(GnomeUiThreadWaker), Arc::new(WorkerProcessJobHost::with(JobHostConfig::default())), Box::new(settings));
    composition.presentation.collations = gnome_name_collations(&GNOME_PLAN);
    arranged.arrange(&mut composition);
    let store = composition.start();
    let watched = store.clone();
    glib::timeout_add_local(Duration::from_millis(100), move || if arranged.is_done(&watched) { glib::ControlFlow::Break } else { glib::ControlFlow::Continue });
    realise_gnome(&GNOME_PLAN, &ARCHIVER, store, windows).run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("GNOME does not run on {}", std::env::consts::OS);
    ExitCode::FAILURE
}
