#![expect(
    clippy::disallowed_methods,
    reason = "a test session: it waits for its other thread and reads `/proc` between the updates, and nothing here is called by `update`"
)]

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use diogenes_archive_model::EntryRecord;
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome};
use diogenes_job_proto::{ArchiveJobEnd, JobEvent};
use diogenes_ui_model::{
    ActionEffect, AppDefinition, CellValueType, CollectionDeclaration, CollectionId, ColumnSort, ParamType, Platform, Setting, SortDirection,
};

use super::{CountingWaker, RecordingExecutor, RecordingSettingStorage, RecordingSink, entry_record, entry_records, job_ended, job_has_compared, job_has_listed, whole_path};
use crate::collection::{CollectionPresenter, EntryArrangement, EntryFact, EntryListing, EntryPresentation, carried_over, everything_selected};
use crate::job::JobId;
use crate::store::{MeasuredUpdate, MeasuredUpdates, StoreThreadClock, StoreThreadShare, StoreThreadTimes};
use crate::{
    ActionContext, AppState, ApplicationShare, DerivationBasis, DerivationRequest, DocumentId, DocumentLocation, DocumentReach, Effect, EntryId, FilterSpec, FirstFind, FoundRowsLayout, Intent, JobWorkEntries,
    JobWorkKind, Message, ParamValue, PromptAnswer, PromptQuestion, RequestOrigin, RowRanges, SelectionEdit, SettingChange, SettingChanger, SettingTarget, SettingValue, SnapshotGeneration,
    SnapshotRow, SortSpec, Store, StoreApplication, StoreDiagnostic, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning,
};

/// How many entries the scale session lists: 10⁶ (0003 D2.5).
const ENTRIES: u32 = 1_000_000;
/// Of the session in folders: so many that a copy of something for each, in one `update`, is over the budget.
const FOLDERS: u32 = 20_000;
/// What everything in all those folders may take to be named, off the interface's thread. It is some milliseconds, and many times this if the
/// listing is gone through for each folder.
const LONGEST_LOOK_INTO_FOLDERS: Duration = Duration::from_secs(1);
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
    /// Whether this system could say what the machine took away, and whether an `update` stopped to wait. If
    /// not, all of the time counted, and what is slow only now and then was not found.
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
/// The script: open; a listing, with the selection changed while it runs; its end, and that some entries
/// are in doubt; select all, and sort both ways; sort by every sortable column, both ways, with
/// half the rows selected in a thousand ranges; change a large selection while a sort is under way; with everything
/// selected, type a text that narrows the list letter by letter, one that finds nothing, and none again, and
/// change what is selected while a filter is under way;
/// invoke every action that performs something, and answer what it asks; close.
///
/// Three times: with the entries side by side, whatever the definition says; with each in its folder, of which there are
/// 20,000, where something is selected in every folder, one folder at a time, as in an outline; and once more in folders, by
/// somebody who is in one of them and whose searches lay out in one list what they find, nearest first (0061): with everything
/// that was found selected, all 20,000 folders among it, they go into a folder, close the search, and have a find shown where it is.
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
///
/// # Slow, or held up
///
/// The rest cannot be told by looking at one `update`. A hypervisor can take a processor away
/// without Linux knowing, another program can have the other half of a core or its cache, and
/// Windows and macOS say nothing at all. But **`update` is pure**, so the same script does the same work
/// at the same place each time, and a machine only ever adds to it. So an `update` that is over budget is
/// tried again, with the whole session before it, and **it is slow if it was over, at the same place, in each of
/// five sessions**. For this, `application` makes a new one for each session.
///
/// Trying again does not find what comes and goes. A wait is known where the system counts them: **an `update` that is
/// over its budget because it stopped to wait, or that waited for longer than the budget whatever it did besides, fails the
/// session at once**, on Linux. The one named above
/// came and went with the timing, and trying again would have hidden it. What is asked is how *long* it had stopped,
/// and not whether: beside other programs a thread that works too long stops for some microseconds as well, and
/// that proves nothing. Elsewhere a wait is found only if it is
/// there each time (`knows_what_is_taken_away` in the report).
///
/// The budget is that of optimised code (0003 D2.5), so what runs inside `update` is optimised in tests too:
/// see `[profile.dev.package]` in the workspace's `Cargo.toml`. An application of your own wants the same there, or
/// the session measures the compiler's debug build and leaves no room for a slow machine.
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
pub fn run_scale_session<A: StoreApplication>(definition: &'static AppDefinition, application: impl Fn() -> A, tuning: StoreTuning) -> ScaleSessionReport {
    let clock = clock_of_this_system();
    let mut bytes = (0, 0);
    let run = || {
        let mut session = Session::new(definition, application(), tuning.clone(), clock, EntryArrangement::SideBySide);
        session.open_and_list();
        bytes = session.bytes_per_entry();
        session.sort_every_way();
        session.edit_during_a_sort();
        session.filter_as_it_is_typed();
        session.invoke_every_action();
        session.close()
    };
    let side_by_side = none_over_budget(tuning.update_budget, &format!("{ENTRIES} entries"), run);
    let run = || {
        let mut session = Session::new(definition, application(), tuning.clone(), clock, EntryArrangement::InFolders);
        session.open_and_list();
        session.select_in_every_folder();
        session.sort_with_that();
        session.sort_every_way();
        session.select_in_every_folder();
        session.filter_as_it_is_typed();
        session.invoke_every_action();
        session.close()
    };
    let in_folders = none_over_budget(tuning.update_budget, &format!("{ENTRIES} entries in {FOLDERS} folders"), run);
    let run = || {
        let mut session = Session::new(definition, application(), tuning.clone(), clock, EntryArrangement::InFolders);
        session.found_rows = FoundRowsLayout::InOneList { nearest_first: true, first_find: FirstFind::IsSelectedUntilSomebodyChooses };
        session.open_and_list();
        session.go_into_a_folder();
        session.filter_as_it_is_typed();
        session.leave_a_search_with_every_folder_selected();
        session.close()
    };
    let in_one_list = none_over_budget(tuning.update_budget, &format!("{ENTRIES} entries in {FOLDERS} folders, found in one list"), run);
    let all = [&side_by_side, &in_folders, &in_one_list];
    let measured = all.into_iter().max_by_key(|measured| measured.slowest().its_own()).expect("there are three");

    let slowest = measured.slowest();
    ScaleSessionReport {
        slowest: slowest.input,
        took: slowest.its_own(),
        taken_away: slowest.taken_away,
        application: slowest.application,
        updates: all.iter().map(|measured| measured.updates).sum(),
        excused: all.iter().map(|measured| measured.over_budget.len()).sum(),
        knows_what_is_taken_away: clock.is_some(),
        table_bytes_per_entry: bytes.0,
        snapshot_bytes_per_entry: bytes.1,
    }
}

/// How often an `update` has to be over its budget, each time that it is done, to be believed slow.
const SESSIONS_TO_JUDGE_BY: usize = 5;

/// Runs a session, and again where [`run_scale_session`] says so. The last one, in which
/// whatever went over the budget had been held up.
///
/// # Panics
///
/// If any was slow, with every one that was.
fn none_over_budget(budget: Duration, with: &str, mut run: impl FnMut() -> MeasuredUpdates) -> MeasuredUpdates {
    // Those that were over in every session so far.
    let mut always_over: Option<BTreeSet<(u64, &'static str)>> = None;
    for sessions in 1.. {
        let measured = run();
        let over = measured.over_budget.iter().filter(|update| update.its_own() > budget);
        // One that would have been over without its wait is tried again, unless the wait alone is over the budget: that is
        // too long whatever the work, and need not be there the next time.
        let (waited, worked): (Vec<_>, Vec<_>) = over.copied().partition(|update| update.worked() <= budget || update.waited > budget);
        if !waited.is_empty() {
            fail(&waited, budget, with);
        }
        let still = |update: &MeasuredUpdate| always_over.as_ref().is_none_or(|always| always.contains(&(update.place, update.input)));
        let over: Vec<_> = worked.into_iter().filter(still).collect();
        if over.is_empty() {
            return measured;
        }
        if sessions == SESSIONS_TO_JUDGE_BY {
            fail(&over, budget, &format!("{with}, in each of {sessions} sessions"));
        }
        always_over = Some(over.iter().map(|update| (update.place, update.input)).collect());
    }
    unreachable!("a session has an end")
}

fn described(&MeasuredUpdate { input, place: _, took, taken_away, waited, waits, application }: &MeasuredUpdate, budget: Duration) -> String {
    let said = StoreDiagnostic::UpdateOverBudget { input, took, application, budget };
    format!("{said} (for {taken_away:?} of it the machine ran something else, which is not counted; it stopped {waits} times to wait for something, such as a lock, for {waited:?})")
}

fn fail(over: &[MeasuredUpdate], budget: Duration, with: &str) -> ! {
    let over: Vec<_> = over.iter().map(|update| described(update, budget)).collect();
    panic!("over the budget of {budget:?} with {with}:\n{}", over.join("\n"))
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
    application: impl Fn() -> A,
    tuning: StoreTuning,
    documents: usize,
    inputs: usize,
) -> ManyDocumentsReport {
    many_documents_session(definition, application, &tuning, documents, inputs, clock_of_this_system())
}

fn many_documents_session<A: StoreApplication>(
    definition: &'static AppDefinition,
    application: impl Fn() -> A,
    tuning: &StoreTuning,
    documents: usize,
    inputs: usize,
    clock: Option<StoreThreadClock>,
) -> ManyDocumentsReport {
    let run = || {
        let store = store_that_is_measured(definition, application(), tuning.clone(), RecordingExecutor::default(), clock);
        open_many_documents(&store, documents, inputs);
        store.with(|store| store.measured().clone())
    };
    many_documents_report(&none_over_budget(tuning.update_budget, &format!("{documents} documents"), run), clock)
}

/// Opens `documents` documents and then flips `setting`, `flips` times, each time as a page does, by
/// which every document's rows are to be arranged anew (0045 section 6). `application` is to answer
/// [`arrangement`](StoreApplication::arrangement) by it.
///
/// What counts against the budget is what counts in [`run_scale_session`]. Put the test in a test
/// binary of its own.
///
/// # Panics
///
/// If an `update` is over budget, with every one that was; or if a flip does not reach every document.
pub fn run_setting_flips_session<A: StoreApplication>(
    definition: &'static AppDefinition,
    application: impl Fn() -> A,
    tuning: StoreTuning,
    (documents, flips): (usize, usize),
    setting: Setting<bool>,
) -> ManyDocumentsReport {
    let clock = clock_of_this_system();
    let run = || {
        let effects = RecordingExecutor::default();
        let store = store_that_is_measured(definition, application(), tuning.clone(), effects.clone(), clock);
        open_many_documents(&store, documents, 0);
        for _ in 0..flips {
            effects.take();
            let to = SettingTarget::Value(SettingValue::Flag(!store.with(|store| store.view().setting(setting))));
            let changes = vec![SettingChange { setting: setting.id(), to }];
            store.dispatch(Intent::SettingsChangeRequested { changes, by: SettingChanger::SettingsPage });
            let presented = effects.take().iter().filter(|effect| matches!(effect, Effect::Derive(DerivationRequest::Present(_)))).count();
            assert_eq!(presented, documents, "every document's rows are to be arranged anew");
            store.run_turn(&mut RecordingSink::default());
        }
        store.with(|store| store.measured().clone())
    };
    many_documents_report(&none_over_budget(tuning.update_budget, &format!("{documents} documents and a setting that flips"), run), clock)
}

/// Has `begins` start as many jobs as there are `ends`, and each end with one, in their order. What an
/// end is made of comes from another thread, as a host's does. What becomes of it is what is
/// measured: its names, which are kept or let go of, and what it says for the log (0033 section 3).
///
/// What counts is what counts in [`run_scale_session`]. Put the test in a test binary of its own.
///
/// # Panics
///
/// If an `update` is over budget, with every one that was; or if `begins` does not start a job.
pub fn run_job_ends_session<A: StoreApplication>(
    definition: &'static AppDefinition,
    application: impl Fn() -> A,
    tuning: StoreTuning,
    begins: &Intent,
    ends: &(impl Fn() -> Vec<ArchiveJobEnd> + Sync),
) -> ManyDocumentsReport {
    let clock = clock_of_this_system();
    let run = || {
        let store = store_that_is_measured(definition, application(), tuning.clone(), RecordingExecutor::default(), clock);
        let ends = std::thread::scope(|scope| scope.spawn(ends).join().expect("the ends can be made"));
        for end in ends {
            store.dispatch(begins.clone());
            let job = store.with(|store| store.view().jobs().map(|(job, _)| job).last()).expect("the application starts a job");
            store.inbox().post(job_ended(job, end));
            store.run_turn(&mut RecordingSink::default());
            assert!(store.with(|store| store.view().job(job).is_some_and(|job| job.ending.is_some())), "each begins a job of its own");
        }
        store.with(|store| store.measured().clone())
    };
    many_documents_report(&none_over_budget(tuning.update_budget, "ends of jobs that have much to tell", run), clock)
}

/// Until everything that was asked for has been begun.
fn wait_for_places(store: &StoreHandle) {
    while store.with(|store| store.view().is_a_request_waiting()) {
        store.run_turn(&mut RecordingSink::default());
    }
}

fn open_many_documents(store: &StoreHandle, documents: usize, inputs: usize) {
    for document in 0..documents {
        let locations = vec![DocumentLocation::File(whole_path(&format!("/{document}.zip")))];
        store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
    }
    wait_for_places(store);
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
pub fn run_one_gesture_session<A: StoreApplication>(definition: &'static AppDefinition, application: impl Fn() -> A, tuning: StoreTuning, files: usize) -> ManyDocumentsReport {
    let clock = clock_of_this_system();
    let run = || {
        let store = store_that_is_measured(definition, application(), tuning.clone(), RecordingExecutor::default(), clock);
        let locations = (0..files).map(|file| DocumentLocation::File(whole_path(&format!("/home/somebody/Downloads/{file}.zip")))).collect();
        store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
        wait_for_places(&store);
        let documents: Vec<_> = store.with(|store| store.view().documents().collect());
        assert_eq!(documents.len(), files, "the application's policy shows what is opened");
        store.dispatch(Intent::CloseRequested { documents });
        store.with(|store| store.measured().clone())
    };
    many_documents_report(&none_over_budget(tuning.update_budget, &format!("{files} files in one gesture"), run), clock)
}

/// Has a script ask for one operation to be done to `files` files in one call, and wait for the answer
/// to each, and reports the slowest input: the call (0029; 0044). `call` names the files, as a parameter or
/// as what it is to be done to, and begins a job for each. As [`run_one_gesture_session`] otherwise.
///
/// # Panics
///
/// If anything is over `tuning.update_budget`, with all that was; or if the answer does not wait
/// for a job of each file.
pub fn run_one_call_session<A: StoreApplication>(
    definition: &'static AppDefinition,
    application: impl Fn() -> A,
    tuning: StoreTuning,
    call: impl Fn(Vec<PathBuf>) -> Intent,
    files: usize,
) -> ManyDocumentsReport {
    let clock = clock_of_this_system();
    let run = || {
        let store = store_that_is_measured(definition, application(), tuning.clone(), RecordingExecutor::default(), clock);
        let given = (0..files).map(|file| whole_path(&format!("/home/somebody/Downloads/{file}.zip"))).collect();
        let answer = store.inbox().request(call(given));
        store.run_turn(&mut RecordingSink::default());
        wait_for_places(&store);
        assert_eq!((answer.jobs().len(), answer.outcome()), (files, None), "each file has a job");
        store.with(|store| store.measured().clone())
    };
    many_documents_report(&none_over_budget(tuning.update_budget, &format!("{files} files in one call"), run), clock)
}

/// As [`assert_one_gesture_costs_the_same_for_each_file`], for a script's call that is answered file by
/// file.
///
/// # Panics
///
/// If that is not so.
pub fn assert_one_call_costs_the_same_for_each_file<A: StoreApplication>(
    definition: &'static AppDefinition,
    application: impl Fn() -> A,
    call: impl Fn(Vec<PathBuf>) -> Intent,
) {
    assert_each_file_costs_the_same("one call", |tuning, files| run_one_call_session(definition, &application, tuning, &call, files));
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
    assert_each_file_costs_the_same("one gesture", |tuning, files| run_one_gesture_session(definition, &application, tuning, files));
}

fn assert_each_file_costs_the_same(within: &str, session: impl Fn(StoreTuning, usize) -> ManyDocumentsReport) {
    const FEW: u32 = 500;
    let unbounded = StoreTuning { update_budget: Duration::MAX, ..Default::default() };
    // The quickest of some: whatever else the machine does only ever adds to one.
    let for_each_of = |files: u32| {
        let runs = (0..5).map(|_| session(unbounded.clone(), files as usize).took);
        runs.min().unwrap_or_default() / files
    };
    let (of_few, of_many) = (for_each_of(FEW), for_each_of(16 * FEW));
    let fit = StoreTuning::default().update_budget.as_nanos() / of_few.as_nanos().max(1);
    println!("each of {FEW} files in {within} took {of_few:?}, and each of {} took {of_many:?}; the budget is enough for {fit}", 16 * FEW);
    assert!(of_many < 4 * of_few, "each of {FEW} files in {within} took {of_few:?} and each of {} took {of_many:?}: something goes through all of them for each", 16 * FEW);
}

fn many_documents_report(measured: &MeasuredUpdates, clock: Option<StoreThreadClock>) -> ManyDocumentsReport {
    let slowest = measured.slowest();
    ManyDocumentsReport {
        took: slowest.its_own(),
        application: slowest.application,
        updates: measured.updates,
        excused: measured.over_budget.len(),
        knows_what_is_taken_away: clock.is_some(),
    }
}

/// `None`: this system does not say what it takes from a thread, or says it late.
fn clock_of_this_system() -> Option<StoreThreadClock> {
    the_thread_clock_is_prompt().then_some(StoreThreadClock { start: thread_times, share: thread_share })
}

fn store_that_is_measured<A: StoreApplication>(
    definition: &'static AppDefinition,
    application: A,
    tuning: StoreTuning,
    effects: RecordingExecutor,
    clock: Option<StoreThreadClock>,
) -> StoreHandle {
    // Everything that has arrived is in one turn, however slow the machine, so that each session is the same.
    let tuning = StoreTuning { diagnostics_kept: 100_000, turn_budget: Duration::MAX, ..tuning };
    let state = AppState { store: StoreState::new(definition, Platform::Gnome, StoreInstanceNonce(0)), application };
    let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
    effects.find_places_for(inbox.clone());
    let mut store = Store::new(state, Box::new(effects), Box::new(RecordingSettingStorage::default()), inbox, tuning);
    let says_nothing = StoreThreadClock { start: no_thread_times, share: |_, _| StoreThreadShare::default() };
    store.measure_what_is_taken_away(Some(clock.unwrap_or(says_nothing)));
    StoreHandle::new(store)
}

#[derive(Debug)]
struct Session {
    definition: &'static AppDefinition,
    collection: &'static CollectionDeclaration,
    arrangement: EntryArrangement,
    /// Of a search.
    found_rows: FoundRowsLayout,
    store: StoreHandle,
    effects: RecordingExecutor,
    document: DocumentId,
    elsewhere: Elsewhere,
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
    let queued = queued.saturating_sub(before.queued);
    let did_not_run = took.saturating_sub(thread_times().ran.saturating_sub(before.ran));
    if waits == 0 {
        return StoreThreadShare { taken_away: did_not_run, waited: Duration::ZERO, waits };
    }
    StoreThreadShare { taken_away: queued.min(did_not_run), waited: did_not_run.saturating_sub(queued), waits }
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
    fn new<A: StoreApplication>(definition: &'static AppDefinition, application: A, tuning: StoreTuning, clock: Option<StoreThreadClock>, arrangement: EntryArrangement) -> Self {
        let collection = definition.collections.first().expect("a scale session needs a definition with a collection");
        let facts = collection.columns.iter().filter_map(|column| {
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
        });
        let presentation = EntryPresentation { arrangement, ..EntryPresentation::new(facts) };
        presentation.assert_covers(collection);

        let effects = RecordingExecutor::default();
        let unlisted_folder_rows = tuning.unlisted_folder_rows;
        let store = store_that_is_measured(definition, application, tuning, effects.clone(), clock);

        // Once, so that the first of what is measured is not alone of its kind, with what only
        // the first ever costs: its code and its memory come from the system then.
        let before = DocumentLocation::File(whole_path("/before.zip"));
        store.dispatch(Intent::OpenRequested { locations: vec![before.clone()], origin: RequestOrigin::FileManager, beside: None });
        let before = store.with(|store| store.view().document_at(&before)).expect("the application's policy shows what is opened");
        store.dispatch(Intent::CloseRequested { documents: vec![before] });
        effects.take();

        let location = DocumentLocation::File(whole_path("/scale.zip"));
        store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
        let document = store.with(|store| store.view().document_at(&location)).expect("the application's policy shows what is opened");
        let presenter = CollectionPresenter::new(presentation.collations.clone());
        let elsewhere = Elsewhere::new(Derivations { listing: EntryListing::new(collection, presentation, unlisted_folder_rows), presenter });
        Self { definition, collection, arrangement, found_rows: FoundRowsLayout::default(), store, effects, document, elsewhere }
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
                    Effect::Derive(DerivationRequest::MarkInDoubt { basis, listing, remarks }) => {
                        self.elsewhere.run(move |derivations| derivations.listing.mark_in_doubt(listing, remarks.iter().map(|remark| remark.ordinal)));
                        latest = Some(basis);
                    }
                    Effect::Derive(DerivationRequest::Present(basis)) => latest = Some(basis),
                    Effect::Derive(DerivationRequest::ProjectSelection { basis, derived }) => {
                        let (document, collection, epoch) = (basis.document, basis.collection, basis.epoch);
                        let derived = self.elsewhere.run(move |_| carried_over(&basis, derived.snapshot, derived.change));
                        self.post(Message::SnapshotDerived { document, collection, epoch, derived });
                    }
                    Effect::Derive(DerivationRequest::Forget { .. } | DerivationRequest::ForgetFacts { .. }) | Effect::DeriveFacts(_) | Effect::FindPlaces { .. } | Effect::StartJob(_) | Effect::CommandJob { .. } => {}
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
                let is_in_folders = self.arrangement == EntryArrangement::InFolders;
                let batch = self.elsewhere.run(move |_| if is_in_folders { records.map(record_in_a_folder).collect() } else { entry_records(records) });
                self.post(Message::JobEvent { job, event: JobEvent::Entries(batch) });
                self.turn();
            }
            self.settle();
            // Half of what is there, so that the next step has something to carry.
            self.select(|rows| rows_of(std::iter::once(0..rows / 2)));
        }
        self.post(job_has_listed(job, u64::from(ENTRIES)));
        self.settle();
        // As many remarks as one message has.
        self.post(job_has_compared(job, u64::from(BATCH), 0..u64::from(BATCH)));
        self.turn();
        self.post(Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed: JobCommitReport::default(), account: Default::default() }), archive: None });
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

    /// The first rows of each folder, one folder after the other: an outline tells of one at a time. What is
    /// measured is the last hundred, when something is selected in all the others: to look at the clock of
    /// each would take longer than all the rest of the session.
    fn select_in_every_folder(&self) {
        let (generation, folders) = self.store.with(|store| {
            let shown = store.view().snapshot(self.document, self.collection.id).expect("the document is open");
            let folders: Vec<_> = (0..shown.child_count(None)).map(|row| shown.child_at(None, SnapshotRow::new(row))).collect();
            (shown.generation(), folders)
        });
        assert_eq!(folders.len(), FOLDERS as usize);
        let first = SnapshotRow::new(0)..SnapshotRow::new(5);
        let select = |folders: &[EntryId]| folders.iter().for_each(|folder| self.edit(generation, SelectionEdit::Add { parent: Some(*folder), rows: first.clone() }));
        let (most, last) = folders.split_at(folders.len() - 100);
        let clock = self.store.measure_what_is_taken_away(None);
        select(most);
        self.store.measure_what_is_taken_away(clock);
        select(last);
        for folder in folders.iter().step_by(100) {
            self.edit(generation, SelectionEdit::Remove { parent: Some(*folder), rows: first.clone() });
        }
    }

    /// Letter by letter, each before the last was answered, and then some that are waited for.
    fn filter_as_it_is_typed(&mut self) {
        if self.arrangement == EntryArrangement::SideBySide {
            self.select(|rows| rows_of(std::iter::once(0..rows)));
        }
        let (document, collection) = (self.document, self.collection.id);
        let found_rows = self.found_rows;
        let filter = |text: &str| Intent::FilterEdited { document, collection, filter: FilterSpec { text: text.to_owned(), ignoring_case: true, found_rows } };
        for typed in ["f", "fi", "fil", "file 00"] {
            self.dispatch(filter(typed));
        }
        self.settle();
        for text in ["file 0099", "no file is called this", "", "7", "77"] {
            self.dispatch(filter(text));
            self.settle();
            assert_eq!(self.store.with(|store| store.view().snapshot(document, collection).map(|shown| shown.filter().text == text)), Some(true));
        }
        self.select(|rows| rows_of(std::iter::once(0..rows)));
        self.dispatch(filter(""));
        self.select(|rows| rows_of(std::iter::once(0..rows / 2)));
        self.settle();
    }

    fn go_into_a_folder(&mut self) {
        let (document, collection) = (self.document, self.collection.id);
        let folder = self.store.with(|store| store.view().snapshot(document, collection).map(|shown| shown.child_at(None, SnapshotRow::new(FOLDERS / 2))));
        self.dispatch(Intent::LocationRequested { document, collection, parent: folder });
        self.settle();
    }

    /// Finds each folder and nothing in one, selects them all, and goes; four times, each another way.
    fn leave_a_search_with_every_folder_selected(&mut self) {
        let (document, collection, found_rows) = (self.document, self.collection.id, self.found_rows);
        let filter = |text: &str| Intent::FilterEdited { document, collection, filter: FilterSpec { text: text.to_owned(), ignoring_case: true, found_rows } };
        for way_out in 0..4 {
            self.dispatch(filter("folder"));
            self.settle();
            let shown = self.store.with(|store| store.view().shared_snapshot(document, collection)).expect("the document is open");
            let is_in_a_folder = self.store.with(|store| store.view().current_folder(document, collection)).is_some();
            assert_eq!((shown.child_count(None), shown.nearest_rows()), (FOLDERS, is_in_a_folder.then_some(0)));
            self.select(|rows| rows_of(std::iter::once(0..rows)));
            // For a job this is done on a thread of its own, and once for all of them: for each by itself it would never end.
            let selection = self.store.with(|store| store.view().selection(document, collection)).expect("the document is open");
            let (taken, took) = self.elsewhere.run(move |_| {
                let began = Instant::now();
                (everything_selected(&selection.snapshot, &selection.by_parent).len(), began.elapsed())
            });
            assert!(took < LONGEST_LOOK_INTO_FOLDERS, "to say what is in {FOLDERS} folders took {took:?}");
            assert_eq!(taken, (ENTRIES + FOLDERS) as usize, "each folder, and everything in it");

            let some = shown.child_at(None, SnapshotRow::new(FOLDERS / 3));
            self.dispatch(match way_out {
                0 => Intent::LocationRequested { document, collection, parent: Some(some) },
                1 => Intent::LocationRequested { document, collection, parent: None },
                2 => filter(""),
                _ => Intent::FoundEntryShownInFolder { document, collection, entry: some },
            });
            self.settle();
            let selected = self.store.with(|store| store.view().collection_selection(document, collection).map(|selection| selection.summary.rows));
            // The third is in the root, where the second has gone, and every folder is there.
            assert_eq!(selected, Some([0, 0, u64::from(FOLDERS), 1][way_out]));
        }
    }

    fn close(&mut self) -> MeasuredUpdates {
        self.dispatch(Intent::CloseRequested { documents: vec![self.document] });
        self.settle();
        self.store.with(|store| store.measured().clone())
    }

    /// What is selected goes along, and is changed afterwards.
    fn sort_with_that(&mut self) {
        let (column, _) = self.collection.default_sort;
        self.sort(SortSpec { column, direction: SortDirection::Descending });
        self.add_and_remove_one();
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

/// As [`entry_records`] has them, but fewer to a folder, and the folders at the root.
fn record_in_a_folder(ordinal: u64) -> EntryRecord {
    entry_record(ordinal, &format!("folder {:05}/some file {ordinal:07}.txt", ordinal % u64::from(FOLDERS)))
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
        ParamType::Secret => ParamValue::Secret(crate::ParamSecret::new("a secret".to_owned())),
    }
}

/// The rule, on a machine that is made to say what the test wants.
#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::testing::SYNTHETIC_APP;
    use crate::{ComputedParamRequest, ObservableWriter, OperationCall, OperationOutcome, OperationRefusal, StoreNotice, StoreUpdateScope, StoreView};

    /// Takes too long wherever it is told to.
    #[derive(Debug)]
    struct Waiting {
        session: usize,
        takes: Duration,
        /// For the nth of a session and its input, counted from 1 and from 0. The first `derive_observables` is before any.
        waits: fn(usize, usize) -> bool,
        inputs: std::sync::atomic::AtomicUsize,
    }

    impl StoreApplication for Waiting {
        fn perform(&mut self, _: OperationCall<'_>, _: &mut StoreUpdateScope<'_>) -> OperationOutcome {
            OperationOutcome::Completed
        }

        fn compute_param(&self, request: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
            panic!("{request:?}")
        }

        fn notice(&mut self, notice: StoreNotice<'_>, _: &mut StoreUpdateScope<'_>) -> crate::NoticeAnswer {
            super::super::answer_of_nothing_more(notice)
        }

        fn arrangement(&self, _: crate::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> crate::CollectionArrangement {
            Default::default()
        }

        fn derive_observables(&self, _: &mut ObservableWriter<'_>) {
            let called = self.inputs.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if called > 0 && (self.waits)(self.session, called - 1) {
                std::thread::sleep(self.takes);
            }
        }
    }

    /// Longer than what this machine takes from anybody, as far as can be hoped.
    const PATIENCE: Duration = Duration::from_millis(40);

    /// Two documents, and so two opens, with `inputs` of another kind after them. How many sessions it took, and
    /// what was said if the last of them failed.
    fn judged(inputs: usize, clock: Option<StoreThreadClock>, waits: fn(usize, usize) -> bool) -> (usize, Option<String>) {
        judged_when_it_takes(PATIENCE + Duration::from_millis(10), inputs, clock, waits)
    }

    fn judged_when_it_takes(takes: Duration, inputs: usize, clock: Option<StoreThreadClock>, waits: fn(usize, usize) -> bool) -> (usize, Option<String>) {
        let sessions = Cell::new(0);
        let application = || {
            sessions.set(sessions.get() + 1);
            Waiting { session: sessions.get(), takes, waits, inputs: Default::default() }
        };
        let tuning = StoreTuning { update_budget: PATIENCE, ..Default::default() };
        let run = std::panic::AssertUnwindSafe(|| many_documents_session(&SYNTHETIC_APP, application, &tuning, 2, inputs, clock));
        let failed = std::panic::catch_unwind(run).err();
        (sessions.get(), failed.map(|said| *said.downcast::<String>().expect("a failed session says why")))
    }

    /// As it was on the hosted runners: one of two hundred like inputs on Linux, which did not say why, and on
    /// macOS both opens of a session.
    #[test]
    fn an_update_that_was_held_up_is_tried_again() {
        assert_eq!(judged(20, None, |session, input| session == 1 && input == 7), (2, None));
        assert_eq!(judged(4, None, |session, input| session == 1 && input < 2), (2, None));
        // Another one each time: none is slow by nature, however many there are.
        assert_eq!(judged(20, None, |session, input| if session % 2 == 1 { input < 11 } else { input >= 11 }), (2, None));
        assert_eq!(judged(4, None, |session, input| session < SESSIONS_TO_JUDGE_BY && input == 3), (SESSIONS_TO_JUDGE_BY, None));
    }

    /// Also if it is the only slow one among many that are like it.
    #[test]
    fn an_update_that_is_slow_by_nature_is_found_and_named_alone() {
        let (sessions, said) = judged(20, None, |session, input| input == 7 || (session > 1 && input == 9));
        let said = said.expect("it was slow in every session");
        assert_eq!(sessions, SESSIONS_TO_JUDGE_BY);
        assert_eq!(said.matches("for Message::DocumentReach").count(), 1, "{said}");
        assert!(said.contains("in each of 5 sessions"), "{said}");
    }

    /// A wait comes and goes with the timing, and would not be there the next time.
    #[test]
    fn one_that_waited_too_long_is_not_tried_again_where_that_is_known() {
        let knows = |share| Some(StoreThreadClock { start: no_thread_times, share });
        let waited = knows(|_, took| StoreThreadShare { taken_away: Duration::ZERO, waited: took, waits: 1 });
        let (sessions, said) = judged(4, waited, |session, input| session == 1 && input == 3);
        assert_eq!((sessions, said.expect("it waited").matches("`update` took").count()), (1, 1));

        // It worked too long as well, and that does not excuse a wait that alone is over the budget (0047, on 0040 no. 3).
        // What 3 ms are beside 2.1 ms, where the budget is 2.
        let worked_too = knows(|_, took| StoreThreadShare { taken_away: Duration::ZERO, waited: took.saturating_sub(PATIENCE + Duration::from_millis(2)), waits: 1 });
        let (sessions, said) = judged_when_it_takes(3 * PATIENCE, 4, worked_too, |session, input| session == 1 && input == 3);
        assert_eq!((sessions, said.expect("it waited").matches("`update` took").count()), (1, 1));

        // It stopped for next to nothing, and would have been over without: slow only if it is so each time.
        let worked = knows(|_, _| StoreThreadShare { taken_away: Duration::ZERO, waited: Duration::from_micros(3), waits: 1 });
        assert_eq!(judged(4, worked, |session, input| session < 3 && input == 3), (3, None));
        assert!(judged(4, worked, |_, input| input == 3).1.is_some_and(|said| said.contains("in each of 5 sessions")));

        let taken_away = knows(|_, took| StoreThreadShare { taken_away: took, waited: Duration::ZERO, waits: 1 });
        assert_eq!(judged(4, taken_away, |_, _| true), (1, None), "that was not its own doing");
    }
}
