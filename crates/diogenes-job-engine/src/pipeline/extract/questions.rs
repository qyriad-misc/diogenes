//! What an extraction has to ask, and what waits for the answers (0008 §3, "Prompts").
//!
//! No worker ever waits for a person. An entry that needs an answer is laid here, and
//! its thread goes on with the next; for each kind of question one thread does the
//! asking, so that one question of a kind is open at a time and the others queue
//! behind it.
//!
//! What may lie here is bounded. A conflict's file is staged and takes room on the disk
//! (`max_staged_uncommitted`), and entries that a full disk refuses would otherwise pile
//! up as fast as they can be opened. At the bound nobody begins another entry, and the
//! job is parked until somebody answers.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use diogenes_archive::{ArchiveSecrets, JobCancelled};
use diogenes_archive_model::{EntryPath, EntryTimestamp};
use diogenes_job_model::{
    JobConflictChoice, JobConflictPolicy, JobEntryFailedChoice, JobFileFacts, JobFileKind, JobItemLabel, JobPassword, JobPromptAnswer, JobPromptQuestion, JobPromptRoute,
    JobPromptScope, JobRefusedName, JobSyscall, JobSyscallSite,
};
use diogenes_job_proto::JobStagedLimit;

use super::entry::{Extraction, ExtractionTicket, StagedEntry, wire};
use super::listed_time::instant_of;
use super::places::ExtractionPlace;
use super::typed_name::{NameDecision, name_as_typed};
use super::trouble::{EntryFailure, EntryTrouble, label};
use super::work_list::{ExtractionWork, ExtractionWorkList};
use crate::DestinationName;
use crate::local_archive::timestamp;
use crate::pipeline::queue::LOOK_AGAIN;
use crate::pipeline::stage::{JobStage, JobStop};

/// Entries that failed and may yet be tried again, at most. They hold nothing but
/// themselves, and a thousand say that the trouble is not theirs. No ruling fixes it.
const MOST_FAILED_WAITING: usize = 1000;

/// Every answer is written out where one is read, so that a new one cannot be taken for "skip"
/// (0028 item 6.7).
pub(super) const NO_ANSWER_TO_ANOTHER: &str = "the control thread lets no answer to another question through";

/// The open questions of one extraction, and the answers that stand.
#[derive(Debug)]
pub(crate) struct ExtractionQuestions {
    /// An unattended job under `Ask`: skipping was nobody's decision, so it is said each
    /// time (0008 §3).
    nobody_was_asked: bool,
    limit: JobStagedLimit,
    state: Mutex<ExtractionQuestionsState>,
    changed: Condvar,
}

#[derive(Debug)]
struct ExtractionQuestionsState {
    /// No more questions will come.
    closed: bool,

    conflicts: VecDeque<ConflictToDecide>,
    /// Of `conflicts`, and of the one being decided.
    undecided: JobStagedLimit,
    /// What to do about a taken name, if nobody need be asked.
    standing_choice: Option<JobConflictChoice>,

    /// The entry that is asked about, and the others that a password was wanted for,
    /// which are not named and may be all there are.
    locked: Option<(ExtractionWork, Arc<ExtractionWorkList>, EntryPath)>,
    also_locked: Vec<(ExtractionWork, Arc<ExtractionWorkList>)>,
    /// That somebody gave for all entries, the last one first.
    passwords: Vec<JobPassword>,
    no_password_will_come: bool,
    /// Grows with every answer about passwords.
    password_answers: u32,

    failed: VecDeque<FailedEntry>,
    standing_failed_choice: Option<JobEntryFailedChoice>,
}

/// An entry whose name is taken.
#[derive(Debug)]
pub(crate) enum ConflictToDecide {
    /// The usual case (0008 §3): it is extracted, and only its commit waits.
    Staged(StagedEntry),
    /// Where nothing can be staged, the file cannot be written before it is known where.
    /// `refused`: what somebody typed last, and the disk does not take.
    BeforeWriting { path: EntryPath, name: DestinationName, size: Option<u64>, modified: Option<EntryTimestamp>, refused: Option<JobRefusedName>, ticket: ExtractionTicket },
}

/// What of a conflict makes the question.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AskedAbout<'c> {
    pub(crate) path: &'c EntryPath,
    pub(crate) name: &'c DestinationName,
    /// What it will be. If it is staged, that is looked at.
    pub(crate) kind: JobFileKind,
    pub(crate) size: Option<u64>,
    /// As the archive says.
    pub(crate) modified: Option<EntryTimestamp>,
    /// Its name in staging, if it is there.
    pub(crate) staged: Option<&'c DestinationName>,
}

impl<'c> AskedAbout<'c> {
    fn of(staged: &'c StagedEntry) -> Self {
        Self { path: &staged.path, name: &staged.name, kind: JobFileKind::File, size: Some(staged.bytes), modified: staged.modified, staged: Some(staged.staged()) }
    }
}

/// An entry that the system refused something for.
#[derive(Debug)]
struct FailedEntry {
    path: EntryPath,
    size: Option<u64>,
    failure: EntryFailure,
    work: ExtractionWork,
    list: Arc<ExtractionWorkList>,
}

impl ConflictToDecide {
    fn staged_bytes(&self) -> u64 {
        match self {
            Self::Staged(staged) => staged.bytes,
            Self::BeforeWriting { .. } => 0,
        }
    }
}

impl ExtractionQuestions {
    pub(crate) fn new(policy: JobConflictPolicy, route: JobPromptRoute, limit: JobStagedLimit) -> Self {
        let is_unattended = route == JobPromptRoute::Unattended;
        let state = ExtractionQuestionsState {
            closed: false,
            conflicts: VecDeque::new(),
            undecided: JobStagedLimit { bytes: 0, entries: 0 },
            standing_choice: match policy {
                JobConflictPolicy::Ask => is_unattended.then_some(JobConflictChoice::Skip),
                JobConflictPolicy::Skip => Some(JobConflictChoice::Skip),
                JobConflictPolicy::Overwrite => Some(JobConflictChoice::Overwrite),
                JobConflictPolicy::KeepBoth => Some(JobConflictChoice::KeepBoth),
            },
            locked: None,
            also_locked: Vec::new(),
            passwords: Vec::new(),
            no_password_will_come: is_unattended,
            password_answers: 0,
            failed: VecDeque::new(),
            standing_failed_choice: is_unattended.then_some(JobEntryFailedChoice::Skip),
        };
        Self { nobody_was_asked: policy == JobConflictPolicy::Ask && is_unattended, limit, state: Mutex::new(state), changed: Condvar::new() }
    }

    /// Before each new entry. Returns at once unless as much is waiting for answers as may
    /// be; then when some of it has been decided.
    pub(crate) fn wait_for_room(&self, stage: &JobStage) -> Result<(), JobCancelled> {
        self.wait_until(stage, |state| {
            let is_full = state.undecided.bytes >= self.limit.bytes.max(1) || state.undecided.entries >= self.limit.entries.max(1);
            (!is_full && state.failed.len() < MOST_FAILED_WAITING).then_some(())
        })
    }

    /// Waits until every name is decided. More may be laid here afterwards.
    pub(crate) fn wait_until_decided(&self, stage: &JobStage) -> Result<(), JobCancelled> {
        self.wait_until(stage, |state| (state.undecided.entries == 0).then_some(()))
    }

    /// Nothing more will need an answer, so those who ask may go.
    pub(crate) fn close(&self) {
        self.change(|state| state.closed = true);
    }

    // ---- names that are taken ------------------------------------------------------

    pub(crate) fn nobody_was_asked(&self) -> bool {
        self.nobody_was_asked
    }

    pub(crate) fn standing_choice(&self) -> Option<JobConflictChoice> {
        self.state().standing_choice
    }

    pub(crate) fn decide(&self, conflict: ConflictToDecide) {
        self.change(|state| {
            state.undecided.entries += 1;
            state.undecided.bytes += conflict.staged_bytes();
            state.conflicts.push_back(conflict);
        });
    }

    /// The life of the thread that asks about names.
    pub(crate) fn ask_about_conflicts(&self, extraction: &Extraction, stage: &JobStage) -> Result<(), JobStop> {
        while let Some(conflict) = self.wait_until(stage, |state| next_or_closed(state.conflicts.pop_front(), state.closed))? {
            let staged_bytes = conflict.staged_bytes();
            match conflict {
                ConflictToDecide::Staged(staged) => self.see_to_its_name(staged, extraction, stage)?,
                ConflictToDecide::BeforeWriting { path, name, size, modified, refused, ticket } => {
                    let about = AskedAbout { path: &path, name: &name, kind: JobFileKind::File, size, modified, staged: None };
                    let decided = self.decision_about(extraction, &about, refused, stage)?;
                    let ExtractionTicket { mut work, list } = ticket;
                    let list = list.expect("what comes by once is asked about at once");
                    if let Some(NameDecision::Choice(JobConflictChoice::Skip)) = decided {
                        extraction.skip(&path, &name, size, stage);
                        list.drop_set_aside();
                    } else {
                        work.decided = decided;
                        list.put_back(work);
                    }
                }
            }
            self.change(|state| {
                state.undecided.entries -= 1;
                state.undecided.bytes -= staged_bytes;
            });
        }
        Ok(())
    }

    /// `None`: what had the name is gone, so there is nothing to decide.
    fn decision_about(&self, extraction: &Extraction, conflict: &AskedAbout<'_>, mut refused: Option<JobRefusedName>, stage: &JobStage) -> Result<Option<NameDecision>, JobCancelled> {
        loop {
            if let Some(choice) = self.standing_choice() {
                return Ok(Some(NameDecision::Choice(choice)));
            }
            let Some(question) = question_about(extraction, conflict, refused.take(), stage) else { return Ok(None) };
            return Ok(Some(match stage.cx.ask(question)? {
                JobPromptAnswer::Conflict { choice, scope } => {
                    if scope == JobPromptScope::AllOfThisKind {
                        self.change(|state| state.standing_choice = Some(choice));
                    }
                    NameDecision::Choice(choice)
                }
                JobPromptAnswer::KeepBothAs { name } => match name_as_typed(&name, conflict.name, extraction.naming()) {
                    Ok(name) => NameDecision::Under(name),
                    Err(because) => {
                        refused = Some(because);
                        continue;
                    }
                },
                JobPromptAnswer::Dismissed => NameDecision::Choice(JobConflictChoice::Skip),
                JobPromptAnswer::Password { .. } | JobPromptAnswer::EntryFailed { .. } | JobPromptAnswer::GoAhead => unreachable!("{NO_ANSWER_TO_ANOTHER}"),
            }));
        }
    }

    /// An entry that is extracted, until it has a name or is left out. A name that somebody typed
    /// can be taken too, and then the question is about that one (0028 item 6.4).
    fn see_to_its_name(&self, mut staged: StagedEntry, extraction: &Extraction, stage: &JobStage) -> Result<(), JobStop> {
        let mut refused = None;
        let (path, bytes) = (staged.path.clone(), staged.bytes);
        let settled = loop {
            break match self.decision_about(extraction, &AskedAbout::of(&staged), refused.take(), stage)? {
                Some(NameDecision::Choice(choice)) => extraction.settle_as(choice, staged, stage),
                // If the name is free now, and taken again by the time it is used, that is
                // a conflict of its own. Without a question, or two that fight over the
                // name would have the person answer for ever.
                Some(NameDecision::WhateverIsFree) | None => extraction.settle_or_number(staged, stage),
                Some(NameDecision::Under(name)) => match extraction.settle_under(name, staged, stage) {
                    Ok(None) => Ok(()),
                    Ok(Some((again, why))) => {
                        (staged, refused) = (again, why);
                        continue;
                    }
                    Err(trouble) => Err(trouble),
                },
            };
        };
        match settled {
            Ok(()) => {}
            Err(EntryTrouble::Stop(stop)) => return Err(stop),
            Err(_) if stage.is_ending() => return Err(JobStop::Cancelled),
            Err(EntryTrouble::Locked) => unreachable!("it was read already"),
            Err(EntryTrouble::Failed(failure)) => {
                stage.ledger().wasted(bytes);
                extraction.give_up(&path, failure, Some(bytes), stage);
            }
        }
        Ok(())
    }

    /// For an entry that cannot be laid aside: the calling thread waits.
    pub(crate) fn ask_at_once(&self, extraction: &Extraction, conflict: AskedAbout<'_>, refused: Option<JobRefusedName>, stage: &JobStage) -> Result<NameDecision, JobCancelled> {
        Ok(self.decision_about(extraction, &conflict, refused, stage)?.unwrap_or(NameDecision::WhateverIsFree))
    }

    // ---- entries that are locked -----------------------------------------------------

    /// What to try on a locked entry, the likeliest first, never empty; and how many
    /// answers there had been.
    pub(crate) fn known_secrets(&self) -> (Vec<ArchiveSecrets>, u32) {
        let state = self.state();
        // Last what the archive itself was opened with.
        let rest = if state.no_password_will_come { ArchiveSecrets::Declined } else { ArchiveSecrets::NotAsked };
        (state.passwords.iter().cloned().map(ArchiveSecrets::Password).chain([rest]).collect(), state.password_answers)
    }

    /// The likeliest of them alone, for the decoder of a stream: it asks when that does not
    /// fit, and does not try all.
    pub(crate) fn secrets_for_all(&self) -> ArchiveSecrets {
        self.known_secrets().0.swap_remove(0)
    }

    pub(crate) fn no_password_will_come(&self) -> bool {
        self.state().no_password_will_come
    }

    /// `work` is under way on `list` and could not be opened with what was known.
    pub(crate) fn unlock(&self, mut work: ExtractionWork, list: Arc<ExtractionWorkList>, path: &EntryPath) {
        let mut state = self.state();
        // Somebody has answered since it was tried.
        if work.password == ArchiveSecrets::NotAsked && work.known_then != state.password_answers {
            drop(state);
            list.again(work);
            return;
        }
        if work.password != ArchiveSecrets::NotAsked {
            work.wrong_passwords += 1;
            work.password = ArchiveSecrets::NotAsked;
        } else {
            work.wrong_passwords = work.wrong_passwords.max(state.passwords.len() as u32);
        }
        list.set_aside();
        if state.locked.is_none() {
            state.locked = Some((work, list, path.clone()));
        } else {
            state.also_locked.push((work, list));
        }
        drop(state);
        self.changed.notify_all();
    }

    /// The life of the thread that asks for passwords.
    ///
    /// An answer sends every locked entry back to be tried, whomever it was for: which of
    /// them it opens is found by trying, and the first that it does not is asked about
    /// next. A question that is dismissed is not put again for the others: there is no
    /// other way to say "I do not know it", and an archive may hold a million of them.
    pub(crate) fn ask_for_passwords(&self, stage: &JobStage) -> Result<(), JobStop> {
        let next = |state: &mut ExtractionQuestionsState| {
            let locked = state.locked.as_ref().map(|(work, _, path)| (label(path), work.wrong_passwords + 1));
            next_or_closed(locked, state.closed)
        };
        while let Some((for_entry, attempt)) = self.wait_until(stage, next)? {
            let answer = stage.cx.ask(JobPromptQuestion::Password { for_entry: Some(for_entry), attempt })?;
            self.change(|state| {
                let (mut work, list, _) = state.locked.take().expect("only this thread takes it");
                state.password_answers += 1;
                match answer {
                    JobPromptAnswer::Password { password, scope: JobPromptScope::ThisOne } => work.password = ArchiveSecrets::Password(password),
                    JobPromptAnswer::Password { password, scope: JobPromptScope::AllOfThisKind } => state.passwords.insert(0, password),
                    JobPromptAnswer::Dismissed => state.no_password_will_come = true,
                    JobPromptAnswer::Conflict { .. } | JobPromptAnswer::KeepBothAs { .. } | JobPromptAnswer::EntryFailed { .. } | JobPromptAnswer::GoAhead => unreachable!("{NO_ANSWER_TO_ANOTHER}"),
                }
                list.put_back(work);
                std::mem::take(&mut state.also_locked).into_iter().for_each(|(work, list)| list.put_back(work));
            });
        }
        Ok(())
    }

    /// For the one decoder of a stream, which waits (0008 §3: "sequential formats park").
    /// `attempts` were made on this entry before.
    pub(crate) fn ask_for_password_at_once(&self, path: Option<&EntryPath>, attempts: u32, stage: &JobStage) -> Result<ArchiveSecrets, JobCancelled> {
        if self.no_password_will_come() {
            return Ok(ArchiveSecrets::Declined);
        }
        let answer = stage.cx.ask(JobPromptQuestion::Password { for_entry: path.map(label), attempt: attempts + 1 })?;
        Ok(match answer {
            JobPromptAnswer::Password { password, scope } => {
                if scope == JobPromptScope::AllOfThisKind {
                    self.change(|state| state.passwords.insert(0, password.clone()));
                }
                ArchiveSecrets::Password(password)
            }
            JobPromptAnswer::Dismissed => {
                self.change(|state| state.no_password_will_come = true);
                ArchiveSecrets::Declined
            }
            JobPromptAnswer::Conflict { .. } | JobPromptAnswer::KeepBothAs { .. } | JobPromptAnswer::EntryFailed { .. } | JobPromptAnswer::GoAhead => unreachable!("{NO_ANSWER_TO_ANOTHER}"),
        })
    }

    // ---- entries that failed -----------------------------------------------------------

    /// Lays a failed entry here, or sends it back, if it may yet succeed. Gives it back if
    /// that is not so.
    pub(crate) fn retry(&self, failure: EntryFailure, path: &EntryPath, size: Option<u64>, ticket: ExtractionTicket) -> Option<(EntryFailure, ExtractionTicket)> {
        let ExtractionTicket { mut work, list } = ticket;
        let mut state = self.state();
        let is_hopeless = !failure.worth_retrying || state.standing_failed_choice == Some(JobEntryFailedChoice::Skip);
        let Some(list) = list.clone().filter(|_| !is_hopeless) else {
            return Some((failure, ExtractionTicket { work, list }));
        };
        work.refused += 1;
        if work.refused == 1 && state.standing_failed_choice == Some(JobEntryFailedChoice::Retry) {
            drop(state);
            list.again(work);
            return None;
        }
        list.set_aside();
        state.failed.push_back(FailedEntry { path: path.clone(), size, failure, work, list });
        drop(state);
        self.changed.notify_all();
        None
    }

    /// The life of the thread that asks about entries that failed.
    pub(crate) fn ask_about_failures(&self, extraction: &Extraction, stage: &JobStage) -> Result<(), JobStop> {
        while let Some(failed) = self.wait_until(stage, |state| next_or_closed(state.failed.pop_front(), state.closed))? {
            let standing = self.state().standing_failed_choice;
            let choice = match standing {
                Some(JobEntryFailedChoice::Skip) => JobEntryFailedChoice::Skip,
                Some(JobEntryFailedChoice::Retry) if failed.work.refused == 1 => JobEntryFailedChoice::Retry,
                _ => {
                    let question = JobPromptQuestion::EntryFailed { entry: label(&failed.path), error: failed.failure.failure.clone() };
                    match stage.cx.ask(question)? {
                        JobPromptAnswer::EntryFailed { choice, scope } => {
                            if scope == JobPromptScope::AllOfThisKind {
                                self.change(|state| state.standing_failed_choice = Some(choice));
                            }
                            choice
                        }
                        JobPromptAnswer::Dismissed => JobEntryFailedChoice::Skip,
                        JobPromptAnswer::Conflict { .. } | JobPromptAnswer::KeepBothAs { .. } | JobPromptAnswer::Password { .. } | JobPromptAnswer::GoAhead => {
                            unreachable!("{NO_ANSWER_TO_ANOTHER}")
                        }
                    }
                }
            };
            let FailedEntry { path, size, failure, work, list } = failed;
            match choice {
                JobEntryFailedChoice::Skip => {
                    extraction.give_up(&path, failure, size, stage);
                    list.drop_set_aside();
                }
                JobEntryFailedChoice::Retry => list.put_back(work),
            }
        }
        Ok(())
    }

    // ---- -----------------------------------------------------------------------------------

    fn wait_until<T>(&self, stage: &JobStage, mut is_so: impl FnMut(&mut ExtractionQuestionsState) -> Option<T>) -> Result<T, JobCancelled> {
        let mut waiting = None;
        loop {
            let mut state = self.state();
            if let Some(so) = is_so(&mut state) {
                return Ok(so);
            }
            waiting.get_or_insert_with(|| stage.waiting());
            let _ = self.changed.wait_timeout(state, LOOK_AGAIN).unwrap_or_else(PoisonError::into_inner);
            stage.cx.checkpoint()?;
        }
    }

    fn change(&self, change: impl FnOnce(&mut ExtractionQuestionsState)) {
        change(&mut self.state());
        self.changed.notify_all();
    }

    fn state(&self) -> MutexGuard<'_, ExtractionQuestionsState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `Some(None)`: there will be no next one.
fn next_or_closed<T>(next: Option<T>, closed: bool) -> Option<Option<T>> {
    match next {
        Some(next) => Some(Some(next)),
        None if closed => Some(None),
        None => None,
    }
}

/// `None`: what had the name is gone, or nobody can look at it.
fn question_about(extraction: &Extraction, conflict: &AskedAbout<'_>, refused: Option<JobRefusedName>, stage: &JobStage) -> Option<JobPromptQuestion> {
    let AskedAbout { path, name, kind, size, modified, staged } = *conflict;
    let places = extraction.places();
    let existing = places.path(extraction.final_place(), name);
    let existing = facts_of(JobItemLabel(name.relative_path().to_string_lossy().into_owned()), &existing, stage)?;
    let incoming = staged.and_then(|staged| facts_of(label(path), &places.path(ExtractionPlace::Staging, staged), stage));
    let mut incoming = incoming.unwrap_or_else(|| JobFileFacts { label: label(path), kind, path: None, size, modified: None });
    // Which of two versions is the newer is what a person decides by, and the staged
    // file was made a moment ago whatever is in it. If the archive says nothing, that is
    // the answer.
    incoming.modified = modified.map(instant_of);
    Some(JobPromptQuestion::Conflict { existing, incoming, refused })
}

/// A file as it is on disk (0012 C5.2), without following a link. `None`: there is none,
/// or nobody can look.
fn facts_of(label: JobItemLabel, path: &Path, stage: &JobStage) -> Option<JobFileFacts> {
    let marked = stage.cx.entering(JobSyscallSite { call: JobSyscall::ReadMetadata, path: wire(path) });
    let metadata = std::fs::symlink_metadata(path);
    drop(marked);
    let metadata = metadata.ok()?;
    Some(JobFileFacts {
        label,
        kind: kind_of(&metadata),
        path: Some(wire(path)),
        // A folder's own size says nothing about what is in it.
        size: metadata.is_file().then_some(metadata.len()),
        modified: metadata.modified().ok().and_then(timestamp),
    })
}

fn kind_of(metadata: &std::fs::Metadata) -> JobFileKind {
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        JobFileKind::Link
    } else if file_type.is_dir() {
        JobFileKind::Folder
    } else if file_type.is_file() {
        JobFileKind::File
    } else {
        JobFileKind::Special
    }
}
