//! The resolver, tried on the toy definition, which uses every kind of declaration
//! there is. What it makes of the archive manager is checked in under
//! `plans/windows/`.

#[path = "../../diogenes-plan/tests/platform_words/mod.rs"]
mod platform_words;
#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use std::borrow::Cow;

use diogenes_idiom_windows::{WindowsAuthoredFragment, WindowsIdiomRules, WindowsOverride, WindowsOverrideChange, resolve_windows, windows_conformance};
use diogenes_plan::windows::*;
use diogenes_plan::{Because, IdiomDiagnostic, IdiomResolution, IdiomRuleId, PlanCasing, PlanJobLineAnswer, PlanJobLineStep, PlanTold, PlanLabel, PlanMnemonicMarker, render_label, render_label_with_mnemonic, render_message};
use diogenes_ui_hints::DetailSubject;
use diogenes_ui_model::*;
use platform_words::{platform_words, said_only_of_archives, statements};
use toy::HERBARIUM_APP;
use toy::ids::*;

fn resolved(overrides: &[WindowsOverride]) -> IdiomResolution<WindowsPlan> {
    resolve_windows(&HERBARIUM_APP, &WindowsIdiomRules::STANDARD, overrides)
}

fn plan() -> WindowsPlan {
    resolved(&[]).plan
}

fn change(subject: DeclaredRef, supersedes: &'static str, change: WindowsOverrideChange) -> WindowsOverride {
    WindowsOverride { subject, supersedes: IdiomRuleId(supersedes), change, reason: "a test", cites: "a test" }
}

/// Something done to a value by a test, and what it is called.
type Change<T> = (&'static str, fn(&mut T));

fn of_action(action: HerbariumAction) -> DeclaredRef {
    DeclaredRef::Action(action.id())
}

fn action(plan: &WindowsPlan, id: ActionId) -> &WindowsActionPlan {
    plan.actions.iter().find(|action| action.placed.action == id).expect("the action is in the plan")
}

fn supplied(plan: &WindowsPlan, command: WindowsCatalogCommand) -> &WindowsCatalogCommandPlan {
    plan.catalog.iter().find(|supplied| supplied.command == command).expect("Windows supplies it in the plan")
}

fn said(label: &PlanLabel) -> String {
    render_label(label, HERBARIUM_APP.phrases)
}

/// A label with its access key marked by "&", as an `HMENU` has it.
fn marked(label: &PlanLabel, key: Option<WindowsAccessKey>) -> String {
    let label = PlanLabel { access_key: key.map(|key| key.0), ..label.clone() };
    render_label_with_mnemonic(&label, HERBARIUM_APP.phrases, PlanMnemonicMarker::Ampersand)
}

/// What a list of commands says, a "-" for each line.
fn commands(plan: &WindowsPlan, items: &[WindowsCommandBarItem]) -> String {
    let words = items.iter().map(|item| match item {
        WindowsCommandBarItem::Action(id) => marked(&action(plan, *id).label, action(plan, *id).placed.access_key),
        WindowsCommandBarItem::Catalog(command) => marked(&supplied(plan, *command).label, supplied(plan, *command).access_key),
        WindowsCommandBarItem::Menu(menu) => format!("{} >", marked(&menu.label, menu.access_key)),
        WindowsCommandBarItem::Separator => "-".to_owned(),
    });
    words.collect::<Vec<_>>().join(", ")
}

fn command_band(plan: &WindowsPlan) -> &WindowsCommandBandPlan {
    match &plan.scenes[0].frame.bands[0] {
        WindowsBandPlan::Commands(commands) => commands,
        other => panic!("the first band is {other:?}"),
    }
}

fn collection(plan: &WindowsPlan) -> &WindowsCollectionBandPlan {
    match &plan.scenes[0].frame.bands[1] {
        WindowsBandPlan::Collection(collection) => collection,
        other => panic!("the second band is {other:?}"),
    }
}

fn flyout(plan: &WindowsPlan) -> (String, String) {
    let flyout = collection(plan).context_flyout.as_ref().expect("an item has a context menu");
    (commands(plan, &flyout.primary), commands(plan, &flyout.secondary))
}

fn classic_menu_bar(plan: &WindowsPlan) -> Vec<(String, String)> {
    let menus = plan.scenes[0].frame.classic_menu_bar.iter().map(|menu| {
        let items = menu.items.iter().map(|item| match item {
            WindowsClassicMenuItem::Action { action: id, access_key } => marked(&action(plan, *id).label, *access_key),
            WindowsClassicMenuItem::Catalog { command, access_key } => marked(&supplied(plan, *command).label, *access_key),
            WindowsClassicMenuItem::Submenu { title, access_key, .. } => format!("{} >", marked(title, *access_key)),
            WindowsClassicMenuItem::Separator => "-".to_owned(),
        });
        let title = render_label_with_mnemonic(&menu.title, HERBARIUM_APP.phrases, PlanMnemonicMarker::Ampersand);
        (title, items.collect::<Vec<_>>().join(", "))
    });
    menus.collect()
}

fn part(plan: &WindowsPlan, id: PartId) -> &WindowsPartPlan {
    plan.scenes.iter().flat_map(|scene| scene.parts.iter()).find(|part| part.part == id).expect("the part is in the plan")
}

#[test]
fn the_toy_has_an_answer_for_everything_and_a_conformant_plan() {
    let resolution = resolved(&[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(windows_conformance(&resolution.plan, &HERBARIUM_APP), []);
}

#[test]
fn the_same_arguments_give_the_same_plan() {
    assert_eq!(plan(), plan());
}

#[test]
fn the_command_bar_has_what_matters_and_the_overflow_ends_with_exit() {
    let plan = plan();
    let band = command_band(&plan);
    assert_eq!(commands(&plan, &band.primary), "&Open…, -, &Add specimens…, -, &View, -, Ope&n recent, -, E&xport to…, -, &Sort >, &Details");
    assert_eq!(commands(&plan, &band.secondary), "Ne&w window, -, &Columns >, P&roperties, &Unlock…, -, S&how details, -, Se&ttings, A&bout Herbarium, -, &Exit");
}

/// "Lower goes into the overflow sooner", and what only matters if there is room has no
/// label.
#[test]
fn the_last_primary_command_leaves_first() {
    let plan = plan();
    let placed: Vec<_> = (plan.actions.iter())
        .filter_map(|action| match action.placed.placements.first() {
            Some(WindowsPlacement::CommandBarPrimary { label, dynamic_overflow_order }) => Some((action.placed.action, *label, *dynamic_overflow_order)),
            _ => None,
        })
        .collect();
    assert_eq!(
        placed,
        [
            (HerbariumAction::Open.id(), WindowsLabelPosition::Default, Some(7)),
            (HerbariumAction::OpenRecent.id(), WindowsLabelPosition::Collapsed, Some(4)),
            (HerbariumAction::AddSpecimens.id(), WindowsLabelPosition::Default, Some(6)),
            (HerbariumAction::ExportTo.id(), WindowsLabelPosition::Collapsed, Some(3)),
            (HerbariumAction::ViewSpecimen.id(), WindowsLabelPosition::Default, Some(5)),
        ],
    );
    // And after what Windows has at the end of the bar, the menu beside it (0056).
    let sort = command_band(&plan).primary.iter().find_map(|item| if let WindowsCommandBarItem::Menu(menu) = item { Some(menu) } else { None });
    assert_eq!(sort.map(|menu| (said(&menu.label), menu.dynamic_overflow_order)), Some(("Sort".to_owned(), Some(2))));
}

/// The definition lists what can be done to a selection; the flyout has what opens an
/// item in any case, and first.
#[test]
fn the_context_menu_has_everything_and_the_common_commands_in_a_row() {
    assert_eq!(flyout(&plan()), ("&Delete…".to_owned(), "&View, -, E&xport to…, &Export here".to_owned()));
}

#[test]
fn an_item_can_be_opened_from_its_menu_even_if_nothing_else_can_be_done_to_it() {
    let SceneDeclaration::Browser(mut browser) = HERBARIUM_APP.scenes[0] else { panic!("the first scene is a browser") };
    browser.collection.selection_actions = &[];
    let definition = AppDefinition { scenes: vec![SceneDeclaration::Browser(browser), HERBARIUM_APP.scenes[1]].leak(), ..HERBARIUM_APP };
    let plan = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]).plan;
    assert_eq!(flyout(&plan), (String::new(), "&View".to_owned()));
}

#[test]
fn the_classic_menu_bar_is_complete_and_in_the_standard_order() {
    let expected = [
        ("&File", "Ne&w window, &Open…, Ope&n recent, &Close, -, P&roperties, -, E&xit"),
        ("&Edit", "&Delete…, -, &Find"),
        ("&View", "S&how details, -, &Sort >, &Columns >, -, &Details"),
        ("He&rbarium", "&Add specimens…, &Unlock…"),
        ("&Specimen", "E&xport to…, &Export here, &View"),
        ("&Tools", "&Settings"),
        ("&Help", "&About Herbarium"),
    ];
    let menus = classic_menu_bar(&plan());
    assert_eq!(menus.iter().map(|(title, items)| (title.as_str(), items.as_str())).collect::<Vec<_>>(), expected);
}

#[test]
fn what_the_frame_has_a_control_for_has_only_keys() {
    let plan = plan();
    for id in [HerbariumAction::Close, HerbariumAction::Find] {
        let placed = &action(&plan, id.id()).placed;
        assert_eq!((&*placed.placements, placed.access_key), (&[WindowsPlacement::AcceleratorOnly][..], None));
        assert!(placed.accelerator.is_some());
    }
}

#[test]
fn only_keys_that_a_text_box_uses_yield_to_it() {
    let plan = plan();
    let yields = |id: HerbariumAction| action(&plan, id.id()).placed.accelerator.map(|keys| keys.yields_to_text_input);
    assert_eq!(yields(HerbariumAction::Discard), Some(true), "Delete");
    assert_eq!(yields(HerbariumAction::Open), Some(false), "Ctrl+O");
    assert_eq!(yields(HerbariumAction::Properties), Some(false), "Alt+Enter");
    // ⇧⌘A and Shift+Ctrl+A are taken on macOS and GNOME, and free here.
    assert_eq!(yields(HerbariumAction::AddSpecimens), Some(false), "Ctrl+Shift+A");
    assert_eq!(yields(HerbariumAction::Quit), None, "Alt+F4 is the system's");
}

/// 0018 left the words to the rules.
#[test]
fn the_status_band_counts_as_the_shell_does() {
    let plan = plan();
    let Some(WindowsBandPlan::Status(status)) = plan.scenes[0].frame.bands.last() else { panic!("the last band is not the status band") };
    assert_eq!((said(&status.items.one), said(&status.items.other)), ("{count} item".to_owned(), "{count} items".to_owned()));
    assert_eq!((said(&status.selected.one), said(&status.selected.other)), ("{count} item selected".to_owned(), "{count} items selected".to_owned()));
    assert_eq!(status.selected_total, Some(COLUMN_SCAN_SIZE));
}

#[test]
fn irreversible_destruction_is_asked_about_and_enter_does_not_do_it() {
    let plan = plan();
    let WindowsBeforeConsequence::Ask(prompt) = &plan.consequences[0].before else { panic!("nobody is asked") };
    assert_eq!(said(&prompt.heading), "Delete the selected specimens?");
    let buttons: Vec<_> = prompt.buttons.iter().map(|button| (said(&button.label), button.is_default, button.is_cancel)).collect();
    assert_eq!(buttons, [("Delete".to_owned(), false, false), ("Cancel".to_owned(), true, true)]);
}

#[test]
fn what_a_question_does_is_on_the_left_and_cancel_on_the_right() {
    let prompt = &plan().questions[0].prompt;
    let buttons: Vec<_> = prompt.buttons.iter().map(|button| (said(&button.label), button.is_default, button.is_cancel)).collect();
    assert_eq!(
        buttons,
        [("Keep as unknown".to_owned(), true, false), ("Drop specimens".to_owned(), false, false), ("Cancel".to_owned(), false, true)],
    );
}

// ---- when something is not offered, or cannot be ------------------------------------

/// 0015 D5: the thing is gone, and so is every entry in a list that named it.
#[test]
fn what_is_not_offered_here_leaves_no_trace() {
    let mut actions = HERBARIUM_APP.actions.to_vec();
    let discard = HerbariumAction::Discard.id();
    actions.iter_mut().filter(|action| action.id == discard).for_each(|action| action.offered_on = PlatformSet::ALL.without(Platform::Windows));
    let definition = AppDefinition { actions: actions.leak(), ..HERBARIUM_APP };
    assert_eq!(definition.problems().count(), 0);

    let resolution = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(windows_conformance(&resolution.plan, &definition), []);
    assert!(!format!("{:?}", resolution.plan).contains(r#"ActionId("discard")"#));
}

#[test]
fn an_app_without_a_window_is_reported() {
    let definition = AppDefinition { scenes: &[], ..HERBARIUM_APP };
    let resolution = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]);
    assert!(resolution.diagnostics.contains(&IdiomDiagnostic::NoWindow));
    assert!(!windows_conformance(&resolution.plan, &definition).is_empty());
}

/// Every table, robbed of its rows: a diagnostic for what it lacks, and no panic.
#[test]
fn a_missing_row_is_reported_and_not_made_up() {
    let emptied: [Change<WindowsIdiomRules>; 11] = [
        ("roles", |rules| rules.roles = Cow::Borrowed(&[])),
        ("glyphs", |rules| rules.glyphs = Cow::Borrowed(&[])),
        ("command_bar", |rules| rules.command_bar = Cow::Borrowed(&[])),
        ("classic_menus", |rules| rules.classic_menus = Cow::Borrowed(&[])),
        ("groups", |rules| rules.groups = Cow::Borrowed(&[])),
        ("housing", |rules| rules.housing = Cow::Borrowed(&[])),
        ("columns", |rules| rules.columns = Cow::Borrowed(&[])),
        ("column_widths", |rules| rules.column_widths = Cow::Borrowed(&[])),
        ("gathering", |rules| rules.gathering = Cow::Borrowed(&[])),
        ("consequences", |rules| rules.consequences = Cow::Borrowed(&[])),
        ("choices", |rules| rules.choices = Cow::Borrowed(&[])),
    ];
    for (table, empty) in emptied {
        let mut rules = WindowsIdiomRules::STANDARD;
        empty(&mut rules);
        let diagnostics = resolve_windows(&HERBARIUM_APP, &rules, &[]).diagnostics;
        assert!(diagnostics.iter().any(|diagnostic| matches!(diagnostic, IdiomDiagnostic::Unanswered { .. })), "without {table}: {diagnostics:?}");
    }
}

/// 0001 D3.1: "a caller who knows better can pass altered tables".
#[test]
fn an_altered_table_is_followed() {
    let mut rules = WindowsIdiomRules::STANDARD;
    rules.command_bar_labels.0 = WindowsCommandBarLabels::Bottom;
    let plan = resolve_windows(&HERBARIUM_APP, &rules, &[]).plan;
    assert_eq!(command_band(&plan).labels, WindowsCommandBarLabels::Bottom);
}

// ---- overrides -------------------------------------------------------------------------

/// The reason of an override is on what it changed, and nothing else has changed.
#[test]
fn an_override_moves_a_command_to_the_overflow() {
    let place = WindowsOverrideChange::Place(Cow::Borrowed(&[WindowsPlacement::CommandBarSecondary]));
    let resolution = resolved(&[change(of_action(HerbariumAction::OpenRecent), "windows.command-bar.if-room-without-label", place)]);
    assert_eq!(resolution.diagnostics, []);
    let plan = &resolution.plan;
    let band = command_band(plan);
    assert_eq!(commands(plan, &band.primary), "&Open…, -, &Add specimens…, -, &View, -, E&xport to…, -, &Sort >, &Details");
    assert_eq!(commands(plan, &band.secondary), "Ne&w window, -, &Columns >, P&roperties, &Unlock…, -, S&how details, Ope&n recent, -, Se&ttings, A&bout Herbarium, -, &Exit");
    let placed = &action(plan, HerbariumAction::OpenRecent.id()).placed;
    assert!(matches!(placed.because, Because::Override { supersedes: IdiomRuleId("windows.command-bar.if-room-without-label"), .. }));
    assert_eq!(windows_conformance(plan, &HERBARIUM_APP), []);
}

#[test]
fn an_override_reorders_on_every_surface() {
    let before = WindowsOverrideChange::Before(HerbariumAction::ViewSpecimen.id());
    let resolution = resolved(&[change(of_action(HerbariumAction::ExportTo), "windows.flyout.everything-that-can-be-done", before)]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(flyout(&resolution.plan).1, "E&xport to…, &View, -, &Export here");
}

#[test]
fn an_override_names_an_access_key_when_the_others_are_settled() {
    let key = WindowsOverrideChange::AccessKey(Some(WindowsAccessKey('P')));
    let resolution = resolved(&[change(of_action(HerbariumAction::Open), "windows.wording.access-keys", key)]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(action(&resolution.plan, HerbariumAction::Open.id()).placed.access_key, Some(WindowsAccessKey('P')));

    // One that somebody else has is the author's mistake, and is found.
    let taken = WindowsOverrideChange::AccessKey(Some(WindowsAccessKey('X')));
    let plan = resolved(&[change(of_action(HerbariumAction::Open), "windows.wording.access-keys", taken)]).plan;
    assert_eq!(failed_properties(&plan), ["WINDOWS"]);
}

#[test]
fn an_override_titles_the_menu_of_a_group() {
    let title = WindowsOverrideChange::Relabel(PlanLabel::platform("Plant"));
    let resolution = resolved(&[change(DeclaredRef::Group(GROUP_SPECIMEN), "windows.group.selection", title)]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(classic_menu_bar(&resolution.plan)[4].0, "&Plant");
}

#[test]
fn a_hand_written_part_says_so() {
    let nothing = WindowsOverrideChange::Authored(WindowsAuthoredFragment::Part(WindowsPartRealisation::NotRealisedHere));
    let resolution = resolved(&[change(DeclaredRef::Part(PART_DETAILS), "windows.part.detail-in-browser", nothing)]);
    assert_eq!(resolution.diagnostics, []);
    let part = part(&resolution.plan, PART_DETAILS);
    assert_eq!((&part.realised_as, part.because), (&WindowsPartRealisation::NotRealisedHere, Because::Authored { reason: "a test" }));
}

/// 0001 D5.2: overrides cannot rot silently.
#[test]
fn an_override_that_does_nothing_is_reported() {
    let subject = of_action(HerbariumAction::Open);
    let supersedes = IdiomRuleId("windows.command-bar.reachable-in-overflow");
    let elsewhere = change(subject, supersedes.0, WindowsOverrideChange::Place(Cow::Borrowed(&[])));
    assert_eq!(resolved(&[elsewhere]).diagnostics, [IdiomDiagnostic::OverrideDidNotApply { subject, supersedes }]);

    let supersedes = IdiomRuleId("windows.action.role-open");
    let same_keys = WindowsOverrideChange::Accelerator(action(&plan(), HerbariumAction::Open.id()).placed.accelerator);
    assert_eq!(resolved(&[change(subject, supersedes.0, same_keys)]).diagnostics, [IdiomDiagnostic::RedundantOverride { subject, supersedes }]);
}

#[test]
fn an_override_that_names_unwritten_words_is_reported() {
    let key = PhraseKey("nobody-wrote-this");
    let relabel = WindowsOverrideChange::Relabel(PlanLabel::phrase(key, PlanCasing::Sentence));
    let resolution = resolved(&[change(of_action(HerbariumAction::Open), "windows.action.role-open", relabel)]);
    assert_eq!(resolution.diagnostics, [IdiomDiagnostic::UndeclaredPhrase { key }]);
}

// ---- conformance ---------------------------------------------------------------------------

fn failed_properties(plan: &WindowsPlan) -> Vec<&'static str> {
    windows_conformance(plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect()
}

/// A check that cannot fail protects nothing: each property, broken on purpose.
#[test]
fn every_property_can_be_missed() {
    let spoil: [Change<WindowsPlan>; 17] = [
        ("C1", |plan| plan.empty_start.frame = SceneId("nowhere")),
        // "Exit" has no keys: out of the overflow, it is out of reach.
        ("C2", |plan| {
            let WindowsBandPlan::Commands(commands) = &mut plan.scenes.to_mut()[0].frame.bands.to_mut()[0] else { return };
            commands.secondary.to_mut().pop();
        }),
        ("C3", |plan| plan.scenes.to_mut()[0].frame.classic_menu_bar.to_mut().truncate(3)),
        ("C4", |plan| {
            let WindowsBeforeConsequence::Ask(prompt) = &mut plan.consequences.to_mut()[0].before else { return };
            prompt.buttons.to_mut()[0].is_default = true;
            prompt.buttons.to_mut()[1].is_default = false;
        }),
        ("C7", |plan| plan.gathering = Cow::Borrowed(&[])),
        ("C8", |plan| plan.consequences = Cow::Borrowed(&[])),
        ("C9", |plan| plan.automation.methods = Cow::Borrowed(&[])),
        ("C10", |plan| plan.scenes.to_mut()[0].parts.to_mut().truncate(1)),
        ("C11", |plan| plan.jobs.to_mut()[0].without_frame = Cow::Borrowed(&[])),
        ("C12", |plan| plan.questions = Cow::Borrowed(&[])),
        ("C12", |plan| plan.job_presentation.row.queued.at_once = PlanLabel::platform("")),
        ("C12", |plan| plan.job_presentation.row.queued.same_device = PlanLabel::platform("")),
        ("C12", |plan| plan.job_presentation.row.queued.unfinished = PlanLabel::platform("")),
        // One key twice; Delete taken from who is typing; one access key twice; an
        // action that is not where it says.
        ("WINDOWS", |plan| plan.actions.to_mut()[1].placed.accelerator = plan.actions[0].placed.accelerator),
        ("WINDOWS", |plan| {
            for keys in plan.actions.to_mut().iter_mut().filter_map(|action| action.placed.accelerator.as_mut()) {
                keys.yields_to_text_input = false;
            }
        }),
        ("WINDOWS", |plan| plan.actions.to_mut()[1].placed.access_key = plan.actions[0].placed.access_key),
        ("WINDOWS", |plan| plan.actions.to_mut()[0].placed.placements = Cow::Borrowed(&[])),
    ];
    for (property, spoil) in spoil {
        let mut plan = plan();
        spoil(&mut plan);
        assert!(failed_properties(&plan).contains(&property), "{property} did not notice: {:?}", failed_properties(&plan));
    }

    // C6 is the definition's to break.
    let definition = AppDefinition { app_actions: &[], ..HERBARIUM_APP };
    let plan = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]).plan;
    assert!(windows_conformance(&plan, &definition).iter().any(|failure| failure.property == "C6"));
}

/// 0021 item 2.
#[test]
fn whether_documents_may_share_a_window_decides_how_they_are_housed() {
    let apart = [DocumentKindDeclaration { window_sharing: DocumentWindowSharing::KeepApart, ..HERBARIUM_APP.documents[0] }];
    let apart = Box::leak(Box::new(apart));
    let kept_apart = AppDefinition { documents: apart, ..HERBARIUM_APP };
    let housed = |definition: &AppDefinition| {
        let plan = resolve_windows(definition, &WindowsIdiomRules::STANDARD, &[]).plan;
        plan.scenes[0].housing.clone().expect("the first scene is a browser's")
    };
    let shared = housed(&HERBARIUM_APP);
    assert_eq!(shared.housing, WindowsHousing::OneDocument);
    assert!(matches!(shared.because, Because::Rule { rule: IdiomRuleId("windows.window.one-document-for-now"), .. }), "{}", shared.because);
    assert_eq!(housed(&kept_apart).housing, WindowsHousing::OneDocument);
}

#[test]
fn a_window_of_documents_that_does_not_say_how_it_houses_them_does_not_conform() {
    let good = plan();
    let housing = good.scenes[0].housing.clone();
    for (scene, housing) in [(0, None), (1, housing)] {
        let mut plan = good.clone();
        assert!(plan.scenes[scene].housing != housing);
        plan.scenes.to_mut()[scene].housing = housing;
        let failures = windows_conformance(&plan, &HERBARIUM_APP);
        assert!(matches!(&failures[..], [failure] if failure.property == "C13"), "{failures:?}");
    }
}

/// 0020 item 1, 0024 item 3, 0031 item 3.2.
#[test]
fn a_document_that_cannot_be_read_is_told_of_in_an_info_bar_with_a_way_past() {
    let definition = toy::with_a_way_past();
    let resolution = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]);
    let plan = resolution.plan;
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(windows_conformance(&plan, &definition), []);

    let WindowsPartRealisation::Unreadable(bar) = &part(&plan, PART_UNREADABLE).realised_as else { panic!("{:?}", part(&plan, PART_UNREADABLE)) };
    assert_eq!((bar.button, bar.way_past), (Some(HerbariumAction::Open.id()), Some(OPEN_ANYWAY)));
    assert_ne!(bar.heading, bar.incomplete);
    let WindowsPartRealisation::InDoubt(bar) = &part(&plan, PART_IN_DOUBT).realised_as else { panic!("{:?}", part(&plan, PART_IN_DOUBT)) };
    assert_ne!(bar.message(ContentsDoubt::DescribedInMoreThanOneWay), bar.message(ContentsDoubt::OpenedThoughDamaged));

    let past = action(&plan, OPEN_ANYWAY);
    assert!(past.placed.placements.is_empty() && past.placed.access_key.is_some(), "it is on the bar and nowhere else, and has a letter there: {:?}", past.placed);
    assert!(!format!("{:?}", plan.scenes[0].frame).contains("open-anyway"));

    // Each of the three, taken away.
    let failures = |spoil: &dyn Fn(&mut Vec<WindowsPartPlan>)| {
        let mut plan = plan.clone();
        spoil(plan.scenes.to_mut()[0].parts.to_mut());
        windows_conformance(&plan, &definition).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    assert_eq!(failures(&|parts| parts.retain(|part| part.part != PART_IN_DOUBT)), ["C10"]);
    assert_eq!(failures(&|parts| parts.retain(|part| part.part != PART_UNREADABLE)), ["C2", "C10"]);
    assert_eq!(failures(&|parts| for part in parts {
        if let WindowsPartRealisation::Unreadable(bar) = &mut part.realised_as { bar.way_past = None }
    }), ["C2"]);

    let heading = change(DeclaredRef::Part(PART_UNREADABLE), "windows.part.unreadable", WindowsOverrideChange::Relabel(PlanLabel::platform("Not a herbarium")));
    let relabelled = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[heading]);
    assert_eq!(relabelled.diagnostics, []);
    assert!(matches!(&part(&relabelled.plan, PART_UNREADABLE).realised_as, WindowsPartRealisation::Unreadable(bar) if said(&bar.heading) == "Not a herbarium"));
}

/// 0027 item 3, C15: a notification alone is not sure to be seen. For a job that ends with its
/// document it is not asked for.
#[test]
fn a_job_that_outlives_its_window_has_a_place_that_is_sure_to_be_seen() {
    let serves_the_person = |job: &WindowsJobPlan| {
        let operation = HERBARIUM_APP.operations.iter().find(|operation| operation.id == job.operation).unwrap();
        matches!(operation.runs, OperationRuns::AsJob { serves: OperationJobServes::ThePerson, .. })
    };
    let mut plan = plan();
    let mut hidden = 0;
    for job in plan.jobs.to_mut() {
        job.without_frame = Cow::Borrowed(&[WindowsJobSurface::AppNotification]);
        hidden += usize::from(serves_the_person(job));
    }
    let failures = windows_conformance(&plan, &HERBARIUM_APP);
    assert!(hidden > 0 && failures.len() == hidden && failures.iter().all(|failure| failure.property == "C15"), "{failures:?}");
}

// ---- Exit and jobs ---------------------------------------------------------------------------

/// 0027 item 5.
#[test]
fn exit_closes_every_frame_and_asks_nothing() {
    let plan = plan();
    let exit = action(&plan, HerbariumAction::Quit.id());
    assert_eq!((said(&exit.label), exit.effect), ("Exit".to_owned(), WindowsActionEffect::CloseEveryFrame));
    assert!(matches!(exit.because, Because::Rule { rule: IdiomRuleId("windows.action.exit-closes-every-frame"), .. }), "{}", exit.because);
    assert_eq!(plan.quit_with_jobs, None);
}

/// 0027 Deferred 4: whether it should ask is open. It is one field of one row, and its question
/// comes with it.
#[test]
fn an_exit_that_ends_the_process_is_one_change_and_brings_its_question() {
    let mut rules = WindowsIdiomRules::STANDARD;
    let exit = rules.roles.to_mut().iter_mut().find(|row| row.effect == Some(WindowsActionEffect::CloseEveryFrame)).unwrap();
    exit.effect = Some(WindowsActionEffect::Quit);
    let resolution = resolve_windows(&HERBARIUM_APP, &rules, &[]);
    assert_eq!(resolution.diagnostics, []);
    let plan = resolution.plan;
    assert_eq!(windows_conformance(&plan, &HERBARIUM_APP), []);
    let asked = &plan.quit_with_jobs.as_ref().expect("the plan says how").prompt;
    assert_eq!(said(&asked.heading), "{app} still has an operation in progress");
    // Which one stands above the text, as it is declared: nobody makes a small letter (0051 section 4).
    assert_eq!(said(&plan.quit_with_jobs.as_ref().unwrap().about), "{activity} “{worked_on}”");
    let buttons: Vec<_> = asked.buttons.iter().map(|button| (said(&button.label), button.answer, button.is_default)).collect();
    assert_eq!(buttons, [("Stop and exit".to_owned(), WindowsPromptAnswer::Proceed, false), ("Cancel".to_owned(), WindowsPromptAnswer::Dismiss, true)]);

    // C15: without it, or with one that cannot be answered both ways.
    let failures = windows_conformance(&WindowsPlan { quit_with_jobs: None, ..plan.clone() }, &HERBARIUM_APP);
    assert!(matches!(&failures[..], [failure] if failure.property == "C15"), "{failures:?}");
    for left in [0, 1] {
        let mut plan = plan.clone();
        let prompt = &mut plan.quit_with_jobs.as_mut().unwrap().prompt;
        prompt.buttons = vec![prompt.buttons[left].clone()].into();
        assert!(failed_properties(&plan).contains(&"C15"), "{:?}", failed_properties(&plan));
    }
}

#[test]
fn a_job_shows_in_its_frame_or_else_in_one_of_its_own() {
    for job in plan().jobs.iter() {
        assert_eq!(*job.with_frame, [WindowsJobSurface::StatusBand, WindowsJobSurface::TaskbarProgress]);
        assert_eq!(*job.without_frame, [WindowsJobSurface::ProgressFrame, WindowsJobSurface::AppNotification]);
    }
}

/// Enter does what costs least, and Escape does not decide about a file (0028).
#[test]
fn a_running_job_asks_with_few_buttons_and_enter_and_escape_cost_nothing() {
    let WindowsJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead } = plan().job_questions;
    for (prompt, left, enter, escape) in [
        (&name_taken.prompt, name_taken.left, WindowsJobAnswer::Skip, None),
        (&name_taken_by_a_folder.prompt, name_taken.left, WindowsJobAnswer::Skip, None),
        (&password.prompt, password.left, WindowsJobAnswer::Unlock, Some(WindowsJobAnswer::KeepLocked)),
        (&entry_failed.prompt, entry_failed.left, WindowsJobAnswer::Skip, None),
        // Nothing is done yet that stopping would cost (0036 section 4).
        (&go_ahead.prompt, go_ahead.left, WindowsJobAnswer::StopJob, Some(WindowsJobAnswer::StopJob)),
    ] {
        assert!((1..=3).contains(&prompt.buttons.len()));
        let default: Vec<_> = prompt.buttons.iter().filter(|button| button.is_default).map(|button| button.answer).collect();
        let cancel: Vec<_> = prompt.buttons.iter().filter(|button| button.is_cancel).map(|button| button.answer).collect();
        assert_eq!((default, cancel), (vec![WindowsPromptAnswer::AnswerJob(enter)], escape.map(WindowsPromptAnswer::AnswerJob).into_iter().collect::<Vec<_>>()));
        assert_eq!(prompt.buttons.last().map(|button| button.answer), Some(WindowsPromptAnswer::AnswerJob(escape.unwrap_or(enter))), "what is safe is on the right");
        assert_eq!(left == WindowsJobQuestionLeft::SetsAside, escape.is_none());
    }
}

/// Each button of each of them, taken away; Enter on the one that replaces; one letter twice.
#[test]
fn a_question_of_a_job_that_cannot_be_answered_does_not_conform() {
    fn prompt(plan: &mut WindowsPlan, which: usize) -> &mut WindowsPromptPlan {
        let WindowsJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead } = &mut plan.job_questions;
        [&mut name_taken.prompt, &mut password.prompt, &mut entry_failed.prompt, &mut go_ahead.prompt, &mut name_taken_by_a_folder.prompt].into_iter().nth(which).unwrap()
    }
    for which in 0..5 {
        for button in 0..prompt(&mut plan(), which).buttons.len() {
            let mut plan = plan();
            prompt(&mut plan, which).buttons.to_mut().remove(button);
            assert!(failed_properties(&plan).contains(&"C12"), "question {which} without button {button}");
        }
    }
    let mut replaces = plan();
    let buttons = prompt(&mut replaces, 0).buttons.to_mut();
    (buttons[0].is_default, buttons[2].is_default) = (true, false);
    assert_eq!(failed_properties(&replaces), ["C4"]);

    let mut goes_ahead = plan();
    let buttons = prompt(&mut goes_ahead, 3).buttons.to_mut();
    (buttons[0].is_default, buttons[1].is_default) = (true, false);
    assert_eq!(failed_properties(&goes_ahead), ["C4"]);

    let mut one_letter_twice = plan();
    one_letter_twice.job_questions.name_taken.for_all.access_key = Some('S');
    assert_eq!(failed_properties(&one_letter_twice), ["WINDOWS", "WINDOWS"], "in the prompt about a folder as well");
}

/// 0008 amendment 60: a folder stays whatever is answered. And of any name that is taken the question says where, and which job asks.
#[test]
fn nothing_offers_to_replace_a_folder() {
    let asks = plan().job_questions;
    let answers: Vec<_> = asks.name_taken_by_a_folder.prompt.buttons.iter().map(|button| button.answer).collect();
    assert_eq!(answers, [WindowsJobAnswer::KeepBoth, WindowsJobAnswer::Skip].map(WindowsPromptAnswer::AnswerJob));
    assert_fails("C12", "offers to replace a folder", |plan| {
        let replace = plan.job_questions.name_taken.prompt.buttons[0].clone();
        plan.job_questions.name_taken_by_a_folder.prompt.buttons.to_mut().push(replace);
    });
    assert_fails("C12", "does not say in which folder", |plan| plan.job_questions.name_taken_by_a_folder.prompt.body = None);
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.name_taken.about = PlanLabel::platform("{activity}"));
}

/// 0028 item 9, each part broken once.
#[test]
fn a_question_of_a_job_that_cannot_be_left_does_not_conform() {
    let failures = |change: &dyn Fn(&mut WindowsPlan)| {
        let mut plan = plan();
        change(&mut plan);
        failed_properties(&plan)
    };
    fn buttons(plan: &mut WindowsPlan, which: usize) -> &mut Vec<WindowsPromptButton> {
        let WindowsJobQuestionsPlan { name_taken, name_taken_by_a_folder, password, entry_failed, go_ahead } = &mut plan.job_questions;
        [&mut name_taken.prompt, &mut password.prompt, &mut entry_failed.prompt, &mut go_ahead.prompt, &mut name_taken_by_a_folder.prompt].into_iter().nth(which).unwrap().buttons.to_mut()
    }
    fn button(plan: &mut WindowsPlan, which: usize, answer: WindowsJobAnswer) -> &mut WindowsPromptButton {
        buttons(plan, which).iter_mut().find(|button| button.answer == WindowsPromptAnswer::AnswerJob(answer)).unwrap()
    }
    // Escape on what decides about a file, said by the field as well.
    for (which, answer) in [
        (0, WindowsJobAnswer::Skip),
        (0, WindowsJobAnswer::KeepBoth),
        (0, WindowsJobAnswer::Replace),
        (2, WindowsJobAnswer::Skip),
        (2, WindowsJobAnswer::TryAgain),
        // And on what stops the job without saying "Cancel".
        (2, WindowsJobAnswer::StopJob),
    ] {
        let failed = failures(&|plan| {
            let WindowsJobQuestionsPlan { name_taken, entry_failed, .. } = &mut plan.job_questions;
            *[&mut name_taken.left, &mut entry_failed.left][which / 2] = WindowsJobQuestionLeft::PressesItsButton;
            button(plan, which, answer).is_cancel = true;
        });
        // What is said of a taken name is said of one that a folder has too.
        assert_eq!(failed, vec!["C12"; if which == 0 { 2 } else { 1 }], "{answer:?}");
    }
    // With that word it may, if an override wants it so.
    let stops = |plan: &mut WindowsPlan| {
        plan.job_questions.entry_failed.left = WindowsJobQuestionLeft::PressesItsButton;
        let stop = button(plan, 2, WindowsJobAnswer::StopJob);
        stop.is_cancel = true;
        stop.label = PlanLabel::platform("Cancel");
    };
    assert_eq!(failures(&stops), [""; 0]);
    // But not with a "Cancel" that Escape does not press.
    assert_eq!(failures(&|plan| button(plan, 2, WindowsJobAnswer::StopJob).label = PlanLabel::platform("Cancel")), ["C12"]);
    // The field and the buttons say different things, either way.
    assert_eq!(failures(&|plan| plan.job_questions.name_taken.left = WindowsJobQuestionLeft::PressesItsButton), ["C12", "C12"]);
    assert_eq!(failures(&|plan| plan.job_questions.password.left = WindowsJobQuestionLeft::SetsAside), ["C12"]);
    assert_eq!(failures(&|plan| button(plan, 3, WindowsJobAnswer::StopJob).label = PlanLabel::platform("Stop")), ["C12"]);
    // A doubt without one of its numbers, and one that is left.
    let unsaid = |text: &str| diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.to_owned().into() }, shows_final_full_stop: true };
    let words: [fn(&mut WindowsJobQuestionsPlan) -> &mut diogenes_plan::PlanMessage; 4] = [
        |asks| asks.go_ahead.prompt.body.as_mut().unwrap(),
        |asks| &mut asks.go_ahead.so_far.body,
        |asks| &mut asks.go_ahead.lacks_bytes.body,
        |asks| &mut asks.go_ahead.lacks_files.body,
    ];
    for (body, says) in words.into_iter().zip(["{worked_on} {item_count}", "{item_count} {folders}", "{worked_on} {destination} {needed}", "{worked_on} {needed} {free}"]) {
        assert_eq!(failures(&|plan| *body(&mut plan.job_questions) = unsaid(says)), ["C21"], "{says}");
    }
    assert!(failures(&|plan| plan.job_questions.go_ahead.left = WindowsJobQuestionLeft::SetsAside).contains(&"C12"));
    assert_eq!(failures(&|plan| plan.job_presentation.row.making_folders = PlanLabel::platform("Making folders: {done}")), ["C21"]);
    // Three can be left, and would never be seen again.
    assert_eq!(failures(&|plan| plan.job_presentation.row.answer = PlanLabel::platform("")), ["C12", "C12", "C12", "WINDOWS"]);
}

// ---- asking for a folder, keys, and what one glyph says ------------------------------------------

#[test]
fn a_folder_is_asked_for_by_what_is_then_done_there() {
    let plan = plan();
    let gathering = plan.gathering.iter().find(|gathering| gathering.action == HerbariumAction::ExportTo.id()).unwrap();
    let [WindowsGatheringStep::FileDialog(dialog)] = &*gathering.steps else { panic!("{:?}", gathering.steps) };
    assert_eq!((dialog.mode, said(&dialog.title), said(&dialog.accept_label)), (WindowsFileDialogMode::PickFolder, "Export to".to_owned(), "Export".to_owned()));
    // Where the files go is worked out from the document, so the dialog begins there every time.
    assert_eq!(dialog.initial_folder, WindowsInitialFolder::Imposed);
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
    let plan = resolve_windows(&with_another_verb(), &WindowsIdiomRules::STANDARD, &[]).plan;
    let gathering = plan.gathering.iter().find(|gathering| gathering.action == HerbariumAction::Unlock.id()).unwrap();
    let [WindowsGatheringStep::Form(WindowsFormPlan { heading, accept_label, .. })] = &*gathering.steps else { panic!("{:?}", gathering.steps) };
    assert_eq!((said(heading), said(accept_label)), ("Unlock".to_owned(), "Add".to_owned()));
}

/// The toy, with one action changed.
fn with(action: HerbariumAction, change: impl Fn(&mut ActionNaming)) -> AppDefinition {
    let mut actions = HERBARIUM_APP.actions.to_vec();
    change(&mut actions.iter_mut().find(|declared| declared.id == action.id()).unwrap().naming);
    AppDefinition { actions: actions.leak(), ..HERBARIUM_APP }
}

/// Ctrl+E is Explorer's search box. The plan says so, and the action has its letter.
#[test]
fn keys_that_are_taken_are_not_given_away_and_the_plan_says_who_has_them() {
    let definition = with(HerbariumAction::AddSpecimens, |naming| {
        let ActionNaming::Named { shortcut: Some(shortcut), .. } = naming else { panic!("the toy wishes for keys") };
        (shortcut.shift, shortcut.key) = (false, diogenes_ui_hints::ShortcutKey::Character('e'));
    });
    let plan = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]).plan;
    let add = action(&plan, HerbariumAction::AddSpecimens.id());
    assert_eq!(add.placed.accelerator, None);
    let Because::Rule { rule: IdiomRuleId("windows.action.shortcut-is-taken"), cites } = add.because else { panic!("{}", add.because) };
    assert!(cites.contains("\"Select the search box\""), "{cites}");
    assert_eq!(add.placed.access_key, Some(WindowsAccessKey('A')));
}

#[test]
fn a_glyph_that_is_there_twice_has_its_words_both_times() {
    let ActionNaming::Named { icon: added, .. } = HERBARIUM_APP.actions.iter().find(|action| action.id == HerbariumAction::AddSpecimens.id()).unwrap().naming else {
        panic!("the toy names it itself")
    };
    let definition = with(HerbariumAction::ExportTo, |naming| {
        let ActionNaming::Named { icon, .. } = naming else { panic!("the toy names it itself") };
        *icon = added;
    });
    let label = |plan: &WindowsPlan, id: HerbariumAction| match action(plan, id.id()).placed.placements[0] {
        WindowsPlacement::CommandBarPrimary { label, .. } => label,
        other => panic!("it is {other:?}"),
    };
    assert_eq!(label(&plan(), HerbariumAction::ExportTo), WindowsLabelPosition::Collapsed);

    let mut plan = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]).plan;
    assert_eq!(windows_conformance(&plan, &definition), []);
    assert_eq!(label(&plan, HerbariumAction::ExportTo), WindowsLabelPosition::Default);
    let because = action(&plan, HerbariumAction::ExportTo.id()).placed.because;
    assert!(matches!(because, Because::Rule { rule: IdiomRuleId("windows.command-bar.one-glyph-once-without-words"), .. }), "{because}");
    assert_eq!(label(&plan, HerbariumAction::OpenRecent), WindowsLabelPosition::Collapsed, "nothing else looks like it");

    // Without its words after all.
    let export = plan.actions.to_mut().iter_mut().find(|action| action.placed.action == HerbariumAction::ExportTo.id()).unwrap();
    let WindowsPlacement::CommandBarPrimary { label, .. } = &mut export.placed.placements.to_mut()[0] else { return };
    *label = WindowsLabelPosition::Collapsed;
    let failures = windows_conformance(&plan, &definition);
    assert!(matches!(&failures[..], [failure] if failure.property == "WINDOWS" && failure.problem.contains("export-to")), "{failures:?}");
}

/// 0030 item 4: with the name that a job which failed has, one button that is no way back, and of many only some.
#[test]
fn a_refusal_is_told_in_the_words_of_a_failed_job() {
    let plan = plan();
    let told = &plan.refusals;
    assert_eq!(told.one, plan.job_presentation.ended.failed);
    assert_eq!((said(&told.one).as_str(), said(&told.close).as_str(), told.lines), ("{activity} “{worked_on}” has failed", "Close", 3));
    assert!(matches!(told.because, Because::Rule { rule: IdiomRuleId(id), .. } if id.starts_with("windows.refusal.")), "{}", told.because);
    let mut rules = WindowsIdiomRules::STANDARD;
    rules.refusals.node.lines = 7;
    assert_eq!(resolve_windows(&HERBARIUM_APP, &rules, &[]).plan.refusals.lines, 7, "a caller who knows better may say so");
}

#[test]
fn a_refusal_that_looks_like_a_question_does_not_conform() {
    let failures = |change: &dyn Fn(&mut WindowsRefusalsPlan)| {
        let mut plan = plan();
        change(&mut plan.refusals);
        windows_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    let words = PlanLabel::platform;
    assert_eq!(failures(&|_| ()), [""; 0]);
    // It asks, or offers to call off what is not going on.
    assert_eq!(failures(&|told| told.other = words("Try Again?")), ["C16"]);
    assert_eq!(failures(&|told| told.close = words("Cancel")), ["C16"]);
    // It has no way out, or does not say what was not done, or why, or how much of it.
    assert_eq!(failures(&|told| told.close = words("")), ["C16", "WINDOWS"], "and a button without a word is wrong anywhere");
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
    let offered: Vec<_> = HERBARIUM_APP.settings.offered_on(Platform::Windows).map(|declared| declared.id).collect();
    assert_eq!(planned, offered, "every one, also those that no page shows, in the order declared");

    let failures = |change: &dyn Fn(&mut Vec<SettingDefaultPlan>)| {
        let mut plan = plan.clone();
        change(plan.setting_defaults.to_mut());
        windows_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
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

/// 0048 section 2: the declared default is `false`, and nobody on Windows would expect that.
#[test]
fn a_setting_with_a_role_is_what_people_are_used_to() {
    let definition = with_a_known_setting();
    let default = |rules: &WindowsIdiomRules, overrides: &[WindowsOverride]| {
        let resolution = resolve_windows(&definition, rules, overrides);
        (resolution.plan.setting_defaults[0].clone(), resolution.diagnostics)
    };
    let (standard, diagnostics) = default(&WindowsIdiomRules::STANDARD, &[]);
    assert_eq!((standard.value, diagnostics), (ParamConstant::Flag(true), vec![]));
    let Because::Rule { rule: IdiomRuleId("windows.setting.folders-before-files"), cites } = standard.because else { panic!("{}", standard.because) };
    assert!(cites.contains("Microsoft documents no default"), "{cites}");

    // A platform on which nothing was found has a row all the same, which says where it was looked for.
    let mut without_a_habit = WindowsIdiomRules::STANDARD;
    without_a_habit.setting_roles.to_mut()[0].default = None;
    let (declared, _) = default(&without_a_habit, &[]);
    assert_eq!((declared.value, declared.because), (ParamConstant::Flag(false), standard.because));
    without_a_habit.setting_roles.to_mut().clear();
    assert!(matches!(default(&without_a_habit, &[]).1[..], [IdiomDiagnostic::Unanswered { .. }]));

    // An app that knows better, one that agrees, and one that names a rule which does not decide it.
    let subject = DeclaredRef::Setting(SETTING_WITH_NOTES.id());
    let set = |rule, value| change(subject, rule, WindowsOverrideChange::SettingDefault(ParamConstant::Flag(value)));
    let (known_better, diagnostics) = default(&WindowsIdiomRules::STANDARD, &[set("windows.setting.folders-before-files", false)]);
    assert_eq!((known_better.value, diagnostics), (ParamConstant::Flag(false), vec![]));
    assert!(matches!(known_better.because, Because::Override { .. }));
    assert!(matches!(default(&WindowsIdiomRules::STANDARD, &[set("windows.setting.folders-before-files", true)]).1[..], [IdiomDiagnostic::RedundantOverride { .. }]));
    assert!(matches!(default(&WindowsIdiomRules::STANDARD, &[set("windows.setting.default-as-declared", false)]).1[..], [IdiomDiagnostic::OverrideDidNotApply { .. }]));
}

/// 0065 section 3, each way once: a name that there is not, one that nobody fills there beside the right one, and none where one has to be.
#[test]
fn a_text_with_other_arguments_than_its_slot_does_not_conform() {
    assert_eq!(
        failures_with(|plan| plan.job_presentation.ended.completed = PlanLabel::platform("{activity} “{workedon}” failed")),
        ["C21: the title of a job that is done says “{activity} “{workedon}” failed”: `{workedon}` is no argument: a person would see the braces; it has no `{worked_on}`, which is the name of what an operation works on, or was to; it may have `{worked_on}`, `{activity}`"],
    );
    assert_eq!(
        failures_with(|plan| plan.job_presentation.progress_frame.caption_of_a_known_total = PlanLabel::platform("{percent}% of {total}")),
        ["C21: the caption of the frame of jobs whose total is known says “{percent}% of {total}”: nobody fills `{total}` there; it may have `{percent}`"],
    );
    assert_eq!(
        failures_with(|plan| plan.job_presentation.report.heading = PlanLabel::platform("Details")),
        ["C21: what stands over the report of a job says “Details”: it has no `{worked_on}`, which is the name of what an operation works on, or was to"],
    );
}

/// What of a plan with one thing changed does not conform: the properties, and what is said of them.
fn failures_with(change: impl Fn(&mut WindowsPlan)) -> Vec<String> {
    let mut plan = plan();
    change(&mut plan);
    windows_conformance(&plan, &HERBARIUM_APP).iter().map(ToString::to_string).collect()
}

fn assert_fails(property: &str, says: &str, change: impl Fn(&mut WindowsPlan)) {
    let failures = failures_with(change);
    assert!(failures.len() == 1 && failures[0].starts_with(&format!("{property}: ")) && failures[0].contains(says), "{property}, “{says}”: {failures:#?}");
}

fn settings(plan: &mut WindowsPlan) -> &mut WindowsSettingsPlan {
    plan.settings.as_mut().expect("the toy has an action that shows its settings")
}

/// 0045 section 7; 0002 D6.2.
#[test]
fn settings_are_cards_in_a_frame() {
    let plan = plan();
    let settings = plan.settings.as_ref().expect("the toy has an action that shows its settings");
    assert_eq!((settings.taken, said(&settings.caption).as_str()), (WindowsSettingsTaken::AtOnce, "Settings"));
    let [page] = &settings.pages[..] else { panic!("{:?}", settings.pages) };
    assert_eq!(page.title, None, "one page needs no title: the caption says enough");
    let rows: Vec<Vec<_>> = page.groups.iter().map(|group| group.rows.iter().map(|row| (row.setting, said(&row.header), &row.control)).collect()).collect();
    let [scans, others] = &rows[..] else { panic!("{rows:?}") };
    assert_eq!(scans[..], [
        (SETTING_RESOLUTION.id(), "Resolution".to_owned(), &WindowsSettingControl::NumberBox),
        (SETTING_WITH_NOTES.id(), "Include field notes".to_owned(), &WindowsSettingControl::ToggleSwitch),
    ]);
    assert!(matches!(others[0], (SETTING_CONTENT, _, WindowsSettingControl::ComboBox { choices }) if choices.len() == 2), "{others:?}");
    assert!(matches!(others[1], (SETTING_FOLDER, _, WindowsSettingControl::FolderButton { choose, .. }) if said(choose) == "Choose folder…"), "{others:?}");
    assert!(matches!(others[2], (SETTING_CAPTION, _, WindowsSettingControl::TextBox)));
    assert!(rows.iter().flatten().all(|(setting, _, _)| *setting != SETTING_TRUSTED_SOURCES), "one that no page shows is in none");

    let mut keys: Vec<_> = page.groups.iter().flat_map(|group| group.rows.iter()).map(|row| row.header.access_key).collect();
    keys.sort_unstable();
    keys.dedup();
    assert!(keys.len() == 5 && !keys.contains(&None), "each has a letter of its own: {keys:?}");

    // A frame that nothing shows is none.
    let actions: Vec<_> = HERBARIUM_APP.actions.iter().filter(|action| action.effect != ActionEffect::Presents(Presentable::Settings)).copied().collect();
    let without = AppDefinition { actions: actions.leak(), ..HERBARIUM_APP };
    assert_eq!(resolve_windows(&without, &WindowsIdiomRules::STANDARD, &[]).plan.settings, None);

    // With two pages each has its title.
    let another = SettingsPageDeclaration { id: SettingsPageId("another"), groups: &HERBARIUM_APP.settings.pages[0].groups[1..], ..HERBARIUM_APP.settings.pages[0] };
    let pages = vec![SettingsPageDeclaration { groups: &HERBARIUM_APP.settings.pages[0].groups[..1], ..HERBARIUM_APP.settings.pages[0] }, another].leak();
    let two = AppDefinition { settings: SettingsDeclaration { pages, ..HERBARIUM_APP.settings }, ..HERBARIUM_APP };
    let titles: Vec<_> = resolve_windows(&two, &WindowsIdiomRules::STANDARD, &[]).plan.settings.unwrap().pages.iter().map(|page| page.title.as_ref().map(said)).collect();
    assert_eq!(titles, [Some("Exporting".to_owned()), Some("Exporting".to_owned())]);

    let mut rules = WindowsIdiomRules::STANDARD;
    rules.setting_rows.to_mut().retain(|row| row.kind != diogenes_idiom_windows::rules::WindowsSettingKind::Flag);
    let resolution = resolve_windows(&HERBARIUM_APP, &rules, &[]);
    assert!(matches!(resolution.diagnostics[..], [IdiomDiagnostic::Unanswered { .. }]), "{:?}", resolution.diagnostics);
}

#[test]
fn a_frame_that_leaves_out_a_setting_does_not_conform() {
    fn rows(plan: &mut WindowsPlan, group: usize) -> &mut Vec<WindowsSettingRowPlan> {
        settings(plan).pages.to_mut()[0].groups.to_mut()[group].rows.to_mut()
    }
    assert_eq!(failures_with(|_| ()), [""; 0]);
    assert_fails("WINDOWS", "has no frame for them", |plan| plan.settings = None);
    assert_fails("WINDOWS", "no action shows it", |plan| plan.actions.to_mut().iter_mut().filter(|action| action.effect == WindowsActionEffect::ShowSettings).for_each(|action| action.effect = WindowsActionEffect::StoreOnly));
    assert_fails("WINDOWS", "`export-with-notes` is on a page and has 0 rows", |plan| drop(rows(plan, 0).remove(1)));
    assert_fails("WINDOWS", "`export-with-notes` is on a page and has 2 rows", |plan| {
        let mut again = rows(plan, 0)[1].clone();
        again.header.access_key = None;
        rows(plan, 1).push(again);
    });
    assert_fails("WINDOWS", "the frame for settings have the access key", |plan| rows(plan, 0)[1].header.access_key = rows(plan, 0)[0].header.access_key);
    assert_fails("WINDOWS", "cannot be set to all that it can be", |plan| rows(plan, 0)[1].control = WindowsSettingControl::TextBox);
    assert_fails("WINDOWS", "cannot be set to all that it can be", |plan| {
        let WindowsSettingControl::ComboBox { choices } = &mut rows(plan, 1)[0].control else { panic!("a choice is a combo box") };
        choices.to_mut().truncate(1);
    });
    assert_fails("WINDOWS", "`trusted-sources`, which is on no page", |plan| {
        let mut of_none = WindowsSettingRowPlan { setting: SETTING_TRUSTED_SOURCES, ..rows(plan, 1)[2].clone() };
        of_none.header.access_key = None;
        rows(plan, 1).push(of_none);
    });
    assert_fails("WINDOWS", "say nothing", |plan| settings(plan).caption = PlanLabel::platform(""));
}

/// 0047 item 9.
#[test]
fn a_filter_ignores_case_and_the_list_says_why_it_is_empty() {
    let plan = plan();
    let WindowsPartRealisation::SearchBox { ignoring_case, nothing_found, .. } = &part(&plan, PART_FILTER).realised_as else { panic!("{:?}", part(&plan, PART_FILTER)) };
    assert!(ignoring_case);
    assert_ne!(nothing_found.text, collection(&plan).empty.folder_is_empty.told().unwrap().text, "that a filter finds nothing is not that there is nothing");

    let mut rules = WindowsIdiomRules::STANDARD;
    rules.filter.ignoring_case = false;
    let exact = resolve_windows(&HERBARIUM_APP, &rules, &[]).plan;
    assert!(matches!(part(&exact, PART_FILTER).realised_as, WindowsPartRealisation::SearchBox { ignoring_case: false, .. }), "it is the rule that says it");
}

/// 0025 item 4.4: Windows' own command, at the end of the bar and in the classic menus, and the first to leave.
#[test]
fn a_details_pane_can_be_shown_and_hidden() {
    const TOGGLE: WindowsCommandBarItem = WindowsCommandBarItem::Catalog(WindowsCatalogCommand::ToggleDetailsPane);
    let plan = plan();
    assert!(matches!(&part(&plan, PART_DETAILS).realised_as, WindowsPartRealisation::DetailsPane { shown_at_first: false, several_selected: Some(several_selected), .. } if said(several_selected) == "{count} items selected"));
    let toggle = supplied(&plan, WindowsCatalogCommand::ToggleDetailsPane);
    assert_eq!(command_band(&plan).primary.last(), Some(&TOGGLE));
    assert_eq!(toggle.placements[..], [WindowsPlacement::CommandBarPrimary { label: WindowsLabelPosition::Default, dynamic_overflow_order: Some(1) }]);
    assert_eq!(toggle.accelerator.map(|keys| (keys.chord.alt, keys.chord.shift, keys.chord.control, keys.chord.key)), Some((true, true, false, WindowsVirtualKey::character('P'))));

    fn band(plan: &mut WindowsPlan) -> &mut WindowsCommandBandPlan {
        match &mut plan.scenes.to_mut()[0].frame.bands.to_mut()[0] {
            WindowsBandPlan::Commands(commands) => commands,
            other => panic!("the first band is {other:?}"),
        }
    }
    let failures = failures_with(|plan| band(plan).primary.to_mut().retain(|item| *item != TOGGLE));
    assert!(failures.len() == 2 && failures[0].contains("its placements say so and no frame has it there") && failures[1].contains("no command shows and hides it"), "{failures:#?}");
    assert_fails("WINDOWS", "and no pane", |plan| plan.scenes.to_mut()[0].parts.to_mut().iter_mut().filter(|part| part.part == PART_DETAILS).for_each(|part| part.realised_as = WindowsPartRealisation::NotRealisedHere));
    assert_fails("C3", "ToggleDetailsPane is in no classic menu", |plan| plan.scenes.to_mut()[0].frame.classic_menu_bar.to_mut().iter_mut().for_each(|menu| {
        menu.items.to_mut().retain(|item| !matches!(item, WindowsClassicMenuItem::Catalog { command: WindowsCatalogCommand::ToggleDetailsPane, .. }));
    }));
    let failures = failures_with(|plan| plan.catalog.to_mut().retain(|supplied| supplied.command != WindowsCatalogCommand::ToggleDetailsPane));
    assert!(failures.len() == 1 && failures[0].contains("the plan does not say what that is"), "{failures:#?}");

    // Without facts beside the list there is none.
    let scenes = HERBARIUM_APP.scenes.iter().map(|scene| match *scene {
        SceneDeclaration::Browser(browser) => SceneDeclaration::Browser(BrowserSceneDeclaration { detail: None, ..browser }),
        sheet => sheet,
    });
    let without = AppDefinition { scenes: scenes.collect::<Vec<_>>().leak(), ..HERBARIUM_APP };
    let plan = resolve_windows(&without, &WindowsIdiomRules::STANDARD, &[]).plan;
    assert!(!format!("{plan:?}").contains("ToggleDetailsPane"));
}

/// 0021 item 5: first in the overflow and in File, with Ctrl+N unless the app makes something new itself.
#[test]
fn a_new_window_can_be_opened_with_control_n() {
    let new_window = |definition: &AppDefinition| resolve_windows(definition, &WindowsIdiomRules::STANDARD, &[]).plan.catalog.iter().find(|supplied| supplied.command == WindowsCatalogCommand::NewWindow).cloned();
    let toy = new_window(&HERBARIUM_APP).expect("the toy has a browser");
    assert_eq!(toy.placements[..], [WindowsPlacement::CommandBarSecondary]);
    let keys = toy.accelerator.expect("nothing else has them");
    assert_eq!((keys.chord, keys.yields_to_text_input), (WindowsKeyChord { control: true, shift: false, alt: false, key: WindowsVirtualKey::character('n') }, false));

    let mut actions = HERBARIUM_APP.actions.to_vec();
    actions[0].naming = ActionNaming::Standard(diogenes_ui_hints::StandardActionRole::New);
    let makes_new = AppDefinition { actions: actions.leak(), ..HERBARIUM_APP };
    let new = new_window(&makes_new).expect("it has a browser too");
    assert_eq!(new.accelerator, None);
    assert_eq!(windows_conformance(&resolve_windows(&makes_new, &WindowsIdiomRules::STANDARD, &[]).plan, &makes_new), []);

    assert_fails("WINDOWS", "two commands have the keys", |plan| plan.actions.to_mut()[0].placed.accelerator = plan.catalog[0].accelerator);
    assert_fails("WINDOWS", "have the access key", |plan| plan.catalog.to_mut()[0].access_key = plan.actions[0].placed.access_key);

    // An app that only shows facts has no window to be without a document.
    let sheets: Vec<_> = HERBARIUM_APP.scenes.iter().filter(|scene| matches!(scene, SceneDeclaration::FactSheet(_))).copied().collect();
    assert_eq!(new_window(&AppDefinition { scenes: sheets.leak(), ..HERBARIUM_APP }), None);
}

/// Several of them can be open, and Microsoft's guide says how each is called.
#[test]
fn the_properties_say_whose_they_are() {
    let plan = plan();
    let scene = plan.scenes.iter().find(|scene| scene.scene == SCENE_PROPERTIES).unwrap();
    assert!(matches!(&scene.caption, WindowsCaption::Fixed(caption) if said(caption) == "{document} Properties"), "{:?}", scene.caption);
}

/// 0047 item 3: the setting is in force, and only could not be saved.
#[test]
fn a_setting_that_was_not_saved_is_not_called_not_done() {
    assert_eq!(said(&plan().refusals.settings_not_saved), "Settings not saved");
    assert_fails("C16", "could not be saved", |plan| plan.refusals.settings_not_saved = plan.refusals.other.clone());
    assert_fails("C16", "tells and does not ask", |plan| plan.refusals.settings_not_saved = PlanLabel::platform("Save settings?"));
}

/// 0033 sections 4 and 5.
#[test]
fn an_end_that_does_not_say_how_many_does_not_conform() {
    fn ended(plan: &mut WindowsPlan) -> &mut WindowsJobEndingWords {
        &mut plan.job_presentation.ended
    }
    // Each class, with one in place of several and the other way round.
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).left_out_many = ended(plan).left_out_one.clone());
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).left_incomplete_many = ended(plan).left_incomplete_one.clone());
    assert_fails("WINDOWS", "have another name", |plan| ended(plan).called_otherwise_one = ended(plan).called_otherwise_many.clone());
    assert_fails("WINDOWS", "were kept as chosen", |plan| ended(plan).kept_as_chosen_one = ended(plan).kept_as_chosen_many.clone());
    assert_fails("C21", "it has no `{count}`", |plan| ended(plan).in_place_many = ended(plan).in_place_some.clone());
    assert_fails("C21", "nobody knows how many they are says “{count} items", |plan| ended(plan).in_place_some = ended(plan).in_place_many.clone());
    assert_fails("WINDOWS", "told apart", |plan| ended(plan).in_place_perhaps = ended(plan).in_place_some.clone());
    let report = |plan: &mut WindowsPlan, change: &dyn Fn(&mut WindowsJobReportPlan)| change(&mut plan.job_presentation.report);
    assert_fails("C21", "it has no `{count}`", |plan| report(plan, &|report| report.not_named_many = report.not_named_one.clone()));
    assert_fails("C21", "it has no `{name}`", |plan| report(plan, &|report| report.now_called = report.not_named_one.clone()));
    assert_fails("C21", "it has no `{worked_on}`", |plan| report(plan, &|report| report.heading = PlanLabel::platform("Details")));
    assert_fails("WINDOWS", "say nothing", |plan| plan.job_presentation.row.close = PlanLabel::platform(""));
}

/// "Extracting 1 items" is what this is for.
#[test]
fn a_question_whether_to_go_ahead_with_one_thing_has_words_for_it() {
    let asks = |plan: &mut WindowsPlan, change: &dyn Fn(&mut WindowsGoAheadPlan)| change(&mut plan.job_questions.go_ahead);
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.body_of_one = asks.prompt.body.clone().unwrap()));
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.so_far.body_of_one = None));
    assert_fails("C12", "where it is one", |plan| asks(plan, &|asks| asks.lacks_files.body_of_one = Some(asks.lacks_files.body.clone())));
}

/// 0051 section 6. The herbarium holds no archive and extracts nothing, so whatever says so here is a rule that took one app's
/// words for the platform's. Its plans had such sentences for days, and nobody noticed.
#[test]
fn the_rules_say_nothing_that_only_an_archive_manager_could() {
    let mut words = platform_words(&plan());
    // The question before quitting is no part of this plan, because nothing on Windows quits with a job undone.
    words.extend(platform_words(&WindowsIdiomRules::STANDARD.quit_with_jobs.node));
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
    let stated = statements(&WindowsIdiomRules::STANDARD);
    assert!(stated.len() > 80, "this reads the whole table, and found {} statements", stated.len());
    // What File Explorer does is the reason for this one, which stands for more than one row.
    let about_another_app = ["Every document has a window of its own for now, because tabs, in which File Explorer browses archives,"];
    let (of_another, ours): (Vec<_>, Vec<_>) = said_only_of_archives(&stated).into_iter().partition(|says| about_another_app.iter().any(|begins| says.starts_with(begins)));
    assert_eq!(ours, Vec::<&String>::new());
    assert!(about_another_app.iter().all(|begins| of_another.iter().any(|says| says.starts_with(begins))), "one is listed here and stated nowhere: {of_another:?}");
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
            (HerbariumOperation::AddSpecimens.id(), says("Add anyway", Some('A'))),
            (HerbariumOperation::Export.id(), says("Export anyway", Some('E'))),
            (HerbariumOperation::Discard.id(), None),
        ],
    );
    assert_eq!(said(&as_ruled.job_questions.go_ahead.about), "{activity} “{worked_on}”");

    let tells = |text: &'static str| diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: true };
    assert_fails("C12", "has to say `{go_on}`", |plan: &mut WindowsPlan| plan.job_questions.go_ahead.prompt.buttons.to_mut()[0].label = PlanLabel::platform("Extract anyway"));
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.go_ahead.about = PlanLabel::platform("“{worked_on}”"));
    assert_fails("C21", "what says which job asks", |plan| plan.job_questions.go_ahead.about = PlanLabel::platform("{activity}"));
    assert_fails("C12", "into its own words", |plan| plan.job_questions.go_ahead.lacks_bytes.heading = PlanLabel::platform("{activity} Without Enough Space?"));
    assert_fails("C12", "into its own words", |plan| plan.job_questions.go_ahead.lacks_files.body = tells("{activity} makes {needed} files, and “{destination}” has room for {free}."));
    assert_fails("C12", "nothing says what the button for that is called", |plan| plan.jobs.to_mut()[1].go_on = None);
    assert_fails("C12", "never asks whether to go ahead", |plan| plan.jobs.to_mut()[0].go_on = Some(PlanLabel::platform("Open anyway")));
}

// ---- columns by keys (0056) --------------------------------------------------------------

fn command_menu<'a>(items: &'a [WindowsCommandBarItem], title: &str) -> &'a WindowsCommandMenuPlan {
    items.iter().find_map(|item| if let WindowsCommandBarItem::Menu(menu) = item { Some(menu) } else { None }).filter(|menu| said(&menu.label) == title).expect("there is such a menu")
}

#[test]
fn a_list_is_sorted_and_its_columns_are_chosen_from_the_command_bar_and_the_classic_menu() {
    let plan = plan();
    let in_a_menu = |menu: &WindowsCommandMenuPlan| {
        let words = menu.items.iter().map(|item| match item {
            WindowsCommandMenuItem::Catalog(command) => marked(&supplied(&plan, *command).label, supplied(&plan, *command).access_key),
            WindowsCommandMenuItem::Separator => "-".to_owned(),
        });
        words.collect::<Vec<_>>().join(", ")
    };
    let band = command_band(&plan);
    let (sort, columns) = (command_menu(&band.primary, "Sort"), command_menu(&band.secondary, "Columns"));
    assert_eq!(in_a_menu(sort).replace('&', ""), "Name, Scan size, Collected, -, Ascending, Descending", "the kind is not sortable");
    assert_eq!(in_a_menu(columns).replace('&', ""), "Scan size, Collected, Kind, -, Reset columns", "the name cannot be put away");
    assert!(sort.items.iter().chain(columns.items.iter()).all(|item| matches!(item, WindowsCommandMenuItem::Separator) || matches!(item, WindowsCommandMenuItem::Catalog(command) if supplied(&plan, *command).access_key.is_some())));

    let view = plan.scenes[0].frame.classic_menu_bar.iter().find(|menu| said(&menu.title) == "View").expect("there is a View menu");
    let classic: Vec<_> = view.items.iter().filter_map(|item| if let WindowsClassicMenuItem::Submenu { title, items, .. } = item { Some((said(title), items.len())) } else { None }).collect();
    assert_eq!(classic, [("Sort".to_owned(), sort.items.len()), ("Columns".to_owned(), columns.items.len())], "both chromes have the same");

    let list = plan.scenes[0].frame.bands.iter().find_map(|band| if let WindowsBandPlan::Collection(list) = band { Some(list) } else { None }).expect("there is a list");
    let memory = list.column_memory.as_ref().expect("the list has several columns");
    assert_eq!((&*memory.remembered_as, memory.widths), ("specimen-list-columns", diogenes_plan::PlannedWidthMemory::Kept));
    assert_eq!(list.sort_offer, diogenes_plan::PlannedSortOffer::ShownColumnsAndTheOneInForce);
}

/// 0056 section 5: each thing that would leave somebody without a pointer behind, in either chrome, and what notices.
#[test]
fn a_column_that_no_key_reaches_is_noticed() {
    fn without(items: &mut Vec<WindowsClassicMenuItem>, gone: WindowsCatalogCommand) {
        items.retain(|item| !matches!(item, WindowsClassicMenuItem::Catalog { command, .. } if *command == gone));
        for item in items {
            if let WindowsClassicMenuItem::Submenu { items, .. } = item {
                without(items.to_mut(), gone);
            }
        }
    }
    let cases = [
        ("C18", WindowsCatalogCommand::SortBy(SPECIMENS, COLUMN_SCAN_SIZE)),
        ("C18", WindowsCatalogCommand::SortDirection(SPECIMENS, SortDirection::Descending)),
        ("C18", WindowsCatalogCommand::ShowColumn(SPECIMENS, COLUMN_KIND)),
        ("C19", WindowsCatalogCommand::ResetColumns(SPECIMENS)),
    ];
    for (property, gone) in cases {
        let mut classic = plan();
        classic.scenes.to_mut()[0].frame.classic_menu_bar.to_mut().iter_mut().for_each(|menu| without(menu.items.to_mut(), gone));
        // That every command is in a classic menu is another property's.
        assert_eq!(failed_properties(&classic), [property, "C3"], "{gone:?}");

        let mut island = plan();
        for band in island.scenes.to_mut()[0].frame.bands.to_mut() {
            let WindowsBandPlan::Commands(commands) = band else { continue };
            for item in commands.primary.to_mut().iter_mut().chain(commands.secondary.to_mut()) {
                if let WindowsCommandBarItem::Menu(menu) = item {
                    menu.items.to_mut().retain(|item| *item != WindowsCommandMenuItem::Catalog(gone));
                }
            }
        }
        // And that a command is where it says it is.
        assert_eq!(failed_properties(&island), [property, "WINDOWS"], "{gone:?}");
    }
}

#[test]
fn columns_that_are_kept_as_nothing_are_noticed() {
    let mut plan = plan();
    for band in plan.scenes.to_mut()[0].frame.bands.to_mut() {
        if let WindowsBandPlan::Collection(list) = band {
            list.column_memory.as_mut().expect("the list has several columns").remembered_as = "".into();
        }
    }
    assert_eq!(failed_properties(&plan), ["WINDOWS"]);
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
        let resolved = resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]).plan;
        let WindowsPartRealisation::DetailsPane { several_selected, .. } = &resolved.scenes.iter().flat_map(|window| window.parts.iter()).find(|part| part.part == PART_DETAILS).unwrap().realised_as else { panic!("no part with facts") };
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
    fn step(plan: &mut WindowsPlan, of: JobCircumstance) -> &mut PlanJobLineStep {
        plan.job_presentation.row.line.steps.to_mut().iter_mut().find(|step| step.circumstance == of).unwrap()
    }
    for circumstance in JobCircumstance::ALL {
        let gone = format!("does not say what becomes of `{circumstance:?}`");
        assert_fails("C20", &gone, |plan| plan.job_presentation.row.line.steps.to_mut().retain(|step| step.circumstance != *circumstance));
        assert_fails("C20", &format!("does not say why `{circumstance:?}`"), |plan| step(plan, *circumstance).because = Because::Rule { rule: IdiomRuleId("windows.job.row"), cites: "" });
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
    let window = plan.scenes.iter().find(|window| window.scene == SCENE_BROWSER).unwrap();
    let told = |case| window.text_without_rows(case).unwrap().told().map(|told| render_message(&told.text, HERBARIUM_APP.messages));
    assert_eq!(told(EmptyListCase::DocumentIsEmpty).as_deref(), Some("This folder is empty."));
    assert_eq!(told(EmptyListCase::FolderIsEmpty).as_deref(), Some("This folder is empty."));
    assert_eq!(told(EmptyListCase::NothingFound).as_deref(), Some("No items match your search."));
    // Nobody waits for rows that never come.
    assert_eq!(told(EmptyListCase::NothingFoundInWhatWasRead), told(EmptyListCase::NothingFound));
    assert_eq!(told(EmptyListCase::NotAllWasRead), None);

    // A window without a list has nothing in place of its rows.
    let facts = plan.scenes.iter().find(|window| window.scene == SCENE_PROPERTIES).unwrap();
    assert!(EmptyListCase::ALL.iter().all(|case| facts.text_without_rows(*case).is_none()));

    assert_fails("C20", "by `NotAllWasRead`, and the plan does not say why", |plan| {
        let nobody_knows = PlanTold::NotTold(Because::Authored { reason: "" });
        for part in plan.scenes.to_mut()[0].frame.bands.to_mut() {
            if let WindowsBandPlan::Collection(view) = part {
                view.empty.not_all_was_read = nobody_knows.clone();
            }
        }
    });
}

/// 0071 section 4. The words are for a screen reader: `␣` and `⟨U+200B⟩` are for the eye.
#[test]
fn what_is_hidden_in_a_name_is_said_by_kind_and_number() {
    let WindowsSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because } = plan().spelled_name;
    let words = [spoken, one_space, several_spaces, one_character, several_characters].map(|label| said(&label));
    assert_eq!(words, ["Spelled out: {parts}", "1 space", "{count} spaces", "character {number}", "{count} times character {number}"]);
    assert!(matches!(because, Because::Rule { rule: IdiomRuleId("windows.collection.spells-out-what-is-hidden"), .. }), "{because:?}");

    assert_fails("C21", "it has no `{parts}`", |plan| plan.spelled_name.spoken = PlanLabel::platform("Something is hidden in it"));
    assert_fails("C21", "it has no `{count}`", |plan| plan.spelled_name.several_spaces = PlanLabel::platform("spaces"));
    assert_fails("C21", "it has no `{number}`", |plan| plan.spelled_name.one_character = PlanLabel::platform("a character"));
    assert_fails("C21", "it has no `{number}`", |plan| plan.spelled_name.several_characters = PlanLabel::platform("{count} characters"));
    assert_fails("WINDOWS", "say nothing", |plan| plan.spelled_name.one_space = PlanLabel::platform(""));
}
