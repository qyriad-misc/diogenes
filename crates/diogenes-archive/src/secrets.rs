//! What it takes to read what is locked.

use std::fmt;

use diogenes_job_model::JobPassword;
use serde::{Deserialize, Serialize};

/// What is known, at this moment, about the password an entry may need (0007
/// D3). Passed with each read and not kept in the session, because the answer
/// can differ between entries and between attempts. The engine asks for
/// passwords; a reader only says [`PasswordRequired`](crate::ArchiveError::PasswordRequired).
///
/// 0007 rules only the redacting `Debug`; no ruling fixes this shape. Three
/// states and not an `Option`, because a sequential reader must do different
/// things while there may yet be an answer and when there will be none: see
/// [`ArchiveSequentialReader::next_entry`](crate::ArchiveSequentialReader::next_entry).
///
/// Serialised, it holds the password itself, like `JobPassword`. Nothing needs
/// to, and it must not be written anywhere that lasts.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveSecrets {
    /// Nobody has been asked yet. For an entry that turns out to be locked,
    /// someone will be.
    #[default]
    NotAsked,
    Password(JobPassword),
    /// There will be no password for this: the question was dismissed, or the
    /// job is unattended. Skip what is locked.
    Declined,
}

/// Says which state it is, and of a password only that there is one (0007 D3).
/// By hand, so that it stays redacting whatever `JobPassword` does.
impl fmt::Debug for ArchiveSecrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAsked => "ArchiveSecrets::NotAsked",
            Self::Password(_) => "ArchiveSecrets::Password(<redacted>)",
            Self::Declined => "ArchiveSecrets::Declined",
        })
    }
}
