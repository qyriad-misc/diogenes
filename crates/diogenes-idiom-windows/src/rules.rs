//! The rule tables.

/// Every rule Windows's resolver applies, as data (0001 D3.1).
///
/// Tables keyed by role, prominence, group and consequence, in which every row
/// has an [`IdiomRuleId`](diogenes_plan::IdiomRuleId) and cites what shows that
/// the platform does this; not solvers, and never a heuristic on a label. A
/// parameter of the resolver and not a constant inside it, so that a caller who
/// knows better can pass altered tables.
///
/// It has no tables yet. Roadmap package M1.D adds them as public fields, and
/// their shapes with them.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WindowsIdiomRules {}

impl WindowsIdiomRules {
    /// Windows as it is: the default.
    pub const STANDARD: Self = Self {};
}
