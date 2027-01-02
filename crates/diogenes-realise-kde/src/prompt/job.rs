//! The questions of a running job, in KDE's own dialogs (0008 §3; 0012 C5.2; 0018 item 4).
//!
//! **What each result of a dialog means to a job is in four functions here and nowhere else**:
//! [`reply_to_name_taken`], [`reply_to_password`] and [`reply_to_entry_failed`]. They are the
//! tables that `KdeNameTakenPlan` and the two others have in their documentation. Whether to go ahead
//! is asked with a message box, which KDE has no other dialog for: [`reply_to_go_ahead`].

use diogenes_kde_toolkit::{
    KdeDialogParent, KdeIncomingFile, KdeMimeDatabase, KdeNameHolder, KdeNoticeKind, KdeNoticeTitle, KdeQtObjectGone, KdeQtParented, KdeRenameDialogResult, KdeSkipDialogResult, KdeUiThread, new_notice_dialog, new_password_dialog, new_rename_dialog, new_skip_dialog, qt, scheme_of_archives,
};
use diogenes_plan::kde::{KdeGoAheadPlan, KdeGoAheadWords, KdeJobPlan, KdeJobPasswordPlan, KdeJobQuestionCancel, KdeJobQuestionsPlan, KdeMessageBoxText, KdeNameTakenSource};
use diogenes_plan::PlanArgument;
use diogenes_store::job::{
    JobConflictChoice, JobDoubt, JobEntryFailedChoice, JobFileFacts, JobItemLabel, JobPassword, JobPromptAnswer, JobPromptQuestion, JobPromptScope, JobRefusedName, JobRoomLacking, JobTypedName, JobWirePath,
};
use diogenes_store::{CellValue, DocumentLocation, PromptAnswer, legible_text};

use super::message_box::new_message_box_saying;
use crate::collection::KdeCellFormat;
use crate::page::KdePageTitle;
use crate::wording::{KdeWording, failure_in_words, fill, report};

/// For what is inside an archive that KDE does not go into, or not as we do. No KIO worker has this name.
const IN_AN_ARCHIVE: &str = "archive";

/// What a person has said to a job's question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum KdeJobReply {
    Answer(JobPromptAnswer),
    /// Not an answer, but the end of the job, and of the question with it.
    StopJob,
}

impl From<KdeJobQuestionCancel> for KdeJobReply {
    fn from(cancel: KdeJobQuestionCancel) -> Self {
        match cancel {
            KdeJobQuestionCancel::StopJob => Self::StopJob,
            KdeJobQuestionCancel::Dismiss => Self::Answer(JobPromptAnswer::Dismissed),
        }
    }
}

fn reply_to_name_taken(result: KdeRenameDialogResult, cancel: KdeJobQuestionCancel) -> KdeJobReply {
    let conflict = |choice, scope| KdeJobReply::Answer(JobPromptAnswer::Conflict { choice, scope });
    match result {
        KdeRenameDialogResult::Skip => conflict(JobConflictChoice::Skip, JobPromptScope::ThisOne),
        KdeRenameDialogResult::AutoSkip => conflict(JobConflictChoice::Skip, JobPromptScope::AllOfThisKind),
        KdeRenameDialogResult::Overwrite => conflict(JobConflictChoice::Overwrite, JobPromptScope::ThisOne),
        KdeRenameDialogResult::OverwriteAll => conflict(JobConflictChoice::Overwrite, JobPromptScope::AllOfThisKind),
        // As it was typed: only the engine knows what can be a name there.
        KdeRenameDialogResult::Rename { name } => KdeJobReply::Answer(JobPromptAnswer::KeepBothAs { name: JobTypedName(name) }),
        KdeRenameDialogResult::AutoRename => conflict(JobConflictChoice::KeepBoth, JobPromptScope::AllOfThisKind),
        KdeRenameDialogResult::Cancel => cancel.into(),
    }
}

/// `typed` is `None` if the dialog was cancelled.
fn reply_to_password(typed: Option<String>, cancel: KdeJobQuestionCancel) -> KdeJobReply {
    match typed {
        // Which entries it opens is found by trying, so there is nothing to ask about its reach.
        Some(typed) => KdeJobReply::Answer(JobPromptAnswer::Password { password: JobPassword(typed), scope: JobPromptScope::AllOfThisKind }),
        None => cancel.into(),
    }
}

fn reply_to_entry_failed(result: KdeSkipDialogResult, cancel: KdeJobQuestionCancel) -> KdeJobReply {
    let failed = |choice, scope| KdeJobReply::Answer(JobPromptAnswer::EntryFailed { choice, scope });
    match result {
        KdeSkipDialogResult::Retry => failed(JobEntryFailedChoice::Retry, JobPromptScope::ThisOne),
        KdeSkipDialogResult::Skip => failed(JobEntryFailedChoice::Skip, JobPromptScope::ThisOne),
        KdeSkipDialogResult::AutoSkip => failed(JobEntryFailedChoice::Skip, JobPromptScope::AllOfThisKind),
        KdeSkipDialogResult::Cancel => cancel.into(),
    }
}

fn reply_to_go_ahead(answer: &PromptAnswer, cancel: KdeJobQuestionCancel) -> KdeJobReply {
    match answer {
        PromptAnswer::Proceed => KdeJobReply::Answer(JobPromptAnswer::GoAhead),
        _ => cancel.into(),
    }
}

/// What a question of a job is put with, beside the question.
#[derive(Debug)]
pub(super) struct KdeJobAsking<'a> {
    pub(super) ui: KdeUiThread,
    pub(super) wording: KdeWording,
    pub(super) plan: &'static KdeJobQuestionsPlan,
    /// How the plan has the jobs of its operation. `None` for one that is not declared as a job.
    pub(super) planned: Option<&'static KdeJobPlan>,
    /// What the job works on.
    pub(super) archive: Option<&'a DocumentLocation>,
    /// The folder it writes to.
    pub(super) destination: Option<&'a JobWirePath>,
    /// Other programs may read other files in it, and KDE's worker for archives is one.
    pub(super) is_in_doubt: bool,
    pub(super) parent: KdeDialogParent<'a>,
}

impl KdeJobAsking<'_> {
    /// Why the name that was typed last cannot be, in a box that comes before the dialog, since that has no
    /// place for it. Not shown yet. `read` runs once.
    pub(super) fn refusal(&self, refused: &JobRefusedName, read: impl FnOnce(KdeUiThread) + 'static) -> Result<KdeQtParented<qt::QDialog>, KdeQtObjectGone> {
        let title = self.wording.plain(&self.plan.name_taken.refused_title);
        new_notice_dialog(self.ui, self.parent, KdeNoticeKind::Error, KdeNoticeTitle::Ours(&title), &failure_in_words(&refused.because), &[], read)
    }

    /// The dialog, not shown yet. `replied` runs once. What is [refused](Self::refusal) it does not say.
    pub(super) fn dialog(&self, question: &JobPromptQuestion, replied: impl FnOnce(KdeJobReply) + 'static) -> Result<KdeQtParented<qt::QDialog>, KdeQtObjectGone> {
        match question {
            JobPromptQuestion::Conflict { existing, incoming, refused: _ } => self.name_taken(existing, incoming, replied),
            JobPromptQuestion::Password { for_entry, attempt } => self.password(for_entry.as_ref(), *attempt, replied),
            JobPromptQuestion::EntryFailed { entry, error } => {
                let cancel = self.plan.entry_failed.cancel;
                let text = format!("{}\n{}", legible_text(&entry.0), failure_in_words(error));
                new_skip_dialog(self.ui, self.parent, &text, move |_ui, result| replied(reply_to_entry_failed(result, cancel)))
            }
            JobPromptQuestion::GoAhead { doubt } => self.go_ahead(*doubt, replied),
        }
    }

    fn name_taken(&self, existing: &JobFileFacts, incoming: &JobFileFacts, replied: impl FnOnce(KdeJobReply) + 'static) -> Result<KdeQtParented<qt::QDialog>, KdeQtObjectGone> {
        // Never the staged file, which is where nobody has put anything.
        let document = self.archive.map(|archive| KdePageTitle::of(archive).location).unwrap_or_default();
        let source = format!("{document}/{}", legible_text(&incoming.label.0));
        // KDE looks for the file by the very path that it shows. If a name has to be shown
        // otherwise than it is, then its size and date are not found and are not shown.
        let taken = existing.path.as_ref().map(|path| path.os.to_string_lossy()).unwrap_or_else(|| existing.label.0.clone());
        let plan = &self.plan.name_taken;
        let scheme = match plan.source {
            KdeNameTakenSource::InTheArchive => {
                let name = self.archive.map(|archive| KdePageTitle::of(archive).name).filter(|_| !self.is_in_doubt);
                name.and_then(|name| scheme_of_archives(self.ui, &KdeMimeDatabase::new(self.ui).type_of_name(&name).name)).unwrap_or_else(|| IN_AN_ARCHIVE.to_owned())
            }
            // There is nothing below a file, so KDE finds nothing there, and shows none of what the document itself is.
            KdeNameTakenSource::UnderTheDocument => "file".to_owned(),
        };
        let file = KdeIncomingFile { scheme: &scheme, path: &source, size: incoming.size };
        let taken = legible_text(&taken);
        let (title, holder) = if existing.kind.can_be_replaced() {
            (&plan.title, KdeNameHolder::File(&taken))
        } else {
            let times = incoming.modified.zip(existing.modified).map(|(comes, is_there)| [comes.seconds, is_there.seconds]);
            (&self.plan.name_taken_by_a_folder.title, KdeNameHolder::Folder { path: &taken, times })
        };
        new_rename_dialog(self.ui, self.parent, &self.wording.plain(title), file, holder, move |_ui, result| {
            replied(reply_to_name_taken(result, plan.cancel));
        })
    }

    /// What a person calls it.
    fn worked_on(&self) -> Option<String> {
        self.archive.map(|archive| KdePageTitle::of(archive).name)
    }

    /// The table of `KdeGoAheadPlan`.
    fn go_ahead(&self, doubt: JobDoubt, replied: impl FnOnce(KdeJobReply) + 'static) -> Result<KdeQtParented<qt::QDialog>, KdeQtObjectGone> {
        let plan = &self.plan.go_ahead;
        let format = KdeCellFormat::new(self.ui);
        let is_called = [self.planned.map(|planned| self.wording.plain(&planned.activity)), self.worked_on(), self.destination.map(|folder| legible_text(&folder.last_name_lossy()).into_owned())];
        let (title, text) = said_of_a_doubt(plan, self.wording, doubt, is_called, |number| format.text(CellValue::Count(number)), |bytes| format.text(CellValue::ByteCount(bytes)));
        // The store has nobody asked about a job whose operation does not say what this button is called (0051 section 1).
        let go_on = self.planned.and_then(|planned| planned.go_on.as_ref());
        if go_on.is_none() {
            report("nothing in the plan says what the button is called that goes on with a job. This is a mistake in the resolver or in an override.");
        }
        new_message_box_saying(self.ui, self.wording, &plan.message_box, [&title, &text], go_on, self.parent, move |answer| replied(reply_to_go_ahead(&answer, plan.cancel)))
    }

    fn password(&self, for_entry: Option<&JobItemLabel>, attempt: u32, replied: impl FnOnce(KdeJobReply) + 'static) -> Result<KdeQtParented<qt::QDialog>, KdeQtObjectGone> {
        let plan = &self.plan.password;
        let prompt = asked_for_a_password(plan, self.wording, for_entry.map(|entry| legible_text(&entry.0).into_owned()), self.worked_on());
        let refusal = (attempt > 1).then(|| self.wording.message(&plan.after_a_wrong_one));
        new_password_dialog(self.ui, self.parent, &prompt, refusal.as_deref(), move |_ui, typed| {
            replied(reply_to_password(typed, plan.cancel));
        })
    }
}

/// The title and the text of the table of `KdeGoAheadPlan`. What `is_called` are the job's activity, what it works on, and where to.
fn said_of_a_doubt(plan: &'static KdeGoAheadPlan, wording: KdeWording, doubt: JobDoubt, is_called: [Option<String>; 3], count: impl Fn(u64) -> String, size: impl Fn(u64) -> String) -> (String, String) {
    // Which words, the number that they count by, and the numbers in them.
    let (instead, counts_by, numbers) = match doubt {
        JobDoubt::ManyUnlistedFolders { entries, folders, is_all } => ((!is_all).then_some(&plan.so_far), Some(entries), [(PlanArgument::ItemCount, count(entries)), (PlanArgument::Folders, count(folders))]),
        JobDoubt::NotEnoughRoom { files, folders, bytes, free_files, free_bytes } => match JobRoomLacking::of(files, folders, bytes, free_files, free_bytes) {
            Some(JobRoomLacking::Bytes { needed, free }) => (Some(&plan.lacks_bytes), None, [(PlanArgument::Needed, size(needed)), (PlanArgument::Free, size(free))]),
            Some(JobRoomLacking::Files { needed, free }) => (Some(&plan.lacks_files), Some(needed), [(PlanArgument::Needed, count(needed)), (PlanArgument::Free, count(free))]),
            // The engine asks by the same function, so that nobody should see this.
            None => {
                report(format_args!("a job asks whether there is enough room, and by its own numbers there is ({doubt:?}); the question is put without them. This is a mistake in the engine."));
                (Some(&plan.lacks_bytes), None, [(PlanArgument::Needed, "?".to_owned()), (PlanArgument::Free, "?".to_owned())])
            }
        },
    };
    let [activity, worked_on, destination] = is_called;
    let value_of = |argument| match argument {
        PlanArgument::Activity => activity.clone(),
        PlanArgument::WorkedOn => worked_on.clone(),
        PlanArgument::Destination => destination.clone(),
        _ => numbers.iter().find(|(number, _)| *number == argument).map(|(_, text)| text.clone()),
    };
    let (title, text) = words_of_go_ahead(plan, wording, instead, counts_by);
    (fill(&title, value_of), fill(&text, value_of))
}

/// What is asked for the password of `item`, or of all of it if that is none.
fn asked_for_a_password(plan: &KdeJobPasswordPlan, wording: KdeWording, item: Option<String>, worked_on: Option<String>) -> String {
    let prompt = if item.is_some() { &plan.prompt_for_entry } else { &plan.prompt_for_the_whole };
    fill(&wording.message(prompt), |argument| match argument {
        PlanArgument::Item => item.clone(),
        PlanArgument::WorkedOn => worked_on.clone(),
        _ => None,
    })
}

/// The title and the text, with the names of their arguments still in them. "Extracting 1 items" is neither. The text is two
/// paragraphs, each whole: which job it is, and what is the matter with it.
fn words_of_go_ahead(plan: &KdeGoAheadPlan, wording: KdeWording, instead: Option<&KdeGoAheadWords>, counts_by: Option<u64>) -> (String, String) {
    let is_one = counts_by == Some(1);
    let (title, text) = match (instead, &plan.message_box.text) {
        (Some(words), _) => (wording.plain(&words.title), wording.message(words.text_of_one.as_ref().filter(|_| is_one).unwrap_or(&words.text))),
        (None, _) if is_one => (wording.plain(&plan.message_box.title), wording.message(&plan.text_of_one)),
        (None, KdeMessageBoxText::Message(message)) => (wording.plain(&plan.message_box.title), wording.message(message)),
        (None, KdeMessageBoxText::Heading(heading)) => (wording.plain(&plan.message_box.title), wording.plain(heading)),
    };
    (title, format!("{}\n\n{text}", wording.plain(&plan.about)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wording::in_slots::{assert_filled, label_of, message_of};
    use crate::toy_plans::written::KDE_PLAN as PLAN;

    #[test]
    fn one_thing_that_makes_much_is_not_asked_about_as_several() {
        let (plan, wording) = (&PLAN.job_questions.go_ahead, KdeWording { phrases: &[], messages: &[] });
        let text = |instead, counts_by| {
            let (_, text) = words_of_go_ahead(plan, wording, instead, counts_by);
            text.strip_prefix("{activity} “{worked_on}”\n\n").expect("which job it is, above whichever text it is (0051 section 2)").to_owned()
        };
        assert_eq!(text(None, Some(1)), wording.message(&plan.text_of_one));
        assert_ne!(text(None, Some(2)), text(None, Some(1)));
        assert_eq!(text(Some(&plan.lacks_files), Some(1)), wording.message(plan.lacks_files.text_of_one.as_ref().expect("it counts files")));
        assert_eq!(text(Some(&plan.lacks_bytes), None), wording.message(&plan.lacks_bytes.text));
    }

    #[test]
    fn cancel_does_what_the_plan_says_and_nothing_else_stops_a_job() {
        let (stop, dismiss) = (KdeJobQuestionCancel::StopJob, KdeJobQuestionCancel::Dismiss);
        let dismissed = KdeJobReply::Answer(JobPromptAnswer::Dismissed);
        assert_eq!([stop, dismiss].map(|cancel| reply_to_name_taken(KdeRenameDialogResult::Cancel, cancel)), [KdeJobReply::StopJob, dismissed.clone()]);
        assert_eq!([stop, dismiss].map(|cancel| reply_to_password(None, cancel)), [KdeJobReply::StopJob, dismissed.clone()]);
        assert_eq!([stop, dismiss].map(|cancel| reply_to_entry_failed(KdeSkipDialogResult::Cancel, cancel)), [KdeJobReply::StopJob, dismissed.clone()]);
        assert_eq!([stop, dismiss].map(|cancel| reply_to_go_ahead(&PromptAnswer::Dismissed, cancel)), [KdeJobReply::StopJob, dismissed]);
        assert_eq!(reply_to_go_ahead(&PromptAnswer::Proceed, stop), KdeJobReply::Answer(JobPromptAnswer::GoAhead));

        for result in [KdeRenameDialogResult::Skip, KdeRenameDialogResult::AutoSkip, KdeRenameDialogResult::Overwrite, KdeRenameDialogResult::OverwriteAll, KdeRenameDialogResult::AutoRename] {
            assert!(matches!(reply_to_name_taken(result.clone(), stop), KdeJobReply::Answer(JobPromptAnswer::Conflict { .. })), "{result:?}");
        }
        let typed = |name: &str| reply_to_name_taken(KdeRenameDialogResult::Rename { name: name.to_owned() }, stop);
        assert_eq!(typed(".. "), KdeJobReply::Answer(JobPromptAnswer::KeepBothAs { name: JobTypedName(".. ".to_owned()) }));
        for result in [KdeSkipDialogResult::Retry, KdeSkipDialogResult::Skip, KdeSkipDialogResult::AutoSkip] {
            assert!(matches!(reply_to_entry_failed(result, stop), KdeJobReply::Answer(JobPromptAnswer::EntryFailed { .. })), "{result:?}");
        }
    }

    #[test]
    fn only_what_says_so_is_for_all() {
        let is_for_all = |reply| match reply {
            KdeJobReply::Answer(JobPromptAnswer::Conflict { scope, .. } | JobPromptAnswer::EntryFailed { scope, .. }) => scope == JobPromptScope::AllOfThisKind,
            other => panic!("{other:?}"),
        };
        let cancel = KdeJobQuestionCancel::StopJob;
        assert!(is_for_all(reply_to_name_taken(KdeRenameDialogResult::AutoSkip, cancel)) && is_for_all(reply_to_name_taken(KdeRenameDialogResult::OverwriteAll, cancel)));
        assert!(!is_for_all(reply_to_name_taken(KdeRenameDialogResult::Skip, cancel)) && !is_for_all(reply_to_name_taken(KdeRenameDialogResult::Overwrite, cancel)));
        assert!(is_for_all(reply_to_name_taken(KdeRenameDialogResult::AutoRename, cancel)));
        assert!(is_for_all(reply_to_entry_failed(KdeSkipDialogResult::AutoSkip, cancel)));
        assert!(!is_for_all(reply_to_entry_failed(KdeSkipDialogResult::Skip, cancel)) && !is_for_all(reply_to_entry_failed(KdeSkipDialogResult::Retry, cancel)));
    }

    /// 0065 section 4.
    #[test]
    fn whatever_the_words_of_a_question_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;

        let wording = KdeWording { phrases: &[], messages: &[] };
        let called = |name: &str| Some(name.to_owned());
        let password = KdeJobPasswordPlan {
            prompt_for_entry: message_of(&Slot::KDE_QUESTION_FOR_THE_PASSWORD_OF_AN_ITEM),
            prompt_for_the_whole: message_of(&Slot::KDE_QUESTION_FOR_THE_PASSWORD_OF_THE_WHOLE),
            ..PLAN.job_questions.password.clone()
        };
        assert_filled(&Slot::KDE_QUESTION_FOR_THE_PASSWORD_OF_AN_ITEM, &asked_for_a_password(&password, wording, called("b.txt"), called("a.zip")));
        assert_filled(&Slot::KDE_QUESTION_FOR_THE_PASSWORD_OF_THE_WHOLE, &asked_for_a_password(&password, wording, None, called("a.zip")));

        let of_folders = [Slot::HEADING_OF_MANY_FOLDERS, Slot::TEXT_OF_MANY_FOLDERS, Slot::TEXT_OF_MANY_FOLDERS_OF_ONE];
        let of_room = [Slot::HEADING_OF_TOO_LITTLE_ROOM, Slot::TEXT_OF_TOO_LITTLE_ROOM, Slot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE];
        let words = |[title, text, of_one]: &[Slot; 3]| KdeGoAheadWords { title: label_of(title), text: message_of(text), text_of_one: Some(message_of(of_one)) };
        let mut plan = PLAN.job_questions.go_ahead.clone();
        plan.about = label_of(&Slot::JOB_THAT_ASKS);
        (plan.message_box.title, plan.message_box.text, plan.text_of_one) = (label_of(&of_folders[0]), KdeMessageBoxText::Message(message_of(&of_folders[1])), message_of(&of_folders[2]));
        (plan.so_far, plan.lacks_bytes, plan.lacks_files) = (words(&of_folders), words(&of_room), words(&of_room));
        let plan: &'static KdeGoAheadPlan = Box::leak(Box::new(plan));
        for count in [1, 200] {
            let folders = [true, false].map(|is_all| (&of_folders, JobDoubt::ManyUnlistedFolders { entries: count, folders: 380, is_all }));
            let room = [(None, Some(9)), (Some(0), None)].map(|(free_files, free_bytes)| (&of_room, JobDoubt::NotEnoughRoom { files: count, folders: 0, bytes: Some(1_600_000), free_files, free_bytes }));
            for ([heading, slot, _], doubt) in folders.into_iter().chain(room) {
                let is_called = ["Exporting", "a.zip", "Backup"].map(called);
                let (title, text) = said_of_a_doubt(plan, wording, doubt, is_called, |number| number.to_string(), |bytes| format!("{bytes} B"));
                assert_filled(heading, &title);
                assert_filled(slot, &text);
            }
        }
    }
}
