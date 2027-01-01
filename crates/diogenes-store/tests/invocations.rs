//! An action, from the gesture to the app's `perform` or to nothing: what is
//! bound, what is asked, and in which order (0011 D4.1; 0002 D7.2).

mod common;

use common::{Bench, Rig, list_job, open, rename, started};
use diogenes_store::job::{JobId, JobPromptRoute};
use diogenes_store::testing::{
    ACTION_EXTRACT_SELECTED, ACTION_OPEN, ACTION_RESET_NAME, COLLECTION, OPERATION_EXTRACT, OPERATION_OPEN, OPERATION_RENAME, PARAM_DESTINATION,
    PARAM_ENTRIES, PARAM_FILE, PARAM_NAME, PARAM_OVERWRITE, PARAM_PASSWORD, RecordedApplicationCall, RecordedOperationThing, RecordingApplication, RecordingSink,
    SYNTHETIC_APP, SyntheticCollection, rebuilt,
};
use diogenes_store::{
    ActionContext, ApplicationMethod, ApplicationShare, ComputedParamRequest, DocumentId, Intent, JobWorkEntries, ObservableWriter, OperationArguments,
    OperationCall, OperationCompletion, OperationOrigin, OperationOutcome, OperationRefusal, OperationRefusalReason, OperationSubject, ParamSecret, ParamValue,
    PromptAnswer, PromptId, PromptQuestion, RequestOrigin, SelectionEdit, SnapshotRow, StoreApplication, StoreDiagnostic, StoreInput, StoreNotice,
    StoreState, StoreTuning, StoreUpdateScope, StoreView,
};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, AppDefinition, ChoiceDeclaration, ChoiceId, MessageKey, OperationDeclaration, OperationTarget, ParamBinding, ParamBindingEntry,
    ParamConstant, ParamDeclaration, ParamDefault, ParamId, ParamType, TextRule,
};

fn invoke(action: ActionId, document: Option<DocumentId>) -> Intent {
    Intent::ActionInvoked { action, context: ActionContext { document, locations: vec![] } }
}

/// The one open question.
fn asked(bench: &Bench) -> (PromptId, PromptQuestion) {
    let open: Vec<_> = bench.view().prompts().map(|(prompt, question)| (prompt, question.clone())).collect();
    let [one] = &open[..] else { panic!("{open:?}") };
    one.clone()
}

fn answer(bench: &mut Bench, answer: PromptAnswer) {
    let (prompt, _) = asked(bench);
    bench.intent(Intent::PromptAnswered { prompt, answer });
}

fn performs(bench: &Bench) -> Vec<RecordedApplicationCall> {
    bench.state.application.calls.to_vec().into_iter().filter(|call| matches!(call, RecordedApplicationCall::Perform { .. })).collect()
}

fn files() -> (ParamId, ParamValue) {
    (PARAM_FILE, ParamValue::Files(vec!["/a.zip".into()]))
}

#[test]
fn an_action_that_asks_is_answered_and_then_performed() {
    let mut bench = Bench::new(RecordingApplication::default());
    bench.intent(invoke(ACTION_OPEN, None));
    let gather = PromptQuestion::Gather { action: ACTION_OPEN, asking: vec![PARAM_FILE], initial: vec![] };
    assert_eq!(asked(&bench).1, gather);
    assert_eq!(bench.state.application.calls, []);

    answer(&mut bench, PromptAnswer::Gathered(vec![files()]));
    let (_, PromptQuestion::Consequence { action: ACTION_OPEN, operation: OPERATION_OPEN, .. }) = asked(&bench) else {
        panic!("{:?}", asked(&bench))
    };
    assert_eq!(bench.state.application.calls, []);

    answer(&mut bench, PromptAnswer::Proceed);
    let arguments = OperationArguments::new(OPERATION_OPEN, vec![files()]);
    let origin = OperationOrigin::Invoked { action: ACTION_OPEN };
    assert_eq!(
        bench.state.application.calls,
        [RecordedApplicationCall::Perform { operation: OPERATION_OPEN, about: RecordedOperationThing::Application, arguments, origin }]
    );
    assert_eq!(bench.view().prompts().count(), 0);
    assert_eq!(bench.diagnostics(), []);
    assert_eq!(bench.state.application.calls.derivations(), 3, "once for each input");
}

#[test]
fn a_dismissed_question_ends_it_and_the_app_never_hears_of_it() {
    let mut bench = Bench::new(RecordingApplication::default());
    bench.intent(invoke(ACTION_OPEN, None));
    let (gathering, _) = asked(&bench);
    answer(&mut bench, PromptAnswer::Dismissed);
    assert_eq!(bench.view().prompts().count(), 0);

    bench.intent(invoke(ACTION_OPEN, None));
    answer(&mut bench, PromptAnswer::Gathered(vec![files()]));
    answer(&mut bench, PromptAnswer::Dismissed);
    assert_eq!(bench.view().prompts().count(), 0);
    assert_eq!(bench.state.application.calls, []);
    assert_eq!(bench.diagnostics(), []);

    // Nothing is left that a late click could set off.
    bench.intent(Intent::PromptAnswered { prompt: gathering, answer: PromptAnswer::Gathered(vec![files()]) });
    assert_eq!(bench.state.application.calls, []);
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::UnknownPrompt { prompt: gathering }]);
}

#[test]
fn an_action_that_asks_for_nothing_goes_straight_to_its_consequence() {
    let mut bench = Bench::new(RecordingApplication::default());
    bench.intent(invoke(ACTION_RESET_NAME, None));
    assert!(matches!(asked(&bench).1, PromptQuestion::Consequence { action: ACTION_RESET_NAME, .. }));
    answer(&mut bench, PromptAnswer::Proceed);
    let [RecordedApplicationCall::Perform { arguments, .. }] = &performs(&bench)[..] else { panic!() };
    assert_eq!(*arguments, OperationArguments::new(OPERATION_RENAME, vec![(PARAM_NAME, ParamValue::Text("untitled".into()))]));
}

fn bench_with_rows(application: RecordingApplication, entries: u32) -> (Bench, DocumentId) {
    let mut bench = Bench::new(application);
    let document = bench.open("/a.zip");
    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(entries).snapshot();
    let message = rebuilt(bench.view(), document, COLLECTION, rows);
    bench.message(message);
    (bench, document)
}

fn select(bench: &mut Bench, document: DocumentId, rows: std::ops::Range<u32>) {
    let generation = bench.view().snapshot(document, COLLECTION).unwrap().generation();
    let edit = SelectionEdit::ReplaceAll([(None, [SnapshotRow::new(rows.start)..SnapshotRow::new(rows.end)].into_iter().collect())].into());
    bench.intent(Intent::SelectionEdited { document, collection: COLLECTION, generation, edit });
}

/// Fixed and selected values first, then computed ones, each seeing what was
/// bound before it; the asked ones' defaults seed the dialog, in the order the
/// operation declares its parameters.
#[test]
fn values_are_bound_in_the_ruled_order_and_the_selection_is_the_one_there_was() {
    let beside = (PARAM_DESTINATION, ParamValue::Directory("/beside".into()));
    let application = RecordingApplication { computed: vec![beside.clone()], ..Default::default() };
    let (mut bench, document) = bench_with_rows(application, 100);
    select(&mut bench, document, 0..10);
    let selected = bench.view().selection(document, COLLECTION).unwrap();
    let summary = bench.view().selection_summary(document, COLLECTION);
    bench.intent(invoke(ACTION_EXTRACT_SELECTED, Some(document)));

    let entries = (PARAM_ENTRIES, ParamValue::Entries(JobWorkEntries::Selected(selected)));
    let overwrite = (PARAM_OVERWRITE, ParamValue::Flag(true));
    let origin = OperationOrigin::Invoked { action: ACTION_EXTRACT_SELECTED };
    let known = OperationArguments::new(OPERATION_EXTRACT, vec![entries.clone(), overwrite.clone()]);
    let compute =
        RecordedApplicationCall::ComputeParam { operation: OPERATION_EXTRACT, param: PARAM_DESTINATION, about: RecordedOperationThing::Document { document, named: None }, known, origin };
    assert_eq!(bench.state.application.calls.to_vec()[1..], [compute]);
    let (prompt, question) = asked(&bench);
    let asking = vec![PARAM_DESTINATION, PARAM_PASSWORD];
    // A password may be absent, so there is none to begin with.
    let initial = vec![beside];
    assert_eq!(question, PromptQuestion::Gather { action: ACTION_EXTRACT_SELECTED, asking, initial });
    assert_eq!(bench.view().prompt_document(prompt), Some(document));

    select(&mut bench, document, 50..100);
    let destination = (PARAM_DESTINATION, ParamValue::Directory("/out".into()));
    let password = (PARAM_PASSWORD, ParamValue::Secret(ParamSecret::new("hunter2".into())));
    answer(&mut bench, PromptAnswer::Gathered(vec![password.clone(), destination.clone()]));
    let (_, PromptQuestion::Consequence { affects, .. }) = asked(&bench) else { panic!() };
    assert_eq!(affects, summary);
    answer(&mut bench, PromptAnswer::Proceed);

    let arguments = OperationArguments::new(OPERATION_EXTRACT, vec![entries, destination, overwrite, password]);
    assert_eq!(performs(&bench), [RecordedApplicationCall::Perform { operation: OPERATION_EXTRACT, about: RecordedOperationThing::Document { document, named: None }, arguments, origin }]);
    assert!(!format!("{bench:?}").contains("hunter2"));
}

#[test]
fn a_default_nobody_can_compute_leaves_the_field_empty_and_says_so() {
    let (mut bench, document) = bench_with_rows(RecordingApplication::default(), 1);
    bench.intent(invoke(ACTION_EXTRACT_SELECTED, Some(document)));
    let (_, PromptQuestion::Gather { initial, .. }) = asked(&bench) else { panic!() };
    assert_eq!(initial, []);
    let [StoreDiagnostic::NoInitialValue { action: ACTION_EXTRACT_SELECTED, refusal }] = &bench.diagnostics()[..] else { panic!() };
    assert_eq!(refusal.reason, OperationRefusalReason::NoComputedValue { param: PARAM_DESTINATION });
}

/// 0042 section 4: whoever leaves an `Absent` one out, or says that there is none, is answered alike,
/// and the app is not asked to work it out.
#[test]
fn what_may_be_absent_reaches_the_app_as_not_given() {
    let computed = vec![(PARAM_ENTRIES, ParamValue::Entries(JobWorkEntries::All)), (PARAM_DESTINATION, ParamValue::Directory("/beside".into()))];
    let performed_with = |given: Vec<(ParamId, ParamValue)>| {
        let mut bench = Bench::new(RecordingApplication { computed: computed.clone(), ..Default::default() });
        let subject = OperationSubject::Document(bench.open("/a.zip"));
        bench.intent(Intent::OperationRequested { operation: OPERATION_EXTRACT, subject, arguments: given, origin: RequestOrigin::Automation });
        assert_eq!(bench.diagnostics(), []);
        let calls = bench.state.application.calls.to_vec();
        let asked_to_compute = |wanted| calls.iter().any(|call| matches!(call, RecordedApplicationCall::ComputeParam { param, .. } if *param == wanted));
        assert_eq!([PARAM_DESTINATION, PARAM_PASSWORD].map(asked_to_compute), [true, false]);
        let [RecordedApplicationCall::Perform { arguments, .. }] = &performs(&bench)[..] else { panic!("{calls:?}") };
        arguments.clone()
    };
    for given in [vec![], vec![(PARAM_PASSWORD, ParamValue::NotGiven)]] {
        let arguments = performed_with(given);
        assert_eq!(arguments.get(PARAM_PASSWORD), Some(&ParamValue::NotGiven));
        assert_eq!((arguments.is_given(PARAM_PASSWORD), arguments.secret(PARAM_PASSWORD)), (false, Ok(None)));
        assert!(arguments.is_given(PARAM_ENTRIES) && !arguments.is_given(PARAM_NAME));
    }
    let empty = ParamSecret::new(String::new());
    let arguments = performed_with(vec![(PARAM_PASSWORD, ParamValue::Secret(empty.clone()))]);
    assert_eq!((arguments.is_given(PARAM_PASSWORD), arguments.secret(PARAM_PASSWORD)), (true, Ok(Some(&empty))), "an empty one that is meant");

    // The same from a dialog.
    let (mut bench, document) = bench_with_rows(RecordingApplication::default(), 1);
    bench.intent(invoke(ACTION_EXTRACT_SELECTED, Some(document)));
    answer(&mut bench, PromptAnswer::Gathered(vec![(PARAM_PASSWORD, ParamValue::NotGiven), (PARAM_DESTINATION, ParamValue::Directory("/out".into()))]));
    answer(&mut bench, PromptAnswer::Proceed);
    let [RecordedApplicationCall::Perform { arguments, .. }] = &performs(&bench)[..] else { panic!() };
    assert_eq!(arguments.secret(PARAM_PASSWORD), Ok(None));
}

/// An app that did not expect it is refused by each typed getter, and nothing panics.
#[test]
fn no_getter_but_that_of_a_secret_takes_what_was_not_given() {
    let arguments = OperationArguments::new(OPERATION_RENAME, vec![(PARAM_NAME, ParamValue::NotGiven)]);
    let refusals = [
        arguments.files(PARAM_NAME).map(drop),
        arguments.directory(PARAM_NAME).map(drop),
        arguments.new_file(PARAM_NAME).map(drop),
        arguments.entries(PARAM_NAME).map(drop),
        arguments.entries_or_all(PARAM_NAME).map(drop),
        arguments.flag(PARAM_NAME).map(drop),
        arguments.choice(PARAM_NAME).map(drop),
        arguments.number(PARAM_NAME).map(drop),
        arguments.text(PARAM_NAME).map(drop),
    ];
    for refused in refusals {
        assert_eq!(refused.unwrap_err().reason, OperationRefusalReason::BadArgument { param: PARAM_NAME });
    }
    assert_eq!(arguments.text(PARAM_NAME).unwrap_err().message, "The parameter `name` of `rename` was left out, and text is needed here.");
}

/// Nobody but the definition says that nothing is needed.
#[test]
fn what_needs_a_value_is_not_given_nothing() {
    let requested = |operation, param| {
        let mut bench = Bench::new(RecordingApplication::default());
        let arguments = vec![(param, ParamValue::NotGiven)];
        let subject = OperationSubject::Document(bench.open("/a.zip"));
        bench.intent(Intent::OperationRequested { operation, subject, arguments, origin: RequestOrigin::Automation });
        assert_eq!(performs(&bench), []);
        let [StoreDiagnostic::OperationRefused(refusal)] = &bench.diagnostics()[..] else { panic!("{:?}", bench.diagnostics()) };
        assert_eq!(refusal.reason, OperationRefusalReason::BadArgument { param });
        refusal.message.clone()
    };
    // Required, with a constant for a default, and computed.
    assert_eq!(requested(OPERATION_RENAME, PARAM_NAME), "The parameter `name` was given as nothing, and takes Text(FreeText).");
    requested(OPERATION_EXTRACT, PARAM_OVERWRITE);
    requested(OPERATION_EXTRACT, PARAM_DESTINATION);

    // What the app works out is a value, or it refuses.
    let mut bench = Bench::new(RecordingApplication { computed: vec![(PARAM_ENTRIES, ParamValue::NotGiven)], ..Default::default() });
    let subject = OperationSubject::Document(bench.open("/a.zip"));
    bench.intent(Intent::OperationRequested { operation: OPERATION_EXTRACT, subject, arguments: vec![], origin: RequestOrigin::Automation });
    assert_eq!(performs(&bench), []);
    let said = bench.diagnostics();
    assert!(said.iter().any(|said| matches!(said, StoreDiagnostic::ComputedValueDoesNotFit { param: PARAM_ENTRIES, .. })), "{said:?}");

    // Nor does whoever is asked.
    let mut bench = Bench::new(RecordingApplication::default());
    bench.intent(invoke(ACTION_OPEN, None));
    let before = asked(&bench);
    answer(&mut bench, PromptAnswer::Gathered(vec![(PARAM_FILE, ParamValue::NotGiven)]));
    assert_eq!(asked(&bench), before);
    assert!(matches!(bench.diagnostics()[..], [StoreDiagnostic::InvocationAnswerDoesNotFit { .. }]));
}

#[test]
fn an_answer_that_does_not_fit_leaves_the_question_open() {
    let mut bench = Bench::new(RecordingApplication::default());
    bench.intent(invoke(ACTION_OPEN, None));
    let before = asked(&bench);
    let wrong = [
        PromptAnswer::Gathered(vec![]),
        PromptAnswer::Gathered(vec![files(), files()]),
        PromptAnswer::Gathered(vec![(PARAM_FILE, ParamValue::Files(vec![]))]),
        PromptAnswer::Gathered(vec![files(), (PARAM_NAME, ParamValue::Flag(true))]),
        PromptAnswer::Proceed,
        PromptAnswer::Chose(diogenes_ui_model::ChoiceId("keep")),
    ];
    let mistakes = wrong.len();
    for wrong in wrong {
        answer(&mut bench, wrong);
        assert_eq!(asked(&bench), before);
    }
    let said = bench.diagnostics();
    assert_eq!(said.len(), mistakes);
    assert!(said.iter().all(|said| matches!(said, StoreDiagnostic::InvocationAnswerDoesNotFit { .. })), "{said:?}");

    // It can still be answered, and so can the one after it be answered wrongly.
    answer(&mut bench, PromptAnswer::Gathered(vec![files()]));
    answer(&mut bench, PromptAnswer::Gathered(vec![files()]));
    answer(&mut bench, PromptAnswer::Proceed);
    assert_eq!(performs(&bench).len(), 1);
}

#[test]
fn what_waits_for_an_answer_goes_with_its_document() {
    let (mut bench, document) = bench_with_rows(RecordingApplication::default(), 1);
    bench.intent(invoke(ACTION_EXTRACT_SELECTED, Some(document)));
    bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert_eq!(bench.view().prompts().count(), 0);
    assert_eq!(performs(&bench), []);
}

#[test]
fn a_selection_needs_a_document_to_be_in() {
    let mut bench = Bench::new(RecordingApplication::default());
    bench.intent(invoke(ACTION_EXTRACT_SELECTED, None));
    assert_eq!(bench.view().prompts().count(), 0);
    let [StoreDiagnostic::OperationRefused(refusal)] = &bench.diagnostics()[..] else { panic!() };
    assert_eq!((refusal.operation, refusal.reason), (OPERATION_EXTRACT, OperationRefusalReason::BadSubject));

    // So does one of an operation that needs none itself.
    static OF_THE_APP: std::sync::LazyLock<&'static AppDefinition> = std::sync::LazyLock::new(|| {
        let operations = SYNTHETIC_APP.operations.iter().map(|declared| OperationDeclaration { target: OperationTarget::Application, ..*declared });
        Box::leak(Box::new(AppDefinition { operations: operations.collect::<Vec<_>>().leak(), ..SYNTHETIC_APP }))
    });
    let mut bench = Bench::with_store(StoreState::new(&OF_THE_APP, common::PLATFORM, common::NONCE), RecordingApplication::default());
    bench.intent(invoke(ACTION_EXTRACT_SELECTED, None));
    let [StoreDiagnostic::OperationRefused(refusal)] = &bench.diagnostics()[..] else { panic!("{:?}", bench.diagnostics()) };
    assert_eq!(refusal.reason, OperationRefusalReason::NotNow);
    assert!(refusal.message.contains("nothing to select from"), "{refusal}");
}

#[test]
fn an_action_that_is_not_enabled_asks_nothing() {
    use diogenes_ui_model::{ActionAvailability, ActionDeclaration, ActionEffect, AppDefinition, Observable, ObservableDeclaration, ObservableId, ObservableScope};
    const NEVER: Observable<bool> = Observable::new(ObservableId("never"));
    const ACTION: ActionId = ActionId("impossible");
    static DEFINITION: std::sync::LazyLock<&'static AppDefinition> = std::sync::LazyLock::new(|| {
        Box::leak(Box::new(AppDefinition {
            observables: const { &[ObservableDeclaration::new(NEVER.id(), ObservableScope::OfTheApp)] },
            actions: const {
                &[ActionDeclaration {
                    effect: ActionEffect::Performs { operation: OPERATION_OPEN, bindings: &[] },
                    enabled: ActionAvailability::When(NEVER),
                    ..ActionDeclaration::new(ACTION)
                }]
            },
            ..SYNTHETIC_APP
        }))
    });
    let mut bench = Bench::with_store(StoreState::new(&DEFINITION, common::PLATFORM, common::NONCE), RecordingApplication::default());
    bench.changed = diogenes_store::ChangeSet::new(&DEFINITION);
    bench.intent(invoke(ACTION, None));
    assert_eq!(bench.state.application.calls, []);
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::ActionNotEnabled { action: ACTION }]);
}

#[test]
fn files_from_the_shell_that_nothing_uses_are_not_lost_silently() {
    let mut bench = Bench::new(RecordingApplication::default());
    let context = ActionContext { document: None, locations: vec!["/a".into(), "/b".into()] };
    bench.intent(Intent::ActionInvoked { action: ACTION_OPEN, context });
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::LocationsNotUsed { action: ACTION_OPEN, count: 2 }]);
    assert!(matches!(asked(&bench).1, PromptQuestion::Gather { .. }));
}

/// A job started for an action may ask, and whoever asked from another thread is
/// answered when the operation is done and not when the question was put.
#[test]
fn whoever_answers_the_last_question_awaits_the_job() {
    let work = list_job(None, JobPromptRoute::Interactive);
    let rig = Rig::new(RecordingApplication { jobs_on_perform: [work].into(), ..Default::default() }, StoreTuning::default());
    let invoked = rig.store.inbox().request(invoke(ACTION_RESET_NAME, None));
    rig.store.run_turn(&mut RecordingSink::default());
    assert_eq!(invoked.outcome(), Some(Ok(OperationCompletion::Done)));

    let prompt = rig.store.with(|store| store.view().prompts().next().unwrap().0);
    let answered = rig.store.inbox().request(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
    rig.store.run_turn(&mut RecordingSink::default());
    let jobs: Vec<(JobId, JobPromptRoute)> = started(&rig.executor.take());
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].1, JobPromptRoute::Interactive);
    assert_eq!(answered.outcome(), None);
    assert_eq!(answered.jobs(), [diogenes_store::AwaitedJob { job: jobs[0].0, begun_by_this_request: true }]);
}

// ---- the budget (0003 D2.5; 0011 D8.2) ---------------------------------------------

/// Takes its time over one operation, and over nothing else.
#[derive(Debug)]
struct SlowApplication;

const PAUSE: std::time::Duration = std::time::Duration::from_millis(20);

impl StoreApplication for SlowApplication {
    fn perform(&mut self, _call: OperationCall<'_>, _scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        std::thread::sleep(PAUSE);
        OperationOutcome::Completed
    }
    fn compute_param(&self, request: ComputedParamRequest<'_>, _view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        panic!("{request:?}")
    }
    fn notice(&mut self, notice: StoreNotice<'_>, _scope: &mut StoreUpdateScope<'_>) -> diogenes_store::NoticeAnswer {
        diogenes_store::testing::answer_of_nothing_more(notice)
    }
    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, _out: &mut ObservableWriter<'_>) {}
}

#[test]
fn an_update_over_budget_says_how_much_was_the_apps_and_where() {
    let state = diogenes_store::AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE), application: SlowApplication };
    let inbox = diogenes_store::StoreInbox::new(std::sync::Arc::new(diogenes_store::testing::CountingWaker::default()));
    let tuning = StoreTuning { update_budget: PAUSE / 2, ..Default::default() };
    let store = diogenes_store::Store::new(state, Box::new(diogenes_store::testing::RecordingExecutor::default()), Box::new(diogenes_store::testing::RecordingSettingStorage::default()), inbox, tuning);
    assert!(store.application::<SlowApplication>().is_some(), "the meter is not in the way");
    let store = diogenes_store::StoreHandle::new(store);

    store.dispatch(invoke(ACTION_RESET_NAME, None));
    let prompt = store.with(|store| store.view().prompts().next().unwrap().0);
    store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });

    let said: Vec<_> = store.with(|store| store.diagnostics().cloned().collect());
    // Another could be there on a machine that is busy enough.
    let over = said.iter().find_map(|said| match said {
        StoreDiagnostic::UpdateOverBudget { input: "Intent::PromptAnswered", took, application, .. } => Some((*took, *application)),
        _ => None,
    });
    let (took, ApplicationShare { took: of_which, longest, longest_took }) = over.unwrap_or_else(|| panic!("{said:?}"));
    assert_eq!(longest, ApplicationMethod::Perform(OPERATION_RENAME));
    assert!(took >= of_which && of_which >= longest_took && longest_took >= PAUSE, "{said:?}");
    assert!(said.iter().any(|said| said.to_string().contains("in its `perform` (`rename`)")), "{said:?}");
}

/// The same slow operation in a test that says nothing about budgets: whatever holds an `update` up is not told of there, and leaves
/// nothing for the next turn.
#[test]
fn a_test_that_is_about_something_else_has_no_budget_to_be_over() {
    let rig = Rig::new(SlowApplication, StoreTuning::default());
    rig.store.dispatch(invoke(ACTION_RESET_NAME, None));
    let prompt = rig.store.with(|store| store.view().prompts().next().unwrap().0);
    rig.store.inbox().dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed });
    let after = rig.store.inbox().request(rename(RequestOrigin::Automation));
    rig.store.run_turn(&mut RecordingSink::default());
    assert_eq!(after.outcome(), Some(Ok(OperationCompletion::Done)), "the pause has ended the turn");
    assert_eq!(rig.store.with(|store| store.diagnostics().map(ToString::to_string).collect::<Vec<_>>()), Vec::<String>::new());
}

/// The flow does not depend on a `Store`: the same inputs through `update` alone
/// give the same calls (0011 D7).
#[test]
fn a_question_is_no_effect() {
    let mut bench = Bench::new(RecordingApplication::default());
    assert!(bench.feed(StoreInput::Intent(invoke(ACTION_OPEN, None))).is_empty());
    assert!(bench.intent(open("/a.zip", RequestOrigin::OpenPanel)).is_empty());
}

// ---- how much would be affected ---------------------------------------------------------------

const EXTRACT_ALL: ActionId = ActionId("extract-all");
const EXTRACT_SOME: ActionId = ActionId("extract-some");

/// Two ways to extract what is not simply the selection: everything, which the app computes, and
/// what somebody says in the dialog.
static WITH_OTHER_ENTRIES: AppDefinition = AppDefinition {
    actions: &[
        ActionDeclaration {
            effect: ActionEffect::Performs {
                operation: OPERATION_EXTRACT,
                bindings: &[ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask }],
            },
            ..ActionDeclaration::new(EXTRACT_ALL)
        },
        ActionDeclaration {
            effect: ActionEffect::Performs {
                operation: OPERATION_EXTRACT,
                bindings: &[
                    ParamBindingEntry { param: PARAM_ENTRIES, binding: ParamBinding::Ask },
                    ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask },
                    ParamBindingEntry { param: PARAM_OVERWRITE, binding: ParamBinding::Ask },
                ],
            },
            ..ActionDeclaration::new(EXTRACT_SOME)
        },
    ],
    ..SYNTHETIC_APP
};

/// Whoever is asked "Extract 20 items?" is told the truth, wherever the entries came from.
#[test]
fn a_consequence_says_how_much_is_affected_wherever_the_entries_come_from() {
    let all = ParamValue::Entries(JobWorkEntries::All);
    let application = RecordingApplication { computed: vec![(PARAM_ENTRIES, all.clone())], ..Default::default() };
    let mut bench = Bench::with_store(StoreState::new(&WITH_OTHER_ENTRIES, common::PLATFORM, common::NONCE), application);
    let document = bench.open("/a.zip");
    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(20).folder_every(5).snapshot();
    let shown = rebuilt(bench.view(), document, COLLECTION, rows);
    bench.message(shown);
    let generation = bench.view().snapshot(document, COLLECTION).unwrap().generation();
    let edit = SelectionEdit::Add { parent: None, rows: SnapshotRow::new(0)..SnapshotRow::new(2) };
    bench.intent(Intent::SelectionEdited { document, collection: COLLECTION, generation, edit });
    let affected = |bench: &Bench| match asked(bench).1 {
        PromptQuestion::Consequence { affects, .. } => affects,
        other => panic!("{other:?}"),
    };
    let destination = (PARAM_DESTINATION, ParamValue::Directory("/out".into()));

    bench.intent(invoke(EXTRACT_ALL, Some(document)));
    answer(&mut bench, PromptAnswer::Gathered(vec![destination.clone()]));
    let everything = affected(&bench);
    assert_eq!(everything.rows, 20, "folders and what is in them");
    assert!(everything.directories > 0 && everything.bytes.is_some_and(|bytes| bytes > 0), "{everything:?}");
    answer(&mut bench, PromptAnswer::Dismissed);

    bench.intent(invoke(EXTRACT_SOME, Some(document)));
    let PromptQuestion::Gather { asking, initial, .. } = asked(&bench).1 else { panic!() };
    assert_eq!(asking, [PARAM_ENTRIES, PARAM_DESTINATION, PARAM_OVERWRITE]);
    // In the order asked, though what is computed is known last. The app cannot say where to.
    assert_eq!(initial, [(PARAM_ENTRIES, all), (PARAM_OVERWRITE, ParamValue::Flag(false))]);
    let selected = ParamValue::Entries(JobWorkEntries::Selected(bench.view().selection(document, COLLECTION).unwrap()));
    answer(&mut bench, PromptAnswer::Gathered(vec![(PARAM_OVERWRITE, ParamValue::Flag(true)), destination, (PARAM_ENTRIES, selected)]));
    assert_eq!(affected(&bench), bench.view().selection_summary(document, COLLECTION));
    assert_eq!(affected(&bench).rows, 2);
}

/// An operation of a definition that says "everything" itself, as what its action binds and as its default.
static WITH_EVERYTHING: AppDefinition = AppDefinition {
    operations: &[OperationDeclaration {
        params: &[ParamDeclaration {
            value: ParamType::Entries { of: COLLECTION },
            default: ParamDefault::Fixed(ParamConstant::Everything),
            ..ParamDeclaration::new(PARAM_ENTRIES)
        }],
        ..OperationDeclaration::new(OPERATION_EXTRACT)
    }],
    actions: &[
        ActionDeclaration {
            effect: ActionEffect::Performs {
                operation: OPERATION_EXTRACT,
                bindings: &[ParamBindingEntry { param: PARAM_ENTRIES, binding: ParamBinding::Fixed(ParamConstant::Everything) }],
            },
            ..ActionDeclaration::new(EXTRACT_ALL)
        },
        ActionDeclaration {
            effect: ActionEffect::Performs { operation: OPERATION_EXTRACT, bindings: &[] },
            ..ActionDeclaration::new(EXTRACT_SOME)
        },
    ],
    ..SYNTHETIC_APP
};

/// 0042 section 4.2: "Delete All" says how much that is, and the app is not asked what everything is.
#[test]
fn a_destructive_action_that_binds_everything_asks_with_the_right_count() {
    for action in [EXTRACT_ALL, EXTRACT_SOME] {
        let mut bench = Bench::with_store(StoreState::new(&WITH_EVERYTHING, common::PLATFORM, common::NONCE), RecordingApplication::default());
        let document = bench.open("/a.zip");
        let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(20).folder_every(5).snapshot();
        let shown = rebuilt(bench.view(), document, COLLECTION, rows);
        bench.message(shown);
        // What is selected has nothing to do with it.
        select(&mut bench, document, 0..2);

        bench.intent(invoke(action, Some(document)));
        let PromptQuestion::Consequence { affects, .. } = asked(&bench).1 else { panic!("{action:?}: {:?}", asked(&bench)) };
        assert_eq!(affects.rows, 20, "{action:?}: folders and what is in them, and not the two that are selected");
        assert!(affects.directories > 0 && affects.bytes.is_some_and(|bytes| bytes > 0), "{action:?}: {affects:?}");
        answer(&mut bench, PromptAnswer::Proceed);
        let [RecordedApplicationCall::Perform { arguments, .. }] = &performs(&bench)[..] else { panic!() };
        assert_eq!(arguments.entries_or_all(PARAM_ENTRIES), Ok(&JobWorkEntries::All));
        assert!(!bench.state.application.calls.to_vec().iter().any(|call| matches!(call, RecordedApplicationCall::ComputeParam { .. })));
    }
}

/// What an answer or a script may give a parameter of each type that has more to it than its kind.
#[test]
fn a_value_fits_only_what_its_parameter_admits() {
    let files = |count: usize| ParamValue::Files(vec!["/a".into(); count]);
    let of_files = |many| ParamType::ExistingFiles { many };
    assert_eq!([0, 1, 2].map(|count| files(count).fits(of_files(false))), [false, true, false]);
    assert_eq!([0, 1, 2].map(|count| files(count).fits(of_files(true))), [false, true, true]);

    const CHOICES: ParamType = ParamType::Choice(&[ChoiceDeclaration::new(ChoiceId("fast")), ChoiceDeclaration::new(ChoiceId("small"))]);
    assert_eq!(["fast", "small", "medium"].map(|id| ParamValue::Choice(ChoiceId(id)).fits(CHOICES)), [true, true, false]);
    assert_eq!([0, 1, 9, 10].map(|number| ParamValue::Number(number).fits(ParamType::Number { min: 1, max: 9 })), [false, true, true, false]);
    assert!(!ParamValue::Flag(true).fits(CHOICES) && !files(1).fits(ParamType::Flag));
}

/// 0042 section 4.6, for every realiser.
#[test]
fn an_empty_field_says_none_where_there_may_be_none() {
    let param = |value, default| ParamDeclaration { value, default, ..ParamDeclaration::new(PARAM_PASSWORD) };
    let absent = ParamDefault::Absent { means: MessageKey("no-password") };
    let left = |param: ParamDeclaration, typed: &str| ParamValue::of_field(&param, typed.to_owned());
    let secret = |typed: &str| Some(ParamValue::Secret(ParamSecret::new(typed.to_owned())));
    let text = |typed: &str| Some(ParamValue::Text(typed.to_owned()));
    const TEXT: ParamType = ParamType::Text(TextRule::FreeText);

    assert_eq!([left(param(ParamType::Secret, absent), ""), left(param(TEXT, absent), "")], [Some(ParamValue::NotGiven), Some(ParamValue::NotGiven)]);
    assert_eq!([left(param(ParamType::Secret, absent), " "), left(param(TEXT, absent), "a")], [secret(" "), text("a")]);
    assert_eq!([left(param(ParamType::Secret, ParamDefault::Required), ""), left(param(TEXT, ParamDefault::Required), "")], [secret(""), text("")]);
    assert_eq!(left(param(ParamType::Flag, ParamDefault::Required), "yes"), None);
}

#[test]
fn a_secret_is_shown_to_nobody_and_given_to_whoever_asks_for_it() {
    let secret = ParamSecret::new("open sesame".to_owned());
    assert_eq!(secret.reveal(), "open sesame");
    assert_eq!(format!("{secret:?}"), "ParamSecret(<redacted>)");
}
