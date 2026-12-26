//! When a file system takes two different names for one.
//!
//! Each does it with a table of its own, and which Unicode the table is from
//! depends on the system's version, or on what formatted the disk. These are the
//! closest rules that can be stated once. They were compared with the tables
//! themselves, every character: `docs/research/destination-names.md`.

use unicode_normalization::UnicodeNormalization as _;

use super::{DestinationCharacterRules, DestinationNamingRules};

/// Which differences between names to look past.
#[derive(Debug, Clone, Copy)]
pub(super) struct NameDifferencesIgnored {
    normalisation: bool,
    case: Option<CaseMapping>,
}

#[derive(Debug, Clone, Copy)]
enum CaseMapping {
    /// NTFS, exFAT, FAT: one UTF-16 unit for one, by a table on the volume.
    OneForOne,
    /// APFS, and ext4 where it folds case: Unicode's full case folding, by which
    /// `ß` is `ss`.
    Full,
}

impl NameDifferencesIgnored {
    /// All that a destination with these rules looks past.
    pub(super) fn by(rules: &DestinationNamingRules) -> Self {
        let mapping = match rules.characters {
            DestinationCharacterRules::Windows => CaseMapping::OneForOne,
            DestinationCharacterRules::Unix | DestinationCharacterRules::Macos => CaseMapping::Full,
        };
        Self { normalisation: !rules.normalisation_sensitive, case: (!rules.case_sensitive).then_some(mapping) }
    }

    /// The same, but for case, which counts.
    pub(super) fn but_not_case(self) -> Self {
        Self { case: None, ..self }
    }

    /// Adds to `form` what is left of `name`: equal for two names if, and only if,
    /// they differ in nothing else. `name` is as `OsStr::as_encoded_bytes` gives
    /// it, and what is not text in it is kept.
    pub(super) fn append_form(self, name: &[u8], form: &mut Vec<u8>) {
        for chunk in name.utf8_chunks() {
            self.append_text_form(chunk.valid(), form);
            form.extend_from_slice(chunk.invalid());
        }
    }

    fn append_text_form(self, text: &str, form: &mut Vec<u8>) {
        // Nearly every name. Has to come out as it would below.
        if text.is_ascii() {
            let start = form.len();
            form.extend_from_slice(text.as_bytes());
            match self.case {
                None => {}
                Some(CaseMapping::OneForOne) => form[start..].make_ascii_uppercase(),
                Some(CaseMapping::Full) => form[start..].make_ascii_lowercase(),
            }
            return;
        }

        let text: String = if self.normalisation { text.nfd().collect() } else { text.to_owned() };
        let Some(mapping) = self.case else {
            form.extend_from_slice(text.as_bytes());
            return;
        };
        let mapped: String = match mapping {
            CaseMapping::OneForOne => text.chars().map(capital_one_for_one).collect(),
            CaseMapping::Full => text.chars().flat_map(case_folded).collect(),
        };
        // Again, since folding can undo it: Unicode's definition D145, "canonical
        // caseless match", which is what APFS's kernel function says it computes.
        let mapped = if self.normalisation { mapped.nfd().collect() } else { mapped };
        form.extend_from_slice(mapped.as_bytes());
    }
}

/// Unicode's full case folding, out of the mappings the standard library has.
/// Small, capital, small again reaches it for every character but one: `ı` has
/// the capital `I`, and is not folded to `i`.
fn case_folded(character: char) -> impl Iterator<Item = char> {
    let through_capitals = (character != 'ı').then(|| character.to_lowercase().flat_map(char::to_uppercase).flat_map(char::to_lowercase));
    let as_it_is = (character == 'ı').then_some(character);
    through_capitals.into_iter().flatten().chain(as_it_is)
}

/// The capital that Windows' tables have for a character. They pair a capital
/// with *its* small letter, so a third character that shares the capital (`ı`
/// with `I`, `ς` with `Σ`, `µ` with `Μ`) is a letter of its own, and only what is
/// one UTF-16 unit has a capital at all.
fn capital_one_for_one(character: char) -> char {
    // `ß` has two capitals in Unicode, "SS" and `ẞ`, and in the tables none.
    if character > '\u{ffff}' || character == 'ẞ' {
        return character;
    }
    let small = only(character.to_lowercase()).unwrap_or(character);
    match only(small.to_uppercase()) {
        // `ᾳ` and `ᾼ`: written in capitals they are two letters, but they are a pair.
        None => small,
        Some(capital) if only(capital.to_lowercase()) == Some(small) && (character == small || character == capital) => capital,
        Some(_) => character,
    }
}

fn only(mut characters: impl Iterator<Item = char>) -> Option<char> {
    let first = characters.next();
    if characters.next().is_some() { None } else { first }
}
