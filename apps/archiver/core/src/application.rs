//! The archive manager as the store sees it: `ArchiverApplication`, the
//! app's implementation of the store's `StoreApplication` (0011).
//!
//! The store calls this inside `update`, on the UI thread and inside the
//! store's time budget, so this module is held to the store's own rule: no
//! file system, no network, no blocking wait (0003 D2.6; 0011 D8.5).
//! `../clippy.toml` is a copy of the store's deny-list, which `cargo xtask
//! layout --check` compares, and the attribute below turns its lints on for
//! this module alone. Whatever must wait is returned as an effect.

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

use std::path::{Path, PathBuf};

use archiver_definition::ArchiverOperation;
use archiver_definition::ids::{ARCHIVE_CAN_BE_OPENED_ANYWAY, ENTRIES, ENTRIES_ARE_SELECTED, ENTRY_CAN_BE_OPENED, PARAM_ARCHIVE, PARAM_DESTINATION, PARAM_ENTRIES};
use diogenes_archive_model::ArchiveReadingChoice;
use diogenes_store::job::{JobCommand, JobConflictPolicy, JobFailureWayPast, JobId, JobPromptRoute, JobWireOsString, JobWirePath};
use diogenes_store::{
    ComputedParamRequest, DocumentId, DocumentListing, DocumentLocation, DocumentReach, JobWork, JobWorkEntries, JobWorkKind, ObservableWriter, OpenDisposition,
    OpenResolution, OpenedDocument,
    OperationCall, OperationOrigin, OperationOutcome, OperationRefusal, OperationRefusalReason, ParamValue, StoreApplication, StoreNotice,
    StoreUpdateScope, StoreView,
};

/// What the archive manager does (0011 D9).
///
/// It keeps almost nothing: which archives are open, what is in them and how
/// their jobs are doing is the store's to know.
#[derive(Debug, Default)]
pub struct ArchiverApplication {
    refused_open: Option<OperationRefusal>,
}

impl ArchiverApplication {
    /// The last request to open something that came to nothing and had nobody to
    /// be told: a double click, not one of our own operations, whose refusals the
    /// store records. 0013 Deferred 3 wants a diagnostic here, and an application
    /// has no way to write one. Read it with `Store::application`.
    pub fn refused_open(&self) -> Option<&OperationRefusal> {
        self.refused_open.as_ref()
    }
}

impl StoreApplication for ArchiverApplication {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        let Some(operation) = ArchiverOperation::from_id(call.operation) else {
            return OperationOutcome::Refused(OperationRefusal {
                operation: call.operation,
                reason: OperationRefusalReason::Undeclared,
                message: format!("The archive manager has no operation `{}`.", call.operation.0),
            });
        };

        let outcome = match operation {
            // Show what is in an archive.
            ArchiverOperation::Open => open(call, scope),

            // Open something in an archive as if it were not in one. It has to be
            // taken out first, to a place nobody is shown, and brought back if it
            // was changed. Until then its action is disabled, and it is declared
            // only because the list must say what "open this" means.
            ArchiverOperation::OpenEntry => {
                let from = call.document.and_then(|document| scope.view().location(document)).map_or_else(|| "an archive".to_owned(), name_of);
                Err(not_now(operation, format!("Opening a file from inside {from} is not possible yet (roadmap package M5.C). Extract it, and open it from there.")))
            }

            // Read what was refused once more, by the reading its backend prefers. Nothing
            // remembers it: whoever opens the file again is asked again (0024 item 3). It may
            // be refused once more, for what is only found out by reading.
            ArchiverOperation::OpenAnyway => {
                let refused = call.document.filter(|document| can_be_opened_anyway(scope.view(), *document));
                let location = refused.and_then(|document| Some((document, scope.view().location(document)?.clone())));
                location
                    .map(|(document, location)| OperationOutcome::AwaitsJob(list(document, &location, ArchiveReadingChoice::Preferred, scope)))
                    .ok_or_else(|| not_now(operation, "This archive was not refused for having several contents, so there is nothing to open anyway.".to_owned()))
            }

            // Make files of what is in an archive, all of it or some.
            ArchiverOperation::Extract => extract_from_document(call, scope),
        };
        outcome.unwrap_or_else(OperationOutcome::Refused)
    }

    /// What `extract` does when it is not told: everything, beside the archive. Roadmap package
    /// M5.B puts smart extract here, and nothing that calls the operation changes with it.
    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        let refused = |message| OperationRefusal {
            operation: request.operation,
            reason: OperationRefusalReason::NoComputedValue { param: request.param },
            message,
        };
        match (ArchiverOperation::from_id(request.operation), request.param) {
            (Some(ArchiverOperation::Extract), PARAM_ENTRIES) => Ok(ParamValue::Entries(JobWorkEntries::All)),
            (Some(ArchiverOperation::Extract), PARAM_DESTINATION) => {
                let archive = request.document.and_then(|document| Some((view.location(document)?, view.reach(document))));
                let (location, reach) = archive.ok_or_else(|| refused("There is no open archive to extract from.".to_owned()))?;
                beside(location, reach).map(ParamValue::Directory).map_err(refused)
            }
            _ => Err(refused(format!("There is no suggestion for `{}`. Say what it is to be.", request.param.0))),
        }
    }

    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) {
        match notice {
            // The same as the open operation, whoever asked.
            StoreNotice::OpenResolved { location, origin, resolution } => {
                if let OperationOutcome::Refused(refusal) = opened(location, OperationOrigin::Requested { origin }, resolution, scope) {
                    self.refused_open = Some(refusal);
                }
            }

            // Nobody will see the rest of its entries. Whatever else is being done
            // with the archive goes on: closing a window is not a way to stop an
            // extraction.
            StoreNotice::DocumentClosing { document } => stop_listing(document, scope),

            // Only a hint that listing again would be worth it, and nothing asks for
            // that yet. What is shown stays what was listed, and a job on an archive
            // that has changed says so itself.
            StoreNotice::DocumentFile { document: _, event: _ } => {}

            // Neither a listing nor an extraction needs anything done after it.
            // How it ended is in the store's `StoreJobState`, words and all, beside
            // the document, which stays open for them to be shown in.
            StoreNotice::JobEnded { job: _, end: _ } => {}

            // The definition declares no question.
            StoreNotice::QuestionChosen { prompt: _, question: _, choice: _ } => {}
        }
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        out.each_document(|out| {
            let (view, document) = (out.view(), out.document());
            let is_listed = matches!(view.listing(document), Some(DocumentListing::Complete));
            let selected = is_listed && view.selection_summary(document, ENTRIES).rows > 0;
            out.set(ENTRIES_ARE_SELECTED, selected);
            // Whatever is selected: nothing can open it before roadmap package M5.C.
            out.set(ENTRY_CAN_BE_OPENED, false);
            let refused = can_be_opened_anyway(out.view(), out.document());
            out.set(ARCHIVE_CAN_BE_OPENED_ANYWAY, refused);
        });
    }
}

/// The open operation: our own Open action, once a person has said which files, or a
/// script that says so itself. Each file is a document of its own, in the order given
/// (0021 item 1.3).
///
/// Whoever waits for the answer waits for the listing of one file. Of several, `AwaitsJob` can
/// name only one, so it is that they are being listed; each document's `listing` says the
/// rest (0021 Deferred 3).
fn open(call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> Result<OperationOutcome, OperationRefusal> {
    let mut outcomes: Vec<OperationOutcome> = Vec::new();
    for archive in call.arguments.files(PARAM_ARCHIVE)? {
        let location = DocumentLocation::File(archive.clone());
        // `None`: the operation has no parameter that says what opening is to mean
        // (0013 C10.4), so that is the policy's to decide.
        let resolution = scope.open_document(location.clone(), call.origin, None);
        outcomes.push(opened(&location, call.origin, resolution, scope));
    }
    if outcomes.len() == 1 {
        return Ok(outcomes.remove(0));
    }

    // One that was refused does not keep the others from being opened, and is not passed over
    // in silence either: every refusal names its file.
    let refusals = outcomes.into_iter().filter_map(|outcome| match outcome {
        OperationOutcome::Refused(refusal) => Some(refusal),
        OperationOutcome::Completed | OperationOutcome::AwaitsJob(_) => None,
    });
    let all = refusals.reduce(|all, next| OperationRefusal { message: format!("{} {}", all.message, next.message), ..all });
    all.map_or(Ok(OperationOutcome::Completed), Err)
}

/// What follows from an open, however it was asked for: the one function of 0013
/// C10.3.
///
/// An archive that is open already is not listed again, unless it could not be read, or
/// somebody stopped that: whoever opens the same file once more has put it right, or wants to
/// know whether it still is as it was (0020 item 1), or wants the rest after all (0026 item 3).
///
/// `origin` is what an extracting open takes its questions' route from (0013 C9).
fn opened(location: &DocumentLocation, origin: OperationOrigin, resolution: OpenResolution, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
    let OpenResolution { disposition, document } = resolution;
    match (disposition, document) {
        (OpenDisposition::Browse, OpenedDocument::Created(document)) => match location {
            DocumentLocation::File(_) => OperationOutcome::AwaitsJob(list(document, location, ArchiveReadingChoice::Undisputed, scope)),
            // Its bytes are inside another archive, and nothing takes them out yet. A
            // window that stayed empty would look like an archive with nothing in it.
            DocumentLocation::Nested { .. } => {
                scope.close_document(document);
                let message = "An archive inside another archive cannot be opened yet (roadmap package M5.C). Extract it, and open it from there.";
                OperationOutcome::Refused(not_now(ArchiverOperation::Open, message.to_owned()))
            }
        },
        // The store has the platform bring it forward.
        (OpenDisposition::Browse, OpenedDocument::AlreadyOpen(document)) => match scope.view().listing(document) {
            Some(DocumentListing::Failed { .. } | DocumentListing::Stopped) => OperationOutcome::AwaitsJob(list(document, location, ArchiveReadingChoice::Undisputed, scope)),
            Some(DocumentListing::Underway { .. } | DocumentListing::Complete) | None => OperationOutcome::Completed,
        },
        // The archive it was in has been closed, and the store has recorded that.
        (OpenDisposition::Browse, OpenedDocument::NotOpen) => OperationOutcome::Completed,

        // "Extract Here" on a file: nobody has listed it, and nobody is shown it. If it happens to be
        // open, it is extracted as it is shown there.
        (OpenDisposition::ExtractBeside, document) => {
            let document = document.id();
            let extracted = beside(location, document.and_then(|document| scope.view().reach(document)))
                .map_err(|message| not_now(ArchiverOperation::Extract, message))
                .and_then(|destination| extract(document, location, JobWorkEntries::All, &destination, origin, scope));
            extracted.map_or_else(OperationOutcome::Refused, OperationOutcome::AwaitsJob)
        }

        // Neither the policy we start with nor any parameter of ours asks for these.
        (OpenDisposition::ExtractSmart, _) => {
            let message = format!("{} was to be extracted to wherever suits it best, which is not possible yet (roadmap package M5.B). Open it, and extract it from there.", name_of(location));
            OperationOutcome::Refused(not_now(ArchiverOperation::Open, message))
        }
        (OpenDisposition::Ask, _) => {
            let message = format!("Whether to open or to extract {} was to be asked, and there is no such question yet (roadmap package M5.B). Open it to see what is in it.", name_of(location));
            OperationOutcome::Refused(not_now(ArchiverOperation::Open, message))
        }
    }
}

/// Reads what is in an archive into its document.
fn list(document: DocumentId, archive: &DocumentLocation, reading: ArchiveReadingChoice, scope: &mut StoreUpdateScope<'_>) -> JobId {
    scope.start_job(JobWork {
        // Every listing is shown as an opening, this one and any later one (0013 C12.3).
        operation: ArchiverOperation::Open.id(),
        document: Some(document),
        archive: archive.clone(),
        kind: JobWorkKind::List { reading },
        // Whoever asked, the job asks nothing: the store cannot pass a job's
        // question on before roadmap package M2.G. Then this is `origin`'s route, and
        // an archive whose very names are encrypted asks for its password instead of
        // failing for want of one.
        prompts: JobPromptRoute::Unattended,
    })
}

/// The extract operation, on an archive that is open.
///
/// Costs the same whatever is selected: a selection is handed on as the ranges it consists of, and
/// becomes entries on another thread (0003 D1.3).
fn extract_from_document(call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> Result<OperationOutcome, OperationRefusal> {
    let open = call.document.and_then(|document| Some((document, scope.view().location(document)?.clone())));
    let (document, archive) = open.ok_or_else(|| not_now(ArchiverOperation::Extract, "There is no open archive to extract from.".to_owned()))?;
    let entries = call.arguments.entries_or_all(PARAM_ENTRIES)?.clone();
    let destination = call.arguments.directory(PARAM_DESTINATION)?;

    if let JobWorkEntries::Selected(selection) = &entries {
        if selection.by_parent.is_empty() {
            let message = format!("Nothing is selected in {}. Select what is to be extracted, or extract everything.", name_of(&archive));
            return Err(not_now(ArchiverOperation::Extract, message));
        }
        // The seal of a complete listing is what says which entries these are (0014 item 5). To go
        // on without it would be to guess.
        if scope.view().archive_state(document).is_none() {
            let message = match scope.view().listing(document) {
                Some(DocumentListing::Underway { .. }) => format!("{} is still being read. Wait until all of its files are listed, or extract everything.", name_of(&archive)),
                _ => format!("{} was not read to its end, so its files cannot be extracted one by one. Extract everything, or open it again.", name_of(&archive)),
            };
            return Err(not_now(ArchiverOperation::Extract, message));
        }
    }
    extract(Some(document), &archive, entries, destination, call.origin, scope).map(OperationOutcome::AwaitsJob)
}

/// Starts an extraction. `document` if the archive is open: then the job is held to what was listed.
fn extract(
    document: Option<DocumentId>,
    archive: &DocumentLocation,
    entries: JobWorkEntries,
    destination: &Path,
    origin: OperationOrigin,
    scope: &mut StoreUpdateScope<'_>,
) -> Result<JobId, OperationRefusal> {
    if let DocumentLocation::Nested { .. } = archive {
        let message = "An archive inside another archive cannot be extracted yet (roadmap package M5.C). Extract it from the outer one first, and open it from there.";
        return Err(not_now(ArchiverOperation::Extract, message.to_owned()));
    }
    // Of a script, whose current folder is not ours, nor that of the process the job runs in.
    if !destination.is_absolute() {
        return Err(OperationRefusal {
            operation: ArchiverOperation::Extract.id(),
            reason: OperationRefusalReason::BadArgument { param: PARAM_DESTINATION },
            message: format!("“{}” does not say from where it is meant. Give the whole path of the folder to extract to.", destination.display()),
        });
    }

    Ok(scope.start_job(JobWork {
        operation: ArchiverOperation::Extract.id(),
        document,
        archive: archive.clone(),
        kind: JobWorkKind::Extract {
            entries,
            destination: JobWirePath { os: JobWireOsString::from_os_str(destination.as_os_str()), access_grant: None },
            // Where there is nobody to ask, a file whose name is taken is left out, and that is reported.
            conflicts: JobConflictPolicy::Ask,
        },
        prompts: origin.prompt_route(),
    }))
}

/// The folder that the archive is in. `Err`: why it cannot be said, or not be used, and what to do.
fn beside(archive: &DocumentLocation, reach: Option<DocumentReach>) -> Result<PathBuf, String> {
    let DocumentLocation::File(path) = archive else {
        return Err("This archive is inside another one, so there is no folder beside it. Choose where to extract to.".to_owned());
    };
    if reach == Some(DocumentReach::SingleFileGrant) {
        return Err(format!("Only {} itself was shared with this app, and not the folder it is in. Choose where to extract to.", name_of(archive)));
    }
    path.parent().map(Path::to_owned).ok_or_else(|| format!("{} is not in a folder. Choose where to extract to.", name_of(archive)))
}

/// Whether nothing is shown of the archive, and the failure names a way past that.
fn can_be_opened_anyway(view: StoreView<'_>, document: DocumentId) -> bool {
    match view.listing(document) {
        Some(DocumentListing::Failed { failure, nothing_listed: true, .. }) => failure.way_past == Some(JobFailureWayPast::OpenPreferredReading),
        _ => false,
    }
}

/// The store knows which job it is. Nothing here looks through the jobs for it: there is one for
/// every archive opened since the app was started, and a gesture can close hundreds.
fn stop_listing(document: DocumentId, scope: &mut StoreUpdateScope<'_>) {
    if let Some(DocumentListing::Underway { job }) = scope.view().listing(document) {
        scope.command_job(job, JobCommand::Cancel);
    }
}

fn not_now(operation: ArchiverOperation, message: String) -> OperationRefusal {
    OperationRefusal { operation: operation.id(), reason: OperationRefusalReason::NotNow, message }
}

/// For a sentence.
fn name_of(location: &DocumentLocation) -> String {
    match location {
        DocumentLocation::File(path) => format!("“{}”", path.display()),
        // Its temporary file is never to be shown as a place (0006 D1.2).
        DocumentLocation::Nested { .. } => "an archive inside another archive".to_owned(),
    }
}
