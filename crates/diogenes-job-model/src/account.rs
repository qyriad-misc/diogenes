//! What became of the entries that did not simply end up under their own names (0033): how many
//! of each cause, and which.
//!
//! Not the diagnostics, which are a log: capped across all kinds, sent when something is planned,
//! and silent about what somebody chose. Nothing here is made from one.

use serde::{Deserialize, Serialize};

use crate::{JobFailure, JobItemLabel, JobWireOsString};

/// What became of the entries that did not simply end up under their own names. The counts are
/// exact, however many there are. The names are the first of each cause.
///
/// Whoever makes one counts a thing when it is decided, and a name only once the thing has its
/// place, with the name that it has there: a name that was planned may be another file's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAccount {
    /// One for each cause that occurred, in the causes' order.
    parts: Vec<JobAccountPart>,
}

/// All that has one cause.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAccountPart {
    pub cause: JobAccountCause,
    /// Never 0, and exact.
    pub count: u64,
    /// The first of them, in the order in which they came about: with several threads that is not
    /// the archive's. The engine names 500 of each cause at most, and none of
    /// [`KeptExistingAsChosen`](JobAccountCause::KeptExistingAsChosen).
    pub named: Vec<JobAccountItem>,
}

/// One entry or folder, and what became of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAccountItem {
    /// As the archive calls it, from its top.
    pub item: JobItemLabel,
    pub fate: JobAccountFate,
}

/// Where it is, or why it is not there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobAccountFate {
    /// Why, in the words in which a question would have said it. Its `to` is `None`: `item` says
    /// that.
    NotThere(JobFailure),
    /// Where it is, relative to the destination.
    NowAt(JobWireOsString),
}

/// Why something is in the account. In the order of the [classes](JobAccountClass), a line each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum JobAccountCause {
    /// Its data is not what the archive says it is.
    Damaged,
    /// Nobody gave a password that fits it.
    NeedsPassword,
    /// A method that no backend at hand reads, or something that is no file, folder or link.
    NotSupported,
    /// Its name leads out of the destination, cannot be there, or is taken by something that can
    /// not be replaced.
    NoPlaceForIt,
    /// A second name for a file that this job did not extract.
    NothingToLinkTo,
    /// The disk, or a facility of the system.
    SystemRefused,
    /// Something had its name, and an unattended job had nobody to ask.
    TakenAndNobodyAsked,

    /// The unfinished file of an entry that failed, which could not be removed. The entry itself is
    /// counted by why it failed.
    IncompleteFileLeft,

    /// The destination takes no such name.
    RenamedByRule,
    /// Its name was taken, and the job chose another by itself.
    RenamedBecauseTaken,
    /// A folder whose name is that of another in the archive, by the destination's rules for
    /// case or normalisation: what is in it lies in that one.
    FoldersMerged,

    /// Something had its name, and somebody chose that this stays: by an answer, by one for all, by
    /// dismissing the question, or beforehand.
    KeptExistingAsChosen,
}

/// What the causes amount to for a person. The sentences with numbers are made of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum JobAccountClass {
    LeftOut,
    LeftIncomplete,
    CalledOtherwise,
    KeptAsChosen,
}

impl JobAccountClass {
    /// Every class, in the order in which a person is told of them: what they would miss first, and last what they chose.
    pub const ALL: [Self; 4] = [Self::LeftOut, Self::LeftIncomplete, Self::CalledOtherwise, Self::KeptAsChosen];

    /// Where it stands in [`ALL`](Self::ALL). A class more does not compile until it has a place, and then not until it stands there.
    const fn place(self) -> usize {
        match self {
            Self::LeftOut => 0,
            Self::LeftIncomplete => 1,
            Self::CalledOtherwise => 2,
            Self::KeptAsChosen => 3,
        }
    }
}

const _: () = {
    let mut at = 0;
    while at < JobAccountClass::ALL.len() {
        assert!(JobAccountClass::ALL[at].place() == at, "`JobAccountClass::ALL` has a class twice, or in another place than it is told in");
        at += 1;
    }
};

/// How many of each class.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobAccountCounts {
    pub left_out: u64,
    pub left_incomplete: u64,
    pub called_otherwise: u64,
    pub kept_as_chosen: u64,
}

/// How loud the end of a job is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum JobEndStanding {
    /// All is as it was asked for.
    Plain,
    /// Not all, and that is as somebody chose.
    AsChosen,
    /// There is something that nobody chose, and that somebody will look for or trip over.
    NeedsAttention,
}

impl JobAccount {
    /// Of these, in any order. Two parts of one cause are a mistake of whoever made them; the
    /// counts are right all the same.
    pub fn of(mut parts: Vec<JobAccountPart>) -> Self {
        parts.retain(|part| part.count > 0);
        parts.sort_by_key(|part| part.cause);
        Self { parts }
    }

    /// One for each cause that occurred, in the causes' order.
    pub fn parts(&self) -> &[JobAccountPart] {
        &self.parts
    }

    /// Whether anything is named, and not only counted.
    pub fn names_something(&self) -> bool {
        self.parts.iter().any(|part| !part.named.is_empty())
    }

    pub fn counts(&self) -> JobAccountCounts {
        let mut counts = JobAccountCounts::default();
        for part in &self.parts {
            let of_its_class = counts.of_mut(part.cause.class());
            *of_its_class = of_its_class.saturating_add(part.count);
        }
        counts
    }

    /// What it takes in memory, about: for whoever keeps many.
    pub fn bytes_held(&self) -> usize {
        self.parts.iter().map(|part| size_of::<JobAccountPart>() + part.named.len() * size_of::<JobAccountItem>() + part.text()).sum()
    }
}

impl JobAccountPart {
    /// Bytes in all the strings of what it names.
    pub fn text(&self) -> usize {
        self.named.iter().map(JobAccountItem::text).sum()
    }
}

impl JobAccountItem {
    /// Bytes in all its strings.
    pub fn text(&self) -> usize {
        let of_label = |label: &JobItemLabel| label.0.len();
        let of_fate = match &self.fate {
            JobAccountFate::NotThere(JobFailure { what, to, remedy, way_past: _ }) => what.len() + to.as_ref().map_or(0, of_label) + remedy.as_ref().map_or(0, String::len),
            JobAccountFate::NowAt(JobWireOsString::Unix(bytes)) => bytes.len(),
            JobAccountFate::NowAt(JobWireOsString::Windows(units)) => size_of_val(&units[..]),
        };
        of_label(&self.item) + of_fate
    }
}

impl JobAccountCause {
    /// Every one, in their order.
    pub const ALL: [Self; 12] = [
        Self::Damaged, Self::NeedsPassword, Self::NotSupported, Self::NoPlaceForIt, Self::NothingToLinkTo, Self::SystemRefused, Self::TakenAndNobodyAsked,
        Self::IncompleteFileLeft,
        Self::RenamedByRule, Self::RenamedBecauseTaken, Self::FoldersMerged,
        Self::KeptExistingAsChosen,
    ];

    pub const fn class(self) -> JobAccountClass {
        match self {
            Self::Damaged | Self::NeedsPassword | Self::NotSupported | Self::NoPlaceForIt | Self::NothingToLinkTo | Self::SystemRefused | Self::TakenAndNobodyAsked => {
                JobAccountClass::LeftOut
            }
            Self::IncompleteFileLeft => JobAccountClass::LeftIncomplete,
            Self::RenamedByRule | Self::RenamedBecauseTaken | Self::FoldersMerged => JobAccountClass::CalledOtherwise,
            Self::KeptExistingAsChosen => JobAccountClass::KeptAsChosen,
        }
    }
}

impl JobAccountCounts {
    /// Of a job that did all that was asked, as it was asked.
    pub const NONE: Self = Self { left_out: 0, left_incomplete: 0, called_otherwise: 0, kept_as_chosen: 0 };

    /// The only place that decides how loud an end is.
    pub const fn standing(self) -> JobEndStanding {
        match self {
            Self { left_out: 0, left_incomplete: 0, called_otherwise: 0, kept_as_chosen: 0 } => JobEndStanding::Plain,
            Self { left_out: 0, left_incomplete: 0, called_otherwise: 0, kept_as_chosen: _ } => JobEndStanding::AsChosen,
            _ => JobEndStanding::NeedsAttention,
        }
    }

    /// What was asked for and not done, whoever chose that: what a script is told (0033 section 1).
    pub const fn entries_left_out(self) -> u64 {
        self.left_out.saturating_add(self.kept_as_chosen)
    }

    fn of_mut(&mut self, class: JobAccountClass) -> &mut u64 {
        match class {
            JobAccountClass::LeftOut => &mut self.left_out,
            JobAccountClass::LeftIncomplete => &mut self.left_incomplete,
            JobAccountClass::CalledOtherwise => &mut self.called_otherwise,
            JobAccountClass::KeptAsChosen => &mut self.kept_as_chosen,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use JobAccountCause::*;

    fn unnamed(cause: JobAccountCause, count: u64) -> JobAccountPart {
        JobAccountPart { cause, count, named: Vec::new() }
    }

    #[test]
    fn the_causes_are_in_the_order_of_their_classes() {
        assert!(JobAccountCause::ALL.is_sorted());
        assert!(JobAccountCause::ALL.map(JobAccountCause::class).is_sorted());
        let account = JobAccount::of(JobAccountCause::ALL.iter().rev().map(|cause| unnamed(*cause, 1)).collect());
        assert_eq!(account.parts().iter().map(|part| part.cause).collect::<Vec<_>>(), JobAccountCause::ALL);
        assert_eq!(account.counts(), JobAccountCounts { left_out: 7, left_incomplete: 1, called_otherwise: 3, kept_as_chosen: 1 });
        assert_eq!(account.counts().entries_left_out(), 8);
    }

    #[test]
    fn what_somebody_chose_is_not_what_needs_attention() {
        let standing = |cause| {
            JobAccount::of(vec![unnamed(KeptExistingAsChosen, 3), unnamed(cause, 1)]).counts().standing()
        };
        for cause in JobAccountCause::ALL {
            let expected = if cause == KeptExistingAsChosen { JobEndStanding::AsChosen } else { JobEndStanding::NeedsAttention };
            assert_eq!(standing(cause), expected, "{cause:?}");
        }
        assert_eq!(JobAccountCounts::default().standing(), JobEndStanding::Plain);
    }

    /// Every string of an item counts, for whoever sets a limit.
    #[test]
    fn all_text_of_an_item_is_counted() {
        let because = JobFailure { what: "ab".to_owned(), to: Some(JobItemLabel("c".to_owned())), remedy: Some("defg".to_owned()), way_past: None };
        let fates = [(JobAccountFate::NotThere(because), 7), (JobAccountFate::NowAt(JobWireOsString::Unix(vec![0; 5])), 5), (JobAccountFate::NowAt(JobWireOsString::Windows(vec![0; 5])), 10)];
        let named: Vec<_> = fates.iter().map(|(fate, _)| JobAccountItem { item: JobItemLabel("xyz".to_owned()), fate: fate.clone() }).collect();
        for (item, (_, text)) in named.iter().zip(&fates) {
            assert_eq!(item.text(), 3 + text);
        }
        let account = JobAccount::of(vec![JobAccountPart { cause: Damaged, count: 9, named }]);
        assert!(account.names_something() && account.bytes_held() > 31);
    }
}
