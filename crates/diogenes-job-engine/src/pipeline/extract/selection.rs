//! Which of an archive's entries a job is about (0007 D5).

use std::collections::BTreeMap;

use diogenes_archive_model::{EntryCheck, EntryOrdinalRange, EntryRecord, EntryRef, EntrySelection};
use diogenes_job_model::JobWirePath;
use diogenes_job_proto::JobError;

use crate::pipeline::stage::JobStop;

/// An [`EntrySelection`] made ready to be asked about one entry after another, and
/// what of it has been seen.
///
/// Every entry that is named, by itself or as an end of a range, is compared with what
/// is there under its number, and a difference ends the job: every other number may be
/// off too (0007 D5).
#[derive(Debug)]
pub(crate) struct ExtractionSelection {
    archive: JobWirePath,
    wanted: WantedEntries,
}

#[derive(Debug)]
enum WantedEntries {
    All,
    /// Those not seen yet, by number.
    Named(BTreeMap<u64, EntryCheck>),
    Ranges { ranges: Vec<(u64, u64)>, unseen_ends: BTreeMap<u64, EntryCheck> },
    Globs(Vec<Vec<char>>),
}

impl ExtractionSelection {
    /// `Err` if one number is named with two checks: one of them is wrong, whatever
    /// the archive holds.
    pub(crate) fn new(archive: &JobWirePath, selection: EntrySelection) -> Result<Self, JobStop> {
        let once = |refs: &mut dyn Iterator<Item = EntryRef>| {
            let mut named = BTreeMap::new();
            for EntryRef { ordinal, check } in refs {
                let found = check.clone();
                if let Some(other) = named.insert(ordinal, check)
                    && other != found
                {
                    return Err(JobStop::from(JobError::ListingNoLongerMatches { archive: archive.clone(), wanted: EntryRef { ordinal, check: other }, found: Some(found) }));
                }
            }
            Ok(named)
        };
        let wanted = match selection {
            EntrySelection::All => WantedEntries::All,
            EntrySelection::Refs(refs) => WantedEntries::Named(once(&mut refs.into_iter())?),
            EntrySelection::OrdinalRanges(ranges) => {
                let ends = |range: &EntryOrdinalRange| (range.first.ordinal, range.last.ordinal);
                let numbers = ranges.iter().map(ends).collect();
                WantedEntries::Ranges { ranges: numbers, unseen_ends: once(&mut ranges.into_iter().flat_map(|range| [range.first, range.last]))? }
            }
            EntrySelection::Predicate(predicate) => WantedEntries::Globs(predicate.globs.iter().map(|glob| glob.chars().collect()).collect()),
        };
        Ok(Self { archive: archive.clone(), wanted })
    }

    /// The entries themselves, if they are named one by one: then nobody need list the
    /// archive to find them (0016 item 9).
    pub(crate) fn named(&self) -> Option<Vec<EntryRef>> {
        match &self.wanted {
            WantedEntries::Named(named) => Some(named.iter().map(|(ordinal, check)| EntryRef { ordinal: *ordinal, check: check.clone() }).collect()),
            _ => None,
        }
    }

    /// Whether the entry is one of them. Called once for each, in any order.
    pub(crate) fn takes(&mut self, record: &EntryRecord) -> Result<bool, JobStop> {
        let expected = match &mut self.wanted {
            WantedEntries::Named(unseen) | WantedEntries::Ranges { unseen_ends: unseen, .. } => unseen.remove(&record.ordinal),
            WantedEntries::All | WantedEntries::Globs(_) => None,
        };
        let is_named = expected.is_some();
        if let Some(check) = expected.filter(|check| *check != record.check) {
            let wanted = EntryRef { ordinal: record.ordinal, check };
            return Err(JobError::ListingNoLongerMatches { archive: self.archive.clone(), wanted, found: Some(record.check.clone()) }.into());
        }
        Ok(is_named || self.wants(record.ordinal, &record.metadata.path.decoded))
    }

    /// As far as can be known of an entry that is locked, before anybody is asked for a
    /// password for it.
    pub(crate) fn wants(&self, ordinal: u64, name: &str) -> bool {
        match &self.wanted {
            WantedEntries::All => true,
            WantedEntries::Named(unseen) => unseen.contains_key(&ordinal),
            WantedEntries::Ranges { ranges, .. } => ranges.iter().any(|(first, last)| (*first..=*last).contains(&ordinal)),
            WantedEntries::Globs(globs) => {
                let name: Vec<char> = name.trim_end_matches('/').chars().collect();
                globs.iter().any(|glob| glob_matches(glob, &name))
            }
        }
    }

    /// After the last entry: whether all that were named have been there.
    pub(crate) fn finish(self) -> Result<(), JobStop> {
        let unseen = match self.wanted {
            WantedEntries::Named(unseen) | WantedEntries::Ranges { unseen_ends: unseen, .. } => unseen,
            WantedEntries::All | WantedEntries::Globs(_) => return Ok(()),
        };
        match unseen.into_iter().next() {
            Some((ordinal, check)) => Err(JobError::ListingNoLongerMatches { archive: self.archive, wanted: EntryRef { ordinal, check }, found: None }.into()),
            None => Ok(()),
        }
    }
}

/// `*` and `?` stand for any characters, and for one, within a component; `**` for any
/// across components. Everything else is itself. The whole name has to match.
///
/// Its time is bounded by the product of the lengths, whatever the pattern: of all the
/// stars met so far only the last of each kind is ever tried again.
fn glob_matches(glob: &[char], name: &[char]) -> bool {
    let (mut at, mut from) = (0, 0);
    // Where to go on in the glob, and from where in the name to try again.
    let mut star: Option<(usize, usize)> = None;
    let mut stars: Option<(usize, usize)> = None;
    loop {
        if glob[at..].starts_with(&['*', '*']) {
            at += 2;
            (star, stars) = (None, Some((at, from)));
            continue;
        }
        if glob.get(at) == Some(&'*') {
            at += 1;
            star = Some((at, from));
            continue;
        }
        match (glob.get(at), name.get(from)) {
            (None, None) => return true,
            (Some('?'), Some(character)) if *character != '/' => (at, from) = (at + 1, from + 1),
            (Some(wanted), Some(character)) if *wanted != '?' && wanted == character => (at, from) = (at + 1, from + 1),
            _ => {
                // The star nearest takes one more, if it may.
                if let Some((after, tried)) = star
                    && name.get(tried).is_some_and(|character| *character != '/')
                {
                    star = Some((after, tried + 1));
                    (at, from) = (after, tried + 1);
                } else if let Some((after, tried)) = stars
                    && tried < name.len()
                {
                    (star, stars) = (None, Some((after, tried + 1)));
                    (at, from) = (after, tried + 1);
                } else {
                    return false;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs_match_whole_names_component_by_component() {
        let matches = |glob: &str, name: &str| glob_matches(&glob.chars().collect::<Vec<_>>(), &name.chars().collect::<Vec<_>>());
        for (glob, name) in [("*.txt", "a.txt"), ("a/*/c", "a/b/c"), ("**/c", "a/b/c"), ("a/**", "a/b/c"), ("?", "é"), ("**", ""), ("*b*b", "abab"), ("**x*/y", "x/x1/y")] {
            assert!(matches(glob, name), "{glob} {name}");
        }
        for (glob, name) in [("*.txt", "a/b.txt"), ("*.txt", "a.txt.gz"), ("a/*", "a/b/c"), ("?", "/"), ("?", ""), ("a", "b"), ("", "a"), ("*", "a/b")] {
            assert!(!matches(glob, name), "{glob} {name}");
        }
    }

    /// Exponential in a matcher that tries every star again.
    #[test]
    fn a_glob_made_to_be_slow_is_not() {
        let (glob, name) = ("*a".repeat(200).chars().chain(['b']).collect::<Vec<_>>(), vec!['a'; 5_000]);
        assert!(!glob_matches(&glob, &name));
        let glob: Vec<char> = "**a".repeat(200).chars().chain(['b']).collect();
        assert!(!glob_matches(&glob, &name));
    }
}
