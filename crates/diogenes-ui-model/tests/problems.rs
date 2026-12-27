//! Every well-formedness rule, broken once: what `AppDefinition::problems()`
//! says about it (0002 D10.5).
//!
//! Each test starts from the toy definition, which has no problems, and breaks
//! one thing. So each also shows that nothing else is reported with it.

mod toy;

use diogenes_ui_hints::{ActionProminence, ColumnStanding, DetailSubject, QuestionChoiceRole, SemanticIcon, StandardActionRole, StandardSettingRole};
use diogenes_ui_model::*;
use toy::HERBARIUM_APP;
use toy::ids::*;

/// The toy's table with one change made to it. Leaked, because a definition
/// is made of `'static` data and a test has no other way to compute some.
fn changed<T: Clone>(table: &[T], change: impl FnOnce(&mut Vec<T>)) -> &'static [T] {
    let mut table = table.to_vec();
    change(&mut table);
    table.leak()
}

fn with_action(action: HerbariumAction, change: impl FnOnce(&mut ActionDeclaration)) -> AppDefinition {
    let index = HerbariumAction::ALL.iter().position(|other| *other == action).unwrap();
    AppDefinition { actions: changed(HERBARIUM_APP.actions, |actions| change(&mut actions[index])), ..HERBARIUM_APP }
}

fn with_operation(operation: HerbariumOperation, change: impl FnOnce(&mut OperationDeclaration)) -> AppDefinition {
    let index = HerbariumOperation::ALL.iter().position(|other| *other == operation).unwrap();
    AppDefinition { operations: changed(HERBARIUM_APP.operations, |operations| change(&mut operations[index])), ..HERBARIUM_APP }
}

/// Changes one parameter of the operation `export`.
fn with_export_param(param: ParamId, change: impl FnOnce(&mut ParamDeclaration)) -> AppDefinition {
    with_operation(HerbariumOperation::Export, |export| {
        export.params = changed(export.params, |params| change(params.iter_mut().find(|declared| declared.id == param).unwrap()));
    })
}

fn with_collection(change: impl FnOnce(&mut CollectionDeclaration)) -> AppDefinition {
    AppDefinition { collections: changed(HERBARIUM_APP.collections, |collections| change(&mut collections[0])), ..HERBARIUM_APP }
}

fn with_browser(change: impl FnOnce(&mut BrowserSceneDeclaration)) -> AppDefinition {
    let scenes = changed(HERBARIUM_APP.scenes, |scenes| match &mut scenes[0] {
        SceneDeclaration::Browser(browser) => change(browser),
        SceneDeclaration::FactSheet(_) => panic!("the toy's first scene is its browser"),
    });
    AppDefinition { scenes, ..HERBARIUM_APP }
}

fn with_fact_sheet_scene(change: impl FnOnce(&mut FactSheetSceneDeclaration)) -> AppDefinition {
    let scenes = changed(HERBARIUM_APP.scenes, |scenes| match &mut scenes[1] {
        SceneDeclaration::FactSheet(sheet) => change(sheet),
        SceneDeclaration::Browser(_) => panic!("the toy's second scene is its fact sheet"),
    });
    AppDefinition { scenes, ..HERBARIUM_APP }
}

fn with_question(change: impl FnOnce(&mut QuestionDeclaration)) -> AppDefinition {
    AppDefinition { questions: changed(HERBARIUM_APP.questions, |questions| change(&mut questions[0])), ..HERBARIUM_APP }
}

fn with_page(change: impl FnOnce(&mut SettingsPageDeclaration)) -> AppDefinition {
    let pages = changed(HERBARIUM_APP.settings.pages, |pages| change(&mut pages[0]));
    AppDefinition { settings: SettingsDeclaration { pages, ..HERBARIUM_APP.settings }, ..HERBARIUM_APP }
}

/// Changes a setting, by its place on the toy's one page.
fn with_setting(group: usize, setting: usize, change: impl FnOnce(&mut SettingDeclaration)) -> AppDefinition {
    with_page(|page| {
        page.groups = changed(page.groups, |groups| {
            groups[group].settings = changed(groups[group].settings, |settings| change(&mut settings[setting]));
        });
    })
}

fn with_automation_class(index: usize, change: impl FnOnce(&mut AutomationClassDeclaration)) -> AppDefinition {
    let classes = changed(HERBARIUM_APP.automation.classes, |classes| change(&mut classes[index]));
    AppDefinition { automation: AutomationDeclaration { classes }, ..HERBARIUM_APP }
}

fn with_phrase(phrase: PhraseDeclaration) -> AppDefinition {
    AppDefinition { phrases: changed(HERBARIUM_APP.phrases, |phrases| phrases.push(phrase)), ..HERBARIUM_APP }
}

#[track_caller]
fn assert_only_problem(definition: AppDefinition, message: &str) {
    let problems: Vec<String> = definition.problems().map(|problem| problem.to_string()).collect();
    assert_eq!(problems, [message]);
}

/// `definition` has one problem: `from` names `to`, which is not declared.
#[track_caller]
fn assert_dangles(definition: AppDefinition, from: &str, to: &str) {
    let problems: Vec<String> = definition.problems().map(|problem| problem.to_string()).collect();
    let [problem] = problems.as_slice() else { panic!("one problem expected, not {problems:#?}") };
    let expected = format!("the {from} names {to}, which is not declared. Declare it in ");
    assert!(problem.starts_with(&expected), "\n  expected: {expected}…\n  reported: {problem}");
}

// ---- Ids unique within a family ----

#[test]
fn a_duplicate_id() {
    let definition = AppDefinition {
        actions: changed(HERBARIUM_APP.actions, |actions| actions.push(HerbariumAction::Quit.declaration())),
        ..HERBARIUM_APP
    };
    assert_only_problem(
        definition,
        "action `quit` is declared more than once. An id stands for one thing, in files users keep: give one of them another id, or \
         remove it.",
    );
}

/// One case per family: each has its own table to look through.
#[test]
fn a_duplicate_id_in_every_family() {
    fn twice<T: Clone>(table: &[T]) -> &'static [T] {
        changed(table, |table| table.push(table[0].clone()))
    }

    let toy = HERBARIUM_APP;
    let cases = [
        (AppDefinition { phrases: twice(toy.phrases), ..toy }, "phrase `herbarium`"),
        (AppDefinition { messages: twice(toy.messages), ..toy }, "message `nothing-open`"),
        (AppDefinition { observables: twice(toy.observables), ..toy }, "observable `anything-selected`"),
        (AppDefinition { documents: twice(toy.documents), ..toy }, "document kind `herbarium`"),
        (AppDefinition { operations: twice(toy.operations), ..toy }, "operation `open`"),
        (AppDefinition { groups: twice(toy.groups), ..toy }, "action group `lifecycle`"),
        (AppDefinition { questions: twice(toy.questions), ..toy }, "question `unknown-species`"),
        (
            with_browser(|browser| {
                // Two parts of one scene, in different slots.
                browser.filter = Some(FilterPart::new(PART_LOCATION));
            }),
            "scene part `location`",
        ),
        (
            // Two parts of different scenes.
            with_fact_sheet_scene(|sheet| sheet.detail.id = PART_DETAILS),
            "scene part `details`",
        ),
        (with_fact_sheet_scene(|sheet| sheet.id = SCENE_BROWSER), "scene `browser`"),
        (with_collection(|collection| collection.columns = changed(collection.columns, |columns| columns[2].id = COLUMN_KIND)), "column `kind` of collection `specimens`"),
        (with_operation(HerbariumOperation::Discard, |discard| discard.params = twice(discard.params)), "parameter `specimens` of operation `discard`"),
        (
            with_export_param(PARAM_CONTENT, |content| {
                let ParamType::Choice(choices) = content.value else { unreachable!() };
                content.value = ParamType::Choice(twice(choices));
            }),
            "choice `scans` of parameter `content` of operation `export`",
        ),
        (with_question(|question| question.choices = twice(question.choices)), "choice `keep-as-unknown` of question `unknown-species`"),
        // Two settings of different groups.
        (with_setting(1, 2, |caption| caption.id = SETTING_CONTENT), "setting `export-content`"),
        (
            with_setting(1, 0, |content| {
                let SettingType::Choice(choices) = content.value else { unreachable!() };
                content.value = SettingType::Choice(twice(choices));
            }),
            "choice `scans` of setting `export-content`",
        ),
        (
            AppDefinition {
                fact_sheets: changed(toy.fact_sheets, |sheets| sheets[0].facts = twice(sheets[0].facts)),
                ..toy
            },
            "fact `curator` of fact sheet `herbarium-facts`",
        ),
    ];

    for (definition, name) in cases {
        let duplicates: Vec<String> = definition
            .problems()
            .filter(|problem| matches!(problem, DefinitionProblem::DuplicateId { .. }))
            .map(|problem| problem.to_string())
            .collect();
        assert_eq!(duplicates.len(), 1, "{name}: {duplicates:#?}");
        assert!(duplicates[0].starts_with(&format!("{name} is declared more than once.")), "{}", duplicates[0]);
    }
}

/// Families are separate, and so are the parameters of two operations: the toy
/// has an action and an operation `open`, and three operations with a
/// parameter `specimens`.
#[test]
fn the_same_id_in_two_families_is_no_duplicate() {
    assert_eq!(HerbariumAction::Open.id().0, HerbariumOperation::Open.id().0);
    assert_eq!(HERBARIUM_APP.problems().count(), 0);
}

#[test]
fn an_id_that_is_not_kebab_case() {
    for id in ["LastChanged", "last_changed", "last--changed", "-last", "last-", "9-lives", "", "naïve"] {
        let definition = AppDefinition {
            observables: changed(HERBARIUM_APP.observables, |observables| {
                observables.push(ObservableDeclaration::new(ObservableId(id), ObservableScope::OfTheApp));
            }),
            ..HERBARIUM_APP
        };
        assert_only_problem(
            definition,
            &format!(
                "observable `{id}` does not have a kebab-case id. Write lower-case letters and digits, starting with a letter, in words \
                 joined by single hyphens, like `extract-here`."
            ),
        );
    }
}

// ---- Every reference resolves ----

#[test]
fn a_dangling_reference() {
    let definition = AppDefinition {
        app_actions: changed(HERBARIUM_APP.app_actions, |relevances| relevances[0].action = ActionId("opne")),
        ..HERBARIUM_APP
    };
    assert_only_problem(
        definition,
        "the `app_actions` of the definition names action `opne`, which is not declared. Declare it in `AppDefinition::actions`, or \
         correct the id.",
    );
}

/// A reference that `new` left for the author to state is told apart from one
/// that is misspelt.
#[test]
fn a_reference_that_was_never_stated() {
    let definition = AppDefinition {
        actions: changed(HERBARIUM_APP.actions, |actions| actions.push(ActionDeclaration::new(ActionId("water")))),
        ..HERBARIUM_APP
    };
    let problems: Vec<String> = definition.problems().map(|problem| problem.to_string()).collect();
    assert_eq!(
        problems,
        [
            "the `naming.phrase` of action `water` is not stated. Name a declared phrase.",
            "the `group` of action `water` is not stated. Name a declared action group.",
            "action `water` has the effect `RoleDefined` and no standard role to define it. Only Close, Quit, OpenRecent, SelectAll, Find \
             and Help do. State what it does: `Performs`, `Presents`, `Toggles` or `TogglesSetting`.",
        ],
    );
}

#[test]
fn a_dangling_reference_from_every_field_of_documents_collections_and_facts() {
    let missing = PhraseKey("missing");
    let toy = HERBARIUM_APP;

    assert_dangles(
        AppDefinition { documents: changed(toy.documents, |documents| documents[0].noun.one = missing), ..toy },
        "`noun.one` of document kind `herbarium`",
        "phrase `missing`",
    );
    assert_dangles(with_collection(|specimens| specimens.item.many = missing), "`item.many` of collection `specimens`", "phrase `missing`");
    assert_dangles(
        with_collection(|specimens| specimens.columns = changed(specimens.columns, |columns| columns[1].title = missing)),
        "`title` of column `scan-size` of collection `specimens`",
        "phrase `missing`",
    );
    assert_dangles(
        with_collection(|specimens| specimens.default_sort.0 = ColumnId("missing")),
        "`default_sort` of collection `specimens`",
        "column `missing` of collection `specimens`",
    );
    assert_dangles(
        AppDefinition {
            fact_sheets: changed(toy.fact_sheets, |sheets| sheets[0].facts = changed(sheets[0].facts, |facts| facts[0].label = missing)),
            ..toy
        },
        "`label` of fact `curator` of fact sheet `herbarium-facts`",
        "phrase `missing`",
    );
}

#[test]
fn a_dangling_reference_from_every_field_of_operations() {
    let missing = PhraseKey("missing");

    assert_dangles(
        with_operation(HerbariumOperation::Discard, |discard| discard.target = OperationTarget::Document(DocumentKindId("missing"))),
        "`target` of operation `discard`",
        "document kind `missing`",
    );
    assert_dangles(
        with_operation(HerbariumOperation::AddSpecimens, |add| add.target = OperationTarget::DocumentOrFiles(DocumentKindId("missing"))),
        "`target` of operation `add-specimens`",
        "document kind `missing`",
    );
    assert_dangles(
        with_operation(HerbariumOperation::Discard, |discard| discard.runs = OperationRuns::AsJob { activity: missing, act: PhraseKey("discard"), serves: OperationJobServes::ThePerson, doubts: OperationJobDoubts::Never }),
        "`runs.activity` of operation `discard`",
        "phrase `missing`",
    );
    assert_dangles(
        with_operation(HerbariumOperation::Discard, |discard| discard.runs = OperationRuns::AsJob { activity: PhraseKey("discarding"), act: missing, serves: OperationJobServes::ThePerson, doubts: OperationJobDoubts::Never }),
        "`runs.act` of operation `discard`",
        "phrase `missing`",
    );
    let may_ask = OperationJobDoubts::MayAsk { go_on: missing };
    assert_dangles(
        with_operation(HerbariumOperation::Discard, |discard| discard.runs = OperationRuns::AsJob { activity: PhraseKey("discarding"), act: PhraseKey("discard"), serves: OperationJobServes::ThePerson, doubts: may_ask }),
        "`runs.doubts.go_on` of operation `discard`",
        "phrase `missing`",
    );
    assert_dangles(
        with_export_param(PARAM_DESTINATION, |destination| destination.label = missing),
        "`label` of parameter `destination` of operation `export`",
        "phrase `missing`",
    );
    assert_dangles(
        with_export_param(PARAM_SPECIMENS, |specimens| specimens.value = ParamType::Entries { of: CollectionId("missing") }),
        "`value.of` of parameter `specimens` of operation `export`",
        "collection `missing`",
    );
    assert_dangles(
        with_export_param(PARAM_RESOLUTION, |resolution| {
            resolution.value = ParamType::NewFile { kind: DocumentKindId("missing") };
            resolution.default = ParamDefault::Required;
        }),
        "`value.kind` of parameter `resolution` of operation `export`",
        "document kind `missing`",
    );
    assert_dangles(
        with_export_param(PARAM_RESOLUTION, |resolution| resolution.default = ParamDefault::FromSetting(SettingId("missing"))),
        "`default` of parameter `resolution` of operation `export`",
        "setting `missing`",
    );
    assert_dangles(
        with_export_param(PARAM_CONTENT, |content| {
            let ParamType::Choice(choices) = content.value else { unreachable!() };
            content.value = ParamType::Choice(changed(choices, |choices| choices[1].label = missing));
        }),
        "`label` of choice `labels-only` of parameter `content` of operation `export`",
        "phrase `missing`",
    );
}

#[test]
fn a_dangling_reference_from_every_field_of_groups_and_actions() {
    assert_dangles(
        AppDefinition {
            groups: changed(HERBARIUM_APP.groups, |groups| groups[1].noun = Some(PhraseKey("missing"))),
            ..HERBARIUM_APP
        },
        "`noun` of action group `herbarium`",
        "phrase `missing`",
    );
    assert_dangles(
        with_action(HerbariumAction::Unlock, |unlock| {
            unlock.naming = ActionNaming::Named { phrase: PhraseKey("missing"), icon: SemanticIcon::Document, shortcut: None };
        }),
        "`naming.phrase` of action `unlock`",
        "phrase `missing`",
    );
    assert_dangles(
        with_action(HerbariumAction::Unlock, |unlock| unlock.group = ActionGroupId("missing")),
        "`group` of action `unlock`",
        "action group `missing`",
    );
    assert_dangles(
        with_action(HerbariumAction::Unlock, |unlock| {
            unlock.enabled = ActionAvailability::When(Observable::new(ObservableId("missing")));
        }),
        "`enabled` of action `unlock`",
        "observable `missing`",
    );
    assert_dangles(
        with_action(HerbariumAction::Unlock, |unlock| {
            unlock.effect = ActionEffect::Performs { operation: OperationId("missing"), bindings: &[] };
        }),
        "`effect.operation` of action `unlock`",
        "operation `missing`",
    );
    assert_dangles(
        with_action(HerbariumAction::Unlock, |unlock| {
            unlock.effect = ActionEffect::Performs {
                operation: HerbariumOperation::Unlock.id(),
                bindings: &[ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask }],
            };
        }),
        "`effect.bindings` of action `unlock`",
        "parameter `destination` of operation `unlock`",
    );
    assert_dangles(
        with_action(HerbariumAction::Properties, |properties| {
            properties.effect = ActionEffect::Presents(Presentable::Scene(SceneId("missing")));
        }),
        "`effect` of action `properties`",
        "scene `missing`",
    );
    assert_dangles(
        with_action(HerbariumAction::ShowDetails, |show| {
            show.effect = ActionEffect::Toggles(Observable::new(ObservableId("missing")));
        }),
        "`effect` of action `show-details`",
        "observable `missing`",
    );
}

#[test]
fn a_dangling_reference_from_every_field_of_scenes() {
    let missing = ActionId("missing");
    const NOWHERE: Observable<bool> = Observable::new(ObservableId("missing"));

    assert_dangles(with_browser(|browser| browser.document = DocumentKindId("missing")), "`document` of scene `browser`", "document kind `missing`");
    assert_dangles(
        with_browser(|browser| browser.actions = changed(browser.actions, |actions| actions[0].action = missing)),
        "`actions` of scene `browser`",
        "action `missing`",
    );
    assert_dangles(
        with_browser(|browser| browser.collection.collection = CollectionId("missing")),
        "`collection` of scene part `specimen-list`",
        "collection `missing`",
    );
    assert_dangles(with_browser(|browser| browser.collection.activation = missing), "`activation` of scene part `specimen-list`", "action `missing`");
    assert_dangles(
        with_browser(|browser| {
            browser.collection.selection_actions = changed(browser.collection.selection_actions, |actions| actions[0].action = missing);
        }),
        "`selection_actions` of scene part `specimen-list`",
        "action `missing`",
    );

    let drag = |change: fn(&mut DragOutDeclaration)| with_browser(|browser| change(browser.collection.drag_out.as_mut().unwrap()));
    assert_dangles(drag(|drag| drag.performs = OperationId("missing")), "`drag_out.performs` of scene part `specimen-list`", "operation `missing`");
    assert_dangles(
        drag(|drag| drag.destination = ParamId("missing")),
        "`drag_out.destination` of scene part `specimen-list`",
        "parameter `missing` of operation `export`",
    );
    assert_dangles(
        drag(|drag| drag.entries = ParamId("missing")),
        "`drag_out.entries` of scene part `specimen-list`",
        "parameter `missing` of operation `export`",
    );

    let drop = |change: fn(&mut DropInDeclaration)| with_browser(|browser| change(browser.collection.drop_in.as_mut().unwrap()));
    assert_dangles(drop(|drop| drop.performs = OperationId("missing")), "`drop_in.performs` of scene part `specimen-list`", "operation `missing`");
    assert_dangles(
        drop(|drop| drop.sources = ParamId("missing")),
        "`drop_in.sources` of scene part `specimen-list`",
        "parameter `missing` of operation `add-specimens`",
    );

    assert_dangles(
        with_browser(|browser| browser.detail.as_mut().unwrap().facts = FactSheetId("missing")),
        "`facts` of scene part `details`",
        "fact sheet `missing`",
    );

    let placeholder = |change: fn(&mut PlaceholderPart)| {
        with_browser(|browser| browser.placeholders = changed(browser.placeholders, |parts| change(&mut parts[0])))
    };
    assert_dangles(placeholder(|part| part.shown_when = PlaceholderCondition::While(NOWHERE)), "`shown_when` of scene part `nothing-open`", "observable `missing`");
    assert_dangles(placeholder(|part| part.heading = PhraseKey("missing")), "`heading` of scene part `nothing-open`", "phrase `missing`");
    assert_dangles(placeholder(|part| part.explanation = Some(MessageKey("missing"))), "`explanation` of scene part `nothing-open`", "message `missing`");
    assert_dangles(placeholder(|part| part.way_out = Some(ActionId("missing"))), "`way_out` of scene part `nothing-open`", "action `missing`");

    let unreadable = |change: fn(&mut UnreadablePart)| with_browser(|browser| change(browser.unreadable.as_mut().unwrap()));
    assert_dangles(unreadable(|part| part.heading = PhraseKey("missing")), "`heading` of scene part `unreadable`", "phrase `missing`");
    assert_dangles(unreadable(|part| part.incomplete = PhraseKey("missing")), "`incomplete` of scene part `unreadable`", "phrase `missing`");
    assert_dangles(unreadable(|part| part.way_out = Some(ActionId("missing"))), "`way_out` of scene part `unreadable`", "action `missing`");

    assert_dangles(unreadable(|part| part.way_past = Some(ActionId("missing"))), "`way_past` of scene part `unreadable`", "action `missing`");
    let in_doubt = |change: fn(&mut ContentsInDoubtPart)| with_browser(|browser| change(browser.in_doubt.as_mut().unwrap()));
    assert_dangles(
        in_doubt(|part| part.described_in_more_than_one_way = MessageKey("missing")),
        "`described_in_more_than_one_way` of scene part `in-doubt`",
        "message `missing`",
    );
    assert_dangles(in_doubt(|part| part.opened_though_damaged = MessageKey("missing")), "`opened_though_damaged` of scene part `in-doubt`", "message `missing`");

    let notice =
        |change: fn(&mut NoticePart)| with_browser(|browser| browser.notices = changed(browser.notices, |parts| change(&mut parts[0])));
    assert_dangles(notice(|part| part.shown_when = NOWHERE), "`shown_when` of scene part `locked`", "observable `missing`");
    assert_dangles(notice(|part| part.message = MessageKey("missing")), "`message` of scene part `locked`", "message `missing`");
    assert_dangles(notice(|part| part.remedy = Some(ActionId("missing"))), "`remedy` of scene part `locked`", "action `missing`");

    let region = |change: fn(&mut HandWrittenPart)| {
        with_browser(|browser| browser.hand_written = changed(browser.hand_written, |parts| change(&mut parts[0])))
    };
    assert_dangles(region(|part| part.reads = &[ObservableId("missing")]), "`reads` of scene part `pressed-flower`", "observable `missing`");
    assert_dangles(region(|part| part.invokes = &[ActionId("missing")]), "`invokes` of scene part `pressed-flower`", "action `missing`");

    assert_dangles(
        with_fact_sheet_scene(|sheet| sheet.document = DocumentKindId("missing")),
        "`document` of scene `properties`",
        "document kind `missing`",
    );
    assert_dangles(
        with_fact_sheet_scene(|sheet| sheet.detail.facts = FactSheetId("missing")),
        "`facts` of scene part `properties-facts`",
        "fact sheet `missing`",
    );
    assert_dangles(
        with_fact_sheet_scene(|sheet| sheet.actions = changed(sheet.actions, |actions| actions[0].action = missing)),
        "`actions` of scene `properties`",
        "action `missing`",
    );
}

#[test]
fn a_dangling_reference_from_every_field_of_questions_settings_and_automation() {
    let missing = PhraseKey("missing");

    assert_dangles(with_question(|question| question.heading = missing), "`heading` of question `unknown-species`", "phrase `missing`");
    assert_dangles(with_question(|question| question.body = Some(MessageKey("missing"))), "`body` of question `unknown-species`", "message `missing`");
    assert_dangles(
        with_question(|question| question.choices = changed(question.choices, |choices| choices[0].label = missing)),
        "`label` of choice `keep-as-unknown` of question `unknown-species`",
        "phrase `missing`",
    );
    assert_dangles(
        with_question(|question| question.if_dismissed = ChoiceId("missing")),
        "`if_dismissed` of question `unknown-species`",
        "choice `missing` of question `unknown-species`",
    );

    assert_dangles(with_page(|page| page.title = missing), "`title` of settings page `export`", "phrase `missing`");
    assert_dangles(
        with_page(|page| page.groups = changed(page.groups, |groups| groups[0].title = Some(missing))),
        "`groups.title` of settings page `export`",
        "phrase `missing`",
    );
    assert_dangles(with_setting(0, 1, |notes| notes.label = missing), "`label` of setting `export-with-notes`", "phrase `missing`");
    assert_dangles(
        with_setting(0, 1, |notes| notes.explanation = Some(MessageKey("missing"))),
        "`explanation` of setting `export-with-notes`",
        "message `missing`",
    );
    assert_dangles(
        with_setting(1, 0, |content| {
            let SettingType::Choice(choices) = content.value else { unreachable!() };
            content.value = SettingType::Choice(changed(choices, |choices| choices[0].label = missing));
        }),
        "`label` of choice `scans` of setting `export-content`",
        "phrase `missing`",
    );

    assert_dangles(
        with_automation_class(1, |class| class.represents = AutomationSubject::Document(DocumentKindId("missing"))),
        "`represents` of automation class `herbarium`",
        "document kind `missing`",
    );
    assert_dangles(
        // Its one property reads a column, and is not reported a second time.
        with_automation_class(2, |class| class.represents = AutomationSubject::Item(CollectionId("missing"))),
        "`represents` of automation class `specimen`",
        "collection `missing`",
    );
    assert_dangles(
        with_automation_class(1, |class| class.elements = &[AutomationSubject::Item(CollectionId("missing"))]),
        "`elements` of automation class `herbarium`",
        "collection `missing`",
    );
    for (reads, to) in [
        (AutomationPropertySource::Observable(ObservableId("missing")), "observable `missing`"),
        (AutomationPropertySource::Column(ColumnId("missing")), "column `missing` of collection `specimens`"),
        (AutomationPropertySource::Fact { sheet: FactSheetId("missing"), fact: FACT_CURATOR }, "fact sheet `missing`"),
        (
            AutomationPropertySource::Fact { sheet: HERBARIUM_FACTS, fact: FactId("missing") },
            "fact `missing` of fact sheet `herbarium-facts`",
        ),
    ] {
        assert_dangles(
            with_automation_class(2, |class| class.properties = changed(class.properties, |properties| properties[0].reads = reads)),
            "`reads` of automation property `scan size` of class `specimen`",
            to,
        );
    }
}

#[test]
fn a_column_read_by_a_class_that_has_none() {
    assert_only_problem(
        with_automation_class(1, |class| {
            class.properties =
                changed(class.properties, |properties| properties[0].reads = AutomationPropertySource::Column(COLUMN_SCAN_SIZE));
        }),
        "the `reads` of automation property `locked` of class `herbarium` names column `scan-size`, but the class does not represent an \
         item. Only a class that represents a collection's item has columns to read.",
    );
}

/// 0015 D3.
/// 0048 section 1: a habit of the platforms has one setting, which takes what the platforms answer.
#[test]
fn a_setting_role_is_on_one_flag() {
    let role = Some(StandardSettingRole::FoldersBeforeFiles);
    let on_one = with_setting(0, 1, |notes| notes.role = role);
    assert_eq!(on_one.problems().count(), 0);

    let without_page = vec![SettingDeclaration { role, label: PhraseKey("trusted-sources"), ..SettingDeclaration::new(SETTING_TRUSTED_SOURCES) }].leak();
    assert_only_problem(
        AppDefinition { settings: SettingsDeclaration { without_page, ..on_one.settings }, ..on_one },
        "setting `trusted-sources` has the role `FoldersBeforeFiles`, which setting `export-with-notes` has already. A platform has one \
         habit, and one setting stands for it: leave the other without a `role`.",
    );
    assert_only_problem(
        with_setting(1, 0, |content| content.role = role),
        "setting `export-content` has the role `FoldersBeforeFiles`, which is a yes or no, and is declared with another type. Declare it \
         as `SettingType::Flag`, or leave it without a `role`.",
    );
}

#[test]
fn a_setting_read_through_automation() {
    let read_by = |class: usize, setting| {
        with_automation_class(class, |class| {
            class.properties =
                changed(class.properties, |properties| properties[0].reads = AutomationPropertySource::Setting(setting));
        })
    };
    assert_eq!(read_by(0, SETTING_CONTENT).problems().count(), 0);
    assert_dangles(read_by(0, SettingId("missing")), "`reads` of automation property `trusted sources` of class `application`", "setting `missing`");
    assert_only_problem(
        read_by(1, SETTING_CONTENT),
        "the `reads` of automation property `locked` of class `herbarium` is setting `export-content`, and the class does not represent \
         the application. A setting belongs to the user and not to a document or an item: move the property to the class that represents \
         `AutomationSubject::Application`.",
    );

    // One without a page is checked like any other, and its id is as taken.
    let without_page = |change: fn(&mut SettingDeclaration)| {
        let without_page = changed(HERBARIUM_APP.settings.without_page, |settings| change(&mut settings[0]));
        AppDefinition { settings: SettingsDeclaration { without_page, ..HERBARIUM_APP.settings }, ..HERBARIUM_APP }
    };
    assert_dangles(without_page(|setting| setting.label = PhraseKey("missing")), "`label` of setting `trusted-sources`", "phrase `missing`");
    let duplicate = without_page(|setting| setting.id = SETTING_CAPTION);
    assert!(duplicate.problems().any(|problem| problem.to_string().starts_with("setting `export-caption` is declared more than once.")));
}

#[test]
fn only_a_setting_can_be_set_by_a_script() {
    assert!(AutomationPropertySource::Setting(SETTING_CONTENT).is_settable());
    for reads in [
        AutomationPropertySource::Observable(LOCKED.id()),
        AutomationPropertySource::Column(COLUMN_NAME),
        AutomationPropertySource::Fact { sheet: HERBARIUM_FACTS, fact: FACT_CURATOR },
    ] {
        assert!(!reads.is_settable(), "{reads:?}");
    }
}

#[test]
fn a_flag_that_is_declared_as_something_else() {
    assert_only_problem(
        with_action(HerbariumAction::Unlock, |unlock| unlock.enabled = ActionAvailability::When(Observable::new(LAST_CHANGED))),
        "the `enabled` of action `unlock` needs a yes or no, and observable `last-changed` is declared with another type. Declare it as \
         `CellValueType::Flag`, or name one that is.",
    );
}

#[test]
fn a_toggle_of_something_the_app_derives() {
    assert_only_problem(
        with_action(HerbariumAction::ShowDetails, |show| show.effect = ActionEffect::Toggles(LOCKED)),
        "action `show-details` toggles observable `locked`, which is declared as derived by the app. What a user toggles is stored by the \
         library: declare its `source` as `ObservableSource::ToggledByUser`, or do not toggle it.",
    );
}

/// 0045 section 6: the setting is declared, is a yes-or-no, and exists wherever the action does.
#[test]
fn an_action_that_flips_what_is_no_switch() {
    let flips = |setting: SettingId| with_action(HerbariumAction::ShowDetails, |show| show.effect = ActionEffect::TogglesSetting(Setting::new(setting)));
    assert_eq!(flips(SETTING_WITH_NOTES.id()).problems().count(), 0);
    assert_dangles(flips(SettingId("missing")), "`effect` of action `show-details`", "setting `missing`");
    assert_only_problem(
        flips(SETTING_CONTENT),
        "the `effect` of action `show-details` flips setting `export-content`, which is declared with another type and so has no other side. \
         Declare it as `SettingType::Flag`, or name one that is.",
    );

    let not_on_kde = PlatformSet::ALL.without(Platform::Kde);
    let hidden = AppDefinition { actions: flips(SETTING_WITH_NOTES.id()).actions, ..with_setting(0, 1, |notes| notes.offered_on = not_on_kde) };
    let problems: Vec<String> = hidden.problems().map(|problem| problem.to_string()).filter(|problem| problem.contains("show-details")).collect();
    assert!(matches!(&problems[..], [problem] if problem.contains("needs setting `export-with-notes` on KDE")), "{problems:?}");
}

/// What exists on a platform is what its page and its group leave of it.
#[test]
fn a_setting_is_offered_where_all_that_it_is_in_is() {
    let on = |definition: &AppDefinition, platform| definition.settings.offered_on(platform).map(|setting| setting.id).collect::<Vec<_>>();
    let all = [SETTING_RESOLUTION.id(), SETTING_WITH_NOTES.id(), SETTING_CONTENT, SETTING_FOLDER, SETTING_CAPTION, SETTING_TRUSTED_SOURCES];
    let not_on_kde = PlatformSet::ALL.without(Platform::Kde);
    assert_eq!(on(&HERBARIUM_APP, Platform::Kde), all);

    let without_page = with_page(|page| page.offered_on = not_on_kde);
    assert_eq!((on(&without_page, Platform::Kde), on(&without_page, Platform::Gnome).len()), (vec![SETTING_TRUSTED_SOURCES], all.len()));
    let without_group = with_page(|page| page.groups = changed(page.groups, |groups| groups[0].offered_on = not_on_kde));
    assert_eq!(on(&without_group, Platform::Kde), all[2..]);
    assert_eq!(on(&with_setting(0, 0, |first| first.offered_on = not_on_kde), Platform::Kde), all[1..]);
    assert_eq!(HERBARIUM_APP.settings.find(SETTING_FOLDER).map(|setting| setting.id), Some(SETTING_FOLDER));
    assert_eq!(HERBARIUM_APP.settings.find(SettingId("missing")), None);
}

// ---- Whose an observable is (0025 item 1) ----

/// What our test definitions used to say. It is refused for what it does: with one
/// value for the whole app, it is true in an empty window beside a full one.
#[test]
fn an_observable_for_a_document_is_open() {
    const DOCUMENT_OPEN: Observable<bool> = Observable::new(ObservableId("document-open"));
    let observables = changed(HERBARIUM_APP.observables, |observables| {
        observables.push(ObservableDeclaration::new(DOCUMENT_OPEN.id(), ObservableScope::OfTheApp));
    });
    for action in [HerbariumAction::AddSpecimens, HerbariumAction::Properties] {
        for (enabled, is_a_problem) in [
            (ActionAvailability::When(DOCUMENT_OPEN), true),
            (ActionAvailability::Always, true),
            (ActionAvailability::InADocument, false),
            (ActionAvailability::When(LOCKED), false),
        ] {
            let definition = AppDefinition { observables, ..with_action(action, |declared| declared.enabled = enabled) };
            let expected = is_a_problem.then_some(DefinitionProblem::OfferedWithoutItsDocument { action: action.id() });
            assert_eq!(definition.problems().collect::<Vec<_>>(), Vec::from_iter(expected), "{action:?}, {enabled:?}");
        }
    }
    assert_only_problem(
        with_action(HerbariumAction::Properties, |properties| properties.enabled = ActionAvailability::Always),
        "action `properties` does something to a document, and its `enabled` holds where there is none. Say \
         `ActionAvailability::InADocument`, or `When` with an observable that is declared `OfADocument`. An observable of the app's that \
         says \"a document is open\" would light the action in an empty window.",
    );
}

#[test]
fn a_way_out_that_is_always_shut() {
    let leads_to = |way_out: HerbariumAction, shown_when| {
        with_browser(|browser| {
            browser.placeholders = changed(browser.placeholders, |parts| {
                (parts[0].way_out, parts[0].shown_when) = (Some(way_out.id()), shown_when);
            });
        })
    };
    // `InADocument`, and `When` something of a document's.
    for action in [HerbariumAction::AddSpecimens, HerbariumAction::Unlock] {
        let problem = DefinitionProblem::WayOutNeedsADocument { part: PART_NOTHING_OPEN, action: action.id() };
        assert_eq!(leads_to(action, PlaceholderCondition::NoDocument).problems().collect::<Vec<_>>(), [problem]);
        assert_eq!(leads_to(action, PlaceholderCondition::While(LOCKED)).problems().count(), 0, "there is a document there");
    }
    assert_only_problem(
        leads_to(HerbariumAction::Unlock, PlaceholderCondition::NoDocument),
        "scene part `nothing-open` is shown where there is no document, and its `way_out` is action `unlock`, which can be used only where \
         there is one: it would always be shut. Name an action that gets the user a document.",
    );
}

#[test]
fn a_class_that_reads_an_observable_of_another_scope() {
    let reading = |class: usize, observable: ObservableId| {
        let property = AutomationPropertyDeclaration {
            name: "state",
            code: FourCharCode(*b"HeSt"),
            reads: AutomationPropertySource::Observable(observable),
            offered_on: PlatformSet::ALL,
        };
        let classes = changed(HERBARIUM_APP.automation.classes, |classes| {
            classes[class].properties = changed(classes[class].properties, |properties| properties.push(property));
        });
        AppDefinition { automation: AutomationDeclaration { classes }, ..HERBARIUM_APP }
    };
    let (application, document, item) = (0, 1, 2);
    let is_refused = |definition: AppDefinition| {
        let problems: Vec<_> = definition.problems().collect();
        assert!(matches!(&problems[..], [] | [DefinitionProblem::ObservableOfAnotherScope { .. }]), "{problems:?}");
        !problems.is_empty()
    };
    assert_eq!([application, document, item].map(|class| is_refused(reading(class, DETAILS_SHOWN.id()))), [false, true, true]);
    assert_eq!([application, document, item].map(|class| is_refused(reading(class, LAST_CHANGED))), [true, false, true]);

    assert_only_problem(
        reading(application, LOCKED.id()),
        "the `reads` of automation property `state` of class `application` is observable `locked`, which is declared `OfADocument`, and the \
         class represents the application, which cannot say whose value to read. Move the property to the class that represents the document.",
    );
}

/// 0025 item 1, the third check.
#[test]
fn a_class_for_the_application_that_reads_a_fact() {
    let reading = |class: usize| {
        let property = AutomationPropertyDeclaration {
            name: "keeper",
            code: FourCharCode(*b"HeKe"),
            reads: AutomationPropertySource::Fact { sheet: HERBARIUM_FACTS, fact: FACT_CURATOR },
            offered_on: PlatformSet::ALL,
        };
        let classes = changed(HERBARIUM_APP.automation.classes, |classes| {
            classes[class].properties = changed(classes[class].properties, |properties| properties.push(property));
        });
        AppDefinition { automation: AutomationDeclaration { classes }, ..HERBARIUM_APP }
    };
    let (application, document, item) = (0, 1, 2);
    assert_eq!([document, item].map(|class| reading(class).problems().count()), [0, 0]);
    assert_only_problem(
        reading(application),
        "the `reads` of automation property `keeper` of class `application` is fact `curator` of fact sheet `herbarium-facts`, and the class \
         represents the application. A fact is a document's or an item's, and the application may have several documents open or none: move \
         the property to the class that represents the document.",
    );
}

/// 0025 item 5.2: what the store asks for, which may not name the hint.
#[test]
fn whose_facts_a_part_shows_follows_from_the_selection() {
    let shows = |describes| [false, true].map(|selected| DetailPart { describes, ..DetailPart::new(PART_DETAILS) }.describes_now(selected));
    assert_eq!(shows(DetailSubject::Document), [DetailDescribes::TheDocument; 2]);
    assert_eq!(shows(DetailSubject::Selection), [DetailDescribes::Nothing, DetailDescribes::TheSelection]);
    assert_eq!(shows(DetailSubject::SelectionElseDocument), [DetailDescribes::TheDocument, DetailDescribes::TheSelection]);
}

#[test]
fn a_constant_that_does_not_fit() {
    assert_only_problem(
        with_export_param(PARAM_CONTENT, |content| {
            content.default = ParamDefault::Fixed(ParamConstant::Choice(HerbariumChoice::CancelAdding.id()));
        }),
        "the `default` of parameter `content` of operation `export` is choice `cancel-adding`, and what stands there can only be one of \
         the declared choices. Change the constant, or the declared type.",
    );

    let mistakes = [
        with_export_param(PARAM_RESOLUTION, |resolution| resolution.default = ParamDefault::Fixed(ParamConstant::Number(71))),
        with_export_param(PARAM_RESOLUTION, |resolution| resolution.default = ParamDefault::Fixed(ParamConstant::Number(1201))),
        with_export_param(PARAM_WITH_NOTES, |notes| notes.default = ParamDefault::Fixed(ParamConstant::Number(1))),
        with_export_param(PARAM_DESTINATION, |place| place.default = ParamDefault::Fixed(ParamConstant::NoDirectoryChosen)),
        with_operation(HerbariumOperation::AddSpecimens, |add| {
            add.params = changed(add.params, |params| params[1].default = ParamDefault::Fixed(ParamConstant::Flag(true)));
        }),
        with_action(HerbariumAction::ExportHere, |export| {
            export.effect = ActionEffect::Performs {
                operation: HerbariumOperation::Export.id(),
                bindings: &[ParamBindingEntry { param: PARAM_WITH_NOTES, binding: ParamBinding::Fixed(ParamConstant::Text("yes")) }],
            };
        }),
        // `Everything` is all the items there are, and no other type has that (0042 section 3).
        with_export_param(PARAM_DESTINATION, |place| place.default = ParamDefault::Fixed(ParamConstant::Everything)),
        with_export_param(PARAM_WITH_NOTES, |notes| notes.default = ParamDefault::Fixed(ParamConstant::Everything)),
        with_export_param(PARAM_CONTENT, |content| content.default = ParamDefault::Fixed(ParamConstant::Everything)),
        with_export_param(PARAM_RESOLUTION, |resolution| resolution.default = ParamDefault::Fixed(ParamConstant::Everything)),
        with_operation(HerbariumOperation::AddSpecimens, |add| {
            add.params = changed(add.params, |params| params[0].default = ParamDefault::Fixed(ParamConstant::Everything));
        }),
        with_operation(HerbariumOperation::Unlock, |unlock| {
            unlock.params = changed(unlock.params, |params| params[0].default = ParamDefault::Fixed(ParamConstant::Everything));
        }),
        with_action(HerbariumAction::ExportHere, |export| {
            export.effect = ActionEffect::Performs {
                operation: HerbariumOperation::Export.id(),
                bindings: &[ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Fixed(ParamConstant::Everything) }],
            };
        }),
        with_setting(0, 0, |resolution| resolution.default = ParamConstant::Everything),
        with_setting(1, 1, |folder| folder.default = ParamConstant::Everything),
        // And of items there is no other constant.
        with_export_param(PARAM_SPECIMENS, |specimens| specimens.default = ParamDefault::Fixed(ParamConstant::Text("all"))),
        with_setting(0, 0, |resolution| resolution.default = ParamConstant::Number(0)),
        with_setting(1, 1, |folder| folder.default = ParamConstant::Text("/tmp")),
    ];
    for definition in mistakes {
        let problems: Vec<DefinitionProblem> = definition.problems().collect();
        assert!(matches!(problems.as_slice(), [DefinitionProblem::ConstantDoesNotFit { .. }]), "{problems:#?}");
    }
}

// ---- What a definition says by itself (0042 section 3) ----

const EVERYTHING: ParamBinding = ParamBinding::Fixed(ParamConstant::Everything);

#[test]
fn everything_is_a_value_for_items_and_for_nothing_else() {
    let by_default = with_export_param(PARAM_SPECIMENS, |specimens| specimens.default = ParamDefault::Fixed(ParamConstant::Everything));
    assert_eq!(by_default.problems().next(), None);
    assert_only_problem(
        with_export_param(PARAM_DESTINATION, |place| place.default = ParamDefault::Fixed(ParamConstant::Everything)),
        "the `default` of parameter `destination` of operation `export` is `Everything`, and what stands there can only be something known \
         only at run time. Change the constant, or the declared type.",
    );
    assert_only_problem(
        with_export_param(PARAM_SPECIMENS, |specimens| specimens.default = ParamDefault::Fixed(ParamConstant::Flag(true))),
        "the `default` of parameter `specimens` of operation `export` is a yes or no, and what stands there can only be `Everything`. \
         Change the constant, or the declared type.",
    );
}

/// A script that forgot the parameter is never asked. A person is, so an action may say it.
#[test]
fn everything_is_not_destroyed_because_nobody_said_what() {
    let of_discard = |change: fn(&mut ParamDeclaration)| {
        with_operation(HerbariumOperation::Discard, |discard| discard.params = changed(discard.params, |params| change(&mut params[0])))
    };
    assert_only_problem(
        of_discard(|specimens| specimens.default = ParamDefault::Fixed(ParamConstant::Everything)),
        "parameter `specimens` of operation `discard` is `Everything` by default, and the operation is destructive: a script that forgot \
         the parameter would destroy everything, and is never asked. Make it `Required`. An action may still bind `Everything`, since a \
         person is asked.",
    );
    let bound = with_action(HerbariumAction::Discard, |discard| {
        discard.effect = ActionEffect::Performs {
            operation: HerbariumOperation::Discard.id(),
            bindings: &[ParamBindingEntry { param: PARAM_SPECIMENS, binding: EVERYTHING }],
        };
    });
    assert_eq!(bound.problems().next(), None);
}

#[test]
fn what_asks_by_a_name_of_its_own_needs_a_verb_for_the_button() {
    let without = |operation| with_operation(operation, |operation| operation.verb = None);
    assert_only_problem(
        without(HerbariumOperation::Export),
        "action `export-to` has a name of its own and asks for something, and operation `export` has no `verb` for the button that finishes \
         the asking. State on the operation what it does in one word, like \"Extract\".",
    );
    // Open asks as well, in the platform's words; View and Discard ask for nothing.
    for operation in [HerbariumOperation::Open, HerbariumOperation::View, HerbariumOperation::Discard] {
        assert_eq!((operation.declaration().verb, without(operation).problems().next()), (None, None));
    }
    // One that nothing gathers for may have one all the same (0042, "What the losing side got right").
    let unused = with_operation(HerbariumOperation::View, |view| view.verb = Some(PhraseKey("view-specimen")));
    assert_eq!(unused.problems().next(), None);
    // What is asked for only where the action is not offered is never asked for.
    let mut elsewhere = with_operation(HerbariumOperation::Export, |export| {
        export.verb = None;
        export.params = changed(export.params, |params| {
            params.iter_mut().find(|param| param.id == PARAM_DESTINATION).unwrap().offered_on = PlatformSet::of(&[Platform::Windows]);
        });
    });
    elsewhere.actions = with_action(HerbariumAction::ExportTo, |export| export.offered_on = NOT_WINDOWS).actions;
    let problems: Vec<DefinitionProblem> = elsewhere.problems().filter(|problem| matches!(problem, DefinitionProblem::VerbMissing { .. })).collect();
    assert_eq!(problems, []);

    assert_dangles(
        with_operation(HerbariumOperation::View, |view| view.verb = Some(PhraseKey("missing"))),
        "`verb` of operation `view`",
        "phrase `missing`",
    );
}

const LEFT_OUT: ParamDefault = ParamDefault::Absent { means: MessageKey("resolution") };

#[test]
fn absent_is_for_what_has_no_other_way_to_say_none() {
    assert_only_problem(
        with_export_param(PARAM_WITH_NOTES, |notes| notes.default = LEFT_OUT),
        "parameter `with-notes` of operation `export` is `Absent` by default, and its type has a value for that already. Say `Fixed`: of a \
         yes or no `ParamConstant::Flag(false)`, of entries `ParamConstant::Everything`. Or make it `Required`.",
    );
    let of_items = with_export_param(PARAM_SPECIMENS, |specimens| specimens.default = LEFT_OUT);
    assert!(matches!(of_items.problems().collect::<Vec<_>>()[..], [DefinitionProblem::AbsentDoesNotFit { .. }]));
    // Nobody asks for these.
    for param in [PARAM_RESOLUTION, PARAM_CONTENT] {
        assert_eq!(with_export_param(param, |param| param.default = LEFT_OUT).problems().next(), None, "{param:?}");
    }
}

#[test]
fn a_form_can_leave_only_a_field_for_text_empty() {
    assert_only_problem(
        with_export_param(PARAM_DESTINATION, |place| place.default = LEFT_OUT),
        "action `export-to` asks for parameter `destination` of operation `export`, which may be absent, and no form can say \"none\" for its \
         type yet: only for text and secrets, by an empty field. Do not ask for it, or give it another default.",
    );
    for value in [ParamType::Secret, ParamType::Text(TextRule::FreeText)] {
        let asked = with_operation(HerbariumOperation::Unlock, |unlock| {
            unlock.params = changed(unlock.params, |params| (params[0].value, params[0].default) = (value, LEFT_OUT));
        });
        assert_eq!(asked.problems().next(), None, "{value:?}");
    }
}

/// Nobody is there to put something in its place: the sentence is read in a scripting dictionary.
#[test]
fn what_is_said_of_leaving_something_out_is_whole() {
    let described = |key| ParamDefault::Computed { described: MessageKey(key) };
    let absent = |key| ParamDefault::Absent { means: MessageKey(key) };
    assert_only_problem(
        with_export_param(PARAM_DESTINATION, |place| place.default = described("herbarium-is-locked")),
        "what is said of leaving out parameter `destination` of operation `export` has a `{…}` in it. It is read where there is nothing to \
         put in its place: write a sentence that is true without.",
    );
    let means = with_export_param(PARAM_RESOLUTION, |resolution| resolution.default = absent("unknown-species"));
    assert!(matches!(means.problems().collect::<Vec<_>>()[..], [DefinitionProblem::DescriptionHasArguments { .. }]));

    let place = "of parameter `resolution` of operation `export`";
    let with = |default| with_export_param(PARAM_RESOLUTION, |resolution| resolution.default = default);
    assert_dangles(with(described("missing")), &format!("`default.described` {place}"), "message `missing`");
    assert_dangles(with(absent("missing")), &format!("`default.means` {place}"), "message `missing`");
    assert_only_problem(with(described("")), &format!("the `default.described` {place} is not stated. Name a declared message."));

    // One that says nothing is no sentence, whoever names it.
    let messages = changed(HERBARIUM_APP.messages, |messages| messages.iter_mut().find(|message| message.key.0 == "exports-beside-the-herbarium").unwrap().text = "");
    assert_only_problem(
        AppDefinition { messages, ..HERBARIUM_APP },
        "message `exports-beside-the-herbarium` is empty. Write its `text`, in whole sentences.",
    );
}

/// The message has the number and the bounds, which a `const fn` cannot format.
#[test]
fn a_number_out_of_bounds_is_told_the_bounds() {
    let out_of_bounds = |number, min, max| {
        with_export_param(PARAM_RESOLUTION, |resolution| {
            resolution.value = ParamType::Number { min, max };
            resolution.default = ParamDefault::Fixed(ParamConstant::Number(number));
        })
    };
    let message = |number: &str, bounds: &str| {
        format!(
            "the `default` of parameter `resolution` of operation `export` is {number}, and what stands there can only be a number from \
             {bounds}. Change the constant, or the declared type."
        )
    };
    assert_only_problem(out_of_bounds(1201, 72, 1200), &message("1201", "72 to 1200"));
    assert_only_problem(out_of_bounds(0, -10, -1), &message("0", "-10 to -1"));
    assert_only_problem(out_of_bounds(i64::MIN, 0, i64::MAX), &message(&i64::MIN.to_string(), &format!("0 to {}", i64::MAX)));
}

// ---- A reference that resolves to the wrong sort of thing ----

#[test]
fn a_parameter_bound_twice() {
    assert_only_problem(
        with_action(HerbariumAction::Unlock, |unlock| {
            unlock.effect = ActionEffect::Performs {
                operation: HerbariumOperation::Unlock.id(),
                bindings: &[
                    ParamBindingEntry { param: PARAM_PASSWORD, binding: ParamBinding::Ask },
                    ParamBindingEntry { param: PARAM_PASSWORD, binding: ParamBinding::Default },
                ],
            };
        }),
        "action `unlock` binds parameter `password` of operation `unlock` more than once. A parameter's value comes from one place: \
         remove all but one of the bindings.",
    );
}

#[test]
fn a_parameter_supplied_with_something_else() {
    assert_only_problem(
        with_action(HerbariumAction::Unlock, |unlock| {
            unlock.effect = ActionEffect::Performs {
                operation: HerbariumOperation::Unlock.id(),
                bindings: &[ParamBindingEntry { param: PARAM_PASSWORD, binding: ParamBinding::CurrentSelection }],
            };
        }),
        "the `effect.bindings` of action `unlock` supplies items of a collection for parameter `password` of operation `unlock`, which \
         does not take items of that collection. Name a parameter of type `Entries` of it.",
    );
    assert_only_problem(
        with_browser(|browser| browser.collection.drag_out.as_mut().unwrap().destination = PARAM_CONTENT),
        "the `drag_out.destination` of scene part `specimen-list` supplies the folder dropped into for parameter `content` of operation \
         `export`, which does not take a folder. Name a parameter of type `DestinationDirectory`.",
    );
    assert_only_problem(
        with_browser(|browser| browser.collection.drag_out.as_mut().unwrap().entries = PARAM_CONTENT),
        "the `drag_out.entries` of scene part `specimen-list` supplies items of a collection for parameter `content` of operation \
         `export`, which does not take items of that collection. Name a parameter of type `Entries` of it.",
    );
    assert_only_problem(
        with_browser(|browser| browser.collection.drop_in.as_mut().unwrap().sources = PARAM_LABEL),
        "the `drop_in.sources` of scene part `specimen-list` supplies the files that were dropped for parameter `label` of operation \
         `add-specimens`, which does not take several files. Name a parameter of type `ExistingFiles` with `many: true`.",
    );
    assert_only_problem(
        with_export_param(PARAM_WITH_NOTES, |notes| notes.default = ParamDefault::FromSetting(SETTING_CONTENT)),
        "the `default` of parameter `with-notes` of operation `export` supplies the value of setting `export-content` for parameter \
         `with-notes` of operation `export`, which cannot take every value the setting can have. Give both the same type, with the same \
         choices or bounds.",
    );
}

/// 0029 item 1: a caller is told of each file by itself, so there must be several to be told of.
#[test]
fn an_answer_for_each_of_what_is_no_list_of_files() {
    let answers_for = |param| with_operation(HerbariumOperation::AddSpecimens, |add| add.answers = OperationAnswers::ForEach { param });
    assert_eq!(answers_for(PARAM_SOURCES).problems().next(), None);
    assert_only_problem(
        answers_for(PARAM_LABEL),
        "operation `add-specimens` answers for each value of parameter `label` of operation `add-specimens`, which does not take several \
         files. Name a parameter of type `ExistingFiles` with `many: true`, or say `OperationAnswers::AsOne`.",
    );
    // One file is a list of none.
    assert_only_problem(
        with_operation(HerbariumOperation::Open, |open| open.answers = OperationAnswers::ForEach { param: PARAM_FILE }),
        "operation `open` answers for each value of parameter `file` of operation `open`, which does not take several files. Name a \
         parameter of type `ExistingFiles` with `many: true`, or say `OperationAnswers::AsOne`.",
    );
    assert_dangles(answers_for(PARAM_CONTENT), "`answers.param` of operation `add-specimens`", "parameter `content` of operation `add-specimens`");
}

/// The form of an answer is the same wherever the operation is.
/// 0044 section 1. Whatever else is wrong with it is said apart.
#[test]
fn what_can_be_done_to_files_answers_for_each_of_them_and_for_nothing_else() {
    let of_files = |add: &mut OperationDeclaration| {
        add.target = OperationTarget::DocumentOrFiles(HERBARIUM);
        add.answers = OperationAnswers::ForEach { param: PARAM_SOURCES };
    };
    assert_only_problem(
        with_operation(HerbariumOperation::AddSpecimens, of_files),
        "operation `add-specimens` can be done to files, each of which is answered for by itself, and it answers for each value of a \
         parameter too: an answer for each of both has no form. Say `OperationAnswers::AsOne`, or `OperationTarget::Document`.",
    );
    // Either alone is well-formed, and so is an action for it that waits for a document.
    with_operation(HerbariumOperation::AddSpecimens, |add| add.target = OperationTarget::DocumentOrFiles(HERBARIUM)).assert_well_formed();
    with_operation(HerbariumOperation::AddSpecimens, |add| add.answers = OperationAnswers::ForEach { param: PARAM_SOURCES }).assert_well_formed();
}

/// 0044 section 1.
#[test]
fn nothing_is_destroyed_in_files_that_nobody_has_listed() {
    assert_only_problem(
        with_operation(HerbariumOperation::Discard, |discard| discard.target = OperationTarget::DocumentOrFiles(HERBARIUM)),
        "operation `discard` is destructive and can be done to files that are not open: nobody could be told how much would be lost in \
         them, and a script is never asked. Say `OperationTarget::Document`, or, if it destroys nothing, that it is `Benign`.",
    );
}

/// An action for it is one in a document all the same: in a window of ours there is nothing else.
#[test]
fn an_action_for_what_can_be_done_to_files_still_waits_for_a_document() {
    let toy = with_operation(HerbariumOperation::AddSpecimens, |add| add.target = OperationTarget::DocumentOrFiles(HERBARIUM));
    let actions = with_action(HerbariumAction::AddSpecimens, |add| add.enabled = ActionAvailability::Always).actions;
    assert_only_problem(
        AppDefinition { actions, ..toy },
        "action `add-specimens` does something to a document, and its `enabled` holds where there is none. Say \
         `ActionAvailability::InADocument`, or `When` with an observable that is declared `OfADocument`. An observable of the app's that \
         says \"a document is open\" would light the action in an empty window.",
    );
}

#[test]
fn an_answer_for_each_of_files_that_are_not_taken_everywhere() {
    let definition = with_operation(HerbariumOperation::AddSpecimens, |add| {
        add.answers = OperationAnswers::ForEach { param: PARAM_SOURCES };
        add.params = changed(add.params, |params| params[0].offered_on = PlatformSet::ALL.without(Platform::Kde));
    });
    // What else needs the parameter there says so too.
    let problems: Vec<_> = definition.problems().map(|problem| problem.to_string()).collect();
    assert_eq!(problems.iter().filter(|problem| problem.contains("`answers.param` of operation `add-specimens`")).count(), 1, "{problems:#?}");
}

/// 0029 item 1, the second check: "Open" of several files makes a document of each.
#[test]
fn an_open_of_several_files_that_answers_as_one() {
    let opens_several = |answers| {
        with_operation(HerbariumOperation::Open, |open| {
            open.answers = answers;
            open.params = changed(open.params, |params| params[0].value = ParamType::ExistingFiles { many: true });
        })
    };
    assert_only_problem(
        opens_several(OperationAnswers::AsOne),
        "action `open` has the role Open, and each file given for parameter `file` of operation `open` becomes a document of its own; the \
         operation does not say what became of each. Say `OperationAnswers::ForEach` of that parameter.",
    );
    assert_eq!(opens_several(OperationAnswers::ForEach { param: PARAM_FILE }).problems().next(), None);
}

/// A setting fits if each of its values does, not only if the types have the
/// same name.
#[test]
fn a_setting_with_values_its_parameter_cannot_take() {
    let too_wide = with_setting(0, 0, |resolution| resolution.value = SettingType::Number { min: 72, max: 2400 });
    let more_choices = with_export_param(PARAM_CONTENT, |content| {
        content.value = ParamType::Choice(changed(content_choices(), |choices| choices.truncate(1)));
        content.default = ParamDefault::FromSetting(SETTING_CONTENT);
    });
    for definition in [too_wide, more_choices] {
        let problems: Vec<DefinitionProblem> = definition.problems().collect();
        assert!(matches!(problems.as_slice(), [DefinitionProblem::ParamTakesSomethingElse { .. }]), "{problems:#?}");
    }

    let narrower = with_setting(0, 0, |resolution| resolution.value = SettingType::Number { min: 100, max: 600 });
    let same_choices = with_export_param(PARAM_CONTENT, |content| content.default = ParamDefault::FromSetting(SETTING_CONTENT));
    let folder = with_export_param(PARAM_DESTINATION, |place| place.default = ParamDefault::FromSetting(SETTING_FOLDER));
    for definition in [narrower, same_choices, folder] {
        assert_eq!(definition.problems().count(), 0);
    }
}

fn content_choices() -> &'static [ChoiceDeclaration] {
    let export = HerbariumOperation::Export.declaration();
    let content = export.params.iter().find(|param| param.id == PARAM_CONTENT).unwrap();
    let ParamType::Choice(choices) = content.value else { unreachable!() };
    choices
}

#[test]
fn a_fact_sheet_window_about_a_selection() {
    for subject in [DetailSubject::Selection, DetailSubject::SelectionElseDocument] {
        assert_only_problem(
            with_fact_sheet_scene(|sheet| sheet.detail.describes = subject),
            "scene part `properties-facts` of scene `properties` describes the selection, and a fact sheet scene has none: it is about one \
             document. Say `DetailSubject::Document`.",
        );
    }
}

#[test]
fn a_column_that_claims_what_its_values_do_not_have() {
    let with_column = |column: usize, change: fn(&mut ColumnDeclaration)| {
        with_collection(|specimens| specimens.columns = changed(specimens.columns, |columns| change(&mut columns[column])))
    };
    assert_only_problem(
        with_column(1, |size| size.sort = ColumnSort::ByCollatedText),
        "column `scan-size` of collection `specimens` is sorted as text, and its values are not text: 10 would come before 9. Say \
         `ColumnSort::ByValue`, or `NotSortable`.",
    );
    assert_only_problem(
        with_column(2, |collected| collected.summable = true),
        "column `collected` of collection `specimens` is summable, and adding up values of its type means nothing. Remove `summable`.",
    );

    let problems_of = |value, sort, summable| {
        with_collection(|specimens| {
            specimens.columns = changed(specimens.columns, |columns| {
                columns[1] = ColumnDeclaration { value, sort, summable, ..columns[1] };
            });
        })
        .problems()
        .count()
    };
    use CellValueType::*;
    for value in [Text, ByteCount, Timestamp, Kind, Count, Ratio, Flag] {
        assert_eq!(problems_of(value, ColumnSort::ByValue, false), 0, "{value:?} by value");
        assert_eq!(problems_of(value, ColumnSort::ByCollatedText, false), usize::from(!matches!(value, Text | Kind)), "{value:?} as text");
        assert_eq!(problems_of(value, ColumnSort::ByValue, true), usize::from(!matches!(value, ByteCount | Count)), "{value:?} summed");
    }
}

#[test]
fn a_name_or_code_scripts_would_find_twice() {
    let taken = |what: &str| {
        format!(
            "the {what} is already taken by an earlier one. Scripts, and the files compiled scripts are kept in, tell things apart by it: \
             give this one another."
        )
    };
    assert_only_problem(with_automation_class(2, |class| class.name = "herbarium"), &taken("`name` of automation class `herbarium`"));
    assert_only_problem(
        with_automation_class(2, |class| class.code = FourCharCode(*b"HeDo")),
        &taken("`code` of automation class `specimen`"),
    );
    assert_only_problem(
        with_automation_class(1, |class| {
            class.properties = changed(class.properties, |properties| properties[1].code = properties[0].code);
        }),
        &taken("`code` of automation property `curator` of class `herbarium`"),
    );
    assert_only_problem(
        with_operation(HerbariumOperation::Unlock, |unlock| unlock.scripting = HerbariumOperation::Discard.declaration().scripting),
        &taken("`scripting.apple_event` of operation `unlock`"),
    );
}

// ---- What exists where (0015 D5) ----

const NOT_WINDOWS: PlatformSet = PlatformSet::ALL.without(Platform::Windows);

#[test]
fn an_action_without_its_operation_on_some_platform() {
    let definition = with_operation(HerbariumOperation::Unlock, |unlock| unlock.offered_on = PlatformSet::of(&[Platform::Macos]));
    assert_only_problem(
        definition,
        "the `effect.operation` of action `unlock` needs operation `unlock` on Windows, KDE, GNOME, where it is not offered and so does \
         not exist. Widen the `offered_on` of operation `unlock`, or narrow that of what needs it.",
    );

    // Narrowed too, the action leaves the notice whose remedy it is without
    // one. Narrowing that as well settles it.
    let narrowed = |notice_on| {
        let scenes = with_browser(|browser| browser.notices = changed(browser.notices, |parts| parts[0].offered_on = notice_on)).scenes;
        let actions = changed(HERBARIUM_APP.actions, |actions| {
            actions.iter_mut().find(|action| action.id == HerbariumAction::Unlock.id()).unwrap().offered_on = NOT_WINDOWS;
        });
        let operations = with_operation(HerbariumOperation::Unlock, |unlock| unlock.offered_on = NOT_WINDOWS).operations;
        AppDefinition { scenes, actions, operations, ..HERBARIUM_APP }
    };
    assert_only_problem(
        narrowed(PlatformSet::ALL),
        "the `remedy` of scene part `locked` needs action `unlock` on Windows, where it is not offered and so does not exist. Widen the \
         `offered_on` of action `unlock`, or narrow that of what needs it.",
    );
    assert_eq!(narrowed(NOT_WINDOWS).problems().count(), 0);
}

/// Entries of a list are dropped where their thing does not exist, so an
/// action need not be withdrawn from every list it is in.
#[test]
fn a_list_entry_lapses_with_its_thing() {
    let definition = with_action(HerbariumAction::ExportTo, |export| export.offered_on = NOT_WINDOWS);
    assert!(HERBARIUM_APP.scenes.iter().any(|scene| match scene {
        SceneDeclaration::Browser(browser) =>
            browser.collection.selection_actions.iter().any(|relevance| relevance.action == HerbariumAction::ExportTo.id()),
        SceneDeclaration::FactSheet(_) => false,
    }));
    assert_eq!(definition.problems().count(), 0);

    // `export-here` binds it, and there the binding goes with the parameter.
    let definition = with_export_param(PARAM_WITH_NOTES, |notes| notes.offered_on = NOT_WINDOWS);
    assert_eq!(definition.problems().count(), 0);
}

/// One case per sort of holder: each has its own way of narrowing.
#[test]
fn what_is_needed_and_not_offered() {
    let toy = HERBARIUM_APP;
    let cases = [
        (
            AppDefinition { documents: changed(toy.documents, |documents| documents[0].offered_on = NOT_WINDOWS), ..toy },
            "the `target` of operation `add-specimens` needs document kind `herbarium`",
        ),
        (
            with_collection(|specimens| specimens.columns = changed(specimens.columns, |columns| columns[0].offered_on = NOT_WINDOWS)),
            "the `default_sort` of collection `specimens` needs column `name` of collection `specimens`",
        ),
        (
            AppDefinition { groups: changed(toy.groups, |groups| groups[3].offered_on = NOT_WINDOWS), ..toy },
            "the `group` of action `show-details` needs action group `presentation`",
        ),
        (
            with_browser(|browser| browser.collection.offered_on = NOT_WINDOWS),
            "the `collection` of scene `browser` needs scene part `specimen-list`",
        ),
        (
            with_browser(|browser| browser.location.as_mut().unwrap().offered_on = NOT_WINDOWS),
            "the `location` of scene `browser` needs scene part `location`",
        ),
        (
            with_question(|question| question.choices = changed(question.choices, |choices| choices[2].offered_on = NOT_WINDOWS)),
            "the `if_dismissed` of question `unknown-species` needs choice `cancel-adding` of question `unknown-species`",
        ),
        (
            // By its page, not its own `offered_on`.
            with_page(|page| page.offered_on = NOT_WINDOWS),
            "the `default` of parameter `resolution` of operation `export` needs setting `export-resolution`",
        ),
        (
            with_setting(1, 0, |content| {
                let SettingType::Choice(choices) = content.value else { unreachable!() };
                content.value = SettingType::Choice(changed(choices, |choices| choices[0].offered_on = NOT_WINDOWS));
            }),
            "the `default` of setting `export-content` needs choice `scans` of setting `export-content`",
        ),
        (
            AppDefinition {
                fact_sheets: changed(toy.fact_sheets, |sheets| {
                    sheets[0].facts = changed(sheets[0].facts, |facts| facts[0].offered_on = NOT_WINDOWS);
                }),
                ..toy
            },
            "the `reads` of automation property `curator` of class `herbarium` needs fact `curator` of fact sheet `herbarium-facts`",
        ),
    ];
    for (definition, beginning) in cases {
        let first = definition.problems().next().map(|problem| problem.to_string()).unwrap_or_default();
        assert!(first.starts_with(&format!("{beginning} on Windows, where")), "\n  expected: {beginning}…\n  reported: {first}");
    }

    // Something inside another thing exists at most where that does, and need
    // not say so again.
    let whole_operation = with_operation(HerbariumOperation::AddSpecimens, |add| add.offered_on = NOT_WINDOWS).problems().count();
    assert_eq!(whole_operation, 2, "the action and the drop that perform it, and none of its own parameters");
}

// ---- The other rules of 0002 D10.5 ----

#[test]
fn a_hierarchy_without_a_location() {
    assert_only_problem(
        with_browser(|browser| browser.location = None),
        "scene `browser` browses collection `specimens`, whose items contain items, and has no `location`. A platform that shows one level \
         at a time would have no way to move between levels: add a `LocationPart`.",
    );
}

#[test]
fn a_role_defined_effect_where_no_role_defines_one() {
    assert_only_problem(
        with_action(HerbariumAction::Discard, |discard| discard.effect = ActionEffect::RoleDefined),
        "action `discard` has the effect `RoleDefined`, and its standard role does not fix one. Only Close, Quit, OpenRecent, SelectAll, \
         Find and Help do. State what it does: `Performs`, `Presents`, `Toggles` or `TogglesSetting`.",
    );
}

/// The roles 0002 D3 lists under `RoleDefined`, and no others.
#[test]
fn exactly_the_ruled_roles_define_their_effect() {
    use StandardActionRole::*;

    let every_role = [
        New, Open, OpenRecent, Close, Quit, Preferences, About, Help, Cut, Copy, Paste, SelectAll, Find, Delete, Rename, Properties,
    ];
    let defining: Vec<StandardActionRole> = every_role
        .into_iter()
        .filter(|role| {
            let definition = with_action(HerbariumAction::Discard, |action| {
                action.naming = ActionNaming::Standard(*role);
                action.effect = ActionEffect::RoleDefined;
            });
            definition.problems().count() == 0
        })
        .collect();
    assert_eq!(defining, [OpenRecent, Close, Quit, Help, SelectAll, Find]);
}

#[test]
fn not_exactly_one_identifying_column() {
    let with_standing = |column: usize, standing| {
        with_collection(|specimens| specimens.columns = changed(specimens.columns, |columns| columns[column].standing = standing))
    };
    assert_only_problem(
        with_standing(0, ColumnStanding::ShownByDefault),
        "collection `specimens` has no identifying column, so nothing says which item is which or carries its icon. Give the column that \
         names the item the standing `Identifying`.",
    );
    assert_only_problem(
        with_standing(2, ColumnStanding::Identifying),
        "column `collected` of collection `specimens` is identifying, and so is an earlier column. Exactly one can carry the icon and be \
         matched by typing: give this one another standing.",
    );
}

#[test]
fn a_dismissal_that_destroys() {
    assert_only_problem(
        with_question(|question| question.if_dismissed = HerbariumChoice::DropSpecimens.id()),
        "question `unknown-species` is dismissed to choice `drop-specimens`, which proceeds destructively. Closing a question must be the \
         least destructive answer: name another choice in `if_dismissed`.",
    );
    // By its role, not its name.
    let every_role_but_the_destructive_one =
        [QuestionChoiceRole::Proceed, QuestionChoiceRole::Alternative, QuestionChoiceRole::Decline, QuestionChoiceRole::Cancel];
    for role in every_role_but_the_destructive_one {
        let definition = with_question(|question| question.choices = changed(question.choices, |choices| choices[2].role = role));
        assert_eq!(definition.problems().count(), 0, "{role:?}");
    }
}

#[test]
fn a_phrase_that_carries_what_a_platform_adds() {
    let breaches = |text: &'static str| -> Vec<PhraseBreach> {
        let phrase = PhraseDeclaration { title_style: "Fine", sentence_style: text, ..PhraseDeclaration::new(PhraseKey("under-test")) };
        with_phrase(phrase)
            .problems()
            .map(|problem| match problem {
                DefinitionProblem::PhraseBreach { phrase: PhraseKey("under-test"), style: PhraseStyle::Sentence, breach } => breach,
                other => panic!("{other}"),
            })
            .collect()
    };

    assert_eq!(breaches(""), [PhraseBreach::NotWritten]);
    assert_eq!(breaches("Export to…"), [PhraseBreach::Ellipsis]);
    assert_eq!(breaches("Export to..."), [PhraseBreach::Ellipsis]);
    assert_eq!(breaches("&Export"), [PhraseBreach::MnemonicMarker]);
    assert_eq!(breaches("E_xport"), [PhraseBreach::MnemonicMarker]);
    assert_eq!(breaches("&Export…"), [PhraseBreach::Ellipsis, PhraseBreach::MnemonicMarker]);
    for ending in ["Done.", "Name:", "Done!", "First,", "First;"] {
        assert_eq!(breaches(ending), [PhraseBreach::TrailingPunctuation], "{ending}");
    }

    // What looks like a breach and is not.
    for fine in ["Ferns & mosses", "{last_changed} specimens", "Nos. 1 to 10", "Export (all)", "Étagère", "1.5"] {
        assert_eq!(breaches(fine), [], "{fine}");
    }
}

#[test]
fn a_phrase_breach_says_which_casing_and_what_to_do() {
    let phrase = |title_style, sentence_style| {
        with_phrase(PhraseDeclaration { title_style, sentence_style, ..PhraseDeclaration::new(PhraseKey("export-all")) })
    };
    assert_only_problem(
        phrase("Export All", ""),
        "the `sentence_style` of phrase `export-all` is empty. Write out both casings; neither is computed from the other.",
    );
    assert_only_problem(
        phrase("Export All…", "Export all"),
        "the `title_style` of phrase `export-all` has an ellipsis. Remove it: each platform's plan adds one where its own rule asks for it.",
    );
    assert_only_problem(
        phrase("&Export All", "Export all"),
        "the `title_style` of phrase `export-all` has a `&` or `_` directly before a letter or digit, which toolkits read as an access \
         key. Remove it, and state the letter in `access_key`.",
    );
    assert_only_problem(
        phrase("Export All", "Export all."),
        "the `sentence_style` of phrase `export-all` ends in punctuation. A phrase is what something is called: remove it, or, if this is \
         a sentence the user is told, declare it in `AppDefinition::messages`.",
    );
}

/// 0015 D2: the toy's question has a heading with a question mark, which is
/// fine there and nowhere else.
#[test]
fn a_question_mark_anywhere_but_in_a_questions_heading() {
    let heading = with_question(|_| {}).questions[0].heading;
    assert_only_problem(
        with_question(|question| question.choices = changed(question.choices, |choices| choices[0].label = heading)),
        "the `label` of choice `keep-as-unknown` of question `unknown-species` is phrase `keep-unknown-species`, which ends in a question \
         mark. Only the `heading` of a question may: remove the mark, or name a phrase without one.",
    );
    assert_only_problem(
        with_phrase(PhraseDeclaration {
            title_style: "Keep Them?",
            sentence_style: "Keep them",
            ..PhraseDeclaration::new(PhraseKey("keep-them"))
        }),
        "the `title_style` of phrase `keep-them` ends in a question mark, and the other casing does not. Write it in both: it is part of \
         the question, not of the style.",
    );
}

#[test]
fn a_message_that_is_not_whole_sentences() {
    let with_message = |text| AppDefinition {
        messages: changed(HERBARIUM_APP.messages, |messages| {
            messages.push(MessageDeclaration { text, ..MessageDeclaration::new(MessageKey("under-test")) });
        }),
        ..HERBARIUM_APP
    };
    assert_only_problem(with_message(""), "message `under-test` is empty. Write its `text`, in whole sentences.");
    for open in ["It is locked", "Working…", "It is locked:"] {
        assert_only_problem(
            with_message(open),
            "message `under-test` does not end in `.`, `!` or `?`. Write every sentence out, its full stop included: a platform that shows \
             none there leaves it out.",
        );
    }
    for whole in ["It is locked.", "Ferns & mosses only. Is that all?", "{herbarium} is locked!"] {
        assert_eq!(with_message(whole).problems().count(), 0, "{whole}");
    }
}

/// The check at compile time is the same check with the same words.
#[test]
fn asserting_panics_with_the_first_problem() {
    let definition = with_browser(|browser| browser.location = None);
    let expected = definition.problems().next().unwrap().to_string();

    let panic = std::panic::catch_unwind(|| definition.assert_well_formed()).unwrap_err();
    let message = panic.downcast_ref::<String>().expect("a formatted panic message");
    assert_eq!(*message, format!("{expected} (`cargo xtask plan --check` lists every problem of the definition.)"));
}

/// 0024 item 3: what is named as the way past a refusal, and *nowhere else*, is owed no other place. Each
/// other place that names it is one a surface would then rightly miss.
#[test]
fn an_action_is_only_a_way_past_if_nothing_else_names_it() {
    const PAST: ActionId = HerbariumAction::Discard.id();
    type Named = fn(&mut BrowserSceneDeclaration);
    const RELEVANT: &[ActionRelevance] = &[ActionRelevance { action: PAST, prominence: ActionProminence::Reachable }];
    let bare = |change: Named| {
        let mut definition = with_browser(|browser| {
            (browser.actions, browser.collection.selection_actions, browser.notices) = (&[], &[], &[]);
            browser.placeholders = changed(browser.placeholders, |placeholders| placeholders.iter_mut().for_each(|part| part.way_out = None));
            let unreadable = browser.unreadable.as_mut().unwrap();
            (unreadable.way_out, unreadable.way_past) = (Some(HerbariumAction::AddSpecimens.id()), Some(PAST));
            change(browser);
        });
        definition.app_actions = &[];
        definition
    };
    let nothing: Named = |_| {};
    assert!(bare(nothing).is_only_a_way_past(PAST));
    assert!(!bare(nothing).is_only_a_way_past(HerbariumAction::AddSpecimens.id()), "that is the way out");
    assert!(!bare(|browser| browser.unreadable.as_mut().unwrap().way_past = None).is_only_a_way_past(PAST), "named nowhere at all");
    assert!(!bare(|browser| browser.unreadable = None).is_only_a_way_past(PAST));

    let named_otherwise: [Named; 6] = [
        |browser| browser.actions = RELEVANT,
        |browser| browser.collection.selection_actions = RELEVANT,
        |browser| browser.collection.activation = PAST,
        |browser| browser.placeholders = changed(browser.placeholders, |placeholders| placeholders[0].way_out = Some(PAST)),
        |browser| browser.unreadable.as_mut().unwrap().way_out = Some(PAST),
        |browser| browser.notices = Box::leak(Box::new([NoticePart { remedy: Some(PAST), ..NoticePart::new(PartId("a-notice")) }])),
    ];
    for (nth, name) in named_otherwise.into_iter().enumerate() {
        assert!(!bare(name).is_only_a_way_past(PAST), "the place number {nth}");
    }
    assert!(!AppDefinition { app_actions: RELEVANT, ..bare(nothing) }.is_only_a_way_past(PAST), "it matters everywhere");
    let mut on_a_sheet = bare(nothing);
    on_a_sheet.scenes = changed(on_a_sheet.scenes, |scenes| match &mut scenes[1] {
        SceneDeclaration::FactSheet(sheet) => sheet.actions = RELEVANT,
        SceneDeclaration::Browser(_) => panic!("the toy's second scene is its fact sheet"),
    });
    assert!(!on_a_sheet.is_only_a_way_past(PAST));
}
