//! What a person has set: where it is kept (0045 section 4), and the dialog for it (section 5).

mod dialog;
mod storage;

pub(crate) use dialog::KdeSettingsDialog;
pub use dialog::KdeSettingControls;
pub use storage::KdeSettingStorage;
