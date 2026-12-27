//! What a plan has for a case that the store names: something, or a reason for nothing (0054 section 3).

use crate::Because;

/// Something for one of several cases, or why there is nothing.
///
/// A platform that says nothing says so here, so that a silence can be told from something that was forgotten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum PlanTold<T> {
    /// This.
    Told(T),
    /// Nothing, for this reason.
    NotTold(Because),
}

impl<T> PlanTold<T> {
    /// What there is, if there is something.
    pub fn told(&self) -> Option<&T> {
        match self {
            Self::Told(told) => Some(told),
            Self::NotTold(_) => None,
        }
    }

    /// The same, and lent out.
    pub const fn as_ref(&self) -> PlanTold<&T> {
        match self {
            Self::Told(told) => PlanTold::Told(told),
            Self::NotTold(because) => PlanTold::NotTold(*because),
        }
    }

    /// The same with something else made of what there is.
    pub fn map<U>(self, change: impl FnOnce(T) -> U) -> PlanTold<U> {
        match self {
            Self::Told(told) => PlanTold::Told(change(told)),
            Self::NotTold(because) => PlanTold::NotTold(because),
        }
    }

    /// Whether nothing is told and nobody says why.
    pub fn is_unexplained(&self) -> bool {
        matches!(self, Self::NotTold(because) if because.is_empty())
    }
}
