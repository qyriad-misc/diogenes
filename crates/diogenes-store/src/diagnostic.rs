//! What went otherwise than asked, and is recorded.

use std::collections::VecDeque;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use diogenes_archive_model::{ArchiveOwnHeaders, BackendCandidate};
use diogenes_job_model::JobEnd;
use diogenes_job_proto::{ArchiveJobEnding, JobDiagnostic, diagnosis_of_end};
use diogenes_ui_model::{ActionId, ChoiceId, CollectionId, ObservableId, OperationAnswers, OperationId, ParamId, ParamType, PartId, Platform, QuestionId, SettingId};

use crate::job::{JobAccountCounts, JobId, JobInPlace, JobSweepFinding, JobWirePath};
use crate::{DocumentId, DocumentLocation, EntryId, OperationRefusal, PlaceNotFound, PromptId, SettingTarget, SettingsWriteNumber, SnapshotGeneration, StoreLeftoverId};

/// Something the store did not do, or did otherwise than it was asked. The
/// rulings say "writes a diagnostic" and "the diagnostic log" without a type or
/// a place; **no ruling fixes either**. This is the type, and
/// [`Store::diagnostics`](crate::Store::diagnostics) the place.
///
/// `Display` is a line for a log: what happened, to what, and what to do. It is
/// for whoever maintains the app, not for its user.
#[derive(Debug, Clone, PartialEq)]
pub enum StoreDiagnostic {
    /// An action was invoked that the definition does not declare.
    UnknownAction {
        /// Its id.
        action: ActionId,
    },
    /// An action was invoked that is declared, but not for this platform
    /// (0017 item 5).
    ActionNotOfferedHere {
        /// The action.
        action: ActionId,
        /// Where the store runs.
        platform: Platform,
    },
    /// An action was invoked while its `enabled` observable is false.
    ActionNotEnabled {
        /// The action.
        action: ActionId,
    },
    /// An input is about a document that is not open.
    UnknownDocument {
        /// The input.
        input: &'static str,
        /// The document.
        document: DocumentId,
    },
    /// Something is about a job this store does not know: it never started it, or, where the
    /// app names it, has forgotten it since it ended.
    UnknownJob {
        /// The input.
        input: &'static str,
        /// The job.
        job: JobId,
    },
    /// A job sent an event that no job which this app starts sends. It was dropped: what a
    /// worker says must not be able to end the app.
    EventOfAnotherKindOfJob {
        /// The job.
        job: JobId,
        /// The event's name.
        event: &'static str,
    },
    /// A second end, or an event after the end, of one job.
    JobAlreadyEnded {
        /// The input.
        input: &'static str,
        /// The job.
        job: JobId,
    },
    /// The end of a job was to be put away that has none yet. The job goes on, and is shown.
    JobStillRuns {
        /// The input.
        input: &'static str,
        /// The job.
        job: JobId,
    },
    /// Something was to be put away that no earlier run has left behind, or that has been already.
    UnknownLeftover {
        /// Its name.
        leftover: StoreLeftoverId,
    },
    /// What a job says it has left out is not what it accounts for. The larger number is told.
    AccountDoesNotAddUp {
        /// The job.
        job: JobId,
        /// As it says beside its account.
        entries_left_out: u64,
        /// As its account has it.
        accounted_for: u64,
    },
    /// An answer to a prompt that is no longer open, or it was to be set aside.
    UnknownPrompt {
        /// The prompt.
        prompt: PromptId,
    },
    /// An answer that does not fit its question. The question stays open.
    AnswerDoesNotFit {
        /// The prompt.
        prompt: PromptId,
        /// The question that was open.
        question: QuestionId,
        /// The choice, if the answer was one.
        chosen: Option<ChoiceId>,
    },
    /// An answer that does not fit what an invoked action waits for. The question
    /// stays open.
    InvocationAnswerDoesNotFit {
        /// The prompt.
        prompt: PromptId,
        /// What is wrong with the answer.
        because: String,
    },
    /// The app could not compute what a dialog should show first for a parameter.
    /// It is asked for without a suggestion (0011 D4.1b).
    NoInitialValue {
        /// The action being invoked.
        action: ActionId,
        /// What the app said.
        refusal: OperationRefusal,
    },
    /// An action was invoked with files from the platform's shell, and what it does is not done to
    /// files (0044 section 4).
    LocationsNotUsed {
        /// The action.
        action: ActionId,
        /// How many files.
        count: usize,
    },
    /// The app asked a question the definition does not declare.
    UndeclaredQuestion {
        /// The question.
        question: QuestionId,
    },
    /// An intent names a collection the definition does not declare.
    NoSuchCollection {
        /// The input.
        input: &'static str,
        /// The collection.
        collection: CollectionId,
    },
    /// An intent names an entry that is not a folder of what is shown.
    NotAFolderHere {
        /// The input.
        input: &'static str,
        /// The entry.
        entry: EntryId,
    },
    /// An intent names an entry that the document has not, or no longer: its archive may have been listed again since.
    NoSuchEntry {
        /// The input.
        input: &'static str,
        /// The entry.
        entry: EntryId,
    },
    /// The toolkit reported a selection in a snapshot that is no longer shown
    /// (0003 D6.5). It is given the store's back.
    SelectionOfAnotherSnapshot {
        /// The document.
        document: DocumentId,
        /// The collection.
        collection: CollectionId,
        /// The snapshot it spoke of.
        generation: SnapshotGeneration,
    },
    /// The toolkit reported rows its snapshot does not have. It is given the
    /// store's selection back.
    SelectionOutOfRange {
        /// The document.
        document: DocumentId,
        /// The collection.
        collection: CollectionId,
        /// The parent.
        parent: Option<EntryId>,
        /// The end of the range reported.
        asked: u32,
        /// How many rows there are.
        rows: u32,
    },
    /// A worker sent a snapshot that cannot follow what is shown.
    SnapshotRefused {
        /// The document.
        document: DocumentId,
        /// The collection.
        collection: CollectionId,
        /// The snapshot.
        generation: SnapshotGeneration,
        /// Why.
        because: &'static str,
    },
    /// A derivation worker could not do what it was asked. What is shown stays.
    DerivationFailed {
        /// The document.
        document: DocumentId,
        /// The collection.
        collection: CollectionId,
        /// What happened, and what it means for the rows.
        because: String,
    },
    /// Facts could not be worked out, or not all of an answer was used. What is shown stays.
    FactsNotDerived {
        /// The document.
        document: DocumentId,
        /// The part that shows them.
        part: PartId,
        /// What happened, and what it means for the part.
        because: String,
    },
    /// A part was said to be in view that the definition does not declare, or declares as no
    /// [`DetailPart`](diogenes_ui_model::DetailPart).
    NoSuchDetailPart {
        /// The part.
        part: PartId,
    },
    /// An archive names more folders that it does not list than get a row of their own. Nothing of
    /// it is missing: see [`StoreTuning::unlisted_folder_rows`](crate::StoreTuning::unlisted_folder_rows).
    /// Once for each listing, and nobody else is told (0036 section 6).
    UnlistedFoldersWithoutRows {
        /// The document.
        document: DocumentId,
        /// The collection.
        collection: CollectionId,
        /// How many have a row.
        folders: u64,
        /// The entries there were when that was enough.
        entries: u64,
    },
    /// The definition declares observables of a document, a document is open, and the
    /// application's `derive_observables` did not go through the documents (0025 item 2.3).
    /// Written once.
    DocumentObservablesNotDerived,
    /// The app derived a value for an observable that is not declared, or not
    /// of that type, or not the app's to derive (0011 D5.3).
    ObservableNotWritten {
        /// The observable.
        observable: ObservableId,
        /// Why.
        because: &'static str,
    },
    /// The app started a job that may ask, for a request nobody attends. It was
    /// started as one that may not (0013 C9.3).
    PromptRouteCorrected {
        /// The job.
        job: JobId,
        /// What it does.
        operation: OperationId,
    },
    /// The app started a job for an operation that is not declared `AsJob`, so
    /// no phrase says what it is doing (0013 C12.3).
    JobWithoutActivity {
        /// The job.
        job: JobId,
        /// The operation.
        operation: OperationId,
    },
    /// A job was started for whoever looks at a document that is not open. It was cancelled at
    /// once: nobody wants what it makes (0027 item 1).
    JobForClosedDocument {
        /// The job.
        job: JobId,
        /// The document.
        document: DocumentId,
    },
    /// A job that was started as one that may not ask has asked. It was told that nobody chose,
    /// which is the least destructive answer.
    UnattendedJobAsked {
        /// The job.
        job: JobId,
    },
    /// A job asked if it is to go on, and its operation does not declare that it may ask, so that no
    /// button says what going on would be. Nobody was asked; it was told that nobody chose, and ends
    /// with its error (0051 section 1).
    JobDoubtNotDeclared {
        /// The job.
        job: JobId,
        /// The operation it is shown as.
        operation: OperationId,
    },
    /// An answer that does not fit what a job asked, or what was asked about jobs. The question
    /// stays open.
    JobAnswerDoesNotFit {
        /// The prompt.
        prompt: PromptId,
    },
    /// Something other than a job's question was to be set aside. Only a job can wait for its
    /// answer and go on. The question stays where it is (0028 item 3).
    OnlyJobQuestionsCanBeSetAside {
        /// The prompt.
        prompt: PromptId,
    },
    /// A caller who waits for an answer asked for what only the person can who was asked a
    /// question. It was not done (0028 item 3.6).
    OnlyForThePersonAsked {
        /// Which input.
        input: &'static str,
    },
    /// The app asked a question for a request nobody attends. Nobody was asked, and the app was
    /// told that it was dismissed.
    QuestionNobodyAttends {
        /// The question.
        question: QuestionId,
    },
    /// A worker died while it listed a document's archive. Another listing was started that does
    /// without the backend it died of (0007 D4.6).
    ListedAgainWithout {
        /// The new listing.
        job: JobId,
        /// The one whose worker died.
        after: JobId,
        /// What it died of.
        candidate: BackendCandidate,
    },
    /// "Ask what to do" was resolved to showing the archive, because nobody is
    /// there (0012 C7.3).
    NobodyToAsk {
        /// What was to be opened.
        location: DocumentLocation,
    },
    /// The app wanted to open something and is being ended. It was not opened (0027 item 5.3).
    NotOpenedWhileQuitting {
        /// What was to be opened.
        location: DocumentLocation,
    },
    /// An archive inside an archive was not opened: the outer one has closed
    /// (0013 Deferred 1).
    OuterDocumentClosed {
        /// The outer document.
        outer: DocumentId,
    },
    /// Something was refused, whoever else hears of it ([`RefusalHearer`](crate::RefusalHearer)).
    OperationRefused(OperationRefusal),
    /// The app answered a call in another form than the operation is declared to answer in, so
    /// that nobody can be told what was done (0029 item 4.5).
    AnswerOfAnotherForm {
        /// The operation.
        operation: OperationId,
        /// The form it is declared to have.
        declared: OperationAnswers,
    },
    /// The app was told what an open came to, and did not say what it did about it (0030 item 1.3).
    OpenNotAnswered {
        /// What was to be opened.
        location: DocumentLocation,
    },
    /// Where a file is could not be found out, though something may be there (0066 section 3, item 8).
    PlaceNotFound {
        /// The file.
        file: PathBuf,
        /// Why.
        because: PlaceNotFound,
    },
    /// The executor's answer to a [`FindPlaces`](crate::Effect::FindPlaces) was not one for each file.
    PlacesDoNotFit {
        /// For so many files.
        asked: usize,
        /// So many answers came.
        answered: usize,
    },
    /// The app computed something that its parameter does not take, and so the operation was
    /// refused, in words for whoever asked for it.
    ComputedValueDoesNotFit {
        /// The operation.
        operation: OperationId,
        /// The parameter.
        param: ParamId,
        /// What was computed. `Debug` text, which shows no secret.
        value: String,
        /// What it takes.
        takes: ParamType,
    },
    /// A storage of settings names one that the definition does not declare. Nothing came of it.
    UnknownSetting {
        /// Where it named it.
        input: &'static str,
        /// The setting.
        setting: SettingId,
    },
    /// Something is stored that its setting cannot be, so what lies beneath it is used (0045 section
    /// 2, rule 5). Once for each text that is found, and it is left as it is.
    StoredSettingDoesNotFit {
        /// The setting.
        setting: SettingId,
        /// What is stored, as text.
        stored: String,
        /// It is an administrator's, and not the person's own.
        is_beneath: bool,
        /// What the setting takes.
        takes: String,
    },
    /// These settings stay at their defaults for as long as the app runs, since nothing can remember
    /// them. Once, when the app starts.
    NoSettingStorage {
        /// Which.
        settings: Vec<SettingId>,
        /// Why.
        because: String,
    },
    /// A setting was not saved, and nobody is told: it only went along with others, or somebody has
    /// asked for something else since. What concerns whoever asked is in
    /// [`OperationRefused`](Self::OperationRefused).
    SettingNotKept {
        /// The setting.
        setting: SettingId,
        /// What it was to be. `None`: that has been overtaken.
        to: Option<SettingTarget>,
        /// Why it is not.
        because: String,
    },
    /// A storage of settings has answered a write that it was never handed, or answered one twice.
    /// Nothing came of it.
    SettingsAnswerNotExpected {
        /// The write it names.
        write: SettingsWriteNumber,
    },
    /// A cancelled job had finished some things, which are whole and stay (0070). Of one that failed
    /// [`JobFailed`](Self::JobFailed) has it.
    CancelledJobLeftInPlace {
        /// The job.
        job: JobId,
        /// How many, or that nobody knows.
        in_place: JobInPlace,
    },
    /// A cancelled job left files behind (0014 Deferred 3).
    CancelledJobLeftFiles {
        /// The job.
        job: JobId,
        /// Where.
        left: Vec<JobWirePath>,
    },
    /// What the sweep at the app's start has found of a job of an earlier run. All of it; of what a
    /// person can act on they are told as well ([`StoreView::leftovers`](crate::StoreView::leftovers)).
    EarlierRunSwept(JobSweepFinding),
    /// A job says something its caller should know.
    Job {
        /// The job.
        job: JobId,
        /// What it says. Boxed, because it is three times the size of anything
        /// else here, and these are returned as errors.
        diagnostic: Box<JobDiagnostic>,
    },
    /// What a job found when it compared entries' own headers with the archive's index, if they
    /// differ, or if it did not get to the end of that (0037 item 5.4). A person is told if it may
    /// mean other files; nothing failed.
    OwnHeaders {
        /// The job.
        job: JobId,
        /// All of it. Boxed as above.
        found: Box<ArchiveOwnHeaders>,
    },
    /// A job failed. A person is told so without the names of backends and without
    /// offsets (0024 item 3); here is all of it.
    JobFailed {
        /// The job.
        job: JobId,
        /// How it ended. Boxed as above.
        end: Box<JobEnd>,
        /// What was heard of its archive, which has the typed cause. `None`: nothing. Boxed as above.
        archive: Option<Box<ArchiveJobEnding>>,
    },
    /// A job ran to its end, and something came out otherwise than anybody chose
    /// (`JobEndStanding::NeedsAttention`). A person is told so in a window that may close unread;
    /// this stays (0053 section 1). It says how much and not which: names out of somebody's
    /// archive have no business in a log.
    JobNotAllAsAsked {
        /// The job.
        job: JobId,
        /// How much there was of each class.
        counts: JobAccountCounts,
    },
    /// One `update` took longer than a user interface can spare (0003 D2.5).
    UpdateOverBudget {
        /// The input. 0003 D2.5 asks for its `Debug`, which would have to be
        /// made before every `update`; this is its name.
        input: &'static str,
        /// How long it took.
        took: Duration,
        /// How much of that was the application's (0011 D8.2).
        application: ApplicationShare,
        /// How long it may take. Stated for release builds.
        budget: Duration,
    },
}

/// The application's part of one `update` (0011 D8.2). No ruling fixes this
/// shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplicationShare {
    /// All of its calls together.
    pub took: Duration,
    /// The longest of them.
    pub longest: ApplicationMethod,
    /// How long that one took.
    pub longest_took: Duration,
}

/// One call of a [`StoreApplication`](crate::StoreApplication), by its method and
/// what it was about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationMethod {
    /// `perform`, of this operation.
    Perform(OperationId),
    /// `compute_param`.
    ComputeParam {
        /// Of which operation.
        operation: OperationId,
        /// Which parameter.
        param: ParamId,
    },
    /// `notice`, with this variant.
    Notice(&'static str),
    /// `arrangement`, of one of the collections of one document.
    Arrangement,
    /// `derive_observables`.
    DeriveObservables,
}

impl fmt::Display for ApplicationMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Perform(operation) => write!(f, "`perform` (`{}`)", operation.0),
            Self::ComputeParam { operation, param } => write!(f, "`compute_param` (`{}` of `{}`)", param.0, operation.0),
            Self::Notice(notice) => write!(f, "`notice` (`{notice}`)"),
            Self::Arrangement => f.write_str("`arrangement`"),
            Self::DeriveObservables => f.write_str("`derive_observables`"),
        }
    }
}

impl fmt::Display for StoreDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownAction { action } => {
                write!(f, "the action `{}` was invoked, and the definition declares none; look for a stale plan", action.0)
            }
            Self::ActionNotOfferedHere { action, platform } => write!(
                f,
                "the action `{}` was invoked and is not offered on {platform:?}; look for a plan of another platform, or correct `offered_on`",
                action.0
            ),
            Self::ActionNotEnabled { action } => write!(
                f,
                "the action `{}` was invoked while it is not enabled, and nothing was done; the realiser should show it disabled",
                action.0
            ),
            Self::UnknownDocument { input, document } => write!(f, "{input} is about {document:?}, which is not open; it was dropped"),
            Self::UnknownJob { input, job } => write!(
                f,
                "{input} is about {job:?}, which this store did not start, or has forgotten since it ended; it was dropped. A job starts with \
                 `StoreUpdateScope::start_job`, and the app hears once how it ended"
            ),
            Self::EventOfAnotherKindOfJob { job, event } => {
                write!(f, "{job:?} sent `{event}`, which only a job of another kind sends; it was dropped. Look at what the worker was told to do")
            }
            Self::JobAlreadyEnded { input, job } => {
                write!(f, "{input} arrived after the end of {job:?}, which is the last thing a job host may report; it was dropped")
            }
            Self::JobStillRuns { input, job } => write!(f, "{input} is about {job:?}, which has not ended; nothing was done. Only an end can be put away"),
            Self::UnknownLeftover { leftover } => write!(f, "{leftover:?} was to be put away and is not there; it may have been already"),
            Self::AccountDoesNotAddUp { job, entries_left_out, accounted_for } => write!(
                f,
                "{job:?} says that it left out {entries_left_out} entries, and accounts for {accounted_for}; the larger number is told. The worker's ledger counts wrongly"
            ),
            Self::UnknownPrompt { prompt } => write!(f, "{prompt:?} was answered or set aside and is no longer open; nothing came of it"),
            Self::AnswerDoesNotFit { prompt, question, chosen: Some(choice) } => write!(
                f,
                "{prompt:?} was answered `{}`, which the question `{}` does not offer; it stays open",
                choice.0, question.0
            ),
            Self::AnswerDoesNotFit { prompt, question, chosen: None } => write!(
                f,
                "{prompt:?} asks the declared question `{}` and was answered with something other than a choice; it stays open",
                question.0
            ),
            Self::InvocationAnswerDoesNotFit { prompt, because } => write!(f, "the answer to {prompt:?} does not fit: {because}; it stays open"),
            Self::NoInitialValue { action, refusal } => {
                write!(f, "the dialog of the action `{}` opens with one field empty, because its default could not be computed: {refusal}", action.0)
            }
            Self::LocationsNotUsed { action, count } => write!(
                f,
                "the action `{}` was invoked with {count} files from the platform's shell, which were not used: what it does is not done \
                 to files (`OperationTarget::DocumentOrFiles`), and nothing binds them to a parameter",
                action.0
            ),
            Self::UndeclaredQuestion { question } => {
                write!(f, "the application asked `{}`, which the definition does not declare; nobody was asked", question.0)
            }
            Self::NoSuchCollection { input, collection } => {
                write!(f, "{input} names the collection `{}`, which the definition does not declare; it was dropped", collection.0)
            }
            Self::NotAFolderHere { input, entry } => {
                write!(f, "{input} names {entry:?}, which is not a folder in the snapshot shown; it was dropped")
            }
            Self::NoSuchEntry { input, entry } => {
                write!(f, "{input} names {entry:?}, which is not in the archive as it was last listed; it was dropped")
            }
            Self::SelectionOfAnotherSnapshot { document, collection, generation } => write!(
                f,
                "a selection in `{}` of {document:?} was reported against {generation:?}, which is not shown any more; the toolkit is given the store's back",
                collection.0
            ),
            Self::SelectionOutOfRange { document, collection, parent, asked, rows } => write!(
                f,
                "a selection in `{}` of {document:?} was reported up to row {asked} of {parent:?}, which has {rows}; the toolkit is given the store's back",
                collection.0
            ),
            Self::SnapshotRefused { document, collection, generation, because } => {
                write!(f, "a derived snapshot of `{}` of {document:?} ({generation:?}) was dropped: {because}", collection.0)
            }
            Self::DerivationFailed { document, collection, because } => write!(f, "`{}` of {document:?}: {because}", collection.0),
            Self::FactsNotDerived { document, part, because } => write!(f, "the facts of `{}` about {document:?}: {because}", part.0),
            Self::NoSuchDetailPart { part } => write!(
                f,
                "a part `{}` was said to show facts, and the definition declares no such `DetailPart` on this platform; pass the id of one that a scene has",
                part.0
            ),
            Self::UnlistedFoldersWithoutRows { document, collection, folders, entries } => write!(
                f,
                "`{}` of {document:?}: the archive names more folders that it does not list than get a row ({folders} have one, after {entries} \
                 entries). Whatever is in one of the others is under the deepest folder that has a row, with the rest of its path as its name; \
                 nothing is left out. For more rows raise `StoreTuning::unlisted_folder_rows`",
                collection.0
            ),
            Self::DocumentObservablesNotDerived => f.write_str(
                "a document is open and none of its observables was derived, so each stays as it began; call \
                 `ObservableWriter::each_document` in `derive_observables`",
            ),
            Self::ObservableNotWritten { observable, because } => {
                write!(f, "the application's value for the observable `{}` was not stored: {because}", observable.0)
            }
            Self::PromptRouteCorrected { job, operation } => write!(
                f,
                "{job:?} (`{}`) was started as one that may ask, for a request nobody attends; it was started unattended",
                operation.0
            ),
            Self::JobWithoutActivity { job, operation } => write!(
                f,
                "{job:?} was started for the operation `{}`, which is not declared to run as a job, so nothing says what it is doing; \
                 declare it `AsJob`",
                operation.0
            ),
            Self::JobForClosedDocument { job, document } => write!(
                f,
                "{job:?} was started for whoever looks at {document:?}, which is not open, and was cancelled at once; \
                 start it before the document closes, or declare that its operation serves `ThePerson`"
            ),
            Self::UnattendedJobAsked { job } => write!(
                f,
                "{job:?} asked a question, and was started as one that may not; it was told that nobody chose. Look for the \
                 backend that asks without looking at the job's prompt route"
            ),
            Self::JobDoubtNotDeclared { job, operation } => write!(
                f,
                "{job:?} (`{}`) asked if it is to go on although it would make too much, and nothing says what the button for that is \
                 called; nobody was asked, and it was told that nobody chose, so that it ends with its error. Declare the operation with \
                 `OperationJobDoubts::MayAsk`, or start the job with the operation that is declared so",
                operation.0
            ),
            Self::JobAnswerDoesNotFit { prompt } => {
                write!(f, "{prompt:?} is a question of a job or about jobs, and was given the answer to another kind of question; it stays open")
            }
            Self::OnlyJobQuestionsCanBeSetAside { prompt } => write!(
                f,
                "{prompt:?} was to be set aside and is no question of a job, so nothing goes on without its answer; it stays open. \
                 Answer it `Dismissed` where a person closes it"
            ),
            Self::OnlyForThePersonAsked { input } => write!(
                f,
                "{input} came through `StoreInbox::request`, as from a script, which is never asked and so has no question to leave; \
                 nothing was done. A realiser dispatches it"
            ),
            Self::QuestionNobodyAttends { question } => write!(
                f,
                "the application asked `{}` for a request nobody attends; nobody was asked, and it was told that the question was dismissed",
                question.0
            ),
            Self::ListedAgainWithout { job, after, candidate } => {
                write!(f, "the worker of {after:?} died while it listed an archive with {candidate:?}; {job:?} lists it again without that")
            }
            Self::NobodyToAsk { location } => {
                write!(f, "opening {location:?} should have asked what to do; nobody is there to ask, so it is shown")
            }
            Self::NotOpenedWhileQuitting { location } => {
                write!(f, "{location:?} was not opened, because the app is quitting and waits only for its jobs to stop")
            }
            Self::OuterDocumentClosed { outer } => {
                write!(f, "an archive inside {outer:?} was not opened, because that document has closed; open it first")
            }
            Self::OperationRefused(refusal) => write!(f, "{refusal}"),
            Self::AnswerOfAnotherForm { operation, declared } => write!(
                f,
                "`perform` answered `{}` in another form than {declared:?}, which it is declared to answer in, so whoever asked cannot be told \
                 what was done; return what `OperationCall::for_each` makes for `ForEach`, and nothing else does",
                operation.0
            ),
            Self::OpenNotAnswered { location } => write!(
                f,
                "the application was told what opening {location:?} came to, and answered `NoticeAnswer::Nothing`; answer `Item`, with what \
                 it did"
            ),
            Self::PlaceNotFound { file, because } => write!(
                f,
                "“{}” is compared by its path alone, because {because}. If it is open by another path it may be shown in a second window, and a \
                 job on it cannot be held to its place: should the path lead elsewhere before that begins, only what was listed is a guard",
                file.display()
            ),
            Self::PlacesDoNotFit { asked, answered } => write!(
                f,
                "the executor was asked where {asked} files are and answered for {answered}; post one `PlacesFound` for each `FindPlaces`, with an \
                 answer for each of its files, in their order"
            ),
            Self::ComputedValueDoesNotFit { operation, param, value, takes } => write!(
                f,
                "the application computed {value} for the parameter `{}` of `{}`, which takes {takes:?}; correct `compute_param`",
                param.0, operation.0
            ),
            Self::UnknownSetting { input, setting } => {
                write!(f, "{input} names the setting `{}`, which is not declared; nothing came of it", setting.0)
            }
            Self::StoredSettingDoesNotFit { setting, stored, is_beneath, takes } => {
                let whose = if *is_beneath { "the administrator's value of" } else { "what is stored for" };
                write!(f, "{whose} the setting `{}` is “{stored}”, and it takes {takes}; it was left as it is, and is not used until somebody changes it", setting.0)
            }
            Self::NoSettingStorage { settings, because } => {
                let settings: Vec<_> = settings.iter().map(|setting| format!("`{}`", setting.0)).collect();
                write!(f, "no settings are remembered, because {because}; these are at their defaults and cannot be changed: {}", settings.join(", "))
            }
            Self::SettingNotKept { setting, to: Some(to), because } => {
                write!(f, "the setting `{}` was to be {to}, and was not saved: {because}", setting.0)
            }
            Self::SettingNotKept { setting, to: None, because } => {
                write!(f, "an earlier value of the setting `{}` was not saved, and it has been changed again since: {because}", setting.0)
            }
            Self::SettingsAnswerNotExpected { write } => write!(
                f,
                "the storage of settings answered {write:?}, which it was not handed or had answered before; it is to answer each write once"
            ),
            Self::CancelledJobLeftInPlace { job, in_place } => write!(f, "{job:?} was cancelled. Of what it had finished, {} in place", WhatIsInPlace(*in_place)),
            Self::CancelledJobLeftFiles { job, left } => {
                let left: Vec<_> = left.iter().map(|path| path.os.to_string_lossy()).collect();
                write!(f, "{job:?} was cancelled and could not remove {}; the next launch tries again", left.join(", "))
            }
            Self::EarlierRunSwept(finding) => write!(f, "{finding}"),
            Self::Job { job, diagnostic } => write!(f, "{job:?} reports: {diagnostic:?}"),
            Self::OwnHeaders { job, found } => write!(f, "{job:?} compared entries' own headers with the archive's index: {found:?}"),
            Self::JobFailed { job, end, archive } => {
                let diagnosis = diagnosis_of_end(end, archive.as_deref()).unwrap_or_else(|| format!("{end:?}"));
                write!(f, "{job:?} failed: {diagnosis}")?;
                match end.in_place() {
                    Some(in_place) if !in_place.is_nothing() => write!(f, "{} Of what it had finished, {} in place", if diagnosis.ends_with('.') { "" } else { "." }, WhatIsInPlace(in_place)),
                    _ => Ok(()),
                }
            }
            Self::JobNotAllAsAsked { job, counts: JobAccountCounts { left_out, left_incomplete, called_otherwise, kept_as_chosen } } => write!(
                f,
                "{job:?} is done, and not everything is as it was asked for: {left_out} left out, {left_incomplete} left incomplete, {called_otherwise} under another name, {kept_as_chosen} kept as somebody chose. \
                 The report that its \"Details\" opens says which, for as long as the app runs"
            ),
            Self::UpdateOverBudget { input, took, application: ApplicationShare { took: of_which, longest, longest_took }, budget } => write!(
                f,
                "`update` took {took:?} for {input}, of which {of_which:?} in the application, the longest {longest_took:?} in its {longest}; \
                 it may take {budget:?}, because the interface waits for it"
            ),
        }
    }
}

/// For the log, which says what a person is not told: that a number is the least there can be.
#[derive(Debug)]
struct WhatIsInPlace(JobInPlace);

impl fmt::Display for WhatIsInPlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(JobInPlace { things, may_be_more }) = self;
        let at_least = if *may_be_more { "at least " } else { "" };
        write!(f, "{at_least}{things} (files, links and new folders) are")
    }
}

/// The latest diagnostics. Bounded, since it is store state (0003 D2.1).
#[derive(Debug)]
pub(crate) struct DiagnosticLog {
    kept: VecDeque<StoreDiagnostic>,
    limit: usize,
    forgotten: u64,
}

impl DiagnosticLog {
    pub fn new(limit: usize) -> Self {
        Self { kept: VecDeque::new(), limit, forgotten: 0 }
    }

    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit;
        self.trim();
    }

    pub fn write(&mut self, diagnostic: StoreDiagnostic) {
        self.kept.push_back(diagnostic);
        self.trim();
    }

    pub fn iter(&self) -> impl Iterator<Item = &StoreDiagnostic> {
        self.kept.iter()
    }

    pub fn forgotten(&self) -> u64 {
        self.forgotten
    }

    fn trim(&mut self) {
        while self.kept.len() > self.limit {
            self.kept.pop_front();
            self.forgotten += 1;
        }
    }
}
