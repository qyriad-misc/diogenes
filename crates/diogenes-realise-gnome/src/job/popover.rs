//! Jobs in the header bar: the button, and the popover with a row for each (0002 D6.3).

use std::collections::BTreeSet;

use diogenes_plan::gnome::{GnomeJobSurface, GnomePlan};
use diogenes_store::job::JobId;
use diogenes_store::{DocumentId, DocumentListing, StoreHandle, StoreView};
use gtk::glib;
use gtk::prelude::*;

use super::row::GnomeJobList;
use super::{GnomeJobWords, ShownJob, is_without_a_document, waiting_jobs};
use crate::wording::GnomeWording;

/// The `GtkMenuButton` whose popover lists jobs.
///
/// Which jobs have a row, and how long, is what `GnomeHeaderControl::JobsButton` says of
/// every such button.
#[derive(Debug)]
pub(crate) struct GnomeJobsButton {
    button: gtk::MenuButton,
    list: GnomeJobList,
    words: GnomeJobWords,
}

impl GnomeJobsButton {
    pub(crate) fn new(button: gtk::MenuButton, plan: &'static GnomePlan, wording: GnomeWording, store: StoreHandle) -> Self {
        let words = GnomeJobWords { plan, wording };
        let list = GnomeJobList::new(words, &store);
        button.set_popover(Some(&gtk::Popover::builder().child(list.widget()).build()));
        button.set_visible(false);
        Self { button, list, words }
    }

    pub(crate) fn widget(&self) -> &gtk::MenuButton {
        &self.button
    }

    /// Opens the popover, if it has a row, once the window has been drawn. **Not earlier:** GTK waits for
    /// the compositor to place a popover, and that waits for the first picture of the window, so in one
    /// that has only just been presented both would wait for ever (`docs/research/gnome.md` §10).
    pub(crate) fn open(&self) {
        if self.button.is_visible() {
            // The callback comes at the beginning of a frame. What is idle comes when that is drawn.
            self.button.add_tick_callback(|button, _| {
                let button = button.clone();
                glib::idle_add_local_once(move || button.popup());
                glib::ControlFlow::Break
            });
        }
    }

    /// `untold`: ended with something to tell, when there was no window.
    pub(crate) fn show(&self, view: StoreView<'_>, document: Option<DocumentId>, untold: &BTreeSet<JobId>) {
        let told_by_page = match document.and_then(|document| view.listing(document)) {
            Some(DocumentListing::Failed { job, nothing_listed: true, .. }) => Some(job),
            _ => None,
        };
        let outlived: BTreeSet<JobId> = view.jobs_that_outlive_windows().filter(|(_, job)| is_without_a_document(view, job)).map(|(id, _)| id).collect();
        let shown: Vec<ShownJob<'_>> = view
            .jobs()
            .filter(|(id, job)| {
                let is_of_this_window = document.is_some() && job.document == document;
                match self.words.ended(job) {
                    None => is_of_this_window || outlived.contains(id),
                    Some(ended) => ended.more.is_some() && (is_of_this_window || untold.contains(id) || self.list.has(*id)),
                }
            })
            // Why it could not be read is not so any more, or is being found out again.
            .filter(|(id, _)| Some(*id) != told_by_page && !view.is_overtaken_listing(*id))
            .filter(|(_, job)| self.words.is_planned_with_window(job, GnomeJobSurface::JobsPopover))
            .collect();
        self.list.show(&shown, &waiting_jobs(view));
        // Hiding the button closes its popover.
        self.button.set_visible(!shown.is_empty());
    }
}
