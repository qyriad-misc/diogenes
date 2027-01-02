//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::kde::{
    KdeActionMaker, KdeBeforeClosingSeveral, KdeBeforeConsequence, KdeCatalogActionMaker, KdeHousing, KdeFormRow, KdeGatheringDialog, KdeGuiItem, KdeJobEndingsPlan, KdeJobQuestionsPlan, KdeMenuItem, KdeMenuPlan, KdeMessageBoxAnswer, KdeMessageBoxPlan, KdeMessageBoxText,
    KdePartRealisation, KdePlan, KdeRefusalsPlan, KdeSettingControl, KdeSettingNotWrittenPlan, KdeSettingsPlan, KdeTitleOfWorkedOn, KdeWindowFrame, KdeViewWithoutRowsPlan, KdeSpelledNamePlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage, PlanSaid, PlanTextSlot, PlanTold};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &KdePlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
    let said = Said::by(plan);
    let phrases = said.labels.said().filter_map(|label| label.undeclared_phrase(definition.phrases)).map(|key| IdiomDiagnostic::UndeclaredPhrase { key });
    let messages =
        said.messages.said().filter_map(|told| told.undeclared_message(definition.messages)).map(|key| IdiomDiagnostic::UndeclaredMessage { key });

    let mut missing = Vec::new();
    for diagnostic in phrases.chain(messages) {
        if !missing.contains(&diagnostic) {
            missing.push(diagnostic);
        }
    }
    missing
}

/// What a plan says anywhere, each text with what whoever shows it puts in.
#[derive(Debug, Default)]
pub(crate) struct Said<'a> {
    pub(crate) labels: PlanSaid<'a, PlanLabel>,
    pub(crate) messages: PlanSaid<'a, PlanMessage>,
}

/// What is said of each class of what a job did not do as asked, and of what a cancelled one had finished, for one and for several. Without `..`, so that a class that is
/// added is among them.
pub(crate) fn sentences_of(endings: &KdeJobEndingsPlan) -> [(&'static str, &PlanMessage, &PlanMessage); 5] {
    let KdeJobEndingsPlan {
        left_out_one, left_out_many, left_incomplete_one, left_incomplete_many,
        called_otherwise_one, called_otherwise_many, kept_as_chosen_one, kept_as_chosen_many,
        in_place_one, in_place_many, in_place_some: _, in_place_perhaps: _,
        line: _, left_behind_title: _, message: _, report: _, leftover: _, because: _,
    } = endings;
    [
        ("were left out", left_out_one, left_out_many),
        ("were left incomplete", left_incomplete_one, left_incomplete_many),
        ("have another name", called_otherwise_one, called_otherwise_many),
        ("were kept as chosen", kept_as_chosen_one, kept_as_chosen_many),
        ("were finished before the job stopped", in_place_one, in_place_many),
    ]
}

/// What the boxes about a job are titled that has ended or never began (0059): the slot of the title with a name, and of the one without.
fn titles_of_boxes_about_jobs(plan: &KdePlan) -> [(&KdeTitleOfWorkedOn, [&'static PlanTextSlot; 2]); 3] {
    [
        (&plan.not_done.title, [&PlanTextSlot::KDE_TITLE_OF_WHAT_WAS_NOT_DONE, &PlanTextSlot::KDE_NAMELESS_TITLE_OF_WHAT_WAS_NOT_DONE]),
        (&plan.job_endings.left_behind_title, [&PlanTextSlot::KDE_TITLE_OF_WHAT_A_JOB_DID, &PlanTextSlot::KDE_NAMELESS_TITLE_OF_WHAT_A_JOB_DID]),
        (&plan.job_endings.report.title, [&PlanTextSlot::KDE_TITLE_OF_WHAT_A_JOB_DID, &PlanTextSlot::KDE_NAMELESS_TITLE_OF_WHAT_A_JOB_DID]),
    ]
}

impl<'a> Said<'a> {
    pub(crate) fn by(plan: &'a KdePlan) -> Self {
        let mut said = Self::default();
        said.collect(plan);
        said
    }

    fn collect(&mut self, plan: &'a KdePlan) {
        self.labels.extend(plan.actions.iter().filter_map(|action| match &action.made_by {
            KdeActionMaker::Custom(custom) => Some(&custom.label),
            KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
        }));
        self.labels.extend(plan.actions.iter().filter_map(|action| action.description.as_ref()));
        self.labels.extend(plan.catalog_actions.iter().filter_map(|action| match &action.made_by {
            KdeCatalogActionMaker::Custom(custom) => Some(&custom.label),
            KdeCatalogActionMaker::ActionMenu { label, .. } => Some(label),
            _ => None,
        }));
        self.labels.extend(plan.catalog_actions.iter().filter_map(|action| action.category.as_ref()));
        self.labels.extend(plan.jobs.iter().flat_map(|job| [&job.activity, &job.act, &job.about_label, &job.destination_label]));
        self.labels.extend(plan.jobs.iter().filter_map(|job| job.go_on.as_ref()));
        let KdeJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed: _, go_ahead, while_unanswered } = &plan.job_questions;
        self.labels.extend([&name_taken.title, &name_taken.refused_title, &name_taken_by_a_folder.title, while_unanswered]);
        self.labels.extend([&plan.queued.at_once, &plan.queued.same_device, &plan.queued.unfinished, &plan.cleaning_up]);
        self.messages.with(&PlanTextSlot::KDE_QUESTION_FOR_THE_PASSWORD_OF_AN_ITEM, [&password.prompt_for_entry]);
        self.messages.with(&PlanTextSlot::KDE_QUESTION_FOR_THE_PASSWORD_OF_THE_WHOLE, [&password.prompt_for_the_whole]);
        self.messages.push(&password.after_a_wrong_one);
        let KdeJobEndingsPlan { line, message, report, leftover, .. } = &plan.job_endings;
        for (title, [named, nameless]) in titles_of_boxes_about_jobs(plan) {
            self.labels.with(named, [&title.named]);
            self.labels.with(nameless, [&title.nameless]);
        }
        for (one, several) in sentences_of(&plan.job_endings).map(|(_, one, several)| (one, several)).into_iter().chain([(&report.not_named_one, &report.not_named_many)]) {
            self.messages.with(&PlanTextSlot::ONE_ITEM_OF_AN_ENDING, [one]);
            self.messages.with(&PlanTextSlot::SEVERAL_ITEMS_OF_AN_ENDING, [several]);
        }
        self.messages.with(&PlanTextSlot::UNCOUNTED_ITEMS_OF_AN_ENDING, [&plan.job_endings.in_place_some, &plan.job_endings.in_place_perhaps]);
        self.labels.with(&PlanTextSlot::KDE_LINE_OF_A_JOB, [line]);
        self.labels.extend([&message.details, &leftover.heading, &leftover.open_folder]);
        self.messages.with(&PlanTextSlot::HEADING_OF_A_REPORT, [&report.text]);
        self.messages.with(&PlanTextSlot::OTHER_NAME_IN_A_REPORT, [&report.now_called]);
        self.messages.extend([&leftover.will_try_again, &leftover.folder_not_there, &leftover.given_up]);
        self.messages.push(&plan.row_in_doubt.description);
        let KdeSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = &plan.spelled_name;
        self.labels.push(one_space);
        self.labels.with(&PlanTextSlot::NAME_SPELLED_OUT, [spoken]);
        self.labels.with(&PlanTextSlot::SEVERAL_SPACES, [several_spaces]);
        self.labels.with(&PlanTextSlot::HIDDEN_CHARACTER, [one_character]);
        self.labels.with(&PlanTextSlot::SEVERAL_HIDDEN_CHARACTERS, [several_characters]);
        self.message_box(&go_ahead.message_box, [&PlanTextSlot::HEADING_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS, &PlanTextSlot::BUTTON_THAT_GOES_ON]);
        self.labels.with(&PlanTextSlot::JOB_THAT_ASKS, [&go_ahead.about]);
        self.messages.with(&PlanTextSlot::TEXT_OF_MANY_FOLDERS_OF_ONE, [&go_ahead.text_of_one]);
        for (words, title, text, of_one) in [
            (&go_ahead.so_far, &PlanTextSlot::HEADING_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS, &PlanTextSlot::TEXT_OF_MANY_FOLDERS_OF_ONE),
            (&go_ahead.lacks_bytes, &PlanTextSlot::HEADING_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
            (&go_ahead.lacks_files, &PlanTextSlot::HEADING_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM, &PlanTextSlot::TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE),
        ] {
            self.labels.with(title, [&words.title]);
            self.messages.with(text, [&words.text]);
            self.messages.with(of_one, &words.text_of_one);
        }
        self.labels.with(&PlanTextSlot::FOLDERS_OF_A_KNOWN_TOTAL, [&plan.making_folders.of_a_known_total]);
        self.labels.with(&PlanTextSlot::FOLDERS_OF_AN_UNKNOWN_TOTAL, [&plan.making_folders.of_an_unknown_total]);
        let KdeRefusalsPlan { line, several, settings_not_saved, mistake, setting_not_written, because: _ } = &plan.refusals;
        self.labels.with(&PlanTextSlot::LINE_OF_A_REFUSAL, [line]);
        self.messages.extend([several, settings_not_saved, mistake]);
        for (clause, slot) in clauses_of(setting_not_written) {
            self.labels.with(slot, [clause]);
        }
        plan.settings.iter().for_each(|settings| self.settings(settings));
        plan.quit_with_jobs.iter().for_each(|message_box| self.message_box(message_box, [&PlanTextSlot::WORDS_ONLY, &PlanTextSlot::KDE_QUESTION_BEFORE_QUITTING, &PlanTextSlot::WORDS_ONLY]));

        for window in plan.windows.iter() {
            match &window.frame {
                KdeWindowFrame::Dialog { title } => self.labels.with(&PlanTextSlot::TITLE_OF_A_DOCUMENTS_FACTS, [title]),
                KdeWindowFrame::XmlGuiWindow(gui) => {
                    gui.menu_bar.iter().for_each(|menu| self.menu(menu));
                    self.labels.extend(gui.tool_bars.iter().filter_map(|bar| bar.title.as_ref()));
                }
            }
            for part in window.parts.iter() {
                self.part(&part.realised_as);
            }
            if let Some(KdeHousing::Tabs(tabs)) = window.housing.as_ref().map(|housing| &housing.housing) {
                self.labels.extend(tabs.tab_menu.iter().map(|item| &item.label));
                if let KdeBeforeClosingSeveral::Ask(asks) = &tabs.before_closing_several {
                    self.labels.extend([&asks.title, &asks.do_not_ask_again]);
                    self.labels.extend([&asks.close_window, &asks.close_tab].into_iter().filter_map(|item| match item {
                        KdeGuiItem::Custom { label, .. } => Some(label),
                        KdeGuiItem::StandardDelete | KdeGuiItem::StandardCancel => None,
                    }));
                    self.messages.push(&asks.message);
                }
            }
        }

        for gathering in plan.gathering.iter() {
            match &gathering.dialog {
                KdeGatheringDialog::FileDialog(file) => self.labels.extend([Some(&file.title), file.accept_label.as_ref()].into_iter().flatten()),
                KdeGatheringDialog::FileWidgetWithOptions { file, options } => {
                    self.labels.extend([Some(&file.title), file.accept_label.as_ref()].into_iter().flatten());
                    self.rows(options);
                }
                KdeGatheringDialog::PasswordDialog { prompt, .. } => self.labels.push(prompt),
                KdeGatheringDialog::FormDialog { title, rows, accept_label } => {
                    self.labels.extend([title, accept_label]);
                    self.rows(rows);
                }
            }
        }

        for consequence in plan.consequences.iter() {
            match &consequence.before {
                KdeBeforeConsequence::Ask(message_box) => self.message_box(message_box, [&PlanTextSlot::WORDS_ONLY; 3]),
                KdeBeforeConsequence::ProceedWithoutAsking => {}
            }
        }
        plan.questions.iter().for_each(|question| self.message_box(&question.message_box, [&PlanTextSlot::WORDS_ONLY; 3]));
    }

    fn settings(&mut self, settings: &'a KdeSettingsPlan) {
        self.messages.extend([&settings.locked, &settings.no_storage]);
        self.labels.extend(settings.pages.iter().map(|page| &page.title));
        for group in settings.pages.iter().flat_map(|page| page.groups.iter()) {
            self.labels.extend(&group.title);
            for row in group.rows.iter() {
                self.labels.push(&row.label);
                self.messages.extend(&row.explanation);
                match &row.control {
                    KdeSettingControl::RadioButtons { choices } | KdeSettingControl::ComboBox { choices } => self.labels.extend(choices.iter().map(|choice| &choice.label)),
                    KdeSettingControl::FolderRequester { none } => self.labels.push(none),
                    KdeSettingControl::CheckBox | KdeSettingControl::SpinBox | KdeSettingControl::LineEdit => {}
                }
            }
        }
    }

    fn menu(&mut self, menu: &'a KdeMenuPlan) {
        self.labels.extend(&menu.title);
        for entry in menu.entries.iter() {
            if let KdeMenuItem::Submenu(submenu) = &entry.item {
                self.menu(submenu);
            }
        }
    }

    fn rows(&mut self, rows: &'a [KdeFormRow]) {
        self.labels.extend(rows.iter().map(|row| &row.label));
    }

    fn part(&mut self, part: &'a KdePartRealisation) {
        match part {
            KdePartRealisation::TreeView(view) => {
                self.labels.extend(view.columns.iter().map(|column| &column.title));
                self.labels.extend(view.columns.iter().filter_map(|column| column.sort_words.as_ref()).flat_map(|words| [&words.ascending, &words.descending]));
                self.labels.extend(view.column_memory.iter().map(|memory| &memory.reset));
                view.context_menu.iter().for_each(|menu| self.menu(menu));
                let KdeViewWithoutRowsPlan { document_is_empty, folder_is_empty, not_all_was_read } = &view.empty;
                self.labels.extend([document_is_empty, folder_is_empty, not_all_was_read].into_iter().filter_map(PlanTold::told).map(|says| &says.text));
            }
            KdePartRealisation::FilterBar { placeholder, close, partly_shown, nothing_found, nothing_found_in_what_was_read, .. } => {
                self.messages.with(&PlanTextSlot::FOLDER_SHOWN_IN_PART, partly_shown.iter().flat_map(|says| [&says.text, &says.text_of_one]));
                self.messages.with(&PlanTextSlot::KDE_FILES_NOT_SHOWN, partly_shown.iter().filter_map(|says| says.in_a_cell.as_ref()).map(|cell| &cell.text));
                self.labels.extend([placeholder, close, &nothing_found.text]);
                self.labels.extend(nothing_found_in_what_was_read.told().map(|says| &says.text));
            }
            KdePartRealisation::InfoPanel { title, several_selected, facts, .. } => {
                self.labels.push(title);
                self.labels.with(&PlanTextSlot::SEVERAL_SELECTED, several_selected);
                self.labels.extend(facts.iter().map(|fact| &fact.label));
            }
            KdePartRealisation::FormRows { values: _, facts } => self.labels.extend(facts.iter().map(|fact| &fact.label)),
            KdePartRealisation::WelcomePage(page) => {
                self.labels.push(&page.heading);
                self.messages.extend(&page.explanation);
            }
            KdePartRealisation::Unreadable(widget) => self.labels.extend([&widget.heading, &widget.incomplete]),
            KdePartRealisation::InDoubt(widget) => self.messages.extend([&widget.described_in_more_than_one_way, &widget.opened_though_damaged]),
            KdePartRealisation::MessageWidget(widget) => self.messages.push(&widget.text),
            KdePartRealisation::Breadcrumb | KdePartRealisation::HandWritten | KdePartRealisation::NotRealisedHere => {}
        }
    }

    /// The slots are those of its title, of its text, and of the button that goes on.
    fn message_box(&mut self, message_box: &'a KdeMessageBoxPlan, [title, text, go_on]: [&'static PlanTextSlot; 3]) {
        self.labels.with(title, [&message_box.title]);
        match &message_box.text {
            KdeMessageBoxText::Message(message) => self.messages.with(text, [message]),
            KdeMessageBoxText::Heading(heading) => self.labels.with(text, [heading]),
        }
        let (goes_on, others): (Vec<_>, Vec<_>) = message_box.buttons.iter().partition(|button| button.answer == KdeMessageBoxAnswer::Proceed);
        for (slot, buttons) in [(go_on, goes_on), (&PlanTextSlot::WORDS_ONLY, others)] {
            self.labels.with(slot, buttons.into_iter().filter_map(|button| match &button.gui_item {
                KdeGuiItem::Custom { label, .. } => Some(label),
                KdeGuiItem::StandardDelete | KdeGuiItem::StandardCancel => None,
            }));
        }
    }
}

/// Each clause about a setting that could not be saved, and its slot.
pub(crate) fn clauses_of(why: &KdeSettingNotWrittenPlan) -> [(&PlanLabel, &'static PlanTextSlot); 10] {
    let KdeSettingNotWrittenPlan { disk_full, disk_read_only, not_allowed, no_folder, folder, file, gone_again, not_in_time, not_known, not_said, because: _ } = why;
    [
        (disk_full, &PlanTextSlot::WORDS_ONLY),
        (disk_read_only, &PlanTextSlot::WORDS_ONLY),
        (not_allowed, &PlanTextSlot::KDE_SETTINGS_FOLDER),
        (no_folder, &PlanTextSlot::KDE_SETTINGS_FOLDER),
        (folder, &PlanTextSlot::KDE_SETTINGS_FOLDER_AND_ERROR),
        (file, &PlanTextSlot::KDE_SETTINGS_FILE),
        (gone_again, &PlanTextSlot::WORDS_ONLY),
        (not_in_time, &PlanTextSlot::KDE_SETTING_NOT_WRITTEN_IN_TIME),
        (not_known, &PlanTextSlot::WORDS_ONLY),
        (not_said, &PlanTextSlot::WORDS_ONLY),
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
    use crate::{KdeIdiomRules, resolve_kde};

    /// Neither C21 nor the check that nothing is without words sees a text that is left out here. It has no slot either, then.
    #[test]
    fn no_text_of_the_platform_is_left_out() {
        let plan = resolve_kde(&toy::HERBARIUM_APP, &KdeIdiomRules::STANDARD, &[]).plan;
        let Said { labels, messages } = Said::by(&plan);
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
