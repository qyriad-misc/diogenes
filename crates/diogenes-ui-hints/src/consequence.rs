//! Hints about what follows from doing something: what an operation costs, and
//! what each answer to a question commits the user to.

/// What performing an operation can cost the user.
///
/// This states a consequence and never says "confirm". Platforms disagree
/// about when to ask first (Apple reserves the destructive style for what
/// people did not deliberately choose, GNOME prefers undo and confirms only
/// what cannot be undone, Ark confirms), so a definition that said "ask" would
/// have chosen for all four (0002 D2, "Why"). Each plan says, per action,
/// either how the user is asked or that they are not, and why (0002 D7.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationConsequence {
    /// Nothing the user had is lost.
    Benign,
    /// Something the user had is gone afterwards.
    Destructive {
        /// Whether, and how, they can get it back.
        reversal: OperationReversal,
    },
}

/// How a user gets back what a destructive operation took.
///
/// There is no undo member in v1. The decision that implements undo adds it,
/// and because planners match this enum exhaustively, doing so is a compile
/// error in four places, on purpose (0002 D2.2, Deferred 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationReversal {
    /// It went to the platform's trash or recycle bin.
    RecoverableFromTrash,
    /// They do not.
    Irreversible,
}

/// What choosing an answer to a declared question means.
///
/// A platform's button-role table turns this into order, emphasis, keyboard
/// default and wording; no destructive choice is ever the default (0002 D7,
/// D10.4 C12). The label is what the answer *says*; this is what it *does*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionChoiceRole {
    /// Go ahead with what was asked about.
    Proceed,
    /// Go ahead, and lose something by it. Never what dismissing the question
    /// may resolve to (0002 D7.3).
    ProceedDestructively,
    /// Go ahead in another way.
    Alternative,
    /// Say no to this, and carry on with whatever led to the question.
    Decline,
    /// Say no to this and to whatever led to the question.
    Cancel,
}
