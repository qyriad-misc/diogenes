//! The questions of a running job (0008 §3; 0012 C5.2; 0018 item 4).

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeAlertAnswer, GnomeEntryFailedPlan, GnomeJobAnswer, GnomeJobPasswordPlan, GnomeJobQuestionsPlan, GnomeNameTakenPlan};
use diogenes_store::job::{
    JobConflictChoice, JobEntryFailedChoice, JobFailure, JobFileFacts, JobItemLabel, JobPassword, JobPromptAnswer, JobPromptQuestion, JobPromptScope,
};
use diogenes_store::{CellValue, legible_text};
use gtk::glib;

use super::alert::{GnomeAlert, GnomeShownAlert};
use crate::collection::GnomeCellFormat;
use crate::wording::{GnomeWording, failure_in_words, fill};

/// One question of a job, and what is needed to put it.
#[derive(Debug)]
pub(super) struct GnomeJobQuestion<'a> {
    pub(super) question: &'a JobPromptQuestion,
    /// What the job is called.
    pub(super) called: String,
    /// What it works on.
    pub(super) archive: Option<String>,
    pub(super) plan: &'static GnomeJobQuestionsPlan,
    pub(super) wording: GnomeWording,
}

/// What a person has said to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum GnomeJobReply {
    Answer(JobPromptAnswer),
    /// Not an answer, but the end of the job, and of the question with it.
    StopJob,
}

/// What hears of a reply.
type GnomeJobReplied = Box<dyn Fn(GnomeJobReply)>;

/// Which kind of question an answer is to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GnomeJobQuestionKind {
    NameTaken,
    Password,
    EntryFailed,
}

/// What a person has entered beside the buttons.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct GnomeJobEntered {
    for_all: bool,
    password: String,
}

impl GnomeJobQuestion<'_> {
    /// Shows it, in `parent` or as a window of its own.
    pub(super) fn put(self, parent: Option<&adw::ApplicationWindow>, replied: impl Fn(GnomeJobReply) + 'static) -> GnomeShownAlert {
        let replied: GnomeJobReplied = Box::new(replied);
        match self.question {
            JobPromptQuestion::Conflict { existing, incoming, refused: _ } => self.name_taken(&self.plan.name_taken, existing, incoming, parent, replied),
            JobPromptQuestion::Password { for_entry, attempt } => self.password(&self.plan.password, for_entry.as_ref(), *attempt, parent, replied),
            JobPromptQuestion::EntryFailed { entry, error } => self.entry_failed(&self.plan.entry_failed, entry, error, parent, replied),
        }
    }

    fn name_taken(&self, plan: &'static GnomeNameTakenPlan, existing: &JobFileFacts, incoming: &JobFileFacts, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied) -> GnomeShownAlert {
        let body = plan.dialog.body.as_ref().map(|body| self.wording.message(body));
        let alert = GnomeAlert::new(&plan.dialog, self.wording, &[("name", &legible_text(&existing.label.0))], body.as_deref());

        let files = adw::PreferencesGroup::new();
        for (title, facts) in [(&plan.existing, existing), (&plan.incoming, incoming)] {
            let subtitle = self.facts(plan, facts);
            let row = adw::ActionRow::builder().use_markup(false).title(self.wording.plain(title)).subtitle(subtitle).build();
            files.add(&row);
        }
        let for_all = gtk::CheckButton::with_mnemonic(&self.wording.with_mnemonic(&plan.for_all));
        let extra = gtk::Box::new(gtk::Orientation::Vertical, SPACING);
        extra.append(&files);
        extra.append(&for_all);
        alert.dialog.set_extra_child(Some(&extra));
        self.present(alert, GnomeJobQuestionKind::NameTaken, parent, replied, move || GnomeJobEntered { for_all: for_all.is_active(), ..Default::default() })
    }

    /// A line for each fact that is known.
    fn facts(&self, plan: &GnomeNameTakenPlan, facts: &JobFileFacts) -> String {
        let format = GnomeCellFormat::of_the_desktop();
        let size = facts.size.map(|size| fill(&self.wording.plain(&plan.size), &[("size", &format.text(CellValue::ByteCount(size)))]));
        let modified = facts.modified.map(|instant| fill(&self.wording.plain(&plan.modified), &[("modified", &format.text(CellValue::Timestamp(instant)))]));
        size.into_iter().chain(modified).collect::<Vec<_>>().join("\n")
    }

    fn password(&self, plan: &'static GnomeJobPasswordPlan, for_entry: Option<&JobItemLabel>, attempt: u32, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied) -> GnomeShownAlert {
        let body = if attempt > 1 { Some(&plan.body_after_a_wrong_one) } else { plan.dialog.body.as_ref() };
        let locked = for_entry.map(|entry| legible_text(&entry.0).into_owned()).or_else(|| self.archive.clone());
        let arguments: Vec<_> = locked.as_deref().map(|locked| ("locked", locked)).into_iter().collect();
        let body = body.map(|body| fill(&self.wording.message(body), &arguments));
        let alert = GnomeAlert::new(&plan.dialog, self.wording, &arguments, body.as_deref());

        let words = self.wording.plain(&plan.entry);
        let entry = gtk::PasswordEntry::builder().show_peek_icon(true).activates_default(true).placeholder_text(&words).build();
        entry.update_property(&[gtk::accessible::Property::Label(&words)]);
        if let Some(unlock) = alert.response_id(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Unlock)) {
            alert.dialog.set_response_enabled(&unlock, false);
            let dialog = alert.dialog.downgrade();
            entry.connect_changed(move |entry| {
                if let Some(dialog) = dialog.upgrade() {
                    dialog.set_response_enabled(&unlock, !entry.text().is_empty());
                }
            });
        }
        alert.dialog.set_extra_child(Some(&entry));
        alert.dialog.set_focus(Some(&entry));
        self.present(alert, GnomeJobQuestionKind::Password, parent, replied, move || GnomeJobEntered { password: entry.text().into(), ..Default::default() })
    }

    fn entry_failed(&self, plan: &'static GnomeEntryFailedPlan, entry: &JobItemLabel, error: &JobFailure, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied) -> GnomeShownAlert {
        let alert = GnomeAlert::new(&plan.dialog, self.wording, &[("entry", &legible_text(&entry.0))], Some(&failure_in_words(error)));
        let for_all = gtk::CheckButton::with_mnemonic(&self.wording.with_mnemonic(&plan.for_all));
        alert.dialog.set_extra_child(Some(&for_all));
        self.present(alert, GnomeJobQuestionKind::EntryFailed, parent, replied, move || GnomeJobEntered { for_all: for_all.is_active(), ..Default::default() })
    }

    fn present(&self, alert: GnomeAlert, kind: GnomeJobQuestionKind, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied, entered: impl Fn() -> GnomeJobEntered + 'static) -> GnomeShownAlert {
        // Shown only where it is a window of its own, which nothing else says the job of.
        alert.dialog.set_title(&self.called);
        alert.present(parent, move |answer| replied(reply_of(kind, answer, entered())))
    }
}

/// Between what is above the buttons.
const SPACING: i32 = 12;

/// What a response, or none, comes to. **The only place that knows it**, for each of the three
/// questions: `None` is Escape, or the dialog closed in another way (0018 amendment 4).
fn reply_of(kind: GnomeJobQuestionKind, answer: Option<GnomeAlertAnswer>, GnomeJobEntered { for_all, password }: GnomeJobEntered) -> GnomeJobReply {
    let scope = if for_all { JobPromptScope::AllOfThisKind } else { JobPromptScope::ThisOne };
    let conflict = |choice| JobPromptAnswer::Conflict { choice, scope };
    let failed = |choice| JobPromptAnswer::EntryFailed { choice, scope };
    GnomeJobReply::Answer(match (kind, answer) {
        (_, None | Some(GnomeAlertAnswer::Dismiss)) => JobPromptAnswer::Dismissed,
        (_, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::StopJob))) => return GnomeJobReply::StopJob,
        (GnomeJobQuestionKind::NameTaken, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Skip))) => conflict(JobConflictChoice::Skip),
        (GnomeJobQuestionKind::NameTaken, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::KeepBoth))) => conflict(JobConflictChoice::KeepBoth),
        (GnomeJobQuestionKind::NameTaken, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace))) => conflict(JobConflictChoice::Overwrite),
        (GnomeJobQuestionKind::Password, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::KeepLocked))) => JobPromptAnswer::Dismissed,
        (GnomeJobQuestionKind::Password, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Unlock))) => {
            JobPromptAnswer::Password { password: JobPassword(password), scope: JobPromptScope::AllOfThisKind }
        }
        (GnomeJobQuestionKind::EntryFailed, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Skip))) => failed(JobEntryFailedChoice::Skip),
        (GnomeJobQuestionKind::EntryFailed, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::TryAgain))) => failed(JobEntryFailedChoice::Retry),
        (_, Some(other)) => {
            glib::g_critical!("diogenes", "the plan has the answer {other:?} to a question of a job that it does not answer ({kind:?}); the question is dismissed. This is a mistake in the resolver or in an override.");
            JobPromptAnswer::Dismissed
        }
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use diogenes_store::job::JobTimestamp;

    use super::*;
    use crate::toy_plans;

    const PLAN: &GnomeJobQuestionsPlan = &toy_plans::written::GNOME_PLAN.job_questions;

    /// A window, and a question of a job in it.
    #[derive(Debug)]
    struct Asked {
        window: adw::ApplicationWindow,
        alert: Option<GnomeShownAlert>,
        replies: Rc<RefCell<Vec<GnomeJobReply>>>,
    }

    impl Asked {
        fn new(question: &JobPromptQuestion) -> Self {
            adw::init().unwrap();
            let window = adw::ApplicationWindow::builder().default_width(890).default_height(550).content(&gtk::Button::with_label("elsewhere")).build();
            window.present();
            let replies: Rc<RefCell<Vec<_>>> = Rc::default();
            let heard = Rc::clone(&replies);
            let wording = GnomeWording { phrases: &[], messages: &[] };
            let question = GnomeJobQuestion { question, called: "Extracting “a.zip”".to_owned(), archive: Some("a.zip".to_owned()), plan: PLAN, wording };
            let alert = question.put(Some(&window), move |reply| heard.borrow_mut().push(reply));
            let asked = Self { window, alert: Some(alert), replies };
            asked.settle();
            asked
        }

        fn settle(&self) {
            let until = Instant::now() + Duration::from_millis(300);
            while Instant::now() < until {
                glib::MainContext::default().iteration(false);
                std::thread::sleep(Duration::from_millis(1));
            }
        }

        fn dialog(&self) -> Option<adw::Dialog> {
            self.window.visible_dialog()
        }

        /// All of this type in the dialog that is shown.
        fn all<T: IsA<gtk::Widget>>(&self) -> Vec<T> {
            let mut found = Vec::new();
            let mut left: Vec<gtk::Widget> = self.dialog().and_then(|dialog| dialog.child()).into_iter().collect();
            while let Some(widget) = left.pop() {
                found.extend(widget.clone().downcast::<T>());
                let mut child = widget.last_child();
                while let Some(next) = child {
                    child = next.prev_sibling();
                    left.push(next);
                }
            }
            found
        }

        fn texts(&self) -> Vec<String> {
            self.all::<gtk::Label>().iter().filter(|label| label.is_visible()).map(|label| label.text().into()).collect()
        }

        fn button(&self, words: &str) -> gtk::Button {
            self.all::<gtk::Button>().into_iter().find(|button| button.label().is_some_and(|label| label.replace('_', "") == words)).unwrap_or_else(|| panic!("no button {words}"))
        }

        fn focused(&self) -> gtk::Widget {
            GtkWindowExt::focus(&self.window).expect("something has the focus")
        }
    }

    impl Drop for Asked {
        fn drop(&mut self) {
            self.window.destroy();
        }
    }

    fn facts(label: &str, size: Option<u64>) -> JobFileFacts {
        JobFileFacts { label: JobItemLabel(label.to_owned()), path: None, size, modified: size.map(|_| JobTimestamp { seconds: 0, nanos: 0 }) }
    }

    fn conflict(choice: JobConflictChoice, scope: JobPromptScope) -> GnomeJobReply {
        GnomeJobReply::Answer(JobPromptAnswer::Conflict { choice, scope })
    }

    #[test]
    fn every_response_of_the_plan_is_an_answer_to_its_question() {
        use GnomeJobAnswer as Says;
        use JobPromptScope::{AllOfThisKind, ThisOne};
        let failed = |choice, scope| GnomeJobReply::Answer(JobPromptAnswer::EntryFailed { choice, scope });
        let dismissed = GnomeJobReply::Answer(JobPromptAnswer::Dismissed);
        let entered = |for_all| GnomeJobEntered { for_all, password: "p".to_owned() };
        let said = |kind, says, for_all| reply_of(kind, Some(GnomeAlertAnswer::AnswerJob(says)), entered(for_all));

        for (for_all, scope) in [(false, ThisOne), (true, AllOfThisKind)] {
            let kind = GnomeJobQuestionKind::NameTaken;
            assert_eq!(said(kind, Says::Skip, for_all), conflict(JobConflictChoice::Skip, scope));
            assert_eq!(said(kind, Says::KeepBoth, for_all), conflict(JobConflictChoice::KeepBoth, scope));
            assert_eq!(said(kind, Says::Replace, for_all), conflict(JobConflictChoice::Overwrite, scope));
            let kind = GnomeJobQuestionKind::EntryFailed;
            assert_eq!(said(kind, Says::Skip, for_all), failed(JobEntryFailedChoice::Skip, scope));
            assert_eq!(said(kind, Says::TryAgain, for_all), failed(JobEntryFailedChoice::Retry, scope));
            assert_eq!(said(kind, Says::StopJob, for_all), GnomeJobReply::StopJob);
        }
        let kind = GnomeJobQuestionKind::Password;
        assert_eq!(said(kind, Says::Unlock, false), GnomeJobReply::Answer(JobPromptAnswer::Password { password: JobPassword("p".to_owned()), scope: AllOfThisKind }));
        assert_eq!(said(kind, Says::KeepLocked, false), dismissed);
        for kind in [GnomeJobQuestionKind::NameTaken, GnomeJobQuestionKind::Password, GnomeJobQuestionKind::EntryFailed] {
            assert_eq!(reply_of(kind, None, entered(true)), dismissed, "Escape, whatever is checked");
        }
    }

    #[gtk::test]
    fn a_name_that_is_taken_is_asked_about_with_both_files() {
        let asked = Asked::new(&JobPromptQuestion::Conflict { existing: facts("<b>R&D</b>\u{202E}_x", Some(1000)), incoming: facts("other", None), refused: None });
        let texts = asked.texts();
        assert!(texts.contains(&"Replace “<b>R&D</b>\u{FFFD}_x”?".to_owned()), "{texts:?}");
        let subtitle = texts.iter().find(|text| text.contains("1.0\u{a0}kB")).expect("the size");
        assert_eq!(subtitle.lines().count(), 2, "a line for each fact: {subtitle:?}");
        assert_eq!(asked.focused(), asked.button("Skip").upcast::<gtk::Widget>(), "Return must cost as little as can be");

        asked.all::<gtk::CheckButton>()[0].set_active(true);
        asked.button("Replace").emit_clicked();
        assert_eq!(asked.replies.take(), [conflict(JobConflictChoice::Overwrite, JobPromptScope::AllOfThisKind)]);
    }

    /// As a window of its own it has the focus on the same button.
    #[gtk::test]
    fn without_a_window_the_first_response_has_the_focus_too() {
        adw::init().unwrap();
        let question = JobPromptQuestion::Conflict { existing: facts("a", Some(1)), incoming: facts("a", Some(1)), refused: None };
        let wording = GnomeWording { phrases: &[], messages: &[] };
        let known: Vec<_> = gtk::Window::list_toplevels();
        let _alert = GnomeJobQuestion { question: &question, called: "Extracting “a.zip”".to_owned(), archive: None, plan: PLAN, wording }.put(None, |_| {});
        let until = Instant::now() + Duration::from_millis(300);
        while Instant::now() < until {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(1));
        }
        let window = gtk::Window::list_toplevels().into_iter().find(|window| !known.contains(window)).and_downcast::<gtk::Window>().expect("a window of its own");
        assert_eq!(window.title().as_deref(), Some("Extracting “a.zip”"));
        let focused = GtkWindowExt::focus(&window).and_downcast::<gtk::Button>().expect("a button has the focus");
        assert_eq!(focused.label().map(|label| label.replace('_', "")).as_deref(), Some("Skip"));
    }

    #[gtk::test]
    fn closing_is_no_choice_and_taking_it_down_no_answer() {
        let question = JobPromptQuestion::Conflict { existing: facts("a", None), incoming: facts("a", None), refused: None };
        let mut asked = Asked::new(&question);
        // As Escape does.
        assert!(asked.dialog().unwrap().close());
        asked.settle();
        assert_eq!(asked.replies.take(), [GnomeJobReply::Answer(JobPromptAnswer::Dismissed)]);
        assert!(asked.dialog().is_none());
        drop(asked.alert.take());

        // Withdrawn, or its window is about to go.
        let mut asked = Asked::new(&question);
        drop(asked.alert.take());
        asked.settle();
        assert!(asked.dialog().is_none(), "it is still there");
        assert_eq!(asked.replies.take(), []);
    }

    #[gtk::test]
    fn a_password_is_asked_for_until_there_is_one() {
        let asked = Asked::new(&JobPromptQuestion::Password { for_entry: None, attempt: 1 });
        assert!(asked.texts().iter().any(|text| text.contains("a.zip")), "{:?}", asked.texts());
        let entry = asked.all::<gtk::PasswordEntry>().remove(0);
        assert!(asked.focused().is_ancestor(&entry));
        assert!(!asked.button("Unlock").is_sensitive());
        entry.set_text("sesame");
        assert!(asked.button("Unlock").is_sensitive());
        asked.button("Unlock").emit_clicked();
        assert_eq!(asked.replies.take(), [GnomeJobReply::Answer(JobPromptAnswer::Password { password: JobPassword("sesame".to_owned()), scope: JobPromptScope::AllOfThisKind })]);

        let locked = |attempt| Asked::new(&JobPromptQuestion::Password { for_entry: Some(JobItemLabel("b.txt".to_owned())), attempt }).texts();
        let (first, second) = (locked(1), locked(2));
        assert!(first.iter().any(|text| text.contains("b.txt")) && second.iter().any(|text| text.contains("b.txt")));
        assert_ne!(first, second, "it is said that the first was wrong");
    }

    #[gtk::test]
    fn a_failure_is_told_with_what_can_be_done() {
        let error = JobFailure { what: "The disk is full.".to_owned(), to: None, remedy: Some("Delete something.".to_owned()), way_past: None };
        let asked = Asked::new(&JobPromptQuestion::EntryFailed { entry: JobItemLabel("b.txt".to_owned()), error });
        assert!(asked.texts().contains(&"The disk is full.\n\nDelete something.".to_owned()), "{:?}", asked.texts());
        assert_eq!(asked.focused(), asked.button("Stop").upcast::<gtk::Widget>());
        asked.button("Stop").emit_clicked();
        assert_eq!(asked.replies.take(), [GnomeJobReply::StopJob]);
    }
}
