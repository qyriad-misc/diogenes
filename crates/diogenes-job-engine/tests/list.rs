//! `List` jobs, straight through the engine: which backend serves, what the job
//! says about it, and how it ends.

mod shared;
mod support;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::time::{Duration, Instant};

use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend, ToyArchiveDelegate};
use diogenes_archive::{ArchiveCandidateLinkage, ArchiveCandidateRow, ArchiveCandidateSet, ArchiveError, ArchiveOperationDelegate as _, OwnHeaderComparison};
use diogenes_archive_candidates::linked_archive_candidates;
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveContentsFacts, ArchiveDispute, ArchiveFeature, ArchiveOwnHeaders, EntryDisagreementCounts, EntryOwnHeaderDisagreement, OwnHeaderComparisonEnd, ArchiveReading, ArchiveReadingChoice, ArchiveVerb, BackendCandidate, BackendChoice, BackendExclusion, BackendExclusionOrigin, BackendRefusal,
    BackendResolution, BackendRuleOrigin, BackendRuleScope, EntryRecord, EntrySelection, JobArchiveCentralDirectory, JobArchiveFingerprint,
};
use diogenes_job_engine::{run_job, run_job_among};
use diogenes_job_model::{
    JobCommand, JobIsolation, JobOutcome, JobPassword, JobPauseOrigin, JobPromptAnswer, JobPromptQuestion, JobPromptRoute, JobPromptScope, JobState,
    JobSyscall, JobSyscallSite, JobTotal,
};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobOutcome, EntryOwnHeaderRemark, JobDiagnostic, JobError, JobEvent, JobKind, JobSpec, diagnosis_of_end};

use shared::{RecordingLink, TemporaryFile, attempted, backend, chain, check_transcript, comparable, corpus, list_spec, listed, wire};
use support::{CarelessZipBackend, ComparingBackend, ComparisonEnding, EndlessBackend, Gate, MisbehavingBackend, Misbehaviour, linked, set};

fn toy_archive() -> TemporaryFile {
    TemporaryFile::holding(&ToyArchive::independent().folder("photos").file("photos/one.jpg", "1").file("notes.txt", "old").file("notes.txt", "new").to_bytes())
}

fn run(spec: JobSpec, candidates: &ArchiveCandidateSet) -> (ArchiveJobOutcome, Vec<JobEvent>) {
    run_replying(spec, candidates, |_| vec![])
}

fn run_replying(spec: JobSpec, candidates: &ArchiveCandidateSet, reply: impl FnMut(&JobEvent) -> Vec<JobCommand>) -> (ArchiveJobOutcome, Vec<JobEvent>) {
    let mut link = RecordingLink::replying(reply);
    let outcome = run_job_among(spec, &mut link, candidates);
    assert_eq!(link.events.last(), Some(&JobEvent::Finished(outcome.clone())), "the last word is what was returned");
    assert!(matches!(link.events[link.events.len() - 2], JobEvent::Progress(_)), "a snapshot precedes it (0008 §3)");
    (outcome, link.events)
}

fn resolution(events: &[JobEvent]) -> Option<&BackendResolution> {
    events.iter().find_map(|event| match event {
        JobEvent::Planned { resolution, .. } => Some(resolution),
        _ => None,
    })
}

fn records(events: &[JobEvent]) -> Vec<&EntryRecord> {
    events.iter().filter_map(|event| if let JobEvent::Entries(batch) = event { Some(batch) } else { None }).flatten().collect()
}

fn error(outcome: ArchiveJobOutcome) -> JobError {
    match (outcome.outcome, outcome.archive.error) {
        (JobOutcome::Failed { .. }, Some(error)) => error,
        other => panic!("{other:?}"),
    }
}

// ---- who serves, and why not the others --------------------------------------

/// 0016 item 8, and the question the whole of 0007 D4 is for: why was this one
/// used, and why were the others not?
#[test]
fn a_toy_archive_is_listed_among_fakes_and_the_event_says_why_by_whom() {
    let archive = toy_archive();
    let delegate = ToyArchiveDelegate::new("whole-verbs-only");
    let delegate_id = BackendCandidate::Delegate(delegate.id());
    let malformed = BackendRefusal::Malformed { what: "it starts at an odd place".to_owned(), at: Some(3) };
    let unsupported = BackendRefusal::Unsupported(ArchiveFeature::MultiVolume);
    let candidates = set([
        linked(ToyArchiveBackend::new("forbidden")),
        ArchiveCandidateRow { candidate: backend("feature-off"), linkage: ArchiveCandidateLinkage::NotInThisBuild { because: "feature toy is off" } },
        ArchiveCandidateRow { candidate: delegate_id.clone(), linkage: ArchiveCandidateLinkage::Delegate(std::sync::Arc::new(delegate)) },
        linked(ToyArchiveBackend::new("foreign").as_foreign_code()),
        linked(ToyArchiveBackend::new("limited").refusing(unsupported.clone())),
        linked(ToyArchiveBackend::new("strict").refusing(malformed.clone())),
        linked(ToyArchiveBackend::new("toy")),
        linked(ToyArchiveBackend::new("not-needed")),
    ]);
    let exclusion = BackendExclusion {
        candidate: backend("forbidden"),
        scope: BackendRuleScope::default(),
        because: "it crashed on this archive".to_owned(),
        origin: BackendExclusionOrigin::HealthLedger,
    };
    let order = ["forbidden", "feature-off", "unheard-of", "foreign", "limited", "strict", "toy", "not-needed"].map(backend);
    let choice = chain([vec![delegate_id.clone()], order.to_vec()].concat(), vec![exclusion.clone()]);

    let (outcome, events) = run(list_spec(&archive.0, choice), &candidates);

    let resolution = resolution(&events).unwrap();
    assert_eq!(resolution.chosen, backend("toy"));
    assert_eq!(resolution.governed_by.as_ref().unwrap().because, "the test says so");
    let [not_offered, passed_over @ ..] = &resolution.passed_over[..] else { panic!("nobody was passed over") };
    assert!(matches!(not_offered, (candidate, BackendRefusal::NotOffered { verb: ArchiveVerb::List, .. }) if *candidate == delegate_id));
    let not_in_this_build = |because: &str| BackendRefusal::NotInThisBuild { because: because.to_owned() };
    assert_eq!(
        passed_over,
        [
            (backend("forbidden"), BackendRefusal::Excluded(exclusion)),
            (backend("feature-off"), not_in_this_build("feature toy is off")),
            (backend("unheard-of"), not_in_this_build("this build has no candidate of that name")),
            (backend("foreign"), BackendRefusal::NeedsWorkerIsolation),
            (backend("limited"), unsupported),
            (backend("strict"), malformed),
        ]
    );
    let lenient = ArchiveAnomaly::OpenedLeniently { refused_by: backend("strict"), text: "it starts at an odd place".to_owned() };
    assert_eq!(resolution.facts.as_ref().unwrap().anomalies.last(), Some(&lenient));
    assert_eq!(attempted(&events), ["foreign", "limited", "strict", "toy"].map(backend), "nobody else's code was called");

    assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
    assert_eq!(listed(&events).unwrap().seal.entries, 4);
    let names: Vec<&str> = records(&events).iter().map(|record| record.metadata.path.decoded.as_str()).collect();
    assert_eq!(names, ["photos", "photos/one.jpg", "notes.txt", "notes.txt"]);

    check_transcript("list-toy-among-fakes.txt", &wire(&archive.0), &events);
}

/// 0007 D4.8.
#[test]
fn foreign_code_runs_in_a_worker_or_where_the_job_was_told_to_use_it() {
    let archive = toy_archive();
    let candidates = set([linked(ToyArchiveBackend::new("foreign").as_foreign_code())]);
    let choice = chain([backend("foreign")], vec![]);

    let in_a_worker = JobSpec { isolation: Some(JobIsolation::WorkerProcess), ..list_spec(&archive.0, choice.clone()) };
    assert!(matches!(run(in_a_worker, &candidates).0.outcome, JobOutcome::Completed { .. }));

    let BackendChoice::Chain { mut rules, exclusions } = choice else { unreachable!() };
    rules[0].origin = BackendRuleOrigin::JobOverride;
    let named = JobSpec { isolation: Some(JobIsolation::InProcess), ..list_spec(&archive.0, BackendChoice::Chain { rules, exclusions }) };
    assert!(matches!(run(named, &candidates).0.outcome, JobOutcome::Completed { .. }));
}

#[test]
fn if_nobody_opens_it_the_error_is_the_list() {
    let archive = TemporaryFile::holding(b"no archive at all");
    let refusing = ToyArchiveBackend::new("limited").refusing(BackendRefusal::NeedsLocalPath);
    let candidates = set([linked(refusing), linked(ToyArchiveBackend::new("toy"))]);
    let (outcome, events) = run(list_spec(&archive.0, chain([backend("limited"), backend("toy")], vec![])), &candidates);

    let passed_over = vec![(backend("limited"), BackendRefusal::NeedsLocalPath), (backend("toy"), BackendRefusal::NotThisFormat)];
    assert_eq!(error(outcome), JobError::NoBackendAccepted { archive: wire(&archive.0), passed_over });
    assert_eq!(resolution(&events), None);

    let (outcome, _) = run(list_spec(&archive.0, BackendChoice::Chain { rules: vec![], exclusions: vec![] }), &candidates);
    assert_eq!(error(outcome), JobError::NoBackendAccepted { archive: wire(&archive.0), passed_over: vec![] }, "no rule, so nobody was asked");
}

// ---- the four things that stop the chain -------------------------------------

/// 0007 D4.2. The refusal that came before is in the events, since there is no
/// resolution to hold it.
#[test]
fn an_io_error_while_opening_stops_the_chain() {
    let archive = toy_archive();
    let candidates = set([
        linked(ToyArchiveBackend::new("limited").refusing(BackendRefusal::NotThisFormat)),
        linked(MisbehavingBackend::new("unlucky", Misbehaviour::MeetsAnIoError)),
        linked(ToyArchiveBackend::new("toy")),
    ]);
    let (outcome, events) = run(list_spec(&archive.0, chain(["limited", "unlucky", "toy"].map(backend), vec![])), &candidates);

    assert!(matches!(error(outcome), JobError::Io { site, error } if site.path == wire(&archive.0) && error.contains("os error 5")));
    assert_eq!(attempted(&events), ["limited", "unlucky"].map(backend));
    assert_eq!(resolution(&events), None);
    let said = format!("{events:?}");
    assert!(said.contains("BackendPassedOver"), "{said}");
}

/// 0024 item 2.5. `lenient` would open it: it does not look.
#[test]
fn a_disputed_archive_stops_the_chain_before_anyone_more_lenient_is_asked() {
    let archive = toy_archive();
    let reading = ArchiveReading { directory: JobArchiveCentralDirectory { offset: 9, len: 46 }, entries: 1 };
    let dispute = ArchiveDispute { what: "it ends twice".to_owned(), readings: vec![reading] };
    let candidates = set([
        linked(ToyArchiveBackend::new("limited").refusing(BackendRefusal::NotThisFormat)),
        linked(MisbehavingBackend::new("careful", Misbehaviour::FindsADispute(dispute.clone()))),
        linked(ToyArchiveBackend::new("lenient")),
    ]);
    for asked in [ArchiveReadingChoice::Undisputed, ArchiveReadingChoice::Preferred, ArchiveReadingChoice::At(reading.directory)] {
        let mut spec = list_spec(&archive.0, chain(["limited", "careful", "lenient"].map(backend), vec![]));
        let JobKind::List { options, .. } = &mut spec.kind else { unreachable!() };
        options.reading = asked;
        let (outcome, events) = run(spec, &candidates);

        let disputed = JobError::ArchiveDisputed { archive: wire(&archive.0), by: backend("careful"), asked, dispute: Box::new(dispute.clone()) };
        assert_eq!(error(outcome), disputed);
        assert_eq!(attempted(&events), ["limited", "careful"].map(backend));
        assert_eq!((resolution(&events), records(&events).len()), (None, 0));
    }
}

/// Who does not look has nothing to say about a second directory, and says that it
/// did not look. Asked for a certain one, it must not open another in its place.
#[test]
fn a_backend_that_does_not_compare_declines_a_certain_reading_and_no_other() {
    let archive = toy_archive();
    let candidates = set([linked(ToyArchiveBackend::new("toy"))]);
    let with = |reading| {
        let mut spec = list_spec(&archive.0, chain([backend("toy")], vec![]));
        let JobKind::List { options, .. } = &mut spec.kind else { unreachable!() };
        options.reading = reading;
        run(spec, &candidates)
    };
    for reading in [ArchiveReadingChoice::Undisputed, ArchiveReadingChoice::Preferred] {
        let (outcome, events) = with(reading);
        assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
        assert_eq!(listed(&events).unwrap().seal.options.reading, reading, "it is in the seal");
        assert!(!resolution(&events).unwrap().facts.as_ref().unwrap().compares_descriptions);
    }
    let (outcome, _) = with(ArchiveReadingChoice::At(JobArchiveCentralDirectory { offset: 0, len: 0 }));
    let JobError::NoBackendAccepted { passed_over, .. } = error(outcome) else { panic!("another error") };
    assert!(matches!(&passed_over[..], [(_, BackendRefusal::Unsupported(ArchiveFeature::Other(_)))]), "{passed_over:?}");
}

/// The real `rust-zip`, and behind it one that would open anything.
fn careful_then_careless() -> ArchiveCandidateSet {
    let careful = linked_archive_candidates().rows().iter().find(|row| row.candidate == backend("rust-zip")).unwrap().clone();
    set([careful, linked(CarelessZipBackend)])
}

fn list_fixture(name: &str, reading: ArchiveReadingChoice, order: [&str; 2], origin: BackendRuleOrigin) -> (ArchiveJobOutcome, Vec<JobEvent>) {
    let mut choice = chain(order.map(backend), vec![]);
    let BackendChoice::Chain { rules, .. } = &mut choice else { unreachable!() };
    rules[0].origin = origin;
    let mut spec = list_spec(&corpus().join("zip").join(name), choice);
    let JobKind::List { options, .. } = &mut spec.kind else { unreachable!() };
    options.reading = reading;
    run(spec, &careful_then_careless())
}

const CAREFUL_FIRST: [&str; 2] = ["rust-zip", CarelessZipBackend::NAME];

/// 0031 item 2, for every disputed zip of the corpus: whatever is asked for, the answer is
/// that of whoever found the dispute. What was agreed to is a reading of theirs, and the
/// other one would show a file that is in none.
#[test]
fn after_a_dispute_nobody_else_is_asked_whatever_the_reading() {
    let fixtures = [
        ("two-ends.zip", 2),
        ("two-ends-one-split.zip", 2),
        ("two-ends-last-piled-up.zip", 1),
        ("two-ends-both-piled-up.zip", 0),
        ("two-directories.zip", 1),
        ("length-of-the-last-record.zip", 2),
        ("zip64-and-old-directory.zip", 2),
        ("cut-comment-after-another-end.zip", 2),
    ];
    for (name, count) in fixtures {
        let list = |reading| {
            let (outcome, events) = list_fixture(name, reading, CAREFUL_FIRST, BackendRuleOrigin::ShippedDefault);
            assert_eq!(attempted(&events), [backend("rust-zip")], "{name}, {reading:?}");
            (outcome, events)
        };
        let JobError::ArchiveDisputed { dispute, .. } = error(list(ArchiveReadingChoice::Undisputed).0) else { panic!("{name} is disputed") };
        assert_eq!(dispute.readings.len(), count, "{name}: {dispute:?}");

        let nowhere = ArchiveReadingChoice::At(JobArchiveCentralDirectory { offset: 1, len: 1 });
        let not_to_be_had = [Some(nowhere), dispute.readings.is_empty().then_some(ArchiveReadingChoice::Preferred)];
        for reading in not_to_be_had.into_iter().flatten() {
            let JobError::ArchiveDisputed { dispute: again, asked, .. } = error(list(reading).0) else { panic!("{name}, {reading:?}") };
            assert_eq!((again, asked), (dispute.clone(), reading), "{name}");
        }

        let first = dispute.readings.first().map(|reading| (ArchiveReadingChoice::Preferred, reading));
        for (choice, reading) in first.into_iter().chain(dispute.readings.iter().map(|reading| (ArchiveReadingChoice::At(reading.directory), reading))) {
            let (outcome, events) = list(choice);
            assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{name}, {choice:?}: {outcome:?}");
            assert_eq!(records(&events).len() as u64, reading.entries, "{name}, {choice:?}");
            let resolution = resolution(&events).unwrap();
            let anomalies = &resolution.facts.as_ref().unwrap().anomalies;
            assert!(anomalies.contains(&ArchiveAnomaly::Disputed((*dispute).clone())), "{name}, {choice:?}: {anomalies:?}");
            assert!(!anomalies.iter().any(|anomaly| matches!(anomaly, ArchiveAnomaly::OpenedLeniently { .. })), "{name}, {choice:?}: {anomalies:?}");
        }
    }
}

/// 0031 item 4: what is only broken still goes on to the next, `Preferred` or not, and that
/// is what `OpenedLeniently` means.
#[test]
fn a_malformed_zip_that_nobody_disputes_goes_on_to_the_next() {
    for reading in [ArchiveReadingChoice::Undisputed, ArchiveReadingChoice::Preferred] {
        let (outcome, events) = list_fixture("cut-directory.zip", reading, CAREFUL_FIRST, BackendRuleOrigin::ShippedDefault);
        assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
        assert_eq!(attempted(&events), CAREFUL_FIRST.map(backend));
        let anomalies = &resolution(&events).unwrap().facts.as_ref().unwrap().anomalies;
        assert!(matches!(&anomalies[..], [ArchiveAnomaly::OpenedLeniently { refused_by, .. }] if *refused_by == backend("rust-zip")), "{anomalies:?}");
    }
}

/// 0031 item 4: to see what another *program* makes of the file, name it first. The answer
/// says by whose wish it was, and that nobody looked for contradictions.
#[test]
fn who_wants_another_program_s_view_of_a_disputed_archive_names_it_first() {
    for name in ["two-ends-last-piled-up.zip", "two-ends-both-piled-up.zip"] {
        let (outcome, events) = list_fixture(name, ArchiveReadingChoice::Undisputed, [CarelessZipBackend::NAME, "rust-zip"], BackendRuleOrigin::JobOverride);
        assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
        assert_eq!(attempted(&events), [backend(CarelessZipBackend::NAME)]);
        let names: Vec<&str> = records(&events).iter().map(|record| record.metadata.path.decoded.as_str()).collect();
        assert_eq!(names, [CarelessZipBackend::ENTRY]);
        let resolution = resolution(&events).unwrap();
        assert_eq!(resolution.governed_by.as_ref().unwrap().origin, BackendRuleOrigin::JobOverride);
        assert!(!resolution.facts.as_ref().unwrap().compares_descriptions);

        // One that puts it behind stops at the dispute all the same.
        let (outcome, events) = list_fixture(name, ArchiveReadingChoice::Undisputed, CAREFUL_FIRST, BackendRuleOrigin::JobOverride);
        assert!(matches!(error(outcome), JobError::ArchiveDisputed { .. }));
        assert_eq!(attempted(&events), [backend("rust-zip")]);
    }
}

#[test]
fn a_file_that_cannot_be_opened_is_named_and_nobody_is_asked() {
    let missing = TemporaryFile::named("missing");
    let candidates = set([linked(ToyArchiveBackend::new("toy"))]);
    let (outcome, events) = run(list_spec(&missing.0, chain([backend("toy")], vec![])), &candidates);

    let JobError::Io { site, error } = error(outcome) else { panic!("not an I/O error") };
    assert_eq!((site.call, site.path), (JobSyscall::Open, wire(&missing.0)));
    assert!(error.contains("os error 2"), "the system's own text: {error}");
    assert_eq!(attempted(&events), []);
}

fn locked_archive() -> TemporaryFile {
    TemporaryFile::holding(&ToyArchive::independent().file("secret.txt", "hush").locked_as_a_whole("open sesame"))
}

#[test]
fn a_password_nobody_gives_stops_the_chain() {
    let archive = locked_archive();
    let candidates = set([linked(ToyArchiveBackend::new("toy")), linked(ToyArchiveBackend::new("next"))]);
    let spec = list_spec(&archive.0, chain(["toy", "next"].map(backend), vec![]));
    let required = JobError::PasswordRequired { archive: wire(&archive.0), for_entry: None };

    let (outcome, events) = run(spec.clone(), &candidates);
    assert_eq!(error(outcome), required);
    assert!(!events.iter().any(|event| matches!(event, JobEvent::PromptRaised(_))), "an unattended job asks nobody");

    let interactive = JobSpec { prompts: JobPromptRoute::Interactive, ..spec };
    let (outcome, events) = run_replying(interactive, &candidates, |event| match event {
        JobEvent::PromptRaised(prompt) => vec![JobCommand::Answer { prompt: prompt.id, answer: JobPromptAnswer::Dismissed }],
        _ => vec![],
    });
    assert_eq!(error(outcome), required);
    assert_eq!(attempted(&events), [backend("toy")]);
}

#[test]
fn a_question_waits_for_its_answer_and_can_be_put_again() {
    let archive = locked_archive();
    let candidates = set([linked(ToyArchiveBackend::new("toy"))]);
    let spec = JobSpec { prompts: JobPromptRoute::Interactive, ..list_spec(&archive.0, chain([backend("toy")], vec![])) };
    let (outcome, events) = run_replying(spec, &candidates, |event| {
        let JobEvent::PromptRaised(prompt) = event else { return vec![] };
        let password = match prompt.question {
            JobPromptQuestion::Password { attempt: 1, .. } => "guess",
            _ => "open sesame",
        };
        let answer = JobPromptAnswer::Password { password: JobPassword(password.to_owned()), scope: JobPromptScope::ThisOne };
        vec![JobCommand::Answer { prompt: prompt.id, answer }]
    });

    assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
    assert_eq!(records(&events)[0].metadata.path.decoded, "secret.txt");
    assert_eq!(events.iter().filter(|event| matches!(event, JobEvent::PromptRaised(_))).count(), 2);
}

#[test]
fn a_cancel_withdraws_the_question() {
    let archive = locked_archive();
    let candidates = set([linked(ToyArchiveBackend::new("toy"))]);
    let spec = JobSpec { prompts: JobPromptRoute::Interactive, ..list_spec(&archive.0, chain([backend("toy")], vec![])) };
    let mut raised = None;
    let (outcome, events) = run_replying(spec, &candidates, |event| match event {
        JobEvent::PromptRaised(prompt) => {
            raised = Some(prompt.id);
            vec![]
        }
        JobEvent::StateChanged(JobState::AwaitingDecision { .. }) => vec![JobCommand::Cancel],
        _ => vec![],
    });

    assert!(matches!(&outcome.outcome, JobOutcome::Cancelled { abandoned, .. } if abandoned.is_empty()), "{outcome:?}");
    assert!(events.contains(&JobEvent::PromptWithdrawn(raised.unwrap())));
}

// ---- entries, on their way ---------------------------------------------------

#[test]
fn no_batch_has_more_than_4096_entries_and_all_arrive_in_order() {
    let archive = toy_archive();
    let candidates = set([linked(EndlessBackend::of(10_000))]);
    let (outcome, events) = run(list_spec(&archive.0, chain([backend("endless")], vec![])), &candidates);

    let batches: Vec<usize> = events.iter().filter_map(|event| if let JobEvent::Entries(batch) = event { Some(batch.len()) } else { None }).collect();
    assert!(batches.len() >= 3 && batches.iter().all(|len| (1..=4096).contains(len)), "{batches:?}");
    assert!(records(&events).iter().map(|record| record.ordinal).eq(0..10_000));
    assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
    assert_eq!(listed(&events).unwrap().seal.entries, 10_000);
    let JobEvent::Progress(last) = &events[events.len() - 2] else { unreachable!() };
    assert_eq!((last.entries.done, last.entries.total), (10_000, JobTotal::Known(10_000)));
    assert_eq!(last.current_entry.as_ref().map(|label| label.0.as_str()), Some("photos"));
}

/// 0014 Deferred 1: a frame is 16 MiB, whatever the names are.
#[test]
fn a_batch_of_long_names_is_closed_by_its_size() {
    let long_name = "n".repeat(1024 * 1024);
    let archive = TemporaryFile::holding(&ToyArchive::independent().file(long_name, "").to_bytes());
    let candidates = set([linked(EndlessBackend::of(40))]);
    let (_, events) = run(list_spec(&archive.0, chain([backend("endless")], vec![])), &candidates);

    let batches: Vec<usize> = events.iter().filter_map(|event| if let JobEvent::Entries(batch) = event { Some(batch.len()) } else { None }).collect();
    assert_eq!(batches.iter().sum::<usize>(), 40);
    assert!(batches.iter().all(|len| *len <= 15), "{batches:?}");
    assert!(batches.iter().any(|len| *len > 1), "one that is not full is not closed: {batches:?}");
}

/// 0008 §3, "or 50 ms per batch": what a slow disk has given so far is shown.
#[test]
fn a_batch_does_not_wait_until_it_is_full() {
    let archive = toy_archive();
    let candidates = set([linked(EndlessBackend { copies: 40, pause: Duration::from_millis(10) })]);
    let (_, events) = run(list_spec(&archive.0, chain([backend("endless")], vec![])), &candidates);
    let batches = events.iter().filter(|event| matches!(event, JobEvent::Entries(_))).count();
    // 400 ms at the least.
    assert!(batches >= 4, "{batches}");
}

#[test]
fn a_cancelled_listing_stops_and_has_no_seal() {
    let archive = toy_archive();
    let candidates = set([linked(EndlessBackend::of(u64::MAX))]);
    let (outcome, events) = run_replying(list_spec(&archive.0, chain([backend("endless")], vec![])), &candidates, |event| match event {
        JobEvent::Entries(_) => vec![JobCommand::Cancel, JobCommand::Cancel],
        _ => vec![],
    });

    let JobOutcome::Cancelled { abandoned, .. } = outcome.outcome else { panic!("{outcome:?}") };
    assert_eq!((listed(&events), abandoned), (None, vec![]));
    assert_eq!(events.iter().filter(|event| **event == JobEvent::StateChanged(JobState::Cancelling)).count(), 1);
}

#[test]
fn a_paused_listing_stands_still_until_it_is_resumed() {
    let archive = toy_archive();
    let candidates = set([linked(EndlessBackend::of(100_000))]);
    let mut paused = false;
    let mut spec = list_spec(&archive.0, chain([backend("endless")], vec![]));
    // Between the pause and the end of it: long enough for the rest to come, if
    // it did.
    spec.tuning.progress_cadence = Duration::from_millis(500);
    let (outcome, events) = run_replying(spec, &candidates, |event| match event {
        JobEvent::Entries(_) if !paused => {
            paused = true;
            vec![JobCommand::Pause]
        }
        // Not at once, or there would be nothing to see.
        JobEvent::Progress(_) if paused => vec![JobCommand::Resume],
        _ => vec![],
    });

    assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }));
    let states: Vec<&JobState> = events.iter().filter_map(|event| if let JobEvent::StateChanged(state) = event { Some(state) } else { None }).collect();
    let by = JobPauseOrigin::Command;
    assert_eq!(states, [&JobState::Planning, &JobState::Running, &JobState::Paused { by }, &JobState::Running]);

    let is_paused = |event: &&JobEvent| **event == JobEvent::StateChanged(JobState::Paused { by });
    let while_paused = events.iter().skip_while(|event| !is_paused(event)).skip(1).take_while(|event| !matches!(event, JobEvent::StateChanged(_)));
    let came = while_paused.filter(|event| matches!(event, JobEvent::Entries(_))).count();
    // Two on their way, and the one that was being filled.
    assert!(came <= 3, "{came} batches, of 25 at the least");
}

// ---- what does not come back -------------------------------------------------

/// Rung 3 of 0008 §3's ladder.
#[test]
fn a_thread_that_does_not_come_back_is_given_up_on_by_name() {
    let archive = toy_archive();
    for (marked, how) in [(true, Misbehaviour::IsStuck as fn(Gate) -> Misbehaviour), (false, Misbehaviour::IsStuckSilently)] {
        let gate = Gate::default();
        let candidates = set([linked(MisbehavingBackend::new("stuck", how(gate.clone())))]);
        let mut spec = list_spec(&archive.0, chain([backend("stuck")], vec![]));
        spec.tuning.stall_after = Duration::from_millis(50);
        let started = Instant::now();
        let grace = spec.tuning.cancel_grace;
        let (outcome, events) = run_replying(spec, &candidates, |event| match event {
            JobEvent::StateChanged(JobState::Stalled { .. }) if marked => vec![JobCommand::Cancel],
            JobEvent::Diagnostic(_) if !marked => vec![JobCommand::Cancel],
            _ => vec![],
        });

        let JobOutcome::Cancelled { abandoned, .. } = outcome.outcome else { panic!("{outcome:?}") };
        let [worker] = &abandoned[..] else { panic!("{abandoned:?}") };
        assert_eq!(worker.thread, "job-00000000000000000123456789abcdef/read");
        assert_eq!((worker.site.call, &worker.site.path), (JobSyscall::Read, &wire(&archive.0)));
        assert!((grace..Duration::from_secs(3)).contains(&started.elapsed()), "it had its time to come back, and no more: {:?}", started.elapsed());
        // Only a marked call is known to be a wait.
        assert_eq!(events.iter().any(|event| matches!(event, JobEvent::StateChanged(JobState::Stalled { .. }))), marked);
        let stalled_for = events.iter().find_map(|event| if let JobEvent::StateChanged(JobState::Stalled { stalled_for, .. }) = event { Some(*stalled_for) } else { None });
        assert!(stalled_for.is_none_or(|stalled_for| stalled_for >= Duration::from_millis(50)), "{stalled_for:?}");
        gate.open();
    }
}

/// 0008 §3 has a job `Stalled` when no worker has progressed, and one that comes and
/// goes has.
#[test]
fn a_disk_that_is_slow_and_answers_is_not_stalled() {
    let archive = toy_archive();
    let candidates = set([linked(MisbehavingBackend::new("slow", Misbehaviour::IsSlow))]);
    let mut spec = list_spec(&archive.0, chain([backend("slow")], vec![]));
    spec.tuning.stall_after = Duration::from_millis(500);
    let (outcome, events) = run(spec, &candidates);
    assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
    assert!(!events.iter().any(|event| matches!(event, JobEvent::StateChanged(JobState::Stalled { .. }))), "{events:?}");
}

/// The venue decides what a panic means, so it gets it whole.
#[test]
fn a_panic_in_a_backend_comes_out_of_the_engine_after_the_candidate_was_named() {
    let archive = toy_archive();
    for (how, says) in [
        (Misbehaviour::PanicsWhenLookedFor, "not what it seemed"),
        (Misbehaviour::PanicsInOpen, "index is 7"),
    ] {
        let refusing = ToyArchiveBackend::new("innocent").refusing(BackendRefusal::NotThisFormat);
        let candidates = set([linked(refusing), linked(MisbehavingBackend::new("faulty", how))]);
        let spec = list_spec(&archive.0, chain(["innocent", "faulty"].map(backend), vec![]));
        let mut link = RecordingLink::replying(|_: &JobEvent| vec![]);
        let panic = catch_unwind(AssertUnwindSafe(|| run_job_among(spec, &mut link, &candidates))).unwrap_err();

        let message = panic.downcast_ref::<String>().cloned().or(panic.downcast_ref::<&str>().map(|text| (*text).to_owned())).unwrap();
        assert!(message.contains(says), "{message}");
        assert_eq!(attempted(&link.events).last(), Some(&backend("faulty")));
        assert!(!link.events.iter().any(|event| matches!(event, JobEvent::Finished(_))));
    }
}

/// Its entries were sent and can be seen; nothing can address them. It is an error
/// like any other of the backend's own, and not a crash of anything.
#[test]
fn a_seal_that_is_not_of_the_listing_fails_the_job_and_names_the_backend() {
    let archive = toy_archive();
    let candidates = set([linked(MisbehavingBackend::new("faulty", Misbehaviour::SealsSomethingElse))]);
    let (outcome, events) = run(list_spec(&archive.0, chain([backend("faulty")], vec![])), &candidates);

    assert_eq!(records(&events).len(), 1);
    let JobError::NoBackendAccepted { passed_over, .. } = error(outcome) else { panic!("another error") };
    let [(candidate, BackendRefusal::Failed { what })] = &passed_over[..] else { panic!("{passed_over:?}") };
    assert_eq!(*candidate, backend("faulty"));
    assert!(what.starts_with("it vouched for 2 entries") && what.contains("and gave 1"), "{what}");
}

/// Windows' own words for this are "Access is denied", and Linux's come only when
/// the first byte is read.
#[test]
fn a_folder_is_called_one_whatever_the_system_says() {
    let candidates = set([linked(ToyArchiveBackend::new("toy"))]);
    let (outcome, events) = run(list_spec(&corpus(), chain([backend("toy")], vec![])), &candidates);
    let JobError::Io { site, error } = error(outcome) else { panic!("not an I/O error") };
    assert_eq!((site.call, site.path), (JobSyscall::Open, wire(&corpus())));
    assert!(error.contains("a folder"), "{error}");
    assert_eq!(attempted(&events), []);
}

// ---- the real one ------------------------------------------------------------

fn run_linked(archive: &Path) -> (ArchiveJobOutcome, Vec<JobEvent>) {
    let mut link = RecordingLink::replying(|_: &JobEvent| vec![]);
    let outcome = run_job(list_spec(archive, chain([backend("rust-zip")], vec![])), &mut link);
    (outcome, link.events)
}

#[test]
fn a_real_zip_is_listed_as_the_transcript_says() {
    let archive = corpus().join("zip/dup.zip");
    let (_, events) = run_linked(&archive);
    assert_eq!(comparable(&events).len(), 8, "planning, attempting, planned, running, entries, listed, own headers, finished");
    check_transcript("list-zip.txt", &wire(&archive), &events);
}

/// Every zip of the corpus, against what its own test wrote down in
/// `expected/rust-zip.txt`: names and what they rest on, sizes, places, or why it
/// is refused.
#[test]
fn the_corpus_is_listed_as_written_down() {
    let expected = std::fs::read_to_string(corpus().join("expected/rust-zip.txt")).unwrap().replace("\r\n", "\n");
    let mut fixtures = 0;
    for part in expected.split("\n\n").skip(1) {
        let (name, expected) = part.split_once('\n').unwrap();
        let (outcome, events) = run_linked(&corpus().join(name));
        fixtures += 1;

        let refused = expected.lines().find_map(|line| line.strip_prefix("  refused: "));
        if let Some(why) = refused {
            let found = match error(outcome) {
                JobError::ArchiveDisputed { by, asked, dispute, .. } => {
                    assert_eq!((by, asked), (backend("rust-zip"), ArchiveReadingChoice::Undisputed));
                    let readings = dispute.readings.iter().map(|ArchiveReading { directory, entries }| {
                        format!("{} bytes at {}, {entries} entries", directory.len, directory.offset)
                    });
                    format!("disputed: {}. Can be opened: [{}]", dispute.what, readings.collect::<Vec<_>>().join("; "))
                }
                JobError::NoBackendAccepted { passed_over, .. } => match &passed_over[..] {
                    [(_, BackendRefusal::Malformed { what, at })] => format!("malformed at {}: {what}", at.unwrap()),
                    [(_, other)] => format!("{other:?}"),
                    _ => panic!("{name}: {passed_over:?}"),
                },
                other => panic!("{name}: {other:?}"),
            };
            assert_eq!(found, why, "{name}");
            continue;
        }

        // An entry's first line is indented by two and starts with its number;
        // the next has its sizes.
        let lines: Vec<&str> = expected.lines().collect();
        let mut wanted = lines.windows(2).filter(|pair| pair[0].starts_with("  ") && pair[0][2..].starts_with(|c: char| c.is_ascii_digit()));
        for record in records(&events) {
            let pair = wanted.next().unwrap_or_else(|| panic!("{name}: more entries than expected"));
            let path = &record.metadata.path;
            let first = format!("  {} {:?} ({} {:?}", record.ordinal, path.decoded, path.decoding.encoding.0, path.decoding.basis);
            assert!(pair[0].starts_with(&first), "{name}: {first} is not {}", pair[0]);
            for (word, fact) in [("size", &record.metadata.size), ("packed", &record.metadata.packed_size), ("at", &record.check.entry_offset)] {
                if let diogenes_archive_model::ArchiveReported::Reported(number) = fact {
                    assert!(pair[1].contains(&format!("{word} {number}")), "{name}: {word} {number} is not in {}", pair[1]);
                }
            }
        }
        assert_eq!(wanted.next(), None, "{name}: fewer entries than expected");
        assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{name}: {outcome:?}");
    }
    let zips = std::fs::read_dir(corpus().join("zip")).unwrap().count();
    assert_eq!(fixtures, zips);
}

// ---- after the listing: what the archive says twice (0037 item 3) -------------------

const OTHER_NAME: EntryOwnHeaderDisagreement = EntryOwnHeaderDisagreement { name: true, size: false, method: false, checksum: false, absent: false };
const NOTHING: EntryOwnHeaderDisagreement = EntryOwnHeaderDisagreement { name: false, ..OTHER_NAME };

fn compare(by: ComparingBackend) -> (ArchiveJobOutcome, Vec<JobEvent>) {
    run(list_spec(&toy_archive().0, chain([backend("comparing")], vec![])), &set([linked(by)]))
}

/// Everything after `Listed` that is about it: the total last said, and the remarks.
fn own_headers(events: &[JobEvent]) -> (u64, Vec<EntryOwnHeaderRemark>) {
    let after = events.iter().skip_while(|event| !matches!(event, JobEvent::Listed(_)));
    let (mut total, mut remarks) = (0, vec![]);
    for event in after {
        if let JobEvent::OwnHeaders { compared, differ } = event {
            assert!(*compared >= total && differ.len() <= 4096, "{compared} after {total}, {} remarks", differ.len());
            total = *compared;
            remarks.extend(differ);
        }
    }
    (total, remarks)
}

/// 0037 item 1: every entry, the seal, what was found; and what is only known later, later.
#[test]
fn a_listing_is_complete_before_own_headers_are_compared() {
    let finds = (0..10_000).map(|ordinal| if ordinal == 7 || ordinal > 5000 { OTHER_NAME } else { NOTHING }).collect();
    let (outcome, events) = compare(ComparingBackend { finds, pause: Duration::ZERO, ending: ComparisonEnding::Ends(Ok(OwnHeaderComparison::Finished)) });

    let at = |is: fn(&JobEvent) -> bool| events.iter().position(is).unwrap();
    assert!(events.iter().rposition(|event| matches!(event, JobEvent::Entries(_))).unwrap() < at(|event| matches!(event, JobEvent::Listed(_))));
    assert!(at(|event| matches!(event, JobEvent::Listed(_))) < at(|event| matches!(event, JobEvent::OwnHeaders { .. })), "and nothing is said of them before");
    assert_eq!(events.iter().filter(|event| matches!(event, JobEvent::Listed(_))).count(), 1);
    let (total, remarks) = own_headers(&events);
    assert_eq!((total, remarks.len()), (10_000, 5000));
    assert!(remarks.iter().map(|remark| remark.ordinal).eq([7].into_iter().chain(5001..10_000)));
    assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
    let disagree = EntryDisagreementCounts { name: 5000, ..Default::default() };
    assert_eq!(outcome.archive.own_headers, ArchiveOwnHeaders::Compared { entries: 10_000, disagree, end: OwnHeaderComparisonEnd::Finished });
}

/// 0037 item 3.3. The job is `Completed`, and says how far it came.
#[test]
fn nothing_that_goes_wrong_after_a_listing_makes_it_fail() {
    let site = JobSyscallSite { call: JobSyscall::Read, path: wire("/mnt/nas/a.zip".as_ref()) };
    let errors = [
        ArchiveError::Io { site, error: "Input/output error (os error 5)".to_owned() },
        ArchiveError::Damaged { what: "its directory is not what it was when it was opened".to_owned() },
        ArchiveError::Unsupported(ArchiveFeature::MultiVolume),
        ArchiveError::PasswordRequired { for_entry: None },
        ArchiveError::FacilityFailed { what: "out of memory".to_owned() },
    ];
    let ends = errors.map(|error| (OwnHeaderComparisonEnd::Stopped { because: error.to_string() }, Err(error)));
    for (expected, ended) in ends.into_iter().chain([(OwnHeaderComparisonEnd::LongerThanTheFile, Ok(OwnHeaderComparison::LongerThanTheFile))]) {
        let (outcome, events) = compare(ComparingBackend { finds: vec![NOTHING, OTHER_NAME], pause: Duration::ZERO, ending: ComparisonEnding::Ends(ended) });
        assert_eq!(own_headers(&events), (2, vec![EntryOwnHeaderRemark { ordinal: 1, disagrees: OTHER_NAME }]), "what was found so far is said: {expected:?}");
        assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{expected:?}: {outcome:?}");
        let disagree = EntryDisagreementCounts { name: 1, ..Default::default() };
        assert_eq!(outcome.archive.own_headers, ArchiveOwnHeaders::Compared { entries: 2, disagree, end: expected });
        assert!(listed(&events).is_some());
    }
}

#[test]
fn a_backend_that_compares_nothing_says_so_and_nothing_else() {
    let not_compared = ComparingBackend { finds: vec![], pause: Duration::ZERO, ending: ComparisonEnding::Ends(Ok(OwnHeaderComparison::NotCompared)) };
    for (outcome, events) in [compare(not_compared), run(list_spec(&toy_archive().0, chain([backend("toy")], vec![])), &set([linked(ToyArchiveBackend::new("toy"))]))] {
        assert!(!events.iter().any(|event| matches!(event, JobEvent::OwnHeaders { .. })));
        assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{outcome:?}");
        assert_eq!(outcome.archive.own_headers, ArchiveOwnHeaders::NotCompared);
    }
}

/// While there is progress, somebody who shows it hears of it twice a second; and a remark, for
/// which a notice may have to come up, does not wait that long.
#[test]
fn a_slow_comparison_says_how_far_it_is() {
    let slow = |finds: Vec<_>| ComparingBackend { finds, pause: Duration::from_millis(20), ending: ComparisonEnding::Ends(Ok(OwnHeaderComparison::Finished)) };
    let (_, events) = compare(slow(vec![NOTHING; 60]));
    let said = events.iter().filter(|event| matches!(event, JobEvent::OwnHeaders { .. })).count();
    // 1.2 s at the least, and the last word.
    assert!((3..30).contains(&said), "{said}");

    let mut before_the_remark = 0;
    let mut finds = vec![NOTHING; 60];
    finds[0] = OTHER_NAME;
    let (_, events) = compare(slow(finds));
    for event in &events {
        if let JobEvent::OwnHeaders { compared, differ } = event
            && !differ.is_empty()
        {
            before_the_remark = *compared;
        }
    }
    assert!((1..15).contains(&before_the_remark), "it waited for {before_the_remark} entries");
}

/// The listing stands, and how far the rest came is in the outcome, whether the threads came
/// back or not.
#[test]
fn a_cancel_after_the_listing_ends_the_comparison() {
    let stuck = Gate::default();
    let went_on = ComparingBackend { finds: vec![NOTHING; 100_000], pause: Duration::from_millis(1), ending: ComparisonEnding::Panics };
    // Before it looks whether to go on.
    let is_stuck = ComparingBackend { finds: vec![], pause: Duration::ZERO, ending: ComparisonEnding::IsStuck(stuck.clone()) };
    for (by, because) in [(went_on, "cancelled"), (is_stuck, "did not come back")] {
        let archive = toy_archive();
        let mut spec = list_spec(&archive.0, chain([backend("comparing")], vec![]));
        spec.tuning.cancel_grace = Duration::from_millis(200);
        let (outcome, events) = run_replying(spec, &set([linked(by)]), |event| if let JobEvent::Listed(_) = event { vec![JobCommand::Cancel] } else { vec![] });
        assert!(matches!(outcome.outcome, JobOutcome::Cancelled { .. }), "{outcome:?}");
        let ArchiveOwnHeaders::Compared { end: OwnHeaderComparisonEnd::Stopped { because: found }, .. } = &outcome.archive.own_headers else { panic!("{outcome:?}") };
        assert!(found.contains(because), "{found}");
        assert_eq!(listed(&events).unwrap().seal.entries, 4);
    }
    stuck.open();
}

/// 0037 item 8, test 6, as far as the engine: what is known at the end only is not said before,
/// and not as "none".
#[test]
fn what_only_the_end_of_a_listing_tells_is_said_there() {
    for (by, is_known) in [(ToyArchiveBackend::new("toy"), true), (ToyArchiveBackend::new("toy").learning_contents_by_listing(), false)] {
        let (_, events) = run(list_spec(&toy_archive().0, chain([backend("toy")], vec![])), &set([linked(by)]));
        let known = resolution(&events).unwrap().facts.as_ref().unwrap().contents.clone();
        let findings = &listed(&events).unwrap().findings;
        assert_eq!(findings.anomalies, [ArchiveAnomaly::DuplicateNames { count: 2 }]);
        assert_eq!(known, if is_known { ArchiveContentsFacts::Known(findings.clone()) } else { ArchiveContentsFacts::AfterAllEntries });
    }
}

// ---- what is not written yet -------------------------------------------------

#[test]
fn a_test_reads_every_entry_and_says_which_is_damaged() {
    let mut bytes = ToyArchive::independent().file("sound", "1234").file("damaged", "56789").to_bytes();
    let at = bytes.windows(5).position(|five| five == b"56789").unwrap();
    bytes[at] ^= 1;
    let archive = TemporaryFile::holding(&bytes);
    let spec = JobSpec {
        kind: JobKind::Test { archive: wire(&archive.0), fingerprint: None, selection: EntrySelection::All },
        ..list_spec(&archive.0, chain([backend("toy")], vec![]))
    };
    let (outcome, _) = run(spec, &set([linked(ToyArchiveBackend::new("toy"))]));

    let JobOutcome::Completed { committed, .. } = outcome.outcome else { panic!("{outcome:?}") };
    assert_eq!((committed.entries, committed.entries_left_out()), (0, 1));
    let diagnostics = outcome.archive.diagnostics;
    assert!(diagnostics.iter().any(|note| matches!(note, JobDiagnostic::EntryFailed { entry, .. } if entry.decoded == "damaged")), "{diagnostics:?}");
}

#[test]
fn other_jobs_fail_and_name_the_package_that_will_do_them() {
    let archive = toy_archive();
    let before = std::fs::read(&archive.0).unwrap();
    let candidates = set(["toy", "nobody-named-it"].map(|id| linked(ToyArchiveBackend::new(id))));
    let spec = JobSpec {
        kind: JobKind::Delete {
            archive: wire(&archive.0),
            fingerprint: JobArchiveFingerprint { size: before.len() as u64, modified: None, zip_central_directory: None },
            selection: EntrySelection::All,
        },
        ..list_spec(&archive.0, chain([backend("toy")], vec![]))
    };
    let (outcome, _) = run(spec, &candidates);

    let Some(JobError::NoBackendAccepted { passed_over, .. }) = &outcome.archive.error else { panic!("{outcome:?}") };
    assert!(matches!(&passed_over[..], [(candidate, BackendRefusal::NotInThisBuild { .. })] if *candidate == backend("toy")), "{passed_over:?}");
    let diagnosis = {
        let end = ArchiveJobEnd::reported(outcome);
        diagnosis_of_end(&end.end, end.archive.as_ref()).unwrap()
    };
    assert!(diagnosis.contains("deleting from an archive is not written yet; it is roadmap package M5.A"), "{diagnosis}");
    assert_eq!(std::fs::read(&archive.0).unwrap(), before);
}
