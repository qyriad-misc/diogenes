//! What an error met while doing one entry means: for the entry, or for the job.

use diogenes_archive::{ArchiveError, JobCancelled};
use diogenes_archive_model::{ArchiveFeature, EntryPath};
use diogenes_job_model::{JobAccountCause, JobAccountFate, JobAccountItem, JobFailure, JobItemLabel, JobSyscall, JobSyscallSite, JobWirePath};
use diogenes_job_proto::{JobEnd, JobError, JobOutcome};

use crate::pipeline::stage::JobStop;
use crate::{DestinationError, DestinationNameRefusal};

/// Why an entry was not done.
#[derive(Debug)]
pub(crate) enum EntryTrouble {
    /// The job ends.
    Stop(JobStop),
    /// It needs a password, or another one.
    Locked,
    Failed(EntryFailure),
}

/// One entry could not be done; the rest can.
#[derive(Debug, Clone)]
pub(crate) struct EntryFailure {
    /// Under what it is counted if it stays at that. None can be made without one.
    pub(crate) cause: JobAccountCause,
    pub(crate) failure: JobFailure,
    /// The system refused something, and may not the next time: the disk can be
    /// emptied, the drive plugged back in. What is wrong with the archive stays wrong,
    /// and nobody is asked whether to try that again.
    pub(crate) worth_retrying: bool,
    /// What whoever found it said, where a person is told less.
    pub(crate) diagnosis: Option<String>,
}

impl From<JobCancelled> for EntryTrouble {
    fn from(cancelled: JobCancelled) -> Self {
        Self::Stop(cancelled.into())
    }
}

impl From<JobStop> for EntryTrouble {
    fn from(stop: JobStop) -> Self {
        Self::Stop(stop)
    }
}

impl EntryFailure {
    fn of(entry: &EntryPath, cause: JobAccountCause, what: impl Into<String>, remedy: Option<&str>) -> Self {
        let failure = JobFailure { what: what.into(), to: Some(label(entry)), remedy: remedy.map(str::to_owned), way_past: None };
        Self { cause, failure, worth_retrying: false, diagnosis: None }
    }

    /// For the account: the reason as a question would have said it.
    pub(crate) fn into_item(self, entry: &EntryPath) -> JobAccountItem {
        JobAccountItem { item: label(entry), fate: JobAccountFate::NotThere(JobFailure { to: None, ..self.failure }) }
    }

    /// Nothing is made under that name: it is not a mistake to be put right (0007 D6).
    pub(crate) fn refused_name(entry: &EntryPath, refusal: DestinationNameRefusal) -> Self {
        let what = match refusal {
            DestinationNameRefusal::Absolute | DestinationNameRefusal::DriveLetter | DestinationNameRefusal::ParentTraversal => {
                "The archive gives this entry a place outside the folder it is being extracted to, so it was not extracted."
            }
            DestinationNameRefusal::Nul => "The name of this entry has a character in it that no file name can have, so it was not extracted.",
            DestinationNameRefusal::SymlinkEscape => {
                "This entry is, or lies behind, a link that may lead outside the folder it is being extracted to, so it was not extracted."
            }
        };
        Self::of(entry, JobAccountCause::NoPlaceForIt, what, None)
    }

    pub(crate) fn special_file(entry: &EntryPath) -> Self {
        Self::of(entry, JobAccountCause::NotSupported, "This entry is not a file with contents but a device, a pipe or a socket, which are not extracted.", None)
    }

    pub(crate) fn link_to_nothing(entry: &EntryPath) -> Self {
        Self::of(entry, JobAccountCause::NothingToLinkTo, "This entry is another name for a file that this job did not extract, so there was nothing to give the name to.", Some("Extract both together."))
    }

    pub(crate) fn name_taken_for_good(entry: &EntryPath) -> Self {
        Self::of(entry, JobAccountCause::NoPlaceForIt, "Something of another kind has this name already, such as a folder where a file should be. It was left as it is.", Some("Move it away and try again, or extract to another folder."))
    }

    /// The name is taken, and the job was started with nobody there to ask (0033 section 4).
    pub(crate) fn taken_and_nobody_asked(entry: &EntryPath) -> Self {
        let what = "Something has this name already, and nobody was there to ask, so it was left as it is.";
        Self::of(entry, JobAccountCause::TakenAndNobodyAsked, what, Some("Extract it again, and choose what to do."))
    }

    /// Whatever the disk is like the next time, it cannot have this name.
    fn no_such_name(entry: &EntryPath, error: String) -> Self {
        let what = "There can be no file of this name in the folder it is being extracted to: the name or the path to it is too long, or has a character that this disk does not take.";
        Self { diagnosis: Some(error), ..Self::of(entry, JobAccountCause::NoPlaceForIt, what, Some("Extract it to a folder with a shorter path, or to another disk.")) }
    }

    /// As the error is worded for a whole job (0012 C5.2: composed once), about the
    /// entry.
    fn worded(entry: &EntryPath, cause: JobAccountCause, error: JobError) -> Self {
        let outcome = JobOutcome::Failed { error, committed: Default::default(), abandoned: Vec::new(), debris: Vec::new() };
        let failure = JobEnd::Reported(outcome).failure().expect("a failed job has a failure");
        Self { cause, failure: JobFailure { to: Some(label(entry)), ..failure }, worth_retrying: false, diagnosis: None }
    }

    pub(crate) fn needs_a_password(entry: &EntryPath, archive: &JobWirePath) -> Self {
        Self::worded(entry, JobAccountCause::NeedsPassword, JobError::PasswordRequired { archive: archive.clone(), for_entry: Some(entry.clone()) })
    }
}

impl EntryTrouble {
    pub(crate) fn of_archive(error: ArchiveError, entry: &EntryPath, archive: &JobWirePath) -> Self {
        let diagnosis = match &error {
            ArchiveError::Damaged { .. } | ArchiveError::Unsupported(_) | ArchiveError::FacilityFailed { .. } | ArchiveError::Io { .. } => Some(error.to_string()),
            _ => None,
        };
        let failure = match error {
            ArchiveError::Cancelled | ArchiveError::ListingStopped => return Self::Stop(JobStop::Cancelled),
            ArchiveError::EntryDoesNotMatch(mismatch) => {
                let error = JobError::ListingNoLongerMatches { archive: archive.clone(), wanted: mismatch.wanted, found: mismatch.found };
                return Self::Stop(error.into());
            }
            ArchiveError::PasswordRequired { .. } => return Self::Locked,
            ArchiveError::Io { site, error } => EntryFailure { worth_retrying: true, ..EntryFailure::worded(entry, JobAccountCause::SystemRefused, JobError::Io { site, error }) },
            // Not `ArchiveDamaged`'s words, which are about the whole archive: the other
            // entries may well be sound.
            ArchiveError::Damaged { .. } => EntryFailure::of(
                entry,
                JobAccountCause::Damaged,
                "This entry is damaged in the archive: its contents are not what the archive says they are.",
                Some("If the archive was downloaded or copied, get it again."),
            ),
            ArchiveError::Unsupported(ArchiveFeature::Method(_) | ArchiveFeature::Encryption(_)) => EntryFailure::of(
                entry,
                JobAccountCause::NotSupported,
                "This entry is compressed or encrypted in a way that this app cannot read.",
                Some("Another app may be able to extract it."),
            ),
            ArchiveError::Unsupported(_) => EntryFailure::of(entry, JobAccountCause::NotSupported, "This entry needs something that this app cannot do.", Some("Another app may be able to extract it.")),
            ArchiveError::FacilityFailed { .. } => EntryFailure::of(entry, JobAccountCause::SystemRefused, "Reading this entry failed for a reason that has nothing to do with the archive.", Some("Try again.")),
        };
        Self::Failed(EntryFailure { diagnosis, ..failure })
    }

    /// [`DestinationError::Taken`] is what a conflict is made of, and only comes here
    /// where there is nothing to decide.
    pub(crate) fn of_destination(error: DestinationError, entry: &EntryPath, archive: &JobWirePath) -> Self {
        match error {
            DestinationError::Escapes { path: _, refusal } => Self::Failed(EntryFailure::refused_name(entry, refusal)),
            DestinationError::Taken { path: _ } => Self::Failed(EntryFailure::name_taken_for_good(entry)),
            DestinationError::NoSuchName { path: _, error } => Self::Failed(EntryFailure::no_such_name(entry, error)),
            DestinationError::Failed(error) => Self::of_archive(error, entry, archive),
        }
    }
}

/// Of an error of the destination's that is about the job and not about an entry.
/// `destination`: what to name if the error names nothing.
pub(crate) fn stop_for_destination(error: DestinationError, destination: &JobWirePath) -> JobStop {
    let (path, error) = match error {
        DestinationError::Failed(ArchiveError::Cancelled) => return JobStop::Cancelled,
        DestinationError::Failed(ArchiveError::Io { site, error }) => return JobError::Io { site, error }.into(),
        DestinationError::Escapes { path, .. } => (path, "a link is in the way".to_owned()),
        DestinationError::Taken { path } => (path, "something has that name already".to_owned()),
        DestinationError::NoSuchName { path, error } => (path, error),
        DestinationError::Failed(other) => (destination.clone(), other.to_string()),
    };
    JobError::Io { site: JobSyscallSite { call: JobSyscall::CreateDirectory, path }, error }.into()
}

pub(crate) fn label(entry: &EntryPath) -> JobItemLabel {
    JobItemLabel(entry.decoded.clone())
}
