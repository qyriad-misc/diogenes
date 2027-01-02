//! What came of an input, and who is told: the caller who waits, now or when the last job that they
//! wait for has ended (0011 D4.3; 0029 item 4); the person who made a gesture; the log (0030 item 2).
//!
//! A reply can wait for many jobs, and a job can be waited for by many replies: two callers who
//! open the same file, or two items of one call. The end of a job touches only those that wait for
//! it, however many there are (0026 item 1).

use std::collections::BTreeMap;

use diogenes_ui_model::{OperationAnswers, OperationDeclaration, OperationId};

use crate::document::WaitingWork;
use crate::job::JobId;
use crate::state::Flow;
use crate::{
    AwaitedJob, DocumentId, DocumentLocation, Intent, NoticeAnswer, OpenedDocument, OperationCall, OperationCompletion, OperationItemCompletion, OperationItemEnd,
    OperationItemOutcome, OperationItemStep, OperationOutcome, OperationRefusal, OperationRefusalReason, RefusalHearer, ReplySlot, SettingsWriteNumber, StoreDiagnostic,
    StoreJobEnding, StoreRefusedThing, StoreState,
};

/// What came of an intent: an [`OperationOutcome`] whose items know what they are about.
#[derive(Debug)]
pub(crate) enum IntentOutcome {
    Completed,
    AwaitsJob(JobId),
    /// Settings are in force, and are being remembered. The storage's answer is the caller's.
    AwaitsSettings(SettingsWriteNumber),
    ForEach(Vec<AskedItem>),
    Refused(OperationRefusal),
    /// Nothing has been done. It is taken up again when it is known where the files are, and whoever is to be told
    /// waits with it (0066 section 3).
    WaitsForPlaces(Box<WaitingWork>),
}

/// One of the things that were asked for in one call, and what came of it.
#[derive(Debug)]
pub(crate) struct AskedItem {
    pub asked_for: DocumentLocation,
    pub outcome: OperationItemOutcome,
}

/// Something was done, or may have been, and nobody can say what.
pub(crate) fn answer_lost(operation: OperationId) -> OperationRefusal {
    OperationRefusal {
        operation,
        reason: OperationRefusalReason::AnswerLost,
        message: "This app cannot say what came of this request. Look at what is open before you ask again.".to_owned(),
    }
}

/// Whether a person did this just now, and would wonder if nothing came of it (0030 item 3).
pub(crate) fn is_a_gesture(intent: &Intent) -> bool {
    match intent {
        Intent::OpenRequested { origin, .. } | Intent::OperationRequested { origin, .. } => origin.is_a_gesture(),
        // Only one that nobody attends is ever refused.
        Intent::QuitRequested { .. } => false,
        // It follows from one, a realiser says it, and nobody knows of it.
        Intent::FactsWatched { .. } => false,
        Intent::SettingsChangeRequested { by, .. } => by.is_a_gesture(),
        Intent::ActionInvoked { .. }
        | Intent::PromptAnswered { .. }
        | Intent::SortRequested { .. }
        | Intent::FilterEdited { .. }
        | Intent::SelectionEdited { .. }
        | Intent::ExpansionChanged { .. }
        | Intent::LocationRequested { .. }
        | Intent::FoundEntryShownInFolder { .. }
        | Intent::CloseRequested { .. }
        | Intent::CloseEverythingRequested
        | Intent::JobControlRequested { .. }
        | Intent::JobQuestionSetAside { .. }
        | Intent::JobQuestionsBroughtBack { .. }
        | Intent::EndedJobPutAway { .. }
        | Intent::LeftoverPutAway { .. } => true,
    }
}

// ---- the callers who wait -------------------------------------------------------------------

/// Replies that wait for jobs.
#[derive(Debug, Default)]
pub(crate) struct ParkedReplies {
    replies: BTreeMap<u64, ParkedReply>,
    /// Of each job that is awaited, by whom. In the order in which they began to wait.
    waiting_for: BTreeMap<JobId, Vec<Waiting>>,
    last_number: u64,
    /// With this many it is time to look who has given up: twice what was left the last time,
    /// because looking goes through all of them.
    sweep_at: usize,
}

const FEWEST_TO_SWEEP: usize = 64;

/// An item of a parked reply. One that answers for the call as a whole has one, the first.
#[derive(Debug, Clone, Copy)]
struct Waiting {
    reply: u64,
    item: usize,
}

#[derive(Debug)]
struct ParkedReply {
    slot: ReplySlot,
    answer: AnswerSoFar,
    /// How many items still wait.
    open: usize,
}

#[derive(Debug)]
enum AnswerSoFar {
    AsOne,
    ForEach(Vec<ItemSoFar>),
}

#[derive(Debug)]
struct ItemSoFar {
    asked_for: DocumentLocation,
    document: OpenedDocument,
    /// `None` while its job runs.
    end: Option<OperationItemEnd>,
}

impl ParkedReplies {
    /// `awaited`: by item, those that wait. Not empty.
    fn park(&mut self, slot: ReplySlot, answer: AnswerSoFar, awaited: Vec<Option<AwaitedJob>>) {
        if self.replies.len() >= self.sweep_at.max(FEWEST_TO_SWEEP) {
            self.let_go_of_those_who_gave_up();
        }
        self.last_number += 1;
        let reply = self.last_number;
        let mut open = 0;
        for (item, awaited) in awaited.iter().enumerate() {
            if let Some(AwaitedJob { job, .. }) = awaited {
                self.waiting_for.entry(*job).or_default().push(Waiting { reply, item });
                open += 1;
            }
        }
        slot.awaits(awaited);
        self.replies.insert(reply, ParkedReply { slot, answer, open });
    }

    /// A script that asks every second for an archive on a drive that never answers, and does not
    /// wait for long, would otherwise leave a reply here each time.
    fn let_go_of_those_who_gave_up(&mut self) {
        let Self { replies, waiting_for, sweep_at, .. } = self;
        replies.retain(|_, reply| !reply.slot.is_abandoned());
        waiting_for.retain(|_, waiting| {
            waiting.retain(|waiting| replies.contains_key(&waiting.reply));
            !waiting.is_empty()
        });
        *sweep_at = 2 * replies.len();
    }

    /// `job` has ended, and what was asked for is still being done, by `instead`.
    pub(crate) fn wait_instead(&mut self, job: JobId, instead: JobId) {
        let Some(waiting) = self.waiting_for.remove(&job) else { return };
        for Waiting { reply, item } in &waiting {
            if let Some(reply) = self.replies.get(reply) {
                reply.slot.awaits_instead(*item, instead);
            }
        }
        self.waiting_for.entry(instead).or_default().extend(waiting);
    }

    /// The answers that waited for nothing else.
    pub(crate) fn job_has_ended(&mut self, job: JobId, ending: &StoreJobEnding) -> Vec<(ReplySlot, OperationCompletion)> {
        let mut complete = Vec::new();
        for Waiting { reply: number, item } in self.waiting_for.remove(&job).unwrap_or_default() {
            let Some(reply) = self.replies.get_mut(&number) else { continue };
            if let AnswerSoFar::ForEach(items) = &mut reply.answer {
                items[item].end = Some(OperationItemEnd::JobEnded(ending.clone()));
            }
            reply.slot.awaits_no_longer(item);
            reply.open -= 1;
            if reply.open == 0
                && let Some(ParkedReply { slot, answer, .. }) = self.replies.remove(&number)
            {
                complete.push((
                    slot,
                    match answer {
                        AnswerSoFar::AsOne => OperationCompletion::JobEnded(ending.clone()),
                        AnswerSoFar::ForEach(items) => completed(items),
                    },
                ));
            }
        }
        complete
    }
}

/// Every one of them has ended.
fn completed(items: Vec<ItemSoFar>) -> OperationCompletion {
    let ended = items.into_iter().map(|ItemSoFar { asked_for, document, end }| {
        let end = end.expect("a reply is complete when none of its items is open");
        OperationItemCompletion { asked_for, document, end }
    });
    OperationCompletion::ForEach(ended.collect())
}

// ---- telling --------------------------------------------------------------------------------

/// Who might be told of what an intent comes to.
#[derive(Debug)]
pub(crate) struct Audience {
    pub reply: Option<ReplySlot>,
    pub is_a_gesture: bool,
    /// Where the document is, or was, that the intent is about, for a refusal of the whole of it.
    pub about: Option<DocumentLocation>,
}

impl StoreState {
    pub(crate) fn location_of(&self, document: Option<DocumentId>) -> Option<DocumentLocation> {
        self.view().location(document?).cloned()
    }
}

impl Flow<'_> {
    /// Calls the application, and holds its answer to the form that the operation is declared to
    /// have (0029 item 4.5).
    pub(crate) fn perform_declared(&mut self, declared: &'static OperationDeclaration, call: OperationCall<'_>) -> IntentOutcome {
        match (self.call_perform(call), declared.answers) {
            // Of the call as a whole, whatever its form: nothing was done.
            (OperationOutcome::Refused(refusal), _) => return IntentOutcome::Refused(refusal),
            (OperationOutcome::Completed, OperationAnswers::AsOne) => return IntentOutcome::Completed,
            (OperationOutcome::AwaitsJob(job), OperationAnswers::AsOne) => return IntentOutcome::AwaitsJob(job),
            (OperationOutcome::ForEach(answered), OperationAnswers::ForEach { param }) if answered.param() == param => {
                // Not of the same length only if the app has kept the answer to another call.
                if let Ok(files) = call.arguments.files(param)
                    && files.len() == answered.items().len()
                {
                    let asked = files.iter().map(|file| DocumentLocation::File(file.clone()));
                    return IntentOutcome::ForEach(asked.zip(answered.into_items()).map(|(asked_for, outcome)| AskedItem { asked_for, outcome }).collect());
                }
            }
            _ => {}
        }
        self.store.diagnostics.write(StoreDiagnostic::AnswerOfAnotherForm { operation: declared.id, declared: declared.answers });
        IntentOutcome::Refused(answer_lost(declared.id))
    }

    /// Tells whoever is to be told what came of an intent. A caller is told now, or when the last
    /// job that they wait for has ended.
    pub(crate) fn tell(&mut self, outcome: Result<IntentOutcome, StoreDiagnostic>, audience: Audience) {
        if let Ok(IntentOutcome::WaitsForPlaces(work)) = outcome {
            return self.wait_for_places(*work, audience);
        }
        let Audience { reply, is_a_gesture, about } = audience;
        let has_caller = reply.is_some();

        let answer = match outcome {
            Ok(IntentOutcome::Completed) => Ok(OperationCompletion::Done),
            Ok(IntentOutcome::AwaitsJob(job)) => match self.ending_of(job, "OperationOutcome::AwaitsJob") {
                Ok(Some(ending)) => Ok(OperationCompletion::JobEnded(ending)),
                Ok(None) => {
                    if let Some(reply) = reply {
                        let awaited = vec![Some(self.awaited(job, true))];
                        self.store.parked.park(reply, AnswerSoFar::AsOne, awaited);
                    }
                    return;
                }
                Err(refusal) => {
                    self.hear(&refusal, about, has_caller, is_a_gesture);
                    Err(refusal)
                }
            },
            Ok(IntentOutcome::AwaitsSettings(write)) => {
                if let Some(reply) = reply {
                    self.store.settings.wait_for(write, reply);
                }
                return;
            }
            Ok(IntentOutcome::ForEach(items)) => {
                let mut awaited = Vec::with_capacity(items.len());
                let mut so_far = Vec::with_capacity(items.len());
                for AskedItem { asked_for, outcome: OperationItemOutcome { document, step } } in items {
                    let ended = match step {
                        OperationItemStep::Done => Ok(Some(OperationItemEnd::Done)),
                        OperationItemStep::AwaitsJob(job) => match self.ending_of(job, "OperationItemStep::AwaitsJob") {
                            Ok(Some(ending)) => Ok(Some(OperationItemEnd::JobEnded(ending))),
                            Ok(None) => {
                                awaited.push(Some(self.awaited(job, has_caller)));
                                so_far.push(ItemSoFar { asked_for, document, end: None });
                                continue;
                            }
                            Err(refusal) => Err(refusal),
                        },
                        OperationItemStep::Refused(refusal) => Err(refusal),
                    };
                    let end = ended.unwrap_or_else(|refusal| {
                        self.hear(&refusal, Some(asked_for.clone()), has_caller, is_a_gesture);
                        Some(OperationItemEnd::Refused(refusal))
                    });
                    awaited.push(None);
                    so_far.push(ItemSoFar { asked_for, document, end });
                }
                if awaited.iter().any(Option::is_some) {
                    if let Some(reply) = reply {
                        self.store.parked.park(reply, AnswerSoFar::ForEach(so_far), awaited);
                    }
                    return;
                }
                Ok(completed(so_far))
            }
            Ok(IntentOutcome::WaitsForPlaces(_)) => return,
            Ok(IntentOutcome::Refused(refusal)) => {
                self.hear(&refusal, about, has_caller, is_a_gesture);
                Err(refusal)
            }
            // Dropped, which is no refusal: it stays in the log (0030 item 2.5).
            Err(dropped) => {
                let refusal = OperationRefusal { operation: OperationId(""), reason: OperationRefusalReason::NotNow, message: dropped.to_string() };
                self.store.diagnostics.write(dropped);
                Err(refusal)
            }
        };
        if let Some(reply) = reply {
            self.store.outbox.answers.push((reply, answer));
        }
    }

    /// `None`: it runs. `Err`: there is no such job, which is a mistake of the app's. Nobody is
    /// left waiting for an end that cannot come.
    fn ending_of(&mut self, job: JobId, named_in: &'static str) -> Result<Option<StoreJobEnding>, OperationRefusal> {
        match self.store.view().job(job) {
            Some(known) => Ok(known.ending.clone()),
            None => {
                self.store.diagnostics.write(StoreDiagnostic::UnknownJob { input: named_in, job });
                Err(answer_lost(OperationId("")))
            }
        }
    }

    fn awaited(&mut self, job: JobId, has_caller: bool) -> AwaitedJob {
        let begun_by_this_request = job > self.last_job_before;
        if has_caller
            && begun_by_this_request
            && let Some(record) = self.store.jobs.get_mut(&job)
        {
            record.begun.for_a_caller = true;
        }
        AwaitedJob { job, begun_by_this_request }
    }

    /// The one place that hears of refusals, from wherever they come (0030 item 2.1).
    pub(crate) fn hear(&mut self, refusal: &OperationRefusal, about: Option<DocumentLocation>, has_caller: bool, is_a_gesture: bool) {
        self.store.diagnostics.write(StoreDiagnostic::OperationRefused(refusal.clone()));
        match RefusalHearer::of(has_caller, is_a_gesture, refusal.reason) {
            // In the answer.
            RefusalHearer::Caller | RefusalHearer::LogAlone => {}
            RefusalHearer::Person => self.refused.push(StoreRefusedThing { about, refusal: refusal.clone() }),
        }
    }

    /// Of an answer to anything but `OpenResolved`: what was refused, and to what it was to be done.
    /// The rest of the answer is of no use to anybody (0030 item 1.4).
    pub(crate) fn refusal_in(&self, answer: NoticeAnswer, otherwise: Option<DocumentLocation>) -> Option<(OperationRefusal, Option<DocumentLocation>)> {
        let NoticeAnswer::Item(OperationItemOutcome { document, step: OperationItemStep::Refused(refusal) }) = answer else { return None };
        Some((refusal, self.store.location_of(document.id()).or(otherwise)))
    }
}
