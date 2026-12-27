//! The resolver, tried on the toy definition, which uses every kind of declaration
//! there is. What it makes of the archive manager is checked in under
//! `plans/windows/`.

#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use std::borrow::Cow;

use diogenes_idiom_windows::{WindowsAuthoredFragment, WindowsIdiomRules, WindowsOverride, WindowsOverrideChange, resolve_windows, windows_conformance};
use diogenes_plan::windows::*;
use diogenes_plan::{Because, IdiomDiagnostic, IdiomResolution, IdiomRuleId, PlanCasing, PlanLabel, PlanMnemonicMarker, render_label, render_label_with_mnemonic};
use diogenes_ui_model::*;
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
    assert_eq!(commands(&plan, &band.primary), "&Open…, -, &Add specimens…, -, &View, -, Ope&n recent, -, E&xport to…");
    assert_eq!(commands(&plan, &band.secondary), "P&roperties, &Unlock…, -, &Show details, -, Se&ttings, About &Herbarium, -, &Exit");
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
            (HerbariumAction::Open.id(), WindowsLabelPosition::Default, Some(5)),
            (HerbariumAction::OpenRecent.id(), WindowsLabelPosition::Collapsed, Some(2)),
            (HerbariumAction::AddSpecimens.id(), WindowsLabelPosition::Default, Some(4)),
            (HerbariumAction::ExportTo.id(), WindowsLabelPosition::Collapsed, Some(1)),
            (HerbariumAction::ViewSpecimen.id(), WindowsLabelPosition::Default, Some(3)),
        ],
    );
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
        ("&File", "&Open…, Ope&n recent, &Close, -, P&roperties, -, E&xit"),
        ("&Edit", "&Delete…, -, &Find"),
        ("&View", "&Show details"),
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
    assert_eq!(commands(plan, &band.primary), "&Open…, -, &Add specimens…, -, &View, -, E&xport to…");
    assert_eq!(commands(plan, &band.secondary), "P&roperties, &Unlock…, -, &Show details, Ope&n recent, -, Se&ttings, About &Herbarium, -, &Exit");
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
    let failures = windows_conformance(&resolve_windows(&definition, &WindowsIdiomRules::STANDARD, &[]).plan, &definition);
    assert_eq!(failures.iter().map(|failure| failure.property).collect::<Vec<_>>(), ["C10", "C10"], "{failures:?}");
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
    let WindowsJobQuestionsPlan { name_taken, password, entry_failed, go_ahead } = plan().job_questions;
    for (prompt, left, enter, escape) in [
        (&name_taken.prompt, name_taken.left, WindowsJobAnswer::Skip, None),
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
        let WindowsJobQuestionsPlan { name_taken, password, entry_failed, go_ahead } = &mut plan.job_questions;
        [&mut name_taken.prompt, &mut password.prompt, &mut entry_failed.prompt, &mut go_ahead.prompt].into_iter().nth(which).unwrap()
    }
    for which in 0..4 {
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
    assert_eq!(failed_properties(&one_letter_twice), ["WINDOWS"]);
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
        let WindowsJobQuestionsPlan { name_taken, password, entry_failed, go_ahead } = &mut plan.job_questions;
        [&mut name_taken.prompt, &mut password.prompt, &mut entry_failed.prompt, &mut go_ahead.prompt].into_iter().nth(which).unwrap().buttons.to_mut()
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
        assert_eq!(failed, ["C12"], "{answer:?}");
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
    assert_eq!(failures(&|plan| plan.job_questions.name_taken.left = WindowsJobQuestionLeft::PressesItsButton), ["C12"]);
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
    for (body, says) in words.into_iter().zip(["{archive} {entries}", "{entries} {folders}", "{archive} {destination} {needed}", "{archive} {needed} {free}"]) {
        assert_eq!(failures(&|plan| *body(&mut plan.job_questions) = unsaid(says)), ["C12"], "{says}");
    }
    assert!(failures(&|plan| plan.job_questions.go_ahead.left = WindowsJobQuestionLeft::SetsAside).contains(&"C12"));
    assert_eq!(failures(&|plan| plan.job_presentation.row.making_folders = PlanLabel::platform("Making folders: {done}")), ["C12"]);
    // Two can be left, and would never be seen again.
    assert_eq!(failures(&|plan| plan.job_presentation.row.answer = PlanLabel::platform("")), ["C12", "C12"]);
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
    assert_eq!((said(&told.one).as_str(), said(&told.close).as_str(), told.lines), ("{activity} “{archive}” has failed", "Close", 3));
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
    assert_eq!(failures(&|told| told.close = words("")), ["C16"]);
    assert_eq!(failures(&|told| told.same_operation = words("It Has Failed")), ["C16"]);
    assert_eq!(failures(&|told| told.line = words("“{archive}”")), ["C16"]);
    assert_eq!(failures(&|told| told.more = told.mistake.clone()), ["C16"]);
    assert_eq!(failures(&|told| told.lines = 0), ["C16"]);
    // One cause with two names.
    assert_eq!(failures(&|told| told.one = words("{activity} “{archive}” Was Not Possible")), ["C16"]);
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
