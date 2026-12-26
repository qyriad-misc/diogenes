//! Several documents at once (0021, 0025): whatever is said, asked or answered about one is
//! about that one, also when it has closed, or is being read anew. Through `update` alone.

mod common;

use common::{Bench, facts, file, list_job, plan, progress, started};
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveDispute, ArchiveEndStatement, ArchiveListingSeal, ArchiveSessionFacts, BackendBuildIdentity, BackendCandidate, BackendId, BackendResolution,
    JobArchiveFingerprint,
};
use diogenes_job_proto::{JobCommitReport, JobEnd, JobEvent, JobOutcome};
use diogenes_store::job::{JobId, JobPromptRoute, JobStartError, JobState};
use diogenes_store::testing::{
    COLLECTION, OPERATION_OPEN, RecordedApplicationCall, RecordingApplication, SYNTHETIC_APP, SyntheticCollection, entry_records, rebuilt,
};
use diogenes_store::{
    ActionContext, ChangeSet, DerivationRequest, DocumentFileEvent, DocumentId, DocumentListing, DocumentReach, Effect, Intent, JobWorkEntries, Message,
    OperationOrigin, ParamValue, PromptAnswer, PromptQuestion, RequestAttendance, RequestOrigin, SelectionEdit, SnapshotRow, StoreDiagnostic, StoreInput, StoreState, update,
};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, AppDefinition, ContentsDoubt, DocumentKindId, OperationDeclaration, OperationId, OperationTarget, ParamBinding, ParamBindingEntry, ParamDeclaration, ParamId,
    ParamType,
};

/// An app that lists what it opens, as an archive manager does.
fn lister() -> RecordingApplication {
    RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() }
}

fn open_and_list(bench: &mut Bench, path: &str) -> (DocumentId, JobId) {
    let effects = bench.intent(common::open(path, RequestOrigin::FileManager));
    let [(job, _)] = started(&effects)[..] else { panic!("one listing was expected: {effects:?}") };
    (bench.view().document_at(&file(path)).unwrap(), job)
}

/// The document's contents are to be read once more, whatever is being done.
fn list_again(bench: &mut Bench, document: DocumentId) -> JobId {
    bench.state.application.jobs_on_notice = [list_job(Some(document), JobPromptRoute::Interactive)].into();
    started(&bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged }))[0].0
}

/// By a backend of this name, which also says that others may show other files.
fn planned(job: JobId, backend: &str) -> Message {
    planned_with(job, backend, vec![ArchiveAnomaly::EndRecordWrong { about: ArchiveEndStatement::EntryCount, what: backend.to_owned() }])
}

fn planned_with(job: JobId, backend: &str, anomalies: Vec<ArchiveAnomaly>) -> Message {
    let facts = ArchiveSessionFacts { anomalies, ..facts() };
    let resolution = BackendResolution {
        chosen: BackendCandidate::Backend(BackendId(backend.to_owned())),
        build: BackendBuildIdentity { version: "1".to_owned(), loaded_from: None, codecs: vec![] },
        facts: Some(facts),
        passed_over: vec![],
        governed_by: None,
        hand_off: None,
    };
    Message::JobEvent { job, event: JobEvent::Planned { plan: plan(), resolution } }
}

fn entries(job: JobId, how_many: u64) -> Message {
    Message::JobEvent { job, event: JobEvent::Entries(entry_records(0..how_many)) }
}

fn completed(job: JobId, how_many: u64) -> Message {
    let seal = ArchiveListingSeal {
        backend: BackendId("rust-zip".to_owned()),
        build: BackendBuildIdentity { version: "1".to_owned(), loaded_from: None, codecs: vec![] },
        options: Default::default(),
        archive: JobArchiveFingerprint { size: 1, modified: None, zip_central_directory: None },
        entries: how_many,
        digest: 0,
    };
    let committed = JobCommitReport { listing: Some(seal), ..Default::default() };
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Completed { committed, diagnostics: vec![] }) }
}

fn failed(job: JobId) -> Message {
    let error = JobStartError::BuildMismatch { host: "a".to_owned(), worker: "b".to_owned() };
    Message::JobEnded { job, end: JobEnd::NotStarted { error } }
}

/// The document that each batch among the effects is for, and how many are in it.
fn ingested(effects: &[Effect]) -> Vec<(DocumentId, JobId, usize)> {
    let of = |effect: &Effect| match effect {
        Effect::Derive(DerivationRequest::Ingest { basis, listing, batch }) => Some((basis.document, *listing, batch.len())),
        _ => None,
    };
    effects.iter().filter_map(of).collect()
}

/// All that the store says of a document, for comparing it with itself.
fn everything_about(bench: &Bench, document: DocumentId) -> String {
    let view = bench.view();
    let sealed = view.archive_state(document).map(|state| (state.seal, state.resolution));
    format!(
        "{:?}",
        (
            (view.location(document), view.opening(document), view.reach(document), view.listing(document)),
            (view.session_facts(document), view.contents_doubt(document), sealed),
            (view.snapshot(document, COLLECTION), view.selection_summary(document, COLLECTION), view.collection_selection(document, COLLECTION)),
        )
    )
}

/// A generation is of one snapshot in the whole process (0003 D5), also of those that `update` numbers.
#[test]
fn two_documents_begin_with_two_snapshots() {
    let mut bench = Bench::new(lister());
    let generations = ["/a.zip", "/b.zip", "/c.zip"].map(|path| {
        let document = bench.open(path);
        bench.view().snapshot(document, COLLECTION).unwrap().generation()
    });
    assert!(generations[0] < generations[1] && generations[1] < generations[2], "{generations:?}");
}

// ---- what a job says ----------------------------------------------------------------------

#[test]
fn what_a_job_says_changes_its_own_document_and_no_other() {
    let mut bench = Bench::new(lister());
    let (first, first_job) = open_and_list(&mut bench, "/a.zip");
    let (second, second_job) = open_and_list(&mut bench, "/b.zip");

    for (job, document, other) in [(second_job, second, first), (first_job, first, second)] {
        let before = everything_about(&bench, other);
        for (message, batches) in [(planned(job, "x"), vec![]), (entries(job, 3), vec![(document, job, 3)]), (completed(job, 3), vec![])] {
            assert_eq!(ingested(&bench.message(message)), batches);
            assert_eq!(everything_about(&bench, other), before);
        }
        assert_eq!(bench.view().listing(document), Some(DocumentListing::Complete));
        assert_eq!(bench.view().archive_state(document).unwrap().seal.entries, 3);
    }
    assert_eq!(bench.diagnostics(), []);
}

/// Everything that can be on its way when a document closes, after it has.
#[test]
fn what_comes_late_for_a_closed_document_reaches_no_other() {
    let mut bench = Bench::new(lister());
    let (closed, job) = open_and_list(&mut bench, "/a.zip");
    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(3).snapshot();
    let derived = rebuilt(bench.view(), closed, COLLECTION, rows);
    bench.intent(Intent::CloseRequested { documents: vec![closed] });
    // The same file, opened anew while the old listing is still being told to stop.
    let (reopened, _) = open_and_list(&mut bench, "/a.zip");
    assert_ne!(reopened, closed);
    let before = everything_about(&bench, reopened);

    let progress = progress(1);
    let late = [
        planned(job, "x"),
        entries(job, 3),
        Message::JobEvent { job, event: JobEvent::StateChanged(JobState::Cancelling) },
        Message::JobProgressed { job, progress },
        derived,
        Message::DerivationFailed { document: closed, collection: COLLECTION, because: "it was closed".to_owned() },
        completed(job, 3),
    ];
    for message in late {
        let effects = bench.message(message);
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(everything_about(&bench, reopened), before);
    }
    assert_eq!(bench.diagnostics(), [], "all of that is as it should be");

    // What only the platform says of a document that it has seen close is a mistake of the realiser's.
    for (message, input) in [
        (Message::DocumentFile { document: closed, event: DocumentFileEvent::MovedTo("/c.zip".into()) }, "Message::DocumentFile"),
        (Message::DocumentReach { document: closed, reach: DocumentReach::SingleFileGrant }, "Message::DocumentReach"),
    ] {
        bench.message(message);
        assert_eq!(everything_about(&bench, reopened), before);
        assert_eq!(bench.diagnostics().last(), Some(&StoreDiagnostic::UnknownDocument { input, document: closed }));
    }
}

// ---- a document that is read again --------------------------------------------------------------

/// No app here starts a second listing beside a running one. One that does gets what the
/// second says, whatever the first still has to say.
#[test]
fn a_listing_that_was_overtaken_is_not_heard_any_more() {
    let mut bench = Bench::new(lister());
    let (document, old) = open_and_list(&mut bench, "/a.zip");
    let new = list_again(&mut bench, document);
    bench.message(planned(new, "new"));
    assert_eq!(ingested(&bench.message(entries(new, 2))), [(document, new, 2)]);

    let before = everything_about(&bench, document);
    for message in [planned(old, "old"), entries(old, 9), completed(old, 9)] {
        assert_eq!(ingested(&bench.message(message)), [], "its entries would begin the rows anew");
        assert_eq!(everything_about(&bench, document), before);
    }
    assert!(bench.view().is_overtaken_listing(old) && !bench.view().is_overtaken_listing(new));

    bench.message(completed(new, 2));
    let known = bench.view().archive_state(document).unwrap();
    assert_eq!((known.seal.entries, known.resolution.chosen), (2, BackendCandidate::Backend(BackendId("new".to_owned()))));
}

/// It was read in part, and is empty now. No batch ever says so.
#[test]
fn rows_of_an_earlier_listing_go_when_a_later_one_finds_nothing() {
    let mut bench = Bench::new(lister());
    let (document, job) = open_and_list(&mut bench, "/a.zip");
    bench.message(entries(job, 3));
    bench.message(failed(job));

    let job = list_again(&mut bench, document);
    assert_eq!(ingested(&bench.message(completed(job, 0))), [(document, job, 0)], "the worker is told to begin anew");
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Complete));

    // And there is nothing more to tell the next time, nor of an archive that was always empty.
    let job = list_again(&mut bench, document);
    assert_eq!(ingested(&bench.message(completed(job, 0))), []);
    let job = list_again(&mut bench, document);
    bench.message(failed(job));
    assert!(matches!(bench.view().listing(document), Some(DocumentListing::Failed { nothing_listed: true, .. })), "nothing of an earlier one is shown");
}

/// 0024: what was observed of a file is not said of the one that has taken its place.
#[test]
fn a_doubt_does_not_outlive_the_entries_it_is_about() {
    let mut bench = Bench::new(lister());
    let (document, job) = open_and_list(&mut bench, "/a.zip");
    bench.message(planned(job, "x"));
    assert!(bench.view().contents_doubt(document).is_some());
    bench.message(failed(job));
    assert!(bench.view().contents_doubt(document).is_none(), "nothing is shown");
    let job = list_again(&mut bench, document);
    assert!(bench.view().contents_doubt(document).is_none(), "nothing is known yet");

    // Stopped before the first entry, as well.
    bench.message(planned(job, "x"));
    bench.message(Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris: vec![] }) });
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Stopped));
    assert!(bench.view().contents_doubt(document).is_none(), "nothing is shown");
    let job = list_again(&mut bench, document);

    // Where some of it is shown, it is about that until something else is.
    bench.message(planned(job, "x"));
    bench.message(entries(job, 3));
    bench.message(failed(job));
    assert!(bench.view().contents_doubt(document).is_some());
    list_again(&mut bench, document);
    assert!(bench.view().contents_doubt(document).is_some());
}

/// 0031 item 3.2's table, each alone and after an `OpenedLeniently`. There is a reason exactly
/// where the facts say that others may show other files.
#[test]
fn what_is_doubtful_about_the_contents_is_told_apart() {
    use ContentsDoubt::{DescribedInMoreThanOneWay, OpenedThoughDamaged};
    let leniently = || ArchiveAnomaly::OpenedLeniently { refused_by: BackendCandidate::Backend(BackendId("x".to_owned())), text: "it is cut off".to_owned() };
    let headers = |name, size| ArchiveAnomaly::OwnHeadersDisagree { name, size, method: 0, checksum: 0 };
    let table = [
        (ArchiveAnomaly::Disputed(ArchiveDispute { what: String::new(), readings: vec![] }), Some(DescribedInMoreThanOneWay)),
        (ArchiveAnomaly::EndRecordWrong { about: ArchiveEndStatement::Zip64, what: String::new() }, Some(DescribedInMoreThanOneWay)),
        (headers(1, 0), Some(DescribedInMoreThanOneWay)),
        (headers(0, 1), None),
        (leniently(), Some(OpenedThoughDamaged)),
        (ArchiveAnomaly::DuplicateNames { count: 2 }, None),
        (ArchiveAnomaly::PrependedData { bytes: 2 }, None),
        (ArchiveAnomaly::TrailingData { bytes: 2 }, None),
        (ArchiveAnomaly::EntriesShareData { entries: 2 }, None),
    ];
    for (anomaly, expected) in table {
        for (anomalies, expected) in [(vec![anomaly.clone()], expected), (vec![leniently(), anomaly.clone()], expected.or(Some(OpenedThoughDamaged)))] {
            let mut bench = Bench::new(lister());
            let (document, job) = open_and_list(&mut bench, "/a.zip");
            bench.message(planned_with(job, "y", anomalies.clone()));
            assert_eq!(bench.view().contents_doubt(document), expected, "{anomalies:?}");
            assert_eq!(bench.view().session_facts(document).unwrap().others_may_show_different_files(), expected.is_some(), "{anomalies:?}");
        }
    }
}

// ---- where a file is ------------------------------------------------------------------------

#[test]
fn a_file_is_found_where_it_is_now_and_nowhere_else() {
    let mut bench = Bench::new(lister());
    let (first, _) = open_and_list(&mut bench, "/a.zip");
    let (second, _) = open_and_list(&mut bench, "/b.zip");
    let moved = |document, to: &str| Message::DocumentFile { document, event: DocumentFileEvent::MovedTo(to.into()) };
    let at = |bench: &Bench, path| bench.view().document_at(&file(path));

    bench.message(moved(second, "/c.zip"));
    assert_eq!((at(&bench, "/b.zip"), at(&bench, "/c.zip")), (None, Some(second)));
    // Over the other, which is still open. The older one answers, as before.
    bench.message(moved(second, "/a.zip"));
    assert_eq!((at(&bench, "/a.zip"), at(&bench, "/c.zip")), (Some(first), None));
    bench.intent(Intent::CloseRequested { documents: vec![first] });
    assert_eq!(at(&bench, "/a.zip"), Some(second), "and then the one that is left");

    let (third, _) = open_and_list(&mut bench, "/d.zip");
    bench.message(moved(second, "/d.zip"));
    assert_eq!(at(&bench, "/d.zip"), Some(second), "older, though it came there later");
    bench.intent(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    assert_eq!((at(&bench, "/a.zip"), at(&bench, "/d.zip")), (None, None));
    assert!(third > second);
}

// ---- a question ----------------------------------------------------------------------------

const PACK: ActionId = ActionId("pack");
const PACK_ENTRIES: OperationId = OperationId("pack");
const PARAM_WHAT: ParamId = ParamId("what");
const PARAM_LEVEL: ParamId = ParamId("level");

/// The synthetic app, with an action that takes the selection and asks for one thing more.
fn definition_that_asks() -> &'static AppDefinition {
    static DEFINITION: std::sync::LazyLock<&'static AppDefinition> = std::sync::LazyLock::new(|| {
        Box::leak(Box::new(AppDefinition {
            operations: const {
                &[OperationDeclaration {
                    target: OperationTarget::Document(DocumentKindId("pack-of-rows")),
                    params: &[
                        ParamDeclaration { value: ParamType::Entries { of: COLLECTION }, ..ParamDeclaration::new(PARAM_WHAT) },
                        ParamDeclaration { value: ParamType::Number { min: 0, max: 9 }, ..ParamDeclaration::new(PARAM_LEVEL) },
                    ],
                    ..OperationDeclaration::new(PACK_ENTRIES)
                }]
            },
            actions: const {
                &[ActionDeclaration {
                    effect: ActionEffect::Performs {
                        operation: PACK_ENTRIES,
                        bindings: &[
                            ParamBindingEntry { param: PARAM_WHAT, binding: ParamBinding::CurrentSelection },
                            ParamBindingEntry { param: PARAM_LEVEL, binding: ParamBinding::Ask },
                        ],
                    },
                    enabled: diogenes_ui_model::ActionAvailability::InADocument,
                    ..ActionDeclaration::new(PACK)
                }]
            },
            ..SYNTHETIC_APP
        }))
    });
    &DEFINITION
}

/// Two dialogs at once, one in each window, answered crosswise: each goes on with its
/// own document and what was selected in it when it was invoked.
#[test]
fn an_answer_goes_on_with_the_document_its_question_was_asked_in() {
    let mut bench = Bench::with_store(StoreState::new(definition_that_asks(), common::PLATFORM, common::NONCE), RecordingApplication::default());
    bench.changed = ChangeSet::new(definition_that_asks());
    let documents = ["/a.zip", "/b.zip", "/c.zip"].map(|path| bench.open(path));
    for (document, rows) in documents.into_iter().zip([10, 20, 30]) {
        let snapshot = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(rows).snapshot();
        let shown = rebuilt(bench.view(), document, COLLECTION, snapshot);
        bench.message(shown);
    }
    let select = |bench: &mut Bench, document, rows: std::ops::Range<u32>| {
        let generation = bench.view().snapshot(document, COLLECTION).unwrap().generation();
        let edit = SelectionEdit::Add { parent: None, rows: SnapshotRow::new(rows.start)..SnapshotRow::new(rows.end) };
        update(&mut bench.state, StoreInput::Intent(Intent::SelectionEdited { document, collection: COLLECTION, generation, edit }), &mut bench.changed);
    };

    let prompts: Vec<_> = documents
        .into_iter()
        .zip(1..)
        .map(|(document, rows)| {
            select(&mut bench, document, 0..rows);
            bench.intent(Intent::ActionInvoked { action: PACK, context: ActionContext::of_document(document) });
            let (prompt, _) = bench.view().prompts().last().unwrap();
            assert_eq!(bench.view().prompt_document(prompt), Some(document));
            (prompt, bench.view().selection(document, COLLECTION).unwrap())
        })
        .collect();
    documents.into_iter().for_each(|document| select(&mut bench, document, 5..9));

    // The third window is closed with its question in it, and what is answered there does nothing.
    bench.intent(Intent::CloseRequested { documents: vec![documents[2]] });
    assert_eq!(bench.view().prompts().map(|(prompt, _)| prompt).collect::<Vec<_>>(), [prompts[0].0, prompts[1].0]);
    let answer = PromptAnswer::Gathered(vec![(PARAM_LEVEL, ParamValue::Number(7))]);
    let answered = prompts.iter().zip(documents).rev();
    let asked_whether: Vec<_> = answered
        .filter_map(|((prompt, _), document)| {
            bench.intent(Intent::PromptAnswered { prompt: *prompt, answer: answer.clone() });
            // Packing can cost something, for all the definition says, so each window asks once more.
            let (prompt, question) = bench.view().prompts().last()?;
            matches!(question, PromptQuestion::Consequence { .. }).then(|| {
                assert_eq!(bench.view().prompt_document(prompt), Some(document));
                prompt
            })
        })
        .collect();
    assert_eq!(bench.diagnostics(), [StoreDiagnostic::UnknownPrompt { prompt: prompts[2].0 }]);
    let [of_second, of_first] = asked_whether[..] else { panic!("{asked_whether:?}") };
    bench.intent(Intent::PromptAnswered { prompt: of_first, answer: PromptAnswer::Proceed });
    bench.intent(Intent::PromptAnswered { prompt: of_second, answer: PromptAnswer::Proceed });

    let performed: Vec<_> = bench.state.application.calls.to_vec().into_iter().filter(|call| matches!(call, RecordedApplicationCall::Perform { .. })).collect();
    let [first, second] = &performed[..] else { panic!("two were expected: {performed:?}") };
    for (call, (document, (_, selected))) in [first, second].into_iter().zip(documents.into_iter().zip(&prompts)) {
        let RecordedApplicationCall::Perform { document: of, arguments, origin, .. } = call else { unreachable!() };
        assert_eq!((*of, *origin), (Some(document), OperationOrigin::Invoked { action: PACK }));
        assert_eq!(arguments.get(PARAM_WHAT), Some(&ParamValue::Entries(JobWorkEntries::Selected(selected.clone()))));
    }
}

// ---- one that takes another's place ---------------------------------------------------------------

/// 0021 item 3.4, while what replaced it is still being read: nothing of the one that was
/// given up arrives in its place.
#[test]
fn what_is_said_of_a_document_that_was_given_up_is_not_said_of_the_one_in_its_place() {
    let mut bench = Bench::new(lister());
    let (given_up, old) = open_and_list(&mut bench, "/broken.zip");
    bench.message(failed(old));
    let rows = SyntheticCollection::new(&SYNTHETIC_APP.collections[0]).entries(3).snapshot();
    let derived = rebuilt(bench.view(), given_up, COLLECTION, rows);
    let effects = bench.intent(Intent::OpenRequested { locations: vec![file("/a.zip")], origin: RequestOrigin::DragAndDrop, beside: Some(given_up) });
    let [(new, _)] = started(&effects)[..] else { panic!("{effects:?}") };
    let document = bench.view().document_at(&file("/a.zip")).unwrap();
    assert_eq!(bench.view().opening(document).unwrap().instead_of, Some(given_up));
    assert_eq!(bench.view().document_at(&file("/broken.zip")), None);

    let before = everything_about(&bench, document);
    bench.message(derived);
    bench.intent(Intent::ActionInvoked { action: ActionId("nobody-declares-this"), context: ActionContext::of_document(given_up) });
    assert_eq!(everything_about(&bench, document), before);
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job: new }));

    // Opened again, the file is a document of its own, and the other stays.
    let (again, _) = open_and_list(&mut bench, "/broken.zip");
    assert!(again != given_up && again != document);
    assert_eq!(everything_about(&bench, document), before);
}
