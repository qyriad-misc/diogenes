//! Who hears that something was refused (0030): the caller who waits for the answer, or the person
//! who made the gesture, or the log alone.

use std::fmt;

use crate::{DocumentId, DocumentLocation, OperationRefusal, OperationRefusalReason};

/// Who is told of a refusal, besides the log, which has every one (0030 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalHearer {
    /// Whoever waits for the answer. *Instead of* the person: an entry point that says a person
    /// asked, and waits, has said that it will tell them.
    Caller,
    /// The person who made the gesture, by [`StoreTurn::refusals`](crate::StoreTurn::refusals).
    Person,
    /// Nobody.
    LogAlone,
}

impl RefusalHearer {
    /// The only place that decides it.
    ///
    /// Not by [`attendance`](crate::RequestOrigin::attendance), which says whether somebody can be
    /// *asked*: whoever has the windows of the last session put back is there, and has not just
    /// done anything that they would expect an answer to (0030 "Why not `attendance()`").
    pub const fn of(has_caller: bool, is_a_gesture: bool, reason: OperationRefusalReason) -> Self {
        match (has_caller, is_a_gesture, reason) {
            (true, _, _) => Self::Caller,
            (false, false, _) => Self::LogAlone,
            // It is not known that anything went wrong.
            (false, true, OperationRefusalReason::AnswerLost) => Self::LogAlone,
            (
                false,
                true,
                OperationRefusalReason::Undeclared
                | OperationRefusalReason::BadArgument { .. }
                | OperationRefusalReason::BadSubject
                | OperationRefusalReason::NoComputedValue { .. }
                | OperationRefusalReason::NotNow
                // Also of one that was changed and could not be saved: they would find it gone.
                | OperationRefusalReason::Setting { .. },
            ) => Self::Person,
        }
    }
}

/// What a person is to be told of one gesture (0030 items 2 and 4): one alert, however much was
/// refused.
///
/// It is an event and not state. It is in one turn, asks nothing, and the store keeps nothing of
/// it: from then on it is the realiser's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreRefusalReport {
    /// The document in whose window the gesture was made. `None`: it came from outside. If it has
    /// closed by now, tell the person in a window of its own, and never over another of ours that
    /// happens to be open.
    pub beside: Option<DocumentId>,
    /// In the order asked. Never empty.
    pub refused: Vec<StoreRefusedThing>,
}

/// One thing that was not done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreRefusedThing {
    /// What it was to be done to. Filled in by the library, never by the app.
    pub about: Option<DocumentLocation>,
    /// Why not. Show its `message` for [`NotNow`](OperationRefusalReason::NotNow) and
    /// [`NoComputedValue`](OperationRefusalReason::NoComputedValue), and for a
    /// [`Setting`](OperationRefusalReason::Setting) unless it is
    /// [`Undeclared`](crate::SettingRefusalReason::Undeclared), through
    /// [`legible_text`](crate::legible_text). For the others it was written for whoever wrote the
    /// call, and the plan has words for a person (0030 item 3).
    ///
    /// Of a setting that was [`NotKept`](crate::SettingRefusalReason::NotKept) do not say that it
    /// was not done: it was, and it is about a setting and not about what is open, so if the
    /// settings are on the screen it belongs over them.
    pub refusal: OperationRefusal,
}

/// For a log: what it was to be done to, and the app's own words.
impl fmt::Display for StoreRefusedThing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.about {
            Some(DocumentLocation::File(path)) => write!(f, "“{}”: {}", path.display(), self.refusal.message),
            // Its temporary file is never to be shown as a place (0006 D1.2).
            Some(DocumentLocation::Nested { .. }) => write!(f, "an archive inside another archive: {}", self.refusal.message),
            None => f.write_str(&self.refusal.message),
        }
    }
}
