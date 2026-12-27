//! An archive in its folders (roadmap package M3.C), and what is said over a list for as long as something is so.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "each test uses its own part of it")]
mod session;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use archiver_core::ArchiverComposition;
use archiver_definition::{ARCHIVER, ArchiverAction};
use archiver_definition::ids::{COLUMN_NAME, ENTRIES, ENTRIES_ARE_SELECTED, SOME_FILES_CANNOT_BE_EXTRACTED};
use diogenes_job_host::InProcessJobHost;
use diogenes_store::testing::CountingWaker;
use diogenes_store::{
    ActionContext, CellValue, DocumentId, DocumentListing, DocumentLocation, EntryArrangement, EntryId, Intent, NoSettingStorage, RequestOrigin, SelectionEdit, SettingDefaults, SnapshotRow, StoreJobEnding,
};
use diogenes_ui_model::Platform;
use session::{HeadlessSession, listing_of};

const PATIENCE: Duration = Duration::from_secs(60);

fn fixture(name: &str) -> PathBuf {
    std::path::absolute(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus/zip").join(name)).unwrap()
}

/// The archiver as it is where a list has folders.
fn in_folders() -> HeadlessSession {
    HeadlessSession::start(|composition| composition.presentation.arrangement = EntryArrangement::AsDeclared)
}

fn open(session: &mut HeadlessSession, path: &Path) -> DocumentId {
    let location = DocumentLocation::File(path.to_owned());
    session.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
    let document = session.store.with(|store| store.view().document_at(&location)).unwrap();
    assert!(session.run_until(PATIENCE, |store, shown| {
        let is_over = listing_of(store, document).is_some_and(|listing| listing.ending.is_some());
        is_over && store.view().listing(document) == Some(DocumentListing::Complete) && shown.lists[&document].child_count(None) > 0
    }));
    document
}

/// The names in one folder, and which entry each is.
fn listed_in(session: &HeadlessSession, document: DocumentId, folder: Option<EntryId>) -> Vec<(String, EntryId)> {
    let list = &session.shown.lists[&document];
    let row = |row| {
        let entry = list.child_at(folder, SnapshotRow::new(row));
        let CellValue::Text(name) = list.cell(entry, COLUMN_NAME) else { panic!("{entry:?} has no name") };
        (name.to_owned(), entry)
    };
    (0..list.child_count(folder)).map(row).collect()
}

/// Only GNOME's window cannot lead out of a folder yet, and there everything is in one list.
#[test]
fn entries_are_in_folders_where_a_window_leads_out_of_them_again() {
    for platform in Platform::ALL {
        let composition = ArchiverComposition::new(*platform, SettingDefaults::as_declared(&ARCHIVER, *platform), Arc::new(CountingWaker::default()), Arc::new(InProcessJobHost::new()), Box::new(NoSettingStorage::new("this is a test")));
        let expected = if *platform == Platform::Gnome { EntryArrangement::SideBySide } else { EntryArrangement::AsDeclared };
        assert_eq!(composition.presentation.arrangement, expected, "{platform:?}");
    }
}

/// What is selected in a folder is what is extracted, under its whole path.
#[test]
fn something_in_a_folder_is_extracted_by_itself() {
    let mut session = in_folders();
    let place = std::env::temp_dir().join(format!("diogenes-archiver-core-{}-folders", std::process::id()));
    std::fs::create_dir_all(&place).unwrap();
    let archive = place.join("plain.zip");
    std::fs::copy(fixture("plain.zip"), &archive).unwrap();
    let document = open(&mut session, &archive);

    let top = listed_in(&session, document, None);
    let (_, folder) = top.iter().find(|(name, _)| name == "folder").unwrap();
    assert_eq!(top.len(), 2, "what is in the folder is not beside it: {top:?}");
    assert_eq!(listed_in(&session, document, Some(*folder)).into_iter().map(|(name, _)| name).collect::<Vec<_>>(), ["stored.txt"]);

    let generation = session.shown.lists[&document].generation();
    let inside = SelectionEdit::ReplaceAll([(Some(*folder), [SnapshotRow::new(0)..SnapshotRow::new(1)].into_iter().collect())].into());
    session.store.dispatch(Intent::SelectionEdited { document, collection: ENTRIES, generation, edit: inside });
    assert!(session.store.with(|store| store.view().get(ENTRIES_ARE_SELECTED, Some(document))));
    session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::ExtractHere.id(), context: ActionContext::of_document(document) });
    let ended = |store: &diogenes_store::Store| store.view().jobs().find(|(_, job)| job.operation.0 == "extract").and_then(|(_, job)| job.ending.clone());
    assert!(session.run_until(PATIENCE, |store, _| ended(store).is_some()));
    assert!(matches!(session.store.with(ended), Some(StoreJobEnding::Completed { .. })));

    let mut left: Vec<_> = std::fs::read_dir(&place).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    let inside: Vec<_> = std::fs::read_dir(place.join("folder")).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    std::fs::remove_dir_all(&place).unwrap();
    assert_eq!((left, inside), (vec!["folder".to_owned(), "plain.zip".to_owned()], vec!["stored.txt".into()]));
}

/// Going somewhere else leaves what was selected behind: nothing is done to what nobody sees (0020 item 3).
#[test]
fn nothing_is_selected_in_the_folder_one_has_gone_into() {
    let mut session = in_folders();
    let document = open(&mut session, &fixture("plain.zip"));
    let folder = listed_in(&session, document, None).into_iter().find(|(name, _)| name == "folder").unwrap().1;
    let generation = session.shown.lists[&document].generation();
    let first = SelectionEdit::ReplaceAll([(None, [SnapshotRow::new(0)..SnapshotRow::new(1)].into_iter().collect())].into());
    let can_extract = |session: &HeadlessSession| session.store.with(|store| store.view().is_available(ArchiverAction::ExtractHere.id(), Some(document)));

    session.store.dispatch(Intent::SelectionEdited { document, collection: ENTRIES, generation, edit: first });
    assert!(can_extract(&session));
    for parent in [Some(folder), None] {
        session.store.dispatch(Intent::LocationRequested { document, collection: ENTRIES, parent });
        assert_eq!(session.store.with(|store| store.view().current_folder(document, ENTRIES)), parent);
        assert!(!can_extract(&session));
    }
}

/// The scene's notice: of a zip that has methods which nothing here can unpack, and of no other.
#[test]
fn an_archive_with_files_that_cannot_be_unpacked_is_known_by_it() {
    let mut session = in_folders();
    let (all, some) = (open(&mut session, &fixture("plain.zip")), open(&mut session, &fixture("methods.zip")));
    let cannot = |document| session.store.with(|store| store.view().get(SOME_FILES_CANNOT_BE_EXTRACTED, document));
    assert_eq!([Some(all), Some(some), None].map(cannot), [false, true, false]);
}
