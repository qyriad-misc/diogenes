//! When a placeholder is shown, which all four plans say in the same words.

use diogenes_ui_model::{ObservableId, PlaceholderCondition};

/// When what stands in for content is there (0025 item 1).
///
/// Shared, unlike the rest of a plan's nouns, because it is about the store and
/// not about a toolkit. It is evaluated for one window or tab at a time.
/// Placeholders are tried in the order of the plan, and the first whose condition
/// holds is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum PlanPlaceholderCondition {
    /// The window or tab holds no document, whatever else is open: what the
    /// realiser knows by itself.
    NoDocument,
    /// While this declared observable holds, read with the document that is shown.
    While(ObservableId),
}

impl From<PlaceholderCondition> for PlanPlaceholderCondition {
    fn from(declared: PlaceholderCondition) -> Self {
        match declared {
            PlaceholderCondition::NoDocument => Self::NoDocument,
            PlaceholderCondition::While(observable) => Self::While(observable.id()),
        }
    }
}
