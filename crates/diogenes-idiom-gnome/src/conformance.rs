//! What holds for every GNOME plan, whoever's app it is and whatever the rules and
//! overrides were (0001 D3.6; 0002 D10.4).

use std::fmt;

use diogenes_plan::gnome::{
    GnomeActionEffect, GnomeActionGroup, GnomeCatalogAction, GnomeColumnViewPlan, GnomeMenuPlan, GnomeAlertAnswer, GnomeAlertDialogPlan, GnomeBeforeConsequence, GnomeCommand, GnomeFormRow, GnomeGatheringStep, GnomeGoAheadPlan, GnomeGoAheadWords,
    GnomeHeaderControl, GnomeJobAnswer, GnomeJobEndingWords, GnomeJobQuestionLeft, GnomeJobQueuedWords, GnomeJobQuestionsPlan, GnomeJobRowPlan, GnomeJobSurface, GnomeKeepBothPlan, GnomePartRealisation, GnomePlan, GnomeRefusalsPlan, GnomeResponseAppearance, GnomeSettingControl, GnomeShortcutsSection, GnomeWindowTitle, GnomeSpelledNamePlan,
};
use diogenes_plan::{PlanLabel, PlanMessage, job_line_faults, render_label, render_message, setting_default_faults};
use diogenes_ui_hints::ColumnStanding;
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, ActionRelevance, AppDefinition, EmptyListCase, OperationDeclaration, OperationJobDoubts, OperationRuns, OperationScripting, ParamBinding,
    ParamDefault, ParamId, PartId, SceneDeclaration, Platform, SettingType, SortDirection, ColumnSort,
};

use crate::resolve::{is_offered, outlives_windows};
use crate::undeclared::{everything_said, sentences_of};
use crate::wording::{commands_in, menus_of, seen_together, submenus_of};

/// Something every plan has to satisfy and this one does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeConformanceFailure {
    /// Which property: "C2", as `docs/decisions/0002-abstraction-vocabulary.md`
    /// D10.4 counts them, or "GNOME" for what only a GNOME plan can get wrong.
    pub property: &'static str,
    /// What is wrong with what.
    pub problem: String,
}

impl fmt::Display for GnomeConformanceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.property, self.problem)
    }
}

/// Everything about `plan` that no GNOME plan of `definition` may have. Empty when
/// all is well.
///
/// C5, that every override applied and changed something, is not here: it is what
/// `resolve_gnome`'s diagnostics say. C6 and half of C7 are about the definition;
/// they are here because what they protect against is an action that no plan can
/// offer.
pub fn gnome_conformance(plan: &GnomePlan, definition: &AppDefinition) -> Vec<GnomeConformanceFailure> {
    let mut check = Check { plan, definition, failures: Vec::new() };
    check.c1_everything_named_is_offered();
    check.c2_every_action_can_be_reached_by_keyboard();
    check.c3_the_header_bar_is_never_the_only_way();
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
    check.c18_columns_are_sorted_and_chosen_by_keys();
    check.c19_what_is_kept_of_columns_can_be_put_back();
    check.c20_every_circumstance_of_a_job_is_told_or_not_for_a_reason();
    check.c20_a_list_without_rows_says_why_or_why_not();
    check.gnome_no_name_and_no_key_is_given_twice();
    check.gnome_the_primary_menu_is_no_longer_than_twelve();
    check.gnome_every_end_of_a_job_is_told();
    check.gnome_every_setting_on_a_page_has_a_row();
    check.gnome_what_a_window_remembers_has_a_name_of_its_own();
    check.gnome_nothing_is_without_words();
    check.gnome_a_spelled_name_says_what_is_hidden();
    check.gnome_what_a_search_found_says_where_it_is();
    check.failures
}

/// A question of a running job.
#[derive(Debug)]
struct JobQuestion<'a> {
    whose: &'static str,
    dialog: &'a GnomeAlertDialogPlan,
    left: GnomeJobQuestionLeft,
    /// Every answer that it must take.
    answers: &'static [GnomeJobAnswer],
}

#[derive(Debug)]
struct Check<'a> {
    plan: &'a GnomePlan,
    definition: &'a AppDefinition,
    failures: Vec<GnomeConformanceFailure>,
}

impl<'a> Check<'a> {
    fn fail(&mut self, property: &'static str, problem: String) {
        self.failures.push(GnomeConformanceFailure { property, problem });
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

    /// Every action any node names.
    fn named_actions(&self) -> Vec<ActionId> {
        let plan = self.plan;
        let mut named: Vec<ActionId> = plan.actions.iter().map(|action| action.name.id).collect();
        named.extend(plan.gathering.iter().map(|gathering| gathering.action));
        named.extend(plan.consequences.iter().map(|consequence| consequence.action));
        let in_menus = menus_of(plan).into_iter().flat_map(commands_in);
        let in_shortcuts = plan.shortcuts_dialog.sections.iter().flat_map(GnomeShortcutsSection::commands);
        named.extend(in_menus.chain(in_shortcuts).filter_map(|command| match command {
            GnomeCommand::Action(name) => Some(name.id),
            GnomeCommand::Catalog(_) => None,
        }));
        named.extend(self.header_actions());
        for part in plan.windows.iter().flat_map(|window| window.parts.iter()) {
            match &part.realised_as {
                GnomePartRealisation::ColumnView(view) => named.push(view.activation),
                GnomePartRealisation::StatusPage(page) => named.extend(page.button.as_ref().map(|button| button.action.id)),
                GnomePartRealisation::Unreadable(page) => {
                    named.extend(page.button.iter().chain(&page.way_past).map(|button| button.action.id));
                }
                GnomePartRealisation::Banner(banner) => named.extend(banner.button.map(|name| name.id)),
                _ => {}
            }
        }
        named
    }

    fn header_actions(&self) -> Vec<ActionId> {
        let items = self.plan.windows.iter().flat_map(|window| window.header_bar.start.iter().chain(window.header_bar.end.iter()));
        items
            .filter_map(|item| match item.control {
                GnomeHeaderControl::ActionButton(name) | GnomeHeaderControl::SearchToggle { action: name, .. } => Some(name.id),
                GnomeHeaderControl::PrimaryMenuButton | GnomeHeaderControl::JobsButton => None,
            })
            .collect()
    }

    fn is_in_a_menu(&self, action: ActionId) -> bool {
        menus_of(self.plan).into_iter().flat_map(commands_in).any(|command| matches!(command, GnomeCommand::Action(name) if name.id == action))
    }

    fn c1_everything_named_is_offered(&mut self) {
        for action in self.named_actions() {
            if !self.offered_actions().any(|declared| declared.id == action) {
                self.fail("C1", format!("the plan names the action `{}`, which is not offered on GNOME", action.0));
            }
        }
        let offered = self.offered_parts();
        for part in self.planned_parts() {
            if !offered.contains(&part) {
                self.fail("C1", format!("the plan has the part `{}`, which no scene offered on GNOME has", part.0));
            }
        }
        let scenes: Vec<_> = self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())).map(SceneDeclaration::id).collect();
        for scene in self.plan.windows.iter().map(|window| window.scene).chain([self.plan.empty_start.window]) {
            if !scenes.contains(&scene) {
                self.fail("C1", format!("the plan has a window for the scene `{}`, which is not offered on GNOME", scene.0));
            }
        }
        let operations: Vec<_> = self.offered_operations().map(|operation| operation.id).collect();
        let named = self.plan.jobs.iter().map(|job| job.operation).chain(self.plan.automation.methods.iter().map(|method| method.operation));
        for operation in named {
            if !operations.contains(&operation) {
                self.fail("C1", format!("the plan names the operation `{}`, which is not offered on GNOME", operation.0));
            }
        }
        for question in self.plan.questions.iter().map(|question| question.question) {
            if !self.definition.questions.iter().any(|declared| declared.id == question && is_offered(declared.offered_on)) {
                self.fail("C1", format!("the plan puts the question `{}`, which is not offered on GNOME", question.0));
            }
        }
    }

    /// GNOME has no surface that lists everything. What stands in for one is the
    /// menus (F10, Shift+F10), the keys in the shortcuts dialog, and Return on an
    /// item of a list. What is only a way past has its button, on a page where there is
    /// little else to move to (0024 item 3).
    fn c2_every_action_can_be_reached_by_keyboard(&mut self) {
        for action in self.plan.actions.iter() {
            let id = action.name.id;
            let has_a_known_key = !action.accelerators.is_empty()
                && self.plan.shortcuts_dialog.sections.iter().any(|section| section.commands().any(|command| command == GnomeCommand::Action(action.name)));
            let opens_an_item = self
                .plan
                .windows
                .iter()
                .flat_map(|window| window.parts.iter())
                .any(|part| matches!(&part.realised_as, GnomePartRealisation::ColumnView(view) if view.activation == id));
            let parts = self.plan.windows.iter().flat_map(|window| window.parts.iter());
            let mut ways_past = parts.filter_map(|part| match &part.realised_as {
                GnomePartRealisation::Unreadable(page) => page.way_past.as_ref(),
                _ => None,
            });
            let has_its_button = self.definition.is_only_a_way_past(id) && ways_past.any(|button| button.action.id == id);
            if !self.is_in_a_menu(id) && !has_a_known_key && !opens_an_item && !has_its_button {
                self.fail("C2", format!("the action `{}` is in no menu, has no keys, and is not what opening an item does", id.0));
            }
        }
        for declared in self.offered_actions() {
            if !self.plan.actions.iter().any(|action| action.name.id == declared.id) {
                self.fail("C2", format!("the action `{}` is offered on GNOME and is not in the plan", declared.id.0));
            }
        }
    }

    fn c3_the_header_bar_is_never_the_only_way(&mut self) {
        for action in self.header_actions() {
            if !self.is_in_a_menu(action) {
                self.fail("C3", format!("the action `{}` is in a header bar and in no menu", action.0));
            }
        }
    }

    fn c4_nothing_destructive_is_a_default(&mut self) {
        for (whose, dialog) in self.alerts() {
            for response in dialog.responses.iter().filter(|response| response.is_default) {
                let costs_much = response.appearance == GnomeResponseAppearance::Destructive || response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::GoAhead);
                if costs_much {
                    self.fail("C4", format!("Return chooses something destructive in the dialog for `{whose}`"));
                }
            }
        }
    }

    fn alerts(&self) -> Vec<(&'static str, &'a GnomeAlertDialogPlan)> {
        let questions = self.plan.questions.iter().map(|question| (question.question.0, &question.dialog));
        let consequences = self.plan.consequences.iter().filter_map(|consequence| match &consequence.before {
            GnomeBeforeConsequence::Ask(dialog) => Some((consequence.action.0, dialog)),
            GnomeBeforeConsequence::ProceedWithoutAsking => None,
        });
        let quitting = self.plan.quit_with_jobs.iter().map(|asks| ("quitting", &asks.dialog));
        questions.chain(consequences).chain(quitting).chain(self.job_questions().map(|asks| (asks.whose, asks.dialog))).collect()
    }

    fn job_questions(&self) -> impl Iterator<Item = JobQuestion<'a>> + use<'a> {
        let GnomeJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead, window_asked_to_close: _ } = &self.plan.job_questions;
        [
            JobQuestion {
                whose: "a name that is taken",
                dialog: &name_taken.dialog,
                left: name_taken.left,
                // Keeping both is no button of its own: `GnomeKeepBothPlan` makes one of Replace.
                answers: &[GnomeJobAnswer::StopJob, GnomeJobAnswer::Skip, GnomeJobAnswer::Replace],
            },
            JobQuestion {
                whose: "a name that a folder has",
                dialog: &name_taken_by_a_folder.dialog,
                left: name_taken.left,
                answers: &[GnomeJobAnswer::StopJob, GnomeJobAnswer::Skip, GnomeJobAnswer::KeepBoth],
            },
            JobQuestion {
                whose: "a password",
                dialog: &password.dialog,
                left: password.left,
                answers: &[GnomeJobAnswer::KeepLocked, GnomeJobAnswer::Unlock],
            },
            JobQuestion {
                whose: "an entry that failed",
                dialog: &entry_failed.dialog,
                left: entry_failed.left,
                answers: &[GnomeJobAnswer::Skip, GnomeJobAnswer::TryAgain],
            },
            JobQuestion {
                whose: "going ahead",
                dialog: &go_ahead.dialog,
                left: go_ahead.left,
                answers: &[GnomeJobAnswer::StopJob, GnomeJobAnswer::GoAhead],
            },
        ]
        .into_iter()
    }

    fn says(&self, label: &PlanLabel) -> String {
        render_label(label, self.definition.phrases)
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
            self.fail("C6", format!("the action `{}` is offered on GNOME and relevant nowhere there", action.id.0));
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
        for operation in self.offered_operations() {
            let is_planned = self.plan.automation.methods.iter().any(|method| method.operation == operation.id && !method.member.is_empty());
            match operation.scripting {
                OperationScripting::Scripted { .. } if !is_planned => {
                    self.fail("C9", format!("the operation `{}` is scripted, and no D-Bus method performs it", operation.id.0));
                }
                OperationScripting::NotScripted { reason: "" } => {
                    self.fail("C9", format!("the operation `{}` is not scripted and does not say why", operation.id.0));
                }
                OperationScripting::NotScripted { .. } if is_planned => {
                    self.fail("C9", format!("the operation `{}` is not scripted, and a D-Bus method performs it", operation.id.0));
                }
                _ => {}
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

    /// 0025 item 1. `app.` actions are the application's own, reached from its menu in
    /// the shell and over the bus, with no window and so with no document.
    fn c14_what_waits_for_a_document_is_where_there_is_one(&mut self) {
        for action in self.offered_actions().filter(|action| self.definition.waits_for_a_document(action)) {
            if self.plan.actions.iter().any(|planned| planned.name.id == action.id && planned.name.group == GnomeActionGroup::App) {
                self.fail(
                    "C14",
                    format!("the action `{}` waits for a document, and is in the group `app.`, which has none: list it in a scene", action.id.0),
                );
            }
        }
    }

    /// 0027 items 3 and 5: nobody is left with a process that they cannot see, and none ends
    /// with a job undone without a question.
    fn c15_a_job_that_serves_the_person_always_has_a_visible_place(&mut self) {
        for operation in self.offered_operations().filter(|operation| outlives_windows(operation)) {
            let Some(job) = self.plan.jobs.iter().find(|job| job.operation == operation.id) else { continue };
            // A notification alone may be gone before anybody looks for it.
            if !job.without_window.iter().any(|surface| matches!(surface, GnomeJobSurface::JobsWindow { .. })) {
                self.fail("C15", format!("the job of `{}` outlives the windows, and nothing is sure to show it then: give it a window", operation.id.0));
            }
        }
        for action in self.plan.actions.iter().filter(|action| action.effect == GnomeActionEffect::QuitApplication) {
            if self.plan.quit_with_jobs.is_none() {
                self.fail("C15", format!("the action `{}` ends the process, and the plan does not say what is asked if a job is running", action.name.id.0));
            }
        }
    }

    /// 0048 section 3: the store is told what a setting is, and for one that is missing here the program would not start.
    fn c17_every_setting_has_one_default(&mut self) {
        for fault in setting_default_faults(&self.plan.setting_defaults, self.definition, Platform::Gnome) {
            self.fail("C17", fault.to_string());
        }
    }

    /// 0030 item 4. Its type has one button, whose answer nobody hears. That it does not look like a question, that it says what was
    /// not done and why, and that one cause has one name, is for the words.
    fn c16_a_refusal_is_told_and_asks_nothing(&mut self) {
        let GnomeRefusalsPlan { one, same_operation, settings_not_saved, setting_not_written, no_storage, other, line, lines, more, mistake, not_in_a_folder, no_such_destination, close, because: _ } = &self.plan.refusals;
        let says = |label: &PlanLabel| render_label(label, self.definition.phrases);
        let tells = |message: &PlanMessage| render_message(message, self.definition.messages);
        let texts = [
            ("its heading for one thing", says(one), &["{act}", "{worked_on}"][..]),
            ("its heading for one operation", says(same_operation), &["{act}"]),
            ("its heading for settings that were not saved", says(settings_not_saved), &[]),
            ("its heading for anything else", says(other), &[]),
            ("its line for each thing", says(line), &["{name}", "{message}"]),
            ("its line for the rest", tells(more), &["{count}"]),
            ("what it says of a mistake", tells(mistake), &[]),
            ("what it says of a file that is in no folder here", tells(not_in_a_folder), &[]),
            ("what it says of a chosen folder that is none here", tells(no_such_destination), &["{folder}"]),
            ("why it says that a setting was not saved", tells(setting_not_written), &[]),
            ("why it says that no setting can be changed, if the app is incomplete", tells(&no_storage.app_is_incomplete), &[]),
            ("why it says that no setting can be changed, if what stores them did not begin", tells(&no_storage.not_begun), &[]),
            ("why it says that no setting can be changed, if their folder is closed", tells(&no_storage.folder_is_closed), &["{folder}"]),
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

    /// The lists of the plan, each with the menu of its window.
    fn lists(&self) -> impl Iterator<Item = (&'a GnomeColumnViewPlan, Option<&'a GnomeMenuPlan>)> + use<'a> {
        self.plan.windows.iter().flat_map(|window| {
            window.parts.iter().filter_map(|part| match &part.realised_as {
                GnomePartRealisation::ColumnView(view) => Some((view, window.primary_menu.as_ref())),
                _ => None,
            })
        })
    }

    /// 0056 section 5, 1: a click on a column's title sorts, and its menu chooses columns, and no key reaches either. So there is a
    /// command for each in the menu that F10 opens.
    fn c18_columns_are_sorted_and_chosen_by_keys(&mut self) {
        for (view, menu) in self.lists() {
            let list = view.collection;
            let Some(collection) = self.definition.collections.iter().find(|collection| collection.id == list) else { continue };
            let in_the_menu = |action| menu.is_some_and(|menu| commands_in(menu).contains(&GnomeCommand::Catalog(action)));
            let there: Vec<_> = collection.columns.iter().filter(|column| is_offered(column.offered_on)).collect();

            let sortable: Vec<_> = there.iter().filter(|column| column.sort != ColumnSort::NotSortable).collect();
            for column in &sortable {
                if !in_the_menu(GnomeCatalogAction::SortBy(list, column.id)) {
                    self.fail("C18", format!("no key sorts the list of `{}` by its column `{}`: no menu has a command for that", list.0, column.id.0));
                }
            }
            for direction in [SortDirection::Ascending, SortDirection::Descending] {
                if !sortable.is_empty() && !in_the_menu(GnomeCatalogAction::SortDirection(list, direction)) {
                    self.fail("C18", format!("no key puts the list of `{}` into the order {direction:?}: no menu has a command for that", list.0));
                }
            }
            let can_choose = view.chooser.is_some() && in_the_menu(GnomeCatalogAction::ChooseColumns(list));
            if there.iter().any(|column| column.standing != ColumnStanding::Identifying) && !can_choose {
                self.fail("C18", format!("no key shows or hides a column of the list of `{}`: there is no dialog for it, or no menu leads there", list.0));
            }
        }
        for action in self.plan.catalog_actions.iter().map(|action| action.action) {
            let GnomeCatalogAction::SortBy(list, column) = action else { continue };
            if !self.lists().any(|(view, _)| view.collection == list && view.columns.iter().any(|planned| planned.column == column)) {
                self.fail("C18", format!("a command sorts the list of `{}` by the column `{}`, which no list of the plan has", list.0, column.0));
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

    /// 0056 section 5, 2: the button is in the dialog, so the dialog has to be in reach.
    fn c19_what_is_kept_of_columns_can_be_put_back(&mut self) {
        for (view, menu) in self.lists() {
            let Some(memory) = &view.column_memory else { continue };
            let leads_there = menu.is_some_and(|menu| commands_in(menu).contains(&GnomeCommand::Catalog(GnomeCatalogAction::ChooseColumns(view.collection))));
            if view.chooser.is_none() || !leads_there {
                self.fail("C19", format!("the columns of the list of `{}` are remembered as `{}`, and no key puts them back", view.collection.0, memory.remembered_as));
            }
        }
    }

    /// "Between three and twelve items" (<https://developer.gnome.org/hig/patterns/controls/menus.html>). Whoever adds the thirteenth
    /// moves the commands about the document into a menu of their own (0056).
    fn gnome_the_primary_menu_is_no_longer_than_twelve(&mut self) {
        for window in self.plan.windows.iter() {
            let entries = window.primary_menu.iter().flat_map(|menu| menu.sections.iter()).map(|section| section.items.len()).sum::<usize>();
            if entries > 12 {
                self.fail("GNOME", format!("the primary menu of the window `{}` has {entries} items, and twelve are allowed", window.scene.0));
            }
        }
    }

    /// 0034 item 6: a job that waits says why.
    fn c12_every_wait_has_a_reason(&mut self) {
        let GnomeJobQueuedWords { at_once, same_device, unfinished } = &self.plan.job_presentation.row.queued;
        for (waits_for, label) in [("others at work", at_once), ("others on its disk", same_device), ("others that stand still", unfinished)] {
            if self.says(label).is_empty() {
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
                if !planned.dialog.responses.iter().any(|response| response.answer == GnomeAlertAnswer::Choose(choice.id)) {
                    self.fail("C12", format!("the choice `{}` of the question `{}` has no button", choice.id.0, question.id.0));
                }
            }
        }
        for JobQuestion { whose, dialog, answers, .. } in self.job_questions() {
            for answer in answers {
                if !dialog.responses.iter().any(|response| response.answer == GnomeAlertAnswer::AnswerJob(*answer)) {
                    self.fail("C12", format!("a running job asks about {whose}, and no button answers {answer:?}"));
                }
            }
        }
        for asks in self.job_questions() {
            self.c12_escape_is_what_the_dialog_says(&asks);
        }
        self.c12_both_can_be_kept();
        self.c12_a_doubt_is_put_in_numbers();
        let set_aside: Vec<&GnomeAlertDialogPlan> = self.job_questions().filter(|asks| asks.left == GnomeJobQuestionLeft::SetsAside).map(|asks| asks.dialog).collect();
        for (whose, dialog) in self.alerts() {
            let wanted = if set_aside.iter().any(|other| std::ptr::eq(*other, dialog)) { 0 } else { 1 };
            let closing = dialog.responses.iter().filter(|response| response.is_close).count();
            let default = dialog.responses.iter().filter(|response| response.is_default).count();
            if closing != wanted || default > 1 {
                self.fail("C12", format!("in the dialog for `{whose}`, Escape chooses {closing} buttons and Return {default}"));
            }
        }
    }

    /// 0028 items 1 and 9: Escape presses the button called "Cancel" if there is one, and else leaves the
    /// question, or goes on without a password. It never decides about a file.
    fn c12_escape_is_what_the_dialog_says(&mut self, &JobQuestion { whose, dialog, left, .. }: &JobQuestion<'_>) {
        const CANCEL: &str = "Cancel";
        for response in dialog.responses.iter() {
            let says = self.says(&response.label);
            if response.is_close {
                match response.answer {
                    GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::StopJob) if says != CANCEL => {
                        self.fail("C12", format!("Escape stops the job that asks about {whose}, by a button that says “{says}” and not “{CANCEL}”"));
                    }
                    GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::StopJob | GnomeJobAnswer::KeepLocked) => {}
                    other => self.fail("C12", format!("Escape answers {other:?} to a job that asks about {whose}, and may only stop it or go on without a password")),
                }
            } else if says == CANCEL {
                self.fail("C12", format!("a job asks about {whose} with a button “{CANCEL}”, which Escape does not press"));
            }
        }
        if left == GnomeJobQuestionLeft::SetsAside && self.says(&self.plan.job_presentation.row.answer).is_empty() {
            self.fail("C12", format!("Escape leaves the question about {whose}, and no button in the job's row brings it back"));
        }
    }

    /// 0051 sections 1 and 3: what is asked is the same whatever asks, and only the button that goes on is the operation's.
    fn c12_what_goes_on_is_called_by_its_operation(&mut self) {
        let responses = &self.plan.job_questions.go_ahead.dialog.responses;
        let on_the_button = responses.iter().filter(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::GoAhead)).map(|response| render_label(&response.label, self.definition.phrases));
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
            let key = go_on.and_then(|go_on| go_on.access_key);
            if key.is_some() && responses.iter().any(|response| response.label.access_key == key) {
                self.fail("GNOME", format!("the button that goes on with `{}` has the access key of the button beside it", operation.id.0));
            }
        }
    }

    /// 0036 section 4: whoever is asked whether to go ahead decides by two numbers and by what they are of. A row that says
    /// that folders are made says how many.
    fn c12_a_doubt_is_put_in_numbers(&mut self) {
        let GnomeGoAheadPlan { dialog, about, body_of_one, left, so_far, lacks_bytes, lacks_files, because: _ } = &self.plan.job_questions.go_ahead;
        let words = |words: &GnomeGoAheadWords| (render_label(&words.heading, self.definition.phrases), render_message(&words.body, self.definition.messages));
        let of_all = (render_label(&dialog.heading, self.definition.phrases), dialog.body.as_ref().map(|body| render_message(body, self.definition.messages)).unwrap_or_default());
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
        if *left == GnomeJobQuestionLeft::SetsAside {
            self.fail("C12", "Escape leaves the question whether to go ahead, and nothing of the job goes on meanwhile".to_owned());
        }

        let GnomeJobRowPlan { making_folders, making_folders_of_an_unknown_total, .. } = &self.plan.job_presentation.row;
        for (label, arguments) in [(making_folders, &["{done}", "{total}"][..]), (making_folders_of_an_unknown_total, &["{done}"])] {
            let says = render_label(label, self.definition.phrases);
            for argument in arguments.iter().filter(|argument| !says.contains(**argument)) {
                self.fail("C12", format!("the row of a job that makes folders does not say `{argument}`"));
            }
        }
    }

    /// 0028 item 5: with a way to it that says what it is, and with the focus where a key costs little.
    fn c12_both_can_be_kept(&mut self) {
        let asks = &self.plan.job_questions.name_taken;
        let GnomeKeepBothPlan { expander, name, placeholder, response } = &asks.keep_both;
        if [expander, name, placeholder, response].into_iter().any(|label| self.says(label).is_empty()) {
            self.fail("C12", "a running job asks about a name that is taken, and what keeps both says nothing".to_owned());
        }
        let of_a_folder = &self.plan.job_questions.name_taken_by_a_folder;
        if self.says(&of_a_folder.expander).is_empty() {
            self.fail("C12", "a running job asks about a name that a folder has, and what leads to another name says nothing".to_owned());
        }
        // 0008 amendment 60: it would not do what it says.
        if of_a_folder.dialog.responses.iter().any(|response| response.answer == GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace)) {
            self.fail("C12", "a running job offers to replace a folder, and never does".to_owned());
        }
        for dialog in [&asks.dialog, &of_a_folder.dialog] {
            let says = dialog.body.as_ref().map(|body| render_message(body, self.definition.messages)).unwrap_or_default();
            if !says.contains("{destination}") {
                self.fail("C12", format!("a running job asks about a name that is taken, and “{says}” does not say in which folder"));
            }
        }
        let about = self.says(&asks.about);
        for argument in ["{activity}", "{worked_on}"].into_iter().filter(|argument| !about.contains(*argument)) {
            self.fail("C12", format!("a running job asks about a name that is taken, and “{about}” does not have {argument}, so nobody knows whose question it is"));
        }
        let is_there = [&asks.dialog, &of_a_folder.dialog].into_iter().all(|dialog| dialog.responses.iter().any(|other| other.answer == GnomeAlertAnswer::AnswerJob(asks.focus)));
        if !is_there || matches!(asks.focus, GnomeJobAnswer::StopJob | GnomeJobAnswer::Replace) {
            self.fail("C12", format!("the question about a name that is taken has its focus on {:?}, which has no button or costs something", asks.focus));
        }
    }

    /// 0033 sections 4 and 5.
    fn gnome_every_end_of_a_job_is_told(&mut self) {
        let presentation = &self.plan.job_presentation;
        let tells = |message: &PlanMessage| render_message(message, self.definition.messages);
        let mut counted = sentences_of(&presentation.ended).map(|(what, one, many)| (what, tells(one), tells(many))).to_vec();
        counted.push(("are not named in the report", tells(&presentation.report.not_named_one), tells(&presentation.report.not_named_many)));
        for (what, one, many) in counted {
            if one.contains("{count}") || !many.contains("{count}") {
                self.fail("GNOME", format!("of things that {what} the plan says “{one}” of one and “{many}” of several, and only the second is to say how many"));
            }
        }
        // Of these nobody knows how many there are, and of the second not even whether there is one (0070 section 3).
        let (some, perhaps) = (tells(&presentation.ended.in_place_some), tells(&presentation.ended.in_place_perhaps));
        if some == perhaps || [&some, &perhaps].into_iter().any(|text| text.is_empty() || text.contains("{count}")) {
            self.fail("GNOME", format!("the plan says “{some}” of some things that were finished before the job stopped and “{perhaps}” if there may be some, and they are to be told apart and to give no number"));
        }
        for (what, text, argument) in [
            ("where a thing is now that has another name", tells(&presentation.report.now_called), "{name}"),
            ("which archive a report is about", self.says(&presentation.report.subtitle), "{worked_on}"),
            ("of which archive a toast tells", self.says(&presentation.toast.completed), "{worked_on}"),
        ] {
            if !text.contains(argument) {
                self.fail("GNOME", format!("the plan does not say {what}: “{text}” has no {argument}"));
            }
        }
        for window in self.plan.windows.iter() {
            if let GnomeWindowTitle::OverTheDocument { subtitle, .. } = &window.header_bar.title
                && !self.says(subtitle).contains("{document}")
            {
                self.fail("GNOME", format!("the dialog of the scene `{}` does not say which document it is about: “{}” has no {{document}}", window.scene.0, self.says(subtitle)));
            }
        }
        // 0057: the shell cuts the title of a notification at its end, and of a plain success there is nothing below it.
        let while_it_runs = self.says(&presentation.one);
        let begins = |text: &str| text.split_once("{worked_on}").map(|(before, _)| before.to_owned());
        let GnomeJobEndingWords { completed, cancelled, failed, .. } = &presentation.ended;
        for (ended, title) in [("is done", completed), ("was cancelled", cancelled), ("failed", failed)] {
            let title = self.says(title);
            match begins(&title) {
                None => self.fail("GNOME", format!("the title of a job that {ended} does not say which one: “{title}” has no {{worked_on}}")),
                Some(before) if Some(&before) == begins(&while_it_runs).as_ref() => {
                    self.fail("GNOME", format!("the title of a job that {ended} begins like that of one that runs, “{before}…”: a long name would hide the difference"));
                }
                Some(_) => {}
            }
        }
    }

    /// 0025 item 4.4: what a window remembers of itself is no setting, and is in one schema with them.
    fn gnome_what_a_window_remembers_has_a_name_of_its_own(&mut self) {
        let mut names: Vec<(&str, PartId)> = Vec::new();
        for part in self.plan.windows.iter().flat_map(|window| window.parts.iter()) {
            let (what, remembered_as) = match &part.realised_as {
                GnomePartRealisation::UtilityPane { remembered_as, .. } => ("whether the pane is there", remembered_as),
                GnomePartRealisation::ColumnView(GnomeColumnViewPlan { column_memory: Some(memory), .. }) => ("which columns the list has", &memory.remembered_as),
                _ => continue,
            };
            if let Some((name, other)) = names.iter().find(|(name, other)| name == remembered_as && *other != part.part) {
                self.fail("GNOME", format!("the parts `{}` and `{}` are both remembered as `{name}`", other.0, part.part.0));
            }
            names.push((remembered_as, part.part));
            if self.definition.settings.offered_on(Platform::Gnome).any(|setting| setting.id.0 == *remembered_as) || &**remembered_as == diogenes_plan::PlanDigest::GSETTINGS_KEY {
                self.fail("GNOME", format!("of the part `{}` it is remembered {what} as `{remembered_as}`, which is the name of something else that is stored", part.part.0));
            }
        }
    }

    /// 0002 D6.2: a page shows every setting that is on it. One without a page is for scripts, and is in the schema.
    fn gnome_every_setting_on_a_page_has_a_row(&mut self) {
        let presents = self.plan.actions.iter().find(|action| action.effect == GnomeActionEffect::PresentPreferencesDialog);
        let Some(settings) = &self.plan.settings else {
            if let Some(action) = presents {
                self.fail("GNOME", format!("the action `{}` presents the settings, and the plan has no dialog for them", action.name.id.0));
            }
            return;
        };
        if presents.is_none() {
            self.fail("GNOME", "the plan has a dialog for settings, and no action presents it".to_owned());
        }
        let rows: Vec<_> = settings.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter()).collect();
        let pages = self.definition.settings.pages.iter().filter(|page| is_offered(page.offered_on));
        let groups = pages.flat_map(|page| page.groups).filter(|group| is_offered(group.offered_on));
        let on_pages: Vec<_> = groups.flat_map(|group| group.settings).filter(|setting| is_offered(setting.offered_on)).collect();
        for setting in &on_pages {
            let its_rows: Vec<_> = rows.iter().filter(|row| row.setting == setting.id).collect();
            let [row] = its_rows[..] else {
                self.fail("GNOME", format!("the setting `{}` is on a page and has {} rows", setting.id.0, its_rows.len()));
                continue;
            };
            let fits = match (&row.control, setting.value) {
                (GnomeSettingControl::SwitchRow, SettingType::Flag)
                | (GnomeSettingControl::SpinRow, SettingType::Number { .. })
                | (GnomeSettingControl::EntryRow, SettingType::Text)
                | (GnomeSettingControl::FolderRow { .. }, SettingType::Directory) => true,
                (GnomeSettingControl::ComboRow { choices }, SettingType::Choice(declared)) => {
                    let offered = declared.iter().filter(|choice| is_offered(choice.offered_on)).map(|choice| choice.id);
                    offered.eq(choices.iter().map(|choice| choice.choice))
                }
                _ => false,
            };
            if !fits {
                self.fail("GNOME", format!("the setting `{}` cannot be set to all that it can be with {:?}", setting.id.0, row.control));
            }
        }
        for row in rows.iter().filter(|row| !on_pages.iter().any(|setting| setting.id == row.setting)) {
            self.fail("GNOME", format!("the dialog for settings has a row for `{}`, which is on no page that is offered on GNOME", row.setting.0));
        }
    }

    /// 0071 section 4. Without its number a character that cannot be seen is not told from another, and without the parts nothing is said at all.
    fn gnome_a_spelled_name_says_what_is_hidden(&mut self) {
        let GnomeSpelledNamePlan { spoken, one_space: _, several_spaces, one_character, several_characters, because: _ } = &self.plan.spelled_name;
        let must_have: [(&PlanLabel, &[&str]); 4] = [(spoken, &["{parts}"]), (several_spaces, &["{count}"]), (one_character, &["{number}"]), (several_characters, &["{count}", "{number}"])];
        for (label, arguments) in must_have {
            let says = render_label(label, self.definition.phrases);
            for argument in arguments.iter().filter(|argument| !says.contains(**argument)) {
                self.fail("GNOME", format!("“{says}”, of what is hidden in a name, does not have {argument} in it, so nobody learns what it is"));
            }
        }
    }

    /// A control without a name is one that a screen reader is silent about.
    fn gnome_nothing_is_without_words(&mut self) {
        let (labels, messages) = everything_said(self.plan);
        let wordless = labels.into_iter().filter(|label| self.says(label).is_empty()).count()
            + messages.into_iter().filter(|message| render_message(message, self.definition.messages).is_empty()).count();
        if wordless > 0 {
            self.fail("GNOME", format!("{wordless} labels or messages of the plan say nothing"));
        }
    }

    /// 0061 section 6. A heading that does not name the folder says nothing, and a find that cannot be shown where it is leaves its
    /// reader to go there by hand.
    fn gnome_what_a_search_found_says_where_it_is(&mut self) {
        for window in self.plan.windows.iter() {
            let parts = || window.parts.iter().map(|part| &part.realised_as);
            let Some(found) = parts().find_map(|part| if let GnomePartRealisation::SearchBar { found, .. } = part { Some(found) } else { None }) else { continue };
            for (heading, names) in [(&found.headings.near, "{folder}"), (&found.headings.elsewhere, "{document}")] {
                let says = render_message(heading, self.definition.messages);
                if !says.contains(names) {
                    self.fail("GNOME", format!("the heading “{says}” over what a search found does not have {names} in it, so it does not say where that is"));
                }
            }
            let shown = GnomeCommand::Catalog(GnomeCatalogAction::OpenItemLocation);
            let goes_into_folders = parts().any(|part| matches!(part, GnomePartRealisation::PathBar { .. }));
            let lists = parts().filter_map(|part| if let GnomePartRealisation::ColumnView(view) = part { Some(view) } else { None });
            for view in lists.filter(|_| goes_into_folders) {
                if !view.context_menu.as_ref().is_some_and(|menu| commands_in(menu).contains(&shown)) {
                    self.fail("GNOME", format!("nothing shows where in the document it is what a search found in the list of `{}`: its menu has no command for that", view.collection.0));
                }
            }
        }
    }

    fn gnome_no_name_and_no_key_is_given_twice(&mut self) {
        let (actions, catalog) = (&self.plan.actions, &self.plan.catalog_actions);
        let mut names: Vec<(GnomeActionGroup, &str)> = actions.iter().map(|action| (action.name.group, action.name.id.0)).collect();
        // The directions of one list are one action, with a target.
        let is_the_same_action = |index: usize| matches!(catalog[index].action, GnomeCatalogAction::SortDirection(list, SortDirection::Descending)
            if catalog[..index].iter().any(|other| other.action == GnomeCatalogAction::SortDirection(list, SortDirection::Ascending) && other.name == catalog[index].name));
        names.extend(catalog.iter().enumerate().filter(|(index, _)| !is_the_same_action(*index)).map(|(_, action)| (action.group, &*action.name)));
        for (index, (group, name)) in names.iter().enumerate() {
            if names[..index].contains(&(*group, name)) {
                self.fail("GNOME", format!("two actions of the group {group:?} are named `{name}`"));
            }
        }

        let mut keys: Vec<&str> = actions.iter().flat_map(|action| action.accelerators.iter()).map(|keys| &*keys.0).collect();
        keys.extend(catalog.iter().flat_map(|action| action.accelerators.iter()).map(|keys| &*keys.0));
        for (index, key) in keys.iter().enumerate() {
            if keys[..index].contains(key) {
                self.fail("GNOME", format!("two actions have the keys {key}"));
            }
        }

        let GnomeJobQuestionsPlan { name_taken, name_taken_by_a_folder, password: _, entry_failed, go_ahead: _, window_asked_to_close: _ } = &self.plan.job_questions;
        for (whose, dialog) in self.alerts() {
            let mut access_keys: Vec<char> = dialog.responses.iter().filter_map(|response| response.label.access_key).collect();
            // What is above the buttons has some too.
            if std::ptr::eq(dialog, &name_taken.dialog) {
                access_keys.extend([&name_taken.keep_both.expander, &name_taken.keep_both.response, &name_taken.for_all].into_iter().filter_map(|label| label.access_key));
            } else if std::ptr::eq(dialog, &name_taken_by_a_folder.dialog) {
                access_keys.extend([&name_taken_by_a_folder.expander, &name_taken.for_all].into_iter().filter_map(|label| label.access_key));
            } else if std::ptr::eq(dialog, &entry_failed.dialog) {
                access_keys.extend(entry_failed.for_all.access_key);
            }
            for (index, key) in access_keys.iter().enumerate() {
                if access_keys[..index].contains(key) {
                    self.fail("GNOME", format!("two controls of the dialog for `{whose}` have the access key `{key}`"));
                }
            }
        }

        let has_command = |wanted| catalog.iter().any(|action| action.action == wanted && action.group == GnomeActionGroup::App);
        let leads_to = self.plan.job_presentation.notification.invokes;
        if self.offered_operations().any(outlives_windows) && !has_command(leads_to) {
            self.fail("GNOME", format!("a notification of running jobs leads to {leads_to:?}, which is no command of the app's: it would lead nowhere"));
        }

        for menu in menus_of(self.plan) {
            for (which, commands) in seen_together(menu).into_iter().enumerate() {
                let mut access_keys: Vec<char> = commands
                    .into_iter()
                    .filter_map(|command| match command {
                        GnomeCommand::Action(name) => actions.iter().find(|action| action.name == name).map(|action| &action.label),
                        GnomeCommand::Catalog(wanted) => catalog.iter().find(|action| action.action == wanted).map(|action| &action.label),
                    })
                    .filter_map(|label| label.access_key)
                    .collect();
                // What opens the submenus is in sight with the menu's own items, which come first, and one of them with its own: as the way
                // back.
                let openers = submenus_of(menu).filter_map(|submenu| submenu.label.access_key);
                match which.checked_sub(1) {
                    None => access_keys.extend(openers),
                    Some(submenu) => access_keys.extend(submenus_of(menu).nth(submenu).and_then(|submenu| submenu.label.access_key)),
                }
                for (index, key) in access_keys.iter().enumerate() {
                    if access_keys[..index].contains(key) {
                        self.fail("GNOME", format!("two items of one menu have the access key `{key}`"));
                    }
                }
            }
        }
    }
}

fn params_of(step: &GnomeGatheringStep) -> Vec<ParamId> {
    match step {
        GnomeGatheringStep::FileDialog(dialog) => vec![dialog.param],
        GnomeGatheringStep::Form(form) => form.rows.iter().map(|row: &GnomeFormRow| row.param).collect(),
    }
}
