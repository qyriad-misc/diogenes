//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::kde::{
    KdeActionMaker, KdeBeforeClosingSeveral, KdeBeforeConsequence, KdeCatalogActionMaker, KdeHousing, KdeFormRow, KdeGatheringDialog, KdeGuiItem, KdeJobQuestionsPlan, KdeMenuItem, KdeMenuPlan, KdeMessageBoxPlan, KdeMessageBoxText,
    KdePartRealisation, KdePlan, KdeRefusalsPlan, KdeWindowFrame,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &KdePlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
    let mut said = Said::default();
    said.collect(plan);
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

#[derive(Debug, Default)]
struct Said<'a> {
    labels: Vec<&'a PlanLabel>,
    messages: Vec<&'a PlanMessage>,
}

impl<'a> Said<'a> {
    fn collect(&mut self, plan: &'a KdePlan) {
        self.labels.extend(plan.actions.iter().filter_map(|action| match &action.made_by {
            KdeActionMaker::Custom(custom) => Some(&custom.label),
            KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
        }));
        self.labels.extend(plan.catalog_actions.iter().filter_map(|action| match &action.made_by {
            KdeCatalogActionMaker::Custom(custom) => Some(&custom.label),
            _ => None,
        }));
        self.labels.extend(plan.jobs.iter().flat_map(|job| [&job.activity, &job.about_label, &job.destination_label]));
        let KdeJobQuestionsPlan { name_taken, password, entry_failed: _, go_ahead, while_unanswered } = &plan.job_questions;
        self.labels.extend([&name_taken.title, &name_taken.refused_title, while_unanswered]);
        self.labels.extend([&plan.queued.at_once, &plan.queued.same_device, &plan.queued.unfinished]);
        self.messages.extend([&password.prompt_for_entry, &password.prompt_for_archive, &password.after_a_wrong_one, &plan.job_endings.left_out]);
        self.labels.push(&plan.job_endings.line);
        self.message_box(&go_ahead.message_box);
        for words in [&go_ahead.so_far, &go_ahead.lacks_bytes, &go_ahead.lacks_files] {
            self.labels.push(&words.title);
            self.messages.push(&words.text);
        }
        self.labels.extend([&plan.making_folders.of_a_known_total, &plan.making_folders.of_an_unknown_total]);
        let KdeRefusalsPlan { line, several, mistake, because: _ } = &plan.refusals;
        self.labels.push(line);
        self.messages.extend([several, mistake]);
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
                view.context_menu.iter().for_each(|menu| self.menu(menu));
            }
            KdePartRealisation::FilterBar { placeholder } => self.labels.push(placeholder),
            KdePartRealisation::InfoPanel { title, .. } => self.labels.push(title),
            KdePartRealisation::WelcomePage(page) => {
                self.labels.push(&page.heading);
                self.messages.extend(&page.explanation);
            }
            KdePartRealisation::Unreadable(widget) => self.labels.extend([&widget.heading, &widget.incomplete]),
            KdePartRealisation::InDoubt(widget) => self.messages.extend([&widget.described_in_more_than_one_way, &widget.opened_though_damaged]),
            KdePartRealisation::MessageWidget(widget) => self.messages.push(&widget.text),
            KdePartRealisation::Breadcrumb | KdePartRealisation::FormRows | KdePartRealisation::HandWritten | KdePartRealisation::NotRealisedHere => {}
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
