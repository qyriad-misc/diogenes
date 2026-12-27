//! What a job did that its caller should know about and need not act on.

use diogenes_archive_model::{ArchiveDelegateId, ArchiveDelegateTerms, BackendCandidate, BackendHandOff, BackendRefusal, EntryPath};
use diogenes_job_model::{JobFailure, JobStartError, JobWireOsString, JobWirePath};
use serde::{Deserialize, Serialize};

use crate::JobMakes;

/// Fallbacks, degraded guarantees, skipped entries (0008 §3): each is a place
/// where the job went on by doing something other than what was asked, and an
/// error swallowed without one of these is a bug.
///
/// The last six variants are 0007's (0008 A2); the rest are the cases 0008
/// §1.5, §3 and §5 require a diagnostic for, under names chosen here. No
/// ruling fixes any variant's fields except `BackendAttempting`'s.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobDiagnostic {
    /// The worker could not be started, so the job runs in the app, where a
    /// crash takes the app with it (0008 §1.5).
    RanInProcess { error: JobStartError },
    /// A promise of 0008 §5 does not hold for this job (G4).
    GuaranteeDegraded { because: String },
    /// The disk says that it has no room for what the job makes, and the job went on without asking:
    /// some of it may be there already, or whoever started it said that they know better (0036
    /// section 3).
    MayNotFit { destination: JobWirePath, makes: JobMakes, free_files: Option<u64>, free_bytes: Option<u64> },
    /// The system refused to say something of the disk that `path` is on, each with its error. The job goes on by what is known:
    /// without the free space, for one, nobody is asked whether there is enough.
    DeviceNotKnown { path: JobWirePath, not_read: Vec<String> },
    /// The unfinished file of an entry that failed lies in the destination under `left`, and could not
    /// be removed because of `error`. If the job runs to its end a person hears of it from the
    /// account; if not, this is all that says so.
    IncompleteFileLeft { entry: EntryPath, left: JobWirePath, error: String },
    /// An unattended job met a taken name under `JobConflictPolicy::Ask`, and
    /// skipped, there being nobody to ask (0008 §3).
    ConflictSkipped { entry: EntryPath, existing: JobWirePath },
    /// The entry was given up on and the job went on. `error` is for a person, who is told
    /// no backend's words (0024 item 3); `diagnosis` has those, for the log: for a damaged
    /// entry what the archive says of it in both places and what was found (0024 item 4).
    EntryFailed { entry: EntryPath, error: JobFailure, diagnosis: Option<String> },
    /// That many more of the diagnostics about one entry (`ConflictSkipped`,
    /// `EntryFailed`, `DestinationNameChanged`, `ApplierResult`) were not sent, the
    /// job having sent as many as anybody reads. An archive can be made in which
    /// every one of a million entries deserves one, and the outcome, which repeats
    /// them all, has to fit a frame. Sent once, after the last of them. The numbers
    /// in `JobCommitReport` are of all entries.
    MoreEntriesNotNamed { count: u64 },

    /// Sent, and flushed, *before* the candidate is called: if it takes the
    /// worker down, the last of these names the culprit (0007 D4.2).
    BackendAttempting { candidate: BackendCandidate },
    BackendPassedOver { candidate: BackendCandidate, refusal: BackendRefusal },
    BackendHandedOff(BackendHandOff),
    /// What this job gave up by delegating (0007 D3).
    DelegateTerms { delegate: ArchiveDelegateId, terms: ArchiveDelegateTerms },
    /// The entry's file is not called what the archive calls it (0007 D6).
    DestinationNameChanged { entry: EntryPath, name: JobWireOsString, changes: Vec<DestinationNameChange> },
    /// What an applier did to one staged file. For a file on which everything
    /// was applied there is nothing to say, and one event for each of a
    /// million entries is what [`JobEvent`](crate::JobEvent) must not become.
    ApplierResult { applier: DestinationApplierId, entry: EntryPath, applied: Vec<DestinationApplied> },
}

/// One thing `destination_name` did to make a name this destination accepts
/// (0007 D6). Every one is reported; none is done in silence.
///
/// Declared here and not beside that function in the engine, because
/// [`JobDiagnostic::DestinationNameChanged`] carries it across the boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DestinationNameChange {
    /// `CON`, `COM1`, … on Windows, with or without an extension.
    ReservedDeviceName,
    TrailingDotOrSpace,
    ReservedCharacter(char),
    ControlCharacter,
    /// macOS's file system refuses it otherwise.
    InvalidUtf8Replaced,
    /// Differs from another entry's name only by case, here where case does
    /// not count.
    CaseFoldCollision,
    /// Differs from another entry's name only by Unicode normalisation.
    NormalisationCollision,
    /// `\\?\` was needed for the full path's length.
    LongPathPrefixed,
    /// Decoding had lost something, so the file has the archive's own bytes.
    StoredBytesUsedVerbatim,
}

/// Which `DestinationApplier`: "MacosQuarantinePropagation" (0007 D1, D3).
/// Declared here because [`JobDiagnostic::ApplierResult`] carries it. Text,
/// like `BackendId` and for the same reason. No ruling fixes this shape.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DestinationApplierId(pub String);

/// One thing an applier applied, or could not (0007 D3). `what` is a phrase
/// for a person, such as "quarantine marker". No ruling fixes this shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DestinationApplied {
    Applied { what: String },
    CouldNotApply { what: String, because: String },
}
