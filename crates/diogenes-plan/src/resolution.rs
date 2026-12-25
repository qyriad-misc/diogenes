//! What resolving a definition for one platform yields.

use std::fmt;

use diogenes_ui_model::{DeclaredRef, MessageKey, PhraseKey};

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

/// What is wrong with a resolution. Every kind fails `--check`. The first two are
/// overrides that have rotted (0001 D5.2), so that none outlives its reason
/// unnoticed; the next two are wording a user would see as `⟨a-key⟩`; the last two
/// say that the platform's rules have no answer to something, which a resolver
/// reports and does not make up.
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
    /// A label names a phrase the definition does not declare
    /// ([`PlanLabel::undeclared_phrase`](crate::PlanLabel::undeclared_phrase)).
    UndeclaredPhrase {
        /// The key it names.
        key: PhraseKey,
    },
    /// A message is not declared
    /// ([`PlanMessage::undeclared_message`](crate::PlanMessage::undeclared_message)).
    UndeclaredMessage {
        /// The key it names.
        key: MessageKey,
    },
    /// The definition asks for something of this subject's that no rule of the
    /// platform can place, name or do. The plan holds the least that can be said of
    /// it, or nothing.
    Unanswered {
        /// What asks for it.
        subject: DeclaredRef,
        /// What there is no answer to, and what the author can do: a sentence
        /// without its full stop.
        problem: &'static str,
    },
    /// The definition has no scene that is offered here, so there is no window to
    /// show, not even when the app is started.
    NoWindow,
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
            Self::UndeclaredPhrase { key } => write!(
                f,
                "the plan has a label that says the phrase `{}`, which the definition does not declare: \
                 correct the key in the override that names it, or add it to `AppDefinition::phrases`",
                key.0,
            ),
            Self::UndeclaredMessage { key } => write!(
                f,
                "the plan tells the user the message `{}`, which the definition does not declare: \
                 correct the key in the plan fragment that names it, or add it to `AppDefinition::messages`",
                key.0,
            ),
            Self::Unanswered { subject, problem } => write!(f, "this platform's rules have no answer for {subject:?}: {problem}"),
            Self::NoWindow => f.write_str(
                "no scene is offered on this platform, so the app has no window there: \
                 offer one of `AppDefinition::scenes`, or offer nothing there at all",
            ),
        }
    }
}
