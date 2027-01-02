//! What is hidden in the name of a row, in words (0071 section 4).

use diogenes_plan::kde::KdeSpelledNamePlan;
use diogenes_plan::{PlanArgument, render_label};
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
        self.parts_counted(spelled, |times| format.count(times))
    }

    fn parts_counted(&self, spelled: &SpelledText<'_>, count_in_words: impl Fn(u64) -> String) -> String {
        let said = |part: &SpelledPart<'_>| {
            let (words, character, times) = match *part {
                SpelledPart::Text(text) => return text.to_owned(),
                SpelledPart::Unseen { character: ' ', count } if count.get() == 1 => return self.one_space.clone(),
                SpelledPart::Unseen { character: ' ', count } => (&self.several_spaces, ' ', count.get()),
                SpelledPart::Unseen { character, count } if count.get() > 1 => (&self.several_characters, character, count.get()),
                SpelledPart::Unseen { character, .. } | SpelledPart::OwnSign(character) => (&self.one_character, character, 1),
            };
            fill(words, |argument| match argument {
                PlanArgument::Count => Some(count_in_words(times as u64)),
                PlanArgument::Number => Some(character_number(character)),
                _ => None,
            })
        };
        spelled.parts().iter().map(said).collect::<Vec<_>>().join(", ")
    }

    /// "Spelled out: report.pdf, 1 space".
    pub(super) fn spoken(&self, spelled: &SpelledText<'_>, format: &KdeCellFormat) -> String {
        self.spoken_with(&self.parts(spelled, format))
    }

    fn spoken_with(&self, parts: &str) -> String {
        fill(&self.spoken, |argument| (argument == PlanArgument::Parts).then(|| parts.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0065 section 4.
    #[test]
    fn whatever_a_spelled_name_takes_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;
        use diogenes_store::spelled_text;

        let words = KdeSpelledNameWords {
            spoken: Slot::NAME_SPELLED_OUT.text_with_all(),
            one_space: "1 space".to_owned(),
            several_spaces: Slot::SEVERAL_SPACES.text_with_all(),
            one_character: Slot::HIDDEN_CHARACTER.text_with_all(),
            several_characters: Slot::SEVERAL_HIDDEN_CHARACTERS.text_with_all(),
        };
        for (slot, name) in [(Slot::SEVERAL_SPACES, "   "), (Slot::HIDDEN_CHARACTER, "\u{3000}"), (Slot::SEVERAL_HIDDEN_CHARACTERS, "\u{3000}\u{3000}")] {
            let parts = words.parts_counted(&spelled_text(name).unwrap(), |times| times.to_string());
            crate::wording::in_slots::assert_filled(&slot, &parts);
            crate::wording::in_slots::assert_filled(&Slot::NAME_SPELLED_OUT, &words.spoken_with(&parts));
        }
    }
}
