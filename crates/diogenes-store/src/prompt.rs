//! Questions as store state, their answers, and the values parameters take
//! (0002 D7).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;

use diogenes_ui_model::{ActionId, ChoiceId, OperationId, ParamDeclaration, ParamDefault, ParamId, ParamType, QuestionId};

use crate::job::{JobId, JobPromptAnswer, JobPromptId, JobPromptQuestion};
use crate::invocation::PendingInvocation;
use crate::{DocumentId, JobWorkEntries, PhraseArguments, SelectionSummary};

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
/// question is [`PromptAnswer::Dismissed`], unless it is a job's that a person only leaves:
/// that is [`Intent::JobQuestionSetAside`](crate::Intent::JobQuestionSetAside) (0028).
#[derive(Debug, Clone, PartialEq)]
#[expect(clippy::large_enum_variant, reason = "a job's question is the largest, and few are open at once: each waits for a person")]
pub enum PromptQuestion {
    /// Parameters an invoked action bound `Ask`. Derived from the action.
    Gather {
        /// The action being invoked.
        action: ActionId,
        /// The parameters to ask for, all in one go, in the order declared.
        asking: Vec<ParamId>,
        /// What to show first: each asked parameter's default, where it has one
        /// (0011 D4.1b). Of one that is `Absent` by default there is nothing to show: its field
        /// begins empty, and is answered with [`ParamValue::NotGiven`] if it is left so.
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
    /// The app is to end, and these jobs would be cut off (0027 item 5). About no document.
    /// `Proceed`: stop them and quit. If they end by themselves meanwhile, the question goes and
    /// the app quits, which is what was asked for.
    JobsUnfinished {
        /// Those that still run, oldest first. One that ends leaves the list. What to call one
        /// is in its [`StoreJobState`](crate::StoreJobState): the activity and the archive.
        jobs: Vec<JobId>,
    },
    /// One of the app's declared questions.
    Declared {
        /// Which.
        question: QuestionId,
        /// What fills the names in its heading and body.
        arguments: PhraseArguments,
    },
}

/// A prompt, and whose window it belongs in.
#[derive(Debug)]
pub(crate) struct OpenPrompt {
    pub question: PromptQuestion,
    /// `None` too if that document has closed and the question stands all the same, as a job's
    /// does.
    pub about: Option<DocumentId>,
    /// What goes on when it is answered: with `Gather` and `Consequence`, and with
    /// no other.
    pub invocation: Option<PendingInvocation>,
    /// A person has left it, and it waits until they want it back (0028 item 3). Only ever a
    /// job's.
    pub is_set_aside: bool,
}

/// Every question that waits, and which are about which document: closing one of hundreds of
/// documents must not go through the questions of all the others (0026 item 1).
#[derive(Debug, Default)]
pub(crate) struct OpenPrompts {
    open: BTreeMap<PromptId, OpenPrompt>,
    of_documents: BTreeSet<(DocumentId, PromptId)>,
}

impl OpenPrompts {
    pub fn get(&self, prompt: PromptId) -> Option<&OpenPrompt> {
        self.open.get(&prompt)
    }

    pub fn get_mut(&mut self, prompt: PromptId) -> Option<&mut OpenPrompt> {
        self.open.get_mut(&prompt)
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn iter(&self) -> impl Iterator<Item = (PromptId, &OpenPrompt)> {
        self.open.iter().map(|(id, open)| (*id, open))
    }

    pub fn insert(&mut self, prompt: PromptId, open: OpenPrompt) {
        self.of_documents.extend(open.about.map(|document| (document, prompt)));
        self.open.insert(prompt, open);
    }

    pub fn remove(&mut self, prompt: PromptId) -> Option<OpenPrompt> {
        let open = self.open.remove(&prompt)?;
        if let Some(document) = open.about {
            self.of_documents.remove(&(document, prompt));
        }
        Some(open)
    }

    /// Its questions go with it, but for those of the jobs that go on: somebody has to answer
    /// them, or the job waits for ever (0027 item 2.3). Those of the jobs that do not were
    /// removed when the jobs were cancelled. One that was set aside is put again, or nothing in
    /// any window would say that there is one (0028 item 3.3).
    pub fn document_has_closed(&mut self, document: DocumentId) {
        let about_it: Vec<_> = self.of_documents.range((document, PromptId(0))..=(document, PromptId(u64::MAX))).copied().collect();
        for of_document in about_it {
            self.of_documents.remove(&of_document);
            let (_, prompt) = of_document;
            match self.open.get_mut(&prompt) {
                Some(open) if matches!(open.question, PromptQuestion::Job { .. }) => {
                    open.about = None;
                    open.is_set_aside = false;
                }
                _ => drop(self.open.remove(&prompt)),
            }
        }
    }
}

/// What a person answered (0002 D7). One that does not fit its question is
/// dropped with a diagnostic, and the question stays open.
#[derive(Debug, Clone, PartialEq)]
pub enum PromptAnswer {
    /// To `Gather`: a value for every parameter asked for.
    Gathered(Vec<(ParamId, ParamValue)>),
    /// To `Consequence` and `JobsUnfinished`: go ahead.
    Proceed,
    /// To `Job`.
    Job(JobPromptAnswer),
    /// To `Declared`: one of its choices.
    Chose(ChoiceId),
    /// To any: closed without an answer. Always the least destructive outcome
    /// (0002 D7.3). A person who leaves a *job's* question has not dismissed it: that is
    /// [`Intent::JobQuestionSetAside`](crate::Intent::JobQuestionSetAside), or the button called
    /// "Cancel" if the dialog has one (0028).
    Dismissed,
}

/// The value of one parameter (0002 D7), one variant for each [`ParamType`],
/// and one for none. No ruling fixes the payloads.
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
    /// For `Secret`.
    Secret(ParamSecret),
    /// Nothing was given. Only for a parameter whose default is
    /// [`Absent`](ParamDefault::Absent), and there the same as to leave it out (0042 section 4).
    NotGiven,
}

impl ParamValue {
    /// Whether a parameter of this type admits this value: the right variant,
    /// one of the choices, within the bounds.
    ///
    /// It asks the disk nothing, and does not apply a `TextRule`, whose rules
    /// are the operation's to know. [`NotGiven`](Self::NotGiven) is of no type.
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

    /// What a person has left in the field that asks for `param`, for a realiser to answer with: an
    /// empty one says "none" if the parameter may be absent, and is empty text if not (0042 section
    /// 4.6). Only a script can give an empty password that is meant.
    ///
    /// `None`: it is not of a type that is typed.
    pub fn of_field(param: &ParamDeclaration, typed: String) -> Option<Self> {
        match (param.value, param.default) {
            (ParamType::Text(_) | ParamType::Secret, ParamDefault::Absent { .. }) if typed.is_empty() => Some(Self::NotGiven),
            (ParamType::Text(_), _) => Some(Self::Text(typed)),
            (ParamType::Secret, _) => Some(Self::Secret(ParamSecret::new(typed))),
            _ => None,
        }
    }

    /// Whether whoever is asked, or a script, may give this for `param`. `Err`: what is wrong, for
    /// the end of a sentence that begins with the parameter.
    pub(crate) fn check_given_for(&self, param: &ParamDeclaration) -> Result<(), String> {
        match (self, param.default) {
            (Self::NotGiven, ParamDefault::Absent { .. }) => Ok(()),
            (Self::NotGiven, _) => Err(format!("was given as nothing, and takes {:?}", param.value)),
            _ if self.fits(param.value) => Ok(()),
            _ => Err(format!("was given {}, and takes {:?}", ParamValueInShort(self), param.value)),
        }
    }
}

/// The beginning of a value's `Debug`, for a sentence. A script can give a hundred thousand paths, or a
/// text of any length, and what is said of them is made in `update` and kept in the log.
#[derive(Debug)]
pub(crate) struct ParamValueInShort<'a>(pub &'a ParamValue);

impl fmt::Display for ParamValueInShort<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// Takes so many characters, and then stops whoever writes.
        #[derive(Debug)]
        struct Beginning {
            text: String,
            left: usize,
        }
        impl fmt::Write for Beginning {
            fn write_str(&mut self, text: &str) -> fmt::Result {
                let more = text.char_indices().nth(self.left);
                let fits = &text[..more.map_or(text.len(), |(end, _)| end)];
                self.text.push_str(fits);
                self.left -= fits.chars().count();
                if more.is_some() { Err(fmt::Error) } else { Ok(()) }
            }
        }

        let mut beginning = Beginning { text: String::new(), left: 200 };
        let is_whole = fmt::Write::write_fmt(&mut beginning, format_args!("{:?}", self.0)).is_ok();
        f.write_str(&beginning.text)?;
        if is_whole { Ok(()) } else { f.write_str("…") }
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
