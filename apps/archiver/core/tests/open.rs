//! A zip opened by the running archiver, with no toolkit: the store, a real job on the
//! in-process host, the real `rust-zip` backend and the derivation threads, to the rows
//! that a frontend would show (roadmap M1.J, "Done when").

#[path = "../examples/headless/session.rs"]
mod session;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use archiver_core::{ArchiverBackendRules, LocalWallClock};
use archiver_definition::ids::PARAM_ARCHIVE;
use archiver_definition::{ArchiverAction, ArchiverOperation};
use diogenes_archive_model::{ArchiveOwnHeaders, BackendCandidate, BackendExclusion, BackendExclusionOrigin, BackendId, BackendRuleOrigin, BackendRuleScope, OwnHeaderComparisonEnd};
use diogenes_ui_model::ContentsDoubt;
use diogenes_store::job::{JobAccountCounts, JobFailure, JobFailureWayPast, JobTimestamp};
use diogenes_store::{
    ActionContext, DocumentId, DocumentLocation, Intent, OpenedDocument, OperationCompletion, OperationItemCompletion, OperationItemEnd, OperationSubject, ParamValue, PromptAnswer, PromptQuestion, RequestOrigin, StoreJobEnding,
    WallClockInUtc,
};
use jiff::tz::{Offset, TimeZone};

use session::{HeadlessSession, ShownRow, is_listed, listing_of};

/// Longer than any fixture takes, on the slowest machine that runs these.
const PATIENCE: Duration = Duration::from_secs(60);

fn corpus() -> PathBuf {
    std::path::absolute(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus")).unwrap()
}

fn fixture(name: &str) -> PathBuf {
    corpus().join("zip").join(name)
}

/// The same everywhere: the expected file states zone-less times as if in UTC.
fn in_utc() -> HeadlessSession {
    HeadlessSession::start(|composition| composition.presentation.wall_clock = Arc::new(WallClockInUtc))
}

impl HeadlessSession {
    fn open(&mut self, path: &Path) -> DocumentId {
        let location = DocumentLocation::File(path.to_owned());
        self.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
        let document = self.store.with(|store| store.view().document_at(&location)).unwrap();
        self.wait_for(document);
        document
    }

    #[track_caller]
    fn wait_for(&mut self, document: DocumentId) {
        let finished = self.run_until(PATIENCE, |store, shown| is_listed(store, shown, document));
        assert!(finished, "nothing more happened: {:#?}", self.store.with(|store| store.diagnostics().cloned().collect::<Vec<_>>()));
    }

    fn ending(&self, document: DocumentId) -> StoreJobEnding {
        self.store.with(|store| listing_of(store, document)).unwrap().ending.unwrap()
    }

    /// The archive came to nothing. What a frontend has to show for it.
    #[track_caller]
    fn failure(&self, document: DocumentId, path: &Path) -> JobFailure {
        let StoreJobEnding::Failed(failure) = self.ending(document) else { panic!("{} was listed", path.display()) };
        self.store.with(|store| {
            let view = store.view();
            assert_eq!(view.location(document), Some(&DocumentLocation::File(path.to_owned())), "the document stays, to say so in");
            assert!(view.archive_state(document).is_none(), "and no job can address its entries");
        });
        assert_eq!(self.rows(document), []);
        assert_eq!(failure.to.as_ref().unwrap().0, path.to_string_lossy(), "it says to which archive");
        failure
    }
}

/// One archive in `tests/corpus/expected/rust-zip.txt`.
#[derive(Debug)]
struct Expected {
    fixture: String,
    /// In the archive's order. `None`: it is refused.
    rows: Option<Vec<ShownRow>>,
}

/// Reads as much of that file as a list shows. What it cannot read is a panic, so that
/// a change of its form is not taken for an archive without entries.
fn expected() -> Vec<Expected> {
    let text = std::fs::read_to_string(corpus().join("expected/rust-zip.txt")).unwrap();
    let mut archives: Vec<Expected> = Vec::new();
    for line in text.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
        if let Some(name) = line.strip_prefix("zip/") {
            archives.push(Expected { fixture: name.to_owned(), rows: Some(vec![]) });
            continue;
        }
        let archive = archives.last_mut().unwrap();
        if line.starts_with("  refused: ") {
            archive.rows = None;
            continue;
        }

        let rows = archive.rows.as_mut().unwrap();
        let entry = line.trim_start();
        match line.len() - entry.len() {
            // Its number, and its name as `Debug` writes it.
            2 if entry.starts_with(|c: char| c.is_ascii_digit()) => {
                let (_, name) = entry.split_once(" \"").unwrap();
                let (name, _) = name.split_once("\" (").unwrap();
                let name = unescaped(name);
                let shown = name.strip_suffix('/').filter(|rest| !rest.is_empty()).unwrap_or(&name);
                rows.push(ShownRow { name: shown.to_owned(), size: None, modified: None });
            }
            6 if entry.starts_with("modified ") => {
                let time = entry["modified ".len()..].split([' ', ';']).next().unwrap();
                rows.last_mut().unwrap().modified = time.split_once('.').map(|(seconds, nanos)| JobTimestamp {
                    seconds: seconds.parse().unwrap(),
                    nanos: nanos.parse().unwrap(),
                });
            }
            6 if entry.contains("; size ") && !entry.starts_with("Directory") => {
                let (_, size) = entry.split_once("; size ").unwrap();
                rows.last_mut().unwrap().size = size.split(' ').next().unwrap().parse().ok();
            }
            _ => {}
        }
    }
    archives
}

fn unescaped(debug: &str) -> String {
    let mut name = String::new();
    let mut rest = debug.chars();
    while let Some(c) = rest.next() {
        match (c, c == '\\') {
            (_, true) => match rest.next().unwrap() {
                'u' => {
                    let digits: String = rest.by_ref().skip(1).take_while(|c| *c != '}').collect();
                    name.push(char::from_u32(u32::from_str_radix(&digits, 16).unwrap()).unwrap());
                }
                'n' => name.push('\n'),
                'r' => name.push('\r'),
                't' => name.push('\t'),
                '0' => name.push('\0'),
                itself => name.push(itself),
            },
            (c, false) => name.push(c),
        }
    }
    name
}

/// Rows come sorted by name, and the expected file is in the archive's order.
fn by_name(mut rows: Vec<ShownRow>) -> Vec<ShownRow> {
    rows.sort_by(|a, b| (&a.name, a.size, a.modified.map(|time| (time.seconds, time.nanos))).cmp(&(&b.name, b.size, b.modified.map(|time| (time.seconds, time.nanos)))));
    rows
}

/// The headline: ask to open a file, get its entries. Every zip in the corpus, all in
/// one session, as they would be in one evening.
#[test]
fn every_zip_in_the_corpus_ends_as_its_entries_or_as_a_reason() {
    let mut session = in_utc();
    let (mut listed, mut refused) = (0, 0);
    for Expected { fixture: name, rows } in expected() {
        let path = fixture(&name);
        let document = session.open(&path);
        match rows {
            Some(rows) => {
                assert_eq!(session.ending(document), StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE }, "{name}");
                assert_eq!(by_name(session.rows(document)), by_name(rows), "{name}");
                listed += 1;
            }
            None => {
                let failure = session.failure(document, &path);
                assert!(!failure.what.contains("rust-zip"), "{name}: {failure:?}");
                refused += 1;
            }
        }
    }
    assert!(listed >= 20 && refused >= 10, "the expected file was read: {listed} and {refused}");
}

/// ARCHITECTURE.md, "The life of one gesture", up to the snapshot: our own Open action,
/// its question answered, and rows.
#[test]
fn the_open_action_leads_from_a_gesture_to_rows() {
    let mut session = in_utc();
    session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::Open.id(), context: ActionContext::default() });
    // The question is shown in the turn that follows, and answered later.
    assert!(session.run_until(PATIENCE, |store, _| store.view().prompts().next().is_some()));
    let (prompt, question) = session.store.with(|store| store.view().prompts().next().map(|(id, asked)| (id, asked.clone()))).unwrap();
    assert!(matches!(&question, PromptQuestion::Gather { asking, .. } if *asking == [PARAM_ARCHIVE]), "{question:?}");

    let path = fixture("plain.zip");
    let answer = PromptAnswer::Gathered(vec![(PARAM_ARCHIVE, ParamValue::Files(vec![path.clone()]))]);
    session.store.dispatch(Intent::PromptAnswered { prompt, answer });
    assert_eq!(session.store.with(|store| store.view().prompts().count()), 0, "opening is benign, so no `Consequence` follows");

    let document = session.store.with(|store| store.view().document_at(&DocumentLocation::File(path))).unwrap();
    session.wait_for(document);
    let names: Vec<_> = session.rows(document).into_iter().map(|row| (row.name, row.size)).collect();
    assert_eq!(names, [("deflated.txt".to_owned(), Some(9)), ("folder".to_owned(), None), ("folder/stored.txt".to_owned(), Some(7))]);
}

impl HeadlessSession {
    /// Asks from a thread of its own, as a script does, and waits for the answer.
    #[track_caller]
    fn hears_back(&mut self, intent: Intent) -> OperationCompletion {
        let inbox = self.store.inbox().clone();
        let script = std::thread::spawn(move || inbox.request(intent).wait());
        // Nothing wakes the loop when the script's thread is done, so it is looked at now and then.
        let began = std::time::Instant::now();
        while !script.is_finished() {
            assert!(began.elapsed() < PATIENCE, "the script was never answered");
            self.run_until(Duration::from_millis(10), |_, _| script.is_finished());
        }
        script.join().unwrap().unwrap()
    }
}

fn opens(files: &[PathBuf]) -> Intent {
    let arguments = vec![(PARAM_ARCHIVE, ParamValue::Files(files.to_vec()))];
    Intent::OperationRequested { operation: ArchiverOperation::Open.id(), subject: OperationSubject::Application, arguments, origin: RequestOrigin::Automation }
}

/// A script, from its own thread, hears back once the rows can be asked for.
#[test]
fn a_script_is_answered_when_the_listing_has_ended() {
    let mut session = in_utc();
    let path = fixture("plain.zip");
    let answer = session.hears_back(opens(std::slice::from_ref(&path)));
    let document = session.store.with(|store| store.view().document_at(&DocumentLocation::File(path.clone()))).unwrap();
    let item = OperationItemCompletion {
        asked_for: DocumentLocation::File(path),
        document: OpenedDocument::Created(document),
        end: OperationItemEnd::JobEnded(StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE }),
    };
    assert_eq!(answer, OperationCompletion::ForEach(vec![item]), "a list, also of one");
    assert!(answer.all_done());
}

/// 0029 item 7: three archives, a letter, and a file that is not there, in one call; and the same call
/// again, which is safe. By the operation, and as a command line's bare paths come.
#[test]
fn of_five_files_each_is_answered_for_and_again_when_asked_again() {
    let letter = TemporaryFile::holding("notes.txt", b"Dear reader, this is not an archive.");
    let files = [fixture("plain.zip"), fixture("dup.zip"), fixture("rev.zip"), letter.0.clone(), fixture("gone.zip")];
    let by_open = Intent::OpenRequested {
        locations: files.iter().cloned().map(DocumentLocation::File).collect(),
        origin: RequestOrigin::Automation,
        beside: None,
    };
    for intent in [opens(&files), by_open] {
        let mut session = in_utc();
        let ask = |session: &mut HeadlessSession| {
            let answer = session.hears_back(intent.clone());
            assert!(!answer.all_done());
            let OperationCompletion::ForEach(items) = answer else { panic!("{answer:?}") };
            assert!(items.iter().map(|item| item.asked_for.clone()).eq(files.iter().cloned().map(DocumentLocation::File)), "in the order asked");
            items
        };

        let first = ask(&mut session);
        assert_eq!(first.iter().map(|item| item.status_word()).collect::<Vec<_>>(), ["done", "done", "done", "failed", "failed"]);
        assert!(first.iter().all(|item| matches!(item.document, OpenedDocument::Created(_))), "{first:?}");
        assert!(first[3].shortfall().unwrap().contains("does not look like an archive"), "{first:?}");
        assert!(first[4].shortfall().unwrap().contains("could not be opened"), "{first:?}");

        let again = ask(&mut session);
        assert!(again[..3].iter().all(|item| item.end == OperationItemEnd::Done), "{again:?}");
        assert!(again[3..].iter().all(|item| item.status_word() == "failed"), "read once more: {again:?}");
        for (first, again) in first.iter().zip(&again) {
            assert!(matches!((first.document, again.document), (OpenedDocument::Created(new), OpenedDocument::AlreadyOpen(old)) if new == old));
        }
        assert_eq!(session.shown.refusals, [], "nobody made a gesture");
    }
}

// ---- what comes to nothing ----------------------------------------------------

/// In a directory of its own, deleted also by a failing test.
#[derive(Debug)]
struct TemporaryFile(PathBuf);

impl TemporaryFile {
    fn holding(name: &str, bytes: &[u8]) -> Self {
        let directory = std::env::temp_dir().join(format!("diogenes-archiver-core-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let file = Self(directory.join(name));
        std::fs::write(&file.0, bytes).unwrap();
        file
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
    }
}

/// Asks to open it, and answers with what is said: what happened, and what to do.
#[track_caller]
fn told_about(path: &Path) -> (String, String) {
    let mut session = in_utc();
    let document = session.open(path);
    let failure = session.failure(document, path);
    println!("{}\n  {}\n  {:?}", path.display(), failure.what, failure.remedy);
    (failure.what, failure.remedy.expect("something can be done"))
}

#[test]
fn a_file_that_is_no_archive_is_said_to_be_none() {
    let letter = TemporaryFile::holding("letter.txt", b"Dear reader, this is not an archive.");
    let empty = TemporaryFile::holding("empty.dat", b"");
    for path in [&letter.0, &empty.0, &fixture("not-a-zip.zip")] {
        let (what, remedy) = told_about(path);
        assert!(what.contains("does not look like an archive"), "{what}");
        assert!(remedy.contains("the file you meant"), "{remedy}");
    }
}

#[test]
fn an_archive_of_another_kind_is_said_to_be_one() {
    let rar = TemporaryFile::holding("holiday.rar", b"Rar!\x1a\x07\x01\0 and so on");
    let (what, remedy) = told_about(&rar.0);
    assert!(what.contains("this kind of archive"), "{what}");
    assert!(remedy.contains("Another app"), "{remedy}");
}

#[test]
fn a_zip_that_was_cut_short_is_to_be_got_again() {
    let whole = std::fs::read(fixture("plain.zip")).unwrap();
    let half = TemporaryFile::holding("half.zip", &whole[..whole.len() / 2]);
    let (what, remedy) = told_about(&half.0);
    assert!(what.contains("cut short"), "{what}");
    assert!(remedy.contains("get it again"), "{remedy}");
}

#[test]
fn a_file_that_is_not_there_is_to_be_looked_for() {
    let (what, remedy) = told_about(&fixture("no-such.zip"));
    assert!(what.contains("could not be opened"), "{what}");
    assert!(remedy.contains("where it should be"), "{remedy}");
}

/// 0020 item 1: an open that finds its document brings it forward and, if it could not be read,
/// reads it again. If it could, it does not (`opening_twice_opens_once` in the store's tests).
#[test]
fn an_archive_that_was_put_right_opens_when_it_is_opened_again() {
    let file = TemporaryFile::holding("a.zip", b"not yet");
    let mut session = in_utc();
    let document = session.open(&file.0);
    session.failure(document, &file.0);

    // Still as it was: said again, and the document is the same.
    assert_eq!(session.open(&file.0), document);
    session.failure(document, &file.0);

    std::fs::copy(fixture("plain.zip"), &file.0).unwrap();
    assert_eq!(session.open(&file.0), document);
    assert_eq!(session.rows(document).len(), 3);
    // The attempts that came to nothing are forgotten.
    let jobs = |session: &HeadlessSession| session.store.with(|store| store.view().jobs().map(|(job, _)| job).collect::<Vec<_>>());
    let [listing] = jobs(&session)[..] else { panic!("{:?}", jobs(&session)) };
    assert_eq!(session.open(&file.0), document);
    assert_eq!(jobs(&session), [listing], "it was read");
}

// ---- an archive that leads to several contents (0024 item 3) -----------------------

/// From the refusal, past it, to the rows; and nothing of that is remembered.
#[test]
fn an_archive_with_two_contents_opens_when_somebody_says_so_and_asks_again_the_next_time() {
    let path = fixture("two-ends.zip");
    let mut session = in_utc();
    let whole = session.open(&fixture("plain.zip"));
    let disputed = session.open(&path);
    let failure = session.failure(disputed, &path);
    assert_eq!(failure.way_past, Some(JobFailureWayPast::OpenPreferredReading));
    for said in [Some(failure.what.as_str()), failure.remedy.as_deref()].into_iter().flatten() {
        assert!(!said.contains("rust-zip") && !said.contains("offset"), "{said}");
    }

    let is_offered = |session: &HeadlessSession| {
        let offered = |store: &diogenes_store::Store, document| store.view().is_available(ArchiverAction::OpenAnyway.id(), document);
        session.store.with(|store| [Some(whole), Some(disputed), None].map(|document| offered(store, document)))
    };
    let in_doubt = |session: &HeadlessSession| session.store.with(|store| [whole, disputed].map(|document| store.view().contents_doubt(document)));
    assert_eq!((is_offered(&session), in_doubt(&session)), ([false, true, false], [None, None]), "each window by its own archive");

    let anyway = Intent::ActionInvoked { action: ArchiverAction::OpenAnyway.id(), context: ActionContext::of_document(disputed) };
    session.store.dispatch(anyway.clone());
    session.wait_for(disputed);
    assert!(matches!(session.ending(disputed), StoreJobEnding::Completed { .. }));
    let overtaken = |store: &diogenes_store::Store| store.view().jobs().map(|(job, _)| store.view().is_overtaken_listing(job)).collect::<Vec<_>>();
    assert_eq!(session.store.with(overtaken), [false, false], "why it was refused is no longer to be told");
    assert!(!session.rows(disputed).is_empty());
    assert_eq!((is_offered(&session), in_doubt(&session)), ([false; 3], [None, Some(ContentsDoubt::DescribedInMoreThanOneWay)]));

    // Closed and opened anew.
    session.store.dispatch(Intent::CloseRequested { documents: vec![disputed] });
    let again = session.open(&path);
    session.failure(again, &path);
}

/// 0031: what the button promises, for each disputed archive of the corpus. It is there exactly
/// if something opens, and then it ends in a listing and never in a second refusal; and the
/// page that has none does not speak of it.
#[test]
fn open_anyway_is_offered_for_what_opens_and_opens_it() {
    let fixtures = [
        ("two-ends", Some(1)),
        ("two-ends-one-split", Some(1)),
        ("two-ends-last-piled-up", Some(3)),
        ("two-ends-both-piled-up", None),
        ("two-directories", Some(1)),
        ("length-of-the-last-record", Some(2)),
        ("zip64-and-old-directory", Some(2)),
        ("cut-comment-after-another-end", Some(1)),
    ];
    for (name, entries) in fixtures {
        let path = fixture(&format!("{name}.zip"));
        let mut session = in_utc();
        let document = session.open(&path);
        let failure = session.failure(document, &path);
        assert!(failure.what.contains("in more than one way"), "{name}: {failure:?}");
        let is_offered = session.store.with(|store| store.view().is_available(ArchiverAction::OpenAnyway.id(), Some(document)));
        let speaks_of_it = failure.remedy.as_deref().unwrap_or_default().contains("anyway");
        assert_eq!((failure.way_past.is_some(), is_offered, speaks_of_it), (entries.is_some(), entries.is_some(), entries.is_some()), "{name}: {failure:?}");

        let Some(entries) = entries else { continue };
        session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::OpenAnyway.id(), context: ActionContext::of_document(document) });
        session.wait_for(document);
        assert!(matches!(session.ending(document), StoreJobEnding::Completed { .. }), "{name}: {:?}", session.ending(document));
        let doubt = session.store.with(|store| store.view().contents_doubt(document));
        assert_eq!(doubt, Some(ContentsDoubt::DescribedInMoreThanOneWay), "{name}");
        let listed = session.store.with(|store| store.view().archive_state(document).unwrap().seal.entries);
        assert_eq!(listed, entries, "{name}");
    }
}

/// None of its contents is whole, so to open it anyway would be to be refused once more.
#[test]
fn an_archive_with_nothing_whole_to_open_offers_no_way_past() {
    let mut bytes = std::fs::read(fixture("two-directories.zip")).unwrap();
    let records: Vec<usize> = bytes.windows(4).enumerate().filter(|(_, four)| four == b"PK\x01\x02").map(|(at, _)| at).collect();
    // The length of the name: every record now reaches past the end.
    records.into_iter().for_each(|at| bytes[at + 29] = 0xff);
    let damaged = TemporaryFile::holding("nothing-whole.zip", &bytes);
    let mut session = in_utc();
    let document = session.open(&damaged.0);
    let failure = session.failure(document, &damaged.0);
    assert!(failure.what.contains("in more than one way"), "{}", failure.what);
    assert!(!failure.remedy.unwrap().contains("anyway"));
    assert_eq!(failure.way_past, None);
    assert!(!session.store.with(|store| store.view().is_available(ArchiverAction::OpenAnyway.id(), Some(document))));
}

#[test]
fn an_archive_with_a_false_statement_opens_at_once_and_is_in_doubt() {
    for (name, is_in_doubt) in [("count-too-small.zip", true), ("plain.zip", false), ("dup.zip", false), ("prepended.zip", false)] {
        let mut session = in_utc();
        let document = session.open(&fixture(name));
        assert!(matches!(session.ending(document), StoreJobEnding::Completed { .. }), "{name}");
        assert_eq!(session.store.with(|store| store.view().contents_doubt(document)), is_in_doubt.then_some(ContentsDoubt::DescribedInMoreThanOneWay), "{name}");
    }
}

/// 0037 item 4.2: what is wrong with the entries' own headers is found out over a list that is
/// there already, by the job that made it.
#[test]
fn an_archive_whose_headers_tell_another_story_comes_into_doubt_when_that_is_found_out() {
    for (name, is_in_doubt) in [("cdlh.zip", true), ("headers-longer-than-file.zip", true), ("own-headers-disagree.zip", false), ("plain.zip", false)] {
        let mut session = in_utc();
        let document = session.open(&fixture(name));
        assert!(matches!(session.ending(document), StoreJobEnding::Completed { .. }), "{name}");
        let is_compared = |store: &diogenes_store::Store| !matches!(store.view().own_headers(document), Some(ArchiveOwnHeaders::Compared { end: OwnHeaderComparisonEnd::Underway, .. }));
        assert!(session.run_until(PATIENCE, |store, _| is_compared(store)), "{name}");
        assert_eq!(session.store.with(|store| store.view().contents_doubt(document)), is_in_doubt.then_some(ContentsDoubt::DescribedInMoreThanOneWay), "{name}");
    }
}

/// Closing the window on a disk that does not answer: the cancel goes all the way to
/// the job, and nothing that belongs to the store waits for it.
#[cfg(unix)]
#[test]
fn closing_an_archive_reaches_a_job_that_is_stuck() {
    // Opening a FIFO blocks until somebody writes to it.
    let fifo = TemporaryFile::holding("stuck.zip", b"");
    std::fs::remove_file(&fifo.0).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(&fifo.0).status().unwrap().success());

    let mut session = in_utc();
    let location = DocumentLocation::File(fifo.0.clone());
    session.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
    let document = session.store.with(|store| store.view().document_at(&location)).unwrap();
    session.store.dispatch(Intent::CloseRequested { documents: vec![document] });
    assert_eq!(session.store.with(|store| store.view().documents().count()), 0, "at once");

    assert!(session.run_until(PATIENCE, |store, _| listing_of(store, document).unwrap().ending.is_some()));
    assert_eq!(session.ending(document), StoreJobEnding::Cancelled { left_behind: None });
    // Lets the job's thread go.
    drop(std::fs::OpenOptions::new().read(true).write(true).open(&fifo.0).unwrap());
}

// ---- what a caller can decide ---------------------------------------------------

#[test]
fn a_rule_of_the_users_outranks_the_shipped_one_and_every_rule_gives_its_reason() {
    let shipped = ArchiverBackendRules::default();
    assert!(shipped.rules.iter().all(|rule| !rule.because.is_empty() && rule.origin == BackendRuleOrigin::ShippedDefault));
    let governed_by = |session: &HeadlessSession, document| {
        session.store.with(|store| store.view().archive_state(document).unwrap().resolution.governed_by.unwrap())
    };

    let mut session = in_utc();
    let document = session.open(&fixture("plain.zip"));
    assert_eq!(governed_by(&session, document), shipped.rules[0], "the rule for zips, although the other fits too");

    let mut mine = shipped.rules[1].clone();
    (mine.origin, mine.because) = (BackendRuleOrigin::UserSetting, "I say so".to_owned());
    let mut session = HeadlessSession::start(|composition| composition.backends.rules.push(mine.clone()));
    let document = session.open(&fixture("plain.zip"));
    assert_eq!(governed_by(&session, document), mine);
}

#[test]
fn an_exclusion_reaches_the_job_and_the_person() {
    let mut session = HeadlessSession::start(|composition| {
        composition.backends.exclusions.push(BackendExclusion {
            candidate: BackendCandidate::Backend(BackendId("rust-zip".to_owned())),
            scope: BackendRuleScope::default(),
            because: "the test forbids it".to_owned(),
            origin: BackendExclusionOrigin::Distribution,
        });
    });
    let path = fixture("plain.zip");
    let document = session.open(&path);
    assert!(session.failure(document, &path).what.contains("the test forbids it"));
}

/// Unless a caller says otherwise it is this machine's, which no fixture can show: it may be UTC.
#[test]
fn the_shipped_presentation_reads_this_machines_clock() {
    let clock = format!("{:?}", archiver_core::archiver_presentation().wall_clock);
    assert!(clock.starts_with("LocalWallClock"), "{clock}");
}

/// Of `plain.zip` the times are instants; `dup.zip` has what a clock on a wall showed.
#[test]
fn a_time_without_a_zone_is_read_in_this_machines() {
    let two_hours_east = LocalWallClock::in_zone(TimeZone::fixed(Offset::constant(2)));
    let mut session = HeadlessSession::start(|composition| composition.presentation.wall_clock = Arc::new(two_hours_east));
    for (name, seconds) in [("plain.zip", 1_798_202_096), ("dup.zip", 1_798_202_096 - 2 * 3600)] {
        let document = session.open(&fixture(name));
        let times: Vec<_> = session.rows(document).into_iter().map(|row| row.modified.unwrap().seconds).collect();
        assert!(times.iter().all(|time| *time == seconds), "{name}: {times:?}");
    }
}
