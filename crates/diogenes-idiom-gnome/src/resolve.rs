//! Applying the tables to a definition. Every choice made here is a row's; what is
//! code is only how the rows are looked up and in what order things are put.

mod asking;
mod columns;
mod settings;
mod window;

use std::borrow::Cow;

use diogenes_plan::gnome::{
    GnomeAccelerator, GnomeActionEffect, GnomeActionGroup, GnomeActionName, GnomeActionPlan, GnomeAlertAnswer, GnomeAutomationPlan,
    GnomeCatalogActionPlan, GnomeCommand, GnomeDbusMethod, GnomeEmptyStartPlan, GnomeIconName, GnomeJobAnswer, GnomeJobPlan, GnomeJobPresentationPlan, GnomeJobRowPlan,
    GnomeJobQuestionsPlan, GnomeNameOrderPlan, GnomePlan, GnomePartRealisation, GnomeShortcutKeys, GnomeShortcutsDialogPlan, GnomeShortcutsItem, GnomeShortcutsSection,
};
use diogenes_plan::{IdiomDiagnostic, IdiomResolution, IdiomRuleId, PlanJobLineOrder, PlanJobLineStep, PlanLabel, SettingDefaultPlan};
use diogenes_ui_hints::{ActionGroupAbout, ShortcutIntent, ShortcutKey, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, ActionNaming, ActionRelevance, AppDefinition, BrowserSceneDeclaration, DeclaredRef, FactSheetSceneDeclaration,
    OperationDeclaration, OperationId, OperationJobDoubts, OperationJobServes, OperationRuns, OperationScripting, PartId, PhraseKey, Platform, PlatformSet, Presentable, SceneDeclaration, SceneId,
};

use crate::overrides::GnomeOverride;
use crate::rules::*;
use crate::{undeclared, wording};

pub(crate) const HERE: Platform = Platform::Gnome;

pub(crate) fn is_offered(offered_on: PlatformSet) -> bool {
    offered_on.contains(HERE)
}

/// Everything known while a plan is being made.
#[derive(Debug)]
pub(crate) struct GnomeResolver<'a> {
    pub(crate) definition: &'a AppDefinition,
    pub(crate) rules: &'a GnomeIdiomRules,
    /// Which rule decided something about which declared thing, by leaving it out
    /// as well as by putting it somewhere. What an override's `supersedes` is held
    /// against, and the reason an override can bring back what a rule left out.
    decided: Vec<(DeclaredRef, IdiomRuleId)>,
    pub(crate) diagnostics: Vec<IdiomDiagnostic>,
}

pub(crate) fn resolve(definition: &AppDefinition, rules: &GnomeIdiomRules, overrides: &[GnomeOverride]) -> IdiomResolution<GnomePlan> {
    let mut resolver = GnomeResolver { definition, rules, decided: Vec::new(), diagnostics: Vec::new() };

    let mut plan = resolver.plan();
    // The keys and words of actions first, because the shortcuts dialog is made from them.
    let (of_shortcuts, others): (Vec<&GnomeOverride>, Vec<&GnomeOverride>) = overrides.iter().partition(|change| change.is_of_a_shortcut());
    for change in of_shortcuts {
        resolver.supersede(&mut plan, change);
    }
    plan.shortcuts_dialog = resolver.shortcuts_dialog(&plan);
    for change in others {
        resolver.supersede(&mut plan, change);
    }

    wording::settle_access_keys(&mut plan, definition.phrases);
    resolver.diagnostics.extend(undeclared::wording_in(&plan, definition));
    IdiomResolution { plan, diagnostics: resolver.diagnostics }
}

impl<'a> GnomeResolver<'a> {
    fn plan(&mut self) -> GnomePlan {
        let consequences = self.consequences();
        let catalog_actions = self.catalog_actions();
        let actions = self.actions();
        self.check_catalog_names(&actions, &catalog_actions);
        let jobs = self.jobs();
        let windows = self.windows(&actions, &catalog_actions, !jobs.is_empty());

        GnomePlan {
            empty_start: self.empty_start(),
            // Made once the overrides of keys are in.
            shortcuts_dialog: GnomeShortcutsDialogPlan { sections: Cow::Owned(Vec::new()), because: self.rules.shortcuts_dialog.because() },
            gathering: self.gathering(&actions).into(),
            consequences: consequences.into(),
            questions: self.questions().into(),
            jobs: jobs.into(),
            job_presentation: self.job_presentation(),
            job_questions: self.job_questions(),
            quit_with_jobs: self.rules.quit_with_jobs.as_ref().map(|asks| asks.node.clone()),
            refusals: self.rules.refusals.node.clone(),
            setting_defaults: self.setting_defaults().into(),
            settings: self.settings(),
            row_in_doubt: self.rules.row_in_doubt.node.clone(),
            spelled_name: self.rules.spelled_name.node.clone(),
            name_order: GnomeNameOrderPlan { order: self.rules.name_order.order, because: self.rules.name_order.rule.because() },
            automation: self.automation(),
            actions: actions.into(),
            catalog_actions: catalog_actions.into(),
            windows: windows.into(),
        }
    }

    /// One for each setting offered here, in the order declared.
    fn setting_defaults(&mut self) -> Vec<SettingDefaultPlan> {
        let mut defaults = Vec::new();
        for declared in self.definition.settings.offered_on(HERE) {
            let subject = DeclaredRef::Setting(declared.id);
            let habit = declared.role.and_then(|role| {
                let row = self.rules.setting_roles.iter().find(|row| row.role == role).copied();
                if row.is_none() {
                    self.unanswered(subject, "the table of settings that people know has no row for its role: restore the row");
                }
                row
            });
            let rule = habit.map_or(self.rules.setting_default_as_declared, |row| row.rule);
            let value = habit.and_then(|row| row.default).unwrap_or(declared.default);
            self.record(subject, &rule);
            defaults.push(SettingDefaultPlan { setting: declared.id, value, because: rule.because() });
        }
        defaults
    }

    // ---- what is offered here -------------------------------------------------

    pub(crate) fn offered_actions(&self) -> impl Iterator<Item = &'a ActionDeclaration> + use<'a> {
        self.definition.actions.iter().filter(|action| is_offered(action.offered_on))
    }

    pub(crate) fn action(&self, id: ActionId) -> Option<&'a ActionDeclaration> {
        self.offered_actions().find(|action| action.id == id)
    }

    pub(crate) fn action_with_role(&self, role: StandardActionRole) -> Option<&'a ActionDeclaration> {
        self.offered_actions().find(|action| role_of(action) == Some(role))
    }

    pub(crate) fn operation(&self, id: OperationId) -> Option<&'a OperationDeclaration> {
        self.definition.operations.iter().find(|operation| operation.id == id && is_offered(operation.offered_on))
    }

    pub(crate) fn browsers(&self) -> impl Iterator<Item = &'a BrowserSceneDeclaration> + use<'a> {
        self.definition.scenes.iter().filter_map(|scene| match scene {
            SceneDeclaration::Browser(browser) if is_offered(browser.offered_on) => Some(browser),
            _ => None,
        })
    }

    pub(crate) fn fact_sheet_scenes(&self) -> impl Iterator<Item = &'a FactSheetSceneDeclaration> + use<'a> {
        self.definition.scenes.iter().filter_map(|scene| match scene {
            SceneDeclaration::FactSheet(sheet) if is_offered(sheet.offered_on) => Some(sheet),
            _ => None,
        })
    }

    // ---- keeping account --------------------------------------------------------

    pub(crate) fn record(&mut self, subject: DeclaredRef, rule: &GnomeRule) {
        self.decided.push((subject, rule.id));
    }

    pub(crate) fn has_decided(&self, subject: DeclaredRef, rule: IdiomRuleId) -> bool {
        self.decided.contains(&(subject, rule))
    }

    pub(crate) fn unanswered(&mut self, subject: DeclaredRef, problem: &'static str) {
        let diagnostic = IdiomDiagnostic::Unanswered { subject, problem };
        if !self.diagnostics.contains(&diagnostic) {
            self.diagnostics.push(diagnostic);
        }
    }

    // ---- wording ----------------------------------------------------------------

    /// A phrase as GNOME writes a command, a heading, a column title or a tooltip.
    pub(crate) fn heading(&self, key: PhraseKey) -> PlanLabel {
        let access_key = self.definition.phrases.iter().find(|phrase| phrase.key == key).and_then(|phrase| phrase.access_key);
        PlanLabel { access_key, ..PlanLabel::phrase(key, self.rules.wording.headings.0) }
    }

    /// The words of a phrase in that casing, for a label that has more words.
    pub(crate) fn heading_text(&self, key: PhraseKey) -> String {
        diogenes_plan::render_label(&PlanLabel::phrase(key, self.rules.wording.headings.0), self.definition.phrases)
    }

    // ---- actions ------------------------------------------------------------------

    fn actions(&mut self) -> Vec<GnomeActionPlan> {
        let mut given = Vec::new();
        self.offered_actions().map(|action| self.action_plan(action, &mut given)).collect()
    }

    /// `given`: the keys that earlier actions have.
    fn action_plan(&mut self, action: &'a ActionDeclaration, given: &mut Vec<String>) -> GnomeActionPlan {
        let subject = DeclaredRef::Action(action.id);

        let (label, icon, accelerators, rule) = match action.naming {
            ActionNaming::Standard(role) => self.standard_naming(subject, role),
            ActionNaming::Named { phrase, icon, shortcut } => {
                let icon = self.icon(subject, icon).map(|row| row.icon);
                let (keys, rule) = match shortcut {
                    Some(intent) => self.keys_for(subject, intent, given),
                    None => (Vec::new(), self.rules.named_action),
                };
                (self.heading(phrase), icon, keys, rule)
            }
        };
        given.extend(accelerators.iter().cloned());
        self.record(subject, &rule);

        let waits = action.asks() || self.asks_about_consequence(action);
        let ellipsis = self.rules.wording.ellipsis;
        self.record(subject, &ellipsis);

        GnomeActionPlan {
            name: self.action_name(action.id),
            label: PlanLabel { ellipsis: waits, ..label },
            icon: icon.map(|name| GnomeIconName(Cow::Borrowed(name))),
            accelerators: accelerators.into_iter().map(|keys| GnomeAccelerator(Cow::Owned(keys))).collect::<Vec<_>>().into(),
            effect: self.action_effect(action),
            because: rule.because(),
        }
    }

    fn standard_naming(&mut self, subject: DeclaredRef, role: StandardActionRole) -> (PlanLabel, Option<&'static str>, Vec<String>, GnomeRule) {
        let Some(row) = self.rules.roles.iter().find(|row| row.role == role) else {
            self.unanswered(subject, "the table of standard roles has no row for its role, so it has no name: restore the row");
            return (wording::words(""), None, Vec::new(), self.rules.named_action);
        };
        let words = match row.words {
            GnomeRoleWords::Words(words) => wording::words(words),
            GnomeRoleWords::BeforeAppName(words) => wording::words(format!("{words} {}", self.definition.identity.display_name)),
        };
        let keys = row.accelerators.iter().map(|&keys| keys.to_owned()).collect();
        (PlanLabel { access_key: Some(row.access_key), ..words }, row.icon, keys, row.rule)
    }

    /// The keys an author had in mind, unless GNOME has another use for them.
    fn keys_for(&mut self, subject: DeclaredRef, intent: ShortcutIntent, given: &[String]) -> (Vec<String>, GnomeRule) {
        if intent.alternate {
            return (Vec::new(), self.rules.no_alt_shortcuts);
        }
        let Some(keys) = accelerator(intent) else {
            self.unanswered(subject, "GTK's name for the key of its shortcut is not known here: add it to `key_name`, or choose another key");
            return (Vec::new(), self.rules.named_action);
        };
        let is_taken = self.rules.taken_shortcuts.taken.iter().any(|(taken, _)| *taken == keys)
            || self.rules.roles.iter().any(|row| row.accelerators.contains(&keys.as_str()))
            || self.rules.catalog.iter().any(|row| row.accelerators.contains(&keys.as_str()))
            || given.contains(&keys);
        if is_taken {
            return (Vec::new(), self.rules.taken_shortcuts.rule);
        }
        (vec![keys], self.rules.named_action)
    }

    pub(crate) fn icon(&mut self, subject: DeclaredRef, intent: diogenes_ui_hints::SemanticIcon) -> Option<GnomeIconRule> {
        let row = self.rules.icons.iter().find(|row| row.intent == intent).copied();
        if row.is_none() {
            self.unanswered(subject, "the table of icons has no row for its icon: restore the row");
        }
        row
    }

    /// Whether people know the picture of this action without its words. A standard
    /// role has a picture only if they do.
    pub(crate) fn icon_is_known(&self, action: &ActionDeclaration) -> bool {
        match action.naming {
            ActionNaming::Standard(_) => true,
            ActionNaming::Named { icon, .. } => self.rules.icons.iter().any(|row| row.intent == icon && row.known_by_itself),
        }
    }

    pub(crate) fn context_of(&self, action: ActionId) -> GnomeRelevanceContext {
        let is_app_wide = lists(self.definition.app_actions, action);
        if is_app_wide { GnomeRelevanceContext::App } else { GnomeRelevanceContext::Scene }
    }

    pub(crate) fn context_rule(&self, action: ActionId) -> Option<&'a GnomeContextRule> {
        let relevant = self.context_of(action);
        self.rules.contexts.iter().find(|row| row.relevant == relevant)
    }

    pub(crate) fn action_name(&mut self, action: ActionId) -> GnomeActionName {
        let subject = DeclaredRef::Action(action);
        let group = match self.context_rule(action) {
            Some(row) => {
                self.record(subject, &row.rule);
                row.group
            }
            None => {
                self.unanswered(subject, "the table of contexts has no row for where it is relevant: restore the row");
                GnomeActionGroup::Win
            }
        };
        GnomeActionName { group, id: action }
    }

    fn action_effect(&mut self, action: &ActionDeclaration) -> GnomeActionEffect {
        let subject = DeclaredRef::Action(action.id);
        match action.effect {
            ActionEffect::Performs { .. } | ActionEffect::Toggles(_) | ActionEffect::TogglesSetting(_) => GnomeActionEffect::StoreOnly,
            ActionEffect::Presents(Presentable::About) => GnomeActionEffect::PresentAboutDialog,
            ActionEffect::Presents(Presentable::Settings) => GnomeActionEffect::PresentPreferencesDialog,
            ActionEffect::Presents(Presentable::Scene(scene)) => GnomeActionEffect::PresentWindow(scene),
            ActionEffect::RoleDefined => match role_of(action) {
                Some(role) if let Some(effect) = self.rules.roles.iter().find(|row| row.role == role).and_then(|row| row.effect) => effect,
                Some(StandardActionRole::Find) => match self.browsers().find_map(filter_of) {
                    Some(part) => GnomeActionEffect::RevealSearch(part),
                    None => {
                        self.unanswered(subject, "it searches, and no scene offered here has a filter part: declare one, or withhold the action");
                        GnomeActionEffect::StoreOnly
                    }
                },
                Some(StandardActionRole::SelectAll) => match self.browsers().find(|browser| is_offered(browser.collection.offered_on)) {
                    Some(browser) => GnomeActionEffect::SelectAll(browser.collection.id),
                    None => {
                        self.unanswered(subject, "it selects everything, and no scene offered here has a collection: withhold the action");
                        GnomeActionEffect::StoreOnly
                    }
                },
                Some(StandardActionRole::Help) => {
                    self.unanswered(
                        subject,
                        "GNOME shows an app's documentation in its Help app, and a definition cannot say where that documentation is: \
                         withhold the action here until it can",
                    );
                    GnomeActionEffect::StoreOnly
                }
                _ => {
                    self.unanswered(subject, "its role has no effect of its own on GNOME: give it an effect");
                    GnomeActionEffect::StoreOnly
                }
            },
        }
    }

    // ---- what the platform supplies --------------------------------------------------

    fn catalog_actions(&self) -> Vec<GnomeCatalogActionPlan> {
        let has_collection_with_drag = self.browsers().any(|browser| takes_out(browser).is_some());
        let has_detail = self.browsers().any(|browser| browser.detail.is_some_and(|detail| is_offered(detail.offered_on)));
        let has_folders = self.browsers().any(|browser| self.goes_into_folders(browser));
        let has_lasting_job = self.definition.operations.iter().filter(|operation| is_offered(operation.offered_on)).any(outlives_windows);

        let supplied = self
            .rules
            .catalog
            .iter()
            .filter(|row| match row.supplied {
                GnomeCatalogOccasion::Always => true,
                GnomeCatalogOccasion::UnlessDeclared(role) => self.action_with_role(role).is_none(),
                GnomeCatalogOccasion::WhereItemsCanBeTakenOut => has_collection_with_drag,
                GnomeCatalogOccasion::WhereAUtilityPane => has_detail,
                GnomeCatalogOccasion::WhereThereAreFolders => has_folders,
                GnomeCatalogOccasion::WhereFoldersAreSearched => self.browsers().any(|browser| self.finds_elsewhere(browser)),
                GnomeCatalogOccasion::WhereAWindowCanBeEmpty => self.browsers().next().is_some(),
                GnomeCatalogOccasion::WhereAJobOutlivesWindows => has_lasting_job,
            })
            .map(|row| GnomeCatalogActionPlan {
                action: row.action,
                group: row.group,
                name: Cow::Borrowed(row.name),
                label: PlanLabel { access_key: Some(row.access_key), ..wording::words(row.words) },
                accelerators: if row.keys_are_for.is_some_and(|role| self.action_with_role(role).is_some()) {
                    Cow::Borrowed(&[])
                } else {
                    row.accelerators.iter().map(|&keys| GnomeAccelerator(Cow::Borrowed(keys))).collect::<Vec<_>>().into()
                },
                because: row.rule.because(),
            });
        supplied.chain(self.column_commands()).collect()
    }

    fn check_catalog_names(&mut self, actions: &[GnomeActionPlan], catalog: &[GnomeCatalogActionPlan]) {
        for action in actions {
            if catalog.iter().any(|supplied| supplied.group == action.name.group && supplied.name == action.name.id.0) {
                self.unanswered(
                    DeclaredRef::Action(action.name.id),
                    "GNOME supplies a command under the same name in the same `GAction` group, and only one can be exported: \
                     give the declared action another wire id",
                );
            }
        }
    }

    // ---- the whole app -----------------------------------------------------------------

    fn empty_start(&mut self) -> GnomeEmptyStartPlan {
        // The first browser, and failing that whatever window there is.
        let first = self.browsers().map(|browser| browser.id).next().or_else(|| self.fact_sheet_scenes().map(|sheet| sheet.id).next());
        let window = match first {
            Some(scene) => {
                let rule = self.rules.empty_start;
                self.record(DeclaredRef::Scene(scene), &rule);
                scene
            }
            None => {
                self.diagnostics.push(IdiomDiagnostic::NoWindow);
                SceneId("")
            }
        };
        GnomeEmptyStartPlan { window, because: self.rules.empty_start.because() }
    }

    /// Everything that has keys, by what it is about: "more general shortcuts" first,
    /// then the groups in the order the definition gives a complete surface.
    fn shortcuts_dialog(&mut self, plan: &GnomePlan) -> GnomeShortcutsDialogPlan {
        let mut sections: Vec<GnomeShortcutsSection> = Vec::new();
        let mut put = |title: PlanLabel, items: Vec<GnomeShortcutsItem>| {
            if items.is_empty() {
                return;
            }
            match sections.iter_mut().find(|section| section.title == title) {
                Some(section) => section.items.to_mut().extend(items),
                None => sections.push(GnomeShortcutsSection { title, items: items.into() }),
            }
        };

        let is_general = |about: ActionGroupAbout| {
            matches!(about, ActionGroupAbout::Application | ActionGroupAbout::DocumentLifecycle | ActionGroupAbout::Help)
        };
        let groups: Vec<_> = self.definition.groups.iter().filter(|group| is_offered(group.offered_on)).collect();
        let in_order = groups.iter().filter(|group| is_general(group.about)).chain(groups.iter().filter(|group| !is_general(group.about)));

        let of_command = |command, label: &PlanLabel| GnomeShortcutsItem { title: PlanLabel { ellipsis: false, access_key: None, ..label.clone() }, keys: GnomeShortcutKeys::OfCommand(command) };
        // What the platform supplies stands with the first group about the same
        // subject, or by itself if the app has none.
        let mut supplied: Vec<(ActionGroupAbout, GnomeShortcutsItem)> = plan
            .catalog_actions
            .iter()
            .filter(|action| !action.accelerators.is_empty())
            .filter_map(|action| self.rules.catalog.iter().find(|row| row.action == action.action).map(|row| (row.about, of_command(GnomeCommand::Catalog(row.action), &action.label))))
            .collect();
        supplied.extend(self.keys_of_lists(plan).into_iter().map(|item| (ActionGroupAbout::Selection, item)));

        for group in in_order {
            let Some(row) = self.rules.groups.iter().find(|row| row.about == group.about).copied() else {
                self.unanswered(DeclaredRef::Group(group.id), "the table of groups has no row for what it is about: restore the row");
                continue;
            };
            self.record(DeclaredRef::Group(group.id), &row.rule);

            let title = match group.noun {
                Some(noun) if row.noun_is_better => PlanLabel { access_key: None, ..self.heading(noun) },
                _ => wording::words(row.shortcuts_title),
            };
            let mut items: Vec<GnomeShortcutsItem> = plan
                .actions
                .iter()
                .filter(|action| !action.accelerators.is_empty())
                .filter(|action| self.action(action.name.id).is_some_and(|declared| declared.group == group.id))
                .map(|action| of_command(GnomeCommand::Action(action.name), &action.label))
                .collect();
            items.extend(supplied.extract_if(.., |(about, _)| *about == group.about).map(|(_, item)| item));
            put(title, items);
        }
        for (about, item) in supplied {
            let title = self.rules.groups.iter().find(|row| row.about == about).map_or("General", |row| row.shortcuts_title);
            put(wording::words(title), vec![item]);
        }

        GnomeShortcutsDialogPlan { sections: sections.into(), because: self.rules.shortcuts_dialog.because() }
    }

    /// Once, whatever number of lists there is.
    fn keys_of_lists(&self, plan: &GnomePlan) -> Vec<GnomeShortcutsItem> {
        let lists: Vec<_> = (plan.windows.iter().flat_map(|window| window.parts.iter()))
            .filter_map(|part| if let GnomePartRealisation::ColumnView(list) = &part.realised_as { Some(list) } else { None })
            .collect();
        let of_a_list = |row: &GnomeListKeyRule| {
            let list = lists.iter().find(|list| match row.had {
                GnomeListKeyOccasion::Always => true,
                GnomeListKeyOccasion::WhereAllCanBeSelected => self.action_with_role(StandardActionRole::SelectAll).is_none(),
                GnomeListKeyOccasion::WhereAContextMenu => list.context_menu.is_some(),
            })?;
            let label = match row.words {
                Some(words) => wording::words(words),
                None => plan.actions.iter().find(|action| action.name.id == list.activation)?.label.clone(),
            };
            Some(GnomeShortcutsItem {
                title: PlanLabel { ellipsis: false, access_key: None, ..label },
                keys: GnomeShortcutKeys::OfTheList { accelerators: row.accelerators.iter().map(|&keys| GnomeAccelerator(Cow::Borrowed(keys))).collect(), because: row.rule.because() },
            })
        };
        self.rules.list_keys.iter().filter_map(of_a_list).collect()
    }

    fn jobs(&mut self) -> Vec<GnomeJobPlan> {
        let rules = &self.rules.jobs;
        let mut jobs = Vec::new();
        for operation in self.definition.operations.iter().filter(|operation| is_offered(operation.offered_on)) {
            let OperationRuns::AsJob { activity, act, doubts, .. } = operation.runs else { continue };
            self.record(DeclaredRef::Operation(operation.id), &rules.button.rule);
            jobs.push(GnomeJobPlan {
                operation: operation.id,
                activity: PlanLabel { access_key: None, ..self.heading(activity) },
                act: PlanLabel { access_key: None, ..self.heading(act) },
                go_on: self.go_on(doubts),
                with_window: rules.with_window.clone(),
                without_window: rules.without_window.clone(),
                because: rules.button.rule.because(),
            });
        }
        jobs
    }

    /// The button that goes on although it is too much. Its access key gives way to that of the button beside it, which is the
    /// same in every such question (0051 section 3).
    fn go_on(&self, doubts: OperationJobDoubts) -> Option<PlanLabel> {
        let OperationJobDoubts::MayAsk { go_on } = doubts else { return None };
        let mut go_on = self.heading(go_on);
        let dialog = &self.rules.job_questions.go_ahead.node.dialog;
        let mut others: Vec<PlanLabel> = dialog.responses.iter().filter(|response| response.answer != GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::GoAhead)).map(|response| response.label.clone()).collect();
        let mut buttons: Vec<&mut PlanLabel> = others.iter_mut().collect();
        buttons.push(&mut go_on);
        wording::give_access_keys(&mut buttons, self.definition.phrases);
        Some(go_on)
    }

    /// 0054 section 2: whoever wants another order passes another table.
    fn job_line(&self) -> PlanJobLineOrder {
        let steps = self.rules.jobs.line.iter().map(|row| PlanJobLineStep { circumstance: row.circumstance, answer: row.answer, because: row.rule.because() });
        PlanJobLineOrder { steps: steps.collect() }
    }

    fn job_presentation(&self) -> GnomeJobPresentationPlan {
        let rules = &self.rules.jobs;
        GnomeJobPresentationPlan {
            one: wording::words(rules.words.one),
            several: wording::words(rules.words.several),
            waiting: wording::words(rules.words.waiting),
            ended: rules.ended.clone(),
            row: GnomeJobRowPlan { line: self.job_line(), ..rules.row.node.clone() },
            toast: rules.toast.node.clone(),
            not_done: rules.not_done.node.clone(),
            report: rules.report.node.clone(),
            leftover: rules.leftover.node.clone(),
            notification: rules.notification.node.clone(),
            window: rules.window.node.clone(),
            inhibit: rules.inhibit.node.clone(),
            because: rules.words.rule.because(),
        }
    }

    fn job_questions(&self) -> GnomeJobQuestionsPlan {
        let rules = &self.rules.job_questions;
        GnomeJobQuestionsPlan {
            name_taken: rules.name_taken.node.clone(),
            name_taken_by_a_folder: rules.name_taken_by_a_folder.node.clone(),
            password: rules.password.node.clone(),
            entry_failed: rules.entry_failed.node.clone(),
            go_ahead: rules.go_ahead.node.clone(),
            window_asked_to_close: rules.window_asked_to_close.node.clone(),
        }
    }

    fn automation(&mut self) -> GnomeAutomationPlan {
        // An element of a D-Bus name takes no "-", and an application id should have
        // none (<https://docs.gtk.org/gio/type_func.Application.id_is_valid.html>).
        let id = self.definition.identity.id.replace('-', "_");
        let rule = self.rules.automation;
        let mut methods = Vec::new();
        for operation in self.definition.operations.iter().filter(|operation| is_offered(operation.offered_on)) {
            if let OperationScripting::Scripted { .. } = operation.scripting {
                self.record(DeclaredRef::Operation(operation.id), &rule);
                methods.push(GnomeDbusMethod { operation: operation.id, member: Cow::Owned(camel_case(operation.id.0)) });
            }
        }
        GnomeAutomationPlan {
            interface: Cow::Owned(format!("{id}1")),
            object_path: Cow::Owned(format!("/{}", id.replace('.', "/"))),
            methods: methods.into(),
            because: rule.because(),
        }
    }
}

pub(crate) fn role_of(action: &ActionDeclaration) -> Option<StandardActionRole> {
    match action.naming {
        ActionNaming::Standard(role) => Some(role),
        ActionNaming::Named { .. } => None,
    }
}

/// Whether its job goes on when its document closes (0027 item 1).
pub(crate) fn outlives_windows(operation: &OperationDeclaration) -> bool {
    matches!(operation.runs, OperationRuns::AsJob { serves: OperationJobServes::ThePerson, .. })
}

pub(crate) fn lists(relevances: &[ActionRelevance], action: ActionId) -> bool {
    relevances.iter().any(|relevance| relevance.action == action)
}

fn filter_of(browser: &BrowserSceneDeclaration) -> Option<PartId> {
    browser.filter.filter(|filter| is_offered(filter.offered_on)).map(|filter| filter.id)
}

/// The drag out of a browser's collection, where both are offered.
pub(crate) fn takes_out(browser: &BrowserSceneDeclaration) -> Option<diogenes_ui_model::DragOutDeclaration> {
    browser.collection.drag_out.filter(|drag| is_offered(drag.offered_on) && is_offered(browser.collection.offered_on))
}

/// `add-specimens` as a D-Bus member: `AddSpecimens`.
fn camel_case(wire_id: &str) -> String {
    let words = wire_id.split('-').map(|word| {
        let mut letters = word.chars();
        letters.next().map(|first| first.to_ascii_uppercase().to_string() + letters.as_str()).unwrap_or_default()
    });
    words.collect()
}

/// Keys as `gtk_accelerator_parse` reads them.
fn accelerator(intent: ShortcutIntent) -> Option<String> {
    let mut keys = String::new();
    for (is_held, modifier) in [(intent.shift, "<Shift>"), (intent.primary, "<Control>"), (intent.alternate, "<Alt>")] {
        if is_held {
            keys.push_str(modifier);
        }
    }
    keys.push_str(&key_name(intent.key)?);
    Some(keys)
}

/// GDK's name for a key (<https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gdk/gdkkeysyms.h>).
fn key_name(key: ShortcutKey) -> Option<String> {
    let name = match key {
        ShortcutKey::Character(letter) if letter.is_ascii_alphanumeric() => return Some(letter.to_ascii_lowercase().to_string()),
        ShortcutKey::Function(number) => return Some(format!("F{number}")),
        ShortcutKey::Character(',') => "comma",
        ShortcutKey::Character('.') => "period",
        ShortcutKey::Character('/') => "slash",
        ShortcutKey::Character('?') => "question",
        ShortcutKey::Character('+') => "plus",
        ShortcutKey::Character('-') => "minus",
        ShortcutKey::Character('=') => "equal",
        ShortcutKey::Character(_) => return None,
        ShortcutKey::Return => "Return",
        ShortcutKey::Space => "space",
        ShortcutKey::Delete => "Delete",
        ShortcutKey::ArrowUp => "Up",
        ShortcutKey::ArrowDown => "Down",
        ShortcutKey::ArrowLeft => "Left",
        ShortcutKey::ArrowRight => "Right",
    };
    Some(name.to_owned())
}
