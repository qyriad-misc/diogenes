//! The archiver on KDE Plasma, as `archiver-kde` puts it together, where every disk is taken for one that seeks: one job writes
//! there at a time, and the next one waits and says so (0034). What the machine's own disk says of itself then does not
//! matter. `cargo xtask verify kde` runs it. By hand, after `cargo xtask stage kde`:
//!
//! ```sh
//! tools/headless-run --desktop kde -- cargo run -p archiver-kde --example seeking_kde -- tests/corpus/zip/plain.zip
//! ```

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::sync::Arc;

    use archiver_core::ArchiverComposition;
    use archiver_definition::ARCHIVER;
    use archiver_plans::{KDE_PLAN, KDE_XMLGUI_RC_DIGEST};
    use diogenes_job_host::{JobHostConfig, WorkerProcessJobHost};
    use diogenes_realise_kde::{realise_kde, start_kde};
    use diogenes_store::{NoSettingStorage, SettingDefaults};
    use diogenes_ui_model::Platform;

    let application = match start_kde(&ARCHIVER, std::env::args_os()) {
        Ok(application) => application,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::FAILURE;
        }
    };
    let jobs = JobHostConfig { believe_fast_devices: false, ..JobHostConfig::default() };
    let settings = NoSettingStorage::new("this is an example of something else");
    let defaults = SettingDefaults::as_declared(&ARCHIVER, Platform::Kde);
    let store = ArchiverComposition::new(Platform::Kde, defaults, Arc::new(application.waker()), Arc::new(WorkerProcessJobHost::with(jobs)), Box::new(settings)).start();
    realise_kde(&KDE_PLAN, &ARCHIVER, store, application, &KDE_XMLGUI_RC_DIGEST).run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("KDE Plasma's frontend does not run on {}", std::env::consts::OS);
    ExitCode::FAILURE
}
