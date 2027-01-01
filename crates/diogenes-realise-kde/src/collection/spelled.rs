//! What is hidden in the name of a row, in words (0071 section 4).

use diogenes_plan::kde::KdeSpelledNamePlan;
use diogenes_plan::render_label;
use diogenes_store::{SpelledPart, SpelledText, character_number};
use diogenes_ui_model::PhraseDeclaration;

use super::KdeCellFormat;
use crate::wording::fill;

/// A [`KdeSpelledNamePlan`] in words.
#[derive(Debug)]
pub(super) struct KdeSpelledNameWords {
    spoken: String,
    one_space: String,
    several_spaces: String,
    one_character: String,
    several_characters: String,
}

impl KdeSpelledNameWords {
    pub(super) fn of(plan: &KdeSpelledNamePlan, phrases: &[PhraseDeclaration]) -> Self {
        let KdeSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = plan;
        let [spoken, one_space, several_spaces, one_character, several_characters] = [spoken, one_space, several_spaces, one_character, several_characters].map(|label| render_label(label, phrases));
        Self { spoken, one_space, several_spaces, one_character, several_characters }
    }

    /// "report.pdf, 1 space".
    pub(super) fn parts(&self, spelled: &SpelledText<'_>, format: &KdeCellFormat) -> String {
        let said = |part: &SpelledPart<'_>| {
            let (words, character, times) = match *part {
                SpelledPart::Text(text) => return text.to_owned(),
                SpelledPart::Unseen { character: ' ', count } if count.get() == 1 => return self.one_space.clone(),
                SpelledPart::Unseen { character: ' ', count } => (&self.several_spaces, ' ', count.get()),
                SpelledPart::Unseen { character, count } if count.get() > 1 => (&self.several_characters, character, count.get()),
                SpelledPart::Unseen { character, .. } | SpelledPart::OwnSign(character) => (&self.one_character, character, 1),
            };
            fill(words, |name| match name {
                "count" => Some(format.count(times as u64)),
                "number" => Some(character_number(character)),
                _ => None,
            })
        };
        spelled.parts().iter().map(said).collect::<Vec<_>>().join(", ")
    }

    /// "Spelled out: report.pdf, 1 space".
    pub(super) fn spoken(&self, spelled: &SpelledText<'_>, format: &KdeCellFormat) -> String {
        fill(&self.spoken, |name| (name == "parts").then(|| self.parts(spelled, format)))
    }
}
