//! What the gallery's operations do: the second implementor of `StoreApplication` (0011 D7.4), and one with no
//! archives.

use std::collections::BTreeSet;

use diogenes_store::job::{JobConflictPolicy, JobWireOsString, JobWirePath};
use diogenes_store::{
    CollectionArrangement, ComputedParamRequest, DocumentId, DocumentLocation, Intent, JobWork, JobWorkEntries, JobWorkKind, NameOrder, NoticeAnswer, ObservableWriter, OpenResolution,
    OpenedDocument, OperationCall, OperationItemOutcome, OperationItemStep, OperationOutcome, OperationRefusal, OperationRefusalReason, ParamValue, PhraseArguments, SortSpec, StoreApplication,
    StoreInbox, StoreNotice, StoreUpdateScope, StoreView, StoredCellValue,
};
use diogenes_ui_model::{ChoiceId, CollectionId, OperationId, SortDirection};

use crate::definition::{
    CABINET_IS_LOCKED, CHOICE_GIVE, CHOICE_SWAP, COLUMN_FOUND, DRAWERS_FIRST, GalleryOperation, NUMBERS, NUMBERS_SPELL, PARAM_CABINET, PARAM_FOLDER, PARAM_GOES, PARAM_PASSWORD, QUESTION_SWAP,
    SHELLS, SHELLS_ARE_GONE, SHELLS_ARE_SELECTED,
};

/// The cabinets, as far as the store does not know of them already.
#[derive(Debug)]
pub struct GalleryApplication {
    inbox: StoreInbox,
    locked: BTreeSet<DocumentId>,
    /// In which something has been thrown away.
    lighter: BTreeSet<DocumentId>,
    /// How each lending is to go, for the player, which is told of a job's kind and of no parameter of its operation.
    goes: crate::played_job::HowJobsGo,
    /// What was answered to [`QUESTION_SWAP`], each time.
    pub swaps: Vec<ChoiceId>,
}

impl GalleryApplication {
    pub fn new(inbox: StoreInbox, goes: crate::played_job::HowJobsGo) -> Self {
        Self { inbox, locked: BTreeSet::new(), lighter: BTreeSet::new(), goes, swaps: Vec::new() }
    }

    /// A cabinet shows what was found last first, which no declaration can say: it has one order. To ask for it is
    /// also what brings the rows (`cabinet.rs`).
    fn opened(&self, resolution: OpenResolution) -> OperationItemOutcome {
        if let OpenedDocument::Created(document) = resolution.document {
            let newest_first = SortSpec { column: COLUMN_FOUND, direction: SortDirection::Descending };
            self.inbox.dispatch(Intent::SortRequested { document, collection: SHELLS, sort: newest_first });
        }
        OperationItemOutcome { document: resolution.document, step: OperationItemStep::Done }
    }

    fn lend(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> Result<OperationOutcome, OperationRefusal> {
        let folder = call.arguments.directory(PARAM_FOLDER)?;
        let goes = call.arguments.choice(PARAM_GOES)?;
        let document = call.about.document();
        let Some(cabinet) = document.and_then(|document| scope.view().location(document)).cloned() else {
            return Err(refused(call.operation, OperationRefusalReason::NotNow, "There is no cabinet to lend from."));
        };
        let job = scope.start_job(JobWork {
            operation: call.operation,
            document,
            archive: cabinet,
            // It stands in for work of the app's own, which the store has no word for: nothing is extracted here. Of the two
            // kinds that there are, the other says how an archive is to be read, by a type of an archive's (0052 "Deferred", 2).
            kind: JobWorkKind::Extract {
                entries: JobWorkEntries::All,
                destination: JobWirePath { os: JobWireOsString::from_os_str(folder.as_os_str()), access_grant: None },
                conflicts: JobConflictPolicy::Ask,
            },
            prompts: call.origin.prompt_route(),
        });
        self.goes.say(job, goes);
        Ok(OperationOutcome::AwaitsJob(job))
    }
}

fn refused(operation: OperationId, reason: OperationRefusalReason, message: &str) -> OperationRefusal {
    OperationRefusal { operation, reason, message: message.to_owned() }
}

impl StoreApplication for GalleryApplication {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        let Some(operation) = GalleryOperation::from_id(call.operation) else {
            return OperationOutcome::Refused(refused(call.operation, OperationRefusalReason::Undeclared, "The gallery has no such operation."));
        };
        let document = call.about.document();
        let done = match operation {
            GalleryOperation::Open => call.for_each(PARAM_CABINET, |file| self.opened(scope.open_document(DocumentLocation::File(file.to_owned()), call.origin, None))),
            // It is made nowhere: what it would be called is all that a gallery needs.
            GalleryOperation::New => call.arguments.new_file(PARAM_CABINET).map(|file| {
                self.opened(scope.open_document(DocumentLocation::File(file.to_owned()), call.origin, None));
                OperationOutcome::Completed
            }),
            GalleryOperation::Lend => self.lend(call, scope),
            // The password goes no further.
            GalleryOperation::Lock => call.arguments.secret(PARAM_PASSWORD).map(|_password| {
                self.locked.extend(document);
                OperationOutcome::Completed
            }),
            GalleryOperation::Swap => {
                scope.ask(QUESTION_SWAP, PhraseArguments::NONE.with("partner", StoredCellValue::Text("Crates of Thebes".to_owned())), document);
                Ok(OperationOutcome::Completed)
            }
            GalleryOperation::Appraise => Err(refused(call.operation, OperationRefusalReason::NotNow, "Nobody can say what an invented shell is worth. Find a real one, and ask again.")),
            GalleryOperation::ThrowAway => {
                self.lighter.extend(document);
                Ok(OperationOutcome::Completed)
            }
            GalleryOperation::Look => Err(refused(call.operation, OperationRefusalReason::NotNow, "There is no photograph of an invented shell.")),
        };
        done.unwrap_or_else(OperationOutcome::Refused)
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        let beside = request.about.document().and_then(|document| view.location(document)?.folder_beside(view.reach(document)).ok());
        match beside {
            Some(folder) if request.param == PARAM_FOLDER => Ok(ParamValue::Directory(folder.to_owned())),
            _ => Err(refused(request.operation, OperationRefusalReason::NoComputedValue { param: request.param }, "This cabinet is in no folder. Choose where the photographs go.")),
        }
    }

    fn notice(&mut self, notice: StoreNotice<'_>, _scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        match notice {
            StoreNotice::OpenResolved { location: _, origin: _, resolution } => NoticeAnswer::Item(self.opened(resolution)),
            StoreNotice::QuestionChosen { prompt: _, question: _, choice } => {
                if [CHOICE_SWAP, CHOICE_GIVE].contains(&choice) {
                    self.swaps.push(choice);
                }
                NoticeAnswer::Nothing
            }
            StoreNotice::DocumentClosing { document } => {
                self.locked.remove(&document);
                self.lighter.remove(&document);
                NoticeAnswer::Nothing
            }
            StoreNotice::DocumentFile { .. } | StoreNotice::JobEnded { .. } => NoticeAnswer::Nothing,
        }
    }

    fn arrangement(&self, _document: DocumentId, _collection: CollectionId, view: StoreView<'_>) -> CollectionArrangement {
        let names = if view.setting(NUMBERS) == NUMBERS_SPELL { NameOrder::DigitByDigit } else { NameOrder::NumbersByValue };
        CollectionArrangement { folders_first: view.setting(DRAWERS_FIRST), names }
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        out.each_document(|out| {
            let (view, document) = (out.view(), out.document());
            let is_selected = view.selection_summary(document, SHELLS).rows > 0;
            out.set(SHELLS_ARE_SELECTED, is_selected);
            out.set(CABINET_IS_LOCKED, self.locked.contains(&document));
            out.set(SHELLS_ARE_GONE, self.lighter.contains(&document));
        });
    }
}
