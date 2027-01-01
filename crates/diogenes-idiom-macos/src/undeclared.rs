//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::macos::{
    MacosAlertPlan, MacosBeforeConsequence, MacosGatheringPanel, MacosJobEndingWords, MacosJobPresentationPlan, MacosJobQuestionsPlan, MacosMenuItem, MacosMenuPlan,
    MacosLeftoverRowPlan, MacosPartRealisation, MacosPlan, MacosRefusalsPlan, MacosSettingControl, MacosSettingsPlan, MacosWindowKind, MacosTableWithoutRowsPlan, MacosSpelledNamePlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage, PlanTold};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &MacosPlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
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

pub(crate) fn everything_said(plan: &MacosPlan) -> (Vec<&PlanLabel>, Vec<&PlanMessage>) {
    let mut labels: Vec<&PlanLabel> = Vec::new();
    let mut messages: Vec<&PlanMessage> = Vec::new();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.jobs.iter().map(|job| &job.activity));
    labels.extend(plan.jobs.iter().filter_map(|job| job.go_on.as_ref()));
    labels.extend(plan.automation.app_intents.iter().map(|intent| &intent.title));
    for menu in plan.menu_bar.menus.iter() {
        in_menu(menu, &mut labels);
    }

    for window in plan.windows.iter() {
        if let MacosWindowKind::Auxiliary { title } = &window.kind {
            labels.push(title);
        }
        labels.extend(window.toolbar.iter().flat_map(|toolbar| toolbar.allowed_items.iter()).map(|item| &item.label));
        for part in window.parts.iter() {
            match &part.realised_as {
                MacosPartRealisation::Table(table) => {
                    labels.extend(table.columns.iter().map(|column| &column.title));
                    labels.extend(table.column_memory.iter().map(|memory| &memory.reset));
                    let MacosTableWithoutRowsPlan { document_is_empty, folder_is_empty, not_all_was_read } = &table.empty;
                    labels.extend([document_is_empty, folder_is_empty, not_all_was_read].into_iter().filter_map(PlanTold::told));
                }
                MacosPartRealisation::Placeholder(page) => {
                    labels.push(&page.heading);
                    messages.extend(&page.explanation);
                }
                MacosPartRealisation::Notice(notice) => messages.push(&notice.message),
                MacosPartRealisation::Unreadable(alert) => labels.extend([&alert.heading, &alert.close, &alert.incomplete]),
                MacosPartRealisation::InDoubt(line) => messages.extend([&line.described_in_more_than_one_way, &line.opened_though_damaged]),
                MacosPartRealisation::ToolbarSearchField { ignoring_case: _, partly_shown, nothing_found, nothing_found_in_what_was_read } => {
                    messages.extend(partly_shown.iter().map(|says| &says.text));
                    for page in [Some(nothing_found), nothing_found_in_what_was_read.told()].into_iter().flatten() {
                        labels.push(&page.heading);
                        messages.push(&page.explanation);
                    }
                }
                MacosPartRealisation::Inspector { shown_at_first: _, several_selected } => labels.extend(several_selected),
                MacosPartRealisation::PathBar
                | MacosPartRealisation::FactGrid
                | MacosPartRealisation::HandWritten
                | MacosPartRealisation::NotRealisedHere => {}
            }
        }
    }

    for gathering in plan.gathering.iter() {
        let rows = match &gathering.panel {
            MacosGatheringPanel::OpenPanel { message, prompt, accessory_rows, .. } => {
                labels.extend(message);
                labels.push(prompt);
                accessory_rows
            }
            MacosGatheringPanel::SavePanel { prompt, accessory_rows, .. } => {
                labels.push(prompt);
                accessory_rows
            }
            MacosGatheringPanel::Form { heading, rows, accept_label, cancel_label } => {
                labels.extend([heading, accept_label, cancel_label]);
                rows
            }
        };
        labels.extend(rows.iter().map(|row| &row.label));
    }

    for (_, alert) in alerts_of(plan) {
        labels.push(&alert.message_text);
        labels.extend(alert.buttons.iter().map(|button| &button.label));
        messages.extend(&alert.informative_text);
    }

    // Without `..`, so that a new label cannot be left out.
    let MacosJobPresentationPlan { one, waiting, ended, row, report, leftover, progress_window, notification: _, because: _ } = &plan.job_presentation;
    labels.extend([one, waiting, &ended.completed, &ended.cancelled, &ended.failed, &progress_window.title]);
    labels.extend([&row.of_a_known_total, &row.of_an_unknown_total, &row.making_folders, &row.making_folders_of_an_unknown_total, &row.queued.at_once, &row.queued.same_device, &row.queued.unfinished, &row.cancelling, &row.cleaning_up, &row.cancel, &row.answer, &row.details, &row.close]);
    let MacosLeftoverRowPlan { heading, will_try_again, folder_not_there, given_up, show_in_finder, because: _ } = leftover;
    labels.extend([&report.heading, &report.close, heading, show_in_finder]);
    messages.extend([&report.now_called, &report.not_named_one, &report.not_named_many, will_try_again, folder_not_there, given_up]);
    messages.extend(sentences_of(ended).into_iter().flat_map(|(_, one, many)| [one, many]).chain([&ended.in_place_some, &ended.in_place_perhaps]));

    let MacosJobQuestionsPlan { name_taken, name_taken_by_a_folder: _, password, entry_failed, go_ahead, without_window: _ } = &plan.job_questions;
    labels.extend([&name_taken.existing, &name_taken.incoming, &name_taken.size, &name_taken.modified, &name_taken.for_all, &name_taken.about]);
    labels.extend([&password.field, &entry_failed.for_all, &plan.quit_with_jobs.about, &plan.quit_with_jobs.of_several]);
    messages.extend([&password.after_a_wrong_one, &go_ahead.informative_text_of_one]);
    labels.push(&go_ahead.about);
    for words in [&go_ahead.so_far, &go_ahead.lacks_bytes, &go_ahead.lacks_files] {
        labels.push(&words.message_text);
        messages.push(&words.informative_text);
        messages.extend(&words.informative_text_of_one);
    }

    let MacosRefusalsPlan { one, same_operation, settings_not_saved, other, line, lines: _, more, mistake, close, sheet_prevents_termination: _, without_window: _, because: _ } = &plan.refusals;
    labels.extend([one, same_operation, settings_not_saved, other, line, close]);
    messages.extend([more, mistake, &plan.row_in_doubt.description]);
    let MacosSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = &plan.spelled_name;
    labels.extend([spoken, one_space, several_spaces, one_character, several_characters]);

    if let Some(MacosSettingsPlan { taken: _, title_of_one_pane, width: _, panes, locked, no_storage, because: _ }) = &plan.settings {
        labels.push(title_of_one_pane);
        messages.extend([locked, no_storage]);
        labels.extend(panes.iter().map(|pane| &pane.title));
        for group in panes.iter().flat_map(|pane| pane.groups.iter()) {
            labels.extend(&group.title);
            for row in group.rows.iter() {
                labels.push(&row.label);
                messages.extend(&row.explanation);
                match &row.control {
                    MacosSettingControl::RadioButtons { choices } | MacosSettingControl::PopUpButton { choices } => {
                        labels.extend(choices.iter().map(|choice| &choice.label));
                    }
                    MacosSettingControl::Folder { choose, none } => labels.extend([choose, none]),
                    MacosSettingControl::Checkbox | MacosSettingControl::Stepper | MacosSettingControl::TextField => {}
                }
            }
        }
    }

    (labels, messages)
}

/// What is said of each class of what a job did not do as asked, and of what a cancelled one had finished, for one and for several. Without `..`, so that a class that is
/// added is among them.
pub(crate) fn sentences_of(ended: &MacosJobEndingWords) -> [(&'static str, &PlanMessage, &PlanMessage); 5] {
    let MacosJobEndingWords {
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

fn in_menu<'a>(menu: &'a MacosMenuPlan, labels: &mut Vec<&'a PlanLabel>) {
    labels.push(&menu.title);
    for item in menu.items.iter() {
        match &item.item {
            MacosMenuItem::Catalog(catalog) => labels.push(&catalog.label),
            MacosMenuItem::Submenu(menu) => in_menu(menu, labels),
            MacosMenuItem::Action(_) | MacosMenuItem::Separator => {}
        }
    }
}

/// Which question it is, for whoever reads what is wrong with it.
pub(crate) const TAKEN_BY_A_FOLDER: &str = "a name that a folder has";

/// Every alert, and the wire id of what it is about; of those that no app declares, what they
/// are about in words.
pub(crate) fn alerts_of(plan: &MacosPlan) -> Vec<(&'static str, &MacosAlertPlan)> {
    let questions = plan.questions.iter().map(|question| (question.question.0, &question.alert));
    let consequences = plan.consequences.iter().filter_map(|consequence| match &consequence.before {
        MacosBeforeConsequence::Ask(alert) => Some((consequence.action.0, alert)),
        MacosBeforeConsequence::ProceedWithoutAsking => None,
    });
    let MacosJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead, without_window: _ } = &plan.job_questions;
    let of_jobs = [("a name that is taken", &name_taken.alert), (TAKEN_BY_A_FOLDER, &name_taken_by_a_folder.alert), ("a password", &password.alert), ("an entry that failed", &entry_failed.alert), ("going ahead", &go_ahead.alert)];
    questions.chain(consequences).chain(of_jobs).chain([("quitting", &plan.quit_with_jobs.alert)]).collect()
}
