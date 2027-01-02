//! What holds for every macOS plan, whoever's app it is and whatever the rules and
//! overrides were (0001 D3.6; 0002 D10.4).

use std::fmt;

use diogenes_plan::macos::{
    MacosActionEffect, MacosAlertAnswer, MacosAlertKey, MacosAlertPlan, MacosCatalogItem, MacosEmptyStart, MacosGatheringPanel, MacosGoAheadPlan, MacosGoAheadWords, MacosJobAnswer, MacosJobQuestionLeft, MacosJobQueuedWords, MacosJobQuestionsPlan, MacosJobRowPlan, MacosJobSurface, MacosKeyEquivalent, MacosMenuItem,
    MacosMenuItemMaker, MacosMenuItemPlan, MacosMenuPlan, MacosMenuRole, MacosOwnWindowArrival, MacosPartRealisation, MacosPlan, MacosRefusalsPlan, MacosSettingControl, MacosToolbarControl, MacosToolbarItemIdentifier, MacosTablePlan, MacosCatalogItemPlan, MacosSpelledNamePlan,
};
use diogenes_plan::{PlanLabel, PlanMessage, job_line_faults, render_label, render_message, setting_default_faults};
use diogenes_ui_hints::ColumnStanding;
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, ActionRelevance, AppDefinition, EmptyListCase, OperationDeclaration, OperationJobDoubts, OperationJobServes, OperationRuns, OperationScripting, ParamBinding,
    ParamDefault, ParamId, PartId, SceneDeclaration, Platform, SettingType, ColumnSort, SortDirection
};

use crate::resolve::{has_inspector, is_offered};
use crate::undeclared::{TAKEN_BY_A_FOLDER, alerts_of, everything_said, sentences_of};

/// Something every plan has to satisfy and this one does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosConformanceFailure {
    /// Which property: "C2", as `docs/decisions/0002-abstraction-vocabulary.md`
    /// D10.4 counts them, or "MACOS" for what only a macOS plan can get wrong.
    pub property: &'static str,
    /// What is wrong with what.
    pub problem: String,
}

impl fmt::Display for MacosConformanceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.property, self.problem)
    }
}

/// Everything about `plan` that no macOS plan of `definition` may have. Empty when
/// all is well.
///
/// C5, that every override applied and changed something, is not here: it is what
/// `resolve_macos`'s diagnostics say. C6 and half of C7 are about the definition;
/// they are here because what they protect against is an action that no plan can
/// offer.
pub fn macos_conformance(plan: &MacosPlan, definition: &AppDefinition) -> Vec<MacosConformanceFailure> {
    let mut check = Check { plan, definition, failures: Vec::new() };
    check.c1_everything_named_is_offered();
    check.c2_and_c3_the_menu_bar_has_every_action_once();
    check.c4_nothing_destructive_is_a_default();
    check.c6_every_action_is_relevant_somewhere();
    check.c7_every_parameter_has_a_value();
    check.c8_every_destructive_action_has_a_consequence();
    check.c9_every_verb_is_scripted_or_says_why_not();
    check.c10_every_part_has_a_node();
    check.c11_every_job_shows_somewhere();
    check.c12_every_question_can_be_answered();
    check.c13_every_window_of_documents_says_how_it_houses_them();
    check.c14_what_waits_for_a_document_is_where_there_is_one();
    check.c15_a_job_that_serves_the_person_always_has_a_visible_place();
    check.c16_a_refusal_is_told_and_asks_nothing();
    check.c17_every_setting_has_one_default();
    check.macos_the_menu_bar_is_complete();
    check.c18_columns_are_sorted_and_chosen_by_keys();
    check.c19_what_is_kept_of_columns_can_be_put_back();
    check.c20_every_circumstance_of_a_job_is_told_or_not_for_a_reason();
    check.c20_a_list_without_rows_says_why_or_why_not();
    check.macos_what_is_kept_of_columns_has_a_name_of_its_own();
    check.macos_no_key_is_given_twice();
    check.macos_toolbars_hold_what_they_allow();
    check.macos_no_toolbar_begins_with_one_symbol_twice();
    check.macos_nothing_has_a_mnemonic();
    check.macos_an_inspector_can_be_shown_and_hidden();
    check.macos_a_folder_shown_in_part_says_how_much_of_it_is();
    check.macos_every_end_of_a_job_is_told();
    check.macos_every_setting_on_a_page_has_a_row();
    check.macos_nothing_is_without_words();
    check.macos_a_spelled_name_says_what_is_hidden();
    check.failures
}

/// Every item of a menu, those of its submenus included.
pub(crate) fn items_in(menu: &MacosMenuPlan) -> Vec<&MacosMenuItemPlan> {
    let mut items = Vec::new();
    for item in menu.items.iter() {
        items.push(item);
        if let MacosMenuItem::Submenu(menu) = &item.item {
            items.extend(items_in(menu));
        }
    }
    items
}

#[derive(Debug)]
struct Check<'a> {
    plan: &'a MacosPlan,
    definition: &'a AppDefinition,
    failures: Vec<MacosConformanceFailure>,
}

impl<'a> Check<'a> {
    fn fail(&mut self, property: &'static str, problem: String) {
        self.failures.push(MacosConformanceFailure { property, problem });
    }

    fn offered_actions(&self) -> impl Iterator<Item = &'a ActionDeclaration> + use<'a> {
        self.definition.actions.iter().filter(|action| is_offered(action.offered_on))
    }

    fn offered_operations(&self) -> impl Iterator<Item = &'a OperationDeclaration> + use<'a> {
        self.definition.operations.iter().filter(|operation| is_offered(operation.offered_on))
    }

    fn performed_by(&self, action: &ActionDeclaration) -> Option<&'a OperationDeclaration> {
        let ActionEffect::Performs { operation, .. } = action.effect else { return None };
        self.offered_operations().find(|declared| declared.id == operation)
    }

    /// The parts offered in the scenes that are.
    fn offered_parts(&self) -> Vec<PartId> {
        let mut parts = Vec::new();
        for scene in self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())) {
            match scene {
                SceneDeclaration::FactSheet(sheet) => parts.push((sheet.detail.id, sheet.detail.offered_on)),
                SceneDeclaration::Browser(browser) => {
                    parts.push((browser.collection.id, browser.collection.offered_on));
                    parts.extend(browser.location.map(|part| (part.id, part.offered_on)));
                    parts.extend(browser.filter.map(|part| (part.id, part.offered_on)));
                    parts.extend(browser.detail.map(|part| (part.id, part.offered_on)));
                    parts.extend(browser.placeholders.iter().map(|part| (part.id, part.offered_on)));
                    parts.extend(browser.unreadable.map(|part| (part.id, part.offered_on)));
                    parts.extend(browser.in_doubt.map(|part| (part.id, part.offered_on)));
                    parts.extend(browser.notices.iter().map(|part| (part.id, part.offered_on)));
                    parts.extend(browser.hand_written.iter().map(|part| (part.id, part.offered_on)));
                }
            }
        }
        parts.into_iter().filter(|(_, offered_on)| is_offered(*offered_on)).map(|(part, _)| part).collect()
    }

    fn planned_parts(&self) -> Vec<PartId> {
        self.plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| part.part).collect()
    }

    fn menu_items(&self) -> Vec<&'a MacosMenuItemPlan> {
        self.plan.menu_bar.menus.iter().flat_map(items_in).collect()
    }

    fn in_menu_bar(&self) -> Vec<ActionId> {
        self.menu_items().into_iter().filter_map(|item| action_of(&item.item)).collect()
    }

    /// Every action any node names.
    fn named_actions(&self) -> Vec<ActionId> {
        let plan = self.plan;
        let mut named: Vec<ActionId> = plan.actions.iter().map(|action| action.action).collect();
        named.extend(self.in_menu_bar());
        named.extend(plan.gathering.iter().map(|gathering| gathering.action));
        named.extend(plan.consequences.iter().map(|consequence| consequence.action));
        if let MacosEmptyStart::OpenPanel(action) = plan.empty_start.shows {
            named.push(action);
        }
        for window in plan.windows.iter() {
            let items = window.toolbar.iter().flat_map(|toolbar| toolbar.allowed_items.iter());
            named.extend(items.filter_map(|item| match item.control {
                MacosToolbarControl::Button(action) => Some(action),
                MacosToolbarControl::SearchField(_) => None,
            }));
            for part in window.parts.iter() {
                match &part.realised_as {
                    MacosPartRealisation::Table(table) => {
                        named.push(table.activation);
                        named.extend(table.context_menu.iter().filter_map(|item| action_of(&item.item)));
                    }
                    MacosPartRealisation::Placeholder(page) => named.extend(page.button),
                    MacosPartRealisation::Notice(notice) => named.extend(notice.button),
                    MacosPartRealisation::Unreadable(alert) => named.extend(alert.way_past),
                    _ => {}
                }
            }
        }
        named
    }

    fn c1_everything_named_is_offered(&mut self) {
        for action in self.named_actions() {
            if !self.offered_actions().any(|declared| declared.id == action) {
                self.fail("C1", format!("the plan names the action `{}`, which is not offered on macOS", action.0));
            }
        }
        let offered = self.offered_parts();
        for part in self.planned_parts() {
            if !offered.contains(&part) {
                self.fail("C1", format!("the plan has the part `{}`, which no scene offered on macOS has", part.0));
            }
        }
        let scenes: Vec<_> = self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())).map(SceneDeclaration::id).collect();
        let at_start = match self.plan.empty_start.shows {
            MacosEmptyStart::Window(scene) => Some(scene),
            MacosEmptyStart::OpenPanel(_) | MacosEmptyStart::MenuBarOnly => None,
        };
        for scene in self.plan.windows.iter().map(|window| window.scene).chain(at_start) {
            if !scenes.contains(&scene) {
                self.fail("C1", format!("the plan has a window for the scene `{}`, which is not offered on macOS", scene.0));
            }
        }
        if scenes.is_empty() {
            self.fail("C1", "no scene is offered on macOS, and so the plan has no window".to_owned());
        }
        let operations: Vec<_> = self.offered_operations().map(|operation| operation.id).collect();
        let automation = &self.plan.automation;
        let named = (self.plan.jobs.iter().map(|job| job.operation))
            .chain(automation.dictionary.commands.iter().map(|command| command.operation))
            .chain(automation.app_intents.iter().map(|intent| intent.operation));
        for operation in named {
            if !operations.contains(&operation) {
                self.fail("C1", format!("the plan names the operation `{}`, which is not offered on macOS", operation.0));
            }
        }
        for question in self.plan.questions.iter().map(|question| question.question) {
            if !self.definition.questions.iter().any(|declared| declared.id == question && is_offered(declared.offered_on)) {
                self.fail("C1", format!("the plan puts the question `{}`, which is not offered on macOS", question.0));
            }
        }
    }

    /// The menu bar is macOS's surface that has everything, and every item of it can
    /// be reached by keyboard. So C3, that a toolbar and a context menu are never the
    /// only way, follows from C2. What is only the way past a refusal is on the alert that
    /// refuses, and in no menu (0024 item 3).
    fn c2_and_c3_the_menu_bar_has_every_action_once(&mut self) {
        let in_menu_bar = self.in_menu_bar();
        for declared in self.offered_actions() {
            if !self.plan.actions.iter().any(|action| action.action == declared.id) {
                self.fail("C2", format!("the action `{}` is offered on macOS and is not in the plan", declared.id.0));
            }
            let mut parts = self.plan.windows.iter().flat_map(|window| window.parts.iter());
            let has_its_button = self.definition.is_only_a_way_past(declared.id)
                && parts.any(|part| matches!(&part.realised_as, MacosPartRealisation::Unreadable(alert) if alert.way_past == Some(declared.id)));
            match in_menu_bar.iter().filter(|action| **action == declared.id).count() {
                0 if has_its_button => {}
                0 => self.fail("C2", format!("the action `{}` is not in the menu bar", declared.id.0)),
                1 => {}
                times => self.fail("MACOS", format!("the action `{}` is in the menu bar {times} times", declared.id.0)),
            }
        }
    }

    fn c4_nothing_destructive_is_a_default(&mut self) {
        for (whose, alert) in alerts_of(self.plan) {
            let is_of_consequence = |answer| matches!(answer, MacosAlertAnswer::Proceed | MacosAlertAnswer::AnswerJob(MacosJobAnswer::Replace | MacosJobAnswer::StopJob | MacosJobAnswer::GoAhead));
            for button in alert.buttons.iter().filter(|button| button.key == MacosAlertKey::Return) {
                if button.is_destructive || is_of_consequence(button.answer) {
                    self.fail("C4", format!("Return does something destructive in the alert for `{whose}`"));
                }
            }
        }
    }

    fn c6_every_action_is_relevant_somewhere(&mut self) {
        let mut relevant: Vec<ActionId> = Vec::new();
        let ids = |relevances: &[ActionRelevance]| relevances.iter().map(|relevance| relevance.action).collect::<Vec<_>>();
        relevant.extend(ids(self.definition.app_actions));
        for scene in self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())) {
            match scene {
                SceneDeclaration::FactSheet(sheet) => relevant.extend(ids(sheet.actions)),
                SceneDeclaration::Browser(browser) => {
                    relevant.extend(ids(browser.actions));
                    relevant.extend(ids(browser.collection.selection_actions));
                    relevant.push(browser.collection.activation);
                    relevant.extend(browser.placeholders.iter().filter(|part| is_offered(part.offered_on)).filter_map(|part| part.way_out));
                    let unreadable = browser.unreadable.filter(|part| is_offered(part.offered_on));
                    relevant.extend(unreadable.iter().flat_map(|part| part.way_out.into_iter().chain(part.way_past)));
                    relevant.extend(browser.notices.iter().filter(|part| is_offered(part.offered_on)).filter_map(|part| part.remedy));
                }
            }
        }
        for action in self.offered_actions().filter(|action| !relevant.contains(&action.id)) {
            self.fail("C6", format!("the action `{}` is offered on macOS and relevant nowhere there", action.id.0));
        }
    }

    fn c7_every_parameter_has_a_value(&mut self) {
        for action in self.offered_actions() {
            let Some(operation) = self.performed_by(action) else { continue };
            let ActionEffect::Performs { bindings, .. } = action.effect else { continue };
            let gathered: Vec<ParamId> =
                self.plan.gathering.iter().filter(|gathering| gathering.action == action.id).flat_map(|gathering| params_of(&gathering.panel)).collect();

            for param in operation.params.iter().filter(|param| is_offered(param.offered_on)) {
                let binding = bindings.iter().find(|entry| entry.param == param.id).map(|entry| entry.binding);
                let has_a_value = !matches!(binding, None | Some(ParamBinding::Default)) || param.default != ParamDefault::Required;
                if !has_a_value {
                    self.fail("C7", format!("the action `{}` leaves the required parameter `{}` without a value", action.id.0, param.id.0));
                }
                if binding == Some(ParamBinding::Ask) && !gathered.contains(&param.id) {
                    self.fail("C7", format!("the action `{}` asks for `{}`, and nothing in the plan does", action.id.0, param.id.0));
                }
            }
        }
    }

    fn c8_every_destructive_action_has_a_consequence(&mut self) {
        for action in self.offered_actions() {
            let is_destructive = self.performed_by(action).is_some_and(OperationDeclaration::is_destructive);
            let is_planned = self.plan.consequences.iter().any(|consequence| consequence.action == action.id);
            if is_destructive && !is_planned {
                self.fail("C8", format!("the action `{}` destroys something, and the plan does not say what precedes that", action.id.0));
            }
        }
    }

    fn c9_every_verb_is_scripted_or_says_why_not(&mut self) {
        let commands = &self.plan.automation.dictionary.commands;
        for operation in self.offered_operations() {
            let is_planned = commands.iter().any(|command| command.operation == operation.id && !command.name.is_empty());
            match operation.scripting {
                OperationScripting::Scripted { .. } if !is_planned => {
                    self.fail("C9", format!("the operation `{}` is scripted, and no command of the dictionary performs it", operation.id.0));
                }
                OperationScripting::NotScripted { reason: "" } => {
                    self.fail("C9", format!("the operation `{}` is not scripted and does not say why", operation.id.0));
                }
                OperationScripting::NotScripted { .. } if is_planned => {
                    self.fail("C9", format!("the operation `{}` is not scripted, and a command of the dictionary performs it", operation.id.0));
                }
                _ => {}
            }
        }
        for (index, command) in commands.iter().enumerate() {
            if commands[..index].iter().any(|other| other.name == command.name) {
                self.fail("C9", format!("two commands of the dictionary are called \"{}\"", command.name));
            }
        }
    }

    fn c10_every_part_has_a_node(&mut self) {
        let planned = self.planned_parts();
        for part in self.offered_parts() {
            if !planned.contains(&part) {
                self.fail("C10", format!("the plan says nothing of the part `{}`", part.0));
            }
        }
    }

    fn c11_every_job_shows_somewhere(&mut self) {
        for operation in self.offered_operations().filter(|operation| matches!(operation.runs, OperationRuns::AsJob { .. })) {
            match self.plan.jobs.iter().find(|job| job.operation == operation.id) {
                None => self.fail("C11", format!("the operation `{}` runs as a job, and the plan does not say where that shows", operation.id.0)),
                Some(job) if job.with_window.is_empty() || job.without_window.is_empty() => {
                    self.fail("C11", format!("the job of `{}` shows nowhere, with a window or without one", operation.id.0));
                }
                Some(_) => {}
            }
        }
    }

    /// 0021 item 2.
    fn c13_every_window_of_documents_says_how_it_houses_them(&mut self) {
        for scene in self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())) {
            let Some(planned) = self.plan.windows.iter().find(|window| window.scene == scene.id()) else { continue };
            match (scene, &planned.housing) {
                (SceneDeclaration::Browser(_), Some(_)) | (SceneDeclaration::FactSheet(_), None) => {}
                (SceneDeclaration::Browser(browser), None) => {
                    self.fail("C13", format!("the plan does not say how the window of the scene `{}` houses documents", browser.id.0));
                }
                (SceneDeclaration::FactSheet(sheet), Some(_)) => {
                    self.fail("C13", format!("the window of the fact sheet `{}` is said to house documents, and shows only facts about one", sheet.id.0));
                }
            }
        }
    }

    /// 0025 item 1. The panel of an empty start is the one place so far where nothing is
    /// open; a Dock menu joins it when the plan gets one. The menu bar is no such place:
    /// AppKit asks, for the window an item is aimed at.
    fn c14_what_waits_for_a_document_is_where_there_is_one(&mut self) {
        let MacosEmptyStart::OpenPanel(asks) = self.plan.empty_start.shows else { return };
        if self.offered_actions().any(|action| action.id == asks && self.definition.waits_for_a_document(action)) {
            self.fail("C14", format!("an empty start invokes the action `{}`, which waits for a document", asks.0));
        }
    }

    /// 0027 item 3. A notification comes when the job has ended, the Dock draws no name and
    /// Finder may not be looked at: only a window of its own is sure to be seen, and can cancel.
    ///
    /// 0027 item 5. Quit ends the app, here always, so the plan always has its question (the type sees
    /// to that), and it can be answered both ways.
    fn c15_a_job_that_serves_the_person_always_has_a_visible_place(&mut self) {
        for operation in self.offered_operations() {
            let OperationRuns::AsJob { serves: OperationJobServes::ThePerson, .. } = operation.runs else { continue };
            let Some(job) = self.plan.jobs.iter().find(|job| job.operation == operation.id) else { continue };
            if !job.without_window.contains(&MacosJobSurface::ProgressWindow) {
                self.fail("C15", format!("the job of `{}` outlives the windows, and nothing is sure to show it then: give it a window", operation.id.0));
            }
        }
        for answer in [MacosAlertAnswer::Proceed, MacosAlertAnswer::Dismiss] {
            if !self.plan.quit_with_jobs.alert.buttons.iter().any(|button| button.answer == answer) {
                self.fail("C15", format!("the question before the app quits with a job undone has no button that answers {answer:?}"));
            }
        }
    }

    /// 0028 items 1 and 9: Escape presses the button called "Cancel" if there is one, and else leaves the
    /// question, or goes on without a password. It never decides about a file.
    fn c12_escape_costs_nothing(&mut self, whose: &str, alert: &MacosAlertPlan, left: MacosJobQuestionLeft) {
        const CANCEL: &str = "Cancel";
        for button in alert.buttons.iter() {
            let says = render_label(&button.label, self.definition.phrases);
            if button.key == MacosAlertKey::Escape {
                match button.answer {
                    MacosAlertAnswer::AnswerJob(MacosJobAnswer::StopJob) if says != CANCEL => {
                        self.fail("C12", format!("Escape stops the job that asks about {whose}, by a button that says “{says}” and not “{CANCEL}”"));
                    }
                    MacosAlertAnswer::AnswerJob(MacosJobAnswer::StopJob | MacosJobAnswer::KeepLocked) => {}
                    other => self.fail("C12", format!("Escape answers {other:?} to a job that asks about {whose}, and may only stop it or go on without a password")),
                }
            } else if says == CANCEL {
                self.fail("C12", format!("a job asks about {whose} with a button “{CANCEL}”, which Escape does not press"));
            }
        }
        if left == MacosJobQuestionLeft::SetsAside && render_label(&self.plan.job_presentation.row.answer, self.definition.phrases).is_empty() {
            self.fail("C12", format!("Escape leaves the question about {whose}, and no button in the job's row brings it back"));
        }
    }

    /// 0048 section 3: the store is told what a setting is, and for one that is missing here the program would not start.
    fn c17_every_setting_has_one_default(&mut self) {
        for fault in setting_default_faults(&self.plan.setting_defaults, self.definition, Platform::Macos) {
            self.fail("C17", fault.to_string());
        }
    }

    /// 0030 item 4. Its type has one button, whose answer nobody hears. That it does not look like a question, that it says what was
    /// not done and why, and that one cause has one name, is for the words.
    fn c16_a_refusal_is_told_and_asks_nothing(&mut self) {
        let MacosRefusalsPlan { one, same_operation, settings_not_saved, other, line, lines, more, mistake, close, sheet_prevents_termination: _, without_window, because: _ } = &self.plan.refusals;
        let says = |label: &PlanLabel| render_label(label, self.definition.phrases);
        let tells = |message: &PlanMessage| render_message(message, self.definition.messages);
        let texts = [
            ("its heading for one thing", says(one), &["{activity}", "{worked_on}"][..]),
            ("its heading for one operation", says(same_operation), &["{activity}"]),
            ("its heading for settings that were not saved", says(settings_not_saved), &[]),
            ("its heading for anything else", says(other), &[]),
            ("its line for each thing", says(line), &["{name}", "{message}"]),
            ("its line for the rest", tells(more), &["{count}"]),
            ("what it says of a mistake", tells(mistake), &[]),
            ("its button", says(close), &[]),
        ];
        let failed = says(&self.plan.job_presentation.ended.failed);
        for (which, text, arguments) in &texts {
            if text.is_empty() || text.contains('?') {
                self.fail("C16", format!("what is said of a refusal tells and does not ask, and {which} says “{text}”"));
            }
            for argument in arguments.iter().filter(|argument| !text.contains(**argument)) {
                self.fail("C16", format!("what is said of a refusal does not say all: {which}, “{text}”, has no {argument}"));
            }
        }
        let [(_, heading, _), .., (_, button, _)] = &texts;
        if button == "Cancel" {
            self.fail("C16", format!("the one button under a refusal says “{button}”, as if there were something left to call off"));
        }
        if *heading != failed {
            self.fail("C16", format!("a refusal is headed “{heading}” and a job that failed “{failed}”: one cause would have two names"));
        }
        // 0047 item 3: such a setting is in force, so that something was not done is false.
        if says(settings_not_saved) == says(other) {
            self.fail("C16", format!("of a setting that is in force and could not be saved it is said “{}”, as of what was not done", says(other)));
        }
        if *lines == 0 {
            self.fail("C16", "of several things that were not done none is named".to_owned());
        }
        // 0039 item 6: it answers a gesture that somebody has just made.
        if without_window.arrives != MacosOwnWindowArrival::WithTheKeyboard || without_window.width == 0 {
            self.fail("C16", format!("a refusal without a window comes {:?} and is {} wide", without_window.arrives, without_window.width));
        }
    }

    /// 0034 item 6: a job that waits says why.
    fn c12_every_wait_has_a_reason(&mut self) {
        let MacosJobQueuedWords { at_once, same_device, unfinished } = &self.plan.job_presentation.row.queued;
        for (waits_for, label) in [("others at work", at_once), ("others on its disk", same_device), ("others that stand still", unfinished)] {
            if render_label(label, self.definition.phrases).is_empty() {
                self.fail("C12", format!("a job that waits for {waits_for} does not say so"));
            }
        }
    }

    fn c12_every_question_can_be_answered(&mut self) {
        self.c12_every_wait_has_a_reason();
        for question in self.definition.questions.iter().filter(|question| is_offered(question.offered_on)) {
            let Some(planned) = self.plan.questions.iter().find(|planned| planned.question == question.id) else {
                self.fail("C12", format!("the plan does not say how the question `{}` is put", question.id.0));
                continue;
            };
            for choice in question.choices.iter().filter(|choice| is_offered(choice.offered_on)) {
                if !planned.alert.buttons.iter().any(|button| button.answer == MacosAlertAnswer::Choose(choice.id)) {
                    self.fail("C12", format!("the choice `{}` of the question `{}` has no button", choice.id.0, question.id.0));
                }
            }
        }
        let MacosJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead, without_window } = &self.plan.job_questions;
        self.c12_a_doubt_is_put_in_numbers();
        // 0039 item 6: nobody may be expecting it, and somebody may be typing. Its title is the only place that says which archive it is about.
        if without_window.arrives != MacosOwnWindowArrival::InFrontWithoutTheKeyboard || without_window.width == 0 {
            self.fail("C12", format!("a job's question without a window comes {:?} and is {} wide", without_window.arrives, without_window.width));
        }
        let one = render_label(&self.plan.job_presentation.one, self.definition.phrases);
        if !one.contains("{worked_on}") {
            self.fail("C12", format!("a question without a window is titled “{one}”, and does not say of which archive"));
        }
        // 0008 amendment 60: it would not do what it says.
        if name_taken_by_a_folder.alert.buttons.iter().any(|button| button.answer == MacosAlertAnswer::AnswerJob(MacosJobAnswer::Replace)) {
            self.fail("C12", "a running job offers to replace a folder, and never does".to_owned());
        }
        let where_it_is = [&name_taken.alert, &name_taken_by_a_folder.alert].map(|alert| render_label(&alert.message_text, self.definition.phrases));
        for says in where_it_is.into_iter().filter(|says| !says.contains("{destination}")) {
            self.fail("C12", format!("a running job asks about a name that is taken, and “{says}” does not say in which folder"));
        }
        let about = render_label(&name_taken.about, self.definition.phrases);
        for argument in ["{activity}", "{worked_on}"].into_iter().filter(|argument| !about.contains(*argument)) {
            self.fail("C12", format!("a running job asks about a name that is taken, and “{about}” does not have {argument}, so nobody knows whose question it is"));
        }
        let of_jobs = [
            ("a name that is taken", &name_taken.alert, name_taken.left, &[MacosJobAnswer::Skip, MacosJobAnswer::KeepBoth, MacosJobAnswer::Replace][..]),
            (TAKEN_BY_A_FOLDER, &name_taken_by_a_folder.alert, name_taken.left, &[MacosJobAnswer::Skip, MacosJobAnswer::KeepBoth]),
            ("a password", &password.alert, password.left, &[MacosJobAnswer::KeepLocked, MacosJobAnswer::Unlock]),
            ("an entry that failed", &entry_failed.alert, entry_failed.left, &[MacosJobAnswer::Skip, MacosJobAnswer::TryAgain, MacosJobAnswer::StopJob]),
            ("going ahead", &go_ahead.alert, go_ahead.left, &[MacosJobAnswer::StopJob, MacosJobAnswer::GoAhead]),
        ];
        for (whose, alert, left, answers) in of_jobs {
            self.c12_escape_costs_nothing(whose, alert, left);
            for answer in answers {
                if !alert.buttons.iter().any(|button| button.answer == MacosAlertAnswer::AnswerJob(*answer)) {
                    self.fail("C12", format!("a running job asks about {whose}, and no button answers {answer:?}"));
                }
            }
        }
        for (whose, alert) in alerts_of(self.plan) {
            let with_key = |key| alert.buttons.iter().filter(|button| button.key == key).count();
            let (closing, default) = (with_key(MacosAlertKey::Escape), with_key(MacosAlertKey::Return));
            let is_left = of_jobs.iter().any(|(_, other, left, _)| std::ptr::eq(*other, alert) && *left == MacosJobQuestionLeft::SetsAside);
            if closing != usize::from(!is_left) || default > 1 {
                self.fail("C12", format!("in the alert for `{whose}`, Escape chooses {closing} buttons and Return {default}"));
            }
        }
    }

    /// 0051 sections 1 and 3: what is asked is the same whatever asks, and only the button that goes on is the operation's.
    fn c12_what_goes_on_is_called_by_its_operation(&mut self) {
        let buttons = &self.plan.job_questions.go_ahead.alert.buttons;
        let on_the_button = buttons.iter().filter(|button| button.answer == MacosAlertAnswer::AnswerJob(MacosJobAnswer::GoAhead)).map(|button| render_label(&button.label, self.definition.phrases));
        for says in on_the_button.filter(|says| says != "{go_on}").collect::<Vec<_>>() {
            self.fail("C12", format!("the button that goes ahead says “{says}” whatever the job does, and has to say `{{go_on}}`"));
        }
        for operation in self.offered_operations() {
            let go_on = self.plan.jobs.iter().find(|job| job.operation == operation.id).and_then(|job| job.go_on.as_ref());
            let says = go_on.map(|go_on| render_label(go_on, self.definition.phrases)).unwrap_or_default();
            let may_ask = matches!(operation.runs, OperationRuns::AsJob { doubts: OperationJobDoubts::MayAsk { .. }, .. });
            if may_ask && says.is_empty() {
                self.fail("C12", format!("the job of `{}` may ask whether to go ahead, and nothing says what the button for that is called", operation.id.0));
            }
            if !may_ask && go_on.is_some() {
                self.fail("C12", format!("the operation `{}` never asks whether to go ahead, and the plan has a button for it, “{says}”", operation.id.0));
            }
        }
    }

    /// 0036 section 4: whoever is asked whether to go ahead decides by two numbers and by what they are of. A row that says
    /// that folders are made says how many.
    fn c12_a_doubt_is_put_in_numbers(&mut self) {
        let MacosGoAheadPlan { alert, about, informative_text_of_one, left, so_far, lacks_bytes, lacks_files, because: _ } = &self.plan.job_questions.go_ahead;
        let words = |words: &MacosGoAheadWords| (render_label(&words.message_text, self.definition.phrases), render_message(&words.informative_text, self.definition.messages));
        let of_all = (render_label(&alert.message_text, self.definition.phrases), alert.informative_text.as_ref().map(|informative_text| render_message(informative_text, self.definition.messages)).unwrap_or_default());
        let (folders, room) = (&["{worked_on}", "{item_count}", "{folders}"], &["{destination}", "{needed}", "{free}"]);
        let texts = [
            ("many folders", of_all, &folders[..]),
            ("many folders so far", words(so_far), folders),
            ("too few bytes", words(lacks_bytes), room),
            ("too few files", words(lacks_files), room),
        ];
        for (of, (heading, text), arguments) in texts {
            // It is said once, above them, and stands in no sentence (0051 section 2).
            if heading.contains("{activity}") || text.contains("{activity}") {
                self.fail("C12", format!("the question whether to go ahead with {of} puts `{{activity}}` into its own words, “{heading}” and “{text}”"));
            }
            if heading.is_empty() {
                self.fail("C12", format!("the question whether to go ahead with {of} has no heading"));
            }
            for argument in arguments.iter().filter(|argument| !text.contains(**argument)) {
                self.fail("C12", format!("the question whether to go ahead with {of} does not say `{argument}`"));
            }
        }
        let says_who = render_label(about, self.definition.phrases);
        for argument in ["{activity}", "{worked_on}"].into_iter().filter(|argument| !says_who.contains(*argument)) {
            self.fail("C12", format!("the question whether to go ahead does not say which job asks: “{says_who}” has no `{argument}`"));
        }
        self.c12_what_goes_on_is_called_by_its_operation();
        // A number that may be 1 has a text for that, in which it is a word.
        let of_one = [
            ("many folders", Some(informative_text_of_one), &["{worked_on}", "{folders}"][..], "{item_count}"),
            ("many folders so far", so_far.informative_text_of_one.as_ref(), &["{worked_on}", "{folders}"], "{item_count}"),
            ("too few files", lacks_files.informative_text_of_one.as_ref(), &["{destination}", "{free}"], "{needed}"),
        ];
        for (of, text, arguments, counted) in of_one {
            let text = text.map(|text| render_message(text, self.definition.messages)).unwrap_or_default();
            if text.contains(counted) || text.contains("{activity}") || !arguments.iter().all(|argument| text.contains(argument)) {
                self.fail("C12", format!("the question whether to go ahead with {of} says “{text}” where it is one, which has to say {arguments:?} and not {counted}"));
            }
        }
        if *left == MacosJobQuestionLeft::SetsAside {
            self.fail("C12", "Escape leaves the question whether to go ahead, and nothing of the job goes on meanwhile".to_owned());
        }

        let MacosJobRowPlan { making_folders, making_folders_of_an_unknown_total, .. } = &self.plan.job_presentation.row;
        for (label, arguments) in [(making_folders, &["{done}", "{total}"][..]), (making_folders_of_an_unknown_total, &["{done}"])] {
            let says = render_label(label, self.definition.phrases);
            for argument in arguments.iter().filter(|argument| !says.contains(**argument)) {
                self.fail("C12", format!("the row of a job that makes folders does not say `{argument}`"));
            }
        }
    }

    /// The menus AppKit is told of are there once; it is told the first is the app's
    /// and the last is Help; everything can be closed, hidden, minimised and quit; and
    /// a text field can be edited.
    fn macos_the_menu_bar_is_complete(&mut self) {
        let menus = &self.plan.menu_bar.menus;
        for role in [MacosMenuRole::Application, MacosMenuRole::Windows, MacosMenuRole::Help] {
            if menus.iter().filter(|menu| menu.role == role).count() != 1 {
                self.fail("MACOS", format!("not exactly one menu is the one AppKit is given as {role:?}"));
            }
        }
        if menus.first().map(|menu| menu.role) != Some(MacosMenuRole::Application) || menus.last().map(|menu| menu.role) != Some(MacosMenuRole::Help) {
            self.fail("MACOS", "the menu bar does not begin with the app's menu and end with Help".to_owned());
        }

        let items = self.menu_items();
        let effects: Vec<MacosActionEffect> =
            self.in_menu_bar().iter().filter_map(|id| self.plan.actions.iter().find(|action| action.action == *id)).map(|action| action.effect).collect();
        let has = |item: MacosCatalogItem| items.iter().any(|node| matches!(&node.item, MacosMenuItem::Catalog(catalog) if catalog.item == item));
        // Found in the catalog, or as an action that does the same.
        let needed = [
            (MacosCatalogItem::HideApplication, None),
            (MacosCatalogItem::Undo, None),
            (MacosCatalogItem::Minimize, None),
            (MacosCatalogItem::Zoom, None),
            (MacosCatalogItem::QuitApplication, Some(MacosActionEffect::Terminate)),
            (MacosCatalogItem::CloseWindow, Some(MacosActionEffect::PerformClose)),
        ];
        let missing: Vec<_> =
            needed.into_iter().filter(|(item, effect)| !has(*item) && !effect.is_some_and(|effect| effects.contains(&effect))).map(|(item, _)| item).collect();
        for item in missing {
            self.fail("MACOS", format!("the menu bar has no {item:?}, which every Mac app has"));
        }
        for item in items {
            let is_appkits = matches!(&item.item, MacosMenuItem::Catalog(catalog) if catalog.item == MacosCatalogItem::OpenRecent);
            if is_appkits && item.made_by != MacosMenuItemMaker::AppKit {
                self.fail("MACOS", "the plan has the realiser make Open Recent, which AppKit adds as well, so that there would be two".to_owned());
            }
        }
    }

    fn lists(&self) -> impl Iterator<Item = &'a MacosTablePlan> + use<'a> {
        self.plan.windows.iter().flat_map(|window| window.parts.iter()).filter_map(|part| match &part.realised_as {
            MacosPartRealisation::Table(table) => Some(table),
            _ => None,
        })
    }

    /// Whether the menu bar has it, all of which keys reach.
    fn can_be_done_by_keys(&self, item: MacosCatalogItem) -> bool {
        self.menu_items().iter().any(|node| matches!(&node.item, MacosMenuItem::Catalog(catalog) if catalog.item == item))
    }

    /// 0056 section 5, 1: a click on a column's heading sorts, and its menu chooses columns, and no key is known to reach either. So there
    /// is a command for each in the menu bar.
    fn c18_columns_are_sorted_and_chosen_by_keys(&mut self) {
        for table in self.lists() {
            let list = table.collection;
            let Some(collection) = self.definition.collections.iter().find(|collection| collection.id == list) else { continue };
            let there: Vec<_> = collection.columns.iter().filter(|column| is_offered(column.offered_on)).collect();
            let sortable: Vec<_> = there.iter().filter(|column| column.sort != ColumnSort::NotSortable).collect();
            for column in &sortable {
                if !self.can_be_done_by_keys(MacosCatalogItem::SortBy(list, column.id)) {
                    self.fail("C18", format!("no key sorts the list of `{}` by its column `{}`: no menu has a command for that", list.0, column.id.0));
                }
            }
            for direction in [SortDirection::Ascending, SortDirection::Descending] {
                if !sortable.is_empty() && !self.can_be_done_by_keys(MacosCatalogItem::SortDirection(list, direction)) {
                    self.fail("C18", format!("no key puts the list of `{}` into the order {direction:?}: no menu has a command for that", list.0));
                }
            }
            for column in there.iter().filter(|column| column.standing != ColumnStanding::Identifying) {
                if !self.can_be_done_by_keys(MacosCatalogItem::ShowColumn(list, column.id)) {
                    self.fail("C18", format!("no key shows or hides the column `{}` of the list of `{}`: no menu has a command for that", column.id.0, list.0));
                }
            }
        }
        for item in self.menu_items() {
            let MacosMenuItem::Catalog(MacosCatalogItemPlan { item: MacosCatalogItem::SortBy(list, column) | MacosCatalogItem::ShowColumn(list, column), .. }) = &item.item else { continue };
            if !self.lists().any(|table| table.collection == *list && table.columns.iter().any(|planned| planned.column == *column)) {
                self.fail("C18", format!("a menu has a command about the column `{}`, which no list of the plan has", column.0));
            }
        }
    }

    /// 0054 section 2.
    fn c20_every_circumstance_of_a_job_is_told_or_not_for_a_reason(&mut self) {
        for fault in job_line_faults(&self.plan.job_presentation.row.line, |circumstance| self.plan.job_presentation.words_for(circumstance), |label| render_label(label, self.definition.phrases)) {
            self.fail("C20", fault);
        }
    }

    /// 0054 section 3. That each case has something is the compiler's to see.
    fn c20_a_list_without_rows_says_why_or_why_not(&mut self) {
        for window in self.plan.windows.iter() {
            for case in EmptyListCase::ALL {
                let Some(told) = window.page_without_rows(*case) else { continue };
                if told.is_unexplained() {
                    self.fail("C20", format!("the window `{}` says nothing if its list has no rows by `{case:?}`, and the plan does not say why", window.scene.0));
                }
            }
        }
    }

    /// 0056 section 5, 2.
    fn c19_what_is_kept_of_columns_can_be_put_back(&mut self) {
        for table in self.lists() {
            let Some(memory) = &table.column_memory else { continue };
            if !self.can_be_done_by_keys(MacosCatalogItem::ResetColumns(table.collection)) {
                self.fail("C19", format!("the columns of the list of `{}` are remembered as `{}`, and no key puts them back", table.collection.0, memory.remembered_as));
            }
        }
    }

    /// Two tables with one `autosaveName` would overwrite each other's.
    fn macos_what_is_kept_of_columns_has_a_name_of_its_own(&mut self) {
        let names: Vec<_> = self.lists().filter_map(|table| table.column_memory.as_ref()).map(|memory| &*memory.remembered_as).collect();
        for (index, name) in names.iter().enumerate() {
            if names[..index].contains(name) || name.is_empty() {
                self.fail("MACOS", format!("the columns of two lists are remembered as `{name}`, or those of one as nothing"));
            }
        }
    }

    fn macos_no_key_is_given_twice(&mut self) {
        let mut keys: Vec<MacosKeyEquivalent> = self.plan.actions.iter().filter_map(|action| action.key_equivalent).collect();
        keys.extend(self.menu_items().into_iter().filter_map(|item| match &item.item {
            MacosMenuItem::Catalog(catalog) => catalog.key_equivalent,
            _ => None,
        }));
        for (index, key) in keys.iter().enumerate() {
            if keys[..index].contains(key) {
                self.fail("MACOS", format!("two menu items have the key equivalent {key:?}"));
            }
        }
    }

    /// AppKit asks the delegate for an item by its identifier, and saves it.
    fn macos_toolbars_hold_what_they_allow(&mut self) {
        for window in self.plan.windows.iter() {
            let Some(toolbar) = &window.toolbar else { continue };
            let allowed: Vec<_> = toolbar.allowed_items.iter().map(|item| &item.identifier).collect();
            for (index, identifier) in allowed.iter().enumerate() {
                if allowed[..index].contains(identifier) {
                    self.fail("MACOS", format!("the toolbar of `{}` has two items under {identifier:?}", window.scene.0));
                }
            }
            for identifier in toolbar.default_items.iter() {
                if matches!(identifier, MacosToolbarItemIdentifier::Own(_)) && !allowed.contains(&identifier) {
                    self.fail("MACOS", format!("the toolbar of `{}` begins with {identifier:?}, which it does not allow", window.scene.0));
                }
            }
        }
    }

    /// Its items are symbols without words, so the second of two that look the same says nothing.
    /// Those the user may add have their labels beside them when they are chosen.
    fn macos_no_toolbar_begins_with_one_symbol_twice(&mut self) {
        for window in self.plan.windows.iter() {
            let Some(toolbar) = &window.toolbar else { continue };
            let shown = toolbar.default_items.iter().filter_map(|identifier| toolbar.allowed_items.iter().find(|item| item.identifier == *identifier));
            let symbols: Vec<_> = shown.filter_map(|item| item.symbol.as_ref()).collect();
            for (index, symbol) in symbols.iter().enumerate() {
                if symbols[..index].contains(symbol) {
                    self.fail("MACOS", format!("the toolbar of `{}` begins with the symbol `{}` twice", window.scene.0, symbol.0));
                }
            }
        }
    }

    fn macos_nothing_has_a_mnemonic(&mut self) {
        if everything_said(self.plan).0.iter().any(|label| label.access_key.is_some()) {
            self.fail("MACOS", "a label has an access key, and macOS has none".to_owned());
        }
    }

    /// 0025 item 4.4: whether it is shown is the window's and no observable, so AppKit's own command is the only way to it.
    fn macos_an_inspector_can_be_shown_and_hidden(&mut self) {
        let is_there = self.plan.windows.iter().any(has_inspector);
        let is_in_the_menus = self.menu_items().iter().any(|node| matches!(&node.item, MacosMenuItem::Catalog(catalog) if catalog.item == MacosCatalogItem::ToggleInspector));
        if is_there != is_in_the_menus {
            let says = if is_there { "a window has an inspector, and no menu shows and hides it" } else { "a menu shows and hides an inspector, and no window has one" };
            self.fail("MACOS", says.to_owned());
        }
        for window in self.plan.windows.iter() {
            let has_a_button = window.toolbar.iter().any(|toolbar| toolbar.default_items.contains(&MacosToolbarItemIdentifier::ToggleInspector));
            if has_a_button && !has_inspector(window) {
                self.fail("MACOS", format!("the toolbar of `{}` has a button for an inspector, which that window does not have", window.scene.0));
            }
        }
    }

    /// 0033 sections 4 and 5.
    fn macos_every_end_of_a_job_is_told(&mut self) {
        let presentation = &self.plan.job_presentation;
        let tells = |message: &PlanMessage| render_message(message, self.definition.messages);
        let mut counted = sentences_of(&presentation.ended).map(|(what, one, many)| (what, tells(one), tells(many))).to_vec();
        counted.push(("are not named in the report", tells(&presentation.report.not_named_one), tells(&presentation.report.not_named_many)));
        for (what, one, many) in counted {
            if one.contains("{count}") || !many.contains("{count}") {
                self.fail("MACOS", format!("of things that {what} the plan says “{one}” of one and “{many}” of several, and only the second is to say how many"));
            }
        }
        // Of these nobody knows how many there are, and of the second not even whether there is one (0070 section 3).
        let (some, perhaps) = (tells(&presentation.ended.in_place_some), tells(&presentation.ended.in_place_perhaps));
        if some == perhaps || [&some, &perhaps].into_iter().any(|text| text.is_empty() || text.contains("{count}")) {
            self.fail("MACOS", format!("the plan says “{some}” of some things that were finished before the job stopped and “{perhaps}” if there may be some, and they are to be told apart and to give no number"));
        }
        for (what, text, argument) in [
            ("where a thing is now that has another name", tells(&presentation.report.now_called), "{name}"),
            ("which archive a report is about", render_label(&presentation.report.heading, self.definition.phrases), "{worked_on}"),
        ] {
            if !text.contains(argument) {
                self.fail("MACOS", format!("the plan does not say {what}: “{text}” has no {argument}"));
            }
        }
    }

    /// 0002 D6.2: a page shows every setting that is on it. One without a page is for scripts.
    fn macos_every_setting_on_a_page_has_a_row(&mut self) {
        let presents = self.plan.actions.iter().find(|action| action.effect == MacosActionEffect::ShowSettingsWindow);
        let Some(settings) = &self.plan.settings else {
            if let Some(action) = presents {
                self.fail("MACOS", format!("the action `{}` shows the settings, and the plan has no window for them", action.action.0));
            }
            return;
        };
        if presents.is_none() {
            self.fail("MACOS", "the plan has a window for settings, and no action shows it".to_owned());
        }
        let rows: Vec<_> = settings.panes.iter().flat_map(|pane| pane.groups.iter()).flat_map(|group| group.rows.iter()).collect();
        let pages = self.definition.settings.pages.iter().filter(|page| is_offered(page.offered_on));
        let groups = pages.flat_map(|page| page.groups).filter(|group| is_offered(group.offered_on));
        let on_pages: Vec<_> = groups.flat_map(|group| group.settings).filter(|setting| is_offered(setting.offered_on)).collect();
        for setting in &on_pages {
            let its_rows: Vec<_> = rows.iter().filter(|row| row.setting == setting.id).collect();
            let [row] = its_rows[..] else {
                self.fail("MACOS", format!("the setting `{}` is on a page and has {} rows", setting.id.0, its_rows.len()));
                continue;
            };
            let fits = match (&row.control, setting.value) {
                (MacosSettingControl::Checkbox, SettingType::Flag)
                | (MacosSettingControl::Stepper, SettingType::Number { .. })
                | (MacosSettingControl::TextField, SettingType::Text)
                | (MacosSettingControl::Folder { .. }, SettingType::Directory) => true,
                (MacosSettingControl::RadioButtons { choices } | MacosSettingControl::PopUpButton { choices }, SettingType::Choice(declared)) => {
                    let offered = declared.iter().filter(|choice| is_offered(choice.offered_on)).map(|choice| choice.id);
                    offered.eq(choices.iter().map(|choice| choice.choice))
                }
                _ => false,
            };
            if !fits {
                self.fail("MACOS", format!("the setting `{}` cannot be set to all that it can be with {:?}", setting.id.0, row.control));
            }
        }
        for row in rows.iter().filter(|row| !on_pages.iter().any(|setting| setting.id == row.setting)) {
            self.fail("MACOS", format!("the window for settings has a row for `{}`, which is on no page that is offered on macOS", row.setting.0));
        }
    }

    /// 0061, amendment 3: of a folder that stands for more than a search shows of it the row says so, or nobody can know.
    fn macos_a_folder_shown_in_part_says_how_much_of_it_is(&mut self) {
        for part in self.plan.windows.iter().flat_map(|window| window.parts.iter()) {
            let MacosPartRealisation::ToolbarSearchField { partly_shown: Some(partly_shown), .. } = &part.realised_as else { continue };
            let says = render_message(&partly_shown.text, self.definition.messages);
            for argument in ["{files}", "{total}"].into_iter().filter(|argument| !says.contains(argument)) {
                self.fail("MACOS", format!("“{says}” of a folder that a search shows in part does not have {argument} in it, so nobody learns how much of it is hidden"));
            }
            let is_there = |column| self.plan.windows.iter().flat_map(|window| window.parts.iter()).any(|part| matches!(&part.realised_as, MacosPartRealisation::Table(list) if list.columns.iter().any(|planned| planned.column == column)));
            if let Some(column) = partly_shown.column.filter(|column| !is_there(*column)) {
                self.fail("MACOS", format!("how much of a folder a search shows is to stand in the column `{}`, which no list of the plan has", column.0));
            }
        }
    }

    /// 0071 section 4. Without its number a character that cannot be seen is not told from another, and without the parts nothing is said at all.
    fn macos_a_spelled_name_says_what_is_hidden(&mut self) {
        let MacosSpelledNamePlan { spoken, one_space: _, several_spaces, one_character, several_characters, because: _ } = &self.plan.spelled_name;
        let must_have: [(&PlanLabel, &[&str]); 4] = [(spoken, &["{parts}"]), (several_spaces, &["{count}"]), (one_character, &["{number}"]), (several_characters, &["{count}", "{number}"])];
        for (label, arguments) in must_have {
            let says = render_label(label, self.definition.phrases);
            for argument in arguments.iter().filter(|argument| !says.contains(**argument)) {
                self.fail("MACOS", format!("“{says}”, of what is hidden in a name, does not have {argument} in it, so nobody learns what it is"));
            }
        }
    }

    /// A control without a name is one that VoiceOver is silent about.
    fn macos_nothing_is_without_words(&mut self) {
        let (labels, messages) = everything_said(self.plan);
        let wordless = labels.into_iter().filter(|label| render_label(label, self.definition.phrases).is_empty()).count()
            + messages.into_iter().filter(|message| render_message(message, self.definition.messages).is_empty()).count();
        if wordless > 0 {
            self.fail("MACOS", format!("{wordless} labels or messages of the plan say nothing"));
        }
    }
}

fn action_of(item: &MacosMenuItem) -> Option<ActionId> {
    match item {
        MacosMenuItem::Action(action) => Some(*action),
        MacosMenuItem::Catalog(_) | MacosMenuItem::Separator | MacosMenuItem::Submenu(_) => None,
    }
}

fn params_of(panel: &MacosGatheringPanel) -> Vec<ParamId> {
    let (of_files, rows) = match panel {
        MacosGatheringPanel::OpenPanel { param, accessory_rows, .. } | MacosGatheringPanel::SavePanel { param, accessory_rows, .. } => {
            (Some(*param), accessory_rows)
        }
        MacosGatheringPanel::Form { rows, .. } => (None, rows),
    };
    of_files.into_iter().chain(rows.iter().map(|row| row.param)).collect()
}
