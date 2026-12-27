//! A job that does nothing for some seconds, shown where KDE shows jobs: Plasma's notifications,
//! a stand-in for them (`tools/headless/job-view-server.py`), or KDE's own window. There is no
//! other window, so the job alone keeps the process.
//!
//! The first argument is what its `doKill` answers. What that comes to is in
//! `docs/research/kde.md`, "Cancel".
//!
//! ```sh
//! nix develop -c cargo build -p diogenes-kde-toolkit --example kde-job
//! tools/headless-run --desktop kde --screenshot job.png -- target/debug/examples/kde-job ends 8
//! ```

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let (what, seconds) = (arguments.next(), arguments.next().and_then(|seconds| seconds.parse().ok()));
    match (what.as_deref(), seconds) {
        (Some(what @ ("ends" | "refuses")), Some(seconds)) => linux::run(what == "ends", seconds),
        _ => {
            eprintln!("usage: kde-job <ends|refuses> <seconds>: what the job does when it is cancelled, and how long it runs");
            ExitCode::from(2)
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("kde-job shows a KDE job and runs on Linux only.");
    ExitCode::from(2)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::process::ExitCode;
    use std::time::Duration;

    use diogenes_kde_toolkit::{
        KdeApplication, KdeApplicationIdentity, KdeJobAmount, KdeJobHandlers, KdeJobMethods, KdeJobProgress, KdeQtParented, KdeUiThread, new_job, qt,
    };

    const TICK: Duration = Duration::from_millis(250);
    const TICKS_A_SECOND: u64 = 4;

    pub fn run(may_be_killed: bool, seconds: u64) -> ExitCode {
        let identity = KdeApplicationIdentity {
            component_name: "kde-job",
            translation_domain: "kde-job",
            display_name: "A Job",
            version: "0.0.0",
            short_description: "Shows a job where KDE does",
            licence: "EUPL-1.2",
            copyright: "",
            homepage: "",
            authors: &[],
            organization_domain: "example.org",
            desktop_file_name: "org.example.kde-job",
            bug_address: "https://example.org/bugs",
        };
        let application = KdeApplication::new(identity, std::env::args_os()).expect("the application starts");
        let ui = application.ui();
        let kill = move |_ui| {
            println!("doKill answers {may_be_killed}");
            may_be_killed
        };
        let job = new_job(ui, KdeJobHandlers { kill: Box::new(kill), suspend: Box::new(|_ui| true), resume: Box::new(|_ui| true) });
        job.show_where_kde_does(ui).expect("it was made just now");
        job.describe(ui, "Collecting Shells", ("Shore", "/shore"), Some(("Destination", "/home/crab"))).expect("it was made just now");
        go_on(ui, job, 0, seconds * TICKS_A_SECOND);
        application.run()
    }

    fn go_on(ui: KdeUiThread, job: KdeQtParented<qt::KJob>, done: u64, total: u64) {
        let amount = |scale| KdeJobAmount { done: done * scale, total: Some(total * scale) };
        let progress = KdeJobProgress { bytes: amount(1_000_000), items: amount(1), folders: None, bytes_per_second: Some(1_000_000 * TICKS_A_SECOND) };
        let told = if done == total { job.finish(ui, None) } else { job.set_progress(ui, progress) };
        match told {
            Ok(()) if done < total => KdeApplication::run_after(ui, TICK, move |ui| go_on(ui, job, done + 1, total)),
            Ok(()) => println!("the work is done"),
            Err(_gone) => println!("the job was cancelled after {done} of {total}"),
        }
    }
}
