//! Which entries a typed text leaves in the list (0002 D5; 0035 section 4). No thread and no clock; a
//! derivation worker drives it.

use diogenes_archive_model::letter_ignoring_case;
use unicode_normalization::{IsNormalized, UnicodeNormalization as _, is_nfc_quick};

use super::present::{IsOvertaken, Overtaken, STEPS_BETWEEN_LOOKS};
use super::{EntryId, EntryTable, FilterSpec};

/// The entries that a filter leaves, kept from one snapshot to the next: of a listing that grows only
/// what is new is looked at.
///
/// **An entry is found if its path contains the text**, and what is on the way to one that is found is
/// shown too. So everything in a folder whose name is found is there, and the same entries are found
/// whether they are shown in folders or side by side.
///
/// In one list only what was found *itself* is shown: a match ends in its own part of the path, and the "/" before its name
/// is a letter of that part (0061 section 2).
#[derive(Debug)]
pub(super) struct FilterMatches {
    pattern: FilterPattern,
    /// How far it has got, as a table of no more than it covers.
    covers: EntryTable,
    /// Of each entry, how much of the text its path ends with: what is inside a folder goes on from
    /// there. Empty where nothing is inside anything.
    path_ends_with: Vec<MatchedLetters>,
    shown: Vec<bool>,
}

/// How many of the text's letters, from its first, have just been read. All: it has been found, and
/// stays so whatever comes after, unless [`FilterPattern::goes_on`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MatchedLetters(u32);

impl FilterMatches {
    /// Nothing has been looked at yet. `None`: this filter leaves everything.
    pub fn new(filter: &FilterSpec, table: &EntryTable) -> Option<Self> {
        let pattern = FilterPattern::new(filter)?;
        Some(Self { pattern, covers: table.beginning_at(0), path_ends_with: Vec::new(), shown: Vec::new() })
    }

    /// Looks at what is in `table` and was not when it last looked.
    pub fn extend(&mut self, table: &EntryTable, is_overtaken: IsOvertaken<'_>) -> Result<(), Overtaken> {
        if !table.continues(&self.covers) {
            self.path_ends_with.clear();
            self.shown.clear();
        }
        // First, because it may be given up on the way, and what it has got to is in `shown`.
        self.covers = table.clone();
        let entries = table.entry_count() as usize;
        self.shown.reserve_exact(entries - self.shown.len());

        for entry in table.ids().skip(self.shown.len()) {
            if self.shown.len().is_multiple_of(STEPS_BETWEEN_LOOKS) && is_overtaken() {
                return Err(Overtaken);
            }
            let parent = table.parent(entry).and_then(|parent| table.index_of(parent));
            let above = parent.map_or(MatchedLetters(0), |parent| self.pattern.read('/', self.path_ends_with[parent]));
            let ends_after_the_slash = self.pattern.is_all(above);
            let (ends_with, ends_in_the_name) = self.pattern.read_name(table.name(entry), above);
            let is_found = ends_after_the_slash || ends_in_the_name;
            self.shown.push(is_found);
            if table.folders_contain() {
                self.path_ends_with.push(ends_with);
            }
            // The way to it. Whoever is shown has theirs already.
            let mut above = parent.filter(|_| is_found && !self.pattern.goes_on);
            while let Some(folder) = above.filter(|folder| !self.shown[*folder]) {
                self.shown[folder] = true;
                above = table.parent(table.id_at(folder)).and_then(|parent| table.index_of(parent));
            }
        }
        Ok(())
    }

    /// Of an entry that it has looked at.
    pub fn is_shown(&self, entry: EntryId) -> bool {
        self.covers.index_of(entry).is_some_and(|index| self.shown[index])
    }
}

/// The text as it is compared, and what to do where it stops fitting (Knuth, Morris and Pratt): each
/// letter of a name is looked at once, however the two are made up. An archive that wanted the
/// search to take long would have the letters for it.
#[derive(Debug)]
struct FilterPattern {
    letters: Vec<char>,
    /// Of each number of letters read, how many of the first ones the last of them are as well.
    falls_back_to: Vec<u32>,
    ignoring_case: bool,
    /// Whether what comes after a whole match may end another. Where the finds are in one list, that something was found further up is
    /// no reason to show what is in it.
    goes_on: bool,
}

impl FilterPattern {
    fn new(filter @ FilterSpec { text, ignoring_case, found_rows: _ }: &FilterSpec) -> Option<Self> {
        let as_compared = |letter| if *ignoring_case { letter_ignoring_case(letter) } else { letter };
        let letters: Vec<char> = text.nfc().map(as_compared).collect();
        if letters.is_empty() {
            return None;
        }

        let mut falls_back_to = vec![0, 0];
        for read in 1..letters.len() {
            let mut also = falls_back_to[read] as usize;
            while also > 0 && letters[also] != letters[read] {
                also = falls_back_to[also] as usize;
            }
            falls_back_to.push(if letters[also] == letters[read] { also as u32 + 1 } else { 0 });
        }
        Some(Self { letters, falls_back_to, ignoring_case: *ignoring_case, goes_on: filter.is_one_list() })
    }

    fn is_all(&self, MatchedLetters(read): MatchedLetters) -> bool {
        read as usize == self.letters.len()
    }

    /// One more letter, as it is compared.
    fn read(&self, letter: char, MatchedLetters(mut read): MatchedLetters) -> MatchedLetters {
        if self.is_all(MatchedLetters(read)) {
            if !self.goes_on {
                return MatchedLetters(read);
            }
            read = self.falls_back_to[read as usize];
        }
        while read > 0 && self.letters[read as usize] != letter {
            read = self.falls_back_to[read as usize];
        }
        MatchedLetters(read + u32::from(self.letters[read as usize] == letter))
    }

    /// And whether the text has been read to its end anywhere in the name, or before it if that is not gone on from.
    fn read_name(&self, name: &str, before: MatchedLetters) -> (MatchedLetters, bool) {
        // Nearly every name. Has to come out as it would below.
        if name.is_ascii() {
            let bytes = name.bytes().map(char::from);
            return if self.ignoring_case { self.read_all(bytes.map(|letter| letter.to_ascii_lowercase()), before) } else { self.read_all(bytes, before) };
        }
        match (is_nfc_quick(name.chars()), self.ignoring_case) {
            (IsNormalized::Yes, true) => self.read_all(name.chars().map(letter_ignoring_case), before),
            (IsNormalized::Yes, false) => self.read_all(name.chars(), before),
            (IsNormalized::No | IsNormalized::Maybe, true) => self.read_all(name.nfc().map(letter_ignoring_case), before),
            (IsNormalized::No | IsNormalized::Maybe, false) => self.read_all(name.nfc(), before),
        }
    }

    fn read_all(&self, letters: impl Iterator<Item = char>, mut matched: MatchedLetters) -> (MatchedLetters, bool) {
        let mut is_found = !self.goes_on && self.is_all(matched);
        for letter in letters {
            if is_found && !self.goes_on {
                break;
            }
            matched = self.read(letter, matched);
            is_found |= self.is_all(matched);
        }
        (matched, is_found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finds(text: &str, ignoring_case: bool, name: &str) -> bool {
        let pattern = FilterPattern::new(&FilterSpec { text: text.to_owned(), ignoring_case, ..FilterSpec::default() }).expect("a text");
        pattern.read_name(name, MatchedLetters(0)).1
    }

    #[test]
    fn names_are_compared_as_a_selection_by_name_compares_them() {
        // Exactly, unless asked.
        assert!(finds("ead", false, "readme") && !finds("EAD", false, "readme") && finds("EAD", true, "readme"));
        // In one normal form, on both sides.
        for (text, name) in [("é", "caf\u{e9}"), ("é", "cafe\u{301}"), ("e\u{301}", "caf\u{e9}"), ("e\u{301}", "cafe\u{301}")] {
            assert!(finds(text, false, name), "{text:?} in {name:?}");
        }
        assert!(!finds("e", false, "caf\u{e9}") && !finds("e", true, "cafe\u{301}"), "it is another letter, however it is written");
        // One letter for one: not Windows' table, and not `ß` for `ss`.
        assert!(finds("λογος", true, "ΛΟΓΟΣ.md") && finds("ΛΟΓΟΣ", true, "λογος.md"));
        assert!(!finds("ss", true, "stra\u{df}e") && finds("\u{1e9e}", true, "stra\u{df}e"));
        assert!(!finds("i", true, "\u{131}") && !finds("i", true, "\u{130}"));
        // Nothing is special, and nothing is left out.
        for text in ["*", "[1]", "\\", " ", "\u{202e}", "\u{fffd}", "\0"] {
            assert!(finds(text, true, &format!("a{text}b")) && !finds(text, true, "ab"), "{text:?}");
        }
    }

    /// Against looking at each place, for texts and names made to nearly fit.
    #[test]
    fn a_text_is_found_wherever_it_is_and_nowhere_else() {
        let made_of = |mut number: u32, letters: u32| {
            let made = (0..letters).map(|_| {
                let letter = ['a', 'b', 'A', 'é'][(number % 4) as usize];
                number /= 4;
                letter
            });
            made.collect::<String>()
        };
        for length in 1..=3 {
            for text in (0..4_u32.pow(length)).map(|number| made_of(number, length)) {
                for name in (0..4_u32.pow(6)).map(|number| made_of(number, 6)) {
                    assert_eq!(finds(&text, false, &name), name.contains(&text), "{text} in {name}");
                    assert_eq!(finds(&text, true, &name), name.to_lowercase().contains(&text.to_lowercase()), "{text} in {name}");
                }
            }
        }
    }
}
