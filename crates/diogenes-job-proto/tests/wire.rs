//! Every type of this crate crosses the job boundary unchanged, in both of
//! the wire's encodings; and what happens when the two ends are not the same
//! build (0008 §2; roadmap M0.2b).

#[path = "../../diogenes-archive-model/tests/samples/mod.rs"]
mod samples;
#[path = "../../diogenes-job-model/tests/support/mod.rs"]
mod support;

use std::sync::Mutex;
use std::time::Duration;

use diogenes_archive_model::{ArchiveCreateOptions, ArchiveReadingChoice, BackendCandidate, BackendId, EntryOwnHeaderDisagreement, EntrySelection};
use diogenes_job_model::*;
use diogenes_job_proto::*;
use support::WireCoverage;

fn wire_path(name: &[u8]) -> JobWirePath {
    JobWirePath { os: JobWireOsString::Unix(name.to_vec()), access_grant: None }
}

fn archive() -> JobWirePath {
    wire_path(b"/home/v/caf\xe9.zip")
}

fn staging() -> JobWirePath {
    wire_path(b"/home/v/.diogenes-staging-2a")
}

fn site() -> JobSyscallSite {
    JobSyscallSite { call: JobSyscall::Write, path: wire_path(b"/mnt/nas/big") }
}

fn holds() -> Vec<JobArchiveHold> {
    vec![
        JobArchiveHold::NoDocument,
        JobArchiveHold::To(JobWireOsString::Unix(b"/srv/caf\xe9.zip".to_vec())),
        JobArchiveHold::PlaceNotFound { because: "EACCES".to_owned() },
    ]
}

fn kinds() -> Vec<JobKind> {
    let fingerprint = samples::fingerprint;
    let mut kinds = vec![
        JobKind::List { archive: archive(), options: samples::seal().options },
        JobKind::Add {
            archive: archive(),
            fingerprint: None,
            inputs: vec![wire_path(b"a"), wire_path(b"\xff")],
            format: samples::tar_zst(),
            options: ArchiveCreateOptions::default(),
        },
        JobKind::Delete { archive: archive(), fingerprint: fingerprint(), selection: EntrySelection::All },
        JobKind::Test { archive: archive(), fingerprint: Some(fingerprint()), selection: EntrySelection::All },
        JobKind::ProbeBackends,
    ];
    kinds.extend(samples::selections().into_iter().map(|selection| JobKind::Extract {
        archive: archive(),
        fingerprint: Some(fingerprint()),
        held_to: JobArchiveHold::To(JobWireOsString::Unix(b"/srv/caf\xe9.zip".to_vec())),
        selection,
        destination: wire_path(b"/home/v"),
    }));
    kinds.extend(holds().into_iter().map(|held_to| JobKind::Extract {
        archive: archive(),
        fingerprint: None,
        held_to,
        selection: EntrySelection::All,
        destination: wire_path(b"/home/v"),
    }));
    kinds
}

fn overrides() -> JobPlanOverrides {
    JobPlanOverrides {
        shape: Some(JobPipelineShape::SequentialDecode { writers: 1 }),
        stream_threshold: Some(0),
        chunk: Some(1),
        depth: Some(2),
        commit: Some(JobCommitUnit::PerFile),
        durability: Some(JobDurability::SyncEveryFile),
        reasons: Some(vec![JobPlanReason("the caller said so".to_owned())]),
    }
}

fn specs() -> Vec<JobSpec> {
    let mut specs = Vec::new();
    for kind in kinds() {
        for backend in samples::choices() {
            specs.push(JobSpec {
                id: JobId(u128::MAX - 1),
                kind: kind.clone(),
                backend,
                plan_overrides: overrides(),
                staging: JobStagingPlan { directories: vec![staging()] },
                conflicts: JobConflictPolicy::Ask,
                prompts: JobPromptRoute::Unattended,
                isolation: Some(JobIsolation::InProcess),
                on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
                tuning: JobTuning::default(),
            });
        }
    }
    specs
}

fn plan() -> JobExecutionPlan {
    JobExecutionPlan {
        shape: JobPipelineShape::PerEntryFanOut { workers: 8, closers: 16 },
        stream_threshold: 64 << 20,
        chunk: 1 << 20,
        depth: 8,
        commit: JobCommitUnit::StagedRoot,
        durability: JobDurability::None,
        reasons: vec![JobPlanReason("2 writers: destination seek penalty unknown".to_owned())],
    }
}

fn name_changes() -> Vec<DestinationNameChange> {
    vec![
        DestinationNameChange::ReservedDeviceName,
        DestinationNameChange::TrailingDotOrSpace,
        DestinationNameChange::ReservedCharacter('?'),
        DestinationNameChange::ControlCharacter,
        DestinationNameChange::InvalidUtf8Replaced,
        DestinationNameChange::CaseFoldCollision,
        DestinationNameChange::NormalisationCollision,
        DestinationNameChange::LongPathPrefixed,
        DestinationNameChange::StoredBytesUsedVerbatim,
    ]
}

fn makes() -> JobMakes {
    JobMakes { entries: 200, files: 200, folders: 380_000, unlisted_folders: 380_000, bytes: Some(u64::MAX) }
}

fn applied() -> Vec<DestinationApplied> {
    vec![
        DestinationApplied::Applied { what: "mode".to_owned() },
        DestinationApplied::CouldNotApply { what: "quarantine marker".to_owned(), because: "ENOTSUP".to_owned() },
    ]
}

fn diagnostics() -> Vec<JobDiagnostic> {
    let path = samples::path;
    let failure = JobFailure { what: "It did not decode.".to_owned(), to: None, remedy: None, way_past: None };
    let mut diagnostics = vec![
        JobDiagnostic::RanInProcess { error: JobStartError::WorkerNotSpawned { program: archive(), error: "ENOENT".to_owned() } },
        JobDiagnostic::DeviceNotKnown { path: archive(), not_read: vec!["the free space: no such device".to_owned()] },
        JobDiagnostic::GuaranteeDegraded { because: "this file system cannot rename without replacing".to_owned() },
        JobDiagnostic::MayNotFit { destination: archive(), makes: makes(), free_files: Some(0), free_bytes: None },
        JobDiagnostic::IncompleteFileLeft { entry: path(), left: archive(), error: "EACCES".to_owned() },
        JobDiagnostic::ConflictSkipped { entry: path(), existing: archive() },
        JobDiagnostic::EntryFailed { entry: path(), error: failure, diagnosis: Some("two checksums".to_owned()) },
        JobDiagnostic::MoreEntriesNotNamed { count: 999_000 },
        JobDiagnostic::BackendAttempting { candidate: samples::backend() },
        JobDiagnostic::BackendHandedOff(samples::hand_off()),
        JobDiagnostic::DelegateTerms {
            delegate: diogenes_archive_model::ArchiveDelegateId("macos-ditto".to_owned()),
            terms: samples::terms(),
        },
        JobDiagnostic::DestinationNameChanged {
            entry: path(),
            // A Windows name, ill-formed: destinations are not always this machine's kind.
            name: JobWireOsString::Windows(vec![0xd800, 0x5f]),
            changes: name_changes(),
        },
        JobDiagnostic::ApplierResult { applier: DestinationApplierId("UnixModeAndXattrApply".to_owned()), entry: path(), applied: applied() },
    ];
    diagnostics.extend(
        samples::refusals().into_iter().map(|refusal| JobDiagnostic::BackendPassedOver { candidate: samples::backend(), refusal }),
    );
    diagnostics
}

fn errors() -> Vec<JobError> {
    vec![
        JobError::ArchiveChangedSinceListed { archive: archive(), listed: samples::fingerprint(), found: samples::fingerprint() },
        JobError::ArchiveLeadsElsewhere { archive: archive(), held_to: JobWireOsString::Unix(b"/srv/a.zip".to_vec()), found: JobWireOsString::Windows(vec![0xd800]) },
        JobError::ListingNoLongerMatches { archive: archive(), wanted: samples::entry_ref(), found: Some(samples::check()) },
        JobError::NoBackendAccepted {
            archive: archive(),
            passed_over: samples::refusals().into_iter().map(|refusal| (samples::backend(), refusal)).collect(),
        },
        JobError::ArchiveDisputed {
            archive: archive(),
            by: samples::backend(),
            asked: ArchiveReadingChoice::At(samples::dispute().readings[1].directory),
            dispute: Box::new(samples::dispute()),
        },
        JobError::HandOffNotVerified {
            from: Box::new(samples::seal()),
            why: Box::new(samples::refusals().remove(5)),
            to: BackendCandidate::Backend(BackendId("rust-zip".to_owned())),
            entry: samples::entry_ref(),
            matches: 2,
        },
        JobError::DelegateResultDiffers {
            delegate: diogenes_archive_model::ArchiveDelegateId("gnome-autoar".to_owned()),
            difference: "3 files are missing".to_owned(),
        },
        JobError::PasswordRequired { archive: archive(), for_entry: Some(samples::path()) },
        JobError::ArchiveDamaged { archive: archive(), what: "unexpected end of data".to_owned() },
        JobError::MakesTooManyFolders { archive: archive(), entries: 6, folders: 10_000, is_all: false },
        JobError::NotEnoughRoom { destination: archive(), makes: makes(), free_files: Some(1), free_bytes: None },
        JobError::ArchiveNotOpened { archive: archive(), error: "No such file or directory".to_owned() },
        JobError::Io { site: site(), error: "No space left on device".to_owned() },
        JobError::ReplaceLeftOriginal { archive: archive(), staged: staging(), error: "access denied".to_owned() },
        JobError::ReplaceLeftNameVacant { archive: archive(), original: Some(wire_path(b"b~")), staged: staging(), error: "1177".to_owned() },
    ]
}

fn found() -> ArchiveJobFindings {
    ArchiveJobFindings { changed: Some(samples::fingerprint()), own_headers: samples::own_headers() }
}

fn own_header_remark() -> EntryOwnHeaderRemark {
    EntryOwnHeaderRemark { ordinal: u64::MAX, disagrees: EntryOwnHeaderDisagreement { name: true, size: true, ..Default::default() } }
}

fn account() -> JobAccount {
    let because = JobFailure { what: "It did not decode.".to_owned(), to: None, remedy: None, way_past: None };
    let named = vec![JobAccountItem { item: JobItemLabel("a".to_owned()), fate: JobAccountFate::NotThere(because) }];
    JobAccount::of(vec![JobAccountPart { cause: JobAccountCause::Damaged, count: 1, named }])
}

fn outcomes() -> Vec<ArchiveJobOutcome> {
    let committed = || JobCommitReport { entries: 9, bytes: u64::MAX, folders: 3, entries_left_out: 1, in_place: JobInPlace { things: u64::MAX, may_be_more: true } };
    let mut outcomes = vec![
        ArchiveJobOutcome::completed(committed(), account(), diagnostics(), found()),
        ArchiveJobOutcome::cancelled(JobCommitReport::default(), Vec::new(), vec![staging()], found()),
    ];
    outcomes.extend(errors().into_iter().map(|error| ArchiveJobOutcome::failed(error, committed(), Vec::new(), Vec::new(), found())));
    outcomes
}

/// However a job of an archive can end, for a host that says it.
fn ends() -> Vec<ArchiveJobEnd> {
    let mut ends: Vec<ArchiveJobEnd> = outcomes().into_iter().map(ArchiveJobEnd::reported).collect();
    let killed = JobEnd::Killed { waited: Duration::from_secs(5), why: JobKillReason::CancelNotHonoured, staging_left: None };
    ends.extend([
        ArchiveJobEnd::not_started(JobStartError::BuildMismatch { host: "a".to_owned(), worker: "b".to_owned() }),
        ArchiveJobEnd::worker_died(JobWorkerExit::Signal(11), Some(samples::delegate()), Some(samples::path()), "a\nb".to_owned()),
        ArchiveJobEnd::worker_died(JobWorkerExit::Code(1), None, None, String::new()),
        ArchiveJobEnd { end: killed, archive: None },
    ]);
    ends
}

#[test]
fn every_type_round_trips() {
    let mut wire = WireCoverage::default();

    wire.samples(&[JobHello { build_id: "0.0.0+35cba16".to_owned() }]);

    // spec.rs
    wire.samples(&specs());
    wire.samples(&kinds());
    wire.samples(&holds());
    wire.samples(&[JobStagingPlan { directories: vec![staging(), archive()] }, JobStagingPlan { directories: Vec::new() }]);
    wire.samples(&[JobOnSupervisorLoss::AbortAndClean, JobOnSupervisorLoss::FinishHeadless]);
    wire.samples(&[JobTuning::default()]);
    wire.samples(&[JobRoomPolicy::MustFit, JobRoomPolicy::TakeWhatThereIs]);
    wire.samples(&[JobStagedLimit { bytes: 0, entries: u64::MAX }]);

    // plan.rs
    wire.samples(&[plan()]);
    wire.samples(&[JobPipelineShape::PerEntryFanOut { workers: 1, closers: 0 }, JobPipelineShape::SequentialDecode { writers: 4 }]);
    wire.samples(&[JobCommitUnit::StagedRoot, JobCommitUnit::PerFile, JobCommitUnit::WholeArchive, JobCommitUnit::InPlaceBestEffort]);
    wire.samples(&[JobDurability::None, JobDurability::SyncOnCommit, JobDurability::SyncEveryFile]);
    wire.samples(&[JobPlanReason("because".to_owned())]);
    wire.samples(&[overrides(), JobPlanOverrides::default()]);

    // event.rs
    let amount = JobAmount { done: 1, total: JobTotal::AtLeast(2) };
    let mut events = vec![
        JobEvent::Hosted { isolation: JobIsolation::WorkerProcess, reason: JobIsolationReason::DefaultPolicy },
        JobEvent::Planned { plan: plan(), resolution: samples::resolution(), makes: Some(makes()) },
        JobEvent::Planned { plan: plan(), resolution: samples::resolution(), makes: None },
        JobEvent::StateChanged(JobState::Running),
        JobEvent::Progress(JobProgressSnapshot { bytes: amount, entries: amount, current_entry: None, bytes_per_second: None, folders: amount, removed: 7 }),
        JobEvent::PromptRaised(JobPrompt { id: JobPromptId(1), question: JobPromptQuestion::Password { for_entry: None, attempt: 2 } }),
        JobEvent::PromptWithdrawn(JobPromptId(1)),
        JobEvent::Entries(vec![samples::record(); 3]),
        JobEvent::Entries(JobEntryBatch::new()),
        JobEvent::Listed(samples::listing()),
        JobEvent::OwnHeaders { compared: u64::MAX, differ: vec![own_header_remark()] },
        JobEvent::OwnHeaders { compared: 0, differ: Vec::new() },
    ];
    events.extend(samples::probes().into_iter().map(JobEvent::BackendProbed));
    events.extend(diagnostics().into_iter().map(JobEvent::Diagnostic));
    events.extend(outcomes().into_iter().map(JobEvent::Finished));
    wire.samples(&events);
    wire.samples(&[own_header_remark()]);
    wire.samples(&[makes()]);

    // diagnostic.rs
    wire.samples(&diagnostics());
    wire.samples(&name_changes());
    wire.samples(&[DestinationApplierId("MacosAppleDoubleMerge".to_owned())]);
    wire.samples(&applied());

    // error.rs
    wire.samples(&errors());

    // outcome.rs
    wire.samples(&outcomes());
    wire.samples(&[found()]);
    let reports: Vec<ArchiveJobReport> = outcomes().into_iter().map(|outcome| outcome.archive).collect();
    wire.samples(&reports);
    let sides: Vec<ArchiveJobEnding> = ends().into_iter().filter_map(|end| end.archive).collect();
    wire.samples(&sides);
    wire.samples(&ends());

    wire.assert_complete(env!("CARGO_MANIFEST_DIR"));
}

/// The numbers 0008 §3 writes beside `JobTuning`.
#[test]
fn the_default_tuning_is_the_ruling_s() {
    let tuning = JobTuning::default();
    assert_eq!(tuning.progress_cadence, Duration::from_millis(100));
    assert_eq!(tuning.stall_after, Duration::from_secs(5));
    assert_eq!(tuning.cancel_grace, Duration::from_secs(3));
    assert_eq!(tuning.max_staged_uncommitted, JobStagedLimit { bytes: 268_435_456, entries: 10_000 });
    // 0036 sections 2 and 3.
    assert_eq!((tuning.unlisted_folders, tuning.room), (JobUnlistedFolderLimit::AtMost { always: 10_000, for_each_entry: 4 }, JobRoomPolicy::MustFit));
}

/// 0008 A26 writes the name. The host and the engine both take it from here.
#[test]
fn the_sibling_file_is_called_as_the_directory_with_part() {
    let named = |os| JobWirePath { os, access_grant: None };
    let staging = JobStagingPlan {
        directories: vec![
            named(JobWireOsString::Unix(b"/a\xff/.diogenes-staging-07".to_vec())),
            named(JobWireOsString::Windows(vec![0xd800, u16::from(b'x')])),
        ],
    };
    let files = [JobWireOsString::Unix(b"/a\xff/.diogenes-staging-07.part".to_vec()), JobWireOsString::Windows([&[0xd800], &"x.part".encode_utf16().collect::<Vec<_>>()[..]].concat())];
    assert_eq!(staging.sibling_files(), files.map(named));
}

/// The hello is read before the two ends are known to be the same build, so
/// its bytes may not change: a length, then the id in UTF-8. If this fails, a
/// host and a worker of different builds can no longer tell each other so.
#[test]
fn a_hello_s_bytes_never_change() {
    let hello = JobHello { build_id: "abc".to_owned() };
    assert_eq!(postcard::to_stdvec(&hello).expect("encodes"), b"\x03abc");
}

/// A build that says more in its hello than this one knows is still
/// recognised, by its id, as another build.
#[test]
fn a_hello_from_a_build_that_says_more_can_still_be_compared() {
    let theirs: JobHello = postcard::from_bytes(b"\x03xyzmore, unknown here").expect("the id comes first");
    assert_eq!(theirs.build_id, "xyz");

    let theirs: JobHello = serde_json::from_str(r#"{"build_id":"xyz","more":1}"#).expect("a field unknown here is no obstacle");
    assert_eq!(theirs.build_id, "xyz");
}

/// Whoever writes a specification by hand and misspells a field is told, not
/// obeyed in part. Every object of every sample is tried, so that a type which
/// joins the specification later and forgets `deny_unknown_fields` fails here.
/// It matters most where a field is optional, since leaving one out is legal:
/// a rule whose `verb` is misspelt would apply to every verb.
#[test]
fn a_field_that_does_not_exist_is_an_error_anywhere_in_a_specification() {
    let mut objects_tried = 0;
    for mut spec in specs() {
        // `serde_json::Value`, used here to edit the text, holds no 128-bit number.
        spec.id = JobId(7);
        let json = serde_json::to_value(&spec).expect("encodes");
        assert_eq!(serde_json::from_value::<JobSpec>(json.clone()).expect("decodes"), spec);

        for place in objects_in(&json) {
            let mut misspelt = json.clone();
            let object = misspelt.pointer_mut(&place).and_then(serde_json::Value::as_object_mut).expect("found by the same walk");
            object.insert("misspelt".to_owned(), serde_json::Value::Null);
            assert!(serde_json::from_value::<JobSpec>(misspelt).is_err(), "a field that does not exist is ignored at {place} of {json}");
            objects_tried += 1;
        }
    }
    assert!(objects_tried > specs().len(), "the walk found no object inside a specification");
}

#[test]
fn a_misspelt_field_is_named_in_the_error() {
    let json = serde_json::to_string(&specs()[0]).expect("encodes");
    let error = serde_json::from_str::<JobSpec>(&json.replace("\"cancel_grace\":", "\"cancel_grcae\":")).expect_err("no such field").to_string();
    assert!(error.contains("cancel_grcae") && error.contains("cancel_grace"), "{error}");
}

/// JSON pointers to every object in `json`, itself included.
fn objects_in(json: &serde_json::Value) -> Vec<String> {
    let mut found = Vec::new();
    let mut unvisited = vec![(String::new(), json)];
    while let Some((place, value)) = unvisited.pop() {
        match value {
            serde_json::Value::Object(fields) => {
                unvisited.extend(fields.iter().map(|(name, field)| (format!("{place}/{name}"), field)));
                found.push(place);
            }
            serde_json::Value::Array(items) => unvisited.extend(items.iter().enumerate().map(|(i, item)| (format!("{place}/{i}"), item))),
            _ => {}
        }
    }
    found
}

/// The trait is object-safe and shareable, as `JobHost::start` needs it
/// (0008 §3), with a double that records.
#[test]
fn an_observer_can_be_used_through_a_shared_trait_object() {
    #[derive(Debug, Default)]
    struct RecordingObserver(Mutex<Vec<&'static str>>);
    impl JobObserver for RecordingObserver {
        fn progress(&self, _: &JobProgressSnapshot) {
            self.0.lock().expect("not poisoned").push("progress");
        }
        fn event(&self, _: &JobEvent) {
            self.0.lock().expect("not poisoned").push("event");
        }
        fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {
            self.0.lock().expect("not poisoned").push("ended");
        }
    }

    let recording = RecordingObserver::default();
    let observer: &(dyn JobObserver + Send + Sync) = &recording;
    observer.event(&JobEvent::StateChanged(JobState::Planning));
    let ArchiveJobEnd { end, archive } = ends().remove(0);
    observer.ended(&end, archive.as_ref());
    assert_eq!(*recording.0.lock().expect("not poisoned"), ["event", "ended"]);
}
