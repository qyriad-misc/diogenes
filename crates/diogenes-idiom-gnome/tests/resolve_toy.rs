//! The resolver, tried on the toy definition, which uses every kind of declaration
//! there is. What it makes of the archive manager is checked in under
//! `plans/gnome/`.

#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use std::borrow::Cow;

use diogenes_idiom_gnome::{
    GnomeAuthoredFragment, GnomeIdiomRules, GnomeOverride, GnomeOverrideChange, GnomeSurface, gnome_conformance, resolve_gnome,
};
use diogenes_plan::gnome::*;
use diogenes_plan::{Because, IdiomDiagnostic, IdiomRuleId, PlanLabel, render_label};
use diogenes_ui_model::*;
use toy::HERBARIUM_APP;
use toy::ids::*;

fn resolved(overrides: &[GnomeOverride]) -> diogenes_plan::IdiomResolution<GnomePlan> {
    resolve_gnome(&HERBARIUM_APP, &GnomeIdiomRules::STANDARD, overrides)
}

fn plan() -> GnomePlan {
    resolved(&[]).plan
}

fn change(subject: DeclaredRef, supersedes: &'static str, change: GnomeOverrideChange) -> GnomeOverride {
    GnomeOverride { subject, supersedes: IdiomRuleId(supersedes), change, reason: "a test", cites: "a test" }
}

/// Something done to a value by a test, and what it is called.
type Change<T> = (&'static str, fn(&mut T));

fn of_action(action: HerbariumAction) -> DeclaredRef {
    DeclaredRef::Action(action.id())
}

fn action(plan: &GnomePlan, id: HerbariumAction) -> &GnomeActionPlan {
    plan.actions.iter().find(|action| action.name.id == id.id()).expect("the action is in the plan")
}

fn said(label: &PlanLabel) -> String {
    render_label(label, HERBARIUM_APP.phrases)
}

/// What a menu says, section by section.
fn menu(plan: &GnomePlan, menu: &GnomeMenuPlan) -> Vec<Vec<String>> {
    let words = |command: GnomeCommand| match command {
        GnomeCommand::Action(name) => said(&plan.actions.iter().find(|action| action.name == name).unwrap().label),
        GnomeCommand::Catalog(wanted) => said(&plan.catalog_actions.iter().find(|action| action.action == wanted).unwrap().label),
    };
    menu.sections.iter().map(|section| section.items.iter().map(|item| words(item.command)).collect()).collect()
}

fn primary_menu(plan: &GnomePlan) -> Vec<Vec<String>> {
    menu(plan, plan.windows[0].primary_menu.as_ref().expect("the window has a primary menu"))
}

fn list(plan: &GnomePlan) -> &GnomeColumnViewPlan {
    match &plan.windows[0].parts[0].realised_as {
        GnomePartRealisation::ColumnView(view) => view,
        other => panic!("the collection is {other:?}"),
    }
}

fn header(items: &[GnomeHeaderItem]) -> Vec<String> {
    items.iter().map(|item| said(&item.tooltip)).collect()
}

#[test]
fn the_toy_has_an_answer_for_everything_and_a_conformant_plan() {
    let resolution = resolved(&[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(gnome_conformance(&resolution.plan, &HERBARIUM_APP), []);
}

#[test]
fn the_same_arguments_give_the_same_plan() {
    assert_eq!(plan(), plan());
}

#[test]
fn the_primary_menu_is_by_group_with_the_standard_items_last() {
    assert_eq!(
        primary_menu(&plan()),
        [
            vec!["Open…", "Open Recent"],
            vec!["Add Specimens…", "Unlock…", "Properties", "Search"],
            vec!["Show Details", "Side Pane"],
            vec!["Preferences", "Keyboard Shortcuts", "About Herbarium"],
        ],
    );
}

#[test]
fn the_context_menu_begins_with_opening_and_ends_with_destroying() {
    let plan = plan();
    let context_menu = list(&plan).context_menu.as_ref().expect("the list has a context menu");
    assert_eq!(menu(&plan, context_menu), [vec!["View"], vec!["Export To…", "Export Here", "Copy"], vec!["Delete…"]]);
}

#[test]
fn the_header_bar_holds_what_matters_and_can_be_recognised() {
    let plan = plan();
    let bar = &plan.windows[0].header_bar;
    // "Open Recent" matters if there is room, and has no icon that says so.
    assert_eq!(header(&bar.start), ["Open", "Add Specimens"]);
    assert_eq!(header(&bar.end), ["Main Menu", "Search", "Show Operations"]);
    // What one does to a document goes with it; what one does without stays.
    assert_eq!((bar.start[0].when_disabled, bar.start[1].when_disabled), (GnomeWhenDisabled::Insensitive, GnomeWhenDisabled::Hidden));
    assert_eq!(bar.end[1].shown_when, GnomePlanCondition::WindowAtLeast { sp: 550 });
}

#[test]
fn keys_that_mean_something_else_on_gnome_are_not_given_away() {
    let plan = plan();
    // The author had Shift+Ctrl+A in mind, which is "Deselect All".
    let add = action(&plan, HerbariumAction::AddSpecimens);
    assert_eq!(*add.accelerators, []);
    assert!(matches!(add.because, Because::Rule { rule: IdiomRuleId("gnome.action.shortcut-is-taken"), .. }));
}

#[test]
fn irreversible_destruction_is_asked_about() {
    let plan = plan();
    let GnomeBeforeConsequence::Ask(dialog) = &plan.consequences[0].before else { panic!("nobody is asked") };
    assert_eq!(said(&dialog.heading), "Delete Specimens?");
    assert_eq!(dialog.body.as_ref().map(|body| body.shows_final_full_stop), Some(false));
}

/// The shortcuts dialog is where a person learns of what is in no menu.
#[test]
fn closing_and_quitting_are_in_the_shortcuts_dialog_only() {
    let plan = plan();
    let general = &plan.shortcuts_dialog.sections[0];
    assert_eq!(said(&general.title), "General");
    for id in [HerbariumAction::Close, HerbariumAction::Quit] {
        assert!(general.items.contains(&GnomeCommand::Action(action(&plan, id).name)));
        assert_eq!(action(&plan, id).label.access_key, None, "a letter to press in a menu it is not in");
    }
    // The app declares a Close, so GNOME does not supply one.
    assert!(!plan.catalog_actions.iter().any(|action| action.action == GnomeCatalogAction::CloseWindow));
}

// ---- when something is not offered, or cannot be ------------------------------------

/// 0015 D5: the thing is gone, and so is every entry in a list that named it.
#[test]
fn what_is_not_offered_here_leaves_no_trace() {
    static ACTIONS: [ActionDeclaration; HERBARIUM_APP.actions.len()] = {
        let mut actions = [HERBARIUM_APP.actions[0]; HERBARIUM_APP.actions.len()];
        let mut index = 0;
        while index < actions.len() {
            actions[index] = HERBARIUM_APP.actions[index];
            if matches!(actions[index].naming, ActionNaming::Standard(diogenes_ui_hints::StandardActionRole::Delete)) {
                actions[index].offered_on = PlatformSet::ALL.without(Platform::Gnome);
            }
            index += 1;
        }
        actions
    };
    let definition = AppDefinition { actions: &ACTIONS, ..HERBARIUM_APP };
    assert_eq!(definition.problems().count(), 0);

    let resolution = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(gnome_conformance(&resolution.plan, &definition), []);
    assert!(!format!("{:?}", resolution.plan).contains(r#"ActionId("discard")"#));
}

#[test]
fn an_app_without_a_window_is_reported() {
    let definition = AppDefinition { scenes: &[], ..HERBARIUM_APP };
    let resolution = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]);
    assert!(resolution.diagnostics.contains(&IdiomDiagnostic::NoWindow));
    assert!(!gnome_conformance(&resolution.plan, &definition).is_empty());
}

/// Every table, robbed of its rows: a diagnostic for what it lacks, and no panic.
#[test]
fn a_missing_row_is_reported_and_not_made_up() {
    let emptied: [Change<GnomeIdiomRules>; 12] = [
        ("roles", |rules| rules.roles = Cow::Borrowed(&[])),
        ("icons", |rules| rules.icons = Cow::Borrowed(&[])),
        ("contexts", |rules| rules.contexts = Cow::Borrowed(&[])),
        ("header", |rules| rules.header = Cow::Borrowed(&[])),
        ("groups", |rules| rules.groups = Cow::Borrowed(&[])),
        ("housing", |rules| rules.housing = Cow::Borrowed(&[])),
        ("columns", |rules| rules.columns = Cow::Borrowed(&[])),
        ("column_widths", |rules| rules.column_widths = Cow::Borrowed(&[])),
        ("gathering", |rules| rules.gathering = Cow::Borrowed(&[])),
        ("consequences", |rules| rules.consequences = Cow::Borrowed(&[])),
        ("choices", |rules| rules.choices = Cow::Borrowed(&[])),
        ("everything a wish needs", |rules| {
            rules.roles = Cow::Borrowed(&[]);
            rules.icons = Cow::Borrowed(&[]);
        }),
    ];
    for (table, empty) in emptied {
        let mut rules = GnomeIdiomRules::STANDARD;
        empty(&mut rules);
        let diagnostics = resolve_gnome(&HERBARIUM_APP, &rules, &[]).diagnostics;
        assert!(diagnostics.iter().any(|diagnostic| matches!(diagnostic, IdiomDiagnostic::Unanswered { .. })), "without {table}: {diagnostics:?}");
    }
}

/// 0001 D3.1: "a caller who knows better can pass altered tables".
#[test]
fn an_altered_table_is_followed() {
    let mut rules = GnomeIdiomRules::STANDARD;
    rules.selection.idiom = GnomeSelectionIdiom::SelectionMode;
    let plan = resolve_gnome(&HERBARIUM_APP, &rules, &[]).plan;
    assert_eq!(list(&plan).selection, GnomeSelectionIdiom::SelectionMode);
}

// ---- overrides -------------------------------------------------------------------------

/// The reason of an override is on what it changed, and nothing else has changed.
#[test]
fn an_override_moves_what_a_rule_placed() {
    let place = GnomeOverrideChange::Place { on: GnomeSurface::HeaderBarEnd, before: None, shown_when: GnomePlanCondition::Always };
    let resolution = resolved(&[change(of_action(HerbariumAction::AddSpecimens), "gnome.header.primary-at-start", place)]);
    assert_eq!(resolution.diagnostics, []);

    let bar = &resolution.plan.windows[0].header_bar;
    assert_eq!(header(&bar.start), ["Open"]);
    assert_eq!(header(&bar.end), ["Main Menu", "Search", "Show Operations", "Add Specimens"]);
    assert!(matches!(bar.end[3].because, Because::Override { supersedes: IdiomRuleId("gnome.header.primary-at-start"), .. }));
    assert_eq!(primary_menu(&resolution.plan), primary_menu(&plan()));
    assert_eq!(gnome_conformance(&resolution.plan, &HERBARIUM_APP), []);
}

#[test]
fn an_override_brings_back_what_a_rule_left_out() {
    let place = GnomeOverrideChange::Place { on: GnomeSurface::PrimaryMenu, before: None, shown_when: GnomePlanCondition::Always };
    let resolution = resolved(&[change(of_action(HerbariumAction::Quit), "gnome.menu.no-close-or-quit", place)]);
    assert_eq!(resolution.diagnostics, []);
    let menu = primary_menu(&resolution.plan);
    assert_eq!(menu[2], ["Show Details", "Side Pane", "Quit"], "at the end of the app's own items");
    assert_eq!(gnome_conformance(&resolution.plan, &HERBARIUM_APP), []);
}

#[test]
fn an_override_reorders() {
    let place = GnomeOverrideChange::Place {
        on: GnomeSurface::PrimaryMenu,
        before: Some(HerbariumAction::AddSpecimens.id()),
        shown_when: GnomePlanCondition::Always,
    };
    let resolution = resolved(&[change(of_action(HerbariumAction::Find), "gnome.menu.by-group", place)]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(primary_menu(&resolution.plan)[1], ["Search", "Add Specimens…", "Unlock…", "Properties"]);
}

#[test]
fn overridden_words_and_keys_are_so_everywhere() {
    let resolution = resolved(&[
        change(of_action(HerbariumAction::Open), "gnome.action.role-open", GnomeOverrideChange::Relabel(PlanLabel::platform("Browse").with_ellipsis())),
        change(
            of_action(HerbariumAction::ShowDetails),
            "gnome.action.named",
            GnomeOverrideChange::Accelerators(Cow::Owned(vec![GnomeAccelerator(Cow::Borrowed("<Control>e"))])),
        ),
    ]);
    assert_eq!(resolution.diagnostics, []);
    let plan = &resolution.plan;
    assert_eq!(primary_menu(plan)[0][0], "Browse…");
    assert_eq!(said(&plan.windows[0].header_bar.start[0].tooltip), "Browse");
    let show_details = GnomeCommand::Action(action(plan, HerbariumAction::ShowDetails).name);
    assert!(plan.shortcuts_dialog.sections.iter().any(|section| section.items.contains(&show_details)));
}

/// 0002 "Consequences": selection mode is available by override.
#[test]
fn selection_mode_is_one_override_away() {
    let resolution = resolved(&[change(
        DeclaredRef::Part(PART_SPECIMENS),
        "gnome.collection.extended-selection",
        GnomeOverrideChange::Selection(GnomeSelectionIdiom::SelectionMode),
    )]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(list(&resolution.plan).selection, GnomeSelectionIdiom::SelectionMode);
}

#[test]
fn a_hand_written_part_says_so() {
    let nothing = GnomeOverrideChange::Authored(GnomeAuthoredFragment::Part(GnomePartRealisation::NotRealisedHere));
    let resolution = resolved(&[change(DeclaredRef::Part(PART_FILTER), "gnome.part.filter", nothing)]);
    assert_eq!(resolution.diagnostics, []);
    let part = resolution.plan.windows[0].parts.iter().find(|part| part.part == PART_FILTER).unwrap();
    assert_eq!((&part.realised_as, part.because), (&GnomePartRealisation::NotRealisedHere, Because::Authored { reason: "a test" }));
}

/// 0001 D5.2: overrides cannot rot silently.
#[test]
fn an_override_that_does_nothing_is_reported() {
    let subject = of_action(HerbariumAction::Open);
    let supersedes = IdiomRuleId("gnome.header.if-room");
    let elsewhere = change(subject, supersedes.0, GnomeOverrideChange::WithholdFrom(GnomeSurface::HeaderBarStart));
    assert_eq!(resolved(&[elsewhere]).diagnostics, [IdiomDiagnostic::OverrideDidNotApply { subject, supersedes }]);

    let supersedes = IdiomRuleId("gnome.action.role-open");
    let same_keys = GnomeOverrideChange::Accelerators(Cow::Owned(vec![GnomeAccelerator(Cow::Borrowed("<Control>o"))]));
    assert_eq!(resolved(&[change(subject, supersedes.0, same_keys)]).diagnostics, [IdiomDiagnostic::RedundantOverride { subject, supersedes }]);

    // In the place where it is: also redundant, although it was taken out and put back.
    let supersedes = IdiomRuleId("gnome.header.primary-at-start");
    let same_place = GnomeOverrideChange::Place {
        on: GnomeSurface::HeaderBarStart,
        before: Some(HerbariumAction::AddSpecimens.id()),
        shown_when: GnomePlanCondition::Always,
    };
    assert_eq!(resolved(&[change(subject, supersedes.0, same_place)]).diagnostics, [IdiomDiagnostic::RedundantOverride { subject, supersedes }]);
}

#[test]
fn an_override_that_names_unwritten_words_is_reported() {
    let key = PhraseKey("nobody-wrote-this");
    let relabel = GnomeOverrideChange::Relabel(PlanLabel::phrase(key, diogenes_plan::PlanCasing::Title));
    let resolution = resolved(&[change(of_action(HerbariumAction::Open), "gnome.action.role-open", relabel)]);
    assert_eq!(resolution.diagnostics, [IdiomDiagnostic::UndeclaredPhrase { key }]);
}

// ---- that the conformance check can fail -------------------------------------------------

fn failed_properties(plan: &GnomePlan) -> Vec<&'static str> {
    let mut failed: Vec<&str> = gnome_conformance(plan, &HERBARIUM_APP).into_iter().map(|failure| failure.property).collect();
    failed.dedup();
    failed
}

/// One thing wrong at a time, and the property that notices.
#[test]
fn each_property_notices_its_own_violation() {
    let spoil: [Change<GnomePlan>; 10] = [
        ("C1", |plan| plan.windows.to_mut()[0].scene = SceneId("elsewhere")),
        ("C2", |plan| plan.windows.to_mut()[0].primary_menu = None),
        ("C3", |plan| plan.windows.to_mut()[0].primary_menu.as_mut().unwrap().sections.to_mut().clear()),
        ("C4", |plan| {
            let GnomeBeforeConsequence::Ask(dialog) = &mut plan.consequences.to_mut()[0].before else { return };
            dialog.responses.to_mut()[0].is_default = false;
            dialog.responses.to_mut()[1].is_default = true;
        }),
        ("C7", |plan| plan.gathering = Cow::Borrowed(&[])),
        ("C8", |plan| plan.consequences = Cow::Borrowed(&[])),
        ("C9", |plan| plan.automation.methods = Cow::Borrowed(&[])),
        ("C10", |plan| plan.windows.to_mut()[0].parts.to_mut().truncate(1)),
        ("C11", |plan| plan.jobs.to_mut()[0].without_window = Cow::Borrowed(&[])),
        ("C12", |plan| plan.questions = Cow::Borrowed(&[])),
    ];
    for (property, spoil) in spoil {
        let mut plan = plan();
        spoil(&mut plan);
        assert!(failed_properties(&plan).contains(&property), "{property} did not notice: {:?}", failed_properties(&plan));
    }

    let mut twice = plan();
    twice.actions.to_mut()[1].accelerators = twice.actions[0].accelerators.clone();
    assert!(failed_properties(&twice).contains(&"GNOME"));

    // C6 is the definition's to break.
    let definition = AppDefinition { app_actions: &[], ..HERBARIUM_APP };
    let plan = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan;
    assert!(gnome_conformance(&plan, &definition).iter().any(|failure| failure.property == "C6"));
}

/// 0021 item 2.
#[test]
fn whether_documents_may_share_a_window_decides_how_they_are_housed() {
    let apart = [DocumentKindDeclaration { window_sharing: DocumentWindowSharing::KeepApart, ..HERBARIUM_APP.documents[0] }];
    let apart = Box::leak(Box::new(apart));
    let kept_apart = AppDefinition { documents: apart, ..HERBARIUM_APP };
    let housed = |definition: &AppDefinition| {
        let plan = resolve_gnome(definition, &GnomeIdiomRules::STANDARD, &[]).plan;
        plan.windows[0].housing.clone().expect("the first scene is a browser's")
    };
    let shared = housed(&HERBARIUM_APP);
    assert_eq!(shared.housing, GnomeHousing::OneDocument);
    assert!(matches!(shared.because, Because::Rule { rule: IdiomRuleId("gnome.window.one-document"), .. }), "{}", shared.because);
    assert_eq!(housed(&kept_apart).housing, GnomeHousing::OneDocument);
}

#[test]
fn a_window_of_documents_that_does_not_say_how_it_houses_them_does_not_conform() {
    let good = plan();
    let housing = good.windows[0].housing.clone();
    for (scene, housing) in [(0, None), (1, housing)] {
        let mut plan = good.clone();
        assert!(plan.windows[scene].housing != housing);
        plan.windows.to_mut()[scene].housing = housing;
        let failures = gnome_conformance(&plan, &HERBARIUM_APP);
        assert!(matches!(&failures[..], [failure] if failure.property == "C13"), "{failures:?}");
    }
}

/// 0025 item 1, C14: what is listed for the app goes into `app.`, which the shell and the
/// bus reach without a window.
#[test]
fn an_action_that_waits_for_a_document_is_no_action_of_the_apps() {
    // `InADocument`, and `When` something of a document's.
    for action in [HerbariumAction::AddSpecimens, HerbariumAction::Unlock] {
        let mut app_actions = HERBARIUM_APP.app_actions.to_vec();
        app_actions.push(ActionRelevance { action: action.id(), prominence: diogenes_ui_hints::ActionProminence::Reachable });
        let definition = AppDefinition { app_actions: app_actions.leak(), ..HERBARIUM_APP };
        let failures = gnome_conformance(&resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan, &definition);
        assert!(failures.iter().any(|failure| failure.property == "C14" && failure.problem.contains(action.id().0)), "{failures:?}");
    }
    assert_eq!(gnome_conformance(&plan(), &HERBARIUM_APP), []);
}

/// 0024 item 3: placed there, and nowhere else.
#[test]
fn what_is_only_a_way_past_is_on_its_page_alone() {
    let definition = toy::with_a_way_past();
    let resolution = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]);
    assert_eq!((definition.problems().count(), resolution.diagnostics), (0, vec![]));
    let plan = resolution.plan;
    assert_eq!(gnome_conformance(&plan, &definition), []);

    let commands = |plan: &GnomePlan| format!("{:?} {:?} {:?}", plan.windows[0].primary_menu, plan.windows[0].header_bar, plan.shortcuts_dialog);
    assert!(!commands(&plan).contains(OPEN_ANYWAY.0));
    let page = plan.windows[0].parts.iter().find_map(|part| match &part.realised_as {
        GnomePartRealisation::Unreadable(page) => Some(page),
        _ => None,
    });
    let (way_out, way_past) = (page.unwrap().button.as_ref().unwrap(), page.unwrap().way_past.as_ref().unwrap());
    assert_eq!((way_past.action.id, way_past.action.group), (OPEN_ANYWAY, GnomeActionGroup::Win));
    assert_eq!((way_out.suggested, way_past.suggested), (true, false));

    // Without its button there would be no way to it.
    let mut without = plan.clone();
    for part in without.windows.to_mut()[0].parts.to_mut() {
        if let GnomePartRealisation::Unreadable(page) = &mut part.realised_as {
            page.way_past = None;
        }
    }
    assert!(gnome_conformance(&without, &definition).iter().any(|failure| failure.property == "C2"));
}
