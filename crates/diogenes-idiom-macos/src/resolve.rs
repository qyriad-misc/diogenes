//! Applying the tables to a definition. Every choice made here is a row's; what is
//! code is only how the rows are looked up and in what order things are put.

mod asking;
mod automation;
mod columns;
mod menu_bar;
mod settings;
mod window;

pub(crate) use window::{has_inspector, toolbar_item};

use std::borrow::Cow;

use diogenes_plan::macos::{
    MacosActionEffect, MacosActionPlan, MacosActionSelector, MacosEmptyStart, MacosEmptyStartPlan, MacosGatheringPanel, MacosGatheringPlan, MacosJobPlan,
    MacosJobPresentationPlan, MacosJobRowPlan, MacosJobQuestionsPlan, MacosKeyEquivalent, MacosPlan, MacosSymbolName,
};
use diogenes_plan::{IdiomDiagnostic, IdiomResolution, IdiomRuleId, PlanJobLineOrder, PlanJobLineStep, PlanLabel, SettingDefaultPlan};
use diogenes_ui_hints::{SemanticIcon, ShortcutIntent, ShortcutKey, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionId, ActionNaming, AppDefinition, BrowserSceneDeclaration, DeclaredRef, FactSheetSceneDeclaration,
    OperationDeclaration, OperationId, OperationJobDoubts, OperationRuns, PartId, PhraseKey, Platform, PlatformSet, Presentable, SceneDeclaration,
};

use crate::overrides::MacosOverride;
use crate::rules::*;
use crate::{undeclared, wording};

const HERE: Platform = Platform::Macos;

pub(crate) fn is_offered(offered_on: PlatformSet) -> bool {
    offered_on.contains(HERE)
}

/// Everything known while a plan is being made.
#[derive(Debug)]
pub(crate) struct MacosResolver<'a> {
    pub(crate) definition: &'a AppDefinition,
    pub(crate) rules: &'a MacosIdiomRules,
    /// Which rule decided something about which declared thing, by leaving it out
    /// as well as by putting it somewhere. What an override's `supersedes` is held
    /// against, and the reason an override can bring back what a rule left out.
    decided: Vec<(DeclaredRef, IdiomRuleId)>,
    pub(crate) diagnostics: Vec<IdiomDiagnostic>,
}

pub(crate) fn resolve(definition: &AppDefinition, rules: &MacosIdiomRules, overrides: &[MacosOverride]) -> IdiomResolution<MacosPlan> {
    let mut resolver = MacosResolver { definition, rules, decided: Vec::new(), diagnostics: Vec::new() };

    let mut plan = resolver.plan();
    for change in overrides {
        resolver.supersede(&mut plan, change);
    }
    resolver.diagnostics.extend(undeclared::wording_in(&plan, definition));
    IdiomResolution { plan, diagnostics: resolver.diagnostics }
}

impl<'a> MacosResolver<'a> {
    fn plan(&mut self) -> MacosPlan {
        let consequences = self.consequences();
        let actions = self.actions();
        let gathering = self.gathering();
        let empty_start = self.empty_start(&gathering);
        let windows = self.windows(&actions, &empty_start);

        MacosPlan {
            menu_bar: self.menu_bar(&actions, &windows),
            empty_start,
            gathering: gathering.into(),
            consequences: consequences.into(),
            questions: self.questions().into(),
            jobs: self.jobs().into(),
            job_presentation: self.job_presentation(),
            job_questions: self.job_questions(),
            quit_with_jobs: self.rules.quit_with_jobs.node.clone(),
            refusals: self.rules.refusals.node.clone(),
            setting_defaults: self.setting_defaults().into(),
            settings: self.settings(),
            row_in_doubt: self.rules.row_in_doubt.node.clone(),
            spelled_name: self.rules.spelled_name.node.clone(),
            automation: self.automation(&actions),
            document_types: self.document_types().into(),
            runtime_classes: self.runtime_classes().into(),
            actions: actions.into(),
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

    pub(crate) fn offered_operations(&self) -> impl Iterator<Item = &'a OperationDeclaration> + use<'a> {
        self.definition.operations.iter().filter(|operation| is_offered(operation.offered_on))
    }

    pub(crate) fn performed(&self, action: &ActionDeclaration) -> Option<&'a OperationDeclaration> {
        let ActionEffect::Performs { operation, .. } = action.effect else { return None };
        self.operation(operation)
    }

    fn operation(&self, id: OperationId) -> Option<&'a OperationDeclaration> {
        self.offered_operations().find(|operation| operation.id == id)
    }

    pub(crate) fn browsers(&self) -> impl Iterator<Item = &'a BrowserSceneDeclaration> + use<'a> {
        self.definition.scenes.iter().filter_map(|scene| match scene {
            SceneDeclaration::Browser(browser) if is_offered(browser.offered_on) => Some(browser),
            _ => None,
        })
    }

    fn fact_sheet_scenes(&self) -> impl Iterator<Item = &'a FactSheetSceneDeclaration> + use<'a> {
        self.definition.scenes.iter().filter_map(|scene| match scene {
            SceneDeclaration::FactSheet(sheet) if is_offered(sheet.offered_on) => Some(sheet),
            _ => None,
        })
    }

    // ---- keeping account --------------------------------------------------------

    pub(crate) fn record(&mut self, subject: DeclaredRef, rule: &MacosRule) {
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

    /// A phrase as macOS writes a command, a heading, a column title or a button.
    pub(crate) fn title(&self, key: PhraseKey) -> PlanLabel {
        wording::phrase(key, self.rules.wording.titles.0)
    }

    pub(crate) fn words(&self, words: MacosWords) -> PlanLabel {
        let app = self.definition.identity.display_name;
        match words {
            MacosWords::Words(words) => wording::words(words),
            MacosWords::BeforeAppName(words) => wording::words(format!("{words} {app}")),
            MacosWords::AfterAppName(words) => wording::words(format!("{app} {words}")),
            MacosWords::AppName => wording::words(app),
        }
    }

    // ---- actions ------------------------------------------------------------------

    fn actions(&mut self) -> Vec<MacosActionPlan> {
        let mut given = Vec::new();
        self.offered_actions().map(|action| self.action_plan(action, &mut given)).collect()
    }

    /// `given`: the keys that earlier actions have.
    fn action_plan(&mut self, action: &'a ActionDeclaration, given: &mut Vec<MacosKeyEquivalent>) -> MacosActionPlan {
        let subject = DeclaredRef::Action(action.id);

        let (label, symbol, key_equivalent, rule) = match action.naming {
            ActionNaming::Standard(role) => match self.rules.roles.iter().find(|row| row.role == role).copied() {
                Some(row) => (PlanLabel { ellipsis: row.always_ellipsis, ..self.words(row.words) }, row.symbol, row.key, row.rule),
                None => {
                    self.unanswered(subject, "the table of standard roles has no row for its role, so it has no name: restore the row");
                    (wording::words(""), None, None, self.rules.named_action)
                }
            },
            ActionNaming::Named { phrase, icon, shortcut } => {
                let symbol = self.symbol(subject, icon);
                let (key, rule) = match shortcut {
                    Some(intent) => self.key_for(subject, intent, given),
                    None => (None, self.rules.named_action),
                };
                (self.title(phrase), symbol, key, rule)
            }
        };
        given.extend(key_equivalent);
        self.record(subject, &rule);

        let waits = action.asks() || self.asks_about_consequence(action);
        let ellipsis = self.rules.wording.ellipsis;
        self.record(subject, &ellipsis);

        MacosActionPlan {
            action: action.id,
            label: PlanLabel { ellipsis: waits || label.ellipsis, ..label },
            symbol: symbol.map(|name| MacosSymbolName(Cow::Borrowed(name))),
            key_equivalent,
            selector: match role_of(action) {
                Some(StandardActionRole::Open) => MacosActionSelector::OpenDocument,
                _ => MacosActionSelector::Dispatch,
            },
            effect: self.action_effect(action),
            because: rule.because(),
        }
    }

    pub(crate) fn symbol(&mut self, subject: DeclaredRef, intent: SemanticIcon) -> Option<&'static str> {
        let row = self.rules.symbols.iter().find(|row| row.intent == intent);
        if row.is_none() {
            self.unanswered(subject, "the table of symbols has no row for its icon: restore the row");
        }
        row.map(|row| row.symbol)
    }

    /// The keys an author had in mind, unless macOS has another use for them. The rule that
    /// takes them away then cites that use.
    fn key_for(&mut self, subject: DeclaredRef, intent: ShortcutIntent, given: &[MacosKeyEquivalent]) -> (Option<MacosKeyEquivalent>, MacosRule) {
        let Some(key) = key_equivalent(intent) else {
            self.unanswered(subject, "AppKit's character for the key of its shortcut is not known here: add it to `key_character`, or choose another key");
            return (None, self.rules.named_action);
        };
        let rules = self.rules;
        let (of_macos, of_roles, supplied) = (rules.taken_shortcuts.taken.iter(), rules.roles.iter(), rules.catalog.iter());
        let taken_by = of_macos.filter(|taken| taken.key == key).map(|taken| taken.cites)
            .chain(of_roles.filter(|row| row.key == Some(key)).map(|row| row.rule.cites))
            .chain(supplied.filter(|row| row.key == Some(key)).map(|row| row.rule.cites))
            .chain(given.contains(&key).then_some(rules.taken_shortcuts.rule.cites))
            .next();
        match taken_by {
            Some(cites) => (None, MacosRule { cites, ..rules.taken_shortcuts.rule }),
            None => (Some(key), rules.named_action),
        }
    }

    fn action_effect(&mut self, action: &ActionDeclaration) -> MacosActionEffect {
        let subject = DeclaredRef::Action(action.id);
        match action.effect {
            ActionEffect::Performs { .. } | ActionEffect::Toggles(_) | ActionEffect::TogglesSetting(_) => MacosActionEffect::StoreOnly,
            ActionEffect::Presents(Presentable::About) => MacosActionEffect::OrderFrontAboutPanel,
            ActionEffect::Presents(Presentable::Settings) => MacosActionEffect::ShowSettingsWindow,
            ActionEffect::Presents(Presentable::Scene(scene)) => MacosActionEffect::ShowWindow(scene),
            ActionEffect::RoleDefined => match role_of(action) {
                Some(StandardActionRole::Close) => MacosActionEffect::PerformClose,
                Some(StandardActionRole::Quit) => MacosActionEffect::Terminate,
                Some(StandardActionRole::SelectAll) => MacosActionEffect::SelectAll,
                Some(StandardActionRole::Help) => MacosActionEffect::ShowHelp,
                Some(StandardActionRole::OpenRecent) => {
                    if self.action_with_role(StandardActionRole::Open).is_none() {
                        self.unanswered(
                            subject,
                            "AppKit shows the recent documents beside the menu item that opens one, and no action with the role Open is offered here: \
                             offer one, or withhold this",
                        );
                    }
                    MacosActionEffect::OpenRecentMenu
                }
                Some(StandardActionRole::Find) => match self.browsers().find_map(filter_of) {
                    Some(part) => MacosActionEffect::FocusSearchField(part),
                    None => {
                        self.unanswered(subject, "it searches, and no scene offered here has a filter part: declare one, or withhold the action");
                        MacosActionEffect::StoreOnly
                    }
                },
                _ => {
                    self.unanswered(subject, "its role has no effect of its own on macOS: give it an effect");
                    MacosActionEffect::StoreOnly
                }
            },
        }
    }

    // ---- the whole app -----------------------------------------------------------------

    fn empty_start(&mut self, gathering: &[MacosGatheringPlan]) -> MacosEmptyStartPlan {
        let open = self.action_with_role(StandardActionRole::Open).filter(|open| {
            gathering.iter().any(|gathering| {
                gathering.action == open.id && matches!(gathering.panel, MacosGatheringPanel::OpenPanel { chooses_folder: false, .. })
            })
        });
        if let Some(open) = open {
            let rule = self.rules.start_with_open_panel;
            self.record(DeclaredRef::Action(open.id), &rule);
            return MacosEmptyStartPlan { shows: MacosEmptyStart::OpenPanel(open.id), because: rule.because() };
        }

        let rule = self.rules.start_without_open;
        // The first browser, and failing that whatever window there is.
        let first = self.browsers().map(|browser| browser.id).next().or_else(|| self.fact_sheet_scenes().map(|sheet| sheet.id).next());
        let shows = match first {
            Some(scene) => {
                self.record(DeclaredRef::Scene(scene), &rule);
                MacosEmptyStart::Window(scene)
            }
            None => MacosEmptyStart::MenuBarOnly,
        };
        MacosEmptyStartPlan { shows, because: rule.because() }
    }

    fn jobs(&mut self) -> Vec<MacosJobPlan> {
        let rules = &self.rules.jobs;
        let mut jobs = Vec::new();
        for operation in self.offered_operations() {
            let OperationRuns::AsJob { activity, doubts, .. } = operation.runs else { continue };
            self.record(DeclaredRef::Operation(operation.id), &rules.rule);
            jobs.push(MacosJobPlan {
                operation: operation.id,
                activity: self.title(activity),
                go_on: self.go_on(doubts),
                with_window: rules.with_window.clone(),
                without_window: rules.without_window.clone(),
                because: rules.rule.because(),
            });
        }
        jobs
    }

    /// The button that goes on although it is too much.
    fn go_on(&self, doubts: OperationJobDoubts) -> Option<PlanLabel> {
        match doubts {
            OperationJobDoubts::Never => None,
            OperationJobDoubts::MayAsk { go_on } => Some(self.title(go_on)),
        }
    }

    /// 0054 section 2: whoever wants another order passes another table.
    fn job_line(&self) -> PlanJobLineOrder {
        let steps = self.rules.jobs.line.iter().map(|row| PlanJobLineStep { circumstance: row.circumstance, answer: row.answer, because: row.rule.because() });
        PlanJobLineOrder { steps: steps.collect() }
    }

    fn job_presentation(&self) -> MacosJobPresentationPlan {
        let rules = &self.rules.jobs;
        MacosJobPresentationPlan {
            one: wording::words(rules.words.one),
            waiting: wording::words(rules.words.waiting),
            ended: rules.ended.clone(),
            row: MacosJobRowPlan { line: self.job_line(), ..rules.row.node.clone() },
            report: rules.report.node.clone(),
            leftover: rules.leftover.node.clone(),
            progress_window: rules.progress_window.node.clone(),
            notification: rules.notification.node.clone(),
            because: rules.words.rule.because(),
        }
    }

    fn job_questions(&self) -> MacosJobQuestionsPlan {
        let rules = &self.rules.job_questions;
        MacosJobQuestionsPlan {
            name_taken: rules.name_taken.node.clone(),
            name_taken_by_a_folder: rules.name_taken_by_a_folder.node.clone(),
            password: rules.password.node.clone(),
            entry_failed: rules.entry_failed.node.clone(),
            go_ahead: rules.go_ahead.node.clone(),
            without_window: rules.without_window.node.clone(),
        }
    }
}

pub(crate) fn role_of(action: &ActionDeclaration) -> Option<StandardActionRole> {
    match action.naming {
        ActionNaming::Standard(role) => Some(role),
        ActionNaming::Named { .. } => None,
    }
}

pub(crate) fn filter_of(browser: &BrowserSceneDeclaration) -> Option<PartId> {
    browser.filter.filter(|filter| is_offered(filter.offered_on)).map(|filter| filter.id)
}

fn key_equivalent(intent: ShortcutIntent) -> Option<MacosKeyEquivalent> {
    Some(MacosKeyEquivalent { key: key_character(intent.key)?, command: intent.primary, shift: intent.shift, option: intent.alternate, control: false })
}

/// The character AppKit has for a key. Those of keys that type nothing are its
/// "function-key Unicode values", from `NSUpArrowFunctionKey` and
/// `NSF1FunctionKey` on
/// (<https://developer.apple.com/documentation/appkit/nsevent/specialkey>).
fn key_character(key: ShortcutKey) -> Option<char> {
    match key {
        ShortcutKey::Character(letter) => Some(letter.to_ascii_lowercase()),
        ShortcutKey::Function(number @ 1..=35) => char::from_u32(0xF703 + u32::from(number)),
        ShortcutKey::Function(_) => None,
        ShortcutKey::Return => Some('\r'),
        ShortcutKey::Space => Some(' '),
        ShortcutKey::Delete => Some('\u{8}'),
        ShortcutKey::ArrowUp => Some('\u{F700}'),
        ShortcutKey::ArrowDown => Some('\u{F701}'),
        ShortcutKey::ArrowLeft => Some('\u{F702}'),
        ShortcutKey::ArrowRight => Some('\u{F703}'),
    }
}
