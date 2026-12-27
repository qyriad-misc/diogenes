//! A listing that has sent everything, while its job goes on and compares what the archive says
//! twice of each entry (0037 item 4). Through `update` alone.

mod common;

use common::{Bench, extract_job, facts, file, list_job, plan, started};
use diogenes_archive_model::{
    ArchiveContentsFacts, ArchiveOwnHeaders, ArchiveSessionFacts, BackendBuildIdentity, BackendCandidate, BackendId, BackendResolution,
    EntryDisagreementCounts, EntryOwnHeaderDisagreement, OwnHeaderComparisonEnd,
};
use diogenes_job_model::{JobCommitReport, JobEnd, JobKillReason, JobWorkerExit};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobFindings, ArchiveJobOutcome, EntryOwnHeaderRemark, JobEvent};
use diogenes_store::job::{JobAccountCounts, JobCommand, JobControl, JobId, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute, JobState};
use diogenes_store::testing::{OPERATION_OPEN, RecordingApplication, entry_records, job_cancelled, job_ended, job_has_compared, job_has_listed, platform_requests};
use diogenes_store::{
    DerivationRequest, DocumentFileEvent, DocumentId, DocumentListing, Effect, Intent, Message, RequestAttendance, RequestOrigin, StoreDiagnostic, StoreJobEnding,
    StorePlatformRequest,
};
use diogenes_ui_model::ContentsDoubt;

const LISTED: StoreJobEnding = StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE };

fn planned(job: JobId, facts: ArchiveSessionFacts) -> Message {
    let resolution = BackendResolution {
        chosen: BackendCandidate::Backend(BackendId("rust-zip".to_owned())),
        build: BackendBuildIdentity { version: "1".to_owned(), loaded_from: None, codecs: vec![] },
        facts: Some(facts),
        passed_over: vec![],
        governed_by: None,
        hand_off: None,
    };
    Message::JobEvent { job, event: JobEvent::Planned { plan: plan(), resolution, makes: None } }
}

fn ended(job: JobId, own_headers: ArchiveOwnHeaders) -> Message {
    let found = ArchiveJobFindings { changed: None, own_headers };
    job_ended(job, ArchiveJobEnd::reported(ArchiveJobOutcome::completed(JobCommitReport::default(), Default::default(), vec![], found)))
}

fn compared(entries: u64, name: u64, end: OwnHeaderComparisonEnd) -> ArchiveOwnHeaders {
    ArchiveOwnHeaders::Compared { entries, disagree: EntryDisagreementCounts { name, ..Default::default() }, end }
}

fn worker_died(job: JobId) -> Message {
    let candidate = Some(BackendCandidate::Backend(BackendId("rust-zip".to_owned())));
    job_ended(job, ArchiveJobEnd::worker_died(JobWorkerExit::Signal(9), candidate, None, String::new()))
}

/// An archive of three entries, all of which have been sent.
fn listed() -> (Bench, DocumentId, JobId) {
    let mut bench = Bench::new(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() });
    let effects = bench.intent(common::open("/a.zip", RequestOrigin::FileManager));
    let [(job, _)] = started(&effects)[..] else { panic!("{effects:?}") };
    let document = bench.view().document_at(&file("/a.zip")).unwrap();
    bench.message(planned(job, facts()));
    bench.message(Message::JobEvent { job, event: JobEvent::StateChanged(JobState::Running) });
    bench.message(Message::JobEvent { job, event: JobEvent::Entries(entry_records(0..3)) });
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job }));
    assert!(bench.view().archive_state(document).is_none());
    assert!(bench.message(job_has_listed(job, 3)).is_empty());
    (bench, document, job)
}

fn list_again(bench: &mut Bench, document: DocumentId) -> Vec<Effect> {
    bench.state.application.jobs_on_notice = [list_job(Some(document), JobPromptRoute::Interactive)].into();
    bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged })
}

fn extracting(bench: &mut Bench, document: DocumentId) -> JobId {
    bench.state.application.jobs_on_notice = [extract_job(Some(document), JobPromptRoute::Interactive)].into();
    started(&bench.message(Message::DocumentFile { document, event: DocumentFileEvent::ContentsMayHaveChanged }))[0].0
}

const IN_MORE_THAN_ONE_WAY: Option<ContentsDoubt> = Some(ContentsDoubt::DescribedInMoreThanOneWay);

/// Items 4.1 and 4.4: everything works from then on, and nobody sees a job at work.
#[test]
fn a_document_is_complete_when_everything_was_sent() {
    let (mut bench, document, job) = listed();
    let view = bench.view();
    assert_eq!(view.listing(document), Some(DocumentListing::Complete));
    assert_eq!(view.archive_state(document).unwrap().seal.entries, 3);
    assert_eq!(view.job(job).unwrap().ending, Some(LISTED));
    assert_eq!(view.jobs_that_outlive_windows().count(), 0);
    assert!(view.is_at_work(job), "whoever passes commands on still can");
    assert_eq!(view.own_headers(document), Some(&compared(0, 0, OwnHeaderComparisonEnd::Underway)), "and not that they agree");

    // What the worker says of itself changes nothing of that.
    for state in [JobState::Paused { by: diogenes_store::job::JobPauseOrigin::Command }, JobState::Running, JobState::CleaningUp] {
        bench.message(Message::JobEvent { job, event: JobEvent::StateChanged(state) });
    }
    assert_eq!((bench.view().job(job).unwrap().state.clone(), bench.view().listing(document)), (JobState::Running, Some(DocumentListing::Complete)));

    bench.message(ended(job, compared(3, 0, OwnHeaderComparisonEnd::Finished)));
    assert_eq!(bench.view().own_headers(document), Some(&compared(3, 0, OwnHeaderComparisonEnd::Finished)));
    assert_eq!((bench.view().listing(document), bench.view().is_at_work(job)), (Some(DocumentListing::Complete), false));
    assert_eq!(bench.diagnostics(), []);
}

/// Item 7, and test 6 of item 8 as far as the store.
#[test]
fn what_only_the_end_of_a_listing_tells_is_known_from_then_on() {
    let mut bench = Bench::new(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() });
    let job = started(&bench.intent(common::open("/a.tar", RequestOrigin::FileManager)))[0].0;
    let document = bench.view().document_at(&file("/a.tar")).unwrap();
    bench.message(planned(job, ArchiveSessionFacts { contents: ArchiveContentsFacts::AfterAllEntries, compares_descriptions: false, ..facts() }));
    assert_eq!(bench.view().session_facts(document).unwrap().contents, ArchiveContentsFacts::AfterAllEntries);
    assert_eq!(bench.view().own_headers(document), Some(&ArchiveOwnHeaders::NotCompared));
    bench.message(job_has_listed(job, 0));
    assert!(matches!(bench.view().session_facts(document).unwrap().contents, ArchiveContentsFacts::Known(_)));
    bench.message(ended(job, ArchiveOwnHeaders::NotCompared));
    assert_eq!(bench.view().own_headers(document), Some(&ArchiveOwnHeaders::NotCompared));
}

/// Item 4.2: from the first remark that says so, and for good.
#[test]
fn a_doubt_can_come_over_entries_that_are_shown_and_stays() {
    let (mut bench, document, job) = listed();
    assert_eq!(bench.view().contents_doubt(document), None);
    let another_size = EntryOwnHeaderRemark { ordinal: 0, disagrees: EntryOwnHeaderDisagreement { size: true, absent: true, ..Default::default() } };
    bench.message(Message::JobEvent { job, event: JobEvent::OwnHeaders { compared: 1, differ: vec![another_size] } });
    assert_eq!(bench.view().contents_doubt(document), None, "every reader shows the same files");
    bench.message(job_has_compared(job, 2, [1]));
    assert_eq!(bench.view().contents_doubt(document), IN_MORE_THAN_ONE_WAY);
    let disagree = EntryDisagreementCounts { name: 1, size: 1, absent: 1, ..Default::default() };
    assert_eq!(bench.view().own_headers(document), Some(&ArchiveOwnHeaders::Compared { entries: 2, disagree, end: OwnHeaderComparisonEnd::Underway }));

    // Whatever comes of the rest, and whatever a later job finds in the entries that it takes.
    bench.message(worker_died(job));
    assert_eq!(bench.view().contents_doubt(document), IN_MORE_THAN_ONE_WAY);
    let extraction = extracting(&mut bench, document);
    bench.message(ended(extraction, compared(1, 0, OwnHeaderComparisonEnd::Finished)));
    assert_eq!(bench.view().contents_doubt(document), IN_MORE_THAN_ONE_WAY);
}

#[test]
fn headers_that_cannot_all_be_true_are_a_doubt_too() {
    for (end, expected) in [
        (OwnHeaderComparisonEnd::LongerThanTheFile, IN_MORE_THAN_ONE_WAY),
        (OwnHeaderComparisonEnd::Finished, None),
        (OwnHeaderComparisonEnd::Stopped { because: "Input/output error".to_owned() }, None),
    ] {
        let (mut bench, document, job) = listed();
        bench.message(ended(job, compared(1, 0, end.clone())));
        assert_eq!(bench.view().contents_doubt(document), expected, "{end:?}");
        assert_eq!(bench.view().listing(document), Some(DocumentListing::Complete));
        let said = bench.diagnostics();
        assert_eq!(said.iter().any(|said| matches!(said, StoreDiagnostic::OwnHeaders { .. })), end != OwnHeaderComparisonEnd::Finished, "{said:?}");
    }
}

/// Item 4.2, the last but one sentence: a job that takes the entry compares it, and may be the
/// first to.
#[test]
fn a_later_job_on_the_same_listing_can_bring_the_doubt() {
    let (mut bench, document, listing) = listed();
    let extraction = extracting(&mut bench, document);
    bench.message(ended(extraction, compared(1, 1, OwnHeaderComparisonEnd::Finished)));
    assert_eq!(bench.view().contents_doubt(document), IN_MORE_THAN_ONE_WAY);
    assert_eq!(bench.view().own_headers(document), Some(&compared(0, 0, OwnHeaderComparisonEnd::Underway)), "the listing's own comparison has not got there");
    bench.message(ended(listing, compared(3, 0, OwnHeaderComparisonEnd::Finished)));
    assert_eq!(bench.view().contents_doubt(document), IN_MORE_THAN_ONE_WAY);

    // Not one that was begun on another listing: the file may be another.
    let (mut bench, document, _) = listed();
    let extraction = extracting(&mut bench, document);
    let [Effect::CommandJob { .. }, Effect::StartJob(request)] = &list_again(&mut bench, document)[..] else { panic!("the old one is told to stop") };
    let job = request.id;
    bench.message(planned(job, facts()));
    bench.message(job_has_listed(job, 3));
    bench.message(ended(extraction, compared(1, 1, OwnHeaderComparisonEnd::Finished)));
    assert_eq!(bench.view().contents_doubt(document), None);
}

/// Item 4.3, and test 4 of item 8 as far as the store.
#[test]
fn whatever_becomes_of_the_comparison_the_listing_stands() {
    let killed = |job| Message::JobEnded { job, end: JobEnd::Killed { waited: Default::default(), why: JobKillReason::CancelNotHonoured, staging_left: None }, archive: None };
    for end in [worker_died, killed, job_cancelled] {
        let (mut bench, document, job) = listed();
        bench.message(job_has_compared(job, 2, []));
        assert!(bench.message(end(job)).is_empty(), "nothing is listed again");
        let view = bench.view();
        assert_eq!((view.listing(document), view.job(job).unwrap().ending.clone()), (Some(DocumentListing::Complete), Some(LISTED)));
        assert_eq!(view.deadly_backends(document).count(), 0, "and it is no reason to do without the backend");
        assert!(view.archive_state(document).is_some());
        let Some(ArchiveOwnHeaders::Compared { entries: 2, end: OwnHeaderComparisonEnd::Stopped { because }, .. }) = view.own_headers(document) else {
            panic!("{:?}", view.own_headers(document))
        };
        assert!(!because.is_empty());
        let said = bench.diagnostics();
        assert!(matches!(&said[..], [StoreDiagnostic::OwnHeaders { .. }]), "{said:?}");
    }
}

/// Item 4.4.
#[test]
fn a_comparison_stops_when_its_document_closes_or_is_listed_again() {
    let cancel = |job| Effect::CommandJob { job, command: JobCommand::Cancel };
    let is_cancelled = |effects: &[Effect], job| effects.iter().filter(|effect| format!("{effect:?}") == format!("{:?}", cancel(job))).count();

    let (mut bench, document, job) = listed();
    assert_eq!(is_cancelled(&bench.intent(Intent::CloseRequested { documents: vec![document] }), job), 1);
    assert!(bench.message(job_has_compared(job, 3, [1])).is_empty());
    bench.message(job_cancelled(job));
    assert_eq!(bench.diagnostics(), [], "all of that is as it should be");

    let (mut bench, document, job) = listed();
    let effects = list_again(&mut bench, document);
    assert_eq!((is_cancelled(&effects, job), started(&effects).len()), (1, 1));
    let again = started(&effects)[0].0;
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job: again }));
    bench.message(job_has_compared(job, 3, [1]));
    bench.message(job_cancelled(job));
    assert_eq!(bench.view().contents_doubt(document), None, "that was about the file as it was");
    assert_eq!(bench.diagnostics(), []);

    // By whoever knows its number. Once is enough, and nothing else is of any use to it.
    let (mut bench, document, job) = listed();
    let mut control = |control| bench.intent(Intent::JobControlRequested { job, control });
    assert!(control(JobControl::Pause).is_empty());
    assert_eq!(control(JobControl::Cancel).len(), 1);
    assert!(control(JobControl::Cancel).is_empty());
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Complete));
}

/// Two that crossed: the listing was told to stop, or another was started, and it has just sent
/// everything.
#[test]
fn a_listing_that_is_complete_as_it_is_told_to_stop() {
    let begin = || {
        let mut bench = Bench::new(RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() });
        let job = started(&bench.intent(common::open("/a.zip", RequestOrigin::FileManager)))[0].0;
        let document = bench.view().document_at(&file("/a.zip")).unwrap();
        bench.message(planned(job, facts()));
        (bench, document, job)
    };
    // By somebody who still looks at it: it is there.
    let (mut bench, document, job) = begin();
    bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel });
    bench.message(job_has_listed(job, 0));
    bench.message(job_cancelled(job));
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Complete));
    assert_eq!(bench.view().job(job).unwrap().control_pending, None);

    // By closing.
    let (mut bench, document, job) = begin();
    bench.intent(Intent::CloseRequested { documents: vec![document] });
    assert!(bench.message(job_has_listed(job, 0)).is_empty());
    bench.message(job_cancelled(job));

    // Another is under way: there is nobody left for whom to compare anything.
    let (mut bench, document, job) = begin();
    let again = started(&list_again(&mut bench, document))[0].0;
    let effects = bench.message(job_has_listed(job, 9));
    assert!(matches!(&effects[..], [Effect::CommandJob { job: stopped, command: JobCommand::Cancel }] if *stopped == job), "{effects:?}");
    assert_eq!(bench.view().listing(document), Some(DocumentListing::Underway { job: again }));
    assert!(bench.view().archive_state(document).is_none());
    bench.message(job_cancelled(job));
    assert_eq!(bench.diagnostics(), []);
}

/// 0040 item 6: a worker that says what it should not ends nothing and changes no row.
#[test]
fn nothing_that_a_worker_says_after_it_has_said_all_is_taken_for_more() {
    let (mut bench, document, job) = listed();
    let event = |event| Message::JobEvent { job, event };
    let before = bench.view().archive_state(document).unwrap();
    assert!(bench.message(event(JobEvent::Entries(entry_records(0..9)))).is_empty());
    assert!(bench.message(planned(job, facts())).is_empty());
    assert!(bench.message(job_has_listed(job, 9)).is_empty());
    assert_eq!(bench.diagnostics().iter().filter(|said| matches!(said, StoreDiagnostic::JobAlreadyEnded { .. })).count(), 3);
    assert_eq!(bench.view().archive_state(document).unwrap(), before);

    // It would wait for ever, and nobody would know for what.
    let question = JobPromptQuestion::Password { for_entry: None, attempt: 1 };
    let effects = bench.message(event(JobEvent::PromptRaised(JobPrompt { id: JobPromptId(1), question })));
    assert!(matches!(&effects[..], [Effect::CommandJob { command: JobCommand::Answer { answer: JobPromptAnswer::Dismissed, .. }, .. }]), "{effects:?}");
    assert_eq!(bench.view().prompts().count(), 0);

    let huge = EntryDisagreementCounts { name: u64::MAX, ..Default::default() };
    bench.message(ended(job, ArchiveOwnHeaders::Compared { entries: u64::MAX, disagree: huge, end: OwnHeaderComparisonEnd::Underway }));
    assert!(matches!(bench.view().own_headers(document), Some(ArchiveOwnHeaders::Compared { end: OwnHeaderComparisonEnd::Stopped { .. }, .. })), "nothing is under way any more");

    // And a job that lists nothing says neither.
    let extraction = extracting(&mut bench, document);
    for (message, event) in [(job_has_listed(extraction, 1), "Listed"), (job_has_compared(extraction, 1, []), "OwnHeaders")] {
        assert!(bench.message(message).is_empty());
        assert_eq!(bench.diagnostics().last(), Some(&StoreDiagnostic::EventOfAnotherKindOfJob { job: extraction, event }));
    }
    assert!(bench.view().job(extraction).unwrap().ending.is_none());
}

/// A list of what is shown must not wait for what no row shows: quitting has nothing to ask.
#[test]
fn quitting_does_not_ask_about_a_comparison() {
    let (mut bench, _, job) = listed();
    let effects = bench.intent(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    assert!(effects.iter().any(|effect| matches!(effect, Effect::CommandJob { job: stopped, command: JobCommand::Cancel } if *stopped == job)), "{effects:?}");
    assert_eq!(bench.view().prompts().count(), 0);
    assert_eq!(platform_requests(&bench.state.store), [StorePlatformRequest::QuitDecided { ends: true }]);
}

/// An earlier listing's rows are cleared when a later one has sent everything and found nothing,
/// and not only when its job ends.
#[test]
fn an_archive_that_is_empty_by_now_is_shown_empty_at_once() {
    let (mut bench, document, _) = listed();
    let again = started(&list_again(&mut bench, document))[0].0;
    let effects = bench.message(job_has_listed(again, 0));
    assert!(matches!(&effects[..], [Effect::Derive(DerivationRequest::Ingest { listing, batch, .. })] if *listing == again && batch.is_empty()), "{effects:?}");
    assert!(bench.message(ended(again, compared(0, 0, OwnHeaderComparisonEnd::Finished))).is_empty(), "once");
}
