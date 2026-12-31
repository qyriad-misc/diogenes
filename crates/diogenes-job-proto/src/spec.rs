//! What a job is asked to do: everything it needs to know, before it starts.

use std::time::Duration;

use diogenes_archive_model::{ArchiveCreateOptions, ArchiveFormat, ArchiveOpenOptions, BackendChoice, EntrySelection, JobArchiveFingerprint};
use diogenes_job_model::{JobConflictPolicy, JobId, JobIsolation, JobPromptRoute, JobUnlistedFolderLimit, JobWireOsString, JobWirePath};
use serde::{Deserialize, Serialize};

use crate::JobPlanOverrides;

/// A whole job, as data (0008 §3). The engine is a function of this and of
/// what the disk holds; nothing else is passed in, which is what lets one job
/// run in either host, or be written down and run again.
///
/// People write these too (`diogenes-job --spec-json`), so a field that does
/// not exist is an error and not ignored, here and in every type a
/// specification can hold: a misspelt `encryption` must not become an archive
/// that is not encrypted. It has no bearing on two builds talking to each
/// other, which the hello prevents and postcard, naming no fields, would not
/// notice. (No ruling says so; it is a choice made here.)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobSpec {
    pub id: JobId,
    pub kind: JobKind,
    /// Which backends to try, with the reasons (0007 D4). Ids only: the code
    /// behind them is found in whichever process the job runs in (0012 C3).
    pub backend: BackendChoice,
    pub plan_overrides: JobPlanOverrides,
    /// Named and journalled by the host BEFORE the job starts, so that debris
    /// is findable even if the worker never said a word (0008 §3, §5 G2).
    pub staging: JobStagingPlan,
    pub conflicts: JobConflictPolicy,
    pub prompts: JobPromptRoute,
    /// `None`: the host's policy decides.
    pub isolation: Option<JobIsolation>,
    pub on_supervisor_loss: JobOnSupervisorLoss,
    pub tuning: JobTuning,
}

/// The verbs, each with its operands (0008 §3; `ProbeBackends` is 0007
/// D4.7's). Entries are named as data and never by a borrowed index, because
/// the job may be in another process.
///
/// `fingerprint` is the archive as it was listed. A worker that finds another
/// fails with [`JobError::ArchiveChangedSinceListed`](crate::JobError::ArchiveChangedSinceListed). It is `None` only
/// where nothing need have been listed: "Extract Here" on a file nobody opened.
///
/// 0008 describes the payloads in a comment. No ruling fixes the fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum JobKind {
    /// Read the archive's entries, as `JobEvent::Entries`. `options` is here
    /// because a listing is where they are decided; later jobs find them in
    /// the seal their `BackendChoice::Pinned` carries.
    List { archive: JobWirePath, options: ArchiveOpenOptions },
    /// Preview and open-in-place are this too, to a temporary `destination`
    /// (0008 §1.4).
    Extract {
        archive: JobWirePath,
        fingerprint: Option<JobArchiveFingerprint>,
        held_to: JobArchiveHold,
        selection: EntrySelection,
        destination: JobWirePath,
    },
    /// Add files, or make an archive of them: `fingerprint` is `None` when
    /// `archive` does not exist yet. Inputs go to the archive's root; adding
    /// into a folder will need a field (roadmap M5.A).
    Add {
        archive: JobWirePath,
        fingerprint: Option<JobArchiveFingerprint>,
        inputs: Vec<JobWirePath>,
        format: ArchiveFormat,
        options: ArchiveCreateOptions,
    },
    Delete { archive: JobWirePath, fingerprint: JobArchiveFingerprint, selection: EntrySelection },
    /// Decode, compare checksums, write nothing.
    Test { archive: JobWirePath, fingerprint: Option<JobArchiveFingerprint>, selection: EntrySelection },
    /// Load and self-test every candidate (0007 D4.7), each reported as a
    /// `JobEvent::BackendProbed`. A job, because loading foreign code can crash
    /// the process that does it.
    ///
    /// `JobSpec::backend` is a `Chain` with no rules. Its exclusions hold: a
    /// candidate that crashed the last probe is excluded from the next, and
    /// reported as `Excluded` without being called (0014 item 1).
    ProbeBackends,
}

/// What `archive` has to lead to when the job opens it (0068).
///
/// A document is a place, and the path that a request named may be a link that leads elsewhere by the
/// time its job begins. The fingerprint does not see that where the archive was not listed to its end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum JobArchiveHold {
    /// It belongs to no open document.
    NoDocument,
    /// Where the document is, as the system resolves it. Compared, never opened. If `archive` leads
    /// elsewhere, the job fails with
    /// [`JobError::ArchiveLeadsElsewhere`](crate::JobError::ArchiveLeadsElsewhere) before it reads an entry.
    To(JobWireOsString),
    /// It belongs to a document whose place could not be found out, and why. The job goes on and says so,
    /// with a [`GuaranteeDegraded`](crate::JobDiagnostic::GuaranteeDegraded).
    PlaceNotFound { because: String },
}

/// The directories this job may write unfinished work in (0008 §3, §5): one
/// for each destination directory, a sibling of what will be committed there,
/// so that committing is a rename on one volume. Empty for a job that writes
/// nothing. No ruling fixes this shape beyond "staging directory path(s)".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobStagingPlan {
    pub directories: Vec<JobWirePath>,
}

impl JobStagingPlan {
    /// Where a `JobCommitUnit::WholeArchive` job stages instead if the directory
    /// may not be made, as beside a single file that a document portal let us have
    /// (0010 "Consequences"; 0008 A26): one file for each directory, beside it, of the
    /// same name with `.part`.
    ///
    /// Worked out and not a field, so that the host, which journals these names
    /// before the job starts, and the engine, which makes the file, cannot differ.
    pub fn sibling_files(&self) -> Vec<JobWirePath> {
        let sibling_of = |directory: &JobWirePath| JobWirePath {
            os: match &directory.os {
                JobWireOsString::Unix(name) => JobWireOsString::Unix([name, &b".part"[..]].concat()),
                JobWireOsString::Windows(name) => JobWireOsString::Windows(name.iter().copied().chain(".part".encode_utf16()).collect()),
            },
            // What was granted was the directory.
            access_grant: None,
        };
        self.directories.iter().map(sibling_of).collect()
    }
}

/// What a worker does when the process that started it is gone (0008 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobOnSupervisorLoss {
    /// Cancel, remove what was staged, exit. The only value v1 implements.
    AbortAndClean,
    /// Declared and not implemented (0008 Deferred 7).
    FinishHeadless,
}

/// The engine's patience and pace (0008 §3). `Default` is the ruling's
/// numbers; they are defaults and not limits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobTuning {
    /// At most one progress snapshot in this time, and only if something
    /// changed.
    pub progress_cadence: Duration,
    /// No progress for this long, inside a call that may never return, is
    /// `JobState::Stalled`.
    pub stall_after: Duration,
    /// How long threads get to notice a cancel before they are given up on; and how long
    /// nothing may be heard of a job that is `JobState::CleaningUp`, which otherwise takes as
    /// long as there is something to remove (0036 §5).
    pub cancel_grace: Duration,
    /// How much finished work may wait on an unanswered conflict before the
    /// job parks instead of extracting more.
    pub max_staged_uncommitted: JobStagedLimit,
    /// How many folders that no entry stands for an `Extract` makes without asking, or, if it is
    /// unattended, without failing (0036 section 2). A script that says it may make many folders
    /// has [`JobUnlistedFolderLimit::Unlimited`].
    pub unlisted_folders: JobUnlistedFolderLimit,
    pub room: JobRoomPolicy,
}

/// What an `Extract` does about a disk that says it has not enough room (0036 section 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobRoomPolicy {
    /// It asks before it writes anything, or, if it is unattended, fails.
    #[default]
    MustFit,
    /// The caller knows better: a disk that compresses, a quota. A script that says it may fill the
    /// disk has this. It is still said in a diagnostic.
    TakeWhatThereIs,
}

/// Whichever is reached first (0008 §3 writes the two fields and not the
/// type's name).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobStagedLimit {
    pub bytes: u64,
    pub entries: u64,
}

impl Default for JobTuning {
    fn default() -> Self {
        Self {
            progress_cadence: Duration::from_millis(100),
            stall_after: Duration::from_secs(5),
            cancel_grace: Duration::from_secs(3),
            max_staged_uncommitted: JobStagedLimit { bytes: 256 * 1024 * 1024, entries: 10_000 },
            unlisted_folders: JobUnlistedFolderLimit::default(),
            room: JobRoomPolicy::default(),
        }
    }
}
