//! What can be true of the state while the app runs, where that picks among texts (0054).
//!
//! The store says what holds and ranks nothing. A platform's plan says what is told of it.
//! Both know this crate, and neither knows the other.
//!
//! There is nothing here to combine: no "and", no "or" and no "not". If a plan needs one, that is
//! a decision to be made anew, and no member to be added (0054 section 5).

use std::fmt;

/// Declares an `enum` and the list of its members.
macro_rules! closed_set {
    ($(#[$enum_meta:meta])* $visibility:vis enum $name:ident { $( $(#[$variant_meta:meta])* $variant:ident, )+ }) => {
        $(#[$enum_meta])*
        $visibility enum $name {
            $( $(#[$variant_meta])* $variant, )+
        }

        impl $name {
            /// Every member, in the order written, which says nothing.
            pub const ALL: &'static [Self] = &[$( Self::$variant, )+];
        }
    };
}

closed_set! {
    /// What can be true of a job that has not ended. Several can be at once. In no order.
    ///
    /// What each means is the store's to say (`StoreView::job_circumstances`), and which of several is told a plan's
    /// (`PlanJobLineOrder`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
    pub enum JobCircumstance {
        /// It takes back what it has made and nothing came of, cancelled or done.
        CleaningUp,
        /// It was told to stop, whether or not it has heard yet.
        ToldToStop,
        /// A question of its is open, set aside or not. It may well be at work meanwhile.
        AsksSomething,
        /// It has not begun, and waits for others.
        Queued,
        /// Nothing has moved for a while, and it is inside a call that may never return.
        Stalled,
        /// It is paused, or was told to pause; and not if it was told to go on.
        StandsStill,
        /// Making folders is all that there is to see of it yet.
        MakesFolders,
        /// It has said how many bytes it has done, and does not know that there are none to do.
        HasAmounts,
    }
}

closed_set! {
    /// Why there is nothing to see in a list. Exactly one holds, by what they mean, so nobody ranks them.
    ///
    /// Which one is `StoreView::empty_list_case`'s to say, and what is shown then a plan's (`PlanTold`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
    pub enum EmptyListCase {
        /// The whole document has nothing in it.
        DocumentIsEmpty,
        /// The folder that is open has nothing in it.
        FolderIsEmpty,
        /// Nothing is there, and the document was not read to its end.
        NotAllWasRead,
        /// Something is searched for, and it is nowhere.
        NothingFound,
        /// The same in a document that was not read to its end: it may be in the rest.
        NothingFoundInWhatWasRead,
    }
}

/// Which circumstances hold of one job.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct JobCircumstances(u16);

const _: () = assert!(JobCircumstance::ALL.len() <= u16::BITS as usize);

impl JobCircumstances {
    /// Whether this one does.
    pub const fn holds(self, circumstance: JobCircumstance) -> bool {
        self.0 & Self::bit(circumstance) != 0
    }

    const fn bit(circumstance: JobCircumstance) -> u16 {
        1 << circumstance as u16
    }
}

impl FromIterator<JobCircumstance> for JobCircumstances {
    fn from_iter<I: IntoIterator<Item = JobCircumstance>>(members: I) -> Self {
        Self(members.into_iter().fold(0, |bits, member| bits | Self::bit(member)))
    }
}

/// By their names.
impl fmt::Debug for JobCircumstances {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(JobCircumstance::ALL.iter().filter(|member| self.holds(**member))).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_has_what_was_put_in_and_says_so() {
        for alone in JobCircumstance::ALL {
            let set: JobCircumstances = [*alone].into_iter().collect();
            assert!(JobCircumstance::ALL.iter().all(|member| set.holds(*member) == (member == alone)), "{set:?}");
        }
        let set: JobCircumstances = [JobCircumstance::Queued, JobCircumstance::ToldToStop, JobCircumstance::Queued].into_iter().collect();
        assert_eq!(format!("{set:?}"), "{ToldToStop, Queued}");
        assert_eq!(JobCircumstances::default(), [].into_iter().collect());
    }
}
