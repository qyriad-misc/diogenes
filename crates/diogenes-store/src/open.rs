//! Opening: where a document lives, where a request came from, and what "open
//! this" means (0006 D1; 0012 C7; 0013).

use std::fmt;
use std::path::{Path, PathBuf};

use diogenes_ui_model::{AppDefinition, ChoiceId, Setting, SettingType};

use crate::job::JobPromptRoute;
use crate::{DocumentId, EntryId, OperationOrigin, StoreView};

/// Where an open document lives. Not every document has a file a user can point
/// at (0006 D1.2).
///
/// The path is as whoever asked gave it, and whole: it is what is opened, what is shown, and what files are put
/// beside. Two that are not equal can be one document, if both lead to one [place](DocumentPlace), and two that
/// are equal can be two, if one is a link that leads elsewhere by now (0066 section 1). So do not compare them to
/// find out whether something is open already: ask for it to be opened, and hear.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DocumentLocation {
    /// A file.
    File(PathBuf),
    /// An archive opened from inside another open archive. The bytes sit in a
    /// temporary extraction that the user must never be shown as a place.
    Nested {
        /// The document it was opened from.
        outer: DocumentId,
        /// Which of that document's entries it is.
        entry: EntryId,
    },
}

impl DocumentLocation {
    /// The folder that its file is in, if files can be put there: "beside the document" (0042
    /// section 1). `reach` is what [`StoreView::reach`] says of a document that is open, and `None`
    /// of a file that is not. Asks the disk nothing.
    ///
    /// # Errors
    ///
    /// Why there is none. What is told a person is the app's to say, which has a word for the document.
    pub fn folder_beside(&self, reach: Option<DocumentReach>) -> Result<&Path, NoFolderBeside> {
        let Self::File(path) = self else { return Err(NoFolderBeside::InsideAnotherDocument) };
        if reach == Some(DocumentReach::SingleFileGrant) {
            return Err(NoFolderBeside::OnlyTheFileWasGranted);
        }
        // Of a bare file name it is the empty path, which names no folder.
        path.parent().filter(|folder| !folder.as_os_str().is_empty()).ok_or(NoFolderBeside::PathHasNoFolder)
    }
}

/// Where a file is, as its system resolves and spells it: no link, no `..`, the capitals that are stored (0066
/// section 2). Two paths with one place are one document.
///
/// To be compared, here and by a job that is held to it (0068 section 2). Never opened, never shown, and nothing
/// is put beside it: on Windows it has a form that nobody writes, and on macOS it may not be a path that this app
/// was allowed to open.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentPlace(PathBuf);

impl DocumentPlace {
    /// Of a path that the function has given back which the workers use as well, or a job stops because of a
    /// difference that there is not.
    pub fn as_resolved_by_the_system(path: PathBuf) -> Self {
        Self(path)
    }

    /// For the job that is held to it, and for a log.
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

/// Why a file has no [`DocumentPlace`]. It is then compared by its path as it was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceNotFound {
    /// Nothing is there. Whoever opens it says so.
    NothingThere,
    /// The disk did not say within [`StoreTuning::place_patience`](crate::StoreTuning::place_patience), or too many
    /// others are still being waited for.
    NoAnswerInTime,
    /// The system refused, in its words.
    Refused(String),
}

/// For a log: it goes on after "because".
impl fmt::Display for PlaceNotFound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingThere => f.write_str("nothing was there"),
            Self::NoAnswerInTime => f.write_str("the disk did not say in time where it is"),
            Self::Refused(words) => write!(f, "the system did not say where it is: {words}"),
        }
    }
}

/// What the store knows of the place of an open document ([`StoreView::place`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentPlaceKnown {
    /// It is on its way, and is waited for by whatever needs it.
    BeingAskedFor,
    /// It is there.
    Found(DocumentPlace),
    /// It could not be found out, and is not asked for again while the document stays where it is.
    NotFound(PlaceNotFound),
}

/// Which [`FindPlaces`](crate::Effect::FindPlaces). Assigned by the store and never reused. No ruling fixes this
/// shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlaceSearchId(pub(crate) u64);

/// Why there is no folder beside a document. It has no `Display`: the sentence is the app's, which
/// can say "archive".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoFolderBeside {
    /// It is inside another one, and where its bytes are is never shown to anybody.
    InsideAnotherDocument,
    /// We were given that one file: [`DocumentReach::SingleFileGrant`].
    OnlyTheFileWasGranted,
    /// Its path is that of no file in a folder: a root, or a bare name.
    PathHasNoFolder,
}

/// What "open this" means: a decision, not a fact about the file (0006 D1.2).
/// [`OpenDispositionPolicy`] makes it; no realiser does.
///
/// What the two extracting ones do exactly is not ruled (0013 Deferred 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenDisposition {
    /// Show it: a document and its window.
    Browse,
    /// Extract all of it next to itself, and open no window.
    ExtractBeside,
    /// Extract all of it where "smart extract" decides, and open no window.
    ExtractSmart,
    /// Ask the person which.
    Ask,
}

/// Facts a platform reports about the file behind a document (0006 D1.2).
/// Hints, never authority: the store verifies by job before believing any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentFileEvent {
    /// The file is now here. The document's location follows at once.
    MovedTo(PathBuf),
    /// Something else may have written it.
    ContentsMayHaveChanged,
    /// It is not there any more.
    Vanished,
}

/// How much of the file system around a document this app may use (0010 D7.3).
///
/// A realiser whose platform can grant single files reports it once per
/// document, as [`Message::DocumentReach`](crate::Message::DocumentReach).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentReach {
    /// The archive's own folder is usable: extract beside it, find sibling volumes.
    FolderReachable,
    /// We were given one file. It can be replaced; nothing beside it can be seen or made.
    SingleFileGrant,
}

/// Where a request that is not one of our own windows' actions came from
/// (0012 C7; `Clipboard` by 0010 D5.4). Stated by the entry point that received
/// the request, and passed on unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestOrigin {
    /// A double click, "Open With", or a verb of ours in the file manager,
    /// however it is delivered (the command line included).
    FileManager,
    /// The platform's *own* open panel sent the open, as AppKit's does. Our own
    /// Open action is an invoked action and has no origin (0013 C10.1).
    OpenPanel,
    /// A recent-documents list.
    Recents,
    /// The platform is putting back the windows of the last session.
    Restoration,
    /// A script, a command line that says nothing else, or a designed verb.
    Automation,
    /// Files were dropped on us, or entries dragged out.
    DragAndDrop,
    /// Entries copied here are being pasted elsewhere. Apart from
    /// `DragAndDrop` because it may come long after the copy.
    Clipboard,
}

/// Whether there is a person to be asked something (0012 C7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestAttendance {
    /// Someone is there.
    Attended,
    /// Nobody is: whatever would be asked must be decided without asking.
    Unattended,
}

impl RequestOrigin {
    /// Follows from the origin and from nothing else: not from which intent
    /// carried it, and not from its having come from another thread (0012 C7.3).
    pub const fn attendance(self) -> RequestAttendance {
        match self {
            Self::Automation => RequestAttendance::Unattended,
            Self::FileManager | Self::OpenPanel | Self::Recents | Self::Restoration | Self::DragAndDrop | Self::Clipboard => {
                RequestAttendance::Attended
            }
        }
    }
}

impl RequestOrigin {
    /// Whether a person has just done this, and would wonder if nothing came of it (0030 item 3).
    /// Other than [`attendance`](Self::attendance): when a session is put back somebody may be
    /// there to be asked, and has not asked for anything.
    pub const fn is_a_gesture(self) -> bool {
        match self {
            Self::Automation | Self::Restoration => false,
            Self::FileManager | Self::OpenPanel | Self::Recents | Self::DragAndDrop | Self::Clipboard => true,
        }
    }
}

impl RequestAttendance {
    /// How a job started for such a request puts its questions.
    pub const fn prompt_route(self) -> JobPromptRoute {
        match self {
            Self::Attended => JobPromptRoute::Interactive,
            Self::Unattended => JobPromptRoute::Unattended,
        }
    }
}

/// What a request names as what an operation is to be done to (0044 section 1).
///
/// Which of these an operation takes is its declared
/// [`target`](diogenes_ui_model::OperationDeclaration::target). One that does not fit it is refused,
/// before anything is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationSubject {
    /// The app, or nothing in particular.
    Application,
    /// Something that is open. For an operation on the application it only says in whose window it
    /// was asked for.
    Document(DocumentId),
    /// Files, each with its whole path, whether or not they are open here: only for an operation that is
    /// [`DocumentOrFiles`](diogenes_ui_model::OperationTarget::DocumentOrFiles). Nothing is opened for them.
    ///
    /// It is done to each by itself, in this order, and answered as
    /// [`ForEach`](crate::OperationCompletion::ForEach), also for a list of one. A file that is named
    /// twice is two. One that is open is that document, by whichever path it is named
    /// ([`OperationThing::Document`](crate::OperationThing::Document)).
    Files(Vec<PathBuf>),
}

impl OperationSubject {
    /// The document, if it is one that is named.
    pub const fn document(&self) -> Option<DocumentId> {
        match self {
            Self::Document(document) => Some(*document),
            Self::Application | Self::Files(_) => None,
        }
    }
}

/// What came of asking for a document (0013 C10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenedDocument {
    /// Nothing is open at the location, and nothing was opened.
    NotOpen,
    /// It was open before this request. Its listing exists or is on its way.
    AlreadyOpen(DocumentId),
    /// Created by this request. It has no listing until the app starts a `List`
    /// job.
    Created(DocumentId),
}

impl OpenedDocument {
    /// The document, whether or not it is new.
    pub const fn id(self) -> Option<DocumentId> {
        match self {
            Self::NotOpen => None,
            Self::AlreadyOpen(document) | Self::Created(document) => Some(document),
        }
    }
}

/// How an open was resolved: what it means, and which document is concerned
/// (0013 C10).
///
/// `Browse` with `NotOpen` is one of two cases: an archive inside an archive whose
/// outer document has closed (0013 Deferred 1), or the app is being ended. There is nothing to
/// do in either, and the store has recorded it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenResolution {
    /// What is to be done.
    pub disposition: OpenDisposition,
    /// The document at that location, if there is one. Only `Browse` makes one.
    pub document: OpenedDocument,
}

/// What "open this" means when the request does not say (0013). Pure.
///
/// One adjustable cell and not a table over origins, because only a file
/// manager has a rival convention: a panel, a recent item or a restored window
/// plainly means "show me this".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDispositionPolicy {
    /// For a file the platform's file manager hands us and that is not open yet.
    pub from_file_manager: OpenDisposition,
}

/// What the policy decides on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDispositionCase {
    /// Who is asking.
    pub origin: OperationOrigin,
    /// What the request itself said, if it did.
    pub asked: Option<OpenDisposition>,
    /// Is the location open already?
    pub already_open: bool,
}

/// What the policy decided, and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDispositionChoice {
    /// The decision.
    pub disposition: OpenDisposition,
    /// The row of 0013's table that made it.
    pub because: OpenDispositionBecause,
}

/// Why an open means what it means (0013).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenDispositionBecause {
    /// The request said so.
    AskedFor,
    /// It is open: bring it forward.
    AlreadyOpen,
    /// The policy's cell for file managers.
    FileManagerPolicy,
    /// Nothing suggests anything but showing it.
    PlainOpen,
    /// It should have been asked, and nobody is there.
    NobodyToAsk,
}

impl OpenDispositionPolicy {
    /// Show it, whoever asks.
    pub const STANDARD: Self = Self { from_file_manager: OpenDisposition::Browse };

    /// 0013's table: the first row that matches decides, and then an `Ask`
    /// that nobody is there to answer becomes `Browse`, which writes nothing.
    pub const fn choose(&self, case: OpenDispositionCase) -> OpenDispositionChoice {
        let (disposition, because) = match (case.asked, case.already_open, case.origin) {
            (Some(asked), _, _) => (asked, OpenDispositionBecause::AskedFor),
            (None, true, _) => (OpenDisposition::Browse, OpenDispositionBecause::AlreadyOpen),
            (None, false, OperationOrigin::Requested { origin: RequestOrigin::FileManager }) => {
                (self.from_file_manager, OpenDispositionBecause::FileManagerPolicy)
            }
            (None, false, OperationOrigin::Invoked { .. } | OperationOrigin::Requested { .. }) => {
                (OpenDisposition::Browse, OpenDispositionBecause::PlainOpen)
            }
        };

        match (disposition, case.origin.attendance()) {
            (OpenDisposition::Ask, RequestAttendance::Unattended) => {
                OpenDispositionChoice { disposition: OpenDisposition::Browse, because: OpenDispositionBecause::NobodyToAsk }
            }
            _ => OpenDispositionChoice { disposition, because },
        }
    }
}

/// The setting in which a person says what "open this" means when the file manager says it (0013;
/// 0045 section 6), and what each of its choices comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDispositionSetting {
    /// Which setting.
    pub from_file_manager: Setting<ChoiceId>,
    /// Every one of its choices, whichever platform offers it.
    pub means: &'static [(ChoiceId, OpenDisposition)],
}

impl OpenDispositionSetting {
    pub(crate) fn assert_covers(&self, definition: &AppDefinition) {
        let setting = self.from_file_manager;
        let choices = match definition.settings.find(setting.id()).map(|declared| declared.value) {
            Some(SettingType::Choice(choices)) => choices,
            other => panic!("{setting:?} is to say what opening from a file manager means, and is declared {other:?} and not as a choice"),
        };
        let missing = choices.iter().find(|choice| self.meaning(choice.id).is_none());
        assert!(missing.is_none(), "{setting:?} offers {missing:?}, and nothing says what opening an archive means then");
    }

    fn meaning(&self, choice: ChoiceId) -> Option<OpenDisposition> {
        self.means.iter().find(|(known, _)| *known == choice).map(|(_, disposition)| *disposition)
    }

    pub(crate) fn policy(&self, view: StoreView<'_>) -> OpenDispositionPolicy {
        let chosen = self.meaning(view.setting(self.from_file_manager));
        OpenDispositionPolicy { from_file_manager: chosen.unwrap_or(OpenDispositionPolicy::STANDARD.from_file_manager) }
    }
}

impl Default for OpenDispositionPolicy {
    fn default() -> Self {
        Self::STANDARD
    }
}
