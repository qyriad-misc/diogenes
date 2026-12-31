//! Why a job as a whole could not be done.

use diogenes_archive_model::{
    ArchiveDelegateId, ArchiveDispute, ArchiveListingSeal, ArchiveReadingChoice, BackendCandidate, BackendRefusal, EntryCheck, EntryPath, EntryRef, JobArchiveFingerprint,
};
use diogenes_job_model::{JobSyscallSite, JobWireOsString, JobWirePath};
use serde::{Deserialize, Serialize};

use crate::JobMakes;

/// What ended a job that ends in [`JobOutcome::Failed`](diogenes_job_model::JobOutcome::Failed).
/// A failure of one entry is not one of these: the job goes on, and says so in
/// a diagnostic.
///
/// Typed, because an app, a test or a second attempt may act on which it was;
/// [`JobError::failure`] puts it in words. The rulings
/// name `ArchiveChangedSinceListed`, `PasswordRequired` and
/// `ListingNoLongerMatches`, and describe the others. No ruling fixes the
/// fields, or this list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobError {
    /// The file is not the one that was listed, so no entry number means
    /// anything any more (0008 §3).
    ArchiveChangedSinceListed { archive: JobWirePath, listed: JobArchiveFingerprint, found: JobArchiveFingerprint },
    /// The path leads to another file than the document that the job belongs to (0068). Nothing was read
    /// or written. Both places are as the system resolves them, to be compared and for the log.
    ArchiveLeadsElsewhere { archive: JobWirePath, held_to: JobWireOsString, found: JobWireOsString },
    /// The file is the same and the entry is not: a changed library, or a
    /// backend whose numbering is not reproducible (0007 D5). `found` is `None`
    /// if there is no entry of that number.
    ListingNoLongerMatches { archive: JobWirePath, wanted: EntryRef, found: Option<EntryCheck> },
    /// Every candidate declined. The error *is* the list (0007 D4.2).
    NoBackendAccepted { archive: JobWirePath, passed_over: Vec<(BackendCandidate, BackendRefusal)> },
    /// `by` found that readers of the archive are led to different directories, and
    /// `asked` does not say which to open, or names one that is not there. Nobody
    /// was asked after `by` (0024 item 2). Boxed as below.
    ArchiveDisputed { archive: JobWirePath, by: BackendCandidate, asked: ArchiveReadingChoice, dispute: Box<ArchiveDispute> },
    /// The listing's backend would not do the job, and the next one could not
    /// be shown to mean the same entries (0007 D4.4). Both views: `why` is
    /// what the first said; `matches` is how many of the second's entries fit
    /// `entry`, where only 1 would do. Boxed only so that every `Result` with
    /// this error in it is not the size of its rarest variant.
    HandOffNotVerified { from: Box<ArchiveListingSeal>, why: Box<BackendRefusal>, to: BackendCandidate, entry: EntryRef, matches: u64 },
    /// What a delegate extracted is not what the listing says is there, and
    /// nobody could be asked about it. Nothing was committed (0007 D4.5).
    DelegateResultDiffers { delegate: ArchiveDelegateId, difference: String },
    /// `for_entry` is `None` if the archive's own directory is encrypted.
    PasswordRequired { archive: JobWirePath, for_entry: Option<EntryPath> },
    /// The archive opened, and turned out to be damaged further in.
    ArchiveDamaged { archive: JobWirePath, what: String },
    /// It would make more folders that no entry stands for than
    /// [`JobTuning::unlisted_folders`](crate::JobTuning::unlisted_folders) allows, and nobody agreed
    /// (0036 section 4). `is_all: false`: the archive has no index, `entries` of it had been looked
    /// at, and there are more than `folders`; what had been extracted by then is there.
    MakesTooManyFolders { archive: JobWirePath, entries: u64, folders: u64, is_all: bool },
    /// All of what it makes is new, the disk says that it has no room for it, and nobody agreed to
    /// try all the same (0036 sections 3 and 4). Nothing was written. What is `None` was not compared.
    NotEnoughRoom { destination: JobWirePath, makes: JobMakes, free_files: Option<u64>, free_bytes: Option<u64> },
    /// The archive itself could not be opened, before anybody looked into it: it is not there, say, or not this person's to read. `error`
    /// is the system's own text.
    ArchiveNotOpened { archive: JobWirePath, error: String },
    /// The operating system refused something. `error` is its own text.
    Io { site: JobSyscallSite, error: String },
    /// Committing a changed archive failed and nothing is lost: `archive` is
    /// the original, and the finished new one is `staged` (0008 §5, on
    /// `ReplaceFileW`).
    ReplaceLeftOriginal { archive: JobWirePath, staged: JobWirePath, error: String },
    /// The bad one: committing failed half way and *no* file is called
    /// `archive`. The new one is `staged`; the original, if it still exists,
    /// is `original` (0008 §5: "say which name now holds which file").
    ReplaceLeftNameVacant { archive: JobWirePath, original: Option<JobWirePath>, staged: JobWirePath, error: String },
}
