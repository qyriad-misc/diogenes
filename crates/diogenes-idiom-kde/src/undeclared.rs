//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::kde::{
    KdeActionMaker, KdeBeforeClosingSeveral, KdeBeforeConsequence, KdeCatalogActionMaker, KdeHousing, KdeFormRow, KdeGatheringDialog, KdeGuiItem, KdeJobEndingsPlan, KdeJobQuestionsPlan, KdeMenuItem, KdeMenuPlan, KdeMessageBoxPlan, KdeMessageBoxText,
    KdePartRealisation, KdePlan, KdeRefusalsPlan, KdeSettingControl, KdeSettingNotWrittenPlan, KdeSettingsPlan, KdeTitleOfAnArchive, KdeWindowFrame, KdeViewWithoutRowsPlan, KdeSpelledNamePlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage, PlanTold};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &KdePlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
    let said = Said::by(plan);
    let phrases = said.labels.iter().filter_map(|label| label.undeclared_phrase(definition.phrases)).map(|key| IdiomDiagnostic::UndeclaredPhrase { key });
    let messages =
        said.messages.iter().filter_map(|told| told.undeclared_message(definition.messages)).map(|key| IdiomDiagnostic::UndeclaredMessage { key });

    let mut missing = Vec::new();
    for diagnostic in phrases.chain(messages) {
        if !missing.contains(&diagnostic) {
            missing.push(diagnostic);
        }
    }
    missing
}

/// What a plan says anywhere.
#[derive(Debug, Default)]
pub(crate) struct Said<'a> {
    pub(crate) labels: Vec<&'a PlanLabel>,
    pub(crate) messages: Vec<&'a PlanMessage>,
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

/// What the boxes about a job are titled that has ended or never began (0059).
pub(crate) fn titles_of_boxes_about_jobs(plan: &KdePlan) -> [(&'static str, &KdeTitleOfAnArchive); 3] {
    [
        ("something that was not done", &plan.not_done.title),
        ("what a cancelled job left behind", &plan.job_endings.left_behind_title),
        ("what a job did not do as asked", &plan.job_endings.report.title),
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
        self.messages.extend([&password.prompt_for_entry, &password.prompt_for_archive, &password.after_a_wrong_one]);
        let KdeJobEndingsPlan { line, message, report, leftover, .. } = &plan.job_endings;
        self.labels.extend(titles_of_boxes_about_jobs(plan).into_iter().flat_map(|(_, title)| [&title.named, &title.nameless]));
        self.messages.extend(sentences_of(&plan.job_endings).into_iter().flat_map(|(_, one, many)| [one, many]).chain([&plan.job_endings.in_place_some, &plan.job_endings.in_place_perhaps]));
        self.labels.extend([line, &message.details, &leftover.heading, &leftover.open_folder]);
        self.messages.extend([&report.text, &report.now_called, &report.not_named_one, &report.not_named_many, &leftover.will_try_again, &leftover.folder_not_there, &leftover.given_up]);
        self.messages.push(&plan.row_in_doubt.description);
        let KdeSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because: _ } = &plan.spelled_name;
        self.labels.extend([spoken, one_space, several_spaces, one_character, several_characters]);
        self.message_box(&go_ahead.message_box);
        self.labels.push(&go_ahead.about);
        self.messages.push(&go_ahead.text_of_one);
        for words in [&go_ahead.so_far, &go_ahead.lacks_bytes, &go_ahead.lacks_files] {
            self.labels.push(&words.title);
            self.messages.push(&words.text);
            self.messages.extend(&words.text_of_one);
        }
        self.labels.extend([&plan.making_folders.of_a_known_total, &plan.making_folders.of_an_unknown_total]);
        let KdeRefusalsPlan { line, several, settings_not_saved, mistake, setting_not_written, because: _ } = &plan.refusals;
        self.labels.push(line);
        self.messages.extend([several, settings_not_saved, mistake]);
        self.labels.extend(clauses_of(setting_not_written).map(|(clause, _)| clause));
        plan.settings.iter().for_each(|settings| self.settings(settings));
        plan.quit_with_jobs.iter().for_each(|message_box| self.message_box(message_box));

        for window in plan.windows.iter() {
            match &window.frame {
                KdeWindowFrame::Dialog { title } => self.labels.push(title),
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
                KdeBeforeConsequence::Ask(message_box) => self.message_box(message_box),
                KdeBeforeConsequence::ProceedWithoutAsking => {}
            }
        }
        plan.questions.iter().for_each(|question| self.message_box(&question.message_box));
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
                self.messages.extend(partly_shown.iter().flat_map(|says| [Some(&says.text), Some(&says.text_of_one), says.in_a_cell.as_ref().map(|cell| &cell.text)]).flatten());
                self.labels.extend([placeholder, close, &nothing_found.text]);
                self.labels.extend(nothing_found_in_what_was_read.told().map(|says| &says.text));
            }
            KdePartRealisation::InfoPanel { title, several_selected, facts, .. } => {
                self.labels.push(title);
                self.labels.extend(several_selected);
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

    fn message_box(&mut self, message_box: &'a KdeMessageBoxPlan) {
        self.labels.push(&message_box.title);
        match &message_box.text {
            KdeMessageBoxText::Message(message) => self.messages.push(message),
            KdeMessageBoxText::Heading(heading) => self.labels.push(heading),
        }
        self.labels.extend(message_box.buttons.iter().filter_map(|button| match &button.gui_item {
            KdeGuiItem::Custom { label, .. } => Some(label),
            KdeGuiItem::StandardDelete | KdeGuiItem::StandardCancel => None,
        }));
    }
}

/// Each clause about a setting that could not be saved, and what it has to name.
pub(crate) fn clauses_of(why: &KdeSettingNotWrittenPlan) -> [(&PlanLabel, &'static [&'static str]); 10] {
    let KdeSettingNotWrittenPlan { disk_full, disk_read_only, not_allowed, no_folder, folder, file, gone_again, not_in_time, not_known, not_said, because: _ } = why;
    [
        (disk_full, &[]),
        (disk_read_only, &[]),
        (not_allowed, &["{folder}"]),
        (no_folder, &["{folder}"]),
        (folder, &["{folder}", "{error}"]),
        (file, &["{file}"]),
        (gone_again, &[]),
        (not_in_time, &["{seconds}"]),
        (not_known, &[]),
        (not_said, &[]),
    ]
}
