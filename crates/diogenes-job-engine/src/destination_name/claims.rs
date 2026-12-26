//! Whether two entries want one name (0007 D6; 0016 item 3).

use std::collections::HashMap;
use std::collections::hash_map::{Entry, RandomState};
use std::fmt;
use std::hash::{BuildHasher as _, Hasher as _};

use diogenes_job_proto::DestinationNameChange;

use super::same_name::NameDifferencesIgnored;
use super::{DestinationName, DestinationNamingRules};

/// The names one job has given out, so that two entries that want one are
/// noticed before the second takes it for a file that was there already (0007
/// D6; 0016 item 3).
///
/// Names count as equal by the destination's rules for case and normalisation. A
/// folder may be claimed often, and by the path of an entry inside it: `Docs/a`
/// and `docs/b` share a folder where case does not count, and nothing is said.
/// The file system has its own tables for both and the last word: a pair this
/// misses is met by the commit, which never replaces unasked.
///
/// One for a job, in memory a hash for each name and not the name. Hashes are
/// keyed anew for each job, so an archive cannot be made whose names collide in
/// them. By chance two of a million names do with odds of about one in 40
/// million, and then a conflict is reported that is none.
pub struct DestinationNameClaims {
    rules: DestinationNamingRules,
    keys: RandomState,
    /// By the hash of the name with everything left out that does not count here.
    claimed: HashMap<u64, DestinationNameClaim>,
}

/// Half a hash is enough for the two that only say *why* names collided.
#[derive(Debug, Clone, Copy)]
struct DestinationNameClaim {
    ordinal: u64,
    /// Of the name as it is.
    exact: u32,
    /// Of the name with only the differences of normalisation left out.
    in_its_own_case: u32,
    is_folder: bool,
}

/// Who has the name already (0016 item 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestinationNameCollision {
    /// The entry that claimed it first: "a conflict … naming both entries". If the
    /// name is a folder's, the first entry in it, or the folder's own.
    pub with_ordinal: u64,
    /// `CaseFoldCollision` or `NormalisationCollision`; `None` if the names are
    /// the same. The first also if the names differ in both.
    pub only_because: Option<DestinationNameChange>,
}

impl DestinationNameClaims {
    pub fn new(rules: DestinationNamingRules) -> Self {
        Self { rules, keys: RandomState::new(), claimed: HashMap::new() }
    }

    /// Takes `name` for the entry of that ordinal, and the folders on the way to
    /// it. After an `Err` the name is still the first entry's, and the second is a
    /// conflict under `JobConflictPolicy`.
    ///
    /// The collision may be with a folder on the way: `a` is a file, and here is
    /// `a/b`. The destination itself is nobody's, so an entry that is it (`./`)
    /// takes nothing.
    pub fn claim(&mut self, name: &DestinationName, is_folder: bool, ordinal: u64) -> Result<(), DestinationNameCollision> {
        let ignored = NameDifferencesIgnored::by(&self.rules);
        let mut same_here = self.keys.build_hasher();
        let mut in_its_own_case = same_here.clone();
        let mut exact = same_here.clone();
        let mut form = Vec::new();

        for (depth, component) in name.components.iter().enumerate() {
            let component = component.as_encoded_bytes();
            // The length first, so that where one component ends counts.
            for (hasher, ignored) in [(&mut same_here, Some(ignored)), (&mut in_its_own_case, Some(ignored.but_not_case())), (&mut exact, None)] {
                form.clear();
                match ignored {
                    Some(ignored) => ignored.append_form(component, &mut form),
                    None => form.extend_from_slice(component),
                }
                hasher.write_usize(form.len());
                hasher.write(&form);
            }

            let claim = DestinationNameClaim {
                ordinal,
                exact: exact.finish() as u32,
                in_its_own_case: in_its_own_case.finish() as u32,
                is_folder: is_folder || depth + 1 < name.components.len(),
            };
            match self.claimed.entry(same_here.finish()) {
                Entry::Vacant(free) => {
                    free.insert(claim);
                }
                Entry::Occupied(first) if first.get().is_folder && claim.is_folder => {}
                Entry::Occupied(first) => return Err(claim.collision_with(first.get())),
            }
        }
        Ok(())
    }
}

impl DestinationNameClaim {
    fn collision_with(&self, first: &Self) -> DestinationNameCollision {
        let only_because = if self.exact == first.exact {
            None
        } else if self.in_its_own_case == first.in_its_own_case {
            Some(DestinationNameChange::NormalisationCollision)
        } else {
            Some(DestinationNameChange::CaseFoldCollision)
        };
        DestinationNameCollision { with_ordinal: first.ordinal, only_because }
    }
}

/// How many and not which: they are hashes, and there may be a million.
impl fmt::Debug for DestinationNameClaims {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DestinationNameClaims").field("rules", &self.rules).field("claimed", &self.claimed.len()).finish_non_exhaustive()
    }
}
