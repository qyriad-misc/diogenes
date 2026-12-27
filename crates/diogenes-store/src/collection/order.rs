//! The order of names: a platform's own where it has one, and one of ours.

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use diogenes_archive_model::case_folded;
use unicode_normalization::char::{canonical_combining_class, decompose_canonical};
use unicode_normalization::{IsNormalized, UnicodeNormalization as _, is_nfc_quick};

/// How the rows of a collection compare, whatever column they are sorted by (0045 section 6).
///
/// It holds for every open document, because it says what somebody is used to. By which column and in
/// which direction is one document's, and is the [`SortSpec`](super::SortSpec).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CollectionArrangement {
    /// Folders before everything else, in either direction of the sort, as in Files and Dolphin. (In Ark
    /// they come last when the order is turned round: 0048 amendment 13.) Only where entries are in folders: side by side
    /// ([`EntryArrangement::SideBySide`](super::EntryArrangement::SideBySide)) it does nothing.
    pub folders_first: bool,
    /// How two names compare.
    pub names: NameOrder,
}

/// Which order of names: what a person chooses between (0045 Deferred 2; 0048 section 5). Whether `2` comes
/// before `10` or after it is what people disagree about, and Dolphin asks them that too. Letters go one way in
/// both, and which way is the program's to say: [`NameCollations`] has one order for each.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NameOrder {
    /// A run of digits is the number it writes, so `2` comes before `10`.
    #[default]
    NumbersByValue,
    /// Digit by digit, so that `10` comes before `2`: for names that are no numbers but have digits in
    /// them, such as checksums.
    DigitByDigit,
}

/// One way with letters and marks, and two ways with digits: what the derivation workers sort names by
/// ([`EntryPresentation::collations`](super::EntryPresentation::collations)).
///
/// **Two names without a digit 0–9 stand the same way round in both.** The setting that chooses between them promises
/// something about digits and nothing else, so with a platform's order as one half and ours as the other, "10
/// before 2" would move `#notes#` too. Whoever brings a platform's own brings both, and holds them with
/// [`assert_name_collations_are_a_pair`](crate::testing::assert_name_collations_are_a_pair) (0048 section 5).
#[derive(Debug, Clone)]
pub struct NameCollations {
    /// For [`NameOrder::NumbersByValue`].
    pub numbers_by_value: Arc<dyn TextCollation>,
    /// For [`NameOrder::DigitByDigit`].
    pub digit_by_digit: Arc<dyn TextCollation>,
}

impl NameCollations {
    /// Ours: [`PortableNaturalOrder`], and the same with digits as characters like any other.
    pub fn portable() -> Self {
        Self { numbers_by_value: Arc::new(PortableNaturalOrder), digit_by_digit: Arc::new(PortableDigitByDigitOrder) }
    }

    /// The one that this choice stands for.
    pub fn of(&self, order: NameOrder) -> &Arc<dyn TextCollation> {
        match order {
            NameOrder::NumbersByValue => &self.numbers_by_value,
            NameOrder::DigitByDigit => &self.digit_by_digit,
        }
    }
}

/// A platform's own order of names, as a sort key (0003 Deferred 1).
///
/// `key` is appended to; two keys compared byte by byte order as the platform's
/// file manager orders the two names. Called on derivation workers, once per
/// text per sort: a comparator called through FFI some 2 × 10⁷ times would be
/// too slow. One is half of a pair: [`NameCollations`].
///
/// Names with equal keys are put in the order of their code points, and those
/// that are the same in the order the archive lists them: a key need not tell
/// every two names apart.
pub trait TextCollation: Send + Sync + fmt::Debug {
    /// Appends the key of `text`.
    fn sort_key(&self, text: &str, key: &mut Vec<u8>);
}

/// The core's own order (0003 Deferred 1). The same on every platform, in every locale, and nobody's
/// exact habit.
///
/// Read from left to right, the first difference decides:
///
/// - **Digits.** A run of the digits 0–9 counts as the number it writes, so `2`
///   comes before `10`, however long the run is. Leading zeros do not count:
///   `007` is 7. A number stands where a digit stands in ASCII, after a space and
///   most punctuation and before letters. Digits of other scripts are characters
///   like any other; a sign, a decimal point or a thousands separator is not part
///   of a number.
/// - **Case** does not count, by Unicode's case folding without any language's
///   exceptions: `É` is `é`, `ß` is `ss`, and a Turkish `I` is `i`.
/// - **`/`** comes before everything, so that where whole paths are shown what is
///   in `a/` stays together, ahead of `a-b`.
/// - **Accents**, and other marks on a letter, count only if nothing else differs: `é` stands with
///   `e`, however the archive writes it, and `cafe`, `café`, `cafes` is the order. In Cyrillic
///   a letter with a mark is a letter of its own (`й` after `и`), but for `ё`, which stands with `е`.
///   A mark that is a vowel, as in Thai, or that joins two consonants, as in Hindi, is a letter.
/// - **Everything else** goes by code point: ASCII punctuation as in ASCII, and
///   all of it, and all Latin letters that are one of ASCII's with a mark, before any other character. So `ø` comes
///   after `z`; what a language does otherwise (Swedish has `ä` after `z`) it does not do; and Chinese
///   names are in the order of Unicode's table, by radical, and in no order of their sound.
///
/// Names that this does not tell apart (`a` and `A`, `1` and `01`) follow the rule
/// of [`TextCollation`].
///
/// How far that is from what file managers do is in `docs/research/order-of-names.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PortableNaturalOrder;

impl TextCollation for PortableNaturalOrder {
    fn sort_key(&self, text: &str, key: &mut Vec<u8>) {
        push_key(text, true, key);
    }
}

/// The other half of [`NameCollations::portable`].
#[derive(Debug)]
pub(super) struct PortableDigitByDigitOrder;

impl TextCollation for PortableDigitByDigitOrder {
    fn sort_key(&self, text: &str, key: &mut Vec<u8>) {
        push_key(text, false, key);
    }
}

/// `/`, below anything a character becomes.
const SEPARATOR: u8 = 1;
/// Between the letters and the marks on them: a name that ends here is before one that goes on.
const MARKS_FOLLOW: u8 = 0;
/// In place of a character without a mark, among the marks. Below any of them.
const NO_MARK: u8 = 1;

/// The letters without their marks, and then, if there are any, the marks and where they are.
fn push_key(text: &str, numbers_count: bool, key: &mut Vec<u8>) {
    let text = match is_nfc_quick(text.chars()) {
        _ if text.is_ascii() => Cow::Borrowed(text),
        IsNormalized::Yes => Cow::Borrowed(text),
        IsNormalized::No | IsNormalized::Maybe => Cow::Owned(text.nfc().collect::<String>()),
    };
    let mut marks = Vec::new();
    // Characters since the last mark.
    let mut without_mark = 0;

    let bytes = text.as_bytes();
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'0'..=b'9' if numbers_count => {
                let run = bytes[at..].iter().take_while(|byte| byte.is_ascii_digit()).count();
                push_number(&bytes[at..at + run], key);
                at += run;
                without_mark += 1;
            }
            b'/' => {
                key.push(SEPARATOR);
                at += 1;
                without_mark += 1;
            }
            0..=0x7f => {
                push_letter(char::from(byte), key);
                at += 1;
                without_mark += 1;
            }
            _ => {
                let Some(character) = text[at..].chars().next() else { return };
                at += character.len_utf8();
                parts_of(character, |part| {
                    if !is_an_accent(part) {
                        case_folded(part).for_each(|letter| push_letter(letter, key));
                        without_mark += 1;
                    } else {
                        marks.extend(std::iter::repeat_n(NO_MARK, std::mem::take(&mut without_mark)));
                        marks.extend_from_slice(part.encode_utf8(&mut [0; 4]).as_bytes());
                    }
                });
            }
        }
    }
    if !marks.is_empty() {
        key.push(MARKS_FOLLOW);
        key.append(&mut marks);
    }
}

/// A letter and the marks on it, or the character whole where it is a letter of its own.
fn parts_of(character: char, part: impl FnMut(char)) {
    match character {
        // All of Cyrillic but `Ё` and `ё`; and Hangul, which goes by syllables as it is.
        '\u{400}' | '\u{402}'..='\u{450}' | '\u{452}'..='\u{52f}' | '\u{ac00}'..='\u{d7a3}' => [character].into_iter().for_each(part),
        _ => decompose_canonical(character, part),
    }
}

/// Is it a mark that its script writes on a letter, and not one that carries the word (0047, on 0003 no. 64)?
///
/// By the class that Unicode gives a mark. Marks of 200 and more stand somewhere around their letter. The others are
/// each script's own: 7 and 8 are the dot below of India's scripts and the voicing marks of Japanese, 10 to 36 the
/// points of Hebrew, Arabic and Syriac, 107 and 122 the tones of Thai and Lao. What is left out are letters
/// in all but name: the vowels *u* and *uu* of Thai (103) and Lao (118), those of Tibetan (129 to 132), and the
/// sign that joins consonants (9).
fn is_an_accent(character: char) -> bool {
    matches!(canonical_combining_class(character), 7 | 8 | 10..=36 | 107 | 122 | 200..)
}

/// UTF-8 compares as the code points do. The control characters below 2 make way for the separator.
fn push_letter(letter: char, key: &mut Vec<u8>) {
    if letter.is_ascii() {
        key.push((letter as u8).to_ascii_lowercase().max(SEPARATOR + 1));
    } else {
        key.extend_from_slice(letter.encode_utf8(&mut [0; 4]).as_bytes());
    }
}

/// First how many digits there are, then the digits: of two numbers without
/// leading zeros the longer is the larger.
fn push_number(digits: &[u8], key: &mut Vec<u8>) {
    let zeros = digits.iter().take_while(|digit| **digit == b'0').count();
    let significant = &digits[zeros..];
    key.push(b'0');
    let mut count = significant.len();
    while count >= 0xff {
        key.push(0xff);
        count -= 0xff;
    }
    key.push(count as u8);
    key.extend_from_slice(significant);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> Vec<u8> {
        let mut key = Vec::new();
        PortableNaturalOrder.sort_key(text, &mut key);
        key
    }

    #[test]
    fn names_are_in_the_order_the_documentation_says() {
        let in_order = [
            "", " x", "-x", "0", "1", "2.txt", "010 b", "10.txt", "99999999999999999999999", "100000000000000000000000", "_", "a", "a/", "a/z", "a b",
            "a-b", "a1", "a1b", "a2", "a10", "ab", "cafe", "café", "cafe 2", "cafes", "cafés", "e", "É", "éa", "eb", "élan", "f", "strasse 1", "straße 2", "straßen",
            "z", "ø", "е", "ё", "ж", "и", "иб", "й", "йа", "か", "が", "かき", "中", "가", "가漢", "각",
        ];
        for pair in in_order.windows(2) {
            assert!(key(pair[0]) < key(pair[1]), "{pair:?}");
        }
        for same in [["README", "readme"], ["É", "é"], ["01", "1"], ["a007b", "A7B"], ["0", "000"], ["é", "e\u{301}"], ["ß", "SS"], ["Й", "и\u{306}"]] {
            assert_eq!(key(same[0]), key(same[1]), "{same:?}");
        }
        // Of two that differ only in their accents, the one whose accent comes later is first.
        assert!(key("cote") < key("coté") && key("coté") < key("côte") && key("côte") < key("côté"));
        // Nothing for a mark to be on, and more of them than anybody writes.
        assert!(key("\u{301}") < key("a") && key(&format!("a{}", "\u{301}".repeat(10_000))) < key("b"));
    }

    /// 0047, on 0003 no. 64. The first six are as Unicode's default table has them: two of them have a vowel
    /// that Unicode counts among the marks. Then a Lao name, a Tibetan and a Devanagari one, whose vowel or whose
    /// joining sign is one too, and what stays a mark: tones, and the points that mostly go unwritten.
    #[test]
    fn a_vowel_and_a_joining_sign_are_letters_and_a_tone_is_none() {
        for in_order in [
            &["กบ", "กลม", "กาด", "กิน", "กุ้ง", "กุด"][..],
            &["ກບ", "ກຸ", "ກຸ່", "ກຸດ"],
            &["\u{f40}\u{f42}", "\u{f40}\u{f72}", "\u{f40}\u{f72}\u{f42}", "\u{f40}\u{f74}"],
            &["\u{915}\u{937}", "\u{915}\u{93f}", "\u{915}\u{94d}\u{937}"],
            &["กา", "ก่า", "ก้า", "กาก"],
            &["שלום", "שָׁלוֹם", "שלומא"],
            &["محمد", "مُحَمَّد", "محمدا"],
        ] {
            for pair in in_order.windows(2) {
                assert!(key(pair[0]) < key(pair[1]), "{pair:?}");
            }
        }
    }

    #[test]
    fn digit_by_digit_nothing_but_numbers_is_otherwise() {
        let key = |text: &str| {
            let mut key = Vec::new();
            PortableDigitByDigitOrder.sort_key(text, &mut key);
            key
        };
        for pair in ["", "/", " ", "0", "007", "1", "10", "10a", "2", "a", "a/2", "a10", "a2", "b", "é", "f"].windows(2) {
            assert!(key(pair[0]) < key(pair[1]), "{pair:?}");
        }
    }

    #[test]
    fn a_number_of_any_length_is_a_number() {
        for digits in [254, 255, 256, 509, 510, 511, 1000] {
            let (shorter, longer) = ("9".repeat(digits), format!("1{}", "0".repeat(digits)));
            assert!(key(&shorter) < key(&longer), "{digits}");
            assert!(key(&format!("{shorter}b")) < key(&format!("{longer}a")), "{digits}");
        }
    }

    #[test]
    fn whatever_is_in_a_name_it_has_a_key() {
        for text in ["\0", "\u{1}\u{2}", "/", "//", "\\", "\u{fffd}", "\u{10ffff}", "İ"] {
            assert!(!key(text).is_empty(), "{text:?}");
        }
    }
}
