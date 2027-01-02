//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::windows::{
    WindowsBandPlan, WindowsBeforeConsequence, WindowsCaption, WindowsFileTypes, WindowsGatheringStep, WindowsJobAnswer, WindowsJobEndingWords, WindowsJobPresentationPlan,
    WindowsJobQuestionsPlan, WindowsLeftoverRowPlan, WindowsPartRealisation, WindowsPlan, WindowsRefusalsPlan, WindowsPromptAnswer, WindowsPromptPlan, WindowsSettingControl, WindowsSettingsPlan, WindowsClassicMenuItem, WindowsListWithoutRowsPlan, WindowsSpelledNamePlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage, PlanSaid, PlanTextSlot, PlanTold};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &WindowsPlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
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
pub(crate) fn everything_said(plan: &WindowsPlan) -> (PlanSaid<'_, PlanLabel>, PlanSaid<'_, PlanMessage>) {
    let mut labels = PlanSaid::default();
    let mut messages = PlanSaid::default();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.catalog.iter().map(|supplied| &supplied.label));
    labels.extend(plan.jobs.iter().map(|job| &job.activity));
    labels.extend(plan.jobs.iter().filter_map(|job| job.go_on.as_ref()));

    for scene in plan.scenes.iter() {
        if let WindowsCaption::Fixed(title) = &scene.caption {
            labels.with(&PlanTextSlot::TITLE_OF_A_DOCUMENTS_FACTS, [title]);
        }
        labels.extend(scene.frame.classic_menu_bar.iter().map(|menu| &menu.title));
        for band in scene.frame.bands.iter() {
            match band {
                WindowsBandPlan::Collection(collection) => {
                    labels.extend(collection.columns.iter().map(|column| &column.title));
                    labels.extend(collection.column_memory.iter().map(|memory| &memory.reset));
                    let WindowsListWithoutRowsPlan { document_is_empty, folder_is_empty, not_all_was_read } = &collection.empty;
                    messages.extend([document_is_empty, folder_is_empty, not_all_was_read].into_iter().filter_map(PlanTold::told).map(|says| &says.text));
                }
                WindowsBandPlan::Status(status) => {
                    labels.with(&PlanTextSlot::WINDOWS_ONE_IN_THE_STATUS_BAR, [&status.items.one, &status.selected.one]);
                    labels.with(&PlanTextSlot::WINDOWS_SEVERAL_IN_THE_STATUS_BAR, [&status.items.other, &status.selected.other]);
                }
                WindowsBandPlan::Commands(commands) => labels.extend(crate::wording::menus_in(commands).map(|menu| &menu.label)),
                WindowsBandPlan::WholeClient => {}
            }
        }
        labels.extend(scene.frame.classic_menu_bar.iter().flat_map(|menu| menu.items.iter()).filter_map(|item| match item {
            WindowsClassicMenuItem::Submenu { title, .. } => Some(title),
            _ => None,
        }));
        for part in scene.parts.iter() {
            match &part.realised_as {
                WindowsPartRealisation::SearchBox { placeholder, ignoring_case: _, nothing_found, nothing_found_in_what_was_read } => {
                    labels.push(placeholder);
                    messages.push(&nothing_found.text);
                    messages.extend(nothing_found_in_what_was_read.told().map(|says| &says.text));
                }
                WindowsPartRealisation::DetailsPane { several_selected, .. } => labels.with(&PlanTextSlot::SEVERAL_SELECTED, several_selected),
                WindowsPartRealisation::Unreadable(bar) => labels.extend([&bar.heading, &bar.incomplete]),
                WindowsPartRealisation::InDoubt(bar) => messages.extend([&bar.described_in_more_than_one_way, &bar.opened_though_damaged]),
                WindowsPartRealisation::Placeholder(page) => {
                    labels.push(&page.heading);
                    messages.extend(&page.explanation);
                }
                WindowsPartRealisation::InfoBar(bar) => messages.push(&bar.message),
                WindowsPartRealisation::CollectionBand
                | WindowsPartRealisation::BreadcrumbBar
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

    let (none, asks) = (&PlanTextSlot::WORDS_ONLY, &plan.job_questions);
    // By which prompt it is, since an app may call a question of its own as it likes.
    let mut in_slots: Vec<(&WindowsPromptPlan, &'static PlanTextSlot, &'static PlanTextSlot)> = vec![
        (&asks.name_taken.prompt, &PlanTextSlot::HEADING_OF_A_TAKEN_NAME, &PlanTextSlot::TEXT_OF_A_TAKEN_NAME),
        (&asks.name_taken_by_a_folder.prompt, &PlanTextSlot::HEADING_OF_A_TAKEN_NAME, &PlanTextSlot::TEXT_OF_A_TAKEN_NAME),
        (&asks.password.prompt, &PlanTextSlot::QUESTION_FOR_A_PASSWORD, none),
        (&asks.entry_failed.prompt, &PlanTextSlot::HEADING_OF_A_FAILED_ITEM, none),
        (&asks.go_ahead.prompt, &PlanTextSlot::HEADING_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS),
    ];
    in_slots.extend(plan.quit_with_jobs.iter().map(|asks| (&asks.prompt, &PlanTextSlot::QUESTION_BEFORE_QUITTING, none)));
    for (_, prompt) in prompts_of(plan) {
        let (heading, body) = in_slots.iter().find(|(other, ..)| std::ptr::eq(*other, prompt)).map_or((none, none), |(_, heading, body)| (*heading, *body));
        labels.with(heading, [&prompt.heading]);
        messages.with(body, &prompt.body);
        for button in prompt.buttons.iter() {
            labels.with(if button.answer == WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::GoAhead) { &PlanTextSlot::BUTTON_THAT_GOES_ON } else { none }, [&button.label]);
        }
    }

    // Without `..`, so that a new label cannot be left out.
    let WindowsJobPresentationPlan { one, several, waiting, ended, row, report, leftover, progress_frame, notification: _, because: _ } = &plan.job_presentation;
    labels.with(&PlanTextSlot::JOB, [one]);
    labels.with(&PlanTextSlot::SEVERAL_JOBS, [several]);
    labels.with(&PlanTextSlot::WINDOWS_CAPTION_OF_A_KNOWN_TOTAL, [&progress_frame.caption_of_a_known_total]);
    labels.extend([waiting, &progress_frame.close]);
    labels.with(&PlanTextSlot::JOB_THAT_IS_DONE, [&ended.completed]);
    labels.with(&PlanTextSlot::JOB_THAT_WAS_CANCELLED, [&ended.cancelled]);
    labels.with(&PlanTextSlot::JOB_THAT_FAILED, [&ended.failed]);
    labels.with(&PlanTextSlot::AMOUNT_OF_A_KNOWN_TOTAL, [&row.of_a_known_total]);
    labels.with(&PlanTextSlot::AMOUNT_OF_AN_UNKNOWN_TOTAL, [&row.of_an_unknown_total]);
    labels.with(&PlanTextSlot::FOLDERS_OF_A_KNOWN_TOTAL, [&row.making_folders]);
    labels.with(&PlanTextSlot::FOLDERS_OF_AN_UNKNOWN_TOTAL, [&row.making_folders_of_an_unknown_total]);
    labels.extend([&row.queued.at_once, &row.queued.same_device, &row.queued.unfinished, &row.cancelling, &row.cleaning_up, &row.cancel, &row.answer, &row.details, &row.close]);
    let WindowsLeftoverRowPlan { heading, will_try_again, folder_not_there, given_up, show_in_folder, because: _ } = leftover;
    labels.with(&PlanTextSlot::HEADING_OF_A_REPORT, [&report.heading]);
    labels.extend([&report.close, heading, show_in_folder]);
    messages.with(&PlanTextSlot::OTHER_NAME_IN_A_REPORT, [&report.now_called]);
    messages.extend([will_try_again, folder_not_there, given_up]);
    for (one, several) in sentences_of(ended).map(|(_, one, several)| (one, several)).into_iter().chain([(&report.not_named_one, &report.not_named_many)]) {
        messages.with(&PlanTextSlot::ONE_ITEM_OF_AN_ENDING, [one]);
        messages.with(&PlanTextSlot::SEVERAL_ITEMS_OF_AN_ENDING, [several]);
    }
    messages.with(&PlanTextSlot::UNCOUNTED_ITEMS_OF_AN_ENDING, [&ended.in_place_some, &ended.in_place_perhaps]);

    let WindowsJobQuestionsPlan { name_taken, name_taken_by_a_folder: _, password, entry_failed, go_ahead } = &plan.job_questions;
    labels.extend([&name_taken.existing, &name_taken.incoming, &name_taken.for_all]);
    labels.with(&PlanTextSlot::SIZE_OF_A_FILE, [&name_taken.size]);
    labels.with(&PlanTextSlot::AGE_OF_A_FILE, [&name_taken.modified]);
    labels.with(&PlanTextSlot::JOB_THAT_ASKS, [&name_taken.about, &go_ahead.about]);
    labels.extend([&password.field, &entry_failed.for_all]);
    for asks in plan.quit_with_jobs.iter() {
        labels.with(&PlanTextSlot::JOB, [&asks.about]);
        labels.with(&PlanTextSlot::QUESTION_BEFORE_QUITTING_WITH_SEVERAL, [&asks.of_several]);
    }
    messages.push(&password.after_a_wrong_one);
    messages.with(&PlanTextSlot::TEXT_OF_MANY_FOLDERS_OF_ONE, [&go_ahead.body_of_one]);
    for (words, heading, text, of_one) in [
        (&go_ahead.so_far, &PlanTextSlot::HEADING_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS_OF_ONE),
        (&go_ahead.lacks_bytes, &PlanTextSlot::HEADING_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
        (&go_ahead.lacks_files, &PlanTextSlot::HEADING_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
    ] {
        labels.with(heading, [&words.heading]);
        messages.with(text, [&words.body]);
        messages.with(of_one, &words.body_of_one);
    }

    let WindowsRefusalsPlan { one, same_operation, settings_not_saved, other, line, lines: _, more, mistake, close, because: _ } = &plan.refusals;
    labels.with(&PlanTextSlot::HEADING_OF_A_REFUSAL, [one]);
    labels.with(&PlanTextSlot::HEADING_OF_SEVERAL_REFUSALS, [same_operation]);
    labels.with(&PlanTextSlot::LINE_OF_A_REFUSAL, [line]);
    labels.extend([settings_not_saved, other, close]);
    messages.with(&PlanTextSlot::REFUSALS_NOT_NAMED, [more]);
    messages.extend([mistake, &plan.row_in_doubt.description]);
    let WindowsSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = &plan.spelled_name;
    labels.push(one_space);
    labels.with(&PlanTextSlot::NAME_SPELLED_OUT, [spoken]);
    labels.with(&PlanTextSlot::SEVERAL_SPACES, [several_spaces]);
    labels.with(&PlanTextSlot::HIDDEN_CHARACTER, [one_character]);
    labels.with(&PlanTextSlot::SEVERAL_HIDDEN_CHARACTERS, [several_characters]);

    if let Some(WindowsSettingsPlan { taken: _, caption, default_width: _, default_height: _, column_width: _, pages, locked, no_storage, because: _ }) = &plan.settings {
        labels.push(caption);
        messages.extend([locked, no_storage]);
        labels.extend(pages.iter().filter_map(|page| page.title.as_ref()));
        for group in pages.iter().flat_map(|page| page.groups.iter()) {
            labels.extend(&group.title);
            for row in group.rows.iter() {
                labels.push(&row.header);
                messages.extend(&row.description);
                match &row.control {
                    WindowsSettingControl::ComboBox { choices } => labels.extend(choices.iter().map(|choice| &choice.label)),
                    WindowsSettingControl::FolderButton { choose, none } => labels.extend([choose, none]),
                    WindowsSettingControl::ToggleSwitch | WindowsSettingControl::NumberBox | WindowsSettingControl::TextBox => {}
                }
            }
        }
    }

    (labels, messages)
}

/// What is said of each class of what a job did not do as asked, and of what a cancelled one had finished, for one and for several. Without `..`, so that a class that is
/// added is among them.
pub(crate) fn sentences_of(ended: &WindowsJobEndingWords) -> [(&'static str, &PlanMessage, &PlanMessage); 5] {
    let WindowsJobEndingWords {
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

/// Which question it is, for whoever reads what is wrong with it.
pub(crate) const TAKEN_BY_A_FOLDER: &str = "a name that a folder has";

/// Every prompt, and the wire id of what it is about; of those that no app declares, what they
/// are about in words.
pub(crate) fn prompts_of(plan: &WindowsPlan) -> Vec<(&'static str, &WindowsPromptPlan)> {
    let questions = plan.questions.iter().map(|question| (question.question.0, &question.prompt));
    let consequences = plan.consequences.iter().filter_map(|consequence| match &consequence.before {
        WindowsBeforeConsequence::Ask(prompt) => Some((consequence.action.0, prompt)),
        WindowsBeforeConsequence::ProceedWithoutAsking => None,
    });
    let WindowsJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead } = &plan.job_questions;
    let of_jobs = [("a name that is taken", &name_taken.prompt), (TAKEN_BY_A_FOLDER, &name_taken_by_a_folder.prompt), ("a password", &password.prompt), ("an entry that failed", &entry_failed.prompt), ("going ahead", &go_ahead.prompt)];
    let quitting = plan.quit_with_jobs.iter().map(|asks| ("quitting", &asks.prompt));
    questions.chain(consequences).chain(of_jobs).chain(quitting).collect()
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
    use crate::{WindowsIdiomRules, resolve_windows};

    /// Neither C21 nor the check that nothing is without words sees a text that is left out here. It has no slot either, then.
    #[test]
    fn no_text_of_the_platform_is_left_out() {
        let plan = resolve_windows(&toy::HERBARIUM_APP, &WindowsIdiomRules::STANDARD, &[]).plan;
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
