//! What is still to be extracted, shared by the threads that do it.

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use diogenes_archive::{ArchiveSecrets, JobCancelled};
use diogenes_archive_model::EntryRef;

use super::intake::RepeatedName;
use super::typed_name::NameDecision;
use crate::DestinationName;
use crate::pipeline::queue::LOOK_AGAIN;
use crate::pipeline::stage::JobStage;

/// One entry to be done, and what is known from the times it was tried.
#[derive(Debug, Clone)]
pub(crate) struct ExtractionWork {
    pub(crate) entry: EntryRef,
    /// `Some`: an entry before it has the name.
    pub(crate) repeated: Option<RepeatedName>,
    /// How often the system refused something.
    pub(crate) refused: u32,
    /// How many passwords somebody gave for it that did not open it.
    pub(crate) wrong_passwords: u32,
    /// For this entry alone. `NotAsked`: whatever is known for all.
    pub(crate) password: ArchiveSecrets,
    /// How often somebody had said something about passwords when it was tried last. If
    /// that has changed since, it is tried again before anybody is asked.
    pub(crate) known_then: u32,
    /// What to do about its name being taken, where that has to be known before there
    /// is a file.
    pub(crate) decided: Option<NameDecision>,
    /// The name that is about: one that somebody typed and that was taken too. `None`: the
    /// archive's.
    pub(crate) asked_about: Option<Box<DestinationName>>,
}

impl ExtractionWork {
    pub(crate) fn new(entry: EntryRef) -> Self {
        Self { entry, repeated: None, refused: 0, wrong_passwords: 0, password: ArchiveSecrets::NotAsked, known_then: 0, decided: None, asked_about: None }
    }
}

/// Entries that any of several threads may take, some of them more than once.
///
/// It is empty for good only when nothing is left in it, nobody is at work on any of
/// it, and none is set aside for an answer. So a thread that finds nothing waits, and
/// is there when an answer puts a thousand locked entries back.
#[derive(Debug)]
pub(crate) struct ExtractionWorkList {
    state: Mutex<ExtractionWorkListState>,
    changed: Condvar,
}

#[derive(Debug)]
struct ExtractionWorkListState {
    /// In the order to be taken. 96 bytes for each entry of the job, which is what a
    /// job's memory grows by.
    fresh: std::vec::IntoIter<EntryRef>,
    again: VecDeque<ExtractionWork>,
    /// Taken, and neither done nor set aside.
    under_way: usize,
    set_aside: usize,
}

impl ExtractionWorkList {
    pub(crate) fn new(entries: Vec<EntryRef>) -> Self {
        let state = ExtractionWorkListState { fresh: entries.into_iter(), again: VecDeque::new(), under_way: 0, set_aside: 0 };
        Self { state: Mutex::new(state), changed: Condvar::new() }
    }

    /// Of entries whose names others had first, in the archive's order.
    pub(crate) fn of_repeated(entries: Vec<(EntryRef, RepeatedName)>) -> Self {
        let again = entries.into_iter().map(|(entry, repeated)| ExtractionWork { repeated: Some(repeated), ..ExtractionWork::new(entry) }).collect();
        let list = Self::new(Vec::new());
        list.state().again = again;
        list
    }

    /// `None`: all of it is done. Everything taken is then given to one of the other
    /// methods.
    pub(crate) fn take(&self, stage: &JobStage) -> Result<Option<ExtractionWork>, JobCancelled> {
        let mut waiting = None;
        loop {
            stage.cx.checkpoint()?;
            let mut state = self.state();
            let next = state.again.pop_front().or_else(|| state.fresh.next().map(ExtractionWork::new));
            if let Some(work) = next {
                state.under_way += 1;
                return Ok(Some(work));
            }
            if state.under_way == 0 && state.set_aside == 0 {
                return Ok(None);
            }
            waiting.get_or_insert_with(|| stage.waiting());
            let _ = self.changed.wait_timeout(state, LOOK_AGAIN).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// It has its final place, or never will, or waits for one with its data staged.
    pub(crate) fn done(&self) {
        self.change(|state| state.under_way -= 1);
    }

    /// Somebody has to say something first. Then it is put back or dropped.
    pub(crate) fn set_aside(&self) {
        self.change(|state| {
            state.under_way -= 1;
            state.set_aside += 1;
        });
    }

    pub(crate) fn put_back(&self, work: ExtractionWork) {
        self.change(|state| {
            state.set_aside -= 1;
            state.again.push_back(work);
        });
    }

    pub(crate) fn drop_set_aside(&self) {
        self.change(|state| state.set_aside -= 1);
    }

    /// Once more, without asking.
    pub(crate) fn again(&self, work: ExtractionWork) {
        self.change(|state| {
            state.under_way -= 1;
            state.again.push_back(work);
        });
    }

    fn change(&self, change: impl FnOnce(&mut ExtractionWorkListState)) {
        change(&mut self.state());
        self.changed.notify_all();
    }

    fn state(&self) -> MutexGuard<'_, ExtractionWorkListState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
