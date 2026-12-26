//! One collection of one document in a `QTreeView` (0004 D5.2; 0003 D5, D6, D9).
//!
//! | Type | What it is |
//! |---|---|
//! | [`KdeCollectionAdapter`] | Owns the model; replays the store's transitions; the only thing that makes the model signal |
//! | `KdeCollectionRows` | Answers Qt's questions from the snapshot that is shown, also halfway through a change |
//! | `KdeCollectionColumns` | The header: widths, which columns, and whose click asks for another order |
//! | [`KdeCellFormat`] | How a typed value reads on KDE |
//!
//! The toolkit owns gestures and the store owns facts. A click on a header, a
//! selected row and an activated one are dispatched as intents. The rows change
//! when the store's transition comes back, and nothing here sorts or filters. The
//! selection is Qt's (`QItemSelectionModel`), and the store has a copy of what the
//! user did to it (0003 D6.2).
//!
//! # For the shell that hosts it
//!
//! - One adapter for each collection part of each document's window. It reads its
//!   first state from the store itself.
//! - Call [`KdeCollectionAdapter::apply`] once in *every* turn, from
//!   `ChangeSink::apply`, also when the turn has no transition: the header's arrow
//!   and an edit of the selection from elsewhere are found by comparing.
//! - Drop it when the document has left the window. The view then shows nothing.
//!
//! # Not written yet
//!
//! Expanding branches (`KdeCollectionExtent::Tree`) and showing one folder at a time
//! (`OneFolder`) come with the first plan that has either (roadmap M3.C). The rows
//! below a parent are answered and changed already; which are open is not reported.

mod adapter;
mod cells;
mod columns;
mod rows;

pub use adapter::{KdeCollectionAdapter, KdeCollectionAdapterParts};
pub use cells::KdeCellFormat;
