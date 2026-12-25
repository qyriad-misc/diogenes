//! Which window a new document takes (0021 item 4).
//!
//! The one thing besides ids, provenance and wording that the plans share, and no common
//! "concrete UI" type: it evaluates a datum of the plan, a [`DocumentPlacementPlan`], against
//! the windows there are. The rule is stated here once, so that no realiser holds it, and
//! tested here, where no toolkit is needed.
//!
//! Generic over what a document is called, because this crate does not know the store.

/// Where a document goes that somebody asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum DocumentPlacement {
    /// Beside what is there already, in the same window.
    SameWindow,
    /// Not beside another document. An empty window is as good as a new one.
    WindowOfItsOwn,
}

/// What a platform does with new documents, for the two cases in which there is a choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct DocumentPlacementPlan {
    /// One that was asked for in a window that has a document.
    pub asked_in_a_window: DocumentPlacement,
    /// The second and later ones of a request for several.
    pub rest_of_a_request: DocumentPlacement,
}

impl DocumentPlacementPlan {
    /// A window for each document, whoever asks: the only answer where a window holds one.
    pub const ONE_EACH: Self =
        Self { asked_in_a_window: DocumentPlacement::WindowOfItsOwn, rest_of_a_request: DocumentPlacement::WindowOfItsOwn };
}

/// One window that can hold documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HousedWindow<'a, D> {
    /// Those it holds. One that has left the store and is still shown is among them.
    pub documents: &'a [D],
    /// A prompt that is still open (`StoreView::prompts`) is shown in it.
    pub is_asking: bool,
}

/// A document without a window, and what is known of how it came to be asked for: the
/// store's `DocumentOpening`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentToPlace<'a, D> {
    /// The document that was given up for it.
    pub instead_of: Option<D>,
    /// The document in whose window it was asked for.
    pub asked_beside: Option<D>,
    /// Those of the same request that have been placed already.
    pub asked_with: &'a [D],
}

/// Where it goes. `window` counts into the windows that were given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacedIn<D> {
    /// In the place of a document that was given up, its tab's position included.
    InsteadOf {
        /// The window.
        window: usize,
        /// The one that gives way.
        document: D,
    },
    /// Beside the documents of this window.
    AddedTo {
        /// The window.
        window: usize,
    },
    /// In this window, which has none.
    Empty {
        /// The window.
        window: usize,
    },
    /// In a window that has to be made.
    NewWindow,
}

/// Which window a new document takes. The first row that applies decides (0021 item 4):
///
/// | # | If | Then |
/// |---|---|---|
/// | 1 | a window holds the one it is there instead of | that one's place |
/// | 2 | it was asked for beside a document that a window holds, and the plan says `SameWindow` | that window |
/// | 3 | a window holds one it was asked for with, and the plan says `SameWindow` for the rest of a request | that window |
/// | 4 | a window is empty and not asking anything | that window |
/// | 5 | otherwise | a new one |
///
/// `windows` begins with the one in front. Carry an answer out before asking about the next
/// document: it changes which windows are empty, and what holds what.
///
/// A document that is open already is not placed: the store asks for its window to be brought
/// forward.
pub fn place_document<D: Copy + PartialEq>(plan: DocumentPlacementPlan, new: &DocumentToPlace<'_, D>, windows: &[HousedWindow<'_, D>]) -> PlacedIn<D> {
    let holding = |document: D| windows.iter().position(|window| window.documents.contains(&document));

    if let Some(document) = new.instead_of
        && let Some(window) = holding(document)
    {
        return PlacedIn::InsteadOf { window, document };
    }
    if plan.asked_in_a_window == DocumentPlacement::SameWindow
        && let Some(window) = new.asked_beside.and_then(holding)
    {
        return PlacedIn::AddedTo { window };
    }
    if plan.rest_of_a_request == DocumentPlacement::SameWindow
        && let Some(window) = new.asked_with.iter().find_map(|document| holding(*document))
    {
        return PlacedIn::AddedTo { window };
    }
    match windows.iter().position(|window| window.documents.is_empty() && !window.is_asking) {
        Some(window) => PlacedIn::Empty { window },
        None => PlacedIn::NewWindow,
    }
}
