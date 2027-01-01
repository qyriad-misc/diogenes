use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use diogenes_job_model::JobEnd;
use diogenes_job_proto::ArchiveJobEnding;
use diogenes_ui_model::{ChoiceId, CollectionId, Observable, OperationAnswers, OperationId, ParamId, QuestionId, Setting};

use crate::job::JobId;
use crate::{
    CollectionArrangement, ComputedParamRequest, DocumentFileEvent, DocumentId, DocumentListing, DocumentLocation, JobWork, JobWorkKind, NoticeAnswer, ObservableWriter, OpenResolution, OpenedDocument, OperationArguments,
    OperationCall, OperationItemOutcome, OperationItemStep, OperationOrigin, OperationOutcome, OperationRefusal, OperationRefusalReason, OperationThing, ParamValue, PromptId, RequestOrigin,
    StoreApplication, StoreNotice, StoreUpdateScope, StoreView, StoredCellValue,
};

/// One call the store made of an application, owned, so that a test can compare
/// a list of them with what it expects (0011 D7.2).
///
/// `derive_observables` is not here: it follows every input, and would be every
/// other element. [`RecordedCalls::derivations`] counts it. Nor is `arrangement`, whose answer the
/// store shows.
#[derive(Debug, Clone, PartialEq)]
#[expect(missing_docs, reason = "each is the call of the same name in `StoreApplication` or `StoreNotice`, field for field")]
#[expect(clippy::large_enum_variant, reason = "a test holds a handful")]
pub enum RecordedApplicationCall {
    Perform { operation: OperationId, about: RecordedOperationThing, arguments: OperationArguments, origin: OperationOrigin },
    ComputeParam { operation: OperationId, param: ParamId, about: RecordedOperationThing, known: OperationArguments, origin: OperationOrigin },
    OpenResolved { location: DocumentLocation, origin: RequestOrigin, resolution: OpenResolution },
    DocumentClosing { document: DocumentId },
    DocumentFile { document: DocumentId, event: DocumentFileEvent },
    JobEnded { job: JobId, end: JobEnd, archive: Option<ArchiveJobEnding> },
    QuestionChosen { prompt: PromptId, question: QuestionId, choice: ChoiceId },
}

/// An [`OperationThing`], owned.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(missing_docs, reason = "each is the variant of the same name")]
pub enum RecordedOperationThing {
    Application,
    Document { document: DocumentId, named: Option<PathBuf> },
    File(PathBuf),
}

impl From<OperationThing<'_>> for RecordedOperationThing {
    fn from(thing: OperationThing<'_>) -> Self {
        match thing {
            OperationThing::Application => Self::Application,
            OperationThing::Document { document, named } => Self::Document { document, named: named.map(Path::to_owned) },
            OperationThing::File(file) => Self::File(file.to_owned()),
        }
    }
}

/// An application that remembers what it was called for and does what a test
/// told it to (0011 D7.2). For tests of the store and of realisers; an app's
/// behaviour is tested with the app.
///
/// Out of the box it completes every operation, computes nothing, starts
/// nothing and leaves every observable alone.
#[derive(Debug, Default)]
pub struct RecordingApplication {
    /// Everything it was called for, in order: `assert_eq!(app.calls, [..])`.
    pub calls: RecordedCalls,
    /// What `perform` answers, first to last; `Completed` when they run out, or, of an operation that
    /// answers for each of several files, that each is done.
    pub outcomes: VecDeque<OperationOutcome>,
    /// Jobs that `perform` starts, one for each call, or for each file of an operation that answers
    /// for each, first to last. It then
    /// answers `AwaitsJob`, and leaves `outcomes` for a call that starts none.
    pub jobs_on_perform: VecDeque<JobWork>,
    /// Jobs that `notice` starts, one for each notice, first to last.
    pub jobs_on_notice: VecDeque<JobWork>,
    /// What `notice` answers, first to last. When they run out: `Nothing`, or, of an open, an item
    /// that awaits the job that was started for it, or with `lists_for` the one that still lists it,
    /// and is done if there is none.
    pub answers_on_notice: VecDeque<NoticeAnswer>,
    /// The operation in whose name it starts a `List` job for every document that
    /// an open creates, as an archive manager does. `None`: it starts none.
    pub lists_for: Option<OperationId>,
    /// What `compute_param` knows.
    pub computed: Vec<(ParamId, ParamValue)>,
    /// What `derive_observables` sets, every time.
    pub derived: Vec<(Observable<StoredCellValue>, StoredCellValue)>,
    /// The setting that says whether folders come first. `None`: they do not.
    pub folders_first: Option<Setting<bool>>,
    /// What it sets of every open document, every time.
    pub derived_of_each_document: Vec<(Observable<StoredCellValue>, StoredCellValue)>,
}

/// The calls a [`RecordingApplication`] has had. Compares with an array or a
/// `Vec` of them.
///
/// 0011 D7.2 writes a plain `Vec`. Two methods of the trait take `&self`, and
/// `compute_param` must be recorded in its place among the others, so there is a
/// lock around it; nobody contends for it.
#[derive(Debug, Default)]
pub struct RecordedCalls {
    calls: Mutex<Vec<RecordedApplicationCall>>,
    derivations: AtomicU64,
}

impl RecordedCalls {
    /// The calls, but for `derive_observables`.
    pub fn to_vec(&self) -> Vec<RecordedApplicationCall> {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// How often `derive_observables` was called.
    pub fn derivations(&self) -> u64 {
        self.derivations.load(Ordering::Relaxed)
    }

    fn record(&self, call: RecordedApplicationCall) {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner).push(call);
    }
}

impl PartialEq<Vec<RecordedApplicationCall>> for RecordedCalls {
    fn eq(&self, other: &Vec<RecordedApplicationCall>) -> bool {
        self.to_vec() == *other
    }
}

impl<const N: usize> PartialEq<[RecordedApplicationCall; N]> for RecordedCalls {
    fn eq(&self, other: &[RecordedApplicationCall; N]) -> bool {
        self.to_vec() == *other
    }
}

impl StoreApplication for RecordingApplication {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        let OperationCall { operation, about, arguments, origin } = call;
        self.calls.record(RecordedApplicationCall::Perform { operation, about: about.into(), arguments: arguments.clone(), origin });
        let declared = scope.view().definition().operations.iter().find(|declared| declared.id == operation);
        let whole = if self.jobs_on_perform.is_empty() { self.outcomes.pop_front() } else { None };
        match (whole, declared.map(|declared| declared.answers)) {
            (Some(outcome), _) => outcome,
            (None, Some(OperationAnswers::ForEach { param })) => {
                let each = |_: &Path| {
                    let step = self.jobs_on_perform.pop_front().map_or(OperationItemStep::Done, |work| OperationItemStep::AwaitsJob(scope.start_job(work)));
                    OperationItemOutcome { document: OpenedDocument::NotOpen, step }
                };
                call.for_each(param, each).unwrap_or_else(OperationOutcome::Refused)
            }
            _ => self.jobs_on_perform.pop_front().map_or(OperationOutcome::Completed, |work| OperationOutcome::AwaitsJob(scope.start_job(work))),
        }
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, _view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        let ComputedParamRequest { operation, param, about, known, origin } = request;
        self.calls.record(RecordedApplicationCall::ComputeParam { operation, param, about: about.into(), known: known.clone(), origin });
        self.computed.iter().find(|(known, _)| *known == param).map(|(_, value)| value.clone()).ok_or_else(|| OperationRefusal {
            operation,
            reason: OperationRefusalReason::NoComputedValue { param },
            message: format!("The test gave `RecordingApplication::computed` no value for `{}`.", param.0),
        })
    }

    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        self.calls.record(match notice {
            StoreNotice::OpenResolved { location, origin, resolution } => {
                RecordedApplicationCall::OpenResolved { location: location.clone(), origin, resolution }
            }
            StoreNotice::DocumentClosing { document } => RecordedApplicationCall::DocumentClosing { document },
            StoreNotice::DocumentFile { document, event } => RecordedApplicationCall::DocumentFile { document, event: event.clone() },
            StoreNotice::JobEnded { job, end, archive } => RecordedApplicationCall::JobEnded { job, end: end.clone(), archive: archive.cloned() },
            StoreNotice::QuestionChosen { prompt, question, choice } => {
                RecordedApplicationCall::QuestionChosen { prompt, question, choice }
            }
        });
        let mut started = None;
        if let (StoreNotice::OpenResolved { location, origin, resolution }, Some(operation)) = (notice, self.lists_for)
            && let OpenedDocument::Created(document) = resolution.document
        {
            let prompts = origin.attendance().prompt_route();
            started = Some(scope.start_job(JobWork { operation, document: Some(document), archive: location.clone(), kind: JobWorkKind::List { reading: Default::default() }, prompts }));
        }
        if let Some(work) = self.jobs_on_notice.pop_front() {
            started = Some(scope.start_job(work));
        }
        self.answers_on_notice.pop_front().unwrap_or_else(|| {
            let mut answer = answer_of_nothing_more(notice);
            if let NoticeAnswer::Item(OperationItemOutcome { document, step }) = &mut answer {
                let listing = document.id().filter(|_| self.lists_for.is_some()).and_then(|document| scope.view().listing(document));
                let awaited = started.or(if let Some(DocumentListing::Underway { job }) = listing { Some(job) } else { None });
                *step = awaited.map_or(OperationItemStep::Done, OperationItemStep::AwaitsJob);
            }
            answer
        })
    }

    fn arrangement(&self, _document: DocumentId, _collection: CollectionId, view: StoreView<'_>) -> CollectionArrangement {
        CollectionArrangement { folders_first: self.folders_first.is_some_and(|setting| view.setting(setting)), ..Default::default() }
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        self.calls.derivations.fetch_add(1, Ordering::Relaxed);
        for (key, value) in &self.derived {
            out.set(*key, value.clone());
        }
        out.each_document(|out| {
            for (key, value) in &self.derived_of_each_document {
                out.set(*key, value.clone());
            }
        });
    }
}

/// What an application answers to a notice of which it makes nothing: that there was nothing to do,
/// and of an open, that the document is open and that is all.
pub fn answer_of_nothing_more(notice: StoreNotice<'_>) -> NoticeAnswer {
    match notice {
        StoreNotice::OpenResolved { resolution, .. } => {
            NoticeAnswer::Item(OperationItemOutcome { document: resolution.document, step: OperationItemStep::Done })
        }
        _ => NoticeAnswer::Nothing,
    }
}
