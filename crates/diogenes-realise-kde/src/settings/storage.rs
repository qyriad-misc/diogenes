//! The settings in the component's own configuration, `<component>rc`, where every KDE app has its own (0045 section 4).

use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use diogenes_kde_toolkit::{KdeConfigEntries, KdeConfigEntry, KdeConfigFile, KdeConfigNotWritten, KdeUiThread};
use diogenes_plan::{PlanArgument, PlanLabel};
use diogenes_plan::kde::{KdePlan, KdeSettingNotWrittenPlan};
use diogenes_store::{
    Message, NoSettingStorage, ObservedSetting, RawSetting, SettingChange, SettingChangeable, SettingNotKept, SettingNotSaved, SettingStorage, SettingTarget, SettingsWrite, SettingsWriteNumber,
    StoreInbox, StoredSetting, judge_stored_setting,
};
use diogenes_ui_model::{AppDefinition, Platform, SettingDeclaration, SettingId};

use crate::wording::{KdeWording, fill};

/// One for all of them, whichever page they are on: a setting that goes to another page is still where it was. As in most of KDE's
/// apps, whose first group it is.
const GROUP: &str = "General";
/// What [`SettingStorage::finish`] may wait.
const LONGEST_END: Duration = Duration::from_secs(10);

/// `KConfig` for the store. Each setting is an entry named by its id, a choice by its wire id, and one that is at its default has none.
#[derive(Debug)]
pub struct KdeSettingStorage {
    why: KdeWhyNotSaved,
    /// The file, and who hears of what becomes of it. `None`: before the start, and if it could not be opened.
    running: Option<(KdeConfigFile, StoreInbox)>,
    known: Arc<Mutex<KdeKnownSettings>>,
}

impl KdeSettingStorage {
    /// Reads nothing before [`SettingStorage::start`]. The plan has the words for why something could not be saved.
    pub fn new(plan: &'static KdePlan) -> Self {
        // Its catalogues come with the definition, at the start.
        let why = KdeWhyNotSaved { words: &plan.refusals.setting_not_written, wording: KdeWording { phrases: &[], messages: &[] } };
        Self { why, running: None, known: Arc::default() }
    }
}

/// Says why a setting could not be saved, as a clause that follows "could not be saved: " ([`KdeSettingNotWrittenPlan`]).
#[derive(Debug, Clone, Copy)]
struct KdeWhyNotSaved {
    words: &'static KdeSettingNotWrittenPlan,
    wording: KdeWording,
}

impl KdeWhyNotSaved {
    fn say(self, clause: &PlanLabel) -> String {
        self.wording.plain(clause)
    }

    fn say_with(self, clause: &PlanLabel, arguments: &[(PlanArgument, String)]) -> String {
        fill(&self.wording.plain(clause), |argument| arguments.iter().find(|(filled, _)| *filled == argument).map(|(_, value)| value.clone()))
    }

    /// `KConfig` says no more than that it could not write, so this tries for itself what it does (`QSaveFile`): make a file beside it,
    /// and write to that.
    fn of(self, KdeConfigNotWritten { file }: &KdeConfigNotWritten) -> String {
        let words = self.words;
        let Some(folder) = file.as_deref().and_then(Path::parent) else { return self.say(&words.not_said) };
        match try_to_write_in(folder) {
            Err(error) => self.of_an_error(&error, folder),
            Ok(()) => self.say_with(&words.file, &[(PlanArgument::File, file.as_deref().unwrap_or(folder).display().to_string())]),
        }
    }

    fn of_an_error(self, error: &io::Error, folder: &Path) -> String {
        let words = self.words;
        let in_the_folder = |clause: &PlanLabel| self.say_with(clause, &[(PlanArgument::Folder, folder.display().to_string())]);
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded | io::ErrorKind::FileTooLarge => self.say(&words.disk_full),
            io::ErrorKind::ReadOnlyFilesystem => self.say(&words.disk_read_only),
            io::ErrorKind::PermissionDenied => in_the_folder(&words.not_allowed),
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => in_the_folder(&words.no_folder),
            _ => self.say_with(&words.folder, &[(PlanArgument::Folder, folder.display().to_string()), (PlanArgument::Error, error.to_string())]),
        }
    }

    fn of_waiting(self, seconds: u64) -> String {
        self.say_with(&self.words.not_in_time, &[(PlanArgument::Seconds, seconds.to_string())])
    }
}

/// What the thread of the file and this one both have to know.
#[derive(Debug, Default)]
struct KdeKnownSettings {
    declared: Vec<&'static SettingDeclaration>,
    /// As they were last read.
    read: BTreeMap<SettingId, KdeConfigEntry>,
    /// What has not been answered.
    underway: BTreeMap<SettingsWriteNumber, SettingsWrite>,
    /// What could not be written, and has not been since.
    not_kept: BTreeMap<SettingId, SettingNotSaved>,
}

impl KdeKnownSettings {
    fn observe(&mut self, entries: KdeConfigEntries) -> Vec<(SettingId, ObservedSetting)> {
        let declared = self.declared.iter().filter_map(|declared| {
            let (_, entry) = entries.iter().find(|(key, _)| key == declared.id.0)?;
            Some((declared.id, entry.clone(), observed(declared, entry)))
        });
        let read: Vec<_> = declared.collect();
        self.read.extend(read.iter().map(|(setting, entry, _)| (*setting, entry.clone())));
        read.into_iter().map(|(setting, _, observed)| (setting, observed)).collect()
    }

    /// What became of a write: what is on the disk says so, and not that the call went well (0045 section 3, rule 2).
    fn answer(&mut self, why: KdeWhyNotSaved, SettingsWrite { write, changes }: SettingsWrite, written: Result<(), String>, entries: KdeConfigEntries) -> Message {
        let before = self.read.clone();
        let observed: BTreeMap<_, _> = self.observe(entries).into_iter().collect();
        self.underway.remove(&write);
        let outcomes = changes.into_iter().map(|SettingChange { setting, to }| {
            let (Some(now), Some(observed)) = (self.read.get(&setting), observed.get(&setting)) else {
                return (setting, Err(SettingNotKept::Failed { because: why.say(&why.words.not_known) }));
            };
            let is_there = now.own == as_written(&to).unwrap_or_default();
            let somebody_was_quicker = before.get(&setting).is_none_or(|before| before.own != now.own);
            let outcome = if now.is_immutable {
                Err(SettingNotKept::LockedMeanwhile(observed.clone()))
            } else {
                match &written {
                    Ok(()) if is_there || somebody_was_quicker => Ok(observed.clone()),
                    Ok(()) => Err(SettingNotKept::Failed { because: why.say(&why.words.gone_again) }),
                    Err(because) => Err(SettingNotKept::Failed { because: because.clone() }),
                }
            };
            match &outcome {
                Err(SettingNotKept::Failed { because }) => drop(self.not_kept.insert(setting, SettingNotSaved { setting, to, because: because.clone() })),
                Ok(_) | Err(SettingNotKept::LockedMeanwhile(_)) => drop(self.not_kept.remove(&setting)),
            }
            (setting, outcome)
        });
        Message::SettingsKept { write, outcomes: outcomes.collect() }
    }
}

fn locked(known: &Mutex<KdeKnownSettings>) -> MutexGuard<'_, KdeKnownSettings> {
    known.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The outer `None`: it cannot be written as text. The store has refused such a value before.
fn as_written(to: &SettingTarget) -> Option<Option<String>> {
    match to {
        SettingTarget::Value(value) => value.as_text().map(Some),
        SettingTarget::Default => Some(None),
    }
}

fn observed(declared: &SettingDeclaration, entry: &KdeConfigEntry) -> ObservedSetting {
    let judged = |text: &Option<String>| match text {
        Some(text) => judge_stored_setting(declared, Platform::Kde, RawSetting::Text(text.clone())),
        None => StoredSetting::Nothing,
    };
    let changeable = if entry.is_immutable { SettingChangeable::LockedByAdministrator } else { SettingChangeable::Yes };
    ObservedSetting { stored: judged(&entry.own), beneath: judged(&entry.beneath), changeable }
}

impl SettingStorage for KdeSettingStorage {
    fn start(&mut self, declared: &'static AppDefinition, inbox: StoreInbox) -> Vec<(SettingId, ObservedSetting)> {
        let Some(ui) = KdeUiThread::current() else {
            return NoSettingStorage::new("they were asked for before KDE was started").start(declared, inbox);
        };
        self.why.wording = KdeWording::of(declared);
        locked(&self.known).declared = declared.settings.offered_on(Platform::Kde).collect();
        let keys = locked(&self.known).declared.iter().map(|declared| declared.id.0.to_owned()).collect();
        let (known, tells) = (Arc::clone(&self.known), inbox.clone());
        // Our own writes are among what is told here, and the store takes them for no news.
        let changed = move |entries| {
            let observed = locked(&known).observe(entries);
            tells.post(Message::SettingsObserved { observed });
        };
        match KdeConfigFile::open(ui, GROUP, keys, changed) {
            Ok((file, first)) => {
                self.running = Some((file, inbox));
                locked(&self.known).observe(first)
            }
            Err(error) => NoSettingStorage::new(format!("what reads them could not be started ({error})")).start(declared, inbox),
        }
    }

    fn keep(&self, write: SettingsWrite) {
        let Some((file, inbox)) = &self.running else { return };
        let inbox = inbox.clone();
        locked(&self.known).underway.insert(write.write, write.clone());
        let changes = write.changes.iter().filter_map(|change| Some((change.setting.0.to_owned(), as_written(&change.to)?))).collect();
        let (known, why) = (Arc::clone(&self.known), self.why);
        file.write(changes, move |written, entries| {
            let written = written.map_err(|problem| why.of(&problem));
            let answer = locked(&known).answer(why, write, written, entries);
            inbox.post(answer);
        });
    }

    fn read_again(&self) {
        let Some((file, inbox)) = &self.running else { return };
        let inbox = inbox.clone();
        let known = Arc::clone(&self.known);
        file.read(move |entries| {
            let observed = locked(&known).observe(entries);
            inbox.post(Message::SettingsObserved { observed });
        });
    }

    fn finish(self: Box<Self>) -> Vec<SettingNotSaved> {
        if let Some((file, _)) = self.running {
            file.finish(LONGEST_END);
        }
        let (mut known, why) = (locked(&self.known), self.why);
        let of_unknown_end = std::mem::take(&mut known.underway).into_values().flat_map(|write| write.changes).map(|SettingChange { setting, to }| {
            let because = why.of_waiting(LONGEST_END.as_secs());
            SettingNotSaved { setting, to, because }
        });
        let of_unknown_end: Vec<_> = of_unknown_end.collect();
        std::mem::take(&mut known.not_kept).into_values().chain(of_unknown_end).collect()
    }
}

fn try_to_write_in(folder: &Path) -> io::Result<()> {
    let tried = folder.join(format!(".diogenes-settings-{}", std::process::id()));
    let written = std::fs::write(&tried, [b'\n'; 4096]);
    let _ = std::fs::remove_file(&tried); // If it is not there, that is right.
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wording::in_slots::{assert_filled, label_of};

    /// 0065 section 4.
    #[test]
    fn whatever_the_reasons_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;

        let words = KdeSettingNotWrittenPlan {
            not_allowed: label_of(&Slot::KDE_SETTINGS_FOLDER),
            no_folder: label_of(&Slot::KDE_SETTINGS_FOLDER),
            folder: label_of(&Slot::KDE_SETTINGS_FOLDER_AND_ERROR),
            file: label_of(&Slot::KDE_SETTINGS_FILE),
            not_in_time: label_of(&Slot::KDE_SETTING_NOT_WRITTEN_IN_TIME),
            ..crate::toy_plans::written::KDE_PLAN.refusals.setting_not_written.clone()
        };
        let why = KdeWhyNotSaved { words: Box::leak(Box::new(words)), wording: KdeWording { phrases: &[], messages: &[] } };
        for (slot, kind) in [(Slot::KDE_SETTINGS_FOLDER, io::ErrorKind::PermissionDenied), (Slot::KDE_SETTINGS_FOLDER, io::ErrorKind::NotFound), (Slot::KDE_SETTINGS_FOLDER_AND_ERROR, io::ErrorKind::Other)] {
            assert_filled(&slot, &why.of_an_error(&kind.into(), Path::new("/etc")));
        }
        assert_filled(&Slot::KDE_SETTINGS_FILE, &why.of(&KdeConfigNotWritten { file: Some(std::env::temp_dir().join("herbariumrc")) }));
        assert_filled(&Slot::KDE_SETTING_NOT_WRITTEN_IN_TIME, &why.of_waiting(5));
    }
}
