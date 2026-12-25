use std::time::Duration;

use diogenes_ui_model::AppDefinition;

use crate::{StoreApplication, StoreTuning};

/// What a scale session measured. No ruling fixes this shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaleSessionReport {
    /// The slowest `update`, by the name of its input.
    pub slowest: &'static str,
    /// How long that took.
    pub took: Duration,
}

/// The required scale test (0003 D2.5; 0011 D8.4): a scripted session (list,
/// select all, sort, filter, invoke an action on the selection, answer a prompt)
/// over a synthetic document of 10⁶ entries, which fails if any `update` goes
/// over `tuning.update_budget`, the application's share included.
///
/// `diogenes-store` runs it with a [`RecordingApplication`](super::RecordingApplication),
/// `archiver-core` with its own application, both in a plain `cargo test`.
///
/// # Panics
///
/// Always, until roadmap package M1.G writes its first form.
pub fn run_scale_session<A: StoreApplication>(definition: &'static AppDefinition, application: A, tuning: StoreTuning) -> ScaleSessionReport {
    unimplemented!(
        "run_scale_session has only its signature until roadmap package M1.G; asked for `{}` with {application:?} and {tuning:?}",
        definition.component,
    )
}
