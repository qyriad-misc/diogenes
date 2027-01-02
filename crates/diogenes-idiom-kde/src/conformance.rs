//! What holds for every KDE plan, whoever's app it is and whatever the rules and
//! overrides were (0001 D3.6; 0002 D10.4).

use std::fmt;

use diogenes_plan::kde::{
    KdeActionEffect, KdeActionMaker, KdeActionName, KdeBeforeConsequence, KdeCatalogActionMaker, KdeCatalogCustomAction, KdeColumnWidth, KdeTreeViewPlan, KdeCustomAction, KdeFactValueLines, KdeFilesNotShownCell, KdeFormRow, KdeGatheringDialog, KdeGoAheadPlan, KdeGoAheadWords, KdeGuiItem, KdeHamburgerMenuItem, KdeHousing, KdeJobMakingFoldersWords, KdeJobQueuedWords, KdeJobSurface, KdeMenuItem,
    KdeMenuPlan, KdeMessageBoxAnswer, KdeMessageBoxPlan, KdeMessageBoxPosition, KdeMessageBoxText, KdePartRealisation, KdePlan, KdeRefusalsPlan, KdeSettingControl, KdeStandardAction, KdeToolBarItem, KdeToolBarPriority,
    KdeWindowFrame, KdeXmlGuiPlan, KdeSpelledNamePlan,
};
use diogenes_plan::{PlanLabel, PlanMessage, has_a_widest_text, job_line_faults, render_label, render_message, setting_default_faults};
use diogenes_ui_hints::{ColumnStanding, QuestionChoiceRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, ActionRelevance, AppDefinition, EmptyListCase, OperationDeclaration, OperationJobDoubts, OperationJobServes, OperationRuns, OperationScripting, ParamBinding,
    ParamDefault, ParamId, PartId, SceneDeclaration, Platform, SettingType, ColumnSort, SortDirection,
};

use crate::resolve::is_offered;
use crate::rules::{KdeIdiomRules, standard_action_name};
use crate::undeclared::{Said, sentences_of, titles_of_boxes_about_jobs};

/// Something every plan has to satisfy and this one does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeConformanceFailure {
    /// Which property: "C2", as `docs/decisions/0002-abstraction-vocabulary.md`
    /// D10.4 counts them, or "KDE" for what only a KDE plan can get wrong.
    pub property: &'static str,
    /// What is wrong with what.
    pub problem: String,
}

impl fmt::Display for KdeConformanceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.property, self.problem)
    }
}

/// Everything about `plan` that no KDE plan of `definition` may have. Empty when
/// all is well.
///
/// C5, that every override applied and changed something, is not here: it is what
/// `resolve_kde`'s diagnostics say. C6 and half of C7 are about the definition;
/// they are here because what they protect against is an action that no plan can
/// offer.
///
/// Nor is C14 (0025 item 1), that an action which waits for a document is in no place
/// that has none: this plan has no such place. A tray menu brings the check with it.
pub fn kde_conformance(plan: &KdePlan, definition: &AppDefinition) -> Vec<KdeConformanceFailure> {
    let mut check = Check { plan, definition, failures: Vec::new() };
    check.c1_everything_named_is_offered();
    check.c2_every_action_can_be_reached_by_keyboard();
    check.c3_the_tool_bar_is_never_the_only_way();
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
    check.c22_no_column_asks_for_the_widest_text_of_a_value_that_has_none();
    check.kde_what_is_kept_of_columns_has_a_name_of_its_own();
    check.kde_a_folder_shown_in_part_says_how_much_of_it_is();
    check.kde_no_two_rows_of_the_shortcuts_dialog_are_alike();
    check.kde_no_name_and_no_key_is_given_twice();
    check.kde_what_follows_the_selection_always_has_a_command();
    check.kde_nothing_is_placed_twice();
    check.kde_no_icon_without_words_is_there_twice();
    check.kde_a_standard_action_has_its_standard_name();
    check.kde_every_end_of_a_job_is_told();
    check.kde_every_setting_on_a_page_can_be_set();
    check.kde_a_panel_can_be_shown_and_hidden();
    check.kde_another_form_of_a_fact_is_not_cut_in_a_panel();
    check.kde_nothing_is_without_words();
    check.kde_a_spelled_name_says_what_is_hidden();
    check.failures
}

#[derive(Debug)]
struct Check<'a> {
    plan: &'a KdePlan,
    definition: &'a AppDefinition,
    failures: Vec<KdeConformanceFailure>,
}

impl<'a> Check<'a> {
    fn fail(&mut self, property: &'static str, problem: String) {
        self.failures.push(KdeConformanceFailure { property, problem });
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

    fn windows_with_menus(&self) -> impl Iterator<Item = &'a KdeXmlGuiPlan> + use<'a> {
        self.plan.windows.iter().filter_map(|window| match &window.frame {
            KdeWindowFrame::XmlGuiWindow(gui) => Some(gui),
            KdeWindowFrame::Dialog { .. } => None,
        })
    }

    fn context_menus(&self) -> impl Iterator<Item = &'a KdeMenuPlan> + use<'a> {
        self.plan.windows.iter().flat_map(|window| window.parts.iter()).filter_map(|part| match &part.realised_as {
            KdePartRealisation::TreeView(view) => view.context_menu.as_ref(),
            _ => None,
        })
    }

    /// And in the menus of the actions there that have one.
    fn in_the_menu_bar(&self) -> Vec<&'a KdeActionName> {
        let named = self.windows_with_menus().flat_map(|gui| gui.menu_bar.iter()).flat_map(actions_in);
        named.flat_map(|name| std::iter::once(name).chain(self.in_the_menu_of(name))).collect()
    }

    /// What is in the menu of a `KActionMenu`.
    fn in_the_menu_of(&self, name: &KdeActionName) -> Vec<&'a KdeActionName> {
        let menu = self.plan.catalog_actions.iter().find(|action| action.name == *name).map(|action| &action.made_by);
        let Some(KdeCatalogActionMaker::ActionMenu { items, .. }) = menu else { return Vec::new() };
        items.iter().filter_map(|item| if let KdeMenuItem::Action(name) = item { Some(name) } else { None }).collect()
    }

    fn on_a_tool_bar(&self) -> Vec<&'a KdeActionName> {
        let entries = self.windows_with_menus().flat_map(|gui| gui.tool_bars.iter()).flat_map(|bar| bar.entries.iter());
        entries
            .filter_map(|entry| match &entry.item {
                KdeToolBarItem::Action { name, .. } => Some(name),
                KdeToolBarItem::Separator | KdeToolBarItem::Spacer => None,
            })
            .collect()
    }

    /// What drops down from the buttons of a toolbar.
    fn in_a_tool_bar_menu(&self) -> Vec<&'a KdeActionName> {
        let customs = self.plan.actions.iter().filter_map(|action| match &action.made_by {
            KdeActionMaker::Custom(custom) => custom.tool_bar_menu.as_ref(),
            KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
        });
        customs.flat_map(|menu| menu.actions.iter()).collect()
    }

    /// The names of actions any surface or part refers to.
    fn referred_to(&self) -> Vec<&'a KdeActionName> {
        let mut names = self.in_the_menu_bar();
        names.extend(self.in_a_tool_bar_menu());
        names.extend(self.on_a_tool_bar());
        names.extend(self.context_menus().flat_map(actions_in));
        names.extend(self.windows_with_menus().flat_map(|gui| gui.hamburger_menu.items.iter()).filter_map(|item| match item {
            KdeHamburgerMenuItem::Action(name) => Some(name),
            KdeHamburgerMenuItem::Separator | KdeHamburgerMenuItem::MenuOfMenuBar(_) => None,
        }));
        for part in self.plan.windows.iter().flat_map(|window| window.parts.iter()) {
            match &part.realised_as {
                KdePartRealisation::WelcomePage(page) => names.extend(&page.button),
                KdePartRealisation::MessageWidget(widget) => names.extend(&widget.button),
                KdePartRealisation::Unreadable(widget) => names.extend(widget.button.iter().chain(&widget.way_past)),
                _ => {}
            }
        }
        names
    }

    fn is_in_the_collection(&self, name: &KdeActionName) -> bool {
        self.plan.actions.iter().any(|action| action.name == *name) || self.plan.catalog_actions.iter().any(|action| action.name == *name)
    }

    /// The ids of actions any node names.
    fn named_actions(&self) -> Vec<ActionId> {
        let plan = self.plan;
        let mut named: Vec<ActionId> = plan.actions.iter().map(|action| action.action).collect();
        named.extend(plan.gathering.iter().map(|gathering| gathering.action));
        named.extend(plan.consequences.iter().map(|consequence| consequence.action));
        named.extend(plan.windows.iter().flat_map(|window| window.parts.iter()).filter_map(|part| match &part.realised_as {
            KdePartRealisation::TreeView(view) => Some(view.activation),
            _ => None,
        }));
        named
    }

    fn c1_everything_named_is_offered(&mut self) {
        for action in self.named_actions() {
            if !self.offered_actions().any(|declared| declared.id == action) {
                self.fail("C1", format!("the plan names the action `{}`, which is not offered on KDE", action.0));
            }
        }
        for name in self.referred_to() {
            if !self.is_in_the_collection(name) {
                self.fail("C1", format!("the plan refers to `{}`, and the window's collection has no action of that name", name.0));
            }
        }
        for gui in self.windows_with_menus() {
            for item in gui.hamburger_menu.items.iter() {
                if let KdeHamburgerMenuItem::MenuOfMenuBar(menu) = item
                    && !gui.menu_bar.iter().any(|other| other.name == *menu)
                {
                    self.fail("C1", format!("the hamburger menu has the menu `{menu}`, which the menu bar has not"));
                }
            }
        }
        let offered = self.offered_parts();
        for part in self.planned_parts() {
            if !offered.contains(&part) {
                self.fail("C1", format!("the plan has the part `{}`, which no scene offered on KDE has", part.0));
            }
        }
        let scenes: Vec<_> = self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on())).map(SceneDeclaration::id).collect();
        for scene in self.plan.windows.iter().map(|window| window.scene).chain([self.plan.empty_start.window]) {
            if !scenes.contains(&scene) {
                self.fail("C1", format!("the plan has a window for the scene `{}`, which is not offered on KDE", scene.0));
            }
        }
        let operations: Vec<_> = self.offered_operations().map(|operation| operation.id).collect();
        let named = self.plan.jobs.iter().map(|job| job.operation).chain(self.plan.automation.methods.iter().map(|method| method.operation));
        for operation in named {
            if !operations.contains(&operation) {
                self.fail("C1", format!("the plan names the operation `{}`, which is not offered on KDE", operation.0));
            }
        }
        for question in self.plan.questions.iter().map(|question| question.question) {
            if !self.definition.questions.iter().any(|declared| declared.id == question && is_offered(declared.offered_on)) {
                self.fail("C1", format!("the plan puts the question `{}`, which is not offered on KDE", question.0));
            }
        }
    }

    /// "The menubar shows all possible actions in the app, so users can access any of
    /// them at any time" (<https://develop.kde.org/hig/layout_and_nav/#menus>). A
    /// shortcut is not enough, and nor is the command bar, which one must know of. What is
    /// only a way past has its button in the message, and no use at any other time (0024
    /// item 3).
    fn c2_every_action_can_be_reached_by_keyboard(&mut self) {
        let in_the_menu_bar = self.in_the_menu_bar();
        let parts = self.plan.windows.iter().flat_map(|window| window.parts.iter());
        let in_messages: Vec<&KdeActionName> = parts
            .filter_map(|part| match &part.realised_as {
                KdePartRealisation::Unreadable(widget) => widget.way_past.as_ref(),
                _ => None,
            })
            .collect();
        for action in self.plan.actions.iter() {
            let has_its_button = self.definition.is_only_a_way_past(action.action) && in_messages.contains(&&action.name);
            if !in_the_menu_bar.contains(&&action.name) && !has_its_button {
                self.fail("C2", format!("the action `{}` is not in the menu bar", action.action.0));
            }
        }
        for declared in self.offered_actions() {
            if !self.plan.actions.iter().any(|action| action.action == declared.id) {
                self.fail("C2", format!("the action `{}` is offered on KDE and is not in the plan", declared.id.0));
            }
        }
    }

    /// A user who has changed a toolbar keeps their version, and never sees what is
    /// added to ours later (0001, "What was checked").
    fn c3_the_tool_bar_is_never_the_only_way(&mut self) {
        let hamburger = standard_action_name(KdeStandardAction::HamburgerMenu);
        let in_the_menu_bar = self.in_the_menu_bar();
        for name in self.on_a_tool_bar().into_iter().chain(self.in_a_tool_bar_menu()) {
            if name.0 != hamburger && !in_the_menu_bar.contains(&name) {
                self.fail("C3", format!("the action `{}` is on a toolbar and in no menu", name.0));
            }
        }
    }

    /// Return presses the primary button, unless the box is `dangerous`.
    fn c4_nothing_destructive_is_a_default(&mut self) {
        for consequence in self.plan.consequences.iter() {
            if let KdeBeforeConsequence::Ask(message_box) = &consequence.before
                && !message_box.dangerous
            {
                self.fail("C4", format!("Return destroys something in the message box for `{}`", consequence.action.0));
            }
        }
        if self.plan.quit_with_jobs.as_ref().is_some_and(|message_box| !message_box.dangerous) {
            self.fail("C4", "Return stops the jobs in the message box before the app quits".to_owned());
        }
        if !self.plan.job_questions.go_ahead.message_box.dangerous {
            self.fail("C4", "Return goes ahead in the message box that asks whether to".to_owned());
        }
        for planned in self.plan.questions.iter() {
            let Some(question) = self.definition.questions.iter().find(|question| question.id == planned.question) else { continue };
            let destroys = |answer: KdeMessageBoxAnswer| {
                question.choices.iter().any(|choice| answer == KdeMessageBoxAnswer::Choose(choice.id) && choice.role == QuestionChoiceRole::ProceedDestructively)
            };
            let message_box = &planned.message_box;
            let primary = message_box.buttons.iter().find(|button| button.position == KdeMessageBoxPosition::Primary);
            if primary.is_some_and(|button| destroys(button.answer)) && !message_box.dangerous {
                self.fail("C4", format!("Return destroys something in the message box for `{}`", planned.question.0));
            }
        }
    }

    fn message_boxes(&self) -> Vec<(&'static str, &'a KdeMessageBoxPlan)> {
        let questions = self.plan.questions.iter().map(|question| (question.question.0, &question.message_box));
        let consequences = self.plan.consequences.iter().filter_map(|consequence| match &consequence.before {
            KdeBeforeConsequence::Ask(message_box) => Some((consequence.action.0, message_box)),
            KdeBeforeConsequence::ProceedWithoutAsking => None,
        });
        let quitting = self.plan.quit_with_jobs.iter().map(|message_box| ("quitting with jobs", message_box));
        questions.chain(consequences).chain(quitting).chain([("going ahead", &self.plan.job_questions.go_ahead.message_box)]).collect()
    }

    /// 0048 section 3: the store is told what a setting is, and for one that is missing here the program would not start.
    fn c17_every_setting_has_one_default(&mut self) {
        for fault in setting_default_faults(&self.plan.setting_defaults, self.definition, Platform::Kde) {
            self.fail("C17", fault.to_string());
        }
    }

    /// 0030 item 4. The box is of KDE's error kind, with KDE's one button, and has no words of ours for either. That it does not
    /// look like a question all the same, and says what was not done and why, is for the text.
    fn c16_a_refusal_is_told_and_asks_nothing(&mut self) {
        let KdeRefusalsPlan { line, several, settings_not_saved, mistake, setting_not_written, because: _ } = &self.plan.refusals;
        let texts = [
            ("its line for each thing", render_label(line, self.definition.phrases), &["{name}", "{message}"][..]),
            ("what stands above several", render_message(several, self.definition.messages), &[]),
            ("what stands above settings that were not saved", render_message(settings_not_saved, self.definition.messages), &[]),
            ("what it says of a mistake", render_message(mistake, self.definition.messages), &[]),
        ];
        let why = crate::undeclared::clauses_of(setting_not_written).map(|(clause, arguments)| ("why it says that a setting was not saved", render_label(clause, self.definition.phrases), arguments));
        let texts: Vec<_> = texts.into_iter().chain(why).collect();
        for (which, text, arguments) in &texts {
            if text.is_empty() || text.contains('?') {
                self.fail("C16", format!("what is said of a refusal tells and does not ask, and {which} says “{text}”"));
            }
            for argument in arguments.iter().filter(|argument| !text.contains(**argument)) {
                self.fail("C16", format!("what is said of a refusal does not say all: {which}, “{text}”, has no {argument}"));
            }
        }
        // 0047 item 3: such a setting is in force, so that it was not done is false.
        if self.tells(settings_not_saved) == self.tells(several) {
            self.fail("C16", format!("of settings that are in force and could not be saved it is said “{}”, as of what was not done", self.tells(several)));
        }
    }

    fn tells(&self, message: &PlanMessage) -> String {
        render_message(message, self.definition.messages)
    }

    /// 0033 sections 4 and 5; 0059 section 4.
    fn kde_every_end_of_a_job_is_told(&mut self) {
        let endings = &self.plan.job_endings;
        let mut counted = sentences_of(endings).map(|(what, one, many)| (what, self.tells(one), self.tells(many))).to_vec();
        counted.push(("are not named in the report", self.tells(&endings.report.not_named_one), self.tells(&endings.report.not_named_many)));
        for (what, one, many) in counted {
            if one.contains("{count}") || !many.contains("{count}") {
                self.fail("KDE", format!("of things that {what} the plan says “{one}” of one and “{many}” of several, and only the second is to say how many"));
            }
        }
        // Of these nobody knows how many there are, and of the second not even whether there is one (0070 section 3).
        let (some, perhaps) = (self.tells(&endings.in_place_some), self.tells(&endings.in_place_perhaps));
        if some == perhaps || [&some, &perhaps].into_iter().any(|text| text.is_empty() || text.contains("{count}")) {
            self.fail("KDE", format!("the plan says “{some}” of some things that were finished before the job stopped and “{perhaps}” if there may be some, and they are to be told apart and to give no number"));
        }
        for (what, text, argument) in [
            ("where a thing is now that has another name", self.tells(&endings.report.now_called), "{name}"),
            ("which archive a report is about", self.tells(&endings.report.text), "{worked_on}"),
            ("which archive a box about a job is about", render_label(&endings.line, self.definition.phrases), "{worked_on}"),
            ("what a box about a job is to say", render_label(&endings.line, self.definition.phrases), "{message}"),
        ] {
            if !text.contains(argument) {
                self.fail("KDE", format!("the plan does not say {what}: “{text}” has no {argument}"));
            }
        }
        for (about, title) in titles_of_boxes_about_jobs(self.plan) {
            let [named, nameless] = [&title.named, &title.nameless].map(|label| render_label(label, self.definition.phrases));
            if !named.contains("{worked_on}") {
                self.fail("KDE", format!("the title of a box about {about} does not say of which archive: “{named}” has no {{worked_on}}"));
            }
            if nameless.contains("{worked_on}") {
                self.fail("KDE", format!("the title of a box about {about}, of an archive that has no name to show, is “{nameless}”, which would have a hole in it"));
            }
            for text in [&named, &nameless] {
                if text.contains("{activity}") {
                    self.fail("KDE", format!("a box about a job that has ended is titled “{text}”, which is what the job was called while it ran"));
                }
            }
        }
        let not_done = &self.plan.not_done.title;
        for text in [&not_done.named, &not_done.nameless].map(|label| render_label(label, self.definition.phrases)) {
            if !text.contains("{act}") {
                self.fail("KDE", format!("the title of a box about something that was not done does not say what: “{text}” has no {{act}}"));
            }
        }
    }

    /// 0002 D6.2: a page shows every setting that is on it. One without a page is for scripts.
    fn kde_every_setting_on_a_page_can_be_set(&mut self) {
        let presents = self.plan.actions.iter().find(|action| action.effect == KdeActionEffect::ShowConfigDialog);
        let Some(settings) = &self.plan.settings else {
            if let Some(action) = presents {
                self.fail("KDE", format!("the action `{}` shows the settings, and the plan has no dialog for them", action.name.0));
            }
            return;
        };
        if presents.is_none() {
            self.fail("KDE", "the plan has a dialog for settings, and no action shows it".to_owned());
        }
        let rows: Vec<_> = settings.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter()).collect();
        let pages = self.definition.settings.pages.iter().filter(|page| is_offered(page.offered_on));
        let groups = pages.flat_map(|page| page.groups).filter(|group| is_offered(group.offered_on));
        let on_pages: Vec<_> = groups.flat_map(|group| group.settings).filter(|setting| is_offered(setting.offered_on)).collect();
        for setting in &on_pages {
            let its_rows: Vec<_> = rows.iter().filter(|row| row.setting == setting.id).collect();
            let [row] = its_rows[..] else {
                self.fail("KDE", format!("the setting `{}` is on a page and has {} rows", setting.id.0, its_rows.len()));
                continue;
            };
            let fits = match (&row.control, setting.value) {
                (KdeSettingControl::CheckBox, SettingType::Flag)
                | (KdeSettingControl::SpinBox, SettingType::Number { .. })
                | (KdeSettingControl::LineEdit, SettingType::Text)
                | (KdeSettingControl::FolderRequester { .. }, SettingType::Directory) => true,
                (KdeSettingControl::RadioButtons { choices } | KdeSettingControl::ComboBox { choices }, SettingType::Choice(declared)) => {
                    let offered = declared.iter().filter(|choice| is_offered(choice.offered_on)).map(|choice| choice.id);
                    offered.eq(choices.iter().map(|choice| choice.choice))
                }
                _ => false,
            };
            if !fits {
                self.fail("KDE", format!("the setting `{}` cannot be set to all that it can be with {:?}", setting.id.0, row.control));
            }
        }
        for row in rows.iter().filter(|row| !on_pages.iter().any(|setting| setting.id == row.setting)) {
            self.fail("KDE", format!("the dialog for settings has a row for `{}`, which is on no page that is offered on KDE", row.setting.0));
        }
    }

    /// 0025 item 4.4: the command is the platform's, so no other check would miss it.
    fn kde_a_panel_can_be_shown_and_hidden(&mut self) {
        let has_a_panel = self.plan.windows.iter().flat_map(|window| window.parts.iter()).any(|part| matches!(part.realised_as, KdePartRealisation::InfoPanel { .. }));
        let toggles = |effect| effect == KdeActionEffect::ToggleInfoPanel;
        let command = self.plan.catalog_actions.iter().find(|action| toggles(action.effect)).map(|action| &action.name);
        let command = command.or_else(|| self.plan.actions.iter().find(|action| toggles(action.effect)).map(|action| &action.name));
        match command {
            None if has_a_panel => self.fail("KDE", "a window has a panel, and nothing shows or hides it".to_owned()),
            Some(name) if !has_a_panel => self.fail("KDE", format!("`{}` shows and hides a panel, and no window has one", name.0)),
            Some(name) if !self.in_the_menu_bar().contains(&name) => self.fail("KDE", format!("`{}` shows and hides a panel, and is in no menu", name.0)),
            _ => {}
        }
    }

    /// 0075 section 2. What one of the two hides and the other shows is often in the middle, which is what a cut takes.
    fn kde_another_form_of_a_fact_is_not_cut_in_a_panel(&mut self) {
        for part in self.plan.windows.iter().flat_map(|window| window.parts.iter()) {
            let KdePartRealisation::InfoPanel { values, facts, .. } = &part.realised_as else { continue };
            let shown = self.definition.scenes.iter().find_map(|scene| match scene {
                SceneDeclaration::Browser(browser) => browser.detail.filter(|detail| detail.id == part.part).map(|detail| detail.facts),
                SceneDeclaration::FactSheet(_) => None,
            });
            let declared = self.definition.fact_sheets.iter().filter(|sheet| Some(sheet.id) == shown).flat_map(|sheet| sheet.facts);
            for fact in facts.iter().filter(|fact| fact.value.unwrap_or(*values) == KdeFactValueLines::OneLineCutInItsMiddle) {
                if let Some(other) = declared.clone().find(|declared| declared.id == fact.fact).and_then(|declared| declared.another_form_of) {
                    self.fail("KDE", format!("the fact `{}` is another form of `{}` and is cut in its middle, so the two can read the same and what sets them apart is not seen", fact.fact.0, other.0));
                }
            }
        }
    }

    /// 0071 section 4. Without its number a character that cannot be seen is not told from another, and without the parts nothing is said at all.
    fn kde_a_spelled_name_says_what_is_hidden(&mut self) {
        let KdeSpelledNamePlan { spoken, one_space: _, several_spaces, one_character, several_characters, because: _ } = &self.plan.spelled_name;
        let must_have: [(&PlanLabel, &[&str]); 4] = [(spoken, &["{parts}"]), (several_spaces, &["{count}"]), (one_character, &["{number}"]), (several_characters, &["{count}", "{number}"])];
        for (label, arguments) in must_have {
            let says = render_label(label, self.definition.phrases);
            for argument in arguments.iter().filter(|argument| !says.contains(**argument)) {
                self.fail("KDE", format!("“{says}”, of what is hidden in a name, does not have {argument} in it, so nobody learns what it is"));
            }
        }
    }

    /// A control without a name is one that a screen reader is silent about.
    fn kde_nothing_is_without_words(&mut self) {
        let Said { labels, messages } = Said::by(self.plan);
        let wordless = labels.into_iter().filter(|label| render_label(label, self.definition.phrases).is_empty()).count()
            + messages.into_iter().filter(|message| self.tells(message).is_empty()).count();
        if wordless > 0 {
            self.fail("KDE", format!("{wordless} labels or messages of the plan say nothing"));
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
            self.fail("C6", format!("the action `{}` is offered on KDE and relevant nowhere there", action.id.0));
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
                .flat_map(|gathering| params_of(&gathering.dialog))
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
                (SceneDeclaration::Browser(browser), Some(housing)) => {
                    // The way from a tab to a window and back (0019 D7).
                    let KdeHousing::Tabs(tabs) = &housing.housing else { continue };
                    for (name, effect) in [(&tabs.detach, KdeActionEffect::DetachTab), (&tabs.merge_all, KdeActionEffect::MergeAllWindows)] {
                        if !self.plan.catalog_actions.iter().any(|action| action.name == *name && action.effect == effect) {
                            self.fail("C13", format!("the window of the scene `{}` has tabs, and no action `{}` that does {effect:?}", browser.id.0, name.0));
                        }
                    }
                }
                (SceneDeclaration::FactSheet(_), None) => {}
                (SceneDeclaration::Browser(browser), None) => {
                    self.fail("C13", format!("the plan does not say how the window of the scene `{}` houses documents", browser.id.0));
                }
                (SceneDeclaration::FactSheet(sheet), Some(_)) => {
                    self.fail("C13", format!("the window of the fact sheet `{}` is said to house documents, and shows only facts about one", sheet.id.0));
                }
            }
        }
    }

    /// 0027 item 3.4: the tracker is a window where nothing else shows the job, and a strip in a
    /// window that has closed is not. And what ends the process asks first.
    fn c15_a_job_that_serves_the_person_always_has_a_visible_place(&mut self) {
        for operation in self.offered_operations() {
            let OperationRuns::AsJob { serves: OperationJobServes::ThePerson, .. } = operation.runs else { continue };
            let Some(job) = self.plan.jobs.iter().find(|job| job.operation == operation.id) else { continue };
            if !job.without_window.contains(&KdeJobSurface::KioJobTracker) {
                self.fail("C15", format!("the job of `{}` outlives its window, and nothing surely shows it then", operation.id.0));
            }
        }
        let mut effects = self.plan.actions.iter().map(|action| action.effect).chain(self.plan.catalog_actions.iter().map(|action| action.effect));
        if effects.any(|effect| effect == KdeActionEffect::Quit) && self.plan.quit_with_jobs.is_none() {
            self.fail("C15", "an action ends the app, and the plan does not say what is asked if a job is still running".to_owned());
        }
    }

    /// 0051 sections 1 and 3: what is asked is the same whatever asks, and only the button that goes on is the operation's.
    fn c12_what_goes_on_is_called_by_its_operation(&mut self) {
        let on_the_button = self.plan.job_questions.go_ahead.message_box.buttons.iter().filter(|button| button.answer == KdeMessageBoxAnswer::Proceed).map(|button| match &button.gui_item {
            KdeGuiItem::Custom { label, .. } => render_label(label, self.definition.phrases),
            other => format!("{other:?}"),
        });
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
            if go_on.and_then(|go_on| go_on.access_key).is_some_and(|key| key.eq_ignore_ascii_case(&crate::wording::LETTER_OF_CANCEL)) {
                self.fail("KDE", format!("the button that goes on with `{}` has the access key of KDE's own “Cancel” beside it", operation.id.0));
            }
        }
    }

    /// 0036 section 4: whoever is asked whether to go ahead decides by two numbers and by what they are of. A job that says
    /// that folders are made says how many.
    fn c12_a_doubt_is_put_in_numbers(&mut self) {
        let KdeGoAheadPlan { message_box, about, text_of_one, so_far, lacks_bytes, lacks_files, cancel: _, because: _ } = &self.plan.job_questions.go_ahead;
        let says = |label: &PlanLabel| render_label(label, self.definition.phrases);
        let words = |words: &KdeGoAheadWords| (says(&words.title), render_message(&words.text, self.definition.messages));
        let text = match &message_box.text {
            KdeMessageBoxText::Message(message) => render_message(message, self.definition.messages),
            KdeMessageBoxText::Heading(heading) => says(heading),
        };
        let (folders, room) = (&["{worked_on}", "{item_count}", "{folders}"], &["{destination}", "{needed}", "{free}"]);
        let texts = [
            ("many folders", (says(&message_box.title), text), &folders[..]),
            ("many folders so far", words(so_far), folders),
            ("too few bytes", words(lacks_bytes), room),
            ("too few files", words(lacks_files), room),
        ];
        for (of, (title, text), arguments) in texts {
            // It is said once, above them, and stands in no sentence (0051 section 2).
            if title.contains("{activity}") || text.contains("{activity}") {
                self.fail("C12", format!("the question whether to go ahead with {of} puts `{{activity}}` into its own words, “{title}” and “{text}”"));
            }
            if title.is_empty() {
                self.fail("C12", format!("the question whether to go ahead with {of} has no title"));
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
            ("many folders", Some(text_of_one), &["{worked_on}", "{folders}"][..], "{item_count}"),
            ("many folders so far", so_far.text_of_one.as_ref(), &["{worked_on}", "{folders}"], "{item_count}"),
            ("too few files", lacks_files.text_of_one.as_ref(), &["{destination}", "{free}"], "{needed}"),
        ];
        for (of, text, arguments, counted) in of_one {
            let text = text.map(|text| self.tells(text)).unwrap_or_default();
            if text.contains(counted) || text.contains("{activity}") || !arguments.iter().all(|argument| text.contains(argument)) {
                self.fail("C12", format!("the question whether to go ahead with {of} says “{text}” where it is one, which has to say {arguments:?} and not {counted}"));
            }
        }
        for (position, answer) in [(KdeMessageBoxPosition::Primary, KdeMessageBoxAnswer::Proceed), (KdeMessageBoxPosition::Cancel, KdeMessageBoxAnswer::Dismiss)] {
            if !message_box.buttons.iter().any(|button| button.position == position && button.answer == answer) {
                self.fail("C12", format!("a running job asks whether to go ahead, and no button in the position {position:?} answers {answer:?}"));
            }
        }

        let KdeJobMakingFoldersWords { of_a_known_total, of_an_unknown_total, bar_measures: _ } = &self.plan.making_folders;
        for (label, arguments) in [(of_a_known_total, &["{done}", "{total}"][..]), (of_an_unknown_total, &["{done}"])] {
            let says = render_label(label, self.definition.phrases);
            for argument in arguments.iter().filter(|argument| !says.contains(**argument)) {
                self.fail("C12", format!("a job that makes folders does not say `{argument}`"));
            }
        }
    }

    /// 0034 item 6: a job that waits says why.
    fn c12_every_wait_has_a_reason(&mut self) {
        let KdeJobQueuedWords { at_once, same_device, unfinished } = &self.plan.queued;
        for (waits_for, label) in [("others at work", at_once), ("others on its disk", same_device), ("others that stand still", unfinished)] {
            if render_label(label, self.definition.phrases).is_empty() {
                self.fail("C12", format!("a job that waits for {waits_for} does not say so"));
            }
        }
    }

    fn c12_every_question_can_be_answered(&mut self) {
        self.c12_every_wait_has_a_reason();
        self.c12_a_doubt_is_put_in_numbers();
        for question in self.definition.questions.iter().filter(|question| is_offered(question.offered_on)) {
            let Some(planned) = self.plan.questions.iter().find(|planned| planned.question == question.id) else {
                self.fail("C12", format!("the plan does not say how the question `{}` is put", question.id.0));
                continue;
            };
            for choice in question.choices.iter().filter(|choice| is_offered(choice.offered_on)) {
                if !planned.message_box.buttons.iter().any(|button| button.answer == KdeMessageBoxAnswer::Choose(choice.id)) {
                    self.fail("C12", format!("the choice `{}` of the question `{}` has no button", choice.id.0, question.id.0));
                }
            }
            // `questionTwoActions` answers "secondary" for Escape, and the others
            // "cancel".
            let when_dismissed = [KdeMessageBoxPosition::Cancel, KdeMessageBoxPosition::Secondary]
                .into_iter()
                .find_map(|position| planned.message_box.buttons.iter().find(|button| button.position == position));
            if when_dismissed.map(|button| button.answer) != Some(KdeMessageBoxAnswer::Choose(question.if_dismissed)) {
                self.fail("C12", format!("Escape does not choose `{}` in the message box for `{}`", question.if_dismissed.0, question.id.0));
            }
        }
        for (whose, message_box) in self.message_boxes() {
            for position in [KdeMessageBoxPosition::Primary, KdeMessageBoxPosition::Secondary, KdeMessageBoxPosition::Cancel] {
                let count = message_box.buttons.iter().filter(|button| button.position == position).count();
                if count > 1 || (count == 0 && position == KdeMessageBoxPosition::Primary) {
                    self.fail("C12", format!("the message box for `{whose}` has {count} buttons in the position {position:?}"));
                }
            }
        }
    }

    fn kde_no_name_and_no_key_is_given_twice(&mut self) {
        let (actions, catalog) = (&self.plan.actions, &self.plan.catalog_actions);
        let names: Vec<&KdeActionName> = actions.iter().map(|action| &action.name).chain(catalog.iter().map(|action| &action.name)).collect();
        for (index, name) in names.iter().enumerate() {
            if names[..index].contains(name) {
                self.fail("KDE", format!("two actions are named `{}`, and a collection keeps only the later", name.0));
            }
        }

        // What KDE's own actions are bound to is the user's to change; by default it
        // is in the table.
        let taken = &KdeIdiomRules::STANDARD.taken_shortcuts.taken;
        let mut keys: Vec<&str> = Vec::new();
        for action in actions.iter() {
            let KdeActionMaker::Custom(custom) = &action.made_by else { continue };
            for shortcut in custom.default_shortcuts.iter() {
                if keys.contains(&&*shortcut.0) || taken.iter().any(|(taken, _)| *taken == shortcut.0) {
                    self.fail("KDE", format!("the keys {} of `{}` mean something else already", shortcut.0, action.name.0));
                }
                keys.push(&shortcut.0);
            }
        }
        // These may have what the table reserves, for it reserves it for them.
        for action in catalog.iter() {
            let KdeCatalogActionMaker::Custom(custom) = &action.made_by else { continue };
            for shortcut in custom.default_shortcuts.iter() {
                if keys.contains(&&*shortcut.0) {
                    self.fail("KDE", format!("the keys {} of `{}` are another action's already", shortcut.0, action.name.0));
                }
                keys.push(&shortcut.0);
            }
        }
    }

    /// What an action on the selection does while there is none has to be something that can be done
    /// then, or its keys have no command to run.
    fn kde_what_follows_the_selection_always_has_a_command(&mut self) {
        let declarations: Vec<_> = self.offered_actions().collect();
        let wants_a_selection = |id: ActionId| {
            let declared = declarations.iter().find(|declared| declared.id == id);
            declared.is_some_and(|declared| matches!(declared.effect, ActionEffect::Performs { bindings, .. } if bindings.iter().any(|entry| entry.binding == ParamBinding::CurrentSelection)))
        };
        for planned in self.plan.actions.iter() {
            let KdeActionMaker::Custom(KdeCustomAction { without_a_selection: Some(without), .. }) = &planned.made_by else { continue };
            let (this, other) = (&planned.name.0, without.does.0);
            if !self.plan.actions.iter().any(|planned| planned.action == without.does) {
                self.fail("KDE", format!("while nothing is selected `{this}` is to do `{other}`, which is no action of the plan"));
            } else if wants_a_selection(without.does) {
                self.fail("KDE", format!("while nothing is selected `{this}` is to do `{other}`, and that needs a selection itself"));
            }
        }
    }

    /// 0004 "Consequences": our file must not place what KDE's places already. In one
    /// menu or toolbar an action is once; and in only one menu of the menu bar.
    fn kde_nothing_is_placed_twice(&mut self) {
        let mut containers: Vec<(&str, Vec<&KdeActionName>)> = vec![("the menu bar", self.in_the_menu_bar()), ("the toolbar", self.on_a_tool_bar())];
        containers.extend(self.context_menus().map(|menu| ("the context menu", actions_in(menu))));
        for (container, names) in containers {
            for (index, name) in names.iter().enumerate() {
                if names[..index].contains(name) {
                    self.fail("KDE", format!("`{}` is in {container} twice", name.0));
                }
            }
        }
    }

    /// Two buttons with one picture are told apart by their words, so each needs them.
    fn kde_no_icon_without_words_is_there_twice(&mut self) {
        let icon_of = |name: &KdeActionName| {
            self.plan.actions.iter().find(|action| action.name == *name).and_then(|action| match &action.made_by {
                KdeActionMaker::Custom(custom) => custom.icon.clone(),
                KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
            })
        };
        let mut problems = Vec::new();
        for bar in self.windows_with_menus().flat_map(|gui| gui.tool_bars.iter()) {
            let buttons: Vec<_> = bar
                .entries
                .iter()
                .filter_map(|entry| match &entry.item {
                    KdeToolBarItem::Action { name, priority } => icon_of(name).map(|icon| (name, *priority, icon)),
                    KdeToolBarItem::Separator | KdeToolBarItem::Spacer => None,
                })
                .collect();
            for (name, _, icon) in buttons.iter().filter(|(_, priority, _)| *priority == KdeToolBarPriority::Low) {
                if let Some((other, ..)) = buttons.iter().find(|(other, _, same)| other != name && same == icon) {
                    problems.push(format!("`{}` is on the toolbar as an icon without its text, and `{}` has the same icon: give it its text, or have it drop down from there", name.0, other.0));
                }
            }
        }
        for problem in problems {
            self.fail("KDE", problem);
        }
    }

    fn lists(&self) -> impl Iterator<Item = &'a KdeTreeViewPlan> + use<'a> {
        self.plan.windows.iter().flat_map(|window| window.parts.iter()).filter_map(|part| match &part.realised_as {
            KdePartRealisation::TreeView(view) => Some(view),
            _ => None,
        })
    }

    /// Whether something in the menu bar does this.
    fn can_be_done_by_keys(&self, effect: KdeActionEffect) -> bool {
        let in_the_menu_bar = self.in_the_menu_bar();
        self.plan.catalog_actions.iter().any(|action| action.effect == effect && in_the_menu_bar.contains(&&action.name))
    }

    /// 0056 section 5, 1: a click on the header sorts, and its menu chooses columns, and no key reaches either. So there is a command
    /// for each in the menu bar.
    fn c18_columns_are_sorted_and_chosen_by_keys(&mut self) {
        for view in self.lists() {
            let list = view.collection;
            let Some(collection) = self.definition.collections.iter().find(|collection| collection.id == list) else { continue };
            let there: Vec<_> = collection.columns.iter().filter(|column| is_offered(column.offered_on)).collect();
            let sortable: Vec<_> = there.iter().filter(|column| column.sort != ColumnSort::NotSortable).collect();
            for column in &sortable {
                if !self.can_be_done_by_keys(KdeActionEffect::SortBy(list, column.id)) {
                    self.fail("C18", format!("no key sorts the list of `{}` by its column `{}`: no menu has a command for that", list.0, column.id.0));
                }
            }
            for direction in [SortDirection::Ascending, SortDirection::Descending] {
                if !sortable.is_empty() && !self.can_be_done_by_keys(KdeActionEffect::SortDirection(list, direction)) {
                    self.fail("C18", format!("no key puts the list of `{}` into the order {direction:?}: no menu has a command for that", list.0));
                }
            }
            for column in there.iter().filter(|column| column.standing != ColumnStanding::Identifying) {
                if !self.can_be_done_by_keys(KdeActionEffect::ShowColumn(list, column.id)) {
                    self.fail("C18", format!("no key shows or hides the column `{}` of the list of `{}`: no menu has a command for that", column.id.0, list.0));
                }
            }
        }
        for action in self.plan.catalog_actions.iter() {
            let (KdeActionEffect::SortBy(list, column) | KdeActionEffect::ShowColumn(list, column)) = action.effect else { continue };
            if !self.lists().any(|view| view.collection == list && view.columns.iter().any(|planned| planned.column == column)) {
                self.fail("C18", format!("`{}` is about the column `{}`, which no list of the plan has", action.name.0, column.0));
            }
        }
    }

    /// 0054 section 2.
    fn c20_every_circumstance_of_a_job_is_told_or_not_for_a_reason(&mut self) {
        for fault in job_line_faults(&self.plan.job_line, |circumstance| self.plan.words_for(circumstance), |label| render_label(label, self.definition.phrases)) {
            self.fail("C20", fault);
        }
    }

    /// 0054 section 3. That each case has something is the compiler's to see.
    fn c20_a_list_without_rows_says_why_or_why_not(&mut self) {
        for window in self.plan.windows.iter() {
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
        for view in self.lists() {
            let Some(memory) = &view.column_memory else { continue };
            if !self.can_be_done_by_keys(KdeActionEffect::ResetColumns(view.collection)) {
                self.fail("C19", format!("the columns of the list of `{}` are remembered as `{}`, and no key puts them back", view.collection.0, memory.remembered_as));
            }
        }
    }

    /// 0067 section 1. That a column of the plan is declared is not for this to say: it cannot be shown, and the realiser says so.
    fn c22_no_column_asks_for_the_widest_text_of_a_value_that_has_none(&mut self) {
        for part in self.plan.windows.iter().flat_map(|window| window.parts.iter()) {
            let KdePartRealisation::TreeView(view) = &part.realised_as else { continue };
            let declared = self.definition.collections.iter().find(|collection| collection.id == view.collection);
            for column in view.columns.iter().filter(|column| column.width == KdeColumnWidth::WidestOfFormat) {
                let Some(declared) = declared.and_then(|collection| collection.columns.iter().find(|declared| declared.id == column.column)) else { continue };
                if !has_a_widest_text(declared.value) {
                    self.fail(
                        "C22",
                        format!(
                            "the column `{}` of the part `{}` asks to be as wide as the widest text of a `{:?}`, and there is none: write `Characters(n)`",
                            column.column.0, part.part.0, declared.value
                        ),
                    );
                }
            }
        }
    }

    /// 0061, amendment 3: of a folder that stands for more than a search shows of it the row says so, or nobody can know.
    fn kde_a_folder_shown_in_part_says_how_much_of_it_is(&mut self) {
        for part in self.plan.windows.iter().flat_map(|window| window.parts.iter()) {
            let KdePartRealisation::FilterBar { partly_shown: Some(partly_shown), .. } = &part.realised_as else { continue };
            for text in [&partly_shown.text, &partly_shown.text_of_one] {
                let says = render_message(text, self.definition.messages);
                for argument in ["{files}", "{total}"].into_iter().filter(|argument| !says.contains(argument)) {
                    self.fail("KDE", format!("“{says}” of a folder that a search shows in part does not have {argument} in it, so nobody learns how much of it is hidden"));
                }
            }
            let Some(KdeFilesNotShownCell { column, text, .. }) = &partly_shown.in_a_cell else { continue };
            let says = render_message(text, self.definition.messages);
            if !says.contains("{more_files}") && !(says.contains("{files}") && says.contains("{total}")) {
                self.fail("KDE", format!("“{says}” in the cell of a folder that a search shows in part does not say how many files are not shown, so the folder looks like one that is shown whole"));
            }
            let is_there = |column| self.plan.windows.iter().flat_map(|window| window.parts.iter()).any(|part| matches!(&part.realised_as, KdePartRealisation::TreeView(list) if list.columns.iter().any(|planned| planned.column == column)));
            if !is_there(*column) {
                self.fail("KDE", format!("how many files of a folder a search does not show is to stand in the column `{}`, which no list of the plan has", column.0));
            }
        }
    }

    /// It is in a group of its own of the app's file, where nothing else is but other lists.
    fn kde_what_is_kept_of_columns_has_a_name_of_its_own(&mut self) {
        let names: Vec<_> = self.lists().filter_map(|view| view.column_memory.as_ref()).map(|memory| &*memory.remembered_as).collect();
        for (index, name) in names.iter().enumerate() {
            if names[..index].contains(name) || name.is_empty() {
                self.fail("KDE", format!("the columns of two lists are remembered as `{name}`, or those of one as nothing"));
            }
        }
    }

    /// A column has one command to sort by it and one to show it, which are called the same. In their menus that is clear; in the
    /// dialog in which shortcuts are given only a heading tells them apart (0056 section 3).
    fn kde_no_two_rows_of_the_shortcuts_dialog_are_alike(&mut self) {
        let says = |label: &PlanLabel| render_label(label, self.definition.phrases);
        let own = self.plan.actions.iter().filter_map(|action| match &action.made_by {
            KdeActionMaker::Custom(custom) => Some((&action.name, None, says(&custom.label))),
            KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
        });
        let supplied = self.plan.catalog_actions.iter().filter_map(|action| match &action.made_by {
            KdeCatalogActionMaker::Custom(KdeCatalogCustomAction { label, .. }) | KdeCatalogActionMaker::ActionMenu { label, .. } => {
                Some((&action.name, action.category.as_ref().map(says), says(label)))
            }
            _ => None,
        });
        // What an author calls two actions of theirs is theirs to say, and none of those has a heading.
        let declared = own.clone().count();
        let rows: Vec<_> = own.chain(supplied).collect();
        for (index, (name, category, text)) in rows.iter().enumerate().skip(declared) {
            if let Some((other, ..)) = rows[..index].iter().find(|(_, other, same)| other == category && same == text) {
                self.fail("KDE", format!("`{}` and `{}` are both called “{text}”, and stand under one heading in the dialog for shortcuts", other.0, name.0));
            }
        }
    }

    /// Or `ui_standards.rc` does not know it.
    fn kde_a_standard_action_has_its_standard_name(&mut self) {
        let declared = self.plan.actions.iter().filter_map(|action| match action.made_by {
            KdeActionMaker::KStandardAction(is) => Some((&action.name, is)),
            KdeActionMaker::HelpMenu | KdeActionMaker::Custom(_) => None,
        });
        let supplied = self.plan.catalog_actions.iter().filter_map(|action| match action.made_by {
            KdeCatalogActionMaker::KStandardAction(is) => Some((&action.name, is)),
            _ => None,
        });
        let misnamed: Vec<_> = declared.chain(supplied).filter(|(name, is)| name.0 != standard_action_name(*is)).collect();
        for (name, is) in misnamed {
            self.fail("KDE", format!("the standard action {is:?} is named `{}` and not `{}`", name.0, standard_action_name(is)));
        }
    }
}

/// The actions of a menu and of those in it, from top to bottom.
fn actions_in(menu: &KdeMenuPlan) -> Vec<&KdeActionName> {
    let mut names = Vec::new();
    for entry in menu.entries.iter() {
        match &entry.item {
            KdeMenuItem::Action(name) => names.push(name),
            KdeMenuItem::Separator => {}
            KdeMenuItem::Submenu(submenu) => names.extend(actions_in(submenu)),
        }
    }
    names
}

fn params_of(dialog: &KdeGatheringDialog) -> Vec<ParamId> {
    let of_rows = |rows: &[KdeFormRow]| rows.iter().map(|row| row.param).collect::<Vec<_>>();
    match dialog {
        KdeGatheringDialog::FileDialog(file) => vec![file.param],
        KdeGatheringDialog::FileWidgetWithOptions { file, options } => [vec![file.param], of_rows(options)].concat(),
        KdeGatheringDialog::PasswordDialog { param, .. } => vec![*param],
        KdeGatheringDialog::FormDialog { rows, .. } => of_rows(rows),
    }
}
