//! The resolver, tried on the toy definition, which uses every kind of declaration
//! there is. What it makes of the archive manager is checked in under
//! `plans/gnome/`.

#[path = "../../diogenes-plan/tests/platform_words/mod.rs"]
mod platform_words;
#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use std::borrow::Cow;

use diogenes_idiom_gnome::{
    GnomeAuthoredFragment, GnomeConformanceFailure, GnomeIdiomRules, GnomeOverride, GnomeOverrideChange, GnomeSurface, gnome_conformance, resolve_gnome,
};
use diogenes_plan::gnome::*;
use diogenes_plan::{Because, IdiomDiagnostic, IdiomRuleId, PlanJobLineAnswer, PlanJobLineStep, PlanTold, PlanLabel, PlanMessage, PlanMessageText, render_label, render_message};
use diogenes_ui_hints::DetailSubject;
use diogenes_ui_model::*;
use platform_words::{platform_words, said_only_of_archives, statements};
use toy::HERBARIUM_APP;
use toy::ids::*;

fn resolved(overrides: &[GnomeOverride]) -> diogenes_plan::IdiomResolution<GnomePlan> {
    resolve_gnome(&HERBARIUM_APP, &GnomeIdiomRules::STANDARD, overrides)
}

fn plan() -> GnomePlan {
    resolved(&[]).plan
}

/// All that is wrong with a plan but for one thing: the toy uses every kind of declaration there is, and so has two commands more than
/// a primary menu may hold. `a_primary_menu_with_a_thirteenth_item_is_too_long` is about that.
fn conformance(plan: &GnomePlan, definition: &AppDefinition) -> Vec<GnomeConformanceFailure> {
    gnome_conformance(plan, definition).into_iter().filter(|failure| !failure.problem.contains(TOO_LONG)).collect()
}

const TOO_LONG: &str = "items, and twelve are allowed";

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
    let entry = |entry: &GnomeMenuEntry| match entry {
        GnomeMenuEntry::Item(item) => words(item.command),
        GnomeMenuEntry::Submenu(submenu) => {
            let sections = submenu.sections.iter().map(|section| section.items.iter().map(|item| words(item.command)).collect::<Vec<_>>().join(", "));
            format!("{}: {}", said(&submenu.label), sections.collect::<Vec<_>>().join(" | "))
        }
    };
    menu.sections.iter().map(|section| section.items.iter().map(entry).collect()).collect()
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
    assert_eq!(conformance(&resolution.plan, &HERBARIUM_APP), []);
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
            vec!["New Window", "Open…", "Open Recent"],
            vec!["Add Specimens…", "Unlock…", "Properties", "Search"],
            vec!["Sort: Name, Scan Size, Collected | Ascending, Descending", "Visible Columns…"],
            vec!["Show Details", "Side Pane"],
            vec!["Preferences", "Keyboard Shortcuts", "About Herbarium"],
        ],
    );
}

#[test]
fn the_context_menu_begins_with_opening_and_ends_with_destroying() {
    let plan = plan();
    let context_menu = list(&plan).context_menu.as_ref().expect("the list has a context menu");
    assert_eq!(menu(&plan, context_menu), [vec!["View", "Open Item Location"], vec!["Export To…", "Export Here", "Copy"], vec!["Delete…"]]);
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
        assert!(general.commands().any(|command| command == GnomeCommand::Action(action(&plan, id).name)));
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
    assert_eq!(conformance(&resolution.plan, &definition), []);
    assert!(!format!("{:?}", resolution.plan).contains(r#"ActionId("discard")"#));
}

#[test]
fn an_app_without_a_window_is_reported() {
    let definition = AppDefinition { scenes: &[], ..HERBARIUM_APP };
    let resolution = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]);
    assert!(resolution.diagnostics.contains(&IdiomDiagnostic::NoWindow));
    assert!(!conformance(&resolution.plan, &definition).is_empty());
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
    assert_eq!(conformance(&resolution.plan, &HERBARIUM_APP), []);
}

#[test]
fn an_override_brings_back_what_a_rule_left_out() {
    let place = GnomeOverrideChange::Place { on: GnomeSurface::PrimaryMenu, before: None, shown_when: GnomePlanCondition::Always };
    let resolution = resolved(&[change(of_action(HerbariumAction::Quit), "gnome.menu.no-close-or-quit", place)]);
    assert_eq!(resolution.diagnostics, []);
    let menu = primary_menu(&resolution.plan);
    assert_eq!(menu[3], ["Show Details", "Side Pane", "Quit"], "at the end of the app's own items");
    assert_eq!(conformance(&resolution.plan, &HERBARIUM_APP), []);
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
    assert_eq!(primary_menu(plan)[0][1], "Browse…");
    assert_eq!(said(&plan.windows[0].header_bar.start[0].tooltip), "Browse");
    let show_details = GnomeCommand::Action(action(plan, HerbariumAction::ShowDetails).name);
    assert!(plan.shortcuts_dialog.sections.iter().any(|section| section.commands().any(|command| command == show_details)));
    assert_eq!(said(&plan.shortcuts_dialog.sections[0].items[0].title), "Browse", "and without its “…” where it cannot be chosen");
}

/// What a list does by itself has keys and no command, and is nowhere else to be found.
#[test]
fn the_shortcuts_dialog_tells_of_the_keys_of_a_list() {
    let of_the_list = |plan: &GnomePlan| -> Vec<(String, String)> {
        let items = plan.shortcuts_dialog.sections.iter().flat_map(|section| section.items.iter());
        items.filter_map(|item| if let GnomeShortcutKeys::OfTheList { accelerators, .. } = &item.keys { Some((said(&item.title), accelerators[0].0.to_string())) } else { None }).collect()
    };
    let expected = |also: &[(&str, &str)]| also.iter().map(|(title, keys)| ((*title).to_owned(), (*keys).to_owned())).collect::<Vec<_>>();
    let opening = said(&PlanLabel { ellipsis: false, ..plan().actions.iter().find(|action| action.name.id == list(&plan()).activation).unwrap().label.clone() });
    assert_eq!(of_the_list(&plan()), expected(&[(&opening, "Return"), ("Select All", "<Control>a"), ("Open Context Menu", "<Shift>F10")]));
    assert!(plan().shortcuts_dialog.sections.iter().flat_map(|section| section.items.iter()).all(|item| !item.title.ellipsis));

    let mut rules = GnomeIdiomRules::STANDARD;
    rules.list_keys = Cow::Borrowed(&[]);
    assert_eq!(of_the_list(&resolve_gnome(&HERBARIUM_APP, &rules, &[]).plan), []);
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
    let mut failed: Vec<&str> = conformance(plan, &HERBARIUM_APP).into_iter().map(|failure| failure.property).collect();
    failed.dedup();
    failed
}

/// One thing wrong at a time, and the property that notices.
#[test]
fn each_property_notices_its_own_violation() {
    let spoil: [Change<GnomePlan>; 18] = [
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
        ("C12", |plan| plan.job_presentation.row.queued.at_once = PlanLabel::platform("")),
        ("C12", |plan| plan.job_presentation.row.queued.same_device = PlanLabel::platform("")),
        ("C12", |plan| plan.job_presentation.row.queued.unfinished = PlanLabel::platform("")),
        ("C12", |plan| drop(plan.job_questions.name_taken.dialog.responses.to_mut().remove(1))),
        ("C12", |plan| plan.job_questions.password.dialog.responses.to_mut()[1].is_close = true),
        ("C15", |plan| {
            for job in plan.jobs.to_mut() {
                job.without_window = Cow::Borrowed(&[GnomeJobSurface::Notification]);
            }
        }),
        ("C15", |plan| {
            let quit = plan.actions.to_mut().iter_mut().find(|action| action.effect == GnomeActionEffect::CloseEveryWindow).unwrap();
            quit.effect = GnomeActionEffect::QuitApplication;
        }),
        ("GNOME", |plan| plan.catalog_actions.to_mut().retain(|action| action.action != GnomeCatalogAction::ShowOperations)),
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
    assert!(conformance(&plan, &definition).iter().any(|failure| failure.property == "C6"));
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
        let failures = conformance(&plan, &HERBARIUM_APP);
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
        let failures = conformance(&resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan, &definition);
        assert!(failures.iter().any(|failure| failure.property == "C14" && failure.problem.contains(action.id().0)), "{failures:?}");
    }
    assert_eq!(conformance(&plan(), &HERBARIUM_APP), []);
}

/// 0024 item 3: placed there, and nowhere else.
#[test]
fn what_is_only_a_way_past_is_on_its_page_alone() {
    let definition = toy::with_a_way_past();
    let resolution = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]);
    assert_eq!((definition.problems().count(), resolution.diagnostics), (0, vec![]));
    let plan = resolution.plan;
    assert_eq!(conformance(&plan, &definition), []);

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
    assert!(conformance(&without, &definition).iter().any(|failure| failure.property == "C2"));
}

// ---- jobs, and what is there when no window is -------------------------------------------

/// 0027 item 5: it is what Files does, and it is no `g_application_quit`.
#[test]
fn quit_closes_every_window_and_asks_nothing() {
    let plan = plan();
    let quit = action(&plan, HerbariumAction::Quit);
    assert_eq!(quit.effect, GnomeActionEffect::CloseEveryWindow);
    assert!(matches!(quit.because, Because::Rule { rule: IdiomRuleId("gnome.action.quit-closes-every-window"), .. }), "{}", quit.because);
    assert_eq!(plan.quit_with_jobs, None);
}

/// A caller whose Quit ends the process says so in one row, and then has to say what it asks.
#[test]
fn a_quit_that_ends_the_process_needs_its_question() {
    let mut rules = GnomeIdiomRules::STANDARD;
    let quit = rules.roles.to_mut().iter_mut().find(|row| row.effect == Some(GnomeActionEffect::CloseEveryWindow)).unwrap();
    quit.effect = Some(GnomeActionEffect::QuitApplication);
    let failures = |rules: &GnomeIdiomRules| conformance(&resolve_gnome(&HERBARIUM_APP, rules, &[]).plan, &HERBARIUM_APP);
    assert!(matches!(&failures(&rules)[..], [failure] if failure.property == "C15"), "{:?}", failures(&rules));

    let button = |answer, words, is_default| GnomeAlertResponse {
        answer,
        label: PlanLabel::platform(words),
        appearance: GnomeResponseAppearance::Default,
        is_default,
        is_close: is_default,
    };
    let rule = diogenes_idiom_gnome::rules::GnomeRule::new("gnome.quit.test", "It asks.", "a test");
    rules.quit_with_jobs = Some(diogenes_idiom_gnome::rules::GnomeNodeRule {
        node: GnomeQuitQuestionPlan {
            dialog: GnomeAlertDialogPlan {
                heading: PlanLabel::platform("Stop and Quit?"),
                body: None,
                responses: vec![button(GnomeAlertAnswer::Dismiss, "Cancel", true), button(GnomeAlertAnswer::Proceed, "Stop and Quit", false)].into(),
            },
            because: rule.because(),
        },
        rule,
    });
    assert_eq!(failures(&rules), []);
}

#[test]
fn a_job_without_a_window_shows_in_a_notification_or_else_in_a_window() {
    for job in plan().jobs.iter() {
        assert_eq!(*job.with_window, [GnomeJobSurface::JobsPopover]);
        assert_eq!(
            *job.without_window,
            [GnomeJobSurface::Notification, GnomeJobSurface::JobsWindow { shown: GnomeJobsWindowShown::WhileNotificationsDoNotPersist }]
        );
    }
}

/// Where a notification leads has to be an action of the application's, and is in no menu.
#[test]
fn a_notification_of_jobs_leads_to_them_if_any_job_can_be_left_alone() {
    let shows = |definition: &AppDefinition| {
        let plan = resolve_gnome(definition, &GnomeIdiomRules::STANDARD, &[]).plan;
        plan.catalog_actions.iter().any(|action| (action.action, action.group) == (GnomeCatalogAction::ShowOperations, GnomeActionGroup::App))
    };
    assert!(shows(&HERBARIUM_APP));
    let command = GnomeCommand::Catalog(GnomeCatalogAction::ShowOperations);
    assert!(!format!("{:?}", plan().windows).contains(&format!("{command:?}")));

    let mut operations = HERBARIUM_APP.operations.to_vec();
    for operation in &mut operations {
        if let OperationRuns::AsJob { serves, .. } = &mut operation.runs {
            *serves = OperationJobServes::TheDocument;
        }
    }
    let definition = AppDefinition { operations: operations.leak(), ..HERBARIUM_APP };
    assert!(!shows(&definition), "nothing outlives a window, and so nothing leads back to one");
    assert_eq!(conformance(&resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan, &definition), []);
}

/// 0021 item 5: Ctrl+N is New's where the app has one.
#[test]
fn a_new_window_has_ctrl_n_only_if_nothing_new_is_made_with_it() {
    let keys = |definition: &AppDefinition| {
        let plan = resolve_gnome(definition, &GnomeIdiomRules::STANDARD, &[]).plan;
        assert_eq!(conformance(&plan, definition), []);
        let window = plan.catalog_actions.iter().find(|action| action.action == GnomeCatalogAction::NewWindow).unwrap();
        window.accelerators.iter().map(|keys| keys.0.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(keys(&HERBARIUM_APP), ["<Control>n"]);

    let mut actions = HERBARIUM_APP.actions.to_vec();
    let open = actions.iter_mut().find(|action| action.id == HerbariumAction::Open.id()).unwrap();
    open.naming = ActionNaming::Standard(diogenes_ui_hints::StandardActionRole::New);
    assert_eq!(keys(&AppDefinition { actions: actions.leak(), ..HERBARIUM_APP }), [""; 0]);
}

/// An app that opens nothing by itself still has windows.
#[test]
fn a_new_window_heads_the_menu_without_a_group_about_opening() {
    let mut groups = HERBARIUM_APP.groups.to_vec();
    for group in &mut groups {
        if group.about == diogenes_ui_hints::ActionGroupAbout::DocumentLifecycle {
            group.about = diogenes_ui_hints::ActionGroupAbout::Navigation;
        }
    }
    let definition = AppDefinition { groups: groups.leak(), ..HERBARIUM_APP };
    let plan = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan;
    assert_eq!(primary_menu(&plan)[..2], [vec!["New Window"], vec!["Open…", "Open Recent"]]);
}

/// Opening an item is something one does to it, whether or not the definition says so twice.
#[test]
fn the_context_menu_begins_with_opening_even_if_only_a_double_click_names_it() {
    let scenes = Box::leak(HERBARIUM_APP.scenes.to_vec().into_boxed_slice());
    let SceneDeclaration::Browser(browser) = &mut scenes[0] else { panic!("the first scene is a browser") };
    let (opens, listed) = (browser.collection.activation, browser.collection.selection_actions);
    assert!(listed.iter().any(|relevance| relevance.action == opens));
    browser.collection.selection_actions = listed.iter().copied().filter(|relevance| relevance.action != opens).collect::<Vec<_>>().leak();

    let without = resolve_gnome(&AppDefinition { scenes, ..HERBARIUM_APP }, &GnomeIdiomRules::STANDARD, &[]).plan;
    assert_eq!(list(&without).context_menu, list(&plan()).context_menu);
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
    let plan = resolve_gnome(&with_another_verb(), &GnomeIdiomRules::STANDARD, &[]).plan;
    let gathering = plan.gathering.iter().find(|gathering| gathering.action == HerbariumAction::Unlock.id()).unwrap();
    let [GnomeGatheringStep::Form(GnomeFormDialogPlan { heading, accept_label, .. })] = &*gathering.steps else { panic!("{:?}", gathering.steps) };
    assert_eq!((said(heading), said(accept_label)), ("Unlock".to_owned(), "Add".to_owned()));
}

/// The button says what happens, as the guidelines want it, and not that a folder is chosen.
#[test]
fn a_folder_is_asked_for_by_what_is_then_done_there() {
    let plan = plan();
    let gathering = plan.gathering.iter().find(|gathering| gathering.action == HerbariumAction::ExportTo.id()).unwrap();
    let [GnomeGatheringStep::FileDialog(dialog)] = &*gathering.steps else { panic!("{:?}", gathering.steps) };
    assert_eq!((dialog.mode, said(&dialog.title), said(&dialog.accept_label)), (GnomeFileDialogMode::SelectFolder, "Export To".to_owned(), "Export".to_owned()));
}

/// The guidelines give an alert dialog one to three buttons, and Return must not replace a file. Escape
/// is 0028's table.
#[test]
fn a_running_job_asks_with_few_buttons_and_nothing_red_by_default() {
    let GnomeJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead, window_asked_to_close } = plan().job_questions;
    for (dialog, left, closing) in [
        (&name_taken.dialog, name_taken.left, Some((GnomeJobAnswer::StopJob, "Cancel"))),
        (&name_taken_by_a_folder.dialog, name_taken.left, Some((GnomeJobAnswer::StopJob, "Cancel"))),
        (&password.dialog, password.left, Some((GnomeJobAnswer::KeepLocked, "Keep Locked"))),
        (&entry_failed.dialog, entry_failed.left, None),
        (&go_ahead.dialog, go_ahead.left, Some((GnomeJobAnswer::StopJob, "Cancel"))),
    ] {
        assert!((1..=3).contains(&dialog.responses.len()));
        let pressed: Vec<_> = dialog.responses.iter().filter(|response| response.is_close).map(|response| (response.answer, said(&response.label))).collect();
        assert_eq!(pressed, closing.map(|(answer, says)| (GnomeAlertAnswer::AnswerJob(answer), says.to_owned())).into_iter().collect::<Vec<_>>());
        assert_eq!(left == GnomeJobQuestionLeft::SetsAside, closing.is_none());
    }
    // 0049: no answer, and no end of the job, for any of them.
    assert_eq!(window_asked_to_close.does, GnomeWindowAskedToClose::StaysWithItsQuestion);
    assert!(matches!(window_asked_to_close.because, Because::Rule { rule: IdiomRuleId("gnome.job.question-keeps-its-window"), .. }), "{:?}", window_asked_to_close.because);
    assert_eq!(said(&plan().job_presentation.row.answer), "Answer…", "what was left is brought back with it");
    // 0028 item 5: Files' order, and the focus not on what stops the job.
    let says: Vec<_> = name_taken.dialog.responses.iter().map(|response| response.answer).collect();
    assert_eq!(says, [GnomeJobAnswer::StopJob, GnomeJobAnswer::Skip, GnomeJobAnswer::Replace].map(GnomeAlertAnswer::AnswerJob));
    assert_eq!((name_taken.focus, name_taken.unanswerable_for_ms), (GnomeJobAnswer::Skip, 1000));
    let of_role = |appearance| name_taken.dialog.responses.iter().filter(move |response| response.appearance == appearance).map(|response| response.answer);
    assert!(of_role(GnomeResponseAppearance::Destructive).eq([GnomeAlertAnswer::AnswerJob(GnomeJobAnswer::Replace)]));
    assert!(name_taken.dialog.responses.iter().all(|response| !response.is_default));
    // 0036 section 4: no default, and the focus, which is on the first, on what costs nothing.
    let says: Vec<_> = go_ahead.dialog.responses.iter().map(|response| (response.answer, said(&response.label), response.is_default)).collect();
    assert_eq!(says, [(GnomeJobAnswer::StopJob, "Cancel"), (GnomeJobAnswer::GoAhead, "{go_on}")].map(|(answer, says)| (GnomeAlertAnswer::AnswerJob(answer), says.to_owned(), false)));
}

/// 0050: after the name, where Files says what it has to say of a file.
#[test]
fn a_row_in_doubt_has_a_sign_after_its_name() {
    let GnomeRowInDoubtPlan { icon, place, description, because } = plan().row_in_doubt;
    assert_eq!((&*icon.0, place), ("dialog-warning-symbolic", GnomeRowMarkPlace::AfterName));
    assert!(matches!(&description.text, PlanMessageText::Platform { text } if !text.is_empty()), "never by its look alone");
    assert!(matches!(because, Because::Rule { rule: IdiomRuleId("gnome.collection.mark-if-in-doubt"), .. }), "{because:?}");
}

/// 0008 amendment 60: a folder stays whatever is answered. And of any name that is taken the question says where, and which job asks.
#[test]
fn nothing_offers_to_replace_a_folder() {
    let answers: Vec<_> = plan().job_questions.name_taken_by_a_folder.dialog.responses.iter().map(|response| response.answer).collect();
    assert_eq!(answers, [GnomeJobAnswer::StopJob, GnomeJobAnswer::Skip, GnomeJobAnswer::KeepBoth].map(GnomeAlertAnswer::AnswerJob));
    type Broken = fn(&mut GnomeJobQuestionsPlan);
    let breaks: [(&str, Broken); 4] = [
        ("offers to replace a folder", |asks| {
            let replace = asks.name_taken.dialog.responses[2].clone();
            asks.name_taken_by_a_folder.dialog.responses.to_mut().push(replace);
        }),
        ("no button answers KeepBoth", |asks| drop(asks.name_taken_by_a_folder.dialog.responses.to_mut().pop())),
        ("does not say in which folder", |asks| asks.name_taken_by_a_folder.dialog.body = None),
        ("what leads to another name says nothing", |asks| asks.name_taken_by_a_folder.expander = PlanLabel::platform("")),
    ];
    for (says, change) in breaks {
        let mut plan = plan();
        change(&mut plan.job_questions);
        let failed = conformance(&plan, &HERBARIUM_APP);
        assert!(failed.iter().any(|failure| failure.property == "C12" && failure.problem.contains(says)), "{says}: {failed:?}");
    }
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.name_taken.about = PlanLabel::platform("{activity}"));
}

/// 0028 item 9, each part broken once.
#[test]
fn a_question_of_a_job_that_cannot_be_answered_or_left_does_not_conform() {
    type Questions = GnomeJobQuestionsPlan;
    let failures = |change: &dyn Fn(&mut GnomePlan)| {
        let mut plan = plan();
        change(&mut plan);
        conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    let dialogs: [fn(&mut Questions) -> &mut GnomeAlertDialogPlan; 4] =
        [|asks| &mut asks.name_taken.dialog, |asks| &mut asks.password.dialog, |asks| &mut asks.entry_failed.dialog, |asks| &mut asks.go_ahead.dialog];
    fn response(dialog: &mut GnomeAlertDialogPlan, answer: GnomeJobAnswer) -> &mut GnomeAlertResponse {
        dialog.responses.to_mut().iter_mut().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(answer)).unwrap()
    }
    assert_eq!(failures(&|_| {}), [""; 0]);

    // An answer without a button. That of stopping after a failure can be had in the job's row.
    for (dialog, answer) in [
        (dialogs[0], GnomeJobAnswer::StopJob),
        (dialogs[0], GnomeJobAnswer::Skip),
        (dialogs[0], GnomeJobAnswer::Replace),
        (dialogs[1], GnomeJobAnswer::KeepLocked),
        (dialogs[1], GnomeJobAnswer::Unlock),
        (dialogs[2], GnomeJobAnswer::Skip),
        (dialogs[2], GnomeJobAnswer::TryAgain),
        (dialogs[3], GnomeJobAnswer::StopJob),
        (dialogs[3], GnomeJobAnswer::GoAhead),
    ] {
        let mut plan = plan();
        dialog(&mut plan.job_questions).responses.to_mut().retain(|response| response.answer != GnomeAlertAnswer::AnswerJob(answer));
        let failed = conformance(&plan, &HERBARIUM_APP);
        let says = format!("no button answers {answer:?}");
        assert!(failed.iter().any(|failure| failure.property == "C12" && failure.problem.contains(&says)), "{answer:?}: {failed:?}");
    }

    // Escape on what decides about a file, in place of its own button.
    for (dialog, answer) in [(dialogs[0], GnomeJobAnswer::Skip), (dialogs[0], GnomeJobAnswer::Replace), (dialogs[2], GnomeJobAnswer::Skip), (dialogs[2], GnomeJobAnswer::TryAgain)] {
        let failed = failures(&|plan| {
            (plan.job_questions.name_taken.left, plan.job_questions.entry_failed.left) = (GnomeJobQuestionLeft::PressesItsButton, GnomeJobQuestionLeft::PressesItsButton);
            let dialog = dialog(&mut plan.job_questions);
            dialog.responses.to_mut().iter_mut().for_each(|response| response.is_close = false);
            response(dialog, answer).is_close = true;
        });
        assert!(failed.contains(&"C12"), "{answer:?}");
    }

    // The field and the buttons say different things, either way.
    assert_eq!(failures(&|plan| plan.job_questions.name_taken.left = GnomeJobQuestionLeft::SetsAside), ["C12", "C12"], "and of the dialog about a folder, which has no field of its own");
    assert_eq!(failures(&|plan| plan.job_questions.entry_failed.left = GnomeJobQuestionLeft::PressesItsButton), ["C12"]);
    // Escape stops, and the button says something else; or one says so, and Escape does something else.
    assert_eq!(failures(&|plan| response(&mut plan.job_questions.name_taken.dialog, GnomeJobAnswer::StopJob).label = PlanLabel::platform("Stop")), ["C12"]);
    assert_eq!(failures(&|plan| response(&mut plan.job_questions.entry_failed.dialog, GnomeJobAnswer::StopJob).label = PlanLabel::platform("Cancel")), ["C12"]);
    // Left, and never seen again.
    assert_eq!(failures(&|plan| plan.job_presentation.row.answer = PlanLabel::platform("")), ["C12", "GNOME"]);
    // Keeping both, and the focus.
    assert_eq!(failures(&|plan| plan.job_questions.name_taken.keep_both.response = PlanLabel::platform("")), ["C12", "GNOME"]);
    for focus in [GnomeJobAnswer::StopJob, GnomeJobAnswer::Replace, GnomeJobAnswer::Unlock] {
        assert_eq!(failures(&|plan| plan.job_questions.name_taken.focus = focus), ["C12"], "{focus:?}");
    }
    // A doubt without one of its numbers, and Escape that goes ahead or leaves it.
    let unsaid = |text: &str| diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.to_owned().into() }, shows_final_full_stop: true };
    let words: [fn(&mut Questions) -> &mut diogenes_plan::PlanMessage; 4] =
        [|asks| asks.go_ahead.dialog.body.as_mut().unwrap(), |asks| &mut asks.go_ahead.so_far.body, |asks| &mut asks.go_ahead.lacks_bytes.body, |asks| &mut asks.go_ahead.lacks_files.body];
    for (body, says) in words.into_iter().zip(["{worked_on} {item_count}", "{item_count} {folders}", "{worked_on} {destination} {needed}", "{worked_on} {needed} {free}"]) {
        assert_eq!(failures(&|plan| *body(&mut plan.job_questions) = unsaid(says)), ["C21"], "{says}");
    }
    assert!(failures(&|plan| plan.job_questions.go_ahead.left = GnomeJobQuestionLeft::SetsAside).contains(&"C12"));
    let goes_ahead = failures(&|plan| {
        response(&mut plan.job_questions.go_ahead.dialog, GnomeJobAnswer::StopJob).is_close = false;
        response(&mut plan.job_questions.go_ahead.dialog, GnomeJobAnswer::GoAhead).is_close = true;
    });
    assert!(goes_ahead.contains(&"C12"));
    assert_eq!(failures(&|plan| plan.job_presentation.row.making_folders = PlanLabel::platform("Making folders: {done}")), ["C21"]);
    // The letter of "Skip".
    assert_eq!(failures(&|plan| plan.job_questions.name_taken.keep_both.expander.access_key = Some('s')), ["GNOME"]);
}

/// 0030 item 4: with the name that a job which failed has, one button that is no way back, and of many only some.
#[test]
fn a_refusal_is_told_in_the_words_of_a_failed_job() {
    let plan = plan();
    let told = &plan.refusals;
    assert_eq!(told.one, plan.job_presentation.ended.failed);
    assert_eq!((said(&told.one).as_str(), said(&told.close).as_str(), told.lines), ("Failed to {act} “{worked_on}”", "Close", 3));
    assert!(matches!(told.because, Because::Rule { rule: IdiomRuleId(id), .. } if id.starts_with("gnome.refusal.")), "{}", told.because);
    let mut rules = GnomeIdiomRules::STANDARD;
    rules.refusals.node.lines = 7;
    assert_eq!(resolve_gnome(&HERBARIUM_APP, &rules, &[]).plan.refusals.lines, 7, "a caller who knows better may say so");
}

#[test]
fn a_refusal_that_looks_like_a_question_does_not_conform() {
    let failures = |change: &dyn Fn(&mut GnomeRefusalsPlan)| {
        let mut plan = plan();
        change(&mut plan.refusals);
        conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    let words = PlanLabel::platform;
    assert_eq!(failures(&|_| ()), [""; 0]);
    // It asks, or offers to call off what is not going on.
    assert_eq!(failures(&|told| told.other = words("Try Again?")), ["C16"]);
    assert_eq!(failures(&|told| told.close = words("Cancel")), ["C16"]);
    // It has no way out, or does not say what was not done, or why, or how much of it.
    assert_eq!(failures(&|told| told.close = words("")), ["C16", "GNOME"], "and a button without a word is wrong anywhere");
    assert_eq!(failures(&|told| told.same_operation = words("It Has Failed")), ["C21"]);
    assert_eq!(failures(&|told| told.line = words("“{name}”")), ["C21"]);
    assert_eq!(failures(&|told| told.more = told.mistake.clone()), ["C21"]);
    assert_eq!(failures(&|told| told.lines = 0), ["C16"]);
    // One cause with two names.
    assert_eq!(failures(&|told| told.one = words("Unable to {act} “{worked_on}”")), ["C16"]);
    // In the words of an activity, and GNOME has the verb there.
    assert_eq!(failures(&|told| told.same_operation = words("{activity} Failed")), ["C21"]);
}

/// 0057: GNOME Shell cuts the title of a notification at its end, and of a plain success there is nothing below it.
#[test]
fn the_title_of_an_end_that_begins_like_that_of_a_running_job_does_not_conform() {
    let ended = &plan().job_presentation.ended;
    assert_eq!([&ended.completed, &ended.cancelled, &ended.failed].map(said), ["Finished {activity} “{worked_on}”", "Cancelled {activity} “{worked_on}”", "Failed to {act} “{worked_on}”"]);
    let plan_with = |change: &dyn Fn(&mut GnomePlan)| {
        let mut plan = plan();
        change(&mut plan);
        gnome_conformance(&plan, &HERBARIUM_APP).into_iter().map(|failure| failure.problem).collect::<Vec<_>>()
    };
    type TitleOf = fn(&mut GnomePlan) -> &mut PlanLabel;
    let ends: [(&str, TitleOf); 3] = [
        ("is done", |plan| &mut plan.job_presentation.ended.completed),
        ("was cancelled", |plan| &mut plan.job_presentation.ended.cancelled),
        ("failed", |plan| &mut plan.job_presentation.ended.failed),
    ];
    for (ended, title) in ends {
        let like_a_running_one = plan_with(&|plan| *title(plan) = PlanLabel::platform("{activity} “{worked_on}” Failed"));
        let says = format!("the title of a job that {ended} begins like that of one that runs, “{{activity}} “…”");
        assert!(like_a_running_one.iter().any(|problem| problem.starts_with(&says)), "{like_a_running_one:?}");
        let of_which = plan_with(&|plan| *title(plan) = PlanLabel::platform("It Is Over"));
        assert!(of_which.iter().any(|problem| problem.starts_with(&format!("the title of a job that {ended} says “It Is Over”: it has no `{{worked_on}}`"))), "{of_which:?}");
    }
}

/// 0043 section 1: 360 is the narrowest screen, and the window cannot be made smaller than its plan has it.
#[test]
fn the_small_window_for_jobs_fits_the_narrowest_screen() {
    assert!(plan().job_presentation.window.width <= 360);
}

/// Each cause has its own words, since what helps against one is no help against another (0045 amendment 54).
#[test]
fn that_nothing_can_be_stored_is_said_with_its_reason() {
    let plan = plan();
    let says = |message: &PlanMessage| render_message(message, HERBARIUM_APP.messages);
    assert!(says(&plan.settings.unwrap().no_storage).contains("{because}"));
    let GnomeNoStorageWords { app_is_incomplete, not_begun, folder_is_closed } = &plan.refusals.no_storage;
    assert!(says(app_is_incomplete).contains("Install") && !says(not_begun).contains("nstall") && !says(folder_is_closed).contains("nstall"));
    for clause in [app_is_incomplete, not_begun, folder_is_closed] {
        assert!(!says(clause).ends_with('.') && says(clause).starts_with(char::is_lowercase), "it follows “cannot be changed: ”: {}", says(clause));
    }
}

/// 0025 item 5: over three selected rows somebody could take it for theirs.
#[test]
fn a_dialog_of_facts_says_which_document_it_is_about() {
    let plan = plan();
    let titles: Vec<_> = plan.windows.iter().map(|window| &window.header_bar.title).collect();
    let [GnomeWindowTitle::DocumentElseApplication, GnomeWindowTitle::OverTheDocument { title, subtitle }] = titles[..] else { panic!("{titles:?}") };
    assert_eq!((said(title).as_str(), said(subtitle).as_str()), ("Properties", "{document}"));
    // It says so under another name, too.
    let relabel = change(DeclaredRef::Scene(SCENE_PROPERTIES), "gnome.window.fact-sheet", GnomeOverrideChange::Relabel(PlanLabel::platform("About This Herbarium")));
    let relabelled = resolved(&[relabel]).plan;
    assert!(matches!(&relabelled.windows[1].header_bar.title, GnomeWindowTitle::OverTheDocument { title, subtitle } if said(title) == "About This Herbarium" && said(subtitle) == "{document}"));
    assert_fails("C21", "it has no `{document}`", |plan| {
        let GnomeWindowTitle::OverTheDocument { subtitle, .. } = &mut plan.windows.to_mut()[1].header_bar.title else { return };
        *subtitle = PlanLabel::platform("One of these");
    });
}

/// As on KDE.
#[test]
fn a_fact_that_is_not_offered_here_has_no_row() {
    let elsewhere = PlatformSet::of(&[Platform::Kde]);
    let rows_of = |change: &dyn Fn(&mut Vec<FactSheetDeclaration>)| {
        let mut sheets = HERBARIUM_APP.fact_sheets.to_vec();
        change(&mut sheets);
        let app = AppDefinition { fact_sheets: sheets.leak(), ..HERBARIUM_APP };
        let plan = resolve_gnome(&app, &GnomeIdiomRules::STANDARD, &[]).plan;
        let rows = plan.windows.iter().flat_map(|window| window.parts.iter()).filter_map(|part| match &part.realised_as {
            GnomePartRealisation::UtilityPane { rows, .. } | GnomePartRealisation::PropertyRows { rows } => Some(rows.iter().map(|row| row.fact).collect::<Vec<_>>()),
            _ => None,
        });
        rows.collect::<Vec<_>>()
    };
    let first = HERBARIUM_APP.fact_sheets[0].facts[0].id;
    assert!(rows_of(&|_| ()).iter().all(|rows| rows.contains(&first)));
    let without_one = rows_of(&|sheets| {
        for sheet in sheets {
            let mut facts = sheet.facts.to_vec();
            facts[0].offered_on = elsewhere;
            sheet.facts = facts.leak();
        }
    });
    assert!(!without_one.is_empty() && without_one.iter().all(|rows| !rows.is_empty() && !rows.contains(&first)), "{without_one:?}");
    assert!(rows_of(&|sheets| sheets.iter_mut().for_each(|sheet| sheet.offered_on = elsewhere)).iter().all(Vec::is_empty));
}

/// One word cannot stand in both places.
#[test]
fn a_job_is_relabelled_by_both_of_its_words() {
    let of_a_job = |words| change(DeclaredRef::Operation(HerbariumOperation::Export.id()), "gnome.job.popover-else-notification-else-window", words);
    let [activity, act] = ["Pressing", "Press"].map(PlanLabel::platform);
    let both = [of_a_job(GnomeOverrideChange::RelabelJob { activity: activity.clone(), act: act.clone() })];
    let resolved = resolve_gnome(&HERBARIUM_APP, &GnomeIdiomRules::STANDARD, &both);
    let job = resolved.plan.jobs.iter().find(|job| job.operation == HerbariumOperation::Export.id()).unwrap();
    assert_eq!((&job.activity, &job.act), (&activity, &act));
    let one = [of_a_job(GnomeOverrideChange::Relabel(act))];
    let resolved = resolve_gnome(&HERBARIUM_APP, &GnomeIdiomRules::STANDARD, &one);
    assert!(resolved.diagnostics.iter().any(|diagnostic| matches!(diagnostic, IdiomDiagnostic::Unanswered { problem, .. } if problem.contains("RelabelJob"))), "{:?}", resolved.diagnostics);
}

/// 0048 section 3.
#[test]
fn a_setting_without_exactly_one_default_that_fits_does_not_conform() {
    use diogenes_plan::SettingDefaultPlan;

    let plan = plan();
    let planned: Vec<_> = plan.setting_defaults.iter().map(|default| default.setting).collect();
    let offered: Vec<_> = HERBARIUM_APP.settings.offered_on(Platform::Gnome).map(|declared| declared.id).collect();
    assert_eq!(planned, offered, "every one, also those that no page shows, in the order declared");

    let failures = |change: &dyn Fn(&mut Vec<SettingDefaultPlan>)| {
        let mut plan = plan.clone();
        change(plan.setting_defaults.to_mut());
        conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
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
        ..SettingDeclaration::new(SETTING_WITH_NOTES.id())
    };
    const PAGE: SettingsPageDeclaration = SettingsPageDeclaration {
        title: PhraseKey("exporting"),
        groups: &[SettingsGroupDeclaration { title: None, settings: &[KNOWN], offered_on: PlatformSet::ALL }],
        ..SettingsPageDeclaration::new(PAGE_EXPORT)
    };
    AppDefinition { settings: SettingsDeclaration { pages: &[PAGE], without_page: &[] }, ..HERBARIUM_APP }
}

/// 0048 section 2: the declared default is `false`, and nobody on GNOME would expect that.
#[test]
fn a_setting_with_a_role_is_what_people_are_used_to() {
    let definition = with_a_known_setting();
    let default = |rules: &GnomeIdiomRules, overrides: &[GnomeOverride]| {
        let resolution = resolve_gnome(&definition, rules, overrides);
        (resolution.plan.setting_defaults[0].clone(), resolution.diagnostics)
    };
    let (standard, diagnostics) = default(&GnomeIdiomRules::STANDARD, &[]);
    assert_eq!((standard.value, diagnostics), (ParamConstant::Flag(true), vec![]));
    assert!(matches!(standard.because, Because::Rule { rule: IdiomRuleId("gnome.setting.folders-before-files"), .. }));

    // A platform on which nothing was found has a row all the same, which says where it was looked for.
    let mut without_a_habit = GnomeIdiomRules::STANDARD;
    without_a_habit.setting_roles.to_mut()[0].default = None;
    let (declared, _) = default(&without_a_habit, &[]);
    assert_eq!((declared.value, declared.because), (ParamConstant::Flag(false), standard.because));

    let mut without_a_row = GnomeIdiomRules::STANDARD;
    without_a_row.setting_roles.to_mut().clear();
    let (_, diagnostics) = default(&without_a_row, &[]);
    assert!(matches!(diagnostics[..], [IdiomDiagnostic::Unanswered { subject: DeclaredRef::Setting(_), .. }]), "{diagnostics:?}");
}

#[test]
fn an_app_that_knows_better_says_what_a_setting_starts_as() {
    let definition = with_a_known_setting();
    let change = |supersedes, value| GnomeOverride {
        subject: DeclaredRef::Setting(SETTING_WITH_NOTES.id()),
        supersedes: IdiomRuleId(supersedes),
        change: GnomeOverrideChange::SettingDefault(value),
        reason: "nobody would find anything here",
        cites: "a test",
    };
    let resolve = |change| resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[change]);

    let resolution = resolve(change("gnome.setting.folders-before-files", ParamConstant::Flag(false)));
    assert_eq!(resolution.diagnostics, []);
    let planned = &resolution.plan.setting_defaults[0];
    assert_eq!(planned.value, ParamConstant::Flag(false));
    assert!(matches!(planned.because, Because::Override { reason: "nobody would find anything here", .. }));

    // One that has rotted, and one that says what the rule says.
    assert!(matches!(resolve(change("gnome.setting.default-as-declared", ParamConstant::Flag(false))).diagnostics[..], [IdiomDiagnostic::OverrideDidNotApply { .. }]));
    assert!(matches!(resolve(change("gnome.setting.folders-before-files", ParamConstant::Flag(true))).diagnostics[..], [IdiomDiagnostic::RedundantOverride { .. }]));
    // One that cannot be is applied, and does not conform.
    let wrong = resolve(change("gnome.setting.folders-before-files", ParamConstant::Number(1))).plan;
    assert_eq!(conformance(&wrong, &definition).iter().map(|failure| failure.property).collect::<Vec<_>>(), ["C17"]);
}

/// The owner's word on 0048 section 6 (0019 D18).
#[test]
fn names_stand_as_in_files_unless_the_table_says_otherwise() {
    let order = plan().name_order;
    assert_eq!(order.order, GnomeNameOrder::AsInFiles);
    assert!(matches!(&order.because, Because::Rule { rule: IdiomRuleId("gnome.collection.order-of-names"), cites } if cites.contains("D18")), "{}", order.because);
    let mut rules = GnomeIdiomRules::STANDARD;
    rules.name_order.order = GnomeNameOrder::Portable;
    assert_eq!(resolve_gnome(&HERBARIUM_APP, &rules, &[]).plan.name_order.order, GnomeNameOrder::Portable);
}

/// 0043 section 2.
#[test]
fn a_column_is_as_wide_as_its_format_and_the_name_keeps_sixteen_characters() {
    const COLUMNS: &[ColumnDeclaration] = &[
        ColumnDeclaration { title: PhraseKey("name"), standing: diogenes_ui_hints::ColumnStanding::Identifying, ..ColumnDeclaration::new(ColumnId("name")) },
        ColumnDeclaration { title: PhraseKey("name"), value: CellValueType::Text, ..ColumnDeclaration::new(ColumnId("text")) },
        ColumnDeclaration { title: PhraseKey("name"), value: CellValueType::ByteCount, ..ColumnDeclaration::new(ColumnId("byte-count")) },
        ColumnDeclaration { title: PhraseKey("name"), value: CellValueType::Timestamp, ..ColumnDeclaration::new(ColumnId("timestamp")) },
        ColumnDeclaration { title: PhraseKey("name"), value: CellValueType::Count, ..ColumnDeclaration::new(ColumnId("count")) },
        ColumnDeclaration { title: PhraseKey("name"), value: CellValueType::Ratio, ..ColumnDeclaration::new(ColumnId("ratio")) },
        ColumnDeclaration { title: PhraseKey("name"), value: CellValueType::Flag, ..ColumnDeclaration::new(ColumnId("flag")) },
        ColumnDeclaration { title: PhraseKey("name"), value: CellValueType::Kind, ..ColumnDeclaration::new(ColumnId("kind")) },
    ];
    let collections: Vec<_> = HERBARIUM_APP.collections.iter().map(|collection| CollectionDeclaration { columns: COLUMNS, ..*collection }).collect();
    let definition = AppDefinition { collections: collections.leak(), ..HERBARIUM_APP };
    let plan = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan;
    let view = plan.windows.iter().flat_map(|window| window.parts.iter()).find_map(|part| match &part.realised_as {
        GnomePartRealisation::ColumnView(view) => Some(view),
        _ => None,
    });
    let columns: Vec<_> = view.expect("the browser has its list").columns.iter().map(|column| (column.column.0, column.width, column.initially_visible)).collect();
    assert_eq!(columns, [
        ("name", GnomeColumnWidth::Expand { least_characters: 16 }, true),
        ("text", GnomeColumnWidth::Characters(16), true),
        ("byte-count", GnomeColumnWidth::WidestOfFormat, true),
        ("timestamp", GnomeColumnWidth::WidestOfFormat, true),
        ("count", GnomeColumnWidth::Characters(9), true),
        ("ratio", GnomeColumnWidth::WidestOfFormat, true),
        ("flag", GnomeColumnWidth::WidestOfFormat, true),
        // Shown by default elsewhere: here its icon and its name say as much, at every width of the window.
        ("kind", GnomeColumnWidth::Characters(16), false),
    ]);
}

/// 0065 section 3, each way once: a name that there is not, one that nobody fills there beside the right one, and none where one has to be.
#[test]
fn a_text_with_other_arguments_than_its_slot_does_not_conform() {
    fn subtitle(plan: &mut GnomePlan) -> &mut PlanLabel {
        let GnomeWindowTitle::OverTheDocument { subtitle, .. } = &mut plan.windows.to_mut()[1].header_bar.title else { panic!("the second window of the toy has the facts") };
        subtitle
    }
    assert_eq!(
        failures_with(|plan| plan.job_presentation.ended.cancelled = PlanLabel::platform("Cancelled {activty} “{worked_on}”")),
        ["C21: the title of a job that was cancelled says “Cancelled {activty} “{worked_on}””: `{activty}` is no argument: a person would see the braces; it may have `{worked_on}`, `{act}`, `{activity}`"],
    );
    assert_eq!(
        failures_with(|plan| *subtitle(plan) = PlanLabel::platform("{document}, {worked_on}")),
        ["C21: what stands under the title of a dialog with the facts about a document says “{document}, {worked_on}”: nobody fills `{worked_on}` there; it may have `{document}`"],
    );
    assert_eq!(
        failures_with(|plan| plan.job_presentation.toast.completed = PlanLabel::platform("{activity} has finished")),
        ["C21: the toast about a job that is done says “{activity} has finished”: it has no `{worked_on}`, which is the name of what an operation works on, or was to"],
    );
}

/// What of a plan with one thing changed does not conform: the properties, and what is said of them.
fn failures_with(change: impl Fn(&mut GnomePlan)) -> Vec<String> {
    let mut plan = plan();
    change(&mut plan);
    conformance(&plan, &HERBARIUM_APP).iter().map(ToString::to_string).collect()
}

fn assert_fails(property: &str, says: &str, change: impl Fn(&mut GnomePlan)) {
    let failures = failures_with(change);
    assert!(failures.len() == 1 && failures[0].starts_with(&format!("{property}: ")) && failures[0].contains(says), "{property}, “{says}”: {failures:#?}");
}

fn settings(plan: &mut GnomePlan) -> &mut GnomeSettingsPlan {
    plan.settings.as_mut().expect("the toy has an action that presents its settings")
}

/// 0045 section 7; 0002 D6.2.
#[test]
fn settings_are_rows_in_a_dialog() {
    let plan = plan();
    let settings = plan.settings.as_ref().expect("the toy has an action that presents its settings");
    assert_eq!((settings.taken, settings.searchable), (GnomeSettingsTaken::AtOnce, false));
    let says = |label: &PlanLabel| render_label(label, HERBARIUM_APP.phrases);
    let rows: Vec<_> = settings.pages[0].groups.iter().map(|group| group.rows.iter().map(|row| (row.setting, says(&row.title), &row.control)).collect::<Vec<_>>()).collect();
    assert_eq!(settings.pages.len(), 1);
    let [scans, others] = &rows[..] else { panic!("{rows:?}") };
    assert_eq!(scans[..], [
        (SETTING_RESOLUTION.id(), "Resolution".to_owned(), &GnomeSettingControl::SpinRow),
        (SETTING_WITH_NOTES.id(), "Include Field Notes".to_owned(), &GnomeSettingControl::SwitchRow),
    ]);
    assert!(matches!(others[0], (SETTING_CONTENT, _, GnomeSettingControl::ComboRow { choices }) if choices.len() == 2));
    assert!(matches!(others[1], (SETTING_FOLDER, _, GnomeSettingControl::FolderRow { .. })));
    assert!(matches!(others[2], (SETTING_CAPTION, _, GnomeSettingControl::EntryRow)));
    let every_row = || settings.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter());
    assert!(every_row().all(|row| row.setting != SETTING_TRUSTED_SOURCES), "one that no page shows is on none");

    let mut keys: Vec<_> = every_row().map(|row| row.title.access_key).collect();
    keys.sort_unstable();
    keys.dedup();
    assert!(keys.len() == 5 && !keys.contains(&None), "each row has a key of its own: {keys:?}");

    // A dialog that nothing presents is none.
    let actions: Vec<_> = HERBARIUM_APP.actions.iter().filter(|action| action.effect != ActionEffect::Presents(Presentable::Settings)).copied().collect();
    let without = AppDefinition { actions: actions.leak(), ..HERBARIUM_APP };
    assert_eq!(resolve_gnome(&without, &GnomeIdiomRules::STANDARD, &[]).plan.settings, None);

    let mut rules = GnomeIdiomRules::STANDARD;
    rules.settings.searchable_from = 5;
    assert!(resolve_gnome(&HERBARIUM_APP, &rules, &[]).plan.settings.unwrap().searchable);
    rules.setting_rows.to_mut().retain(|row| row.kind != diogenes_idiom_gnome::rules::GnomeSettingKind::Flag);
    let resolution = resolve_gnome(&HERBARIUM_APP, &rules, &[]);
    assert!(matches!(resolution.diagnostics[..], [IdiomDiagnostic::Unanswered { .. }]), "{:?}", resolution.diagnostics);
}

/// A combo box has its value for a subtitle, and at the end of the row there is no room for that at 360 pixels.
#[test]
fn what_there_is_to_say_of_a_choice_stands_over_it() {
    let explained = MessageKey("resolution");
    let pages: Vec<_> = HERBARIUM_APP.settings.pages.iter().map(|page| {
        let groups: Vec<_> = page.groups.iter().map(|group| {
            // In the middle of its group, so that something is before it and after it.
            let mut settings = group.settings.to_vec();
            if let Some(at) = settings.iter().position(|setting| setting.id == SETTING_CONTENT) {
                settings[at].explanation = Some(explained);
                settings.swap(at, at + 1);
            }
            SettingsGroupDeclaration { settings: settings.leak(), ..*group }
        }).collect();
        SettingsPageDeclaration { groups: groups.leak(), ..*page }
    }).collect();
    let definition = AppDefinition { settings: SettingsDeclaration { pages: pages.leak(), ..HERBARIUM_APP.settings }, ..HERBARIUM_APP };
    let resolution = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]);
    assert!(resolution.diagnostics.is_empty(), "{:?}", resolution.diagnostics);
    let settings = resolution.plan.settings.unwrap();
    let groups: Vec<_> = settings.pages[0].groups.iter().map(|group| (group.title.is_some(), group.description.is_some(), group.rows.iter().map(|row| (row.setting, row.subtitle.is_some())).collect::<Vec<_>>())).collect();
    assert_eq!(groups[1..], [
        (false, false, vec![(SETTING_FOLDER, false)]),
        (true, true, vec![(SETTING_CONTENT, false)]),
        (false, false, vec![(SETTING_CAPTION, false)]),
    ], "the first has its title still: {:?}", groups[0]);
    assert!(groups[0].0);
    // Or the sentence would be read before anything says of what it is. Its letter is the row's alone.
    let [_, _, explained, ..] = &settings.pages[0].groups[..] else { panic!() };
    let title = explained.title.as_ref().unwrap();
    assert_eq!((&title.text, title.access_key), (&explained.rows[0].title.text, None));
    assert!(explained.rows[0].title.access_key.is_some());
}

#[test]
fn a_dialog_that_leaves_out_a_setting_does_not_conform() {
    fn rows(plan: &mut GnomePlan, group: usize) -> &mut Vec<GnomeSettingRowPlan> {
        settings(plan).pages.to_mut()[0].groups.to_mut()[group].rows.to_mut()
    }
    assert_eq!(failures_with(|_| ()), [""; 0]);
    assert_fails("GNOME", "has no dialog for them", |plan| plan.settings = None);
    assert_fails("GNOME", "`export-with-notes` is on a page and has 0 rows", |plan| drop(rows(plan, 0).remove(1)));
    assert_fails("GNOME", "`export-with-notes` is on a page and has 2 rows", |plan| {
        let again = rows(plan, 0)[1].clone();
        rows(plan, 1).push(again);
    });
    assert_fails("GNOME", "cannot be set to all that it can be", |plan| rows(plan, 0)[1].control = GnomeSettingControl::EntryRow);
    assert_fails("GNOME", "cannot be set to all that it can be", |plan| {
        let GnomeSettingControl::ComboRow { choices } = &mut rows(plan, 1)[0].control else { panic!("a choice is a combo row") };
        choices.to_mut().truncate(1);
    });
    assert_fails("GNOME", "`trusted-sources`, which is on no page", |plan| {
        let of_none = GnomeSettingRowPlan { setting: SETTING_TRUSTED_SOURCES, ..rows(plan, 1)[2].clone() };
        rows(plan, 1).push(of_none);
    });
    assert_fails("GNOME", "say nothing", |plan| settings(plan).pages.to_mut()[0].title = PlanLabel::platform(""));
}

/// 0047 items 3 and 9.
#[test]
fn a_filter_ignores_case_and_says_so_if_it_finds_nothing() {
    let plan = plan();
    let bar = plan.windows.iter().flat_map(|window| window.parts.iter()).find(|part| part.part == PART_FILTER).expect("the toy has a filter");
    let GnomePartRealisation::SearchBar { ignoring_case, nothing_found, .. } = &bar.realised_as else { panic!("{bar:?}") };
    assert!(ignoring_case);
    assert_eq!(render_label(&nothing_found.title, &[]), "No Results Found");

    let mut rules = GnomeIdiomRules::STANDARD;
    rules.filter.ignoring_case = false;
    let exact = resolve_gnome(&HERBARIUM_APP, &rules, &[]).plan;
    let mut parts = exact.windows.iter().flat_map(|window| window.parts.iter());
    assert!(parts.any(|part| matches!(part.realised_as, GnomePartRealisation::SearchBar { ignoring_case: false, .. })), "it is the rule that says it");
}

/// 0061 section 6.
#[test]
fn what_a_search_finds_is_from_the_whole_document_and_can_be_shown_where_it_is() {
    let plan = plan();
    let bar = plan.windows.iter().flat_map(|window| window.parts.iter()).find(|part| part.part == PART_FILTER).expect("the toy has a filter");
    let GnomePartRealisation::SearchBar { found, .. } = &bar.realised_as else { panic!("{bar:?}") };
    assert!(found.nearest_first);
    // 0073 section 3, and whoever resolves a plan can have it otherwise.
    assert_eq!(found.first_find, GnomeFirstFind::IsSelectedUntilSomebodyChooses);
    assert!(matches!(&found.first_find_because, Because::Rule { rule, .. } if rule.0 == "gnome.filter.first-find-selected"), "{:?}", found.first_find_because);
    let mut rules = GnomeIdiomRules::STANDARD;
    rules.filter.found.node.first_find = GnomeFirstFind::IsNotSelected;
    let without = resolve_gnome(&HERBARIUM_APP, &rules, &[]).plan;
    let mut parts = without.windows.iter().flat_map(|window| window.parts.iter());
    assert!(parts.any(|part| matches!(&part.realised_as, GnomePartRealisation::SearchBar { found, .. } if found.first_find == GnomeFirstFind::IsNotSelected)));
    assert_eq!([&found.headings.near, &found.headings.elsewhere].map(|heading| render_message(heading, &[])), ["In “{folder}”", "Elsewhere in “{document}”"]);

    let location = plan.catalog_actions.iter().find(|action| action.action == GnomeCatalogAction::OpenItemLocation).expect("folders are searched");
    assert_eq!(location.accelerators.iter().map(|keys| &*keys.0).collect::<Vec<_>>(), ["<Control><Alt>o"]);
    // It is hidden without a search, unlike everything else in a menu, which is greyed out.
    let menu = plan.windows.iter().flat_map(|window| window.parts.iter()).find_map(|part| if let GnomePartRealisation::ColumnView(view) = &part.realised_as { view.context_menu.as_ref() } else { None }).unwrap();
    let hidden: Vec<_> = menu.sections.iter().flat_map(|section| section.items.iter()).filter_map(|entry| if let GnomeMenuEntry::Item(item) = entry { Some(item) } else { None }).filter(|item| item.when_disabled == GnomeWhenDisabled::Hidden).map(|item| item.command).collect();
    assert_eq!(hidden, [GnomeCommand::Catalog(GnomeCatalogAction::OpenItemLocation)]);

    assert_fails("C21", "it has no `{folder}`", |plan| {
        let mut parts = plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut().iter_mut());
        let near = parts.find_map(|part| if let GnomePartRealisation::SearchBar { found, .. } = &mut part.realised_as { Some(&mut found.headings.near) } else { None });
        near.unwrap().text = PlanMessageText::Platform { text: Cow::Borrowed("In This Folder") };
    });
    assert_fails("GNOME", "nothing shows where in the document it is", |plan| {
        let mut parts = plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut().iter_mut());
        let menu = parts.find_map(|part| if let GnomePartRealisation::ColumnView(view) = &mut part.realised_as { view.context_menu.as_mut() } else { None });
        for section in menu.unwrap().sections.to_mut() {
            section.items.to_mut().retain(|entry| !matches!(entry, GnomeMenuEntry::Item(GnomeMenuItem { when_disabled: GnomeWhenDisabled::Hidden, .. })));
        }
    });
}

/// 0047 item 3: the setting is in force, and only could not be saved.
#[test]
fn a_setting_that_was_not_saved_is_not_called_not_done() {
    assert_eq!(render_label(&plan().refusals.settings_not_saved, &[]), "Settings Not Saved");
    assert_fails("C16", "could not be saved", |plan| plan.refusals.settings_not_saved = plan.refusals.other.clone());
    assert_fails("C16", "tells and does not ask", |plan| plan.refusals.settings_not_saved = PlanLabel::platform("Save Settings?"));
    assert_fails("C16", "why it says that a setting was not saved", |plan| plan.refusals.setting_not_written = PlanMessage { text: PlanMessageText::Platform { text: "Is the disk full?".into() }, shows_final_full_stop: false });
    assert_fails("C21", "it has no `{folder}`", |plan| plan.refusals.no_storage.folder_is_closed = plan.refusals.no_storage.not_begun.clone());
}

/// 0033 sections 4 and 5.
#[test]
fn an_end_that_does_not_say_how_many_does_not_conform() {
    fn ended(plan: &mut GnomePlan) -> &mut GnomeJobEndingWords {
        &mut plan.job_presentation.ended
    }
    // Each class, with one in place of several and the other way round.
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).left_out_many = ended(plan).left_out_one.clone());
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).left_incomplete_many = ended(plan).left_incomplete_one.clone());
    assert_fails("GNOME", "have another name", |plan| ended(plan).called_otherwise_one = ended(plan).called_otherwise_many.clone());
    assert_fails("GNOME", "were kept as chosen", |plan| ended(plan).kept_as_chosen_one = ended(plan).kept_as_chosen_many.clone());
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).in_place_many = ended(plan).in_place_some.clone());
    assert_fails("C21", "nobody knows how many they are says “{count} items", |plan| ended(plan).in_place_some = ended(plan).in_place_many.clone());
    assert_fails("GNOME", "told apart", |plan| ended(plan).in_place_perhaps = ended(plan).in_place_some.clone());
    let report = |plan: &mut GnomePlan, change: &dyn Fn(&mut GnomeJobReportPlan)| change(&mut plan.job_presentation.report);
    assert_fails("C21", "it has no `{count}`", |plan| report(plan, &|report| report.not_named_many = report.not_named_one.clone()));
    assert_fails("C21", "it has no `{name}`", |plan| report(plan, &|report| report.now_called = report.not_named_one.clone()));
    assert_fails("C21", "it has no `{worked_on}`", |plan| report(plan, &|report| report.subtitle = PlanLabel::platform("An Archive")));
    assert_fails("C21", "it has no `{worked_on}`", |plan| plan.job_presentation.toast.completed = PlanLabel::platform("It is done"));
    assert_fails("GNOME", "say nothing", |plan| plan.job_presentation.row.close = PlanLabel::platform(""));
}

/// "Extracting 1 items" is what this is for.
#[test]
fn a_question_whether_to_go_ahead_with_one_thing_has_words_for_it() {
    let asks = |plan: &mut GnomePlan, change: &dyn Fn(&mut GnomeGoAheadPlan)| change(&mut plan.job_questions.go_ahead);
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.body_of_one = asks.dialog.body.clone().unwrap()));
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.so_far.body_of_one = None));
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.lacks_files.body_of_one = Some(asks.lacks_files.body.clone())));
}

/// 0025 items 4.4 and 5: the pane and the window of properties have the same rows, and what is remembered of the pane has a key.
#[test]
fn facts_have_the_same_names_wherever_they_are_shown() {
    let rows = |plan: &GnomePlan| -> Vec<Vec<(FactId, String)>> {
        let parts = plan.windows.iter().flat_map(|window| window.parts.iter());
        let rows = parts.filter_map(|part| match &part.realised_as {
            GnomePartRealisation::UtilityPane { rows, .. } | GnomePartRealisation::PropertyRows { rows } => Some(rows.clone()),
            _ => None,
        });
        rows.map(|rows| rows.iter().map(|row| (row.fact, render_label(&row.title, HERBARIUM_APP.phrases))).collect()).collect()
    };
    let shown = rows(&plan());
    assert_eq!((shown.len(), &shown[0]), (2, &shown[1]));
    assert_eq!(shown[0].iter().map(|(fact, _)| *fact).collect::<Vec<_>>(), HERBARIUM_APP.fact_sheets[0].facts.iter().map(|fact| fact.id).collect::<Vec<_>>());

    assert_fails("GNOME", "the name of something else", |plan| {
        for part in plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut()) {
            if let GnomePartRealisation::UtilityPane { remembered_as, .. } = &mut part.realised_as {
                *remembered_as = SETTING_WITH_NOTES.id().0.into();
            }
        }
    });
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
    let stated = statements(&GnomeIdiomRules::STANDARD);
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
            (HerbariumOperation::AddSpecimens.id(), says("Add Anyway", Some('a'))),
            (HerbariumOperation::Export.id(), says("Export Anyway", Some('e'))),
            (HerbariumOperation::Discard.id(), None),
        ],
    );
    assert_eq!(said(&as_ruled.job_questions.go_ahead.about), "{activity} “{worked_on}”");

    let tells = |text: &'static str| diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: true };
    assert_fails("C12", "has to say `{go_on}`", |plan: &mut GnomePlan| plan.job_questions.go_ahead.dialog.responses.to_mut()[1].label = PlanLabel::platform("Extract Anyway"));
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.go_ahead.about = PlanLabel::platform("“{worked_on}”"));
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.go_ahead.about = PlanLabel::platform("{activity}"));
    assert_fails("C12", "into its own words", |plan| plan.job_questions.go_ahead.lacks_bytes.heading = PlanLabel::platform("{activity} Without Enough Space?"));
    assert_fails("C12", "into its own words", |plan| plan.job_questions.go_ahead.lacks_files.body = tells("{activity} makes {needed} files, and “{destination}” has room for {free}."));
    assert_fails("C12", "nothing says what the button for that is called", |plan| plan.jobs.to_mut()[1].go_on = None);
    assert_fails("C12", "never asks whether to go ahead", |plan| plan.jobs.to_mut()[0].go_on = Some(PlanLabel::platform("Open Anyway")));
}

/// "Cancel" has the letter c in every such question, and so the other gives way.
#[test]
fn the_button_that_goes_on_has_another_letter_than_cancel() {
    let mut phrases = HERBARIUM_APP.phrases.to_vec();
    phrases.push(PhraseDeclaration { title_style: "Continue Copying", access_key: Some('c'), ..PhraseDeclaration::new(PhraseKey("continue-copying")) });
    let mut operations = HERBARIUM_APP.operations.to_vec();
    let export = operations.iter_mut().find(|operation| operation.id == HerbariumOperation::Export.id()).unwrap();
    let OperationRuns::AsJob { doubts, .. } = &mut export.runs else { panic!("it is a job") };
    *doubts = OperationJobDoubts::MayAsk { go_on: PhraseKey("continue-copying") };
    let app = AppDefinition { phrases: phrases.leak(), operations: operations.leak(), ..HERBARIUM_APP };

    let plan = resolve_gnome(&app, &GnomeIdiomRules::STANDARD, &[]).plan;
    let go_on = plan.jobs.iter().find(|job| job.operation == HerbariumOperation::Export.id()).unwrap().go_on.as_ref().unwrap();
    assert!(go_on.access_key.is_some_and(|key| key != 'c'), "{go_on:?}");
    assert_eq!(conformance(&plan, &app), []);
    assert_fails("GNOME", "the access key of the button beside it", |plan| plan.jobs.to_mut()[1].go_on.as_mut().unwrap().access_key = Some('c'));
}

// ---- columns by keys (0056) --------------------------------------------------------------

fn in_the_primary_menu(plan: &mut GnomePlan) -> &mut Vec<GnomeMenuSection> {
    plan.windows.to_mut()[0].primary_menu.as_mut().expect("the window has a primary menu").sections.to_mut()
}

fn list_mut(plan: &mut GnomePlan) -> &mut GnomeColumnViewPlan {
    let parts = plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut());
    parts.filter_map(|part| if let GnomePartRealisation::ColumnView(view) = &mut part.realised_as { Some(view) } else { None }).next().expect("there is a list")
}

/// Takes one item out of the submenu "Sort".
fn without(plan: &mut GnomePlan, gone: GnomeCatalogAction) {
    for entry in in_the_primary_menu(plan).iter_mut().flat_map(|section| section.items.to_mut()) {
        if let GnomeMenuEntry::Submenu(submenu) = entry {
            submenu.sections.to_mut().iter_mut().for_each(|section| section.items.to_mut().retain(|item| item.command != GnomeCommand::Catalog(gone)));
        }
    }
}

#[test]
fn every_column_can_be_sorted_by_with_a_command_of_its_own() {
    let plan = plan();
    let of_the_list: Vec<_> = plan.catalog_actions.iter().filter(|command| command.action.target().is_some()).map(|command| (said(&command.label), command.detailed_name())).collect();
    let expected = [
        ("Name", "win.sort-by-name::name"),
        ("Scan Size", "win.sort-by-scan-size::scan-size"),
        ("Collected", "win.sort-by-collected::collected"),
        // Not the kind, which is not sortable.
        ("Ascending", "win.sort-direction::ascending"),
        ("Descending", "win.sort-direction::descending"),
    ];
    assert_eq!(of_the_list, expected.map(|(label, name)| (label.to_owned(), name.to_owned())));

    let menu = plan.windows[0].primary_menu.as_ref().expect("the window has a primary menu");
    for item in menu.every_item() {
        let hides = matches!(item.command, GnomeCommand::Catalog(GnomeCatalogAction::SortBy(..)));
        assert_eq!(item.when_disabled == GnomeWhenDisabled::Hidden, hides, "{:?}", item.command);
    }
    assert_eq!(list(&plan).sort_offer, diogenes_plan::PlannedSortOffer::ShownColumnsAndTheOneInForce);
}

#[test]
fn what_is_kept_of_columns_is_named_after_the_list_and_can_be_put_back() {
    let plan = plan();
    let memory = list(&plan).column_memory.as_ref().expect("the list has several columns");
    assert_eq!((&*memory.remembered_as, memory.widths, said(&memory.reset).as_str()), ("specimen-list-columns", diogenes_plan::PlannedWidthMemory::EndsWithTheWindow, "Reset Columns"));
}

/// 0056 section 5: each thing that would leave somebody without a pointer behind, and what notices.
#[test]
fn a_column_that_no_key_reaches_is_noticed() {
    let choose = GnomeCommand::Catalog(GnomeCatalogAction::ChooseColumns(SPECIMENS));
    let no_way_to_the_dialog = |plan: &mut GnomePlan| {
        in_the_primary_menu(plan).iter_mut().for_each(|section| section.items.to_mut().retain(|entry| entry.as_item().is_none_or(|item| item.command != choose)));
    };
    type Spoil<'a> = &'a dyn Fn(&mut GnomePlan);
    let spoil: [(&[&str], Spoil); 6] = [
        (&["C18"], &|plan| without(plan, GnomeCatalogAction::SortBy(SPECIMENS, COLUMN_SCAN_SIZE))),
        (&["C18"], &|plan| without(plan, GnomeCatalogAction::SortDirection(SPECIMENS, SortDirection::Descending))),
        (&["C18", "C19"], &no_way_to_the_dialog),
        (&["C18", "C19"], &|plan| list_mut(plan).chooser = None),
        (&["C18"], &|plan| list_mut(plan).columns.to_mut().retain(|column| column.column != COLUMN_COLLECTED)),
        (&["GNOME"], &|plan| list_mut(plan).column_memory.as_mut().unwrap().remembered_as = "side-pane-shown".into()),
    ];
    for (index, (properties, spoil)) in spoil.into_iter().enumerate() {
        let mut plan = plan();
        spoil(&mut plan);
        assert_eq!(failed_properties(&plan), properties, "{index}");
    }
}

#[test]
fn a_primary_menu_with_a_thirteenth_item_is_too_long() {
    let is_too_long = |plan: &GnomePlan| gnome_conformance(plan, &HERBARIUM_APP).iter().any(|failure| failure.problem.contains("twelve are allowed"));
    let mut plan = plan();
    assert!(is_too_long(&plan));
    in_the_primary_menu(&mut plan)[0].items.to_mut().pop();
    assert!(is_too_long(&plan), "thirteen");
    in_the_primary_menu(&mut plan)[0].items.to_mut().pop();
    assert!(!is_too_long(&plan), "twelve");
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
        let resolved = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan;
        let GnomePartRealisation::UtilityPane { several_selected, .. } = &resolved.windows.iter().flat_map(|window| window.parts.iter()).find(|part| part.part == PART_DETAILS).unwrap().realised_as else { panic!("no part with facts") };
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
    fn step(plan: &mut GnomePlan, of: JobCircumstance) -> &mut PlanJobLineStep {
        plan.job_presentation.row.line.steps.to_mut().iter_mut().find(|step| step.circumstance == of).unwrap()
    }
    for circumstance in JobCircumstance::ALL {
        let gone = format!("does not say what becomes of `{circumstance:?}`");
        assert_fails("C20", &gone, |plan| plan.job_presentation.row.line.steps.to_mut().retain(|step| step.circumstance != *circumstance));
        assert_fails("C20", &format!("does not say why `{circumstance:?}`"), |plan| step(plan, *circumstance).because = Because::Rule { rule: IdiomRuleId("gnome.job.row"), cites: "" });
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
    let told = |case| window.page_without_rows(case).unwrap().told().map(|told| render_label(told.title, HERBARIUM_APP.phrases));
    assert_eq!(told(EmptyListCase::DocumentIsEmpty).as_deref(), Some("Herbarium is Empty"));
    assert_eq!(told(EmptyListCase::FolderIsEmpty).as_deref(), Some("Folder is Empty"));
    assert_eq!(told(EmptyListCase::NothingFound).as_deref(), Some("No Results Found"));
    // Nobody waits for rows that never come.
    assert_eq!(told(EmptyListCase::NothingFoundInWhatWasRead), told(EmptyListCase::NothingFound));
    assert_eq!(told(EmptyListCase::NotAllWasRead), None);

    // A window without a list has nothing in place of its rows.
    let facts = plan.windows.iter().find(|window| window.scene == SCENE_PROPERTIES).unwrap();
    assert!(EmptyListCase::ALL.iter().all(|case| facts.page_without_rows(*case).is_none()));

    assert_fails("C20", "by `NotAllWasRead`, and the plan does not say why", |plan| {
        let nobody_knows = PlanTold::NotTold(Because::Authored { reason: "" });
        for part in plan.windows.to_mut()[0].parts.to_mut() {
            if let GnomePartRealisation::ColumnView(view) = &mut part.realised_as {
                view.empty.not_all_was_read = nobody_knows.clone();
            }
        }
    });
}

/// 0071 section 4. The words are for a screen reader: `␣` and `⟨U+200B⟩` are for the eye.
#[test]
fn what_is_hidden_in_a_name_is_said_by_kind_and_number() {
    let GnomeSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because } = plan().spelled_name;
    let words = [spoken, one_space, several_spaces, one_character, several_characters].map(|label| said(&label));
    assert_eq!(words, ["Spelled out: {parts}", "1 space", "{count} spaces", "character {number}", "{count} times character {number}"]);
    assert!(matches!(because, Because::Rule { rule: IdiomRuleId("gnome.collection.spells-out-what-is-hidden"), .. }), "{because:?}");

    assert_fails("C21", "it has no `{parts}`", |plan| plan.spelled_name.spoken = PlanLabel::platform("Something is hidden in it"));
    assert_fails("C21", "it has no `{count}`", |plan| plan.spelled_name.several_spaces = PlanLabel::platform("spaces"));
    assert_fails("C21", "it has no `{number}`", |plan| plan.spelled_name.one_character = PlanLabel::platform("a character"));
    assert_fails("C21", "it has no `{number}`", |plan| plan.spelled_name.several_characters = PlanLabel::platform("{count} characters"));
    assert_fails("GNOME", "say nothing", |plan| plan.spelled_name.one_space = PlanLabel::platform(""));
}
