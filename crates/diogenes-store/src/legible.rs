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
/// panic); an escape sequence, which a terminal obeys; or U+202E, which turns the letters
/// after it around, so that `txt.exe` reads as `exe.txt`.
///
/// | In the text | Shown |
/// |---|---|
/// | a line break: LF, VT, FF, CR, NEL, U+2028, U+2029 | `⏎` |
/// | any other control character, NUL and tab among them | `�` |
/// | an explicit bidirectional control: U+202A–U+202E, U+2066–U+2069 | `�` |
/// | anything else | itself |
///
/// The sign is there and not nothing: that something odd is in a name is worth seeing, and
/// two names that differ must not look the same. What stays includes the right-to-left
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

fn stand_in(character: char) -> Option<char> {
    match character {
        '\n' | '\u{B}' | '\u{C}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}' => Some(LINE_BREAK),
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => Some(NOT_SHOWABLE),
        control if control.is_control() => Some(NOT_SHOWABLE),
        _ => None,
    }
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
        ];
        for (text, expected) in shown {
            assert_eq!(legible_text(text), expected, "{text:?}");
        }
    }

    #[test]
    fn what_a_label_can_carry_is_untouched_and_not_copied() {
        for text in ["", "a b.txt", " ", "cafe\u{301}", "👩\u{200d}🚀", "تقرير\u{200f}.pdf", "bad-�.txt", "␀"] {
            assert!(matches!(legible_text(text), Cow::Borrowed(same) if same == text), "{text:?}");
        }
    }

    /// Whatever comes out can be handed to C, and going through twice changes nothing.
    #[test]
    fn nothing_is_left_that_would_need_it_again() {
        let everything: String = ('\0'..=char::MAX).collect();
        let shown = legible_text(&everything);
        assert!(!shown.chars().any(char::is_control));
        assert_eq!(legible_text(&shown), shown);
        assert_eq!(shown.chars().count(), everything.chars().count());
    }
}
