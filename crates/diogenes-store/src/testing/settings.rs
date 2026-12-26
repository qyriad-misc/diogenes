//! A storage of settings that a test drives by hand (0045 "Consequences").

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use diogenes_ui_model::{AppDefinition, SettingId};

use crate::{
    Message, ObservedSetting, SettingChange, SettingChangeable, SettingNotKept, SettingNotSaved, SettingStorage, SettingTarget, SettingsWrite, StoreInbox, StoreState, StoredSetting,
};

/// A storage that keeps in memory what it is given, and **does nothing until it is told to**: a write
/// stays underway until the test says what becomes of it. Clones share what they hold: keep one, give
/// the other to the store.
///
/// What a test asks of it is answered with the message that a real one would post, so that a plain
/// test of [`update`](crate::update) can give it to the store, or not, or twice.
#[derive(Debug, Clone, Default)]
pub struct RecordingSettingStorage {
    shared: Rc<RefCell<Recorded>>,
}

#[derive(Debug, Default)]
struct Recorded {
    held: BTreeMap<SettingId, ObservedSetting>,
    underway: VecDeque<SettingsWrite>,
    read_again: usize,
}

impl RecordingSettingStorage {
    /// One that holds this already. Of any other setting it holds nothing, and lets it be changed.
    pub fn holding(held: impl IntoIterator<Item = (SettingId, ObservedSetting)>) -> Self {
        let storage = Self::default();
        storage.shared.borrow_mut().held.extend(held);
        storage
    }

    /// What it holds of a setting.
    pub fn held(&self, setting: SettingId) -> ObservedSetting {
        self.shared.borrow().held.get(&setting).cloned().unwrap_or(ObservedSetting::NEVER_SET)
    }

    /// The writes it was handed and that nothing has become of yet, oldest first.
    pub fn underway(&self) -> Vec<SettingsWrite> {
        self.shared.borrow().underway.iter().cloned().collect()
    }

    /// How often it was asked to read again.
    pub fn times_read_again(&self) -> usize {
        self.shared.borrow().read_again
    }

    /// Does the oldest write, and says so. What is locked by now is not changed.
    ///
    /// # Panics
    ///
    /// If none is underway.
    pub fn keeps(&self) -> Message {
        let SettingsWrite { write, changes } = self.next();
        let outcomes = changes.into_iter().map(|SettingChange { setting, to }| {
            let mut held = self.held(setting);
            if held.changeable == SettingChangeable::LockedByAdministrator {
                return (setting, Err(SettingNotKept::LockedMeanwhile(held)));
            }
            held.stored = match to {
                SettingTarget::Value(value) => StoredSetting::Value(value),
                SettingTarget::Default => StoredSetting::Nothing,
            };
            self.shared.borrow_mut().held.insert(setting, held.clone());
            (setting, Ok(held))
        });
        Message::SettingsKept { write, outcomes: outcomes.collect() }
    }

    /// Fails to do the oldest write, and says why.
    ///
    /// # Panics
    ///
    /// If none is underway.
    pub fn fails(&self, because: &str) -> Message {
        self.next().failed(because)
    }

    /// Somebody else makes a setting something, and the platform tells of it.
    pub fn is_changed_outside(&self, setting: SettingId, to: ObservedSetting) -> Message {
        self.shared.borrow_mut().held.insert(setting, to);
        self.reads([setting])
    }

    /// What it posts when it has read these.
    pub fn reads(&self, settings: impl IntoIterator<Item = SettingId>) -> Message {
        Message::SettingsObserved { observed: settings.into_iter().map(|setting| (setting, self.held(setting))).collect() }
    }

    fn next(&self) -> SettingsWrite {
        self.shared.borrow_mut().underway.pop_front().expect("the storage was handed no write that is still underway")
    }
}

impl SettingStorage for RecordingSettingStorage {
    fn start(&mut self, declared: &'static AppDefinition, _inbox: StoreInbox) -> Vec<(SettingId, ObservedSetting)> {
        let on_pages = declared.settings.pages.iter().flat_map(|page| page.groups).flat_map(|group| group.settings);
        on_pages.chain(declared.settings.without_page).map(|setting| (setting.id, self.held(setting.id))).collect()
    }

    fn keep(&self, write: SettingsWrite) {
        self.shared.borrow_mut().underway.push_back(write);
    }

    fn read_again(&self) {
        self.shared.borrow_mut().read_again += 1;
    }

    /// What is underway stays so for ever.
    fn finish(self: Box<Self>) -> Vec<SettingNotSaved> {
        let left = self.shared.borrow_mut().underway.drain(..).flat_map(|write| write.changes).collect::<Vec<_>>();
        left.into_iter().map(|SettingChange { setting, to }| SettingNotSaved { setting, to, because: "nothing had become of it in time".to_owned() }).collect()
    }
}

/// What the storage is to be handed by now, as a running store does after each input. For a state that
/// is only ever given to [`update`](crate::update).
pub fn settings_writes(state: &mut StoreState) -> Vec<SettingsWrite> {
    std::mem::take(&mut state.outbox.settings_writes)
}

/// The settings that changed since the last turn, or, of a state that never has any, since it was made.
pub fn settings_changed(state: &StoreState) -> Vec<SettingId> {
    state.settings.changed()
}
