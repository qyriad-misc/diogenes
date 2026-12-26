//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::windows::{
    WindowsBandPlan, WindowsBeforeConsequence, WindowsCaption, WindowsFileTypes, WindowsGatheringStep, WindowsJobEndingWords, WindowsJobPresentationPlan,
    WindowsJobQuestionsPlan, WindowsPartRealisation, WindowsPlan, WindowsRefusalsPlan, WindowsPromptPlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &WindowsPlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
    let (labels, messages) = everything_said(plan);
    let phrases = labels.iter().filter_map(|label| label.undeclared_phrase(definition.phrases)).map(|key| IdiomDiagnostic::UndeclaredPhrase { key });
    let messages = messages.iter().filter_map(|told| told.undeclared_message(definition.messages)).map(|key| IdiomDiagnostic::UndeclaredMessage { key });

    let mut missing = Vec::new();
    for diagnostic in phrases.chain(messages) {
        if !missing.contains(&diagnostic) {
            missing.push(diagnostic);
        }
    }
    missing
}

fn everything_said(plan: &WindowsPlan) -> (Vec<&PlanLabel>, Vec<&PlanMessage>) {
    let mut labels: Vec<&PlanLabel> = Vec::new();
    let mut messages: Vec<&PlanMessage> = Vec::new();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.jobs.iter().map(|job| &job.activity));

    for scene in plan.scenes.iter() {
        if let WindowsCaption::Fixed(title) = &scene.caption {
            labels.push(title);
        }
        labels.extend(scene.frame.classic_menu_bar.iter().map(|menu| &menu.title));
        for band in scene.frame.bands.iter() {
            match band {
                WindowsBandPlan::Collection(collection) => labels.extend(collection.columns.iter().map(|column| &column.title)),
                WindowsBandPlan::Status(status) => {
                    labels.extend([&status.items.one, &status.items.other, &status.selected.one, &status.selected.other]);
                }
                WindowsBandPlan::Commands(_) | WindowsBandPlan::WholeClient => {}
            }
        }
        for part in scene.parts.iter() {
            match &part.realised_as {
                WindowsPartRealisation::SearchBox { placeholder } => labels.push(placeholder),
                WindowsPartRealisation::Placeholder(page) => {
                    labels.push(&page.heading);
                    messages.extend(&page.explanation);
                }
                WindowsPartRealisation::InfoBar(bar) => messages.push(&bar.message),
                WindowsPartRealisation::CollectionBand
                | WindowsPartRealisation::BreadcrumbBar
                | WindowsPartRealisation::DetailsPane { .. }
                | WindowsPartRealisation::FactRows
                | WindowsPartRealisation::HandWritten
                | WindowsPartRealisation::NotRealisedHere => {}
            }
        }
    }

    for step in plan.gathering.iter().flat_map(|gathering| gathering.steps.iter()) {
        match step {
            WindowsGatheringStep::FileDialog(dialog) => {
                labels.extend([&dialog.title, &dialog.accept_label]);
                if let WindowsFileTypes::Documents { label, all_files_label, .. } = &dialog.offers {
                    labels.extend([label, all_files_label]);
                }
            }
            WindowsGatheringStep::Form(form) => {
                labels.extend([&form.heading, &form.accept_label, &form.cancel_label]);
                labels.extend(form.rows.iter().map(|row| &row.label));
            }
        }
    }

    for (_, prompt) in prompts_of(plan) {
        labels.push(&prompt.heading);
        labels.extend(prompt.buttons.iter().map(|button| &button.label));
        messages.extend(&prompt.body);
    }

    // Without `..`, so that a new label cannot be left out.
    let WindowsJobPresentationPlan { one, several, waiting, ended, row, progress_frame, notification: _, because: _ } = &plan.job_presentation;
    let WindowsJobEndingWords { completed, left_out_one, left_out_many, cancelled, failed } = ended;
    labels.extend([one, several, waiting, completed, cancelled, failed, &progress_frame.caption_of_a_known_total, &progress_frame.close]);
    labels.extend([&row.of_a_known_total, &row.of_an_unknown_total, &row.making_folders, &row.making_folders_of_an_unknown_total, &row.queued.at_once, &row.queued.same_device, &row.queued.unfinished, &row.cancelling, &row.cleaning_up, &row.cancel, &row.answer]);
    messages.extend([left_out_one, left_out_many]);

    let WindowsJobQuestionsPlan { name_taken, password, entry_failed, go_ahead } = &plan.job_questions;
    labels.extend([&name_taken.existing, &name_taken.incoming, &name_taken.size, &name_taken.modified, &name_taken.for_all]);
    labels.extend([&password.field, &entry_failed.for_all]);
    labels.extend(plan.quit_with_jobs.as_ref().map(|asks| &asks.of_several));
    messages.push(&password.after_a_wrong_one);
    for words in [&go_ahead.so_far, &go_ahead.lacks_bytes, &go_ahead.lacks_files] {
        labels.push(&words.heading);
        messages.push(&words.body);
    }

    let WindowsRefusalsPlan { one, same_operation, other, line, lines: _, more, mistake, close, because: _ } = &plan.refusals;
    labels.extend([one, same_operation, other, line, close]);
    messages.extend([more, mistake]);

    (labels, messages)
}

/// Every prompt, and the wire id of what it is about; of those that no app declares, what they
/// are about in words.
pub(crate) fn prompts_of(plan: &WindowsPlan) -> Vec<(&'static str, &WindowsPromptPlan)> {
    let questions = plan.questions.iter().map(|question| (question.question.0, &question.prompt));
    let consequences = plan.consequences.iter().filter_map(|consequence| match &consequence.before {
        WindowsBeforeConsequence::Ask(prompt) => Some((consequence.action.0, prompt)),
        WindowsBeforeConsequence::ProceedWithoutAsking => None,
    });
    let WindowsJobQuestionsPlan { name_taken, password, entry_failed, go_ahead } = &plan.job_questions;
    let of_jobs = [("a name that is taken", &name_taken.prompt), ("a password", &password.prompt), ("an entry that failed", &entry_failed.prompt), ("going ahead", &go_ahead.prompt)];
    let quitting = plan.quit_with_jobs.iter().map(|asks| ("quitting", &asks.prompt));
    questions.chain(consequences).chain(of_jobs).chain(quitting).collect()
}
