//! Text from outside, made fit to be shown on one line (0007 D6; 0020 item 6).

use std::borrow::Cow;

/// What stands for a character that cannot be shown: the sign that decoding puts for
/// bytes that are no character, so that a person learns one sign and not two.
const NOT_SHOWABLE: char = '\u{FFFD}';

/// What stands for a line break: the sign Pango shows for one in a label of one line, and
/// so GNOME's Files.
const LINE_BREAK: char = '\u{23CE}';

/// `text` as a label can show it without deceiving anybody or falling over.
///
/// **Every string that an archive, a path or a job's report had a hand in goes through this
/// on its way to a toolkit, a title and a log included.** A name is data. It may hold a
/// NUL, at which a C string ends (Qt cuts the text short there, and the GLib bindings
/// panic); an escape sequence, which a terminal obeys; U+202E, which turns the letters
/// after it around, so that `txt.exe` reads as `exe.txt`; or U+FDD0, which ends a line in Qt.
///
/// | In the text | Shown |
/// |---|---|
/// | a line break: LF, VT, FF, CR, NEL, U+2028, U+2029 | `⏎` |
/// | any other control character, NUL and tab among them | `�` |
/// | an explicit bidirectional control: U+202A–U+202E, U+2066–U+2069 | `�` |
/// | a noncharacter: U+FDD0–U+FDEF, and the last two code points of every plane | `�` |
/// | anything else | itself |
///
/// The sign is there and not nothing: that something odd is in a name is worth seeing. What it
/// is, [`spelled_text`](crate::spelled_text) says. Two names that differ can still look the same
/// here: by a blank at the end, by the two forms of "é", by letters of another script. What stays includes the right-to-left
/// *letters*, and the marks U+200E, U+200F and U+061C, without which some names in Arabic
/// and Hebrew are misread: none of them reorders Latin letters.
///
/// It is for showing only. The name itself is unchanged in the snapshot, which is what
/// sorting, filtering, scripts and jobs read.
pub fn legible_text(text: &str) -> Cow<'_, str> {
    if text.chars().all(|character| stand_in(character).is_none()) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.chars().map(|character| stand_in(character).unwrap_or(character)).collect())
}

/// The most characters of one text in a tooltip. A name that a disk can hold has 255 bytes, and is whole here in every form, for the longest that it can be
/// spelled out is 2,040: a control character in each byte, and no two alike beside each other.
const LONGEST_IN_A_TOOLTIP: usize = 2048;

/// `text`, which is fit to be shown, without its middle if it is longer than a tooltip can carry.
///
/// A name in an archive can have 65,535 bytes. GTK makes a surface for a tooltip as high as all of its text, Cairo cannot draw on one of more than 32,767
/// pixels, and **GTK then falls over, and the app with it**; Qt covers the screen.
pub fn fit_for_a_tooltip(text: &str) -> Cow<'_, str> {
    // No text has more characters than bytes.
    if text.len() <= LONGEST_IN_A_TOOLTIP || text.chars().count() <= LONGEST_IN_A_TOOLTIP {
        return Cow::Borrowed(text);
    }
    let half = LONGEST_IN_A_TOOLTIP / 2;
    let start = text.char_indices().nth(half).map_or(text.len(), |(at, _)| at);
    let end = text.char_indices().nth_back(half - 2).map_or(0, |(at, _)| at);
    Cow::Owned(format!("{}…{}", &text[..start], &text[end..]))
}

fn stand_in(character: char) -> Option<char> {
    match character {
        '\n' | '\u{B}' | '\u{C}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}' => Some(LINE_BREAK),
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => Some(NOT_SHOWABLE),
        control if control.is_control() => Some(NOT_SHOWABLE),
        // What Unicode advises for one that comes from outside (core specification, 23.7).
        never_one if is_noncharacter(never_one) => Some(NOT_SHOWABLE),
        _ => None,
    }
}

/// One of the 66 code points that Unicode gives to no character, now or later, and leaves to programs for marks of their own: U+FDD0–U+FDEF, and
/// the last two of each of the 17 planes. They are valid in UTF-8, so a name can have them, and a program that gets one may take it for its
/// own mark: Qt's documents begin a frame with U+FDD0 and end it with U+FDD1.
pub(crate) fn is_noncharacter(character: char) -> bool {
    matches!(character, '\u{FDD0}'..='\u{FDEF}') || u32::from(character) & 0xFFFE == 0xFFFE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_label_cannot_carry_has_a_sign_in_its_place() {
        let shown = [
            ("nul\0hidden.exe", "nul�hidden.exe"),
            ("line\nbreak", "line⏎break"),
            ("a\r\nb\u{85}c\u{2028}d\u{2029}e", "a⏎⏎b⏎c⏎d⏎e"),
            ("\u{1b}[31mred\u{7f}\u{9b}\t", "�[31mred���"),
            // Read by anyone who looks as `right-to-left-exe.txt`.
            ("right-to-left-\u{202e}txt.exe", "right-to-left-�txt.exe"),
            ("\u{2067}a\u{2069}\u{202a}b\u{202c}", "�a��b�"),
            // Qt would end the line at the first two.
            ("a\u{fdd0}b\u{fdd1}c\u{fdef}d\u{fffe}e\u{ffff}f\u{1fffe}g\u{10ffff}", "a�b�c�d�e�f�g�"),
        ];
        for (text, expected) in shown {
            assert_eq!(legible_text(text), expected, "{text:?}");
        }
    }

    #[test]
    fn what_a_label_can_carry_is_untouched_and_not_copied() {
        for text in ["", "a b.txt", " ", "cafe\u{301}", "👩\u{200d}🚀", "تقرير\u{200f}.pdf", "bad-�.txt", "␀", "\u{fdcf}\u{fdf0}\u{fffc}\u{1fffd}"] {
            assert!(matches!(legible_text(text), Cow::Borrowed(same) if same == text), "{text:?}");
        }
    }

    /// Whatever comes out can be handed to C, and going through twice changes nothing.
    #[test]
    fn nothing_is_left_that_would_need_it_again() {
        let everything: String = ('\0'..=char::MAX).collect();
        let shown = legible_text(&everything);
        assert!(!shown.chars().any(|character| character.is_control() || is_noncharacter(character)));
        assert_eq!(legible_text(&shown), shown);
        assert_eq!(shown.chars().count(), everything.chars().count());
    }

    /// As many as Unicode has, for good (D14 and 23.7 of the core specification).
    #[test]
    fn there_are_66_noncharacters() {
        assert_eq!(('\0'..=char::MAX).filter(|character| is_noncharacter(*character)).count(), 66);
    }

    #[test]
    fn a_tooltip_has_all_of_what_a_disk_can_hold_and_both_ends_of_the_rest() {
        let longest_spelled: String = "\u{1}\u{2}".repeat(127) + "\u{1}";
        let spelled = crate::spelled_text(&longest_spelled).unwrap().to_string();
        assert_eq!(spelled.chars().count(), 2040);
        assert!(matches!(fit_for_a_tooltip(&spelled), Cow::Borrowed(_)));
        assert!(matches!(fit_for_a_tooltip(&"ß".repeat(2048)), Cow::Borrowed(_)));
        let cut = fit_for_a_tooltip(&("a".repeat(40_000) + &"ß".repeat(12_000))).into_owned();
        assert_eq!(cut, "a".repeat(1024) + "…" + &"ß".repeat(1023));
        assert_eq!(cut.chars().count(), 2048);
    }
}
