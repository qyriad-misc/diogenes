//! The join between the store and the application: the trait the app
//! implements, what crosses it, and what the app may read and cause while it is
//! called (0011; 0013).

use std::any::Any;
use std::fmt;
use std::fmt::Debug;
use std::path::{Path, PathBuf};

use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveOwnHeaders, ArchiveDocumentBackendState, ArchiveReadingChoice, ArchiveSessionFacts, BackendExclusion, BackendExclusionOrigin, BackendRuleScope,
};
use diogenes_job_model::JobEnd;
use diogenes_job_proto::ArchiveJobEnding;
use diogenes_ui_model::{
    ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, CellValueType, ChoiceId, CollectionId, ContentsDoubt, EmptyListCase, FactId, JobCircumstance, JobCircumstances, Observable, ObservableId, ObservableScope, ObservableSource, OperationId, OperationTarget, ParamBinding, ParamBindingEntry, ParamDeclaration, ParamId, PartId, Platform,
    QuestionId, Setting, SettingId,
};

use crate::collection::CollectionState;
use crate::job::{JobAccount, JobCommand, JobConflictPolicy, JobControl, JobId, JobPromptRoute, JobState, JobTotal, JobWirePath};
use crate::job_flow::JobBegun;
use crate::observable::{ObservableBits, position_of};
use crate::prompt::{OpenPrompt, ParamValueInShort};
use crate::{
    ChangeSet, CollectionArrangement, CollectionSelection, CollectionSnapshot, DocumentFileEvent, DocumentId, DocumentListing, DocumentLocation, DocumentOpening, DocumentPlaceKnown, DocumentReach, Effect, EntryId,
    FilterSpec, ObservableValue, OpenRequestNumber, OpenDisposition, OpenDispositionBecause, OpenDispositionCase, OpenResolution, OpenedDocument, ParamSecret,
    ParamValue, PhraseArguments, PromptId, PromptQuestion, RequestAttendance, RequestOrigin, SelectionRef, SelectionSummary, SettingHandleValue, SettingRefusalReason, SettingState, SettingValue, SortSpec,
    StoreDiagnostic, StoreJobEnding, StoreJobState, StoreLeftover, StorePlatformRequest, StoreState, StoredCellValue,
};

// ---- the trait ------------------------------------------------------------

/// The application as the store sees it: the half of `update` no library can
/// write (0011 D2). Each method is the behaviour of something the definition
/// declares and cannot contain.
///
/// Called only from inside [`update`](crate::update), on the store's thread,
/// inside its budget. The rules of `update` are the rules here: no I/O, no
/// toolkit, no threads, no clock. In one `update` there are any number of
/// `compute_param`, one `perform` for each thing that one call is about, any number of `notice` and
/// of `arrangement`, and exactly one `derive_observables`, last. That is one `perform` at the most,
/// but for an operation that is given files, which it is done to one by one (0044 section 3).
///
/// `Send` keeps a door open: moving the writer off the UI thread (0003 "Revisit
/// if"). No method has a default body, so that an app says what it does with
/// each.
pub trait StoreApplication: Any + Debug + Send {
    /// An operation's behaviour. Everything was gathered, any consequence
    /// accepted, every declared parameter is present with its declared type, or
    /// as [`NotGiven`](ParamValue::NotGiven) if it is declared `Absent` by default; one
    /// that is not offered on this platform does not exist and is not there.
    /// Begin with an exhaustive match on the app's own operation enum
    /// (0001 A4).
    ///
    /// Of an operation that is
    /// [`DocumentOrFiles`](diogenes_ui_model::OperationTarget::DocumentOrFiles) and is given files it
    /// is called for each of them, and answers for that one alone. What it refuses keeps none of the
    /// others from being done, and they may have been already.
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome;

    /// The behaviour of a `ParamDefault::Computed`. A heuristic: what it returns
    /// is a default that a person or a script can replace.
    ///
    /// The declaration's `described` tells them what it returns: whoever changes this changes that
    /// sentence in the same commit (0042 section 2). It is a value of the parameter's type, and never
    /// [`NotGiven`](ParamValue::NotGiven): that nothing is needed is declared, by `Absent`.
    ///
    /// # Errors
    ///
    /// When there is no sensible value; use
    /// [`NoComputedValue`](OperationRefusalReason::NoComputedValue).
    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal>;

    /// An input arrived whose generic part the library has already applied and
    /// whose meaning is the app's. Match without a wildcard: a variant the
    /// library adds should not compile until the app says what it does with it.
    ///
    /// The answer to [`OpenResolved`](StoreNotice::OpenResolved) is always an
    /// [`Item`](NoticeAnswer::Item). So is that to any other notice on which the app carries a
    /// request on: what it refuses then reaches whoever it concerns, and need not be kept or shown
    /// by the app (0030).
    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer;

    /// How the rows of a collection compare, whatever column it is sorted by (0045 section 6): what
    /// the person has set for all documents, as a rule. Pure, so read settings here and nothing that
    /// changes otherwise.
    ///
    /// Called when a document has opened, and for every open document after a setting has changed.
    /// Where the answer is another than it was, its rows are derived anew, and the old ones stay
    /// until those come.
    fn arrangement(&self, document: DocumentId, collection: CollectionId, view: StoreView<'_>) -> CollectionArrangement;

    /// Restates every observable the app derives, from current state: its own with
    /// [`set`](ObservableWriter::set), and each open document's in
    /// [`each_document`](ObservableWriter::each_document), of *all* of them, whatever the
    /// input was about. `&self`: derived and never stored, so no fact has two copies to
    /// keep in step.
    ///
    /// Called after every input, so it must be cheap. Do work over
    /// [`jobs`](StoreView::jobs) once and before the documents, not once for each: there is
    /// one for every document that is open, at the least (0025 item 2.6).
    fn derive_observables(&self, out: &mut ObservableWriter<'_>);
}

// ---- what crosses ---------------------------------------------------------

/// One call of an operation (0011 D3).
#[derive(Debug, Clone, Copy)]
pub struct OperationCall<'a> {
    /// Which operation.
    pub operation: OperationId,
    /// What it is done to.
    pub about: OperationThing<'a>,
    /// A value for every parameter offered on this platform.
    pub arguments: &'a OperationArguments,
    /// Who caused it. Pass it on to
    /// [`open_document`](StoreUpdateScope::open_document) as it is.
    pub origin: OperationOrigin,
}

/// The one thing that one call of the app is about (0044 section 1).
///
/// It follows the declared [`target`](diogenes_ui_model::OperationDeclaration::target): an operation
/// on the application is about that, in whichever window it was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationThing<'a> {
    /// The app.
    Application,
    /// Something that is open.
    Document {
        /// What.
        document: DocumentId,
        /// The path by which this request named it, if that is not the document's own: a link to it, say. What is
        /// put beside it, or named after it, goes by this one, and so does what a person is told (0066 section 5;
        /// 0068 section 1). `None`: it was meant by its window, or by its own path.
        named: Option<&'a Path>,
    },
    /// A file that is not open, by its whole path. If the file that was named is open, by whichever path, this is
    /// `Document`: the library looked. Nothing is known of it, not even that it is there.
    File(&'a Path),
}

impl OperationThing<'_> {
    /// The document, if it is one.
    pub const fn document(self) -> Option<DocumentId> {
        match self {
            Self::Document { document, .. } => Some(document),
            Self::Application | Self::File(_) => None,
        }
    }
}

impl OperationCall<'_> {
    /// Calls `each` once for every value of `param`, in order: what `perform` returns for an
    /// operation that is declared [`ForEach`](diogenes_ui_model::OperationAnswers::ForEach) `param`.
    ///
    /// If the reason why something cannot be done lies in the call, refuse the call before this. If
    /// it lies in one of the values, answer it for that one: the others are done all the same,
    /// whoever asks (0029 item 5).
    ///
    /// # Errors
    ///
    /// `BadArgument`, if the argument is not files. Then `each` was not called.
    pub fn for_each(&self, param: ParamId, each: impl FnMut(&Path) -> OperationItemOutcome) -> Result<OperationOutcome, OperationRefusal> {
        let items = self.arguments.files(param)?.iter().map(PathBuf::as_path).map(each).collect();
        Ok(OperationOutcome::ForEach(OperationItemOutcomes { param, items }))
    }
}

/// How a call of `perform` came about. Mirrors the two intents that lead there
/// (0013 C9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationOrigin {
    /// [`Intent::ActionInvoked`](crate::Intent::ActionInvoked): one of our own
    /// actions, wherever the platform put it.
    Invoked {
        /// Which.
        action: ActionId,
    },
    /// [`Intent::OperationRequested`](crate::Intent::OperationRequested), or a
    /// request being carried on from `OpenResolved`.
    Requested {
        /// Who asked.
        origin: RequestOrigin,
    },
}

impl OperationOrigin {
    /// Whether anyone is there to be asked.
    pub const fn attendance(self) -> RequestAttendance {
        match self {
            Self::Invoked { .. } => RequestAttendance::Attended,
            Self::Requested { origin } => origin.attendance(),
        }
    }

    /// How a job started for it puts its questions.
    pub const fn prompt_route(self) -> JobPromptRoute {
        self.attendance().prompt_route()
    }

    /// Whether a person has just done this, and would wonder if nothing came of it (0030 item 3).
    pub const fn is_a_gesture(self) -> bool {
        match self {
            Self::Invoked { .. } => true,
            Self::Requested { origin } => origin.is_a_gesture(),
        }
    }
}

/// The arguments of one call, by parameter (0011 D3).
///
/// The typed getters answer a wrong question with a refusal and never with a
/// panic: `call.arguments.directory(DESTINATION)?` is how an app reads one.
#[derive(Debug, Clone, PartialEq)]
pub struct OperationArguments {
    // 0011 calls this a newtype over the `Vec`. The refusals its getters return
    // name the operation, so it has to know which one.
    operation: OperationId,
    values: Vec<(ParamId, ParamValue)>,
}

macro_rules! typed_getters {
    ($( $(#[$meta:meta])* $name:ident -> $returned:ty { $pattern:pat => $value:expr, wants $wanted:literal } )+) => {
        $(
            $(#[$meta])*
            ///
            /// # Errors
            ///
            /// `BadArgument`, if there is no such argument or it is of another type.
            pub fn $name(&self, param: ParamId) -> Result<$returned, OperationRefusal> {
                match self.get(param) {
                    Some($pattern) => Ok($value),
                    found => Err(self.wrong_type(param, $wanted, found)),
                }
            }
        )+
    };
}

impl OperationArguments {
    /// These arguments of this operation. The store makes them for a call; an
    /// app's test makes them to compare with.
    pub const fn new(operation: OperationId, values: Vec<(ParamId, ParamValue)>) -> Self {
        Self { operation, values }
    }

    /// Whether the parameter has a value: `false` if it was left out and may be, by its default
    /// `Absent`. Ask this before a typed getter, all of which refuse what was not given but
    /// [`secret`](Self::secret).
    pub fn is_given(&self, param: ParamId) -> bool {
        self.get(param).is_some_and(|value| *value != ParamValue::NotGiven)
    }

    /// The value of a parameter, whatever its type.
    pub fn get(&self, param: ParamId) -> Option<&ParamValue> {
        self.values.iter().find(|(known, _)| *known == param).map(|(_, value)| value)
    }

    typed_getters! {
        /// Files that exist.
        files -> &[PathBuf] { ParamValue::Files(files) => files, wants "files" }
        /// A folder to put things in.
        directory -> &Path { ParamValue::Directory(directory) => directory, wants "a folder" }
        /// Where a new document goes.
        new_file -> &Path { ParamValue::NewFile(file) => file, wants "a place for a new file" }
        /// Selected entries. Refuses "all entries", which is no selection: an
        /// operation whose default can be that reads
        /// [`entries_or_all`](Self::entries_or_all).
        entries -> &SelectionRef { ParamValue::Entries(JobWorkEntries::Selected(selection)) => selection, wants "selected entries" }
        /// Selected entries, or all, as a job takes them. (0011 lists `entries`
        /// alone; "all" came with 0013 C12.)
        entries_or_all -> &JobWorkEntries { ParamValue::Entries(entries) => entries, wants "entries" }
        /// Yes or no.
        flag -> bool { ParamValue::Flag(flag) => *flag, wants "yes or no" }
        /// One of the declared choices.
        choice -> ChoiceId { ParamValue::Choice(choice) => *choice, wants "a choice" }
        /// A whole number, within the declared bounds.
        number -> i64 { ParamValue::Number(number) => *number, wants "a number" }
        /// Text.
        text -> &str { ParamValue::Text(text) => text, wants "text" }
    }

    /// A secret, or `None` if none was given.
    ///
    /// # Errors
    ///
    /// `BadArgument`, if there is no such argument or it is of another type.
    pub fn secret(&self, param: ParamId) -> Result<Option<&ParamSecret>, OperationRefusal> {
        match self.get(param) {
            Some(ParamValue::Secret(secret)) => Ok(Some(secret)),
            Some(ParamValue::NotGiven) => Ok(None),
            found => Err(self.wrong_type(param, "a secret", found)),
        }
    }

    fn wrong_type(&self, param: ParamId, wanted: &str, found: Option<&ParamValue>) -> OperationRefusal {
        let message = match found {
            Some(ParamValue::NotGiven) => format!("The parameter `{}` of `{}` was left out, and {wanted} is needed here.", param.0, self.operation.0),
            // The value's `Debug` never shows a secret.
            Some(value) => format!("The parameter `{}` of `{}` is {}, and {wanted} is needed.", param.0, self.operation.0, ParamValueInShort(value)),
            None => format!("`{}` was not given its parameter `{}`; {wanted} is needed.", self.operation.0, param.0),
        };
        OperationRefusal { operation: self.operation, reason: OperationRefusalReason::BadArgument { param }, message }
    }

    pub(crate) fn push(&mut self, param: ParamId, value: ParamValue) {
        self.values.push((param, value));
    }

    /// As if none of these had been given.
    pub(crate) fn take_back(&mut self, params: &[&ParamDeclaration]) {
        self.values.retain(|(id, _)| !params.iter().any(|param| param.id == *id));
    }

    /// The parameter that is given what is selected in something that is open.
    pub(crate) fn selected_somewhere(&self) -> Option<ParamId> {
        self.values.iter().find(|(_, value)| matches!(value, ParamValue::Entries(JobWorkEntries::Selected(_)))).map(|(param, _)| *param)
    }

    /// As the parameters are declared.
    pub(crate) fn put_in_order_of(&mut self, params: &[ParamDeclaration]) {
        self.values.sort_by_key(|(id, _)| params.iter().position(|param| param.id == *id));
    }
}

/// What came of `perform` (0011 D3; 0029 item 2). Of the form that the operation is declared to
/// [answer](diogenes_ui_model::OperationDeclaration::answers) in, or `Refused`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationOutcome {
    /// State changed in this call. A remote caller is answered now.
    Completed,
    /// The answer is this job's end. The library parks the reply; the app does
    /// not. For a verb that needs several jobs: the first (0011 Deferred 2).
    AwaitsJob(JobId),
    /// One answer for each thing it was to be done to, once the last job that any of them awaits
    /// has ended. Made by [`OperationCall::for_each`] and by nothing else.
    ForEach(OperationItemOutcomes),
    /// **Nothing was done**, and no item was looked at: the reason is in the call and not in one of
    /// the things it is about.
    Refused(OperationRefusal),
}

/// What came of each value of a parameter, in the order given (0029 item 2).
///
/// Its fields are private, so that there is always exactly one for each value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationItemOutcomes {
    param: ParamId,
    items: Vec<OperationItemOutcome>,
}

impl OperationItemOutcomes {
    /// The parameter whose values they are for.
    pub fn param(&self) -> ParamId {
        self.param
    }

    /// One for each value.
    pub fn items(&self) -> &[OperationItemOutcome] {
        &self.items
    }

    pub(crate) fn into_items(self) -> Vec<OperationItemOutcome> {
        self.items
    }
}

/// What came of one of the things that something was to be done to (0029 item 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationItemOutcome {
    /// As [`open_document`](StoreUpdateScope::open_document) resolved it.
    /// [`NotOpen`](OpenedDocument::NotOpen) if no document has to do with it, or it was closed again.
    pub document: OpenedDocument,
    /// What came of it.
    pub step: OperationItemStep,
}

/// What came of one item, as [`OperationOutcome`] says it of a call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationItemStep {
    /// Done, or it was so already. Not of something that is still being done: whoever waits would
    /// be told `Done` of what may then fail.
    Done,
    /// What comes of it is this job's end, whoever began the job.
    AwaitsJob(JobId),
    /// It was not done. The others were, or were refused for themselves.
    Refused(OperationRefusal),
}

/// What the application did about a [`StoreNotice`] (0030 item 1).
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum NoticeAnswer {
    /// It asked for nothing that could be refused.
    Nothing,
    /// It asked for something, and this came of it. Always the answer to
    /// [`OpenResolved`](StoreNotice::OpenResolved). Also to a
    /// [`QuestionChosen`](StoreNotice::QuestionChosen) or [`JobEnded`](StoreNotice::JobEnded) on
    /// which the app carries a request on; of that the store takes the refusal and nothing else.
    Item(OperationItemOutcome),
}

/// Why an operation was not done (0011 D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationRefusal {
    /// Which operation. Empty if what was refused is a request for something
    /// else, such as closing a document.
    pub operation: OperationId,
    /// Why, for a program.
    pub reason: OperationRefusalReason,
    /// What happened, to what, what can be done. English until the translation
    /// design (0002 Deferred 3).
    ///
    /// With `NotNow` and `NoComputedValue` it is written for whoever made the gesture, and may be
    /// shown to them: what is so, and what they can do now. It names no id, no parameter and no
    /// plan of ours, and need not name the archive, which is shown beside it (0030 item 5.2).
    pub message: String,
}

impl fmt::Display for OperationRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.operation.0 {
            "" => f.write_str(&self.message),
            operation => write!(f, "`{operation}` was refused: {}", self.message),
        }
    }
}

impl std::error::Error for OperationRefusal {}

/// Why an operation was not done, for a program to act on (0011 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationRefusalReason {
    /// The id names nothing the definition declares.
    Undeclared,
    /// Missing, unknown or mistyped.
    BadArgument {
        /// Which parameter.
        param: ParamId,
    },
    /// What it was to be done to is missing, or is nothing that it can be done to (0044 section 1).
    BadSubject,
    /// `compute_param` could not answer.
    NoComputedValue {
        /// For which parameter.
        param: ParamId,
    },
    /// The app's state does not allow it.
    NotNow,
    /// It is not known what was done: the app went away, or made a mistake, after it had begun. The
    /// first exception to "nothing was done" (0029 item 4.5).
    AnswerLost,
    /// A setting was not changed. Or it was, and could not be saved, which is the second exception:
    /// [`NotKept`](SettingRefusalReason::NotKept) (0045 section 2, rule 4). The refusal's
    /// `operation` is empty.
    Setting {
        /// Which.
        setting: SettingId,
        /// Why.
        because: SettingRefusalReason,
    },
}

/// What `compute_param` is asked (0011 D3).
#[derive(Debug, Clone, Copy)]
pub struct ComputedParamRequest<'a> {
    /// Of which operation.
    pub operation: OperationId,
    /// Which parameter.
    pub param: ParamId,
    /// What the operation is done to. Of several files it is asked about each, whose answers may
    /// differ. If a person is asked once for all of them, it is the first.
    pub about: OperationThing<'a>,
    /// Every value bound before this one.
    pub known: &'a OperationArguments,
    /// Who asked for the operation. If a person is asked for this parameter, the
    /// value seeds the dialog; otherwise it is used as it is.
    pub origin: OperationOrigin,
}

/// What the library tells the app after it has applied an input (0011 D3;
/// 0013 C10). Answered with a [`NoticeAnswer`].
#[derive(Debug, Clone, Copy)]
pub enum StoreNotice<'a> {
    /// One location of an [`Intent::OpenRequested`](crate::Intent::OpenRequested) was
    /// resolved. There is one of these for each, in the order they were given.
    /// Call the app's one function for opens here, with
    /// `OperationOrigin::Requested { origin }`; the open operation's `perform`
    /// arm calls the same one (0013 C10.3 says what it does with each
    /// resolution).
    OpenResolved {
        /// What was to be opened.
        location: &'a DocumentLocation,
        /// Who asked.
        origin: RequestOrigin,
        /// What it came to.
        resolution: OpenResolution,
    },
    /// The document is about to go. Its state can still be read.
    DocumentClosing {
        /// Which.
        document: DocumentId,
    },
    /// The platform noticed something about the document's file. A hint: verify
    /// it with a job (0006 D1.2). After `MovedTo` the location has already
    /// followed.
    DocumentFile {
        /// Which document.
        document: DocumentId,
        /// What.
        event: &'a DocumentFileEvent,
    },
    /// A job is over, and the store has recorded it. The app is told of nothing
    /// else a job says (0013 C13).
    JobEnded {
        /// Which.
        job: JobId,
        /// How, in full.
        end: &'a JobEnd,
        /// What was heard of its archive, typed. `None`: nothing, or it had none.
        archive: Option<&'a ArchiveJobEnding>,
    },
    /// A declared question was answered. Dismissing it arrives as its
    /// `if_dismissed`.
    QuestionChosen {
        /// Which prompt; what [`ask`](StoreUpdateScope::ask) returned.
        prompt: PromptId,
        /// Which question.
        question: QuestionId,
        /// The answer.
        choice: ChoiceId,
    },
}

impl StoreNotice<'_> {
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::OpenResolved { .. } => "OpenResolved",
            Self::DocumentClosing { .. } => "DocumentClosing",
            Self::DocumentFile { .. } => "DocumentFile",
            Self::JobEnded { .. } => "JobEnded",
            Self::QuestionChosen { .. } => "QuestionChosen",
        }
    }
}

// ---- what the app states to start a job -----------------------------------

/// A job, as the app states it (0013 C12).
#[derive(Debug, Clone, PartialEq)]
pub struct JobWork {
    /// Whose work this is, for showing: the declared operation whose `activity`
    /// phrase titles the job. Not necessarily the one that was requested.
    pub operation: OperationId,
    /// The open document it belongs to. `None`: extracting without opening a
    /// window.
    pub document: Option<DocumentId>,
    /// What it works on, by the path that the request named; the document's own if it named none. It is what the
    /// worker opens and what a person is told. In a plan's words this is `{worked_on}`. Which archive it *is* says
    /// `document` (0068 section 1).
    pub archive: DocumentLocation,
    /// What is to be done.
    pub kind: JobWorkKind,
    /// May it ask? Usually `call.origin.prompt_route()`.
    pub prompts: JobPromptRoute,
}

/// The verbs a job can be started for (0013 C12). Adding, deleting and testing
/// are added by the packages that implement them, mirroring the job engine's.
#[derive(Debug, Clone, PartialEq)]
pub enum JobWorkKind {
    /// Read the archive's entries into `JobWork::document`.
    List {
        /// What to do if the archive leads to more than one directory. The default refuses
        /// it, for everybody (0024 item 2.6).
        reading: ArchiveReadingChoice,
    },
    /// Write entries to a folder.
    Extract {
        /// Which.
        entries: JobWorkEntries,
        /// Where.
        destination: JobWirePath,
        /// What to do about a name that is taken.
        conflicts: JobConflictPolicy,
    },
}

/// Which entries a job is about (0013 C12).
#[derive(Debug, Clone, PartialEq)]
pub enum JobWorkEntries {
    /// Every one. Exists because an archive that was never listed has no
    /// snapshot to select from.
    All,
    /// These.
    Selected(SelectionRef),
}

/// A job as the executor gets it: what the app stated, and the id the store
/// gave it (0013 C12). The executor adds what it alone knows: the fingerprint,
/// the resolved entries, the backend.
#[derive(Debug, Clone, PartialEq)]
pub struct JobRequest {
    /// Its id, unique across running instances of the app.
    pub id: JobId,
    /// What it is to do.
    pub work: JobWork,
}

// ---- reading --------------------------------------------------------------

/// The store's state, read-only (0011 D5): what an application, an effect
/// executor and a realiser see.
///
/// Every method is O(1) or bounded by the user's gestures, and none hands out
/// entries. What is document-sized is reached through [`CollectionSnapshot`],
/// one entry at a time.
#[derive(Debug, Clone, Copy)]
pub struct StoreView<'a> {
    pub(crate) state: &'a StoreState,
}

impl<'a> StoreView<'a> {
    /// The definition the store runs.
    pub fn definition(&self) -> &'static AppDefinition {
        self.state.definition
    }

    /// Which of the four platforms this is: what `offered_on` is read against,
    /// and, through [`backend_rule_platform`](crate::backend::backend_rule_platform),
    /// what an executor chooses a backend for.
    pub fn platform(&self) -> Platform {
        self.state.platform
    }

    /// An observable's current value, where `document` is.
    ///
    /// `document` is the one the reader stands in: the one its window or tab shows, or the
    /// object a script holds. `None`: there is none. An observable of the app's is the same
    /// for each. One of a document's is its initial value (`false`, or absent) for `None`
    /// and for a document that is not open, so that it enables and shows nothing
    /// (0025 item 2).
    ///
    /// # Panics
    ///
    /// If the definition does not declare the observable, or declares it to be
    /// of another type than the handle says. Both are mistakes in the
    /// definition's own crate and show the first time the line runs; any value
    /// returned instead would be made up.
    pub fn get<T: ObservableValue>(&self, key: Observable<T>, document: Option<DocumentId>) -> T {
        let id = key.id();
        let position = position_of(self.state.definition, id)
            .unwrap_or_else(|| panic!("{key:?} is not declared; add it to `AppDefinition::observables`"));
        T::from_stored(self.state.observable(position, document)).unwrap_or_else(|| {
            panic!("{key:?} was read, and the observable `{}` is declared {:?}", id.0, self.state.definition.observables[position].value)
        })
    }

    /// Can this action be used here? The one answer, for the store's own check and for a
    /// realiser that shows it. `document` is as in [`get`](Self::get); an action that is
    /// [`InADocument`](ActionAvailability::InADocument) wants one that is open, and one that flips a
    /// setting wants one that can be changed. `false`
    /// too for an action that is not declared or not offered on this platform.
    pub fn is_available(&self, action: ActionId, document: Option<DocumentId>) -> bool {
        let Some(declared) = self.state.definition.actions.iter().find(|declared| declared.id == action) else { return false };
        declared.offered_on.contains(self.state.platform)
            && match declared.effect {
                ActionEffect::TogglesSetting(setting) => self.setting_state(setting.id()).is_some_and(SettingState::can_be_changed),
                _ => true,
            }
            && match declared.enabled {
                ActionAvailability::Always => true,
                ActionAvailability::InADocument => document.is_some_and(|document| self.state.documents.contains_key(&document)),
                ActionAvailability::When(enabled) => self.get(enabled, document),
            }
    }

    /// Whether what this action does here can be done to files that are not open: then those in
    /// [`ActionContext::locations`](crate::ActionContext::locations) are what it is done to.
    pub(crate) fn is_done_to_files(&self, action: ActionId) -> bool {
        self.performed_on_files(action).is_some()
    }

    fn performed_on_files(&self, action: ActionId) -> Option<(&'static ActionDeclaration, &'static [ParamBindingEntry])> {
        let declared = self.state.definition.actions.iter().find(|declared| declared.id == action)?;
        let ActionEffect::Performs { operation, bindings } = declared.effect else { return None };
        let operation = self.state.definition.operations.iter().find(|declared| declared.id == operation)?;
        matches!(operation.target, OperationTarget::DocumentOrFiles(_)).then_some((declared, bindings))
    }

    /// Can this action be used on files that the platform's shell hands over, whichever they are and
    /// whether or not they are open (0044 section 4)? The store's own check for an action that is
    /// invoked with [`locations`](crate::ActionContext::locations), and what tells a realiser to offer
    /// it in a file manager. `false` for one that does nothing to files.
    ///
    /// Not one that is about what is selected in a window. Nor is it for an observable of a document
    /// to say: nothing is known of files that nobody has looked at, and what is wrong with one of
    /// them is told of that one.
    pub fn is_available_for_files(&self, action: ActionId) -> bool {
        self.performed_on_files(action).is_some_and(|(declared, bindings)| {
            declared.offered_on.contains(self.state.platform)
                && !bindings.iter().any(|bound| bound.binding == ParamBinding::CurrentSelection)
                && match declared.enabled {
                    ActionAvailability::Always | ActionAvailability::InADocument => true,
                    ActionAvailability::When(enabled) => {
                        let position = position_of(self.state.definition, enabled.id());
                        let scope = position.map(|position| self.state.definition.observables[position].scope());
                        scope == Some(ObservableScope::OfADocument) || self.get(enabled, None)
                    }
                }
        })
    }

    /// What a setting is now: in force, whether or not the storage has it yet (0045). One that is
    /// declared and not offered on this platform is what it is declared to be.
    ///
    /// # Panics
    ///
    /// As [`get`](Self::get), and for the same reason: if the definition does not declare the
    /// setting, or declares it to be of another type than the handle says.
    pub fn setting<T: SettingHandleValue>(&self, key: Setting<T>) -> T {
        let declared = self.state.definition.settings.find(key.id()).unwrap_or_else(|| panic!("{key:?} is not declared; add it to `AppDefinition::settings`"));
        let value = match self.setting_state(key.id()) {
            Some(state) => T::from_setting(state.in_force()),
            None => T::from_setting(&SettingValue::of_constant(declared.default)),
        };
        value.unwrap_or_else(|| panic!("{key:?} was read, and the setting `{}` is declared {:?}", key.id().0, declared.value))
    }

    /// Everything there is to know of a setting: what is in force, whether that is remembered, and
    /// whether it can be changed. `None`: there is no such setting here.
    pub fn setting_state(&self, id: SettingId) -> Option<&'a SettingState> {
        self.state.settings.get(id)
    }

    /// The same of every setting that exists here, in the order declared.
    pub fn setting_states(&self) -> impl Iterator<Item = &'a SettingState> + use<'a> {
        self.state.settings.iter()
    }

    /// The open documents, oldest first.
    pub fn documents(&self) -> impl Iterator<Item = DocumentId> + use<'a> {
        self.state.documents.keys().copied()
    }

    /// The open document that was opened by exactly this path, if there is one: the synchronous read
    /// a platform's document funnel needs (0003 A13; 0006 D4). Asks the disk nothing.
    ///
    /// It does not answer "is this open already?": the same file may be open by another path, and a link that is
    /// open may lead elsewhere by now (0066). For that, ask for it to be opened.
    pub fn document_at(&self, location: &DocumentLocation) -> Option<DocumentId> {
        self.state.locations.at(location)
    }

    /// Where a document lives.
    pub fn location(&self, document: DocumentId) -> Option<&'a DocumentLocation> {
        self.state.documents.get(&document).map(|document| &document.location)
    }

    /// Where that is, as the system resolves it: what a job on the document is held to (0068 section 2). `None`: it
    /// is not open, or is inside another document and has no path of its own.
    pub fn place(&self, document: DocumentId) -> Option<&'a DocumentPlaceKnown> {
        self.state.documents.get(&document)?.place.as_ref()
    }

    /// Whether something that was asked for has not been begun yet, because it is still being found out where the
    /// files are, or the document that it is for (0066 section 3). It is over in
    /// [`place_patience`](crate::StoreTuning::place_patience), whatever the disk does.
    ///
    /// Until then a program without a window is not at its end, and has no reason to show an empty one.
    pub fn is_a_request_waiting(&self) -> bool {
        self.state.places.is_any_request_waiting()
    }

    /// How a document came to be asked for: with which others, beside which, and instead of
    /// which. `None`: it is not open. Constant while the document is open.
    pub fn opening(&self, document: DocumentId) -> Option<DocumentOpening> {
        self.state.documents.get(&document).map(|document| document.opening)
    }

    /// How much around the document's file we may use. `None`: the platform has
    /// not said, and grants whole folders as far as we know (0010 D7.3).
    pub fn reach(&self, document: DocumentId) -> Option<DocumentReach> {
        self.state.documents.get(&document)?.reach
    }

    /// What a collection shows. An empty one from the moment the document opens;
    /// `None` only for a document that is not open or a collection that is not
    /// declared.
    pub fn snapshot(&self, document: DocumentId, collection: CollectionId) -> Option<&'a CollectionSnapshot> {
        self.collection(document, collection).map(|state| &*state.snapshot)
    }

    /// The same snapshot, to keep: what an adapter's `shown` begins as.
    pub fn shared_snapshot(&self, document: DocumentId, collection: CollectionId) -> Option<std::sync::Arc<CollectionSnapshot>> {
        self.collection(document, collection).map(|state| std::sync::Arc::clone(&state.snapshot))
    }

    /// The selection, to give to an action or a job. O(1).
    pub fn selection(&self, document: DocumentId, collection: CollectionId) -> Option<SelectionRef> {
        self.collection(document, collection).map(CollectionState::selected)
    }

    /// How much is selected; nothing, for a collection that is not there.
    pub fn selection_summary(&self, document: DocumentId, collection: CollectionId) -> SelectionSummary {
        self.collection(document, collection).map_or_else(SelectionSummary::default, |state| state.selection.summary)
    }

    /// The selection as an adapter needs it: which rows of the installed
    /// snapshot. Answers "is this row selected?".
    pub fn collection_selection(&self, document: DocumentId, collection: CollectionId) -> Option<&'a CollectionSelection> {
        self.collection(document, collection).map(|state| &state.selection)
    }

    /// The order the user last asked for, which a header's arrow shows at once.
    /// The snapshot follows.
    pub fn sort_requested(&self, document: DocumentId, collection: CollectionId) -> Option<&'a SortSpec> {
        self.collection(document, collection).map(|state| &state.sort)
    }

    /// The filter the user last asked for. The snapshot follows. It becomes empty by itself when somebody goes out of a search
    /// ([`LocationRequested`](crate::Intent::LocationRequested)): the entry that it was typed in is then to be closed.
    pub fn filter_requested(&self, document: DocumentId, collection: CollectionId) -> Option<&'a FilterSpec> {
        self.collection(document, collection).map(|state| &state.filter)
    }

    /// Whether what is shown is what was found for the text that is typed, and not yet for an earlier one: the filter that is
    /// [requested](Self::filter_requested) is the snapshot's. Whoever acts on what a search found asks this first.
    pub fn shows_what_was_asked_for(&self, document: DocumentId, collection: CollectionId) -> bool {
        self.collection(document, collection).is_some_and(|state| state.filter == *state.snapshot.filter())
    }

    /// Is this folder opened up, in an outline?
    pub fn is_expanded(&self, document: DocumentId, collection: CollectionId, entry: EntryId) -> bool {
        self.collection(document, collection).is_some_and(|state| state.expanded.contains(&entry))
    }

    /// Every folder the user has opened up, for an adapter whose toolkit has
    /// lost them (0003 D6.7). Bounded by gestures. One that a filter hides at
    /// the moment is here too.
    pub fn expanded(&self, document: DocumentId, collection: CollectionId) -> impl Iterator<Item = EntryId> + use<'a> {
        self.collection(document, collection).into_iter().flat_map(|state| state.expanded.iter().copied())
    }

    /// The folder that a view showing one at a time is in; `None` is the root
    /// (0002 D5.6). A filter does not move it: if it hides the folder, nothing is in it here
    /// ([`child_count`](CollectionSnapshot::child_count) is 0), and what is in it comes back with the next
    /// letter. [`folder_of`](CollectionSnapshot::folder_of) leads from it to the root, hidden or not.
    pub fn current_folder(&self, document: DocumentId, collection: CollectionId) -> Option<EntryId> {
        self.collection(document, collection)?.folder
    }

    /// How far the reading of the document's contents has come, and if it failed, why (0020
    /// item 1). `None`: the document is not open, or nothing has asked for a listing yet.
    pub fn listing(&self, document: DocumentId) -> Option<DocumentListing<'a>> {
        let archive = &self.state.documents.get(&document)?.archive;
        // Its job has ended, for whoever looks, as soon as there is a seal.
        let job = archive.listing?;
        Some(match &self.job(job)?.ending {
            None => DocumentListing::Underway { job },
            Some(StoreJobEnding::Completed { .. }) => DocumentListing::Complete,
            Some(StoreJobEnding::Cancelled { .. }) => DocumentListing::Stopped,
            Some(StoreJobEnding::Failed(failure)) => DocumentListing::Failed { job, failure, nothing_listed: archive.entries_of.is_none() },
        })
    }

    /// Whether there is a list of what the document holds, or one may still come: what searches it, sorts it and chooses its columns can be
    /// used. `false` only if reading it has failed before anything was known of it, and if it is not open. Of one that turned out to
    /// hold nothing there is a list, and so there is of one whose reading somebody stopped.
    pub fn has_a_list(&self, document: DocumentId) -> bool {
        self.state.documents.contains_key(&document) && !matches!(self.listing(document), Some(DocumentListing::Failed { nothing_listed: true, .. }))
    }

    /// Whether every entry of the last complete listing is in the snapshot's table, whatever a filter leaves of
    /// them. A listing is [`Complete`](DocumentListing::Complete) when its job has *sent* everything, and the
    /// last rows come a moment later: ask this before you say how much is in an archive. Whether it is empty is
    /// [`empty_list_case`](Self::empty_list_case)'s to say.
    pub fn has_every_row(&self, document: DocumentId) -> bool {
        let of_document = self.state.documents.get(&document).zip(self.state.definition.collections.first());
        of_document.is_some_and(|(state, declared)| {
            let table = state.collections.get(&declared.id).map(|shown| shown.snapshot.table());
            state.archive.seal.as_ref().zip(table).is_some_and(|(seal, table)| {
                let listed = table.listed();
                // Of a listing that found nothing, nothing need have come.
                (seal.entries == 0 && listed.entries == 0) || (listed.listing == state.archive.listing && listed.entries >= seal.entries)
            })
        })
    }

    /// Why there is nothing to see in a list of the document's entries (0054 section 3). `None`: there are rows, or nobody can say yet
    /// that there will be none. Ask it in every turn, for that no more will come changes no row.
    ///
    /// `shown` is the snapshot that the view has installed, and `folder` the one that is open in it: `None` at the top, and in a tree.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub fn empty_list_case(&self, document: DocumentId, shown: &CollectionSnapshot, folder: Option<EntryId>) -> Option<EmptyListCase> {
        if shown.child_count(shown.parent_shown(folder)) > 0 {
            return None;
        }
        let is_searched = shown.filter().narrows();
        match self.listing(document) {
            Some(DocumentListing::Complete) if self.has_every_row(document) => Some(match (is_searched, folder) {
                (true, _) => EmptyListCase::NothingFound,
                (false, Some(_)) => EmptyListCase::FolderIsEmpty,
                (false, None) => EmptyListCase::DocumentIsEmpty,
            }),
            Some(DocumentListing::Complete | DocumentListing::Underway { .. }) => None,
            Some(DocumentListing::Stopped | DocumentListing::Failed { .. }) => Some(if is_searched { EmptyListCase::NothingFoundInWhatWasRead } else { EmptyListCase::NotAllWasRead }),
            // The app has its rows from elsewhere, and only it knows whether they are all.
            None => is_searched.then_some(EmptyListCase::NothingFound),
        }
    }

    /// Whether this job read a document's contents and another has been started to read them
    /// since. What it came to, a failure above all, is then no longer so.
    pub fn is_overtaken_listing(&self, job: JobId) -> bool {
        let lists = self.state.jobs.get(&job).and_then(|record| record.lists_for());
        lists.and_then(|document| self.state.documents.get(&document)).is_some_and(|document| document.archive.listing != Some(job))
    }

    /// What the last listing observed about the archive (0003 A14). `None` until
    /// its backend is known. What is true of all entries may be missing until the listing is
    /// [`Complete`](DocumentListing::Complete), and is there from then on (0037 item 7).
    pub fn session_facts(&self, document: DocumentId) -> Option<&'a ArchiveSessionFacts> {
        self.state.documents.get(&document)?.archive.facts.as_deref()
    }

    /// The facts that a part shows, in no particular order, as they were worked out last (0025 item 5). `None`:
    /// nobody [watches](crate::Intent::FactsWatched) it, nothing has been answered yet, or it is about the
    /// selection and nothing is selected. A fact that is not among them is absent: do not show it.
    ///
    /// While others are being worked out these stay. How many entries are selected needs no fact:
    /// [`selection_summary`](Self::selection_summary) has it at once.
    pub fn facts(&self, document: DocumentId, part: PartId) -> Option<&'a [(FactId, StoredCellValue)]> {
        self.state.documents.get(&document)?.facts.facts(part)
    }

    /// How far the entries' own headers have been compared with the archive's index, and what
    /// came of it (0037 item 4). `None` until the listing's backend is known. It goes on after the
    /// listing is [`Complete`](DocumentListing::Complete). What its counts say is about the
    /// entries compared so far, and about all of them only where its end says so.
    pub fn own_headers(&self, document: DocumentId) -> Option<&'a ArchiveOwnHeaders> {
        self.state.documents.get(&document)?.archive.own_headers.as_ref()
    }

    /// Whether another program may show other files than are shown here, and why (0024 item 3;
    /// 0031 item 3.2): what the scene's
    /// [`ContentsInDoubtPart`](diogenes_ui_model::ContentsInDoubtPart) waits for. Compare it in
    /// every turn, as [`listing`](Self::listing).
    ///
    /// `None` while nothing is known, and where nothing was listed, because it failed or somebody
    /// stopped it: that there may be other contents is said over contents. It can become `Some`
    /// while the entries are shown already, when one's own header is found to have another name,
    /// and then stays for that listing (0037 item 4.2).
    ///
    /// If both reasons hold it is the first, which was seen in the archive; the other is only
    /// somebody's judgement of it. Otherwise `Some` exactly if one of the two methods
    /// `others_may_show_different_files` says so, of [the facts](ArchiveSessionFacts) or of
    /// [the own headers](ArchiveOwnHeaders), or a later job on these entries found the same.
    pub fn contents_doubt(&self, document: DocumentId) -> Option<ContentsDoubt> {
        let archive = &self.state.documents.get(&document)?.archive;
        let nothing_listed = archive.entries_of.is_none();
        if nothing_listed && matches!(self.listing(document), Some(DocumentListing::Failed { .. } | DocumentListing::Stopped)) {
            return None;
        }
        if archive.is_told_otherwise {
            return Some(ContentsDoubt::DescribedInMoreThanOneWay);
        }
        let mut because = self.session_facts(document)?.anomalies.iter().filter_map(|anomaly| match anomaly {
            ArchiveAnomaly::Disputed(_) | ArchiveAnomaly::EndRecordWrong { .. } => Some(ContentsDoubt::DescribedInMoreThanOneWay),
            ArchiveAnomaly::OpenedLeniently { .. } => Some(ContentsDoubt::OpenedThoughDamaged),
            ArchiveAnomaly::DuplicateNames { .. }
            | ArchiveAnomaly::PrependedData { .. }
            | ArchiveAnomaly::TrailingData { .. }
            | ArchiveAnomaly::EntriesShareData { .. } => None,
        });
        let first = because.next()?;
        Some(because.find(|doubt| *doubt == ContentsDoubt::DescribedInMoreThanOneWay).unwrap_or(first))
    }

    /// What `choose_backend` needs to pin a job to the listing its entries are
    /// from (0014 item 5). `None` while the archive has not been listed to the
    /// end: no job can then address its entries, though `All` still can be asked
    /// for. O(1) in the size of the archive.
    pub fn archive_state(&self, document: DocumentId) -> Option<ArchiveDocumentBackendState> {
        let archive = &self.state.documents.get(&document)?.archive;
        Some(ArchiveDocumentBackendState {
            seal: archive.seal.clone()?,
            facts: archive.facts.as_deref()?.clone(),
            resolution: archive.resolution.clone()?,
        })
    }

    /// Which backends this document's archive must not be read by, and why: a worker has died of
    /// each while it listed it. For an executor to add to the exclusions it has, for every job of
    /// this document (0007 D4.6). Without that the next worker dies as the last one did, and the
    /// listing is given up.
    pub fn deadly_backends(&self, document: DocumentId) -> impl Iterator<Item = BackendExclusion> + use<'a> {
        let deadly = self.state.documents.get(&document).into_iter().flat_map(|document| &document.archive.deadly);
        deadly.map(|candidate| BackendExclusion {
            candidate: candidate.clone(),
            scope: BackendRuleScope::default(),
            because: "it stopped unexpectedly while it read this archive".to_owned(),
            origin: BackendExclusionOrigin::HealthLedger,
        })
    }

    /// A job, running or ended. `None` too for one that ended a while ago, and has been forgotten.
    pub fn job(&self, job: JobId) -> Option<&'a StoreJobState> {
        self.state.jobs.get(&job).map(|record| &record.view)
    }

    /// What did not come out as asked of a job that has run to its end: which, and why or where it is
    /// (0033 section 1). `None` if there is nothing to name, or if the names had to go for those of later
    /// jobs ([`StoreTuning::job_accounts_kept_bytes`](crate::StoreTuning::job_accounts_kept_bytes)): then
    /// there is no "Details". How many there were is in the job's [`ending`](StoreJobState::ending) in any
    /// case. While the application hears of the end, the names are in what it is told and not here yet.
    pub fn job_account(&self, job: JobId) -> Option<&'a JobAccount> {
        self.state.account_of(job)
    }

    /// What earlier runs of the app have left behind and a person can do something about, until they put
    /// it away: in the order in which it was found. It belongs to no window, and is no reason to open one or
    /// to keep the process (0033 section 6).
    pub fn leftovers(&self) -> &'a [StoreLeftover] {
        &self.state.leftovers
    }

    /// Whether a host still has it: it runs, or it is a listing that has ended for everybody and
    /// compares what the archive says twice. For whoever passes commands on to a host, and for
    /// nobody who shows jobs.
    pub fn is_at_work(&self, job: JobId) -> bool {
        self.state.jobs.get(&job).is_some_and(|record| record.is_at_work())
    }

    /// The jobs, oldest first: all that run, and of the ended ones the latest listing of each open
    /// document and the last [`ended_jobs_kept`](crate::StoreTuning::ended_jobs_kept). How a job
    /// ended is here for at least one turn.
    pub fn jobs(&self) -> impl Iterator<Item = (JobId, &'a StoreJobState)> + use<'a> {
        self.state.jobs.iter().map(|(id, record)| (*id, &record.view))
    }

    /// Those that have not ended and that closing windows does not stop, oldest first. **The only
    /// list for which a realiser may keep the process alive or hold up a logout** (0027 item 1):
    /// among [`jobs`](Self::jobs) there may be a listing of a dead network drive, which never ends.
    pub fn jobs_that_outlive_windows(&self) -> impl Iterator<Item = (JobId, &'a StoreJobState)> + use<'a> {
        self.state.jobs_for_the_person.iter().filter_map(|job| Some((*job, &self.state.jobs.get(job)?.view)))
    }

    /// Whether somebody is to hear how this job went, even if nobody looks at what it is about any more: by whom its operation serves, and if it
    /// was about no document, always (0027 item 1.3). Of a job that has ended too, for as long as it is among [`jobs`](Self::jobs).
    pub fn serves_the_person(&self, job: JobId) -> bool {
        self.state.jobs.get(&job).is_some_and(|record| record.serves == diogenes_ui_model::OperationJobServes::ThePerson)
    }

    /// The questions to put to a person, oldest first. Not those that were
    /// [set aside](crate::Intent::JobQuestionSetAside): a realiser takes the dialog down as it does
    /// for any that has gone, and puts it again when it is back, under the same `PromptId`. So
    /// whether a job waits is [`is_waiting_for_an_answer`](Self::is_waiting_for_an_answer), and not
    /// whether it has one here.
    pub fn prompts(&self) -> impl Iterator<Item = (PromptId, &'a PromptQuestion)> + use<'a> {
        self.state.prompts.iter().filter(|(_, open)| !open.is_set_aside).map(|(id, open)| (id, &open.question))
    }

    /// A question of this job is open, set aside or not. What "Waiting for an answer" goes by. The
    /// job may well be at work meanwhile.
    pub fn is_waiting_for_an_answer(&self, job: JobId) -> bool {
        self.state.jobs.get(&job).is_some_and(|record| !record.asks.is_empty())
    }

    /// What is true of a job that has not ended, of the things that its line may tell or a button goes by (0054 section 2).
    /// `None`: there is no such job, or it has ended. Compare it in every turn, as the job itself.
    ///
    /// Nothing is ranked here: several can hold at once, and which of them a person reads is the plan's to say
    /// (`PlanJobLineOrder::told`). What was asked of the job last counts, and not what it has got round to.
    #[deny(clippy::wildcard_enum_match_arm)]
    pub fn job_circumstances(&self, job: JobId) -> Option<JobCircumstances> {
        let shown = self.job(job).filter(|shown| shown.ending.is_none())?;
        // Whoever adds a state says here what it means.
        let by_its_state = match &shown.state {
            JobState::Queued { .. } => Some(JobCircumstance::Queued),
            JobState::Paused { .. } => Some(JobCircumstance::StandsStill),
            JobState::Stalled { .. } => Some(JobCircumstance::Stalled),
            JobState::Cancelling => Some(JobCircumstance::ToldToStop),
            JobState::CleaningUp => Some(JobCircumstance::CleaningUp),
            // The store's own list of open questions is what counts, for a job can ask and be at work.
            JobState::AwaitingDecision { .. } => None,
            // At work.
            JobState::Planning | JobState::Running | JobState::Committing => None,
        };
        let progress = shown.progress.as_ref();
        let holds = |circumstance| match circumstance {
            JobCircumstance::CleaningUp | JobCircumstance::Queued | JobCircumstance::Stalled => by_its_state == Some(circumstance),
            JobCircumstance::ToldToStop => by_its_state == Some(circumstance) || shown.control_pending == Some(JobControl::Cancel),
            JobCircumstance::StandsStill => match shown.control_pending {
                Some(JobControl::Pause) => true,
                Some(JobControl::Resume) => false,
                Some(JobControl::Cancel) | None => by_its_state == Some(circumstance),
            },
            JobCircumstance::AsksSomething => self.is_waiting_for_an_answer(job),
            JobCircumstance::MakesFolders => progress.is_some_and(|progress| progress.folders_being_made().is_some()),
            // Of empty files alone there is no amount: "0 bytes of 0 bytes" tells nobody anything.
            JobCircumstance::HasAmounts => progress.is_some_and(|progress| progress.bytes.total != JobTotal::Known(0)),
        };
        Some(JobCircumstance::ALL.iter().copied().filter(|circumstance| holds(*circumstance)).collect())
    }

    /// What the button "Answer…" in the job's row goes by, which dispatches
    /// [`Intent::JobQuestionsBroughtBack`](crate::Intent::JobQuestionsBroughtBack).
    pub fn has_questions_set_aside(&self, job: JobId) -> bool {
        let asks = self.state.jobs.get(&job).into_iter().flat_map(|record| record.asks.values());
        asks.filter_map(|prompt| self.state.prompts.get(*prompt)).any(|open| open.is_set_aside)
    }

    /// Which open document a prompt is about, and so whose window asks it. `None` for a job's
    /// question whose document has closed: that window is gone and the question stands, so it
    /// is asked in a window without a parent (0027 item 4.5). It can become `None` while the
    /// question is on the screen; put it again then.
    pub fn prompt_document(&self, prompt: PromptId) -> Option<DocumentId> {
        self.state.prompts.get(prompt)?.about
    }

    fn collection(&self, document: DocumentId, collection: CollectionId) -> Option<&'a CollectionState> {
        self.state.documents.get(&document)?.collections.get(&collection)
    }
}

// ---- causing --------------------------------------------------------------

/// What the application may cause (0011 D5). It can start a generic transition;
/// it cannot skip one.
///
/// There is no public constructor: a scope exists only inside
/// [`update`](crate::update), so nothing here can be called at another time. No
/// method calls the application back, and none is O(document).
#[derive(Debug)]
pub struct StoreUpdateScope<'a> {
    state: &'a mut StoreState,
    effects: &'a mut Vec<Effect>,
    /// Of the input being served (0013 C9.3).
    attendance: RequestAttendance,
    /// Likewise (0021 item 3.3).
    asked: OpenAsked,
}

/// What the store knows of the request it is serving, for the documents it may open.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OpenAsked {
    pub request: OpenRequestNumber,
    pub beside: Option<DocumentId>,
    /// In whose window the person did what is being served, or did what led to it. What is refused
    /// is said there (0030 item 2.3).
    pub made_in: Option<DocumentId>,
    /// Whether a person will wonder if nothing comes of it (0030 item 3). A job that is started for it
    /// keeps this, for what is refused when it ends.
    pub follows_from_a_gesture: bool,
}

impl<'a> StoreUpdateScope<'a> {
    pub(crate) fn new(state: &'a mut StoreState, effects: &'a mut Vec<Effect>, attendance: RequestAttendance, asked: OpenAsked) -> Self {
        Self { state, effects, attendance, asked }
    }
}

impl StoreUpdateScope<'_> {
    /// The store as it is now, what this scope has already caused included.
    pub fn view(&self) -> StoreView<'_> {
        self.state.view()
    }

    /// Starts a job: gives it an id, records its [`StoreJobState`], and has the
    /// executor start it. Its end arrives as [`StoreNotice::JobEnded`].
    ///
    /// If nobody attends the request being served, the job may not ask either,
    /// whatever `work` says, and a diagnostic records the correction. The other
    /// way round nothing is changed: an app may choose silence (0013 C9.3).
    ///
    /// If its operation serves [`TheDocument`](diogenes_ui_model::OperationJobServes::TheDocument)
    /// and `work.document` has closed, nobody wants what it makes: it is cancelled at once, with a
    /// diagnostic, and ends as any other does.
    pub fn start_job(&mut self, work: JobWork) -> JobId {
        let OpenAsked { made_in, follows_from_a_gesture, .. } = self.asked;
        // Whether somebody waits for it is known when the application has answered.
        let begun = JobBegun { attendance: self.attendance, made_in, follows_from_a_gesture, for_a_caller: false };
        self.state.start_job(work, begun, self.effects)
    }

    /// Tells a job something. Pause, resume and cancel follow the same rules as
    /// a person's (0012 C8), so asking twice is asking once.
    pub fn command_job(&mut self, job: JobId, command: JobCommand) {
        self.effects.extend(self.state.command_job(job, command));
    }

    /// Asks for the document at `location`: the one function that admits an open
    /// (0012 C7.4; 0013 C10), and the only one that consults the
    /// [`OpenDispositionPolicy`](crate::OpenDispositionPolicy).
    ///
    /// `origin` is `call.origin`, passed through and never translated. `asked`
    /// is what the request itself says is wanted, and is `None` if it does not.
    ///
    /// It is open already if a document is at the same place, by whichever path (0066 section 1). The store has
    /// found that out before it called the app, for what the request named. A file that the app has from
    /// elsewhere is compared by its path as it is given here.
    ///
    /// If it is open already and is to be browsed, the platform is asked to bring
    /// it forward ([`BringForward`](StorePlatformRequest::BringForward)).
    /// Creates a document only for `Browse`. It has no listing: start a `List`
    /// job for a [`Created`](OpenedDocument::Created) one, and for no other.
    ///
    /// The store itself records what the document was asked for with and beside
    /// ([`DocumentOpening`]). If that one could not be read at all, the store gives it up
    /// when the input has been served (0021 item 3.4).
    pub fn open_document(&mut self, location: DocumentLocation, origin: OperationOrigin, asked: Option<OpenDisposition>) -> OpenResolution {
        let open = self.state.document_for(&location);
        let choice = self.state.open_disposition_policy().choose(OpenDispositionCase { origin, asked, already_open: open.is_some() });
        if choice.because == OpenDispositionBecause::NobodyToAsk {
            self.state.diagnostics.write(StoreDiagnostic::NobodyToAsk { location: location.clone() });
        }

        if let (Some(document), OpenDisposition::Browse) = (open, choice.disposition) {
            self.state.outbox.platform_requests.push(StorePlatformRequest::BringForward { document });
        }
        let document = match (open, choice.disposition) {
            (Some(document), _) => OpenedDocument::AlreadyOpen(document),
            (None, OpenDisposition::Browse) => match location {
                DocumentLocation::Nested { outer, .. } if !self.state.documents.contains_key(&outer) => {
                    self.state.diagnostics.write(StoreDiagnostic::OuterDocumentClosed { outer });
                    OpenedDocument::NotOpen
                }
                location if self.state.is_ending() => {
                    self.state.diagnostics.write(StoreDiagnostic::NotOpenedWhileQuitting { location });
                    OpenedDocument::NotOpen
                }
                location => OpenedDocument::Created(self.state.create_document(location, self.asked, self.effects)),
            },
            (None, OpenDisposition::ExtractBeside | OpenDisposition::ExtractSmart | OpenDisposition::Ask) => OpenedDocument::NotOpen,
        };
        OpenResolution { disposition: choice.disposition, document }
    }

    /// Closes a document: its state goes, and with it the questions about it and the jobs that
    /// serve only whoever looks at it. Those that serve the person go on, and so do their
    /// questions (0027 item 2). The app is not told of what it did itself, so no
    /// [`DocumentClosing`](StoreNotice::DocumentClosing) follows.
    pub fn close_document(&mut self, document: DocumentId) {
        if !self.state.drop_document(document, self.effects) {
            self.state.diagnostics.write(StoreDiagnostic::UnknownDocument { input: "StoreUpdateScope::close_document", document });
        }
    }

    /// Asks a declared question, in the window of the document it is about. The
    /// answer arrives as [`StoreNotice::QuestionChosen`]. If the definition does
    /// not declare it nobody is asked, and a diagnostic says so. About a document that has closed it
    /// is asked in no document's window, as a job's question is then.
    ///
    /// If nobody attends the request being served, nobody is asked either: the answer is the
    /// question's `if_dismissed`, and arrives in this same `update` (0002 D2.3).
    pub fn ask(&mut self, question: QuestionId, arguments: PhraseArguments, about: Option<DocumentId>) -> PromptId {
        let prompt = self.state.next_prompt_id();
        let is_declared = self.state.definition.questions.iter().any(|declared| declared.id == question);
        if is_declared && self.attendance == RequestAttendance::Unattended {
            self.state.diagnostics.write(StoreDiagnostic::QuestionNobodyAttends { question });
            self.state.asked_of_nobody.push((prompt, question));
        } else if is_declared {
            let question = PromptQuestion::Declared { question, arguments };
            // One that has closed has no window, and could take no question with it any more.
            let about = about.filter(|document| self.state.documents.contains_key(document));
            self.state.prompts.insert(prompt, OpenPrompt { question, about, invocation: None, is_set_aside: false });
        } else {
            self.state.diagnostics.write(StoreDiagnostic::UndeclaredQuestion { question });
        }
        prompt
    }

    /// Takes a question back that no longer needs an answer. Does nothing if it
    /// has been answered.
    pub fn withdraw(&mut self, prompt: PromptId) {
        self.state.prompts.remove(prompt);
        self.state.asked_of_nobody.retain(|(asked, _)| *asked != prompt);
    }
}

/// Where the application restates its observables (0011 D5; 0025 item 2). One handle that
/// reads and writes, so that what it reads is the state being written.
#[derive(Debug)]
pub struct ObservableWriter<'a> {
    state: &'a mut StoreState,
    changed: &'a mut ChangeSet,
    cursor: DeclaredCursor,
    went_through_documents: bool,
}

impl<'a> ObservableWriter<'a> {
    pub(crate) fn new(state: &'a mut StoreState, changed: &'a mut ChangeSet) -> Self {
        Self { state, changed, cursor: DeclaredCursor::default(), went_through_documents: false }
    }

    pub(crate) fn went_through_documents(&self) -> bool {
        self.went_through_documents
    }
}

impl ObservableWriter<'_> {
    /// The store as it is now.
    pub fn view(&self) -> StoreView<'_> {
        self.state.view()
    }

    /// Says what an observable [of the app's](ObservableScope::OfTheApp) is. It counts as
    /// changed only if that differs from what it was.
    ///
    /// Refused, with a diagnostic, for one that is not declared, is of another
    /// type, is a document's, or is toggled by the user, whose value is the library's to
    /// keep (0011 D5.3). An observable that is not set keeps its value: set them all,
    /// every time.
    pub fn set<T: ObservableValue>(&mut self, key: Observable<T>, value: T) {
        let value = value.into_stored();
        match self.cursor.position_to_write(self.state.definition, key.id(), &value, ObservableScope::OfTheApp) {
            Ok(position) => self.state.store_observable(position, value, self.changed),
            Err(because) => self.state.diagnostics.write(StoreDiagnostic::ObservableNotWritten { observable: key.id(), because }),
        }
    }

    /// Calls `derive` for every open document, oldest first, to say what each of that
    /// document's observables is.
    ///
    /// For all of them, on every input: it is not told what the input was about, because a
    /// value that was left alone would be a second copy to keep in step
    /// (0025 "Why all documents, every time").
    pub fn each_document(&mut self, mut derive: impl FnMut(&mut DocumentObservableWriter<'_>)) {
        self.went_through_documents = true;
        let documents: Vec<DocumentId> = self.state.documents.keys().copied().collect();
        let mut changed = ObservableBits::none(self.state.definition);
        for document in documents {
            derive(&mut DocumentObservableWriter { state: self.state, document, changed: &mut changed, cursor: &mut self.cursor });
            if !changed.is_empty() {
                self.changed.insert_of(document, &changed);
                changed.clear();
            }
        }
    }
}

/// Where the application restates the observables of one document (0025 item 2).
#[derive(Debug)]
pub struct DocumentObservableWriter<'a> {
    state: &'a mut StoreState,
    document: DocumentId,
    changed: &'a mut ObservableBits,
    cursor: &'a mut DeclaredCursor,
}

impl DocumentObservableWriter<'_> {
    /// The document whose observables these are.
    pub fn document(&self) -> DocumentId {
        self.document
    }

    /// The whole store as it is now: what is true of one document may follow from another,
    /// as of an archive and one opened from inside it.
    pub fn view(&self) -> StoreView<'_> {
        self.state.view()
    }

    /// Says what an observable [of a document's](ObservableScope::OfADocument) is, of this
    /// one. Refused as [`ObservableWriter::set`] is, and for one of the app's.
    pub fn set<T: ObservableValue>(&mut self, key: Observable<T>, value: T) {
        let value = value.into_stored();
        match self.cursor.position_to_write(self.state.definition, key.id(), &value, ObservableScope::OfADocument) {
            Ok(position) => {
                // It is open: `each_document` only goes through those that are, and nothing
                // closes one meanwhile.
                if let Some(held) = self.state.documents.get_mut(&self.document).map(|document| &mut document.observables[position])
                    && *held != value
                {
                    *held = value;
                    self.changed.insert(position);
                }
            }
            Err(because) => self.state.diagnostics.write(StoreDiagnostic::ObservableNotWritten { observable: key.id(), because }),
        }
    }
}

/// Finds declared observables for whoever writes them all in the order declared: it looks
/// first after the one written last (0025 item 2.5). Without it, a hundred open documents
/// cost about twice as much.
#[derive(Debug, Default)]
struct DeclaredCursor {
    next: usize,
}

impl DeclaredCursor {
    /// Where the observable stands, if a value like this one can be written to it as one of
    /// `scope`.
    fn position_to_write(
        &mut self,
        definition: &AppDefinition,
        id: ObservableId,
        value: &StoredCellValue,
        scope: ObservableScope,
    ) -> Result<usize, &'static str> {
        let table = definition.observables;
        let position = (self.next..table.len()).chain(0..self.next).find(|position| table[*position].id == id);
        let position = position.ok_or("the definition does not declare it; add it to `AppDefinition::observables`")?;
        self.next = position + 1;

        let declared = &table[position];
        if matches!(declared.source, ObservableSource::ToggledByUser { .. }) {
            return Err("it is declared `ToggledByUser`, so an action flips it and the application only reads it");
        }
        match (declared.scope(), scope) {
            (ObservableScope::OfADocument, ObservableScope::OfTheApp) => {
                return Err("it is declared `OfADocument`; set it for each, in `ObservableWriter::each_document`");
            }
            (ObservableScope::OfTheApp, ObservableScope::OfADocument) => {
                return Err("it is declared `OfTheApp`; set it once, with `ObservableWriter::set`, and not for a document");
            }
            (ObservableScope::OfTheApp, ObservableScope::OfTheApp) | (ObservableScope::OfADocument, ObservableScope::OfADocument) => {}
        }
        match value.as_cell().value_type() {
            Some(value) if value != declared.value => Err("it is declared to be of another type; compare the handle with its declaration"),
            None if declared.value == CellValueType::Flag => Err("it is a yes-or-no, which cannot be absent"),
            Some(_) | None => Ok(position),
        }
    }
}
