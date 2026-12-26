//! How many folders an archive may bring that it does not list.

use serde::{Deserialize, Serialize};

/// Up to how many folders are taken from an archive that no entry of it stands for, because they
/// are only on the way to something: `d` and `d/d`, if all that is listed is `d/d/f` (0036
/// section 2). A name of a few thousand letters can go through as many folders, and packs to almost
/// nothing, so without a limit a small file makes any number of them.
///
/// The engine asks it about folders on a disk, and the store about rows for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum JobUnlistedFolderLimit {
    /// Whichever of the two is more.
    AtMost {
        /// So many, however few entries there are.
        always: u64,
        /// So many for each entry of the archive. No honest archive that was counted has one.
        for_each_entry: u64,
    },
    /// As many as the archive's names go through.
    Unlimited,
}

impl JobUnlistedFolderLimit {
    /// May there be so many unlisted folders, for so many entries? Whoever is about to make one
    /// more counts it among them.
    pub const fn allows(self, unlisted_folders: u64, entries: u64) -> bool {
        match self {
            Self::AtMost { always, for_each_entry } => unlisted_folders <= always || unlisted_folders <= entries.saturating_mul(for_each_entry),
            Self::Unlimited => true,
        }
    }
}

/// 10,000, or four for each entry.
impl Default for JobUnlistedFolderLimit {
    fn default() -> Self {
        Self::AtMost { always: 10_000, for_each_entry: 4 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last number that is allowed, and the first that is not (0036, test 2).
    #[test]
    fn the_larger_of_the_two_numbers_is_the_limit() {
        let limit = JobUnlistedFolderLimit::default();
        for (entries, most) in [(0, 10_000), (1, 10_000), (2_500, 10_000), (2_501, 10_004), (30_000, 120_000)] {
            assert!(limit.allows(most, entries), "{most} for {entries}");
            assert!(!limit.allows(most + 1, entries), "{} for {entries}", most + 1);
        }
    }

    #[test]
    fn a_limit_of_nothing_allows_none_and_no_limit_allows_all() {
        let none = JobUnlistedFolderLimit::AtMost { always: 0, for_each_entry: 0 };
        assert!(none.allows(0, 0));
        assert!(!none.allows(1, u64::MAX));
        assert!(JobUnlistedFolderLimit::Unlimited.allows(u64::MAX, 0));
    }

    /// The numbers can be anybody's, and the product need not fit.
    #[test]
    fn a_product_that_is_too_large_is_as_large_as_can_be() {
        let limit = JobUnlistedFolderLimit::AtMost { always: 0, for_each_entry: 4 };
        assert!(limit.allows(u64::MAX, u64::MAX / 2 + 1));
    }
}
