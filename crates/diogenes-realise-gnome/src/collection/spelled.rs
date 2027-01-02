//! What is hidden in the name of a row, and the rest of what a row says of itself beside what it shows (0071 section 4).

use diogenes_plan::gnome::GnomeSpelledNamePlan;
use diogenes_plan::{PlanArgument, render_label};
use diogenes_store::{SpelledPart, SpelledText, character_number, legible_text, spelled_text};
use diogenes_ui_model::PhraseDeclaration;

use super::cell::GnomeDoubtMark;
use crate::job::count;
use crate::wording::fill;

/// A [`GnomeSpelledNamePlan`] in words.
#[derive(Debug, Clone)]
pub(super) struct GnomeSpelledNameWords {
    spoken: String,
    one_space: String,
    several_spaces: String,
    one_character: String,
    several_characters: String,
}

impl GnomeSpelledNameWords {
    pub fn of(plan: &GnomeSpelledNamePlan, phrases: &[PhraseDeclaration]) -> Self {
        let GnomeSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = plan;
        let [spoken, one_space, several_spaces, one_character, several_characters] = [spoken, one_space, several_spaces, one_character, several_characters].map(|label| render_label(label, phrases));
        Self { spoken, one_space, several_spaces, one_character, several_characters }
    }

    /// "report.pdf, 1 space".
    pub fn parts(&self, spelled: &SpelledText<'_>) -> String {
        let said = |part: &SpelledPart<'_>| match *part {
            SpelledPart::Text(text) => text.to_owned(),
            SpelledPart::Unseen { character: ' ', count: times } if times.get() == 1 => self.one_space.clone(),
            SpelledPart::Unseen { character: ' ', count: times } => fill(&self.several_spaces, &[(PlanArgument::Count, &count(times.get() as u64))]),
            SpelledPart::Unseen { character, count: times } if times.get() > 1 => fill(&self.several_characters, &[(PlanArgument::Count, &count(times.get() as u64)), (PlanArgument::Number, &character_number(character))]),
            SpelledPart::Unseen { character, .. } | SpelledPart::OwnSign(character) => fill(&self.one_character, &[(PlanArgument::Number, &character_number(character))]),
        };
        spelled.parts().iter().map(said).collect::<Vec<_>>().join(", ")
    }

    /// "Spelled out: report.pdf, 1 space".
    pub fn spoken(&self, spelled: &SpelledText<'_>) -> String {
        fill(&self.spoken, &[(PlanArgument::Parts, &self.parts(spelled))])
    }
}

/// What a screen reader is told of a row: its accessible name and its description.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct GnomeRowTold {
    pub name: String,
    pub description: String,
}

impl GnomeRowTold {
    /// Of the entry called `name`. First where a search has found it, for two of one name are told apart by that; then that it is `in_doubt`; and
    /// then what is hidden in its name. A name of which nothing can be seen would be read as nothing, so that there the name itself is what is
    /// hidden: "3 spaces".
    pub fn of(name: &str, place: Option<String>, in_doubt: Option<&GnomeDoubtMark>, words: &GnomeSpelledNameWords) -> Self {
        let spelled = spelled_text(name);
        let (name, hidden) = match &spelled {
            Some(spelled) if spelled.nothing_is_seen() => (words.parts(spelled), None),
            _ => (legible_text(name).into_owned(), spelled.as_ref().map(|spelled| words.spoken(spelled))),
        };
        // Each with whether it ends with a full stop already.
        let sentences = [place.map(|place| (place, false)), in_doubt.map(|mark| (mark.meaning.clone(), mark.meaning_is_closed)), hidden.map(|hidden| (hidden, false))];
        let mut description = String::new();
        let mut is_closed = false;
        for (sentence, closes) in sentences.into_iter().flatten() {
            if !description.is_empty() {
                description.push_str(if is_closed { " " } else { ". " });
            }
            description.push_str(&sentence);
            is_closed = closes;
        }
        Self { name, description }
    }
}

/// The tooltip of the cell of the entry called `name`: `whole`, which is what the cell shows if that is cut, and what is hidden in it, a line each.
pub(super) fn tooltip_of_a_name(name: &str, whole: Option<String>) -> Option<String> {
    let lines: Vec<String> = whole.into_iter().chain(spelled_text(name).map(|spelled| spelled.to_string())).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use diogenes_plan::gnome::GnomeRowMarkPlace;
    use diogenes_plan::{Because, PlanLabel};

    use super::*;

    fn words() -> GnomeSpelledNameWords {
        let plan = GnomeSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: Because::Authored { reason: "a test has no definition a plan could be resolved from" },
        };
        GnomeSpelledNameWords::of(&plan, &[])
    }

    fn told(name: &str, place: Option<&str>, in_doubt: Option<(&str, bool)>) -> (String, String) {
        let mark = in_doubt.map(|(meaning, meaning_is_closed)| GnomeDoubtMark { icon: String::new(), place: GnomeRowMarkPlace::AfterName, meaning: meaning.to_owned(), meaning_is_closed });
        let GnomeRowTold { name, description } = GnomeRowTold::of(name, place.map(str::to_owned), mark.as_ref(), &words());
        (name, description)
    }

    fn says(name: &str, description: &str) -> (String, String) {
        (name.to_owned(), description.to_owned())
    }

    #[test]
    fn a_screen_reader_hears_what_is_hidden_in_a_name() {
        assert_eq!(told("a b.txt", None, None), says("a b.txt", ""));
        assert_eq!(told("report.pdf ", None, None), says("report.pdf ", "Spelled out: report.pdf, 1 space"));
        assert_eq!(told("over\u{202e}txt.exe", None, None), says("over\u{fffd}txt.exe", "Spelled out: over, character U+202E, txt.exe"));
        assert_eq!(told("\u{feff}\u{feff}a ␣  ", None, None), says("\u{feff}\u{feff}a ␣  ", "Spelled out: 2 times character U+FEFF, a , character U+2423, 2 spaces"));
        // What the name has in it is no argument of ours.
        assert_eq!(told("{count} {parts} ", None, None).1, "Spelled out: {count} {parts}, 1 space");
    }

    #[test]
    fn a_row_without_a_name_to_see_is_called_what_is_hidden_and_does_not_say_it_twice() {
        assert_eq!(told("   ", None, None), says("3 spaces", ""));
        assert_eq!(told(" ", None, None), says("1 space", ""));
        assert_eq!(told("\u{3000}\u{3000} ", Some("docs/"), None), says("2 times character U+3000, 1 space", "docs/"));
    }

    /// 0071 section 4, with 0061 section 6.
    #[test]
    fn where_it_is_comes_first_then_the_doubt_and_then_what_is_hidden() {
        assert_eq!(told("a ", Some("docs/"), Some(("It is in doubt", false))).1, "docs/. It is in doubt. Spelled out: a, 1 space");
        assert_eq!(told("a ", None, Some(("It is in doubt.", true))).1, "It is in doubt. Spelled out: a, 1 space", "one full stop, and not two");
        assert_eq!(told("a", Some("docs/"), Some(("It is in doubt", false))).1, "docs/. It is in doubt");
    }

    #[test]
    fn the_tooltip_has_a_line_for_what_is_cut_and_one_for_what_is_hidden() {
        assert_eq!(tooltip_of_a_name("a b.txt", None), None);
        assert_eq!(tooltip_of_a_name("a b.txt", Some("a b.txt".to_owned())).as_deref(), Some("a b.txt"));
        assert_eq!(tooltip_of_a_name("   ", None).as_deref(), Some("␣␣␣"));
        assert_eq!(tooltip_of_a_name("line\nbreak", Some("line⏎break".to_owned())).as_deref(), Some("line⏎break\nline⟨U+000A⟩break"));
    }

    /// 0065 section 4.
    #[test]
    fn whatever_a_spelled_name_takes_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;
        use crate::wording::in_slots::{assert_filled, label_of};

        let plan = GnomeSpelledNamePlan {
            spoken: label_of(&Slot::NAME_SPELLED_OUT),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: label_of(&Slot::SEVERAL_SPACES),
            one_character: label_of(&Slot::HIDDEN_CHARACTER),
            several_characters: label_of(&Slot::SEVERAL_HIDDEN_CHARACTERS),
            because: Because::Authored { reason: "a test" },
        };
        let words = GnomeSpelledNameWords::of(&plan, &[]);
        for (slot, name) in [(Slot::SEVERAL_SPACES, "   "), (Slot::HIDDEN_CHARACTER, "\u{3000}"), (Slot::SEVERAL_HIDDEN_CHARACTERS, "\u{3000}\u{3000}")] {
            let spelled = spelled_text(name).unwrap();
            assert_filled(&slot, &words.parts(&spelled));
            assert_filled(&Slot::NAME_SPELLED_OUT, &words.spoken(&spelled));
        }
    }
}
