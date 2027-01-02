//! The resolver, tried on the toy definition, which uses every kind of declaration
//! there is. What it makes of the archive manager is checked in under
//! `plans/macos/`.

#[path = "../../diogenes-plan/tests/platform_words/mod.rs"]
mod platform_words;
#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use std::borrow::Cow;

use diogenes_idiom_macos::{
    MacosAuthoredFragment, MacosIdiomRules, MacosOverride, MacosOverrideChange, MacosSurface, macos_conformance, resolve_macos,
};
use diogenes_plan::macos::*;
use diogenes_plan::{Because, IdiomDiagnostic, IdiomResolution, IdiomRuleId, PlanCasing, PlanJobLineAnswer, PlanJobLineStep, PlanTold, PlanLabel, render_label};
use diogenes_ui_hints::DetailSubject;
use diogenes_ui_model::*;
use platform_words::{platform_words, said_only_of_archives, statements};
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
            MacosToolbarItemIdentifier::ToggleInspector => "(i)",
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
        ("View", "Show Details, -, Show Inspector, -, Sort By >, Columns >, -, Show Toolbar, Customize Toolbar…, -, Enter Full Screen"),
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
fn the_toolbar_is_about_the_window_and_ends_with_search_and_the_inspector() {
    let plan = plan();
    assert_eq!(default_items(&plan), ["add-specimens", " ", "view-specimen", "export-to", "<->", "filter", "(i)"]);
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
    // And the plan says what has them.
    let Because::Rule { rule: IdiomRuleId("macos.action.shortcut-is-taken"), cites } = add.because else { panic!("{}", add.because) };
    assert!(cites.contains("\"Deselect All\""), "{cites}");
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
    let spoil: [Change<MacosPlan>; 15] = [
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
        ("C12", |plan| plan.job_presentation.row.queued.at_once = PlanLabel::platform("")),
        ("C12", |plan| plan.job_presentation.row.queued.same_device = PlanLabel::platform("")),
        ("C12", |plan| plan.job_presentation.row.queued.unfinished = PlanLabel::platform("")),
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

/// 0020 item 1, 0024 item 3, 0031 item 3.2.
#[test]
fn a_document_that_cannot_be_read_is_told_of_in_an_alert_with_a_way_past() {
    let definition = toy::with_a_way_past();
    let resolution = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]);
    let plan = resolution.plan;
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(macos_conformance(&plan, &definition), []);

    let MacosPartRealisation::Unreadable(alert) = &part(&plan, PART_UNREADABLE).realised_as else { panic!("{:?}", part(&plan, PART_UNREADABLE)) };
    assert_eq!((said(&alert.close).as_str(), alert.way_past, alert.sheet_prevents_termination), ("OK", Some(OPEN_ANYWAY), false));
    assert_ne!(alert.heading, alert.incomplete);
    let MacosPartRealisation::InDoubt(line) = &part(&plan, PART_IN_DOUBT).realised_as else { panic!("{:?}", part(&plan, PART_IN_DOUBT)) };
    assert_ne!(line.message(ContentsDoubt::DescribedInMoreThanOneWay), line.message(ContentsDoubt::OpenedThoughDamaged));

    let everywhere = |plan: &MacosPlan| format!("{:?}{:?}", plan.menu_bar, toolbar(plan));
    assert!(!everywhere(&plan).contains("open-anyway"), "it is on the alert and nowhere else");

    // Each of the three, taken away.
    let failures = |spoil: &dyn Fn(&mut Vec<MacosPartPlan>)| {
        let mut plan = plan.clone();
        spoil(plan.windows.to_mut()[0].parts.to_mut());
        macos_conformance(&plan, &definition).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    assert_eq!(failures(&|parts| parts.retain(|part| part.part != PART_IN_DOUBT)), ["C10"]);
    assert_eq!(failures(&|parts| parts.retain(|part| part.part != PART_UNREADABLE)), ["C2", "C10"]);
    assert_eq!(failures(&|parts| for part in parts {
        if let MacosPartRealisation::Unreadable(alert) = &mut part.realised_as { alert.way_past = None }
    }), ["C2"]);

    let heading = change(DeclaredRef::Part(PART_UNREADABLE), "macos.part.unreadable", MacosOverrideChange::Relabel(PlanLabel::platform("Not a Herbarium")));
    let relabelled = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[heading]);
    assert_eq!(relabelled.diagnostics, []);
    assert!(matches!(&part(&relabelled.plan, PART_UNREADABLE).realised_as, MacosPartRealisation::Unreadable(alert) if said(&alert.heading) == "Not a Herbarium"));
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

// ---- jobs --------------------------------------------------------------------------------

/// 0027 item 5: on macOS Quit ends the app, and so it is the one that asks. In its words, and with no
/// button for whoever only presses Return.
#[test]
fn quit_ends_the_app_and_asks_first_if_a_job_is_running() {
    let plan = plan();
    assert_eq!(action(&plan, HerbariumAction::Quit.id()).effect, MacosActionEffect::Terminate);
    let alert = &plan.quit_with_jobs.alert;
    assert_eq!(said(&alert.message_text), "{app} still has an operation in progress.");
    // Which one stands above the text, as it is declared: nobody makes a small letter (0051 section 4).
    assert_eq!(said(&plan.quit_with_jobs.about), "{activity} “{worked_on}”");
    let buttons: Vec<_> = alert.buttons.iter().map(|button| (said(&button.label), button.answer, button.is_destructive, button.key)).collect();
    assert_eq!(
        buttons,
        [
            ("Stop and Quit".to_owned(), MacosAlertAnswer::Proceed, true, MacosAlertKey::None),
            ("Cancel".to_owned(), MacosAlertAnswer::Dismiss, false, MacosAlertKey::Escape),
        ],
    );
    // It is about no document, whose window could have it as a sheet.
    assert_eq!(alert.presented, MacosPresentation::ApplicationModal);
}

/// C15, the other half: a question that cannot be answered both ways is not one.
#[test]
fn the_question_before_quitting_can_be_answered_both_ways() {
    for left in [0, 1] {
        let mut plan = plan();
        let alert = &mut plan.quit_with_jobs.alert;
        alert.buttons = vec![alert.buttons[left].clone()].into();
        assert!(failed_properties(&plan).contains(&"C15"), "{:?}", failed_properties(&plan));
    }
}

#[test]
fn a_job_shows_in_its_window_or_else_in_one_of_its_own() {
    for job in plan().jobs.iter() {
        assert_eq!(*job.with_window, [MacosJobSurface::WindowProgressBar, MacosJobSurface::DockTileProgress]);
        assert_eq!(*job.without_window, [MacosJobSurface::ProgressWindow, MacosJobSurface::UserNotification]);
    }
}

/// Up to three buttons, by the guidelines. Return must not replace a file, and Escape does not
/// decide about one (0028).
#[test]
fn a_running_job_asks_with_few_buttons_and_escape_costs_nothing() {
    let MacosJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead, without_window: _ } = plan().job_questions;
    let pressed_by = |alert: &MacosAlertPlan, key| alert.buttons.iter().filter(|button| button.key == key).map(|button| button.answer).collect::<Vec<_>>();
    for (alert, left, escape, enter) in [
        (&name_taken.alert, name_taken.left, None, None),
        (&name_taken_by_a_folder.alert, name_taken.left, None, None),
        (&password.alert, password.left, Some(MacosJobAnswer::KeepLocked), Some(MacosJobAnswer::Unlock)),
        (&entry_failed.alert, entry_failed.left, None, None),
        // No default, so that it is read (0036 section 4).
        (&go_ahead.alert, go_ahead.left, Some(MacosJobAnswer::StopJob), None),
    ] {
        assert!((1..=3).contains(&alert.buttons.len()));
        assert_eq!(alert.presented, MacosPresentation::Sheet);
        assert_eq!(pressed_by(alert, MacosAlertKey::Escape), escape.map(MacosAlertAnswer::AnswerJob).into_iter().collect::<Vec<_>>());
        assert_eq!(left == MacosJobQuestionLeft::SetsAside, escape.is_none());
        assert_eq!(pressed_by(alert, MacosAlertKey::Return), enter.map(MacosAlertAnswer::AnswerJob).into_iter().collect::<Vec<_>>());
    }
    let destructive: Vec<_> = name_taken.alert.buttons.iter().filter(|button| button.is_destructive).map(|button| button.answer).collect();
    assert_eq!(destructive, [MacosAlertAnswer::AnswerJob(MacosJobAnswer::Replace)]);
}

/// Each button of each of them, taken away; and Return on one that costs something.
#[test]
fn a_question_of_a_job_that_cannot_be_answered_does_not_conform() {
    fn alert(plan: &mut MacosPlan, which: usize) -> &mut MacosAlertPlan {
        let MacosJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead, without_window: _ } = &mut plan.job_questions;
        [&mut name_taken.alert, &mut password.alert, &mut entry_failed.alert, &mut go_ahead.alert, &mut name_taken_by_a_folder.alert].into_iter().nth(which).unwrap()
    }
    for which in 0..5 {
        for button in 0..alert(&mut plan(), which).buttons.len() {
            let mut plan = plan();
            alert(&mut plan, which).buttons.to_mut().remove(button);
            assert!(failed_properties(&plan).contains(&"C12"), "question {which} without button {button}");
        }
    }
    // The second is not marked as destructive, and still costs the whole job.
    for (which, button) in [(0, MacosJobAnswer::Replace), (2, MacosJobAnswer::StopJob), (3, MacosJobAnswer::GoAhead)] {
        let mut plan = plan();
        let buttons = alert(&mut plan, which).buttons.to_mut();
        buttons.iter_mut().find(|other| other.answer == MacosAlertAnswer::AnswerJob(button)).unwrap().key = MacosAlertKey::Return;
        assert_eq!(failed_properties(&plan), ["C4"], "{button:?}");
    }
}

/// 0008 amendment 60: a folder stays whatever is answered. And of any name that is taken the question says where, and which job asks.
#[test]
fn nothing_offers_to_replace_a_folder() {
    let asks = plan().job_questions;
    let answers: Vec<_> = asks.name_taken_by_a_folder.alert.buttons.iter().map(|button| button.answer).collect();
    assert_eq!(answers, [MacosJobAnswer::KeepBoth, MacosJobAnswer::Skip].map(MacosAlertAnswer::AnswerJob));
    assert_fails("C12", "offers to replace a folder", |plan| {
        let replace = plan.job_questions.name_taken.alert.buttons[0].clone();
        plan.job_questions.name_taken_by_a_folder.alert.buttons.to_mut().push(replace);
    });
    assert_fails("C21", "it has no `{destination}`", |plan| plan.job_questions.name_taken_by_a_folder.alert.message_text = PlanLabel::platform("“{name}” is a folder"));
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.name_taken.about = PlanLabel::platform("{activity}"));
}

/// 0028 item 9, each part broken once.
#[test]
fn a_question_of_a_job_that_cannot_be_left_does_not_conform() {
    let failures = |change: &dyn Fn(&mut MacosPlan)| {
        let mut plan = plan();
        change(&mut plan);
        failed_properties(&plan)
    };
    fn buttons(plan: &mut MacosPlan, which: usize) -> &mut Vec<MacosAlertButton> {
        let MacosJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead, without_window: _ } = &mut plan.job_questions;
        [&mut name_taken.alert, &mut password.alert, &mut entry_failed.alert, &mut go_ahead.alert, &mut name_taken_by_a_folder.alert].into_iter().nth(which).unwrap().buttons.to_mut()
    }
    fn button(plan: &mut MacosPlan, which: usize, answer: MacosJobAnswer) -> &mut MacosAlertButton {
        buttons(plan, which).iter_mut().find(|button| button.answer == MacosAlertAnswer::AnswerJob(answer)).unwrap()
    }
    // Escape on what decides about a file, said by the field as well.
    for (which, answer) in [
        (0, MacosJobAnswer::Skip),
        (0, MacosJobAnswer::KeepBoth),
        (0, MacosJobAnswer::Replace),
        (2, MacosJobAnswer::Skip),
        (2, MacosJobAnswer::TryAgain),
        // And on what stops the job without saying "Cancel".
        (2, MacosJobAnswer::StopJob),
    ] {
        let failed = failures(&|plan| {
            let MacosJobQuestionsPlan { name_taken, entry_failed, .. } = &mut plan.job_questions;
            *[&mut name_taken.left, &mut entry_failed.left][which / 2] = MacosJobQuestionLeft::PressesItsButton;
            button(plan, which, answer).key = MacosAlertKey::Escape;
        });
        // What is said of a taken name is said of one that a folder has too.
        assert_eq!(failed, vec!["C12"; if which == 0 { 2 } else { 1 }], "{answer:?}");
    }
    // With that word it may, if an override wants it so.
    let stops = |plan: &mut MacosPlan| {
        plan.job_questions.entry_failed.left = MacosJobQuestionLeft::PressesItsButton;
        let stop = button(plan, 2, MacosJobAnswer::StopJob);
        stop.key = MacosAlertKey::Escape;
        stop.label = PlanLabel::platform("Cancel");
    };
    assert_eq!(failures(&stops), [""; 0]);
    // But not with a "Cancel" that Escape does not press.
    assert_eq!(failures(&|plan| button(plan, 2, MacosJobAnswer::StopJob).label = PlanLabel::platform("Cancel")), ["C12"]);
    // The field and the buttons say different things, either way.
    assert_eq!(failures(&|plan| plan.job_questions.name_taken.left = MacosJobQuestionLeft::PressesItsButton), ["C12", "C12"]);
    assert_eq!(failures(&|plan| plan.job_questions.password.left = MacosJobQuestionLeft::SetsAside), ["C12"]);
    assert_eq!(failures(&|plan| button(plan, 3, MacosJobAnswer::StopJob).label = PlanLabel::platform("Stop")), ["C12"]);
    // A doubt without one of its numbers, and one that is left.
    let unsaid = |text: &str| diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.to_owned().into() }, shows_final_full_stop: true };
    let words: [fn(&mut MacosJobQuestionsPlan) -> &mut diogenes_plan::PlanMessage; 4] = [
        |asks| asks.go_ahead.alert.informative_text.as_mut().unwrap(),
        |asks| &mut asks.go_ahead.so_far.informative_text,
        |asks| &mut asks.go_ahead.lacks_bytes.informative_text,
        |asks| &mut asks.go_ahead.lacks_files.informative_text,
    ];
    for (body, says) in words.into_iter().zip(["{worked_on} {item_count}", "{item_count} {folders}", "{worked_on} {destination} {needed}", "{worked_on} {needed} {free}"]) {
        assert_eq!(failures(&|plan| *body(&mut plan.job_questions) = unsaid(says)), ["C21"], "{says}");
    }
    assert!(failures(&|plan| plan.job_questions.go_ahead.left = MacosJobQuestionLeft::SetsAside).contains(&"C12"));
    assert_eq!(failures(&|plan| plan.job_presentation.row.making_folders = PlanLabel::platform("Making folders: {done}")), ["C21"]);
    // Three can be left, and would never be seen again.
    assert_eq!(failures(&|plan| plan.job_presentation.row.answer = PlanLabel::platform("")), ["C12", "C12", "C12", "MACOS"]);
}

// ---- asking for a folder, and what one symbol says ------------------------------------------

/// A sheet has no title: its message says what the folder is for, and its button what is then done.
#[test]
fn a_folder_is_asked_for_by_what_is_then_done_there() {
    let plan = plan();
    let gathering = plan.gathering.iter().find(|gathering| gathering.action == HerbariumAction::ExportTo.id()).unwrap();
    let MacosGatheringPanel::OpenPanel { chooses_folder, message, prompt, .. } = &gathering.panel else { panic!("{:?}", gathering.panel) };
    assert_eq!((*chooses_folder, said(prompt), gathering.presented), (true, "Export".to_owned(), MacosPresentation::Sheet));
    assert_eq!(message.as_ref().map(said).as_deref(), Some("Export To"), "without the ellipsis: this is the answer to it");
    // A panel for files is known by what it lists.
    for action in [HerbariumAction::Open, HerbariumAction::AddSpecimens] {
        let gathering = plan.gathering.iter().find(|gathering| gathering.action == action.id()).unwrap();
        assert!(matches!(&gathering.panel, MacosGatheringPanel::OpenPanel { message: None, .. }), "{:?}", gathering.panel);
    }
}

/// The toy, where unlocking has another word for its button than for its command, and takes text.
fn with_another_verb() -> AppDefinition {
    let mut operations = HERBARIUM_APP.operations.to_vec();
    let unlock = operations.iter_mut().find(|operation| operation.id == HerbariumOperation::Unlock.id()).unwrap();
    unlock.verb = Some(PhraseKey("add"));
    let mut params = unlock.params.to_vec();
    params[0].value = ParamType::Text(TextRule::FreeText);
    unlock.params = params.leak();
    AppDefinition { operations: operations.leak(), ..HERBARIUM_APP }
}

/// 0042 section 5, for what is asked in rows.
#[test]
fn a_form_is_finished_with_the_operations_verb() {
    let plan = resolve_macos(&with_another_verb(), &MacosIdiomRules::STANDARD, &[]).plan;
    let gathering = plan.gathering.iter().find(|gathering| gathering.action == HerbariumAction::Unlock.id()).unwrap();
    let MacosGatheringPanel::Form { heading, accept_label, .. } = &gathering.panel else { panic!("{:?}", gathering.panel) };
    assert_eq!((said(heading), said(accept_label)), ("Unlock".to_owned(), "Add".to_owned()));
}

/// The toy, with the icon of adding specimens on exporting them too.
fn with_twins() -> AppDefinition {
    let mut actions = HERBARIUM_APP.actions.to_vec();
    let icon_of = |action: &ActionDeclaration| match action.naming {
        ActionNaming::Named { icon, .. } => icon,
        ActionNaming::Standard(_) => panic!("the toy names it itself"),
    };
    let added = icon_of(actions.iter().find(|action| action.id == HerbariumAction::AddSpecimens.id()).unwrap());
    let export = actions.iter_mut().find(|action| action.id == HerbariumAction::ExportTo.id()).unwrap();
    let ActionNaming::Named { icon, .. } = &mut export.naming else { panic!("the toy names it itself") };
    *icon = added;
    AppDefinition { actions: actions.leak(), ..HERBARIUM_APP }
}

#[test]
fn a_symbol_is_in_the_toolbar_once_and_the_other_can_be_added() {
    let definition = with_twins();
    let resolution = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]);
    assert_eq!(resolution.diagnostics, []);
    let plan = resolution.plan;
    assert_eq!(macos_conformance(&plan, &definition), []);
    assert_eq!(default_items(&plan), ["add-specimens", " ", "view-specimen", "<->", "filter", "(i)"]);
    let twin = toolbar(&plan).allowed_items.iter().find(|item| item.control == MacosToolbarControl::Button(HerbariumAction::ExportTo.id())).unwrap();
    assert!(matches!(twin.because, Because::Rule { rule: IdiomRuleId("macos.toolbar.one-symbol-once"), .. }), "{}", twin.because);

    // Put there by hand all the same.
    let place = MacosOverrideChange::Place { on: MacosSurface::ToolbarDefault, before: None };
    let overridden = [change(of_action(HerbariumAction::ExportTo), "macos.toolbar.one-symbol-once", place)];
    let resolution = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &overridden);
    assert_eq!(resolution.diagnostics, []);
    let failures = macos_conformance(&resolution.plan, &definition);
    assert!(matches!(&failures[..], [failure] if failure.property == "MACOS" && failure.problem.contains("twice")), "{failures:?}");
}

/// Opening an item is something one does to it, whether or not the definition says so twice.
#[test]
fn the_context_menu_begins_with_opening_even_if_only_a_double_click_names_it() {
    let scenes = Box::leak(HERBARIUM_APP.scenes.to_vec().into_boxed_slice());
    let SceneDeclaration::Browser(browser) = &mut scenes[0] else { panic!("the first scene is a browser") };
    let (opens, listed) = (browser.collection.activation, browser.collection.selection_actions);
    assert!(listed.iter().any(|relevance| relevance.action == opens));
    browser.collection.selection_actions = listed.iter().copied().filter(|relevance| relevance.action != opens).collect::<Vec<_>>().leak();

    let without = resolve_macos(&AppDefinition { scenes, ..HERBARIUM_APP }, &MacosIdiomRules::STANDARD, &[]).plan;
    assert_eq!(table(&without).context_menu, table(&plan()).context_menu);
}

/// 0030 item 4: with the name that a job which failed has, one button that is no way back, and of many only some.
#[test]
fn a_refusal_is_told_in_the_words_of_a_failed_job() {
    let plan = plan();
    let told = &plan.refusals;
    assert_eq!(told.one, plan.job_presentation.ended.failed);
    assert_eq!((said(&told.one).as_str(), said(&told.close).as_str(), told.lines), ("{activity} “{worked_on}” Has Failed", "OK", 3));
    assert!(matches!(told.because, Because::Rule { rule: IdiomRuleId(id), .. } if id.starts_with("macos.refusal.")), "{}", told.because);
    let mut rules = MacosIdiomRules::STANDARD;
    rules.refusals.node.lines = 7;
    assert_eq!(resolve_macos(&HERBARIUM_APP, &rules, &[]).plan.refusals.lines, 7, "a caller who knows better may say so");
}

/// 0039 items 5 and 6: it answers a gesture just made, and stands in the way of nothing.
#[test]
fn a_refusal_without_a_window_has_the_keyboard_and_none_holds_up_a_quit() {
    let told = plan().refusals;
    assert!(!told.sheet_prevents_termination);
    let own = &told.without_window;
    assert_eq!((own.arrives, own.succession_ms), (MacosOwnWindowArrival::WithTheKeyboard, 0));
    assert_eq!(own.because, MacosIdiomRules::STANDARD.refusal_without_window.because());
}

#[test]
fn a_refusal_that_looks_like_a_question_does_not_conform() {
    let failures = |change: &dyn Fn(&mut MacosRefusalsPlan)| {
        let mut plan = plan();
        change(&mut plan.refusals);
        macos_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    let words = PlanLabel::platform;
    assert_eq!(failures(&|_| ()), [""; 0]);
    // It asks, or offers to call off what is not going on.
    assert_eq!(failures(&|told| told.other = words("Try Again?")), ["C16"]);
    assert_eq!(failures(&|told| told.close = words("Cancel")), ["C16"]);
    // It has no way out, or does not say what was not done, or why, or how much of it.
    assert_eq!(failures(&|told| told.close = words("")), ["C16", "MACOS"], "and a button without a word is wrong anywhere");
    assert_eq!(failures(&|told| told.same_operation = words("It Has Failed")), ["C21"]);
    assert_eq!(failures(&|told| told.line = words("“{name}”")), ["C21"]);
    assert_eq!(failures(&|told| told.more = told.mistake.clone()), ["C21"]);
    assert_eq!(failures(&|told| told.lines = 0), ["C16"]);
    // One cause with two names.
    assert_eq!(failures(&|told| told.one = words("{activity} “{worked_on}” Was Not Possible")), ["C16"]);
}

/// 0048 section 3.
#[test]
fn a_setting_without_exactly_one_default_that_fits_does_not_conform() {
    use diogenes_plan::SettingDefaultPlan;

    let plan = plan();
    let planned: Vec<_> = plan.setting_defaults.iter().map(|default| default.setting).collect();
    let offered: Vec<_> = HERBARIUM_APP.settings.offered_on(Platform::Macos).map(|declared| declared.id).collect();
    assert_eq!(planned, offered, "every one, also those that no page shows, in the order declared");

    let failures = |change: &dyn Fn(&mut Vec<SettingDefaultPlan>)| {
        let mut plan = plan.clone();
        change(plan.setting_defaults.to_mut());
        macos_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    assert_eq!(failures(&|_| ()), [""; 0]);
    assert_eq!(failures(&|defaults| defaults.truncate(defaults.len() - 1)), ["C17"]);
    assert_eq!(failures(&|defaults| defaults.push(defaults[0].clone())), ["C17"]);
    assert_eq!(failures(&|defaults| defaults[0].setting = SettingId("nobody-declared-it")), ["C17", "C17"], "one is missing, and one is of nothing");
    // The first is a number from 72 to 1200, and the third a choice.
    assert_eq!(failures(&|defaults| defaults[0].value = ParamConstant::Number(71)), ["C17"]);
    assert_eq!(failures(&|defaults| defaults[0].value = ParamConstant::Flag(true)), ["C17"]);
    assert_eq!(failures(&|defaults| defaults[2].value = ParamConstant::Choice(ChoiceId("nobody-declared-it"))), ["C17"]);
}

/// The toy with a setting that people know from the apps of their platform.
fn with_a_known_setting() -> AppDefinition {
    const KNOWN: SettingDeclaration = SettingDeclaration {
        label: PhraseKey("with-notes"),
        role: Some(diogenes_ui_hints::StandardSettingRole::FoldersBeforeFiles),
        // Otherwise than on macOS, so that it is seen which of the two is taken.
        default: ParamConstant::Flag(true),
        ..SettingDeclaration::new(SETTING_WITH_NOTES.id())
    };
    const PAGE: SettingsPageDeclaration = SettingsPageDeclaration {
        title: PhraseKey("exporting"),
        groups: &[SettingsGroupDeclaration { title: None, settings: &[KNOWN], offered_on: PlatformSet::ALL }],
        ..SettingsPageDeclaration::new(PAGE_EXPORT)
    };
    AppDefinition { settings: SettingsDeclaration { pages: &[PAGE], without_page: &[] }, ..HERBARIUM_APP }
}

/// 0048 section 2.
#[test]
fn a_setting_with_a_role_is_what_people_are_used_to() {
    let definition = with_a_known_setting();
    let default = |rules: &MacosIdiomRules, overrides: &[MacosOverride]| {
        let resolution = resolve_macos(&definition, rules, overrides);
        (resolution.plan.setting_defaults[0].clone(), resolution.diagnostics)
    };
    let (standard, diagnostics) = default(&MacosIdiomRules::STANDARD, &[]);
    assert_eq!((standard.value, diagnostics), (ParamConstant::Flag(false), vec![]));
    let Because::Rule { rule: IdiomRuleId("macos.setting.folders-before-files"), cites } = standard.because else { panic!("{}", standard.because) };
    assert!(cites.contains("Apple does not say what the default is"), "{cites}");

    // A platform on which nothing was found has a row all the same, which says where it was looked for.
    let mut without_a_habit = MacosIdiomRules::STANDARD;
    without_a_habit.setting_roles.to_mut()[0].default = None;
    let (declared, _) = default(&without_a_habit, &[]);
    assert_eq!((declared.value, declared.because), (ParamConstant::Flag(true), standard.because));
    without_a_habit.setting_roles.to_mut().clear();
    assert!(matches!(default(&without_a_habit, &[]).1[..], [IdiomDiagnostic::Unanswered { .. }]));

    // An app that knows better, one that agrees, and one that names a rule which does not decide it.
    let subject = DeclaredRef::Setting(SETTING_WITH_NOTES.id());
    let set = |rule, value| change(subject, rule, MacosOverrideChange::SettingDefault(ParamConstant::Flag(value)));
    let (known_better, diagnostics) = default(&MacosIdiomRules::STANDARD, &[set("macos.setting.folders-before-files", true)]);
    assert_eq!((known_better.value, diagnostics), (ParamConstant::Flag(true), vec![]));
    assert!(matches!(known_better.because, Because::Override { .. }));
    assert!(matches!(default(&MacosIdiomRules::STANDARD, &[set("macos.setting.folders-before-files", false)]).1[..], [IdiomDiagnostic::RedundantOverride { .. }]));
    assert!(matches!(default(&MacosIdiomRules::STANDARD, &[set("macos.setting.default-as-declared", true)]).1[..], [IdiomDiagnostic::OverrideDidNotApply { .. }]));
}

/// 0065 section 3, each way once: a name that there is not, one that nobody fills there beside the right one, and none where one has to be.
#[test]
fn a_text_with_other_arguments_than_its_slot_does_not_conform() {
    assert_eq!(
        failures_with(|plan| plan.job_presentation.ended.completed = PlanLabel::platform("{activity} “{workedon}” failed")),
        ["C21: the title of a job that is done says “{activity} “{workedon}” failed”: `{workedon}` is no argument: a person would see the braces; it has no `{worked_on}`, which is the name of what an operation works on, or was to; it may have `{worked_on}`, `{activity}`"],
    );
    assert_eq!(
        failures_with(|plan| plan.job_presentation.ended.cancelled = PlanLabel::platform("{activity} “{worked_on}” in “{folder}” was cancelled")),
        ["C21: the title of a job that was cancelled says “{activity} “{worked_on}” in “{folder}” was cancelled”: nobody fills `{folder}` there; it may have `{worked_on}`, `{activity}`"],
    );
    assert_eq!(
        failures_with(|plan| plan.job_presentation.report.heading = PlanLabel::platform("Details")),
        ["C21: what stands over the report of a job says “Details”: it has no `{worked_on}`, which is the name of what an operation works on, or was to"],
    );
}

/// What of a plan with one thing changed does not conform: the properties, and what is said of them.
fn failures_with(change: impl Fn(&mut MacosPlan)) -> Vec<String> {
    let mut plan = plan();
    change(&mut plan);
    macos_conformance(&plan, &HERBARIUM_APP).iter().map(ToString::to_string).collect()
}

fn assert_fails(property: &str, says: &str, change: impl Fn(&mut MacosPlan)) {
    let failures = failures_with(change);
    assert!(failures.len() == 1 && failures[0].starts_with(&format!("{property}: ")) && failures[0].contains(says), "{property}, “{says}”: {failures:#?}");
}

fn settings(plan: &mut MacosPlan) -> &mut MacosSettingsPlan {
    plan.settings.as_mut().expect("the toy has an action that shows its settings")
}

/// 0045 section 7; 0002 D6.2.
#[test]
fn settings_are_panes_of_a_window() {
    let plan = plan();
    let settings = plan.settings.as_ref().expect("the toy has an action that shows its settings");
    assert_eq!((settings.taken, said(&settings.title_of_one_pane).as_str()), (MacosSettingsTaken::AtOnce, "Herbarium Settings"));
    let [pane] = &settings.panes[..] else { panic!("{:?}", settings.panes) };
    assert_eq!((said(&pane.title).as_str(), pane.symbol.0.as_ref()), ("Exporting", "tray.and.arrow.up"));
    let rows: Vec<Vec<_>> = pane.groups.iter().map(|group| group.rows.iter().map(|row| (row.setting, said(&row.label), &row.control)).collect()).collect();
    let [scans, others] = &rows[..] else { panic!("{rows:?}") };
    assert_eq!(scans[..], [
        (SETTING_RESOLUTION.id(), "Resolution".to_owned(), &MacosSettingControl::Stepper),
        (SETTING_WITH_NOTES.id(), "Include field notes".to_owned(), &MacosSettingControl::Checkbox),
    ]);
    assert!(matches!(others[0], (SETTING_CONTENT, _, MacosSettingControl::RadioButtons { choices }) if choices.len() == 2), "{others:?}");
    assert!(matches!(others[1], (SETTING_FOLDER, _, MacosSettingControl::Folder { choose, .. }) if said(choose) == "Choose…"), "{others:?}");
    assert!(matches!(others[2], (SETTING_CAPTION, _, MacosSettingControl::TextField)));
    assert!(rows.iter().flatten().all(|(setting, _, _)| *setting != SETTING_TRUSTED_SOURCES), "one that no page shows is in none");

    // A window that nothing shows is none.
    let actions: Vec<_> = HERBARIUM_APP.actions.iter().filter(|action| action.effect != ActionEffect::Presents(Presentable::Settings)).copied().collect();
    let without = AppDefinition { actions: actions.leak(), ..HERBARIUM_APP };
    assert_eq!(resolve_macos(&without, &MacosIdiomRules::STANDARD, &[]).plan.settings, None);

    // More than so many choices are a menu, and a type without a control is told of.
    let mut rules = MacosIdiomRules::STANDARD;
    rules.settings.radio_buttons_up_to = 1;
    let of_choice = resolve_macos(&HERBARIUM_APP, &rules, &[]).plan.settings.unwrap().panes[0].groups[1].rows[0].control.clone();
    assert!(matches!(of_choice, MacosSettingControl::PopUpButton { .. }));
    rules.setting_rows.to_mut().retain(|row| row.kind != diogenes_idiom_macos::rules::MacosSettingKind::Flag);
    let resolution = resolve_macos(&HERBARIUM_APP, &rules, &[]);
    assert!(matches!(resolution.diagnostics[..], [IdiomDiagnostic::Unanswered { .. }]), "{:?}", resolution.diagnostics);
}

#[test]
fn a_window_that_leaves_out_a_setting_does_not_conform() {
    fn rows(plan: &mut MacosPlan, group: usize) -> &mut Vec<MacosSettingRowPlan> {
        settings(plan).panes.to_mut()[0].groups.to_mut()[group].rows.to_mut()
    }
    assert_eq!(failures_with(|_| ()), [""; 0]);
    assert_fails("MACOS", "has no window for them", |plan| plan.settings = None);
    assert_fails("MACOS", "no action shows it", |plan| plan.actions.to_mut().iter_mut().filter(|action| action.effect == MacosActionEffect::ShowSettingsWindow).for_each(|action| action.effect = MacosActionEffect::StoreOnly));
    assert_fails("MACOS", "`export-with-notes` is on a page and has 0 rows", |plan| drop(rows(plan, 0).remove(1)));
    assert_fails("MACOS", "`export-with-notes` is on a page and has 2 rows", |plan| {
        let again = rows(plan, 0)[1].clone();
        rows(plan, 1).push(again);
    });
    assert_fails("MACOS", "cannot be set to all that it can be", |plan| rows(plan, 0)[1].control = MacosSettingControl::TextField);
    assert_fails("MACOS", "cannot be set to all that it can be", |plan| {
        let MacosSettingControl::RadioButtons { choices } = &mut rows(plan, 1)[0].control else { panic!("a choice of two is radio buttons") };
        choices.to_mut().truncate(1);
    });
    assert_fails("MACOS", "`trusted-sources`, which is on no page", |plan| {
        let of_none = MacosSettingRowPlan { setting: SETTING_TRUSTED_SOURCES, ..rows(plan, 1)[2].clone() };
        rows(plan, 1).push(of_none);
    });
    assert_fails("MACOS", "say nothing", |plan| settings(plan).panes.to_mut()[0].title = PlanLabel::platform(""));
}

/// 0047 item 9.
#[test]
fn a_filter_ignores_case_and_says_so_if_it_finds_nothing() {
    let plan = plan();
    let MacosPartRealisation::ToolbarSearchField { ignoring_case, nothing_found, .. } = &part(&plan, PART_FILTER).realised_as else { panic!("{:?}", part(&plan, PART_FILTER)) };
    assert!(ignoring_case);
    assert_eq!(said(&nothing_found.heading), "No Results");

    let mut rules = MacosIdiomRules::STANDARD;
    rules.filter.ignoring_case = false;
    let exact = resolve_macos(&HERBARIUM_APP, &rules, &[]).plan;
    assert!(matches!(part(&exact, PART_FILTER).realised_as, MacosPartRealisation::ToolbarSearchField { ignoring_case: false, .. }), "it is the rule that says it");
}

/// 0061 section 7. What such a folder stands for, without what the search hides, and that its row says how much is shown, come together.
#[test]
fn a_folder_that_is_only_on_the_way_says_how_much_of_it_is_shown() {
    fn says(plan: &MacosPlan) -> Option<&MacosPartlyShownPlan> {
        match &part(plan, PART_FILTER).realised_as {
            MacosPartRealisation::ToolbarSearchField { partly_shown, .. } => partly_shown.as_ref(),
            other => panic!("{other:?}"),
        }
    }
    let plan = plan();
    let partly_shown = says(&plan).expect("the specimens are in folders");
    assert_eq!((partly_shown.stands_for, partly_shown.column), (MacosFolderOnTheWay::IsWhatIsShownOfIt, Some(COLUMN_SCAN_SIZE)));
    assert_eq!(diogenes_plan::render_message(&partly_shown.text, HERBARIUM_APP.messages), "{files} of {total} files");

    let with = |change: &dyn Fn(&mut CollectionDeclaration)| {
        let mut collections = HERBARIUM_APP.collections.to_vec();
        collections.iter_mut().for_each(change);
        resolve_macos(&AppDefinition { collections: collections.leak(), ..HERBARIUM_APP }, &MacosIdiomRules::STANDARD, &[]).plan
    };
    assert_eq!(says(&with(&|collection| collection.shape = diogenes_ui_hints::CollectionShape::Flat)), None, "nothing has anything in it");
    let without_sizes = with(&|collection| collection.columns = collection.columns.iter().filter(|column| column.value != CellValueType::ByteCount).cloned().collect::<Vec<_>>().leak());
    assert_eq!(says(&without_sizes).expect("there are folders").column, None, "it is said where no column says it");

    let spoilt = |spoil: fn(&mut MacosPartlyShownPlan)| {
        move |plan: &mut MacosPlan| {
            let parts = plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut());
            parts.filter_map(|part| if let MacosPartRealisation::ToolbarSearchField { partly_shown, .. } = &mut part.realised_as { partly_shown.as_mut() } else { None }).for_each(spoil);
        }
    };
    fn text(text: &'static str) -> diogenes_plan::PlanMessage { diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: false } }
    assert_fails("C21", "it has no `{total}`", spoilt(|says| says.text = text("{files} files")));
    assert_fails("C21", "it has no `{files}`", spoilt(|says| says.text = text("of {total} files")));
    assert_fails("MACOS", "which no list of the plan has", spoilt(|says| says.column = Some(ColumnId("toy.nowhere"))));
}

/// 0025 item 4.4: AppKit's own command, in the menu bar and at the end of the toolbar.
#[test]
fn an_inspector_can_be_shown_and_hidden() {
    let plan = plan();
    assert!(matches!(&part(&plan, PART_DETAILS).realised_as, MacosPartRealisation::Inspector { shown_at_first: false, several_selected: Some(several_selected) } if said(several_selected) == "{count} Items"));
    assert!(menu(&plan, "View").contains("Show Inspector"), "{}", menu(&plan, "View"));
    assert_eq!(toolbar(&plan).default_items.last(), Some(&MacosToolbarItemIdentifier::ToggleInspector));

    let is_it = |item: &MacosMenuItemPlan| matches!(&item.item, MacosMenuItem::Catalog(catalog) if catalog.item == MacosCatalogItem::ToggleInspector);
    assert_fails("MACOS", "no menu shows and hides it", |plan| plan.menu_bar.menus.to_mut().iter_mut().for_each(|menu| menu.items.to_mut().retain(|item| !is_it(item))));
    let failures = failures_with(|plan| plan.windows.to_mut()[0].parts.to_mut().retain(|part| part.part != PART_DETAILS));
    assert!(failures.iter().any(|failure| failure.contains("no window has one")) && failures.iter().any(|failure| failure.contains("which that window does not have")), "{failures:#?}");

    // Without facts beside the list there is neither.
    let scenes = HERBARIUM_APP.scenes.iter().map(|scene| match *scene {
        SceneDeclaration::Browser(browser) => SceneDeclaration::Browser(BrowserSceneDeclaration { detail: None, ..browser }),
        sheet => sheet,
    });
    let without = AppDefinition { scenes: scenes.collect::<Vec<_>>().leak(), ..HERBARIUM_APP };
    let plan = resolve_macos(&without, &MacosIdiomRules::STANDARD, &[]).plan;
    assert!(!format!("{plan:?}").contains("ToggleInspector"));
}

/// Several of them can be open, and what one does to bring one up is no name for it.
#[test]
fn the_info_window_says_what_it_is_about() {
    let plan = plan();
    let window = plan.windows.iter().find(|window| window.scene == SCENE_PROPERTIES).unwrap();
    assert!(matches!(&window.kind, MacosWindowKind::Auxiliary { title } if said(title) == "{document} Info"), "{:?}", window.kind);
}

/// 0047 item 3: the setting is in force, and only could not be saved.
#[test]
fn a_setting_that_was_not_saved_is_not_called_not_done() {
    assert_eq!(said(&plan().refusals.settings_not_saved), "Settings Not Saved");
    assert_fails("C16", "could not be saved", |plan| plan.refusals.settings_not_saved = plan.refusals.other.clone());
    assert_fails("C16", "tells and does not ask", |plan| plan.refusals.settings_not_saved = PlanLabel::platform("Save Settings?"));
}

/// 0033 sections 4 and 5.
#[test]
fn an_end_that_does_not_say_how_many_does_not_conform() {
    fn ended(plan: &mut MacosPlan) -> &mut MacosJobEndingWords {
        &mut plan.job_presentation.ended
    }
    // Each class, with one in place of several and the other way round.
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).left_out_many = ended(plan).left_out_one.clone());
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).left_incomplete_many = ended(plan).left_incomplete_one.clone());
    assert_fails("MACOS", "have another name", |plan| ended(plan).called_otherwise_one = ended(plan).called_otherwise_many.clone());
    assert_fails("MACOS", "were kept as chosen", |plan| ended(plan).kept_as_chosen_one = ended(plan).kept_as_chosen_many.clone());
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).in_place_many = ended(plan).in_place_some.clone());
    assert_fails("C21", "nobody knows how many they are says “{count} items", |plan| ended(plan).in_place_some = ended(plan).in_place_many.clone());
    assert_fails("MACOS", "told apart", |plan| ended(plan).in_place_perhaps = ended(plan).in_place_some.clone());
    let report = |plan: &mut MacosPlan, change: &dyn Fn(&mut MacosJobReportPlan)| change(&mut plan.job_presentation.report);
    assert_fails("C21", "it has no `{count}`", |plan| report(plan, &|report| report.not_named_many = report.not_named_one.clone()));
    assert_fails("C21", "it has no `{name}`", |plan| report(plan, &|report| report.now_called = report.not_named_one.clone()));
    assert_fails("C21", "it has no `{worked_on}`", |plan| report(plan, &|report| report.heading = PlanLabel::platform("Details")));
    assert_fails("MACOS", "say nothing", |plan| plan.job_presentation.row.close = PlanLabel::platform(""));
}

/// "Extracting 1 items" is what this is for.
#[test]
fn a_question_whether_to_go_ahead_with_one_thing_has_words_for_it() {
    let asks = |plan: &mut MacosPlan, change: &dyn Fn(&mut MacosGoAheadPlan)| change(&mut plan.job_questions.go_ahead);
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.informative_text_of_one = asks.alert.informative_text.clone().unwrap()));
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.so_far.informative_text_of_one = None));
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.lacks_files.informative_text_of_one = Some(asks.lacks_files.informative_text.clone())));
}

/// 0039 item 6.
#[test]
fn a_question_without_a_window_takes_nobodys_keyboard() {
    let own = plan().job_questions.without_window;
    assert_eq!((own.width, own.arrives, own.succession_ms), (400, MacosOwnWindowArrival::InFrontWithoutTheKeyboard, 1000));
    assert_fails("C12", "comes WithTheKeyboard", |plan| plan.job_questions.without_window.arrives = MacosOwnWindowArrival::WithTheKeyboard);
    assert_fails("C12", "0 wide", |plan| plan.job_questions.without_window.width = 0);
    assert_fails("C21", "what a job is called says “{activity}”: it has no `{worked_on}`", |plan| plan.job_presentation.one = PlanLabel::platform("{activity}"));
    assert_fails("C16", "comes InFrontWithoutTheKeyboard", |plan| plan.refusals.without_window.arrives = MacosOwnWindowArrival::InFrontWithoutTheKeyboard);
}

/// 0051 section 6. The herbarium holds no archive and extracts nothing, so whatever says so here is a rule that took one app's
/// words for the platform's. Its plans had such sentences for days, and nobody noticed.
#[test]
fn the_rules_say_nothing_that_only_an_archive_manager_could() {
    let words = platform_words(&plan());
    assert!(words.len() > 80, "this reads the whole plan, and found {} texts", words.len());
    assert!(words.iter().any(|text| text.contains("{destination}")), "the question whether to go ahead is among them");
    assert_eq!(said_only_of_archives(&words), Vec::<&String>::new());
    // It finds them, and does not take the name of an argument for one.
    let texts = ["Extract Without Enough Space?", "The ARCHIVE “{worked_on}”", "{activity} “{worked_on}”"].map(str::to_owned);
    assert_eq!(said_only_of_archives(&texts).len(), 2);
}

/// 0065 section 5: `--explain` prints what a rule states for the plan of any app, the herbarium's too.
#[test]
fn what_a_rule_states_is_about_any_document() {
    let stated = statements(&MacosIdiomRules::STANDARD);
    assert!(stated.len() > 80, "this reads the whole table, and found {} statements", stated.len());
    assert_eq!(said_only_of_archives(&stated), Vec::<&String>::new());
}

/// 0051 sections 1 to 3: the platform says what is the matter, the store which job it is, and the operation what going on is.
#[test]
fn whoever_is_asked_whether_to_go_ahead_reads_which_job_it_is_and_what_going_on_does() {
    let as_ruled = plan();
    let go_on: Vec<_> = as_ruled.jobs.iter().map(|job| (job.operation, job.go_on.as_ref().map(|label| (said(label), label.access_key)))).collect();
    let says = |words: &str, key| Some((words.to_owned(), key));
    assert_eq!(
        go_on,
        [
            (HerbariumOperation::Open.id(), None),
            (HerbariumOperation::AddSpecimens.id(), says("Add Anyway", None)),
            (HerbariumOperation::Export.id(), says("Export Anyway", None)),
            (HerbariumOperation::Discard.id(), None),
        ],
    );
    assert_eq!(said(&as_ruled.job_questions.go_ahead.about), "{activity} “{worked_on}”");

    let tells = |text: &'static str| diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: true };
    assert_fails("C12", "has to say `{go_on}`", |plan: &mut MacosPlan| plan.job_questions.go_ahead.alert.buttons.to_mut()[0].label = PlanLabel::platform("Extract Anyway"));
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.go_ahead.about = PlanLabel::platform("“{worked_on}”"));
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.go_ahead.about = PlanLabel::platform("{activity}"));
    assert_fails("C12", "into its own words", |plan| plan.job_questions.go_ahead.lacks_bytes.message_text = PlanLabel::platform("{activity} Without Enough Space?"));
    assert_fails("C12", "into its own words", |plan| plan.job_questions.go_ahead.lacks_files.informative_text = tells("{activity} makes {needed} files, and “{destination}” has room for {free}."));
    assert_fails("C12", "nothing says what the button for that is called", |plan| plan.jobs.to_mut()[1].go_on = None);
    assert_fails("C12", "never asks whether to go ahead", |plan| plan.jobs.to_mut()[0].go_on = Some(PlanLabel::platform("Open Anyway")));
}

// ---- columns by keys (0056) --------------------------------------------------------------

/// The submenus of the View menu that are called so.
fn column_menu<'a>(plan: &'a MacosPlan, title: &str) -> &'a MacosMenuPlan {
    let items = plan.menu_bar.menus.iter().flat_map(|menu| menu.items.iter());
    items.filter_map(|item| if let MacosMenuItem::Submenu(menu) = &item.item { Some(menu) } else { None }).find(|menu| said(&menu.title) == title).expect("there is such a submenu")
}

#[test]
fn a_list_is_sorted_and_its_columns_are_chosen_in_the_view_menu() {
    let plan = plan();
    assert_eq!(items(&plan, &column_menu(&plan, "Sort By").items), "Name, Scan Size, Collected, -, Ascending, Descending", "the kind is not sortable");
    assert_eq!(items(&plan, &column_menu(&plan, "Columns").items), "Scan Size, Collected, Kind, -, Reset Columns", "the name cannot be put away");
    let MacosPartRealisation::Table(table) = &part(&plan, PART_SPECIMENS).realised_as else { panic!("the list is a table") };
    let memory = table.column_memory.as_ref().expect("the list has several columns");
    assert_eq!((&*memory.remembered_as, memory.widths), (PART_SPECIMENS.0, diogenes_plan::PlannedWidthMemory::Kept));
    assert_eq!(table.sort_offer, diogenes_plan::PlannedSortOffer::ShownColumnsAndTheOneInForce);
}

/// 0056 section 5: each thing that would leave somebody without a pointer behind, and what notices.
#[test]
fn a_column_that_no_key_reaches_is_noticed() {
    fn without(items: &mut Vec<MacosMenuItemPlan>, gone: MacosCatalogItem) {
        items.retain(|item| !matches!(&item.item, MacosMenuItem::Catalog(catalog) if catalog.item == gone));
        for item in items {
            if let MacosMenuItem::Submenu(menu) = &mut item.item {
                without(menu.items.to_mut(), gone);
            }
        }
    }
    let cases = [
        ("C18", MacosCatalogItem::SortBy(SPECIMENS, COLUMN_SCAN_SIZE)),
        ("C18", MacosCatalogItem::SortDirection(SPECIMENS, SortDirection::Descending)),
        ("C18", MacosCatalogItem::ShowColumn(SPECIMENS, COLUMN_KIND)),
        ("C19", MacosCatalogItem::ResetColumns(SPECIMENS)),
    ];
    for (property, gone) in cases {
        let mut plan = plan();
        plan.menu_bar.menus.to_mut().iter_mut().for_each(|menu| without(menu.items.to_mut(), gone));
        let failed: Vec<_> = macos_conformance(&plan, &HERBARIUM_APP).into_iter().map(|failure| failure.property).collect();
        assert_eq!(failed, [property], "{gone:?}");
    }
}

#[test]
fn columns_that_are_kept_as_nothing_are_noticed() {
    let mut plan = plan();
    for part in plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut()) {
        if let MacosPartRealisation::Table(table) = &mut part.realised_as {
            table.column_memory.as_mut().expect("the list has several columns").remembered_as = "".into();
        }
    }
    let failed: Vec<_> = macos_conformance(&plan, &HERBARIUM_APP).into_iter().map(|failure| failure.property).collect();
    assert_eq!(failed, ["MACOS"]);
}

/// 0054 section 8: whether the part is about the selection is the definition's to say and the resolver's to read. No realiser asks.
#[test]
fn a_part_that_is_only_about_the_document_has_no_heading_for_several_things() {
    let headed = |describes| {
        let scenes = HERBARIUM_APP.scenes.iter().map(|scene| match *scene {
            SceneDeclaration::Browser(browser) => SceneDeclaration::Browser(BrowserSceneDeclaration { detail: browser.detail.map(|detail| DetailPart { describes, ..detail }), ..browser }),
            sheet => sheet,
        });
        let definition = AppDefinition { scenes: scenes.collect::<Vec<_>>().leak(), ..HERBARIUM_APP };
        let resolved = resolve_macos(&definition, &MacosIdiomRules::STANDARD, &[]).plan;
        let MacosPartRealisation::Inspector { several_selected, .. } = &resolved.windows.iter().flat_map(|window| window.parts.iter()).find(|part| part.part == PART_DETAILS).unwrap().realised_as else { panic!("no part with facts") };
        several_selected.is_some()
    };
    assert_eq!([DetailSubject::Document, DetailSubject::Selection, DetailSubject::SelectionElseDocument].map(headed), [false, true, true]);
}

/// What the realiser of GNOME and the documentation of three plans had in words before there was an order (0054): the same `if`s, over every
/// combination of what can be true of a job, those too that never are.
#[test]
fn a_jobs_line_tells_what_it_told_before_there_was_an_order() {
    let before = |holds: &dyn Fn(JobCircumstance) -> bool| {
        if holds(JobCircumstance::CleaningUp) {
            return Some(JobCircumstance::CleaningUp);
        }
        if holds(JobCircumstance::ToldToStop) {
            return Some(JobCircumstance::ToldToStop);
        }
        if holds(JobCircumstance::AsksSomething) {
            return Some(JobCircumstance::AsksSomething);
        }
        if holds(JobCircumstance::Queued) {
            return Some(JobCircumstance::Queued);
        }
        if holds(JobCircumstance::MakesFolders) {
            return Some(JobCircumstance::MakesFolders);
        }
        holds(JobCircumstance::HasAmounts).then_some(JobCircumstance::HasAmounts)
    };
    let plan = plan();
    for combination in 0..1_u32 << JobCircumstance::ALL.len() {
        let members: Vec<_> = JobCircumstance::ALL.iter().enumerate().filter(|(bit, _)| combination & 1 << bit != 0).map(|(_, member)| *member).collect();
        assert_eq!(plan.job_presentation.row.line.told(members.iter().copied().collect()), before(&|circumstance| members.contains(&circumstance)), "{members:?}");
    }
}

/// 0054 section 2, "The check".
#[test]
fn whatever_can_be_true_of_a_job_is_told_or_not_for_a_reason() {
    fn step(plan: &mut MacosPlan, of: JobCircumstance) -> &mut PlanJobLineStep {
        plan.job_presentation.row.line.steps.to_mut().iter_mut().find(|step| step.circumstance == of).unwrap()
    }
    for circumstance in JobCircumstance::ALL {
        let gone = format!("does not say what becomes of `{circumstance:?}`");
        assert_fails("C20", &gone, |plan| plan.job_presentation.row.line.steps.to_mut().retain(|step| step.circumstance != *circumstance));
        assert_fails("C20", &format!("does not say why `{circumstance:?}`"), |plan| step(plan, *circumstance).because = Because::Rule { rule: IdiomRuleId("macos.job.row"), cites: "" });
    }
    assert_fails("C20", "more than one step for `Stalled`", |plan| {
        let twice = *step(plan, JobCircumstance::Stalled);
        plan.job_presentation.row.line.steps.to_mut().push(twice);
    });
    assert_fails("C20", "stands behind what is passed over", |plan| plan.job_presentation.row.line.steps.to_mut().swap(5, 6));
    // Silence is no answer for what has words, nor words for what has none.
    assert_fails("C20", "has words for `CleaningUp`, and the line of a job never tells it", |plan| step(plan, JobCircumstance::CleaningUp).answer = PlanJobLineAnswer::Silent);
    assert_fails("C20", "tells `StandsStill`, and the plan has no words for it", |plan| step(plan, JobCircumstance::StandsStill).answer = PlanJobLineAnswer::Told);
    let without_words = failures_with(|plan| plan.job_presentation.row.cleaning_up = PlanLabel::platform(" "));
    assert!(without_words.iter().any(|failure| failure.contains("C20: the line of a job tells `CleaningUp`, and one of its texts is empty")), "{without_words:#?}");
}

/// The table of 0054 section 3, for this platform.
#[test]
fn a_list_without_rows_says_why_or_the_plan_says_why_not() {
    let plan = plan();
    let window = plan.windows.iter().find(|window| window.scene == SCENE_BROWSER).unwrap();
    let told = |case| window.page_without_rows(case).unwrap().told().map(|told| render_label(told.heading, HERBARIUM_APP.phrases));
    assert_eq!(told(EmptyListCase::DocumentIsEmpty), None);
    assert_eq!(told(EmptyListCase::FolderIsEmpty), None);
    assert_eq!(told(EmptyListCase::NothingFound).as_deref(), Some("No Results"));
    // Nobody waits for rows that never come.
    assert_eq!(told(EmptyListCase::NothingFoundInWhatWasRead), told(EmptyListCase::NothingFound));
    assert_eq!(told(EmptyListCase::NotAllWasRead), None);

    // A window without a list has nothing in place of its rows.
    let facts = plan.windows.iter().find(|window| window.scene == SCENE_PROPERTIES).unwrap();
    assert!(EmptyListCase::ALL.iter().all(|case| facts.page_without_rows(*case).is_none()));

    assert_fails("C20", "by `NotAllWasRead`, and the plan does not say why", |plan| {
        let nobody_knows = PlanTold::NotTold(Because::Authored { reason: "" });
        for part in plan.windows.to_mut()[0].parts.to_mut() {
            if let MacosPartRealisation::Table(view) = &mut part.realised_as {
                view.empty.not_all_was_read = nobody_knows.clone();
            }
        }
    });
}

/// 0071 section 4. The words are for a screen reader: `␣` and `⟨U+200B⟩` are for the eye.
#[test]
fn what_is_hidden_in_a_name_is_said_by_kind_and_number() {
    let MacosSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because } = plan().spelled_name;
    let words = [spoken, one_space, several_spaces, one_character, several_characters].map(|label| said(&label));
    assert_eq!(words, ["Spelled out: {parts}", "1 space", "{count} spaces", "character {number}", "{count} times character {number}"]);
    assert!(matches!(because, Because::Rule { rule: IdiomRuleId("macos.collection.spells-out-what-is-hidden"), .. }), "{because:?}");

    assert_fails("C21", "it has no `{parts}`", |plan| plan.spelled_name.spoken = PlanLabel::platform("Something is hidden in it"));
    assert_fails("C21", "it has no `{count}`", |plan| plan.spelled_name.several_spaces = PlanLabel::platform("spaces"));
    assert_fails("C21", "it has no `{number}`", |plan| plan.spelled_name.one_character = PlanLabel::platform("a character"));
    assert_fails("C21", "it has no `{number}`", |plan| plan.spelled_name.several_characters = PlanLabel::platform("{count} characters"));
    assert_fails("MACOS", "say nothing", |plan| plan.spelled_name.one_space = PlanLabel::platform(""));
}
