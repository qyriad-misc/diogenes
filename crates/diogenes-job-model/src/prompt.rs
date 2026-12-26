//! What a job asks, what it shows so that the question can be answered, and
//! what may be answered. A prompt is a question, not a dialog: each platform
//! decides how it is put (0002 D7; 0008 "Consequences").

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{JobItemLabel, JobPromptId, JobWirePath};

/// A question a job has raised and not had answered or withdrawn (0008 §3).
/// No ruling fixes this shape: an id to answer to, and the question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobPrompt {
    pub id: JobPromptId,
    pub question: JobPromptQuestion,
}

/// What a job can ask (0008 §3, as 0012 C5.2 amends it). Every operand is
/// made for showing: no archive type reaches the realiser that asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(clippy::large_enum_variant, reason = "as 0028 item 6 writes it; a job has few questions open, and each waits for a person")]
pub enum JobPromptQuestion {
    /// Something already has the name. It gates the *commit* of the entry and
    /// not its extraction, so `incoming` exists on disk by the time anyone is
    /// asked, and the job goes on with other entries meanwhile.
    ///
    /// `refused`: the name that somebody typed last time ([`JobPromptAnswer::KeepBothAs`]), and
    /// why there can be no such file. `None` the first time, and when a typed name is taken,
    /// which is a new question, about that name (0028 item 6).
    Conflict { existing: JobFileFacts, incoming: JobFileFacts, refused: Option<JobRefusedName> },
    /// `for_entry` is `None` when it is the archive as a whole that needs one.
    /// `attempt` counts from 1, so that a second asking can say the first
    /// password was wrong. (No ruling says either; both are readings.)
    Password { for_entry: Option<JobItemLabel>, attempt: u32 },
    /// One entry could not be done; the rest can.
    EntryFailed { entry: JobItemLabel, error: JobFailure },
}

/// The answer to a [`JobPromptQuestion`]: a choice and a scope (0008 §3). No
/// ruling fixes this shape further.
///
/// The variants carry the question's kind, so that an answer that does not
/// fit the question is recognisable as such and not misread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobPromptAnswer {
    Conflict { choice: JobConflictChoice, scope: JobPromptScope },
    /// To a [`JobPromptQuestion::Conflict`]: keep both, the incoming one under this name, in
    /// the same folder (0028 item 6). No scope: one name cannot serve two files.
    KeepBothAs { name: JobTypedName },
    Password { password: JobPassword, scope: JobPromptScope },
    EntryFailed { choice: JobEntryFailedChoice, scope: JobPromptScope },
    /// Nobody chose: said where nobody can answer, or by a button that means "I do not know
    /// it". It skips: one entry, or for a password all locked ones. The least destructive
    /// answer: nothing is written over **and** no finished work is thrown away (0008 §3 and
    /// 0002 D7.3, as 0028 item 7 has them). A person who only leaves the question has not said
    /// this, or anything: the job hears nothing, and the question stays open.
    Dismissed,
}

/// One file name as somebody typed it, unchecked: whoever takes it from a person passes it on
/// as it is, and the engine, which alone knows the destination's rules, uses it exactly or
/// refuses it. It is never repaired, for whoever wrote it is there to write another (0028
/// item 6). Not a [`JobItemLabel`], which is for showing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobTypedName(pub String);

/// A name that somebody typed and that no file can have there (0028 item 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobRefusedName {
    /// As it was typed, so that it need not be typed again.
    pub typed: JobTypedName,
    /// Names the character or the reserved word.
    pub because: JobFailure,
}

/// How far an answer reaches (0008 §3, which gives the two variants and not
/// the type's name).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobPromptScope {
    ThisOne,
    /// Every later question of the same kind in the same job.
    AllOfThisKind,
}

/// What to do about one name that is taken. [`JobConflictPolicy`] without
/// `Ask`, which would be no answer. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobConflictChoice {
    Skip,
    Overwrite,
    KeepBoth,
}

/// What to do about one entry that failed. No ruling fixes this shape.
/// Stopping the job is not here: that is [`JobCommand::Cancel`](crate::JobCommand::Cancel).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobEntryFailedChoice {
    Skip,
    /// The disk has been emptied, the drive plugged back in: try it again.
    /// With [`JobPromptScope::AllOfThisKind`], each entry that fails later is
    /// tried once more without asking, and asked about if that fails too: a
    /// standing answer must not become a loop.
    Retry,
}

/// A password someone typed. Its `Debug` says only that there is one (0008
/// §3), because commands get logged. Its *serialised* form is the password
/// itself: it has to reach the worker, over a pipe between two processes of
/// one user. Do not write an encoded [`JobPromptAnswer`] anywhere that lasts.
///
/// 0008 asks for this type without naming it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobPassword(pub String);

impl fmt::Debug for JobPassword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobPassword(<redacted>)")
    }
}

/// One of two files that want one name, for a person comparing them (0012 C5.2).
///
/// `existing` is what is on disk. `incoming` is what the archive says of the
/// entry: which of two versions is the newer is what a person decides by, and
/// the staged file was made a moment ago whatever is in it (0032 item 27). Its
/// time is an instant all the same, and `None` if the archive has none; no
/// archive timestamp, zone or precision reaches a realiser. `path` is the staged
/// file, where there is one. The fields are a minimal shape (0012 C5.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobFileFacts {
    pub label: JobItemLabel,
    /// For a realiser whose toolkit's dialog looks at the file itself, as
    /// KDE's does.
    pub path: Option<JobWirePath>,
    pub size: Option<u64>,
    pub modified: Option<JobTimestamp>,
}

/// An instant: since the Unix epoch, UTC (0012 C5.2). A file system's time, or an
/// archive's, already converted, so no realiser ever converts a zone. An archive's own
/// idea of a time, which may have no zone, is `diogenes-archive-model`'s
/// `EntryTimestamp`. A minimal shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobTimestamp {
    /// Rounded towards the past, so negative before 1970.
    pub seconds: i64,
    /// Forward from `seconds`, below 1 000 000 000, before 1970 too.
    pub nanos: u32,
}

/// What happened, to what, what the user can do. Composed once, in shared
/// code (0012 C5.2), so that four platforms, the command line and automation
/// tell the same story. A minimal shape; English until the translation design
/// (0012 Deferred 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobFailure {
    /// A sentence or two.
    pub what: String,
    pub to: Option<JobItemLabel>,
    /// What to do. `None` if we know of nothing: better than advice that will
    /// not help.
    pub remedy: Option<String>,
    /// What can be done about it all the same, by whoever knows better. Where it is
    /// `Some`, a page offers it as an action.
    pub way_past: Option<JobFailureWayPast>,
}

/// A way past a refusal (0024 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobFailureWayPast {
    /// Do the same with `ArchiveReadingChoice::Preferred`.
    OpenPreferredReading,
}

/// What a job does when a name is taken (0008 §3). Settled before the job
/// starts, so that automation can state it up front.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobConflictPolicy {
    /// Raise a [`JobPromptQuestion::Conflict`]; for an unattended job this
    /// means `Skip`, with a diagnostic.
    Ask,
    Skip,
    Overwrite,
    KeepBoth,
}

/// Whether there is anyone to ask (0008 §3). It follows from where the
/// request came from and from nothing else (0012 C7.3; 0013 C9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobPromptRoute {
    Interactive,
    /// A script never hangs on a dialog nobody can see: a conflict that would
    /// be asked about is skipped, and an entry that needs a password fails
    /// saying so. Both are reported.
    Unattended,
}
