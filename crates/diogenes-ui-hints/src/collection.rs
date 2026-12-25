//! Hints about collections of items and the facts shown beside them.

/// How the items of a collection relate to each other.
///
/// Not how they are shown: no platform may be required to show a tree. A plan
/// presents a hierarchical collection as an outline or a folder at a time
/// (0002 D5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionShape {
    /// Items side by side; none contains another.
    Flat,
    /// Items may contain items. A `Browser` scene of such a collection must
    /// declare a location part, so that a platform which shows one folder at a
    /// time has a way to move between them (0002 D5.3).
    Hierarchical,
}

/// How much a column matters to someone looking at the collection (0002 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnStanding {
    /// It says *which* item this is. Exactly one column per collection does:
    /// it carries the item's icon, is the tree column where there is a tree,
    /// and is what type-select matches.
    Identifying,
    /// Worth showing before the user has asked for anything.
    ShownByDefault,
    /// Useful to some users some of the time: they can ask for it.
    AvailableOnRequest,
}

/// Whose facts a detail part shows (0002 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailSubject {
    /// Always the document's.
    Document,
    /// The selected items'. Nothing selected, nothing to show.
    Selection,
    /// The selected items', or the document's while nothing is selected. What
    /// Ark's information panel does (0002 "What was checked").
    SelectionElseDocument,
}
