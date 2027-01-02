//! What holds for every Windows plan, whoever's app it is and whatever the rules and
//! overrides were (0001 D3.6; 0002 D10.4; 0005 D5.5).

use std::fmt;

use diogenes_plan::windows::{
    WindowsAccessKey, WindowsActionEffect, WindowsBandPlan, WindowsCatalogCommand, WindowsClassicMenuItem, WindowsCommandBarItem, WindowsGatheringStep, WindowsGoAheadPlan, WindowsGoAheadWords, WindowsJobAnswer, WindowsJobQuestionLeft, WindowsJobQueuedWords, WindowsJobQuestionsPlan, WindowsJobRowPlan, WindowsJobSurface,
    WindowsKeyChord, WindowsLabelPosition, WindowsPartRealisation, WindowsPlacement, WindowsPlan, WindowsPromptAnswer, WindowsPromptPlan, WindowsRefusalsPlan, WindowsScenePlan, WindowsSettingControl, WindowsCollectionBandPlan, WindowsSpelledNamePlan,
};
use diogenes_plan::{PlanLabel, PlanMessage, job_line_faults, render_label, render_message, setting_default_faults};
use diogenes_ui_hints::{ColumnStanding, QuestionChoiceRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, ActionRelevance, AppDefinition, EmptyListCase, OperationDeclaration, OperationJobDoubts, OperationJobServes, OperationRuns, OperationScripting, ParamBinding,
    ParamDefault, ParamId, PartId, SceneDeclaration, Platform, SettingType, ColumnSort, SortDirection
};

use crate::resolve::is_offered;
use crate::rules::WindowsIdiomRules;
use crate::undeclared::{TAKEN_BY_A_FOLDER, everything_said, prompts_of, sentences_of};
use crate::wording::{commands_in, surfaces_of, commands_of, menus_in};

/// Something every plan has to satisfy and this one does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsConformanceFailure {
    /// Which property: "C2", as `docs/decisions/0002-abstraction-vocabulary.md`
    /// D10.4 counts them, or "WINDOWS" for what only a Windows plan can get wrong.
    pub property: &'static str,
    /// What is wrong with what.
    pub problem: String,
}

impl fmt::Display for WindowsConformanceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.property, self.problem)
    }
}

/// Everything about `plan` that no Windows plan of `definition` may have. Empty when
/// all is well.
///
/// C5, that every override applied and changed something, is not here: it is what
/// `resolve_windows`'s diagnostics say. C6 and half of C7 are about the definition;
/// they are here because what they protect against is an action that no plan can
/// offer.
///
/// Nor is C14 (0025 item 1), that an action which waits for a document is in no place
/// that has none: this plan has no such place. A jump list brings the check with it.
pub fn windows_conformance(plan: &WindowsPlan, definition: &AppDefinition) -> Vec<WindowsConformanceFailure> {
    let mut check = Check { plan, definition, failures: Vec::new() };
    check.c1_everything_named_is_offered();
    check.c2_and_c3_every_action_is_in_the_menu_bar_and_in_reach_without_it();
    check.c4_nothing_destructive_is_a_default();
    check.c6_every_action_is_relevant_somewhere();
    check.c7_every_parameter_has_a_value();
    check.c8_every_destructive_action_has_a_consequence();
    check.c9_every_verb_is_scripted_or_says_why_not();
    check.c10_every_part_has_a_node();
    check.c11_every_job_shows_somewhere();
    check.c12_every_question_can_be_answered();
    check.c13_every_window_of_documents_says_how_it_houses_them();
    check.c15_a_job_that_serves_the_person_always_has_a_visible_place();
    check.c16_a_refusal_is_told_and_asks_nothing();
    check.c17_every_setting_has_one_default();
    check.c18_columns_are_sorted_and_chosen_by_keys();
    check.c19_what_is_kept_of_columns_can_be_put_back();
    check.c20_every_circumstance_of_a_job_is_told_or_not_for_a_reason();
    check.c20_a_list_without_rows_says_why_or_why_not();
    check.windows_what_is_kept_of_columns_has_a_name_of_its_own();
    check.windows_no_key_is_given_twice();
    check.windows_text_fields_keep_their_keys();
    check.windows_no_access_key_is_given_twice();
    check.windows_placements_are_where_the_frames_say();
    check.windows_no_glyph_without_words_is_there_twice();
    check.windows_a_details_pane_can_be_shown_and_hidden();
    check.windows_every_end_of_a_job_is_told();
    check.windows_every_setting_on_a_page_has_a_row();
    check.windows_nothing_is_without_words();
    check.windows_a_spelled_name_says_what_is_hidden();
    check.failures
}

#[derive(Debug)]
struct Check<'a> {
    plan: &'a WindowsPlan,
    definition: &'a AppDefinition,
    failures: Vec<WindowsConformanceFailure>,
}

impl<'a> Check<'a> {
    fn fail(&mut self, property: &'static str, problem: String) {
        self.failures.push(WindowsConformanceFailure { property, problem });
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
        self.plan.scenes.iter().flat_map(|scene| scene.parts.iter()).map(|part| part.part).collect()
    }

    fn on_surfaces(&self) -> Vec<ActionId> {
        let commands = self.plan.scenes.iter().flat_map(surfaces_of).flatten();
        commands
            .filter_map(|command| match command {
                WindowsCommandBarItem::Action(action) => Some(action),
                WindowsCommandBarItem::Catalog(_) | WindowsCommandBarItem::Menu(_) | WindowsCommandBarItem::Separator => None,
            })
            .collect()
    }

    fn activations(&self) -> Vec<ActionId> {
        let bands = self.plan.scenes.iter().flat_map(|scene| scene.frame.bands.iter());
        bands
            .filter_map(|band| match band {
                WindowsBandPlan::Collection(collection) => Some(collection.activation),
                _ => None,
            })
            .collect()
    }

    /// Every action any node names.
    fn named_actions(&self) -> Vec<ActionId> {
        let plan = self.plan;
        let mut named: Vec<ActionId> = plan.actions.iter().map(|action| action.placed.action).collect();
        named.extend(self.on_surfaces());
        named.extend(self.activations());
        named.extend(plan.scenes.iter().flat_map(in_classic_menus).map(|(action, _)| action));
        named.extend(plan.gathering.iter().map(|gathering| gathering.action));
        named.extend(plan.consequences.iter().map(|consequence| consequence.action));
        named
    }

    fn c1_everything_named_is_offered(&mut self) {
        for action in self.named_actions() {
            if !self.offered_actions().any(|declared| declared.id == action) {
                self.fail("C1", format!("the plan names the action `{}`, which is not offered on Windows", action.0));
            }
        }
        let offered = self.offered_parts();
        for part in self.planned_parts() {
            if !offered.contains(&part) {
                self.fail("C1", format!("the plan has the part `{}`, which no scene offered on Windows has", part.0));
            }
        }
        let scenes: Vec<_> = self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())).map(SceneDeclaration::id).collect();
        for scene in self.plan.scenes.iter().map(|scene| scene.scene).chain([self.plan.empty_start.frame]) {
            if !scenes.contains(&scene) {
                self.fail("C1", format!("the plan has a frame for the scene `{}`, which is not offered on Windows", scene.0));
            }
        }
        let operations: Vec<_> = self.offered_operations().map(|operation| operation.id).collect();
        let named = self.plan.jobs.iter().map(|job| job.operation).chain(self.plan.automation.methods.iter().map(|method| method.operation));
        for operation in named {
            if !operations.contains(&operation) {
                self.fail("C1", format!("the plan names the operation `{}`, which is not offered on Windows", operation.0));
            }
        }
        for question in self.plan.questions.iter().map(|question| question.question) {
            if !self.definition.questions.iter().any(|declared| declared.id == question && is_offered(declared.offered_on)) {
                self.fail("C1", format!("the plan puts the question `{}`, which is not offered on Windows", question.0));
            }
        }
    }

    /// The surface that has everything is the classic menu bar (0005 D5.5), and it is
    /// seen by hardly anyone. So each action has to be in reach on the surfaces that
    /// are: in the command bar and its overflow, in the flyout (Shift+F10), by keys, or
    /// by Enter on an item. That a flyout is never the only way (C3) then holds of
    /// classic chrome alone, as in File Explorer. What is only the way past a refusal is on
    /// the bar that refuses, and in no menu (0024 item 3).
    fn c2_and_c3_every_action_is_in_the_menu_bar_and_in_reach_without_it(&mut self) {
        let (on_surfaces, activations) = (self.on_surfaces(), self.activations());
        for declared in self.offered_actions() {
            let id = declared.id;
            let Some(planned) = self.plan.actions.iter().find(|action| action.placed.action == id) else {
                self.fail("C2", format!("the action `{}` is offered on Windows and is not in the plan", id.0));
                continue;
            };
            if !on_surfaces.contains(&id) && planned.placed.accelerator.is_none() && !activations.contains(&id) {
                self.fail("C2", format!("the action `{}` is on no surface but the classic menu bar, and has no keys", id.0));
            }
            // A frame without commands has no menu bar.
            for scene in self.plan.scenes.iter().filter(|scene| scene.frame.bands.iter().any(|band| matches!(band, WindowsBandPlan::Commands(_)))) {
                match in_classic_menus(scene).iter().filter(|(action, _)| *action == id).count() {
                    0 if self.definition.is_only_a_way_past(id) => {}
                    1 => {}
                    times => self.fail("C3", format!("the action `{}` is {times} times in the classic menu bar of `{}`, and not once", id.0, scene.scene.0)),
                }
            }
        }
        if !self.plan.scenes.iter().any(|scene| !scene.frame.classic_menu_bar.is_empty()) {
            self.fail("C3", "no frame has a classic menu bar".to_owned());
        }
    }

    fn c4_nothing_destructive_is_a_default(&mut self) {
        for (whose, prompt) in prompts_of(self.plan) {
            for button in prompt.buttons.iter().filter(|button| button.is_default) {
                let is_destructive = match button.answer {
                    WindowsPromptAnswer::Dismiss => false,
                    WindowsPromptAnswer::Proceed => true,
                    // A job that asks whether to go ahead has done nothing yet that stopping it would cost (0036 section 4).
                    WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::StopJob) => !std::ptr::eq(prompt, &self.plan.job_questions.go_ahead.prompt),
                    WindowsPromptAnswer::AnswerJob(answer) => matches!(answer, WindowsJobAnswer::Replace | WindowsJobAnswer::GoAhead),
                    // The plan has no word for it: no control on Windows looks different.
                    WindowsPromptAnswer::Choose(chosen) => {
                        let mut choices = self.definition.questions.iter().filter(|question| question.id.0 == whose).flat_map(|question| question.choices);
                        choices.any(|choice| choice.id == chosen && choice.role == QuestionChoiceRole::ProceedDestructively)
                    }
                };
                if is_destructive {
                    self.fail("C4", format!("Enter does something destructive in the prompt for `{whose}`"));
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
            self.fail("C6", format!("the action `{}` is offered on Windows and relevant nowhere there", action.id.0));
        }
    }

    fn c7_every_parameter_has_a_value(&mut self) {
        for action in self.offered_actions() {
            let Some(operation) = self.performed_by(action) else { continue };
            let ActionEffect::Performs { bindings, .. } = action.effect else { continue };
            let gathered: Vec<ParamId> = self
                .plan
                .gathering
                .iter()
                .filter(|gathering| gathering.action == action.id)
                .flat_map(|gathering| gathering.steps.iter())
                .flat_map(params_of)
                .collect();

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
        let methods = &self.plan.automation.methods;
        for operation in self.offered_operations() {
            let is_planned = methods.iter().any(|method| method.operation == operation.id && !method.name.is_empty());
            match operation.scripting {
                OperationScripting::Scripted { .. } if !is_planned => {
                    self.fail("C9", format!("the operation `{}` is scripted, and no method performs it", operation.id.0));
                }
                OperationScripting::NotScripted { reason: "" } => {
                    self.fail("C9", format!("the operation `{}` is not scripted and does not say why", operation.id.0));
                }
                OperationScripting::NotScripted { .. } if is_planned => {
                    self.fail("C9", format!("the operation `{}` is not scripted, and a method performs it", operation.id.0));
                }
                _ => {}
            }
        }
        for (index, method) in methods.iter().enumerate() {
            if methods[..index].iter().any(|other| other.dispid == method.dispid || other.name == method.name) {
                self.fail("C9", format!("two methods are called `{}`, or have the DISPID {}", method.name, method.dispid));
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
                Some(job) if job.with_frame.is_empty() || job.without_frame.is_empty() => {
                    self.fail("C11", format!("the job of `{}` shows nowhere, with a frame or without one", operation.id.0));
                }
                Some(_) => {}
            }
        }
    }

    /// 0021 item 2.
    fn c13_every_window_of_documents_says_how_it_houses_them(&mut self) {
        for scene in self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())) {
            let Some(planned) = self.plan.scenes.iter().find(|frame| frame.scene == scene.id()) else { continue };
            match (scene, &planned.housing) {
                (SceneDeclaration::Browser(_), Some(_)) | (SceneDeclaration::FactSheet(_), None) => {}
                (SceneDeclaration::Browser(browser), None) => {
                    self.fail("C13", format!("the plan does not say how the frame of the scene `{}` houses documents", browser.id.0));
                }
                (SceneDeclaration::FactSheet(sheet), Some(_)) => {
                    self.fail("C13", format!("the frame of the fact sheet `{}` is said to house documents, and shows only facts about one", sheet.id.0));
                }
            }
        }
    }

    /// 0027 items 3 and 5: nobody is left with a process that they cannot see, and none ends with a
    /// job undone without a question. A notification can be turned off or swept away, and a taskbar button and a
    /// status band go with their frame: only a frame of its own is sure to be seen.
    fn c15_a_job_that_serves_the_person_always_has_a_visible_place(&mut self) {
        for operation in self.offered_operations() {
            let OperationRuns::AsJob { serves: OperationJobServes::ThePerson, .. } = operation.runs else { continue };
            let Some(job) = self.plan.jobs.iter().find(|job| job.operation == operation.id) else { continue };
            if !job.without_frame.contains(&WindowsJobSurface::ProgressFrame) {
                self.fail("C15", format!("the job of `{}` outlives the frames, and nothing is sure to show it then: give it a frame", operation.id.0));
            }
        }
        for action in self.plan.actions.iter().filter(|action| action.effect == WindowsActionEffect::Quit) {
            let id = action.placed.action.0;
            let Some(asks) = &self.plan.quit_with_jobs else {
                self.fail("C15", format!("the action `{id}` ends the process, and the plan does not say what is asked if a job is running"));
                continue;
            };
            for answer in [WindowsPromptAnswer::Proceed, WindowsPromptAnswer::Dismiss] {
                if !asks.prompt.buttons.iter().any(|button| button.answer == answer) {
                    self.fail("C15", format!("the question before `{id}` ends the process with a job undone has no button that answers {answer:?}"));
                }
            }
        }
    }

    /// 0028 items 1 and 9: Escape presses the button called "Cancel" if there is one, and else leaves the
    /// question, or goes on without a password. It never decides about a file.
    fn c12_escape_costs_nothing(&mut self, whose: &str, prompt: &WindowsPromptPlan, left: WindowsJobQuestionLeft) {
        const CANCEL: &str = "Cancel";
        for button in prompt.buttons.iter() {
            let says = render_label(&button.label, self.definition.phrases);
            if button.is_cancel {
                match button.answer {
                    WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::StopJob) if says != CANCEL => {
                        self.fail("C12", format!("Escape stops the job that asks about {whose}, by a button that says “{says}” and not “{CANCEL}”"));
                    }
                    WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::StopJob | WindowsJobAnswer::KeepLocked) => {}
                    other => self.fail("C12", format!("Escape answers {other:?} to a job that asks about {whose}, and may only stop it or go on without a password")),
                }
            } else if says == CANCEL {
                self.fail("C12", format!("a job asks about {whose} with a button “{CANCEL}”, which Escape does not press"));
            }
        }
        if left == WindowsJobQuestionLeft::SetsAside && render_label(&self.plan.job_presentation.row.answer, self.definition.phrases).is_empty() {
            self.fail("C12", format!("Escape leaves the question about {whose}, and no button in the job's row brings it back"));
        }
    }

    /// 0048 section 3: the store is told what a setting is, and for one that is missing here the program would not start.
    fn c17_every_setting_has_one_default(&mut self) {
        for fault in setting_default_faults(&self.plan.setting_defaults, self.definition, Platform::Windows) {
            self.fail("C17", fault.to_string());
        }
    }

    /// 0030 item 4. Its type has one button, whose answer nobody hears. That it does not look like a question, that it says what was
    /// not done and why, and that one cause has one name, is for the words.
    fn c16_a_refusal_is_told_and_asks_nothing(&mut self) {
        let WindowsRefusalsPlan { one, same_operation, settings_not_saved, other, line, lines, more, mistake, close, because: _ } = &self.plan.refusals;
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
    }

    /// 0034 item 6: a job that waits says why.
    fn c12_every_wait_has_a_reason(&mut self) {
        let WindowsJobQueuedWords { at_once, same_device, unfinished } = &self.plan.job_presentation.row.queued;
        for (waits_for, label) in [("others at work", at_once), ("others on its drive", same_device), ("others that stand still", unfinished)] {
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
                if !planned.prompt.buttons.iter().any(|button| button.answer == WindowsPromptAnswer::Choose(choice.id)) {
                    self.fail("C12", format!("the choice `{}` of the question `{}` has no button", choice.id.0, question.id.0));
                }
            }
        }
        let WindowsJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead } = &self.plan.job_questions;
        self.c12_a_doubt_is_put_in_numbers();
        // 0008 amendment 60: it would not do what it says.
        if name_taken_by_a_folder.prompt.buttons.iter().any(|button| button.answer == WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::Replace)) {
            self.fail("C12", "a running job offers to replace a folder, and never does".to_owned());
        }
        let where_it_is = [&name_taken.prompt, &name_taken_by_a_folder.prompt].map(|prompt| prompt.body.as_ref().map(|body| render_message(body, self.definition.messages)).unwrap_or_default());
        for says in where_it_is.into_iter().filter(|says| !says.contains("{destination}")) {
            self.fail("C12", format!("a running job asks about a name that is taken, and “{says}” does not say in which folder"));
        }
        let about = render_label(&name_taken.about, self.definition.phrases);
        for argument in ["{activity}", "{worked_on}"].into_iter().filter(|argument| !about.contains(*argument)) {
            self.fail("C12", format!("a running job asks about a name that is taken, and “{about}” does not have {argument}, so nobody knows whose question it is"));
        }
        let of_jobs = [
            ("a name that is taken", &name_taken.prompt, name_taken.left, &[WindowsJobAnswer::Skip, WindowsJobAnswer::KeepBoth, WindowsJobAnswer::Replace][..]),
            (TAKEN_BY_A_FOLDER, &name_taken_by_a_folder.prompt, name_taken.left, &[WindowsJobAnswer::Skip, WindowsJobAnswer::KeepBoth]),
            ("a password", &password.prompt, password.left, &[WindowsJobAnswer::KeepLocked, WindowsJobAnswer::Unlock]),
            ("an entry that failed", &entry_failed.prompt, entry_failed.left, &[WindowsJobAnswer::Skip, WindowsJobAnswer::TryAgain, WindowsJobAnswer::StopJob]),
            ("going ahead", &go_ahead.prompt, go_ahead.left, &[WindowsJobAnswer::StopJob, WindowsJobAnswer::GoAhead]),
        ];
        for (whose, prompt, left, answers) in of_jobs {
            self.c12_escape_costs_nothing(whose, prompt, left);
            for answer in answers {
                if !prompt.buttons.iter().any(|button| button.answer == WindowsPromptAnswer::AnswerJob(*answer)) {
                    self.fail("C12", format!("a running job asks about {whose}, and no button answers {answer:?}"));
                }
            }
        }
        for (whose, prompt) in prompts_of(self.plan) {
            let closing = prompt.buttons.iter().filter(|button| button.is_cancel).count();
            let default = prompt.buttons.iter().filter(|button| button.is_default).count();
            let is_left = of_jobs.iter().any(|(_, other, left, _)| std::ptr::eq(*other, prompt) && *left == WindowsJobQuestionLeft::SetsAside);
            if closing != usize::from(!is_left) || default > 1 {
                self.fail("C12", format!("in the prompt for `{whose}`, Escape presses {closing} buttons and Enter {default}"));
            }
        }
    }

    /// 0051 sections 1 and 3: what is asked is the same whatever asks, and only the button that goes on is the operation's.
    fn c12_what_goes_on_is_called_by_its_operation(&mut self) {
        let buttons = &self.plan.job_questions.go_ahead.prompt.buttons;
        let on_the_button = buttons.iter().filter(|button| button.answer == WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::GoAhead)).map(|button| render_label(&button.label, self.definition.phrases));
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
        let WindowsGoAheadPlan { prompt, about, body_of_one, left, so_far, lacks_bytes, lacks_files, because: _ } = &self.plan.job_questions.go_ahead;
        let words = |words: &WindowsGoAheadWords| (render_label(&words.heading, self.definition.phrases), render_message(&words.body, self.definition.messages));
        let of_all = (render_label(&prompt.heading, self.definition.phrases), prompt.body.as_ref().map(|body| render_message(body, self.definition.messages)).unwrap_or_default());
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
            ("many folders", Some(body_of_one), &["{worked_on}", "{folders}"][..], "{item_count}"),
            ("many folders so far", so_far.body_of_one.as_ref(), &["{worked_on}", "{folders}"], "{item_count}"),
            ("too few files", lacks_files.body_of_one.as_ref(), &["{destination}", "{free}"], "{needed}"),
        ];
        for (of, body, arguments, counted) in of_one {
            let text = body.map(|body| render_message(body, self.definition.messages)).unwrap_or_default();
            if text.contains(counted) || text.contains("{activity}") || !arguments.iter().all(|argument| text.contains(argument)) {
                self.fail("C12", format!("the question whether to go ahead with {of} says “{text}” where it is one, which has to say {arguments:?} and not {counted}"));
            }
        }
        if *left == WindowsJobQuestionLeft::SetsAside {
            self.fail("C12", "Escape leaves the question whether to go ahead, and nothing of the job goes on meanwhile".to_owned());
        }

        let WindowsJobRowPlan { making_folders, making_folders_of_an_unknown_total, .. } = &self.plan.job_presentation.row;
        for (label, arguments) in [(making_folders, &["{done}", "{total}"][..]), (making_folders_of_an_unknown_total, &["{done}"])] {
            let says = render_label(label, self.definition.phrases);
            for argument in arguments.iter().filter(|argument| !says.contains(**argument)) {
                self.fail("C12", format!("the row of a job that makes folders does not say `{argument}`"));
            }
        }
    }

    // ---- 0005 D5.5 ----------------------------------------------------------------------

    /// The lists of the plan, each with its frame.
    fn lists(&self) -> impl Iterator<Item = (&'a WindowsScenePlan, &'a WindowsCollectionBandPlan)> + use<'a> {
        self.plan.scenes.iter().flat_map(|scene| {
            scene.frame.bands.iter().filter_map(move |band| match band {
                WindowsBandPlan::Collection(collection) => Some((scene, collection)),
                _ => None,
            })
        })
    }

    /// Whether keys reach the command in this frame, whichever chrome it has.
    fn can_be_done_by_keys(scene: &WindowsScenePlan, command: WindowsCatalogCommand) -> bool {
        let is_in_an_island = surfaces_of(scene).iter().flatten().any(|item| *item == WindowsCommandBarItem::Catalog(command));
        let classic = scene.frame.classic_menu_bar.iter().flat_map(|menu| menus_in_classic(&menu.items)).flatten();
        is_in_an_island && classic.into_iter().any(|item| matches!(item, WindowsClassicMenuItem::Catalog { command: other, .. } if *other == command))
    }

    /// 0056 section 5, 1: a click on a header sorts, and its menu chooses columns, and whether the header takes the keyboard nobody has seen
    /// yet (its Deferred 1). So there is a command for each on the command bar and in the classic menu bar.
    fn c18_columns_are_sorted_and_chosen_by_keys(&mut self) {
        for (scene, band) in self.lists() {
            let list = band.collection;
            let Some(collection) = self.definition.collections.iter().find(|collection| collection.id == list) else { continue };
            let there: Vec<_> = collection.columns.iter().filter(|column| is_offered(column.offered_on)).collect();
            let sortable: Vec<_> = there.iter().filter(|column| column.sort != ColumnSort::NotSortable).collect();
            for column in &sortable {
                if !Self::can_be_done_by_keys(scene, WindowsCatalogCommand::SortBy(list, column.id)) {
                    self.fail("C18", format!("no key sorts the list of `{}` by its column `{}`: one of the two chromes has no command for that", list.0, column.id.0));
                }
            }
            for direction in [SortDirection::Ascending, SortDirection::Descending] {
                if !sortable.is_empty() && !Self::can_be_done_by_keys(scene, WindowsCatalogCommand::SortDirection(list, direction)) {
                    self.fail("C18", format!("no key puts the list of `{}` into the order {direction:?}: one of the two chromes has no command for that", list.0));
                }
            }
            for column in there.iter().filter(|column| column.standing != ColumnStanding::Identifying) {
                if !Self::can_be_done_by_keys(scene, WindowsCatalogCommand::ShowColumn(list, column.id)) {
                    self.fail("C18", format!("no key shows or hides the column `{}` of the list of `{}`: one of the two chromes has no command for that", column.id.0, list.0));
                }
            }
        }
        for supplied in self.plan.catalog.iter() {
            let (WindowsCatalogCommand::SortBy(list, column) | WindowsCatalogCommand::ShowColumn(list, column)) = supplied.command else { continue };
            if !self.lists().any(|(_, band)| band.collection == list && band.columns.iter().any(|planned| planned.column == column)) {
                self.fail("C18", format!("{:?} is about a column that no list of the plan has", supplied.command));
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
        for window in self.plan.scenes.iter() {
            for case in EmptyListCase::ALL {
                let Some(told) = window.text_without_rows(*case) else { continue };
                if told.is_unexplained() {
                    self.fail("C20", format!("the window `{}` says nothing if its list has no rows by `{case:?}`, and the plan does not say why", window.scene.0));
                }
            }
        }
    }

    /// 0056 section 5, 2.
    fn c19_what_is_kept_of_columns_can_be_put_back(&mut self) {
        for (scene, band) in self.lists() {
            let Some(memory) = &band.column_memory else { continue };
            if !Self::can_be_done_by_keys(scene, WindowsCatalogCommand::ResetColumns(band.collection)) {
                self.fail("C19", format!("the columns of the list of `{}` are remembered as `{}`, and no key puts them back in both chromes", band.collection.0, memory.remembered_as));
            }
        }
    }

    /// They have a key of the registry to themselves.
    fn windows_what_is_kept_of_columns_has_a_name_of_its_own(&mut self) {
        let names: Vec<_> = self.lists().filter_map(|(_, band)| band.column_memory.as_ref()).map(|memory| &*memory.remembered_as).collect();
        for (index, name) in names.iter().enumerate() {
            if names[..index].contains(name) || name.is_empty() {
                self.fail("WINDOWS", format!("the columns of two lists are remembered as `{name}`, or those of one as nothing"));
            }
        }
    }

    fn windows_no_key_is_given_twice(&mut self) {
        let of_actions = self.plan.actions.iter().filter_map(|action| action.placed.accelerator);
        let chords: Vec<WindowsKeyChord> = of_actions.chain(self.plan.catalog.iter().filter_map(|supplied| supplied.accelerator)).map(|keys| keys.chord).collect();
        for (index, chord) in chords.iter().enumerate() {
            if chords[..index].contains(chord) {
                self.fail("WINDOWS", format!("two commands have the keys {chord:?}"));
            }
        }
    }

    /// Whatever table the plan was made with: which keys a text box uses is not an
    /// app's to choose.
    fn windows_text_fields_keep_their_keys(&mut self) {
        let of_text = &WindowsIdiomRules::STANDARD.text_input.chords;
        for action in self.plan.actions.iter() {
            let Some(keys) = action.placed.accelerator else { continue };
            if !keys.yields_to_text_input && of_text.iter().any(|(chord, _)| *chord == keys.chord) {
                self.fail("WINDOWS", format!("the keys of `{}` are taken from whoever is typing: they have to yield to text input", action.placed.action.0));
            }
        }
    }

    fn windows_no_access_key_is_given_twice(&mut self) {
        let plan = self.plan;
        let key_of = |command: &WindowsCommandBarItem| match command {
            WindowsCommandBarItem::Action(id) => plan.actions.iter().find(|action| action.placed.action == *id).and_then(|action| action.placed.access_key),
            WindowsCommandBarItem::Catalog(command) => plan.catalog.iter().find(|supplied| supplied.command == *command).and_then(|supplied| supplied.access_key),
            WindowsCommandBarItem::Menu(menu) => menu.access_key,
            WindowsCommandBarItem::Separator => None,
        };
        let mut surfaces: Vec<(String, Vec<WindowsAccessKey>)> = Vec::new();
        for scene in plan.scenes.iter() {
            // What opens a menu stands beside the commands of the bar, which are the first surface.
            let commands = scene.frame.bands.iter().filter_map(|band| if let WindowsBandPlan::Commands(commands) = band { Some(commands) } else { None });
            let mut openers: Vec<WindowsAccessKey> = commands.flat_map(menus_in).filter_map(|menu| menu.access_key).collect();
            for surface in surfaces_of(scene) {
                let keys = surface.iter().filter_map(key_of).chain(std::mem::take(&mut openers));
                surfaces.push((format!("one surface of `{}`", scene.scene.0), keys.collect()));
            }
            let titles = scene.frame.classic_menu_bar.iter().filter_map(|menu| menu.title.access_key).map(WindowsAccessKey);
            surfaces.push((format!("the classic menu bar of `{}`", scene.scene.0), titles.collect()));
            for (index, menu) in scene.frame.classic_menu_bar.iter().enumerate() {
                for items in menus_in_classic(&menu.items) {
                    let keys = items.iter().filter_map(|item| match item {
                        WindowsClassicMenuItem::Action { access_key, .. } | WindowsClassicMenuItem::Catalog { access_key, .. } | WindowsClassicMenuItem::Submenu { access_key, .. } => *access_key,
                        WindowsClassicMenuItem::Separator => None,
                    });
                    surfaces.push((format!("the classic menu {index} of `{}`, or one in it,", scene.scene.0), keys.collect()));
                }
            }
        }
        let WindowsJobQuestionsPlan { name_taken, name_taken_by_a_folder: _, password, entry_failed, go_ahead: _ } = &plan.job_questions;
        let beside_the_buttons = [("a name that is taken", &name_taken.for_all), (TAKEN_BY_A_FOLDER, &name_taken.for_all), ("a password", &password.field), ("an entry that failed", &entry_failed.for_all)];
        for (whose, prompt) in prompts_of(plan) {
            let others = beside_the_buttons.iter().filter(|(other, _)| *other == whose).filter_map(|(_, label)| label.access_key);
            let keys = prompt.buttons.iter().filter_map(|button| button.label.access_key).chain(others).map(WindowsAccessKey);
            surfaces.push((format!("the prompt for `{whose}`"), keys.collect()));
        }
        if let Some(settings) = &plan.settings {
            let rows = settings.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter());
            surfaces.push(("the frame for settings".to_owned(), rows.filter_map(|row| row.header.access_key).map(WindowsAccessKey).collect()));
        }
        for (surface, keys) in surfaces {
            for (index, key) in keys.iter().enumerate() {
                if keys[..index].contains(key) {
                    self.fail("WINDOWS", format!("two things on {surface} have the access key {}", key.0));
                }
            }
        }
    }

    /// A command says on which kinds of surface it is, and the frames say which commands
    /// they hold. The realiser reads both.
    fn windows_placements_are_where_the_frames_say(&mut self) {
        let mut found: Vec<(WindowsCommandBarItem, &'static str)> = Vec::new();
        for band in self.plan.scenes.iter().flat_map(|scene| scene.frame.bands.iter()) {
            match band {
                WindowsBandPlan::Commands(commands) => {
                    found.extend(commands_in(&commands.primary).map(|command| (command, "primary command")));
                    found.extend(commands_in(&commands.secondary).map(|command| (command, "secondary command")));
                    found.extend(menus_in(commands).flat_map(commands_of).map(|command| (command, "in a menu of the command bar")));
                }
                WindowsBandPlan::Collection(collection) => {
                    if let Some(flyout) = &collection.context_flyout {
                        found.extend(commands_in(&flyout.primary).map(|command| (command, "in the flyout's icon row")));
                        found.extend(commands_in(&flyout.secondary).map(|command| (command, "in the flyout's list")));
                    }
                }
                WindowsBandPlan::WholeClient | WindowsBandPlan::Status(_) => {}
            }
        }
        let of_actions = self.plan.actions.iter().map(|action| (WindowsCommandBarItem::Action(action.placed.action), format!("the action `{}`", action.placed.action.0), &action.placed.placements));
        let of_catalog = self.plan.catalog.iter().map(|supplied| (WindowsCommandBarItem::Catalog(supplied.command), format!("{:?}", supplied.command), &supplied.placements));
        for (command, name, placements) in of_actions.chain(of_catalog) {
            let says: Vec<&'static str> = placements.iter().filter_map(kind_of).collect();
            for kind in ["primary command", "secondary command", "in a menu of the command bar", "in the flyout's icon row", "in the flyout's list"] {
                let is_there = found.iter().any(|(other, of)| *other == command && *of == kind);
                if is_there != says.contains(&kind) {
                    let denies = if is_there { "a frame has it there and its placements do not" } else { "its placements say so and no frame has it there" };
                    self.fail("WINDOWS", format!("{name}, {kind}: {denies}"));
                }
            }
        }
        let planned: Vec<WindowsCatalogCommand> = self.plan.catalog.iter().map(|supplied| supplied.command).collect();
        for (command, kind) in found {
            if let WindowsCommandBarItem::Catalog(command) = command
                && !planned.contains(&command)
            {
                self.fail("WINDOWS", format!("a frame has {command:?} as a {kind}, and the plan does not say what that is"));
            }
        }
    }

    /// The second of two glyphs that look the same is told from the first by its tooltip alone.
    fn windows_no_glyph_without_words_is_there_twice(&mut self) {
        let mut on_the_bar = Vec::new();
        for action in self.plan.actions.iter() {
            for placement in action.placed.placements.iter() {
                if let WindowsPlacement::CommandBarPrimary { label, .. } = placement {
                    on_the_bar.push((action.placed.action, *label, action.glyph));
                }
            }
        }
        for (id, label, glyph) in &on_the_bar {
            let has_a_twin = glyph.is_some() && on_the_bar.iter().any(|(other, _, of_other)| other != id && of_other == glyph);
            if *label == WindowsLabelPosition::Collapsed && has_a_twin {
                self.fail("WINDOWS", format!("the action `{}` is on the command bar as a glyph without words, and another there has the same glyph", id.0));
            }
        }
    }

    /// 0025 item 4.4: whether it is shown is the frame's and no observable, so Windows' own command is the only way to it. In classic
    /// chrome too, which shows no command bar (0005 D5.5).
    fn windows_a_details_pane_can_be_shown_and_hidden(&mut self) {
        for scene in self.plan.scenes.iter() {
            let has_a_pane = scene.parts.iter().any(|part| matches!(part.realised_as, WindowsPartRealisation::DetailsPane { .. }));
            let is_on_a_surface = surfaces_of(scene).iter().flatten().any(|command| *command == WindowsCommandBarItem::Catalog(WindowsCatalogCommand::ToggleDetailsPane));
            if has_a_pane != is_on_a_surface {
                let says = if has_a_pane { "has a details pane, and no command shows and hides it" } else { "has a command for a details pane, and no pane" };
                self.fail("WINDOWS", format!("the frame of `{}` {says}", scene.scene.0));
            }
        }
        for supplied in self.plan.catalog.iter() {
            let is_it = |item: &WindowsClassicMenuItem| matches!(item, WindowsClassicMenuItem::Catalog { command, .. } if *command == supplied.command);
            let menus = self.plan.scenes.iter().flat_map(|scene| scene.frame.classic_menu_bar.iter()).flat_map(|menu| menus_in_classic(&menu.items));
            let mut items = menus.flatten();
            if !items.any(is_it) {
                self.fail("C3", format!("{:?} is in no classic menu", supplied.command));
            }
        }
    }

    /// 0033 sections 4 and 5.
    fn windows_every_end_of_a_job_is_told(&mut self) {
        let presentation = &self.plan.job_presentation;
        let tells = |message: &PlanMessage| render_message(message, self.definition.messages);
        let mut counted = sentences_of(&presentation.ended).map(|(what, one, many)| (what, tells(one), tells(many))).to_vec();
        counted.push(("are not named in the report", tells(&presentation.report.not_named_one), tells(&presentation.report.not_named_many)));
        for (what, one, many) in counted {
            if one.contains("{count}") || !many.contains("{count}") {
                self.fail("WINDOWS", format!("of things that {what} the plan says “{one}” of one and “{many}” of several, and only the second is to say how many"));
            }
        }
        // Of these nobody knows how many there are, and of the second not even whether there is one (0070 section 3).
        let (some, perhaps) = (tells(&presentation.ended.in_place_some), tells(&presentation.ended.in_place_perhaps));
        if some == perhaps || [&some, &perhaps].into_iter().any(|text| text.is_empty() || text.contains("{count}")) {
            self.fail("WINDOWS", format!("the plan says “{some}” of some things that were finished before the job stopped and “{perhaps}” if there may be some, and they are to be told apart and to give no number"));
        }
        for (what, text, argument) in [
            ("where a thing is now that has another name", tells(&presentation.report.now_called), "{name}"),
            ("which archive a report is about", render_label(&presentation.report.heading, self.definition.phrases), "{worked_on}"),
        ] {
            if !text.contains(argument) {
                self.fail("WINDOWS", format!("the plan does not say {what}: “{text}” has no {argument}"));
            }
        }
    }

    /// 0002 D6.2: a page shows every setting that is on it. One without a page is for scripts.
    fn windows_every_setting_on_a_page_has_a_row(&mut self) {
        let presents = self.plan.actions.iter().find(|action| action.effect == WindowsActionEffect::ShowSettings);
        let Some(settings) = &self.plan.settings else {
            if let Some(action) = presents {
                self.fail("WINDOWS", format!("the action `{}` shows the settings, and the plan has no frame for them", action.placed.action.0));
            }
            return;
        };
        if presents.is_none() {
            self.fail("WINDOWS", "the plan has a frame for settings, and no action shows it".to_owned());
        }
        let rows: Vec<_> = settings.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter()).collect();
        let pages = self.definition.settings.pages.iter().filter(|page| is_offered(page.offered_on));
        let groups = pages.flat_map(|page| page.groups).filter(|group| is_offered(group.offered_on));
        let on_pages: Vec<_> = groups.flat_map(|group| group.settings).filter(|setting| is_offered(setting.offered_on)).collect();
        for setting in &on_pages {
            let its_rows: Vec<_> = rows.iter().filter(|row| row.setting == setting.id).collect();
            let [row] = its_rows[..] else {
                self.fail("WINDOWS", format!("the setting `{}` is on a page and has {} rows", setting.id.0, its_rows.len()));
                continue;
            };
            let fits = match (&row.control, setting.value) {
                (WindowsSettingControl::ToggleSwitch, SettingType::Flag)
                | (WindowsSettingControl::NumberBox, SettingType::Number { .. })
                | (WindowsSettingControl::TextBox, SettingType::Text)
                | (WindowsSettingControl::FolderButton { .. }, SettingType::Directory) => true,
                (WindowsSettingControl::ComboBox { choices }, SettingType::Choice(declared)) => {
                    let offered = declared.iter().filter(|choice| is_offered(choice.offered_on)).map(|choice| choice.id);
                    offered.eq(choices.iter().map(|choice| choice.choice))
                }
                _ => false,
            };
            if !fits {
                self.fail("WINDOWS", format!("the setting `{}` cannot be set to all that it can be with {:?}", setting.id.0, row.control));
            }
        }
        for row in rows.iter().filter(|row| !on_pages.iter().any(|setting| setting.id == row.setting)) {
            self.fail("WINDOWS", format!("the frame for settings has a row for `{}`, which is on no page that is offered on Windows", row.setting.0));
        }
    }

    /// 0071 section 4. Without its number a character that cannot be seen is not told from another, and without the parts nothing is said at all.
    fn windows_a_spelled_name_says_what_is_hidden(&mut self) {
        let WindowsSpelledNamePlan { spoken, one_space: _, several_spaces, one_character, several_characters, because: _ } = &self.plan.spelled_name;
        let must_have: [(&PlanLabel, &[&str]); 4] = [(spoken, &["{parts}"]), (several_spaces, &["{count}"]), (one_character, &["{number}"]), (several_characters, &["{count}", "{number}"])];
        for (label, arguments) in must_have {
            let says = render_label(label, self.definition.phrases);
            for argument in arguments.iter().filter(|argument| !says.contains(**argument)) {
                self.fail("WINDOWS", format!("“{says}”, of what is hidden in a name, does not have {argument} in it, so nobody learns what it is"));
            }
        }
    }

    /// A control without a name is one that a screen reader is silent about.
    fn windows_nothing_is_without_words(&mut self) {
        let (labels, messages) = everything_said(self.plan);
        let wordless = labels.into_iter().filter(|label| render_label(label, self.definition.phrases).is_empty()).count()
            + messages.into_iter().filter(|message| render_message(message, self.definition.messages).is_empty()).count();
        if wordless > 0 {
            self.fail("WINDOWS", format!("{wordless} labels or messages of the plan say nothing"));
        }
    }
}

const fn kind_of(placement: &WindowsPlacement) -> Option<&'static str> {
    match placement {
        WindowsPlacement::CommandBarPrimary { .. } => Some("primary command"),
        WindowsPlacement::CommandBarSecondary => Some("secondary command"),
        WindowsPlacement::CommandBarMenu => Some("in a menu of the command bar"),
        WindowsPlacement::ContextFlyoutPrimary => Some("in the flyout's icon row"),
        WindowsPlacement::ContextFlyoutSecondary => Some("in the flyout's list"),
        WindowsPlacement::AcceleratorOnly => None,
    }
}

/// The items of a classic menu, and those of each menu in it.
fn menus_in_classic(items: &[WindowsClassicMenuItem]) -> Vec<&[WindowsClassicMenuItem]> {
    let nested = items.iter().flat_map(|item| if let WindowsClassicMenuItem::Submenu { items, .. } = item { menus_in_classic(items) } else { Vec::new() });
    std::iter::once(items).chain(nested).collect()
}

fn in_classic_menus(scene: &WindowsScenePlan) -> Vec<(ActionId, Option<WindowsAccessKey>)> {
    let items = scene.frame.classic_menu_bar.iter().flat_map(|menu| menus_in_classic(&menu.items)).flatten();
    items
        .filter_map(|item| match item {
            WindowsClassicMenuItem::Action { action, access_key } => Some((*action, *access_key)),
            WindowsClassicMenuItem::Catalog { .. } | WindowsClassicMenuItem::Submenu { .. } | WindowsClassicMenuItem::Separator => None,
        })
        .collect()
}

fn params_of(step: &WindowsGatheringStep) -> Vec<ParamId> {
    match step {
        WindowsGatheringStep::FileDialog(dialog) => vec![dialog.param],
        WindowsGatheringStep::Form(form) => form.rows.iter().map(|row| row.param).collect(),
    }
}
