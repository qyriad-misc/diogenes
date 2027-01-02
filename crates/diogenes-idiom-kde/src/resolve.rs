//! Applying the tables to a definition. Every choice made here is a row's; what is
//! code is only how the rows are looked up and in what order things are put.

mod asking;
mod columns;
mod settings;
mod window;

pub(crate) use window::{our_menu_entry, our_tool_bar_action};

use std::borrow::Cow;

use diogenes_plan::kde::{
    KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeAutomationPlan, KdeCatalogActionMaker, KdeCatalogActionPlan, KdeCustomAction, KdeDbusMethod,
    KdeEmptyStartPlan, KdeIconName, KdeJobPlan, KdeKeySequence, KdeLogPlan, KdePlan, KdeQuitFromOutsidePlan, KdeStandardAction, KdeWithoutASelectionPlan,
};
use diogenes_plan::{IdiomDiagnostic, IdiomResolution, IdiomRuleId, PlanCasing, PlanLabel, SettingDefaultPlan};
use diogenes_ui_hints::{OperationConsequence, OperationReversal, SemanticIcon, ShortcutIntent, ShortcutKey, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, ActionNaming, AppDefinition, BrowserSceneDeclaration, CollectionId, DeclaredRef, OperationDeclaration, OperationId,
    OperationJobDoubts, OperationRuns, OperationScripting, OperationTarget, ParamBinding, ParamBindingEntry, ParamConstant, ParamDefault, ParamType, PartId, PhraseKey, Platform, PlatformSet, Presentable, SceneDeclaration, SceneId,
};

use crate::overrides::KdeOverride;
use crate::rules::*;
use crate::{undeclared, wording};

const HERE: Platform = Platform::Kde;

pub(crate) fn is_offered(offered_on: PlatformSet) -> bool {
    offered_on.contains(HERE)
}

/// Two actions that do the same, one to what is selected and one to everything.
#[derive(Debug, Clone, Copy)]
struct KdeSelectionTwin<'a> {
    on_selection: &'a ActionDeclaration,
    everything: &'a ActionDeclaration,
    /// The keys that the author had in mind for everything.
    intent: ShortcutIntent,
    /// In what is selected.
    collection: CollectionId,
}

/// Everything known while a plan is being made.
#[derive(Debug)]
pub(crate) struct KdeResolver<'a> {
    pub(crate) definition: &'a AppDefinition,
    pub(crate) rules: &'a KdeIdiomRules,
    /// Which rule decided something about which declared thing, by leaving it out
    /// as well as by putting it somewhere. What an override's `supersedes` is held
    /// against, and the reason an override can bring back what a rule left out.
    decided: Vec<(DeclaredRef, IdiomRuleId)>,
    pub(crate) diagnostics: Vec<IdiomDiagnostic>,
}

pub(crate) fn resolve(definition: &AppDefinition, rules: &KdeIdiomRules, overrides: &[KdeOverride]) -> IdiomResolution<KdePlan> {
    let mut resolver = KdeResolver { definition, rules, decided: Vec::new(), diagnostics: Vec::new() };

    let mut plan = resolver.plan();
    for change in overrides {
        resolver.supersede(&mut plan, change);
    }
    resolver.settle_hamburger_menus(&mut plan);

    resolver.diagnostics.extend(undeclared::wording_in(&plan, definition));
    IdiomResolution { plan, diagnostics: resolver.diagnostics }
}

/// What every action and catalog action of the plan is called: the window's
/// `KActionCollection`.
pub(crate) fn collection_of(actions: &[KdeActionPlan], catalog: &[KdeCatalogActionPlan]) -> Vec<KdeActionName> {
    actions.iter().map(|action| action.name.clone()).chain(catalog.iter().map(|action| action.name.clone())).collect()
}

impl<'a> KdeResolver<'a> {
    fn plan(&mut self) -> KdePlan {
        let mut actions = self.actions();
        self.do_it_to_the_selection_else_to_everything(&mut actions);
        self.drop_twins_down(&mut actions);
        let catalog_actions = self.catalog_actions(&actions);
        let windows = self.windows(&actions, &catalog_actions);

        KdePlan {
            empty_start: self.empty_start(),
            gathering: self.gathering(&actions).into(),
            consequences: self.consequences().into(),
            questions: self.questions().into(),
            jobs: self.jobs().into(),
            job_questions: self.job_questions(),
            job_line: self.job_line(),
            queued: self.queued(),
            making_folders: self.rules.making_folders.node.clone(),
            cleaning_up: wording::words(self.rules.cleaning_up),
            job_endings: self.rules.job_endings.node.clone(),
            not_done: self.rules.not_done.node.clone(),
            refusals: self.refusals(),
            settings: self.settings(),
            row_in_doubt: self.rules.row_in_doubt.node.clone(),
            spelled_name: self.rules.spelled_name.node.clone(),
            log: KdeLogPlan { category: self.definition.identity.id.into(), because: self.rules.log.because() },
            setting_defaults: self.setting_defaults().into(),
            quit_with_jobs: self.quit_with_jobs(&actions, &catalog_actions),
            quit_from_outside: KdeQuitFromOutsidePlan {
                asks_before_closing_several: self.rules.quit_from_outside.asks_before_closing_several,
                because: self.rules.quit_from_outside.rule.because(),
            },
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

    pub(crate) fn offered_operations(&self) -> impl Iterator<Item = &'a OperationDeclaration> + use<'a> {
        self.definition.operations.iter().filter(|operation| is_offered(operation.offered_on))
    }

    pub(crate) fn operation(&self, id: OperationId) -> Option<&'a OperationDeclaration> {
        self.offered_operations().find(|operation| operation.id == id)
    }

    /// What an action performs, if it performs anything.
    pub(crate) fn performed(&self, action: &ActionDeclaration) -> Option<&'a OperationDeclaration> {
        match action.effect {
            ActionEffect::Performs { operation, .. } => self.operation(operation),
            _ => None,
        }
    }

    pub(crate) fn browsers(&self) -> impl Iterator<Item = &'a BrowserSceneDeclaration> + use<'a> {
        self.definition.scenes.iter().filter_map(|scene| match scene {
            SceneDeclaration::Browser(browser) if is_offered(browser.offered_on) => Some(browser),
            _ => None,
        })
    }

    // ---- keeping account --------------------------------------------------------

    pub(crate) fn record(&mut self, subject: DeclaredRef, rule: &KdeRule) {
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

    /// A phrase as KDE writes a command, a menu, a column header or a title.
    ///
    /// Its author's access key goes with it. Where there is none, or two of one menu
    /// have the same, `KAcceleratorManager` chooses.
    pub(crate) fn title(&self, key: PhraseKey) -> PlanLabel {
        let access_key = self.definition.phrases.iter().find(|phrase| phrase.key == key).and_then(|phrase| phrase.access_key);
        PlanLabel { access_key, ..PlanLabel::phrase(key, self.rules.wording.titles.0) }
    }

    /// The same for what is shown and not pressed.
    pub(crate) fn plain_title(&self, key: PhraseKey) -> PlanLabel {
        PlanLabel { access_key: None, ..self.title(key) }
    }

    /// The words of a phrase, for a text that has more words.
    pub(crate) fn text(&self, key: PhraseKey, casing: PlanCasing) -> String {
        diogenes_plan::render_label(&PlanLabel::phrase(key, casing), self.definition.phrases)
    }

    // ---- actions ------------------------------------------------------------------

    fn actions(&mut self) -> Vec<KdeActionPlan> {
        let mut given = Vec::new();
        self.offered_actions().map(|action| self.action_plan(action, &mut given)).collect()
    }

    /// `given`: the shortcuts that earlier actions of ours have.
    fn action_plan(&mut self, action: &'a ActionDeclaration, given: &mut Vec<String>) -> KdeActionPlan {
        let subject = DeclaredRef::Action(action.id);
        // Until a standard action's own takes its place.
        let mut name: &'static str = action.id.0;
        let mut description = None;

        let (made_by, rule) = match action.naming {
            ActionNaming::Standard(role) => match self.role_row(role) {
                Some(row) => {
                    let (is, rule) = self.role_action(action, row);
                    description = row.description.map(wording::words);
                    match is {
                        KdeRoleAction::KStandardAction(standard) => {
                            name = standard_action_name(standard);
                            (KdeActionMaker::KStandardAction(standard), rule)
                        }
                        KdeRoleAction::HelpMenu(from_the_help_menu) => {
                            name = from_the_help_menu;
                            (KdeActionMaker::HelpMenu, rule)
                        }
                        KdeRoleAction::Ours { words, access_key, icon, shortcuts } => {
                            let label = PlanLabel { ellipsis: action.asks(), access_key: Some(access_key), ..wording::words(words) };
                            let shortcuts = shortcuts.iter().map(|&keys| keys.to_owned()).collect();
                            (custom(label, Some(icon), shortcuts), rule)
                        }
                    }
                }
                None => {
                    self.unanswered(subject, "the table of standard roles has no row for its role, so it has no name: restore the row");
                    (custom(wording::words(""), None, Vec::new()), self.rules.named_action)
                }
            },
            ActionNaming::Named { phrase, icon, shortcut } => {
                let icon = self.icon(subject, icon);
                let (shortcuts, rule) = match shortcut {
                    Some(intent) => self.shortcuts_for(intent, given),
                    None => (Vec::new(), self.rules.named_action),
                };
                let ellipsis = self.rules.wording.ellipsis;
                self.record(subject, &ellipsis);
                (custom(PlanLabel { ellipsis: action.asks(), ..self.title(phrase) }, icon, shortcuts), rule)
            }
        };
        if let KdeActionMaker::Custom(custom) = &made_by {
            given.extend(custom.default_shortcuts.iter().map(|keys| keys.0.to_string()));
        }
        self.record(subject, &rule);

        KdeActionPlan {
            action: action.id,
            name: KdeActionName(Cow::Borrowed(name)),
            effect: self.action_effect(action, &made_by),
            made_by,
            description,
            because: rule.because(),
        }
    }

    pub(crate) fn role_row(&self, role: StandardActionRole) -> Option<KdeRoleRule> {
        self.rules.roles.iter().find(|row| row.role == role).copied()
    }

    /// KDE has two commands where the vocabulary has one: "Delete" is for good, and
    /// "Move to Trash" is not.
    fn role_action(&self, action: &ActionDeclaration, row: KdeRoleRule) -> (KdeRoleAction, KdeRule) {
        let is_recoverable = self
            .performed(action)
            .is_some_and(|operation| operation.consequence == OperationConsequence::Destructive { reversal: OperationReversal::RecoverableFromTrash });
        if row.role == StandardActionRole::Delete && is_recoverable {
            return (KdeRoleAction::KStandardAction(KdeStandardAction::MoveToTrash), self.rules.delete_to_trash);
        }
        (row.is, row.rule)
    }

    /// The keys an author had in mind, unless KDE has another use for them.
    fn shortcuts_for(&self, intent: ShortcutIntent, given: &[String]) -> (Vec<String>, KdeRule) {
        let has_a_modifier = intent.primary || intent.shift || intent.alternate;
        if matches!(intent.key, ShortcutKey::Function(_)) && !has_a_modifier {
            return (Vec::new(), self.rules.no_bare_function_keys);
        }
        let keys = key_sequence(intent);
        let taken = &self.rules.taken_shortcuts;
        if taken.taken.iter().any(|(taken, _)| *taken == keys) || given.contains(&keys) {
            return (Vec::new(), taken.rule);
        }
        (vec![keys], self.rules.named_action)
    }

    /// Has the action on the selection do its twin while nothing is selected, and gives it the
    /// twin's keys.
    fn do_it_to_the_selection_else_to_everything(&mut self, actions: &mut [KdeActionPlan]) {
        let Some(rule) = self.rules.selection_else_everything else { return };
        for KdeSelectionTwin { on_selection, everything, intent, collection } in self.selection_twins() {
            let given: Vec<String> = actions.iter().filter_map(custom_of).flat_map(|custom| custom.default_shortcuts.iter()).map(|keys| keys.0.to_string()).collect();
            // Where the author had Shift in mind already there are none left.
            let with_shift = if intent.shift { Vec::new() } else { self.shortcuts_for(ShortcutIntent { shift: true, ..intent }, &given).0 };
            let without_a_selection = KdeWithoutASelectionPlan { collection, does: everything.id, because: rule.because() };
            let mut keys = Cow::Borrowed(&[][..]);
            for (declared, does_another) in [(everything, None), (on_selection, Some(without_a_selection))] {
                let Some(planned) = actions.iter_mut().find(|planned| planned.action == declared.id) else { continue };
                let KdeActionMaker::Custom(custom) = &mut planned.made_by else { continue };
                keys = std::mem::replace(&mut custom.default_shortcuts, if does_another.is_some() { keys } else { key_sequences(with_shift.clone()) });
                custom.without_a_selection = does_another;
                planned.because = rule.because();
                self.record(DeclaredRef::Action(declared.id), &rule);
            }
        }
    }

    /// Each action that does something to everything, whose keys its author thought of and that are
    /// free here, with the first that does the same to what is selected.
    fn selection_twins(&self) -> Vec<KdeSelectionTwin<'a>> {
        let twin_of = |everything: &'a ActionDeclaration| {
            let ActionNaming::Named { shortcut: Some(intent), .. } = everything.naming else { return None };
            if self.shortcuts_for(intent, &[]).0.is_empty() {
                return None;
            }
            self.offered_actions().find_map(|on_selection| {
                let collection = self.does_the_same_to_the_selection(on_selection, everything)?;
                Some(KdeSelectionTwin { on_selection, everything, intent, collection })
            })
        };
        self.offered_actions().filter_map(twin_of).collect()
    }

    /// The collection whose selection `this` is done to, if that is all that sets it apart from
    /// `other`: the same operation, and every other parameter from the same place.
    fn does_the_same_to_the_selection(&self, this: &ActionDeclaration, other: &ActionDeclaration) -> Option<CollectionId> {
        // One with keys of its own has its author's word that it is a command by itself.
        let ActionNaming::Named { shortcut: None, .. } = this.naming else { return None };
        let (ActionEffect::Performs { operation, bindings }, ActionEffect::Performs { operation: others, bindings: other_bindings }) = (this.effect, other.effect) else { return None };
        let operation = self.operation(operation).filter(|_| operation == others)?;
        // Not to be bound is to have the default.
        let binding_of = |bindings: &[ParamBindingEntry], param| bindings.iter().find(|entry| entry.param == param).map_or(ParamBinding::Default, |entry| entry.binding);
        let mut differing = operation.params.iter().filter(|param| binding_of(bindings, param.id) != binding_of(other_bindings, param.id));
        let (Some(param), None) = (differing.next(), differing.next()) else { return None };
        // Only the value itself says "everything": a default may be anything, and one that the app works
        // out says what it is to people alone (0042 section 6).
        let others = match (binding_of(other_bindings, param.id), param.default) {
            (ParamBinding::Fixed(constant), _) | (ParamBinding::Default, ParamDefault::Fixed(constant)) => Some(constant),
            _ => None,
        };
        match (param.value, binding_of(bindings, param.id), others) {
            (ParamType::Entries { of }, ParamBinding::CurrentSelection, Some(ParamConstant::Everything)) => Some(of),
            _ => None,
        }
    }

    pub(crate) fn icon(&mut self, subject: DeclaredRef, intent: SemanticIcon) -> Option<&'static str> {
        let row = self.rules.icons.iter().find(|row| row.intent == intent).copied();
        match row {
            Some(row) => self.record(subject, &row.rule),
            None => self.unanswered(subject, "the table of icons has no row for its icon: restore the row"),
        }
        row.map(|row| row.icon)
    }

    fn action_effect(&mut self, action: &ActionDeclaration, made_by: &KdeActionMaker) -> KdeActionEffect {
        let subject = DeclaredRef::Action(action.id);
        if *made_by == KdeActionMaker::HelpMenu {
            return KdeActionEffect::FrameworkHandles;
        }
        match action.effect {
            ActionEffect::Performs { .. } | ActionEffect::Toggles(_) | ActionEffect::TogglesSetting(_) => KdeActionEffect::StoreOnly,
            ActionEffect::Presents(Presentable::About) => {
                self.unanswered(subject, "KDE's Help menu makes the action that shows who made an app: give this one the standard role About");
                KdeActionEffect::StoreOnly
            }
            ActionEffect::Presents(Presentable::Settings) => KdeActionEffect::ShowConfigDialog,
            ActionEffect::Presents(Presentable::Scene(scene)) => KdeActionEffect::ShowWindow(scene),
            ActionEffect::RoleDefined => match role_of(action) {
                Some(role) if let Some(effect) = self.role_row(role).and_then(|row| row.effect) => effect,
                Some(StandardActionRole::Find) => match self.browsers().find_map(filter_of) {
                    Some(part) => KdeActionEffect::ShowFilterBar(part),
                    None => {
                        self.unanswered(subject, "it searches, and no scene offered here has a filter part: declare one, or withhold the action");
                        KdeActionEffect::StoreOnly
                    }
                },
                Some(StandardActionRole::SelectAll) => match self.browsers().find(|browser| is_offered(browser.collection.offered_on)) {
                    Some(browser) => KdeActionEffect::SelectAll(browser.collection.collection),
                    None => {
                        self.unanswered(subject, "it selects everything, and no scene offered here has a collection: withhold the action");
                        KdeActionEffect::StoreOnly
                    }
                },
                _ => {
                    self.unanswered(subject, "its role has no effect of its own on KDE: give it an effect");
                    KdeActionEffect::StoreOnly
                }
            },
        }
    }

    // ---- what KDE supplies ----------------------------------------------------------

    fn catalog_actions(&mut self, actions: &[KdeActionPlan]) -> Vec<KdeCatalogActionPlan> {
        // All of these are a window's with menus.
        if self.browsers().next().is_none() {
            return Vec::new();
        }
        let mut catalog = Vec::new();
        for row in self.rules.catalog.iter() {
            if let Some(declared) = actions.iter().find(|action| action.name.0 == row.name) {
                // Two actions of one name are one, and the second replaces the first.
                if declared.name.0 == declared.action.0 {
                    self.unanswered(
                        DeclaredRef::Action(declared.action),
                        "KDE has an action of that name in every window, and a collection can hold only one: give it another wire id",
                    );
                }
                continue;
            }
            let is_there = match row.supplied {
                KdeCatalogOccasion::Always => true,
                KdeCatalogOccasion::WithAnIssueTracker => !self.definition.identity.issue_tracker.is_empty(),
                KdeCatalogOccasion::WithTabs => self.browsers().any(|browser| self.housing_row(browser).is_some_and(|row| row.tabs.is_some())),
                KdeCatalogOccasion::WithAnInfoPanel => self.browsers().any(|browser| browser.detail.is_some_and(|detail| is_offered(detail.offered_on))),
                KdeCatalogOccasion::OnlyIfDeclared => false,
            };
            if !is_there {
                continue;
            }
            let mut made_by = row.made_by.clone();
            let is_yielded_to = |action: &KdeActionPlan| row.yields_keys_to.is_some_and(|standard| action.made_by == KdeActionMaker::KStandardAction(standard));
            if let KdeCatalogActionMaker::Custom(custom) = &mut made_by
                && actions.iter().any(is_yielded_to)
            {
                custom.default_shortcuts = Cow::Borrowed(&[]);
            }
            catalog.push(KdeCatalogActionPlan { name: KdeActionName(Cow::Borrowed(row.name)), made_by, effect: row.effect, category: None, because: row.rule.because() });
        }
        for command in self.column_commands() {
            if let Some(declared) = actions.iter().find(|action| action.name == command.name) {
                self.unanswered(
                    DeclaredRef::Action(declared.action),
                    "the commands that arrange a list have one of that name, and a collection can hold only one: give it another wire id",
                );
            }
            catalog.push(command);
        }
        catalog
    }

    // ---- the whole app -----------------------------------------------------------------

    fn empty_start(&mut self) -> KdeEmptyStartPlan {
        // The first browser, and failing that whatever window there is.
        let first = self.browsers().map(|browser| browser.id).next().or_else(|| {
            let mut offered = self.definition.scenes.iter().filter(|scene| is_offered(scene.offered_on()));
            offered.next().map(SceneDeclaration::id)
        });
        let rule = self.rules.empty_start;
        let window = match first {
            Some(scene) => {
                self.record(DeclaredRef::Scene(scene), &rule);
                scene
            }
            None => {
                self.diagnostics.push(IdiomDiagnostic::NoWindow);
                SceneId("")
            }
        };
        KdeEmptyStartPlan { window, because: rule.because() }
    }

    fn jobs(&mut self) -> Vec<KdeJobPlan> {
        let rules = &self.rules.jobs;
        let mut jobs = Vec::new();
        for operation in self.offered_operations() {
            let OperationRuns::AsJob { activity, act, doubts, .. } = operation.runs else { continue };
            self.record(DeclaredRef::Operation(operation.id), &rules.rule);
            jobs.push(KdeJobPlan {
                operation: operation.id,
                activity: self.plain_title(activity),
                act: self.plain_title(act),
                go_on: self.go_on(doubts),
                about_label: self.noun_for_worked_on(operation),
                destination_label: wording::words(rules.destination),
                with_window: rules.with_window.clone(),
                without_window: rules.without_window.clone(),
                reports_progress_immediately: rules.reports_progress_immediately,
                because: rules.rule.because(),
            });
        }
        jobs
    }

    /// The button that goes on although it is too much. That of "Cancel" beside it is KDE's own, with KDE's letter, and so this one's gives way
    /// (0051 section 3).
    fn go_on(&self, doubts: OperationJobDoubts) -> Option<PlanLabel> {
        match doubts {
            OperationJobDoubts::Never => None,
            OperationJobDoubts::MayAsk { go_on } => Some(wording::giving_way(self.title(go_on), wording::LETTER_OF_CANCEL, self.definition.phrases)),
        }
    }

    /// What the thing an operation works on is called: its kind's noun, or the only kind's
    /// there is.
    fn noun_for_worked_on(&self, operation: &OperationDeclaration) -> PlanLabel {
        let mut kinds = self.definition.documents.iter().filter(|kind| is_offered(kind.offered_on));
        let kind = match operation.target {
            OperationTarget::Document(id) | OperationTarget::DocumentOrFiles(id) => kinds.find(|kind| kind.id == id),
            OperationTarget::Application => kinds.next().filter(|_| kinds.next().is_none()),
        };
        kind.map_or_else(|| wording::words(self.rules.jobs.about), |kind| self.plain_title(kind.noun.one))
    }

    fn automation(&mut self) -> KdeAutomationPlan {
        // An element of a D-Bus name takes no "-"
        // (<https://dbus.freedesktop.org/doc/dbus-specification.html#message-protocol-names-interface>).
        let interface = self.definition.identity.id.replace('-', "_");
        let object_path = format!("/{}", interface.rsplit('.').next().unwrap_or_default());
        let rule = self.rules.automation;
        let mut methods = Vec::new();
        for operation in self.offered_operations() {
            if let OperationScripting::Scripted { .. } = operation.scripting {
                self.record(DeclaredRef::Operation(operation.id), &rule);
                methods.push(KdeDbusMethod { operation: operation.id, member: Cow::Owned(lower_camel_case(operation.id.0)) });
            }
        }
        KdeAutomationPlan { interface: interface.into(), object_path: object_path.into(), methods: methods.into(), because: rule.because() }
    }
}

fn custom_of(planned: &KdeActionPlan) -> Option<&KdeCustomAction> {
    match &planned.made_by {
        KdeActionMaker::Custom(custom) => Some(custom),
        KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
    }
}

fn key_sequences(keys: Vec<String>) -> Cow<'static, [KdeKeySequence]> {
    keys.into_iter().map(|keys| KdeKeySequence(Cow::Owned(keys))).collect::<Vec<_>>().into()
}

fn custom(label: PlanLabel, icon: Option<&'static str>, shortcuts: Vec<String>) -> KdeActionMaker {
    KdeActionMaker::Custom(KdeCustomAction {
        label,
        icon: icon.map(|name| KdeIconName(Cow::Borrowed(name))),
        default_shortcuts: key_sequences(shortcuts),
        // Which depends on what other actions there are: `do_it_to_the_selection_else_to_everything`.
        without_a_selection: None,
        // Which depends on what else is on the toolbar: `drop_twins_down`.
        tool_bar_menu: None,
    })
}

pub(crate) fn role_of(action: &ActionDeclaration) -> Option<StandardActionRole> {
    match action.naming {
        ActionNaming::Standard(role) => Some(role),
        ActionNaming::Named { .. } => None,
    }
}

fn filter_of(browser: &BrowserSceneDeclaration) -> Option<PartId> {
    browser.filter.filter(|filter| is_offered(filter.offered_on)).map(|filter| filter.id)
}

/// `add-specimens` as a member of a KDE interface: `addSpecimens`.
fn lower_camel_case(wire_id: &str) -> String {
    let mut words = wire_id.split('-');
    let first = words.next().unwrap_or_default().to_owned();
    words.fold(first, |member, word| {
        let mut letters = word.chars();
        member + &letters.next().map(|first| first.to_ascii_uppercase().to_string() + letters.as_str()).unwrap_or_default()
    })
}

/// Keys as `QKeySequence::PortableText` writes them, its modifiers in its order
/// (`QKeySequencePrivate::encodeString`; `Ctrl++` is the plus key).
fn key_sequence(intent: ShortcutIntent) -> String {
    let mut keys = String::new();
    for (is_held, modifier) in [(intent.primary, "Ctrl+"), (intent.alternate, "Alt+"), (intent.shift, "Shift+")] {
        if is_held {
            keys.push_str(modifier);
        }
    }
    match intent.key {
        ShortcutKey::Character(letter) => keys.extend(letter.to_uppercase()),
        ShortcutKey::Function(number) => keys.push_str(&format!("F{number}")),
        ShortcutKey::Return => keys.push_str("Return"),
        ShortcutKey::Space => keys.push_str("Space"),
        ShortcutKey::Delete => keys.push_str("Del"),
        ShortcutKey::ArrowUp => keys.push_str("Up"),
        ShortcutKey::ArrowDown => keys.push_str("Down"),
        ShortcutKey::ArrowLeft => keys.push_str("Left"),
        ShortcutKey::ArrowRight => keys.push_str("Right"),
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_written_as_qt_writes_them() {
        let keys = |primary, alternate, shift, key| key_sequence(ShortcutIntent { primary, shift, alternate, key });
        assert_eq!(keys(true, false, true, ShortcutKey::Character('e')), "Ctrl+Shift+E");
        assert_eq!(keys(true, true, true, ShortcutKey::Delete), "Ctrl+Alt+Shift+Del");
        assert_eq!(keys(true, false, false, ShortcutKey::Character('+')), "Ctrl++");
        assert_eq!(keys(false, false, true, ShortcutKey::Function(5)), "Shift+F5");
    }

    #[test]
    fn a_member_begins_small() {
        assert_eq!(lower_camel_case("add-specimens"), "addSpecimens");
        assert_eq!(lower_camel_case("open"), "open");
    }
}
