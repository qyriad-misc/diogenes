//! What the store knows of how a document was asked for, and what one gesture does to several
//! documents (0021 item 3). Through `update` alone.

mod common;

use common::{Bench, file, started};
use diogenes_job_model::JobEnd;
use diogenes_job_proto::JobEvent;
use diogenes_store::job::{JobId, JobStartError, JobSyscall, JobSyscallSite, JobWireOsString, JobWirePath};
use diogenes_store::testing::{OPERATION_OPEN, RecordedApplicationCall, RecordingApplication, entry_records};
use diogenes_store::{
    DocumentId, DocumentListing, DocumentLocation, DocumentOpening, DocumentReach, Effect, Intent, Message, NoFolderBeside, OpenDisposition, OpenDispositionPolicy, OpenedDocument, RequestOrigin,
    StoreDiagnostic, StoreState,
};

/// An app that lists what it opens, as an archive manager does.
fn lister() -> RecordingApplication {
    RecordingApplication { lists_for: Some(OPERATION_OPEN), ..RecordingApplication::default() }
}

fn open_all(paths: &[&str], beside: Option<DocumentId>) -> Intent {
    Intent::OpenRequested { locations: paths.iter().map(|path| file(path)).collect(), origin: RequestOrigin::DragAndDrop, beside }
}

fn at(bench: &Bench, path: &str) -> DocumentId {
    bench.view().document_at(&file(path)).unwrap_or_else(|| panic!("{path} is not open"))
}

fn opening(bench: &Bench, path: &str) -> DocumentOpening {
    bench.view().opening(at(bench, path)).unwrap()
}

fn open_documents(bench: &Bench) -> Vec<DocumentId> {
    bench.view().documents().collect()
}

fn fails(job: JobId) -> Message {
    let path = JobWirePath { os: JobWireOsString::Unix(b"/mnt/nas".to_vec()), access_grant: None };
    let error = JobStartError::DestinationDeviceStuck { stuck: JobId(1), site: JobSyscallSite { call: JobSyscall::Write, path } };
    Message::JobEnded { job, end: JobEnd::NotStarted { error }, archive: None }
}

/// Opens a file whose listing fails, after so many entries.
fn open_unreadable(bench: &mut Bench, path: &str, entries: u64) -> DocumentId {
    let [(job, _)] = started(&bench.intent(open_all(&[path], None)))[..] else { panic!("one listing was expected") };
    if entries > 0 {
        bench.message(Message::JobEvent { job, event: JobEvent::Entries(entry_records(0..entries)) });
    }
    bench.message(fails(job));
    let document = at(bench, path);
    assert!(matches!(bench.view().listing(document), Some(DocumentListing::Failed { nothing_listed, .. }) if nothing_listed == (entries == 0)));
    assert_eq!(bench.view().has_a_list(document), entries > 0, "what came before it failed is there to be searched and sorted");
    document
}

fn closings(bench: &Bench) -> Vec<DocumentId> {
    let calls = bench.state.application.calls.to_vec();
    calls.into_iter().filter_map(|call| if let RecordedApplicationCall::DocumentClosing { document } = call { Some(document) } else { None }).collect()
}

// ---- one request ----------------------------------------------------------------------

#[test]
fn three_files_at_once_are_three_documents_in_order_and_one_request() {
    let mut bench = Bench::new(lister());
    let effects = bench.intent(open_all(&["/c.zip", "/a.zip", "/b.zip"], None));

    let documents = [at(&bench, "/c.zip"), at(&bench, "/a.zip"), at(&bench, "/b.zip")];
    assert_eq!(open_documents(&bench), documents);
    let resolved: Vec<_> = bench
        .state
        .application
        .calls
        .to_vec()
        .into_iter()
        .map(|call| match call {
            RecordedApplicationCall::OpenResolved { location, resolution, .. } => (location, resolution.document),
            other => panic!("only resolved opens were expected: {other:?}"),
        })
        .collect();
    let created = |path, document| (file(path), OpenedDocument::Created(document));
    assert_eq!(resolved, [created("/c.zip", documents[0]), created("/a.zip", documents[1]), created("/b.zip", documents[2])]);
    assert_eq!(started(&effects).len(), 3);

    let request = opening(&bench, "/c.zip").request;
    for document in documents {
        assert_eq!(bench.view().opening(document), Some(DocumentOpening { request, asked_beside: None, instead_of: None }));
    }
    bench.intent(open_all(&["/d.zip"], None));
    assert_ne!(opening(&bench, "/d.zip").request, request, "the next request is another");
}

/// Each is resolved by itself: one that is open is not opened again, and keeps its own request.
#[test]
fn a_file_that_is_open_already_does_not_join_the_request() {
    let mut bench = Bench::new(lister());
    bench.intent(open_all(&["/a.zip"], None));
    let before = opening(&bench, "/a.zip");
    bench.intent(open_all(&["/b.zip", "/a.zip", "/b.zip"], None));
    assert_eq!(open_documents(&bench).len(), 2);
    assert_eq!(opening(&bench, "/a.zip"), before);
    assert_ne!(opening(&bench, "/b.zip").request, before.request);
}

#[test]
fn a_document_knows_beside_which_it_was_asked_for_even_when_that_has_closed() {
    let mut bench = Bench::new(lister());
    let first = bench.open("/a.zip");
    bench.intent(open_all(&["/b.zip"], Some(first)));
    assert_eq!(opening(&bench, "/b.zip").asked_beside, Some(first));
    bench.intent(Intent::CloseRequested { documents: vec![first] });
    assert_eq!(opening(&bench, "/b.zip").asked_beside, Some(first));
    assert_eq!(bench.view().opening(first), None);
    // Asked for in a window whose document closed while the request was on its way.
    bench.intent(open_all(&["/c.zip"], Some(first)));
    assert_eq!(opening(&bench, "/c.zip"), DocumentOpening { asked_beside: Some(first), instead_of: None, ..opening(&bench, "/c.zip") });
    assert_eq!(bench.diagnostics(), []);
}

// ---- in the window of a document that could not be read ------------------------------------

#[test]
fn an_open_in_the_window_of_an_unreadable_document_takes_its_place() {
    let mut bench = Bench::new(lister());
    let other = bench.open("/other.zip");
    let failed = open_unreadable(&mut bench, "/broken.zip", 0);

    let effects = bench.intent(open_all(&["/a.zip", "/b.zip"], Some(failed)));
    assert_eq!(open_documents(&bench), [other, at(&bench, "/a.zip"), at(&bench, "/b.zip")]);
    assert_eq!(closings(&bench), [failed], "the app is told, as of any other");
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Derive(_))), "and the workers forget it: {effects:?}");
    assert_eq!(opening(&bench, "/a.zip").instead_of, Some(failed));
    assert_eq!(opening(&bench, "/b.zip").instead_of, None, "one takes the place");
    assert_eq!(opening(&bench, "/b.zip").asked_beside, Some(failed));
    let said = bench.diagnostics();
    assert!(matches!(said[..], [StoreDiagnostic::JobFailed { .. }]), "what failed, for the log, and nothing of the open: {said:?}");
    assert!(said[0].to_string().contains("another job is still waiting for the same device"), "{}", said[0]);
}

/// What is shown of it is worth keeping, or nothing came in its place.
#[test]
fn a_document_is_given_up_only_for_another_and_only_if_nothing_of_it_was_read() {
    // Some of it was read.
    let mut bench = Bench::new(lister());
    let half_read = open_unreadable(&mut bench, "/half.zip", 3);
    bench.intent(open_all(&["/a.zip"], Some(half_read)));
    assert!(open_documents(&bench).contains(&half_read));
    assert_eq!(opening(&bench, "/a.zip").instead_of, None);

    // It is being read still.
    let mut bench = Bench::new(lister());
    let reading = bench.open("/slow.zip");
    bench.intent(open_all(&["/a.zip"], Some(reading)));
    assert!(open_documents(&bench).contains(&reading));

    // It failed, and the open came from outside.
    let mut bench = Bench::new(lister());
    let failed = open_unreadable(&mut bench, "/broken.zip", 0);
    bench.intent(open_all(&["/a.zip"], None));
    assert!(open_documents(&bench).contains(&failed));

    // It failed, and what was asked for is open already.
    bench.intent(open_all(&["/a.zip"], Some(failed)));
    assert!(open_documents(&bench).contains(&failed));

    // It failed, and was asked for again.
    bench.intent(open_all(&["/broken.zip"], Some(failed)));
    assert!(open_documents(&bench).contains(&failed));
    assert_eq!(closings(&bench), []);
}

#[test]
fn an_open_that_opens_no_document_gives_nothing_up() {
    let policy = OpenDispositionPolicy { from_file_manager: OpenDisposition::ExtractSmart };
    let store = StoreState::new(&diogenes_store::testing::SYNTHETIC_APP, common::PLATFORM, common::NONCE).with_open_disposition_policy(policy);
    let mut bench = Bench::with_store(store, lister());
    let failed = open_unreadable(&mut bench, "/broken.zip", 0);
    bench.intent(Intent::OpenRequested { locations: vec![file("/a.zip")], origin: RequestOrigin::FileManager, beside: Some(failed) });
    assert_eq!(open_documents(&bench), [failed]);
}

// ---- closing --------------------------------------------------------------------------

#[test]
fn closing_several_documents_is_one_gesture() {
    let mut bench = Bench::new(lister());
    bench.intent(open_all(&["/a.zip", "/b.zip", "/c.zip"], None));
    let [a, b, c] = open_documents(&bench)[..] else { panic!() };
    let derivations = bench.state.application.calls.derivations();

    bench.intent(Intent::CloseRequested { documents: vec![c, a] });
    assert_eq!(open_documents(&bench), [b]);
    assert_eq!(closings(&bench), [c, a], "each is announced, in the order named");
    assert_eq!(bench.state.application.calls.derivations(), derivations + 1, "in one `update`");
    assert_eq!(bench.diagnostics(), []);
}

#[test]
fn one_that_is_not_open_is_recorded_and_the_others_close() {
    let mut bench = Bench::new(lister());
    let gone = bench.open("/gone.zip");
    bench.intent(Intent::CloseRequested { documents: vec![gone] });
    let there = bench.open("/a.zip");
    let unknown = StoreDiagnostic::UnknownDocument { input: "Intent::CloseRequested", document: gone };

    // Named twice is named once.
    bench.intent(Intent::CloseRequested { documents: vec![gone, there, there] });
    assert_eq!(open_documents(&bench), []);
    assert_eq!(bench.diagnostics(), vec![unknown.clone()]);

    bench.intent(Intent::CloseRequested { documents: vec![gone] });
    assert_eq!(bench.diagnostics(), [unknown.clone(), unknown]);
    assert_eq!(closings(&bench), [gone, there]);
}

/// 0042 section 1. The path is judged as it is written: nobody asks the disk.
#[test]
fn the_folder_beside_a_document_is_there_or_it_is_said_why_not() {
    let beside = |path: &str, reach| file(path).folder_beside(reach).map(std::path::Path::to_owned);
    for reach in [None, Some(DocumentReach::FolderReachable)] {
        assert_eq!(beside("/no/such/photos.zip", reach), Ok(diogenes_store::testing::whole_path("/no/such")));
        assert_eq!(beside("/photos.zip", reach), Ok(diogenes_store::testing::whole_path("/")));
        // The parent of a bare name is the empty path, which would come to be the app's own folder.
        for path in ["photos.zip", "/", ""] {
            assert_eq!(beside(path, reach), Err(NoFolderBeside::PathHasNoFolder), "{path:?}");
        }
    }
    assert_eq!(beside("/docs/photos.zip", Some(DocumentReach::SingleFileGrant)), Err(NoFolderBeside::OnlyTheFileWasGranted));

    let rows = diogenes_store::testing::SyntheticCollection::new(&diogenes_store::testing::SYNTHETIC_APP.collections[0]).entries(1).snapshot();
    let entry = rows.child_at(None, diogenes_store::SnapshotRow::new(0));
    let nested = DocumentLocation::Nested { outer: diogenes_store::testing::document_id(1), entry };
    for reach in [None, Some(DocumentReach::FolderReachable), Some(DocumentReach::SingleFileGrant)] {
        assert_eq!(nested.folder_beside(reach), Err(NoFolderBeside::InsideAnotherDocument));
    }
}
