//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::gnome::{
    GnomeAlertAnswer, GnomeAlertDialogPlan, GnomeBeforeConsequence, GnomeFileFilter, GnomeGatheringStep, GnomeJobAnswer, GnomeJobPresentationPlan, GnomeJobQuestionsPlan,
    GnomeJobEndingWords, GnomeKeepBothPlan, GnomePartRealisation, GnomePlan, GnomeRefusalsPlan, GnomeSettingControl, GnomeSettingsPlan, GnomeWindowTitle, GnomeSpelledNamePlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage, PlanSaid, PlanTextSlot, PlanTold};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &GnomePlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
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
pub(crate) fn everything_said(plan: &GnomePlan) -> (PlanSaid<'_, PlanLabel>, PlanSaid<'_, PlanMessage>) {
    let mut labels = PlanSaid::default();
    let mut messages = PlanSaid::default();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.catalog_actions.iter().map(|action| &action.label));
    labels.extend(plan.shortcuts_dialog.sections.iter().flat_map(|section| std::iter::once(&section.title).chain(section.items.iter().map(|item| &item.title))));
    labels.extend(plan.jobs.iter().flat_map(|job| [&job.activity, &job.act]));
    labels.extend(plan.jobs.iter().filter_map(|job| job.go_on.as_ref()));

    for window in plan.windows.iter() {
        match &window.header_bar.title {
            GnomeWindowTitle::Fixed(title) => labels.push(title),
            GnomeWindowTitle::OverTheDocument { title, subtitle } => {
                labels.push(title);
                labels.with(&PlanTextSlot::GNOME_SUBTITLE_OF_A_DOCUMENTS_FACTS, [subtitle]);
            }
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
                    messages.with(&PlanTextSlot::GNOME_FINDS_IN_THIS_FOLDER, [&found.headings.near]);
                    messages.with(&PlanTextSlot::GNOME_FINDS_ELSEWHERE, [&found.headings.elsewhere]);
                    for page in [Some(nothing_found), nothing_found_in_what_was_read.told()].into_iter().flatten() {
                        labels.push(&page.title);
                        messages.push(&page.description);
                    }
                }
                GnomePartRealisation::UtilityPane { several_selected, rows, .. } => {
                    labels.with(&PlanTextSlot::SEVERAL_SELECTED, several_selected);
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
    alerts.extend(plan.quit_with_jobs.as_ref().map(|asks| &asks.dialog));
    let none = &PlanTextSlot::WORDS_ONLY;
    let mut in_slots: Vec<(&GnomeAlertDialogPlan, &'static PlanTextSlot, &'static PlanTextSlot)> = alerts.into_iter().map(|alert| (alert, none, none)).collect();
    in_slots.extend([&name_taken.dialog, &name_taken_by_a_folder.dialog].map(|dialog| (dialog, &PlanTextSlot::HEADING_OF_A_TAKEN_NAME, &PlanTextSlot::TEXT_OF_A_TAKEN_NAME)));
    in_slots.push((&password.dialog, &PlanTextSlot::GNOME_HEADING_FOR_A_PASSWORD, &PlanTextSlot::QUESTION_FOR_A_PASSWORD));
    in_slots.push((&entry_failed.dialog, &PlanTextSlot::HEADING_OF_A_FAILED_ITEM, none));
    in_slots.push((&go_ahead.dialog, &PlanTextSlot::HEADING_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS));
    for (alert, heading, body) in in_slots {
        labels.with(heading, [&alert.heading]);
        messages.with(body, &alert.body);
        for response in alert.responses.iter() {
            let slot = if response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::GoAhead) { &PlanTextSlot::BUTTON_THAT_GOES_ON } else { none };
            labels.with(slot, [&response.label]);
        }
    }

    labels.extend([&name_taken.existing, &name_taken.incoming, &name_taken.for_all, &name_taken_by_a_folder.expander]);
    labels.with(&PlanTextSlot::SIZE_OF_A_FILE, [&name_taken.size]);
    labels.with(&PlanTextSlot::AGE_OF_A_FILE, [&name_taken.modified]);
    labels.with(&PlanTextSlot::JOB_THAT_ASKS, [&name_taken.about, &go_ahead.about]);
    let GnomeKeepBothPlan { expander, name, placeholder, response } = &name_taken.keep_both;
    labels.extend([expander, name, placeholder, response, &password.entry, &entry_failed.for_all]);
    messages.with(&PlanTextSlot::QUESTION_FOR_A_PASSWORD, [&password.body_after_a_wrong_one]);
    messages.with(&PlanTextSlot::TEXT_OF_MANY_FOLDERS_OF_ONE, [&go_ahead.body_of_one]);
    for (words, heading, body, of_one) in [
        (&go_ahead.so_far, &PlanTextSlot::HEADING_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS_OF_ONE),
        (&go_ahead.lacks_bytes, &PlanTextSlot::HEADING_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
        (&go_ahead.lacks_files, &PlanTextSlot::HEADING_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
    ] {
        labels.with(heading, [&words.heading]);
        messages.with(body, [&words.body]);
        messages.with(of_one, &words.body_of_one);
    }

    let GnomeJobPresentationPlan { one, several, waiting, ended, row, toast, not_done: _, report, leftover, notification, window, inhibit: _, because: _ } = &plan.job_presentation;
    labels.with(&PlanTextSlot::GNOME_JOB, [one]);
    labels.with(&PlanTextSlot::SEVERAL_JOBS, [several]);
    labels.extend([waiting, &window.title]);
    labels.with(&PlanTextSlot::AMOUNT_OF_A_KNOWN_TOTAL, [&row.of_a_known_total]);
    labels.with(&PlanTextSlot::AMOUNT_OF_AN_UNKNOWN_TOTAL, [&row.of_an_unknown_total]);
    labels.with(&PlanTextSlot::FOLDERS_OF_A_KNOWN_TOTAL, [&row.making_folders]);
    labels.with(&PlanTextSlot::FOLDERS_OF_AN_UNKNOWN_TOTAL, [&row.making_folders_of_an_unknown_total]);
    labels.extend([&row.queued.at_once, &row.queued.same_device, &row.queued.unfinished, &row.cancelling, &row.cleaning_up, &row.cancel, &row.answer, &row.details, &row.close]);
    labels.with(&PlanTextSlot::GNOME_TOAST, [&toast.completed]);
    labels.with(&PlanTextSlot::HEADING_OF_A_REPORT, [&report.subtitle]);
    labels.extend([&toast.open_folder, &report.title, &leftover.heading, &leftover.open_folder]);
    messages.with(&PlanTextSlot::GNOME_FOLDER_NOT_SHOWN, [&toast.folder_not_shown]);
    messages.with(&PlanTextSlot::OTHER_NAME_IN_A_REPORT, [&report.now_called]);
    messages.extend([&leftover.will_try_again, &leftover.folder_not_there, &leftover.given_up]);
    labels.with(&PlanTextSlot::GNOME_JOB_THAT_WAITS_IN_A_NOTIFICATION, [&notification.waiting_line]);
    labels.push(&notification.button);
    labels.with(&PlanTextSlot::GNOME_JOB_THAT_IS_DONE, [&ended.completed]);
    labels.with(&PlanTextSlot::GNOME_JOB_THAT_WAS_CANCELLED, [&ended.cancelled]);
    labels.with(&PlanTextSlot::GNOME_JOB_THAT_FAILED, [&ended.failed]);
    for (one, several) in sentences_of(ended).map(|(_, one, several)| (one, several)).into_iter().chain([(&report.not_named_one, &report.not_named_many)]) {
        messages.with(&PlanTextSlot::ONE_ITEM_OF_AN_ENDING, [one]);
        messages.with(&PlanTextSlot::SEVERAL_ITEMS_OF_AN_ENDING, [several]);
    }
    messages.with(&PlanTextSlot::UNCOUNTED_ITEMS_OF_AN_ENDING, [&ended.in_place_some, &ended.in_place_perhaps]);

    let GnomeRefusalsPlan { one, same_operation, settings_not_saved, setting_not_written, no_storage, other, line, lines: _, more, mistake, not_in_a_folder, no_such_destination, close, because: _ } = &plan.refusals;
    labels.with(&PlanTextSlot::GNOME_HEADING_OF_A_REFUSAL, [one]);
    labels.with(&PlanTextSlot::GNOME_HEADING_OF_SEVERAL_REFUSALS, [same_operation]);
    labels.with(&PlanTextSlot::LINE_OF_A_REFUSAL, [line]);
    labels.extend([settings_not_saved, other, close]);
    messages.with(&PlanTextSlot::GNOME_SETTINGS_FOLDER_IS_CLOSED, [&no_storage.folder_is_closed]);
    messages.with(&PlanTextSlot::REFUSALS_NOT_NAMED, [more]);
    messages.with(&PlanTextSlot::GNOME_NO_SUCH_DESTINATION, [no_such_destination]);
    messages.extend([&no_storage.app_is_incomplete, &no_storage.not_begun, mistake, not_in_a_folder, setting_not_written, &plan.row_in_doubt.description]);
    let GnomeSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = &plan.spelled_name;
    labels.push(one_space);
    labels.with(&PlanTextSlot::NAME_SPELLED_OUT, [spoken]);
    labels.with(&PlanTextSlot::SEVERAL_SPACES, [several_spaces]);
    labels.with(&PlanTextSlot::HIDDEN_CHARACTER, [one_character]);
    labels.with(&PlanTextSlot::SEVERAL_HIDDEN_CHARACTERS, [several_characters]);

    if let Some(GnomeSettingsPlan { taken: _, searchable: _, pages, locked, no_storage, because: _ }) = &plan.settings {
        messages.push(locked);
        messages.with(&PlanTextSlot::GNOME_NO_SETTING_CAN_BE_CHANGED, [no_storage]);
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
    use crate::{GnomeIdiomRules, resolve_gnome};

    /// Neither C21 nor the check that nothing is without words sees a text that is left out here. It has no slot either, then.
    #[test]
    fn no_text_of_the_platform_is_left_out() {
        let plan = resolve_gnome(&toy::HERBARIUM_APP, &GnomeIdiomRules::STANDARD, &[]).plan;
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
