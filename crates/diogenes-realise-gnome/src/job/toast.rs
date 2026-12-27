//! What a window says when a job ends: `GnomeJobToastPlan` (0033 section 5).

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_store::job::{JobEndStanding, JobId};
use diogenes_store::{StoreJobState, StoreView};

use super::folder::show_folder;
use super::report::GnomeJobReports;
use super::words::standing_of;
use super::GnomeJobWords;
use crate::window::GnomeSceneWindow;

/// The toasts that offer the report of a job, while they are shown or wait to be.
///
/// Those of an end with nothing in it that needs attention are libadwaita's alone.
#[derive(Debug, Default)]
pub(super) struct GnomeJobToasts {
    offering: Rc<RefCell<Vec<(JobId, adw::Toast)>>>,
}

impl GnomeJobToasts {
    /// Says it in `window`. Nothing if the job is not done: that has a row.
    pub(super) fn tell(&self, view: StoreView<'_>, id: JobId, job: &StoreJobState, words: GnomeJobWords, reports: &GnomeJobReports, window: &GnomeSceneWindow) {
        let (Some(title), Some(standing)) = (words.toast(job), standing_of(job)) else { return };
        // Not markup: it may quote an archive.
        let toast = adw::Toast::builder().title(title).use_markup(false).build();
        let (overlay, window) = (&window.toasts, window.widget.downgrade());
        match standing {
            JobEndStanding::Plain | JobEndStanding::AsChosen => {
                if let Some(folder) = job.destination.clone() {
                    toast.set_button_label(Some(&words.wording.with_mnemonic(&words.plan.job_presentation.toast.open_folder)));
                    let toasts = overlay.downgrade();
                    toast.connect_button_clicked(move |_| show_folder(&folder, words, window.upgrade().as_ref(), toasts.upgrade().as_ref()));
                }
            }
            JobEndStanding::NeedsAttention if view.job_account(id).is_some() => {
                toast.set_button_label(Some(&words.wording.with_mnemonic(&words.plan.job_presentation.row.details)));
                let reports = reports.clone();
                toast.connect_button_clicked(move |_| {
                    if let Some(window) = window.upgrade() {
                        reports.present(id, window.upcast_ref());
                    }
                });
                let offering = Rc::downgrade(&self.offering);
                toast.connect_dismissed(move |dismissed| {
                    if let Some(offering) = offering.upgrade() {
                        let gone: Vec<_> = offering.borrow_mut().extract_if(.., |(_, toast)| toast == dismissed).collect();
                        drop(gone);
                    }
                });
                self.offering.borrow_mut().push((id, toast.clone()));
            }
            JobEndStanding::NeedsAttention => {}
        }
        overlay.add_toast(toast);
    }

    /// Takes away those that offer what is not to be had any more: somebody has put the row away meanwhile, or the names had to go.
    pub(super) fn take_back(&self, view: StoreView<'_>) {
        let is_over = |job: JobId| view.job_account(job).is_none() || view.job(job).is_none_or(|job| job.put_away);
        let over: Vec<_> = self.offering.borrow().iter().filter(|(job, _)| is_over(*job)).map(|(_, toast)| toast.clone()).collect();
        for toast in over {
            toast.dismiss();
        }
    }
}
