//! Wording: what things are called, and what the user is told.

use crate::{MessageKey, PhraseKey, PlatformSet};

/// What something is *called*: a command, a column, a heading. In the two
/// casings platforms need, because one platform's "Extract To" is another's
/// "Extract to".
///
/// What the user is *told*, in whole sentences, is a [`MessageDeclaration`].
///
/// A phrase is words only: no ellipsis, no mnemonic marker (`&Open`,
/// `_Open`), no trailing punctuation. Whether a label ends in "…" depends on
/// the platform's rule and on what invoking it does there, so each plan adds
/// it (0002 D3.2, D8.1).
///
/// The one exception is a question's heading, which ends in the question mark
/// it is asked with ("Replace File?"), in both casings. That mark is part of
/// what is said: all four platforms keep it and none adds it. A phrase that
/// has one can be nothing but a question's heading (0015 D2).
///
/// Both casings are written out, in every locale; nothing computes one from
/// the other, because no rule for doing so survives a proper noun or a second
/// language. Arguments are named, `{document}`, and are supplied as typed values
/// that each platform formats its own way (0002 D8.1).
///
/// v1 is English only, and this table is the catalogue (0002 D8.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhraseDeclaration {
    /// What the rest of the definition calls it.
    pub key: PhraseKey,
    /// As a title: "Extract To".
    pub title_style: &'static str,
    /// As a sentence: "Extract to".
    pub sentence_style: &'static str,
    /// The letter that would best serve as its access key. A hint: the plan
    /// resolves clashes, and a platform may not use access keys at all.
    pub access_key: Option<char>,
    /// For translators: what it is and where it appears. "Noun, not a verb."
    pub note: &'static str,
    /// Where it is used at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl PhraseDeclaration {
    /// A phrase whose wording is still to be written. An unwritten casing is
    /// reported as a problem.
    pub const fn new(key: PhraseKey) -> Self {
        Self { key, title_style: "", sentence_style: "", access_key: None, note: "", offered_on: PlatformSet::ALL }
    }
}

/// Something the user is *told*, in whole sentences: what a question is about,
/// what a condition means, what a setting changes (0015 D2).
///
/// Written once, as it would stand in running text: capitalised as a sentence,
/// with the punctuation of every sentence, the last included. There is no
/// title casing, because no platform sets a sentence in one, and no access key,
/// because nothing is invoked by it.
///
/// Written out in full because taking the final full stop away can be done by
/// rule and putting one in cannot. GNOME's plan takes it from a message of one
/// sentence, since its guidelines want none there; the other three keep it.
/// Realisers show what the plan says.
///
/// Arguments are as in a phrase: `{count}`, a typed value that each platform
/// formats its own way (0002 D8.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageDeclaration {
    /// What the rest of the definition calls it.
    pub key: MessageKey,
    /// The sentences.
    pub text: &'static str,
    /// For translators: when the user is told this, and what the arguments are.
    pub note: &'static str,
    /// Where it is used at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl MessageDeclaration {
    /// A message whose text is still to be written. An empty one is reported
    /// as a problem.
    pub const fn new(key: MessageKey) -> Self {
        Self { key, text: "", note: "", offered_on: PlatformSet::ALL }
    }
}

/// What one thing of a kind is called, and what several are: "archive",
/// "archives".
///
/// Two phrases, because no rule turns one into the other (0002 D1). A language
/// with more than two plural forms will need more than this; that waits for
/// the decision on translation (0002 Deferred 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NounPhrase {
    /// What exactly one is called.
    pub one: PhraseKey,
    /// What any other number of them is called.
    pub many: PhraseKey,
}

impl NounPhrase {
    pub(crate) const UNSTATED: Self = Self { one: PhraseKey::UNSTATED, many: PhraseKey::UNSTATED };
}
