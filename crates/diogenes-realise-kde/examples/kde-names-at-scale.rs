//! How long a window stands still for a folder that is opened, a letter of a search and End, with 100,000 entries, the store's own
//! derivations and the plan's own limits (0062 section 6), and what one measurement of the names has in that.
//!
//! ```sh
//! cargo run --release -p diogenes-realise-kde --example kde-names-at-scale [entries]
//! ```
//!
//! A time is that of one round of the event loop, laid out and painted: the longest of a gesture, and all of them together.

use std::process::ExitCode;

#[cfg(target_os = "linux")]
#[path = "../tests/common/app.rs"]
mod app;
#[cfg(target_os = "linux")]
#[path = "../tests/common/archive.rs"]
mod archive;
#[cfg(target_os = "linux")]
#[path = "../tests/common/mod.rs"]
mod common;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("kde-names-at-scale measures a KDE window and runs on Linux only.");
    ExitCode::from(2)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::process::ExitCode;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{KdeApplication, KdeLineEditMethods, KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods};
    use diogenes_realise_kde::collection::KdeCollectionAdapter;
    use diogenes_store::SnapshotRow;
    use diogenes_store::testing::{COLLECTION, entry_record, job_finds, job_has_compared, job_has_listed};

    use crate::archive::{Archive, plan_with_a_search, start};
    use crate::app::{choose, settle};

    const FILES_IN_A_FOLDER: usize = 99;

    pub fn run() -> ExitCode {
        let entries: usize = std::env::args().nth(1).map_or(100_000, |text| text.parse().expect("how many entries"));
        // KDE remembers the size of a window. Not in the files of whoever runs this.
        let settings = std::env::temp_dir().join(format!("diogenes-names-at-scale-{}", std::process::id()));
        std::fs::create_dir_all(&settings).expect("there is room for a few files");
        // SAFETY: the process has one thread yet.
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &settings) };

        let archive = start(plan_with_a_search(50_000));
        let Archive { ui, ref store, listing, document, .. } = archive;
        let window = || archive.window();
        window().widget.resize(ui, 846, 558).expect("the window is open");

        // A third of the files have an "x" in their names, which with their folders is fewer than are opened at most.
        let path = |at: usize| format!("module-{:04}/{}ServiceTest{at:06}.java", at / FILES_IN_A_FOLDER, if at.is_multiple_of(3) { "ExternalValuation" } else { "InventoryReplenishment" });
        let files = entries - entries / (FILES_IN_A_FOLDER + 1);
        let paths: Vec<String> = (0..files).map(path).collect();
        for (nth, batch) in paths.chunks(1000).enumerate() {
            store.inbox().post(job_finds(listing, batch.iter().zip(nth as u64 * 1000..).map(|(path, ordinal)| entry_record(ordinal, path)).collect()));
        }
        store.inbox().post(job_has_listed(listing, files as u64));
        store.inbox().post(job_has_compared(listing, files as u64, []));
        let list = {
            wait(ui, || store.with(|store| store.view().has_every_row(document)));
            window().list.expect("an archive is open")
        };
        settle(ui);
        println!("{files} files in {} folders, {} wide:", files.div_ceil(FILES_IN_A_FOLDER), list.view().width(ui).unwrap());

        let generation = || store.with(|store| store.view().shared_snapshot(document, COLLECTION).unwrap().generation());
        let folder = |row: u32| KdeCollectionAdapter::row_of(store.with(|store| store.view().shared_snapshot(document, COLLECTION).unwrap().child_at(None, SnapshotRow::new(row))));
        let measured = || list.names_measured();
        for nth in 0..5 {
            gesture(ui, &format!("folder {nth} opened"), measured, || list.view().set_expanded(ui, list.model(), folder(nth), true).unwrap(), || true);
        }
        gesture(ui, "that folder closed", measured, || list.view().set_expanded(ui, list.model(), folder(4), false).unwrap(), || true);
        choose(ui, &window().widget, "edit_find");
        settle(ui);
        let line = window().search.expect("the line is there");
        for typed in ["x", "xt", "xte", ""] {
            let before = generation();
            gesture(ui, &format!("“{typed}” in the search"), measured, || line.set_line_text(ui, typed).unwrap(), || generation() != before);
        }
        for typed in ["r", "re"] {
            let before = generation();
            gesture(ui, &format!("“{typed}” in the search, which most have"), measured, || line.set_line_text(ui, typed).unwrap(), || generation() != before);
        }
        drop(std::fs::remove_dir_all(&settings));
        // The app is not ended in order: nobody has asked it to close.
        std::process::exit(0)
    }

    fn wait(ui: KdeUiThread, is_so: impl Fn() -> bool) {
        let began = Instant::now();
        while !is_so() {
            assert!(began.elapsed() < Duration::from_secs(120), "it never came");
            std::thread::sleep(Duration::from_millis(1));
            KdeApplication::process_events(ui);
        }
    }

    /// Goes on for a while after it has come, for what is done only once there is rest.
    fn gesture(ui: KdeUiThread, what: &str, measured: impl Fn() -> (usize, Duration), act: impl FnOnce(), has_come: impl Fn() -> bool) {
        const REST: Duration = Duration::from_millis(400);
        let (before, _) = measured();
        let mut rounds = Vec::new();
        let begun = Instant::now();
        act();
        rounds.push(begun.elapsed());
        let mut came = None;
        while came.is_none_or(|came: Instant| came.elapsed() < REST) {
            let begun = Instant::now();
            KdeApplication::process_events(ui);
            rounds.push(begun.elapsed());
            if came.is_none() && has_come() {
                came = Some(Instant::now());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let (now, took) = measured();
        rounds.retain(|round| *round > Duration::from_micros(200));
        println!("  {what}: longest {:.1?}, in all {:.1?}; {} measurement(s), the last {:.1?}", rounds.iter().max().copied().unwrap_or_default(), rounds.iter().sum::<Duration>(), now - before, took);
    }
}
