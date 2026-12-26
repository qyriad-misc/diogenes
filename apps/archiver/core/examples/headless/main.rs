//! Opens an archive and prints what its list would show, with no window and no
//! toolkit: the whole way from a request to open a file, through the store, a real
//! job and a real backend, to the rows a frontend is given.
//!
//! ```sh
//! cargo run -p archiver-core --example headless -- tests/corpus/zip/plain.zip
//! ```
//!
//! Exits with 0 if the archive was listed, 1 if it could not be, and 2 if it was not
//! told which.

mod session;

use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use diogenes_store::job::JobTimestamp;
use diogenes_store::{DocumentLocation, Intent, RequestOrigin, StoreJobEnding};

use session::{HeadlessSession, ShownRow, is_listed, listing_of};

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(archive), None) = (arguments.next(), arguments.next()) else {
        eprintln!("usage: headless <archive>\nPrints what is in one archive, as the archiver's list shows it.");
        return ExitCode::from(2);
    };
    // The store asks the disk nothing, and so not which folder we are in either.
    let archive = match std::path::absolute(PathBuf::from(&archive)) {
        Ok(archive) => archive,
        Err(error) => {
            eprintln!("“{}” is not a path that can be opened: {error}", archive.display());
            return ExitCode::from(2);
        }
    };

    let mut session = HeadlessSession::start(|_| {});
    let location = DocumentLocation::File(archive.clone());
    session.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
    let document = session.store.with(|store| store.view().document_at(&location)).expect("the archiver shows what it is asked to open");

    // As patient as a window: a slow disk is not a failure.
    while !session.run_until(Duration::from_secs(10), |store, shown| is_listed(store, shown, document)) {
        eprintln!("still waiting for “{}”", archive.display());
    }

    let ending = session.store.with(|store| {
        store.diagnostics().for_each(|said| eprintln!("note: {said}"));
        listing_of(store, document).and_then(|listing| listing.ending)
    });
    match ending {
        Some(StoreJobEnding::Completed { .. }) => {
            let rows = session.rows(document);
            let mut out = std::io::stdout().lock();
            let written = writeln!(out, "{}: {} entries, shown in {} transition(s)", archive.display(), rows.len(), session.shown.transitions)
                .and_then(|()| rows.iter().try_for_each(|row| print_row(&mut out, row)));
            match written {
                Ok(()) => ExitCode::SUCCESS,
                // Whoever was reading has seen enough: `| head`.
                Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("the list could not be printed: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(StoreJobEnding::Failed(failure)) => {
            println!("{}", failure.what);
            failure.to.iter().for_each(|to| println!("  {}", to.0));
            failure.remedy.iter().for_each(|remedy| println!("{remedy}"));
            ExitCode::FAILURE
        }
        Some(StoreJobEnding::Cancelled { .. }) | None => unreachable!("nobody cancelled it, and it was waited for"),
    }
}

fn print_row(out: &mut impl Write, ShownRow { name, size, modified }: &ShownRow) -> std::io::Result<()> {
    let size = size.map_or_else(|| "-".to_owned(), |size| size.to_string());
    writeln!(out, "{size:>12}  {:<16}  {name}", modified.map_or_else(|| "-".to_owned(), on_this_wall))
}

/// In this machine's zone, as a window would.
fn on_this_wall(time: JobTimestamp) -> String {
    let zoned = jiff::Timestamp::from_second(time.seconds).map(|time| time.to_zoned_datetime(jiff::tz::TimeZone::system()));
    zoned.map_or_else(|_| format!("{} s", time.seconds), |time| time.strftime("%Y-%m-%d %H:%M").to_string())
}
