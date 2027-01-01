//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::windows::{
    WindowsBandPlan, WindowsBeforeConsequence, WindowsCaption, WindowsFileTypes, WindowsGatheringStep, WindowsJobEndingWords, WindowsJobPresentationPlan,
    WindowsJobQuestionsPlan, WindowsLeftoverRowPlan, WindowsPartRealisation, WindowsPlan, WindowsRefusalsPlan, WindowsPromptPlan, WindowsSettingControl, WindowsSettingsPlan, WindowsClassicMenuItem, WindowsListWithoutRowsPlan, WindowsSpelledNamePlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage, PlanTold};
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

pub(crate) fn everything_said(plan: &WindowsPlan) -> (Vec<&PlanLabel>, Vec<&PlanMessage>) {
    let mut labels: Vec<&PlanLabel> = Vec::new();
    let mut messages: Vec<&PlanMessage> = Vec::new();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.catalog.iter().map(|supplied| &supplied.label));
    labels.extend(plan.jobs.iter().map(|job| &job.activity));
    labels.extend(plan.jobs.iter().filter_map(|job| job.go_on.as_ref()));

    for scene in plan.scenes.iter() {
        if let WindowsCaption::Fixed(title) = &scene.caption {
            labels.push(title);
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
                    labels.extend([&status.items.one, &status.items.other, &status.selected.one, &status.selected.other]);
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
                WindowsPartRealisation::DetailsPane { several_selected, .. } => labels.extend(several_selected),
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

    for (_, prompt) in prompts_of(plan) {
        labels.push(&prompt.heading);
        labels.extend(prompt.buttons.iter().map(|button| &button.label));
        messages.extend(&prompt.body);
    }

    // Without `..`, so that a new label cannot be left out.
    let WindowsJobPresentationPlan { one, several, waiting, ended, row, report, leftover, progress_frame, notification: _, because: _ } = &plan.job_presentation;
    labels.extend([one, several, waiting, &ended.completed, &ended.cancelled, &ended.failed, &progress_frame.caption_of_a_known_total, &progress_frame.close]);
    labels.extend([&row.of_a_known_total, &row.of_an_unknown_total, &row.making_folders, &row.making_folders_of_an_unknown_total, &row.queued.at_once, &row.queued.same_device, &row.queued.unfinished, &row.cancelling, &row.cleaning_up, &row.cancel, &row.answer, &row.details, &row.close]);
    let WindowsLeftoverRowPlan { heading, will_try_again, folder_not_there, given_up, show_in_folder, because: _ } = leftover;
    labels.extend([&report.heading, &report.close, heading, show_in_folder]);
    messages.extend([&report.now_called, &report.not_named_one, &report.not_named_many, will_try_again, folder_not_there, given_up]);
    messages.extend(sentences_of(ended).into_iter().flat_map(|(_, one, many)| [one, many]).chain([&ended.in_place_some, &ended.in_place_perhaps]));

    let WindowsJobQuestionsPlan { name_taken, name_taken_by_a_folder: _, password, entry_failed, go_ahead } = &plan.job_questions;
    labels.extend([&name_taken.existing, &name_taken.incoming, &name_taken.size, &name_taken.modified, &name_taken.for_all, &name_taken.about]);
    labels.extend([&password.field, &entry_failed.for_all]);
    labels.extend(plan.quit_with_jobs.iter().flat_map(|asks| [&asks.about, &asks.of_several]));
    messages.extend([&password.after_a_wrong_one, &go_ahead.body_of_one]);
    labels.push(&go_ahead.about);
    for words in [&go_ahead.so_far, &go_ahead.lacks_bytes, &go_ahead.lacks_files] {
        labels.push(&words.heading);
        messages.push(&words.body);
        messages.extend(&words.body_of_one);
    }

    let WindowsRefusalsPlan { one, same_operation, settings_not_saved, other, line, lines: _, more, mistake, close, because: _ } = &plan.refusals;
    labels.extend([one, same_operation, settings_not_saved, other, line, close]);
    messages.extend([more, mistake, &plan.row_in_doubt.description]);
    let WindowsSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = &plan.spelled_name;
    labels.extend([spoken, one_space, several_spaces, one_character, several_characters]);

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
