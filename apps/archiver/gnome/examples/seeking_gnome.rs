//! The archiver on GNOME, as `archiver-gnome` puts it together, where every disk is taken for one that seeks: one job writes
//! there at a time, and the next one waits and says so (0034). What the machine's own disk says of itself then does not
//! matter. `cargo xtask verify gnome` runs it. By hand:
//!
//! ```sh
//! tools/headless-run --desktop gnome -- cargo run -p archiver-gnome --example seeking_gnome -- tests/corpus/zip/plain.zip
//! ```

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::sync::Arc;

    use archiver_core::ArchiverComposition;
    use archiver_definition::ARCHIVER;
    use archiver_plans::{GNOME_GSETTINGS_SCHEMA_DIGEST, GNOME_PLAN};
    use diogenes_job_host::{JobHostConfig, WorkerProcessJobHost};
    use diogenes_realise_gnome::{GnomeSettingStorage, GnomeUiThreadWaker, gnome_name_collations, realise_gnome};
    use diogenes_store::SettingDefaults;
    use diogenes_ui_model::Platform;

    let jobs = JobHostConfig { believe_fast_devices: false, ..JobHostConfig::default() };
    let settings = GnomeSettingStorage::new(&GNOME_PLAN, GNOME_GSETTINGS_SCHEMA_DIGEST);
    let windows = settings.window_memory();
    // The plan's, as in the program itself (0048 section 3).
    let planned = GNOME_PLAN.setting_defaults.iter().map(|default| (default.setting, default.value));
    let defaults = SettingDefaults::new(&ARCHIVER, Platform::Gnome, planned).expect("the plan says of every setting what it is: `cargo xtask plan --check`");
    let mut composition = ArchiverComposition::new(Platform::Gnome, defaults, Arc::new(GnomeUiThreadWaker), Arc::new(WorkerProcessJobHost::with(jobs)), Box::new(settings));
    composition.presentation.collations = gnome_name_collations(&GNOME_PLAN);
    let store = composition.start();
    realise_gnome(&GNOME_PLAN, &ARCHIVER, store, windows).run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("GNOME does not run on {}", std::env::consts::OS);
    ExitCode::FAILURE
}
