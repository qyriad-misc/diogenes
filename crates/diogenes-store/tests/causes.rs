//! What an application may cause (`StoreUpdateScope`, 0011 D5), each by itself, and what the store
//! keeps for whoever maintains one. Through `update`, but for the log's bound, which a store has.

mod common;

use common::{Rig, file, list_job};
use diogenes_store::job::{JobCommand, JobControl, JobPromptRoute};
use diogenes_store::testing::{answer_of_nothing_more, 
    ACTION_RESET_NAME, COLLECTION, CountingWaker, OPERATION_RENAME, PARAM_NAME, QUESTION_KEEP, RecordingApplication, RecordingExecutor, RecordingSink, SYNTHETIC_APP, SyntheticCollection, rebuilt, update_where_each_is_where_it_says,
};
use diogenes_store::{
    ActionContext, AppState, ChangeSet, ComputedParamRequest, DocumentFileEvent, DocumentId, Effect, Intent, JobWork, Message, NoticeAnswer, ObservableWriter, OperationCall, OperationOutcome, OperationRefusal,
    OperationRefusalReason, OperationSubject, ParamValue, PhraseArguments, PromptAnswer, RequestAttendance, RequestOrigin, SnapshotRow, Store, StoreApplication, StoreDiagnostic, StoreHandle, StoreInbox, StoreInput, StoreNotice, StoreState,
    StoreTuning, StoreUpdateScope, StoreView,
};

type Script = fn(&mut StoreUpdateScope<'_>);

/// Does the next thing in its script whenever it hears of something.
#[derive(Debug, Default)]
struct ScriptedApplication {
    script: Vec<Script>,
}

impl StoreApplication for ScriptedApplication {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        scope.open_document(file("/performed.zip"), call.origin, None);
        OperationOutcome::Completed
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        panic!("{request:?}")
    }

    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        if !self.script.is_empty() {
            self.script.remove(0)(scope);
        }
        answer_of_nothing_more(notice)
    }

    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, _: &mut ObservableWriter<'_>) {}
}

/// Opens a file for each step of the script, and answers with what the steps came to.
fn after(script: &[Script]) -> (AppState<ScriptedApplication>, Vec<Effect>) {
    let store = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE);
    let mut state = AppState { store, application: ScriptedApplication { script: script.to_vec() } };
    let mut effects = Vec::new();
    for (nth, _) in script.iter().enumerate() {
        let input = StoreInput::Intent(common::open(&format!("/{nth}.zip"), RequestOrigin::FileManager));
        effects = update_where_each_is_where_it_says(&mut state, input, &mut ChangeSet::new(&SYNTHETIC_APP));
    }
    (state, effects)
}

fn newest_job(scope: &StoreUpdateScope<'_>) -> diogenes_store::job::JobId {
    scope.view().jobs().last().unwrap().0
}

#[test]
fn a_job_is_told_what_the_application_says() {
    let start: Script = |scope| {
        scope.start_job(list_job(None, JobPromptRoute::Interactive));
    };
    let (state, effects) = after(&[start, |scope| scope.command_job(newest_job(scope), JobCommand::Pause)]);
    let (job, known) = state.store.view().jobs().next().unwrap();
    assert!(matches!(effects[..], [Effect::CommandJob { job: told, command: JobCommand::Pause }] if told == job), "{effects:?}");
    assert_eq!(known.control_pending, Some(JobControl::Pause), "shown at once, as when a person asks");
}

/// 0027 item 5.3. A request is refused before the app hears of it; this is for what the app thinks of
/// by itself.
#[test]
fn the_app_opens_nothing_while_it_is_quitting() {
    let (mut state, _) = after(&[|scope| {
        scope.start_job(list_job(None, JobPromptRoute::Interactive));
    }]);
    let closing: Script = |scope| {
        let by = diogenes_store::OperationOrigin::Requested { origin: RequestOrigin::FileManager };
        let resolution = scope.open_document(file("/late.zip"), by, None);
        assert_eq!(resolution.document, diogenes_store::OpenedDocument::NotOpen);
    };
    state.application.script = vec![closing];
    let feed = |state: &mut AppState<ScriptedApplication>, intent| update_where_each_is_where_it_says(state, StoreInput::Intent(intent), &mut ChangeSet::new(&SYNTHETIC_APP));
    feed(&mut state, Intent::QuitRequested { attendance: RequestAttendance::Attended });
    let (prompt, _) = state.store.view().prompts().next().unwrap();
    feed(&mut state, Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
    assert!(state.application.script.is_empty(), "it was told that its document closes");
    assert_eq!(state.store.view().documents().count(), 0);
    assert_eq!(state.store.diagnostics().cloned().collect::<Vec<_>>(), [StoreDiagnostic::NotOpenedWhileQuitting { location: file("/late.zip") }]);
}

#[test]
fn a_job_that_nothing_says_a_word_for_is_started_and_told_of() {
    let (state, effects) = after(&[|scope| {
        let work = JobWork { operation: OPERATION_RENAME, ..list_job(None, JobPromptRoute::Interactive) };
        scope.start_job(work);
        scope.start_job(list_job(None, JobPromptRoute::Interactive));
    }]);
    assert_eq!(common::started(&effects).len(), 2);
    let job = state.store.view().jobs().next().unwrap().0;
    let said: Vec<_> = state.store.diagnostics().cloned().collect();
    assert_eq!(said, [StoreDiagnostic::JobWithoutActivity { job, operation: OPERATION_RENAME }], "of the one that is not declared `AsJob`");
}

#[test]
fn a_document_the_application_closes_goes_with_all_that_is_about_it() {
    let close: Script = |scope| {
        let first = scope.view().documents().next().unwrap();
        scope.close_document(first);
        assert_eq!(scope.view().location(first), None);
        scope.close_document(first);
    };
    let ask: Script = |scope| {
        let first = scope.view().documents().next();
        scope.ask(QUESTION_KEEP, PhraseArguments::NONE, first);
    };
    let (state, effects) = after(&[ask, close]);
    let view = state.store.view();
    assert_eq!(view.documents().map(|document| view.location(document).unwrap().clone()).collect::<Vec<_>>(), [file("/1.zip")]);
    assert_eq!(view.prompts().count(), 0);
    assert!(matches!(effects[..], [Effect::Derive(_)]), "its workers forget it: {effects:?}");
    let said: Vec<_> = state.store.diagnostics().collect();
    let [StoreDiagnostic::UnknownDocument { input: "StoreUpdateScope::close_document", .. }] = said[..] else { panic!("only of the second time: {said:?}") };
}

/// Asked after the closing, when a job has ended, say: no window is that document's any more, as with a
/// job's question (0027 item 2.3).
#[test]
fn a_question_about_a_closed_document_names_none() {
    let asked_about = |closes: bool| {
        let step: Script = if closes {
            |scope| {
                let document = scope.view().documents().next().unwrap();
                scope.close_document(document);
                scope.ask(QUESTION_KEEP, PhraseArguments::NONE, Some(document));
            }
        } else {
            |scope| {
                let document = scope.view().documents().next();
                scope.ask(QUESTION_KEEP, PhraseArguments::NONE, document);
            }
        };
        let (state, _) = after(&[step]);
        let (prompt, _) = state.store.view().prompts().next().expect("it is asked all the same");
        state.store.view().prompt_document(prompt).is_some()
    };
    assert!(asked_about(false));
    assert!(!asked_about(true));
}

#[test]
fn a_question_that_needs_no_answer_any_more_is_taken_back() {
    let (state, _) = after(&[|scope| {
        let [first, second] = [(); 2].map(|()| scope.ask(QUESTION_KEEP, PhraseArguments::NONE, None));
        scope.withdraw(first);
        assert_eq!(scope.view().prompts().map(|(prompt, _)| prompt).collect::<Vec<_>>(), [second]);
        scope.withdraw(first);
    }]);
    assert_eq!(state.store.view().prompts().count(), 1);
    assert_eq!(state.store.diagnostics().count(), 0);
}

/// 0021 item 3.2. What an action opens is beside the document whose window it was invoked in, also
/// when a question came between; what a script opens is beside none.
#[test]
fn what_an_operation_opens_is_beside_the_window_it_was_asked_in() {
    let (mut state, _) = after(&[|_| {}, |_| {}]);
    let mut give = |intent| update_where_each_is_where_it_says(&mut state, StoreInput::Intent(intent), &mut ChangeSet::new(&SYNTHETIC_APP));
    let first = common::Bench::new(RecordingApplication::default()).open("/0.zip");
    give(Intent::ActionInvoked { action: ACTION_RESET_NAME, context: ActionContext::of_document(first) });
    let arguments = vec![(PARAM_NAME, ParamValue::Text("x".to_owned()))];
    give(Intent::OperationRequested { operation: OPERATION_RENAME, subject: OperationSubject::Document(first), arguments, origin: RequestOrigin::Automation });
    let opened = |state: &AppState<ScriptedApplication>| {
        let view = state.store.view();
        let document = view.document_at(&file("/performed.zip")).unwrap();
        (document, view.opening(document).unwrap().asked_beside)
    };
    let (by_script, beside) = opened(&state);
    assert_eq!(beside, None);

    update_where_each_is_where_it_says(&mut state, StoreInput::Intent(Intent::CloseRequested { documents: vec![by_script] }), &mut ChangeSet::new(&SYNTHETIC_APP));
    let (prompt, _) = state.store.view().prompts().next().unwrap();
    update_where_each_is_where_it_says(&mut state, StoreInput::Intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed }), &mut ChangeSet::new(&SYNTHETIC_APP));
    assert_eq!(opened(&state).1, Some(first));
    assert_eq!(state.store.view().location(first), Some(&file("/0.zip")), "the same id in any store");
}

// ---- what is kept, and how it reads -----------------------------------------------------------

#[test]
fn the_latest_diagnostics_are_kept_and_the_others_are_counted() {
    let rig = Rig::new(RecordingApplication::default(), StoreTuning { diagnostics_kept: 3, update_budget: std::time::Duration::MAX, ..Default::default() });
    let gone: Vec<DocumentId> = (0..5).map(|nth| rig.open(&format!("/{nth}.zip"))).collect();
    rig.store.dispatch(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    let close = |document: &DocumentId| rig.store.dispatch(Intent::CloseRequested { documents: vec![*document] });
    let kept = || {
        rig.store.with(|store| {
            let of = |said: &StoreDiagnostic| match said {
                StoreDiagnostic::UnknownDocument { document, .. } => *document,
                other => panic!("{other:?}"),
            };
            (store.diagnostics().map(of).collect::<Vec<_>>(), store.diagnostics_forgotten())
        })
    };
    gone[..3].iter().for_each(close);
    assert_eq!(kept(), (gone[..3].to_vec(), 0));
    gone[3..].iter().for_each(close);
    assert_eq!(kept(), (gone[2..].to_vec(), 2), "a sink that logs them knows how many it has missed");
}

#[test]
fn a_refusal_names_its_operation_if_it_is_of_one() {
    let refusal = |operation| OperationRefusal { operation, reason: OperationRefusalReason::NotNow, message: "It is too late.".to_owned() };
    assert_eq!(refusal(OPERATION_RENAME).to_string(), "`rename` was refused: It is too late.");
    assert_eq!(refusal(diogenes_ui_model::OperationId("")).to_string(), "It is too late.", "of a request to close, say");
}

#[test]
fn a_folder_is_open_only_if_somebody_opened_it() {
    let mut bench = common::Bench::new(RecordingApplication::default());
    let document = bench.open("/a.zip");
    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(20).folder_every(5).snapshot();
    let shown = rebuilt(bench.view(), document, COLLECTION, rows);
    bench.message(shown);
    let snapshot = bench.view().shared_snapshot(document, COLLECTION).unwrap();
    let folders: Vec<_> = (0..snapshot.child_count(None)).map(|row| snapshot.child_at(None, SnapshotRow::new(row))).filter(|entry| snapshot.is_expandable(*entry)).collect();
    let is_open = |bench: &common::Bench| folders.iter().map(|folder| bench.view().is_expanded(document, COLLECTION, *folder)).collect::<Vec<_>>();
    assert!(folders.len() > 1 && !is_open(&bench).contains(&true));
    bench.intent(Intent::ExpansionChanged { document, collection: COLLECTION, entry: folders[1], expanded: true });
    assert_eq!(is_open(&bench).iter().filter(|open| **open).count(), 1);
    assert!(is_open(&bench)[1]);
}

/// Where the application lost the time, by the name that is in its own `match`.
#[test]
fn a_slow_notice_is_named() {
    const LONG: std::time::Duration = std::time::Duration::from_millis(5);
    let script: Vec<Script> = vec![|_| std::thread::sleep(LONG), |_| {}, |_| std::thread::sleep(LONG)];
    let state = AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE), application: ScriptedApplication { script } };
    let inbox = StoreInbox::new(std::sync::Arc::new(CountingWaker::default()));
    let store = StoreHandle::new(Store::new(state, Box::new(RecordingExecutor::default()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox, StoreTuning { update_budget: LONG, ..Default::default() }));
    store.dispatch(common::open("/a.zip", RequestOrigin::FileManager));
    let document = store.with(|store| store.view().documents().next()).unwrap();
    store.inbox().post(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged });
    store.run_turn(&mut RecordingSink::default());
    store.dispatch(Intent::CloseRequested { documents: vec![document] });

    let slow = |said: &StoreDiagnostic| match said {
        StoreDiagnostic::UpdateOverBudget { application, .. } if application.longest_took >= LONG => Some(application.longest.to_string()),
        _ => None,
    };
    let slow: Vec<_> = store.with(|store| store.diagnostics().filter_map(slow).collect());
    assert_eq!(slow, ["`notice` (`OpenResolved`)", "`notice` (`DocumentClosing`)"]);
}
