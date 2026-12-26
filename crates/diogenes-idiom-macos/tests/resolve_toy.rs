//! The resolver, tried on the toy definition, which uses every kind of declaration
//! there is. What it makes of the archive manager is checked in under
//! `plans/macos/`.

#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use std::borrow::Cow;

use diogenes_idiom_macos::{
    MacosAuthoredFragment, MacosIdiomRules, MacosOverride, MacosOverrideChange, MacosSurface, macos_conformance, resolve_macos,
};
use diogenes_plan::macos::*;
use diogenes_plan::{Because, IdiomDiagnostic, IdiomResolution, IdiomRuleId, PlanCasing, PlanLabel, render_label};
use diogenes_ui_model::*;
use toy::HERBARIUM_APP;
use toy::ids::*;

fn resolved(overrides: &[MacosOverride]) -> IdiomResolution<MacosPlan> {
    resolve_macos(&HERBARIUM_APP, &MacosIdiomRules::STANDARD, overrides)
}

fn plan() -> MacosPlan {
    resolved(&[]).plan
}

fn change(subject: DeclaredRef, supersedes: &'static str, change: MacosOverrideChange) -> MacosOverride {
    MacosOverride { subject, supersedes: IdiomRuleId(supersedes), change, reason: "a test", cites: "a test" }
}

/// Something done to a value by a test, and what it is called.
type Change<T> = (&'static str, fn(&mut T));

fn of_action(action: HerbariumAction) -> DeclaredRef {
    DeclaredRef::Action(action.id())
}

fn action(plan: &MacosPlan, id: ActionId) -> &MacosActionPlan {
    plan.actions.iter().find(|action| action.action == id).expect("the action is in the plan")
}

fn said(label: &PlanLabel) -> String {
    render_label(label, HERBARIUM_APP.phrases)
}

/// What a menu says, a "-" for each line, and in brackets what AppKit adds.
fn items(plan: &MacosPlan, items: &[MacosMenuItemPlan]) -> String {
    let words = items.iter().map(|item| {
        let words = match &item.item {
            MacosMenuItem::Action(id) => said(&action(plan, *id).label),
            MacosMenuItem::Catalog(catalog) => said(&catalog.label),
            MacosMenuItem::Separator => "-".to_owned(),
            MacosMenuItem::Submenu(menu) => format!("{} >", said(&menu.title)),
        };
        if item.made_by == MacosMenuItemMaker::AppKit { format!("[{words}]") } else { words }
    });
    words.collect::<Vec<_>>().join(", ")
}

fn menu_bar(plan: &MacosPlan) -> Vec<(String, String)> {
    plan.menu_bar.menus.iter().map(|menu| (said(&menu.title), items(plan, &menu.items))).collect()
}

fn menu(plan: &MacosPlan, title: &str) -> String {
    menu_bar(plan).into_iter().find(|(menu, _)| menu == title).unwrap_or_else(|| panic!("there is no menu {title}")).1
}

fn toolbar(plan: &MacosPlan) -> &MacosToolbarPlan {
    plan.windows[0].toolbar.as_ref().expect("the window has a toolbar")
}

fn default_items(plan: &MacosPlan) -> Vec<&str> {
    let identifiers = toolbar(plan).default_items.iter();
    identifiers
        .map(|identifier| match identifier {
            MacosToolbarItemIdentifier::Own(own) => own,
            MacosToolbarItemIdentifier::Space => " ",
            MacosToolbarItemIdentifier::FlexibleSpace => "<->",
        })
        .collect()
}

fn part(plan: &MacosPlan, id: PartId) -> &MacosPartPlan {
    plan.windows.iter().flat_map(|window| window.parts.iter()).find(|part| part.part == id).expect("the part is in the plan")
}

fn table(plan: &MacosPlan) -> &MacosTablePlan {
    match &part(plan, PART_SPECIMENS).realised_as {
        MacosPartRealisation::Table(table) => table,
        other => panic!("the collection is {other:?}"),
    }
}

/// The toy, without the action of that role.
fn actions_without(action: HerbariumAction) -> &'static [ActionDeclaration] {
    let mut actions = HERBARIUM_APP.actions.to_vec();
    actions.iter_mut().filter(|declared| declared.id == action.id()).for_each(|declared| declared.offered_on = PlatformSet::ALL.without(Platform::Macos));
    actions.leak()
}

#[test]
fn the_toy_has_an_answer_for_everything_and_a_conformant_plan() {
    let resolution = resolved(&[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(macos_conformance(&resolution.plan, &HERBARIUM_APP), []);
}

#[test]
fn the_same_arguments_give_the_same_plan() {
    assert_eq!(plan(), plan());
}

#[test]
fn the_menu_bar_has_the_standard_menus_with_the_apps_own_between_them() {
    let expected = [
        ("Herbarium", "About Herbarium, -, Settings…, -, Services, -, Hide Herbarium, Hide Others, Show All, -, Quit Herbarium"),
        ("File", "Open…, [Open Recent], -, Close, Rename…, -, Get Info"),
        ("Edit", "Undo, Redo, -, Cut, Copy, Paste, Delete…, Select All, -, Find, -, [Start Dictation], [Emoji & Symbols]"),
        ("View", "Show Details, -, Show Toolbar, Customize Toolbar…, -, Enter Full Screen"),
        ("Herbarium", "Add Specimens…, Unlock…"),
        ("Specimen", "Export To…, Export Here, View"),
        ("Window", "Minimize, Zoom, -, Bring All to Front"),
        ("Help", "Herbarium Help"),
    ];
    let plan = plan();
    let menus = menu_bar(&plan);
    assert_eq!(menus.iter().map(|(title, items)| (title.as_str(), items.as_str())).collect::<Vec<_>>(), expected);
}

#[test]
fn appkit_finds_the_item_beside_which_it_puts_open_recent() {
    let plan = plan();
    let sends_open_document: Vec<_> = plan.actions.iter().filter(|action| action.selector == MacosActionSelector::OpenDocument).map(|action| action.action).collect();
    assert_eq!(sends_open_document, [HerbariumAction::Open.id()]);
}

#[test]
fn the_toolbar_is_about_the_window_and_ends_with_search() {
    let plan = plan();
    assert_eq!(default_items(&plan), ["add-specimens", " ", "view-specimen", "export-to", "<->", "filter"]);
    // The user may add these, and never Open or Settings, which are not about it.
    let allowed: Vec<String> = toolbar(&plan).allowed_items.iter().map(|item| said(&item.label)).collect();
    assert_eq!(allowed, ["Add Specimens", "Get Info", "Show Details", "View", "Export To", "Export Here", "Delete", "Search"]);
}

#[test]
fn the_context_menu_begins_with_opening_and_ends_with_destroying() {
    let plan = plan();
    assert_eq!(items(&plan, &table(&plan).context_menu), "View, -, Export To…, Export Here, -, Delete…");
}

/// 0018 left this to the rules: with nothing open there is an open panel and no
/// window, so nobody can see a page that says that nothing is open.
#[test]
fn an_empty_start_asks_for_a_file() {
    let plan = plan();
    assert_eq!(plan.empty_start.shows, MacosEmptyStart::OpenPanel(HerbariumAction::Open.id()));
    assert_eq!(part(&plan, PART_NOTHING_OPEN).realised_as, MacosPartRealisation::NotRealisedHere);
}

#[test]
fn an_app_that_opens_nothing_starts_with_its_window() {
    let app_actions: Vec<_> = HERBARIUM_APP.app_actions.iter().copied().filter(|entry| entry.action != HerbariumAction::OpenRecent.id()).collect();
    let mut actions = actions_without(HerbariumAction::Open).to_vec();
    actions.retain(|action| action.id != HerbariumAction::OpenRecent.id());
    let definition = AppDefinition { actions: actions.leak(), app_actions: app_actions.leak(), ..HERBARIUM_APP };
    let resolution = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(resolution.plan.empty_start.shows, MacosEmptyStart::Window(SCENE_BROWSER));
    assert!(matches!(part(&resolution.plan, PART_NOTHING_OPEN).realised_as, MacosPartRealisation::Placeholder(_)));
    assert!(menu(&resolution.plan, "File").starts_with("Close"), "AppKit adds Open Recent only beside Open");
}

#[test]
fn keys_that_mean_something_else_on_macos_are_not_given_away() {
    let plan = plan();
    // The author had ⇧⌘A in mind, which is "Deselect All".
    let add = action(&plan, HerbariumAction::AddSpecimens.id());
    assert_eq!(add.key_equivalent, None);
    assert!(matches!(add.because, Because::Rule { rule: IdiomRuleId("macos.action.shortcut-is-taken"), .. }));
}

#[test]
fn irreversible_destruction_is_asked_about_in_a_sheet_that_return_does_not_answer() {
    let plan = plan();
    let MacosBeforeConsequence::Ask(alert) = &plan.consequences[0].before else { panic!("nobody is asked") };
    assert_eq!(said(&alert.message_text), "Delete the selected specimens?");
    assert_eq!(alert.presented, MacosPresentation::Sheet);
    assert!(alert.buttons.iter().all(|button| button.key != MacosAlertKey::Return));
}

#[test]
fn a_question_has_its_default_at_the_trailing_end_and_cancel_last() {
    let alert = &plan().questions[0].alert;
    let buttons: Vec<_> = alert.buttons.iter().map(|button| (said(&button.label), button.key, button.is_destructive)).collect();
    assert_eq!(
        buttons,
        [
            ("Keep as Unknown".to_owned(), MacosAlertKey::Return, false),
            ("Drop Specimens".to_owned(), MacosAlertKey::None, true),
            ("Cancel".to_owned(), MacosAlertKey::Escape, false),
        ],
    );
}

/// `open` is the Standard Suite's, and has another code there.
#[test]
fn a_verb_of_the_standard_suite_says_what_it_is_done_to() {
    let plan = plan();
    let names: Vec<_> = plan.automation.dictionary.commands.iter().map(|command| &*command.name).collect();
    assert_eq!(names, ["open herbarium", "add specimens", "export", "discard", "unlock"]);
}

// ---- when something is not offered, or cannot be ------------------------------------

/// 0015 D5: the thing is gone, and so is every entry in a list that named it.
#[test]
fn what_is_not_offered_here_leaves_no_trace() {
    let definition = AppDefinition { actions: actions_without(HerbariumAction::Discard), ..HERBARIUM_APP };
    assert_eq!(definition.problems().count(), 0);

    let resolution = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(macos_conformance(&resolution.plan, &definition), []);
    assert!(!format!("{:?}", resolution.plan).contains(r#"ActionId("discard")"#));
    assert!(menu(&resolution.plan, "Edit").contains("Paste, Delete, Select All"), "the text fields' own Delete takes its place");
}

#[test]
fn an_app_that_declares_none_of_them_still_closes_quits_and_says_who_it_is() {
    let mut actions = HERBARIUM_APP.actions.to_vec();
    actions.retain(|action| ![HerbariumAction::Close.id(), HerbariumAction::Quit.id(), HerbariumAction::About.id()].contains(&action.id));
    let definition = AppDefinition { actions: actions.leak(), ..HERBARIUM_APP };
    let plan = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]).plan;
    let words = |items: &[MacosMenuItemPlan]| -> Vec<String> {
        items.iter().filter_map(|item| if let MacosMenuItem::Catalog(catalog) = &item.item { Some(said(&catalog.label)) } else { None }).collect()
    };
    let (app, file) = (words(&plan.menu_bar.menus[0].items), words(&plan.menu_bar.menus[1].items));
    assert_eq!((app.first(), app.last()), (Some(&"About Herbarium".to_owned()), Some(&"Quit Herbarium".to_owned())));
    assert!(file.contains(&"Close".to_owned()));
}

#[test]
fn an_app_without_a_window_is_reported() {
    let definition = AppDefinition { scenes: &[], ..HERBARIUM_APP };
    let resolution = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]);
    assert!(resolution.diagnostics.contains(&IdiomDiagnostic::NoWindow));
    assert!(!macos_conformance(&resolution.plan, &definition).is_empty());
}

/// Every table, robbed of its rows: a diagnostic for what it lacks, and no panic.
#[test]
fn a_missing_row_is_reported_and_not_made_up() {
    let emptied: [Change<MacosIdiomRules>; 11] = [
        ("roles", |rules| rules.roles = Cow::Borrowed(&[])),
        ("symbols", |rules| rules.symbols = Cow::Borrowed(&[])),
        ("menus", |rules| rules.menus = Cow::Borrowed(&[])),
        ("groups", |rules| rules.groups = Cow::Borrowed(&[])),
        ("toolbar", |rules| rules.toolbar = Cow::Borrowed(&[])),
        ("housing", |rules| rules.housing = Cow::Borrowed(&[])),
        ("columns", |rules| rules.columns = Cow::Borrowed(&[])),
        ("column_widths", |rules| rules.column_widths = Cow::Borrowed(&[])),
        ("gathering", |rules| rules.gathering = Cow::Borrowed(&[])),
        ("consequences", |rules| rules.consequences = Cow::Borrowed(&[])),
        ("choices", |rules| rules.choices = Cow::Borrowed(&[])),
    ];
    for (table, empty) in emptied {
        let mut rules = MacosIdiomRules::STANDARD;
        empty(&mut rules);
        let diagnostics = resolve_macos(&HERBARIUM_APP, &rules, &[]).diagnostics;
        assert!(diagnostics.iter().any(|diagnostic| matches!(diagnostic, IdiomDiagnostic::Unanswered { .. })), "without {table}: {diagnostics:?}");
    }

    // An item the platform supplies belongs to no declared thing; the plan's own
    // check misses it.
    let mut rules = MacosIdiomRules::STANDARD;
    rules.catalog = Cow::Borrowed(&[]);
    assert!(failed_properties(&resolve_macos(&HERBARIUM_APP, &rules, &[]).plan).contains(&"MACOS"));
}

#[test]
fn a_document_type_macos_has_no_name_for_is_reported() {
    let mut documents = HERBARIUM_APP.documents.to_vec();
    documents[0].content_types = const { &[ContentTypeDeclaration::new("application/vnd.example.herbarium")] };
    let definition = AppDefinition { documents: documents.leak(), ..HERBARIUM_APP };
    let resolution = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]);
    assert!(matches!(resolution.diagnostics.as_slice(), [IdiomDiagnostic::Unanswered { subject: DeclaredRef::Scene(SCENE_BROWSER), .. }]));
}

/// 0001 D3.1: "a caller who knows better can pass altered tables".
#[test]
fn an_altered_table_is_followed() {
    let mut rules = MacosIdiomRules::STANDARD;
    rules.toolbar_shape.style = MacosToolbarStyle::Expanded;
    let plan = resolve_macos(&HERBARIUM_APP, &rules, &[]).plan;
    assert_eq!(toolbar(&plan).style, MacosToolbarStyle::Expanded);
}

// ---- overrides -------------------------------------------------------------------------

/// The reason of an override is on what it changed, and nothing else has changed.
#[test]
fn an_override_moves_an_action_from_one_menu_to_another() {
    let place = MacosOverrideChange::Place { on: MacosSurface::MenuOf(GROUP_HERBARIUM), before: Some(HerbariumAction::Unlock.id()) };
    let resolution = resolved(&[change(of_action(HerbariumAction::Properties), "macos.menu.file", place)]);
    assert_eq!(resolution.diagnostics, []);
    let plan = &resolution.plan;
    assert_eq!(menu(plan, "File"), "Open…, [Open Recent], -, Close, Rename…", "and the line above it is gone");
    let own = &plan.menu_bar.menus[4];
    assert_eq!(items(plan, &own.items), "Add Specimens…, Get Info, Unlock…");
    assert!(matches!(own.items[1].because, Because::Override { supersedes: IdiomRuleId("macos.menu.file"), .. }));
    assert_eq!(macos_conformance(plan, &HERBARIUM_APP), []);
}

#[test]
fn an_override_titles_the_menu_of_a_group() {
    let title = MacosOverrideChange::Relabel(PlanLabel::platform("Plant"));
    let resolution = resolved(&[change(DeclaredRef::Group(GROUP_SPECIMEN), "macos.group.selection", title)]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(menu(&resolution.plan, "Plant"), "Export To…, Export Here, View");
}

#[test]
fn an_override_puts_an_action_on_the_toolbar() {
    let place = MacosOverrideChange::Place { on: MacosSurface::ToolbarDefault, before: Some(HerbariumAction::AddSpecimens.id()) };
    let resolution = resolved(&[change(of_action(HerbariumAction::Open), "macos.toolbar.about-the-window", place)]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(default_items(&resolution.plan)[..2], ["open", "add-specimens"]);
    assert_eq!(macos_conformance(&resolution.plan, &HERBARIUM_APP), []);
}

#[test]
fn the_context_menu_can_be_rearranged() {
    let resolution = resolved(&[
        change(of_action(HerbariumAction::ExportHere), "macos.context.by-relevance", MacosOverrideChange::WithholdFrom(MacosSurface::ContextMenu)),
        change(
            of_action(HerbariumAction::ExportTo),
            "macos.context.by-relevance",
            MacosOverrideChange::Place { on: MacosSurface::ContextMenu, before: Some(HerbariumAction::ViewSpecimen.id()) },
        ),
    ]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(items(&resolution.plan, &table(&resolution.plan).context_menu), "Export To…, View, -, Delete…");
}

#[test]
fn a_hand_written_part_says_so() {
    let nothing = MacosOverrideChange::Authored(MacosAuthoredFragment::Part(MacosPartRealisation::PathBar));
    let resolution = resolved(&[change(DeclaredRef::Part(PART_LOCATION), "macos.part.location-is-in-the-outline", nothing)]);
    assert_eq!(resolution.diagnostics, []);
    let part = part(&resolution.plan, PART_LOCATION);
    assert_eq!((&part.realised_as, part.because), (&MacosPartRealisation::PathBar, Because::Authored { reason: "a test" }));
}

/// 0001 D5.2: overrides cannot rot silently.
#[test]
fn an_override_that_does_nothing_is_reported() {
    let subject = of_action(HerbariumAction::Open);
    let supersedes = IdiomRuleId("macos.toolbar.in-view");
    let elsewhere = change(subject, supersedes.0, MacosOverrideChange::WithholdFrom(MacosSurface::ToolbarDefault));
    assert_eq!(resolved(&[elsewhere]).diagnostics, [IdiomDiagnostic::OverrideDidNotApply { subject, supersedes }]);

    let supersedes = IdiomRuleId("macos.action.role-open");
    let same_key = MacosOverrideChange::KeyEquivalent(action(&plan(), HerbariumAction::Open.id()).key_equivalent);
    assert_eq!(resolved(&[change(subject, supersedes.0, same_key)]).diagnostics, [IdiomDiagnostic::RedundantOverride { subject, supersedes }]);

    // The menu bar has every command (0001 D3.6).
    let hide = MacosOverrideChange::WithholdFrom(MacosSurface::MenuOf(GROUP_LIFECYCLE));
    assert!(matches!(resolved(&[change(subject, "macos.menu.file", hide)]).diagnostics.as_slice(), [IdiomDiagnostic::Unanswered { .. }]));
}

#[test]
fn an_override_that_names_unwritten_words_is_reported() {
    let key = PhraseKey("nobody-wrote-this");
    let relabel = MacosOverrideChange::Relabel(PlanLabel::phrase(key, PlanCasing::Title));
    let resolution = resolved(&[change(of_action(HerbariumAction::Open), "macos.action.role-open", relabel)]);
    assert_eq!(resolution.diagnostics, [IdiomDiagnostic::UndeclaredPhrase { key }]);
}

// ---- conformance ---------------------------------------------------------------------------

fn failed_properties(plan: &MacosPlan) -> Vec<&'static str> {
    macos_conformance(plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect()
}

/// A check that cannot fail protects nothing: each property, broken on purpose.
#[test]
fn every_property_can_be_missed() {
    let spoil: [Change<MacosPlan>; 12] = [
        ("C1", |plan| plan.empty_start.shows = MacosEmptyStart::Window(SceneId("nowhere"))),
        ("C2", |plan| plan.menu_bar.menus.to_mut()[4].items = Cow::Borrowed(&[])),
        ("C4", |plan| {
            let MacosBeforeConsequence::Ask(alert) = &mut plan.consequences.to_mut()[0].before else { return };
            alert.buttons.to_mut()[0].key = MacosAlertKey::Return;
        }),
        ("C7", |plan| plan.gathering = Cow::Borrowed(&[])),
        ("C8", |plan| plan.consequences = Cow::Borrowed(&[])),
        ("C9", |plan| plan.automation.dictionary.commands = Cow::Borrowed(&[])),
        ("C10", |plan| plan.windows.to_mut()[0].parts.to_mut().truncate(1)),
        ("C11", |plan| plan.jobs.to_mut()[0].without_window = Cow::Borrowed(&[])),
        ("C12", |plan| plan.questions = Cow::Borrowed(&[])),
        // Without the Window menu; with one key twice; with a mnemonic.
        ("MACOS", |plan| plan.menu_bar.menus.to_mut().retain(|menu| menu.role != MacosMenuRole::Windows)),
        ("MACOS", |plan| plan.actions.to_mut()[1].key_equivalent = plan.actions[0].key_equivalent),
        ("MACOS", |plan| plan.actions.to_mut()[0].label.access_key = Some('o')),
    ];
    for (property, spoil) in spoil {
        let mut plan = plan();
        spoil(&mut plan);
        assert!(failed_properties(&plan).contains(&property), "{property} did not notice: {:?}", failed_properties(&plan));
    }

    // C6 is the definition's to break.
    let definition = AppDefinition { app_actions: &[], ..HERBARIUM_APP };
    let plan = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]).plan;
    assert!(macos_conformance(&plan, &definition).iter().any(|failure| failure.property == "C6"));
}

/// 0021 item 2.
#[test]
fn whether_documents_may_share_a_window_decides_how_they_are_housed() {
    let apart = [DocumentKindDeclaration { window_sharing: DocumentWindowSharing::KeepApart, ..HERBARIUM_APP.documents[0] }];
    let apart = Box::leak(Box::new(apart));
    let kept_apart = AppDefinition { documents: apart, ..HERBARIUM_APP };
    let housed = |definition: &AppDefinition| {
        let plan = resolve_macos(definition, &MacosIdiomRules::STANDARD, &[]).plan;
        plan.windows[0].housing.clone().expect("the first scene is a browser's")
    };
    let shared = housed(&HERBARIUM_APP);
    assert_eq!(shared.housing, MacosHousing::OneDocument { tabbing: MacosWindowTabbing::Automatic });
    assert!(matches!(shared.because, Because::Rule { rule: IdiomRuleId("macos.window.tabbing-is-the-users"), .. }), "{}", shared.because);
    assert_eq!(housed(&kept_apart).housing, MacosHousing::OneDocument { tabbing: MacosWindowTabbing::Disallowed });
}

#[test]
fn a_window_of_documents_that_does_not_say_how_it_houses_them_does_not_conform() {
    let good = plan();
    let housing = good.windows[0].housing.clone();
    for (scene, housing) in [(0, None), (1, housing)] {
        let mut plan = good.clone();
        assert!(plan.windows[scene].housing != housing);
        plan.windows.to_mut()[scene].housing = housing;
        let failures = macos_conformance(&plan, &HERBARIUM_APP);
        assert!(matches!(&failures[..], [failure] if failure.property == "C13"), "{failures:?}");
    }
}

/// 0025 item 1, C14: nothing is open when an empty start asks for a file.
#[test]
fn an_empty_start_does_not_invoke_what_waits_for_a_document() {
    let mut plan = plan();
    plan.empty_start.shows = MacosEmptyStart::OpenPanel(HerbariumAction::AddSpecimens.id());
    let failures = macos_conformance(&plan, &HERBARIUM_APP);
    assert!(matches!(&failures[..], [failure] if failure.property == "C14"), "{failures:?}");
}

/// 0020 item 1.1, 0024 item 3: there is no node for either yet, and offering one here has to say so.
#[test]
fn a_refusal_that_is_offered_here_wants_a_node() {
    let scenes = HERBARIUM_APP.scenes.iter().map(|scene| match *scene {
        SceneDeclaration::Browser(mut browser) => {
            browser.unreadable.as_mut().unwrap().offered_on = PlatformSet::ALL;
            browser.in_doubt.as_mut().unwrap().offered_on = PlatformSet::ALL;
            SceneDeclaration::Browser(browser)
        }
        sheet => sheet,
    });
    let definition = AppDefinition { scenes: scenes.collect::<Vec<_>>().leak(), ..HERBARIUM_APP };
    let failures = macos_conformance(&resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]).plan, &definition);
    assert_eq!(failures.iter().map(|failure| failure.property).collect::<Vec<_>>(), ["C10", "C10"], "{failures:?}");
}

/// 0027 item 3, C15: a notification alone is not sure to be seen. For a job that ends with its
/// document it is not asked for.
#[test]
fn a_job_that_outlives_its_window_has_a_place_that_is_sure_to_be_seen() {
    let serves_the_person = |job: &MacosJobPlan| {
        let operation = HERBARIUM_APP.operations.iter().find(|operation| operation.id == job.operation).unwrap();
        matches!(operation.runs, OperationRuns::AsJob { serves: OperationJobServes::ThePerson, .. })
    };
    let mut plan = plan();
    let mut hidden = 0;
    for job in plan.jobs.to_mut() {
        job.without_window = Cow::Borrowed(&[MacosJobSurface::UserNotification]);
        hidden += usize::from(serves_the_person(job));
    }
    let failures = macos_conformance(&plan, &HERBARIUM_APP);
    assert!(hidden > 0 && failures.len() == hidden && failures.iter().all(|failure| failure.property == "C15"), "{failures:?}");
}
