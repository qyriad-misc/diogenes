//! Operations: what can be done, whoever asks.

use diogenes_ui_hints::{OperationConsequence, OperationReversal};

use crate::{ChoiceId, CollectionId, DocumentKindId, FourCharCode, MessageKey, OperationId, ParamId, PhraseKey, PlatformSet, SettingId};

/// What can be done, with everything it needs, and nothing about how a person
/// is asked.
///
/// This is *the* verb: the scripting command, the D-Bus and COM method, the
/// command-line subcommand and the App Intent are all this one declaration.
/// What a person meets is an [`ActionDeclaration`](crate::ActionDeclaration);
/// several may perform one operation. "Extract Here" and "Extract To…" are two
/// actions over `extract`, and a script sees one verb (0002 D2, D3.1).
///
/// Because the parameters are here, adding one changes the gathering UI on
/// four platforms, the scripting command and the command line in one edit
/// (0002 D7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationDeclaration {
    /// Which operation this is, and what scripts call it.
    pub id: OperationId,
    /// The bare verb, "Extract": for the button that finishes what an action began by asking, and
    /// for nothing else (0042 section 5).
    ///
    /// `new` leaves it out. An action with a name of its own that asks for a parameter does not
    /// compile without it: "Extract To" is a command, and no answer to where to.
    pub verb: Option<PhraseKey>,
    /// What it is done to.
    pub target: OperationTarget,
    /// Everything it needs to know.
    pub params: &'static [ParamDeclaration],
    /// What it can cost the user.
    pub consequence: OperationConsequence,
    /// Whether it is over at once or is a job.
    pub runs: OperationRuns,
    /// Whether a caller is answered about the call as a whole, or about each file by itself.
    pub answers: OperationAnswers,
    /// Whether scripts may call it, or why not.
    pub scripting: OperationScripting,
    /// Where it exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl OperationDeclaration {
    /// An operation on the application, without parameters, done at once.
    ///
    /// Two defaults stand for "nobody has said yet" and are chosen to be
    /// noticed and harmless. It counts as irreversibly destructive, so that a
    /// forgotten consequence asks once too often instead of once too rarely.
    /// It is not scripted, for an empty reason, which the conformance check of
    /// 0002 D10.4 (C9) does not accept.
    pub const fn new(id: OperationId) -> Self {
        Self {
            id,
            verb: None,
            target: OperationTarget::Application,
            params: &[],
            consequence: OperationConsequence::Destructive { reversal: OperationReversal::Irreversible },
            runs: OperationRuns::InUpdate,
            answers: OperationAnswers::AsOne,
            scripting: OperationScripting::NotScripted { reason: "" },
            offered_on: PlatformSet::ALL,
        }
    }

    /// Can it cost the user something, so that a person who invokes it is asked
    /// first (0002 D7.2)?
    ///
    /// For the store, which raises that question on every platform and may not
    /// name the hint this is read from (0017 item 3). Not for a realiser: it
    /// learns of the question by being handed one, and its plan says whether and
    /// how to put it.
    pub const fn is_destructive(&self) -> bool {
        matches!(self.consequence, OperationConsequence::Destructive { .. })
    }
}

/// What an operation is done to (0002 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationTarget {
    /// The app: it makes sense with no document open.
    Application,
    /// An open document of this kind.
    Document(DocumentKindId),
    /// A document of this kind, open or not. Whoever has only files names them, and nothing is
    /// opened for it. Of files, each is answered for by itself; of an open document, the call is
    /// (0044).
    ///
    /// For an operation that is `Benign` and needs nothing that only a listing, or a window, can
    /// give. It declares [`OperationAnswers::AsOne`]: one thing, one answer. One that is
    /// `Destructive` does not compile.
    DocumentOrFiles(DocumentKindId),
}

/// Whether an operation is over when the input that caused it is handled
/// (0002 D2, D6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationRuns {
    /// It changes the app's own state and is done. It may not wait for a disk.
    InUpdate,
    /// It takes as long as it takes, reports progress and can be cancelled.
    /// Where that shows (window, Dock, taskbar, Plasma's tracker) is each
    /// plan's.
    AsJob {
        /// What the app is doing meanwhile: "Extracting". It is shown alone, or before the name of a
        /// document in quotation marks, and never inside a sentence. So it takes that name as its
        /// object: "Extracting", not "Extracting Files" (0051).
        activity: PhraseKey,
        /// The same act as a bare verb: "Extract", where `activity` is "Extracting". For a platform
        /// that says what could not be done: "Failed to Extract “a.zip”". Like `activity` it takes the
        /// document's name as its object (0057).
        ///
        /// Not [`OperationDeclaration::verb`], which is a button's and need not fit the document: files
        /// are added to an archive by a button "Add", and what failed is not to add the archive.
        act: PhraseKey,
        /// Who wants what it makes. No default: only whoever declares it knows (0027 item 1).
        serves: OperationJobServes,
        /// Whether its job may find a reason not to go on. No default: only whoever declares it
        /// knows (0051 section 1).
        doubts: OperationJobDoubts,
    },
}

/// Whether a job may stop before it begins and ask if it is to go on, because it would make too much
/// (`JobPromptQuestion::GoAhead`; 0036 section 4).
///
/// What the doubt is, the platform says, in the same words for every app. Only the button that goes
/// on all the same has the operation's (0051).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationJobDoubts {
    /// Its job makes nothing that could be too much, and never asks. If it does all the same, nobody
    /// is asked: the store says that it was not declared, and the job ends with its error.
    Never,
    /// It may ask.
    MayAsk {
        /// The whole label of the button that goes on all the same: "Extract Anyway". Nothing is put
        /// together from it.
        go_on: PhraseKey,
    },
}

/// Who still wants the job once its document is closed (0027 item 1).
///
/// The store reads it from the operation the job is *shown* as, so that a listing always
/// serves what `open` serves, whatever caused it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationJobServes {
    /// Only whoever is looking at the document. Closing the document cancels it.
    TheDocument,
    /// The person, wherever they look. It outlives every window, and ends by itself or by being
    /// cancelled.
    ThePerson,
}

/// What a caller is answered about (0029 item 1). It is static, because a D-Bus signature, a type
/// library and an sdef state the form of an answer once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationAnswers {
    /// The call as a whole: it has one result. Of a
    /// [`DocumentOrFiles`](OperationTarget::DocumentOrFiles) that is given files: each of them has.
    AsOne,
    /// Each value of this parameter by itself, in the order given. Also if one is given.
    ///
    /// The parameter is [`ExistingFiles`](ParamType::ExistingFiles) with `many: true`, and exists
    /// wherever the operation does. An operation that an action of the role Open performs, and that
    /// takes several files, must be this.
    ForEach {
        /// Which parameter.
        param: ParamId,
    },
}

/// Whether scripts may call an operation (0002 D2, D10.4 C9).
///
/// Every operation answers, so that one missing from a scripting dictionary is
/// missing on purpose. The verb set is the same on all four platforms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationScripting {
    /// They may, under the operation's wire id and with its parameters. A
    /// script is never asked anything (0002 D2.3).
    Scripted {
        /// The Apple event that invokes it on macOS.
        apple_event: AppleEventCode,
        /// Is it worth offering to Shortcuts as well? Not every verb makes
        /// sense as a step in someone's automation.
        in_shortcuts: bool,
    },
    /// They may not.
    NotScripted {
        /// Why not, for whoever looks for the verb and does not find it.
        reason: &'static str,
    },
}

/// The Apple event a scripted operation answers to.
///
/// Stated by the author and never hashed from a name (0006 D5.1): compiled
/// scripts keep the code and not the word, so it must not change.
///
/// **No ruling fixes this shape** (0002 "Amendments", G3). A command's code in
/// a scripting definition is eight characters, two four-character codes, unlike
/// the four of a class or property (`sdef(5)`,
/// <https://keith.github.io/xcode-man-pages/sdef.5.html>); hence two fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
pub struct AppleEventCode {
    /// The event class: by convention the code of the app's suite, the same
    /// for all its verbs.
    pub class: FourCharCode,
    /// The event itself, distinct among the app's verbs.
    pub event: FourCharCode,
}

/// One thing an operation needs to know (0002 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamDeclaration {
    /// Which parameter this is, among its operation's.
    pub id: ParamId,
    /// What the user reads beside it where it is gathered.
    pub label: PhraseKey,
    /// What may be given for it.
    pub value: ParamType,
    /// What it is when nobody gives anything.
    pub default: ParamDefault,
    /// Where it exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl ParamDeclaration {
    /// A required parameter of free text. Its label must be stated.
    pub const fn new(id: ParamId) -> Self {
        Self {
            id,
            label: PhraseKey::UNSTATED,
            value: ParamType::Text(TextRule::FreeText),
            default: ParamDefault::Required,
            offered_on: PlatformSet::ALL,
        }
    }
}

/// What may be given for a parameter (0002 D2).
///
/// A meaning and not a control: `DestinationDirectory` is what lets a platform
/// answer with its own folder chooser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamType {
    /// Files that exist: an archive to open, sources to add.
    ExistingFiles {
        /// May there be more than one?
        ///
        /// In an operation that an action of the role Open performs, `true` means **one
        /// document each**: the operation opens every file, in the order given, as a
        /// document of its own (0021 item 1.3).
        many: bool,
    },
    /// A folder to put things in.
    DestinationDirectory,
    /// Where a document that does not exist yet goes.
    NewFile {
        /// The kind of document it will be.
        kind: DocumentKindId,
    },
    /// Items of a collection. They reach the operation as data, built off the
    /// UI thread from a reference to the selection (0003 D1.3).
    Entries {
        /// The collection they are from.
        of: CollectionId,
    },
    /// Yes or no.
    Flag,
    /// One of these.
    Choice(&'static [ChoiceDeclaration]),
    /// A whole number from `min` to `max`, both included.
    Number {
        /// The least it may be.
        min: i64,
        /// The most it may be.
        max: i64,
    },
    /// Text, of this sort.
    Text(TextRule),
    /// Text that must not be shown, logged or remembered: a password. Its
    /// run-time value has a `Debug` that redacts it.
    Secret,
}

/// What sort of text a parameter takes, so that a platform can check it, and
/// tell the user, while they type.
///
/// The members are ruled (0002 D2); what each admits is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRule {
    /// The name of an item in a document. Which characters that allows is for
    /// the code that knows the format.
    EntryName,
    /// A name out of some list known only at run time, such as a backend's id.
    /// Checked against that list when it is given.
    Identifier,
    /// Anything.
    FreeText,
}

/// One of a closed list of answers, to a parameter or a setting (0002 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceDeclaration {
    /// Which choice this is, among its siblings; also what a script writes.
    pub id: ChoiceId,
    /// What the user reads.
    pub label: PhraseKey,
    /// Where it can be chosen at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl ChoiceDeclaration {
    /// A choice, everywhere. Its label must be stated.
    pub const fn new(id: ChoiceId) -> Self {
        Self { id, label: PhraseKey::UNSTATED, offered_on: PlatformSet::ALL }
    }
}

/// What a parameter is when nobody gives anything for it (0002 D2).
///
/// A person or a script that omits a parameter gets this. Only `Required` has
/// no answer: a script that omits one gets an error naming the parameter
/// (0002 D2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamDefault {
    /// There is no sensible default; it has to be given.
    Required,
    /// Always this.
    Fixed(ParamConstant),
    /// Whatever the user has set.
    FromSetting(SettingId),
    /// Worked out by the app from the circumstances, in
    /// `StoreApplication::compute_param`: smart extract's destination. The
    /// rule is app logic, overridable, with its reasoning written down beside
    /// it (0002 D2.1).
    Computed {
        /// What whoever leaves it out will get, in a whole sentence: "The files go to the folder
        /// that the archive is in." Nobody can override a rule that they were not told of.
        ///
        /// It says what happens and not how it is found out, and has no arguments. **Whoever
        /// changes what `compute_param` answers changes it in the same commit** (0042 section 2).
        described: MessageKey,
    },
    /// Nothing, and that is a complete answer: `perform` is given `ParamValue::NotGiven`, and the
    /// app is not asked to work anything out (0042 section 1).
    ///
    /// Not for a `Flag`, which is `false` then, nor for `Entries`, of which none given is all.
    Absent {
        /// What it means to leave it out, as [`Computed`](Self::Computed) describes its answer:
        /// "Encrypted files are left out."
        means: MessageKey,
    },
}

/// A value written in the definition itself: a default, or what an action
/// always passes.
///
/// It must be a value that the parameter or setting could take.
///
/// **No ruling fixes this shape** (0002 "Amendments", G3). There is one variant
/// per type that can have such a value; files, folders, items and secrets
/// cannot, since none is known when the app is compiled. The exception is all
/// the items there are, which means the same whatever they turn out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
pub enum ParamConstant {
    /// For a `Flag`.
    Flag(bool),
    /// For a `Choice`: one of its own.
    Choice(ChoiceId),
    /// For a `Number`, within its bounds.
    Number(i64),
    /// For a `Text`.
    Text(&'static str),
    /// For `Entries`: all of them, whatever the document turns out to hold.
    ///
    /// Not as the *default* of an operation that is `Destructive`: a script that forgot the
    /// parameter would destroy everything, and is never asked. An action may bind it there.
    Everything,
    /// For a `Directory` *setting* only: none has been chosen yet. Such a
    /// setting must have a default (0002 D6.2), and no folder is known to exist
    /// on every machine.
    NoDirectoryChosen,
}
