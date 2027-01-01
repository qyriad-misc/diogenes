//! The store: the one place state lives, on the UI thread. What a user did
//! arrives as an intent, what a worker reports arrives as a message, `update`
//! answers with effects, and each turn hands one `StoreTurn` to the
//! realiser's change sink (0003).
//!
//! What it holds is bounded by the definition and by the user's gestures,
//! never by the size of a document: document-sized data lives in immutable
//! snapshots built on worker threads (0003 D2). It has no platform
//! dependency and may not block (0003 D2.6).
//!
//! Three of its dependencies are written exceptions to "no UI crate
//! depends on an engine crate" (0009 D4.4; 0012 E3): `diogenes-job-model`
//! (the job vocabulary views read), `diogenes-job-proto` (messages carry
//! job events, and the store provides the one `JobObserver`) and
//! `diogenes-archive-model` (entries, the seal, the backend resolution).
//! What a realiser is handed about a job is made of job-model, ui-model and
//! store types only: realisers name job types as `diogenes_store::job::…`,
//! the one place the store re-exports anything of the engine's (0012 E4, E5).
//!
//! # Who reads what
//!
//! | You are writing | Begin at |
//! |---|---|
//! | a realiser | [`UiThreadWaker`], [`StoreHandle`], [`ChangeSink`]; for a list, the module [`collection`] |
//! | an application | [`StoreApplication`], [`StoreUpdateScope`], [`EffectExecutor`]; for fact sheets [`StoreFactSource`]; to test it, [`update`] |
//! | an automation endpoint on another thread | [`StoreInbox`], [`PendingOutcome`], [`DocumentPublication`] |
//! | what remembers settings on a platform, or a page of them | [`SettingStorage`]; [`SettingsForm`] |
//! | any of these, before the others exist | [`testing`] |
//!
//! # Threads
//!
//! [`Store`] and [`StoreHandle`] stay on the UI thread, by type. [`StoreInbox`],
//! [`PendingOutcome`], [`CollectionSnapshot`] and [`DocumentPublication`] may go
//! anywhere. Nothing on the UI thread blocks; the one call that does,
//! [`PendingOutcome::wait`], panics there.
//!
//! # What is written, and what is not
//!
//! The types are 0003's, 0011's, 0012's, 0013's, 0017's, 0021's, 0029's, 0030's, 0044's, 0045's and 0066's, as amended. The turn loop,
//! opening and closing, actions and the questions they raise, operations requested
//! by name, job state and controls, declared questions, and collections from a
//! listing's records to a sorted snapshot work. The rest fails by name: a panic, an error or a
//! `# Panics` section that says which roadmap package writes it (`docs/roadmap.md`:
//! M2.G, M4.A, M6.C, M7.D).
//!
//! **"No ruling fixes this shape"** in a doc comment marks a type that a ruling
//! names without saying what is in it. It has the smallest shape its description
//! allows, and whoever first needs more of it may change it, in a "Seam change:"
//! commit.

// The store runs on the UI thread and may not block it (0003 D2.6). The
// deny-list these lints read is this crate's own `clippy.toml`;
// `cargo xtask layout --check` fails if this attribute is removed.
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]
#![deny(missing_docs)]

mod answering;
mod application;
pub mod backend;
pub mod collection;
mod diagnostic;
mod document;
mod effect;
mod fact;
mod inbox;
mod input;
mod invocation;
pub mod job;
mod job_flow;
mod job_view;
mod legible;
mod observable;
mod open;
mod prompt;
mod refusal;
mod remote;
mod setting;
mod spelled;
mod state;
mod store;
pub mod testing;
mod value;

pub use application::{
    ComputedParamRequest, DocumentObservableWriter, JobRequest, JobWork, JobWorkEntries, JobWorkKind, NoticeAnswer, ObservableWriter, OperationArguments, OperationCall,
    OperationItemOutcome, OperationItemOutcomes, OperationItemStep, OperationOrigin, OperationOutcome, OperationRefusal, OperationRefusalReason, OperationThing, StoreApplication, StoreNotice, StoreUpdateScope, StoreView,
};
pub use collection::{
    ArchiveWallClock, CellSpan, CollectionArrangement, CollectionChange, CollectionSelection, CollectionSnapshot, CollectionTransition, ColumnSet, DerivationBasis,
    DerivationEpoch, DerivationRequest, DerivationWorkers, DerivedSnapshot, EntryArrangement, EntryFact, EntryId, EntryPresentation, EntryTable,
    FilterSpec, FirstFind, FolderOnTheWay, FoundRowsLayout, NameCollations, NameOrder, PortableNaturalOrder, PrefixSearch, PrefixSearchUnavailable, RangeSummary, RowRanges, SelectedRows, SelectionEdit, SelectionMadeBy, SelectionRef,
    SelectionRevision, SelectionSummary, ShownPart, SnapshotGeneration, SnapshotRow, SortSpec, Splice, TextCollation, WallClockInUtc,
};
pub use diagnostic::{ApplicationMethod, ApplicationShare, StoreDiagnostic};
pub use document::{DocumentId, DocumentListing, DocumentOpening, OpenRequestNumber};
pub use effect::{Effect, EffectExecutor};
pub use fact::{FactBasis, FactRequest, FactSubject, FactsCancelled, NoFactSource, StoreFactSource};
pub use inbox::{StoreInbox, StoreJobObserver, UiThreadWaker};
pub use input::{ActionContext, Intent, Message, StoreInput};
pub use job_view::{OperationCompletion, OperationItemCompletion, OperationItemEnd, StoreJobEnding, StoreJobState, StoreLeftover, StoreLeftoverId, StoreLeftoverStanding};
pub use legible::{fit_for_a_tooltip, legible_text};
pub use observable::{ChangeSet, ObservableValue};
pub use open::{
    DocumentFileEvent, DocumentLocation, DocumentPlace, DocumentPlaceKnown, DocumentReach, NoFolderBeside, OpenDisposition, OpenDispositionBecause, OpenDispositionCase, OpenDispositionChoice,
    OpenDispositionPolicy, OpenDispositionSetting, OpenResolution, OpenedDocument, OperationSubject, PlaceNotFound, PlaceSearchId,
    RequestAttendance, RequestOrigin,
};
pub use prompt::{ParamSecret, ParamValue, PromptAnswer, PromptId, PromptQuestion};
pub use refusal::{RefusalHearer, StoreRefusalReport, StoreRefusedThing};
pub use remote::{AwaitedJob, DocumentPublication, PendingOutcome, PublishedListing, ReplySlot};
pub use setting::{
    NoSettingStorage, ObservedSetting, RawSetting, SettingChange, SettingChangeable, SettingChanger, SettingDefaults, SettingDefaultsProblem, SettingFormRow, SettingHandleValue, SettingKeeping, SettingNotKept,
    SettingNotSaved, SettingRefusalReason, SettingState, SettingStorage, SettingTarget, SettingValue, SettingsForm, SettingsWrite, SettingsWriteNumber, StoredSetting,
    judge_stored_setting,
};
pub use spelled::{SpelledPart, SpelledText, character_number, spelled_text};
pub use state::{AppState, StoreInstanceNonce, StoreState, update};
pub use store::{ChangeSink, Store, StoreHandle, StorePlatformRequest, StoreTuning, StoreTurn};
pub use value::{CellKind, CellValue, PhraseArguments, SharePercent, ShareReading, StoredCellKind, StoredCellValue};
