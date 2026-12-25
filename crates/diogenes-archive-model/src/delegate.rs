//! What handing a whole verb to a platform facility costs.

use serde::{Deserialize, Serialize};

/// What the job contract gives up by delegating. Emitted as a diagnostic,
/// never implied (0007 D3): a progress bar that cannot move has a stated
/// reason.
///
/// 0007 lists this beside the traits, whose crate is `diogenes-archive`. It is
/// declared here because [`BackendRefusal::TermsUnacceptable`](crate::BackendRefusal::TermsUnacceptable)
/// holds it, and that is a type of this crate (0007 D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ArchiveDelegateTerms {
    pub progress: ArchiveDelegateProgress,
    pub cancel: ArchiveDelegateCancel,
    pub prompts: ArchiveDelegatePrompts,
}

/// What a delegate says about how far it has got (0007 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveDelegateProgress {
    Bytes,
    Entries,
    Indeterminate,
}

/// How a delegate can be stopped (0007 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveDelegateCancel {
    Cooperative,
    /// Only by ending its process. It writes nowhere but staging, so this
    /// leaves nothing half-made under a final name. Nor can it be paused: the
    /// host never suspends a process that holds files (0008 §3).
    KillOnly,
}

/// Who asks the person, when a delegate needs an answer (0007 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveDelegatePrompts {
    /// Through the job's own prompts.
    Routed,
    /// In a window of its own. Refused for an unattended job (0007 D4.5).
    OwnUi,
    /// It cannot ask.
    Unavailable,
}
