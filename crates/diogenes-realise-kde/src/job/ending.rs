//! How a job ended, in words, and who is told where: `KdeJobEndingsPlan`.
//!
//! What a page of the job's document says is [`KdeJobEndMessage`](super::message::KdeJobEndMessage)'s to show. Here is what is said
//! where there is no such page, and all the words.

use diogenes_kde_toolkit::{KdeDialogMethods, KdeJobMethods, KdeLocaleFormat, KdeNoticeKind, KdeNoticeTitle, KdeUiThread, new_notice_dialog};
use diogenes_plan::kde::{KdeJobEndingsPlan, KdeJobReportPlan};
use diogenes_plan::PlanArgument;
use diogenes_store::job::{JobAccount, JobAccountClass, JobAccountCounts, JobAccountFate, JobAccountItem, JobEndStanding, JobId, JobInPlace};
use diogenes_store::{DocumentListing, StoreJobEnding, StoreJobState, StoreView, legible_text};

use crate::page::KdePageTitle;
use crate::shell::KdeShell;
use crate::wording::{KdeWording, failure_in_words, fill, report};

/// Says it over the window of the job's document, or by itself, and waits for nobody.
pub(super) fn tell_ending(ui: KdeUiThread, shell: &KdeShell, view: StoreView<'_>, id: JobId, job: &StoreJobState, ending: &StoreJobEnding) {
    if !is_wanted(view, id, job) {
        return;
    }
    let archive = KdePageTitle::of(&job.archive).name;
    let (kind, title, text) = match ending {
        StoreJobEnding::Completed { account, .. } => return tell_what_is_not_as_asked(ui, shell, view, id, job, *account),
        // What it had finished its page says, if it has one, and the log (0070 section 4).
        StoreJobEnding::Cancelled { left_behind: None, .. } => return,
        StoreJobEnding::Cancelled { in_place, left_behind: Some(left_behind) } => {
            let finished = in_place_in_words(&shell.plan.job_endings, shell.wording, *in_place, in_the_locale(ui));
            let text = finished.into_iter().chain([legible_text(left_behind).into_owned()]).collect::<Vec<_>>().join(" ");
            (KdeNoticeKind::Information, Some(shell.wording.title_about_worked_on(&shell.plan.job_endings.left_behind_title, &archive)), text)
        }
        StoreJobEnding::Failed(failure) => {
            let title = shell.wording.title_of_what_was_not_done(shell.plan, job.operation, &archive);
            if title.is_none() {
                report(format_args!("the plan has no job `{}`, so the box about one that failed cannot say what it was to do", job.operation.0));
            }
            (KdeNoticeKind::Error, title, failure_in_words(failure))
        }
    };
    // Its window shows another archive by now, or there is none.
    let text = shell.wording.about_a_thing(&shell.plan.job_endings.line, (PlanArgument::WorkedOn, &archive), text);
    put(ui, shell, job, kind, title.as_deref().map_or(KdeNoticeTitle::OfItsKind, KdeNoticeTitle::Ours), &text, &[]);
}

/// Of a job whose document has a window its page says it.
fn tell_what_is_not_as_asked(ui: KdeUiThread, shell: &KdeShell, view: StoreView<'_>, id: JobId, job: &StoreJobState, account: JobAccountCounts) {
    let has_a_page = job.document.is_some_and(|document| shell.window_of(document).is_some());
    match account.standing() {
        JobEndStanding::Plain => {}
        _ if has_a_page => {}
        // For Plasma, which shows what it was told last beside "Finished".
        JobEndStanding::AsChosen => {
            if let Some(kjob) = shell.jobs.with_view(id, |shown| shown.kjob.clone()) {
                let _ = kjob.say(ui, &in_sentences(&shell.plan.job_endings, shell.wording, account, in_the_locale(ui))); // Gone: it was shown.
            }
        }
        JobEndStanding::NeedsAttention => put_report(ui, shell, view, id, job, account),
    }
}

impl KdeShell {
    /// Shows which things a job did not do as asked, and why.
    pub(super) fn open_report(&self, ui: KdeUiThread, id: JobId) {
        self.store.with(|store| {
            let view = store.view();
            // Forgotten while its message was still there: then so is what there was to tell.
            if let Some((job, StoreJobEnding::Completed { account, .. })) = view.job(id).and_then(|job| Some((job, job.ending.as_ref()?))) {
                put_report(ui, self, view, id, job, *account);
            }
        });
    }
}

fn put_report(ui: KdeUiThread, shell: &KdeShell, view: StoreView<'_>, id: JobId, job: &StoreJobState, account: JobAccountCounts) {
    let endings = &shell.plan.job_endings;
    let archive = KdePageTitle::of(&job.archive).name;
    let text = about_what_a_report_is(&endings.report, shell.wording, &archive);
    let lines = lines_of_the_report(endings, shell.wording, account, view.job_account(id), in_the_locale(ui));
    let title = shell.wording.title_about_worked_on(&endings.report.title, &archive);
    put(ui, shell, job, KdeNoticeKind::Information, KdeNoticeTitle::Ours(&title), &text, &lines.iter().map(String::as_str).collect::<Vec<_>>());
}

fn about_what_a_report_is(plan: &KdeJobReportPlan, wording: KdeWording, worked_on: &str) -> String {
    fill(&wording.message(&plan.text), |argument| (argument == PlanArgument::WorkedOn).then(|| worked_on.to_owned()))
}

fn put(ui: KdeUiThread, shell: &KdeShell, job: &StoreJobState, kind: KdeNoticeKind, title: KdeNoticeTitle<'_>, text: &str, list: &[&str]) {
    let window = job.document.and_then(|document| shell.window_of(document));
    let parent = window.map(|window| window.widget.upcast());
    let told = new_notice_dialog(ui, parent.as_ref(), kind, title, text, list, |_ui| {})
        .and_then(|notice| if parent.is_some() { notice.open_over_its_parent(ui) } else { notice.open_without_activating(ui) }.map(|()| notice));
    match told {
        Ok(notice) => {
            // Those that have been read go off the list.
            shell.jobs.told(ui);
            shell.jobs.1.borrow_mut().push(notice);
        }
        Err(gone) => report(format_args!("nobody could be told how a job ended ({text}): {gone}")),
    }
}

pub(super) fn in_the_locale(ui: KdeUiThread) -> impl Fn(u64) -> String {
    let locale = KdeLocaleFormat::new(ui);
    move |count| locale.count(count)
}

/// How many there were of a class, and what is said of so many. `None`: there was nothing of it.
///
/// Without a wildcard, so that a class which nobody has words for does not compile (0033 section 4).
fn sentence(endings: &KdeJobEndingsPlan, wording: KdeWording, account: JobAccountCounts, class: JobAccountClass, in_the_locale: &impl Fn(u64) -> String) -> Option<(u64, String)> {
    let (count, one, many) = match class {
        JobAccountClass::LeftOut => (account.left_out, &endings.left_out_one, &endings.left_out_many),
        JobAccountClass::LeftIncomplete => (account.left_incomplete, &endings.left_incomplete_one, &endings.left_incomplete_many),
        JobAccountClass::CalledOtherwise => (account.called_otherwise, &endings.called_otherwise_one, &endings.called_otherwise_many),
        JobAccountClass::KeptAsChosen => (account.kept_as_chosen, &endings.kept_as_chosen_one, &endings.kept_as_chosen_many),
    };
    (count > 0).then(|| (count, counted(wording, count, one, many, in_the_locale)))
}

/// What a cancelled job had finished. `None`: it is known that there is nothing of it (0070 section 3).
pub(super) fn in_place_in_words(endings: &KdeJobEndingsPlan, wording: KdeWording, in_place: JobInPlace, in_the_locale: impl Fn(u64) -> String) -> Option<String> {
    Some(match in_place {
        JobInPlace { things: 0, may_be_more: false } => return None,
        JobInPlace { things, may_be_more: false } => counted(wording, things, &endings.in_place_one, &endings.in_place_many, &in_the_locale),
        JobInPlace { things: 0, may_be_more: true } => wording.message(&endings.in_place_perhaps),
        JobInPlace { things: _, may_be_more: true } => wording.message(&endings.in_place_some),
    })
}

/// "1 items were left out."
fn counted(wording: KdeWording, count: u64, one: &diogenes_plan::PlanMessage, many: &diogenes_plan::PlanMessage, in_the_locale: &impl Fn(u64) -> String) -> String {
    fill(&wording.message(if count == 1 { one } else { many }), |argument| (argument == PlanArgument::Count).then(|| in_the_locale(count)))
}

/// A sentence for each class, one after the other.
pub(super) fn in_sentences(endings: &KdeJobEndingsPlan, wording: KdeWording, account: JobAccountCounts, in_the_locale: impl Fn(u64) -> String) -> String {
    let sentences = JobAccountClass::ALL.into_iter().filter_map(|class| Some(sentence(endings, wording, account, class, &in_the_locale)?.1));
    sentences.collect::<Vec<_>>().join(" ")
}

/// The items of the list that `KdeJobReportPlan` describes.
fn lines_of_the_report(endings: &KdeJobEndingsPlan, wording: KdeWording, account: JobAccountCounts, named: Option<&JobAccount>, in_the_locale: impl Fn(u64) -> String) -> Vec<String> {
    let mut lines = Vec::new();
    for class in JobAccountClass::ALL {
        let Some((count, sentence)) = sentence(endings, wording, account, class, &in_the_locale) else { continue };
        lines.push(sentence);
        if class == JobAccountClass::KeptAsChosen {
            continue;
        }
        let before = lines.len();
        let parts = named.into_iter().flat_map(JobAccount::parts).filter(|part| part.cause.class() == class);
        lines.extend(parts.flat_map(|part| &part.named).map(|item| line_of(&endings.report, wording, item)));
        let not_named = count.saturating_sub(u64::try_from(lines.len() - before).unwrap_or(u64::MAX));
        // If no name is there at all, the sentence has said how many.
        if not_named > 0 && lines.len() > before {
            lines.push(counted(wording, not_named, &endings.report.not_named_one, &endings.report.not_named_many, &in_the_locale));
        }
    }
    lines
}

/// What the archive calls it, and below that what became of it.
fn line_of(plan: &KdeJobReportPlan, wording: KdeWording, JobAccountItem { item, fate }: &JobAccountItem) -> String {
    let became = match fate {
        JobAccountFate::NotThere(why) => failure_in_words(why),
        JobAccountFate::NowAt(place) => fill(&wording.message(&plan.now_called), |argument| (argument == PlanArgument::Name).then(|| legible_text(&place.to_string_lossy()).into_owned())),
    };
    format!("{}\n{became}", legible_text(&item.0))
}

/// Whether anybody has still to be told: not of a listing whose failure the window shows, or that
/// another has overtaken, and not of what served a document that has closed.
fn is_wanted(view: StoreView<'_>, id: JobId, job: &StoreJobState) -> bool {
    let is_shown_by_the_window = job.document.is_some_and(|document| matches!(view.listing(document), Some(DocumentListing::Failed { job, .. }) if job == id));
    let its_document_has_closed = job.document.is_some_and(|document| view.location(document).is_none());
    !(is_shown_by_the_window || view.is_overtaken_listing(id) || (!view.serves_the_person(id) && its_document_has_closed))
}

#[cfg(test)]
mod tests {
    use diogenes_store::job::{JobAccountCause, JobAccountPart, JobFailure, JobItemLabel, JobWireOsString};

    use super::*;
    use crate::toy_plans::written::KDE_PLAN as PLAN;

    const WORDING: KdeWording = KdeWording { phrases: &[], messages: &[] };

    /// "1 items were left out."
    #[test]
    fn one_item_is_not_told_as_several() {
        let told = |left_out| in_sentences(&PLAN.job_endings, WORDING, JobAccountCounts { left_out, ..JobAccountCounts::NONE }, |count| format!("<{count}>"));
        assert_eq!(told(1), "One specimen was left out.");
        assert_eq!(told(1200), "<1200> specimens were left out.");
        assert_eq!(told(0), "");
    }

    /// 0070 section 3.
    #[test]
    fn what_was_finished_is_counted_only_if_it_is_known() {
        let told = |things, may_be_more| in_place_in_words(&PLAN.job_endings, WORDING, JobInPlace { things, may_be_more }, |count| format!("<{count}>"));
        assert_eq!(told(0, false), None);
        assert_eq!(told(1, false).unwrap(), "One specimen was finished before this stopped, and was not removed.");
        assert_eq!(told(1200, false).unwrap(), "<1200> specimens were finished before this stopped, and were not removed.");
        assert_eq!(told(1200, true).unwrap(), "Some specimens were finished before this stopped, and were not removed.");
        assert_eq!(told(0, true).unwrap(), "Some specimens may have been finished before this stopped.");
    }

    /// What is named is under its class' sentence, whatever its cause, and obeys nothing that is in it.
    #[test]
    fn the_report_has_each_thing_under_what_is_said_of_it() {
        let not_there = |item: &str| JobAccountItem {
            item: JobItemLabel(item.to_owned()),
            fate: JobAccountFate::NotThere(JobFailure { what: "It is torn.".to_owned(), to: None, remedy: Some("Press it again.".to_owned()), way_past: None }),
        };
        let account = JobAccount::of(vec![
            JobAccountPart { cause: JobAccountCause::Damaged, count: 1, named: vec![not_there("fern\n1")] },
            JobAccountPart { cause: JobAccountCause::NotSupported, count: 3, named: vec![not_there("moss")] },
            JobAccountPart {
                cause: JobAccountCause::RenamedByRule,
                count: 1,
                named: vec![JobAccountItem { item: JobItemLabel("aux".to_owned()), fate: JobAccountFate::NowAt(JobWireOsString::Unix(b"_aux".to_vec())) }],
            },
            JobAccountPart { cause: JobAccountCause::KeptExistingAsChosen, count: 2, named: Vec::new() },
        ]);
        let endings = &PLAN.job_endings;
        let lines = lines_of_the_report(endings, WORDING, account.counts(), Some(&account), |count| count.to_string());
        let said = |class| sentence(endings, WORDING, account.counts(), class, &|count: u64| count.to_string()).unwrap().1;
        assert_eq!(lines.len(), 7, "{lines:#?}");
        assert_eq!([&lines[0], &lines[1], &lines[2]], [&said(JobAccountClass::LeftOut), "fern⏎1\nIt is torn.\nPress it again.", "moss\nIt is torn.\nPress it again."]);
        assert!(lines[3].contains('2'), "of four, two are named: {}", lines[3]);
        assert_eq!((&lines[4], &lines[6]), (&said(JobAccountClass::CalledOtherwise), &said(JobAccountClass::KeptAsChosen)));
        assert!(lines[5].starts_with("aux\n") && lines[5].contains("_aux"), "{}", lines[5]);

        // Their names had to go.
        let counted_alone = lines_of_the_report(endings, WORDING, account.counts(), None, |count| count.to_string());
        assert_eq!(counted_alone, JobAccountClass::ALL.into_iter().filter_map(|class| Some(sentence(endings, WORDING, account.counts(), class, &|count: u64| count.to_string())?.1)).collect::<Vec<_>>());
    }

    /// 0065 section 4.
    #[test]
    fn whatever_the_words_of_an_ending_take_is_filled() {
        use crate::wording::in_slots::{assert_filled, message_of};
        use diogenes_plan::PlanTextSlot as Slot;

        let plan = KdeJobReportPlan { text: message_of(&Slot::HEADING_OF_A_REPORT), now_called: message_of(&Slot::OTHER_NAME_IN_A_REPORT), ..PLAN.job_endings.report.clone() };
        assert_filled(&Slot::HEADING_OF_A_REPORT, &about_what_a_report_is(&plan, WORDING, "a.zip"));
        let now_at = JobAccountFate::NowAt(JobWireOsString::Unix(b"b.txt".to_vec()));
        assert_filled(&Slot::OTHER_NAME_IN_A_REPORT, &line_of(&plan, WORDING, &JobAccountItem { item: JobItemLabel("a.txt".to_owned()), fate: now_at }));
        let (one, many) = (message_of(&Slot::ONE_ITEM_OF_AN_ENDING), message_of(&Slot::SEVERAL_ITEMS_OF_AN_ENDING));
        for (slot, count) in [(Slot::ONE_ITEM_OF_AN_ENDING, 1), (Slot::SEVERAL_ITEMS_OF_AN_ENDING, 23)] {
            assert_filled(&slot, &counted(WORDING, count, &one, &many, &|count| count.to_string()));
        }
    }
}
