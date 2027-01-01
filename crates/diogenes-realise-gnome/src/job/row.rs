//! The rows of jobs, in a header bar's popover and in the window for jobs alike, and those of what an earlier run has left behind.

use std::cell::RefCell;

use diogenes_plan::PlanLabel;
use diogenes_plan::gnome::GnomeJobRowPlan;
use diogenes_store::job::{JobAmount, JobControl, JobEndStanding, JobId, JobProgressSnapshot, JobTotal, JobWirePath};
use diogenes_store::{Intent, StoreHandle, StoreJobState, StoreLeftover, StoreLeftoverId, StoreLeftoverStanding, StoreView, legible_text};
use diogenes_ui_model::{JobCircumstance, JobCircumstances};
use gtk::pango;
use gtk::prelude::*;

use super::folder::show_folder;
use super::report::GnomeJobReports;
use super::words::{has_things_in_place, standing_of};
use super::{GnomeJobWords, ShownJob};

/// The space around rows and within them. The plan says that there is a row and not what
/// room it has; these are the steps GNOME's own spacing goes in.
const ROW_SPACING: i32 = 12;
const LINE_SPACING: i32 = 6;
/// Between one row and the next. More than the empty line within the words of a failure, or the next row's name would be read as one more
/// paragraph of them.
const BETWEEN_ROWS: i32 = 24;
/// Where the words wrap, in characters. With the round button beside them they fit on a screen of 360 pixels: a popover that has to be made
/// narrower than it wants to be does not become taller for it, and cuts off the last lines (GTK 4.24.1). At 34 it lost most of "Open Folder"
/// below a long path.
const WRAP_AT: i32 = 30;
/// Beyond this many pixels the rows scroll, so that a hundred of them are not taller than the screen.
const TALLEST: i32 = 480;

/// A row for each of some jobs, and below them one for each of some leftovers.
#[derive(Debug)]
pub(super) struct GnomeJobList {
    widget: gtk::ScrolledWindow,
    rows_box: gtk::Box,
    words: GnomeJobWords,
    store: StoreHandle,
    reports: GnomeJobReports,
    rows: RefCell<Vec<(JobId, GnomeJobRow)>>,
    leftovers: RefCell<Vec<(StoreLeftoverId, gtk::Box)>>,
}

impl GnomeJobList {
    pub(super) fn new(words: GnomeJobWords, store: &StoreHandle, reports: &GnomeJobReports) -> Self {
        let rows_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(BETWEEN_ROWS)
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
        Self { widget, rows_box, words, store: store.clone(), reports: reports.clone(), rows: RefCell::default(), leftovers: RefCell::default() }
    }

    pub(super) fn widget(&self) -> &gtk::ScrolledWindow {
        &self.widget
    }

    /// What has the rows in it, the oldest first.
    pub(super) fn rows_box(&self) -> &gtk::Box {
        &self.rows_box
    }

    pub(super) fn has(&self, job: JobId) -> bool {
        self.rows.borrow().iter().any(|(known, _)| *known == job)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.rows.borrow().is_empty() && self.leftovers.borrow().is_empty()
    }

    /// Compares what the store has with what is shown, as nothing announces a change in a job.
    /// `jobs` are oldest first.
    pub(super) fn show(&self, jobs: &[ShownJob<'_>], view: StoreView<'_>) {
        let mut rows = self.rows.take();
        let mut lost_the_keyboard = false;
        rows.retain(|(id, row)| {
            let stays = jobs.iter().any(|(job, _)| job == id);
            if !stays {
                lost_the_keyboard |= self.remove(&row.widget);
            }
            stays
        });
        let mut before: Option<gtk::Box> = None;
        for (at, (id, job)) in jobs.iter().enumerate() {
            if rows.get(at).is_none_or(|(known, _)| known != id) {
                let row = GnomeJobRow::new(*id, &self.words.plan.job_presentation.row, self.words, &self.store, &self.reports);
                self.rows_box.insert_child_after(&row.widget, before.as_ref());
                rows.insert(at, (*id, row));
            }
            let row = &rows[at].1;
            row.show(job, view.job_circumstances(*id).unwrap_or_default(), self.words);
            row.answer.set_visible(job.ending.is_none() && view.has_questions_set_aside(*id));
            row.details.set_visible(standing_of(job) == Some(JobEndStanding::NeedsAttention) && view.job_account(*id).is_some());
            before = Some(row.widget.clone());
        }
        self.rows.replace(rows);
        self.give_the_keyboard_back(lost_the_keyboard);
    }

    /// What an earlier run has left behind, which does not change while it is told.
    pub(super) fn show_leftovers(&self, leftovers: &[StoreLeftover]) {
        let mut rows = self.leftovers.take();
        let mut lost_the_keyboard = false;
        rows.retain(|(id, row)| {
            let stays = leftovers.iter().any(|leftover| leftover.id == *id);
            if !stays {
                lost_the_keyboard |= self.remove(row);
            }
            stays
        });
        for leftover in leftovers {
            if !rows.iter().any(|(id, _)| *id == leftover.id) {
                let row = leftover_row(leftover, self.words, &self.store);
                self.rows_box.append(&row);
                rows.push((leftover.id, row));
            }
        }
        self.leftovers.replace(rows);
        self.give_the_keyboard_back(lost_the_keyboard);
    }

    /// Whether the row had the keyboard.
    fn remove(&self, row: &gtk::Box) -> bool {
        let had_it = row.focus_child().is_some();
        self.rows_box.remove(row);
        had_it
    }

    /// Whoever closes one row with a key can close the next. If there is none, the place for rows goes, and whoever takes it away says who
    /// has the keyboard then.
    fn give_the_keyboard_back(&self, it_is_lost: bool) {
        if it_is_lost {
            self.rows_box.child_focus(gtk::DirectionType::TabForward);
        }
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
    /// Once it has ended and there are names of what was not done as asked.
    details: gtk::Button,
    /// Once it was cancelled, if something that it had finished is there.
    open_folder: gtk::Button,
    /// Once it has ended.
    close: gtk::Button,
}

impl GnomeJobRow {
    fn new(job: JobId, plan: &'static GnomeJobRowPlan, words: GnomeJobWords, store: &StoreHandle, reports: &GnomeJobReports) -> Self {
        let (name, line, progress) = (row_label(), row_label(), gtk::ProgressBar::new());
        line.add_css_class("dim-label");
        line.add_css_class("numeric");

        let cancel = round_button(&plan.cancel_icon.0, &words.wording.plain(&plan.cancel));
        let told = store.clone();
        cancel.connect_clicked(move |_| told.dispatch(Intent::JobControlRequested { job, control: JobControl::Cancel }));
        let answer = worded_button(&words.wording.with_mnemonic(&plan.answer));
        answer.set_visible(false);
        let told = store.clone();
        answer.connect_clicked(move |button| {
            close_popover_of(button);
            told.dispatch(Intent::JobQuestionsBroughtBack { job });
        });
        let details = worded_button(&words.wording.with_mnemonic(&plan.details));
        details.set_visible(false);
        let reports = reports.clone();
        details.connect_clicked(move |button| {
            // It would keep the keyboard from the report, and lie over it.
            close_popover_of(button);
            if let Some(window) = button.root().and_downcast::<gtk::Window>() {
                reports.present(job, &window);
            }
        });
        let told = store.clone();
        let open_folder = folder_button(&words.plan.job_presentation.toast.open_folder, words, move || told.with(|store| store.view().job(job)?.destination.clone()));
        open_folder.set_visible(false);
        let close = round_button(&plan.close_icon.0, &words.wording.plain(&plan.close));
        close.set_visible(false);
        let told = store.clone();
        close.connect_clicked(move |_| told.dispatch(Intent::EndedJobPutAway { job }));

        let widget = row_of(&[name.upcast_ref(), progress.upcast_ref(), line.upcast_ref(), answer.upcast_ref(), details.upcast_ref(), open_folder.upcast_ref()], &[&cancel, &close]);
        Self { widget, name, progress, line, answer, cancel, details, open_folder, close }
    }

    /// `now`: what is true of it, while it has not ended.
    fn show(&self, job: &StoreJobState, now: JobCircumstances, words: GnomeJobWords) {
        let ended = words.ended(job);
        // The button that a person was about to press is another one from now on, and has the keyboard if that one had it.
        let had_the_keyboard = ended.is_some() && self.close.get_visible() != ended.is_some() && [&self.cancel, &self.answer].iter().any(|button| button.has_focus());
        self.progress.set_visible(ended.is_none());
        self.close.set_visible(ended.is_some());
        if had_the_keyboard {
            self.close.grab_focus();
        }
        self.cancel.set_visible(ended.is_none());
        self.open_folder.set_visible(has_things_in_place(job) && job.destination.is_some());
        let (name, line) = match ended {
            Some(ended) => (ended.sentence, ended.more),
            None => (words.called(job), words.line(job, now)),
        };
        self.name.set_label(&name);
        self.line.set_visible(line.is_some());
        self.line.set_label(&line.unwrap_or_default());
        // With several rows, a person who hears "Cancel" has to hear of what.
        self.progress.update_property(&[gtk::accessible::Property::Label(&name)]);
        for button in [&self.answer, &self.cancel, &self.details, &self.open_folder, &self.close] {
            button.update_property(&[gtk::accessible::Property::Description(&name)]);
        }
        let is_cleaning_up = now.holds(JobCircumstance::CleaningUp);
        self.cancel.set_sensitive(!is_cleaning_up && !now.holds(JobCircumstance::ToldToStop));

        let progress = job.progress.as_ref().filter(|_| !is_cleaning_up);
        match progress.and_then(shown_by_the_bar) {
            Some(fraction) => self.progress.set_fraction(fraction),
            // A bar that moves says that something is being done.
            None if now.holds(JobCircumstance::Queued) => self.progress.set_fraction(0.0),
            None => self.progress.pulse(),
        }
    }
}

fn row_label() -> gtk::Label {
    gtk::Label::builder().xalign(0.0).wrap(true).wrap_mode(pango::WrapMode::WordChar).max_width_chars(WRAP_AT).build()
}

fn round_button(icon: &str, words: &str) -> gtk::Button {
    let button = gtk::Button::builder().icon_name(icon).tooltip_text(words).valign(gtk::Align::Center).css_classes(["circular"]).build();
    button.update_property(&[gtk::accessible::Property::Label(words)]);
    button
}

/// Below the text, so that it takes no room from that.
fn worded_button(words: &str) -> gtk::Button {
    gtk::Button::builder().label(words).use_underline(true).halign(gtk::Align::Start).build()
}

/// "Open Folder", of the folder that there is when it is pressed.
fn folder_button(label: &PlanLabel, words: GnomeJobWords, folder: impl Fn() -> Option<JobWirePath> + 'static) -> gtk::Button {
    let open = worded_button(&words.wording.with_mnemonic(label));
    open.connect_clicked(move |button| {
        let Some(folder) = folder() else { return };
        let window = button.root().and_downcast::<gtk::Window>();
        // If the folder cannot be shown, the window says so where the popover would lie over it.
        let toasts = button.ancestor(adw::ToastOverlay::static_type()).and_downcast::<adw::ToastOverlay>();
        close_popover_of(button);
        show_folder(&folder, words, window.as_ref(), toasts.as_ref());
    });
    open
}

/// The round buttons are at the end, and one of them shows.
fn row_of(lines: &[&gtk::Widget], buttons: &[&gtk::Button]) -> gtk::Box {
    let lines_box = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(LINE_SPACING).hexpand(true).build();
    lines.iter().for_each(|line| lines_box.append(*line));
    let row = gtk::Box::new(gtk::Orientation::Horizontal, ROW_SPACING);
    row.append(&lines_box);
    buttons.iter().for_each(|button| row.append(*button));
    row
}

fn close_popover_of(button: &gtk::Button) {
    if let Some(popover) = button.ancestor(gtk::Popover::static_type()).and_downcast::<gtk::Popover>() {
        popover.popdown();
    }
}

/// `GnomeLeftoverRowPlan`.
fn leftover_row(leftover: &StoreLeftover, words: GnomeJobWords, store: &StoreHandle) -> gtk::Box {
    let (plan, row) = (&words.plan.job_presentation.leftover, &words.plan.job_presentation.row);
    let heading = words.wording.plain(&plan.heading);
    let becomes = words.wording.message(match leftover.standing {
        StoreLeftoverStanding::WillTryAgain => &plan.will_try_again,
        StoreLeftoverStanding::FolderNotThere => &plan.folder_not_there,
        StoreLeftoverStanding::GivenUp => &plan.given_up,
    });
    let places = leftover.places.iter().map(|place| legible_text(&place.os.to_string_lossy()).into_owned());
    let (name, line) = (row_label(), row_label());
    name.set_label(&heading);
    line.set_label(&places.chain([becomes]).collect::<Vec<_>>().join("\n"));
    line.add_css_class("dim-label");

    let folder = leftover.folder_to_show.clone();
    let has_one = folder.is_some();
    let open = folder_button(&plan.open_folder, words, move || folder.clone());
    open.set_visible(has_one);
    let close = round_button(&row.close_icon.0, &words.wording.plain(&row.close));
    let (told, id) = (store.clone(), leftover.id);
    close.connect_clicked(move |_| told.dispatch(Intent::LeftoverPutAway { leftover: id }));
    for button in [&open, &close] {
        button.update_property(&[gtk::accessible::Property::Description(&heading)]);
    }
    row_of(&[name.upcast_ref(), line.upcast_ref(), open.upcast_ref()], &[&close])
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

    #[gtk::test]
    fn two_rows_are_further_from_each_other_than_two_paragraphs_of_one() {
        let height = |text: &str| {
            let line = row_label();
            line.set_label(text);
            line.measure(gtk::Orientation::Vertical, -1).1
        };
        let empty_line = height("It failed.\n\nTry again.") - height("It failed.\nTry again.");
        assert!(empty_line > 0 && BETWEEN_ROWS > empty_line, "{BETWEEN_ROWS} pixels between rows, and {empty_line} between paragraphs");
    }

    /// On a screen of 360 pixels: what the popover, the space around the rows and the round button leave of it, as seen in the app (GTK 4.24.1).
    /// A popover whose rows want more is made as narrow as that and not taller, and the lines that this makes are cut off at its end.
    #[gtk::test]
    fn the_words_of_a_row_have_the_room_they_want_on_a_narrow_screen() {
        const LEFT_FOR_WORDS: i32 = 274;
        let line = row_label();
        for text in [
            "/run/media/somebody/Backup/Photographs of the summer/.diogenes-staging-00000000000000000000000000000003\nThe app will try again when it next starts",
            &"0".repeat(200),
            &"Moderately long words, one after another. ".repeat(5),
        ] {
            line.set_label(text);
            let (_, wanted, ..) = line.measure(gtk::Orientation::Horizontal, -1);
            assert!(wanted <= LEFT_FOR_WORDS, "it wants {wanted} pixels for {text}");
        }
    }
}
