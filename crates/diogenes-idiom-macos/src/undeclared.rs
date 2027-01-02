//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::macos::{
    MacosAlertAnswer, MacosAlertPlan, MacosBeforeConsequence, MacosGatheringPanel, MacosJobAnswer, MacosJobEndingWords, MacosJobPresentationPlan, MacosJobQuestionsPlan, MacosMenuItem, MacosMenuPlan,
    MacosLeftoverRowPlan, MacosPartRealisation, MacosPlan, MacosRefusalsPlan, MacosSettingControl, MacosSettingsPlan, MacosWindowKind, MacosTableWithoutRowsPlan, MacosSpelledNamePlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage, PlanSaid, PlanTextSlot, PlanTold};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &MacosPlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
    let (labels, messages) = everything_said(plan);
    let phrases = labels.said().filter_map(|label| label.undeclared_phrase(definition.phrases)).map(|key| IdiomDiagnostic::UndeclaredPhrase { key });
    let messages = messages.said().filter_map(|told| told.undeclared_message(definition.messages)).map(|key| IdiomDiagnostic::UndeclaredMessage { key });

    let mut missing = Vec::new();
    for diagnostic in phrases.chain(messages) {
        if !missing.contains(&diagnostic) {
            missing.push(diagnostic);
        }
    }
    missing
}

/// What a plan says anywhere, each text with what whoever shows it puts in.
pub(crate) fn everything_said(plan: &MacosPlan) -> (PlanSaid<'_, PlanLabel>, PlanSaid<'_, PlanMessage>) {
    let mut labels = PlanSaid::default();
    let mut messages = PlanSaid::default();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.jobs.iter().map(|job| &job.activity));
    labels.extend(plan.jobs.iter().filter_map(|job| job.go_on.as_ref()));
    labels.extend(plan.automation.app_intents.iter().map(|intent| &intent.title));
    for menu in plan.menu_bar.menus.iter() {
        in_menu(menu, &mut labels);
    }

    for window in plan.windows.iter() {
        if let MacosWindowKind::Auxiliary { title } = &window.kind {
            labels.with(&PlanTextSlot::TITLE_OF_A_DOCUMENTS_FACTS, [title]);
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
                    messages.with(&PlanTextSlot::FOLDER_SHOWN_IN_PART, partly_shown.iter().map(|says| &says.text));
                    for page in [Some(nothing_found), nothing_found_in_what_was_read.told()].into_iter().flatten() {
                        labels.push(&page.heading);
                        messages.push(&page.explanation);
                    }
                }
                MacosPartRealisation::Inspector { shown_at_first: _, several_selected } => labels.with(&PlanTextSlot::SEVERAL_SELECTED, several_selected),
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

    let (none, asks) = (&PlanTextSlot::WORDS_ONLY, &plan.job_questions);
    // By which alert it is, since an app may call a question of its own as it likes.
    let in_slots: [(&MacosAlertPlan, &'static PlanTextSlot, &'static PlanTextSlot); 6] = [
        (&asks.name_taken.alert, &PlanTextSlot::MACOS_MESSAGE_OF_A_TAKEN_NAME, none),
        (&asks.name_taken_by_a_folder.alert, &PlanTextSlot::MACOS_MESSAGE_OF_A_TAKEN_NAME, none),
        (&asks.password.alert, &PlanTextSlot::QUESTION_FOR_A_PASSWORD, none),
        (&asks.entry_failed.alert, &PlanTextSlot::HEADING_OF_A_FAILED_ITEM, none),
        (&asks.go_ahead.alert, &PlanTextSlot::HEADING_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS),
        (&plan.quit_with_jobs.alert, &PlanTextSlot::QUESTION_BEFORE_QUITTING, none),
    ];
    for (_, alert) in alerts_of(plan) {
        let (message, informative) = in_slots.iter().find(|(other, ..)| std::ptr::eq(*other, alert)).map_or((none, none), |(_, message, informative)| (*message, *informative));
        labels.with(message, [&alert.message_text]);
        messages.with(informative, &alert.informative_text);
        for button in alert.buttons.iter() {
            labels.with(if button.answer == MacosAlertAnswer::AnswerJob(MacosJobAnswer::GoAhead) { &PlanTextSlot::BUTTON_THAT_GOES_ON } else { none }, [&button.label]);
        }
    }

    // Without `..`, so that a new label cannot be left out.
    let MacosJobPresentationPlan { one, waiting, ended, row, report, leftover, progress_window, notification: _, because: _ } = &plan.job_presentation;
    labels.with(&PlanTextSlot::JOB, [one]);
    labels.extend([waiting, &progress_window.title]);
    labels.with(&PlanTextSlot::JOB_THAT_IS_DONE, [&ended.completed]);
    labels.with(&PlanTextSlot::JOB_THAT_WAS_CANCELLED, [&ended.cancelled]);
    labels.with(&PlanTextSlot::JOB_THAT_FAILED, [&ended.failed]);
    labels.with(&PlanTextSlot::AMOUNT_OF_A_KNOWN_TOTAL, [&row.of_a_known_total]);
    labels.with(&PlanTextSlot::AMOUNT_OF_AN_UNKNOWN_TOTAL, [&row.of_an_unknown_total]);
    labels.with(&PlanTextSlot::FOLDERS_OF_A_KNOWN_TOTAL, [&row.making_folders]);
    labels.with(&PlanTextSlot::FOLDERS_OF_AN_UNKNOWN_TOTAL, [&row.making_folders_of_an_unknown_total]);
    labels.extend([&row.queued.at_once, &row.queued.same_device, &row.queued.unfinished, &row.cancelling, &row.cleaning_up, &row.cancel, &row.answer, &row.details, &row.close]);
    let MacosLeftoverRowPlan { heading, will_try_again, folder_not_there, given_up, show_in_finder, because: _ } = leftover;
    labels.with(&PlanTextSlot::HEADING_OF_A_REPORT, [&report.heading]);
    labels.extend([&report.close, heading, show_in_finder]);
    messages.with(&PlanTextSlot::OTHER_NAME_IN_A_REPORT, [&report.now_called]);
    messages.extend([will_try_again, folder_not_there, given_up]);
    for (one, several) in sentences_of(ended).map(|(_, one, several)| (one, several)).into_iter().chain([(&report.not_named_one, &report.not_named_many)]) {
        messages.with(&PlanTextSlot::ONE_ITEM_OF_AN_ENDING, [one]);
        messages.with(&PlanTextSlot::SEVERAL_ITEMS_OF_AN_ENDING, [several]);
    }
    messages.with(&PlanTextSlot::UNCOUNTED_ITEMS_OF_AN_ENDING, [&ended.in_place_some, &ended.in_place_perhaps]);

    let MacosJobQuestionsPlan { name_taken, name_taken_by_a_folder: _, password, entry_failed, go_ahead, without_window: _ } = &plan.job_questions;
    labels.extend([&name_taken.existing, &name_taken.incoming, &name_taken.for_all]);
    labels.with(&PlanTextSlot::SIZE_OF_A_FILE, [&name_taken.size]);
    labels.with(&PlanTextSlot::AGE_OF_A_FILE, [&name_taken.modified]);
    labels.with(&PlanTextSlot::JOB_THAT_ASKS, [&name_taken.about, &go_ahead.about]);
    labels.extend([&password.field, &entry_failed.for_all]);
    labels.with(&PlanTextSlot::JOB, [&plan.quit_with_jobs.about]);
    labels.with(&PlanTextSlot::QUESTION_BEFORE_QUITTING_WITH_SEVERAL, [&plan.quit_with_jobs.of_several]);
    messages.push(&password.after_a_wrong_one);
    messages.with(&PlanTextSlot::TEXT_OF_MANY_FOLDERS_OF_ONE, [&go_ahead.informative_text_of_one]);
    for (words, heading, text, of_one) in [
        (&go_ahead.so_far, &PlanTextSlot::HEADING_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS_OF_ONE),
        (&go_ahead.lacks_bytes, &PlanTextSlot::HEADING_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
        (&go_ahead.lacks_files, &PlanTextSlot::HEADING_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
    ] {
        labels.with(heading, [&words.message_text]);
        messages.with(text, [&words.informative_text]);
        messages.with(of_one, &words.informative_text_of_one);
    }

    let MacosRefusalsPlan { one, same_operation, settings_not_saved, other, line, lines: _, more, mistake, close, sheet_prevents_termination: _, without_window: _, because: _ } = &plan.refusals;
    labels.with(&PlanTextSlot::HEADING_OF_A_REFUSAL, [one]);
    labels.with(&PlanTextSlot::HEADING_OF_SEVERAL_REFUSALS, [same_operation]);
    labels.with(&PlanTextSlot::LINE_OF_A_REFUSAL, [line]);
    labels.extend([settings_not_saved, other, close]);
    messages.with(&PlanTextSlot::REFUSALS_NOT_NAMED, [more]);
    messages.extend([mistake, &plan.row_in_doubt.description]);
    let MacosSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = &plan.spelled_name;
    labels.push(one_space);
    labels.with(&PlanTextSlot::NAME_SPELLED_OUT, [spoken]);
    labels.with(&PlanTextSlot::SEVERAL_SPACES, [several_spaces]);
    labels.with(&PlanTextSlot::HIDDEN_CHARACTER, [one_character]);
    labels.with(&PlanTextSlot::SEVERAL_HIDDEN_CHARACTERS, [several_characters]);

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

fn in_menu<'a>(menu: &'a MacosMenuPlan, labels: &mut PlanSaid<'a, PlanLabel>) {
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

#[cfg(test)]
#[expect(dead_code, reason = "the tests of what a rule says use the rest of it")]
#[path = "../../diogenes-plan/tests/platform_words/mod.rs"]
mod platform_words;
#[cfg(test)]
#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

#[cfg(test)]
mod tests {
    use diogenes_plan::{PlanLabelText, PlanMessageText};

    use super::*;
    use crate::{MacosIdiomRules, resolve_macos};

    /// Neither C21 nor the check that nothing is without words sees a text that is left out here. It has no slot either, then.
    #[test]
    fn no_text_of_the_platform_is_left_out() {
        let plan = resolve_macos(&toy::HERBARIUM_APP, &MacosIdiomRules::STANDARD, &[]).plan;
        let (labels, messages) = everything_said(&plan);
        let labels = labels.said().filter_map(|label| if let PlanLabelText::Platform { text } = &label.text { Some(format!("{text:?}")) } else { None });
        let messages = messages.said().filter_map(|message| if let PlanMessageText::Platform { text } = &message.text { Some(format!("{text:?}")) } else { None });
        let walked: Vec<_> = labels.chain(messages).collect();
        let mut printed: Vec<_> = platform_words::platform_words(&plan).into_iter().map(|text| format!("\"{text}\"")).collect();
        for text in &walked {
            let there = printed.iter().position(|other| other == text);
            printed.swap_remove(there.unwrap_or_else(|| panic!("{text} is looked at more often than it is in the plan")));
        }
        assert_eq!(printed, [""; 0], "these are in the plan, and nothing looks at them");
    }
}
