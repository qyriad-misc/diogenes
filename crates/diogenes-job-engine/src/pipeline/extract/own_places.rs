//! Which names in the destination something of this job has, so that each thing that it put there is counted
//! once (0070).
//!
//! **Places are counted, and not files.** A file has nothing to be known by that holds on every disk
//! ([`JobDestinationReplaced`]), and the question does not need it: whatever happened to the first `a/b` of
//! this job before its second took the place, there is one thing of this job's at `a/b` afterwards.
//!
//! Which names are one is told by the rules that were found out at the destination, by which the job decides
//! everything else about names. A disk can know more than they say: a folder that folds case inside one
//! that does not, the short names that Windows makes up, a character that is in its table and not in ours.
//! Then something is replaced at a name that the job does not know for its own, and is newer than the job.
//! It may be the job's, or somebody's who writes there at the same time, and nobody can tell. So it is not
//! counted, and the number becomes "at least".

use std::collections::HashSet;
use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher as _, Hasher as _};
use std::sync::{Mutex, PoisonError};

use crate::destination_name::NameDifferencesIgnored;
use crate::{DestinationName, DestinationNamingRules, JobDestinationReplaced};

/// A hash for each name and not the name, keyed anew for each job, as `DestinationNameClaims` has them and
/// with the same odds: two of a million are one about once in 40 million jobs, and then one thing is not counted.
pub(crate) struct OwnPlaces {
    ignored: NameDifferencesIgnored,
    keys: RandomState,
    taken: Mutex<HashSet<u64>>,
}

/// What a thing that has just got its name adds to what the job has put there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OwnPlace {
    OneMore,
    /// Something of the job's was there, or was put there.
    TheSame,
    /// Nobody can tell which of the two.
    PerhapsOneMore,
}

impl OwnPlaces {
    pub(crate) fn new(rules: &DestinationNamingRules) -> Self {
        Self { ignored: NameDifferencesIgnored::by(rules), keys: RandomState::new(), taken: Mutex::default() }
    }

    /// Something of the job's has the name `name` now, in the place of `replaced`.
    pub(crate) fn take(&self, name: &DestinationName, replaced: JobDestinationReplaced) -> OwnPlace {
        let is_new = self.taken.lock().unwrap_or_else(PoisonError::into_inner).insert(self.key(name));
        match replaced {
            _ if !is_new => OwnPlace::TheSame,
            JobDestinationReplaced::Nothing | JobDestinationReplaced::FromBefore => OwnPlace::OneMore,
            JobDestinationReplaced::SomethingNewer => OwnPlace::PerhapsOneMore,
        }
    }

    fn key(&self, name: &DestinationName) -> u64 {
        let mut hasher = self.keys.build_hasher();
        let mut form = Vec::new();
        for component in &name.components {
            form.clear();
            self.ignored.append_form(component.as_encoded_bytes(), &mut form);
            // The length first, so that where one component ends counts.
            hasher.write_usize(form.len());
            hasher.write(&form);
        }
        hasher.finish()
    }
}

/// How many and not which: they are hashes, and there may be a million.
impl fmt::Debug for OwnPlaces {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let taken = self.taken.lock().unwrap_or_else(PoisonError::into_inner).len();
        f.debug_struct("OwnPlaces").field("ignored", &self.ignored).field("taken", &taken).finish_non_exhaustive()
    }
}
