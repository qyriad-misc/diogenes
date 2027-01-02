//! What the store is told: what a user did, and what a worker reports
//! (0003 D1.2, D3).

use std::fmt;
use std::path::PathBuf;

use diogenes_job_model::JobEnd;
use diogenes_job_proto::{ArchiveJobEnding, JobEvent};
use diogenes_ui_model::{ActionId, CollectionId, FactId, OperationId, ParamId, PartId, SettingId};

use crate::job::{JobControl, JobId, JobProgressSnapshot, JobSweepFinding};
use crate::{
    DerivationEpoch, DerivedSnapshot, DocumentFileEvent, DocumentId, DocumentLocation, DocumentPlace, DocumentReach, EntryId, FilterSpec, ObservedSetting, OperationSubject, ParamValue, PlaceNotFound, PlaceSearchId,
    PromptAnswer, PromptId, ReplySlot, RequestAttendance, RequestOrigin, SelectionEdit, SettingChange, SettingChanger, SettingNotKept, SettingsWriteNumber,
    SnapshotGeneration, SortSpec, StoreLeftoverId, StoredCellValue,
};

/// Anything [`update`](crate::update) can be given (0003 D1.2).
#[derive(Debug)]
#[expect(clippy::large_enum_variant, reason = "as 0003 D1.2 writes it; an input is moved once, from the queue into `update`")]
pub enum StoreInput {
    /// A user gesture, from a realiser. Nobody waits for an answer.
    Intent(Intent),
    /// From a worker, by way of the inbox.
    Message(Message),
    /// From an automation thread, by way of the inbox. Handled as the same
    /// intent from a realiser would be: whether anyone can be asked follows from
    /// the intent's origin and not from this (0012 C7.3).
    Remote {
        /// What is asked for.
        intent: Intent,
        /// Where the answer goes.
        reply: ReplySlot,
    },
}

impl StoreInput {
    /// Which input this is, for a diagnostic. A name and not the `Debug` text,
    /// because it is wanted before every `update`, most of which need none.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Intent(intent) | Self::Remote { intent, .. } => intent.name(),
            Self::Message(message) => match message {
                Message::JobEvent { .. } => "Message::JobEvent",
                Message::JobProgressed { .. } => "Message::JobProgressed",
                Message::JobEnded { .. } => "Message::JobEnded",
                Message::SnapshotDerived { .. } => "Message::SnapshotDerived",
                Message::DerivationFailed { .. } => "Message::DerivationFailed",
                Message::UnlistedFoldersWithoutRows { .. } => "Message::UnlistedFoldersWithoutRows",
                Message::FactsDerived { .. } => "Message::FactsDerived",
                Message::FactsNotDerived { .. } => "Message::FactsNotDerived",
                Message::DocumentFile { .. } => "Message::DocumentFile",
                Message::DocumentReach { .. } => "Message::DocumentReach",
                Message::PlacesFound { .. } => "Message::PlacesFound",
                Message::EarlierRunSwept { .. } => "Message::EarlierRunSwept",
                Message::SettingsKept { .. } => "Message::SettingsKept",
                Message::SettingsObserved { .. } => "Message::SettingsObserved",
            },
        }
    }
}

/// What a user did, or a script asked for (0003 D3 and its amendments 1, 16).
/// Data that names the gesture; never a closure.
///
/// Dispatch one from the UI thread with
/// [`StoreHandle::dispatch`](crate::StoreHandle::dispatch), from any other with
/// [`StoreInbox::dispatch`](crate::StoreInbox::dispatch), or, to wait for the answer, with
/// [`StoreInbox::request`](crate::StoreInbox::request).
///
/// What is about a collection names its document too, because a
/// [`CollectionId`] is a declared id and the same in every open document
/// (0017 item 1).
#[derive(Debug, Clone, PartialEq)]
pub enum Intent {
    /// One of our own actions was invoked, wherever the platform put it.
    ActionInvoked {
        /// Which.
        action: ActionId,
        /// What it was invoked on.
        context: ActionContext,
    },
    /// A person answered a prompt, or closed it.
    PromptAnswered {
        /// Which prompt.
        prompt: PromptId,
        /// What they said.
        answer: PromptAnswer,
    },
    /// The user asked for another order: a click on a column's header.
    SortRequested {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// The order.
        sort: SortSpec,
    },
    /// The user changed the text that narrows the collection. With every
    /// keystroke; the store coalesces.
    FilterEdited {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// The whole filter as it is now.
        filter: FilterSpec,
    },
    /// The user changed the selection; the toolkit already shows it.
    SelectionEdited {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// Of the snapshot whose rows `edit` counts: `shown.generation()`.
        generation: SnapshotGeneration,
        /// What changed.
        edit: SelectionEdit,
    },
    /// The user opened or closed a folder in an outline.
    ExpansionChanged {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// The folder.
        entry: EntryId,
        /// Is it open now?
        expanded: bool,
    },
    /// The user went to another folder, in a view that shows one at a time
    /// (0002 D5.6). Nothing is selected there, or anywhere any more: the turn
    /// names the collection in `selections_set_by_store` (0020 item 3). A view
    /// that shows a whole tree does not send this.
    ///
    /// **It ends a search that is laid out in one list** (0061 section 5), also if the folder is the one that the view is in: a find that is
    /// a folder is gone into, and what is in it is then all there. The finds stay until the first snapshot without the search, and
    /// that and the folder are shown in one step. Another edit of the filter before then takes it back.
    LocationRequested {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// The folder; `None` is the root. Under a filter also one that it hides, for the way up.
        parent: Option<EntryId>,
    },
    /// The user wants to see where something that a search found is: "Open Item Location". Ends the search, goes to the folder that
    /// the entry is in, and selects it alone; shown in one step, as [`LocationRequested`](Self::LocationRequested) is (0061 section 5).
    /// Without a search it goes there at once.
    FoundEntryShownInFolder {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// What was found. It may be a folder, which is then selected and not gone into.
        entry: EntryId,
    },
    /// A part that shows facts has come into view for a document, or has gone: a pane that is opened, a tab
    /// that comes to the front, the window of properties (0025 item 5.2). It means the same on every
    /// desktop: whether somebody can see it now, in whichever window. While it is in view its facts are
    /// worked out whenever they could have changed. To say the same twice is to say it once, so a part is
    /// one that the definition declares, and not one of a window's.
    FactsWatched {
        /// The document it shows.
        document: DocumentId,
        /// A declared [`DetailPart`](diogenes_ui_model::DetailPart).
        part: PartId,
        /// Is it in view now?
        watched: bool,
    },
    /// A designed verb was called: by a script, a command line, a file
    /// manager's menu (0002 D7.5; 0012 C7). Nothing is gathered and nothing
    /// confirmed, for any origin: a verb that must ask is an action.
    OperationRequested {
        /// The operation.
        operation: OperationId,
        /// What it is to be done to.
        subject: OperationSubject,
        /// The arguments given. A parameter left out gets its default.
        arguments: Vec<(ParamId, ParamValue)>,
        /// Who is asking.
        origin: RequestOrigin,
    },
    /// A protocol the platform defines asks us to open something (0012 C7.1).
    ///
    /// One gesture is one intent: three files from the file manager are one of these, not
    /// three, and [`StoreView::opening`](crate::StoreView::opening) then says of each that
    /// it came with the others. Where a platform calls once for each file, as AppKit does,
    /// each is a request of its own (0021 item 3.1).
    OpenRequested {
        /// What, in the order in which they are to be opened. Each is resolved by itself.
        locations: Vec<DocumentLocation>,
        /// Who is asking.
        origin: RequestOrigin,
        /// The document in whose window it was asked for: where a file was dropped, or
        /// where a menu of recent documents is. `None` if it came from outside, as from a
        /// file manager, a command line or a script. It may have closed since.
        beside: Option<DocumentId>,
    },
    /// The user, or the platform, wants documents closed: one for a tab, all of a window's
    /// for the window. It is one decision about all it names (0021 item 3.5). Close no
    /// window: do that when its documents have left the store (0006 D4, row 6).
    CloseRequested {
        /// Which. One that is not open is recorded, and the others are closed.
        documents: Vec<DocumentId>,
    },
    /// The user quits, or something outside asks the app to, where that closes the windows and does not end the
    /// process by itself: GNOME's Quit, Exit on Windows, `quit` on the session bus of KDE (0027 item 5).
    ///
    /// Every open document closes, as by one [`CloseRequested`](Self::CloseRequested), and **whatever waits until it is
    /// known where its files are is refused** (0066 section 3): a window that came a second after everything was closed
    /// would be nobody's wish. Jobs that outlive windows go on. What is asked for from then on is done as ever, since
    /// one of them may keep the process.
    CloseEverythingRequested,
    /// The user, or the platform, wants the process to end, whatever is being done. **Not for a
    /// Quit that only closes the windows**, as it does on GNOME, KDE and Windows: that is
    /// [`CloseEverythingRequested`](Self::CloseEverythingRequested), and the jobs go on
    /// (0027 item 5).
    ///
    /// If a job is running that outlives windows, a person is asked, by
    /// [`PromptQuestion::JobsUnfinished`](crate::PromptQuestion::JobsUnfinished), and a request that nobody
    /// attends is refused. Whatever comes of it, wait for
    /// [`StorePlatformRequest::QuitDecided`](crate::StorePlatformRequest::QuitDecided) before
    /// ending the loop.
    QuitRequested {
        /// Is anybody there to be asked?
        attendance: RequestAttendance,
    },
    /// A platform's job facility wants a job paused, resumed or cancelled
    /// (0012 C8). For a job that has ended it does nothing, and that is no
    /// error: the click was in flight.
    JobControlRequested {
        /// Which job.
        job: JobId,
        /// What to do with it.
        control: JobControl,
    },
    /// A person left a job's question without answering (0028 item 3), as Escape does where the
    /// dialog has no button called "Cancel". It stays open and the job goes on; it only leaves
    /// [`StoreView::prompts`](crate::StoreView::prompts), until it is
    /// [brought back](Self::JobQuestionsBroughtBack). Not for a dialog that the program takes down.
    ///
    /// For [`PromptQuestion::Job`](crate::PromptQuestion::Job) alone; any other is refused with a
    /// diagnostic, and so is a script, which is never asked.
    JobQuestionSetAside {
        /// Which question.
        prompt: PromptId,
    },
    /// "Answer…". Every question of this job that was set aside is put again, under the same
    /// [`PromptId`]. Offer it while
    /// [`StoreView::has_questions_set_aside`](crate::StoreView::has_questions_set_aside). For a job
    /// that has none it does nothing, and that is no error: the click was in flight. Not for scripts.
    JobQuestionsBroughtBack {
        /// Which job.
        job: JobId,
    },
    /// The close button of the row, or of the message, that says how a job ended: of any that has
    /// ended, also one that failed. No view shows the job from then on
    /// ([`StoreJobState::put_away`](crate::StoreJobState::put_away)). For a job that runs it is a
    /// mistake, and does nothing.
    EndedJobPutAway {
        /// Which job.
        job: JobId,
    },
    /// The same of what an earlier run has left behind. That stays where it is, and is told again when
    /// the app next starts, if it is found again.
    LeftoverPutAway {
        /// Which.
        leftover: StoreLeftoverId,
    },
    /// Settings are to be changed, or put back to their defaults (0045 section 2, rule 1). One
    /// Apply of a dialog is one of these, and a switch that acts at once is one with a list of one.
    ///
    /// All of them or none: one that cannot be done refuses the others too, and the refusal names
    /// it. If they are done, they are in force before
    /// [`dispatch`](crate::StoreHandle::dispatch) returns. Whoever waits for the answer gets it
    /// when the storage has given its own, or at once if it has them so already.
    SettingsChangeRequested {
        /// Which, and to what. Of two for the same setting the later holds.
        changes: Vec<SettingChange>,
        /// Who asks.
        by: SettingChanger,
    },
}

impl Intent {
    /// As [`StoreInput::name`].
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::ActionInvoked { .. } => "Intent::ActionInvoked",
            Self::PromptAnswered { .. } => "Intent::PromptAnswered",
            Self::SortRequested { .. } => "Intent::SortRequested",
            Self::FilterEdited { .. } => "Intent::FilterEdited",
            Self::SelectionEdited { .. } => "Intent::SelectionEdited",
            Self::ExpansionChanged { .. } => "Intent::ExpansionChanged",
            Self::LocationRequested { .. } => "Intent::LocationRequested",
            Self::FoundEntryShownInFolder { .. } => "Intent::FoundEntryShownInFolder",
            Self::FactsWatched { .. } => "Intent::FactsWatched",
            Self::OperationRequested { .. } => "Intent::OperationRequested",
            Self::OpenRequested { .. } => "Intent::OpenRequested",
            Self::CloseRequested { .. } => "Intent::CloseRequested",
            Self::CloseEverythingRequested => "Intent::CloseEverythingRequested",
            Self::QuitRequested { .. } => "Intent::QuitRequested",
            Self::JobControlRequested { .. } => "Intent::JobControlRequested",
            Self::JobQuestionSetAside { .. } => "Intent::JobQuestionSetAside",
            Self::JobQuestionsBroughtBack { .. } => "Intent::JobQuestionsBroughtBack",
            Self::EndedJobPutAway { .. } => "Intent::EndedJobPutAway",
            Self::LeftoverPutAway { .. } => "Intent::LeftoverPutAway",
            Self::SettingsChangeRequested { .. } => "Intent::SettingsChangeRequested",
        }
    }
}

/// What an action was invoked on. No ruling fixes this shape; it holds what an
/// action can need that the store cannot know.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActionContext {
    /// The document of the window it was invoked in. `None`: in no window, or
    /// in one without a document. Several can be open, and only the realiser
    /// knows which is in front. What the action opens is opened beside it
    /// ([`DocumentOpening::asked_beside`](crate::DocumentOpening::asked_beside)).
    pub document: Option<DocumentId>,
    /// Files the platform's shell handed over with the action: what was selected
    /// in the file manager (0012 "For other areas", G3).
    ///
    /// If there are any, and the action's operation can be done to files, it is done to these, and
    /// `document` only says in which window it was invoked (0044 section 4): ask
    /// [`is_available_for_files`](crate::StoreView::is_available_for_files) whether to offer it. For
    /// any other operation they are not used.
    pub locations: Vec<PathBuf>,
}

impl ActionContext {
    /// Invoked in this document's window.
    pub const fn of_document(document: DocumentId) -> Self {
        Self { document: Some(document), locations: Vec::new() }
    }
}

/// What a worker or the platform reports (0003 D3 and its amendments 2, 34).
/// Post it with [`StoreInbox::post`](crate::StoreInbox::post), from any thread.
#[expect(clippy::large_enum_variant, reason = "as 0003 D3 writes it; a message is moved once, from the queue into `update`")]
pub enum Message {
    /// A running job said something. First in, first out.
    JobEvent {
        /// Which job.
        job: JobId,
        /// What it said.
        event: JobEvent,
    },
    /// How far a job has got. Do not post this: use
    /// [`post_latest_progress`](crate::StoreInbox::post_latest_progress), which
    /// keeps the latest only.
    JobProgressed {
        /// Which job.
        job: JobId,
        /// The latest sample.
        progress: JobProgressSnapshot,
    },
    /// A job is over. Exactly once for each, and last.
    JobEnded {
        /// Which job.
        job: JobId,
        /// How.
        end: JobEnd,
        /// What was heard of its archive. `None`: nothing, or it had none.
        archive: Option<Box<ArchiveJobEnding>>,
    },
    /// A derivation worker is done.
    SnapshotDerived {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// From the request it answers.
        epoch: DerivationEpoch,
        /// The result.
        derived: DerivedSnapshot,
    },
    /// A derivation worker could not do what it was asked: the listing is longer
    /// than can be shown (0003 "Consequences"), or no thread was to be had. Recorded
    /// as a diagnostic; what is shown stays, and the document says until it is listed anew that it was
    /// [not read to its end](crate::PublishedListing::NotToItsEnd), unless every row is there. No ruling names this variant; 0003 asks
    /// for the message and gives it no way to the store.
    DerivationFailed {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// What happened, and what it means for the rows.
        because: String,
    },
    /// A listing names more folders that the archive does not list than get a row of their own
    /// ([`StoreTuning::unlisted_folder_rows`](crate::StoreTuning::unlisted_folder_rows)). Once for
    /// a listing, and recorded as a diagnostic (0036 section 6).
    UnlistedFoldersWithoutRows {
        /// Of which document.
        document: DocumentId,
        /// The declared collection.
        collection: CollectionId,
        /// How many have a row.
        folders: u64,
        /// The entries there were when that was enough.
        entries: u64,
    },
    /// The facts of a part have been worked out. Dropped if the part has gone out of view, or has
    /// been asked about something newer.
    FactsDerived {
        /// Of which document.
        document: DocumentId,
        /// Which part of it shows them.
        part: PartId,
        /// Of the [publication](crate::DocumentPublication::revision) that they were made of.
        revision: u64,
        /// The facts there are. One that is missing is absent.
        values: Vec<(FactId, StoredCellValue)>,
    },
    /// They could not be. Recorded as a diagnostic; what is shown stays. No ruling names this
    /// variant, as with [`DerivationFailed`](Self::DerivationFailed).
    FactsNotDerived {
        /// Of which document.
        document: DocumentId,
        /// Which part of it.
        part: PartId,
        /// What happened, and what it means for the part.
        because: String,
    },
    /// The platform noticed something about a document's file (0006 D1.3).
    DocumentFile {
        /// Which document.
        document: DocumentId,
        /// What it noticed.
        event: DocumentFileEvent,
    },
    /// The answer to a [`FindPlaces`](crate::Effect::FindPlaces): where each of its files is, in their order.
    /// Exactly one for each, within its patience. What there is no answer for by then is
    /// [`NoAnswerInTime`](PlaceNotFound::NoAnswerInTime), and the others are told all the same.
    PlacesFound {
        /// Which search.
        search: PlaceSearchId,
        /// Of each file, or why not.
        places: Vec<Result<DocumentPlace, PlaceNotFound>>,
    },
    /// How much around a document's file we may use (0010 D7.3). Once, when the
    /// document has opened, by a realiser whose platform can grant single files.
    DocumentReach {
        /// Which document.
        document: DocumentId,
        /// How much.
        reach: DocumentReach,
    },
    /// What became of a [`SettingsWrite`](crate::SettingsWrite) (0045 section 2, rule 2). Exactly
    /// one for each, from the [`SettingStorage`](crate::SettingStorage) that was handed it, in the
    /// order in which it was.
    SettingsKept {
        /// Which write.
        write: SettingsWriteNumber,
        /// Of every setting in it: what was read back, or why it was not kept.
        outcomes: Vec<(SettingId, Result<ObservedSetting, SettingNotKept>)>,
    },
    /// What the sweep at the app's start has found of a job of an earlier run (0033 section 6). The
    /// composition root posts every finding, whatever it is.
    EarlierRunSwept {
        /// What it found.
        finding: JobSweepFinding,
    },
    /// What the storage holds now, because somebody else has changed it, or because it was asked to
    /// read again (0045 section 2, rule 3). What is as it was before is no news, so everything may
    /// be in it. Of what is news, it wins.
    SettingsObserved {
        /// Of these settings.
        observed: Vec<(SettingId, ObservedSetting)>,
    },
}

/// A batch of listed entries shows as their number: thousands of records are
/// no use in a log.
impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::JobEvent { job, event: JobEvent::Entries(batch) } => f
                .debug_struct("JobEvent")
                .field("job", job)
                .field("event", &format_args!("Entries({} records)", batch.len()))
                .finish(),
            Self::JobEvent { job, event } => f.debug_struct("JobEvent").field("job", job).field("event", event).finish(),
            Self::JobProgressed { job, progress } => {
                f.debug_struct("JobProgressed").field("job", job).field("progress", progress).finish()
            }
            Self::JobEnded { job, end, archive } => f.debug_struct("JobEnded").field("job", job).field("end", end).field("archive", archive).finish(),
            Self::SnapshotDerived { document, collection, epoch, derived } => f
                .debug_struct("SnapshotDerived")
                .field("document", document)
                .field("collection", collection)
                .field("epoch", epoch)
                .field("derived", derived)
                .finish(),
            Self::DerivationFailed { document, collection, because } => f
                .debug_struct("DerivationFailed")
                .field("document", document)
                .field("collection", collection)
                .field("because", because)
                .finish(),
            Self::UnlistedFoldersWithoutRows { document, collection, folders, entries } => f
                .debug_struct("UnlistedFoldersWithoutRows")
                .field("document", document)
                .field("collection", collection)
                .field("folders", folders)
                .field("entries", entries)
                .finish(),
            Self::FactsDerived { document, part, revision, values } => f
                .debug_struct("FactsDerived")
                .field("document", document)
                .field("part", part)
                .field("revision", revision)
                .field("values", values)
                .finish(),
            Self::FactsNotDerived { document, part, because } => {
                f.debug_struct("FactsNotDerived").field("document", document).field("part", part).field("because", because).finish()
            }
            Self::DocumentFile { document, event } => {
                f.debug_struct("DocumentFile").field("document", document).field("event", event).finish()
            }
            Self::DocumentReach { document, reach } => {
                f.debug_struct("DocumentReach").field("document", document).field("reach", reach).finish()
            }
            Self::PlacesFound { search, places } => f.debug_struct("PlacesFound").field("search", search).field("places", places).finish(),
            Self::EarlierRunSwept { finding } => f.debug_struct("EarlierRunSwept").field("finding", finding).finish(),
            Self::SettingsKept { write, outcomes } => f.debug_struct("SettingsKept").field("write", write).field("outcomes", outcomes).finish(),
            Self::SettingsObserved { observed } => f.debug_struct("SettingsObserved").field("observed", observed).finish(),
        }
    }
}
