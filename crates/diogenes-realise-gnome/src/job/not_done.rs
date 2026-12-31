//! What a window says of a job that has failed, or that was cancelled and left something behind: `GnomeJobNotDonePlan` (0058).
//!
//! The row says the same, and stays. So an alert that is closed unread, or an end that is dropped because its window has closed, takes nothing away that
//! the row has.

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use diogenes_store::job::JobId;
use diogenes_store::StoreJobEnding;
use diogenes_ui_model::OperationId;
use gtk::glib;

use super::{GnomeJobWords, ShownJob, notification};
use crate::prompt::alert::unanswerable_at_first;
use crate::refusal::{CLOSE, GnomeNotDone, GnomeRefusalWords};
use crate::search::go_on_typing;
use crate::wording::name_of;

/// The end of a job that is to be told in an alert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GnomeJobNotDone {
    job: JobId,
    operation: OperationId,
    /// Of what it worked on, if that has one to show.
    name: Option<String>,
    has_failed: bool,
    heading: String,
    body: String,
    /// A notification says it too, until it has been read here.
    is_notified: bool,
}

impl GnomeJobNotDone {
    /// `heading` and `body` are those of `GnomeJobEndTold::InAnAlert`.
    pub(super) fn of((id, job): ShownJob<'_>, heading: String, body: String, is_notified: bool) -> Self {
        let has_failed = matches!(job.ending, Some(StoreJobEnding::Failed(_)));
        Self { job: id, operation: job.operation, name: name_of(&job.archive), has_failed, heading, body, is_notified }
    }
}

/// The alerts that are shown and the ends that wait, by window.
///
/// As in the shell, no cell is borrowed while GTK is called.
#[derive(Debug)]
pub(crate) struct GnomeJobsNotDone {
    app: adw::Application,
    words: GnomeJobWords,
    windows: Rc<RefCell<Vec<GnomeNotDoneIn>>>,
    show_again: OnceCell<GnomeShowAgain>,
}

/// Has [`GnomeJobsNotDone::show`] called.
#[derive(Clone)]
struct GnomeShowAgain(Rc<dyn Fn()>);

impl std::fmt::Debug for GnomeShowAgain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("GnomeShowAgain")
    }
}

/// What is told in one window.
#[derive(Debug)]
struct GnomeNotDoneIn {
    window: adw::ApplicationWindow,
    /// In the order in which they came.
    waiting: Vec<GnomeJobNotDone>,
    shown: Option<GnomeShownNotDone>,
    /// Hears when there is no dialog in the window any more.
    dialogs: Option<glib::SignalHandlerId>,
}

#[derive(Debug)]
struct GnomeShownNotDone {
    dialog: adw::AlertDialog,
    /// The jobs whose notifications say the same.
    notified: Vec<JobId>,
}

impl Drop for GnomeNotDoneIn {
    fn drop(&mut self) {
        if let Some(dialogs) = self.dialogs.take() {
            self.window.disconnect(dialogs);
        }
    }
}

impl GnomeJobsNotDone {
    pub(super) fn new(app: &adw::Application, words: GnomeJobWords) -> Self {
        Self { app: app.clone(), words, windows: Rc::default(), show_again: OnceCell::new() }
    }

    /// Once, as the application starts up. `show_again` has [`show`](Self::show) called: the last dialog over a window has closed.
    pub(crate) fn begin(&self, show_again: impl Fn() + 'static) {
        self.show_again.set(GnomeShowAgain(Rc::new(show_again))).expect("GApplication starts up once");
    }

    /// It is told in `window` as soon as there is nothing else to be read in that, which [`show`](Self::show) sees to.
    pub(super) fn tell(&self, window: &adw::ApplicationWindow, end: GnomeJobNotDone) {
        if let Some(known) = self.windows.borrow_mut().iter_mut().find(|known| known.window == *window) {
            known.waiting.push(end);
            return;
        }
        let show_again = self.show_again.get().cloned();
        let dialogs = window.connect_visible_dialog_notify(move |window| {
            if let Some(GnomeShowAgain(show_again)) = show_again.clone()
                && window.visible_dialog().is_none()
            {
                // libadwaita is still closing the one before, and has not given the keyboard back.
                glib::idle_add_local_once(move || show_again());
            }
        });
        self.windows.borrow_mut().push(GnomeNotDoneIn { window: window.clone(), waiting: vec![end], shown: None, dialogs: Some(dialogs) });
    }

    /// Shows what waits, over each window that has no dialog and in which nothing is asked. It does not present the window.
    pub(crate) fn show(&self, is_asking_in: impl Fn(&adw::ApplicationWindow) -> bool) {
        let waits_in: Vec<_> = self.windows.borrow().iter().filter(|known| !known.waiting.is_empty()).map(|known| known.window.clone()).collect();
        for window in waits_in {
            if window.visible_dialog().is_some() || is_asking_in(&window) {
                continue;
            }
            let together = self.windows.borrow_mut().iter_mut().find(|known| known.window == window).and_then(|known| told_together(&mut known.waiting));
            if let Some(together) = together {
                self.present(&window, &together);
            }
        }
    }

    fn present(&self, window: &adw::ApplicationWindow, together: &[GnomeJobNotDone]) {
        let (heading, body) = in_words(self.words, together);
        // Neither text is markup, which is the default and is relied on: both may quote an archive.
        let dialog = adw::AlertDialog::new(Some(&heading), Some(&body));
        // It is no default response: libadwaita would have nobody press it by Return, but would paint it as if.
        dialog.add_response(CLOSE, &self.words.wording.with_mnemonic(&self.words.plan.refusals.close));
        dialog.set_close_response(CLOSE);
        let lasts = Duration::from_millis(self.words.plan.job_presentation.not_done.unanswerable_for_ms.into());
        unanswerable_at_first(&dialog, vec![CLOSE.to_owned()], lasts, |dialog, is_usable| dialog.set_can_close(is_usable));

        let (app, windows, over) = (self.app.clone(), Rc::downgrade(&self.windows), window.downgrade());
        dialog.connect_closed(move |dialog| {
            let is_it = |known: &mut GnomeNotDoneIn| known.shown.take_if(|shown| shown.dialog == *dialog);
            let read = windows.upgrade().and_then(|windows| windows.borrow_mut().iter_mut().find_map(is_it));
            if let Some(read) = read {
                read.withdraw_notifications(&app);
            }
            // By now libadwaita has given the keyboard back.
            if let Some(over) = over.upgrade() {
                go_on_typing(&over);
            }
        });
        let notified = together.iter().filter(|end| end.is_notified).map(|end| end.job).collect();
        if let Some(known) = self.windows.borrow_mut().iter_mut().find(|known| known.window == *window) {
            known.shown = Some(GnomeShownNotDone { dialog: dialog.clone(), notified });
        }
        dialog.present(Some(window));
    }

    /// `window` is about to go, with its alert, and with what waits for it. The rows of those go with it too.
    pub(crate) fn leave(&self, window: &adw::ApplicationWindow) {
        let gone: Vec<_> = self.windows.borrow_mut().extract_if(.., |known| known.window == *window).collect();
        for shown in gone.into_iter().filter_map(|mut gone| gone.shown.take()) {
            shown.withdraw_notifications(&self.app);
        }
    }

    /// Every window closes, and nobody is to be kept waiting for one of these.
    pub(crate) fn close_all(&self) {
        let shown: Vec<_> = {
            let mut windows = self.windows.borrow_mut();
            windows.iter_mut().for_each(|known| known.waiting.clear());
            windows.iter().filter_map(|known| known.shown.as_ref()).map(|shown| shown.dialog.clone()).collect()
        };
        for dialog in shown {
            dialog.force_close();
        }
    }
}

impl GnomeShownNotDone {
    fn withdraw_notifications(&self, app: &adw::Application) {
        for job in &self.notified {
            notification::withdraw_ended(app, *job);
        }
    }
}

/// Takes what the next alert tells: the first that waits, and if that has failed all others that have failed in doing the same (0058 section 3.4).
fn told_together(waiting: &mut Vec<GnomeJobNotDone>) -> Option<Vec<GnomeJobNotDone>> {
    if waiting.is_empty() {
        return None;
    }
    let first = waiting.remove(0);
    let is_told_with_it = |other: &mut GnomeJobNotDone| first.has_failed && other.has_failed && other.operation == first.operation;
    let others: Vec<_> = waiting.extract_if(.., is_told_with_it).collect();
    Some(std::iter::once(first).chain(others).collect())
}

/// The heading and the body. Equal ones count once; there is at least one.
fn in_words(words: GnomeJobWords, together: &[GnomeJobNotDone]) -> (String, String) {
    let mut different: Vec<&GnomeJobNotDone> = Vec::with_capacity(together.len());
    for end in together {
        if !different.iter().any(|other| (&other.heading, &other.body) == (&end.heading, &end.body)) {
            different.push(end);
        }
    }
    if let [only] = different[..] {
        return (only.heading.clone(), only.body.clone());
    }
    let not_done: Vec<_> = different.into_iter().map(|end| GnomeNotDone { operation: Some(end.operation), name: end.name.clone(), message: end.body.clone() }).collect();
    let GnomeRefusalWords { heading, body } = GnomeRefusalWords::of_what_was_not_done(words.plan, words.wording, &not_done, None);
    (heading, body)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::time::Instant;

    use diogenes_plan::gnome::GnomePlan;

    use super::*;
    use crate::prompt::job::tests::{press, run_for};
    use crate::toy_plans;
    use crate::wording::GnomeWording;

    const PLAN: &GnomePlan = &toy_plans::written::GNOME_PLAN;
    const GUARD: Duration = Duration::from_millis(PLAN.job_presentation.not_done.unanswerable_for_ms as u64);
    const WORDING: GnomeWording = GnomeWording { phrases: &[], messages: &[] };

    /// The end of a job that does what the plan has in this place.
    fn end(job: u128, operation: usize, name: &str, why: &str) -> GnomeJobNotDone {
        let planned = &PLAN.jobs[operation];
        let heading = format!("Failed to {} “{name}”", WORDING.plain(&planned.act));
        GnomeJobNotDone { job: JobId(job), operation: planned.operation, name: Some(name.to_owned()), has_failed: true, heading, body: why.to_owned(), is_notified: false }
    }

    fn cancelled(job: u128, name: &str) -> GnomeJobNotDone {
        GnomeJobNotDone { has_failed: false, heading: format!("Cancelled “{name}”"), ..end(job, 0, name, "One file was left.") }
    }

    fn jobs(told: Option<Vec<GnomeJobNotDone>>) -> Vec<u128> {
        told.into_iter().flatten().map(|end| end.job.0).collect()
    }

    #[test]
    fn failures_of_one_operation_are_told_together_and_everything_else_by_itself() {
        let mut waiting = vec![end(1, 0, "a.zip", "x"), cancelled(2, "b.zip"), end(3, 1, "c.zip", "x"), end(4, 0, "d.zip", "x"), cancelled(5, "e.zip")];
        let told: Vec<_> = (0..5).map(|_| jobs(told_together(&mut waiting))).collect();
        assert_eq!(told, [vec![1, 4], vec![2], vec![3], vec![5], vec![]]);
    }

    #[test]
    fn several_have_the_words_of_refusals_and_equal_ones_count_once() {
        let words = GnomeJobWords { plan: PLAN, wording: WORDING };
        let act = WORDING.plain(&PLAN.jobs[0].act);
        let of = |names: &[&str]| in_words(words, &names.iter().zip(1..).map(|(name, job)| end(job, 0, name, "It has gone.")).collect::<Vec<_>>());
        assert_eq!(of(&["a.zip"]), (format!("Failed to {act} “a.zip”"), "It has gone.".to_owned()));
        assert_eq!(of(&["a.zip", "a.zip"]), of(&["a.zip"]));
        let line = |name: &str| format!("“{name}”: It has gone.");
        assert_eq!(of(&["a.zip", "b.zip", "a.zip", "c.zip"]), (format!("Failed to {act}"), [line("a.zip"), line("b.zip"), line("c.zip")].join("\n\n")));
        let (_, body) = of(&["a", "b", "c", "d", "e"]);
        assert!(body.starts_with(&line("a")) && !body.contains("“d”") && body.contains('2'), "{body}");
    }

    /// A window in which such things are told, with a search in it.
    #[derive(Debug)]
    struct Told {
        window: adw::ApplicationWindow,
        search: gtk::SearchEntry,
        not_done: Rc<GnomeJobsNotDone>,
        /// What the shell knows of questions.
        is_asking: Rc<Cell<bool>>,
    }

    impl Told {
        fn new() -> Self {
            Self::as_planned(PLAN)
        }

        fn as_planned(plan: &'static GnomePlan) -> Self {
            gtk::init().and_then(|()| adw::init()).expect("there is a display");
            let search = gtk::SearchEntry::new();
            let window = adw::ApplicationWindow::builder().default_width(800).default_height(600).content(&search).build();
            window.present();
            let app = adw::Application::builder().application_id("me.qyriad.Diogenes.Test").build();
            let not_done = Rc::new(GnomeJobsNotDone::new(&app, GnomeJobWords { plan, wording: WORDING }));
            let is_asking = Rc::new(Cell::new(false));
            let (again, asks) = (Rc::downgrade(&not_done), Rc::clone(&is_asking));
            not_done.begin(move || {
                if let Some(not_done) = again.upgrade() {
                    not_done.show(|_| asks.get());
                }
            });
            run_for(Duration::from_millis(300));
            Self { window, search, not_done, is_asking }
        }

        /// As in a turn.
        fn tell(&self, ends: impl IntoIterator<Item = GnomeJobNotDone>) {
            ends.into_iter().for_each(|end| self.not_done.tell(&self.window, end));
            self.turn();
        }

        fn turn(&self) {
            self.not_done.show(|_| self.is_asking.get());
            run_for(Duration::from_millis(300));
        }

        fn alert(&self) -> Option<adw::AlertDialog> {
            self.window.visible_dialog().and_downcast()
        }

        /// The heading and the body of what is told.
        fn says(&self) -> Option<(String, String)> {
            self.alert().map(|alert| (alert.heading().unwrap_or_default().into(), alert.body().into()))
        }

        /// Once that is possible.
        fn read(&self) {
            run_for(GUARD);
            assert!(self.alert().expect("there is something to read").close());
            run_for(Duration::from_millis(300));
        }

        /// Something else that is over the window.
        fn something_else(&self) -> adw::Dialog {
            let dialog = adw::Dialog::builder().title("Something Else").child(&gtk::Button::with_label("A button")).build();
            dialog.present(Some(&self.window));
            run_for(Duration::from_millis(300));
            dialog
        }
    }

    impl Drop for Told {
        fn drop(&mut self) {
            self.window.destroy();
        }
    }

    #[gtk::test]
    fn what_ends_behind_a_dialog_waits_until_that_has_closed_and_is_told_in_one() {
        let told = Told::new();
        let other = told.something_else();
        for (job, name) in [(1, "a.zip"), (2, "b.zip"), (3, "c.zip")] {
            told.tell([end(job, 0, name, "It has gone.")]);
            assert_eq!(told.window.visible_dialog().as_ref(), Some(&other), "{name} is over what somebody reads");
        }
        assert_eq!(told.window.dialogs().n_items(), 1, "nor is it behind it");
        other.close();
        run_for(Duration::from_millis(300));
        let (heading, body) = told.says().expect("it is told without another turn");
        assert_eq!(heading, format!("Failed to {}", WORDING.plain(&PLAN.jobs[0].act)));
        assert_eq!(body.matches("It has gone.").count(), 3, "{body}");

        // And of what comes while that is read, only then.
        told.tell([end(4, 1, "d.zip", "x"), end(5, 1, "d.zip", "x"), cancelled(6, "e.zip")]);
        assert_eq!(told.says(), Some((heading, body)));
        told.read();
        assert_eq!(told.says().unwrap(), (end(4, 1, "d.zip", "x").heading, "x".to_owned()), "two equal ones are one");
        told.read();
        assert_eq!(told.says().unwrap().0, cancelled(6, "e.zip").heading);
        told.read();
        assert_eq!(told.says(), None);
    }

    /// The desktop has file dialogs of its own, which are no `AdwDialog`.
    #[gtk::test]
    fn it_waits_while_a_question_is_open_that_the_window_knows_nothing_of() {
        let told = Told::new();
        told.is_asking.set(true);
        told.tell([end(1, 0, "a.zip", "x")]);
        assert_eq!(told.says(), None);
        told.is_asking.set(false);
        told.turn();
        assert!(told.says().is_some());
    }

    #[gtk::test]
    fn what_waits_in_a_window_goes_with_it() {
        let (told, other) = (Told::new(), Told::new());
        let over = told.something_else();
        told.tell([end(1, 0, "a.zip", "x")]);
        told.not_done.leave(&told.window);
        over.close();
        run_for(Duration::from_millis(300));
        told.turn();
        assert_eq!((told.says(), other.says()), (None, None));
        assert!(told.not_done.windows.borrow().is_empty());

        // A quit closes what is shown, at once, and nothing comes after it.
        other.tell([end(2, 0, "b.zip", "x"), cancelled(3, "c.zip")]);
        assert!(other.says().is_some());
        other.not_done.close_all();
        run_for(Duration::from_millis(300));
        assert_eq!(other.says(), None);
    }

    /// It comes under the hands of somebody who types into the search (0058 section 2).
    #[gtk::test]
    fn who_was_typing_presses_nothing_and_goes_on_where_they_were() {
        // Longer than it is planned, so that a slow machine presses the key in time.
        const LONG: Duration = Duration::from_secs(6);
        let mut plan = PLAN.clone();
        plan.job_presentation.not_done.unanswerable_for_ms = LONG.as_millis() as u32;
        let told = Told::as_planned(Box::leak(Box::new(plan)));
        told.search.grab_focus();
        press("type:holi");
        assert_eq!(told.search.text(), "holi");

        let since = Instant::now();
        told.tell([end(1, 0, "a.zip", "It has gone.")]);
        press("Escape");
        assert!(!told.alert().unwrap().is_response_enabled(CLOSE) && !told.alert().unwrap().can_close(), "the time is not over");
        run_for((LONG + Duration::from_millis(300)).saturating_sub(since.elapsed()));
        assert!(told.alert().unwrap().is_response_enabled(CLOSE));
        for key in ["d", "space", "Return"] {
            press(key);
            assert!(told.alert().is_some(), "{key} was meant for the search, and has closed it");
        }
        press("Escape");
        assert_eq!(told.says(), None);
        press("type:day");
        assert_eq!(told.search.text(), "holiday", "what is typed goes on, and replaces nothing");
    }
}
