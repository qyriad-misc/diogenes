//! Facts: whose they are, when they are worked out again, and what is kept of an answer (0025 item 5).

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use common::window::{FACTS, children, records};
use common::{PLATFORM, file, open};
use diogenes_job_proto::JobEvent;
use diogenes_store::job::{JobId, JobPromptRoute};
use diogenes_store::testing::{
    ACTION_RESET_NAME, COLLECTION, COLUMN_SIZE, CountingWaker, OPERATION_OPEN, RecordingApplication, RecordingSettingStorage, RecordingSink, SYNTHETIC_APP, entry_records, job_has_compared, job_has_listed,
};
use diogenes_store::{
    ActionContext, AppState, CellValue, DerivationWorkers, DocumentFileEvent, DocumentId, Effect, EffectExecutor, EntryArrangement, EntryPresentation, FactBasis, FactSubject, FilterSpec, Intent, Message, PromptAnswer,
    PublishedListing, RequestOrigin, SelectionEdit, SnapshotRow, Store, StoreDiagnostic, StoreFactSource, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning, StoreView,
    StoredCellValue,
};
use diogenes_ui_model::{
    AppDefinition, BrowserSceneDeclaration, CellValueType, DetailPart, FactDeclaration, FactId, FactSheetDeclaration, FactSheetId, FactSheetSceneDeclaration, PartId, Platform, PlatformSet,
    SceneDeclaration, SceneId,
};

const PANE: PartId = PartId("details");
const PROPERTIES: PartId = PartId("properties");
const SHEET: FactSheetId = FactSheetId("what-is-known");
const ABOUT: FactId = FactId("about");
const ENTRIES: FactId = FactId("entries");
const SIZE: FactId = FactId("size");

static DEFINITION: AppDefinition = AppDefinition {
    fact_sheets: &[FactSheetDeclaration {
        facts: &[
            FactDeclaration::new(ABOUT),
            FactDeclaration { value: CellValueType::Count, ..FactDeclaration::new(ENTRIES) },
            FactDeclaration { value: CellValueType::ByteCount, ..FactDeclaration::new(SIZE) },
        ],
        ..FactSheetDeclaration::new(SHEET)
    }],
    scenes: &[
        SceneDeclaration::Browser(BrowserSceneDeclaration {
            detail: Some(DetailPart { facts: SHEET, ..DetailPart::of_the_selection(PANE) }),
            ..BrowserSceneDeclaration::new(SceneId("browser"))
        }),
        SceneDeclaration::FactSheet(FactSheetSceneDeclaration {
            detail: DetailPart { facts: SHEET, ..DetailPart::new(PROPERTIES) },
            ..FactSheetSceneDeclaration::new(SceneId("properties"))
        }),
        SceneDeclaration::FactSheet(FactSheetSceneDeclaration {
            detail: DetailPart { facts: SHEET, ..DetailPart::new(PartId("elsewhere")) },
            offered_on: PlatformSet::of(&[Platform::Macos]),
            ..FactSheetSceneDeclaration::new(SceneId("of-another-platform"))
        }),
    ],
    ..SYNTHETIC_APP
};

/// Says whose facts were wanted, and adds up what is in them by going through every one. Stands still
/// where it is told to.
#[derive(Debug, Default)]
struct Source {
    asked: AtomicUsize,
    given_up: AtomicUsize,
    gate: (Mutex<bool>, Condvar),
    is_shut_for_a_sum: AtomicBool,
    panics: AtomicBool,
    also: Mutex<Vec<(FactId, StoredCellValue)>>,
}

impl Source {
    fn open_the_gate(&self) {
        *self.gate.0.lock().unwrap() = true;
        self.gate.1.notify_all();
    }
}

impl StoreFactSource for Source {
    fn facts(&self, sheet: FactSheetId, basis: &FactBasis, cancelled: &AtomicBool) -> Vec<(FactId, StoredCellValue)> {
        assert_eq!(sheet, SHEET);
        self.asked.fetch_add(1, Ordering::SeqCst);
        assert!(!self.panics.load(Ordering::SeqCst), "(expected by this test) no facts today");
        let about = match &basis.subject {
            FactSubject::Document => format!("{:?}, {:?}, {}", basis.publication.location, basis.publication.listing, basis.publication.session.is_some()),
            FactSubject::Entry(entry) => format!("{:?}", basis.publication.browser.kind(*entry)),
            FactSubject::Entries { summary, .. } => format!("{} rows", summary.rows),
        };
        if self.is_shut_for_a_sum.load(Ordering::SeqCst) && matches!(basis.subject, FactSubject::Entries { .. }) {
            let open = self.gate.0.lock().unwrap();
            drop(self.gate.1.wait_while(open, |open| !*open).unwrap());
        }
        let (mut entries, mut size) = (0, 0);
        let went_through = basis.visit(cancelled, |entry| {
            entries += 1;
            if let CellValue::ByteCount(bytes) = basis.publication.browser.cell(entry, COLUMN_SIZE) {
                size += bytes;
            }
        });
        if went_through.is_err() {
            self.given_up.fetch_add(1, Ordering::SeqCst);
        }
        let also = self.also.lock().unwrap().clone();
        [(ABOUT, StoredCellValue::Text(about)), (ENTRIES, StoredCellValue::Count(entries)), (SIZE, StoredCellValue::ByteCount(size))].into_iter().chain(also).collect()
    }
}

#[derive(Debug, Clone)]
struct Executor(Rc<RefCell<DerivationWorkers>>, Rc<RefCell<Vec<JobId>>>);

impl EffectExecutor for Executor {
    fn execute(&mut self, effect: Effect, _: StoreView<'_>) {
        match effect {
            Effect::Derive(request) => self.0.borrow_mut().submit(request),
            Effect::DeriveFacts(request) => self.0.borrow_mut().derive_facts(request),
            Effect::StartJob(request) => self.1.borrow_mut().push(request.id),
            // Of one document, which nothing is compared with.
            Effect::CommandJob { .. } | Effect::FindPlaces { .. } => {}
        }
    }
}

#[derive(Debug)]
struct Pane {
    store: StoreHandle,
    source: Arc<Source>,
    executor: Executor,
    document: DocumentId,
    job: JobId,
    sink: RecordingSink,
}

impl Pane {
    /// Everything that is listed is there already.
    fn new(paths: Vec<diogenes_archive_model::EntryRecord>) -> Self {
        let tuning = StoreTuning { listing_cadence: Duration::ZERO, ..Default::default() };
        let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
        let source = Arc::new(Source::default());
        let presentation = EntryPresentation { arrangement: EntryArrangement::InFolders, ..EntryPresentation::new(FACTS) };
        let workers = DerivationWorkers::new(&DEFINITION, presentation, source.clone(), inbox.clone(), &tuning);
        let executor = Executor(Rc::new(RefCell::new(workers)), Rc::default());
        let again = common::list_job(Some(common::Bench::new(RecordingApplication::default()).open("/a.zip")), JobPromptRoute::Interactive);
        let application = RecordingApplication { lists_for: Some(OPERATION_OPEN), jobs_on_perform: std::iter::repeat_n(again, 6).collect(), ..Default::default() };
        let state = AppState { store: StoreState::new(&DEFINITION, PLATFORM, StoreInstanceNonce(1)), application };
        let store = StoreHandle::new(Store::new(state, Box::new(executor.clone()), Box::new(RecordingSettingStorage::default()), inbox, tuning));
        store.dispatch(open("/a.zip", RequestOrigin::FileManager));
        let document = store.with(|store| store.view().document_at(&file("/a.zip"))).unwrap();
        let job = executor.1.borrow()[0];
        let mut pane = Self { store, source, executor, document, job, sink: RecordingSink::default() };
        let entries = paths.len() as u64;
        pane.store.inbox().post(Message::JobEvent { job, event: JobEvent::Entries(paths) });
        pane.store.inbox().post(job_has_listed(job, entries));
        pane.until("the rows", |view| view.snapshot(document, COLLECTION).unwrap().child_count(None) > 0);
        pane
    }

    fn until(&mut self, what: &str, holds: impl Fn(StoreView<'_>) -> bool) {
        let began = Instant::now();
        loop {
            self.store.run_turn(&mut self.sink);
            if self.store.with(|store| holds(store.view())) {
                return;
            }
            assert!(began.elapsed() < Duration::from_secs(60), "never came: {what}; {:?}; {:?}", self.facts(PANE), self.diagnostics());
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Long enough for a thread to say something that it should not.
    fn wait_a_little(&mut self) {
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(1));
            self.store.run_turn(&mut self.sink);
        }
    }

    /// The application has it listed once more.
    fn read_again(&mut self) {
        self.store.dispatch(Intent::ActionInvoked { action: ACTION_RESET_NAME, context: ActionContext::of_document(self.document) });
        let (prompt, _) = self.store.with(|store| store.view().prompts().next().map(|(prompt, asked)| (prompt, asked.clone()))).unwrap();
        self.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
        self.job = *self.executor.1.borrow().last().unwrap();
    }

    fn watch(&self, part: PartId, watched: bool) {
        self.store.dispatch(Intent::FactsWatched { document: self.document, part, watched });
    }

    fn select(&self, rows: std::ops::Range<u32>) {
        let generation = self.store.with(|store| store.view().snapshot(self.document, COLLECTION).unwrap().generation());
        let rows = [SnapshotRow::new(rows.start)..SnapshotRow::new(rows.end)].into_iter().collect();
        self.store.dispatch(Intent::SelectionEdited { document: self.document, collection: COLLECTION, generation, edit: SelectionEdit::ReplaceAll([(None, rows)].into()) });
    }

    fn facts(&self, part: PartId) -> Option<Vec<(FactId, StoredCellValue)>> {
        self.store.with(|store| store.view().facts(self.document, part).map(<[_]>::to_vec))
    }

    fn until_about(&mut self, part: PartId, about: &str) {
        let document = self.document;
        let is_so = |view: StoreView<'_>| view.facts(document, part).is_some_and(|facts| facts.iter().any(|(fact, value)| *fact == ABOUT && *value == StoredCellValue::Text(about.to_owned())));
        self.until(about, is_so);
    }

    fn count(&self, part: PartId) -> StoredCellValue {
        self.facts(part).unwrap().into_iter().find(|(fact, _)| *fact == ENTRIES).unwrap().1
    }

    fn asked(&self) -> usize {
        self.source.asked.load(Ordering::SeqCst)
    }

    fn diagnostics(&self) -> Vec<StoreDiagnostic> {
        self.store.with(|store| store.diagnostics().filter(|said| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).cloned().collect())
    }
}

const PATHS: &[&str] = &["f/a", "f/b", "f/g/c", "x", "y"];

#[test]
fn a_part_shows_the_facts_of_what_it_is_about_while_somebody_looks() {
    let mut pane = Pane::new(records(PATHS));
    pane.wait_a_little();
    assert_eq!((pane.asked(), pane.facts(PANE)), (0, None), "nobody looks");

    // It is about the selection, and nothing is selected.
    pane.watch(PANE, true);
    pane.wait_a_little();
    assert_eq!((pane.asked(), pane.facts(PANE)), (0, None));

    pane.select(1..2);
    pane.until_about(PANE, "Some(File { name: \"x\" })");
    assert_eq!(pane.count(PANE), StoredCellValue::Count(1));
    assert!(pane.sink.turns.iter().any(|turn| turn.facts_changed == [(pane.document, PANE)]));

    // One folder: with all that is in it. Several things: the same, each once.
    pane.select(0..1);
    pane.until_about(PANE, "Some(Directory)");
    assert_eq!(pane.count(PANE), StoredCellValue::Count(5), "f, a, b, g and c");
    pane.select(0..2);
    pane.until_about(PANE, "2 rows");
    assert_eq!(pane.count(PANE), StoredCellValue::Count(6));

    // Nothing again: the old facts are of nothing that is selected.
    pane.sink.turns.clear();
    pane.select(0..0);
    pane.store.run_turn(&mut pane.sink);
    assert_eq!(pane.facts(PANE), None);
    assert_eq!(pane.sink.turns.last().unwrap().facts_changed, [(pane.document, PANE)]);

    // Nobody looks any more.
    pane.select(0..2);
    pane.until_about(PANE, "2 rows");
    pane.watch(PANE, false);
    let asked = pane.asked();
    pane.select(1..2);
    pane.wait_a_little();
    assert_eq!((pane.facts(PANE), pane.asked()), (None, asked));
    assert_eq!(pane.diagnostics(), []);
}

/// Everything that is there is counted for the document, whatever a filter leaves; and of a selection what
/// can be seen, as an extraction takes it.
#[test]
fn a_filter_hides_nothing_of_the_document_and_what_it_hides_of_a_folder_is_not_counted() {
    let mut pane = Pane::new(records(PATHS));
    pane.watch(PROPERTIES, true);
    pane.watch(PANE, true);
    let filter = FilterSpec { text: "c".into(), ignoring_case: false, ..FilterSpec::default() };
    pane.store.dispatch(Intent::FilterEdited { document: pane.document, collection: COLLECTION, filter: filter.clone() });
    let document = pane.document;
    pane.until("the filter", |view| *view.snapshot(document, COLLECTION).unwrap().filter() == filter);
    pane.select(0..1);
    pane.until_about(PANE, "Some(Directory)");
    assert_eq!(pane.count(PANE), StoredCellValue::Count(3), "f, g and c");
    pane.until("the document's", |view| view.facts(document, PROPERTIES).is_some());
    assert_eq!(pane.count(PROPERTIES), StoredCellValue::Count(7), "five that are listed, and two folders");

    // A script asks about one that is hidden, on its own thread, with no pane open.
    let publication = pane.store.inbox().publication(document).unwrap();
    let hidden = pane.store.with(|store| {
        let shown = store.view().snapshot(document, COLLECTION).unwrap();
        diogenes_store::EntryId::new(children(shown, None)[0].get() + 1)
    });
    let source = Arc::clone(&pane.source);
    let answer = std::thread::spawn(move || source.facts(SHEET, &FactBasis { publication, subject: FactSubject::Entry(hidden) }, &AtomicBool::new(false))).join().unwrap();
    assert_eq!(answer[1], (ENTRIES, StoredCellValue::Count(1)));
}

/// Of the document, whatever becomes known of it, and not for every arrow key.
#[test]
fn facts_are_worked_out_again_when_they_could_have_changed_and_only_then() {
    let mut pane = Pane::new(records(PATHS));
    pane.watch(PROPERTIES, true);
    let about = |listing: PublishedListing, path: &str| format!("File({:?}), {:?}, false", diogenes_store::testing::whole_path(path), Some(listing));
    pane.until_about(PROPERTIES, &about(PublishedListing::Complete, "/a.zip"));
    let asked = pane.asked();
    pane.watch(PROPERTIES, true);
    for row in 0..3 {
        pane.select(row..row + 1);
    }
    pane.wait_a_little();
    assert_eq!(pane.asked(), asked, "no selection changes a fact about the archive");

    pane.store.inbox().post(Message::DocumentFile { document: pane.document, event: DocumentFileEvent::MovedTo(diogenes_store::testing::whole_path("/b.zip")) });
    pane.until_about(PROPERTIES, &about(PublishedListing::Complete, "/b.zip"));
    let asked = pane.asked();
    pane.store.inbox().post(job_has_compared(pane.job, 2, []));
    pane.wait_a_little();
    assert_eq!(pane.asked(), asked + 1, "more headers have been compared");

    // And the comparison is none of the selection's.
    pane.watch(PROPERTIES, false);
    pane.watch(PANE, true);
    pane.select(0..2);
    pane.until_about(PANE, "2 rows");
    let asked = pane.asked();
    pane.store.inbox().post(job_has_compared(pane.job, 3, []));
    pane.wait_a_little();
    assert_eq!(pane.asked(), asked);
}

/// It is listed, and nothing else has changed by that: neither the rows, which have failed, nor what was observed.
#[test]
fn facts_are_worked_out_again_when_the_archives_own_file_is_known() {
    let mut pane = Pane::new(records(PATHS));
    pane.watch(PROPERTIES, true);
    pane.read_again();
    pane.store.inbox().post(Message::JobEvent { job: pane.job, event: JobEvent::Entries(records(&["x"])) });
    pane.store.inbox().post(Message::DerivationFailed { document: pane.document, collection: COLLECTION, because: "a test says so".to_owned() });
    pane.until_about(PROPERTIES, &format!("{:?}, {:?}, false", file("/a.zip"), Some(PublishedListing::NotToItsEnd)));
    pane.wait_a_little();
    let asked = pane.asked();
    pane.store.inbox().post(job_has_listed(pane.job, 9));
    pane.wait_a_little();
    assert_eq!(pane.asked(), asked + 1);
}

/// A listing is complete when its job has sent everything, and the rows come later. A publication speaks for
/// what is in it, and is as good as its worst reader: it never says that all is there before it is, also
/// where folders that nobody lists make up the number, and when the archive is read again.
#[test]
fn a_publication_says_complete_only_with_every_entry_in_it() {
    let paths: Vec<String> = (0..3_000).map(|n| format!("{n}/{}/x", n % 7)).collect();
    let paths: Vec<_> = paths.iter().map(String::as_str).collect();
    let is_listed = |publication: &diogenes_store::DocumentPublication| {
        // Where nothing is hidden, whatever is listed is found in the browser.
        common::window::every_entry(&publication.browser).iter().filter(|entry| publication.entries.is_listed(**entry)).count()
    };
    let mut pane = Pane::new(records(&["x"]));
    let mut said_too_early = 0;
    let read = |pane: &mut Pane, paths: &[&str]| {
        let mut said = Vec::new();
        for part in records(paths).chunks(500) {
            pane.store.inbox().post(Message::JobEvent { job: pane.job, event: JobEvent::Entries(part.to_vec()) });
        }
        pane.store.inbox().post(job_has_listed(pane.job, paths.len() as u64));
        let began = Instant::now();
        while said.last() != Some(&Some(PublishedListing::Complete)) {
            assert!(began.elapsed() < Duration::from_secs(60), "it never says so");
            pane.store.run_turn(&mut pane.sink);
            let publication = pane.store.inbox().publication(pane.document).unwrap();
            let is_complete = pane.store.with(|store| matches!(store.view().listing(pane.document), Some(diogenes_store::DocumentListing::Complete)));
            assert_eq!(publication.archive_file.as_ref().map(|file| file.size), is_complete.then_some(1), "from when it is listed, and of no earlier listing");
            if publication.listing == Some(PublishedListing::Complete) {
                assert_eq!(is_listed(&publication), paths.len());
            } else if is_complete {
                assert_eq!(publication.listing, Some(PublishedListing::Underway));
            }
            assert_eq!(pane.store.with(|store| store.view().has_every_row(pane.document)), publication.listing == Some(PublishedListing::Complete));
            said.push(publication.listing);
        }
        said.iter().filter(|said| **said == Some(PublishedListing::Underway)).count()
    };
    for paths in [&paths[..], &["y"], &[], &paths[..10], &[], &[]] {
        pane.read_again();
        said_too_early += read(&mut pane, paths);
    }
    assert!(said_too_early > 0, "the rows were there at once each time, and nothing was seen");
}

/// The arrow keys are held down over sums that take long. Nobody sees one that is no longer so, and what is
/// under way is given up.
#[test]
fn the_latest_wins_and_the_old_stay_until_it_has_come() {
    let mut pane = Pane::new(entry_records(0..100_000));
    let folder = {
        let document = pane.document;
        pane.until("everything", |view| {
            let shown = view.snapshot(document, COLLECTION).unwrap();
            shown.child_count(Some(shown.child_at(None, SnapshotRow::new(0)))) == 100
        });
        pane.store.with(|store| store.view().snapshot(document, COLLECTION).unwrap().child_at(None, SnapshotRow::new(0)))
    };
    let select = |pane: &Pane, rows: u32| {
        let generation = pane.store.with(|store| store.view().snapshot(pane.document, COLLECTION).unwrap().generation());
        let rows = [SnapshotRow::new(0)..SnapshotRow::new(rows)].into_iter().collect();
        pane.store.dispatch(Intent::SelectionEdited { document: pane.document, collection: COLLECTION, generation, edit: SelectionEdit::ReplaceAll([(Some(folder), rows)].into()) });
    };
    pane.watch(PANE, true);
    select(&pane, 2);
    pane.until_about(PANE, "2 rows");

    pane.source.is_shut_for_a_sum.store(true, Ordering::SeqCst);
    let asked = pane.asked();
    select(&pane, 3);
    while pane.asked() == asked {
        std::thread::yield_now();
    }
    for rows in 4..50 {
        select(&pane, rows);
    }
    pane.wait_a_little();
    pane.until_about(PANE, "2 rows");
    pane.sink.turns.clear();
    pane.source.open_the_gate();
    pane.until_about(PANE, "49 rows");
    assert_eq!((pane.asked(), pane.source.given_up.load(Ordering::SeqCst)), (asked + 2, 1), "the third, which was given up, and the last");
    assert_eq!(pane.sink.turns.iter().map(|turn| turn.facts_changed.len()).sum::<usize>(), 1);
}

/// The answer had been posted when the next question was asked: it was in the inbox, and nothing could
/// take it back.
#[test]
fn an_answer_to_an_older_question_is_dropped_wherever_it_was() {
    let mut pane = Pane::new(records(PATHS));
    pane.watch(PANE, true);
    pane.select(0..2);
    pane.until_about(PANE, "2 rows");
    let (document, shown) = (pane.document, pane.facts(PANE));
    let older = pane.store.inbox().publication(document).unwrap().revision - 1;
    pane.sink.turns.clear();
    for (part, revision) in [(PANE, older), (PROPERTIES, older + 1)] {
        pane.store.inbox().post(Message::FactsDerived { document, part, revision, values: vec![(ENTRIES, StoredCellValue::Count(99))] });
    }
    pane.store.run_turn(&mut pane.sink);
    assert_eq!((pane.facts(PANE), pane.facts(PROPERTIES)), (shown, None), "nor one for a part that nobody looks at");
    assert!(pane.sink.turns.iter().all(|turn| turn.facts_changed.is_empty()));
}

#[test]
fn an_answer_that_is_not_as_declared_is_left_out_and_said() {
    let mut pane = Pane::new(records(PATHS));
    *pane.source.also.lock().unwrap() = vec![(SIZE, StoredCellValue::Count(1)), (FactId("no-such"), StoredCellValue::Count(1)), (ABOUT, StoredCellValue::Absent)];
    pane.watch(PROPERTIES, true);
    let document = pane.document;
    pane.until("the facts", |view| view.facts(document, PROPERTIES).is_some());
    assert_eq!(pane.facts(PROPERTIES).unwrap().len(), 3);
    let said = pane.diagnostics();
    let [StoreDiagnostic::FactsNotDerived { because, .. }] = &said[..] else { panic!("{said:?}") };
    assert!(because.contains("`size` is declared ByteCount"), "{because}");

    for part in ["no-such", "elsewhere"] {
        pane.watch(PartId(part), true);
        assert_eq!(pane.diagnostics().last(), Some(&StoreDiagnostic::NoSuchDetailPart { part: PartId(part) }));
    }
}

#[test]
fn a_source_that_panics_is_heard_of_and_is_asked_again() {
    let mut pane = Pane::new(records(PATHS));
    pane.watch(PANE, true);
    pane.source.panics.store(true, Ordering::SeqCst);
    pane.select(0..1);
    let began = Instant::now();
    while pane.diagnostics().is_empty() && began.elapsed() < Duration::from_secs(60) {
        pane.store.run_turn(&mut pane.sink);
    }
    let said = pane.diagnostics();
    assert!(matches!(&said[..], [StoreDiagnostic::FactsNotDerived { because, .. }] if because.contains("panicked")), "{said:?}");
    pane.source.panics.store(false, Ordering::SeqCst);
    pane.select(1..2);
    pane.until_about(PANE, "Some(File { name: \"x\" })");
}

/// The threads end with what they are for, and hold nothing of a document that has closed.
#[test]
fn a_document_that_closes_while_its_facts_are_worked_out_leaves_nothing_behind() {
    let mut pane = Pane::new(records(PATHS));
    pane.watch(PANE, true);
    pane.source.is_shut_for_a_sum.store(true, Ordering::SeqCst);
    pane.select(0..2);
    while pane.asked() == 0 {
        std::thread::yield_now();
    }
    let snapshot = Arc::downgrade(&pane.store.with(|store| store.view().shared_snapshot(pane.document, COLLECTION)).unwrap());
    pane.sink.turns.clear();
    pane.store.dispatch(Intent::CloseRequested { documents: vec![pane.document] });
    pane.store.run_turn(&mut pane.sink);
    assert_eq!(pane.facts(PANE), None);
    pane.source.open_the_gate();
    let began = Instant::now();
    while snapshot.strong_count() > 0 || Arc::strong_count(&pane.source) > 2 {
        pane.store.run_turn(&mut pane.sink);
        assert!(began.elapsed() < Duration::from_secs(60), "{} have the rows, and {} the source", snapshot.strong_count(), Arc::strong_count(&pane.source));
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(pane.sink.turns.iter().all(|turn| turn.facts_changed.is_empty()));
    assert_eq!(pane.diagnostics(), []);
}

/// By no rule that somebody has to know of.
#[test]
#[should_panic(expected = "was called on the UI thread")]
fn nobody_goes_through_an_archive_on_the_ui_thread() {
    let pane = Pane::new(records(PATHS));
    let publication = pane.store.inbox().publication(pane.document).unwrap();
    let _ = FactBasis { publication, subject: FactSubject::Document }.visit(&AtomicBool::new(false), |_| {});
}
