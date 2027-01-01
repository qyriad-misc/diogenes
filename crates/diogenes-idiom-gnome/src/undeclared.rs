//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::gnome::{
    GnomeAlertDialogPlan, GnomeBeforeConsequence, GnomeFileFilter, GnomeGatheringStep, GnomeJobPresentationPlan, GnomeJobQuestionsPlan,
    GnomeJobEndingWords, GnomeKeepBothPlan, GnomePartRealisation, GnomePlan, GnomeRefusalsPlan, GnomeSettingControl, GnomeSettingsPlan, GnomeWindowTitle, GnomeSpelledNamePlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage, PlanTold};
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

pub(crate) fn everything_said(plan: &GnomePlan) -> (Vec<&PlanLabel>, Vec<&PlanMessage>) {
    let mut labels: Vec<&PlanLabel> = Vec::new();
    let mut messages: Vec<&PlanMessage> = Vec::new();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.catalog_actions.iter().map(|action| &action.label));
    labels.extend(plan.shortcuts_dialog.sections.iter().flat_map(|section| std::iter::once(&section.title).chain(section.items.iter().map(|item| &item.title))));
    labels.extend(plan.jobs.iter().flat_map(|job| [&job.activity, &job.act]));
    labels.extend(plan.jobs.iter().filter_map(|job| job.go_on.as_ref()));

    for window in plan.windows.iter() {
        match &window.header_bar.title {
            GnomeWindowTitle::Fixed(title) => labels.push(title),
            GnomeWindowTitle::OverTheDocument { title, subtitle } => labels.extend([title, subtitle]),
            GnomeWindowTitle::DocumentElseApplication => {}
        }
        labels.extend(window.header_bar.start.iter().chain(window.header_bar.end.iter()).map(|item| &item.tooltip));
        for part in window.parts.iter() {
            match &part.realised_as {
                GnomePartRealisation::ColumnView(view) => {
                    labels.extend(view.columns.iter().map(|column| &column.title));
                    labels.extend([&view.empty.document_is_empty, &view.empty.folder_is_empty, &view.empty.not_all_was_read].into_iter().filter_map(PlanTold::told));
                    labels.extend(view.chooser.iter().flat_map(|chooser| [&chooser.title, &chooser.move_up, &chooser.move_down]));
                    labels.extend(view.column_memory.iter().map(|memory| &memory.reset));
                }
                GnomePartRealisation::PathBar { name } => labels.push(name),
                GnomePartRealisation::SearchBar { placeholder, ignoring_case: _, nothing_found, nothing_found_in_what_was_read, escape: _, found } => {
                    labels.push(placeholder);
                    messages.extend([&found.headings.near, &found.headings.elsewhere]);
                    for page in [Some(nothing_found), nothing_found_in_what_was_read.told()].into_iter().flatten() {
                        labels.push(&page.title);
                        messages.push(&page.description);
                    }
                }
                GnomePartRealisation::UtilityPane { several_selected, rows, .. } => {
                    labels.extend(several_selected);
                    labels.extend(rows.iter().map(|row| &row.title));
                }
                GnomePartRealisation::StatusPage(page) => {
                    labels.push(&page.title);
                    messages.extend(&page.description);
                }
                GnomePartRealisation::Unreadable(page) => labels.extend([&page.title, &page.incomplete]),
                GnomePartRealisation::InDoubt(banner) => messages.extend([&banner.described_in_more_than_one_way, &banner.opened_though_damaged]),
                GnomePartRealisation::Banner(banner) => messages.push(&banner.message),
                GnomePartRealisation::PropertyRows { rows } => labels.extend(rows.iter().map(|row| &row.title)),
                GnomePartRealisation::HandWritten
                | GnomePartRealisation::NotRealisedHere => {}
            }
        }
    }
    for menu in crate::wording::menus_of(plan) {
        labels.extend(menu.sections.iter().filter_map(|section| section.label.as_ref()));
        labels.extend(crate::wording::submenus_of(menu).map(|submenu| &submenu.label));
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
    let GnomeJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead, window_asked_to_close: _ } = &plan.job_questions;
    alerts.extend([&name_taken.dialog, &name_taken_by_a_folder.dialog, &password.dialog, &entry_failed.dialog, &go_ahead.dialog]);
    alerts.extend(plan.quit_with_jobs.as_ref().map(|asks| &asks.dialog));
    for alert in alerts {
        labels.push(&alert.heading);
        labels.extend(alert.responses.iter().map(|response| &response.label));
        messages.extend(&alert.body);
    }

    labels.extend([&name_taken.existing, &name_taken.incoming, &name_taken.size, &name_taken.modified, &name_taken.for_all, &name_taken.about, &name_taken_by_a_folder.expander]);
    let GnomeKeepBothPlan { expander, name, placeholder, response } = &name_taken.keep_both;
    labels.extend([expander, name, placeholder, response, &password.entry, &entry_failed.for_all]);
    messages.push(&password.body_after_a_wrong_one);
    messages.push(&go_ahead.body_of_one);
    labels.push(&go_ahead.about);
    for words in [&go_ahead.so_far, &go_ahead.lacks_bytes, &go_ahead.lacks_files] {
        labels.push(&words.heading);
        messages.push(&words.body);
        messages.extend(&words.body_of_one);
    }

    let GnomeJobPresentationPlan { one, several, waiting, ended, row, toast, not_done: _, report, leftover, notification, window, inhibit: _, because: _ } = &plan.job_presentation;
    labels.extend([one, several, waiting, &window.title]);
    labels.extend([&row.of_a_known_total, &row.of_an_unknown_total, &row.making_folders, &row.making_folders_of_an_unknown_total, &row.queued.at_once, &row.queued.same_device, &row.queued.unfinished, &row.cancelling, &row.cleaning_up, &row.cancel, &row.answer, &row.details, &row.close]);
    labels.extend([&toast.completed, &toast.open_folder, &report.title, &report.subtitle, &leftover.heading, &leftover.open_folder]);
    messages.extend([&report.now_called, &report.not_named_one, &report.not_named_many, &leftover.will_try_again, &leftover.folder_not_there, &leftover.given_up, &toast.folder_not_shown]);
    labels.extend([&notification.waiting_line, &notification.button, &ended.completed, &ended.cancelled, &ended.failed]);
    messages.extend(sentences_of(ended).into_iter().flat_map(|(_, one, many)| [one, many]).chain([&ended.in_place_some, &ended.in_place_perhaps]));

    let GnomeRefusalsPlan { one, same_operation, settings_not_saved, setting_not_written, no_storage, other, line, lines: _, more, mistake, not_in_a_folder, no_such_destination, close, because: _ } = &plan.refusals;
    labels.extend([one, same_operation, settings_not_saved, other, line, close]);
    messages.extend([&no_storage.app_is_incomplete, &no_storage.not_begun, &no_storage.folder_is_closed]);
    messages.extend([more, mistake, not_in_a_folder, no_such_destination, setting_not_written, &plan.row_in_doubt.description]);
    let GnomeSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = &plan.spelled_name;
    labels.extend([spoken, one_space, several_spaces, one_character, several_characters]);

    if let Some(GnomeSettingsPlan { taken: _, searchable: _, pages, locked, no_storage, because: _ }) = &plan.settings {
        messages.extend([locked, no_storage]);
        labels.extend(pages.iter().map(|page| &page.title));
        for group in pages.iter().flat_map(|page| page.groups.iter()) {
            labels.extend(&group.title);
            messages.extend(&group.description);
            for row in group.rows.iter() {
                labels.push(&row.title);
                messages.extend(&row.subtitle);
                match &row.control {
                    GnomeSettingControl::ComboRow { choices } => labels.extend(choices.iter().map(|choice| &choice.label)),
                    GnomeSettingControl::FolderRow { choose, none } => labels.extend([choose, none]),
                    GnomeSettingControl::SwitchRow | GnomeSettingControl::SpinRow | GnomeSettingControl::EntryRow => {}
                }
            }
        }
    }

    (labels, messages)
}

/// What is said of each class of what a job did not do as asked, and of what a cancelled one had finished, for one and for several. Without `..`, so that a class that is
/// added is among them.
pub(crate) fn sentences_of(ended: &GnomeJobEndingWords) -> [(&'static str, &PlanMessage, &PlanMessage); 5] {
    let GnomeJobEndingWords {
        completed: _, cancelled: _, failed: _,
        left_out_one, left_out_many, left_incomplete_one, left_incomplete_many,
        called_otherwise_one, called_otherwise_many, kept_as_chosen_one, kept_as_chosen_many,
        in_place_one, in_place_many, in_place_some: _, in_place_perhaps: _,
    } = ended;
    [
        ("were left out", left_out_one, left_out_many),
        ("were left incomplete", left_incomplete_one, left_incomplete_many),
        ("have another name", called_otherwise_one, called_otherwise_many),
        ("were kept as chosen", kept_as_chosen_one, kept_as_chosen_many),
        ("were finished before the job stopped", in_place_one, in_place_many),
    ]
}
