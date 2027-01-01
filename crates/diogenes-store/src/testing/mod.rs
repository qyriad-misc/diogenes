//! What tests of the store, of an app and of a realiser need (0011 D7).
//!
//! It makes *inputs* and doubles, never states: a test reaches a state by
//! feeding inputs to [`update`](crate::update). A part of the library and not
//! `cfg(test)`, because its users are other crates; a product has no reason to
//! name it.
//!
//! To see rows in a list before any archive can be listed:
//!
//! ```
//! use std::sync::Arc;
//! use diogenes_store::testing::{self, CountingWaker, RecordingApplication, RecordingExecutor, RecordingSettingStorage, SyntheticCollection, SyntheticStep};
//! use diogenes_store::{
//!     AppState, DocumentLocation, Intent, RequestOrigin, Store, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning,
//! };
//!
//! let definition = &testing::SYNTHETIC_APP;       // or your own
//! let platform = diogenes_ui_model::Platform::Gnome;
//! let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));   // or your platform's
//! let state = AppState {
//!     store: StoreState::new(definition, platform, StoreInstanceNonce(0)),
//!     application: RecordingApplication::default(),
//! };
//! let store = Store::new(state, Box::new(RecordingExecutor::default()), Box::new(RecordingSettingStorage::default()), inbox, StoreTuning::default());
//! let store = StoreHandle::new(store);
//!
//! // A document, with an empty collection to begin with …
//! store.dispatch(Intent::OpenRequested {
//!     locations: vec![DocumentLocation::File(testing::whole_path("/synthetic.zip"))],
//!     origin: RequestOrigin::FileManager,
//!     beside: None,
//! });
//! let document = store.with(|store| store.view().documents().next()).unwrap();
//! let collection = &definition.collections[0];
//!
//! // … and rows in it. Ask for 1_000_000.
//! let rows = SyntheticCollection::new(collection).entries(1_000).folder_every(10).snapshot();
//! let message = store.with(|store| testing::rebuilt(store.view(), document, collection.id, rows));
//! store.inbox().post(message);
//! ```
//!
//! The next `run_turn` hands the sink the transition. [`SyntheticStep`] makes the
//! others: spliced, permuted, with changed cells.

mod application;
mod collations;
mod definition;
mod doubles;
mod job_messages;
mod job_situations;
mod records;
mod scale;
mod settings;
mod synthetic;

pub use application::{RecordedApplicationCall, RecordedCalls, RecordedOperationThing, RecordingApplication, answer_of_nothing_more};
pub use collations::assert_name_collations_are_a_pair;
pub use definition::{
    ACTION_ABOUT, ACTION_EXTRACT_SELECTED, ACTION_FILE_AWAY, ACTION_FOLDERS_FIRST, ACTION_OPEN, ACTION_RESET_NAME, ACTION_SHOW_DETAILS, COLLECTION, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_RATIO, COLUMN_SIZE, DETAILS_SHOWN, OPERATION_EXTRACT, OPERATION_FILE_AWAY,
    OPERATION_OPEN, OPERATION_RENAME, PARAM_COPIES, PARAM_DESTINATION, PARAM_ENTRIES, PARAM_FILE, PARAM_FOLDER, PARAM_NAME, PARAM_OVERWRITE, PARAM_PASSWORD, PROTECTED,
    QUESTION_KEEP, SETTING_COPIES, SETTING_FOLDER, SETTING_FOLDERS_FIRST, SETTING_NOTE, SETTING_OPENS_AS, SUMMARY, SYNTHETIC_APP,
};
pub use doubles::{CountingWaker, RecordingExecutor, RecordingSink, RecordedTurn, answer_callers, each_is_where_it_says, platform_requests, refusals, remote, update_where_each_is_where_it_says, whole_path};
pub use job_messages::{account_of_damaged, job_accounted_for, job_asks, job_cancelled, job_cancelled_having_finished, job_cancelled_leaving, job_completed, job_ended, job_failed_having_finished, job_finds, job_has_compared, job_has_listed, job_is, job_remarks, job_takes_back, job_worker_died};
pub use job_situations::JobSituation;
pub use records::{entry_record, entry_records};
pub use scale::{
    ManyDocumentsReport, ScaleSessionReport, assert_one_call_costs_the_same_for_each_file, assert_one_gesture_costs_the_same_for_each_file, run_many_documents_session,
    run_one_call_session, run_one_gesture_session, run_job_ends_session, run_scale_session, run_setting_flips_session,
};
pub use settings::{RecordingSettingStorage, settings_changed, settings_writes};
pub use synthetic::{SyntheticCollection, SyntheticStep, derived, document_id, rebuilt, transition};

/// The name of a prompt, for a test of what keeps such names and has no store.
pub fn prompt_named(number: u64) -> crate::PromptId {
    crate::PromptId(number)
}
