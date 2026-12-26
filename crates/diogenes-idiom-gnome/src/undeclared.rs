//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::gnome::{
    GnomeAlertDialogPlan, GnomeBeforeConsequence, GnomeFileFilter, GnomeGatheringStep, GnomeJobPresentationPlan, GnomeJobQuestionsPlan,
    GnomeKeepBothPlan, GnomePartRealisation, GnomePlan, GnomeRefusalsPlan, GnomeWindowTitle,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &GnomePlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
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

fn everything_said(plan: &GnomePlan) -> (Vec<&PlanLabel>, Vec<&PlanMessage>) {
    let mut labels: Vec<&PlanLabel> = Vec::new();
    let mut messages: Vec<&PlanMessage> = Vec::new();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.catalog_actions.iter().map(|action| &action.label));
    labels.extend(plan.shortcuts_dialog.sections.iter().map(|section| &section.title));
    labels.extend(plan.jobs.iter().map(|job| &job.activity));

    for window in plan.windows.iter() {
        if let GnomeWindowTitle::Fixed(title) = &window.header_bar.title {
            labels.push(title);
        }
        labels.extend(window.header_bar.start.iter().chain(window.header_bar.end.iter()).map(|item| &item.tooltip));
        for part in window.parts.iter() {
            match &part.realised_as {
                GnomePartRealisation::ColumnView(view) => labels.extend(view.columns.iter().map(|column| &column.title)),
                GnomePartRealisation::SearchBar { placeholder } => labels.push(placeholder),
                GnomePartRealisation::StatusPage(page) => {
                    labels.push(&page.title);
                    messages.extend(&page.description);
                }
                GnomePartRealisation::Unreadable(page) => labels.extend([&page.title, &page.incomplete]),
                GnomePartRealisation::InDoubt(banner) => messages.extend([&banner.described_in_more_than_one_way, &banner.opened_though_damaged]),
                GnomePartRealisation::Banner(banner) => messages.push(&banner.message),
                GnomePartRealisation::PathBar
                | GnomePartRealisation::UtilityPane { .. }
                | GnomePartRealisation::PropertyRows
                | GnomePartRealisation::HandWritten
                | GnomePartRealisation::NotRealisedHere => {}
            }
        }
    }
    for menu in crate::wording::menus_of(plan) {
        labels.extend(menu.sections.iter().filter_map(|section| section.label.as_ref()));
    }

    for step in plan.gathering.iter().flat_map(|gathering| gathering.steps.iter()) {
        match step {
            GnomeGatheringStep::FileDialog(dialog) => {
                labels.extend([&dialog.title, &dialog.accept_label]);
                if let GnomeFileFilter::Documents { label, all_files_label, .. } = &dialog.offers {
                    labels.extend([label, all_files_label]);
                }
            }
            GnomeGatheringStep::Form(form) => {
                labels.extend([&form.heading, &form.cancel_label, &form.accept_label]);
                labels.extend(form.rows.iter().map(|row| &row.label));
            }
        }
    }

    let mut alerts: Vec<&GnomeAlertDialogPlan> = plan.questions.iter().map(|question| &question.dialog).collect();
    alerts.extend(plan.consequences.iter().filter_map(|consequence| match &consequence.before {
        GnomeBeforeConsequence::Ask(dialog) => Some(dialog),
        GnomeBeforeConsequence::ProceedWithoutAsking => None,
    }));
    let GnomeJobQuestionsPlan { name_taken, password, entry_failed, go_ahead } = &plan.job_questions;
    alerts.extend([&name_taken.dialog, &password.dialog, &entry_failed.dialog, &go_ahead.dialog]);
    alerts.extend(plan.quit_with_jobs.as_ref().map(|asks| &asks.dialog));
    for alert in alerts {
        labels.push(&alert.heading);
        labels.extend(alert.responses.iter().map(|response| &response.label));
        messages.extend(&alert.body);
    }

    labels.extend([&name_taken.existing, &name_taken.incoming, &name_taken.size, &name_taken.modified, &name_taken.for_all]);
    let GnomeKeepBothPlan { expander, name, placeholder, response } = &name_taken.keep_both;
    labels.extend([expander, name, placeholder, response, &password.entry, &entry_failed.for_all]);
    messages.push(&password.body_after_a_wrong_one);
    for words in [&go_ahead.so_far, &go_ahead.lacks_bytes, &go_ahead.lacks_files] {
        labels.push(&words.heading);
        messages.push(&words.body);
    }

    let GnomeJobPresentationPlan { one, several, waiting, ended, row, notification, window, inhibit: _, because: _ } = &plan.job_presentation;
    labels.extend([one, several, waiting, &window.title]);
    labels.extend([&row.of_a_known_total, &row.of_an_unknown_total, &row.making_folders, &row.making_folders_of_an_unknown_total, &row.queued.at_once, &row.queued.same_device, &row.queued.unfinished, &row.cancelling, &row.cleaning_up, &row.cancel, &row.answer]);
    labels.extend([&notification.waiting_line, &notification.button, &ended.completed, &ended.cancelled, &ended.failed]);
    messages.extend([&ended.left_out_one, &ended.left_out_many]);

    let GnomeRefusalsPlan { one, same_operation, other, line, lines: _, more, mistake, close, because: _ } = &plan.refusals;
    labels.extend([one, same_operation, other, line, close]);
    messages.extend([more, mistake]);

    (labels, messages)
}
