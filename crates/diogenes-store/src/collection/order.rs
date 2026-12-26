//! The order of names: a platform's own where it has one, and one of ours.

use std::fmt;

/// How the rows of a collection compare, whatever column they are sorted by (0045 section 6).
///
/// It holds for every open document, because it says what somebody is used to. By which column and in
/// which direction is one document's, and is the [`SortSpec`](super::SortSpec).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CollectionArrangement {
    /// Folders before everything else, in either direction of the sort, as file managers have it that
    /// put them first at all.
    pub folders_first: bool,
    /// How two names compare.
    pub names: NameOrder,
}

/// Which order of names. Which others there are to choose from is roadmap package M3.A's
/// (0045 Deferred 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NameOrder {
    /// The one that the derivation workers were given
    /// ([`EntryPresentation::collation`](super::EntryPresentation::collation)), which is
    /// [`PortableNaturalOrder`] unless the program says otherwise.
    #[default]
    Portable,
}

/// A platform's own order of names, as a sort key (0003 Deferred 1).
///
/// `key` is appended to; two keys compared byte by byte order as the platform's
/// file manager orders the two names. Called on derivation workers, once per
/// text per sort: a comparator called through FFI some 2 × 10⁷ times would be
/// too slow. Optional: without one there is [`PortableNaturalOrder`].
///
/// Names with equal keys are put in the order of their code points, and those
/// that are the same in the order the archive lists them: a key need not tell
/// every two names apart.
pub trait TextCollation: Send + Sync + fmt::Debug {
    /// Appends the key of `text`.
    fn sort_key(&self, text: &str, key: &mut Vec<u8>);
}

/// The core's own order (0003 Deferred 1: "until then a portable natural-order
/// key"). The same on every platform, in every locale, and nobody's exact habit.
///
/// Read from left to right, the first difference decides:
///
/// - **Digits.** A run of the digits 0–9 counts as the number it writes, so `2`
///   comes before `10`, however long the run is. Leading zeros do not count:
///   `007` is 7. A number stands where a digit stands in ASCII, after a space and
///   most punctuation and before letters. Digits of other scripts are characters
///   like any other; a sign, a decimal point or a thousands separator is not part
///   of a number.
/// - **Case** does not count, by Unicode's lower case without any language's
///   exceptions: `É` is `é`, and a Turkish `I` is `i`.
/// - **`/`** comes before everything, so that where whole paths are shown what is
///   in `a/` stays together, ahead of `a-b`.
/// - **Everything else** goes by code point: ASCII punctuation as in ASCII, and
///   all of it, and all ASCII letters, before any other character. So `é` comes
///   after `z`, not beside `e`; an `é` written as `e` and an accent is another
///   text than an `é` written as one, and does stand beside `e`; and Chinese and
///   Japanese names are in no order a reader would call one.
///
/// Names that this does not tell apart (`a` and `A`, `1` and `01`) follow the rule
/// of [`TextCollation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PortableNaturalOrder;

/// `/`, below anything a character becomes.
const SEPARATOR: u8 = 1;

impl TextCollation for PortableNaturalOrder {
    fn sort_key(&self, text: &str, key: &mut Vec<u8>) {
        let bytes = text.as_bytes();
        let mut at = 0;
        while let Some(&byte) = bytes.get(at) {
            match byte {
                b'0'..=b'9' => {
                    let run = bytes[at..].iter().take_while(|byte| byte.is_ascii_digit()).count();
                    push_number(&bytes[at..at + run], key);
                    at += run;
                }
                b'/' => {
                    key.push(SEPARATOR);
                    at += 1;
                }
                // The control characters below 2 make way for the separator.
                0..=0x7f => {
                    key.push(byte.to_ascii_lowercase().max(SEPARATOR + 1));
                    at += 1;
                }
                _ => {
                    let Some(character) = text[at..].chars().next() else { return };
                    for lower in character.to_lowercase() {
                        // UTF-8 compares as the code points do.
                        key.extend_from_slice(lower.encode_utf8(&mut [0; 4]).as_bytes());
                    }
                    at += character.len_utf8();
                }
            }
        }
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
            "a-b", "a1", "a1b", "a2", "a10", "ab", "ß", "É", "éa", "д", "中",
        ];
        for pair in in_order.windows(2) {
            assert!(key(pair[0]) < key(pair[1]), "{pair:?}");
        }
        for same in [["README", "readme"], ["É", "é"], ["01", "1"], ["a007b", "A7B"], ["0", "000"]] {
            assert_eq!(key(same[0]), key(same[1]), "{same:?}");
        }
        // One character, and a letter with an accent after it.
        assert!(key("e\u{301}") < key("f") && key("f") < key("\u{e9}"));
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
