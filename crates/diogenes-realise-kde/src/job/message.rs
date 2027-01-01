//! What a page says of the jobs of its document that have ended: `KdeJobEndMessagePlan`.

use std::cell::Cell;
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{
    KdeActionMethods, KdeColumnMethods, KdeMessagePosition, KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods, new_action_within,
    new_message_widget, qt,
};
use diogenes_plan::kde::{KdeJobEndMessagePlan, KdeLeftoverMessagePlan, KdeMessageType};
use diogenes_store::job::{JobAccountCounts, JobEndStanding, JobId, JobInPlace};
use diogenes_store::{DocumentId, Intent, StoreJobEnding, StoreView};

use super::ending::{in_place_in_words, in_sentences, in_the_locale};
use crate::failure::kind_of;
use crate::leftovers::{folder_by_name, show_folder_over};
use crate::shell::KdeShell;

/// One for a page: of the newest job that has something to tell, until somebody closes it, and then of the next.
#[derive(Debug)]
pub(crate) struct KdeJobEndMessage {
    shell: Weak<KdeShell>,
    message: KdeQtParented<qt::KMessageWidget>,
    details: KdeQtParented<qt::QAction>,
    open_folder: KdeQtParented<qt::QAction>,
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
        let KdeLeftoverMessagePlan { open_folder, open_folder_icon, .. } = &shell.plan.job_endings.leftover;
        let open_folder = new_action_within(ui, &message, &shell.wording.with_mnemonic(open_folder), &open_folder_icon.0, "")?;
        let (weak, asked) = (shell.weak(), Rc::clone(&about));
        open_folder.on_triggered(ui, move |ui| {
            let Some((shell, job)) = weak.upgrade().zip(asked.get()) else { return };
            let of_the_job = shell.store.with(|store| store.view().job(job).and_then(|job| Some((shell.window_of(job.document?)?, folder_by_name(job.destination.as_ref()?)?))));
            if let Some((window, folder)) = of_the_job {
                show_folder_over(ui, &folder, &window.widget.upcast());
            }
        })?;
        let (weak, closed) = (shell.weak(), Rc::clone(&about));
        message.let_it_be_closed(ui, move |_ui| {
            // What it was about is told no more. The turn that follows shows the next.
            if let Some((shell, job)) = weak.upgrade().zip(closed.take()) {
                shell.store.dispatch(Intent::EndedJobPutAway { job });
            }
        })?;
        Ok(Self { shell: shell.weak(), message, details, open_folder, about })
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
        let Some((job, tells)) = tells else { return self.message.set_visible(ui, false) };
        let endings = &shell.plan.job_endings;
        let (message_type, text, button) = match tells {
            KdeEndOnAPage::Done(account) => {
                (type_of(&endings.message, account), in_sentences(endings, shell.wording, account, in_the_locale(ui)), view.job_account(job).is_some().then_some(&self.details))
            }
            KdeEndOnAPage::LeftThings(in_place) => {
                let has_a_folder = view.job(job).and_then(|job| folder_by_name(job.destination.as_ref()?)).is_some();
                (endings.message.if_things_were_left, in_place_in_words(endings, shell.wording, in_place, in_the_locale(ui)).unwrap_or_default(), has_a_folder.then_some(&self.open_folder))
            }
        };
        self.message.set_message(ui, kind_of(message_type), None, &text)?;
        self.message.set_buttons(ui, button)?;
        self.message.set_visible(ui, true)?;
        self.message.announce(ui, &text)
    }

    /// While it tells something.
    pub(crate) fn shown(&self) -> Option<KdeQtParented<qt::KMessageWidget>> {
        self.about.get().is_some().then(|| self.message.clone())
    }
}

/// What a page tells of a job that has ended.
#[derive(Debug, Clone, Copy)]
enum KdeEndOnAPage {
    Done(JobAccountCounts),
    /// It was cancelled and had finished something, and nothing is unfinished (0070 section 4).
    LeftThings(JobInPlace),
}

/// What was as somebody chose is told until another job of the document begins (0033 section 5), and what needs attention until somebody closes it.
fn newest_to_tell(view: StoreView<'_>, document: DocumentId) -> Option<(JobId, KdeEndOnAPage)> {
    let of_the_document: Vec<_> = view.jobs().filter(|(_, job)| job.document == Some(document)).collect();
    let last = of_the_document.last().map(|(id, _)| *id);
    of_the_document.into_iter().filter(|(_, job)| !job.put_away).rev().find_map(|(id, job)| {
        let ending = job.ending.as_ref()?;
        let is_told = match ending.standing() {
            JobEndStanding::Plain => false,
            JobEndStanding::AsChosen => Some(id) == last,
            JobEndStanding::NeedsAttention => true,
        };
        let tells = match ending {
            StoreJobEnding::Completed { account, .. } => KdeEndOnAPage::Done(*account),
            StoreJobEnding::Cancelled { in_place, left_behind: None } => KdeEndOnAPage::LeftThings(*in_place),
            // A box says it, and what is finished as well.
            StoreJobEnding::Cancelled { left_behind: Some(_), .. } | StoreJobEnding::Failed(_) => return None,
        };
        is_told.then_some((id, tells))
    })
}

fn type_of(plan: &KdeJobEndMessagePlan, account: JobAccountCounts) -> KdeMessageType {
    match account {
        JobAccountCounts { left_out: 0, left_incomplete: 0, called_otherwise: 0, kept_as_chosen: _ } => plan.if_as_chosen,
        JobAccountCounts { left_out: 0, left_incomplete: 0, called_otherwise: _, kept_as_chosen: _ } => plan.if_only_names_differ,
        JobAccountCounts { .. } => plan.if_something_is_missing,
    }
}
