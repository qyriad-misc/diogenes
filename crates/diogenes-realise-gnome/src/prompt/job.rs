//! The questions of a running job (0008 §3; 0012 C5.2; 0018 item 4).

use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use diogenes_plan::{PlanArgument, PlanLabel};
use diogenes_plan::gnome::{
    GnomeAlertAnswer, GnomeEntryFailedPlan, GnomeGoAheadPlan, GnomeJobAnswer, GnomeJobPasswordPlan, GnomeJobPlan, GnomeJobQuestionLeft, GnomeJobQuestionsPlan, GnomeKeepBothPlan, GnomeNameTakenByAFolderPlan, GnomeNameTakenPlan, GnomeResponseAppearance,
    GnomeWindowAskedToClose,
};
use diogenes_store::job::{
    JobConflictChoice, JobDoubt, JobEntryFailedChoice, JobFailure, JobFileFacts, JobItemLabel, JobPassword, JobPromptAnswer, JobPromptQuestion, JobPromptScope, JobRefusedName, JobRoomLacking,
    JobTypedName,
};
use diogenes_store::{CellValue, legible_text};
use gtk::glib;

use super::alert::{GnomeAlert, GnomeResponse, GnomeShownAlert, GnomeWindowGoes, appearance_of};
use crate::collection::GnomeCellFormat;
use crate::wording::{GnomeWording, failure_in_words, fill};

/// One question of a job, and what is needed to put it.
#[derive(Debug)]
pub(super) struct GnomeJobQuestion<'a> {
    pub(super) question: &'a JobPromptQuestion,
    /// What the job is called.
    pub(super) called: String,
    /// How the plan has the jobs of its operation. `None` for one that is not declared as a job.
    pub(super) planned: Option<&'static GnomeJobPlan>,
    /// What it works on.
    pub(super) archive: Option<String>,
    /// The name of the folder it writes to.
    pub(super) destination: Option<String>,
    pub(super) plan: &'static GnomeJobQuestionsPlan,
    pub(super) wording: GnomeWording,
}

/// What a person has said to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum GnomeJobReply {
    Answer(JobPromptAnswer),
    /// Not an answer, but the end of the job, and of the question with it.
    StopJob,
    /// Not an answer either: the question stays open.
    SetAside,
    /// Nor this: the window that it is in is to close, and the question is put again when that has gone.
    CloseWindow,
}

/// What hears of a reply.
type GnomeJobReplied = Box<dyn Fn(GnomeJobReply)>;

/// Which kind of question an answer is to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GnomeJobQuestionKind {
    NameTaken,
    Password,
    EntryFailed,
    GoAhead,
}

/// What a person has entered beside the buttons.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct GnomeJobEntered {
    for_all: bool,
    password: String,
    /// The name to keep both with, which may be empty, while the way to do that is open.
    keep_both: Option<String>,
}

/// A question as the plan has it, for what a response to it comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GnomeJobAsked {
    kind: GnomeJobQuestionKind,
    left: GnomeJobQuestionLeft,
}

impl GnomeJobQuestion<'_> {
    /// Shows it, in `parent` or as a window of its own.
    pub(super) fn put(self, parent: Option<&adw::ApplicationWindow>, replied: impl Fn(GnomeJobReply) + 'static) -> GnomeShownAlert {
        let replied: GnomeJobReplied = Box::new(replied);
        match self.question {
            JobPromptQuestion::Conflict { existing, incoming, refused } => self.name_taken(&self.plan.name_taken, (!existing.kind.can_be_replaced()).then_some(&self.plan.name_taken_by_a_folder), [existing, incoming], refused.as_ref(), parent, replied),
            JobPromptQuestion::Password { for_entry, attempt } => self.password(&self.plan.password, for_entry.as_ref(), *attempt, parent, replied),
            JobPromptQuestion::EntryFailed { entry, error } => self.entry_failed(&self.plan.entry_failed, entry, error, parent, replied),
            JobPromptQuestion::GoAhead { doubt } => self.go_ahead(&self.plan.go_ahead, *doubt, parent, replied),
        }
    }

    /// `by_a_folder`: what is otherwise, if that is what has the name.
    fn name_taken(&self, plan: &'static GnomeNameTakenPlan, by_a_folder: Option<&'static GnomeNameTakenByAFolderPlan>, [existing, incoming]: [&JobFileFacts; 2], refused: Option<&JobRefusedName>, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied) -> GnomeShownAlert {
        let dialog = by_a_folder.map_or(&plan.dialog, |plan| &plan.dialog);
        let activity = self.planned.map(|planned| self.wording.plain(&planned.activity)).unwrap_or_default();
        let name = legible_text(&existing.label.0);
        let mut arguments = vec![(PlanArgument::Name, &*name), (PlanArgument::Activity, &*activity)];
        arguments.extend(self.archive.as_deref().map(|archive| (PlanArgument::WorkedOn, archive)));
        arguments.extend(self.destination.as_deref().map(|destination| (PlanArgument::Destination, destination)));
        let body = match refused {
            Some(refused) => Some(failure_in_words(&refused.because)),
            None => dialog.body.as_ref().map(|body| fill(&self.wording.message(body), &arguments)),
        };
        // Whose question it is, and what is the matter: two paragraphs, each whole. What was said of a name that somebody typed has no arguments to fill.
        let body = [Some(fill(&self.wording.plain(&plan.about), &arguments)), body].into_iter().flatten().collect::<Vec<_>>().join("\n\n");
        let mut alert = GnomeAlert::new(dialog, self.wording, &fill(&self.wording.plain(&dialog.heading), &arguments), Some(&body));

        let files = adw::PreferencesGroup::new();
        for (title, facts) in [(&plan.existing, existing), (&plan.incoming, incoming)] {
            let subtitle = self.facts(plan, facts);
            let row = adw::ActionRow::builder().use_markup(false).title(self.wording.plain(title)).subtitle(subtitle).build();
            files.add(&row);
        }
        let for_all = gtk::CheckButton::with_mnemonic(&self.wording.with_mnemonic(&plan.for_all));
        let (expander, name) = self.keep_both(&plan.keep_both, by_a_folder.map_or(&plan.keep_both.expander, |plan| &plan.expander), &alert);
        // One name cannot serve two files.
        let entry = name.clone();
        for_all.connect_toggled(move |for_all| {
            // Before the entry loses it, if it has it. With the focus nowhere no access key does anything, nor does Escape.
            for_all.grab_focus();
            entry.set_sensitive(!for_all.is_active());
        });
        let extra = gtk::Box::new(gtk::Orientation::Vertical, SPACING);
        extra.append(&files);
        extra.append(&expander);
        extra.append(&for_all);
        alert.dialog.set_extra_child(Some(&extra));
        alert.dialog.set_prefer_wide_layout(true);

        let focus = match refused {
            Some(refused) => {
                name.set_text(&refused.typed.0);
                expander.set_expanded(true);
                Some(name.clone().upcast())
            }
            None => alert.button(GnomeAlertAnswer::AnswerJob(plan.focus)).and_upcast(),
        };
        alert.guard(Duration::from_millis(plan.unanswerable_for_ms.into()), focus);
        let asked = GnomeJobAsked { kind: GnomeJobQuestionKind::NameTaken, left: plan.left };
        self.present(alert, asked, parent, replied, move || GnomeJobEntered {
            for_all: for_all.is_active(),
            keep_both: expander.is_expanded().then(|| name.text().into()),
            ..Default::default()
        })
    }

    /// The expander and the entry in it. While it is open, the response that replaces is about keeping both, and where nothing can be replaced there is one for that anyway.
    fn keep_both(&self, plan: &'static GnomeKeepBothPlan, label: &'static PlanLabel, alert: &GnomeAlert) -> (gtk::Expander, gtk::Entry) {
        let name = gtk::Entry::builder().placeholder_text(self.wording.plain(&plan.placeholder)).activates_default(true).margin_top(SPACING / 2).build();
        name.update_property(&[gtk::accessible::Property::Label(&self.wording.plain(&plan.name))]);
        let expander = gtk::Expander::builder().label(self.wording.with_mnemonic(label)).use_underline(true).child(&name).build();
        let entry = name.clone();
        expander.connect_expanded_notify(move |expander| {
            if expander.is_expanded() {
                entry.grab_focus();
            }
        });

        if let Some(replace) = alert.response(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace)) {
            let (wording, dialog) = (self.wording, alert.dialog.downgrade());
            let button = alert.button(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace)).map(|button| button.downgrade());
            expander.connect_expanded_notify(move |expander| {
                let Some(dialog) = dialog.upgrade() else { return };
                let (label, appearance) = if expander.is_expanded() { (&plan.response, GnomeResponseAppearance::Default) } else { (&replace.planned.label, replace.planned.appearance) };
                dialog.set_response_label(&replace.id, &wording.with_mnemonic(label));
                dialog.set_response_appearance(&replace.id, appearance_of(appearance));
                // Not by `set_default_response`, which reads the id's letters also where there is no id (libadwaita 1.10, a crash).
                let button = button.as_ref().and_then(|button| button.upgrade()).filter(|_| expander.is_expanded());
                dialog.set_default_widget(button.as_ref());
            });
        }
        if let Some(keeps) = alert.button(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::KeepBoth)) {
            let (keeps, dialog) = (keeps.downgrade(), alert.dialog.downgrade());
            expander.connect_expanded_notify(move |expander| {
                let Some(dialog) = dialog.upgrade() else { return };
                dialog.set_default_widget(keeps.upgrade().filter(|_| expander.is_expanded()).as_ref());
            });
        }
        (expander, name)
    }

    /// A line for each fact that is known.
    fn facts(&self, plan: &GnomeNameTakenPlan, facts: &JobFileFacts) -> String {
        let format = GnomeCellFormat::of_the_desktop();
        let size = facts.size.map(|size| fill(&self.wording.plain(&plan.size), &[(PlanArgument::Size, &format.text(CellValue::ByteCount(size)))]));
        let modified = facts.modified.map(|instant| fill(&self.wording.plain(&plan.modified), &[(PlanArgument::Modified, &format.text(CellValue::Timestamp(instant)))]));
        size.into_iter().chain(modified).collect::<Vec<_>>().join("\n")
    }

    fn password(&self, plan: &'static GnomeJobPasswordPlan, for_entry: Option<&JobItemLabel>, attempt: u32, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied) -> GnomeShownAlert {
        let body = if attempt > 1 { Some(&plan.body_after_a_wrong_one) } else { plan.dialog.body.as_ref() };
        let locked = for_entry.map(|entry| legible_text(&entry.0).into_owned()).or_else(|| self.archive.clone());
        let arguments: Vec<_> = locked.as_deref().map(|locked| (PlanArgument::Locked, locked)).into_iter().collect();
        let body = body.map(|body| fill(&self.wording.message(body), &arguments));
        let alert = GnomeAlert::new(&plan.dialog, self.wording, &fill(&self.wording.plain(&plan.dialog.heading), &arguments), body.as_deref());

        let words = self.wording.plain(&plan.entry);
        let entry = gtk::PasswordEntry::builder().show_peek_icon(true).activates_default(true).placeholder_text(&words).build();
        entry.update_property(&[gtk::accessible::Property::Label(&words)]);
        if let Some(GnomeResponse { id: unlock, .. }) = alert.response(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Unlock)) {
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
        let asked = GnomeJobAsked { kind: GnomeJobQuestionKind::Password, left: plan.left };
        self.present(alert, asked, parent, replied, move || GnomeJobEntered { password: entry.text().into(), ..Default::default() })
    }

    fn entry_failed(&self, plan: &'static GnomeEntryFailedPlan, entry: &JobItemLabel, error: &JobFailure, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied) -> GnomeShownAlert {
        let heading = fill(&self.wording.plain(&plan.dialog.heading), &[(PlanArgument::Item, &legible_text(&entry.0))]);
        let alert = GnomeAlert::new(&plan.dialog, self.wording, &heading, Some(&failure_in_words(error)));
        let for_all = gtk::CheckButton::with_mnemonic(&self.wording.with_mnemonic(&plan.for_all));
        alert.dialog.set_extra_child(Some(&for_all));
        let asked = GnomeJobAsked { kind: GnomeJobQuestionKind::EntryFailed, left: plan.left };
        self.present(alert, asked, parent, replied, move || GnomeJobEntered { for_all: for_all.is_active(), ..Default::default() })
    }

    /// The table of `GnomeGoAheadPlan`.
    fn go_ahead(&self, plan: &'static GnomeGoAheadPlan, doubt: JobDoubt, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied) -> GnomeShownAlert {
        let format = GnomeCellFormat::of_the_desktop();
        let (count, size) = (|number| format.text(CellValue::Count(number)), |bytes| format.text(CellValue::ByteCount(bytes)));
        let (instead, numbers) = match doubt {
            JobDoubt::ManyUnlistedFolders { entries, folders, is_all } => ((!is_all).then_some(&plan.so_far), [(PlanArgument::ItemCount, count(entries)), (PlanArgument::Folders, count(folders))]),
            JobDoubt::NotEnoughRoom { files, folders, bytes, free_files, free_bytes } => match JobRoomLacking::of(files, folders, bytes, free_files, free_bytes) {
                Some(JobRoomLacking::Bytes { needed, free }) => (Some(&plan.lacks_bytes), [(PlanArgument::Needed, size(needed)), (PlanArgument::Free, size(free))]),
                Some(JobRoomLacking::Files { needed, free }) => (Some(&plan.lacks_files), [(PlanArgument::Needed, count(needed)), (PlanArgument::Free, count(free))]),
                // The engine asks by the same function, so that nobody should see this.
                None => {
                    glib::g_critical!("diogenes", "a job asks whether there is enough room, and by its own numbers there is ({doubt:?}); the question is put without them. This is a mistake in the engine.");
                    (Some(&plan.lacks_bytes), [(PlanArgument::Needed, "?".to_owned()), (PlanArgument::Free, "?".to_owned())])
                }
            },
        };
        let activity = self.planned.map(|planned| self.wording.plain(&planned.activity)).unwrap_or_default();
        let mut arguments: Vec<_> = numbers.iter().map(|(name, number)| (*name, number.as_str())).collect();
        arguments.push((PlanArgument::Activity, activity.as_str()));
        arguments.extend(self.archive.as_deref().map(|archive| (PlanArgument::WorkedOn, archive)));
        arguments.extend(self.destination.as_deref().map(|destination| (PlanArgument::Destination, destination)));

        // The number that the text counts by: of items, or of files and folders.
        let is_one = match doubt {
            JobDoubt::ManyUnlistedFolders { entries, .. } => entries == 1,
            JobDoubt::NotEnoughRoom { files, folders, bytes, free_files, free_bytes } => matches!(JobRoomLacking::of(files, folders, bytes, free_files, free_bytes), Some(JobRoomLacking::Files { needed: 1, .. })),
        };
        let body = match instead {
            Some(words) => words.body_of_one.as_ref().filter(|_| is_one).or(Some(&words.body)),
            None if is_one => Some(&plan.body_of_one),
            None => plan.dialog.body.as_ref(),
        };
        // Which job it is, and what is the matter with it: two paragraphs, each whole.
        let paragraphs = [Some(self.wording.plain(&plan.about)), body.map(|body| self.wording.message(body))];
        let body = paragraphs.into_iter().flatten().map(|text| fill(&text, &arguments)).collect::<Vec<_>>().join("\n\n");
        let heading = instead.map_or(&plan.dialog.heading, |words| &words.heading);
        let alert = GnomeAlert::new(&plan.dialog, self.wording, &fill(&self.wording.plain(heading), &arguments), Some(&body));
        // The store has nobody asked about a job whose operation does not say what this button is called (0051 section 1).
        match (alert.response(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::GoAhead)), self.planned.and_then(|planned| planned.go_on.as_ref())) {
            (Some(response), Some(go_on)) => alert.dialog.set_response_label(&response.id, &self.wording.with_mnemonic(go_on)),
            _ => glib::g_critical!("diogenes", "nothing in the plan says what the button is called that goes on with “{}”. This is a mistake in the resolver or in an override.", self.called),
        }
        let asked = GnomeJobAsked { kind: GnomeJobQuestionKind::GoAhead, left: plan.left };
        self.present(alert, asked, parent, replied, GnomeJobEntered::default)
    }

    fn present(&self, alert: GnomeAlert, asked: GnomeJobAsked, parent: Option<&adw::ApplicationWindow>, replied: GnomeJobReplied, entered: impl Fn() -> GnomeJobEntered + 'static) -> GnomeShownAlert {
        // Shown only where it is a window of its own, which nothing else says the job of.
        alert.dialog.set_title(&self.called);
        let replied = Rc::new(replied);
        let answered = Rc::clone(&replied);
        let answered = move |answer| answered(reply_of(asked, answer, entered()));
        match parent {
            Some(window) => {
                let goes = match self.plan.window_asked_to_close.does {
                    GnomeWindowAskedToClose::StaysWithItsQuestion => None,
                    GnomeWindowAskedToClose::GoesWithoutItsQuestion => Some(Box::new(move || replied(GnomeJobReply::CloseWindow)) as GnomeWindowGoes),
                };
                alert.present_keeping(window, goes, answered)
            }
            None => alert.present(None, answered),
        }
    }
}

/// Between what is above the buttons.
const SPACING: i32 = 12;

/// What a response, or none, comes to. **The only place that knows it**, for each of the four
/// questions: `None` is Escape, or the dialog closed in another way, where no response has that.
fn reply_of(GnomeJobAsked { kind, left }: GnomeJobAsked, answer: Option<GnomeAlertAnswer>, GnomeJobEntered { for_all, password, keep_both }: GnomeJobEntered) -> GnomeJobReply {
    let scope = if for_all { JobPromptScope::AllOfThisKind } else { JobPromptScope::ThisOne };
    let conflict = |choice| JobPromptAnswer::Conflict { choice, scope };
    let failed = |choice| JobPromptAnswer::EntryFailed { choice, scope };
    GnomeJobReply::Answer(match (kind, answer) {
        (_, None) => {
            if left == GnomeJobQuestionLeft::PressesItsButton {
                glib::g_critical!("diogenes", "the plan has a response for Escape in a question of a job ({kind:?}), and none of them is it; the question is left for later. This is a mistake in the resolver or in an override.");
            }
            return GnomeJobReply::SetAside;
        }
        (_, Some(GnomeAlertAnswer::Dismiss)) => JobPromptAnswer::Dismissed,
        (_, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::StopJob))) => return GnomeJobReply::StopJob,
        (GnomeJobQuestionKind::NameTaken, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Skip))) => conflict(JobConflictChoice::Skip),
        (GnomeJobQuestionKind::NameTaken, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace))) if keep_both.is_none() => conflict(JobConflictChoice::Overwrite),
        (GnomeJobQuestionKind::NameTaken, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::KeepBoth | GnomeJobAnswer::Replace))) => match keep_both {
            Some(name) if !for_all && !name.is_empty() => JobPromptAnswer::KeepBothAs { name: JobTypedName(name) },
            _ => conflict(JobConflictChoice::KeepBoth),
        },
        (GnomeJobQuestionKind::Password, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::KeepLocked))) => JobPromptAnswer::Dismissed,
        (GnomeJobQuestionKind::Password, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Unlock))) => {
            JobPromptAnswer::Password { password: JobPassword(password), scope: JobPromptScope::AllOfThisKind }
        }
        (GnomeJobQuestionKind::EntryFailed, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Skip))) => failed(JobEntryFailedChoice::Skip),
        (GnomeJobQuestionKind::EntryFailed, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::TryAgain))) => failed(JobEntryFailedChoice::Retry),
        (GnomeJobQuestionKind::GoAhead, Some(GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::GoAhead))) => JobPromptAnswer::GoAhead,
        (_, Some(other)) => {
            glib::g_critical!("diogenes", "the plan has the answer {other:?} to a question of a job that it does not answer ({kind:?}); the question is dismissed. This is a mistake in the resolver or in an override.");
            JobPromptAnswer::Dismissed
        }
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use diogenes_store::job::{JobFileKind, JobTimestamp};
    use diogenes_ui_model::{PhraseDeclaration, PhraseKey};

    use super::*;
    use crate::toy_plans;

    const PLAN: &GnomeJobQuestionsPlan = &toy_plans::written::GNOME_PLAN.job_questions;

    /// What this file's tests read of the herbarium's phrases.
    const PHRASES: &[PhraseDeclaration] = &[
        PhraseDeclaration { title_style: "Exporting", sentence_style: "Exporting", ..PhraseDeclaration::new(PhraseKey("exporting")) },
        PhraseDeclaration { title_style: "Export Anyway", sentence_style: "Export anyway", ..PhraseDeclaration::new(PhraseKey("export-anyway")) },
    ];

    /// Of the herbarium, whose job is no extraction.
    fn exporting() -> &'static GnomeJobPlan {
        toy_plans::written::GNOME_PLAN.jobs.iter().find(|job| job.operation.0 == "export").expect("it runs as a job")
    }

    /// A window, and a question of a job in it.
    #[derive(Debug)]
    struct Asked {
        window: adw::ApplicationWindow,
        alert: Option<GnomeShownAlert>,
        replies: Rc<RefCell<Vec<GnomeJobReply>>>,
    }

    impl Asked {
        fn new(question: &JobPromptQuestion) -> Self {
            Self::as_planned(question, PLAN)
        }

        fn as_planned(question: &JobPromptQuestion, plan: &'static GnomeJobQuestionsPlan) -> Self {
            adw::init().unwrap();
            let window = adw::ApplicationWindow::builder().default_width(890).default_height(550).content(&gtk::Button::with_label("elsewhere")).build();
            window.present();
            let replies: Rc<RefCell<Vec<_>>> = Rc::default();
            let heard = Rc::clone(&replies);
            let wording = GnomeWording { phrases: PHRASES, messages: &[] };
            let question = GnomeJobQuestion { question, called: "Exporting “a.zip”".to_owned(), planned: Some(exporting()), archive: Some("a.zip".to_owned()), destination: Some("Backup {free}".to_owned()), plan, wording };
            let alert = question.put(Some(&window), move |reply| heard.borrow_mut().push(reply));
            let asked = Self { window, alert: Some(alert), replies };
            asked.settle();
            asked
        }

        fn settle(&self) {
            run_for(Duration::from_millis(300));
        }

        /// One about a taken name, once it can be answered.
        fn name_taken(refused: Option<JobRefusedName>) -> Self {
            let asked = Self::new(&JobPromptQuestion::Conflict { existing: facts("a", Some(1)), incoming: facts("a", Some(1)), refused });
            run_for(GUARD);
            asked
        }

        /// The button of the response that is in the plan's third place.
        fn third(&self) -> gtk::Button {
            let mut buttons: Vec<_> = self.all::<gtk::Button>().into_iter().filter(|button| button.label().is_some_and(|label| ["Replace", "Keep Both"].contains(&label.replace('_', "").as_str()))).collect();
            assert_eq!(buttons.len(), 1, "{buttons:?}");
            buttons.remove(0)
        }

        /// Each kind of question, one after the other and once it can be answered: a compositor gives the keyboard to the newest window.
        fn each() -> impl Iterator<Item = (&'static str, Self)> {
            let failure = JobFailure { what: "The disk is full.".to_owned(), to: None, remedy: None, way_past: None };
            [
                ("a taken name", JobPromptQuestion::Conflict { existing: facts("a", Some(1)), incoming: facts("a", Some(1)), refused: None }),
                ("a password", JobPromptQuestion::Password { for_entry: None, attempt: 1 }),
                ("a failed entry", JobPromptQuestion::EntryFailed { entry: JobItemLabel("b.txt".to_owned()), error: failure }),
                ("too much", JobPromptQuestion::GoAhead { doubt: JobDoubt::ManyUnlistedFolders { entries: 200, folders: 380, is_all: true } }),
            ]
            .into_iter()
            .map(|(whose, question)| {
                let asked = Self::new(&question);
                run_for(GUARD);
                (whose, asked)
            })
        }

        /// As a person does it: the compositor asks, whom only the window hears.
        fn tell_its_window_to_close(&self) {
            self.window.close();
            self.settle();
        }

        fn has_its_window(&self) -> bool {
            gtk::Window::list_toplevels().contains(self.window.upcast_ref())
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

    const GUARD: Duration = Duration::from_millis(PLAN.name_taken.unanswerable_for_ms as u64);

    pub(crate) fn run_for(time: Duration) {
        let until = Instant::now() + time;
        while Instant::now() < until {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// By the compositor's virtual keyboard, so that it comes by GTK's own way through the phases, to whatever has the keyboard.
    pub(crate) fn press(key: &str) {
        let keyboard = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/headless/keyboard.py");
        let mut pressing = std::process::Command::new("python3").args([keyboard, "wait:200", key, "wait:200"]).spawn().expect("python3 starts");
        let pressed = loop {
            if let Some(ended) = pressing.try_wait().unwrap() {
                break ended;
            }
            run_for(Duration::from_millis(5));
        };
        assert!(pressed.success(), "these tests are run in a session: tools/headless-run --desktop gnome -- cargo test -p diogenes-realise-gnome");
        run_for(Duration::from_millis(300));
    }

    impl Drop for Asked {
        fn drop(&mut self) {
            self.window.destroy();
        }
    }

    fn facts(label: &str, size: Option<u64>) -> JobFileFacts {
        JobFileFacts { label: JobItemLabel(label.to_owned()), kind: JobFileKind::File, path: None, size, modified: size.map(|_| JobTimestamp { seconds: 0, nanos: 0 }) }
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
        let entered = |for_all| GnomeJobEntered { for_all, password: "p".to_owned(), keep_both: None };
        let asked = |kind| GnomeJobAsked { kind, left: GnomeJobQuestionLeft::SetsAside };
        let said = |kind, says, for_all| reply_of(asked(kind), Some(GnomeAlertAnswer::AnswerJob(says)), entered(for_all));

        for (for_all, scope) in [(false, ThisOne), (true, AllOfThisKind)] {
            let kind = GnomeJobQuestionKind::NameTaken;
            assert_eq!(said(kind, Says::Skip, for_all), conflict(JobConflictChoice::Skip, scope));
            assert_eq!(said(kind, Says::KeepBoth, for_all), conflict(JobConflictChoice::KeepBoth, scope));
            assert_eq!(said(kind, Says::Replace, for_all), conflict(JobConflictChoice::Overwrite, scope));
            let kind = GnomeJobQuestionKind::EntryFailed;
            assert_eq!(said(kind, Says::Skip, for_all), failed(JobEntryFailedChoice::Skip, scope));
            assert_eq!(said(kind, Says::TryAgain, for_all), failed(JobEntryFailedChoice::Retry, scope));
            assert_eq!(said(kind, Says::StopJob, for_all), GnomeJobReply::StopJob);
            assert_eq!(said(GnomeJobQuestionKind::NameTaken, Says::StopJob, for_all), GnomeJobReply::StopJob);
        }
        let kind = GnomeJobQuestionKind::Password;
        assert_eq!(said(kind, Says::Unlock, false), GnomeJobReply::Answer(JobPromptAnswer::Password { password: JobPassword("p".to_owned()), scope: AllOfThisKind }));
        assert_eq!(said(kind, Says::KeepLocked, false), dismissed);
        let kind = GnomeJobQuestionKind::GoAhead;
        assert_eq!([Says::GoAhead, Says::StopJob].map(|says| said(kind, says, false)), [GnomeJobReply::Answer(JobPromptAnswer::GoAhead), GnomeJobReply::StopJob]);
        for kind in [GnomeJobQuestionKind::NameTaken, GnomeJobQuestionKind::Password, GnomeJobQuestionKind::EntryFailed, GnomeJobQuestionKind::GoAhead] {
            assert_eq!(reply_of(asked(kind), None, entered(true)), GnomeJobReply::SetAside, "Escape, whatever is checked");
        }
    }

    /// The table of `GnomeKeepBothPlan`.
    #[test]
    fn what_replaces_keeps_both_while_that_is_open() {
        let asked = GnomeJobAsked { kind: GnomeJobQuestionKind::NameTaken, left: GnomeJobQuestionLeft::PressesItsButton };
        let said = |says, name: Option<&str>, for_all| {
            reply_of(asked, Some(GnomeAlertAnswer::AnswerJob(says)), GnomeJobEntered { for_all, password: String::new(), keep_both: name.map(ToOwned::to_owned) })
        };
        let named = |name: &str| GnomeJobReply::Answer(JobPromptAnswer::KeepBothAs { name: JobTypedName(name.to_owned()) });
        // Where a folder has the name it has a button of its own.
        assert_eq!(said(GnomeJobAnswer::KeepBoth, Some("b.txt"), false), named("b.txt"));
        assert_eq!(said(GnomeJobAnswer::KeepBoth, Some("b.txt"), true), conflict(JobConflictChoice::KeepBoth, JobPromptScope::AllOfThisKind));
        assert_eq!(said(GnomeJobAnswer::KeepBoth, None, false), conflict(JobConflictChoice::KeepBoth, JobPromptScope::ThisOne));
        let replaces = GnomeJobAnswer::Replace;
        assert_eq!(said(replaces, Some(""), false), conflict(JobConflictChoice::KeepBoth, JobPromptScope::ThisOne));
        assert_eq!(said(replaces, Some("b.txt"), false), named("b.txt"));
        assert_eq!(said(replaces, Some(" ../\n"), false), named(" ../\n"), "as it was typed: only the engine knows what can be");
        assert_eq!(said(replaces, Some("b.txt"), true), conflict(JobConflictChoice::KeepBoth, JobPromptScope::AllOfThisKind));
        assert_eq!(said(replaces, None, true), conflict(JobConflictChoice::Overwrite, JobPromptScope::AllOfThisKind));
        assert_eq!(said(GnomeJobAnswer::Skip, Some("b.txt"), false), conflict(JobConflictChoice::Skip, JobPromptScope::ThisOne));
        assert_eq!(said(GnomeJobAnswer::StopJob, Some("b.txt"), false), GnomeJobReply::StopJob);
    }

    #[gtk::test]
    fn a_name_that_is_taken_is_asked_about_with_both_files() {
        let asked = Asked::new(&JobPromptQuestion::Conflict { existing: facts("<b>R&D</b>\u{202E}_x", Some(1000)), incoming: facts("other", None), refused: None });
        let texts = asked.texts();
        assert!(texts.contains(&"Replace “<b>R&D</b>\u{FFFD}_x”?".to_owned()), "{texts:?}");
        let subtitle = texts.iter().find(|text| text.contains("1.0\u{a0}kB")).expect("the size");
        assert_eq!(subtitle.lines().count(), 2, "a line for each fact: {subtitle:?}");
        run_for(GUARD);
        assert_eq!(asked.focused(), asked.button("Skip").upcast::<gtk::Widget>(), "Return must cost as little as can be");

        asked.all::<gtk::CheckButton>()[0].set_active(true);
        asked.button("Replace").emit_clicked();
        assert_eq!(asked.replies.take(), [conflict(JobConflictChoice::Overwrite, JobPromptScope::AllOfThisKind)]);
    }

    /// It is not replaced, whatever is answered: so nothing says that it would be, and the question says what it is and where.
    #[gtk::test]
    fn a_folder_that_has_the_name_is_not_offered_to_be_replaced() {
        let named = |name: &str| GnomeJobReply::Answer(JobPromptAnswer::KeepBothAs { name: JobTypedName(name.to_owned()) });
        let folder = JobFileFacts { kind: JobFileKind::Folder, ..facts("a", None) };
        let question = JobPromptQuestion::Conflict { existing: folder, incoming: facts("a", Some(1)), refused: None };
        for (name, reply) in [(None, conflict(JobConflictChoice::KeepBoth, JobPromptScope::ThisOne)), (Some("b"), named("b"))] {
            let asked = Asked::new(&question);
            let texts = asked.texts();
            assert!(texts.contains(&"“a” Is a Folder".to_owned()), "{texts:?}");
            assert!(texts.contains(&"Exporting “a.zip”\n\nA folder with this name is already in “Backup {free}”. It stays as it is.".to_owned()), "{texts:?}");
            assert!(!texts.iter().any(|text| text.contains("eplac")), "{texts:?}");
            run_for(GUARD);
            assert_eq!(asked.focused(), asked.button("Skip").upcast::<gtk::Widget>());
            assert_eq!(asked.dialog().unwrap().default_widget(), None);
            if let Some(name) = name {
                asked.all::<gtk::Expander>().remove(0).set_expanded(true);
                asked.all::<gtk::Entry>().remove(0).set_text(name);
                asked.settle();
                assert_eq!(asked.dialog().unwrap().default_widget(), Some(asked.button("Keep Both").upcast()), "Return in the entry keeps both");
            }
            asked.button("Keep Both").emit_clicked();
            assert_eq!(asked.replies.take(), [reply]);
        }
    }

    /// Each doubt in its own words, with its numbers as the desktop writes them (0036 section 4).
    #[gtk::test]
    fn whether_to_go_ahead_is_asked_with_the_numbers() {
        let folders = |is_all| JobDoubt::ManyUnlistedFolders { entries: 200, folders: 380, is_all };
        let room = |free_files, free_bytes| JobDoubt::NotEnoughRoom { files: 200, folders: 380, bytes: Some(1_600_000_000), free_files, free_bytes };
        for (doubt, heading, says) in [
            (folders(true), "Make 380 Folders?", ["200 items", "make 380 folders"]),
            (folders(false), "Make More Than 380 Folders?", ["first 200 items", "more than 380 folders"]),
            (room(None, Some(900_000_000)), "Not Enough Space", ["takes 1.6\u{a0}GB", "“Backup {free}” has 900.0\u{a0}MB free"]),
            (room(Some(262), None), "Too Many Files for the Disk", ["makes 580 files", "room for 262 more"]),
        ] {
            let asked = Asked::new(&JobPromptQuestion::GoAhead { doubt });
            let texts = asked.texts();
            assert!(texts.iter().any(|text| text == heading), "{texts:?}");
            let body = texts.iter().find(|text| text.contains("“a.zip”")).unwrap_or_else(|| panic!("{texts:?}")).clone();
            // Which job it is, always and first, and in no sentence (0051 section 2).
            assert!(body.starts_with("Exporting “a.zip”\n\n") && body.matches("Exporting").count() == 1, "{body:?}");
            for part in says {
                assert!(body.contains(part), "{part:?} is not in {body:?}");
            }
            assert_eq!(asked.focused(), asked.button("Cancel").upcast::<gtk::Widget>(), "Return costs nothing");
            let goes_on = asked.button("Export Anyway");
            assert_eq!(goes_on.label().as_deref(), Some("_Export Anyway"), "whole, and with its access key");
            goes_on.emit_clicked();
            assert_eq!(asked.replies.take(), [GnomeJobReply::Answer(JobPromptAnswer::GoAhead)]);
        }
    }

    /// Where the text counts by 1 it is another text, and nowhere else (0036, amendment 38).
    #[gtk::test]
    fn one_item_is_not_asked_about_as_several() {
        let folders = |entries, is_all| JobDoubt::ManyUnlistedFolders { entries, folders: 380, is_all };
        // Of files and folders together.
        let room = |files| JobDoubt::NotEnoughRoom { files, folders: 0, bytes: None, free_files: Some(0), free_bytes: None };
        let words = GnomeWording { phrases: &[], messages: &[] };
        let plan = &PLAN.go_ahead;
        for (doubt, planned) in [
            (folders(1, true), &plan.body_of_one),
            (folders(2, true), plan.dialog.body.as_ref().unwrap()),
            (folders(1, false), plan.so_far.body_of_one.as_ref().unwrap()),
            (folders(2, false), &plan.so_far.body),
            (room(1), plan.lacks_files.body_of_one.as_ref().unwrap()),
            (room(2), &plan.lacks_files.body),
        ] {
            let asked = Asked::new(&JobPromptQuestion::GoAhead { doubt });
            let body = asked.texts().into_iter().find(|text| text.contains("“a.zip”")).unwrap();
            let expected = [(PlanArgument::WorkedOn, "a.zip"), (PlanArgument::Destination, "Backup {free}"), (PlanArgument::ItemCount, "2"), (PlanArgument::Folders, "380"), (PlanArgument::Needed, "2"), (PlanArgument::Free, "0")];
            assert_eq!(body, format!("Exporting “a.zip”\n\n{}", fill(&words.message(planned), &expected)), "{doubt:?}");
            assert!(!body.contains(" 1 "), "{body}");
        }
    }

    /// It may come under the hands of somebody who types, and Escape is among what they may press.
    #[gtk::test]
    fn a_name_that_is_taken_takes_no_answer_at_first() {
        // Longer than it is planned, so that a slow machine presses the key in time.
        const LONG: Duration = Duration::from_secs(8);
        let mut plan = PLAN.clone();
        plan.name_taken.unanswerable_for_ms = LONG.as_millis() as u32;
        let since = Instant::now();
        let asked = Asked::as_planned(&JobPromptQuestion::Conflict { existing: facts("a", None), incoming: facts("a", None), refused: None }, Box::leak(Box::new(plan)));
        let usable = || ["Cancel", "Skip", "Replace"].map(|words| asked.button(words).is_sensitive()).into_iter().chain([asked.all::<gtk::CheckButton>()[0].is_sensitive()]).collect::<Vec<_>>();
        assert_eq!(usable(), [false; 4]);
        press("Escape");
        asked.tell_its_window_to_close();
        assert_eq!(usable(), [false; 4], "the time is not over");
        assert!(asked.dialog().is_some() && asked.has_its_window() && asked.replies.borrow().is_empty());

        run_for((LONG + Duration::from_millis(300)).saturating_sub(since.elapsed()));
        assert_eq!(usable(), [true; 4]);
        press("Escape");
        assert_eq!(asked.replies.take(), [GnomeJobReply::StopJob], "Escape presses Cancel");
    }

    #[gtk::test]
    fn both_are_kept_with_a_name_or_without() {
        let named = |name: &str| GnomeJobReply::Answer(JobPromptAnswer::KeepBothAs { name: JobTypedName(name.to_owned()) });
        // What is entered, whether it is for all, and what comes of it.
        for (name, for_all, reply) in [
            ("", false, conflict(JobConflictChoice::KeepBoth, JobPromptScope::ThisOne)),
            ("b.txt", false, named("b.txt")),
            ("b.txt", true, conflict(JobConflictChoice::KeepBoth, JobPromptScope::AllOfThisKind)),
        ] {
            let asked = Asked::name_taken(None);
            let (expander, third) = (asked.all::<gtk::Expander>().remove(0), asked.third());
            assert!(!expander.is_expanded() && third.has_css_class("destructive-action"));
            expander.set_expanded(true);
            asked.settle();
            let third = asked.third();
            assert_eq!(third.label().as_deref().map(|label| label.replace('_', "")).as_deref(), Some("Keep Both"));
            assert!(!third.has_css_class("destructive-action"), "nothing is destroyed by keeping both");

            let entry = asked.all::<gtk::Entry>().remove(0);
            assert!(asked.focused().is_ancestor(&entry), "who opens it wants to type");
            assert_eq!(entry.placeholder_text().as_deref(), Some("Chosen automatically"));
            entry.set_text(name);
            let check = asked.all::<gtk::CheckButton>().remove(0);
            check.set_active(for_all);
            assert_eq!(entry.is_sensitive(), !for_all, "one name cannot serve two files");
            asked.settle();
            assert_eq!(asked.focused().is_ancestor(&entry), !for_all, "something has to have the keyboard");
            third.emit_clicked();
            assert_eq!(asked.replies.take(), [reply]);
        }

        // Opened and closed again it replaces, and looks like it.
        let asked = Asked::name_taken(None);
        let expander = asked.all::<gtk::Expander>().remove(0);
        expander.set_expanded(true);
        asked.all::<gtk::Entry>()[0].set_text("b.txt");
        expander.set_expanded(false);
        asked.settle();
        assert!(asked.button("Replace").has_css_class("destructive-action"));
        assert_eq!(asked.dialog().unwrap().default_widget(), None, "Return must never replace");
        asked.button("Replace").emit_clicked();
        assert_eq!(asked.replies.take(), [conflict(JobConflictChoice::Overwrite, JobPromptScope::ThisOne)]);
    }

    /// Return in the entry is as Files has it: it keeps both under what has been typed.
    #[gtk::test]
    fn return_in_the_entry_keeps_both() {
        let asked = Asked::name_taken(None);
        assert_eq!(asked.dialog().unwrap().default_widget(), None, "Return must never replace");
        asked.all::<gtk::Expander>().remove(0).set_expanded(true);
        let entry = asked.all::<gtk::Entry>().remove(0);
        entry.set_text("b.txt");
        asked.settle();
        entry.delegate().and_downcast::<gtk::Text>().expect("an entry has a text in it").emit_activate();
        asked.settle(); // A button that a key presses is seen to go down first.
        assert_eq!(asked.replies.take(), [GnomeJobReply::Answer(JobPromptAnswer::KeepBothAs { name: JobTypedName("b.txt".to_owned()) })]);
    }

    #[gtk::test]
    fn a_name_that_was_refused_is_there_again_with_the_reason() {
        let because = JobFailure { what: "“a/b” cannot be a name here, because of the “/”.".to_owned(), to: None, remedy: Some("Leave it out.".to_owned()), way_past: None };
        let asked = Asked::name_taken(Some(JobRefusedName { typed: JobTypedName("a/b".to_owned()), because }));
        assert!(asked.texts().contains(&"Exporting “a.zip”\n\n“a/b” cannot be a name here, because of the “/”.\n\nLeave it out.".to_owned()), "{:?}", asked.texts());
        let entry = asked.all::<gtk::Entry>().remove(0);
        assert_eq!(entry.text(), "a/b");
        assert!(asked.focused().is_ancestor(&entry), "it is there to be put right, and {:?} has the focus", asked.focused());
        entry.set_text("a b");
        asked.button("Keep Both").emit_clicked();
        assert_eq!(asked.replies.take(), [GnomeJobReply::Answer(JobPromptAnswer::KeepBothAs { name: JobTypedName("a b".to_owned()) })]);
    }

    /// As a window of its own it has the focus on the same button.
    #[gtk::test]
    fn without_a_window_the_same_response_has_the_focus() {
        adw::init().unwrap();
        let question = JobPromptQuestion::Conflict { existing: facts("a", Some(1)), incoming: facts("a", Some(1)), refused: None };
        let wording = GnomeWording { phrases: &[], messages: &[] };
        let known: Vec<_> = gtk::Window::list_toplevels();
        let replies: Rc<RefCell<Vec<_>>> = Rc::default();
        let heard = Rc::clone(&replies);
        let _alert = GnomeJobQuestion { question: &question, called: "Exporting “a.zip”".to_owned(), planned: Some(exporting()), archive: None, destination: None, plan: PLAN, wording }.put(None, move |reply| heard.borrow_mut().push(reply));
        run_for(GUARD + Duration::from_millis(300));
        let window = gtk::Window::list_toplevels().into_iter().find(|window| !known.contains(window)).and_downcast::<gtk::Window>().expect("a window of its own");
        assert_eq!(window.title().as_deref(), Some("Exporting “a.zip”"));
        let focused = GtkWindowExt::focus(&window).and_downcast::<gtk::Button>().expect("a button has the focus");
        assert_eq!(focused.label().map(|label| label.replace('_', "")).as_deref(), Some("Skip"));
        // The window is the question's own, and closing it is Escape.
        window.close();
        run_for(Duration::from_millis(300));
        assert_eq!(replies.take(), [GnomeJobReply::StopJob]);
        assert!(!gtk::Window::list_toplevels().contains(window.upcast_ref()));
    }

    /// Whatever it asks, and however often: nothing is answered, and nothing that was entered is lost (0049).
    #[gtk::test]
    fn a_window_that_is_told_to_close_stays_with_its_question() {
        for (whose, asked) in Asked::each() {
            let dialog = asked.dialog().unwrap();
            let entry = asked.all::<gtk::Text>().pop();
            if let Some(entry) = &entry {
                entry.set_text("typed");
            }
            for _ in 0..2 {
                asked.tell_its_window_to_close();
                assert_eq!((asked.dialog().as_ref(), asked.has_its_window()), (Some(&dialog), true), "{whose}");
                assert_eq!(*asked.replies.borrow(), [], "{whose}");
            }
            assert!(entry.is_none_or(|entry| entry.text() == "typed"), "{whose}");

            // A button gives its answer once and the dialog goes; and then the window at the first request.
            let first = asked.all::<gtk::Button>().into_iter().filter(|button| button.label().is_some_and(|label| ["Skip", "Keep Locked", "Cancel"].contains(&label.replace('_', "").as_str())));
            first.last().unwrap_or_else(|| panic!("{whose}: no such button")).emit_clicked();
            asked.settle();
            assert_eq!(asked.replies.borrow().len(), 1, "{whose}: {:?}", asked.replies);
            assert!(asked.dialog().is_none() && asked.has_its_window(), "{whose}");
            asked.tell_its_window_to_close();
            assert!(!asked.has_its_window(), "{whose}");
            assert_eq!(asked.replies.borrow().len(), 1, "{whose}");
        }
    }

    #[gtk::test]
    fn escape_says_once_what_the_plan_has_for_it() {
        let says = [GnomeJobReply::StopJob, GnomeJobReply::Answer(JobPromptAnswer::Dismissed), GnomeJobReply::SetAside, GnomeJobReply::StopJob];
        for ((whose, asked), says) in Asked::each().zip(says) {
            press("Escape");
            assert_eq!(asked.replies.take(), [says], "{whose}");
            assert!(asked.dialog().is_none() && asked.has_its_window(), "{whose}");
        }
        // Also from an entry, where nothing else wants the key.
        let asked = Asked::name_taken(None);
        asked.all::<gtk::Expander>().remove(0).set_expanded(true);
        asked.settle();
        press("Escape");
        assert_eq!(asked.replies.take(), [GnomeJobReply::StopJob]);
    }

    /// As an input method does while it is composing. In the capture phase our Escape would come first, and stop the job.
    #[gtk::test]
    fn escape_belongs_to_what_takes_it_in_an_entry() {
        let asked = Asked::name_taken(None);
        asked.all::<gtk::Expander>().remove(0).set_expanded(true);
        asked.settle();
        let composing = gtk::EventControllerKey::new();
        let taken = Rc::new(Cell::new(0));
        let takes = Rc::clone(&taken);
        composing.connect_key_pressed(move |_, key, _, _| {
            if key != gtk::gdk::Key::Escape {
                return glib::Propagation::Proceed;
            }
            takes.set(takes.get() + 1);
            glib::Propagation::Stop
        });
        asked.all::<gtk::Entry>().remove(0).delegate().unwrap().add_controller(composing);
        press("Escape");
        assert_eq!((taken.get(), asked.replies.take()), (1, vec![]));
        assert!(asked.dialog().is_some());
    }

    /// The other value of the field: the window is to go, and the question is not answered.
    #[gtk::test]
    fn a_window_can_be_planned_to_go_without_its_question() {
        let mut plan = PLAN.clone();
        plan.window_asked_to_close.does = GnomeWindowAskedToClose::GoesWithoutItsQuestion;
        let doubt = JobDoubt::ManyUnlistedFolders { entries: 200, folders: 380, is_all: true };
        let mut asked = Asked::as_planned(&JobPromptQuestion::GoAhead { doubt }, Box::leak(Box::new(plan)));
        asked.tell_its_window_to_close();
        assert_eq!(asked.replies.take(), [GnomeJobReply::CloseWindow]);
        // The window then goes as it does when Quit closes it.
        drop(asked.alert.take());
        asked.settle();
        assert!(asked.dialog().is_none());
        assert_eq!(asked.replies.take(), []);
    }

    /// Withdrawn between the request and its answer, it says nothing.
    #[gtk::test]
    fn a_question_that_has_gone_does_not_have_its_window_go() {
        let mut plan = PLAN.clone();
        plan.window_asked_to_close.does = GnomeWindowAskedToClose::GoesWithoutItsQuestion;
        let mut asked = Asked::as_planned(&JobPromptQuestion::Password { for_entry: None, attempt: 1 }, Box::leak(Box::new(plan)));
        asked.window.close();
        drop(asked.alert.take());
        asked.settle();
        assert_eq!(asked.replies.take(), []);
    }

    #[gtk::test]
    fn leaving_is_no_choice_and_taking_it_down_no_answer() {
        let error = JobFailure { what: "The disk is full.".to_owned(), to: None, remedy: None, way_past: None };
        let question = JobPromptQuestion::EntryFailed { entry: JobItemLabel("b.txt".to_owned()), error };
        let mut asked = Asked::new(&question);
        asked.all::<gtk::CheckButton>()[0].set_active(true);
        press("Escape");
        assert_eq!(asked.replies.take(), [GnomeJobReply::SetAside]);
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

        // Escape presses "Keep Locked", and the job goes on without.
        let left = Asked::new(&JobPromptQuestion::Password { for_entry: None, attempt: 1 });
        press("Escape");
        assert_eq!(left.replies.take(), [GnomeJobReply::Answer(JobPromptAnswer::Dismissed)]);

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

    /// 0065 section 4.
    #[gtk::test]
    fn whatever_the_words_of_a_question_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;
        use diogenes_plan::gnome::GnomeGoAheadWords;
        use crate::wording::in_slots::{label_of, message_of};

        let mut plan = PLAN.clone();
        let taken = &mut plan.name_taken;
        for dialog in [&mut taken.dialog, &mut plan.name_taken_by_a_folder.dialog] {
            (dialog.heading, dialog.body) = (label_of(&Slot::HEADING_OF_A_TAKEN_NAME), Some(message_of(&Slot::TEXT_OF_A_TAKEN_NAME)));
        }
        (taken.about, taken.size, taken.modified) = (label_of(&Slot::JOB_THAT_ASKS), label_of(&Slot::SIZE_OF_A_FILE), label_of(&Slot::AGE_OF_A_FILE));
        let password = &mut plan.password;
        (password.dialog.heading, password.dialog.body) = (label_of(&Slot::GNOME_HEADING_FOR_A_PASSWORD), Some(message_of(&Slot::QUESTION_FOR_A_PASSWORD)));
        password.body_after_a_wrong_one = message_of(&Slot::QUESTION_FOR_A_PASSWORD);
        plan.entry_failed.dialog.heading = label_of(&Slot::HEADING_OF_A_FAILED_ITEM);
        let go_ahead = &mut plan.go_ahead;
        (go_ahead.about, go_ahead.dialog.heading, go_ahead.dialog.body) = (label_of(&Slot::JOB_THAT_ASKS), label_of(&Slot::HEADING_OF_MANY_FOLDERS), Some(message_of(&Slot::TEXT_OF_MANY_FOLDERS)));
        go_ahead.body_of_one = message_of(&Slot::TEXT_OF_MANY_FOLDERS_OF_ONE);
        for (words, heading, body, of_one) in [
            (&mut go_ahead.so_far, &Slot::HEADING_OF_MANY_FOLDERS, &Slot::TEXT_OF_MANY_FOLDERS, &Slot::TEXT_OF_MANY_FOLDERS_OF_ONE),
            (&mut go_ahead.lacks_bytes, &Slot::HEADING_OF_TOO_LITTLE_ROOM, &Slot::TEXT_OF_TOO_LITTLE_ROOM, &Slot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
            (&mut go_ahead.lacks_files, &Slot::HEADING_OF_TOO_LITTLE_ROOM, &Slot::TEXT_OF_TOO_LITTLE_ROOM, &Slot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
        ] {
            *words = GnomeGoAheadWords { heading: label_of(heading), body: message_of(body), body_of_one: Some(message_of(of_one)) };
        }
        let plan: &'static GnomeJobQuestionsPlan = Box::leak(Box::new(plan));

        let conflict = |kind| JobPromptQuestion::Conflict { existing: JobFileFacts { kind, ..facts("a", Some(1)) }, incoming: facts("a", Some(1)), refused: None };
        let password = |for_entry, attempt| JobPromptQuestion::Password { for_entry, attempt };
        let failure = JobFailure { what: "The disk is full.".to_owned(), to: None, remedy: None, way_past: None };
        let mut questions = vec![conflict(JobFileKind::File), conflict(JobFileKind::Folder), password(None, 1), password(Some(JobItemLabel("b.txt".to_owned())), 2), JobPromptQuestion::EntryFailed { entry: JobItemLabel("b.txt".to_owned()), error: failure }];
        for count in [1, 200] {
            questions.extend([true, false].map(|is_all| JobPromptQuestion::GoAhead { doubt: JobDoubt::ManyUnlistedFolders { entries: count, folders: 380, is_all } }));
            questions.extend([(None, Some(9)), (Some(0), None)].map(|(free_files, free_bytes)| JobPromptQuestion::GoAhead { doubt: JobDoubt::NotEnoughRoom { files: count, folders: 0, bytes: Some(1_600_000), free_files, free_bytes } }));
        }
        for question in questions {
            let texts = Asked::as_planned(&question, plan).texts().join("\n").replace("Backup {free}", "Backup");
            assert!(["a.zip", "b.txt"].iter().any(|name| texts.contains(name)) && !texts.contains('{'), "{question:?}: {texts}");
        }
    }
}
