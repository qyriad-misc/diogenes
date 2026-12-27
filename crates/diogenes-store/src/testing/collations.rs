//! That the two orders of names a person chooses between differ in digits and in nothing else (0048 section 5).

use std::cmp::Ordering;

use crate::{NameCollations, TextCollation};

/// How many names are made up. Compared are all of them with each other.
const NAMES: usize = 3_000;

/// Holds the promise of [`NameCollations`], for a pair of any platform:
///
/// - of 3000 made-up names without a digit 0–9 any two stand the same way round in both, or are equal in both. They are of
///   letters in several scripts, of accents in either form, punctuation, spaces, `/`, and digits of other scripts;
/// - with numbers in them, `2` is before `10` in the one and after it in the other, wherever in a name they stand.
///
/// Where a platform's order depends on the locale, call it once for each locale that can be had.
///
/// # Panics
///
/// If that is not so, with two names that show it.
pub fn assert_name_collations_are_a_pair(collations: &NameCollations) {
    let NameCollations { numbers_by_value, digit_by_digit } = collations;
    let key = |collation: &dyn TextCollation, name: &str| {
        let mut key = Vec::new();
        collation.sort_key(name, &mut key);
        key
    };
    let mut names: Vec<_> = made_up_names().into_iter().map(|name| (key(&**numbers_by_value, &name), key(&**digit_by_digit, &name), name)).collect();
    names.sort();
    // In the one order. If each neighbour is on the same side in the other, then so are any two.
    for pair in names.windows(2) {
        let [(by_value, by_digit, name), (other_by_value, other_by_digit, other)] = pair else { continue };
        let (one, two) = (by_value.cmp(other_by_value), by_digit.cmp(other_by_digit));
        assert_eq!(one, two, "“{name}” and “{other}” have no digit, and stand otherwise with numbers by value than digit by digit");
    }

    for (two, ten) in [("2", "10"), ("img2.png", "img10.png"), ("a/v1.2/b", "a/v1.10/b"), ("é 2", "é 10"), ("第2話", "第10話")] {
        for (collation, expected, choice) in [(numbers_by_value, Ordering::Less, "numbers by value"), (digit_by_digit, Ordering::Greater, "digit by digit")] {
            assert_eq!(key(&**collation, two).cmp(&key(&**collation, ten)), expected, "“{two}” beside “{ten}”, {choice}");
        }
    }
}

/// The same each time.
fn made_up_names() -> Vec<String> {
    const PIECES: &[&str] = &[
        "a", "A", "b", "B", "e", "é", "E\u{301}", "e\u{301}", "ö", "Ö", "ø", "ß", "ss", "z", "Z", "ı", "İ", "д", "Д", "й", "ё", "가", "각", "漢", "中", "か", "が", "กุ", "กิ", "ש", "م",
        "٣", "२", "²", " ", ".", ".", "-", "_", "~", "#", "(", ")", "'", "!", "+", ",", "&", "@", "/", "docs", "notes", ".txt", ".tar",
    ];
    let mut chance = 7_u64;
    let mut below = |limit: usize| {
        chance = chance.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (chance >> 33) as usize % limit
    };
    (0..NAMES).map(|_| (0..=below(6)).map(|_| PIECES[below(PIECES.len())]).collect()).collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::PortableNaturalOrder;

    #[test]
    fn ours_are_a_pair() {
        assert_name_collations_are_a_pair(&NameCollations::portable());
    }

    /// As a platform's would be beside ours: the strawman of 0048.
    #[derive(Debug)]
    struct WithPunctuationLast;

    impl TextCollation for WithPunctuationLast {
        fn sort_key(&self, text: &str, key: &mut Vec<u8>) {
            let (punctuation, rest): (String, String) = text.chars().partition(char::is_ascii_punctuation);
            NameCollations::portable().digit_by_digit.sort_key(&rest, key);
            key.push(0);
            key.extend(punctuation.bytes());
        }
    }

    #[test]
    #[should_panic(expected = "have no digit, and stand otherwise")]
    fn one_half_of_another_order_is_found() {
        assert_name_collations_are_a_pair(&NameCollations { digit_by_digit: Arc::new(WithPunctuationLast), ..NameCollations::portable() });
    }

    #[test]
    #[should_panic(expected = "“2” beside “10”, digit by digit")]
    fn one_order_for_both_choices_is_found() {
        assert_name_collations_are_a_pair(&NameCollations { digit_by_digit: Arc::new(PortableNaturalOrder), ..NameCollations::portable() });
    }
}
