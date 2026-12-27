//! Settings: what is in force, what is remembered, and how the two are kept together (0045).
//!
//! The store owns what is **in force**: [`StoreView::setting`](crate::StoreView::setting). The
//! platform's storage owns what is **remembered**, and is reached through [`SettingStorage`], which
//! a realiser supplies when the store is made.
//!
//! | What happens | What it is |
//! |---|---|
//! | a page, an action or a script changes some | one [`Intent::SettingsChangeRequested`](crate::Intent::SettingsChangeRequested), or an action that flips one. Checked, in force at once, and handed on as a [`SettingsWrite`] |
//! | the storage has done a write, or could not | [`Message::SettingsKept`](crate::Message::SettingsKept) |
//! | somebody else changed one | [`Message::SettingsObserved`](crate::Message::SettingsObserved). It wins |
//!
//! Until somebody sets one it is what [`SettingDefaults`] says, which a program makes of its platform's plan (0048).
//!
//! # Writing a storage
//!
//! [`SettingStorage`] says what it promises. It decides nothing: it hands what it reads to
//! [`judge_stored_setting`], and what does not fit a declaration is said to be so and never bent
//! until it does. [`testing::RecordingSettingStorage`](crate::testing::RecordingSettingStorage) is
//! one that a test drives by hand, and [`NoSettingStorage`] one for a program that cannot remember
//! anything and says so.
//!
//! # Writing a page
//!
//! A control sends an intent, as every other does, and follows
//! [`StoreTurn::settings_changed`](crate::StoreTurn::settings_changed). Where a dialog is a form,
//! with an Apply button, [`SettingsForm`] knows what has been edited.

mod defaults;
mod flow;
mod form;
mod judge;
mod state;
mod storage;
mod value;

pub use defaults::{SettingDefaults, SettingDefaultsProblem};
pub use form::{SettingFormRow, SettingsForm};
pub use judge::{RawSetting, judge_stored_setting};
pub use state::{SettingKeeping, SettingState};
pub use storage::{NoSettingStorage, SettingNotKept, SettingNotSaved, SettingStorage, SettingsWrite, SettingsWriteNumber};
pub use value::{ObservedSetting, SettingChange, SettingChangeable, SettingChanger, SettingHandleValue, SettingRefusalReason, SettingTarget, SettingValue, StoredSetting};

pub(crate) use state::SettingStates;
