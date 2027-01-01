//! One collection of one document in a `GtkColumnView`, a folder at a time
//! (0010 D4; 0003 D5, D6, D9).
//!
//! | Type | What it is |
//! |---|---|
//! | [`GnomeCollectionAdapter`] | Owns the view and the model; replays the store's transitions; the only thing that makes the model signal |
//! | [`GnomeCollectionModel`] | The one GObject that is `GListModel`, `GtkSelectionModel` and `GtkSectionModel` |
//! | [`GnomeRowObject`] | What GTK is given for a row: who the entry is, and nothing about it |
//! | [`GnomeListColumns`] | Which columns there are and in what order; the only place that hears of a change |
//! | [`GnomeCellFormat`] | How a typed value reads on GNOME |
//!
//! The toolkit owns gestures and the store owns facts. A click on a header, a
//! selected row and an activated one are dispatched as intents. The rows change
//! when the store's transition comes back, and nothing here sorts, filters or
//! remembers a selection (0003 "Consequences").
//!
//! # For the shell that hosts it (M1.K)
//!
//! - One adapter for each collection part of each document's window. Make it when
//!   the window is made; it reads its first state from the store itself.
//! - Put [`GnomeCollectionAdapter::widget`] in the window. It scrolls, and brings
//!   its own `GtkScrolledWindow`.
//! - Call [`GnomeCollectionAdapter::apply`] once in *every* turn, from
//!   `ChangeSink::apply`, where that says "apply the transitions", also when the turn
//!   has no transition: the folder shown, the header's arrow and an edit of the
//!   selection from elsewhere are found by comparing.
//! - Drop it with the window. It holds a `StoreHandle`; the store holds nothing of it.
//! - Select All is `widget.activate_action("list.select-all", None)` on
//!   [`GnomeCollectionAdapter::column_view`], or Ctrl+A, which GTK binds.

mod adapter;
mod arrangement;
mod cell;
mod columns;
mod format;
mod found;
mod model;
mod row;
mod spelled;
mod steady;

pub use adapter::{GnomeCollectionAdapter, GnomeCollectionAdapterParts, LONGEST_SPLICE_IN_ONE_SIGNAL};
pub use arrangement::GnomeListColumns;
pub use format::{GnomeCellFormat, GnomeClockFormat};
pub use model::{GnomeCollectionModel, GnomeRowObjectCensus};
pub use row::GnomeRowObject;
pub use steady::GnomeSteadyList;
