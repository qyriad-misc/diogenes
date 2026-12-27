//! What the archiver does with its settings (0045 section 6): through the running store, with real
//! archives, the derivation threads and a storage that a test drives.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "the driver's own part of it")]
mod session;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use archiver_definition::ARCHIVER;
use archiver_definition::ids::{
    CHOICE_DIGIT_BY_DIGIT, CHOICE_EXTRACT_HERE, CHOICE_NUMBERS_BY_VALUE, CHOICE_SHOW, COLUMN_NAME, ENTRIES, GROUP_FOLDERS_FIRST, ORDER_OF_NAMES, WHEN_A_FILE_MANAGER_OPENS,
};
use diogenes_store::testing::RecordingSettingStorage;
use diogenes_store::{
    CellValue, DocumentId, DocumentLocation, EntryArrangement, Intent, NameOrder, NoSettingStorage, ObservedSetting, OpenDisposition, OpenDispositionPolicy, OperationRefusalReason, RequestOrigin, SettingChange, SettingChanger, SettingDefaults,
    SettingRefusalReason, SettingTarget, SettingValue, SnapshotRow, StoreDiagnostic, StoredSetting,
};

use diogenes_ui_model::{ParamConstant, Platform};
use session::HeadlessSession;

const PATIENCE: Duration = Duration::from_secs(60);

fn stored(value: SettingValue) -> ObservedSetting {
    ObservedSetting { stored: StoredSetting::Value(value), ..ObservedSetting::NEVER_SET }
}

fn folders_first(first: bool) -> Intent {
    let to = SettingTarget::Value(SettingValue::Flag(first));
    Intent::SettingsChangeRequested { changes: vec![SettingChange { setting: GROUP_FOLDERS_FIRST.id(), to }], by: SettingChanger::SettingsPage }
}

fn with_storage(storage: &RecordingSettingStorage) -> HeadlessSession {
    HeadlessSession::start(|composition| {
        composition.settings = Box::new(storage.clone());
        composition.presentation.arrangement = EntryArrangement::InFolders;
    })
}

/// Deletes what it holds when it goes.
#[derive(Debug)]
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("diogenes-settings-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// A stored zip with these names and nothing in any of them, written here byte by byte: a local
    /// header, the directory and its end (APPNOTE 4.3.7, 4.3.12, 4.3.16).
    fn zip(&self, name: &str, entries: &[&str]) -> PathBuf {
        let (mut bytes, mut directory) = (Vec::new(), Vec::new());
        for entry in entries {
            let offset = bytes.len() as u32;
            let common = |out: &mut Vec<u8>| {
                // Version, UTF-8 flag, stored, midnight of 1980-01-01, no checksum, no sizes, the name.
                for field in [20_u16, 0x800, 0, 0, 0x21] {
                    out.extend(field.to_le_bytes());
                }
                out.extend([0; 12]);
                out.extend((entry.len() as u16).to_le_bytes());
                out.extend([0; 2]);
            };
            bytes.extend(b"PK\x03\x04");
            common(&mut bytes);
            bytes.extend(entry.as_bytes());
            directory.extend(b"PK\x01\x02\x14\x00");
            common(&mut directory);
            directory.extend([0; 10]);
            directory.extend(offset.to_le_bytes());
            directory.extend(entry.as_bytes());
        }
        let (count, begins) = (entries.len() as u16, bytes.len() as u32);
        bytes.extend(&directory);
        bytes.extend(b"PK\x05\x06\0\0\0\0");
        bytes.extend(count.to_le_bytes());
        bytes.extend(count.to_le_bytes());
        bytes.extend((directory.len() as u32).to_le_bytes());
        bytes.extend(begins.to_le_bytes());
        bytes.extend([0; 2]);
        let path = self.0.join(name);
        std::fs::File::create(&path).unwrap().write_all(&bytes).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl HeadlessSession {
    fn open(&mut self, path: &Path) -> DocumentId {
        self.store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File(path.to_owned())], origin: RequestOrigin::OpenPanel, beside: None });
        let document = self.store.with(|store| store.view().document_at(&DocumentLocation::File(path.to_owned()))).unwrap();
        assert!(self.run_until(PATIENCE, |store, _| store.view().has_every_row(document)), "it is never listed");
        document
    }

    fn names(&self, document: DocumentId) -> Vec<String> {
        self.rows(document).into_iter().map(|row| row.name).collect()
    }
}

/// The owner's wish (0019 D12), from the switch to the rows. In folders, as on every platform but for now GNOME: side by
/// side none comes first (0048 section 7).
#[test]
fn folders_come_first_in_every_archive_that_is_open_and_in_the_next() {
    let folder = Folder::new("folders");
    let (one, two) = (folder.zip("one.zip", &["a.txt", "m/", "z/"]), folder.zip("two.zip", &["b/", "a.txt", "c.txt"]));
    let storage = RecordingSettingStorage::default();
    let mut session = with_storage(&storage);
    let (one, two) = (session.open(&one), session.open(&two));
    assert_eq!((session.names(one), session.names(two)), (vec!["a.txt".into(), "m".into(), "z".into()], vec!["a.txt".into(), "b".into(), "c.txt".into()]));

    session.store.dispatch(folders_first(true));
    let is_so = |first: bool| {
        move |store: &diogenes_store::Store, _: &session::ShownLists| {
            let view = store.view();
            view.documents().all(|document| view.snapshot(document, ENTRIES).is_some_and(|shown| shown.arrangement().folders_first == first))
        }
    };
    assert!(session.run_until(PATIENCE, is_so(true)), "the rows never came");
    assert_eq!((session.names(one), session.names(two)), (vec!["m".into(), "z".into(), "a.txt".into()], vec!["b".into(), "a.txt".into(), "c.txt".into()]));

    session.store.inbox().post(storage.keeps());
    let three = session.open(&folder.zip("three.zip", &["a.txt", "b/"]));
    assert_eq!(session.names(three), ["b", "a.txt"]);

    // And somebody else puts it back.
    session.store.inbox().post(storage.is_changed_outside(GROUP_FOLDERS_FIRST.id(), ObservedSetting::NEVER_SET));
    assert!(session.run_until(PATIENCE, |store, _| !store.view().setting(GROUP_FOLDERS_FIRST)));
    assert!(session.run_until(PATIENCE, is_so(false)));
    assert_eq!(session.names(three), ["a.txt", "b"]);
}

/// 0047 item 10, from the control to the rows, in every folder. What moves are names with digits.
#[test]
fn numbers_in_names_are_read_as_the_person_has_set_it() {
    let folder = Folder::new("order-of-names");
    let archive = folder.zip("one.zip", &["img10", "#notes#", "img2", "\u{e9}t\u{e9}", "a/", "a/7", "a/12", "z"]);
    let storage = RecordingSettingStorage::default();
    let mut session = with_storage(&storage);
    let document = session.open(&archive);
    let order = |session: &HeadlessSession| {
        let shown = session.shown.lists[&document].clone();
        let name = |entry| if let CellValue::Text(name) = shown.cell(entry, COLUMN_NAME) { name.to_owned() } else { panic!("{entry:?}") };
        let in_folder: Vec<_> = (0..shown.child_count(None)).map(|row| shown.child_at(None, SnapshotRow::new(row))).filter(|entry| shown.is_expandable(*entry)).flat_map(|folder| (0..2).map(move |row| (folder, row))).map(|(folder, row)| name(shown.child_at(Some(folder), SnapshotRow::new(row)))).collect();
        (session.names(document), in_folder)
    };
    let by_value = (["#notes#", "a", "\u{e9}t\u{e9}", "img2", "img10", "z"].map(str::to_owned).to_vec(), ["7", "12"].map(str::to_owned).to_vec());
    let by_digit = (["#notes#", "a", "\u{e9}t\u{e9}", "img10", "img2", "z"].map(str::to_owned).to_vec(), ["12", "7"].map(str::to_owned).to_vec());
    assert_eq!(order(&session), by_value, "as it is declared");

    for (choice, names, expected) in [(CHOICE_DIGIT_BY_DIGIT, NameOrder::DigitByDigit, &by_digit), (CHOICE_NUMBERS_BY_VALUE, NameOrder::NumbersByValue, &by_value)] {
        let changes = vec![SettingChange { setting: ORDER_OF_NAMES.id(), to: SettingTarget::Value(SettingValue::Choice(choice)) }];
        session.store.dispatch(Intent::SettingsChangeRequested { changes, by: SettingChanger::SettingsPage });
        assert!(session.run_until(PATIENCE, |_, shown| shown.lists[&document].arrangement().names == names), "the rows never came");
        assert_eq!(order(&session), *expected);
    }
}

/// 0048 section 4: what a platform's plan says a setting is, from the first row on, until the person says otherwise.
#[test]
fn a_platform_may_have_folders_first_until_somebody_says_otherwise() {
    let folder = Folder::new("platforms-own");
    let archive = folder.zip("one.zip", &["a.txt", "b/"]);
    let declared = ARCHIVER.settings.offered_on(Platform::Gnome).map(|declared| (declared.id, declared.default));
    let its_own = declared.map(|(setting, default)| (setting, if setting == GROUP_FOLDERS_FIRST.id() { ParamConstant::Flag(true) } else { default }));
    let its_own = SettingDefaults::new(&ARCHIVER, Platform::Gnome, its_own).unwrap();
    for (held, expected) in [(None, ["b", "a.txt"]), (Some(false), ["a.txt", "b"])] {
        let storage = RecordingSettingStorage::holding(held.map(|first| (GROUP_FOLDERS_FIRST.id(), stored(SettingValue::Flag(first)))));
        let mut session = HeadlessSession::start(|composition| {
            composition.settings = Box::new(storage.clone());
            composition.defaults = its_own.clone();
            composition.presentation.arrangement = EntryArrangement::InFolders;
        });
        let document = session.open(&archive);
        assert_eq!(session.names(document), expected, "{held:?}");
    }
}

/// 0017 item 7: what the file manager hands over is the first thing that arrives.
#[test]
fn the_first_archive_from_the_file_manager_is_taken_as_the_person_has_set_it() {
    let folder = Folder::new("file-manager");
    let archive = folder.zip("one.zip", &["a.txt", "b.txt"]);
    let from_the_file_manager = |session: &HeadlessSession| {
        session.store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File(archive.clone())], origin: RequestOrigin::FileManager, beside: None });
        session.store.with(|store| store.view().documents().count())
    };
    let set_to = |choice| RecordingSettingStorage::holding([(WHEN_A_FILE_MANAGER_OPENS.id(), stored(SettingValue::Choice(choice)))]);

    assert_eq!(from_the_file_manager(&with_storage(&RecordingSettingStorage::default())), 1);
    assert_eq!(from_the_file_manager(&with_storage(&set_to(CHOICE_SHOW))), 1);

    let mut session = with_storage(&set_to(CHOICE_EXTRACT_HERE));
    assert_eq!(from_the_file_manager(&session), 0, "nothing is shown of it");
    assert!(session.run_until(PATIENCE, |store, _| store.view().jobs().all(|(_, job)| job.ending.is_some())));
    assert!(folder.0.join("a.txt").is_file() && folder.0.join("b.txt").is_file(), "it is extracted beside the archive");

    // Whoever puts the app together can know better than the setting.
    let session = HeadlessSession::start(|composition| {
        composition.settings = Box::new(set_to(CHOICE_EXTRACT_HERE));
        composition.open_policy = Some(OpenDispositionPolicy { from_file_manager: OpenDisposition::Browse });
    });
    assert_eq!(from_the_file_manager(&session), 1);
}

/// As both desktops are until roadmap packages M3.G and M3.H.
#[test]
fn without_a_storage_the_app_works_with_what_is_declared_and_says_so_once() {
    let folder = Folder::new("nowhere");
    let archive = folder.zip("one.zip", &["a.txt", "b/"]);
    let mut session = HeadlessSession::start(|composition| composition.settings = Box::new(NoSettingStorage::new("this version cannot")));
    let document = session.open(&archive);
    assert_eq!(session.names(document), ["a.txt", "b"]);

    session.store.dispatch(folders_first(true));
    session.run_until(Duration::from_millis(50), |_, _| false);
    let [report] = &session.shown.refusals[..] else { panic!("{:?}", session.shown.refusals) };
    let because = SettingRefusalReason::NoStorage;
    assert_eq!(report.refused[0].refusal.reason, OperationRefusalReason::Setting { setting: GROUP_FOLDERS_FIRST.id(), because });
    assert_eq!(report.refused[0].refusal.message, "“Group folders first” cannot be changed: this version cannot.");
    assert_eq!(session.names(document), ["a.txt", "b"]);
    let said = session.store.with(|store| store.diagnostics().filter(|said| matches!(said, StoreDiagnostic::NoSettingStorage { .. })).count());
    assert_eq!((said, session.store.finish_settings()), (1, vec![]));
}
