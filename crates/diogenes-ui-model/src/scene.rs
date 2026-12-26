//! Scenes: typed shapes of window, built from shared parts.

use diogenes_ui_hints::{DetailSubject, SemanticIcon};

use crate::{
    ActionId, ActionRelevance, CollectionId, DocumentKindId, FactSheetId, MessageKey, Observable, ObservableId, OperationId, ParamId, PartId, PhraseKey,
    PlatformSet, SceneId,
};

/// A kind of window, by what it is *for*.
///
/// The set of shapes is closed and matched exhaustively by every planner. An
/// app picks a shape and fills its slots; it cannot compose a scene the library
/// has no shape for. A new shape is a library change, and the compiler then
/// names every planner that must handle it (0002 D5.1). About and Settings are
/// not scenes, and there is no progress scene (0002 D6).
///
/// Every part of a scene has a node in every platform's plan, even if only to
/// say that it is not realised there and why (0002 D5.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    clippy::large_enum_variant,
    reason = "a definition holds a handful of scenes in a `static`; there is no heap to box the larger one on"
)]
pub enum SceneDeclaration {
    /// A window for finding one's way through a collection.
    Browser(BrowserSceneDeclaration),
    /// A window for reading facts.
    FactSheet(FactSheetSceneDeclaration),
}

impl SceneDeclaration {
    /// Which scene this is, whatever its shape.
    pub const fn id(&self) -> SceneId {
        match self {
            Self::Browser(scene) => scene.id,
            Self::FactSheet(scene) => scene.id,
        }
    }

    /// Where it exists at all, whatever its shape (0001 D1.3).
    pub const fn offered_on(&self) -> PlatformSet {
        match self {
            Self::Browser(scene) => scene.offered_on,
            Self::FactSheet(scene) => scene.offered_on,
        }
    }
}

/// A window whose purpose is one collection of a document (0002 D5).
///
/// The slots are the relations: the location navigates *the* collection, the
/// filter narrows it, the detail describes what is selected in it. A part
/// without its relation cannot be written (0002 D5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrowserSceneDeclaration {
    /// Which scene this is.
    pub id: SceneId,
    /// The kind of document it shows.
    pub document: DocumentKindId,
    /// The collection it is for.
    pub collection: CollectionPart,
    /// Where in the collection the view is. Required if the collection is
    /// hierarchical, since no platform has to show a tree (0002 D5.3).
    pub location: Option<LocationPart>,
    /// A way to narrow the collection by typing.
    pub filter: Option<FilterPart>,
    /// Facts beside the collection.
    pub detail: Option<DetailPart>,
    /// What stands in for the collection when there is none.
    pub placeholders: &'static [PlaceholderPart],
    /// What stands in for the collection when the document could not be read.
    pub unreadable: Option<UnreadablePart>,
    /// What is said over the collection when other programs may show another one.
    pub in_doubt: Option<ContentsInDoubtPart>,
    /// Lasting conditions worth telling the user about.
    pub notices: &'static [NoticePart],
    /// Regions written by hand per platform.
    pub hand_written: &'static [HandWrittenPart],
    /// The actions relevant while this scene is in front, most important first
    /// (0002 D4.1–D4.2). What one does *to the selection* belongs in the
    /// collection part's list.
    pub actions: &'static [ActionRelevance],
    /// Where the scene exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl BrowserSceneDeclaration {
    /// A browser with nothing but its collection. The document and the
    /// collection part must be stated.
    pub const fn new(id: SceneId) -> Self {
        Self {
            id,
            document: DocumentKindId::UNSTATED,
            collection: CollectionPart::new(PartId::UNSTATED),
            location: None,
            filter: None,
            detail: None,
            placeholders: &[],
            unreadable: None,
            in_doubt: None,
            notices: &[],
            hand_written: &[],
            actions: &[],
            offered_on: PlatformSet::ALL,
        }
    }
}

/// Labelled facts about one document, and nothing else: Properties (0002 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactSheetSceneDeclaration {
    /// Which scene this is.
    pub id: SceneId,
    /// The kind of document the facts are about.
    pub document: DocumentKindId,
    /// The facts. The same part type a browser has, so each platform has one
    /// piece of code that shows a fact sheet (0002 D5.1).
    pub detail: DetailPart,
    /// The actions relevant while this scene is in front, most important first
    /// (0002 D4.1–D4.2).
    pub actions: &'static [ActionRelevance],
    /// Where the scene exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl FactSheetSceneDeclaration {
    /// A fact sheet window without actions. The document and the detail part
    /// must be stated.
    pub const fn new(id: SceneId) -> Self {
        Self {
            id,
            document: DocumentKindId::UNSTATED,
            detail: DetailPart::new(PartId::UNSTATED),
            actions: &[],
            offered_on: PlatformSet::ALL,
        }
    }
}

/// The entries of a collection, to be browsed, selected and acted on
/// (0002 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollectionPart {
    /// Which part this is.
    pub id: PartId,
    /// The collection whose items it shows.
    pub collection: CollectionId,
    /// What "open this" means for an item. The gesture that says it (double
    /// click, single click, Return) is the platform's.
    pub activation: ActionId,
    /// What one does *to* the selection, most important first: what a context
    /// menu is made from (0002 D4.1–D4.2).
    pub selection_actions: &'static [ActionRelevance],
    /// What dragging items out to another app does, if it does anything.
    pub drag_out: Option<DragOutDeclaration>,
    /// What dropping files here does, if it does anything.
    pub drop_in: Option<DropInDeclaration>,
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl CollectionPart {
    /// Items that can be browsed and selected, and no more. The collection and
    /// the activation must be stated.
    pub const fn new(id: PartId) -> Self {
        Self {
            id,
            collection: CollectionId::UNSTATED,
            activation: ActionId::UNSTATED,
            selection_actions: &[],
            drag_out: None,
            drop_in: None,
            offered_on: PlatformSet::ALL,
        }
    }
}

/// "Dragging items out of here is this operation, done to them, into where they
/// are dropped" (0002 D5).
///
/// It names an operation and not an action, because the gesture supplies what
/// an action would ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DragOutDeclaration {
    /// The operation the drop performs.
    pub performs: OperationId,
    /// Its parameter that is where the items were dropped.
    pub destination: ParamId,
    /// Its parameter that is the items.
    pub entries: ParamId,
    /// Where dragging out does this at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

/// "Dropping files here is this operation, done with them" (0002 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DropInDeclaration {
    /// The operation the drop performs.
    pub performs: OperationId,
    /// Its parameter that is the files dropped.
    pub sources: ParamId,
    /// Where dropping does this at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

/// Where in a hierarchical collection the view is, and the means to go
/// elsewhere (0002 D5).
///
/// A platform that shows the collection as an outline plans this as not
/// realised there, and says so (0002 D5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocationPart {
    /// Which part this is.
    pub id: PartId,
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl LocationPart {
    /// A location part, everywhere.
    pub const fn new(id: PartId) -> Self {
        Self { id, offered_on: PlatformSet::ALL }
    }
}

/// A text narrowing of the collection (0002 D5; the store's `FilterSpec`).
/// What the standard role Find reveals and focuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilterPart {
    /// Which part this is.
    pub id: PartId,
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl FilterPart {
    /// A filter part, everywhere.
    pub const fn new(id: PartId) -> Self {
        Self { id, offered_on: PlatformSet::ALL }
    }
}

/// Labelled typed facts about a subject (0002 D5).
///
/// In a browser it may become an inspector or an information panel, in a fact
/// sheet scene it is the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailPart {
    /// Which part this is.
    pub id: PartId,
    /// Whose facts.
    pub describes: DetailSubject,
    /// Which facts.
    pub facts: FactSheetId,
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl DetailPart {
    /// Facts about the document. Which facts must be stated.
    pub const fn new(id: PartId) -> Self {
        Self { id, describes: DetailSubject::Document, facts: FactSheetId::UNSTATED, offered_on: PlatformSet::ALL }
    }

    /// Facts about what is selected, and none while nothing is. Which facts must be stated.
    pub const fn of_the_selection(id: PartId) -> Self {
        Self { describes: DetailSubject::Selection, ..Self::new(id) }
    }

    /// Whose facts it shows at this moment.
    ///
    /// For the store, which has them worked out and may not name the hint that this is read from
    /// (0025 item 5.2; 0017 item 3).
    pub const fn describes_now(&self, anything_is_selected: bool) -> DetailDescribes {
        match (self.describes, anything_is_selected) {
            (DetailSubject::Document, _) | (DetailSubject::SelectionElseDocument, false) => DetailDescribes::TheDocument,
            (DetailSubject::Selection | DetailSubject::SelectionElseDocument, true) => DetailDescribes::TheSelection,
            (DetailSubject::Selection, false) => DetailDescribes::Nothing,
        }
    }
}

/// Whose facts a [`DetailPart`] shows at one moment (0025 item 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailDescribes {
    /// Nobody's: it is about the selection, and nothing is selected.
    Nothing,
    /// The document's.
    TheDocument,
    /// Those of what is selected.
    TheSelection,
}

/// What stands in for content when there is none, and the way out
/// (0002 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceholderPart {
    /// Which part this is.
    pub id: PartId,
    /// When there is no content, for this reason. Several are tried in the order
    /// declared, and the first that holds is shown.
    pub shown_when: PlaceholderCondition,
    /// What is missing.
    pub heading: PhraseKey,
    /// What that means, or what to do, where the heading does not say it.
    pub explanation: Option<MessageKey>,
    /// What its picture should make a user think of.
    pub icon: SemanticIcon,
    /// The one action that gets the user out of here. This is where an action
    /// matters most, whatever its prominence elsewhere (0002 D4.1).
    pub way_out: Option<ActionId>,
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl PlaceholderPart {
    /// A placeholder with no explanation and no way out. When it is shown, and
    /// its heading, must be stated.
    pub const fn new(id: PartId) -> Self {
        Self {
            id,
            shown_when: PlaceholderCondition::While(Observable::new(ObservableId::UNSTATED)),
            heading: PhraseKey::UNSTATED,
            explanation: None,
            icon: SemanticIcon::Document,
            way_out: None,
            offered_on: PlatformSet::ALL,
        }
    }
}

/// When a placeholder stands in for content (0025 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceholderCondition {
    /// The window or tab holds no document, whatever else is open.
    NoDocument,
    /// While this holds: of the document that is shown, if it is a
    /// [document's](crate::ObservableScope::OfADocument).
    While(Observable<bool>),
}

/// What stands in for a document's contents when they could not be read (0020
/// item 1). A placeholder, but for two things the app cannot declare: when, which
/// is a fact about one document and which the store knows
/// (`StoreView::listing`), and the explanation, which is what the failure says of
/// itself.
///
/// Its picture is the platform's for an error. Whether it is a page in the
/// document's window, a message along the top or an alert in place of any window
/// is the platform's too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnreadablePart {
    /// Which part this is.
    pub id: PartId,
    /// That it could not be opened, in the app's word for a document: "Could Not
    /// Open Archive". Above the failure's own words, so it gives no reason.
    pub heading: PhraseKey,
    /// The heading where some of the contents were read and are shown, and more
    /// were not. That must be said, or a part is taken for the whole.
    pub incomplete: PhraseKey,
    /// The one action that gets the user out of here, as of a placeholder.
    pub way_out: Option<ActionId>,
    /// What someone who knows better can do about it all the same (0024 item 3). It is
    /// offered only where the failure says that there is a way past
    /// (`JobFailure::way_past`), and beside `way_out`, never in its place.
    ///
    /// An action that is named here and nowhere else is placed here and nowhere else: no
    /// menu, menu bar or toolbar owes it a place
    /// ([`AppDefinition::is_only_a_way_past`](crate::AppDefinition::is_only_a_way_past)).
    pub way_past: Option<ActionId>,
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl UnreadablePart {
    /// One with no way out and none past. Its two headings must be stated.
    pub const fn new(id: PartId) -> Self {
        Self { id, heading: PhraseKey::UNSTATED, incomplete: PhraseKey::UNSTATED, way_out: None, way_past: None, offered_on: PlatformSet::ALL }
    }
}

/// Why the contents shown may not be what other programs show (0031 item 3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentsDoubt {
    /// The document says two things about what is in it, and a program that believes the
    /// other one shows that.
    DescribedInMoreThanOneWay,
    /// It was called damaged by one that reads such documents, and opened by another.
    OpenedThoughDamaged,
}

/// Above contents that other programs may show differently (0024 item 3), for as long as the
/// document is open. When, and which of its messages, is the store's to say
/// (`StoreView::contents_doubt`): it is a fact about how the document was read, and the app has
/// no part in it. That is why this is no [`NoticePart`].
///
/// It has no action. Nothing can be done about it here; it is there to be known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentsInDoubtPart {
    /// Which part this is.
    pub id: PartId,
    /// For [`ContentsDoubt::DescribedInMoreThanOneWay`], in the app's word for a document.
    pub described_in_more_than_one_way: MessageKey,
    /// For [`ContentsDoubt::OpenedThoughDamaged`]. That it is damaged is one reader's judgement.
    pub opened_though_damaged: MessageKey,
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl ContentsInDoubtPart {
    /// Its messages must be stated.
    pub const fn new(id: PartId) -> Self {
        Self { id, described_in_more_than_one_way: MessageKey::UNSTATED, opened_though_damaged: MessageKey::UNSTATED, offered_on: PlatformSet::ALL }
    }

    /// What it says for that reason.
    pub const fn message(&self, doubt: ContentsDoubt) -> MessageKey {
        match doubt {
            ContentsDoubt::DescribedInMoreThanOneWay => self.described_in_more_than_one_way,
            ContentsDoubt::OpenedThoughDamaged => self.opened_though_damaged,
        }
    }
}

/// A lasting condition the user should know about: this archive is read-only.
/// Not an event; something that merely happened has no part (0002 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoticePart {
    /// Which part this is.
    pub id: PartId,
    /// While the condition lasts. An app's observable shows it in every window, a
    /// document's in that document's.
    pub shown_when: Observable<bool>,
    /// What the condition is.
    pub message: MessageKey,
    /// The one action that would end it, if there is one (0002 D4.1).
    pub remedy: Option<ActionId>,
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl NoticePart {
    /// A notice without a remedy. When it is shown, and its message, must be
    /// stated.
    pub const fn new(id: PartId) -> Self {
        Self {
            id,
            shown_when: Observable::new(ObservableId::UNSTATED),
            message: MessageKey::UNSTATED,
            remedy: None,
            offered_on: PlatformSet::ALL,
        }
    }
}

/// A region written by hand per platform: the labelled trapdoor, for content
/// the vocabulary has no words for (0002 D5; 0001 D5, layer 4).
///
/// Its toolkit code lives in each platform's binary crate and is registered
/// under this part's id. A platform where the part is offered and no code is
/// registered fails at start-up, naming the part (0002 D5.5). One that appears
/// on all four platforms for the same purpose is a part the vocabulary should
/// have had (0002 "Revisit if").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandWrittenPart {
    /// Which part this is.
    pub id: PartId,
    /// What it is for, and why the vocabulary could not say it.
    pub purpose: &'static str,
    /// The only observables it may read.
    pub reads: &'static [ObservableId],
    /// The only actions it may invoke.
    pub invokes: &'static [ActionId],
    /// Where the part exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl HandWrittenPart {
    /// A region that reads nothing and invokes nothing. State its purpose.
    pub const fn new(id: PartId) -> Self {
        Self { id, purpose: "", reads: &[], invokes: &[], offered_on: PlatformSet::ALL }
    }
}
