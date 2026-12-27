//! What is told beside a list and in Properties, of real archives and through the store (0025 item 5): as a
//! realiser would ask for it, by saying that the part has come into view.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "each test uses its own part of it")]
mod session;

use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_core::ArchiverComposition;
use archiver_definition::ids::{ENTRIES, PART_DETAILS, PART_PROPERTIES};
use diogenes_store::{
    DocumentId, DocumentListing, DocumentLocation, EntryArrangement, Intent, RequestOrigin, SelectionEdit, SnapshotRow, StoreDiagnostic, StoredCellKind, StoredCellValue,
};
use diogenes_ui_model::{PartId, Platform};
use session::HeadlessSession;

const PATIENCE: Duration = Duration::from_secs(60);

/// Where both parts are offered, though no window is there to show them.
fn session() -> HeadlessSession {
    let as_on_macos = |composition: &mut ArchiverComposition| {
        composition.platform = Platform::Macos;
        composition.presentation.arrangement = EntryArrangement::AsDeclared;
    };
    HeadlessSession::start(as_on_macos)
}

fn corpus(name: &str) -> PathBuf {
    std::path::absolute(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus/zip").join(name)).unwrap()
}

fn open(session: &mut HeadlessSession, name: &str) -> DocumentId {
    let location = DocumentLocation::File(corpus(name));
    session.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
    session.store.with(|store| store.view().document_at(&location)).unwrap()
}

/// The facts of a part, each as "id: value", once `is_there` finds what it waits for among them.
#[track_caller]
fn told(session: &mut HeadlessSession, document: DocumentId, part: PartId, is_there: impl Fn(&[String]) -> bool) -> Vec<String> {
    let facts = |store: &diogenes_store::Store| store.view().facts(document, part).unwrap_or_default().iter().map(|(fact, value)| format!("{}: {}", fact.0, words(value))).collect::<Vec<_>>();
    let found = session.run_until(PATIENCE, |store, _| is_there(&facts(store)));
    let facts = session.store.with(facts);
    assert!(found, "nothing more came than {facts:#?}");
    session.store.with(|store| assert!(!store.diagnostics().any(|said| matches!(said, StoreDiagnostic::FactsNotDerived { .. })), "{:?}", store.diagnostics().collect::<Vec<_>>()));
    facts
}

fn words(value: &StoredCellValue) -> String {
    match value {
        StoredCellValue::Text(text) => text.clone(),
        StoredCellValue::Count(number) | StoredCellValue::ByteCount(number) => number.to_string(),
        StoredCellValue::Ratio { part, whole } => format!("{part}/{whole}"),
        StoredCellValue::Kind(StoredCellKind::File { name }) => format!("as {name}"),
        StoredCellValue::Timestamp(_) => "a time".to_owned(),
        other => format!("{other:?}"),
    }
}

fn select(session: &HeadlessSession, document: DocumentId, rows: std::ops::Range<u32>) {
    let generation = session.shown.lists[&document].generation();
    let edit = SelectionEdit::ReplaceAll([(None, [SnapshotRow::new(rows.start)..SnapshotRow::new(rows.end)].into_iter().collect())].into());
    session.store.dispatch(Intent::SelectionEdited { document, collection: ENTRIES, generation, edit });
}

#[test]
fn an_archives_properties() {
    let mut session = session();
    let document = open(&mut session, "plain.zip");
    session.store.dispatch(Intent::FactsWatched { document, part: PART_PROPERTIES, watched: true });
    // Both come after the listing has ended: the rows, and the comparison.
    let compared = |facts: &[String]| facts.iter().any(|fact| fact == "contradictions: None found") && !facts.iter().any(|fact| fact.starts_with("contents"));
    let facts = told(&mut session, document, PART_PROPERTIES, compared);
    let file = std::fs::metadata(corpus("plain.zip")).unwrap();
    let modified = file.modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let own = [format!("archive-size: {}", file.len()), "modified: a time".to_owned()];
    assert_eq!(facts[..3], ["format: ZIP", &own[0], &own[1]], "the archive file's own (0047, on 0025 no. 15)");
    let changed = session.store.with(|store| store.view().facts(document, PART_PROPERTIES).unwrap().iter().find_map(|(_, value)| if let StoredCellValue::Timestamp(time) = value { Some(time.seconds) } else { None }));
    assert_eq!(changed, Some(modified as i64));
    assert_eq!(facts[3..], ["files: 2", "folders: 1", "size: 16", "packed-size: 21", "ratio: 21/16", "methods: Stored, Deflate", "encryption: None", "contradictions: None found"]);
}

/// One sheet for all of them (0002 D5): the archive's own while nothing is selected, and then what is.
#[test]
fn what_is_told_beside_the_list_follows_the_selection() {
    let mut session = session();
    let document = open(&mut session, "plain.zip");
    session.store.dispatch(Intent::FactsWatched { document, part: PART_DETAILS, watched: true });
    let facts = told(&mut session, document, PART_DETAILS, |facts| facts.iter().any(|fact| fact.starts_with("ratio")));
    let size = format!("archive-size: {}", std::fs::metadata(corpus("plain.zip")).unwrap().len());
    assert_eq!(facts, ["name: plain.zip", "format: ZIP", &size, "files: 2", "folders: 1", "size: 16", "packed-size: 21", "ratio: 21/16", "modified: a time"]);

    // By name: "deflated.txt", and then the folder with one file in it.
    select(&session, document, 0..1);
    let one = told(&mut session, document, PART_DETAILS, |facts| facts[0] == "name: deflated.txt");
    assert_eq!(one, ["name: deflated.txt", "kind: as deflated.txt", "size: 9", "packed-size: 14", "ratio: 14/9", "modified: a time"]);
    select(&session, document, 1..2);
    let folder = told(&mut session, document, PART_DETAILS, |facts| facts[0] == "name: folder");
    assert_eq!(folder, ["name: folder", "kind: Kind(Directory)", "files: 1", "size: 7", "packed-size: 7", "ratio: 7/7", "modified: a time"]);
    select(&session, document, 0..2);
    let both = told(&mut session, document, PART_DETAILS, |facts| facts[0] == "files: 2");
    assert_eq!(both, ["files: 2", "folders: 1", "size: 16", "packed-size: 21", "ratio: 21/16"]);
}

/// 0024 item 3: what is odd and raises no notice is here. 0037 item 4.5: what is not known is said to be so.
#[test]
fn what_is_odd_about_an_archive_is_among_its_properties() {
    let mut session = session();
    let mut properties = |name: &str, is_there: &str| {
        let document = open(&mut session, name);
        session.store.dispatch(Intent::FactsWatched { document, part: PART_PROPERTIES, watched: true });
        assert!(session.run_until(PATIENCE, |store, _| !matches!(store.view().listing(document), Some(DocumentListing::Underway { .. }))));
        // What was found so far is told as well, and is not the last word.
        let is_final = |facts: &[String]| !facts.contains(&"contents: Still being read".to_owned()) && !facts.iter().any(|fact| fact.ends_with(" so far"));
        told(&mut session, document, PART_PROPERTIES, |facts| is_final(facts) && facts.iter().any(|fact| fact.starts_with(is_there)))
    };
    assert!(properties("dup.zip", "same-names").contains(&"same-names: 2".to_owned()));
    properties("prepended-known.zip", "data-before");
    properties("appended.zip", "data-after");
    assert!(properties("headers-longer-than-file.zip", "contradictions: Found.").contains(&"contradictions: Found. What is said of the items cannot all be true".to_owned()));
    let disagree = properties("own-headers-disagree.zip", "contradictions: At");
    assert!(disagree.iter().any(|fact| fact.ends_with(" found")), "{disagree:?}");
    assert_eq!(properties("not-a-zip.zip", "contents: Not"), ["contents: Not known: this file could not be read as an archive"]);
}
