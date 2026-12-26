//! The rows of jobs, in a header bar's popover and in the window for jobs alike.

use std::cell::RefCell;

use diogenes_plan::gnome::GnomeJobRowPlan;
use diogenes_store::job::{JobAmount, JobControl, JobId, JobProgressSnapshot, JobState, JobTotal};
use diogenes_store::{Intent, StoreHandle, StoreJobState, StoreView};
use gtk::pango;
use gtk::prelude::*;

use super::words::GnomeJobStopping;
use super::{GnomeJobWords, ShownJob};

/// The space between and around rows. The plan says that there is a row and not what
/// room it has; these are the steps GNOME's own spacing goes in.
const ROW_SPACING: i32 = 12;
const LINE_SPACING: i32 = 6;
/// Where the words wrap, in characters.
const WRAP_AT: i32 = 40;
/// Beyond this many pixels the rows scroll, so that a hundred of them are not taller than the screen.
const TALLEST: i32 = 480;

/// A row for each of some jobs.
#[derive(Debug)]
pub(super) struct GnomeJobList {
    widget: gtk::ScrolledWindow,
    rows_box: gtk::Box,
    words: GnomeJobWords,
    store: StoreHandle,
    rows: RefCell<Vec<(JobId, GnomeJobRow)>>,
}

impl GnomeJobList {
    pub(super) fn new(words: GnomeJobWords, store: &StoreHandle) -> Self {
        let rows_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(ROW_SPACING)
            .margin_top(ROW_SPACING)
            .margin_bottom(ROW_SPACING)
            .margin_start(ROW_SPACING)
            .margin_end(ROW_SPACING)
            .build();
        let widget = gtk::ScrolledWindow::builder()
            .child(&rows_box)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(true)
            .max_content_height(TALLEST)
            .build();
        Self { widget, rows_box, words, store: store.clone(), rows: RefCell::default() }
    }

    pub(super) fn widget(&self) -> &gtk::ScrolledWindow {
        &self.widget
    }

    pub(super) fn has(&self, job: JobId) -> bool {
        self.rows.borrow().iter().any(|(known, _)| *known == job)
    }

    /// Compares what the store has with what is shown, as nothing announces a change in a job.
    /// `jobs` are oldest first.
    pub(super) fn show(&self, jobs: &[ShownJob<'_>], view: StoreView<'_>) {
        let mut rows = self.rows.take();
        rows.retain(|(id, row)| {
            let stays = jobs.iter().any(|(job, _)| job == id);
            if !stays {
                self.rows_box.remove(&row.widget);
            }
            stays
        });
        let mut before: Option<gtk::Box> = None;
        for (at, (id, job)) in jobs.iter().enumerate() {
            if rows.get(at).is_none_or(|(known, _)| known != id) {
                let row = GnomeJobRow::new(*id, &self.words.plan.job_presentation.row, self.words, &self.store);
                self.rows_box.insert_child_after(&row.widget, before.as_ref());
                rows.insert(at, (*id, row));
            }
            let row = &rows[at].1;
            row.show(job, view.is_waiting_for_an_answer(*id), self.words);
            row.answer.set_visible(view.has_questions_set_aside(*id));
            before = Some(row.widget.clone());
        }
        self.rows.replace(rows);
    }
}

/// One job.
#[derive(Debug)]
struct GnomeJobRow {
    widget: gtk::Box,
    /// What it is called; or, once it has ended, how.
    name: gtk::Label,
    progress: gtk::ProgressBar,
    /// How far it is; or what there is to tell of its end.
    line: gtk::Label,
    /// While a question of the job is set aside.
    answer: gtk::Button,
    cancel: gtk::Button,
}

impl GnomeJobRow {
    fn new(job: JobId, plan: &GnomeJobRowPlan, words: GnomeJobWords, store: &StoreHandle) -> Self {
        let line = || gtk::Label::builder().xalign(0.0).wrap(true).wrap_mode(pango::WrapMode::WordChar).max_width_chars(WRAP_AT).build();
        let (name, line, progress) = (line(), line(), gtk::ProgressBar::new());
        line.add_css_class("dim-label");
        line.add_css_class("numeric");

        let cancel_words = words.wording.plain(&plan.cancel);
        let cancel = gtk::Button::builder().icon_name(&*plan.cancel_icon.0).tooltip_text(&cancel_words).valign(gtk::Align::Center).css_classes(["circular"]).build();
        cancel.update_property(&[gtk::accessible::Property::Label(&cancel_words)]);
        let told = store.clone();
        cancel.connect_clicked(move |_| told.dispatch(Intent::JobControlRequested { job, control: JobControl::Cancel }));
        let answer = gtk::Button::builder().label(words.wording.with_mnemonic(&plan.answer)).use_underline(true).valign(gtk::Align::Center).visible(false).build();
        let told = store.clone();
        answer.connect_clicked(move |button| {
            if let Some(popover) = button.ancestor(gtk::Popover::static_type()).and_downcast::<gtk::Popover>() {
                popover.popdown();
            }
            told.dispatch(Intent::JobQuestionsBroughtBack { job });
        });

        let lines = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(LINE_SPACING).hexpand(true).build();
        lines.append(&name);
        lines.append(&progress);
        lines.append(&line);
        let widget = gtk::Box::new(gtk::Orientation::Horizontal, ROW_SPACING);
        widget.append(&lines);
        widget.append(&answer);
        widget.append(&cancel);
        Self { widget, name, progress, line, answer, cancel }
    }

    fn show(&self, job: &StoreJobState, is_waiting: bool, words: GnomeJobWords) {
        let ended = words.ended(job);
        self.progress.set_visible(ended.is_none());
        self.cancel.set_visible(ended.is_none());
        let (name, line) = match ended {
            Some(ended) => (ended.sentence, ended.more),
            None => (words.called(job), words.line(job, is_waiting)),
        };
        self.name.set_label(&name);
        self.line.set_visible(line.is_some());
        self.line.set_label(&line.unwrap_or_default());
        // With several rows, a person who hears "Cancel" has to hear of what.
        self.progress.update_property(&[gtk::accessible::Property::Label(&name)]);
        for button in [&self.answer, &self.cancel] {
            button.update_property(&[gtk::accessible::Property::Description(&name)]);
        }
        let stopping = GnomeJobWords::stopping(job);
        self.cancel.set_sensitive(stopping.is_none());

        let progress = job.progress.as_ref().filter(|_| stopping != Some(GnomeJobStopping::CleaningUp));
        match progress.and_then(shown_by_the_bar) {
            Some(fraction) => self.progress.set_fraction(fraction),
            // A bar that moves says that something is being done.
            None if matches!(job.state, JobState::Queued { .. }) => self.progress.set_fraction(0.0),
            None => self.progress.pulse(),
        }
    }
}

/// The folders, while they are all that is being done, as the line below the bar says; else the bytes, or
/// of empty files their number.
fn shown_by_the_bar(progress: &JobProgressSnapshot) -> Option<f64> {
    match progress.folders_being_made() {
        Some(folders) => fraction(folders),
        None => fraction(progress.bytes).or_else(|| fraction(progress.entries)),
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
