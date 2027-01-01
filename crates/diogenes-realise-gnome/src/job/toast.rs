//! What a window says when a job ends: `GnomeJobToastPlan` (0033 section 5).

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_store::job::{JobEndStanding, JobId};
use diogenes_store::StoreView;

use super::folder::show_folder;
use super::report::GnomeJobReports;
use super::words::{has_things_in_place, standing_of};
use super::{GnomeJobWords, ShownJob};
use crate::window::GnomeSceneWindow;

/// The toasts of ends that have a row as well, while they are shown or wait to be.
///
/// Those of an end with nothing in it that needs attention are libadwaita's alone.
#[derive(Debug, Default)]
pub(super) struct GnomeJobToasts {
    with_a_row: Rc<RefCell<Vec<(JobId, GnomeToastOffers, adw::Toast)>>>,
}

/// What its button shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GnomeToastOffers {
    /// [`GnomeJobReports`]
    TheReport,
    TheFolder,
    Nothing,
}

impl GnomeJobToasts {
    /// Says it in `window`: `title` is `GnomeJobEndTold::InAToast`.
    pub(super) fn tell(&self, view: StoreView<'_>, (id, job): ShownJob<'_>, title: &str, words: GnomeJobWords, reports: &GnomeJobReports, window: &GnomeSceneWindow) {
        let Some(standing) = standing_of(job) else { return };
        // Not markup: it may quote an archive.
        let toast = adw::Toast::builder().title(title).use_markup(false).build();
        let (overlay, window) = (&window.toasts, window.widget.downgrade());
        let offers = match standing {
            JobEndStanding::NeedsAttention if view.job_account(id).is_some() => GnomeToastOffers::TheReport,
            JobEndStanding::NeedsAttention if !has_things_in_place(job) => GnomeToastOffers::Nothing,
            _ if job.destination.is_some() => GnomeToastOffers::TheFolder,
            _ => GnomeToastOffers::Nothing,
        };
        match (offers, job.destination.clone()) {
            (GnomeToastOffers::TheReport, _) => {
                toast.set_button_label(Some(&words.wording.with_mnemonic(&words.plan.job_presentation.row.details)));
                let reports = reports.clone();
                toast.connect_button_clicked(move |_| {
                    if let Some(window) = window.upgrade() {
                        reports.present(id, window.upcast_ref());
                    }
                });
            }
            (GnomeToastOffers::TheFolder, Some(folder)) => {
                toast.set_button_label(Some(&words.wording.with_mnemonic(&words.plan.job_presentation.toast.open_folder)));
                let toasts = overlay.downgrade();
                toast.connect_button_clicked(move |_| show_folder(&folder, words, window.upgrade().as_ref(), toasts.upgrade().as_ref()));
            }
            (GnomeToastOffers::TheFolder | GnomeToastOffers::Nothing, _) => {}
        }
        if standing == JobEndStanding::NeedsAttention {
            let with_a_row = Rc::downgrade(&self.with_a_row);
            toast.connect_dismissed(move |dismissed| {
                if let Some(with_a_row) = with_a_row.upgrade() {
                    let gone: Vec<_> = with_a_row.borrow_mut().extract_if(.., |(.., toast)| toast == dismissed).collect();
                    drop(gone);
                }
            });
            self.with_a_row.borrow_mut().push((id, offers, toast.clone()));
        }
        overlay.add_toast(toast);
    }

    /// Takes away those whose row somebody has put away meanwhile, and those that offer names which had to go.
    pub(super) fn take_back(&self, view: StoreView<'_>) {
        let is_over = |job: JobId, offers| {
            view.job(job).is_none_or(|job| job.put_away) || (offers == GnomeToastOffers::TheReport && view.job_account(job).is_none())
        };
        let over: Vec<_> = self.with_a_row.borrow().iter().filter(|(job, offers, _)| is_over(*job, *offers)).map(|(.., toast)| toast.clone()).collect();
        for toast in over {
            toast.dismiss();
        }
    }
}
