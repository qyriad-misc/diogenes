//! What a page says of the jobs of its document that have ended: `KdeJobEndMessagePlan`.

use std::cell::Cell;
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{
    KdeActionMethods, KdeColumnMethods, KdeMessagePosition, KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods, new_action_within,
    new_message_widget, qt,
};
use diogenes_plan::kde::{KdeJobEndMessagePlan, KdeMessageType};
use diogenes_store::job::{JobAccountCounts, JobEndStanding, JobId};
use diogenes_store::{DocumentId, Intent, StoreJobEnding, StoreView};

use super::ending::{in_sentences, in_the_locale};
use crate::failure::kind_of;
use crate::shell::KdeShell;

/// One for a page: of the newest job that has something to tell, until somebody closes it, and then of the next.
#[derive(Debug)]
pub(crate) struct KdeJobEndMessage {
    shell: Weak<KdeShell>,
    message: KdeQtParented<qt::KMessageWidget>,
    details: KdeQtParented<qt::QAction>,
    /// Whose end it tells now.
    about: Rc<Cell<Option<JobId>>>,
}

impl KdeJobEndMessage {
    /// The next row of `column`.
    pub(crate) fn new(ui: KdeUiThread, shell: &KdeShell, column: &KdeQtParented<qt::QVBoxLayout>) -> Result<Self, KdeQtObjectGone> {
        let message = column.add_row(ui, new_message_widget(ui, KdeMessagePosition::Header), 0, KdeRowFill::FullWidth)?;
        let KdeJobEndMessagePlan { details, details_icon, .. } = &shell.plan.job_endings.message;
        let details = new_action_within(ui, &message, &shell.wording.with_mnemonic(details), &details_icon.0, "")?;
        let about = Rc::new(Cell::new(None));
        let (weak, asked) = (shell.weak(), Rc::clone(&about));
        details.on_triggered(ui, move |ui| {
            if let Some((shell, job)) = weak.upgrade().zip(asked.get()) {
                shell.open_report(ui, job);
            }
        })?;
        let (weak, closed) = (shell.weak(), Rc::clone(&about));
        message.let_it_be_closed(ui, move |_ui| {
            // What it was about is told no more. The turn that follows shows the next.
            if let Some((shell, job)) = weak.upgrade().zip(closed.take()) {
                shell.store.dispatch(Intent::EndedJobPutAway { job });
            }
        })?;
        Ok(Self { shell: shell.weak(), message, details, about })
    }

    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        let Some(shell) = self.shell.upgrade() else { return Ok(()) };
        // What somebody is just closing is still that job's. The turn after that is over comes here again.
        if self.message.is_being_closed(ui)? {
            return Ok(());
        }
        let tells = document.and_then(|document| newest_to_tell(view, document));
        if self.about.replace(tells.map(|(job, _)| job)) == tells.map(|(job, _)| job) {
            return Ok(());
        }
        let Some((job, account)) = tells else { return self.message.set_visible(ui, false) };
        let endings = &shell.plan.job_endings;
        let text = in_sentences(endings, shell.wording, account, in_the_locale(ui));
        self.message.set_message(ui, kind_of(type_of(&endings.message, account)), None, &text)?;
        self.message.set_buttons(ui, view.job_account(job).is_some().then_some(&self.details))?;
        self.message.set_visible(ui, true)?;
        self.message.announce(ui, &text)
    }

    /// While it tells something.
    pub(crate) fn shown(&self) -> Option<KdeQtParented<qt::KMessageWidget>> {
        self.about.get().is_some().then(|| self.message.clone())
    }
}

/// What was as somebody chose is told until another job of the document begins (0033 section 5).
fn newest_to_tell(view: StoreView<'_>, document: DocumentId) -> Option<(JobId, JobAccountCounts)> {
    let of_the_document: Vec<_> = view.jobs().filter(|(_, job)| job.document == Some(document)).collect();
    let last = of_the_document.last().map(|(id, _)| *id);
    of_the_document.into_iter().rev().find_map(|(id, job)| match &job.ending {
        Some(StoreJobEnding::Completed { account, .. }) if !job.put_away => {
            let is_told = match account.standing() {
                JobEndStanding::Plain => false,
                JobEndStanding::AsChosen => Some(id) == last,
                JobEndStanding::NeedsAttention => true,
            };
            is_told.then_some((id, *account))
        }
        _ => None,
    })
}

fn type_of(plan: &KdeJobEndMessagePlan, account: JobAccountCounts) -> KdeMessageType {
    match account {
        JobAccountCounts { left_out: 0, left_incomplete: 0, called_otherwise: 0, kept_as_chosen: _ } => plan.if_as_chosen,
        JobAccountCounts { left_out: 0, left_incomplete: 0, called_otherwise: _, kept_as_chosen: _ } => plan.if_only_names_differ,
        JobAccountCounts { .. } => plan.if_something_is_missing,
    }
}
