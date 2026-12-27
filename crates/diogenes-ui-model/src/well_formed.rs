//! The well-formedness rules: what a definition must satisfy before any
//! platform looks at it (0001 D1.1; 0002 D10.5).
//!
//! There is one implementation, in `const fn`s, for the check at compile time
//! and the full report at run time. A `const fn` cannot collect a list, so
//! [`ProblemSearch`] looks for the *n*th problem instead: the first is what
//! fails the build, and asking for each in turn yields them all.
//!
//! These rules are about the definition alone. Whether what a platform makes
//! of it is complete is a conformance property of its plan (0002 D10.4): that
//! every action is relevant somewhere, that every required parameter is bound,
//! that an unscripted operation says why.

use diogenes_ui_hints::{CollectionShape, ColumnStanding, DetailSubject, QuestionChoiceRole, StandardActionRole, StandardSettingRole};

use crate::{
    ActionAvailability, ActionDeclaration, ActionEffect, ActionGroupDeclaration, ActionGroupId, ActionId, ActionNaming, ActionRelevance, AppDefinition, AutomationClassDeclaration, AutomationPropertySource, AutomationSubject, BrowserSceneDeclaration, CellValueType, ChoiceDeclaration, CollectionDeclaration, CollectionId, CollectionPart, ColumnClaim, ColumnId, ColumnSort, ConstantTaken, DeclaredName, DeclaredWithin, DefinitionHolder, DefinitionProblem, DefinitionSite, DetailPart, DocumentKindDeclaration, DocumentKindId, DragOutDeclaration, DropInDeclaration, FactId, FactSheetDeclaration, FactSheetId, MessageBreach, MessageDeclaration, MessageKey, NounPhrase, Observable, ObservableDeclaration, ObservableId, ObservableScope, ObservableSource, OperationAnswers, OperationDeclaration, OperationId, OperationJobDoubts, OperationRuns, OperationScripting, OperationTarget, ParamBinding, ParamBindingEntry, ParamConstant, ParamDeclaration, ParamDefault, ParamId, ParamType, PartId, PhraseBreach, PhraseDeclaration, PhraseKey, PhraseStyle, PlaceholderCondition, PlatformSet, Presentable, QuestionDeclaration, SceneDeclaration, SceneId, SettingDeclaration, SettingId, SettingType, SettingsDeclaration, SettingsPageDeclaration, SuppliedValue, TextRule, WireIdFamily,
};

impl AppDefinition {
    /// Fails the build if the definition is ill-formed, saying what is wrong
    /// with which declared thing.
    ///
    /// Written once beside the definition, `const _: () =
    /// ARCHIVER.assert_well_formed();`, it turns a duplicate id, a dangling
    /// reference or any other broken rule into a compile error (E0080)
    /// (0001 D1.1; 0002 D10.5). It stops at the first; [`problems`] reports
    /// them all.
    ///
    /// Called at run time it panics with the same message.
    ///
    /// The check compares ids pairwise. It was tried up to 400 phrases with 150
    /// actions (as of 2026-12-25, rustc 1.97.0); at 600 with 200 the compiler
    /// asks whether it is stuck (the lint `long_running_const_eval`), which its
    /// message says may be allowed.
    ///
    /// [`problems`]: Self::problems
    // So that the compiler points at the app's line, and not into this crate.
    #[track_caller]
    pub const fn assert_well_formed(&self) {
        if let Some(problem) = self.nth_problem(0) {
            problem.panic_at_compile_time();
        }
    }

    /// Everything that makes the definition ill-formed; empty if nothing does.
    ///
    /// Run by `cargo xtask plan --check` (0002 D10.5), so that an author with
    /// five mistakes learns of five.
    pub fn problems(&self) -> impl Iterator<Item = DefinitionProblem> {
        (0..).map_while(|index| self.nth_problem(index))
    }

    const fn nth_problem(&self, index: usize) -> Option<DefinitionProblem> {
        let mut search = ProblemSearch { definition: self, on: PlatformSet::ALL, still_to_pass: index, found: None };
        search.check_definition();
        search.found
    }
}

/// `for item in slice`, which a `const fn` cannot say. The body may not
/// `continue`. `for_each!(item, index in …)` also names the item's place.
macro_rules! for_each {
    ($item:ident in $slice:expr => $body:block) => { for_each!($item, index in $slice => $body) };
    ($item:ident, $index:ident in $slice:expr => $body:block) => {{
        let slice = $slice;
        let mut $index = 0;
        while $index < slice.len() {
            let $item = &slice[$index];
            $body
            $index += 1;
        }
    }};
}

/// Declares `const fn`s that find a declaration by its id.
macro_rules! finders {
    ($( $name:ident: $id:ident in $table:ident -> $declaration:ident; )+) => {
        $(
            const fn $name(&self, id: $id) -> Option<&'static $declaration> {
                for_each!(declared in self.definition.$table => {
                    if same(declared.id.0, id.0) {
                        return Some(declared);
                    }
                });
                None
            }
        )+
    };
}

/// Reports, for each item of a table, an id that is malformed or that an
/// earlier item already has.
macro_rules! check_ids {
    ($search:ident, $family:ident, $within:expr, $table:expr, $item:ident => $id:expr) => {{
        let table = $table;
        let within: DeclaredWithin = $within;
        let mut index = 0;
        while index < table.len() {
            let id: &'static str = { let $item = &table[index]; $id };
            let mut seen_before = false;
            let mut earlier = 0;
            while earlier < index {
                if same(id, { let $item = &table[earlier]; $id }) {
                    seen_before = true;
                    break;
                }
                earlier += 1;
            }
            $search.check_id(DeclaredName { family: WireIdFamily::$family, id, within }, seen_before);
            index += 1;
        }
    }};
}

/// Checks something that exists only on `$platforms`, of those where what is
/// around it exists. The body may not `return`.
macro_rules! offered {
    ($search:ident on $platforms:expr => $body:block) => {{
        let around = $search.on;
        $search.on = around.intersection($platforms);
        let outcome = $body;
        $search.on = around;
        outcome
    }};
}

/// Nowhere: what an entry in a list of references needs its thing to exist on,
/// because it lapses where the thing does not (0015 D5).
const LAPSES: PlatformSet = PlatformSet::of(&[]);

/// A walk over a definition that passes over some problems and keeps the next.
#[derive(Debug)]
struct ProblemSearch<'d> {
    definition: &'d AppDefinition,
    /// Where what is being checked exists: on the platforms its own
    /// `offered_on` and those of everything around it have in common.
    on: PlatformSet,
    still_to_pass: usize,
    found: Option<DefinitionProblem>,
}

impl ProblemSearch<'_> {
    const fn report(&mut self, problem: DefinitionProblem) {
        if self.found.is_some() {
            return;
        }
        if self.still_to_pass == 0 {
            self.found = Some(problem);
        } else {
            self.still_to_pass -= 1;
        }
    }

    const fn check_definition(&mut self) {
        let definition = self.definition;

        self.check_ids_unique_and_well_spelt();

        for_each!(phrase in definition.phrases => { self.check_phrase(phrase); });
        for_each!(message in definition.messages => { self.check_message(message); });
        for_each!(document in definition.documents => {
            let name = declared(WireIdFamily::DocumentKind, document.id.0);
            offered!(self on document.offered_on => {
                self.noun_resolves(document.noun, at(name, "noun.one"), at(name, "noun.many"));
            });
        });
        for_each!(collection in definition.collections => {
            offered!(self on collection.offered_on => { self.check_collection(collection); });
        });
        for_each!(sheet in definition.fact_sheets => {
            for_each!(fact in sheet.facts => {
                let fact_name = owned(WireIdFamily::Fact, fact.id.0, WireIdFamily::FactSheet, sheet.id.0);
                offered!(self on sheet.offered_on.intersection(fact.offered_on) => {
                    self.phrase_resolves(fact.label, at(fact_name, "label"));
                });
            });
        });
        for_each!(operation in definition.operations => {
            offered!(self on operation.offered_on => { self.check_operation(operation); });
        });
        for_each!(group in definition.groups => {
            offered!(self on group.offered_on => {
                self.optional_phrase_resolves(group.noun, at(declared(WireIdFamily::ActionGroup, group.id.0), "noun"));
            });
        });
        for_each!(action in definition.actions => {
            offered!(self on action.offered_on => { self.check_action(action); });
        });
        self.relevances_resolve(
            definition.app_actions,
            DefinitionSite { holder: DefinitionHolder::Definition, field: "app_actions" },
        );
        for_each!(scene in definition.scenes => {
            offered!(self on scene.offered_on() => { self.check_scene(scene); });
        });
        for_each!(question in definition.questions => {
            offered!(self on question.offered_on => { self.check_question(question); });
        });
        for_each!(page in definition.settings.pages => {
            offered!(self on page.offered_on => { self.check_settings_page(page); });
        });
        for_each!(setting in definition.settings.without_page => {
            offered!(self on setting.offered_on => { self.check_setting(setting); });
        });
        for_each!(class, index in definition.automation.classes => {
            offered!(self on class.offered_on => { self.check_automation_class(class); });
            self.class_is_distinct(class, index);
        });
    }

    // ---- Ids ----

    const fn check_ids_unique_and_well_spelt(&mut self) {
        let definition = self.definition;

        check_ids!(self, Phrase, DeclaredWithin::Definition, definition.phrases, phrase => phrase.key.0);
        check_ids!(self, Message, DeclaredWithin::Definition, definition.messages, message => message.key.0);
        check_ids!(self, Observable, DeclaredWithin::Definition, definition.observables, observable => observable.id.0);
        check_ids!(self, DocumentKind, DeclaredWithin::Definition, definition.documents, document => document.id.0);
        check_ids!(self, Collection, DeclaredWithin::Definition, definition.collections, collection => collection.id.0);
        check_ids!(self, FactSheet, DeclaredWithin::Definition, definition.fact_sheets, sheet => sheet.id.0);
        check_ids!(self, Operation, DeclaredWithin::Definition, definition.operations, operation => operation.id.0);
        check_ids!(self, ActionGroup, DeclaredWithin::Definition, definition.groups, group => group.id.0);
        check_ids!(self, Action, DeclaredWithin::Definition, definition.actions, action => action.id.0);
        check_ids!(self, Scene, DeclaredWithin::Definition, definition.scenes, scene => scene.id().0);
        check_ids!(self, Question, DeclaredWithin::Definition, definition.questions, question => question.id.0);
        check_ids!(self, SettingsPage, DeclaredWithin::Definition, definition.settings.pages, page => page.id.0);

        // Families whose members are named together with what owns them (see
        // `DeclaredWithin`: a reading, not a ruling).
        for_each!(collection in definition.collections => {
            check_ids!(self, Column, DeclaredWithin::Owner(WireIdFamily::Collection, collection.id.0), collection.columns, column => column.id.0);
        });
        for_each!(sheet in definition.fact_sheets => {
            check_ids!(self, Fact, DeclaredWithin::Owner(WireIdFamily::FactSheet, sheet.id.0), sheet.facts, fact => fact.id.0);
        });
        for_each!(operation in definition.operations => {
            check_ids!(self, Param, DeclaredWithin::Owner(WireIdFamily::Operation, operation.id.0), operation.params, param => param.id.0);
            for_each!(param in operation.params => {
                if let ParamType::Choice(choices) = param.value {
                    check_ids!(self, Choice, DeclaredWithin::Param { operation: operation.id.0, param: param.id.0 }, choices, choice => choice.id.0);
                }
            });
        });
        for_each!(question in definition.questions => {
            check_ids!(self, Choice, DeclaredWithin::Owner(WireIdFamily::Question, question.id.0), question.choices, choice => choice.id.0);
        });

        // Families spread over several tables.
        let mut index = 0;
        while let Some(part) = nth_part(definition.scenes, index) {
            let mut seen_before = false;
            let mut earlier = 0;
            while earlier < index {
                if let Some(other) = nth_part(definition.scenes, earlier)
                    && same(part.0, other.0)
                {
                    seen_before = true;
                }
                earlier += 1;
            }
            self.check_id(declared(WireIdFamily::Part, part.0), seen_before);
            index += 1;
        }

        let mut index = 0;
        while let Some((setting, _)) = nth_setting(&definition.settings, index) {
            let mut seen_before = false;
            let mut earlier = 0;
            while earlier < index {
                if let Some((other, _)) = nth_setting(&definition.settings, earlier)
                    && same(setting.id.0, other.id.0)
                {
                    seen_before = true;
                }
                earlier += 1;
            }
            self.check_id(declared(WireIdFamily::Setting, setting.id.0), seen_before);
            if let Some(role) = setting.role {
                self.check_setting_role(setting, role, index);
            }
            if let SettingType::Choice(choices) = setting.value {
                check_ids!(self, Choice, DeclaredWithin::Owner(WireIdFamily::Setting, setting.id.0), choices, choice => choice.id.0);
            }
            index += 1;
        }
    }

    /// `index`: where the setting is among all.
    const fn check_setting_role(&mut self, setting: &SettingDeclaration, role: StandardSettingRole, index: usize) {
        let mut earlier = 0;
        while earlier < index {
            if let Some((other, _)) = nth_setting(&self.definition.settings, earlier)
                && let Some(its) = other.role
                && its as u8 == role as u8
            {
                self.report(DefinitionProblem::SettingRoleTaken { setting: setting.id, by: other.id, role });
                break;
            }
            earlier += 1;
        }
        let fits = match role {
            StandardSettingRole::FoldersBeforeFiles => matches!(setting.value, SettingType::Flag),
        };
        if !fits {
            self.report(DefinitionProblem::SettingRoleDoesNotFit { setting: setting.id, role });
        }
    }

    const fn check_id(&mut self, name: DeclaredName, seen_before: bool) {
        if !is_kebab_case(name.id) {
            self.report(DefinitionProblem::MalformedId { name });
        } else if seen_before {
            self.report(DefinitionProblem::DuplicateId { name });
        }
    }

    // ---- References ----

    finders! {
        find_document: DocumentKindId in documents -> DocumentKindDeclaration;
        find_collection: CollectionId in collections -> CollectionDeclaration;
        find_fact_sheet: FactSheetId in fact_sheets -> FactSheetDeclaration;
        find_observable: ObservableId in observables -> ObservableDeclaration;
        find_operation: OperationId in operations -> OperationDeclaration;
        find_group: ActionGroupId in groups -> ActionGroupDeclaration;
        find_action: ActionId in actions -> ActionDeclaration;
    }

    /// 0015 D5. A reference in a list is checked under [`LAPSES`].
    const fn exists_where_needed(&mut self, offered_on: PlatformSet, to: DeclaredName, from: DefinitionSite) {
        let missing_on = self.on.difference(offered_on);
        if !missing_on.is_empty() {
            self.report(DefinitionProblem::NotOfferedWhereNeeded { to, from, missing_on });
        }
    }

    const fn unresolved(&mut self, to: DeclaredName, from: DefinitionSite) {
        self.report(DefinitionProblem::UnresolvedReference { to, from });
    }

    /// A phrase used as anything but a question's heading.
    const fn phrase_resolves(&mut self, key: PhraseKey, from: DefinitionSite) {
        if let Some(phrase) = self.heading_resolves(key, from)
            && (ends_in_question_mark(phrase.title_style) || ends_in_question_mark(phrase.sentence_style))
        {
            self.report(DefinitionProblem::QuestionUsedAsLabel { phrase: key, from });
        }
    }

    const fn heading_resolves(&mut self, key: PhraseKey, from: DefinitionSite) -> Option<&'static PhraseDeclaration> {
        let name = declared(WireIdFamily::Phrase, key.0);
        for_each!(phrase in self.definition.phrases => {
            if same(phrase.key.0, key.0) {
                self.exists_where_needed(phrase.offered_on, name, from);
                return Some(phrase);
            }
        });
        self.unresolved(name, from);
        None
    }

    const fn message_resolves(&mut self, key: MessageKey, from: DefinitionSite) -> Option<&'static MessageDeclaration> {
        let name = declared(WireIdFamily::Message, key.0);
        for_each!(message in self.definition.messages => {
            if same(message.key.0, key.0) {
                self.exists_where_needed(message.offered_on, name, from);
                return Some(message);
            }
        });
        self.unresolved(name, from);
        None
    }

    /// What is said of leaving `param` out (0042 section 2).
    const fn description_resolves(&mut self, key: MessageKey, param: DeclaredName, from: DefinitionSite) {
        if let Some(message) = self.message_resolves(key, from)
            && has_argument(message.text)
        {
            self.report(DefinitionProblem::DescriptionHasArguments { param });
        }
    }

    const fn optional_message_resolves(&mut self, key: Option<MessageKey>, from: DefinitionSite) {
        if let Some(key) = key {
            self.message_resolves(key, from);
        }
    }

    const fn optional_phrase_resolves(&mut self, key: Option<PhraseKey>, from: DefinitionSite) {
        if let Some(key) = key {
            self.phrase_resolves(key, from);
        }
    }

    const fn noun_resolves(&mut self, noun: NounPhrase, one: DefinitionSite, many: DefinitionSite) {
        self.phrase_resolves(noun.one, one);
        self.phrase_resolves(noun.many, many);
    }

    const fn document_resolves(&mut self, id: DocumentKindId, from: DefinitionSite) {
        let name = declared(WireIdFamily::DocumentKind, id.0);
        match self.find_document(id) {
            Some(found) => self.exists_where_needed(found.offered_on, name, from),
            None => self.unresolved(name, from),
        }
    }

    const fn collection_resolves(&mut self, id: CollectionId, from: DefinitionSite) -> Option<&'static CollectionDeclaration> {
        let name = declared(WireIdFamily::Collection, id.0);
        let found = self.find_collection(id);
        match found {
            Some(found) => self.exists_where_needed(found.offered_on, name, from),
            None => self.unresolved(name, from),
        }
        found
    }

    const fn action_resolves(&mut self, id: ActionId, from: DefinitionSite) {
        let name = declared(WireIdFamily::Action, id.0);
        match self.find_action(id) {
            Some(found) => self.exists_where_needed(found.offered_on, name, from),
            None => self.unresolved(name, from),
        }
    }

    const fn optional_action_resolves(&mut self, id: Option<ActionId>, from: DefinitionSite) {
        if let Some(id) = id {
            self.action_resolves(id, from);
        }
    }

    const fn relevances_resolve(&mut self, relevances: &[ActionRelevance], from: DefinitionSite) {
        offered!(self on LAPSES => {
            for_each!(relevance in relevances => { self.action_resolves(relevance.action, from); });
        });
    }

    const fn operation_resolves(&mut self, id: OperationId, from: DefinitionSite) -> Option<&'static OperationDeclaration> {
        let name = declared(WireIdFamily::Operation, id.0);
        let found = self.find_operation(id);
        match found {
            Some(found) => self.exists_where_needed(found.offered_on, name, from),
            None => self.unresolved(name, from),
        }
        found
    }

    const fn param_resolves(
        &mut self,
        id: ParamId,
        operation: &OperationDeclaration,
        from: DefinitionSite,
    ) -> Option<&'static ParamDeclaration> {
        let name = owned(WireIdFamily::Param, id.0, WireIdFamily::Operation, operation.id.0);
        for_each!(param in operation.params => {
            if same(param.id.0, id.0) {
                self.exists_where_needed(param.offered_on, name, from);
                return Some(param);
            }
        });
        self.unresolved(name, from);
        None
    }

    const fn column_resolves(&mut self, id: ColumnId, collection: &CollectionDeclaration, from: DefinitionSite) {
        let name = owned(WireIdFamily::Column, id.0, WireIdFamily::Collection, collection.id.0);
        for_each!(column in collection.columns => {
            if same(column.id.0, id.0) {
                self.exists_where_needed(column.offered_on, name, from);
                return;
            }
        });
        self.unresolved(name, from);
    }

    const fn fact_sheet_resolves(&mut self, id: FactSheetId, from: DefinitionSite) -> Option<&'static FactSheetDeclaration> {
        let name = declared(WireIdFamily::FactSheet, id.0);
        let found = self.find_fact_sheet(id);
        match found {
            Some(found) => self.exists_where_needed(found.offered_on, name, from),
            None => self.unresolved(name, from),
        }
        found
    }

    const fn fact_resolves(&mut self, id: FactId, sheet: &FactSheetDeclaration, from: DefinitionSite) {
        let name = owned(WireIdFamily::Fact, id.0, WireIdFamily::FactSheet, sheet.id.0);
        for_each!(fact in sheet.facts => {
            if same(fact.id.0, id.0) {
                self.exists_where_needed(fact.offered_on, name, from);
                return;
            }
        });
        self.unresolved(name, from);
    }

    const fn scene_resolves(&mut self, id: SceneId, from: DefinitionSite) {
        for_each!(scene in self.definition.scenes => {
            if same(scene.id().0, id.0) {
                self.exists_where_needed(scene.offered_on(), declared(WireIdFamily::Scene, id.0), from);
                return;
            }
        });
        self.unresolved(declared(WireIdFamily::Scene, id.0), from);
    }

    const fn setting_resolves(&mut self, id: SettingId, from: DefinitionSite) -> Option<&'static SettingDeclaration> {
        let mut index = 0;
        let name = declared(WireIdFamily::Setting, id.0);
        while let Some((setting, offered_on)) = nth_setting(&self.definition.settings, index) {
            if same(setting.id.0, id.0) {
                self.exists_where_needed(offered_on, name, from);
                return Some(setting);
            }
            index += 1;
        }
        self.unresolved(name, from);
        None
    }

    const fn observable_resolves(&mut self, id: ObservableId, from: DefinitionSite) -> Option<&'static ObservableDeclaration> {
        let name = declared(WireIdFamily::Observable, id.0);
        let found = self.find_observable(id);
        match found {
            Some(found) => self.exists_where_needed(found.offered_on, name, from),
            None => self.unresolved(name, from),
        }
        found
    }

    /// An `Observable<bool>` is declared, and declared as a yes-or-no.
    const fn flag_resolves(&mut self, flag: Observable<bool>, from: DefinitionSite) -> Option<&'static ObservableDeclaration> {
        let found = self.observable_resolves(flag.id(), from);
        if let Some(observable) = found
            && !matches!(observable.value, CellValueType::Flag)
        {
            self.report(DefinitionProblem::ObservableIsNotAFlag { observable: flag.id(), from });
        }
        found
    }

    // ---- The rules of each kind of declaration ----

    const fn check_phrase(&mut self, phrase: &PhraseDeclaration) {
        self.check_phrase_style(phrase.key, PhraseStyle::Title, phrase.title_style);
        self.check_phrase_style(phrase.key, PhraseStyle::Sentence, phrase.sentence_style);

        let style = match (ends_in_question_mark(phrase.title_style), ends_in_question_mark(phrase.sentence_style)) {
            (true, false) => PhraseStyle::Title,
            (false, true) => PhraseStyle::Sentence,
            (true, true) | (false, false) => return,
        };
        self.report(DefinitionProblem::PhraseBreach { phrase: phrase.key, style, breach: PhraseBreach::QuestionInOneCasing });
    }

    /// 0015 D2.
    const fn check_message(&mut self, message: &MessageDeclaration) {
        let breach = match message.text.as_bytes() {
            [] => MessageBreach::NotWritten,
            [.., b'.' | b'!' | b'?'] => return,
            _ => MessageBreach::LastSentenceOpen,
        };
        self.report(DefinitionProblem::MessageBreach { message: message.key, breach });
    }

    /// 0002 D8.1.
    const fn check_phrase_style(&mut self, phrase: PhraseKey, style: PhraseStyle, text: &'static str) {
        if text.is_empty() {
            self.report(DefinitionProblem::PhraseBreach { phrase, style, breach: PhraseBreach::NotWritten });
            return;
        }
        if has_ellipsis(text) {
            self.report(DefinitionProblem::PhraseBreach { phrase, style, breach: PhraseBreach::Ellipsis });
        } else if ends_in_punctuation(text) {
            self.report(DefinitionProblem::PhraseBreach { phrase, style, breach: PhraseBreach::TrailingPunctuation });
        }
        if has_mnemonic_marker(text) {
            self.report(DefinitionProblem::PhraseBreach { phrase, style, breach: PhraseBreach::MnemonicMarker });
        }
    }

    const fn check_collection(&mut self, collection: &CollectionDeclaration) {
        let name = declared(WireIdFamily::Collection, collection.id.0);
        self.noun_resolves(collection.item, at(name, "item.one"), at(name, "item.many"));
        self.column_resolves(collection.default_sort.0, collection, at(name, "default_sort"));

        let mut has_identifying = false;
        for_each!(column in collection.columns => {
            let column_name = owned(WireIdFamily::Column, column.id.0, WireIdFamily::Collection, collection.id.0);
            offered!(self on column.offered_on => { self.phrase_resolves(column.title, at(column_name, "title")); });
            if matches!(column.sort, ColumnSort::ByCollatedText) && !matches!(column.value, CellValueType::Text | CellValueType::Kind) {
                self.report(DefinitionProblem::ColumnClaimDoesNotFit { column: column_name, claim: ColumnClaim::SortsAsText });
            }
            if column.summable && !matches!(column.value, CellValueType::ByteCount | CellValueType::Count) {
                self.report(DefinitionProblem::ColumnClaimDoesNotFit { column: column_name, claim: ColumnClaim::Summable });
            }
            if matches!(column.standing, ColumnStanding::Identifying) {
                if has_identifying {
                    self.report(DefinitionProblem::ExtraIdentifyingColumn { column: column_name });
                }
                has_identifying = true;
                self.exists_where_needed(column.offered_on, column_name, at(name, "columns"));
            }
        });
        if !has_identifying {
            self.report(DefinitionProblem::NoIdentifyingColumn { collection: collection.id });
        }
    }

    const fn check_operation(&mut self, operation: &OperationDeclaration) {
        let name = declared(WireIdFamily::Operation, operation.id.0);
        self.optional_phrase_resolves(operation.verb, at(name, "verb"));
        match operation.target {
            OperationTarget::Application => {}
            OperationTarget::Document(kind) => self.document_resolves(kind, at(name, "target")),
            OperationTarget::DocumentOrFiles(kind) => {
                self.document_resolves(kind, at(name, "target"));
                if matches!(operation.answers, OperationAnswers::ForEach { .. }) {
                    self.report(DefinitionProblem::AnswersForEachOfFiles { operation: operation.id });
                }
                if operation.is_destructive() {
                    self.report(DefinitionProblem::DestroysInFiles { operation: operation.id });
                }
            }
        }
        if let OperationRuns::AsJob { activity, act, serves: _, doubts } = operation.runs {
            self.phrase_resolves(activity, at(name, "runs.activity"));
            self.phrase_resolves(act, at(name, "runs.act"));
            if let OperationJobDoubts::MayAsk { go_on } = doubts {
                self.phrase_resolves(go_on, at(name, "runs.doubts.go_on"));
            }
        }
        self.apple_event_is_distinct(operation, at(name, "scripting.apple_event"));
        if let OperationAnswers::ForEach { param } = operation.answers
            && let Some(param) = self.param_resolves(param, operation, at(name, "answers.param"))
            && !matches!(param.value, ParamType::ExistingFiles { many: true })
        {
            let param = owned(WireIdFamily::Param, param.id.0, WireIdFamily::Operation, operation.id.0);
            self.report(DefinitionProblem::AnswersForEachOfOne { operation: operation.id, param });
        }

        for_each!(param in operation.params => {
            offered!(self on param.offered_on => { self.check_param(param, operation); });
        });
    }

    const fn check_param(&mut self, param: &ParamDeclaration, operation: &OperationDeclaration) {
        let param_name = owned(WireIdFamily::Param, param.id.0, WireIdFamily::Operation, operation.id.0);
        self.phrase_resolves(param.label, at(param_name, "label"));

        match param.value {
            ParamType::NewFile { kind } => self.document_resolves(kind, at(param_name, "value.kind")),
            ParamType::Entries { of } => {
                self.collection_resolves(of, at(param_name, "value.of"));
            }
            ParamType::Choice(choices) => {
                self.choice_labels_resolve(choices, choices_of(operation, param));
            }
            ParamType::ExistingFiles { .. }
            | ParamType::DestinationDirectory
            | ParamType::Flag
            | ParamType::Number { .. }
            | ParamType::Text(_)
            | ParamType::Secret => {}
        }

        match param.default {
            ParamDefault::Fixed(constant) => {
                self.constant_fits(constant, param.value, choices_of(operation, param), at(param_name, "default"));
                if matches!((constant, param.value), (ParamConstant::Everything, ParamType::Entries { .. })) && operation.is_destructive() {
                    self.report(DefinitionProblem::EverythingByDefaultDestroys { param: param_name });
                }
            }
            ParamDefault::FromSetting(setting) => {
                if let Some(setting) = self.setting_resolves(setting, at(param_name, "default"))
                    && !param_takes_setting(param.value, setting.value)
                {
                    self.report(DefinitionProblem::ParamTakesSomethingElse {
                        from: at(param_name, "default"),
                        param: param_name,
                        supplied: SuppliedValue::Setting(setting.id),
                    });
                }
            }
            ParamDefault::Computed { described } => self.description_resolves(described, param_name, at(param_name, "default.described")),
            ParamDefault::Absent { means } => {
                self.description_resolves(means, param_name, at(param_name, "default.means"));
                if matches!(param.value, ParamType::Flag | ParamType::Entries { .. }) {
                    self.report(DefinitionProblem::AbsentDoesNotFit { param: param_name });
                }
            }
            ParamDefault::Required => {}
        }
    }

    /// Compiled scripts keep the event's code and not the verb, so two verbs
    /// with one code are one verb.
    const fn apple_event_is_distinct(&mut self, operation: &OperationDeclaration, from: DefinitionSite) {
        let OperationScripting::Scripted { apple_event, .. } = operation.scripting else { return };
        for_each!(earlier in self.definition.operations => {
            if same(earlier.id.0, operation.id.0) {
                return;
            }
            if let OperationScripting::Scripted { apple_event: taken, .. } = earlier.scripting
                && same_code(apple_event.class.0, taken.class.0)
                && same_code(apple_event.event.0, taken.event.0)
            {
                self.report(DefinitionProblem::NotDistinctForScripts { from });
                return;
            }
        });
    }

    /// Items of `of` (of any collection, if `None`) are supplied for `param`.
    const fn param_takes_entries(&mut self, param: &ParamDeclaration, name: DeclaredName, of: Option<CollectionId>, from: DefinitionSite) {
        let takes = match (param.value, of) {
            (ParamType::Entries { of: taken }, Some(of)) => {
                // One that is not declared is reported where it is named.
                same(taken.0, of.0) || self.find_collection(taken).is_none() || self.find_collection(of).is_none()
            }
            (ParamType::Entries { .. }, None) => true,
            _ => false,
        };
        if !takes {
            self.report(DefinitionProblem::ParamTakesSomethingElse { from, param: name, supplied: SuppliedValue::Entries });
        }
    }

    const fn choice_labels_resolve(&mut self, choices: &[ChoiceDeclaration], within: DeclaredWithin) {
        for_each!(choice in choices => {
            let name = DeclaredName { family: WireIdFamily::Choice, id: choice.id.0, within };
            offered!(self on choice.offered_on => { self.phrase_resolves(choice.label, at(name, "label")); });
        });
    }

    /// `within` is what the choices are declared in, where the value is one.
    const fn constant_fits(&mut self, constant: ParamConstant, value: ParamType, within: DeclaredWithin, from: DefinitionSite) {
        let takes = match value {
            ParamType::Flag => {
                if matches!(constant, ParamConstant::Flag(_)) {
                    return;
                }
                ConstantTaken::Flag
            }
            ParamType::Choice(choices) => {
                if let ParamConstant::Choice(chosen) = constant {
                    for_each!(choice in choices => {
                        if same(choice.id.0, chosen.0) {
                            self.exists_where_needed(choice.offered_on, DeclaredName { family: WireIdFamily::Choice, id: chosen.0, within }, from);
                            return;
                        }
                    });
                }
                ConstantTaken::DeclaredChoice
            }
            ParamType::Number { min, max } => {
                if let ParamConstant::Number(number) = constant
                    && min <= number
                    && number <= max
                {
                    return;
                }
                ConstantTaken::Number { min, max }
            }
            ParamType::Text(_) => {
                if matches!(constant, ParamConstant::Text(_)) {
                    return;
                }
                ConstantTaken::Text
            }
            ParamType::Entries { .. } => {
                if matches!(constant, ParamConstant::Everything) {
                    return;
                }
                ConstantTaken::Everything
            }
            ParamType::ExistingFiles { .. }
            | ParamType::DestinationDirectory
            | ParamType::NewFile { .. }
            | ParamType::Secret => ConstantTaken::Nothing,
        };
        self.report(DefinitionProblem::ConstantDoesNotFit { from, constant, takes });
    }

    const fn check_action(&mut self, action: &ActionDeclaration) {
        let name = declared(WireIdFamily::Action, action.id.0);

        if let ActionNaming::Named { phrase, .. } = action.naming {
            self.phrase_resolves(phrase, at(name, "naming.phrase"));
        }
        let group = declared(WireIdFamily::ActionGroup, action.group.0);
        match self.find_group(action.group) {
            Some(found) => self.exists_where_needed(found.offered_on, group, at(name, "group")),
            None => self.unresolved(group, at(name, "group")),
        }
        if let ActionAvailability::When(flag) = action.enabled {
            self.flag_resolves(flag, at(name, "enabled"));
        }
        if self.acts_on_a_document(action) && !self.definition.waits_for_a_document(action) {
            self.report(DefinitionProblem::OfferedWithoutItsDocument { action: action.id });
        }

        match action.effect {
            ActionEffect::Performs { operation, bindings } => {
                if let Some(operation) = self.operation_resolves(operation, at(name, "effect.operation")) {
                    if matches!(action.naming, ActionNaming::Standard(StandardActionRole::Open)) {
                        self.each_opened_file_is_answered_for(action, operation);
                    }
                    let from = at(name, "effect.bindings");
                    let mut asks_here = false;
                    for_each!(entry, index in bindings => {
                        if let Some(param) = offered!(self on LAPSES => { self.param_resolves(entry.param, operation, from) }) {
                            let param_name = owned(WireIdFamily::Param, param.id.0, WireIdFamily::Operation, operation.id.0);
                            offered!(self on param.offered_on => {
                                match entry.binding {
                                    ParamBinding::Fixed(constant) => {
                                        self.constant_fits(constant, param.value, choices_of(operation, param), from);
                                    }
                                    // Of whichever collection is in front, so any will do here.
                                    ParamBinding::CurrentSelection => self.param_takes_entries(param, param_name, None, from),
                                    // One that exists nowhere with the action is not asked for.
                                    ParamBinding::Ask if !self.on.is_empty() => {
                                        asks_here = true;
                                        if matches!(param.default, ParamDefault::Absent { .. }) && !matches!(param.value, ParamType::Secret | ParamType::Text(_)) {
                                            self.report(DefinitionProblem::AskedMayBeAbsent { action: action.id, param: param_name });
                                        }
                                    }
                                    ParamBinding::Ask | ParamBinding::Default => {}
                                }
                            });
                            if is_bound_before(bindings, index) {
                                self.report(DefinitionProblem::ParamBoundTwice { action: action.id, param: param_name });
                            }
                        }
                    });
                    if asks_here && matches!(action.naming, ActionNaming::Named { .. }) && operation.verb.is_none() {
                        self.report(DefinitionProblem::VerbMissing { action: action.id, operation: operation.id });
                    }
                }
            }
            ActionEffect::Presents(Presentable::Scene(scene)) => self.scene_resolves(scene, at(name, "effect")),
            ActionEffect::Presents(Presentable::Settings | Presentable::About) => {}
            ActionEffect::Toggles(flag) => {
                if let Some(observable) = self.flag_resolves(flag, at(name, "effect"))
                    && matches!(observable.source, ObservableSource::DerivedByApp { .. })
                {
                    self.report(DefinitionProblem::ToggledObservableIsDerived { action: action.id, observable: flag.id() });
                }
            }
            ActionEffect::TogglesSetting(flag) => {
                let from = at(name, "effect");
                if let Some(setting) = self.setting_resolves(flag.id(), from)
                    && !matches!(setting.value, SettingType::Flag)
                {
                    self.report(DefinitionProblem::SettingIsNotAFlag { setting: flag.id(), from });
                }
            }
            ActionEffect::RoleDefined => {
                let role = match action.naming {
                    ActionNaming::Standard(role) => Some(role),
                    ActionNaming::Named { .. } => None,
                };
                if !matches!(role, Some(role) if role_fixes_an_effect(role)) {
                    self.report(DefinitionProblem::EffectNotDefinedByRole { action: action.id, role });
                }
            }
        }
    }

    /// Of several files each is opened as a document of its own (0021 item 1.3), so whoever asked is
    /// told of each what became of it (0029 item 1).
    const fn each_opened_file_is_answered_for(&mut self, action: &ActionDeclaration, operation: &OperationDeclaration) {
        for_each!(param in operation.params => {
            if matches!(param.value, ParamType::ExistingFiles { many: true })
                && !matches!(operation.answers, OperationAnswers::ForEach { param: answered } if same(answered.0, param.id.0))
            {
                let param = owned(WireIdFamily::Param, param.id.0, WireIdFamily::Operation, operation.id.0);
                self.report(DefinitionProblem::OpensSeveralAndAnswersAsOne { action: action.id, param });
            }
        });
    }

    /// Is what it does done to a document, or about one? One whose operation or
    /// scene is not declared is reported where it is named.
    const fn acts_on_a_document(&self, action: &ActionDeclaration) -> bool {
        match action.effect {
            ActionEffect::Performs { operation, .. } => {
                matches!(self.find_operation(operation), Some(operation) if matches!(operation.target, OperationTarget::Document(_) | OperationTarget::DocumentOrFiles(_)))
            }
            ActionEffect::Presents(Presentable::Scene(shown)) => {
                for_each!(scene in self.definition.scenes => {
                    if let SceneDeclaration::FactSheet(sheet) = scene
                        && same(sheet.id.0, shown.0)
                    {
                        return true;
                    }
                });
                false
            }
            ActionEffect::Presents(Presentable::Settings | Presentable::About) | ActionEffect::Toggles(_) | ActionEffect::TogglesSetting(_) | ActionEffect::RoleDefined => false,
        }
    }

    const fn check_scene(&mut self, scene: &SceneDeclaration) {
        match scene {
            SceneDeclaration::Browser(browser) => self.check_browser(browser),
            SceneDeclaration::FactSheet(sheet) => {
                let name = declared(WireIdFamily::Scene, sheet.id.0);
                self.document_resolves(sheet.document, at(name, "document"));
                self.part_exists_with_scene(sheet.detail.id, sheet.detail.offered_on, at(name, "detail"));
                offered!(self on sheet.detail.offered_on => { self.check_detail(&sheet.detail); });
                if !matches!(sheet.detail.describes, DetailSubject::Document) {
                    self.report(DefinitionProblem::DetailWithoutSelection { scene: sheet.id, part: sheet.detail.id });
                }
                self.relevances_resolve(sheet.actions, at(name, "actions"));
            }
        }
    }

    /// For a part its scene is nothing without.
    const fn part_exists_with_scene(&mut self, part: PartId, offered_on: PlatformSet, from: DefinitionSite) {
        self.exists_where_needed(offered_on, declared(WireIdFamily::Part, part.0), from);
    }

    const fn check_browser(&mut self, browser: &BrowserSceneDeclaration) {
        let name = declared(WireIdFamily::Scene, browser.id.0);
        self.document_resolves(browser.document, at(name, "document"));
        self.relevances_resolve(browser.actions, at(name, "actions"));

        self.part_exists_with_scene(browser.collection.id, browser.collection.offered_on, at(name, "collection"));
        offered!(self on browser.collection.offered_on => { self.check_collection_part(&browser.collection); });
        if let Some(collection) = self.find_collection(browser.collection.collection)
            && matches!(collection.shape, CollectionShape::Hierarchical)
        {
            match browser.location {
                Some(location) => self.part_exists_with_scene(location.id, location.offered_on, at(name, "location")),
                None => self.report(DefinitionProblem::HierarchyWithoutLocation { scene: browser.id, collection: collection.id }),
            }
        }
        if let Some(detail) = &browser.detail {
            offered!(self on detail.offered_on => { self.check_detail(detail); });
        }

        for_each!(placeholder in browser.placeholders => {
            let part = declared(WireIdFamily::Part, placeholder.id.0);
            offered!(self on placeholder.offered_on => {
                match placeholder.shown_when {
                    PlaceholderCondition::NoDocument => {
                        if let Some(way_out) = placeholder.way_out
                            && let Some(action) = self.find_action(way_out)
                            && self.definition.waits_for_a_document(action)
                        {
                            self.report(DefinitionProblem::WayOutNeedsADocument { part: placeholder.id, action: way_out });
                        }
                    }
                    PlaceholderCondition::While(flag) => {
                        self.flag_resolves(flag, at(part, "shown_when"));
                    }
                }
                self.phrase_resolves(placeholder.heading, at(part, "heading"));
                self.optional_message_resolves(placeholder.explanation, at(part, "explanation"));
                self.optional_action_resolves(placeholder.way_out, at(part, "way_out"));
            });
        });
        if let Some(unreadable) = &browser.unreadable {
            let part = declared(WireIdFamily::Part, unreadable.id.0);
            offered!(self on unreadable.offered_on => {
                self.phrase_resolves(unreadable.heading, at(part, "heading"));
                self.phrase_resolves(unreadable.incomplete, at(part, "incomplete"));
                self.optional_action_resolves(unreadable.way_out, at(part, "way_out"));
                self.optional_action_resolves(unreadable.way_past, at(part, "way_past"));
            });
        }
        if let Some(in_doubt) = &browser.in_doubt {
            offered!(self on in_doubt.offered_on => {
                let part = declared(WireIdFamily::Part, in_doubt.id.0);
                self.message_resolves(in_doubt.described_in_more_than_one_way, at(part, "described_in_more_than_one_way"));
                self.message_resolves(in_doubt.opened_though_damaged, at(part, "opened_though_damaged"));
            });
        }
        for_each!(notice in browser.notices => {
            let part = declared(WireIdFamily::Part, notice.id.0);
            offered!(self on notice.offered_on => {
                self.flag_resolves(notice.shown_when, at(part, "shown_when"));
                self.message_resolves(notice.message, at(part, "message"));
                self.optional_action_resolves(notice.remedy, at(part, "remedy"));
            });
        });
        for_each!(region in browser.hand_written => {
            let part = declared(WireIdFamily::Part, region.id.0);
            offered!(self on LAPSES => {
                for_each!(observable in region.reads => { self.observable_resolves(*observable, at(part, "reads")); });
                for_each!(action in region.invokes => { self.action_resolves(*action, at(part, "invokes")); });
            });
        });
    }

    const fn check_collection_part(&mut self, part: &CollectionPart) {
        let name = declared(WireIdFamily::Part, part.id.0);
        self.collection_resolves(part.collection, at(name, "collection"));
        self.action_resolves(part.activation, at(name, "activation"));
        self.relevances_resolve(part.selection_actions, at(name, "selection_actions"));

        if let Some(drag) = part.drag_out {
            offered!(self on drag.offered_on => { self.check_drag_out(&drag, part.collection, name); });
        }
        if let Some(drop) = part.drop_in {
            offered!(self on drop.offered_on => { self.check_drop_in(&drop, name); });
        }
    }

    const fn check_drag_out(&mut self, drag: &DragOutDeclaration, collection: CollectionId, part: DeclaredName) {
        let Some(operation) = self.operation_resolves(drag.performs, at(part, "drag_out.performs")) else { return };

        let from = at(part, "drag_out.destination");
        if let Some(destination) = self.param_resolves(drag.destination, operation, from)
            && !matches!(destination.value, ParamType::DestinationDirectory)
        {
            let param = owned(WireIdFamily::Param, destination.id.0, WireIdFamily::Operation, operation.id.0);
            self.report(DefinitionProblem::ParamTakesSomethingElse { from, param, supplied: SuppliedValue::DropDestination });
        }

        let from = at(part, "drag_out.entries");
        if let Some(entries) = self.param_resolves(drag.entries, operation, from) {
            let param = owned(WireIdFamily::Param, entries.id.0, WireIdFamily::Operation, operation.id.0);
            self.param_takes_entries(entries, param, Some(collection), from);
        }
    }

    const fn check_drop_in(&mut self, drop: &DropInDeclaration, part: DeclaredName) {
        let Some(operation) = self.operation_resolves(drop.performs, at(part, "drop_in.performs")) else { return };

        let from = at(part, "drop_in.sources");
        if let Some(sources) = self.param_resolves(drop.sources, operation, from)
            && !matches!(sources.value, ParamType::ExistingFiles { many: true })
        {
            let param = owned(WireIdFamily::Param, sources.id.0, WireIdFamily::Operation, operation.id.0);
            self.report(DefinitionProblem::ParamTakesSomethingElse { from, param, supplied: SuppliedValue::DroppedFiles });
        }
    }

    const fn check_detail(&mut self, detail: &DetailPart) {
        self.fact_sheet_resolves(detail.facts, at(declared(WireIdFamily::Part, detail.id.0), "facts"));
    }

    const fn check_question(&mut self, question: &QuestionDeclaration) {
        let name = declared(WireIdFamily::Question, question.id.0);
        self.heading_resolves(question.heading, at(name, "heading"));
        self.optional_message_resolves(question.body, at(name, "body"));

        let mut dismissal_resolves = false;
        for_each!(choice in question.choices => {
            let choice_name = owned(WireIdFamily::Choice, choice.id.0, WireIdFamily::Question, question.id.0);
            offered!(self on choice.offered_on => { self.phrase_resolves(choice.label, at(choice_name, "label")); });
            if same(choice.id.0, question.if_dismissed.0) {
                dismissal_resolves = true;
                self.exists_where_needed(choice.offered_on, choice_name, at(name, "if_dismissed"));
                if matches!(choice.role, QuestionChoiceRole::ProceedDestructively) {
                    self.report(DefinitionProblem::DismissalIsDestructive { question: question.id, choice: choice_name });
                }
            }
        });
        if !dismissal_resolves {
            let choice = owned(WireIdFamily::Choice, question.if_dismissed.0, WireIdFamily::Question, question.id.0);
            self.unresolved(choice, at(name, "if_dismissed"));
        }
    }

    const fn check_settings_page(&mut self, page: &SettingsPageDeclaration) {
        let page_name = declared(WireIdFamily::SettingsPage, page.id.0);
        self.phrase_resolves(page.title, at(page_name, "title"));

        for_each!(group in page.groups => {
            offered!(self on group.offered_on => {
                self.optional_phrase_resolves(group.title, at(page_name, "groups.title"));
                for_each!(setting in group.settings => {
                    offered!(self on setting.offered_on => { self.check_setting(setting); });
                });
            });
        });
    }

    const fn check_setting(&mut self, setting: &SettingDeclaration) {
        let name = declared(WireIdFamily::Setting, setting.id.0);
        self.phrase_resolves(setting.label, at(name, "label"));
        self.optional_message_resolves(setting.explanation, at(name, "explanation"));

        // A setting's types are a parameter's, but for the folder, whose only
        // constant is "none chosen yet".
        let value = match setting.value {
            SettingType::Flag => ParamType::Flag,
            SettingType::Choice(choices) => {
                self.choice_labels_resolve(choices, DeclaredWithin::Owner(WireIdFamily::Setting, setting.id.0));
                ParamType::Choice(choices)
            }
            SettingType::Number { min, max } => ParamType::Number { min, max },
            SettingType::Text => ParamType::Text(TextRule::FreeText),
            SettingType::Directory => {
                if !matches!(setting.default, ParamConstant::NoDirectoryChosen) {
                    self.report(DefinitionProblem::ConstantDoesNotFit {
                        from: at(name, "default"),
                        constant: setting.default,
                        takes: ConstantTaken::NoDirectoryChosen,
                    });
                }
                return;
            }
        };
        self.constant_fits(setting.default, value, DeclaredWithin::Owner(WireIdFamily::Setting, setting.id.0), at(name, "default"));
    }

    const fn check_automation_class(&mut self, class: &AutomationClassDeclaration) {
        let holder = DefinitionHolder::AutomationClass(class.name);
        let collection = self.automation_subject_resolves(class.represents, DefinitionSite { holder, field: "represents" });
        offered!(self on LAPSES => {
            for_each!(element in class.elements => {
                self.automation_subject_resolves(*element, DefinitionSite { holder, field: "elements" });
            });
        });

        for_each!(property, index in class.properties => {
            let holder = DefinitionHolder::AutomationProperty { class: class.name, property: property.name };
            let mut earlier = 0;
            while earlier < index {
                let other = &class.properties[earlier];
                self.script_names_differ(holder, (property.name, property.code.0), (other.name, other.code.0));
                earlier += 1;
            }

            let from = DefinitionSite { holder, field: "reads" };
            offered!(self on property.offered_on => {
                match property.reads {
                    AutomationPropertySource::Observable(observable) => {
                        if let Some(found) = self.observable_resolves(observable, from)
                            && !class_has_scope(class.represents, found.scope())
                        {
                            let (scope, of) = (found.scope(), class.represents);
                            self.report(DefinitionProblem::ObservableOfAnotherScope { observable, from, scope, of });
                        }
                    }
                    AutomationPropertySource::Column(column) => match (collection, class.represents) {
                        (Some(collection), _) => self.column_resolves(column, collection, from),
                        // The collection itself did not resolve, and that is reported.
                        (None, AutomationSubject::Item(_)) => {}
                        (None, AutomationSubject::Application | AutomationSubject::Document(_)) => {
                            self.unresolved(declared(WireIdFamily::Column, column.0), from);
                        }
                    },
                    AutomationPropertySource::Setting(setting) => {
                        self.setting_resolves(setting, from);
                        if !matches!(class.represents, AutomationSubject::Application) {
                            self.report(DefinitionProblem::SettingOutsideApplication { setting, from });
                        }
                    }
                    AutomationPropertySource::Fact { sheet, fact } => {
                        if matches!(class.represents, AutomationSubject::Application) {
                            let fact = owned(WireIdFamily::Fact, fact.0, WireIdFamily::FactSheet, sheet.0);
                            self.report(DefinitionProblem::FactOutsideDocument { fact, from });
                        } else if let Some(sheet) = self.fact_sheet_resolves(sheet, from) {
                            self.fact_resolves(fact, sheet, from);
                        }
                    }
                }
            });
        });
    }

    const fn class_is_distinct(&mut self, class: &AutomationClassDeclaration, index: usize) {
        let mut earlier = 0;
        while earlier < index {
            let other = &self.definition.automation.classes[earlier];
            let holder = DefinitionHolder::AutomationClass(class.name);
            self.script_names_differ(holder, (class.name, class.code.0), (other.name, other.code.0));
            earlier += 1;
        }
    }

    const fn script_names_differ(&mut self, holder: DefinitionHolder, this: (&str, [u8; 4]), earlier: (&str, [u8; 4])) {
        if same(this.0, earlier.0) {
            self.report(DefinitionProblem::NotDistinctForScripts { from: DefinitionSite { holder, field: "name" } });
        }
        if same_code(this.1, earlier.1) {
            self.report(DefinitionProblem::NotDistinctForScripts { from: DefinitionSite { holder, field: "code" } });
        }
    }

    /// Resolves what an automation class stands for; the collection, if it is
    /// one's item.
    const fn automation_subject_resolves(
        &mut self,
        subject: AutomationSubject,
        from: DefinitionSite,
    ) -> Option<&'static CollectionDeclaration> {
        match subject {
            AutomationSubject::Application => None,
            AutomationSubject::Document(kind) => {
                self.document_resolves(kind, from);
                None
            }
            AutomationSubject::Item(collection) => self.collection_resolves(collection, from),
        }
    }
}

impl AppDefinition {
    /// Is this action shut wherever there is no document (0025 item 1)? Then it has
    /// no business in a place that has none, which is conformance property C14 of a
    /// plan.
    ///
    /// Of an action enabled by an observable that is not declared the answer is yes:
    /// that is reported where it is named, and is not a second problem.
    pub const fn waits_for_a_document(&self, action: &ActionDeclaration) -> bool {
        match action.enabled {
            ActionAvailability::Always => false,
            ActionAvailability::InADocument => true,
            ActionAvailability::When(flag) => {
                for_each!(observable in self.observables => {
                    if same(observable.id.0, flag.id().0) {
                        return matches!(observable.scope(), ObservableScope::OfADocument);
                    }
                });
                true
            }
        }
    }
}

/// The roles whose effect is the role's own (0002 D3, `RoleDefined`).
const fn role_fixes_an_effect(role: StandardActionRole) -> bool {
    match role {
        StandardActionRole::Close
        | StandardActionRole::Quit
        | StandardActionRole::OpenRecent
        | StandardActionRole::SelectAll
        | StandardActionRole::Find
        | StandardActionRole::Help => true,
        StandardActionRole::New
        | StandardActionRole::Open
        | StandardActionRole::Preferences
        | StandardActionRole::About
        | StandardActionRole::Cut
        | StandardActionRole::Copy
        | StandardActionRole::Paste
        | StandardActionRole::Delete
        | StandardActionRole::Rename
        | StandardActionRole::Properties => false,
    }
}

/// Does an object of this class have the observables of this scope (0025 item 1)?
/// An item has none: what is true of one is a column or a fact.
const fn class_has_scope(class: AutomationSubject, scope: ObservableScope) -> bool {
    matches!(
        (class, scope),
        (AutomationSubject::Application, ObservableScope::OfTheApp) | (AutomationSubject::Document(_), ObservableScope::OfADocument)
    )
}

/// Is the parameter of `bindings[index]` also bound by an earlier entry?
const fn is_bound_before(bindings: &[ParamBindingEntry], index: usize) -> bool {
    let mut earlier = 0;
    while earlier < index {
        if same(bindings[earlier].param.0, bindings[index].param.0) {
            return true;
        }
        earlier += 1;
    }
    false
}

/// Can the parameter take every value the setting can have?
const fn param_takes_setting(param: ParamType, setting: SettingType) -> bool {
    match (param, setting) {
        (ParamType::Flag, SettingType::Flag)
        | (ParamType::Text(_), SettingType::Text)
        | (ParamType::DestinationDirectory, SettingType::Directory) => true,
        (ParamType::Number { min, max }, SettingType::Number { min: least, max: most }) => min <= least && most <= max,
        (ParamType::Choice(taken), SettingType::Choice(possible)) => {
            for_each!(choice in possible => {
                let mut index = 0;
                while index < taken.len() && !same(taken[index].id.0, choice.id.0) {
                    index += 1;
                }
                if index == taken.len() {
                    return false;
                }
            });
            true
        }
        _ => false,
    }
}

// ---- Naming things in diagnostics ----

/// What the choices of a parameter are declared in.
const fn choices_of(operation: &OperationDeclaration, param: &ParamDeclaration) -> DeclaredWithin {
    DeclaredWithin::Param { operation: operation.id.0, param: param.id.0 }
}

const fn declared(family: WireIdFamily, id: &'static str) -> DeclaredName {
    DeclaredName { family, id, within: DeclaredWithin::Definition }
}

const fn owned(family: WireIdFamily, id: &'static str, owner_family: WireIdFamily, owner: &'static str) -> DeclaredName {
    DeclaredName { family, id, within: DeclaredWithin::Owner(owner_family, owner) }
}

const fn at(name: DeclaredName, field: &'static str) -> DefinitionSite {
    DefinitionSite { holder: DefinitionHolder::Declared(name), field }
}

// ---- Families spread over several tables ----

/// The *n*th part of all the scenes, in the order their fields are declared.
const fn nth_part(scenes: &'static [SceneDeclaration], wanted: usize) -> Option<PartId> {
    let mut passed = 0;

    /// Counts one part, and returns it if it is the one wanted.
    macro_rules! pass {
        ($part:expr) => {
            if passed == wanted {
                return Some($part.id);
            }
            passed += 1;
        };
    }

    for_each!(scene in scenes => {
        match scene {
            SceneDeclaration::Browser(browser) => {
                pass!(browser.collection);
                if let Some(location) = &browser.location {
                    pass!(location);
                }
                if let Some(filter) = &browser.filter {
                    pass!(filter);
                }
                if let Some(detail) = &browser.detail {
                    pass!(detail);
                }
                for_each!(placeholder in browser.placeholders => { pass!(placeholder); });
                if let Some(unreadable) = &browser.unreadable {
                    pass!(unreadable);
                }
                if let Some(in_doubt) = &browser.in_doubt {
                    pass!(in_doubt);
                }
                for_each!(notice in browser.notices => { pass!(notice); });
                for_each!(region in browser.hand_written => { pass!(region); });
            }
            SceneDeclaration::FactSheet(sheet) => {
                pass!(sheet.detail);
            }
        }
    });
    None
}

/// The *n*th setting, of all the pages and groups and then of those without a
/// page, and where it exists.
const fn nth_setting(settings: &SettingsDeclaration, wanted: usize) -> Option<(&'static SettingDeclaration, PlatformSet)> {
    let mut passed = 0;
    for_each!(page in settings.pages => {
        for_each!(group in page.groups => {
            if wanted - passed < group.settings.len() {
                let setting = &group.settings[wanted - passed];
                return Some((setting, page.offered_on.intersection(group.offered_on).intersection(setting.offered_on)));
            }
            passed += group.settings.len();
        });
    });
    if wanted - passed < settings.without_page.len() {
        let setting = &settings.without_page[wanted - passed];
        return Some((setting, setting.offered_on));
    }
    None
}

// ---- Text, in `const` ----

/// `a == b`, which `str` cannot yet say in a `const fn`.
///
/// Compares from the end, because ids of one family tend to begin alike and
/// this is what the whole check spends its time on. The compiler refuses
/// (`long_running_const_eval`) a constant that takes too many steps.
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut index = a.len();
    while index > 0 {
        index -= 1;
        if a[index] != b[index] {
            return false;
        }
    }
    true
}

const fn same_code(a: [u8; 4], b: [u8; 4]) -> bool {
    u32::from_be_bytes(a) == u32::from_be_bytes(b)
}

/// Lower-case letters and digits, starting with a letter, in words joined by
/// single hyphens.
const fn is_kebab_case(id: &str) -> bool {
    let id = id.as_bytes();
    if id.is_empty() || !id[0].is_ascii_lowercase() {
        return false;
    }
    let mut index = 1;
    while index < id.len() {
        let follows_a_hyphen = id[index - 1] == b'-';
        let ok = id[index].is_ascii_lowercase()
            || id[index].is_ascii_digit()
            || (id[index] == b'-' && !follows_a_hyphen && index + 1 < id.len());
        if !ok {
            return false;
        }
        index += 1;
    }
    true
}

const fn has_ellipsis(text: &str) -> bool {
    let text = text.as_bytes();
    let mut index = 0;
    while index + 2 < text.len() {
        let three = (text[index], text[index + 1], text[index + 2]);
        // `…` is E2 80 A6 in UTF-8.
        if matches!(three, (b'.', b'.', b'.') | (0xE2, 0x80, 0xA6)) {
            return true;
        }
        index += 1;
    }
    false
}

const fn ends_in_punctuation(text: &str) -> bool {
    matches!(text.as_bytes(), [.., b'.' | b',' | b':' | b';' | b'!'])
}

const fn ends_in_question_mark(text: &str) -> bool {
    matches!(text.as_bytes(), [.., b'?'])
}

/// An argument's name in braces: `{archive_name}`.
const fn has_argument(text: &str) -> bool {
    let text = text.as_bytes();
    let mut is_open = false;
    let mut index = 0;
    while index < text.len() {
        match text[index] {
            b'{' => is_open = true,
            b'}' if is_open => return true,
            _ => {}
        }
        index += 1;
    }
    false
}

/// A `&` or `_` directly before a letter or digit, outside an argument's
/// braces: `{archive_name}` marks no access key.
const fn has_mnemonic_marker(text: &str) -> bool {
    let text = text.as_bytes();
    let mut inside_argument = false;
    let mut index = 0;
    while index + 1 < text.len() {
        match text[index] {
            b'{' => inside_argument = true,
            b'}' => inside_argument = false,
            b'&' | b'_' if !inside_argument && (text[index + 1].is_ascii_alphanumeric() || !text[index + 1].is_ascii()) => return true,
            _ => {}
        }
        index += 1;
    }
    false
}
