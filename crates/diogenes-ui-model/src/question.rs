//! The questions an app itself may ask.

use diogenes_ui_hints::QuestionChoiceRole;

use crate::{ChoiceId, MessageKey, PhraseKey, PlatformSet, QuestionId};

/// A question only this app would think to ask.
///
/// Of the kinds of question a user can meet, this is the only one declared
/// (0002 D7). Gathering an operation's parameters is derived from its `params`
/// and the action's bindings; asking about something destructive is derived
/// from the operation's consequence, and each platform decides whether to; a
/// question a running job has is the job's. **If a question here says "are you
/// sure", it is in the wrong place** (0002 D7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestionDeclaration {
    /// Which question this is.
    pub id: QuestionId,
    /// The question, or the matter it is about: "Unknown Species". Where it is
    /// worded as a question it ends in its question mark, in both casings:
    /// "Replace File?" (0015 D2).
    pub heading: PhraseKey,
    /// What the user needs to know to answer it.
    pub body: Option<MessageKey>,
    /// The answers. Their order on screen is the platform's, from their roles.
    pub choices: &'static [QuestionChoiceDeclaration],
    /// What closing the question without answering means: one of the choices,
    /// and always the least destructive (0002 D7.3).
    pub if_dismissed: ChoiceId,
    /// Where it is asked at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl QuestionDeclaration {
    /// A question without a body. Its heading, its choices and what dismissing
    /// it means must be stated.
    pub const fn new(id: QuestionId) -> Self {
        Self {
            id,
            heading: PhraseKey::UNSTATED,
            body: None,
            choices: &[],
            if_dismissed: ChoiceId::UNSTATED,
            offered_on: PlatformSet::ALL,
        }
    }
}

/// One answer to a declared question (0002 D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestionChoiceDeclaration {
    /// Which answer this is, among its question's.
    pub id: ChoiceId,
    /// What it says: a verb the user can act on, not "Yes".
    pub label: PhraseKey,
    /// What giving it means.
    pub role: QuestionChoiceRole,
    /// Where it can be given at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl QuestionChoiceDeclaration {
    /// An alternative. Its label must be stated; state its role too, since
    /// nothing can notice that it was forgotten.
    pub const fn new(id: ChoiceId) -> Self {
        Self { id, label: PhraseKey::UNSTATED, role: QuestionChoiceRole::Alternative, offered_on: PlatformSet::ALL }
    }
}
