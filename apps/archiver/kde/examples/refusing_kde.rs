//! The archiver on KDE Plasma, as `archiver-kde` puts it together, brought to refuse what a person asks for
//! (`arranged.rs` says how), to see what they are shown then (0030 item 4). `cargo xtask verify kde` runs it. By hand, after
//! `cargo xtask stage kde`:
//!
//! ```sh
//! DIOGENES_REFUSES=EveryFileFromOutside tools/headless-run --desktop kde -- \
//!     cargo run -p archiver-kde --example refusing_kde -- tests/corpus/zip/plain.zip
//! ```

use std::process::ExitCode;

#[cfg(target_os = "linux")]
#[path = "../../gnome/examples/refusing_gnome/arranged.rs"]
mod arranged;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::sync::Arc;

    use archiver_core::ArchiverComposition;
    use archiver_definition::ARCHIVER;
    use archiver_plans::{KDE_PLAN, KDE_XMLGUI_RC_DIGEST};
    use arranged::Arranged;
    use diogenes_job_host::{JobHostConfig, WorkerProcessJobHost};
    use diogenes_kde_toolkit::KdeUiThread;
    use diogenes_realise_kde::{realise_kde, start_kde};
    use diogenes_store::{NoSettingStorage, SettingDefaults};
    use diogenes_ui_model::Platform;

    let started = Arranged::from_environment().and_then(|arranged| Ok((arranged, start_kde(&ARCHIVER, std::env::args_os()).map_err(|problem| problem.to_string())?)));
    let (arranged, application) = match started {
        Ok(started) => started,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::FAILURE;
        }
    };
    // The plan's, as in the program itself (0048 section 3).
    let planned = KDE_PLAN.setting_defaults.iter().map(|default| (default.setting, default.value));
    let defaults = SettingDefaults::new(&ARCHIVER, Platform::Kde, planned).expect("the plan says of every setting what it is: `cargo xtask plan --check`");
    let mut composition = ArchiverComposition::new(Platform::Kde, defaults, Arc::new(application.waker()), Arc::new(WorkerProcessJobHost::with(JobHostConfig::default())), Box::new(NoSettingStorage::new("this is an example of something else")));
    arranged.arrange(&mut composition);
    let store = composition.start();
    linux::watch(KdeUiThread::current().expect("this is the thread the application was made on"), arranged, store.clone());
    realise_kde(&KDE_PLAN, &ARCHIVER, store, application, &KDE_XMLGUI_RC_DIGEST).run()
}

#[cfg(target_os = "linux")]
mod linux {
    use std::time::Duration;

    use diogenes_kde_toolkit::{KdeApplication, KdeUiThread};
    use diogenes_store::StoreHandle;

    use crate::arranged::Arranged;

    pub fn watch(ui: KdeUiThread, arranged: Arranged, store: StoreHandle) {
        KdeApplication::run_after(ui, Duration::from_millis(100), move |ui| {
            if !arranged.is_done(&store) {
                watch(ui, arranged, store);
            }
        });
    }
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("KDE Plasma's frontend does not run on {}", std::env::consts::OS);
    ExitCode::FAILURE
}
