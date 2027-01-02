//! What is hidden in a name, spelled out (0071).

use std::fmt;
use std::num::NonZeroUsize;

use crate::legible::is_noncharacter;

/// A name in which something is hidden, taken apart. `Display` is the form for the eye: `report.pdf␣`, `zero⟨U+200B⟩width`. The one for
/// the ear is made from the parts, with the words of the plan.
///
/// `Display` is for showing, and for nothing else: a name that is sorted, searched, handed to a script or used as a path is the name itself.
/// It needs no [`legible_text`](crate::legible_text) after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpelledText<'a> {
    parts: Vec<SpelledPart<'a>>,
}

/// A piece of a [`SpelledText`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpelledPart<'a> {
    /// Shows what it is. What cannot be seen in it and is at work there, such as the joiners of Persian, is still in it.
    Text(&'a str),
    /// One character that cannot be seen, so many times in a row.
    Unseen {
        /// Which.
        character: char,
        /// How often.
        count: NonZeroUsize,
    },
    /// `␣` or `⟨`, which the name has itself. Given by number, so that a sign in a spelled form is always a sign.
    OwnSign(char),
}

impl<'a> SpelledText<'a> {
    /// In the order of the name, whose every character is in one of them.
    pub fn parts(&self) -> &[SpelledPart<'a>] {
        &self.parts
    }

    /// Every part is `Unseen`: the row shows no name at all.
    pub fn nothing_is_seen(&self) -> bool {
        self.parts.iter().all(|part| matches!(part, SpelledPart::Unseen { .. }))
    }
}

impl fmt::Display for SpelledText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for part in &self.parts {
            match *part {
                SpelledPart::Text(text) => f.write_str(text)?,
                SpelledPart::Unseen { character: ' ', count } => (0..count.get()).try_for_each(|_| write!(f, "{SPACE}"))?,
                SpelledPart::Unseen { character, count } if count.get() > 1 => write!(f, "{OPENS}{}×{count}⟩", character_number(character))?,
                SpelledPart::Unseen { character, .. } | SpelledPart::OwnSign(character) => write!(f, "{OPENS}{}⟩", character_number(character))?,
            }
        }
        Ok(())
    }
}

/// The name for a space in a spelled form: U+2423, which is made for that.
const SPACE: char = '␣';
/// What a number begins with: U+27E8.
const OPENS: char = '⟨';

/// `U+200B`: what Unicode calls a character by, and what it can be looked up under.
pub fn character_number(character: char) -> String {
    format!("U+{:04X}", u32::from(character))
}

/// `name`, if something is hidden in it: a blank at its end, two blanks where one seems to be, a character without a width, one that turns
/// the letters around. `None`: nothing is hidden. That is nearly every name.
///
/// A character that cannot be seen is not hidden where it is at work, as a single space between two words is, or what joins an emoji:
/// 0071 section 2 has the table. Whoever wants something more shown adds to it here and not to [`legible_text`](crate::legible_text).
///
/// It takes the true name, never the output of `legible_text`, which has a sign already where a line breaks.
///
/// The time is linear in the name's length, whatever is in it: a name can have 65,535 bytes and the caller is the UI thread. So what stands
/// before a character is carried along and not searched for.
pub fn spelled_text(name: &str) -> Option<SpelledText<'_>> {
    if !name.chars().any(is_unseen) {
        return None;
    }
    let mut parts = Vec::new();
    let mut text_begins = 0;
    let mut before = Before { has_a_right_to_left_letter: name.chars().any(is_right_to_left_letter), ..Before::default() };
    let mut is_something_hidden = false;
    for (at, character) in name.char_indices() {
        let after = &name[at + character.len_utf8()..];
        let is_hidden = is_unseen(character) && !before.has_at_work(character, after);
        before.pass(character, is_hidden);
        if !is_hidden && character != SPACE && character != OPENS {
            continue;
        }
        if text_begins < at {
            parts.push(SpelledPart::Text(&name[text_begins..at]));
        }
        text_begins = name.len() - after.len();
        is_something_hidden |= is_hidden;
        match parts.last_mut() {
            _ if !is_hidden => parts.push(SpelledPart::OwnSign(character)),
            Some(SpelledPart::Unseen { character: last, count }) if *last == character => *count = count.saturating_add(1),
            _ => parts.push(SpelledPart::Unseen { character, count: NonZeroUsize::MIN }),
        }
    }
    if text_begins < name.len() {
        parts.push(SpelledPart::Text(&name[text_begins..]));
    }
    is_something_hidden.then_some(SpelledText { parts })
}

/// What is known of what stands before a character, and of the whole name.
#[derive(Debug, Clone, Copy, Default)]
struct Before {
    has_a_right_to_left_letter: bool,
    /// The character just before.
    last: Option<char>,
    /// The nearest that is no variation selector.
    last_but_selectors: Option<char>,
    /// Whether the nearest that is not at work without a width can be seen: a gap's neighbour.
    a_gap_has_a_neighbour: bool,
    /// U+1F3F4 is before it, with nothing but tag characters between.
    is_in_a_flag: bool,
}

impl Before {
    /// Whether `character`, which cannot be seen, does here what it is for. `after` is the rest of the name.
    fn has_at_work(&self, character: char, after: &str) -> bool {
        let is_seen = |neighbour: Option<char>| neighbour.filter(|neighbour| !is_unseen(*neighbour));
        match character {
            // Of what is without a width only the marks can be at work right after a gap. Every other one needs something that is seen before it.
            // So a run of them is gone through once, by the one gap before it.
            gap if is_ordinary_gap(gap) => {
                let neighbour = after.chars().find(|next| !(self.has_a_right_to_left_letter && is_direction_mark(*next)));
                self.a_gap_has_a_neighbour && is_seen(neighbour).is_some()
            }
            // Below are Latin, Greek, Cyrillic and Armenian, whose letters do not join.
            '\u{200C}' | '\u{200D}' | '\u{180E}' => is_seen(self.last_but_selectors).is_some_and(|joined| joined >= '\u{590}'),
            selector if is_variation_selector(selector) => is_seen(self.last).is_some_and(|varied| !varied.is_ascii_alphabetic()),
            mark if is_direction_mark(mark) => self.has_a_right_to_left_letter,
            '\u{200B}' => self.last.is_some_and(is_written_without_gaps) && after.chars().next().is_some_and(is_written_without_gaps),
            tag if is_tag(tag) => self.is_in_a_flag,
            _ => false,
        }
    }

    fn pass(&mut self, character: char, is_hidden: bool) {
        let is_at_work_without_a_width = !is_hidden && is_unseen(character) && !is_ordinary_gap(character);
        if !is_at_work_without_a_width {
            self.a_gap_has_a_neighbour = !is_unseen(character);
        }
        if !is_variation_selector(character) {
            self.last_but_selectors = Some(character);
        }
        self.is_in_a_flag = character == '\u{1F3F4}' || self.is_in_a_flag && is_tag(character);
        self.last = Some(character);
    }
}

/// It leaves no ink, or the box that stands for whatever has no picture. Whether that hides something is another question.
fn is_unseen(character: char) -> bool {
    // U+2800 is braille without a dot, and in none of Unicode's sets.
    character.is_whitespace() || character.is_control() || character == '\u{2800}' || is_noncharacter(character) || is_default_ignorable(character)
}

/// `Default_Ignorable_Code_Point` in Unicode 18.0.0
/// (<https://www.unicode.org/Public/18.0.0/ucd/DerivedCoreProperties.txt>): 17 ranges, 4,174 code points.
fn is_default_ignorable(character: char) -> bool {
    matches!(
        character,
        '\u{AD}'
            | '\u{34F}'
            | '\u{61C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF0}'..='\u{FFF8}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E0FFF}'
    )
}

/// As wide as people expect a gap to be.
fn is_ordinary_gap(character: char) -> bool {
    matches!(character, ' ' | '\u{A0}' | '\u{202F}' | '\u{3000}')
}

fn is_variation_selector(character: char) -> bool {
    matches!(character, '\u{180B}'..='\u{180D}' | '\u{180F}' | '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')
}

fn is_direction_mark(character: char) -> bool {
    matches!(character, '\u{200E}' | '\u{200F}' | '\u{61C}')
}

fn is_tag(character: char) -> bool {
    matches!(character, '\u{E0020}'..='\u{E007F}')
}

fn is_right_to_left_letter(character: char) -> bool {
    matches!(character, '\u{590}'..='\u{8FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}' | '\u{10800}'..='\u{10FFF}' | '\u{1E800}'..='\u{1EFFF}') && character.is_alphabetic()
}

/// Thai, Lao, Burmese and Khmer: U+200B stands there between words, where a line may end.
fn is_written_without_gaps(character: char) -> bool {
    matches!(character, '\u{E00}'..='\u{EFF}' | '\u{1000}'..='\u{109F}' | '\u{1780}'..='\u{17FF}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legible_text;

    fn shown(name: &str) -> Option<String> {
        spelled_text(name).map(|spelled| spelled.to_string())
    }

    /// The table of 0071 section 2.
    #[test]
    fn what_is_hidden_is_spelled_out() {
        let spelled = [
            ("   ", "␣␣␣"),
            ("report.pdf ", "report.pdf␣"),
            (" leading", "␣leading"),
            ("two  blanks", "two␣␣blanks"),
            ("\u{3000}\u{3000}\u{3000}", "⟨U+3000×3⟩"),
            ("line\nbreak", "line⟨U+000A⟩break"),
            ("a\tb", "a⟨U+0009⟩b"),
            ("esc\u{1b}[31m", "esc⟨U+001B⟩[31m"),
            ("over\u{202e}txt.exe", "over⟨U+202E⟩txt.exe"),
            ("\u{feff}first", "⟨U+FEFF⟩first"),
            ("zero\u{200b}width", "zero⟨U+200B⟩width"),
            ("Up\u{200c}date", "Up⟨U+200C⟩date"),
            ("mark\u{200f}", "mark⟨U+200F⟩"),
            ("soft\u{ad}hyphen", "soft⟨U+00AD⟩hyphen"),
            ("\u{3164}", "⟨U+3164⟩"),
            ("\u{2800}", "⟨U+2800⟩"),
            ("hair\u{200a}space", "hair⟨U+200A⟩space"),
            ("a\u{fe0f}", "a⟨U+FE0F⟩"),
            ("tag\u{e0041}", "tag⟨U+E0041⟩"),
            ("a \u{a0}b", "a␣⟨U+00A0⟩b"),
            // Noncharacters, which no font has a picture for, and two of which end a line in Qt.
            ("x\u{fdd0}y\u{fdd1}z", "x⟨U+FDD0⟩y⟨U+FDD1⟩z"),
            ("\u{fdef}\u{fffe}\u{ffff}\u{ffff}", "⟨U+FDEF⟩⟨U+FFFE⟩⟨U+FFFF×2⟩"),
            ("a\u{1fffe}b\u{10ffff}", "a⟨U+1FFFE⟩b⟨U+10FFFF⟩"),
            ("a \u{fdd0}", "a␣⟨U+FDD0⟩"),
            // Its own signs, which would else be taken for ours.
            ("a ␣ ", "a ⟨U+2423⟩␣"),
            ("⟨U+200B⟩\u{200b}", "⟨U+27E8⟩U+200B⟩⟨U+200B⟩"),
            // A word break stands between two of its letters, and not beside one.
            ("ไทย\u{200b}x", "ไทย⟨U+200B⟩x"),
            ("ไทย\u{200b}", "ไทย⟨U+200B⟩"),
            // A mark at work is no neighbour.
            ("تقرير \u{200f}", "تقرير␣\u{200f}"),
        ];
        for (name, expected) in spelled {
            assert_eq!(shown(name).as_deref(), Some(expected), "{name:?}");
        }
    }

    #[test]
    fn what_is_at_work_or_can_be_seen_is_left_alone() {
        let ordinary = [
            "",
            "a b.txt",
            "a\u{a0}b",
            "Screenshot 2026-12-31 at 9.41.07\u{202f}AM.png",
            "報告書\u{3000}最終.pdf",
            "caf\u{e9}",
            "cafe\u{301}",
            "👩\u{200d}🚀",
            "❤\u{fe0f}\u{200d}🔥.png",
            "1\u{fe0f}\u{20e3}",
            "🏴\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}",
            "می\u{200c}خواهم",
            "ශ\u{200d}රී",
            "تقرير\u{200f}.pdf",
            "\u{200e}דוח\u{200f} סופי",
            "تقرير \u{200f}نهائي",
            "ภาษา\u{200b}ไทย",
            "ភាសា\u{200b}ខ្មែរ",
            "␣␣␣",
            "⟨x⟩",
            "bad-\u{fffd}.txt",
            // Beside the noncharacters, and characters.
            "\u{fdcf}\u{fdf0}\u{fffc}",
        ];
        for name in ordinary {
            assert_eq!(spelled_text(name), None, "{name:?}");
        }
    }

    #[test]
    fn a_name_of_blanks_alone_has_nothing_to_see() {
        for name in [" ", "   ", "\u{3000} \u{200b}", "\u{2800}", "\u{ffff}"] {
            assert!(spelled_text(name).unwrap().nothing_is_seen(), "{name:?}");
        }
        for name in ["a ", " ␣"] {
            assert!(!spelled_text(name).unwrap().nothing_is_seen(), "{name:?}");
        }
    }

    /// Reads a spelled form back. What stands in it as itself stands for itself.
    fn decoded(spelled: &str) -> String {
        let mut name = String::new();
        let mut rest = spelled;
        while let Some(character) = rest.chars().next() {
            rest = &rest[character.len_utf8()..];
            match character {
                SPACE => name.push(' '),
                OPENS => {
                    let (inside, after) = rest.split_once('⟩').unwrap();
                    rest = after;
                    let (number, count) = inside.split_once('×').unwrap_or((inside, "1"));
                    let character = char::from_u32(u32::from_str_radix(number.strip_prefix("U+").unwrap(), 16).unwrap()).unwrap();
                    name.extend(std::iter::repeat_n(character, count.parse().unwrap()));
                }
                itself => name.push(itself),
            }
        }
        name
    }

    /// So that two names that differ are never spelled alike.
    #[test]
    fn every_spelled_form_says_which_name_it_is_of() {
        let awkward = ['a', ' ', '\u{200b}', '\u{200d}', '\u{200f}', 'ا', 'ก', '\u{fe0f}', '␣', '⟨', '\n', '\u{fdd0}', '\u{1F3F4}'];
        let mut spelled = 0;
        for length in 1..=5 {
            for which in 0..awkward.len().pow(length) {
                let name: String = (0..length).map(|place| awkward[which / awkward.len().pow(place) % awkward.len()]).collect();
                let Some(text) = spelled_text(&name) else { continue };
                spelled += 1;
                let shown = text.to_string();
                assert_eq!(decoded(&shown), name, "{name:?}: {shown}");
                // A label can carry it as it is, and nothing that turns letters around is left.
                assert_eq!(legible_text(&shown), shown, "{name:?}");
                let whole: usize = text.parts().iter().map(|part| match part { SpelledPart::Text(text) => text.chars().count(), SpelledPart::Unseen { count, .. } => count.get(), SpelledPart::OwnSign(_) => 1 }).sum();
                assert_eq!(whole, name.chars().count(), "{name:?}");
            }
        }
        assert!(spelled > 200_000, "{spelled}");
    }

    /// As many as the property has in Unicode 18.0.0, so that no range was copied wrong.
    #[test]
    fn the_table_has_as_many_characters_as_unicode_says() {
        assert_eq!(('\0'..=char::MAX).filter(|character| is_default_ignorable(*character)).count(), 4174);
    }
}
