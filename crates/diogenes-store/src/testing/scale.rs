#![expect(
    clippy::disallowed_methods,
    reason = "a test session: it waits for its other thread and reads `/proc` between the updates, and nothing here is called by `update`"
)]

use std::sync::{Arc, mpsc};
use std::time::Duration;

use diogenes_archive_model::{ArchiveListingSeal, BackendBuildIdentity, BackendId, JobArchiveFingerprint};
use diogenes_job_proto::{JobCommitReport, JobEnd, JobEvent, JobOutcome};
use diogenes_ui_model::{
    ActionEffect, AppDefinition, CellValueType, CollectionDeclaration, CollectionId, ColumnSort, ParamType, Platform, SortDirection,
};

use super::{CountingWaker, RecordingExecutor, RecordingSink, entry_records};
use crate::collection::{CollectionPresenter, EntryFact, EntryListing, EntryPresentation, carried_over};
use crate::job::JobId;
use crate::store::{MeasuredUpdate, MeasuredUpdates, StoreThreadClock, StoreThreadShare, StoreThreadTimes};
use crate::{
    ActionContext, AppState, ApplicationShare, DerivationBasis, DerivationRequest, DocumentId, DocumentLocation, DocumentReach, Effect, Intent, JobWorkEntries,
    JobWorkKind, Message, ParamValue, PromptAnswer, PromptQuestion, RequestOrigin, RowRanges, SelectionEdit, SnapshotGeneration, SnapshotRow,
    SortSpec, Store, StoreApplication, StoreDiagnostic, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning,
};

/// How many entries the scale session lists: 10⁶ (0003 D2.5).
const ENTRIES: u32 = 1_000_000;
/// Of a listing's batch, at most (0008).
const BATCH: u32 = 4096;
/// The session has no clock. A listing of this size takes about a second
/// (`docs/research/listing-job-scale.md`) and sends 245 batches, so this many go by
/// in a cadence.
const BATCHES_IN_A_CADENCE: usize = 60;

/// What a scale session measured. No ruling fixes this shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaleSessionReport {
    /// The slowest `update`, by the name of its input; or that it was the publishing after one.
    pub slowest: &'static str,
    /// How long that took, without `taken_away`.
    pub took: Duration,
    /// How long the machine kept it from running meanwhile.
    pub taken_away: Duration,
    /// How much of that was the application's.
    pub application: ApplicationShare,
    /// How many there were.
    pub updates: u64,
    /// How many of them went over the budget by the clock on the wall and not by their
    /// own doing.
    pub excused: usize,
    /// Whether this system could say what the machine took away. If not, all of the time
    /// counted, and an input only if it mostly took too long.
    pub knows_what_is_taken_away: bool,
    /// What the listing's table occupies, in bytes for each entry.
    pub table_bytes_per_entry: usize,
    /// What one snapshot of it does, beside the table.
    pub snapshot_bytes_per_entry: usize,
}

/// The required scale test (0003 D2.5; 0011 D8.4): a scripted session over a
/// document of 10⁶ entries, which fails if any `update` goes over
/// `tuning.update_budget`, the application's share included.
///
/// The script: open; a listing, with the selection changed while it runs; its end;
/// select all, and sort both ways; sort by every sortable column, both ways, with
/// half the rows selected in a thousand ranges; change a large selection while a sort is under way;
/// invoke every action that performs something, and answer what it asks; close.
/// Filtering joins it with roadmap package M3.A.
///
/// # What counts against the budget
///
/// All the time an `update` takes, and by itself the time the store then takes to publish what
/// changed, in which it lets go of the last snapshot. What an executor does with the effects is
/// the application's and is not measured, nor is a sink. Of all that time everything counts, **but for the time in which its thread was ready to
/// run and the machine did not let it**. That is no property of the code: a shared machine
/// takes it from any line there is, a tick (4 ms) at a time. It is made up of
///
/// - time in line for a processor, which Linux says for each thread
///   (`/proc/thread-self/schedstat`);
/// - if the thread never once stopped to wait, whatever else it did not run in: a
///   hypervisor had the processor. A thread that waits for anything gives up its processor
///   to do so, and Linux counts that.
///
/// Time spent *waiting* counts in full: for a lock, a disk, another thread. So do not
/// simplify this to processor time, which leaves that out. The first overrun this test
/// found on a hosted runner was 4 ms of waiting for a lock and 0.08 ms of processor time.
/// Nor try again until it passes: that wait came and went with the timing.
///
/// Where the system does not say these things, or says them late (`knows_what_is_taken_away` in
/// the report: off Linux), all of the time counts, and an `update` is over budget only if **more
/// than half of those with the same input** are. That finds what is slow because of what it
/// does, which is slow every time, and not a wait that comes and goes: hosted macOS runners
/// take a thread's processor away for up to 50 ms, and nothing tells that from a lock.
///
/// # Who allocates
///
/// The records and the derivations are made on another thread, as job hosts and
/// [`DerivationWorkers`](crate::DerivationWorkers) make them in the app, while this one
/// waits, so that they do not compete with what is measured. They must not be made on
/// this one: a snapshot's memory goes back to the allocator arena it came from, and if that
/// is the store's own, `update` waits in `malloc` while it is given back
/// (`docs/research/store-collections-at-scale.md`). Put the test in a test binary of its
/// own, so that no other test competes either.
///
/// `diogenes-store` runs it with a [`RecordingApplication`](super::RecordingApplication),
/// `archiver-core` with its own application, both in a plain `cargo test`. The
/// store runs as [`Platform::Gnome`]; the application must start a `List` job for a
/// document that is created.
///
/// # Panics
///
/// If an `update` is over budget, with every one that was. Also if the application
/// starts no listing, and if the definition's first collection has a column of a
/// type that no archive entry can fill (a count).
pub fn run_scale_session<A: StoreApplication>(definition: &'static AppDefinition, application: A, tuning: StoreTuning) -> ScaleSessionReport {
    let budget = tuning.update_budget;
    let mut session = Session::new(definition, application, tuning);

    session.open_and_list();
    let bytes = session.bytes_per_entry();
    session.sort_every_way();
    session.edit_during_a_sort();
    session.invoke_every_action();
    session.dispatch(Intent::CloseRequested { documents: vec![session.document] });
    session.settle();

    session.store.with(|store| {
        let measured = store.measured();
        let (slowest, excused) = none_over_budget(measured, budget, &format!("{ENTRIES} entries"), session.knows_what_is_taken_away);
        ScaleSessionReport {
            slowest: slowest.input,
            took: slowest.its_own(),
            taken_away: slowest.taken_away,
            application: slowest.application,
            updates: measured.updates,
            excused,
            knows_what_is_taken_away: session.knows_what_is_taken_away,
            table_bytes_per_entry: bytes.0,
            snapshot_bytes_per_entry: bytes.1,
        }
    })
}

/// The slowest, and how many went over the budget by the clock on the wall alone.
///
/// # Panics
///
/// If any went over by its own doing, with every one that did.
fn none_over_budget(measured: &MeasuredUpdates, budget: Duration, with: &str, knows_what_is_taken_away: bool) -> (MeasuredUpdate, usize) {
    let is_mostly_over = |input| {
        let over = measured.over_budget.iter().filter(|update| update.input == input).count();
        2 * over > measured.of_each.get(input).copied().unwrap_or_default()
    };
    let (over, excused): (Vec<_>, Vec<_>) =
        measured.over_budget.iter().partition(|update| update.its_own() > budget && (knows_what_is_taken_away || is_mostly_over(update.input)));
    let over: Vec<_> = over
        .into_iter()
        .map(|&MeasuredUpdate { input, took, taken_away, waits, application }| {
            let said = StoreDiagnostic::UpdateOverBudget { input, took, application, budget };
            format!("{said} (for {taken_away:?} of it the machine ran something else, which is not counted; it stopped {waits} times to wait for something, such as a lock)")
        })
        .collect();
    assert!(over.is_empty(), "over the budget of {budget:?} with {with}:\n{}", over.join("\n"));
    (measured.slowest.unwrap_or_else(|| unreachable!("a session has updates")), excused.len())
}

/// What a session of many documents measured. No ruling fixes this shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManyDocumentsReport {
    /// How long the slowest `update` took, without what the machine took away.
    pub took: Duration,
    /// How much of that was the application's.
    pub application: ApplicationShare,
    /// How many there were, those that opened the documents included.
    pub updates: u64,
    /// As in [`ScaleSessionReport::excused`].
    pub excused: usize,
    /// As in [`ScaleSessionReport::knows_what_is_taken_away`].
    pub knows_what_is_taken_away: bool,
}

/// Opens `documents` documents, one input each, and then dispatches `inputs` more that are about
/// the first of them (0025 item 2, "Cost"). What is measured is what every input costs because
/// all the documents are restated, so what `application` derives is the point.
///
/// What counts against the budget is what counts in [`run_scale_session`]. Put the test in a test
/// binary of its own.
///
/// # Panics
///
/// If an `update` is over budget, with every one that was.
pub fn run_many_documents_session<A: StoreApplication>(
    definition: &'static AppDefinition,
    application: A,
    tuning: StoreTuning,
    documents: usize,
    inputs: usize,
) -> ManyDocumentsReport {
    let budget = tuning.update_budget;
    let (store, knows_what_is_taken_away) = store_that_is_measured(definition, application, tuning, RecordingExecutor::default());

    for document in 0..documents {
        let locations = vec![DocumentLocation::File(format!("/{document}.zip").into())];
        store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
    }
    let first = store.with(|store| {
        assert_eq!(store.view().documents().count(), documents, "the application's policy shows what is opened");
        store.view().documents().next()
    });
    let document = first.expect("a session of many documents has one");
    for input in 0..inputs {
        // The least there is to do, so that what is measured is the rest.
        let reach = if input % 2 == 0 { DocumentReach::SingleFileGrant } else { DocumentReach::FolderReachable };
        store.inbox().post(Message::DocumentReach { document, reach });
        store.run_turn(&mut RecordingSink::default());
    }

    many_documents_report(&store, budget, &format!("{documents} documents"), knows_what_is_taken_away)
}

/// Opens `files` files in one gesture, which is one `update` (0021 item 3.1), and closes them
/// in another. The report has the slower of the two, or the publishing after one.
///
/// It cannot be promised that this stays in a budget: a gesture that is long enough does not.
/// What can be is that each file costs the same however many there are, which
/// [`assert_one_gesture_costs_the_same_for_each_file`] holds.
///
/// What counts is what counts in [`run_scale_session`]. Put the test in a test binary of its own.
///
/// # Panics
///
/// If anything is over `tuning.update_budget`, with all that was.
pub fn run_one_gesture_session<A: StoreApplication>(definition: &'static AppDefinition, application: A, tuning: StoreTuning, files: usize) -> ManyDocumentsReport {
    let budget = tuning.update_budget;
    let (store, knows_what_is_taken_away) = store_that_is_measured(definition, application, tuning, RecordingExecutor::default());

    let locations = (0..files).map(|file| DocumentLocation::File(format!("/home/somebody/Downloads/{file}.zip").into())).collect();
    store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
    let documents: Vec<_> = store.with(|store| store.view().documents().collect());
    assert_eq!(documents.len(), files, "the application's policy shows what is opened");
    store.dispatch(Intent::CloseRequested { documents });

    many_documents_report(&store, budget, &format!("{files} files in one gesture"), knows_what_is_taken_away)
}

/// That nothing which is done for each file of a gesture goes through all of them, in the store or
/// in the application: with sixteen times the files, one costs less than four times as much. If
/// something does, it is some ten times. Prints what it measured, and the number of files
/// that a gesture may have in `UPDATE_BUDGET` where the test was run.
///
/// # Panics
///
/// If that is not so.
pub fn assert_one_gesture_costs_the_same_for_each_file<A: StoreApplication>(definition: &'static AppDefinition, application: impl Fn() -> A) {
    const FEW: u32 = 500;
    let unbounded = StoreTuning { update_budget: Duration::MAX, ..Default::default() };
    // The quickest of some: whatever else the machine does only ever adds to one.
    let for_each_of = |files: u32| {
        let runs = (0..5).map(|_| run_one_gesture_session(definition, application(), unbounded.clone(), files as usize).took);
        runs.min().unwrap_or_default() / files
    };
    let (of_few, of_many) = (for_each_of(FEW), for_each_of(16 * FEW));
    let fit = StoreTuning::default().update_budget.as_nanos() / of_few.as_nanos().max(1);
    println!("each of {FEW} files in one gesture took {of_few:?}, and each of {} took {of_many:?}; the budget is enough for {fit}", 16 * FEW);
    assert!(of_many < 4 * of_few, "each of {FEW} files took {of_few:?} and each of {} took {of_many:?}: something goes through all of them for each", 16 * FEW);
}

fn many_documents_report(store: &StoreHandle, budget: Duration, with: &str, knows_what_is_taken_away: bool) -> ManyDocumentsReport {
    store.with(|store| {
        let measured = store.measured();
        let (slowest, excused) = none_over_budget(measured, budget, with, knows_what_is_taken_away);
        ManyDocumentsReport { took: slowest.its_own(), application: slowest.application, updates: measured.updates, excused, knows_what_is_taken_away }
    })
}

/// Whether this system says what the machine takes away comes with it.
fn store_that_is_measured<A: StoreApplication>(
    definition: &'static AppDefinition,
    application: A,
    tuning: StoreTuning,
    effects: RecordingExecutor,
) -> (StoreHandle, bool) {
    let tuning = StoreTuning { diagnostics_kept: 100_000, ..tuning };
    let state = AppState { store: StoreState::new(definition, Platform::Gnome, StoreInstanceNonce(0)), application };
    let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
    let mut store = Store::new(state, Box::new(effects), inbox, tuning);
    let knows_what_is_taken_away = the_thread_clock_is_prompt();
    if knows_what_is_taken_away {
        store.measure_what_is_taken_away(StoreThreadClock { start: thread_times, share: thread_share });
    } else {
        store.measure_what_is_taken_away(StoreThreadClock { start: no_thread_times, share: |_, _| StoreThreadShare::default() });
    }
    (StoreHandle::new(store), knows_what_is_taken_away)
}

#[derive(Debug)]
struct Session {
    definition: &'static AppDefinition,
    collection: &'static CollectionDeclaration,
    store: StoreHandle,
    effects: RecordingExecutor,
    document: DocumentId,
    elsewhere: Elsewhere,
    knows_what_is_taken_away: bool,
}

/// What the derivation workers of the app keep between requests.
#[derive(Debug)]
struct Derivations {
    listing: EntryListing,
    presenter: CollectionPresenter,
}

type Errand = Box<dyn FnOnce(&mut Derivations) + Send>;

/// The one other thread, on which everything as large as the document is allocated.
#[derive(Debug)]
struct Elsewhere(mpsc::Sender<Errand>);

impl Elsewhere {
    fn new(mut derivations: Derivations) -> Self {
        let (errands, received) = mpsc::channel::<Errand>();
        let work = move || {
            while let Ok(errand) = received.recv() {
                errand(&mut derivations);
            }
        };
        std::thread::Builder::new().name("scale-derivations".to_owned()).spawn(work).expect("a thread can be had");
        Self(errands)
    }

    /// Does it there, and waits for it.
    fn run<R: Send + 'static>(&self, errand: impl FnOnce(&mut Derivations) -> R + Send + 'static) -> R {
        let (answer, answered) = mpsc::channel();
        let errand = move |derivations: &mut Derivations| drop(answer.send(errand(derivations)));
        self.0.send(Box::new(errand)).expect("the derivation thread has panicked, see above");
        answered.recv().expect("the derivation thread has panicked, see above")
    }
}

/// The first two numbers of `schedstat` are the nanoseconds a thread has run and has been
/// "waiting on a runqueue" (<https://docs.kernel.org/scheduler/sched-stats.html>).
/// Nothing if this is not Linux.
fn read_thread_times() -> Option<StoreThreadTimes> {
    let times = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    let mut times = times.split_ascii_whitespace().map_while(|number| number.parse().ok()).map(Duration::from_nanos);
    let status = std::fs::read_to_string("/proc/thread-self/status").ok()?;
    let waits = status.lines().find_map(|line| line.strip_prefix("voluntary_ctxt_switches:"))?.trim().parse().ok()?;
    Some(StoreThreadTimes { ran: times.next()?, queued: times.next()?, waits })
}

/// Linux adds to the time a thread has run at its next tick, up to 4 ms late. Offering the
/// processor to others makes it do so now.
fn thread_times() -> StoreThreadTimes {
    std::thread::yield_now();
    read_thread_times().unwrap_or_else(no_thread_times)
}

/// Where the system says nothing.
fn no_thread_times() -> StoreThreadTimes {
    StoreThreadTimes { ran: Duration::ZERO, queued: Duration::ZERO, waits: 0 }
}

fn thread_share(before: StoreThreadTimes, took: Duration) -> StoreThreadShare {
    // Before the yield, which may well have to stand in line or count as a wait.
    let Some(StoreThreadTimes { queued, waits, .. }) = read_thread_times() else { return StoreThreadShare::default() };
    let waits = waits.saturating_sub(before.waits);
    let taken_away = if waits == 0 { took.saturating_sub(thread_times().ran.saturating_sub(before.ran)) } else { queued.saturating_sub(before.queued) };
    StoreThreadShare { taken_away, waits }
}

/// Does a thread that works for a fifth of a millisecond see that it has? A clock that is
/// late would excuse work that was done.
fn the_thread_clock_is_prompt() -> bool {
    const WORK: Duration = Duration::from_micros(200);
    let prompt = |_: &i32| {
        let (before, began) = (thread_times(), std::time::Instant::now());
        while began.elapsed() < WORK {}
        thread_times().ran.saturating_sub(before.ran) >= WORK / 2
    };
    // Some of them may be interrupted.
    (0..20).filter(prompt).count() >= 10
}

impl Session {
    fn new<A: StoreApplication>(definition: &'static AppDefinition, application: A, tuning: StoreTuning) -> Self {
        let collection = definition.collections.first().expect("a scale session needs a definition with a collection");
        let presentation = EntryPresentation::new(collection.columns.iter().filter_map(|column| {
            let fact = match column.value {
                CellValueType::Text => EntryFact::Name,
                CellValueType::ByteCount => EntryFact::Size,
                CellValueType::Timestamp => EntryFact::Modified,
                CellValueType::Kind => EntryFact::Kind,
                CellValueType::Ratio => EntryFact::PackedRatio,
                CellValueType::Flag => EntryFact::Encrypted,
                CellValueType::Count => return None,
            };
            Some((column.id, fact))
        }));
        presentation.assert_covers(collection);

        let effects = RecordingExecutor::default();
        let (store, knows_what_is_taken_away) = store_that_is_measured(definition, application, tuning, effects.clone());

        // Once, so that the first of what is measured is not alone of its kind, with what only
        // the first ever costs: its code and its memory come from the system then.
        let before = DocumentLocation::File("/before.zip".into());
        store.dispatch(Intent::OpenRequested { locations: vec![before.clone()], origin: RequestOrigin::FileManager, beside: None });
        let before = store.with(|store| store.view().document_at(&before)).expect("the application's policy shows what is opened");
        store.dispatch(Intent::CloseRequested { documents: vec![before] });
        effects.take();

        let location = DocumentLocation::File("/scale.zip".into());
        store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
        let document = store.with(|store| store.view().document_at(&location)).expect("the application's policy shows what is opened");
        let presenter = CollectionPresenter::new(Arc::clone(&presentation.collation));
        let elsewhere = Elsewhere::new(Derivations { listing: EntryListing::new(collection, presentation), presenter });
        Self { definition, collection, store, effects, document, elsewhere, knows_what_is_taken_away }
    }

    fn dispatch(&self, intent: Intent) {
        self.store.dispatch(intent);
    }

    fn post(&self, message: Message) {
        self.store.inbox().post(message);
    }

    fn turn(&self) {
        self.store.run_turn(&mut RecordingSink::default());
    }

    /// Does what was asked of the derivation workers, and shows it, until nothing
    /// more is asked. Answers with the listing that was to be started, if one was.
    fn settle(&mut self) -> Option<JobId> {
        let mut lists = None;
        loop {
            self.turn();
            let mut latest: Option<DerivationBasis> = None;
            for effect in self.effects.take() {
                match effect {
                    Effect::StartJob(request) if matches!(request.work.kind, JobWorkKind::List { .. }) => lists = Some(request.id),
                    Effect::Derive(DerivationRequest::Ingest { basis, listing, batch }) => {
                        self.elsewhere.run(move |derivations| derivations.listing.take(listing, batch).expect("a million entries fit"));
                        latest = Some(basis);
                    }
                    Effect::Derive(DerivationRequest::Present(basis)) => latest = Some(basis),
                    Effect::Derive(DerivationRequest::ProjectSelection { basis, derived }) => {
                        let (document, collection, epoch) = (basis.document, basis.collection, basis.epoch);
                        let derived = self.elsewhere.run(move |_| carried_over(&basis, derived.snapshot, derived.change));
                        self.post(Message::SnapshotDerived { document, collection, epoch, derived });
                    }
                    Effect::Derive(DerivationRequest::Forget { .. }) | Effect::StartJob(_) | Effect::CommandJob { .. } => {}
                }
            }
            if let Some(basis) = latest {
                let (document, collection, epoch) = (basis.document, basis.collection, basis.epoch);
                let presented = self.elsewhere.run(move |Derivations { listing, presenter }| {
                    presenter.present(listing.table(), &basis, &|| false).expect("nobody overtakes it")
                });
                self.post(Message::SnapshotDerived { document, collection, epoch, derived: presented.derived });
            } else if !self.store.inbox().has_waiting() {
                return lists;
            }
        }
    }

    fn open_and_list(&mut self) {
        let job = self.settle().expect("the application starts a `List` job for a document that is created");
        let batches: Vec<_> = (0..ENTRIES).step_by(BATCH as usize).collect();
        for of_a_cadence in batches.chunks(BATCHES_IN_A_CADENCE) {
            for begins in of_a_cadence {
                let records = u64::from(*begins)..u64::from((begins + BATCH).min(ENTRIES));
                let batch = self.elsewhere.run(move |_| entry_records(records));
                self.post(Message::JobEvent { job, event: JobEvent::Entries(batch) });
                self.turn();
            }
            self.settle();
            // Half of what is there, so that the next step has something to carry.
            self.select(|rows| rows_of(std::iter::once(0..rows / 2)));
        }
        let seal = ArchiveListingSeal {
            backend: BackendId("scale-session".to_owned()),
            build: BackendBuildIdentity { version: String::new(), loaded_from: None, codecs: vec![] },
            options: Default::default(),
            archive: JobArchiveFingerprint { size: 1, modified: None, zip_central_directory: None },
            entries: u64::from(ENTRIES),
            digest: 0,
        };
        let committed = JobCommitReport { listing: Some(seal), ..Default::default() };
        self.post(Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed, diagnostics: vec![] }) });
        self.settle();
    }

    fn sort_every_way(&mut self) {
        let sortable = self.collection.columns.iter().filter(|column| column.sort != ColumnSort::NotSortable);
        let sorts: Vec<_> = sortable
            .flat_map(|column| [SortDirection::Descending, SortDirection::Ascending].map(|direction| SortSpec { column: column.id, direction }))
            .collect();
        for sort in sorts.iter().take(2) {
            self.select(|rows| rows_of(std::iter::once(0..rows)));
            self.sort(*sort);
        }
        for sort in sorts {
            // A thousand gestures' worth, which a sort by something else scatters
            // into hundreds of thousands of ranges.
            self.select(|rows| rows_of((0..rows / 1000).map(|n| n * 1000..n * 1000 + 500)));
            self.sort(sort);
            self.add_and_remove_one();
        }
    }

    /// The user goes on selecting while a snapshot is on its way (0003 D6.4).
    fn edit_during_a_sort(&mut self) {
        let (column, _) = self.collection.default_sort;
        self.select(|rows| rows_of(std::iter::once(0..rows)));
        let (document, collection) = (self.document, self.collection.id);
        self.dispatch(Intent::SortRequested { document, collection, sort: SortSpec { column, direction: SortDirection::Descending } });
        self.add_and_remove_one();
        self.settle();
    }

    fn invoke_every_action(&mut self) {
        self.select(|rows| rows_of(std::iter::once(0..rows)));
        for action in self.definition.actions.iter().filter(|action| matches!(action.effect, ActionEffect::Performs { .. })) {
            self.dispatch(Intent::ActionInvoked { action: action.id, context: ActionContext::of_document(self.document) });
            // An action that is not enabled now asks nothing.
            while let Some((prompt, question)) = self.store.with(|store| store.view().prompts().next().map(|(id, asked)| (id, asked.clone()))) {
                let answer = self.answer_to(&question);
                self.dispatch(Intent::PromptAnswered { prompt, answer });
            }
            self.settle();
        }
    }

    fn answer_to(&self, question: &PromptQuestion) -> PromptAnswer {
        match question {
            PromptQuestion::Gather { action, asking, .. } => {
                let action = self.definition.actions.iter().find(|declared| declared.id == *action);
                let Some(ActionEffect::Performs { operation, .. }) = action.map(|action| action.effect) else { return PromptAnswer::Dismissed };
                let params = self.definition.operations.iter().filter(|declared| declared.id == operation).flat_map(|declared| declared.params);
                PromptAnswer::Gathered(params.filter(|param| asking.contains(&param.id)).map(|param| (param.id, some_value(param.value))).collect())
            }
            PromptQuestion::Consequence { .. } => PromptAnswer::Proceed,
            PromptQuestion::Declared { .. } | PromptQuestion::Job { .. } | PromptQuestion::JobsUnfinished { .. } => PromptAnswer::Dismissed,
        }
    }

    fn sort(&mut self, sort: SortSpec) {
        self.dispatch(Intent::SortRequested { document: self.document, collection: self.collection.id, sort });
        self.settle();
    }

    /// Of the root's rows, which are all there are where they are side by side.
    fn select(&self, rows: impl FnOnce(u32) -> RowRanges) {
        let (generation, count) = self.shown();
        self.edit(generation, SelectionEdit::ReplaceAll([(None, rows(count))].into()));
    }

    fn add_and_remove_one(&self) {
        let (generation, count) = self.shown();
        let one = SnapshotRow::new(count / 2)..SnapshotRow::new(count / 2 + 1);
        self.edit(generation, SelectionEdit::Remove { parent: None, rows: one.clone() });
        self.edit(generation, SelectionEdit::Add { parent: None, rows: one });
    }

    fn edit(&self, generation: SnapshotGeneration, edit: SelectionEdit) {
        self.dispatch(Intent::SelectionEdited { document: self.document, collection: self.collection_id(), generation, edit });
    }

    fn collection_id(&self) -> CollectionId {
        self.collection.id
    }

    fn shown(&self) -> (SnapshotGeneration, u32) {
        self.store.with(|store| {
            let shown = store.view().snapshot(self.document, self.collection.id).expect("the document is open");
            (shown.generation(), shown.child_count(None))
        })
    }

    fn bytes_per_entry(&self) -> (usize, usize) {
        self.store.with(|store| {
            let shown = store.view().snapshot(self.document, self.collection.id).expect("the document is open");
            assert!(shown.table().entry_count() >= ENTRIES, "{shown:?}");
            (shown.table().heap_bytes() / ENTRIES as usize, shown.heap_bytes() / ENTRIES as usize)
        })
    }
}

fn rows_of(ranges: impl IntoIterator<Item = std::ops::Range<u32>>) -> RowRanges {
    ranges.into_iter().map(|range| SnapshotRow::new(range.start)..SnapshotRow::new(range.end)).collect()
}

/// Something that fits.
fn some_value(param: ParamType) -> ParamValue {
    match param {
        ParamType::ExistingFiles { .. } => ParamValue::Files(vec!["/another.zip".into()]),
        ParamType::DestinationDirectory => ParamValue::Directory("/".into()),
        ParamType::NewFile { .. } => ParamValue::NewFile("/new.zip".into()),
        ParamType::Entries { .. } => ParamValue::Entries(JobWorkEntries::All),
        ParamType::Flag => ParamValue::Flag(true),
        ParamType::Choice(choices) => ParamValue::Choice(choices.first().expect("a choice has choices").id),
        ParamType::Number { min, .. } => ParamValue::Number(min),
        ParamType::Text(_) => ParamValue::Text("a name".to_owned()),
        ParamType::Secret => ParamValue::Secret(None),
    }
}
