//! What a probe found out about each candidate (0007 D4.7; 0014 item 1), and
//! what a candidate says of itself when it is found (0007 D3).

use serde::{Deserialize, Serialize};

use crate::{ArchiveDelegateId, ArchiveFormat, BackendBuildIdentity, BackendCandidate, BackendFormatOffer, BackendId, BackendRefusal};

/// One candidate, looked for and, if found, tested. A `ProbeBackends` job
/// reports one for every candidate this build has a name for, the ones it does
/// not carry included, so that "not there" is an answer and not a silence.
///
/// Two variants and not a [`BackendCandidate`] beside a result, because a
/// delegate has no self-test to report: it cannot be asked about entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendProbe {
    Backend { id: BackendId, found: Result<BackendProbeFindings, BackendRefusal> },
    Delegate { id: ArchiveDelegateId, found: Result<ArchiveDelegatePresence, BackendRefusal> },
}

impl BackendProbe {
    /// Whom this is about, in the form rules, exclusions and the health ledger
    /// use.
    pub fn candidate(&self) -> BackendCandidate {
        match self {
            Self::Backend { id, .. } => BackendCandidate::Backend(id.clone()),
            Self::Delegate { id, .. } => BackendCandidate::Delegate(id.clone()),
        }
    }
}

/// A backend that is there: what it promises, and whether it keeps to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendProbeFindings {
    pub presence: BackendPresence,
    pub self_test: BackendSelfTestReport,
}

/// What `ArchiveBackend::presence` answers when the facility is there (0007
/// D3). Learnt without reading an archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendPresence {
    pub build: BackendBuildIdentity,
    pub offers: Vec<BackendFormatOffer>,
    pub code: BackendCodeKind,
}

/// What `ArchiveOperationDelegate::presence` answers when the facility is
/// there. What it can do is asked verb by verb, of `offers`.
///
/// 0007 D3 names the type without its fields. These are what D4.6 needs of any
/// candidate (health is kept per build) and what D4.8 does (foreign code needs
/// the worker) (0014 item 1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveDelegatePresence {
    pub build: BackendBuildIdentity,
    pub code: BackendCodeKind,
}

/// Whose code runs *in our process* when a candidate is used (0007 D3, D4.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackendCodeKind {
    /// Only ours. A facility run as a child process is this too: its crash is
    /// its own.
    Rust,
    /// A library loaded into the process, which can take the process with it.
    /// Refused outside a worker unless a job says otherwise.
    Foreign,
}

/// How a backend did on the fixtures compiled in for the formats it offers
/// (0007 D3). It certifies the fixture and not the next file, so it can exclude
/// a candidate and never vouches for one.
///
/// A format that is offered and not listed here was *not tested*, which is not
/// the same as healthy.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendSelfTestReport {
    pub formats: Vec<BackendFormatSelfTest>,
}

/// One format's self-test. Per format and no finer, because a failure excludes
/// the candidate "for that format" (0007 D4.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendFormatSelfTest {
    pub format: ArchiveFormat,
    /// `None`: it passed. Otherwise what differed, as
    /// [`BackendRefusal::SelfTestFailed`] will repeat it.
    pub failure: Option<String>,
}
