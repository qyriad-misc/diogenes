//! What remembers settings: a platform's own storage, behind one trait.

use std::fmt;

use diogenes_ui_model::{AppDefinition, SettingId};

use super::value::{ObservedSetting, SettingChange, SettingChangeable, SettingTarget};
use crate::{Message, StoreInbox};

/// Which write, counted up from the start of the process (0045 section 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SettingsWriteNumber(pub(crate) u64);

/// What a storage is to remember (0045 section 1). Each setting is in it once.
///
/// Not an [`Effect`](crate::Effect), whose executor is the application's. The running store hands it
/// over right after the `update` that it came of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsWrite {
    /// What the answer names.
    pub write: SettingsWriteNumber,
    /// What to set, and what to remove.
    pub changes: Vec<SettingChange>,
}

/// Why something was not remembered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingNotKept {
    /// An administrator has decided it since it was asked for. This is what holds now.
    LockedMeanwhile(ObservedSetting),
    /// It could not be written, or was not there when it was read back.
    Failed {
        /// Why, as a clause without its full stop, for a person: "the disk is full". It follows
        /// "could not be saved: ".
        because: String,
    },
}

/// What was still to be remembered when the process ended, and was not. `Display` is a line for the
/// log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingNotSaved {
    /// Which setting.
    pub setting: SettingId,
    /// What it was to be.
    pub to: SettingTarget,
    /// Why it is not, as in [`SettingNotKept::Failed`].
    pub because: String,
}

impl fmt::Display for SettingNotSaved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the setting `{}` was to be {} and was not saved: {}", self.setting.0, self.to, self.because)
    }
}

/// What a realiser supplies when it makes the store: the platform's own storage of settings (0045
/// sections 1, 3 and 4). Called on the UI thread; **no method but the first and the last may wait**.
///
/// What each promises:
///
/// 1. Writes and reads happen in one place, in order. That is a thread of its own, unless the
///    platform's own writes return at once.
/// 2. **What was written is read back, and only that is an answer.** `Ok` means: the call
///    succeeded, the storage was waited for, and it then holds the target, or something that is
///    neither the target nor what it held before, because somebody else was quicker. Everything else
///    is [`Failed`](SettingNotKept::Failed). That a platform's call returned `true` is not enough:
///    `g_settings_set` does for a write that dconf then drops.
/// 3. A notice that arrives inside a write of our own is dropped, since the reading back covers it.
///    Every other one makes the storage read, and post what it reads: what the notice itself said is
///    not used.
/// 4. After a `Failed` it posts nothing about that setting of its own accord. What it remembers of
///    the failed write is discarded first.
/// 5. It judges nothing: [`judge_stored_setting`](super::judge_stored_setting) does.
pub trait SettingStorage: fmt::Debug {
    /// Reads every setting of this definition that is offered on the storage's platform
    /// ([`SettingsDeclaration::offered_on`](diogenes_ui_model::SettingsDeclaration::offered_on)).
    /// Once, before the first input: a verb of the file manager may be that input, and must not run
    /// on defaults that the user has changed (0017 item 7).
    ///
    /// What is not in the answer cannot be changed, and the log says so.
    fn start(&mut self, declared: &'static AppDefinition, inbox: StoreInbox) -> Vec<(SettingId, ObservedSetting)>;

    /// Remembers this. Answered by one [`Message::SettingsKept`], always, with an outcome for each
    /// setting in it.
    fn keep(&self, write: SettingsWrite);

    /// Reads everything again, for a platform that does not tell of every change. Answered by a
    /// [`Message::SettingsObserved`].
    fn read_again(&self);

    /// After the loop has ended: waits for what is underway, for 10 seconds at the most. Answers
    /// with what was not kept, and what it still does not know about, for the log. That includes a
    /// failure whose `SettingsKept` was posted and that nobody can have handled any more.
    fn finish(self: Box<Self>) -> Vec<SettingNotSaved>;
}

/// Remembers nothing, and says so: every setting stays at its declared default and cannot be
/// changed, for the reason given. For a platform whose storage is not written yet, a test that has
/// nothing to do with settings, and an installation that lacks what its storage needs
/// (0010 D6.1).
#[derive(Debug, Clone)]
pub struct NoSettingStorage {
    because: String,
}

impl NoSettingStorage {
    /// `because`: as in [`SettingChangeable::NoStorage`].
    pub fn new(because: impl Into<String>) -> Self {
        Self { because: because.into() }
    }
}

impl SettingStorage for NoSettingStorage {
    fn start(&mut self, declared: &'static AppDefinition, _inbox: StoreInbox) -> Vec<(SettingId, ObservedSetting)> {
        let changeable = SettingChangeable::NoStorage { because: self.because.clone() };
        let none = ObservedSetting { changeable, ..ObservedSetting::NEVER_SET };
        let on_pages = declared.settings.pages.iter().flat_map(|page| page.groups).flat_map(|group| group.settings);
        on_pages.chain(declared.settings.without_page).map(|setting| (setting.id, none.clone())).collect()
    }

    /// The store refuses every change that would come here.
    fn keep(&self, write: SettingsWrite) {
        debug_assert!(false, "{write:?} was handed to a storage that has said it cannot remember anything");
    }

    fn read_again(&self) {}

    fn finish(self: Box<Self>) -> Vec<SettingNotSaved> {
        Vec::new()
    }
}

impl SettingsWrite {
    /// The answer that none of it was kept.
    pub fn failed(&self, because: &str) -> Message {
        let failed = |change: &SettingChange| (change.setting, Err(SettingNotKept::Failed { because: because.to_owned() }));
        Message::SettingsKept { write: self.write, outcomes: self.changes.iter().map(failed).collect() }
    }
}
