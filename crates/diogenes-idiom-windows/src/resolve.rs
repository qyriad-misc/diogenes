//! Applying the tables to a definition. Every choice made here is a row's; what is
//! code is only how the rows are looked up and in what order things are put.

mod asking;
mod classic_menus;
mod columns;
mod commands;
mod frame;
mod settings;

use std::borrow::Cow;

use diogenes_plan::windows::{
    WindowsAccelerator, WindowsActionEffect, WindowsActionPlan, WindowsAutomationPlan, WindowsCatalogCommand, WindowsCatalogCommandPlan, WindowsCommandBarItem, WindowsDispatchMethod, WindowsEmptyStartPlan, WindowsGlyph,
    WindowsJobPlan, WindowsJobPresentationPlan, WindowsJobRowPlan, WindowsJobQuestionsPlan, WindowsKeyChord, WindowsPlacedAction, WindowsPlacement, WindowsPlan, WindowsVirtualKey,
};
use diogenes_plan::{IdiomDiagnostic, IdiomResolution, IdiomRuleId, PlanJobLineOrder, PlanJobLineStep, PlanLabel, SettingDefaultPlan};
use diogenes_ui_hints::{SemanticIcon, ShortcutIntent, ShortcutKey, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionGroupId, ActionId, ActionNaming, ActionRelevance, AppDefinition, BrowserSceneDeclaration, DeclaredRef,
    FactSheetSceneDeclaration, OperationDeclaration, OperationId, OperationJobDoubts, OperationRuns, OperationScripting, PartId, PhraseKey, Platform, PlatformSet, Presentable,
    SceneDeclaration, SceneId,
};

use crate::overrides::WindowsOverride;
use crate::rules::*;
use crate::{undeclared, wording};

const HERE: Platform = Platform::Windows;

pub(crate) fn is_offered(offered_on: PlatformSet) -> bool {
    offered_on.contains(HERE)
}

/// Everything known while a plan is being made.
#[derive(Debug)]
pub(crate) struct WindowsResolver<'a> {
    pub(crate) definition: &'a AppDefinition,
    pub(crate) rules: &'a WindowsIdiomRules,
    /// Which rule decided something about which declared thing, by leaving it out
    /// as well as by putting it somewhere. What an override's `supersedes` is held
    /// against, and the reason an override can bring back what a rule left out.
    decided: Vec<(DeclaredRef, IdiomRuleId)>,
    pub(crate) diagnostics: Vec<IdiomDiagnostic>,
    /// Where each action is on WinUI surfaces, and by which rule.
    placed: Vec<(ActionId, WindowsPlacement, WindowsRule)>,
    /// The commands that Windows supplies, as far as some frame has them, and where.
    supplied: Vec<(WindowsCatalogCommand, WindowsPlacement)>,
    /// What the classic menu is titled that holds each group.
    pub(crate) group_menus: Vec<(ActionGroupId, PlanLabel)>,
}

pub(crate) fn resolve(definition: &AppDefinition, rules: &WindowsIdiomRules, overrides: &[WindowsOverride]) -> IdiomResolution<WindowsPlan> {
    let mut resolver =
        WindowsResolver { definition, rules, decided: Vec::new(), diagnostics: Vec::new(), placed: Vec::new(), supplied: Vec::new(), group_menus: Vec::new() };

    let mut plan = resolver.plan();
    // Access keys are settled among what is there in the end, and only then can one of
    // them be overridden.
    let (of_access_keys, others): (Vec<&WindowsOverride>, Vec<&WindowsOverride>) = overrides.iter().partition(|change| change.is_of_an_access_key());
    for change in others {
        resolver.supersede(&mut plan, change);
    }
    wording::settle_access_keys(&mut plan, definition.phrases, |command| resolver.wished_access_key(command));
    for change in of_access_keys {
        resolver.supersede(&mut plan, change);
    }

    resolver.diagnostics.extend(undeclared::wording_in(&plan, definition));
    IdiomResolution { plan, diagnostics: resolver.diagnostics }
}

impl<'a> WindowsResolver<'a> {
    fn plan(&mut self) -> WindowsPlan {
        let consequences = self.consequences();
        let mut actions = self.actions();
        let scenes = self.scenes(&actions);
        self.write_down_placements(&mut actions);

        WindowsPlan {
            empty_start: self.empty_start(),
            gathering: self.gathering(&actions).into(),
            consequences: consequences.into(),
            questions: self.questions().into(),
            jobs: self.jobs().into(),
            job_presentation: self.job_presentation(),
            job_questions: self.job_questions(),
            quit_with_jobs: actions.iter().any(|action| action.effect == WindowsActionEffect::Quit).then(|| self.rules.quit_with_jobs.node.clone()),
            refusals: self.rules.refusals.node.clone(),
            setting_defaults: self.setting_defaults().into(),
            settings: self.settings(),
            row_in_doubt: self.rules.row_in_doubt.node.clone(),
            spelled_name: self.rules.spelled_name.node.clone(),
            automation: self.automation(),
            catalog: self.catalog().into(),
            actions: actions.into(),
            scenes: scenes.into(),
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

    /// The commands that Windows supplies and some frame has. Their letters are settled at the end.
    fn catalog(&self) -> Vec<WindowsCatalogCommandPlan> {
        let mut catalog = Vec::new();
        for row in self.rules.catalog.iter() {
            let placements: Vec<_> = self.supplied.iter().filter(|(command, _)| *command == row.command).map(|(_, on)| *on).collect();
            if placements.is_empty() {
                continue;
            }
            // 0021 item 5.1: New Window gives way to an action that makes something new.
            let is_free = |chord: &WindowsKeyChord| {
                let mut roles = self.rules.roles.iter().filter(|role| role.accelerator == Some(*chord));
                !roles.any(|role| self.action_with_role(role.role).is_some())
            };
            catalog.push(WindowsCatalogCommandPlan {
                command: row.command,
                label: wording::words(row.words),
                glyph: Some(WindowsGlyph(row.glyph)),
                placements: placements.into(),
                access_key: None,
                accelerator: row.accelerator.filter(is_free).map(|chord| self.accelerator(chord)),
                because: row.rule.because(),
            });
        }
        catalog.extend(self.column_commands());
        catalog
    }

    /// Whether some frame, or this one, has a command that Windows supplies.
    fn has_supplied(&self, command: WindowsCatalogCommand) -> bool {
        self.supplied.iter().any(|(other, _)| *other == command)
    }

    /// One for each kind of surface, whatever the number of frames.
    fn supply(&mut self, command: WindowsCatalogCommand, on: WindowsPlacement) {
        let is_same_kind = |other: &WindowsPlacement| std::mem::discriminant(other) == std::mem::discriminant(&on);
        if !self.supplied.iter().any(|(id, other)| *id == command && is_same_kind(other)) {
            self.supplied.push((command, on));
        }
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

    fn offered_operations(&self) -> impl Iterator<Item = &'a OperationDeclaration> + use<'a> {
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

    pub(crate) fn record(&mut self, subject: DeclaredRef, rule: &WindowsRule) {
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

    /// One for each kind of surface, whatever the number of frames.
    pub(crate) fn put(&mut self, action: ActionId, on: WindowsPlacement, rule: &WindowsRule) {
        self.record(DeclaredRef::Action(action), rule);
        let is_same_kind = |other: &WindowsPlacement| std::mem::discriminant(other) == std::mem::discriminant(&on);
        if !self.placed.iter().any(|(id, other, _)| *id == action && is_same_kind(other)) {
            self.placed.push((action, on, *rule));
        }
    }

    // ---- wording ----------------------------------------------------------------

    /// A phrase as Windows writes a command, a heading, a column title or a field's
    /// label.
    pub(crate) fn label(&self, key: PhraseKey) -> PlanLabel {
        PlanLabel::phrase(key, self.rules.wording.labels.0)
    }

    /// A noun that stands by itself.
    pub(crate) fn noun(&self, key: PhraseKey) -> PlanLabel {
        PlanLabel::phrase(key, self.rules.wording.nouns_alone.0)
    }

    pub(crate) fn phrase_access_key(&self, key: PhraseKey) -> Option<char> {
        self.definition.phrases.iter().find(|phrase| phrase.key == key).and_then(|phrase| phrase.access_key)
    }

    /// The letter a command would like: its row's, or the one its author had in mind.
    pub(crate) fn wished_access_key(&self, command: WindowsCommandBarItem) -> Option<char> {
        let action = match command {
            WindowsCommandBarItem::Action(action) => action,
            WindowsCommandBarItem::Catalog(command) => {
                return match command {
                    WindowsCatalogCommand::SortBy(..) | WindowsCatalogCommand::SortDirection(..) | WindowsCatalogCommand::ShowColumn(..) | WindowsCatalogCommand::ResetColumns(_) => None,
                    WindowsCatalogCommand::NewWindow | WindowsCatalogCommand::ToggleDetailsPane => self.rules.catalog.iter().find(|row| row.command == command)?.access_key,
                };
            }
            // Its row has it, and it is settled after the commands.
            WindowsCommandBarItem::Menu(_) | WindowsCommandBarItem::Separator => return None,
        };
        match self.action(action)?.naming {
            ActionNaming::Standard(role) => self.rules.roles.iter().find(|row| row.role == role)?.access_key,
            ActionNaming::Named { phrase, .. } => self.phrase_access_key(phrase),
        }
    }

    // ---- actions ------------------------------------------------------------------

    fn actions(&mut self) -> Vec<WindowsActionPlan> {
        let mut given = Vec::new();
        self.offered_actions().map(|action| self.action_plan(action, &mut given)).collect()
    }

    /// `given`: the keys that earlier actions have.
    fn action_plan(&mut self, action: &'a ActionDeclaration, given: &mut Vec<WindowsKeyChord>) -> WindowsActionPlan {
        let subject = DeclaredRef::Action(action.id);

        let (label, glyph, chord, rule) = match action.naming {
            ActionNaming::Standard(role) => match self.rules.roles.iter().find(|row| row.role == role).copied() {
                Some(row) => (self.role_words(row.words), row.glyph, row.accelerator, row.rule),
                None => {
                    self.unanswered(subject, "the table of standard roles has no row for its role, so it has no name: restore the row");
                    (wording::words(""), None, None, self.rules.named_action)
                }
            },
            ActionNaming::Named { phrase, icon, shortcut } => {
                let glyph = self.glyph(subject, icon);
                let (chord, rule) = match shortcut {
                    Some(intent) => self.chord_for(subject, intent, given),
                    None => (None, self.rules.named_action),
                };
                (self.label(phrase), glyph, chord, rule)
            }
        };
        given.extend(chord);
        self.record(subject, &rule);

        let waits = action.asks() || self.asks_about_consequence(action);
        let ellipsis = self.rules.wording.ellipsis;
        self.record(subject, &ellipsis);
        let access_keys = self.rules.wording.access_keys;
        self.record(subject, &access_keys);

        WindowsActionPlan {
            placed: WindowsPlacedAction {
                action: action.id,
                // Once every frame is made.
                placements: Cow::Borrowed(&[]),
                access_key: None,
                accelerator: chord.map(|chord| self.accelerator(chord)),
                because: rule.because(),
            },
            label: PlanLabel { ellipsis: waits, ..label },
            glyph: glyph.map(WindowsGlyph),
            effect: self.action_effect(action),
            because: rule.because(),
        }
    }

    fn accelerator(&self, chord: WindowsKeyChord) -> WindowsAccelerator {
        WindowsAccelerator { chord, yields_to_text_input: self.rules.text_input.chords.iter().any(|(other, _)| *other == chord) }
    }

    /// Writes down where the frames have put each action.
    fn write_down_placements(&mut self, actions: &mut [WindowsActionPlan]) {
        for action in actions {
            let here: Vec<_> = self.placed.iter().filter(|(id, _, _)| *id == action.placed.action).collect();
            action.placed.placements = here.iter().map(|(_, placement, _)| *placement).collect::<Vec<_>>().into();
            // The first decided most: the bar comes before the flyout.
            if let Some((_, _, rule)) = here.first() {
                action.placed.because = rule.because();
            }
        }
    }

    pub(crate) fn role_words(&self, words: WindowsRoleWords) -> PlanLabel {
        match words {
            WindowsRoleWords::Words(words) => wording::words(words),
            WindowsRoleWords::BeforeAppName(words) => wording::words(format!("{words} {}", self.definition.identity.display_name)),
        }
    }

    pub(crate) fn glyph(&mut self, subject: DeclaredRef, intent: SemanticIcon) -> Option<char> {
        let row = self.rules.glyphs.iter().find(|row| row.intent == intent);
        if row.is_none() {
            self.unanswered(subject, "the table of glyphs has no row for its icon: restore the row");
        }
        row.map(|row| row.glyph)
    }

    /// The keys an author had in mind, unless Windows has another use for them. The rule that
    /// takes them away then cites that use.
    fn chord_for(&mut self, subject: DeclaredRef, intent: ShortcutIntent, given: &[WindowsKeyChord]) -> (Option<WindowsKeyChord>, WindowsRule) {
        if intent.alternate {
            return (None, self.rules.no_alt_shortcuts);
        }
        let Some(key) = virtual_key(intent.key) else {
            self.unanswered(
                subject,
                "the key of its shortcut is a different one on each keyboard layout, or Windows has no such key: \
                 choose a letter, a digit or a function key up to F24",
            );
            return (None, self.rules.named_action);
        };
        let chord = WindowsKeyChord { control: intent.primary, shift: intent.shift, alt: false, key };
        let rules = self.rules;
        let (of_windows, of_text, of_roles) = (rules.taken_shortcuts.taken.iter(), rules.text_input.chords.iter(), rules.roles.iter());
        let taken_by = of_windows.filter(|taken| taken.chord == chord).map(|taken| taken.cites)
            .chain(of_text.filter(|(taken, _)| *taken == chord).map(|_| rules.text_input.rule.cites))
            .chain(of_roles.filter(|row| row.accelerator == Some(chord)).map(|row| row.rule.cites))
            .chain(rules.catalog.iter().filter(|row| row.accelerator == Some(chord)).map(|row| row.rule.cites))
            .chain(given.contains(&chord).then_some(rules.taken_shortcuts.rule.cites))
            .next();
        match taken_by {
            Some(cites) => (None, WindowsRule { cites, ..rules.taken_shortcuts.rule }),
            None => (Some(chord), rules.named_action),
        }
    }

    fn action_effect(&mut self, action: &ActionDeclaration) -> WindowsActionEffect {
        let subject = DeclaredRef::Action(action.id);
        match action.effect {
            ActionEffect::Performs { .. } | ActionEffect::Toggles(_) | ActionEffect::TogglesSetting(_) => WindowsActionEffect::StoreOnly,
            ActionEffect::Presents(Presentable::About) => WindowsActionEffect::ShowAbout,
            ActionEffect::Presents(Presentable::Settings) => WindowsActionEffect::ShowSettings,
            ActionEffect::Presents(Presentable::Scene(scene)) => WindowsActionEffect::ShowFrame(scene),
            ActionEffect::RoleDefined => match role_of(action) {
                Some(role) if let Some(effect) = self.rules.roles.iter().find(|row| row.role == role).and_then(|row| row.effect) => effect,
                Some(StandardActionRole::SelectAll) => match self.browsers().find(|browser| is_offered(browser.collection.offered_on)) {
                    Some(browser) => WindowsActionEffect::SelectAll(browser.collection.id),
                    None => {
                        self.unanswered(subject, "it selects everything, and no scene offered here has a collection: withhold the action");
                        WindowsActionEffect::StoreOnly
                    }
                },
                Some(StandardActionRole::Find) => match self.browsers().find_map(filter_of) {
                    Some(part) => WindowsActionEffect::FocusSearchBox(part),
                    None => {
                        self.unanswered(subject, "it searches, and no scene offered here has a filter part: declare one, or withhold the action");
                        WindowsActionEffect::StoreOnly
                    }
                },
                Some(StandardActionRole::Help) => {
                    self.unanswered(
                        subject,
                        "Windows opens an app's documentation in the browser, and a definition cannot say where that documentation is: \
                         withhold the action here until it can",
                    );
                    WindowsActionEffect::StoreOnly
                }
                _ => {
                    self.unanswered(subject, "its role has no effect of its own on Windows: give it an effect");
                    WindowsActionEffect::StoreOnly
                }
            },
        }
    }

    // ---- the whole app -----------------------------------------------------------------

    fn empty_start(&mut self) -> WindowsEmptyStartPlan {
        let rule = self.rules.empty_start;
        // The first browser, and failing that whatever frame there is.
        let first = self.browsers().map(|browser| browser.id).next().or_else(|| self.fact_sheet_scenes().map(|sheet| sheet.id).next());
        let frame = match first {
            Some(scene) => {
                self.record(DeclaredRef::Scene(scene), &rule);
                scene
            }
            None => {
                self.diagnostics.push(IdiomDiagnostic::NoWindow);
                SceneId("")
            }
        };
        WindowsEmptyStartPlan { frame, because: rule.because() }
    }

    fn jobs(&mut self) -> Vec<WindowsJobPlan> {
        let rules = &self.rules.jobs;
        let mut jobs = Vec::new();
        for operation in self.offered_operations() {
            let OperationRuns::AsJob { activity, doubts, .. } = operation.runs else { continue };
            for rule in [rules.rule, self.rules.wording.activity_ellipsis] {
                self.record(DeclaredRef::Operation(operation.id), &rule);
            }
            jobs.push(WindowsJobPlan {
                operation: operation.id,
                activity: self.label(activity).with_ellipsis(),
                go_on: self.go_on(doubts),
                with_frame: rules.with_frame.clone(),
                without_frame: rules.without_frame.clone(),
                because: rules.rule.because(),
            });
        }
        jobs
    }

    /// The button that goes on although it is too much. Its access key is settled by itself: the "Cancel" beside it has Esc and
    /// no letter, as in every prompt.
    fn go_on(&self, doubts: OperationJobDoubts) -> Option<PlanLabel> {
        let OperationJobDoubts::MayAsk { go_on: key } = doubts else { return None };
        let mut go_on = self.label(key);
        wording::give_access_keys(&mut [&mut go_on], &[self.phrase_access_key(key)], self.definition.phrases);
        Some(go_on)
    }

    /// 0054 section 2: whoever wants another order passes another table.
    fn job_line(&self) -> PlanJobLineOrder {
        let steps = self.rules.jobs.line.iter().map(|row| PlanJobLineStep { circumstance: row.circumstance, answer: row.answer, because: row.rule.because() });
        PlanJobLineOrder { steps: steps.collect() }
    }

    fn job_presentation(&self) -> WindowsJobPresentationPlan {
        let rules = &self.rules.jobs;
        WindowsJobPresentationPlan {
            one: wording::words(rules.words.one).with_ellipsis(),
            several: wording::words(rules.words.several),
            waiting: wording::words(rules.words.waiting),
            ended: rules.ended.clone(),
            row: WindowsJobRowPlan { line: self.job_line(), ..rules.row.node.clone() },
            report: rules.report.node.clone(),
            leftover: rules.leftover.node.clone(),
            progress_frame: rules.progress_frame.node.clone(),
            notification: rules.notification.node.clone(),
            because: rules.words.rule.because(),
        }
    }

    fn job_questions(&self) -> WindowsJobQuestionsPlan {
        let rules = &self.rules.job_questions;
        WindowsJobQuestionsPlan {
            name_taken: rules.name_taken.node.clone(),
            name_taken_by_a_folder: rules.name_taken_by_a_folder.node.clone(),
            password: rules.password.node.clone(),
            entry_failed: rules.entry_failed.node.clone(),
            go_ahead: rules.go_ahead.node.clone(),
        }
    }

    fn automation(&mut self) -> WindowsAutomationPlan {
        let rule = self.rules.automation;
        // A ProgID is `<Program>.<Component>` in letters and digits
        // (<https://learn.microsoft.com/windows/win32/com/-progid--key>).
        let program: String = self.definition.identity.display_name.chars().filter(char::is_ascii_alphanumeric).collect();
        let mut methods = Vec::new();
        for operation in self.offered_operations() {
            if let OperationScripting::Scripted { .. } = operation.scripting {
                self.record(DeclaredRef::Operation(operation.id), &rule);
                methods.push((operation.id, camel_case(operation.id.0)));
            }
        }
        WindowsAutomationPlan {
            prog_id: Cow::Owned(format!("{program}.Application")),
            // From 1: 0 is DISPID_VALUE, and those below are the system's.
            methods: (1..)
                .zip(methods)
                .map(|(dispid, (operation, name))| WindowsDispatchMethod { operation, name: Cow::Owned(name), dispid })
                .collect::<Vec<_>>()
                .into(),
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

pub(crate) fn lists(relevances: &[ActionRelevance], action: ActionId) -> bool {
    relevances.iter().any(|relevance| relevance.action == action)
}

pub(crate) fn filter_of(browser: &BrowserSceneDeclaration) -> Option<PartId> {
    browser.filter.filter(|filter| is_offered(filter.offered_on)).map(|filter| filter.id)
}

/// `add-specimens` as a method: `AddSpecimens`.
fn camel_case(wire_id: &str) -> String {
    let words = wire_id.split('-').map(|word| {
        let mut letters = word.chars();
        letters.next().map(|first| first.to_ascii_uppercase().to_string() + letters.as_str()).unwrap_or_default()
    });
    words.collect()
}

/// The virtual-key code of a key. Of the characters, only letters, digits and the four
/// that have a code "for any country/region" have one that does not depend on the
/// layout (<https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>).
fn virtual_key(key: ShortcutKey) -> Option<WindowsVirtualKey> {
    match key {
        ShortcutKey::Character(letter) if letter.is_ascii_alphanumeric() => Some(WindowsVirtualKey::character(letter)),
        ShortcutKey::Character('+' | '=') => Some(WindowsVirtualKey(0xBB)),
        ShortcutKey::Character(',') => Some(WindowsVirtualKey(0xBC)),
        ShortcutKey::Character('-') => Some(WindowsVirtualKey(0xBD)),
        ShortcutKey::Character('.') => Some(WindowsVirtualKey(0xBE)),
        ShortcutKey::Character(_) => None,
        ShortcutKey::Function(number @ 1..=24) => Some(WindowsVirtualKey(WindowsVirtualKey::F1.0 + u16::from(number) - 1)),
        ShortcutKey::Function(_) => None,
        ShortcutKey::Return => Some(WindowsVirtualKey::RETURN),
        ShortcutKey::Space => Some(WindowsVirtualKey(0x20)),
        ShortcutKey::Delete => Some(WindowsVirtualKey::DELETE),
        ShortcutKey::ArrowLeft => Some(WindowsVirtualKey(0x25)),
        ShortcutKey::ArrowUp => Some(WindowsVirtualKey(0x26)),
        ShortcutKey::ArrowRight => Some(WindowsVirtualKey(0x27)),
        ShortcutKey::ArrowDown => Some(WindowsVirtualKey(0x28)),
    }
}
