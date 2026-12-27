//! What is said when a job has ended: `KdeJobEndingsPlan`.

use diogenes_kde_toolkit::{KdeDialogMethods, KdeLocaleFormat, KdeNoticeKind, KdeUiThread, new_notice_dialog};
use diogenes_plan::kde::KdeJobEndingsPlan;
use diogenes_store::job::JobId;
use diogenes_store::{DocumentListing, StoreJobEnding, StoreJobState, StoreView, legible_text};
use diogenes_ui_model::{OperationJobServes, OperationRuns};

use crate::page::KdePageTitle;
use crate::shell::KdeShell;
use crate::wording::{KdeWording, failure_in_words, fill, report};

/// Says it over the window of the job's document, or by itself, and waits for nobody.
pub(super) fn tell_ending(ui: KdeUiThread, shell: &KdeShell, view: StoreView<'_>, id: JobId, job: &StoreJobState, ending: &StoreJobEnding) {
    if !is_wanted(shell, view, id, job) {
        return;
    }
    let activity = || shell.plan.jobs.iter().find(|planned| planned.operation == job.operation).map(|planned| shell.wording.plain(&planned.activity)).unwrap_or_default();
    let (kind, title, text) = match ending {
        StoreJobEnding::Completed { entries_left_out: 0, .. } | StoreJobEnding::Cancelled { left_behind: None } => return,
        StoreJobEnding::Completed { entries_left_out, .. } => {
            let text = what_was_left_out(&shell.plan.job_endings, shell.wording, *entries_left_out, |count| KdeLocaleFormat::new(ui).count(count));
            (KdeNoticeKind::Information, activity(), text)
        }
        StoreJobEnding::Cancelled { left_behind: Some(left_behind) } => (KdeNoticeKind::Information, activity(), legible_text(left_behind).into_owned()),
        // KDE's title for an error.
        StoreJobEnding::Failed(failure) => (KdeNoticeKind::Error, String::new(), failure_in_words(failure)),
    };
    // Its window shows another archive by now, or there is none.
    let text = shell.wording.about_an_archive(&shell.plan.job_endings.line, &KdePageTitle::of(&job.archive).name, text);
    let window = job.document.and_then(|document| shell.window_of(document));
    let parent = window.map(|window| window.widget.upcast());
    let told = new_notice_dialog(ui, parent.as_ref(), kind, &title, &text, &[], |_ui| {})
        .and_then(|notice| if parent.is_some() { notice.open_over_its_parent(ui) } else { notice.open_without_activating(ui) });
    if let Err(gone) = told {
        report(format_args!("nobody could be told how a job ended ({text}): {gone}"));
    }
}

fn what_was_left_out(endings: &KdeJobEndingsPlan, wording: KdeWording, count: u64, in_the_locale: impl Fn(u64) -> String) -> String {
    let sentence = if count == 1 { &endings.left_out_one } else { &endings.left_out_many };
    fill(&wording.message(sentence), |name| (name == "count").then(|| in_the_locale(count)))
}

/// Whether anybody has still to be told: not of a listing whose failure the window shows, or that
/// another has overtaken, and not of what served a document that has closed.
fn is_wanted(shell: &KdeShell, view: StoreView<'_>, id: JobId, job: &StoreJobState) -> bool {
    let is_shown_by_the_window = job.document.is_some_and(|document| matches!(view.listing(document), Some(DocumentListing::Failed { job, .. }) if job == id));
    let served_only_its_document = shell.definition.operations.iter().any(|declared| {
        declared.id == job.operation && matches!(declared.runs, OperationRuns::AsJob { serves: OperationJobServes::TheDocument, .. })
    });
    let its_document_has_closed = job.document.is_some_and(|document| view.location(document).is_none());
    !(is_shown_by_the_window || view.is_overtaken_listing(id) || (served_only_its_document && its_document_has_closed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toy_plans::written::KDE_PLAN as PLAN;

    /// "1 items were left out."
    #[test]
    fn one_item_is_not_told_as_several() {
        let told = |count| what_was_left_out(&PLAN.job_endings, KdeWording { phrases: &[], messages: &[] }, count, |count| format!("<{count}>"));
        assert_eq!(told(1), "One specimen was left out.");
        assert_eq!(told(1200), "<1200> specimens were left out.");
    }
}
