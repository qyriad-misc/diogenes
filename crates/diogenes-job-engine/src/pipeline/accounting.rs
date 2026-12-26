//! Making the account that a job's end carries (0033 section 1).

use std::collections::BTreeMap;

use diogenes_job_model::{JobAccount, JobAccountCause, JobAccountCounts, JobAccountFate, JobAccountItem, JobAccountPart, JobWireOsString};

/// Things that are named of each cause. No cause can use up another's.
const MOST_NAMED: usize = 500;
/// Bytes of text in what is named of each cause, all strings of an item counted.
const MOST_TEXT: usize = 256 * 1024;

/// An account that is being made: counts that are exact, and the first names of each cause.
#[derive(Debug, Default)]
pub(crate) struct JobAccounting {
    parts: BTreeMap<JobAccountCause, JobAccountPart>,
}

impl JobAccounting {
    /// One more, by name if there is still room for one. `item` is asked for only then.
    pub(crate) fn add(&mut self, cause: JobAccountCause, item: impl FnOnce() -> JobAccountItem) {
        let part = self.part(cause);
        // Whoever did not fit was the last to be asked for a name: a list with a hole in it would
        // be taken for the first of them.
        let names_all = part.named.len() as u64 == part.count;
        part.count += 1;
        if names_all && part.named.len() < MOST_NAMED {
            let item = item();
            if part.text() + item.text() <= MOST_TEXT {
                part.named.push(item);
            }
        }
    }

    /// One more, which is not named.
    pub(crate) fn add_unnamed(&mut self, cause: JobAccountCause) {
        self.part(cause).count += 1;
    }

    /// One that was added for `cause` with a place is there no longer. `is_it`: whether this place
    /// is that one's.
    pub(crate) fn take_back(&mut self, cause: JobAccountCause, is_it: impl Fn(&JobWireOsString) -> bool) {
        let Some(part) = self.parts.get_mut(&cause) else { return };
        part.count = part.count.saturating_sub(1);
        part.named.retain(|item| !matches!(&item.fate, JobAccountFate::NowAt(place) if is_it(place)));
    }

    /// The folder that all of it lies in has another name after all. `moved` gives each place anew.
    pub(crate) fn move_places(&mut self, moved: impl Fn(&JobWireOsString) -> JobWireOsString) {
        for part in self.parts.values_mut() {
            for item in &mut part.named {
                if let JobAccountFate::NowAt(place) = &mut item.fate {
                    *place = moved(place);
                }
            }
            while part.text() > MOST_TEXT {
                part.named.pop();
            }
        }
    }

    pub(crate) fn counts(&self) -> JobAccountCounts {
        // Without the names, which may be a lot to copy.
        let counted = |part: &JobAccountPart| JobAccountPart { cause: part.cause, count: part.count, named: Vec::new() };
        JobAccount::of(self.parts.values().map(counted).collect()).counts()
    }

    pub(crate) fn finish(self) -> JobAccount {
        JobAccount::of(self.parts.into_values().collect())
    }

    fn part(&mut self, cause: JobAccountCause) -> &mut JobAccountPart {
        self.parts.entry(cause).or_insert_with(|| JobAccountPart { cause, count: 0, named: Vec::new() })
    }
}

#[cfg(test)]
mod tests {
    use diogenes_job_model::{JobFailure, JobItemLabel};

    use super::*;
    use JobAccountCause::*;

    fn at(place: &str) -> JobWireOsString {
        JobWireOsString::Unix(place.as_bytes().to_vec())
    }

    fn renamed(item: &str, place: &str) -> JobAccountItem {
        JobAccountItem { item: JobItemLabel(item.to_owned()), fate: JobAccountFate::NowAt(at(place)) }
    }

    fn missing(item: &str, what: &str, remedy: Option<&str>) -> JobAccountItem {
        let because = JobFailure { what: what.to_owned(), to: None, remedy: remedy.map(str::to_owned), way_past: None };
        JobAccountItem { item: JobItemLabel(item.to_owned()), fate: JobAccountFate::NotThere(because) }
    }

    #[test]
    fn no_cause_uses_up_the_names_of_another_and_the_counts_go_on() {
        let mut accounting = JobAccounting::default();
        for number in 0..1400 {
            accounting.add(RenamedByRule, || renamed(&format!("{number}:"), &format!("{number}_")));
        }
        accounting.add(Damaged, || missing("a", "It is damaged.", None));
        accounting.add_unnamed(KeptExistingAsChosen);
        let account = accounting.finish();
        let [damaged, renamed, kept] = account.parts() else { panic!("{account:?}") };
        assert_eq!((damaged.count, damaged.named.len()), (1, 1));
        assert_eq!((renamed.count, renamed.named.len()), (1400, MOST_NAMED));
        assert_eq!(renamed.named[499].item.0, "499:");
        assert_eq!((kept.count, kept.named.len()), (1, 0));
    }

    /// Every string of an item counts, or five hundred long reasons would go past the limit.
    #[test]
    fn names_end_where_the_next_would_be_too_much_text() {
        let long = "x".repeat(60_000);
        let each: [fn(&str, &str) -> JobAccountItem; 3] = [renamed, |one, two| missing("", one, Some(two)), |one, two| missing(one, two, None)];
        for make in each {
            let mut accounting = JobAccounting::default();
            (0..10).for_each(|number| accounting.add(SystemRefused, || make(&format!("{number}{long}"), &long)));
            // A short one would fit, and there would be a hole before it.
            accounting.add(SystemRefused, || missing("short", "", None));
            let account = accounting.finish();
            assert_eq!((account.parts()[0].count, account.parts()[0].named.len()), (11, 2));
        }
    }

    #[test]
    fn what_is_no_longer_there_is_taken_back() {
        let mut accounting = JobAccounting::default();
        ["a", "b"].iter().for_each(|name| accounting.add(RenamedByRule, || renamed(&format!("{name}:"), &format!("{name}_"))));
        accounting.take_back(RenamedByRule, |place| *place == at("a_"));
        accounting.take_back(FoldersMerged, |_| true);
        assert_eq!(accounting.counts().called_otherwise, 1);
        assert_eq!(accounting.parts[&RenamedByRule].named, [renamed("b:", "b_")]);
        accounting.take_back(RenamedByRule, |place| *place == at("b_"));
        assert_eq!(accounting.finish(), JobAccount::default());
    }

    #[test]
    fn a_place_moves_with_the_folder_it_is_in() {
        let mut accounting = JobAccounting::default();
        accounting.add(RenamedByRule, || renamed("d/a:", "d/a_"));
        accounting.add(Damaged, || missing("d/b", "", None));
        accounting.move_places(|_| at("d (2)/a_"));
        assert_eq!(accounting.finish(), JobAccount::of(vec![
            JobAccountPart { cause: Damaged, count: 1, named: vec![missing("d/b", "", None)] },
            JobAccountPart { cause: RenamedByRule, count: 1, named: vec![renamed("d/a:", "d (2)/a_")] },
        ]));
        // Which may not make more of them than there may be.
        let mut accounting = JobAccounting::default();
        (0..500).for_each(|_| accounting.add(RenamedByRule, || renamed("a", "b")));
        accounting.move_places(|_| at(&"x".repeat(1000)));
        assert_eq!((accounting.parts[&RenamedByRule].count, accounting.parts[&RenamedByRule].named.len()), (500, MOST_TEXT / 1001));
    }
}
