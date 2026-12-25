//! Questions as store state, their answers, and the values parameters take
//! (0002 D7).

use std::fmt;
use std::path::PathBuf;

use diogenes_ui_model::{ActionId, ChoiceId, OperationId, ParamId, ParamType, QuestionId};

use crate::job::{JobId, JobPromptAnswer, JobPromptId, JobPromptQuestion};
use crate::{JobWorkEntries, PhraseArguments, SelectionSummary};

/// Which prompt. Assigned by the store and never reused, so an answer to one
/// that has gone cannot land on another. No ruling fixes this shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PromptId(pub(crate) u64);

/// A question waiting for a person (0002 D7). Data and never a view: the plan
/// says how it is put, the realiser puts it so.
///
/// Read the open ones with [`StoreView::prompts`](crate::StoreView::prompts) in
/// every [`ChangeSink::apply`](crate::ChangeSink::apply): show what is new, take
/// down what has gone. Answer once with
/// [`Intent::PromptAnswered`](crate::Intent::PromptAnswered); closing the
/// question is [`PromptAnswer::Dismissed`].
#[derive(Debug, Clone, PartialEq)]
pub enum PromptQuestion {
    /// Parameters an invoked action bound `Ask`. Derived from the action.
    Gather {
        /// The action being invoked.
        action: ActionId,
        /// The parameters to ask for, all in one go, in the order declared.
        asking: Vec<ParamId>,
        /// What to show first: each asked parameter's default, where it has one
        /// (0011 D4.1b).
        initial: Vec<(ParamId, ParamValue)>,
    },
    /// A person invoked a destructive operation. Whether anyone is asked is the
    /// plan's: where it says `ProceedWithoutAsking`, answer
    /// [`PromptAnswer::Proceed`] at once and show nothing (0002 D7.2).
    Consequence {
        /// The action being invoked.
        action: ActionId,
        /// What it would do.
        operation: OperationId,
        /// How much would be affected: the entries among the arguments. Zero
        /// where the operation takes none, or takes all of an archive that has
        /// not been listed.
        affects: SelectionSummary,
    },
    /// A running job's question, as the job put it.
    Job {
        /// The job.
        job: JobId,
        /// Which of its questions.
        prompt: JobPromptId,
        /// The question.
        question: JobPromptQuestion,
    },
    /// One of the app's declared questions.
    Declared {
        /// Which.
        question: QuestionId,
        /// What fills the names in its heading and body.
        arguments: PhraseArguments,
    },
}

/// What a person answered (0002 D7). One that does not fit its question is
/// dropped with a diagnostic, and the question stays open.
#[derive(Debug, Clone, PartialEq)]
pub enum PromptAnswer {
    /// To `Gather`: a value for every parameter asked for.
    Gathered(Vec<(ParamId, ParamValue)>),
    /// To `Consequence`: go ahead.
    Proceed,
    /// To `Job`.
    Job(JobPromptAnswer),
    /// To `Declared`: one of its choices.
    Chose(ChoiceId),
    /// To any: closed without an answer. Always the least destructive outcome
    /// (0002 D7.3).
    Dismissed,
}

/// The value of one parameter (0002 D7), one variant for each [`ParamType`].
/// No ruling fixes the payloads.
///
/// `Debug` never shows a secret, so arguments can be logged and recorded.
#[derive(Debug, Clone, PartialEq)]
pub enum ParamValue {
    /// For `ExistingFiles`: at least one, and exactly one unless it says `many`.
    Files(Vec<PathBuf>),
    /// For `DestinationDirectory`.
    Directory(PathBuf),
    /// For `NewFile`.
    NewFile(PathBuf),
    /// For `Entries`: a selection, or everything. "Everything" is a value of
    /// its own, because an archive nobody has listed has nothing to select from.
    Entries(JobWorkEntries),
    /// For `Flag`.
    Flag(bool),
    /// For `Choice`.
    Choice(ChoiceId),
    /// For `Number`.
    Number(i64),
    /// For `Text`.
    Text(String),
    /// For `Secret`. `None` says that there is none: a `Computed` default for a
    /// password that is not needed (0015 Deferred 2).
    Secret(Option<ParamSecret>),
}

impl ParamValue {
    /// Whether a parameter of this type admits this value: the right variant,
    /// one of the choices, within the bounds.
    ///
    /// It asks the disk nothing, and does not apply a `TextRule`, whose rules
    /// are the operation's to know.
    pub fn fits(&self, declared: ParamType) -> bool {
        match (self, declared) {
            (Self::Files(files), ParamType::ExistingFiles { many }) => files.len() == 1 || (many && !files.is_empty()),
            (Self::Choice(choice), ParamType::Choice(choices)) => choices.iter().any(|declared| declared.id == *choice),
            (Self::Number(number), ParamType::Number { min, max }) => (min..=max).contains(number),
            (Self::Directory(_), ParamType::DestinationDirectory)
            | (Self::NewFile(_), ParamType::NewFile { .. })
            | (Self::Entries(_), ParamType::Entries { .. })
            | (Self::Flag(_), ParamType::Flag)
            | (Self::Text(_), ParamType::Text(_))
            | (Self::Secret(_), ParamType::Secret) => true,
            _ => false,
        }
    }
}

/// Text that must not be shown, logged or remembered. Its `Debug` says only
/// that it is there. No ruling names this type; 0002 D2 asks for the behaviour.
#[derive(Clone, PartialEq, Eq)]
pub struct ParamSecret(String);

impl ParamSecret {
    /// Takes the secret. The caller's other copies are the caller's to drop.
    pub fn new(secret: String) -> Self {
        Self(secret)
    }

    /// The secret itself. Named so that a use of it is easy to find.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ParamSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ParamSecret(<redacted>)")
    }
}
