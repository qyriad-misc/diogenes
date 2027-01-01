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

use std::path::Path;

use archiver_definition::ArchiverOperation;
use archiver_definition::ids::{ARCHIVE_CAN_BE_EXTRACTED, ARCHIVE_CAN_BE_OPENED_ANYWAY, ARCHIVE_HAS_A_LIST, CHOICE_DIGIT_BY_DIGIT, ENTRIES, ENTRIES_ARE_SELECTED, ENTRY_CAN_BE_OPENED, GROUP_FOLDERS_FIRST, ORDER_OF_NAMES, PARAM_ARCHIVE, PARAM_DESTINATION, PARAM_ENTRIES, SOME_FILES_CANNOT_BE_EXTRACTED};
use diogenes_archive_model::{ArchiveEncryptionExtent, ArchiveReadingChoice, ArchiveReported, ArchiveSessionFacts};
use diogenes_ui_model::CollectionId;
use diogenes_store::job::{JobConflictPolicy, JobFailureWayPast, JobId, JobWireOsString, JobWirePath};
use diogenes_store::{
    CollectionArrangement, ComputedParamRequest, DocumentId, DocumentListing, DocumentLocation, DocumentReach, JobWork, JobWorkEntries, JobWorkKind, NameOrder, NoFolderBeside, NoticeAnswer, ObservableWriter, OpenDisposition,
    OpenResolution, OpenedDocument,
    OperationCall, OperationItemOutcome, OperationItemStep, OperationOrigin, OperationOutcome, OperationRefusal, OperationRefusalReason, OperationThing, ParamValue, StoreApplication, StoreNotice,
    StoreUpdateScope, StoreView,
};

/// What the archive manager does (0011 D9).
///
/// It keeps nothing: which archives are open, what is in them and how
/// their jobs are doing is the store's to know.
#[derive(Debug, Default)]
pub struct ArchiverApplication {}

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
                let from = call.about.document().and_then(|document| scope.view().location(document)).map_or_else(|| "an archive".to_owned(), name_of);
                Err(not_now(operation, format!("Opening a file from inside {from} is not possible yet. Extract it, and open it from there.")))
            }

            // Read what was refused once more, by the reading its backend prefers. Nothing
            // remembers it: whoever opens the file again is asked again (0024 item 3). It may
            // be refused once more, for what is only found out by reading.
            ArchiverOperation::OpenAnyway => {
                let refused = call.about.document().filter(|document| can_be_opened_anyway(scope.view(), *document));
                let location = refused.and_then(|document| Some((document, scope.view().location(document)?.clone())));
                location
                    .map(|(document, location)| OperationOutcome::AwaitsJob(list(document, &location, ArchiveReadingChoice::Preferred, call.origin, scope)))
                    .ok_or_else(|| not_now(operation, "This archive was not refused for having several contents, so there is nothing to open anyway.".to_owned()))
            }

            // Make files of what is in an archive, all of it or some.
            ArchiverOperation::Extract => extract_from(call, scope),
        };
        outcome.unwrap_or_else(OperationOutcome::Refused)
    }

    /// Where `extract` puts files when it is not told: beside the archive. Roadmap package M5.B puts
    /// smart extract here, and changes `MESSAGE_EXTRACTS_BESIDE_THE_ARCHIVE` with it, which tells
    /// whoever writes a script what this answers. Nothing that calls the operation changes.
    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        let refused = |message| OperationRefusal {
            operation: request.operation,
            reason: OperationRefusalReason::NoComputedValue { param: request.param },
            message,
        };
        match (ArchiverOperation::from_id(request.operation), request.param) {
            (Some(ArchiverOperation::Extract), PARAM_DESTINATION) => {
                let (_, archive, reach) = archive_of(request.about, view).ok_or_else(|| refused(NO_ARCHIVE_WAS_NAMED.to_owned()))?;
                beside(&archive, reach).map(|folder| ParamValue::Directory(folder.to_owned())).map_err(refused)
            }
            // The definition has no other that is worked out.
            _ => Err(refused("This app cannot work out everything that it needs for this. Do it in a way that asks you first.".to_owned())),
        }
    }

    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        match notice {
            // The same as the open operation, whoever asked.
            StoreNotice::OpenResolved { location, origin, resolution } => {
                NoticeAnswer::Item(opened(location, OperationOrigin::Requested { origin }, resolution, scope))
            }

            // The store stops its listing, which only this window wanted, and lets an
            // extraction go on, which somebody wants all the same: each operation is declared to
            // serve the one or the other (0027 item 1). Nothing else is kept about a document here.
            StoreNotice::DocumentClosing { document: _ } => NoticeAnswer::Nothing,

            // Only a hint that listing again would be worth it, and nothing asks for
            // that yet. What is shown stays what was listed, and a job on an archive
            // that has changed says so itself.
            StoreNotice::DocumentFile { document: _, event: _ } => NoticeAnswer::Nothing,

            // Neither a listing nor an extraction needs anything done after it.
            // How it ended is in the store's `StoreJobState`, words and all, beside
            // the document, which stays open for them to be shown in.
            StoreNotice::JobEnded { .. } => NoticeAnswer::Nothing,

            // The definition declares no question.
            StoreNotice::QuestionChosen { prompt: _, question: _, choice: _ } => NoticeAnswer::Nothing,
        }
    }

    /// As the person has set it, for every archive alike.
    fn arrangement(&self, _document: DocumentId, _collection: CollectionId, view: StoreView<'_>) -> CollectionArrangement {
        let names = match view.setting(ORDER_OF_NAMES) {
            CHOICE_DIGIT_BY_DIGIT => NameOrder::DigitByDigit,
            // The other of the two, and the store lets it be no third.
            _ => NameOrder::NumbersByValue,
        };
        CollectionArrangement { folders_first: view.setting(GROUP_FOLDERS_FIRST), names }
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        out.each_document(|out| {
            let (view, document) = (out.view(), out.document());
            let has_a_list = view.has_a_list(document);
            let is_listed = matches!(view.listing(document), Some(DocumentListing::Complete));
            let selected = is_listed && view.selection_summary(document, ENTRIES).rows > 0;
            out.set(ARCHIVE_CAN_BE_EXTRACTED, has_a_list);
            out.set(ARCHIVE_HAS_A_LIST, has_a_list);
            out.set(ENTRIES_ARE_SELECTED, selected);
            out.set(SOME_FILES_CANNOT_BE_EXTRACTED, out.view().session_facts(document).is_some_and(holds_what_cannot_be_unpacked));
            // Whatever is selected: nothing can open it before roadmap package M5.C.
            out.set(ENTRY_CAN_BE_OPENED, false);
            let refused = can_be_opened_anyway(out.view(), out.document());
            out.set(ARCHIVE_CAN_BE_OPENED_ANYWAY, refused);
        });
    }
}

/// The open operation: our own Open action, once a person has said which files, or a
/// script that says so itself. Each file is a document of its own, in the order given
/// (0021 item 1.3), and whoever waits hears of each what became of it (0029).
fn open(call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> Result<OperationOutcome, OperationRefusal> {
    call.for_each(PARAM_ARCHIVE, |archive| {
        // Of a script, whose current folder is not ours.
        if !archive.is_absolute() {
            let message = format!("“{}” does not say from where it is meant. Give the whole path of the archive.", archive.display());
            let refusal = OperationRefusal { operation: ArchiverOperation::Open.id(), reason: OperationRefusalReason::BadSubject, message };
            return OperationItemOutcome { document: OpenedDocument::NotOpen, step: OperationItemStep::Refused(refusal) };
        }
        let location = DocumentLocation::File(archive.to_owned());
        // `None`: no caller says what opening is to mean, so that is the policy's to decide. Whoever
        // wants it extracted asks for that (0044 section 6).
        let resolution = scope.open_document(location.clone(), call.origin, None);
        opened(&location, call.origin, resolution, scope)
    })
}

/// What follows from an open, however it was asked for: the one function of 0013
/// C10.3.
///
/// An archive that is open already is not listed again, unless it could not be read, or
/// somebody stopped that: whoever opens the same file once more has put it right, or wants to
/// know whether it still is as it was (0020 item 1), or wants the rest after all (0026 item 3).
/// While it is still being read, for whomever, it is not done: that may yet fail (0029 item 2).
///
/// `origin` is what the job takes its questions' route from (0013 C9).
fn opened(location: &DocumentLocation, origin: OperationOrigin, resolution: OpenResolution, scope: &mut StoreUpdateScope<'_>) -> OperationItemOutcome {
    let OpenResolution { disposition, document: opened } = resolution;
    let step = match (disposition, opened) {
        (OpenDisposition::Browse, OpenedDocument::Created(document)) => match location {
            DocumentLocation::File(_) => OperationItemStep::AwaitsJob(list(document, location, ArchiveReadingChoice::Undisputed, origin, scope)),
            // Its bytes are inside another archive, and nothing takes them out yet. A
            // window that stayed empty would look like an archive with nothing in it.
            DocumentLocation::Nested { .. } => {
                scope.close_document(document);
                let message = "An archive inside another archive cannot be opened yet. Extract it, and open it from there.";
                let step = OperationItemStep::Refused(not_now(ArchiverOperation::Open, message.to_owned()));
                return OperationItemOutcome { document: OpenedDocument::NotOpen, step };
            }
        },
        // The store has the platform bring it forward.
        (OpenDisposition::Browse, OpenedDocument::AlreadyOpen(document)) => match scope.view().listing(document) {
            // By the document's own path, whichever it was named by now: it serves that and nobody else (0068 section 1).
            Some(DocumentListing::Failed { .. } | DocumentListing::Stopped) => {
                let its_own = scope.view().location(document).unwrap_or(location).clone();
                OperationItemStep::AwaitsJob(list(document, &its_own, ArchiveReadingChoice::Undisputed, origin, scope))
            }
            Some(DocumentListing::Underway { job }) => OperationItemStep::AwaitsJob(job),
            Some(DocumentListing::Complete) | None => OperationItemStep::Done,
        },
        // The archive that it is in has closed. (While the app is quitting nothing is opened either,
        // and then the store refuses the request itself.)
        (OpenDisposition::Browse, OpenedDocument::NotOpen) => {
            let message = "The archive that this one is in has been closed. Open that one again, and extract this one from it.";
            OperationItemStep::Refused(not_now(ArchiverOperation::Open, message.to_owned()))
        }

        // "Extract Here" on a file: nobody has listed it, and nobody is shown it. If it happens to be
        // open, it is extracted as it is shown there.
        (OpenDisposition::ExtractBeside, _) => {
            let document = opened.id();
            let extracted = beside(location, document.and_then(|document| scope.view().reach(document)))
                .map_err(|message| not_now(ArchiverOperation::Extract, message))
                .and_then(|destination| extract(document, location, JobWorkEntries::All, destination, origin, scope));
            extracted.map_or_else(OperationItemStep::Refused, OperationItemStep::AwaitsJob)
        }

        // Neither the policy we start with nor any parameter of ours asks for these. Roadmap package
        // M5.B does them.
        (OpenDisposition::ExtractSmart, _) => {
            let message = format!("This app cannot find the best place to extract {} to yet. Open it, and extract it from there.", name_of(location));
            OperationItemStep::Refused(not_now(ArchiverOperation::Extract, message))
        }
        (OpenDisposition::Ask, _) => {
            let message = format!("This app cannot ask yet whether to open {} or to extract it. Open it to see what is in it.", name_of(location));
            OperationItemStep::Refused(not_now(ArchiverOperation::Open, message))
        }
    };
    OperationItemOutcome { document: opened, step }
}

/// Reads what is in an archive into its document.
fn list(document: DocumentId, archive: &DocumentLocation, reading: ArchiveReadingChoice, origin: OperationOrigin, scope: &mut StoreUpdateScope<'_>) -> JobId {
    scope.start_job(JobWork {
        // Every listing is shown as an opening, this one and any later one (0013 C12.3).
        operation: ArchiverOperation::Open.id(),
        document: Some(document),
        archive: archive.clone(),
        kind: JobWorkKind::List { reading },
        // An archive whose very names are encrypted asks for its password, if there is anybody to ask.
        prompts: origin.prompt_route(),
    })
}

const NO_ARCHIVE_WAS_NAMED: &str = "There is no archive to extract from.";

/// Which archive an operation is about, open or not, by the name that the request has for it, and how much around that may be used.
fn archive_of(about: OperationThing<'_>, view: StoreView<'_>) -> Option<(Option<DocumentId>, DocumentLocation, Option<DocumentReach>)> {
    match about {
        OperationThing::Document { document, named: None } => Some((Some(document), view.location(document)?.clone(), view.reach(document))),
        // By a link to it, say. It is extracted as its window shows it, and goes beside the link and by its name (0066 section 5; 0068
        // section 1). What the platform has said is about the folder of the document's own path.
        OperationThing::Document { document, named: Some(file) } => Some((Some(document), DocumentLocation::File(file.to_owned()), None)),
        // The platform says it of what is open.
        OperationThing::File(file) => Some((None, DocumentLocation::File(file.to_owned()), None)),
        OperationThing::Application => None,
    }
}

/// The extract operation, on an archive that is open or on one that is not, which nobody has listed
/// and nobody is shown (0044).
///
/// Costs the same whatever is selected: a selection is handed on as the ranges it consists of, and
/// becomes entries on another thread (0003 D1.3).
fn extract_from(call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> Result<OperationOutcome, OperationRefusal> {
    let archive = archive_of(call.about, scope.view());
    let (document, archive, _) = archive.ok_or_else(|| not_now(ArchiverOperation::Extract, NO_ARCHIVE_WAS_NAMED.to_owned()))?;
    let entries = call.arguments.entries_or_all(PARAM_ENTRIES)?.clone();
    let destination = call.arguments.directory(PARAM_DESTINATION)?;

    if let JobWorkEntries::Selected(selection) = &entries {
        if selection.by_parent.is_empty() {
            let message = format!("Nothing is selected in {}. Select what is to be extracted, or extract everything.", name_of(&archive));
            return Err(not_now(ArchiverOperation::Extract, message));
        }
        // The seal of a complete listing is what says which entries these are (0014 item 5). To go
        // on without it would be to guess.
        if document.and_then(|document| scope.view().archive_state(document)).is_none() {
            let message = match document.and_then(|document| scope.view().listing(document)) {
                Some(DocumentListing::Underway { .. }) => format!("{} is still being read. Wait until all of its files are listed, or extract everything.", name_to_begin_with(&archive)),
                _ => format!("{} was not read to its end, so its files cannot be extracted one by one. Extract everything, or open it again.", name_to_begin_with(&archive)),
            };
            return Err(not_now(ArchiverOperation::Extract, message));
        }
    }
    extract(document, &archive, entries, destination, call.origin, scope).map(OperationOutcome::AwaitsJob)
}

/// Starts an extraction. `document` if the archive is open: then the job is held to what was listed, and to where that is.
fn extract(
    document: Option<DocumentId>,
    archive: &DocumentLocation,
    entries: JobWorkEntries,
    destination: &Path,
    origin: OperationOrigin,
    scope: &mut StoreUpdateScope<'_>,
) -> Result<JobId, OperationRefusal> {
    if let DocumentLocation::Nested { .. } = archive {
        let message = "An archive inside another archive cannot be extracted yet. Extract it from the outer one first, and open it from there.";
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
fn beside(archive: &DocumentLocation, reach: Option<DocumentReach>) -> Result<&Path, String> {
    archive.folder_beside(reach).map_err(|none| match none {
        NoFolderBeside::InsideAnotherDocument => "This archive is inside another one, so there is no folder beside it. Choose where to extract to.".to_owned(),
        NoFolderBeside::OnlyTheFileWasGranted => {
            format!("Only {} itself was shared with this app, and not the folder it is in. Choose where to extract to.", name_of(archive))
        }
        NoFolderBeside::PathHasNoFolder => format!("{} is not in a folder. Choose where to extract to.", name_of(archive)),
    })
}

/// Whether nothing is shown of the archive, and the failure names a way past that.
fn can_be_opened_anyway(view: StoreView<'_>, document: DocumentId) -> bool {
    match view.listing(document) {
        Some(DocumentListing::Failed { failure, nothing_listed: true, .. }) => failure.way_past == Some(JobFailureWayPast::OpenPreferredReading),
        _ => false,
    }
}

/// Encrypted files are among them until roadmap package M6.O asks for a password, and takes that half away.
fn holds_what_cannot_be_unpacked(archive: &ArchiveSessionFacts) -> bool {
    let is_encrypted = matches!(archive.encryption, ArchiveReported::Reported(ArchiveEncryptionExtent::SomeEntries | ArchiveEncryptionExtent::Headers));
    // An archive can name thousands of methods, and this is asked in every input. The few that can be read
    // are passed, and the next one ends it.
    is_encrypted || archive.contents.known().is_some_and(|findings| findings.methods.iter().any(|method| !method.readable_here))
}

fn not_now(operation: ArchiverOperation, message: String) -> OperationRefusal {
    OperationRefusal { operation: operation.id(), reason: OperationRefusalReason::NotNow, message }
}

/// For the middle of a sentence that a person reads. The file's name alone: the heading over it says which archive it
/// is about, the log has the whole path, and in a sandbox that is one which nobody has ever seen.
fn name_of(location: &DocumentLocation) -> String {
    match location {
        // Only a path that names no file has none.
        DocumentLocation::File(path) => format!("“{}”", path.file_name().unwrap_or(path.as_os_str()).display()),
        // Its temporary file is never to be shown as a place (0006 D1.2).
        DocumentLocation::Nested { .. } => "an archive inside another archive".to_owned(),
    }
}

/// The same for its beginning.
fn name_to_begin_with(location: &DocumentLocation) -> String {
    match location {
        DocumentLocation::File(_) => name_of(location),
        DocumentLocation::Nested { .. } => "This archive".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use archiver_definition::ARCHIVER;
    use diogenes_store::StoreRefusedThing;
    use diogenes_store::testing::{SyntheticCollection, document_id};

    use super::*;

    /// No archive inside another stays open yet, so no test through `update` reaches a sentence that
    /// begins with one.
    #[test]
    fn a_sentence_begins_with_a_capital_or_a_name() {
        let entry = SyntheticCollection::new(&ARCHIVER.collections[0]).entries(1).snapshot().child_at(None, diogenes_store::SnapshotRow::new(0));
        let nested = DocumentLocation::Nested { outer: document_id(1), entry };
        assert_eq!(name_to_begin_with(&nested), "This archive");
        assert_eq!(name_of(&nested), "an archive inside another archive");
        for file in ["/tmp/photos.zip", "photos.zip"] {
            let file = DocumentLocation::File(file.into());
            assert_eq!((name_to_begin_with(&file), name_of(&file)), ("“photos.zip”".to_owned(), "“photos.zip”".to_owned()));
        }
    }

    /// 0040: a person hears of the file that they know, and of no folder. In both ways to get here.
    #[test]
    fn why_there_is_no_folder_beside_an_archive_is_said_of_the_archive() {
        let said = |location: &DocumentLocation, reach| beside(location, reach).unwrap_err();
        let file = DocumentLocation::File("/tmp/photos.zip".into());
        assert_eq!(beside(&file, Some(DocumentReach::FolderReachable)), Ok(Path::new("/tmp")));
        assert_eq!(
            said(&file, Some(DocumentReach::SingleFileGrant)),
            "Only “photos.zip” itself was shared with this app, and not the folder it is in. Choose where to extract to."
        );
        assert_eq!(said(&DocumentLocation::File("photos.zip".into()), None), "“photos.zip” is not in a folder. Choose where to extract to.");
        let entry = SyntheticCollection::new(&ARCHIVER.collections[0]).entries(1).snapshot().child_at(None, diogenes_store::SnapshotRow::new(0));
        let nested = DocumentLocation::Nested { outer: document_id(1), entry };
        assert_eq!(said(&nested, None), "This archive is inside another one, so there is no folder beside it. Choose where to extract to.");
    }

    /// Either is enough for the notice, and so is neither for none.
    #[test]
    fn what_cannot_be_unpacked_is_encrypted_or_of_a_method_that_is_not_known() {
        use diogenes_archive_model::{
            ArchiveAppleDoublePresence, ArchiveContainer, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveFormat, ArchiveMethodUse, ArchiveModifiability, EntryCompressionMethod,
            EntryIndependence, EntryMetadataSurface,
        };
        let archive = |encryption, readable_here| ArchiveSessionFacts {
            format: ArchiveFormat { container: ArchiveContainer::Zip, filters: vec![] },
            independence: EntryIndependence::Independent,
            modifiability: ArchiveModifiability::CarryOverRewrite,
            encryption: ArchiveReported::Reported(encryption),
            reports: EntryMetadataSurface::default(),
            compares_descriptions: true,
            anomalies: vec![],
            contents: ArchiveContentsFacts::Known(ArchiveContentsFindings {
                methods: vec![ArchiveMethodUse { method: EntryCompressionMethod::Lzma, entries: 1, readable_here }],
                apple_double: ArchiveAppleDoublePresence::None,
                anomalies: vec![],
            }),
        };
        for (encryption, readable, expected) in [
            (ArchiveEncryptionExtent::NoEntries, true, false),
            (ArchiveEncryptionExtent::NoEntries, false, true),
            (ArchiveEncryptionExtent::SomeEntries, true, true),
        ] {
            assert_eq!(holds_what_cannot_be_unpacked(&archive(encryption, readable)), expected, "{encryption:?}, {readable}");
        }
        // Nobody has been through it yet: not known, and not said.
        assert!(!holds_what_cannot_be_unpacked(&ArchiveSessionFacts { contents: ArchiveContentsFacts::AfterAllEntries, ..archive(ArchiveEncryptionExtent::NoEntries, false) }));
    }

    /// The whole path is in the log, by the library.
    #[test]
    fn the_log_says_which_file_it_was() {
        let location = DocumentLocation::File("/tmp/photos.zip".into());
        let message = beside(&location, Some(DocumentReach::SingleFileGrant)).unwrap_err();
        let thing = StoreRefusedThing { about: Some(location), refusal: not_now(ArchiverOperation::Extract, message) };
        assert!(thing.to_string().starts_with("“/tmp/photos.zip”: Only “photos.zip” itself was shared"), "{thing}");
    }
}
