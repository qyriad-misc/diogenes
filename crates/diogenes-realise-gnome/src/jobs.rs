//! Jobs in the header bar: the button, and the popover with a row for each (0002 D6.3).

use std::cell::RefCell;

use diogenes_plan::gnome::{GnomeJobSurface, GnomePlan};
use diogenes_store::job::{JobAmount, JobFailure, JobId, JobTotal};
use diogenes_store::{DocumentId, DocumentListing, StoreJobEnding, StoreJobState, StoreView, legible_text};
use gtk::pango;
use gtk::prelude::*;

use crate::wording::{GnomeWording, warn_not_written};

/// The space between and around rows. The plan says that there is a row and not what
/// room it has; these are the steps GNOME's own spacing goes in.
const ROW_SPACING: i32 = 12;
const LINE_SPACING: i32 = 6;
/// Where the words of a failure wrap, in characters.
const WRAP_AT: i32 = 40;

/// The `GtkMenuButton` whose popover lists the jobs of a window's document.
///
/// Which jobs have a row, and how long, is what `GnomeHeaderControl::JobsButton` says of
/// every such button.
#[derive(Debug)]
pub(crate) struct GnomeJobsButton {
    button: gtk::MenuButton,
    list: gtk::Box,
    plan: &'static GnomePlan,
    wording: GnomeWording,
    rows: RefCell<Vec<(JobId, GnomeJobRow)>>,
}

impl GnomeJobsButton {
    pub(crate) fn new(button: gtk::MenuButton, plan: &'static GnomePlan, wording: GnomeWording) -> Self {
        let list = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(ROW_SPACING)
            .margin_top(ROW_SPACING)
            .margin_bottom(ROW_SPACING)
            .margin_start(ROW_SPACING)
            .margin_end(ROW_SPACING)
            .build();
        button.set_popover(Some(&gtk::Popover::builder().child(&list).build()));
        button.set_visible(false);
        Self { button, list, plan, wording, rows: RefCell::default() }
    }

    pub(crate) fn widget(&self) -> &gtk::MenuButton {
        &self.button
    }

    /// Compares what the store has with what is shown, as nothing announces a change in a job.
    pub(crate) fn show(&self, view: StoreView<'_>, document: Option<DocumentId>) {
        let told_by_page = match document.and_then(|document| view.listing(document)) {
            Some(DocumentListing::Failed { job, nothing_listed: true, .. }) => Some(job),
            _ => None,
        };
        let shown: Vec<_> = view
            .jobs()
            .filter(|(id, job)| document.is_some() && job.document == document && is_shown(job) && Some(*id) != told_by_page)
            // Why it could not be read is not so any more, or is being found out again.
            .filter(|(id, _)| !view.is_overtaken_listing(*id))
            .filter(|(_, job)| self.is_planned_here(job))
            .collect();

        let mut rows = self.rows.borrow_mut();
        rows.retain(|(id, row)| {
            let stays = shown.iter().any(|(job, _)| job == id);
            if !stays {
                self.list.remove(&row.widget);
            }
            stays
        });
        for (id, job) in shown {
            if !rows.iter().any(|(known, _)| *known == id) {
                let row = GnomeJobRow::new();
                self.list.append(&row.widget);
                rows.push((id, row));
            }
            if let Some((_, row)) = rows.iter().find(|(known, _)| *known == id) {
                row.show(job, &self.activity(job));
            }
        }

        let any = !rows.is_empty();
        // Released first: hiding a button closes its popover, and GTK tells whoever listens.
        drop(rows);
        self.button.set_visible(any);
    }

    fn is_planned_here(&self, job: &StoreJobState) -> bool {
        let Some(planned) = self.plan.jobs.iter().find(|planned| planned.operation == job.operation) else { return false };
        planned.with_window.contains(&GnomeJobSurface::JobsPopover)
    }

    fn activity(&self, job: &StoreJobState) -> String {
        self.plan.jobs.iter().find(|planned| planned.operation == job.operation).map(|planned| self.wording.plain(&planned.activity)).unwrap_or_default()
    }
}

/// Says once, at the start, which of the plan's places for jobs there are none of.
pub(crate) fn warn_of_surfaces_not_written(plan: &GnomePlan) {
    for job in &*plan.jobs {
        if job.with_window.contains(&GnomeJobSurface::HeaderBarProgress) {
            warn_not_written(format_args!("a progress bar in the header bar for `{}`", job.operation.0));
        }
    }
}

fn is_shown(job: &StoreJobState) -> bool {
    matches!(job.ending, None | Some(StoreJobEnding::Failed(_)))
}

/// One job.
#[derive(Debug)]
struct GnomeJobRow {
    widget: gtk::Box,
    /// What it is doing; or, once it has failed, what happened.
    what: gtk::Label,
    /// What can be done about that.
    remedy: gtk::Label,
    progress: gtk::ProgressBar,
}

impl GnomeJobRow {
    fn new() -> Self {
        let line = || gtk::Label::builder().xalign(0.0).wrap(true).wrap_mode(pango::WrapMode::WordChar).max_width_chars(WRAP_AT).build();
        let row = Self {
            widget: gtk::Box::new(gtk::Orientation::Vertical, LINE_SPACING),
            what: line(),
            remedy: line(),
            progress: gtk::ProgressBar::new(),
        };
        row.remedy.add_css_class("dim-label");
        row.widget.append(&row.what);
        row.widget.append(&row.progress);
        row.widget.append(&row.remedy);
        row
    }

    fn show(&self, job: &StoreJobState, activity: &str) {
        let failure = match &job.ending {
            Some(StoreJobEnding::Failed(failure)) => Some(failure),
            Some(StoreJobEnding::Completed { .. } | StoreJobEnding::Cancelled { .. }) | None => None,
        };
        self.what.set_label(&legible_text(failure.map_or(activity, |JobFailure { what, .. }| what)));
        self.progress.set_visible(failure.is_none());

        let remedy = failure.and_then(|failure| failure.remedy.as_deref());
        self.remedy.set_visible(remedy.is_some());
        self.remedy.set_label(&legible_text(remedy.unwrap_or_default()));

        match job.progress.as_ref().and_then(|progress| fraction(progress.bytes).or_else(|| fraction(progress.entries))) {
            Some(fraction) => self.progress.set_fraction(fraction),
            None => self.progress.pulse(),
        }
    }
}

/// `None` for a total that is not known or still grows: a bar must not go backwards.
fn fraction(amount: JobAmount) -> Option<f64> {
    match amount.total {
        #[expect(clippy::cast_precision_loss, reason = "a bar has a few hundred pixels")]
        JobTotal::Known(total) if total > 0 => Some((amount.done as f64 / total as f64).min(1.0)),
        JobTotal::Known(_) | JobTotal::AtLeast(_) | JobTotal::Unknown => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_shows_a_share_only_of_a_total_that_will_not_move() {
        let of = |done, total| fraction(JobAmount { done, total });
        assert_eq!(of(1, JobTotal::Known(4)), Some(0.25));
        assert_eq!(of(9, JobTotal::Known(4)), Some(1.0));
        assert_eq!(of(0, JobTotal::Known(0)), None);
        assert_eq!(of(1, JobTotal::AtLeast(4)), None);
        assert_eq!(of(1, JobTotal::Unknown), None);
    }
}
