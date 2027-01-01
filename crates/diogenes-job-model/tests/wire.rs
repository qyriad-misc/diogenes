//! Every type of this crate crosses the job boundary unchanged, in both of
//! the wire's encodings (0008 §2; roadmap M0.2b).

mod support;

use std::time::Duration;

use diogenes_job_model::*;
use support::{WireCoverage, assert_round_trips};

/// Not Unicode on Unix: Latin-1 for "é", and a stray continuation byte.
fn ill_formed_unix() -> JobWireOsString {
    JobWireOsString::Unix(b"/tmp/caf\xe9/\x80\n.zip".to_vec())
}

/// Not Unicode on Windows: a high surrogate alone, a low one alone, and both
/// in the wrong order.
fn ill_formed_windows() -> JobWireOsString {
    let mut units: Vec<u16> = r"C:\é".encode_utf16().collect();
    units.extend([0xd800, u16::from(b'x'), 0xdc00, 0xdc00, 0xd800]);
    JobWireOsString::Windows(units)
}

fn path() -> JobWirePath {
    JobWirePath { os: ill_formed_unix(), access_grant: None }
}

fn site() -> JobSyscallSite {
    JobSyscallSite { call: JobSyscall::Write, path: path() }
}

fn label() -> JobItemLabel {
    JobItemLabel("docs/日本語.txt".to_owned())
}

fn failure() -> JobFailure {
    JobFailure { what: "The disk is full.".to_owned(), to: Some(label()), remedy: Some("Free some space.".to_owned()), way_past: Some(JobFailureWayPast::OpenPreferredReading) }
}

fn facts() -> JobFileFacts {
    JobFileFacts {
        label: label(),
        kind: JobFileKind::Folder,
        path: Some(path()),
        size: Some(u64::MAX),
        modified: Some(JobTimestamp { seconds: -1, nanos: 999_999_999 }),
    }
}

/// Whatever was typed gets to the engine as it was, and is refused there.
fn typed() -> JobTypedName {
    JobTypedName("../nul\0 é\u{301}\n".to_owned())
}

fn refused() -> JobRefusedName {
    JobRefusedName { typed: typed(), because: failure() }
}

fn questions() -> Vec<JobPromptQuestion> {
    vec![
        JobPromptQuestion::Conflict { existing: facts(), incoming: JobFileFacts { label: label(), kind: JobFileKind::Special, path: None, size: None, modified: None }, refused: None },
        JobPromptQuestion::Conflict { existing: facts(), incoming: facts(), refused: Some(refused()) },
        JobPromptQuestion::Password { for_entry: None, attempt: 1 },
        JobPromptQuestion::EntryFailed { entry: label(), error: failure() },
        JobPromptQuestion::GoAhead { doubt: doubts()[0] },
    ]
}

fn doubts() -> [JobDoubt; 2] {
    [
        JobDoubt::ManyUnlistedFolders { entries: 200, folders: u64::MAX, is_all: false },
        JobDoubt::NotEnoughRoom { files: 1, folders: 2, bytes: Some(3), free_files: None, free_bytes: Some(u64::MAX) },
    ]
}

fn answers() -> Vec<JobPromptAnswer> {
    vec![
        JobPromptAnswer::Conflict { choice: JobConflictChoice::KeepBoth, scope: JobPromptScope::AllOfThisKind },
        JobPromptAnswer::Password { password: JobPassword("hunter2 é".to_owned()), scope: JobPromptScope::ThisOne },
        JobPromptAnswer::EntryFailed { choice: JobEntryFailedChoice::Retry, scope: JobPromptScope::ThisOne },
        JobPromptAnswer::KeepBothAs { name: typed() },
        JobPromptAnswer::GoAhead,
        JobPromptAnswer::Dismissed,
    ]
}

fn start_errors() -> Vec<JobStartError> {
    vec![
        JobStartError::BuildMismatch { host: "a".to_owned(), worker: "b".to_owned() },
        JobStartError::WorkerNotSpawned { program: path(), error: "ENOENT".to_owned() },
        JobStartError::WorkerSaidNoHello { program: path(), error: "end of file".to_owned() },
        JobStartError::JournalNotWritten { journal: path(), error: "EROFS".to_owned() },
        JobStartError::DestinationDeviceStuck { stuck: JobId(7), site: site() },
        JobStartError::NotPrepared { error: "no thread".to_owned() },
    ]
}

#[test]
fn every_type_round_trips() {
    let mut wire = WireCoverage::default();

    wire.samples(&[JobId(0), JobId(u128::MAX)]);
    wire.samples(&[JobPromptId(u64::MAX)]);

    wire.samples(&[ill_formed_unix(), ill_formed_windows()]);
    wire.samples(&[JobAccessGrant(vec![0, 0xff])]);
    wire.samples(&[path(), JobWirePath { os: ill_formed_windows(), access_grant: Some(JobAccessGrant(vec![1; 300])) }]);

    let mut commands = vec![JobCommand::Pause, JobCommand::Resume, JobCommand::Cancel];
    commands.extend(answers().into_iter().map(|answer| JobCommand::Answer { prompt: JobPromptId(3), answer }));
    wire.samples(&commands);
    wire.samples(&[JobControl::Pause, JobControl::Resume, JobControl::Cancel]);

    wire.samples(&[
        JobState::Queued { reason: JobQueueReason::JobsAtOnce { limit: 4 } },
        JobState::Planning,
        JobState::Running,
        JobState::Paused { by: JobPauseOrigin::Command },
        JobState::AwaitingDecision { prompts: vec![JobPromptId(1), JobPromptId(2)] },
        JobState::Stalled { site: site(), stalled_for: Duration::new(5, 1) },
        JobState::Cancelling,
        JobState::Committing,
        JobState::CleaningUp,
    ]);
    wire.samples(&[JobQueueReason::JobsAtOnce { limit: 4 }, JobQueueReason::JobsOnDestinationDevice { limit: 1 }, JobQueueReason::JobsUnfinished { limit: 8 }]);
    wire.samples(&[JobPauseOrigin::Command]);
    wire.samples(&[site()]);
    wire.samples(&[
        JobSyscall::Open,
        JobSyscall::Read,
        JobSyscall::Write,
        JobSyscall::Close,
        JobSyscall::Sync,
        JobSyscall::Rename,
        JobSyscall::Remove,
        JobSyscall::CreateDirectory,
        JobSyscall::ReadMetadata,
    ]);

    let amount = JobAmount { done: 1, total: JobTotal::Known(2) };
    wire.samples(&[
        JobProgressSnapshot { bytes: amount, entries: amount, current_entry: Some(label()), bytes_per_second: Some(9), folders: amount, removed: 0 },
        JobProgressSnapshot { bytes: amount, entries: amount, current_entry: None, bytes_per_second: None, folders: amount, removed: 380_000 },
    ]);
    wire.samples(&[amount]);
    wire.samples(&doubts());
    wire.samples(&[JobRoomLacking::Bytes { needed: 2, free: 1 }, JobRoomLacking::Files { needed: 2, free: 1 }]);
    wire.samples(&[JobTotal::Known(u64::MAX), JobTotal::AtLeast(1), JobTotal::Unknown]);
    wire.samples(&[label()]);

    wire.samples(&[JobIsolation::WorkerProcess, JobIsolation::InProcess]);
    let mut reasons = vec![
        JobIsolationReason::DefaultPolicy,
        JobIsolationReason::CallerOverride,
        JobIsolationReason::PlatformRule { rule: "macos-app-sandbox-no-grant-handoff".to_owned() },
    ];
    reasons.extend(start_errors().into_iter().map(|error| JobIsolationReason::WorkerUnavailable { error }));
    wire.samples(&reasons);
    wire.samples(&start_errors());

    wire.samples(&questions().into_iter().map(|question| JobPrompt { id: JobPromptId(1), question }).collect::<Vec<_>>());
    wire.samples(&questions());
    wire.samples(&answers());
    wire.samples(&[JobPromptScope::ThisOne, JobPromptScope::AllOfThisKind]);
    wire.samples(&[JobFileKind::File, JobFileKind::Folder, JobFileKind::Link, JobFileKind::Special]);
    wire.samples(&[JobConflictChoice::Skip, JobConflictChoice::Overwrite, JobConflictChoice::KeepBoth]);
    wire.samples(&[JobEntryFailedChoice::Skip, JobEntryFailedChoice::Retry]);
    wire.samples(&[JobPassword("pässword\0".to_owned())]);
    wire.samples(&[typed(), JobTypedName(String::new())]);
    wire.samples(&[refused()]);
    wire.samples(&[facts()]);
    wire.samples(&[JobTimestamp { seconds: i64::MIN, nanos: 0 }, JobTimestamp { seconds: i64::MAX, nanos: 999_999_999 }]);
    wire.samples(&[failure(), JobFailure { what: "It broke.".to_owned(), to: None, remedy: None, way_past: None }]);
    wire.samples(&[JobFailureWayPast::OpenPreferredReading]);
    wire.samples(&[JobConflictPolicy::Ask, JobConflictPolicy::Skip, JobConflictPolicy::Overwrite, JobConflictPolicy::KeepBoth]);
    wire.samples(&[JobPromptRoute::Interactive, JobPromptRoute::Unattended]);
    wire.samples(&[JobUnlistedFolderLimit::AtMost { always: 0, for_each_entry: u64::MAX }, JobUnlistedFolderLimit::Unlimited]);

    let reasons = [JobLeftBecause::FolderNotThere, JobLeftBecause::NotRemoved("EACCES".to_owned())];
    let left = reasons.clone().map(|because| JobLeftPlace { place: path(), because });
    wire.samples(&reasons);
    wire.samples(&left);
    wire.samples(&[
        JobSweepFinding::Cleaned { job: JobId(1), removed: vec![path()] },
        JobSweepFinding::InUse { job: JobId(1) },
        JobSweepFinding::CouldNotRemove { job: JobId(1), left: left.to_vec() },
        JobSweepFinding::GivenUp { job: JobId(1), places: vec![path()] },
        JobSweepFinding::NotUnderstood { journal: path(), error: "no JSON".to_owned() },
    ]);

    let fates = [JobAccountFate::NotThere(failure()), JobAccountFate::NowAt(ill_formed_unix()), JobAccountFate::NowAt(ill_formed_windows())];
    let items = fates.clone().map(|fate| JobAccountItem { item: label(), fate });
    let parts = JobAccountCause::ALL.map(|cause| JobAccountPart { cause, count: u64::MAX, named: items.to_vec() });
    wire.samples(&JobAccountCause::ALL);
    wire.samples(&JobAccountCause::ALL.map(JobAccountCause::class));
    wire.samples(&fates);
    wire.samples(&items);
    wire.samples(&parts);
    let account = JobAccount::of(parts.to_vec());
    wire.samples(&[account.counts(), JobAccountCounts::default()]);
    wire.samples(&[JobEndStanding::Plain, JobEndStanding::AsChosen, account.counts().standing()]);
    wire.samples(&[account.clone(), JobAccount::default()]);

    // ending.rs
    let committed = JobCommitReport { entries: 9, bytes: u64::MAX, folders: 3, entries_left_out: 1, in_place: JobInPlace { things: u64::MAX, may_be_more: true } };
    let abandoned = JobAbandonedWorker { thread: "job-2a/write-1".to_owned(), site: site(), for_: Duration::from_secs(3) };
    let debt = JobStagingDebt { directories: vec![path()] };
    let outcomes = [
        JobOutcome::Completed { committed: committed.clone(), account },
        JobOutcome::Cancelled { committed: JobCommitReport::default(), abandoned: vec![abandoned.clone()], debris: vec![path()] },
        JobOutcome::Failed { failure: failure(), committed: committed.clone(), abandoned: vec![abandoned.clone()], debris: vec![path()] },
    ];
    wire.samples(&outcomes);
    let mut ends = outcomes.map(JobEnd::Reported).to_vec();
    ends.extend(start_errors().into_iter().map(|error| JobEnd::NotStarted { error }));
    ends.extend([
        JobEnd::WorkerDied { failure: failure(), exit: JobWorkerExit::Signal(11), stderr_tail: "a\nb".to_owned() },
        JobEnd::Killed { waited: Duration::from_secs(5), why: JobKillReason::CancelNotHonoured, staging_left: Some(debt.clone()) },
    ]);
    wire.samples(&ends);
    wire.samples(&[committed.in_place, JobInPlace::default()]);
    wire.samples(&[committed, JobCommitReport::default()]);
    wire.samples(&[abandoned]);
    wire.samples(&[JobWorkerExit::Code(i32::MIN), JobWorkerExit::Signal(9)]);
    wire.samples(&[JobKillReason::CancelNotHonoured]);
    wire.samples(&[debt]);

    wire.assert_complete(env!("CARGO_MANIFEST_DIR"));
}

/// Every unit there is, whatever it means: the claim is "arbitrary", so no
/// chosen example is enough.
#[test]
fn an_os_string_keeps_every_unit() {
    assert_round_trips(&JobWireOsString::Unix((0..=u8::MAX).collect()));
    assert_round_trips(&JobWireOsString::Windows((0..=u16::MAX).collect()));
    assert_round_trips(&JobWireOsString::Unix(Vec::new()));
}

#[cfg(unix)]
#[test]
fn a_unix_file_name_that_is_not_unicode_comes_back_as_itself() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;

    let bytes: Vec<u8> = (1..=u8::MAX).collect();
    let name = OsStr::from_bytes(&bytes);
    let wire = JobWireOsString::from_os_str(name);
    assert_round_trips(&wire);
    assert_eq!(wire.to_os_string().as_deref(), Some(name));
    assert_eq!(ill_formed_windows().to_os_string(), None, "a Windows name names no file here");
}

#[cfg(windows)]
#[test]
fn a_windows_file_name_that_is_not_unicode_comes_back_as_itself() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt as _;

    let units: Vec<u16> = (1..=u16::MAX).collect();
    let name = OsString::from_wide(&units);
    let wire = JobWireOsString::from_os_str(&name);
    assert_round_trips(&wire);
    assert_eq!(wire.to_os_string(), Some(name));
    assert_eq!(ill_formed_unix().to_os_string(), None, "a Unix name names no file here");
}

#[test]
fn a_name_for_reading_marks_what_is_not_unicode() {
    assert_eq!(ill_formed_unix().to_string_lossy(), "/tmp/caf\u{fffd}/\u{fffd}\n.zip");
    assert_eq!(ill_formed_windows().to_string_lossy(), "C:\\é\u{fffd}x\u{fffd}\u{fffd}\u{fffd}");
}

#[test]
fn debug_shows_names_legibly_and_tells_ill_formed_ones_apart() {
    assert_eq!(format!("{:?}", ill_formed_unix()), r#"Unix("/tmp/caf\xe9/\x80\n.zip")"#);
    assert_eq!(format!("{:?}", ill_formed_windows()), r#"Windows("C:\\é\u{d800}x\u{dc00}\u{dc00}\u{d800}")"#);
}

#[test]
fn debug_reveals_neither_a_password_nor_an_access_grant() {
    let answer = JobCommand::Answer {
        prompt: JobPromptId(1),
        answer: JobPromptAnswer::Password { password: JobPassword("hunter2".to_owned()), scope: JobPromptScope::ThisOne },
    };
    let shown = format!("{answer:?} {answer:#?}");
    assert!(!shown.contains("hunter2"), "{shown}");
    assert!(shown.contains("redacted"), "{shown}");

    assert_eq!(format!("{:?}", JobAccessGrant(vec![0xab; 712])), "JobAccessGrant(712 bytes)");
}

#[test]
fn a_control_is_the_command_of_the_same_name() {
    assert_eq!(JobCommand::from(JobControl::Pause), JobCommand::Pause);
    assert_eq!(JobCommand::from(JobControl::Resume), JobCommand::Resume);
    assert_eq!(JobCommand::from(JobControl::Cancel), JobCommand::Cancel);
}
