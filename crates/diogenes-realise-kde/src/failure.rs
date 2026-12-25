//! What a window says when its archive could not be read.
//!
//! **This is the one place where the realiser goes beyond the plan, and it is
//! provisional.** The plan says where the *job* that reads a document shows (0002 D6.3:
//! on KDE, at the bottom of the window), and has no noun for a document that could not
//! be shown. Without a word such a window looks like an empty archive. So until decision
//! 0020 gives the store a state for it and the plan a noun, the words with which the job
//! ended are where that job is planned to be seen, for as long as the document is open,
//! in the widget that KDE has for a lasting message.
//!
//! When there is that state, [`KdeListingFailure::show`] reads it instead of the jobs,
//! and its place and widget are the plan's.

use diogenes_kde_toolkit::{
    KdeColumnMethods, KdeMessageKind, KdeMessagePosition, KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods,
    new_message_widget, qt,
};
use diogenes_plan::kde::{KdeJobPlan, KdeJobSurface};
use diogenes_store::job::JobFailure;
use diogenes_store::{DocumentId, StoreJobEnding, StoreView};

/// The message at the bottom of a window, hidden while there is nothing to say.
#[derive(Debug)]
pub(crate) struct KdeListingFailure {
    message: KdeQtParented<qt::KMessageWidget>,
    jobs: &'static [KdeJobPlan],
}

impl KdeListingFailure {
    pub(crate) fn below(ui: KdeUiThread, column: &KdeQtParented<qt::QVBoxLayout>, jobs: &'static [KdeJobPlan]) -> Result<Self, KdeQtObjectGone> {
        let message = new_message_widget(ui, KdeMessageKind::Error, KdeMessagePosition::Footer);
        Ok(Self { message: column.add_row(ui, message, 0, KdeRowFill::FullWidth)?, jobs })
    }

    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        let latest = view.jobs().filter(|(_, job)| job.document.is_some() && job.document == document && self.is_planned_here(job.operation)).last();
        let failure = latest.and_then(|(_, job)| match &job.ending {
            Some(StoreJobEnding::Failed(failure)) => Some(failure),
            Some(StoreJobEnding::Completed { .. } | StoreJobEnding::Cancelled) | None => None,
        });
        if let Some(JobFailure { what, remedy, .. }) = failure {
            let text = remedy.iter().fold(what.clone(), |text, remedy| text + "\n" + remedy);
            self.message.set_message(ui, &text)?;
        }
        if self.message.is_wanted_visible(ui)? != failure.is_some() {
            self.message.set_visible(ui, failure.is_some())?;
        }
        Ok(())
    }

    fn is_planned_here(&self, operation: diogenes_ui_model::OperationId) -> bool {
        self.jobs.iter().any(|job| job.operation == operation && job.with_window.contains(&KdeJobSurface::WindowJobTracker))
    }
}
