//! What resolving a definition for one platform yields.

use std::fmt;

use diogenes_ui_model::DeclaredRef;

use crate::IdiomRuleId;

/// The answer of every `resolve_<platform>` (0001 D3.1).
///
/// The plan is present whatever the diagnostics say, so that `--explain` and a
/// reviewer can look at what came out. `cargo xtask plan --check` fails on any
/// diagnostic (0001 D3.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdiomResolution<P> {
    /// The platform's interface.
    pub plan: P,
    /// What the author of an override should know. Empty when all is well.
    pub diagnostics: Vec<IdiomDiagnostic>,
}

/// An override that has rotted (0001 D5.2). Both kinds fail `--check`, so an
/// override cannot outlive its reason unnoticed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdiomDiagnostic {
    /// The rule it names did not decide the thing it names: the rule was
    /// renamed, or another one decides this now.
    OverrideDidNotApply {
        /// What the override is about.
        subject: DeclaredRef,
        /// The rule it says it supersedes.
        supersedes: IdiomRuleId,
    },
    /// The plan is the same without it: the rule has come to agree.
    RedundantOverride {
        /// What the override is about.
        subject: DeclaredRef,
        /// The rule it says it supersedes.
        supersedes: IdiomRuleId,
    },
}

impl fmt::Display for IdiomDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverrideDidNotApply { subject, supersedes } => write!(
                f,
                "the override of {supersedes} for {subject:?} changed nothing, because that rule did not decide it; \
                 `cargo xtask plan --explain` shows which rule did: name that one, or delete the override",
            ),
            Self::RedundantOverride { subject, supersedes } => write!(
                f,
                "the override of {supersedes} for {subject:?} asks for what the rule already does: delete the override",
            ),
        }
    }
}
