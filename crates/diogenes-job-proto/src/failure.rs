//! The one place a typed end becomes words (0012 C5.2).
//!
//! Four platforms, the command line and automation all show what this says, so
//! it says what happened, to what, and what can be done, and it never offers
//! advice that would not help. Text from the operating system or a backend is
//! passed on as it came. English until the translation design (0012 Deferred
//! 2).

use diogenes_archive_model::{
    ArchiveEncryptionScheme, ArchiveFeature, ArchiveVerb, BackendCandidate, BackendRefusal, EntryCompressionMethod, EntryPath,
};
use diogenes_job_model::{JobFailure, JobItemLabel, JobStartError, JobSyscall, JobSyscallSite, JobWirePath};

use crate::{JobEnd, JobError, JobKillReason, JobOutcome, JobWorkerExit};

impl JobEnd {
    /// What to tell a person. `None` for an end that is not a failure: the job
    /// completed, or stopped because it was asked to.
    ///
    /// A completed job that left entries out is not a failure either; that is
    /// [`JobCommitReport::entries_left_out`](crate::JobCommitReport::entries_left_out)'s
    /// to say. A *killed* one is, although someone did ask it to stop: it died
    /// before it could say what it had finished, and its debris must be shown
    /// (0008 "Consequences"), which a plain "cancelled" has no room for.
    pub fn failure(&self) -> Option<JobFailure> {
        match self {
            Self::Reported(JobOutcome::Completed { .. } | JobOutcome::Cancelled { .. }) => None,
            Self::Reported(JobOutcome::Failed { error, debris, .. }) => {
                let mut failure = of_error(error);
                if !debris.is_empty() {
                    let left_behind = of_left_behind(debris);
                    failure.remedy = Some(match failure.remedy {
                        Some(remedy) => format!("{remedy} {left_behind}"),
                        None => left_behind,
                    });
                }
                Some(failure)
            }
            Self::NotStarted { error } => Some(of_start_error(error)),
            Self::WorkerDied { exit, candidate, last_entry, stderr_tail: _ } => {
                let (while_doing, remedy) = match candidate {
                    Some(candidate) => {
                        (format!("It was using “{}”.", name_of(candidate)), "Trying again with another backend may avoid the problem.")
                    }
                    None => ("It had not begun to read an archive.".to_owned(), "Try again. If it keeps happening, reinstall the app."),
                };
                Some(JobFailure {
                    what: format!("The process doing this job stopped unexpectedly ({}). {while_doing}", exit_in_words(*exit)),
                    to: last_entry.as_ref().map(label_of_entry),
                    remedy: Some(remedy.to_owned()),
                })
            }
            Self::Killed { waited, why: JobKillReason::CancelNotHonoured, staging_left } => Some(JobFailure {
                what: format!(
                    "The job did not stop when it was cancelled, and was ended after {} seconds. It could not report what it had finished.",
                    waited.as_secs()
                ),
                to: None,
                remedy: staging_left.as_ref().map(|debt| of_left_behind(&debt.directories)),
            }),
        }
    }
}

fn of_start_error(error: &JobStartError) -> JobFailure {
    match error {
        JobStartError::BuildMismatch { host, worker } => JobFailure {
            what: format!("The app and its helper program are from different builds ({host} and {worker}), so the job was not started."),
            to: None,
            remedy: Some("Quit the app and open it again. If that does not help, reinstall it.".to_owned()),
        },
        JobStartError::WorkerNotSpawned { program, error } => JobFailure {
            what: format!("The app's helper program could not be started: {error}"),
            to: Some(label_of_path(program)),
            remedy: Some("If the file is missing, reinstall the app.".to_owned()),
        },
        JobStartError::WorkerSaidNoHello { program, error } => JobFailure {
            what: format!("The app's helper program started but did not answer: {error}"),
            to: Some(label_of_path(program)),
            remedy: Some("Try again. If it keeps happening, reinstall the app.".to_owned()),
        },
        JobStartError::JournalNotWritten { journal, error } => JobFailure {
            what: format!("The job was not started, because the record needed to clean up after it could not be written: {error}"),
            to: Some(label_of_path(journal)),
            remedy: Some("Check that this location can be written to and is not full.".to_owned()),
        },
        JobStartError::DestinationDeviceStuck { stuck: _, site } => JobFailure {
            what: format!("The job was not started, because another job is still waiting for the same device ({}).", site_in_words(site)),
            to: Some(label_of_path(&site.path)),
            remedy: Some("Reconnect the device, or choose a destination on another one.".to_owned()),
        },
    }
}

fn of_error(error: &JobError) -> JobFailure {
    match error {
        JobError::ArchiveChangedSinceListed { archive, .. } => JobFailure {
            what: "The archive has been changed by something else since it was opened, so nothing more was done with it.".to_owned(),
            to: Some(label_of_path(archive)),
            remedy: Some("Reload the archive and try again.".to_owned()),
        },
        JobError::ListingNoLongerMatches { archive, wanted, .. } => JobFailure {
            what: format!("Entry number {} of the archive is no longer the one that was listed, so nothing more was done with it.", wanted.ordinal),
            to: Some(label_of_path(archive)),
            remedy: Some("Reload the archive and try again.".to_owned()),
        },
        JobError::NoBackendAccepted { archive, passed_over } => {
            let (what, remedy) = of_refusals(passed_over);
            JobFailure { what, to: Some(label_of_path(archive)), remedy: remedy.map(str::to_owned) }
        }
        JobError::HandOffNotVerified { from, why, to, entry, matches } => JobFailure {
            what: format!(
                "“{}”, which listed the archive, could not do this ({}). “{}” could not take over, because {matches} of its entries match entry number {} and exactly one must.",
                from.backend.0,
                refusal_in_words(why),
                name_of(to),
                entry.ordinal
            ),
            to: None,
            remedy: Some("Reload the archive and try again.".to_owned()),
        },
        JobError::DelegateResultDiffers { delegate, difference } => JobFailure {
            what: format!("What “{}” extracted is not what the archive lists, so none of it was kept: {difference}", delegate.0),
            to: None,
            remedy: Some("Try again with another backend.".to_owned()),
        },
        JobError::PasswordRequired { archive, for_entry } => JobFailure {
            what: match for_entry {
                Some(_) => "This entry is encrypted, and no password was given that opens it.".to_owned(),
                None => "The archive is encrypted, and no password was given that opens it.".to_owned(),
            },
            to: Some(for_entry.as_ref().map_or_else(|| label_of_path(archive), label_of_entry)),
            remedy: Some("Try again with the right password.".to_owned()),
        },
        JobError::ArchiveDamaged { archive, what } => JobFailure {
            what: format!("The archive is damaged: {what}"),
            to: Some(label_of_path(archive)),
            remedy: Some("If it was downloaded or copied, get it again.".to_owned()),
        },
        JobError::Io { site, error } => JobFailure {
            what: format!("The job stopped while {}: {error}", site_in_words(site)),
            to: Some(label_of_path(&site.path)),
            // For opening alone, where one of three things is nearly always wrong,
            // whether the file was to be read or made. A disk that is full, or
            // fails half way, wants other advice, and `error` is only words.
            remedy: (site.call == JobSyscall::Open)
                .then(|| "Check that this place exists, that you are allowed to use it, and that the disk it is on is connected.".to_owned()),
        },
        JobError::ReplaceLeftOriginal { archive, staged, error } => JobFailure {
            what: format!("The changed archive could not be put in place of the original, which is untouched: {error}"),
            to: Some(label_of_path(archive)),
            remedy: Some(format!("The changed archive is “{}”. Move it yourself, or try again.", staged.os.to_string_lossy())),
        },
        JobError::ReplaceLeftNameVacant { archive, original, staged, error } => JobFailure {
            what: format!("Replacing the archive failed half way, and there is now no file of its name: {error}"),
            to: Some(label_of_path(archive)),
            remedy: Some(match original {
                Some(original) => format!(
                    "The original is now “{}” and the changed archive is “{}”. Rename the one you want to keep.",
                    original.os.to_string_lossy(),
                    staged.os.to_string_lossy()
                ),
                None => format!("The changed archive is “{}”. Rename it to put it in place.", staged.os.to_string_lossy()),
            }),
        },
    }
}

/// What to say when no candidate did it, and what to do. Every refusal is told
/// (0007 D4.2), and the sentence before them says what they come to: whoever opened
/// the wrong file, a damaged one and one of a kind that is not supported has three
/// different things to do next.
fn of_refusals(passed_over: &[(BackendCandidate, BackendRefusal)]) -> (String, Option<&'static str>) {
    let refusals: Vec<String> =
        passed_over.iter().map(|(candidate, refusal)| format!("{}: {}", name_of(candidate), refusal_in_words(refusal))).collect();
    let all = |fits: fn(&BackendRefusal) -> bool| passed_over.iter().all(|(_, refusal)| fits(refusal));
    let is_damaged = passed_over.iter().any(|(_, refusal)| matches!(refusal, BackendRefusal::Malformed { .. }));

    let (what, remedy) = if all(|refusal| matches!(refusal, BackendRefusal::NotOffered { verb: ArchiveVerb::List, .. })) {
        // Also when nobody was asked, because no rule speaks of its format.
        ("There is nothing here that can open this kind of archive.", Some("Another app may be able to open it."))
    } else if all(|refusal| matches!(refusal, BackendRefusal::NotThisFormat)) {
        let remedy = "Check that it is the file you meant. If it was downloaded or copied, get it again.";
        ("This does not look like an archive: nothing here recognises it.", Some(remedy))
    } else {
        ("Nothing here could do this with the archive.", is_damaged.then_some("If it was downloaded or copied, get it again."))
    };
    let what = if refusals.is_empty() { what.to_owned() } else { format!("{what} {}.", refusals.join("; ")) };
    (what, remedy)
}

fn of_left_behind(places: &[JobWirePath]) -> String {
    let places: Vec<String> = places.iter().map(|place| format!("“{}”", place.os.to_string_lossy())).collect();
    format!("Unfinished files were left in {}. The app will try to remove them when it next starts.", places.join(", "))
}

fn label_of_path(path: &JobWirePath) -> JobItemLabel {
    JobItemLabel(path.os.to_string_lossy())
}

fn label_of_entry(entry: &EntryPath) -> JobItemLabel {
    JobItemLabel(entry.decoded.clone())
}

fn name_of(candidate: &BackendCandidate) -> &str {
    match candidate {
        BackendCandidate::Backend(id) => &id.0,
        BackendCandidate::Delegate(id) => &id.0,
    }
}

fn exit_in_words(exit: JobWorkerExit) -> String {
    match exit {
        // A Windows crash is an NTSTATUS, which is looked up in hexadecimal.
        JobWorkerExit::Code(code) if code < 0 => format!("exit code 0x{code:08X}"),
        JobWorkerExit::Code(code) => format!("exit code {code}"),
        JobWorkerExit::Signal(signal) => format!("signal {signal}"),
    }
}

fn site_in_words(site: &JobSyscallSite) -> &'static str {
    match site.call {
        JobSyscall::Open => "opening a file",
        JobSyscall::Read => "reading",
        JobSyscall::Write => "writing",
        JobSyscall::Close => "closing a file",
        JobSyscall::Sync => "waiting for data to reach the disk",
        JobSyscall::Rename => "renaming a file",
        JobSyscall::Remove => "removing a file",
        JobSyscall::CreateDirectory => "creating a folder",
        JobSyscall::ReadMetadata => "looking at a file",
    }
}

/// A clause that follows a candidate's name and a colon.
fn refusal_in_words(refusal: &BackendRefusal) -> String {
    match refusal {
        BackendRefusal::Absent { looked_for, error } => format!("{looked_for} was not found ({error})"),
        BackendRefusal::NotInThisBuild { because } => format!("not in this build of the app ({because})"),
        BackendRefusal::NotOffered { verb, .. } => format!("cannot {} this format", verb_in_words(*verb)),
        BackendRefusal::NotThisFormat => "says it is not a format it reads".to_owned(),
        BackendRefusal::Malformed { what, at: Some(at) } => format!("says it is damaged at byte {at} ({what})"),
        BackendRefusal::Malformed { what, at: None } => format!("says it is damaged ({what})"),
        BackendRefusal::Unsupported(feature) => format!("does not support {}", feature_in_words(feature)),
        BackendRefusal::Failed { what } => format!("failed for a reason of its own ({what})"),
        BackendRefusal::SelfTestFailed { failure, .. } => format!("failed its self-test for this format ({failure})"),
        BackendRefusal::Quarantined(_) => "not used, because it crashed before on this archive or others like it".to_owned(),
        BackendRefusal::Excluded(exclusion) => format!("not allowed here ({})", exclusion.because),
        BackendRefusal::NeedsWorkerIsolation => "only runs in a separate process, and this job did not have one".to_owned(),
        BackendRefusal::NeedsLocalPath => "only reads files on this computer".to_owned(),
        BackendRefusal::TermsUnacceptable { why, .. } => format!("not suitable for this job ({why})"),
    }
}

fn verb_in_words(verb: ArchiveVerb) -> &'static str {
    match verb {
        ArchiveVerb::List => "list",
        ArchiveVerb::ReadEntries => "read single entries of",
        ArchiveVerb::ExtractAll => "extract",
        ArchiveVerb::Create => "create",
        ArchiveVerb::Rewrite => "change",
        ArchiveVerb::Test => "test",
    }
}

fn feature_in_words(feature: &ArchiveFeature) -> String {
    match feature {
        ArchiveFeature::Method(EntryCompressionMethod::Other(name)) => format!("the compression method “{name}”"),
        ArchiveFeature::Method(method) => format!("the compression method {method:?}"),
        ArchiveFeature::Encryption(ArchiveEncryptionScheme::Other(name)) => format!("the encryption “{name}”"),
        ArchiveFeature::Encryption(scheme) => format!("the encryption {scheme:?}"),
        ArchiveFeature::MultiVolume => "archives in several parts".to_owned(),
        ArchiveFeature::Other(name) => name.clone(),
    }
}
