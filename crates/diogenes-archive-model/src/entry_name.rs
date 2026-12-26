//! When two names in an archive are one to whoever looks for them (0035 section 4).
//!
//! It is one rule for everybody who compares names that are *in* an archive: a selection by name, in
//! the engine, and the filter over a list, in the store. What one of them finds the other finds too.
//!
//! 1. Both sides in Unicode's normal form C. Whoever compares does that first, with
//!    `unicode-normalization`: its tables are no part of this crate, which has serde and std.
//! 2. Exactly, unless it was asked for otherwise. Then each character as [`letter_ignoring_case`] has
//!    it, on both sides.
//!
//! It never follows the platform, the destination or the locale. **What a file system takes for one name is
//! another question**, with an answer for each file system: the engine's `destination_name`.

/// The character that stands for this one and for its other case: equal for two that differ in case
/// alone. Always one for one, so that a place in a name stays where it is.
///
/// Unicode's case folding where that gives one character, else the small letter if that is one, else the
/// character itself. So `Σ`, `σ` and `ς` are one letter, and `ß` is not `SS`.
pub fn letter_ignoring_case(character: char) -> char {
    // Nearly all of them.
    if character.is_ascii() {
        return character.to_ascii_lowercase();
    }
    only(case_folded(character)).or_else(|| only(character.to_lowercase())).unwrap_or(character)
}

/// Unicode's full case folding, out of the mappings the standard library has: `ß` is `ss`.
/// Small, capital, small again reaches it for every character but one: `ı` has
/// the capital `I`, and is not folded to `i`.
pub fn case_folded(character: char) -> impl Iterator<Item = char> {
    let through_capitals = (character != 'ı').then(|| character.to_lowercase().flat_map(char::to_uppercase).flat_map(char::to_lowercase));
    let as_it_is = (character == 'ı').then_some(character);
    through_capitals.into_iter().flatten().chain(as_it_is)
}

fn only(mut characters: impl Iterator<Item = char>) -> Option<char> {
    let first = characters.next();
    if characters.next().is_some() { None } else { first }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_that_differ_in_case_alone_are_one() {
        for same in [&['a', 'A'][..], &['é', 'É'], &['σ', 'Σ', 'ς'], &['µ', 'μ', 'Μ'], &['ß', 'ẞ'], &['ᾳ', 'ᾼ'], &['ᏸ', 'Ᏸ'], &['𐐨', '𐐀'], &['s', 'S', 'ſ']] {
            assert!(same.iter().all(|letter| letter_ignoring_case(*letter) == letter_ignoring_case(same[0])), "{same:?}");
        }
        for (one, other) in [('ß', 's'), ('ı', 'i'), ('ı', 'I'), ('İ', 'i'), ('e', 'é'), ('ﬁ', 'f'), ('_', '-'), ('0', 'O')] {
            assert_ne!(letter_ignoring_case(one), letter_ignoring_case(other), "{one:?} and {other:?}");
        }
    }

    /// Or what is found would depend on which side a letter stands on.
    #[test]
    fn what_stands_for_a_letter_stands_for_itself() {
        let mut others = 0;
        for character in char::MIN..=char::MAX {
            let letter = letter_ignoring_case(character);
            assert_eq!(letter_ignoring_case(letter), letter, "{character:?}");
            others += usize::from(letter != character);
        }
        assert!(others > 1_000, "{others}");
    }
}
