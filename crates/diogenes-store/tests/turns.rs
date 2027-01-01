//! The loop of 0003 D4: `dispatch`, `run_turn`, wakes and re-entry, driven
//! with a waker that only counts and an executor that only records.

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use common::{NONCE, Rig, list_job, open, progress, rename};
use diogenes_archive_model::{BackendCandidate, BackendId};
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, JobEvent, JobObserver as _};
use diogenes_store::job::{
    JobAccountCounts, JobCommand, JobControl, JobId, JobPassword, JobPauseOrigin, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute, JobPromptScope, JobState,
};
use diogenes_store::testing::{
    ACTION_ABOUT, ACTION_SHOW_DETAILS, COLLECTION, CountingWaker, DETAILS_SHOWN, OPERATION_EXTRACT, OPERATION_RENAME, PROTECTED,
    RecordingApplication, RecordingExecutor, RecordingSink, SYNTHETIC_APP, SyntheticCollection, SyntheticStep, account_of_damaged, derived, rebuilt, job_ended,
};
use diogenes_store::{
    ActionContext, AppState, AwaitedJob, ChangeSink, CollectionChange, CollectionSelection, DerivedSnapshot, DocumentFileEvent, Effect, EffectExecutor, Intent, Message, OperationCompletion,
    OperationRefusalReason, PendingOutcome, PromptAnswer, RequestOrigin, SelectionEdit, SnapshotRow, Splice, Store, StoreDiagnostic, StoreHandle, StoreInbox, StoreJobEnding, StoreJobState, StorePlatformRequest, StoreState,
    StoreTuning, StoreTurn, StoreView, StoredCellValue, UiThreadWaker,
};

fn toggle() -> Intent {
    Intent::ActionInvoked { action: ACTION_SHOW_DETAILS, context: ActionContext::default() }
}

fn completed(entries_left_out: u64) -> JobEnd {
    let committed = JobCommitReport { entries_left_out, ..Default::default() };
    JobEnd::Reported(JobOutcome::Completed { committed, account: account_of_damaged(entries_left_out, []) })
}

#[test]
fn a_dispatch_is_applied_at_once_and_shown_in_the_next_turn() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);
    let wakes = rig.waker.wakes();

    assert!(rig.store.read(DETAILS_SHOWN, None));
    rig.store.dispatch(toggle());
    assert!(!rig.store.read(DETAILS_SHOWN, None), "a read straight after sees it");
    assert_eq!(sink.turns.len(), 1, "no widget is touched in `dispatch`");
    assert_eq!(rig.waker.wakes(), wakes + 1);

    rig.store.run_turn(&mut sink);
    assert_eq!(sink.turns[1].changed, [(None, DETAILS_SHOWN.id())]);

    rig.store.run_turn(&mut sink);
    assert_eq!(sink.turns.len(), 2, "a wake with nothing behind it is not a turn for the sink");
}

#[test]
fn effects_are_with_the_executor_when_dispatch_returns() {
    let work = list_job(None, JobPromptRoute::Interactive);
    let rig = Rig::new(RecordingApplication { jobs_on_notice: [work.clone()].into(), ..Default::default() }, StoreTuning::default());
    rig.store.dispatch(open("/a.zip", RequestOrigin::Recents));

    let effects = rig.executor.take();
    let [Effect::StartJob(request)] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!(request.work, work);
    assert_eq!(request.id, JobId((u128::from(NONCE.0) << 64) | 1), "the nonce in the high 64 bits, a counter in the low");
}

#[test]
fn a_flood_costs_one_wake_for_each_turn() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning { turn_budget: Duration::from_secs(60), ..Default::default() });
    let document = rig.open("/a.zip");
    rig.store.run_turn(&mut RecordingSink::default());
    let wakes = rig.waker.wakes();

    let threads: Vec<_> = (0..4)
        .map(|_| {
            let inbox = rig.store.inbox().clone();
            std::thread::spawn(move || {
                for _ in 0..250 {
                    inbox.post(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged });
                }
            })
        })
        .collect();
    threads.into_iter().for_each(|thread| thread.join().unwrap());
    assert_eq!(rig.waker.wakes(), wakes + 1);

    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);
    assert_eq!(sink.turns.len(), 1);
    let noticed = rig.store.with(|store| store.application::<RecordingApplication>().unwrap().calls.to_vec().len());
    assert_eq!(noticed, 1 + 1000, "the open, and every message");
    assert_eq!(rig.waker.wakes(), wakes + 1, "nothing is left, so nothing is asked for");

    rig.store.inbox().post(Message::DocumentFile { document, event: DocumentFileEvent::Vanished });
    assert_eq!(rig.waker.wakes(), wakes + 2, "the turn has begun, so the next message asks again");
}

#[test]
fn a_turn_whose_time_is_up_asks_for_another() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning { turn_budget: Duration::ZERO, ..Default::default() });
    let document = rig.open("/a.zip");
    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);
    for _ in 0..3 {
        rig.store.inbox().post(Message::DocumentFile { document, event: DocumentFileEvent::Vanished });
    }

    let mut turns = 0;
    let mut wakes = rig.waker.wakes();
    loop {
        rig.store.run_turn(&mut sink);
        turns += 1;
        if rig.waker.wakes() == wakes {
            break;
        }
        wakes = rig.waker.wakes();
    }
    assert_eq!(turns, 3, "one message a turn, however little time there is");
}

/// Dispatches from inside `apply`, as a toolkit's callback would, and runs a
/// turn there, as a nested event loop would.
#[derive(Debug)]
struct ReentrantSink {
    store: StoreHandle,
    applied: u32,
    dispatches: u32,
}

impl ChangeSink for ReentrantSink {
    fn apply(&mut self, _store: &Store, _turn: &StoreTurn) {
        self.applied += 1;
        if self.applied > 1 {
            return;
        }
        let before = self.store.read(DETAILS_SHOWN, None);
        for _ in 0..self.dispatches {
            self.store.dispatch(toggle());
        }
        assert_eq!(self.store.read(DETAILS_SHOWN, None), before, "queued: what is being shown does not change under the sink");
        self.store.run_turn(&mut RecordingSink::default());
    }
}

#[test]
fn a_dispatch_from_inside_apply_is_applied_after_it_and_followed_by_a_turn() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let mut sink = ReentrantSink { store: rig.store.clone(), applied: 0, dispatches: 3 };
    let wakes = rig.waker.wakes();

    rig.store.run_turn(&mut sink);
    assert_eq!(sink.applied, 1);
    assert!(!rig.store.read(DETAILS_SHOWN, None), "all three, in order, once `apply` was over");
    assert_eq!(rig.waker.wakes(), wakes + 2, "one from the dispatch; one for the turn that ran inside `apply` and could do nothing");

    rig.store.run_turn(&mut sink);
    assert_eq!(sink.applied, 2);
}

#[test]
fn a_dispatch_while_the_store_is_read_waits_until_it_is_not() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    rig.store.with(|store| {
        rig.store.dispatch(toggle());
        assert!(store.view().get(DETAILS_SHOWN, None));
    });
    assert!(!rig.store.read(DETAILS_SHOWN, None));
}

#[test]
fn progress_is_latest_wins_and_events_are_not() {
    let rig = Rig::new(
        RecordingApplication { jobs_on_notice: [list_job(None, JobPromptRoute::Interactive)].into(), ..Default::default() },
        // However long the machine holds this thread up, a turn takes all there is, and no
        // `update` is reported for having been slow.
        StoreTuning { update_budget: Duration::from_secs(60), turn_budget: Duration::from_secs(60), ..Default::default() },
    );
    rig.open("/a.zip");
    let job = rig.store.with(|store| store.view().jobs().next().unwrap().0);
    let observer = rig.store.inbox().observer(job);
    for done in 1..=100 {
        observer.progress(&progress(done));
    }
    observer.event(&diogenes_job_proto::JobEvent::StateChanged(JobState::Running));
    rig.store.run_turn(&mut RecordingSink::default());
    rig.store.with(|store| {
        let view = store.view().job(job).unwrap();
        assert_eq!(view.progress, Some(progress(100)));
        assert_eq!(view.state, JobState::Running);
        let derivations = store.application::<RecordingApplication>().unwrap().calls.derivations();
        assert_eq!(derivations, 1 + 1 + 1 + 1 + 1, "at the start, the open, where the file is, one sample of a hundred, the event");
    });

    observer.progress(&progress(101));
    observer.ended(&completed(3), None);
    rig.store.run_turn(&mut RecordingSink::default());
    observer.progress(&progress(102));
    rig.store.run_turn(&mut RecordingSink::default());
    rig.store.with(|store| {
        let view = store.view().job(job).unwrap();
        assert_eq!(view.ending, Some(StoreJobEnding::Completed { entries_left_out: 3, account: JobAccountCounts { left_out: 3, ..JobAccountCounts::NONE } }));
        assert_eq!(view.progress, Some(progress(101)), "a sample that comes after the end is out of date");
        // A turn that a busy machine held up is said too, and is not this test's.
        let said: Vec<_> = store.diagnostics().filter(|said| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. })).collect();
        assert!(matches!(said[..], [StoreDiagnostic::JobNotAllAsAsked { .. }]), "three were left out, and nothing is said of the sample: {said:?}");
    });
}

/// With no time at all a turn takes one sample and one message. Of many jobs, each of which
/// goes on saying how far it has got, every one is shown all the same, and so is what they say
/// besides.
#[test]
fn the_progress_of_many_jobs_does_not_fill_a_turn_and_leaves_none_out() {
    const JOBS: u64 = 5;
    let jobs = (0..JOBS).map(|_| list_job(None, JobPromptRoute::Interactive)).collect();
    let tuning = StoreTuning { turn_budget: Duration::ZERO, update_budget: Duration::from_secs(60), ..Default::default() };
    let rig = Rig::new(RecordingApplication { jobs_on_notice: jobs, ..Default::default() }, tuning);
    for nth in 0..JOBS {
        rig.open(&format!("/{nth}.zip"));
    }
    rig.store.run_turn(&mut RecordingSink::default());
    let jobs: Vec<_> = rig.store.with(|store| store.view().jobs().map(|(job, _)| job).collect());
    let inbox = rig.store.inbox();
    jobs.iter().for_each(|job| inbox.observer(*job).event(&diogenes_job_proto::JobEvent::StateChanged(JobState::Running)));

    let how_many = |holds: fn(&StoreJobState) -> bool| rig.store.with(|store| store.view().jobs().filter(|(_, job)| holds(job)).count() as u64);
    for turn in 1..=JOBS {
        jobs.iter().for_each(|job| inbox.observer(*job).progress(&progress(turn)));
        let wakes = rig.waker.wakes();
        rig.store.run_turn(&mut RecordingSink::default());
        assert_eq!(how_many(|job| job.progress.is_some()), turn, "one more in each turn");
        assert_eq!(how_many(|job| job.state == JobState::Running), turn, "and one message");
        assert_eq!(rig.waker.wakes(), wakes + 1, "what is left has another turn");
    }
    // What was left over is not lost, and no older sample took the place of a newer one.
    (0..JOBS).for_each(|_| rig.store.run_turn(&mut RecordingSink::default()));
    assert_eq!(rig.store.with(|store| store.view().jobs().filter(|(_, job)| job.progress == Some(progress(JOBS))).count() as u64), JOBS);
}

#[test]
fn a_turn_has_one_transition_for_a_collection() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning { turn_budget: Duration::from_secs(60), ..Default::default() });
    let document = rig.open("/a.zip");
    let empty = rig.store.with(|store| store.view().shared_snapshot(document, COLLECTION).unwrap());
    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);
    assert!(sink.turns[0].transitions.is_empty(), "an adapter begins with the empty snapshot, not with a transition to it");

    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(100).snapshot();
    rig.store.inbox().post(rig.store.with(|store| rebuilt(store.view(), document, COLLECTION, rows)));
    rig.store.run_turn(&mut sink);
    let [listed] = &sink.turns[1].transitions[..] else { panic!("{:?}", sink.turns[1]) };
    assert_eq!((listed.from, listed.collection), (empty.generation(), COLLECTION));
    assert_eq!(listed.to.child_count(None), 100);

    // Each pair of steps, taken in one turn, and what the two amount to.
    let append = |at| SyntheticStep::Splice(Splice { parent: None, at: SnapshotRow::new(at), removed: 0, inserted: 1 });
    let cells = |at| SyntheticStep::ChangeCells { parent: None, at: SnapshotRow::new(at), rows: 1 };
    let mut shown = listed.to.generation();
    for (first, second, expected) in [
        (SyntheticStep::Reverse, SyntheticStep::Reverse, ("permuted", 0)),
        // One that covers both, as a splice does.
        (cells(1), cells(5), ("cells", 1)),
        (append(100), append(101), ("rebuilt", 0)),
        (SyntheticStep::Reverse, cells(1), ("rebuilt", 0)),
    ] {
        let message = rig.store.with(|store| derived(store.view(), document, COLLECTION, &first));
        let Message::SnapshotDerived { collection, epoch, derived: DerivedSnapshot { snapshot, selection, from_revision, .. }, .. } = &message
        else {
            panic!("{message:?}")
        };
        // What the worker makes of its own last snapshot, before the store has
        // shown that.
        let (next, change) = second.from_snapshot(&SYNTHETIC_APP.collections[0], snapshot);
        let selection = CollectionSelection { generation: next.generation(), ..selection.clone() };
        let next = DerivedSnapshot { snapshot: next, change, selection, from_revision: *from_revision };
        let next = Message::SnapshotDerived { document, collection: *collection, epoch: *epoch, derived: next };
        rig.store.inbox().post(message);
        rig.store.inbox().post(next);

        rig.store.run_turn(&mut sink);
        let turn = sink.turns.last().unwrap();
        let [composed] = &turn.transitions[..] else { panic!("{turn:?}") };
        assert_eq!(composed.from, shown, "from what was shown before the first");
        assert_eq!(rig.store.with(|store| store.view().snapshot(document, COLLECTION).unwrap().generation()), composed.to.generation());
        assert_eq!(kind_of(&composed.change), expected, "{first:?} then {second:?}");
        shown = composed.to.generation();
    }
}

fn kind_of(change: &CollectionChange) -> (&'static str, usize) {
    match change {
        CollectionChange::CellsChanged(spans) => ("cells", spans.len()),
        CollectionChange::Spliced(splices) => ("spliced", splices.len()),
        CollectionChange::Permuted => ("permuted", 0),
        CollectionChange::Rebuilt => ("rebuilt", 0),
    }
}

#[test]
fn published_documents_are_read_elsewhere_and_go_when_the_document_does() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let document = rig.open("/a.zip");
    let inbox = rig.store.inbox().clone();
    let first = inbox.publication(document).unwrap();
    assert_eq!(first.browser.child_count(None), 0);

    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(10).snapshot();
    inbox.post(rig.store.with(|store| rebuilt(store.view(), document, COLLECTION, rows)));
    rig.store.run_turn(&mut RecordingSink::default());
    let elsewhere = inbox.clone();
    let (entries, revision) = std::thread::spawn(move || {
        let read = elsewhere.publication(document).unwrap();
        (read.entries.entry_count(), read.revision)
    })
    .join()
    .unwrap();
    assert_eq!(entries, 10);
    assert!(revision > first.revision);

    rig.store.dispatch(Intent::CloseRequested { documents: vec![document] });
    assert!(inbox.publication(document).is_none());
}

#[test]
fn a_request_from_another_thread_is_answered() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let inbox = rig.store.inbox().clone();
    let caller = std::thread::spawn(move || inbox.request(rename(RequestOrigin::Automation)).wait());
    while !caller.is_finished() {
        rig.store.run_turn(&mut RecordingSink::default());
        std::thread::yield_now();
    }
    assert_eq!(caller.join().unwrap(), Ok(OperationCompletion::Done));
}

#[test]
fn a_request_that_starts_a_job_names_it_before_the_job_ends() {
    let mut work = list_job(None, JobPromptRoute::Interactive);
    work.operation = OPERATION_EXTRACT;
    let rig = Rig::new(RecordingApplication { jobs_on_perform: [work].into(), ..Default::default() }, StoreTuning::default());

    let pending = rig.store.inbox().request(rename(RequestOrigin::DragAndDrop));
    assert_eq!(pending.jobs(), [], "nothing has been started yet");
    let waiting = std::thread::spawn({
        let pending = pending.clone();
        move || pending.wait()
    });

    rig.store.run_turn(&mut RecordingSink::default());
    let [AwaitedJob { job, begun_by_this_request: true }] = pending.jobs()[..] else { panic!("the job has started: {:?}", pending.jobs()) };
    assert_eq!(pending.outcome(), None, "and has not ended");
    assert!(!waiting.is_finished());

    // What a dead drag does with it (0010 D5.6).
    rig.executor.take();
    rig.store.inbox().request(Intent::JobControlRequested { job, control: JobControl::Cancel });
    rig.store.inbox().post(Message::JobEnded { job, end: completed(2), archive: None });
    rig.store.run_turn(&mut RecordingSink::default());
    assert!(matches!(rig.executor.take()[..], [Effect::CommandJob { job: told, .. }] if told == job));
    let ending = OperationCompletion::JobEnded(StoreJobEnding::Completed { entries_left_out: 2, account: JobAccountCounts { left_out: 2, ..JobAccountCounts::NONE } });
    assert_eq!(waiting.join().unwrap(), Ok(ending));
}

/// All the way round: from a platform's button or a dialog, by the executor, to the job, and back
/// by the observer that the job's host was given (0012 C8; 0008 §3).
#[test]
fn a_question_and_a_control_go_to_the_job_and_what_it_does_comes_back() {
    let rig = Rig::new(RecordingApplication { jobs_on_notice: [list_job(None, JobPromptRoute::Interactive)].into(), ..Default::default() }, StoreTuning::default());
    rig.open("/a.zip");
    let job = rig.store.with(|store| store.view().jobs().next().unwrap().0);
    let observer = rig.store.inbox().observer(job);
    let turn = |rig: &Rig| rig.store.run_turn(&mut RecordingSink::default());
    let told = |rig: &Rig| -> Vec<_> {
        let command = |effect| if let Effect::CommandJob { job: told, command } = effect { assert_eq!(told, job); Some(command) } else { None };
        rig.executor.take().into_iter().filter_map(command).collect()
    };
    turn(&rig);

    let question = JobPromptQuestion::Password { for_entry: None, attempt: 1 };
    observer.event(&JobEvent::PromptRaised(JobPrompt { id: JobPromptId(7), question }));
    assert_eq!(rig.store.with(|store| store.view().prompts().count()), 0, "not before its turn");
    turn(&rig);
    let prompt = rig.store.with(|store| store.view().prompts().next().unwrap().0);
    let password = JobPromptAnswer::Password { password: JobPassword("open sesame".to_owned()), scope: JobPromptScope::ThisOne };
    rig.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Job(password.clone()) });
    assert_eq!(told(&rig), [JobCommand::Answer { prompt: JobPromptId(7), answer: password }]);

    let state = |rig: &Rig| rig.store.with(|store| store.view().job(job).map(|job| (job.state.clone(), job.control_pending, job.ending.clone()))).unwrap();
    for (control, reached) in [
        (JobControl::Pause, JobState::Paused { by: JobPauseOrigin::Command }),
        (JobControl::Resume, JobState::Running),
        (JobControl::Cancel, JobState::Cancelling),
    ] {
        let before = state(&rig).0;
        rig.store.dispatch(Intent::JobControlRequested { job, control });
        assert_eq!(state(&rig), (before, Some(control), None), "shown as asked for, and not as done");
        assert_eq!(told(&rig), [JobCommand::from(control)]);
        observer.event(&JobEvent::StateChanged(reached.clone()));
        turn(&rig);
        assert_eq!(state(&rig), (reached, None, None));
    }
    observer.ended(&JobEnd::Reported(JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris: vec![] }), None);
    turn(&rig);
    assert_eq!(state(&rig).2, Some(StoreJobEnding::Cancelled { in_place: Default::default(), left_behind: None }));
}

/// 0007 D4.6: what a script waits for is that the archive is listed, not that the first worker
/// survives it.
#[test]
fn whoever_waits_for_a_listing_waits_for_the_one_that_takes_its_place() {
    // Ids are counted up from 1, so the document that is about to open is known.
    let document = common::Bench::new(RecordingApplication::default()).open("/a.zip");
    let work = list_job(Some(document), JobPromptRoute::Interactive);
    let rig = Rig::new(RecordingApplication { jobs_on_perform: [work].into(), ..Default::default() }, StoreTuning::default());
    assert_eq!(rig.open("/a.zip"), document);
    let store = &rig.store;
    let pending = store.inbox().request(rename(RequestOrigin::Automation));
    store.run_turn(&mut RecordingSink::default());
    let first = pending.jobs()[0].job;

    let candidate = Some(BackendCandidate::Backend(BackendId("x".to_owned())));
    let end = ArchiveJobEnd::worker_died(JobWorkerExit::Signal(11), candidate, None, String::new());
    store.inbox().post(job_ended(first, end));
    store.run_turn(&mut RecordingSink::default());
    assert_eq!(pending.outcome(), None, "it is still being done");
    let [AwaitedJob { job: second, begun_by_this_request: true }] = pending.jobs()[..] else { panic!("{:?}", pending.jobs()) };
    assert_ne!(first, second, "a caller that has lost interest cancels this one");
    store.inbox().post(Message::JobEnded { job: second, end: completed(0), archive: None });
    store.run_turn(&mut RecordingSink::default());
    assert_eq!(pending.outcome(), Some(Ok(OperationCompletion::JobEnded(StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE }))));
}

#[test]
fn whoever_waits_for_a_store_that_goes_away_is_told() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let inbox = rig.store.inbox().clone();
    let queued = inbox.request(rename(RequestOrigin::Automation));
    drop(rig);
    let late = inbox.request(rename(RequestOrigin::Automation));

    std::thread::spawn(move || {
        for pending in [queued, late] {
            let refusal = pending.wait().unwrap_err();
            assert_eq!((refusal.operation, refusal.reason), (OPERATION_RENAME, OperationRefusalReason::NotNow));
        }
    })
    .join()
    .unwrap();
}

#[test]
#[should_panic(expected = "was called on the UI thread")]
fn waiting_on_the_ui_thread_is_refused() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let _ = rig.store.inbox().request(rename(RequestOrigin::Automation)).wait();
}

thread_local! {
    static WOKEN: std::cell::RefCell<Option<StoreHandle>> = const { std::cell::RefCell::new(None) };
}

/// What `g_main_context_invoke` does when called on its own thread.
#[derive(Debug)]
struct InlineWaker;

impl UiThreadWaker for InlineWaker {
    fn wake(&self) {
        if let Some(store) = WOKEN.with_borrow(Clone::clone) {
            store.run_turn(&mut RecordingSink::default());
        }
    }
}

#[test]
#[should_panic(expected = "A waker must return first")]
fn a_waker_that_runs_the_turn_inline_is_caught() {
    let state = AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, NONCE), application: RecordingApplication::default() };
    let inbox = StoreInbox::new(Arc::new(InlineWaker));
    let store = StoreHandle::new(Store::new(state, Box::new(RecordingExecutor::default()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox, StoreTuning::default()));
    store.run_turn(&mut RecordingSink::default());
    WOKEN.set(Some(store.clone()));
    store.dispatch(toggle());
}

#[test]
#[should_panic(expected = "already belongs to a store")]
fn an_inbox_has_one_store() {
    let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
    let make = || {
        let state = AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, NONCE), application: RecordingApplication::default() };
        Store::new(state, Box::new(RecordingExecutor::default()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox.clone(), StoreTuning::default())
    };
    let _first = make();
    let _second = make();
}

#[test]
fn an_update_over_budget_is_recorded_with_its_input() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning { update_budget: Duration::ZERO, ..Default::default() });
    rig.store.dispatch(toggle());
    let said: Vec<_> = rig.store.with(|store| store.diagnostics().map(ToString::to_string).collect());
    assert!(said[0].contains("Intent::ActionInvoked"), "{said:?}");
}

#[test]
fn observables_are_derived_before_the_first_turn() {
    let derived = vec![(diogenes_ui_model::Observable::new(PROTECTED.id()), StoredCellValue::Flag(true))];
    let rig = Rig::new(RecordingApplication { derived, ..Default::default() }, StoreTuning::default());
    assert!(rig.store.read(PROTECTED, None));
    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);
    assert_eq!(sink.turns[0].changed, [(None, PROTECTED.id())]);
}

/// An event loop that ran while the store was being read has used up the wake.
/// If nobody asked for another, none would ever come again.
#[test]
fn a_turn_missed_while_the_store_was_read_is_made_up_for() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);
    rig.store.dispatch(toggle());
    let wakes = rig.waker.wakes();

    rig.store.with(|_| rig.store.with(|_| rig.store.run_turn(&mut sink)));
    assert_eq!(sink.turns.len(), 1);
    assert_eq!(rig.waker.wakes(), wakes + 1, "one, when the outermost read is over");
    rig.store.run_turn(&mut sink);
    assert_eq!(sink.turns.len(), 2);

    rig.store.dispatch(toggle());
    assert_eq!(rig.waker.wakes(), wakes + 2);
}

/// Notes whether the caller had its answer when the effects were handed over.
#[derive(Debug)]
struct WatchingExecutor {
    pending: Rc<RefCell<Option<PendingOutcome>>>,
    answered: Rc<RefCell<Vec<bool>>>,
}

impl EffectExecutor for WatchingExecutor {
    fn execute(&mut self, _: Effect, _: StoreView<'_>) {
        self.answered.borrow_mut().extend(self.pending.borrow().iter().map(|pending| pending.outcome().is_some()));
    }
}

/// An answer sends another thread off to read. What it was told of must be
/// published by then, so the answer is the last thing an input causes.
#[test]
fn a_caller_is_answered_after_everything_else() {
    let (pending, answered) = (Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Vec::new())));
    let executor = WatchingExecutor { pending: pending.clone(), answered: answered.clone() };
    let state = AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, NONCE), application: RecordingApplication::default() };
    let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
    let store = StoreHandle::new(Store::new(state, Box::new(executor), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox.clone(), StoreTuning::default()));
    // Closing has an effect, and is done at once.
    store.dispatch(open("/0.zip", RequestOrigin::Automation));
    let closed = store.with(|store| store.view().documents().next()).unwrap();
    answered.borrow_mut().clear();
    *pending.borrow_mut() = Some(inbox.request(Intent::CloseRequested { documents: vec![closed] }));
    store.run_turn(&mut RecordingSink::default());
    assert_eq!(*answered.borrow(), [false]);
    assert_eq!(pending.borrow().as_ref().unwrap().outcome(), Some(Ok(OperationCompletion::Done)));

    *pending.borrow_mut() = Some(inbox.request(open("/a.zip", RequestOrigin::Automation)));
    store.run_turn(&mut RecordingSink::default());
    assert!(matches!(pending.borrow().as_ref().unwrap().outcome(), Some(Ok(OperationCompletion::ForEach(items))) if items.len() == 1));
    let document = store.with(|store| store.view().documents().next()).unwrap();
    assert!(inbox.publication(document).is_some());
}

// ---- what only the platform can do (0017 item 4) --------------------------------------------

#[test]
fn what_an_action_presents_is_asked_of_the_platform_once() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let document = rig.open("/a.zip");
    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);
    assert_eq!(sink.turns[0].platform_requests, [], "a new document is seen among the documents");

    rig.store.dispatch(Intent::ActionInvoked { action: ACTION_ABOUT, context: ActionContext::of_document(document) });
    rig.open_and_see("/a.zip", &mut sink);
    let requests = |sink: &RecordingSink| sink.turns.iter().flat_map(|turn| turn.platform_requests.clone()).collect::<Vec<_>>();
    let carry_out = StorePlatformRequest::CarryOut { action: ACTION_ABOUT, document: Some(document) };
    let served = StorePlatformRequest::OpenServed { items: vec![(common::file("/a.zip"), diogenes_store::OpenedDocument::AlreadyOpen(document))] };
    let once = [carry_out, StorePlatformRequest::BringForward { document }, served.clone()];
    assert_eq!(requests(&sink), once);

    // It is asked to come forward, and closes before the platform hears of it.
    rig.store.dispatch(open("/a.zip", RequestOrigin::FileManager));
    let inbox = rig.store.inbox().clone();
    inbox.dispatch(Intent::CloseRequested { documents: vec![document] });
    rig.store.run_turn(&mut sink);
    assert_eq!(requests(&sink)[once.len()..], [served], "there is no window left to bring forward");
}

/// Two windows, and the turn that closes one has something to say of the other.
#[test]
fn what_a_turn_says_of_one_document_stays_when_another_closes() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning::default());
    let (kept, closed) = (rig.open("/a.zip"), rig.open("/b.zip"));
    let mut sink = RecordingSink::default();
    rig.store.run_turn(&mut sink);

    // A selection in a snapshot that is not shown: the toolkit is to be given the store's back.
    let mislaid = rig.store.with(|store| store.view().snapshot(closed, COLLECTION).unwrap().generation());
    for (document, generation) in [(kept, mislaid), (closed, rig.store.with(|store| store.view().snapshot(kept, COLLECTION).unwrap().generation()))] {
        let edit = SelectionEdit::ReplaceAll(Default::default());
        rig.store.dispatch(Intent::SelectionEdited { document, collection: COLLECTION, generation, edit });
    }
    for path in ["/a.zip", "/b.zip"] {
        rig.store.dispatch(open(path, RequestOrigin::FileManager));
    }
    // After both of these, in the same turn: they waited to know where the files are.
    rig.store.inbox().dispatch(Intent::CloseRequested { documents: vec![closed] });
    rig.store.run_turn(&mut sink);
    let said = sink.turns.last().unwrap();
    assert_eq!(said.selections_set_by_store, [(kept, COLLECTION)]);
    let forward: Vec<_> = said.platform_requests.iter().filter(|request| matches!(request, StorePlatformRequest::BringForward { .. })).collect();
    assert_eq!(forward, [&StorePlatformRequest::BringForward { document: kept }]);
}
