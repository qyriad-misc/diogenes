//! The resolver, tried on the toy definition, which uses every kind of declaration
//! there is. What it makes of the archive manager is checked in under
//! `plans/kde/`.

#[path = "../../diogenes-plan/tests/platform_words/mod.rs"]
mod platform_words;
#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use std::borrow::Cow;

use diogenes_idiom_kde::{
    KdeAuthoredFragment, KdeIdiomRules, KdeOverride, KdeOverrideChange, KdeSurface, kde_conformance, resolve_kde,
};
use diogenes_idiom_kde::rules::{KdeCatalogOccasion, KdeOtherFormRule, KdeQuitWithJobsRule};
use diogenes_plan::kde::*;
use diogenes_plan::{Because, DocumentPlacement, DocumentPlacementPlan, IdiomDiagnostic, IdiomRuleId, PlanJobLineAnswer, PlanJobLineStep, PlanTold, PlanLabel, PlanMessageText, render_label};
use diogenes_ui_hints::{DetailSubject, ActionProminence, ColumnStanding, OperationConsequence, OperationReversal, QuestionChoiceRole, SemanticIcon, ShortcutIntent, ShortcutKey, StandardActionRole};
use diogenes_ui_model::*;
use platform_words::{platform_words, said_only_of_archives, statements};
use toy::HERBARIUM_APP;
use toy::ids::*;

fn resolved(overrides: &[KdeOverride]) -> diogenes_plan::IdiomResolution<KdePlan> {
    resolve_kde(&HERBARIUM_APP, &KdeIdiomRules::STANDARD, overrides)
}

fn plan() -> KdePlan {
    resolved(&[]).plan
}

fn change(subject: DeclaredRef, supersedes: &'static str, change: KdeOverrideChange) -> KdeOverride {
    KdeOverride { subject, supersedes: IdiomRuleId(supersedes), change, reason: "a test", cites: "a test" }
}

/// Something done to a value by a test, and what it is called.
type Change<T> = (&'static str, fn(&mut T));

fn of_action(action: HerbariumAction) -> DeclaredRef {
    DeclaredRef::Action(action.id())
}

fn action(plan: &KdePlan, id: HerbariumAction) -> &KdeActionPlan {
    plan.actions.iter().find(|action| action.action == id.id()).expect("the action is in the plan")
}

fn custom(plan: &KdePlan, id: HerbariumAction) -> &KdeCustomAction {
    match &action(plan, id).made_by {
        KdeActionMaker::Custom(custom) => custom,
        other => panic!("{id:?} is made by {other:?}"),
    }
}

fn said(label: &PlanLabel) -> String {
    render_label(label, HERBARIUM_APP.phrases)
}

fn gui(plan: &KdePlan) -> &KdeXmlGuiPlan {
    match &plan.windows[0].frame {
        KdeWindowFrame::XmlGuiWindow(gui) => gui,
        KdeWindowFrame::Dialog { .. } => panic!("the first window has menus"),
    }
}

/// The names in a menu, with `----` for a line.
fn entries(menu: &KdeMenuPlan) -> Vec<&str> {
    menu.entries
        .iter()
        .map(|entry| match &entry.item {
            KdeMenuItem::Action(name) => &*name.0,
            KdeMenuItem::Separator => "----",
            KdeMenuItem::Submenu(menu) => &*menu.name,
        })
        .collect()
}

fn menu<'a>(plan: &'a KdePlan, name: &str) -> Vec<&'a str> {
    entries(gui(plan).menu_bar.iter().find(|menu| menu.name == name).unwrap_or_else(|| panic!("there is no menu `{name}`")))
}

fn menu_bar(plan: &KdePlan) -> Vec<&str> {
    gui(plan).menu_bar.iter().map(|menu| &*menu.name).collect()
}

/// The names on the toolbar, one without text in brackets.
fn tool_bar(plan: &KdePlan) -> Vec<String> {
    let name = |entry: &KdeToolBarEntry| {
        match &entry.item {
            KdeToolBarItem::Action { name, priority: KdeToolBarPriority::Normal } => name.0.to_string(),
            KdeToolBarItem::Action { name, priority: KdeToolBarPriority::Low } => format!("({})", name.0),
            KdeToolBarItem::Separator => "----".to_owned(),
            KdeToolBarItem::Spacer => "<->".to_owned(),
        }
    };
    gui(plan).tool_bars[0].entries.iter().map(name).collect()
}

fn list(plan: &KdePlan) -> &KdeTreeViewPlan {
    match &plan.windows[0].parts[0].realised_as {
        KdePartRealisation::TreeView(view) => view,
        other => panic!("the collection is {other:?}"),
    }
}

/// The toy with something changed about one of its actions.
fn with_action(changed: HerbariumAction, change: impl Fn(&mut ActionDeclaration)) -> AppDefinition {
    let mut actions = HERBARIUM_APP.actions.to_vec();
    actions.iter_mut().filter(|action| action.id == changed.id()).for_each(change);
    AppDefinition { actions: actions.leak(), ..HERBARIUM_APP }
}

/// The toy, whose Delete can be undone or not.
fn with_discard(reversal: OperationReversal) -> AppDefinition {
    let mut operations = HERBARIUM_APP.operations.to_vec();
    for operation in operations.iter_mut().filter(|operation| operation.id == HerbariumOperation::Discard.id()) {
        operation.consequence = OperationConsequence::Destructive { reversal };
    }
    AppDefinition { operations: operations.leak(), ..HERBARIUM_APP }
}

fn standard(definition: &AppDefinition) -> KdePlan {
    assert_eq!(definition.problems().count(), 0);
    let resolution = resolve_kde(definition, &KdeIdiomRules::STANDARD, &[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(kde_conformance(&resolution.plan, definition), []);
    resolution.plan
}

#[test]
fn the_toy_has_an_answer_for_everything_and_a_conformant_plan() {
    let resolution = resolved(&[]);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(kde_conformance(&resolution.plan, &HERBARIUM_APP), []);
}

#[test]
fn the_same_arguments_give_the_same_plan() {
    assert_eq!(plan(), plan());
}

// ---- the menu bar and the toolbar ------------------------------------------------------

/// A window was opened with the file of this plan, and had these menus in this order
/// (`docs/research/kde-idiom-rules.md`, "Tried").
#[test]
fn the_menu_bar_is_what_a_window_made_of_it() {
    let plan = plan();
    assert_eq!(menu_bar(&plan), ["file", "edit", "view", "herbarium", "specimen", "settings", "help"]);
    assert_eq!(menu(&plan, "file"), ["new_window", "file_open", "file_open_recent", "----", "file_close", "----", "file_quit"]);
    assert_eq!(menu(&plan, "view"), ["show-details", "----", "show_information_panel", "----", "sort", "additional_info", "----", "detach_tab", "merge_all_windows", "activate_next_tab", "activate_prev_tab"]);
    assert_eq!(menu(&plan, "herbarium"), ["add-specimens", "unlock", "properties"]);
    // KDE's file knows no place for deleting, though KDE makes the action.
    assert_eq!(menu(&plan, "specimen"), ["export-to", "export-here", "view-specimen", "deletefile"]);
    assert_eq!(
        menu(&plan, "settings"),
        ["options_show_menubar", "----", "switch_application_language", "options_configure_keybinding", "options_configure_toolbars", "options_configure"],
    );
}

#[test]
fn the_tool_bar_holds_what_matters_and_ends_in_the_hamburger() {
    let plan = plan();
    let expected = [
        "file_open", "----", "(edit_find)", "----", "(file_open_recent)", "add-specimens", "----", "view-specimen", "(export-to)", "<->", "(hamburger_menu)",
    ];
    assert_eq!(tool_bar(&plan), expected);
    assert_eq!(gui(&plan).tool_bars[0].entries.last().map(|entry| entry.shown_when), Some(KdePlanCondition::MenuBarHidden));
}

#[test]
fn the_hamburger_menu_is_what_matters_and_the_apps_own_menus() {
    let plan = plan();
    let items: Vec<String> = gui(&plan)
        .hamburger_menu
        .items
        .iter()
        .map(|item| match item {
            KdeHamburgerMenuItem::Action(name) => name.0.to_string(),
            KdeHamburgerMenuItem::Separator => "----".to_owned(),
            KdeHamburgerMenuItem::MenuOfMenuBar(name) => format!("{name} >"),
        })
        .collect();
    assert_eq!(items, ["file_open", "file_open_recent", "add-specimens", "edit_find", "----", "herbarium >", "specimen >", "settings >"]);
}

#[test]
fn the_context_menu_begins_with_opening() {
    let plan = plan();
    let context_menu = list(&plan).context_menu.as_ref().expect("the list has a context menu");
    assert_eq!(entries(context_menu), ["view-specimen", "----", "export-to", "export-here", "deletefile"]);
}

/// Two menus called "File" would be the archiver's lot: a file is what is in it.
#[test]
fn a_group_whose_noun_kde_has_taken_goes_to_the_menu_for_its_subject() {
    let mut phrases = HERBARIUM_APP.phrases.to_vec();
    phrases.iter_mut().filter(|phrase| phrase.key == PHRASE_SPECIMEN).for_each(|phrase| phrase.title_style = "File");
    let definition = AppDefinition { phrases: phrases.leak(), ..HERBARIUM_APP };

    let plan = standard(&definition);
    assert_eq!(menu_bar(&plan), ["file", "edit", "view", "herbarium", "settings", "help"]);
    assert_eq!(menu(&plan, "edit"), ["edit_find", "----", "export-to", "export-here", "view-specimen", "deletefile"]);
}

// ---- actions -------------------------------------------------------------------------------

#[test]
fn what_kde_knows_is_kdes() {
    let plan = plan();
    let open = action(&plan, HerbariumAction::Open);
    assert_eq!((&*open.name.0, &open.made_by), ("file_open", &KdeActionMaker::KStandardAction(KdeStandardAction::Open)));
    let about = action(&plan, HerbariumAction::About);
    assert_eq!((&*about.name.0, &about.made_by, about.effect), ("help_about_app", &KdeActionMaker::HelpMenu, KdeActionEffect::FrameworkHandles));
    // KDE has no such action, and Ark's has these.
    let properties = custom(&plan, HerbariumAction::Properties);
    assert_eq!((said(&properties.label).as_str(), &*properties.default_shortcuts[0].0), ("Properties", "Alt+Return"));
    // What `createGUI` makes is not a second one of what is declared.
    assert!(!plan.catalog_actions.iter().any(|action| action.name.0 == "help_about_app"));
}

/// 0018: KDE makes it only for an app whose bugs go to KDE.
#[test]
fn nobody_is_asked_to_donate_to_kde_for_this() {
    assert!(!format!("{:?}", plan()).contains("help_donate"));
}

#[test]
fn bugs_can_be_reported_if_there_is_somewhere_to() {
    let definition = AppDefinition { identity: AppIdentityDeclaration { issue_tracker: "", ..HERBARIUM_APP.identity }, ..HERBARIUM_APP };
    let has_it = |plan: &KdePlan| plan.catalog_actions.iter().any(|action| action.name.0 == "help_report_bug");
    assert!(has_it(&plan()));
    assert!(!has_it(&resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[]).plan));
}

fn without_a_declared_close() -> AppDefinition {
    with_action(HerbariumAction::Close, |action| action.offered_on = PlatformSet::ALL.without(Platform::Kde))
}

/// 0019 D2. It is where the declared one is, and closes what that closes.
#[test]
fn a_window_has_a_close_action_whether_or_not_it_was_declared() {
    let (declared, supplied) = (plan(), standard(&without_a_declared_close()));
    let file = ["new_window", "file_open", "file_open_recent", "----", "file_close", "----", "file_quit"];
    assert_eq!(menu(&declared, "file"), file);
    assert_eq!(menu(&supplied, "file"), file);

    let of_kde = |plan: &KdePlan| plan.catalog_actions.iter().find(|action| action.name.0 == "file_close").cloned();
    assert_eq!(of_kde(&declared), None);
    let close = of_kde(&supplied).expect("KDE's Close is supplied");
    assert_eq!(close.made_by, KdeCatalogActionMaker::KStandardAction(KdeStandardAction::Close));
    assert_eq!(close.effect, action(&declared, HerbariumAction::Close).effect);
}

/// Ark has none, and a caller who wants it like Ark says so in the row.
#[test]
fn a_caller_can_do_without_a_close_action() {
    let mut rules = KdeIdiomRules::STANDARD;
    rules.catalog.to_mut().iter_mut().filter(|row| row.name == "file_close").for_each(|row| row.supplied = KdeCatalogOccasion::OnlyIfDeclared);
    let plan = resolve_kde(&without_a_declared_close(), &rules, &[]).plan;
    assert_eq!(menu(&plan, "file"), ["new_window", "file_open", "file_open_recent", "----", "file_quit"]);
}

/// 0019 D15. Quit and the window's own close button are one gesture, so it has the effect
/// that says just that, with the reason beside it.
#[test]
fn quit_closes_the_window_it_was_invoked_in() {
    let plan = plan();
    let quit = action(&plan, HerbariumAction::Quit);
    assert_eq!((&*quit.name.0, &quit.made_by), ("file_quit", &KdeActionMaker::KStandardAction(KdeStandardAction::Quit)));
    assert_eq!(quit.effect, KdeActionEffect::CloseWindow);
    let Because::Rule { rule, cites } = quit.because else { panic!("{:?}", quit.because) };
    assert_eq!(rule.0, "kde.action.quit-closes-the-window");
    for shown_by in ["docs/decisions/0019-owner-directions-2026-12-25.md D15", "dolphinmainwindow.cpp", "shell/shell.cpp"] {
        assert!(cites.contains(shown_by), "{cites}");
    }
    // KDE's own tool tip is "Quit application".
    assert_eq!(quit.description.as_ref().map(said).as_deref(), Some("Close this window"));
    // Nothing else ends every window either.
    assert!(!format!("{plan:?}").contains("effect: Quit"));
}

/// Gwenview's does, and "for now" is what the owner said: it is one field of one row.
#[test]
fn a_caller_can_have_quit_end_every_window() {
    let mut rules = KdeIdiomRules::STANDARD;
    let quits = rules.roles.to_mut().iter_mut().find(|row| row.role == StandardActionRole::Quit).expect("there is a row for Quit");
    (quits.effect, quits.description) = (Some(KdeActionEffect::Quit), None);
    let plan = resolve_kde(&HERBARIUM_APP, &rules, &[]).plan;
    let quit = action(&plan, HerbariumAction::Quit);
    assert_eq!((quit.effect, &quit.description), (KdeActionEffect::Quit, &None));

    // Then it can stop what somebody still wants, and has to ask (0027 item 5; C15).
    let asked = plan.quit_with_jobs.as_ref().expect("the plan says how");
    assert_eq!(asked.buttons.iter().map(|button| button.answer).collect::<Vec<_>>(), [KdeMessageBoxAnswer::Proceed, KdeMessageBoxAnswer::Dismiss]);
    assert_eq!(kde_conformance(&plan, &HERBARIUM_APP), []);
    let failures = kde_conformance(&KdePlan { quit_with_jobs: None, ..plan.clone() }, &HERBARIUM_APP);
    assert!(matches!(&failures[..], [failure] if failure.property == "C15"), "{failures:?}");
}

/// "Delete" is for good and asks first. "Move to Trash" is not, and does not.
#[test]
fn what_can_be_got_back_is_moved_to_the_trash() {
    let is = |definition: &AppDefinition| {
        let plan = standard(definition);
        (action(&plan, HerbariumAction::Discard).name.0.to_string(), matches!(plan.consequences[0].before, KdeBeforeConsequence::Ask(_)))
    };
    assert_eq!(is(&with_discard(OperationReversal::Irreversible)), ("deletefile".to_owned(), true));
    assert_eq!(is(&with_discard(OperationReversal::RecoverableFromTrash)), ("movetotrash".to_owned(), false));
}

#[test]
fn keys_that_mean_something_else_on_kde_are_not_given_away() {
    // The author had Ctrl+Shift+A in mind, which is "Deselect".
    let plan = plan();
    assert_eq!(*custom(&plan, HerbariumAction::AddSpecimens).default_shortcuts, []);
    assert!(matches!(action(&plan, HerbariumAction::AddSpecimens).because, Because::Rule { rule: IdiomRuleId("kde.action.shortcut-is-taken"), .. }));

    let keys_for = |intent: ShortcutIntent| {
        let definition = with_action(HerbariumAction::AddSpecimens, |action| {
            if let ActionNaming::Named { shortcut, .. } = &mut action.naming {
                *shortcut = Some(intent);
            }
        });
        let plan = standard(&definition);
        custom(&plan, HerbariumAction::AddSpecimens).default_shortcuts.iter().map(|keys| keys.0.to_string()).collect::<Vec<_>>()
    };
    let plain = ShortcutIntent { primary: false, shift: false, alternate: false, key: ShortcutKey::Function(7) };
    assert_eq!(keys_for(plain), [""; 0], "never just a function key");
    // Ark's Add is Alt+A.
    assert_eq!(keys_for(ShortcutIntent { alternate: true, key: ShortcutKey::Character('a'), ..plain }), ["Alt+A"]);
}

// ---- asking ------------------------------------------------------------------------------------

#[test]
fn irreversible_destruction_is_asked_about() {
    let plan = plan();
    let KdeBeforeConsequence::Ask(message_box) = &plan.consequences[0].before else { panic!("nobody is asked") };
    assert_eq!(said(&message_box.title), "Delete Specimens");
    let KdeMessageBoxText::Message(text) = &message_box.text else { panic!("it is a sentence") };
    assert_eq!(text.text, PlanMessageText::Platform { text: "Delete specimens? This cannot be undone.".into() });
    assert!(message_box.dangerous);
    assert_eq!(message_box.buttons[0].gui_item, KdeGuiItem::StandardDelete);
}

#[test]
fn everything_an_action_asks_is_in_one_dialog() {
    let asks_all = |action: HerbariumAction| {
        let definition = with_action(action, |action| {
            if let ActionEffect::Performs { operation, bindings } = &mut action.effect {
                let declared = HERBARIUM_APP.operations.iter().find(|declared| declared.id == *operation).unwrap();
                let asked = |param: &ParamDeclaration| !matches!(param.value, ParamType::Entries { .. });
                let ask = |param: &ParamDeclaration| ParamBindingEntry {
                    param: param.id,
                    binding: if asked(param) { ParamBinding::Ask } else { ParamBinding::CurrentSelection },
                };
                *bindings = declared.params.iter().map(ask).collect::<Vec<_>>().leak();
            }
        });
        let plan = standard(&definition);
        plan.gathering.iter().find(|gathering| gathering.action == action.id()).expect("it asks").dialog.clone()
    };

    // Ark's Extract dialog: a file widget, and options beside it.
    let KdeGatheringDialog::FileWidgetWithOptions { file, options } = asks_all(HerbariumAction::ExportTo) else { panic!("it asks for a folder and more") };
    assert_eq!(file.mode, KdeFileDialogMode::Directory);
    // KDE's own word on that button is "Open", and nothing is opened.
    assert_eq!((said(&file.title), file.accept_label.as_ref().map(said).as_deref()), ("Export To".to_owned(), Some("Export")));
    let controls: Vec<_> = options.iter().map(|row| row.control).collect();
    assert_eq!(controls, [KdeFormControl::ComboBox, KdeFormControl::SpinBox, KdeFormControl::CheckBox]);

    assert!(matches!(asks_all(HerbariumAction::Open), KdeGatheringDialog::FileDialog(file) if said(&file.title) == "Open Herbarium" && file.accept_label.is_none()));
    assert!(matches!(asks_all(HerbariumAction::Unlock), KdeGatheringDialog::PasswordDialog { .. }));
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
    let plan = standard(&with_another_verb());
    let gathering = plan.gathering.iter().find(|gathering| gathering.action == HerbariumAction::Unlock.id()).unwrap();
    let KdeGatheringDialog::FormDialog { title: heading, accept_label, .. } = &gathering.dialog else { panic!("{:?}", gathering.dialog) };
    assert_eq!((said(heading), said(accept_label)), ("Unlock".to_owned(), "Add".to_owned()));
}

/// The toy's question, with these choices, and this one for Escape.
fn asked_with(choices: &[(HerbariumChoice, QuestionChoiceRole)], if_dismissed: HerbariumChoice) -> KdeMessageBoxPlan {
    let choice = |&(id, role): &(HerbariumChoice, QuestionChoiceRole)| QuestionChoiceDeclaration {
        label: PhraseKey("unlock"),
        role,
        ..QuestionChoiceDeclaration::new(id.id())
    };
    let question = QuestionDeclaration {
        choices: choices.iter().map(choice).collect::<Vec<_>>().leak(),
        if_dismissed: if_dismissed.id(),
        ..HERBARIUM_APP.questions[0]
    };
    let definition = AppDefinition { questions: vec![question].leak(), ..HERBARIUM_APP };
    standard(&definition).questions[0].message_box.clone()
}

#[test]
fn a_question_takes_the_buttons_a_message_box_has() {
    use HerbariumChoice::{CancelAdding, DropSpecimens, KeepAsUnknown};
    use KdeMessageBoxPosition::{Cancel, Primary, Secondary};
    let buttons = |message_box: &KdeMessageBoxPlan| message_box.buttons.iter().map(|button| (button.position, button.answer)).collect::<Vec<_>>();
    let choose = |choice: HerbariumChoice| KdeMessageBoxAnswer::Choose(choice.id());

    let three = &plan().questions[0].message_box;
    assert_eq!(buttons(three), [(Primary, choose(KeepAsUnknown)), (Secondary, choose(DropSpecimens)), (Cancel, choose(CancelAdding))]);
    assert_eq!((three.kind, three.dangerous), (KdeMessageBoxKind::Question, false));

    // Yes and no: Escape is "no", which is the secondary button of two.
    let two = asked_with(&[(KeepAsUnknown, QuestionChoiceRole::Proceed), (DropSpecimens, QuestionChoiceRole::Decline)], DropSpecimens);
    assert_eq!(buttons(&two), [(Primary, choose(KeepAsUnknown)), (Secondary, choose(DropSpecimens))]);

    // Nothing to do but destroy: then Return must not.
    let destroy = asked_with(&[(DropSpecimens, QuestionChoiceRole::ProceedDestructively), (CancelAdding, QuestionChoiceRole::Cancel)], CancelAdding);
    assert_eq!(buttons(&destroy), [(Primary, choose(DropSpecimens)), (Cancel, choose(CancelAdding))]);
    assert_eq!((destroy.kind, destroy.dangerous), (KdeMessageBoxKind::Warning, true));
}

// ---- when something is not offered, or cannot be ------------------------------------

/// 0015 D5: the thing is gone, and so is every entry in a list that named it.
#[test]
fn what_is_not_offered_here_leaves_no_trace() {
    let definition = with_action(HerbariumAction::Discard, |action| action.offered_on = PlatformSet::ALL.without(Platform::Kde));
    assert!(!format!("{:?}", standard(&definition)).contains(r#"ActionId("discard")"#));
}

#[test]
fn an_app_without_a_window_is_reported() {
    let definition = AppDefinition { scenes: &[], ..HERBARIUM_APP };
    let resolution = resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[]);
    assert!(resolution.diagnostics.contains(&IdiomDiagnostic::NoWindow));
    assert!(!kde_conformance(&resolution.plan, &definition).is_empty());
}

#[test]
fn a_second_window_with_menus_is_reported() {
    let SceneDeclaration::Browser(browser) = HERBARIUM_APP.scenes[0] else { panic!("the first scene is a browser") };
    let another = SceneDeclaration::Browser(BrowserSceneDeclaration { id: SceneId("another"), ..browser });
    let definition = AppDefinition { scenes: vec![HERBARIUM_APP.scenes[0], another].leak(), ..HERBARIUM_APP };
    let diagnostics = resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[]).diagnostics;
    assert!(matches!(diagnostics.as_slice(), [IdiomDiagnostic::Unanswered { subject: DeclaredRef::Scene(SceneId("another")), .. }]), "{diagnostics:?}");
}

/// Every table, robbed of its rows: a diagnostic for what it lacks, and no panic.
#[test]
fn a_missing_row_is_reported_and_not_made_up() {
    let emptied: [Change<KdeIdiomRules>; 10] = [
        ("roles", |rules| rules.roles = Cow::Borrowed(&[])),
        ("icons", |rules| rules.icons = Cow::Borrowed(&[])),
        ("tool_bar", |rules| rules.tool_bar = Cow::Borrowed(&[])),
        ("groups", |rules| rules.groups = Cow::Borrowed(&[])),
        ("housing", |rules| rules.housing = Cow::Borrowed(&[])),
        ("columns", |rules| rules.columns = Cow::Borrowed(&[])),
        ("column_widths", |rules| rules.column_widths = Cow::Borrowed(&[])),
        ("gathering", |rules| rules.gathering = Cow::Borrowed(&[])),
        ("consequences", |rules| rules.consequences = Cow::Borrowed(&[])),
        ("choices", |rules| rules.choices = Cow::Borrowed(&[])),
    ];
    for (table, empty) in emptied {
        let mut rules = KdeIdiomRules::STANDARD;
        empty(&mut rules);
        let diagnostics = resolve_kde(&HERBARIUM_APP, &rules, &[]).diagnostics;
        assert!(diagnostics.iter().any(|diagnostic| matches!(diagnostic, IdiomDiagnostic::Unanswered { .. })), "without {table}: {diagnostics:?}");
    }
}

/// 0001 D3.1: "a caller who knows better can pass altered tables".
#[test]
fn an_altered_table_is_followed() {
    let mut rules = KdeIdiomRules::STANDARD;
    rules.hierarchy.shows = KdeCollectionExtent::OneFolder;
    rules.menu_bar_at_first.is_visible = true;
    let plan = resolve_kde(&HERBARIUM_APP, &rules, &[]).plan;
    assert!(gui(&plan).menu_bar_initially_visible);
    // Then it takes something to say which folder that is.
    let location = plan.windows[0].parts.iter().find(|part| part.part == PART_LOCATION).unwrap();
    assert_eq!((list(&plan).shows, &location.realised_as), (KdeCollectionExtent::OneFolder, &KdePartRealisation::Breadcrumb));
}

// ---- overrides -------------------------------------------------------------------------

fn conformant(overrides: &[KdeOverride]) -> KdePlan {
    let resolution = resolved(overrides);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(kde_conformance(&resolution.plan, &HERBARIUM_APP), []);
    resolution.plan
}

/// What of KDE's apps and not of its frameworks is in View, for facts beside a list and documents that share a window.
const KDES_OWN_IN_VIEW: [&str; 9] = ["show_information_panel", "----", "sort", "additional_info", "----", "detach_tab", "merge_all_windows", "activate_next_tab", "activate_prev_tab"];

/// Ark has its panel's switch in Settings.
#[test]
fn an_override_moves_what_a_rule_placed() {
    let place = KdeOverrideChange::Place { on: KdeSurface::Menu("settings"), before: None };
    let plan = conformant(&[change(of_action(HerbariumAction::ShowDetails), "kde.menu.by-subject", place)]);
    assert_eq!(menu(&plan, "view"), KDES_OWN_IN_VIEW, "View had nothing else of the app's in it, and has no line");
    assert_eq!(menu(&plan, "settings")[..3], ["show-details", "----", "options_show_menubar"]);
    let moved = gui(&plan).menu_bar.iter().flat_map(|menu| menu.entries.iter()).find(|entry| entry.item == KdeMenuItem::Action(KdeActionName("show-details".into())));
    assert!(matches!(moved.unwrap().because, Because::Override { supersedes: IdiomRuleId("kde.menu.by-subject"), .. }));
}

#[test]
fn an_override_reorders_the_tool_bar_and_leaves_the_hamburger_last() {
    let first = KdeOverrideChange::Place { on: KdeSurface::MainToolBar, before: Some(HerbariumAction::AddSpecimens.id()) };
    // Beside it there is another with its icon, which needs its words now.
    let with_words = change(of_action(HerbariumAction::ExportTo), "kde.toolbar.if-room-is-icon-only", KdeOverrideChange::ToolBarPriority(KdeToolBarPriority::Normal));
    let plan = conformant(&[change(of_action(HerbariumAction::ExportHere), "kde.toolbar.rest-is-in-menus", first), with_words]);
    assert_eq!(tool_bar(&plan)[4..7], ["(file_open_recent)", "export-here", "add-specimens"]);

    let last = KdeOverrideChange::Place { on: KdeSurface::MainToolBar, before: None };
    let plan = conformant(&[change(of_action(HerbariumAction::AddSpecimens), "kde.toolbar.in-view", last)]);
    assert_eq!(tool_bar(&plan)[8..], ["add-specimens", "<->", "(hamburger_menu)"]);
}

#[test]
fn an_override_gives_a_group_its_menu() {
    let own = KdeOverrideChange::TopLevelMenu { name: "display", title: PlanLabel::platform("Display") };
    let plan = conformant(&[change(DeclaredRef::Group(GROUP_PRESENTATION), "kde.menu.by-subject", own)]);
    assert_eq!(menu_bar(&plan), ["file", "edit", "view", "herbarium", "specimen", "display", "settings", "help"]);
    assert_eq!(menu(&plan, "view"), KDES_OWN_IN_VIEW);
    // And the hamburger menu follows.
    assert!(gui(&plan).hamburger_menu.items.contains(&KdeHamburgerMenuItem::MenuOfMenuBar("display".into())));
}

#[test]
fn overridden_words_keys_and_priorities_are_so_everywhere() {
    let show_details = of_action(HerbariumAction::ShowDetails);
    let plan = conformant(&[
        change(show_details, "kde.action.named", KdeOverrideChange::Relabel(PlanLabel::platform("Show Sidebar"))),
        change(show_details, "kde.action.named", KdeOverrideChange::DefaultShortcuts(vec![KdeKeySequence("Ctrl+E".into())].into())),
        change(of_action(HerbariumAction::Open), "kde.standards.places-by-name", KdeOverrideChange::ToolBarPriority(KdeToolBarPriority::Low)),
        change(of_action(HerbariumAction::ViewSpecimen), "kde.toolbar.in-view", KdeOverrideChange::WithholdFrom(KdeSurface::MainToolBar)),
    ]);
    assert_eq!(said(&custom(&plan, HerbariumAction::ShowDetails).label), "Show Sidebar");
    assert_eq!(custom(&plan, HerbariumAction::ShowDetails).default_shortcuts[0].0, "Ctrl+E");
    assert_eq!(tool_bar(&plan)[0], "(file_open)");
    assert!(!tool_bar(&plan).iter().any(|name| name == "view-specimen"));
}

#[test]
fn a_hand_written_part_says_so() {
    let nothing = KdeOverrideChange::Authored(KdeAuthoredFragment::Part(KdePartRealisation::NotRealisedHere));
    let plan = conformant(&[change(DeclaredRef::Part(PART_FILTER), "kde.part.filter", nothing)]);
    let part = plan.windows[0].parts.iter().find(|part| part.part == PART_FILTER).unwrap();
    assert_eq!((&part.realised_as, part.because), (&KdePartRealisation::NotRealisedHere, Because::Authored { reason: "a test" }));
}

/// What KXmlGui does by itself, our file cannot undo; and an override that asks for
/// it is told so.
#[test]
fn an_override_cannot_move_or_rename_what_is_kdes() {
    let of_open = of_action(HerbariumAction::Open);
    let impossible = [
        change(of_open, "kde.standards.places-by-name", KdeOverrideChange::WithholdFrom(KdeSurface::MainToolBar)),
        change(of_open, "kde.standards.places-by-name", KdeOverrideChange::Place { on: KdeSurface::Menu("file"), before: None }),
        change(of_open, "kde.action.role-open", KdeOverrideChange::Relabel(PlanLabel::platform("Browse"))),
        change(of_action(HerbariumAction::Discard), "kde.action.role-delete", KdeOverrideChange::DefaultShortcuts(vec![KdeKeySequence("Del".into())].into())),
    ];
    for wanted in impossible {
        let subject = wanted.subject;
        let resolution = resolved(&[wanted]);
        assert!(matches!(resolution.diagnostics.as_slice(), [IdiomDiagnostic::Unanswered { subject: of, .. }] if *of == subject), "{:?}", resolution.diagnostics);
        assert_eq!(resolution.plan, plan(), "and nothing is half done");
    }
}

/// 0001 D5.2: overrides cannot rot silently.
#[test]
fn an_override_that_does_nothing_is_reported() {
    let subject = of_action(HerbariumAction::AddSpecimens);
    let supersedes = IdiomRuleId("kde.toolbar.rest-is-in-menus");
    let elsewhere = change(subject, supersedes.0, KdeOverrideChange::WithholdFrom(KdeSurface::MainToolBar));
    assert_eq!(resolved(&[elsewhere]).diagnostics, [IdiomDiagnostic::OverrideDidNotApply { subject, supersedes }]);

    // In the place where it is: redundant, although it was taken out and put back.
    let supersedes = IdiomRuleId("kde.menu.group-with-noun-is-top-level");
    let same_place = KdeOverrideChange::Place { on: KdeSurface::Menu("herbarium"), before: Some(HerbariumAction::Unlock.id()) };
    assert_eq!(resolved(&[change(subject, supersedes.0, same_place)]).diagnostics, [IdiomDiagnostic::RedundantOverride { subject, supersedes }]);
}

#[test]
fn an_override_that_names_unwritten_words_is_reported() {
    let key = PhraseKey("nobody-wrote-this");
    let relabel = KdeOverrideChange::Relabel(PlanLabel::phrase(key, diogenes_plan::PlanCasing::Title));
    let resolution = resolved(&[change(of_action(HerbariumAction::ShowDetails), "kde.action.named", relabel)]);
    assert_eq!(resolution.diagnostics, [IdiomDiagnostic::UndeclaredPhrase { key }]);
}

// ---- that the conformance check can fail -------------------------------------------------

fn failed_properties(plan: &KdePlan) -> Vec<&'static str> {
    let mut failed: Vec<&str> = kde_conformance(plan, &HERBARIUM_APP).into_iter().map(|failure| failure.property).collect();
    failed.dedup();
    failed
}

fn gui_mut(plan: &mut KdePlan) -> &mut KdeXmlGuiPlan {
    match &mut plan.windows.to_mut()[0].frame {
        KdeWindowFrame::XmlGuiWindow(gui) => gui,
        KdeWindowFrame::Dialog { .. } => panic!("the first window has menus"),
    }
}

/// One thing wrong at a time, and the property that notices.
#[test]
fn each_property_notices_its_own_violation() {
    let spoil: [Change<KdePlan>; 19] = [
        ("C1", |plan| plan.windows.to_mut()[0].scene = SceneId("elsewhere")),
        ("C1", |plan| plan.catalog_actions = Cow::Borrowed(&[])),
        ("C2", |plan| gui_mut(plan).menu_bar.to_mut().truncate(1)),
        ("C3", |plan| gui_mut(plan).menu_bar.to_mut().truncate(1)),
        ("C4", |plan| {
            let KdeBeforeConsequence::Ask(message_box) = &mut plan.consequences.to_mut()[0].before else { return };
            message_box.dangerous = false;
        }),
        ("C7", |plan| plan.gathering = Cow::Borrowed(&[])),
        ("C8", |plan| plan.consequences = Cow::Borrowed(&[])),
        ("C9", |plan| plan.automation.methods = Cow::Borrowed(&[])),
        ("C10", |plan| plan.windows.to_mut()[0].parts.to_mut().truncate(1)),
        ("C11", |plan| plan.jobs.to_mut()[0].without_window = Cow::Borrowed(&[])),
        ("C12", |plan| plan.questions = Cow::Borrowed(&[])),
        ("C12", |plan| plan.queued.at_once = PlanLabel::platform("")),
        ("C12", |plan| plan.queued.same_device = PlanLabel::platform("")),
        ("C12", |plan| plan.queued.unfinished = PlanLabel::platform("")),
        // Tabs that cannot be made windows.
        ("C13", |plan| plan.catalog_actions.to_mut().retain(|action| action.effect != KdeActionEffect::DetachTab)),
        ("KDE", |plan| {
            let next = plan.catalog_actions.to_mut().iter_mut().find(|action| action.effect == KdeActionEffect::ShowNextTab);
            let Some(KdeCatalogActionMaker::Custom(custom)) = next.map(|action| &mut action.made_by) else { return };
            custom.default_shortcuts = vec![KdeKeySequence("Ctrl+N".into())].into();
        }),
        // An action KDE knows, under a name it does not.
        ("KDE", |plan| plan.actions.to_mut()[0].name = KdeActionName("open".into())),
        // Our file placing what KDE's places.
        ("KDE", |plan| {
            let file = &mut gui_mut(plan).menu_bar.to_mut()[0];
            let twice = KdeMenuEntry { placed_by: KdeRcFile::Ours, ..file.entries[0].clone() };
            file.entries.to_mut().push(twice);
        }),
        ("KDE", |plan| {
            let KdeActionMaker::Custom(custom) = &mut plan.actions.to_mut()[6].made_by else { return };
            custom.default_shortcuts = vec![KdeKeySequence("Ctrl+O".into())].into();
        }),
    ];
    for (property, spoil) in spoil {
        let mut plan = plan();
        spoil(&mut plan);
        assert!(failed_properties(&plan).contains(&property), "{property} did not notice: {:?}", failed_properties(&plan));
    }

    // C6 is the definition's to break.
    let definition = AppDefinition { app_actions: &[], ..HERBARIUM_APP };
    let plan = resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[]).plan;
    assert!(kde_conformance(&plan, &definition).iter().any(|failure| failure.property == "C6"));
}

/// The vocabulary's roles all have an answer, whatever the toy uses.
#[test]
fn every_role_is_somebodys() {
    for role in [
        StandardActionRole::New, StandardActionRole::Help, StandardActionRole::Cut, StandardActionRole::Copy, StandardActionRole::Paste,
        StandardActionRole::SelectAll, StandardActionRole::Rename,
    ] {
        let definition = with_action(HerbariumAction::ExportHere, |action| {
            action.naming = ActionNaming::Standard(role);
            if matches!(role, StandardActionRole::SelectAll | StandardActionRole::Help) {
                action.effect = ActionEffect::RoleDefined;
            }
        });
        let resolution = resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[]);
        assert_eq!(resolution.diagnostics, [], "{role:?}");
        assert_eq!(kde_conformance(&resolution.plan, &definition), [], "{role:?}");
    }
}

/// 0021 item 2.
#[test]
fn whether_documents_may_share_a_window_decides_how_they_are_housed() {
    let apart = [DocumentKindDeclaration { window_sharing: DocumentWindowSharing::KeepApart, ..HERBARIUM_APP.documents[0] }];
    let apart = Box::leak(Box::new(apart));
    let kept_apart = AppDefinition { documents: apart, ..HERBARIUM_APP };
    let housed = |definition: &AppDefinition| {
        let plan = resolve_kde(definition, &KdeIdiomRules::STANDARD, &[]).plan;
        plan.windows[0].housing.clone().expect("the first scene is a browser's")
    };
    let shared = housed(&HERBARIUM_APP);
    let KdeHousing::Tabs(tabs) = &shared.housing else { panic!("{:?}", shared.housing) };
    assert_eq!(tabs.placement, DocumentPlacementPlan { asked_in_a_window: DocumentPlacement::SameWindow, rest_of_a_request: DocumentPlacement::SameWindow });
    assert_eq!(shared.housing.placement(), tabs.placement);
    assert!(matches!(shared.because, Because::Rule { rule: IdiomRuleId("kde.window.shared-by-tabs"), .. }), "{}", shared.because);
    let KdeBeforeClosingSeveral::Ask(asks) = &tabs.before_closing_several else { panic!("{tabs:?}") };
    assert!(matches!(asks.because, Because::Rule { rule: IdiomRuleId("kde.window.asks-before-closing-tabs"), .. }), "{}", asks.because);

    // With no tabs there is nothing to do with one.
    assert_eq!(housed(&kept_apart).housing, KdeHousing::OneDocument);
    let plan = standard(&kept_apart);
    assert!(!plan.catalog_actions.iter().any(|action| KDES_OWN_IN_VIEW[5..].contains(&&*action.name.0)));
    assert_eq!(menu(&plan, "view"), ["show-details", "----", "show_information_panel", "----", "sort", "additional_info"]);
    assert_eq!(menu(&plan, "file")[0], "new_window", "a window more is another matter");
}

/// 0021 item 5: Close is about the tab, and Quit about the window.
#[test]
fn close_closes_a_tab_and_quit_the_window() {
    let effect_of = |plan: &KdePlan, name: &str| {
        let own = plan.actions.iter().map(|action| (&action.name, action.effect));
        own.chain(plan.catalog_actions.iter().map(|action| (&action.name, action.effect))).find(|(known, _)| known.0 == name).map(|(_, effect)| effect)
    };
    for plan in [plan(), standard(&without_a_declared_close())] {
        assert_eq!(effect_of(&plan, "file_close"), Some(KdeActionEffect::CloseTabElseWindow));
        assert_eq!(effect_of(&plan, "file_quit"), Some(KdeActionEffect::CloseWindow));
    }
}

/// 0021 item 5, note 1.
#[test]
fn new_window_has_the_keys_of_new_only_where_nothing_is_new() {
    let keys_of = |plan: &KdePlan| {
        let made_by = plan.catalog_actions.iter().find(|action| action.name.0 == "new_window").map(|action| action.made_by.clone());
        let Some(KdeCatalogActionMaker::Custom(custom)) = made_by else { panic!("{made_by:?}") };
        custom.default_shortcuts.iter().map(|keys| keys.0.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(keys_of(&plan()), ["Ctrl+N"]);
    let with_a_new = with_action(HerbariumAction::ExportHere, |action| action.naming = ActionNaming::Standard(StandardActionRole::New));
    let plan = standard(&with_a_new);
    assert_eq!(keys_of(&plan), [""; 0]);
    assert_eq!(menu(&plan, "file")[..3], ["file_new", "new_window", "file_open"]);
}

#[test]
fn a_window_of_documents_that_does_not_say_how_it_houses_them_does_not_conform() {
    let good = plan();
    let housing = good.windows[0].housing.clone();
    for (scene, housing) in [(0, None), (1, housing)] {
        let mut plan = good.clone();
        assert!(plan.windows[scene].housing != housing);
        plan.windows.to_mut()[scene].housing = housing;
        let failures = kde_conformance(&plan, &HERBARIUM_APP);
        assert!(matches!(&failures[..], [failure] if failure.property == "C13"), "{failures:?}");
    }
}

/// 0024 item 3: placed there, and nowhere else.
#[test]
fn what_is_only_a_way_past_is_in_its_message_alone() {
    let definition = toy::with_a_way_past();
    let resolution = resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[]);
    assert_eq!((definition.problems().count(), resolution.diagnostics), (0, vec![]));
    let plan = resolution.plan;
    assert_eq!(kde_conformance(&plan, &definition), []);

    let name = plan.actions.iter().find(|planned| planned.action == OPEN_ANYWAY).unwrap().name.clone();
    assert!(!format!("{:?}", plan.windows[0].frame).contains(&*name.0), "no menu, toolbar or hamburger menu");
    let without_its_button = |plan: &KdePlan| {
        let mut without = plan.clone();
        for part in without.windows.to_mut()[0].parts.to_mut() {
            if let KdePartRealisation::Unreadable(widget) = &mut part.realised_as {
                assert_eq!(widget.way_past.take(), Some(name.clone()));
            }
        }
        without
    };
    assert!(kde_conformance(&without_its_button(&plan), &definition).iter().any(|failure| failure.property == "C2"));
}

// ---- one icon, once ----------------------------------------------------------------------

/// The toy with one icon for both of its exports: "Export To", which is on the toolbar as an
/// icon alone, and "Export Here", which matters this much.
fn with_one_icon_for_exports(export_here: ActionProminence) -> AppDefinition {
    let mut actions = HERBARIUM_APP.actions.to_vec();
    for action in actions.iter_mut().filter(|action| [HerbariumAction::ExportTo.id(), HerbariumAction::ExportHere.id()].contains(&action.id)) {
        let ActionNaming::Named { icon, .. } = &mut action.naming else { panic!("both have names of their own") };
        *icon = SemanticIcon::Extract;
    }
    let mut scenes = HERBARIUM_APP.scenes.to_vec();
    let SceneDeclaration::Browser(browser) = &mut scenes[0] else { panic!("the first scene is a browser") };
    let mut relevant = browser.collection.selection_actions.to_vec();
    relevant.iter_mut().filter(|relevance| relevance.action == HerbariumAction::ExportHere.id()).for_each(|relevance| relevance.prominence = export_here);
    browser.collection.selection_actions = relevant.leak();
    AppDefinition { actions: actions.leak(), scenes: scenes.leak(), ..HERBARIUM_APP }
}

fn drops_from(plan: &KdePlan, id: HerbariumAction) -> Vec<&str> {
    custom(plan, id).tool_bar_menu.iter().flat_map(|menu| menu.actions.iter()).map(|name| &*name.0).collect()
}

/// Ark's Extract has a menu of where to.
#[test]
fn an_icon_that_is_there_already_drops_down_from_its_button() {
    let definition = with_one_icon_for_exports(ActionProminence::InView);
    let plan = standard(&definition);
    assert_eq!(drops_from(&plan, HerbariumAction::ExportHere), ["export-to"]);
    assert_eq!(tool_bar(&plan)[7..], ["view-specimen", "export-here", "<->", "(hamburger_menu)"]);
    // The menu bar has everything all the same.
    assert_eq!(menu(&plan, "specimen")[..2], ["export-to", "export-here"]);

    let changed = |wanted: KdeOverrideChange| {
        let wanted = change(of_action(HerbariumAction::ExportTo), "kde.toolbar.one-icon-once", wanted);
        let resolution = resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[wanted]);
        assert_eq!((resolution.diagnostics, kde_conformance(&resolution.plan, &definition)), (vec![], vec![]));
        assert_eq!(custom(&resolution.plan, HerbariumAction::ExportHere).tool_bar_menu, None);
        tool_bar(&resolution.plan).iter().any(|name| name == "export-to")
    };
    assert!(changed(KdeOverrideChange::Place { on: KdeSurface::MainToolBar, before: None }));
    assert!(!changed(KdeOverrideChange::WithholdFrom(KdeSurface::MainToolBar)));
}

/// There is no button with words that it could drop from.
#[test]
fn an_icon_that_is_there_twice_and_never_with_words_gets_them() {
    let plan = standard(&with_one_icon_for_exports(ActionProminence::InViewIfRoom));
    assert_eq!(tool_bar(&plan)[7..], ["view-specimen", "export-to", "export-here", "<->", "(hamburger_menu)"]);
    // With another icon each, as the toy has them, neither needs any.
    assert!(tool_bar(&self::plan()).contains(&"(export-to)".to_owned()));
}

/// The check, held against a plan with the mistake in it.
#[test]
fn an_unlabelled_twin_and_a_lost_drop_down_are_found() {
    let definition = with_one_icon_for_exports(ActionProminence::InView);
    let good = standard(&definition);
    let properties = |plan: &KdePlan| kde_conformance(plan, &definition).iter().map(|failure| failure.property).collect::<Vec<_>>();
    let tool_bar_of = |plan: &mut KdePlan, change: &dyn Fn(&mut Vec<KdeToolBarEntry>)| {
        let KdeWindowFrame::XmlGuiWindow(gui) = &mut plan.windows.to_mut()[0].frame else { panic!("it has menus") };
        change(gui.tool_bars.to_mut()[0].entries.to_mut());
    };

    let mut twin = good.clone();
    tool_bar_of(&mut twin, &|entries| {
        let same = entries.iter().find(|entry| matches!(&entry.item, KdeToolBarItem::Action { name, .. } if name.0 == "export-here")).unwrap().clone();
        entries.push(KdeToolBarEntry { item: KdeToolBarItem::Action { name: KdeActionName("export-to".into()), priority: KdeToolBarPriority::Low }, ..same });
    });
    assert_eq!(properties(&twin), ["KDE"]);

    let mut dangling = good.clone();
    for planned in dangling.actions.to_mut() {
        if let KdeActionMaker::Custom(KdeCustomAction { tool_bar_menu: Some(menu), .. }) = &mut planned.made_by {
            menu.actions = vec![KdeActionName("nothing-of-ours".into())].into();
        }
    }
    assert_eq!(properties(&dangling), ["C1", "C3"]);
}

// ---- the selection, or else everything -----------------------------------------------------------

const EXPORT_ALL: ActionId = ActionId("export-all");

/// The toy with "Export To" for everything as well, on Ctrl+E. That it is everything is the parameter's
/// default to say.
fn with_export_all(change: impl Fn(&mut ActionDeclaration)) -> AppDefinition {
    let mut everything = ActionDeclaration {
        naming: ActionNaming::Named {
            phrase: PhraseKey("export-to"),
            icon: SemanticIcon::Extract,
            shortcut: Some(ShortcutIntent { primary: true, shift: false, alternate: false, key: ShortcutKey::Character('e') }),
        },
        group: GROUP_HERBARIUM,
        effect: ActionEffect::Performs {
            operation: HerbariumOperation::Export.id(),
            bindings: &[ParamBindingEntry { param: PARAM_SPECIMENS, binding: ParamBinding::Default }, ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask }],
        },
        enabled: ActionAvailability::InADocument,
        ..ActionDeclaration::new(EXPORT_ALL)
    };
    change(&mut everything);
    let mut scenes = HERBARIUM_APP.scenes.to_vec();
    let SceneDeclaration::Browser(browser) = &mut scenes[0] else { panic!("the first scene is a browser") };
    browser.actions = [&[ActionRelevance { action: EXPORT_ALL, prominence: ActionProminence::InView }], browser.actions].concat().leak();
    let definition = AppDefinition { actions: [HERBARIUM_APP.actions, &[everything]].concat().leak(), scenes: scenes.leak(), ..HERBARIUM_APP };
    with_specimens_by_default(definition, ParamDefault::Fixed(ParamConstant::Everything))
}

/// What is exported where nobody says which.
fn with_specimens_by_default(definition: AppDefinition, default: ParamDefault) -> AppDefinition {
    let mut operations = definition.operations.to_vec();
    for operation in operations.iter_mut().filter(|operation| operation.id == HerbariumOperation::Export.id()) {
        let mut params = operation.params.to_vec();
        params.iter_mut().filter(|param| param.id == PARAM_SPECIMENS).for_each(|param| param.default = default);
        operation.params = params.leak();
    }
    AppDefinition { operations: operations.leak(), ..definition }
}

fn keys(plan: &KdePlan, id: ActionId) -> Vec<&str> {
    let planned = plan.actions.iter().find(|action| action.action == id).expect("the action is in the plan");
    let KdeActionMaker::Custom(custom) = &planned.made_by else { panic!("{id:?} is not ours") };
    custom.default_shortcuts.iter().map(|keys| &*keys.0).collect()
}

/// 0019 D16, as in Ark.
#[test]
fn the_keys_for_everything_do_it_to_the_selection_if_there_is_one() {
    let plan = standard(&with_export_all(|_| {}));
    let without = custom(&plan, HerbariumAction::ExportTo).without_a_selection.as_ref().expect("it does the other then");
    assert_eq!((without.does, without.collection), (EXPORT_ALL, list(&plan).collection));
    assert_eq!((keys(&plan, HerbariumAction::ExportTo.id()), keys(&plan, EXPORT_ALL)), (vec!["Ctrl+E"], vec!["Ctrl+Shift+E"]));
    // Each is where it was.
    assert!(menu(&plan, "specimen").contains(&"export-to") && menu(&plan, "herbarium").contains(&"export-all"));

    // The action can say it itself, whatever the default is.
    let bound = with_export_all(|action| {
        action.effect = ActionEffect::Performs {
            operation: HerbariumOperation::Export.id(),
            bindings: &[
                ParamBindingEntry { param: PARAM_SPECIMENS, binding: ParamBinding::Fixed(ParamConstant::Everything) },
                ParamBindingEntry { param: PARAM_DESTINATION, binding: ParamBinding::Ask },
            ],
        };
    });
    for default in [ParamDefault::Fixed(ParamConstant::Everything), ParamDefault::Required] {
        assert_eq!(standard(&with_specimens_by_default(bound, default)), plan, "{default:?}");
    }

    // Whoever thought of Shift already has none left for everything.
    let with_shift = standard(&with_export_all(|action| {
        if let ActionNaming::Named { shortcut: Some(intent), .. } = &mut action.naming {
            intent.shift = true;
        }
    }));
    assert_eq!((keys(&with_shift, HerbariumAction::ExportTo.id()), keys(&with_shift, EXPORT_ALL)), (vec!["Ctrl+Shift+E"], vec![]));
}

#[test]
fn two_commands_that_differ_in_more_than_the_selection_stay_two() {
    let is_two = |definition: AppDefinition| {
        let plan = standard(&definition);
        custom(&plan, HerbariumAction::ExportTo).without_a_selection.is_none() && menu(&plan, "specimen").contains(&"export-to")
    };
    // Without asking where to.
    assert!(is_two(with_export_all(|action| {
        action.effect = ActionEffect::Performs {
            operation: HerbariumOperation::Export.id(),
            bindings: &[ParamBindingEntry { param: PARAM_SPECIMENS, binding: ParamBinding::Default }],
        };
    })));
    // What the other takes is a default that the app works out. Nobody has said that it is everything.
    let worked_out = ParamDefault::Computed { described: MessageKey("exports-beside-the-herbarium") };
    assert!(is_two(with_specimens_by_default(with_export_all(|_| {}), worked_out)));
    // An author who thought of no keys, and one whose keys KDE has another use for.
    for wanted in [None, Some('o')] {
        assert!(is_two(with_export_all(|action| {
            if let ActionNaming::Named { shortcut, .. } = &mut action.naming {
                *shortcut = wanted.map(|letter| ShortcutIntent { primary: true, shift: false, alternate: false, key: ShortcutKey::Character(letter) });
            }
        })));
    }
    // A caller who knows better.
    let mut rules = KdeIdiomRules::STANDARD;
    rules.selection_else_everything = None;
    let plan = resolve_kde(&with_export_all(|_| {}), &rules, &[]).plan;
    assert_eq!((keys(&plan, HerbariumAction::ExportTo.id()), keys(&plan, EXPORT_ALL)), (vec![], vec!["Ctrl+E"]));
}

/// The check, held against plans with a mistake in them.
#[test]
fn an_item_that_follows_the_selection_into_nothing_is_found() {
    let definition = with_export_all(|_| {});
    let good = standard(&definition);
    let problems = |plan: &KdePlan| kde_conformance(plan, &definition).into_iter().map(|failure| failure.problem).collect::<Vec<_>>();
    let doing = |id: ActionId| {
        let mut plan = good.clone();
        for planned in plan.actions.to_mut() {
            if let KdeActionMaker::Custom(KdeCustomAction { without_a_selection: Some(without), .. }) = &mut planned.made_by {
                without.does = id;
            }
        }
        problems(&plan)
    };
    let nothing = doing(ActionId("nothing-of-ours"));
    assert!(nothing.iter().any(|problem| problem.contains("no action of the plan")), "{nothing:?}");
    let wants_one = doing(HerbariumAction::ExportHere.id());
    assert!(wants_one.iter().any(|problem| problem.contains("needs a selection itself")), "{wants_one:?}");
}

#[test]
fn a_dialog_can_say_more_than_the_name_of_its_action() {
    let says = change(of_action(HerbariumAction::ExportTo), "kde.gather.destination-named-after-action", KdeOverrideChange::RelabelDialog(PlanLabel::platform("Export Selection")));
    let resolution = resolved(&[says]);
    assert_eq!((resolution.diagnostics, kde_conformance(&resolution.plan, &HERBARIUM_APP)), (vec![], vec![]));
    assert_eq!(said(&custom(&resolution.plan, HerbariumAction::ExportTo).label), "Export To…");
    let gathering = resolution.plan.gathering.iter().find(|planned| planned.action == HerbariumAction::ExportTo.id()).expect("it asks where to");
    let KdeGatheringDialog::FileDialog(file) = &gathering.dialog else { panic!("it asks for a folder: {:?}", gathering.dialog) };
    assert_eq!((said(&file.title).as_str(), file.accept_label.as_ref().map(said).as_deref()), ("Export Selection", Some("Export")), "the button says what is done, whatever the dialog is called");
}

// ---- jobs -------------------------------------------------------------------------------------

/// 0027 items 3.5 and 4.5: KDE's tracker is all there is without a window, and enough.
#[test]
fn a_job_is_kdes_to_show_and_names_what_it_works_on() {
    let plan = plan();
    for job in plan.jobs.iter() {
        assert_eq!(*job.without_window, [KdeJobSurface::KioJobTracker]);
        assert_eq!((said(&job.about_label).as_str(), said(&job.destination_label).as_str()), ("Herbarium", "Destination"));
    }
    assert_eq!(plan.quit_with_jobs, None, "nothing on KDE ends the process");
}

/// "Cancel" beside "Skip" means stop. By itself it means that one does not know the password.
#[test]
fn a_question_of_a_job_can_be_answered_without_guessing_what_cancel_does() {
    let KdeJobQuestionsPlan { name_taken, password, entry_failed, go_ahead, .. } = plan().job_questions;
    let cancels = [name_taken.cancel, entry_failed.cancel, go_ahead.cancel, password.cancel];
    assert_eq!(cancels, [KdeJobQuestionCancel::StopJob, KdeJobQuestionCancel::StopJob, KdeJobQuestionCancel::StopJob, KdeJobQuestionCancel::Dismiss]);

    let mut rules = KdeIdiomRules::STANDARD;
    rules.job_questions.name_taken.cancel = KdeJobQuestionCancel::Dismiss;
    assert_eq!(resolve_kde(&HERBARIUM_APP, &rules, &[]).plan.job_questions.name_taken.cancel, KdeJobQuestionCancel::Dismiss);
}

/// KDE goes into archives and into nothing else. What a person reads as the source of a file says "archive" only if all that
/// the app opens are some (0052 section 5).
#[test]
fn the_source_of_a_taken_name_is_in_an_archive_only_if_every_document_is_one() {
    let source_with = |contents: &[DocumentContents]| {
        let kinds: Vec<_> = contents.iter().map(|contents| DocumentKindDeclaration { contents: *contents, ..HERBARIUM_APP.documents[0] }).collect();
        let app = AppDefinition { documents: kinds.leak(), ..HERBARIUM_APP };
        resolve_kde(&app, &KdeIdiomRules::STANDARD, &[]).plan.job_questions.name_taken.source
    };
    use DocumentContents::{AnArchive, ItsOwn};
    assert_eq!(source_with(&[AnArchive]), KdeNameTakenSource::InTheArchive);
    assert_eq!(source_with(&[ItsOwn]), KdeNameTakenSource::UnderTheDocument);
    assert_eq!(source_with(&[AnArchive, ItsOwn]), KdeNameTakenSource::UnderTheDocument, "of a job nothing says which kind it is about");
    assert_eq!(plan().job_questions.name_taken.source, KdeNameTakenSource::UnderTheDocument);
}

/// 0036 section 4: a warning, whose Return and Escape both press "Cancel", with the numbers in it. Each part broken once.
#[test]
fn whether_to_go_ahead_is_asked_with_numbers_and_never_by_return() {
    let box_of = plan().job_questions.go_ahead.message_box;
    assert_eq!((box_of.kind, box_of.dangerous), (KdeMessageBoxKind::Warning, true));
    let failures = |change: &dyn Fn(&mut KdePlan)| {
        let mut plan = plan();
        change(&mut plan);
        kde_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    assert_eq!(failures(&|_| ()), [""; 0]);
    assert_eq!(failures(&|plan| plan.job_questions.go_ahead.message_box.dangerous = false), ["C4"]);
    for button in 0..2 {
        assert!(failures(&|plan| drop(plan.job_questions.go_ahead.message_box.buttons.to_mut().remove(button))).contains(&"C12"), "without button {button}");
    }
    let unsaid = |text: &str| diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.to_owned().into() }, shows_final_full_stop: true };
    assert_eq!(failures(&|plan| plan.job_questions.go_ahead.message_box.text = KdeMessageBoxText::Message(unsaid("{worked_on} {item_count}"))), ["C21"]);
    assert_eq!(failures(&|plan| plan.job_questions.go_ahead.so_far.text = unsaid("{item_count} {folders}")), ["C21"]);
    assert_eq!(failures(&|plan| plan.job_questions.go_ahead.lacks_bytes.text = unsaid("{worked_on} {destination} {needed}")), ["C21"]);
    assert_eq!(failures(&|plan| plan.job_questions.go_ahead.lacks_files.text = unsaid("{worked_on} {needed} {free}")), ["C21"]);
    assert_eq!(failures(&|plan| plan.making_folders.of_a_known_total = diogenes_plan::PlanLabel::platform("Making folders: {done}")), ["C21"]);
}

/// C15 (0027 item 3.4). A strip at the bottom of a window is no place without the window.
#[test]
fn a_job_that_serves_the_person_always_has_a_place_to_be_seen() {
    let mut rules = KdeIdiomRules::STANDARD;
    rules.jobs.without_window = vec![KdeJobSurface::WindowJobTracker].into();
    let failures = kde_conformance(&resolve_kde(&HERBARIUM_APP, &rules, &[]).plan, &HERBARIUM_APP);
    let serve_the_person = HERBARIUM_APP.operations.iter().filter(|operation| matches!(operation.runs, OperationRuns::AsJob { serves: OperationJobServes::ThePerson, .. }));
    assert_eq!(failures.iter().map(|failure| failure.property).collect::<Vec<_>>(), vec!["C15"; serve_the_person.count()], "{failures:?}");
    assert!(!failures.is_empty());
}

/// 0030 item 4: KDE has the title of an error and the button, so the plan has neither.
#[test]
fn a_refusal_names_what_was_not_done_in_its_text() {
    let told = plan().refusals;
    assert_eq!(said(&told.line), "“{name}”: {message}");
    assert!(matches!(told.because, Because::Rule { rule: IdiomRuleId("kde.refusal.message-box"), .. }), "{}", told.because);
    let mut rules = KdeIdiomRules::STANDARD;
    rules.refusals.line = "{name}: {message}";
    assert_eq!(said(&resolve_kde(&HERBARIUM_APP, &rules, &[]).plan.refusals.line), "{name}: {message}");
}

#[test]
fn a_refusal_that_looks_like_a_question_does_not_conform() {
    let failures = |change: &dyn Fn(&mut KdeRefusalsPlan)| {
        let mut plan = plan();
        change(&mut plan.refusals);
        kde_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    let says = |text: &'static str| diogenes_plan::PlanMessage { text: PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: true };
    assert_eq!(failures(&|_| ()), [""; 0]);
    assert_eq!(failures(&|told| told.several = says("Try these again?")), ["C16"]);
    assert_eq!(failures(&|told| told.mistake = says("")), ["C16", "KDE"], "and nothing may be without words");
    assert_eq!(failures(&|told| told.settings_not_saved = says("Try to save them again?")), ["C16"]);
    // They are in force.
    assert_eq!(failures(&|told| told.settings_not_saved = told.several.clone()), ["C16"]);
    assert_eq!(failures(&|told| told.line = PlanLabel::platform("{message}")), ["C21"]);
    assert_eq!(failures(&|told| told.line = PlanLabel::platform("“{name}”")), ["C21"]);
    // Which folder, and why, or nobody can do anything about it.
    assert_eq!(failures(&|told| told.setting_not_written.not_allowed = PlanLabel::platform("you are not allowed to")), ["C21"]);
    assert_eq!(failures(&|told| told.setting_not_written.folder = PlanLabel::platform("nothing can be written in “{folder}”")), ["C21"]);
    assert_eq!(failures(&|told| told.setting_not_written.not_said = PlanLabel::platform("")), ["C16", "KDE"]);
}

/// 0033 amendment 50, and 0045 amendment 51.
#[test]
fn a_report_asks_nothing_and_a_storage_that_did_not_start_is_not_blamed_on_a_folder() {
    let plan = plan();
    assert_eq!(said(&plan.job_endings.message.details), "Details");
    let PlanMessageText::Platform { text } = &plan.settings.as_ref().unwrap().no_storage.text else { panic!("the platform says it") };
    assert!(!text.contains("folder") && text.contains("open it again"), "{text}");
}

/// 0048 section 3.
#[test]
fn a_setting_without_exactly_one_default_that_fits_does_not_conform() {
    use diogenes_plan::SettingDefaultPlan;

    let plan = plan();
    let planned: Vec<_> = plan.setting_defaults.iter().map(|default| default.setting).collect();
    let offered: Vec<_> = HERBARIUM_APP.settings.offered_on(Platform::Kde).map(|declared| declared.id).collect();
    assert_eq!(planned, offered, "every one, also those that no page shows, in the order declared");

    let failures = |change: &dyn Fn(&mut Vec<SettingDefaultPlan>)| {
        let mut plan = plan.clone();
        change(plan.setting_defaults.to_mut());
        kde_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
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

/// 0048 section 2: the declared default is `false`, and nobody on KDE would expect that.
#[test]
fn a_setting_with_a_role_is_what_people_are_used_to() {
    let definition = with_a_known_setting();
    let default = |rules: &KdeIdiomRules, overrides: &[KdeOverride]| {
        let resolution = resolve_kde(&definition, rules, overrides);
        (resolution.plan.setting_defaults[0].clone(), resolution.diagnostics)
    };
    let (standard, diagnostics) = default(&KdeIdiomRules::STANDARD, &[]);
    assert_eq!((standard.value, diagnostics), (ParamConstant::Flag(true), vec![]));
    assert!(matches!(standard.because, Because::Rule { rule: IdiomRuleId("kde.setting.folders-before-files"), .. }));

    // A platform on which nothing was found has a row all the same, which says where it was looked for.
    let mut without_a_habit = KdeIdiomRules::STANDARD;
    without_a_habit.setting_roles.to_mut()[0].default = None;
    let (declared, _) = default(&without_a_habit, &[]);
    assert_eq!((declared.value, declared.because), (ParamConstant::Flag(false), standard.because));

    let mut without_a_row = KdeIdiomRules::STANDARD;
    without_a_row.setting_roles.to_mut().clear();
    let (_, diagnostics) = default(&without_a_row, &[]);
    assert!(matches!(diagnostics[..], [IdiomDiagnostic::Unanswered { subject: DeclaredRef::Setting(_), .. }]), "{diagnostics:?}");
}

#[test]
fn an_app_that_knows_better_says_what_a_setting_starts_as() {
    let definition = with_a_known_setting();
    let change = |supersedes, value| KdeOverride {
        subject: DeclaredRef::Setting(SETTING_WITH_NOTES.id()),
        supersedes: IdiomRuleId(supersedes),
        change: KdeOverrideChange::SettingDefault(value),
        reason: "nobody would find anything here",
        cites: "a test",
    };
    let resolve = |change| resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[change]);

    let resolution = resolve(change("kde.setting.folders-before-files", ParamConstant::Flag(false)));
    assert_eq!(resolution.diagnostics, []);
    let planned = &resolution.plan.setting_defaults[0];
    assert_eq!(planned.value, ParamConstant::Flag(false));
    assert!(matches!(planned.because, Because::Override { reason: "nobody would find anything here", .. }));

    // One that has rotted, and one that says what the rule says.
    assert!(matches!(resolve(change("kde.setting.default-as-declared", ParamConstant::Flag(false))).diagnostics[..], [IdiomDiagnostic::OverrideDidNotApply { .. }]));
    assert!(matches!(resolve(change("kde.setting.folders-before-files", ParamConstant::Flag(true))).diagnostics[..], [IdiomDiagnostic::RedundantOverride { .. }]));
    // One that cannot be is applied, and does not conform.
    let wrong = resolve(change("kde.setting.folders-before-files", ParamConstant::Number(1))).plan;
    assert_eq!(kde_conformance(&wrong, &definition).iter().map(|failure| failure.property).collect::<Vec<_>>(), ["C17"]);
}

// ---- settings --------------------------------------------------------------------------

fn settings(plan: &KdePlan) -> &KdeSettingsPlan {
    plan.settings.as_ref().expect("the toy has an action that presents them")
}

/// The guidelines on two states, on few choices, and on what is written like a sentence.
#[test]
fn a_setting_is_set_by_what_it_can_be() {
    let plan = plan();
    let settings = settings(&plan);
    assert_eq!((settings.taken, settings.face, settings.has_help), (KdeSettingsTaken::OnApply, KdePageDialogFace::Auto, false));
    let [page] = &settings.pages[..] else { panic!("the toy has one page: {:?}", settings.pages) };
    assert_eq!(page.icon, KdeIconName("archive-extract".into()));
    let [first, second] = &page.groups[..] else { panic!("the page has two groups") };
    assert_eq!((first.title.as_ref().map(said), second.title.as_ref()), (Some("Scans".to_owned()), None));
    let [resolution, with_notes] = &first.rows[..] else { panic!("the first has two settings") };
    assert_eq!((&resolution.control, &with_notes.control), (&KdeSettingControl::SpinBox, &KdeSettingControl::CheckBox));
    let [content, folder, caption] = &second.rows[..] else { panic!("the second has three") };
    assert!(matches!(&content.control, KdeSettingControl::RadioButtons { choices } if choices.len() <= 3), "{:?}", content.control);
    assert!(matches!(folder.control, KdeSettingControl::FolderRequester { .. }));
    assert_eq!(caption.control, KdeSettingControl::LineEdit);

    // One choice more than can be in sight.
    let mut rules = KdeIdiomRules::STANDARD;
    rules.settings.radio_buttons_up_to = 1;
    let plan = resolve_kde(&HERBARIUM_APP, &rules, &[]).plan;
    assert!(matches!(self::settings(&plan).pages[0].groups[1].rows[0].control, KdeSettingControl::ComboBox { .. }));
}

#[test]
fn what_a_person_reads_beside_a_setting_is_like_a_sentence() {
    let plan = plan();
    let page = &settings(&plan).pages[0];
    let casing = |label: &PlanLabel| match label.text {
        diogenes_plan::PlanLabelText::Phrase { casing, .. } => casing,
        diogenes_plan::PlanLabelText::Platform { .. } => panic!("{label:?} is the app's"),
    };
    assert_eq!(casing(&page.title), diogenes_plan::PlanCasing::Title);
    for group in page.groups.iter() {
        for label in group.title.iter().chain(group.rows.iter().map(|row| &row.label)) {
            assert_eq!(casing(label), diogenes_plan::PlanCasing::Sentence, "{label:?}");
        }
    }
}

#[test]
fn no_dialog_for_settings_that_nothing_shows() {
    let actions: Vec<_> = HERBARIUM_APP.actions.iter().filter(|action| action.id != HerbariumAction::Preferences.id()).copied().collect();
    let definition = AppDefinition { actions: actions.leak(), ..HERBARIUM_APP };
    let plan = resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[]).plan;
    assert_eq!(plan.settings, None);
    assert_eq!(plan.setting_defaults, self::plan().setting_defaults, "what they are does not hang on it");
}

#[test]
fn a_type_of_setting_without_a_control_is_reported() {
    let mut rules = KdeIdiomRules::STANDARD;
    rules.setting_controls.to_mut().retain(|row| row.by != diogenes_idiom_kde::rules::KdeSettingMeans::SpinBox);
    let resolution = resolve_kde(&HERBARIUM_APP, &rules, &[]);
    assert!(matches!(resolution.diagnostics[..], [IdiomDiagnostic::Unanswered { subject: DeclaredRef::Setting(_), .. }]), "{:?}", resolution.diagnostics);
    assert_eq!(failed_properties(&resolution.plan), ["KDE"], "it is on a page and cannot be set");
}

#[test]
fn a_dialog_that_cannot_set_everything_does_not_conform() {
    let failures = |change: &dyn Fn(&mut KdeSettingsPlan)| {
        let mut plan = plan();
        change(plan.settings.as_mut().expect("there is one"));
        kde_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    assert_eq!(failures(&|_| ()), [""; 0]);
    assert_eq!(failures(&|settings| drop(settings.pages.to_mut()[0].groups.to_mut()[0].rows.to_mut().pop())), ["KDE"], "one is missing");
    assert_eq!(
        failures(&|settings| {
            let rows = &mut settings.pages.to_mut()[0].groups.to_mut()[0].rows;
            let twice = rows[0].clone();
            rows.to_mut().push(twice);
        }),
        ["KDE"],
        "one is there twice"
    );
    assert_eq!(failures(&|settings| settings.pages.to_mut()[0].groups.to_mut()[0].rows.to_mut()[0].control = KdeSettingControl::CheckBox), ["KDE"], "a number by a check box");
    assert_eq!(
        failures(&|settings| {
            if let KdeSettingControl::RadioButtons { choices } = &mut settings.pages.to_mut()[0].groups.to_mut()[1].rows.to_mut()[0].control {
                choices.to_mut().pop();
            }
        }),
        ["KDE"],
        "a choice that nobody can make"
    );
    assert_eq!(failures(&|settings| settings.pages.to_mut()[0].groups.to_mut()[0].rows.to_mut()[0].setting = SETTING_TRUSTED_SOURCES), ["KDE", "KDE"], "one that is for scripts, in place of another");

    let mut without = plan();
    without.settings = None;
    assert_eq!(failed_properties(&without), ["KDE"], "an action shows a dialog that is not there");
}

// ---- the filter, the panel, a row in doubt, Properties ----------------------------------------

fn realised(plan: &KdePlan, id: PartId) -> &KdePartRealisation {
    let parts = plan.windows.iter().flat_map(|window| window.parts.iter());
    &parts.into_iter().find(|part| part.part == id).expect("the plan has the part").realised_as
}

#[test]
fn a_search_finds_whatever_the_capitals_and_opens_what_it_found() {
    let KdePartRealisation::FilterBar { ignoring_case: true, opens_folders_up_to: Some(1..), nothing_found, .. } = realised(&plan(), PART_FILTER).clone() else {
        panic!("{:?}", realised(&plan(), PART_FILTER))
    };
    assert_ne!(said(&nothing_found.text), said(&list(&plan()).empty.document_is_empty.told().unwrap().text), "that nothing was found is not that nothing is there");

    // In a list without folders there is none to open.
    let mut collections = HERBARIUM_APP.collections.to_vec();
    collections.iter_mut().for_each(|collection| collection.shape = diogenes_ui_hints::CollectionShape::Flat);
    let flat = standard(&AppDefinition { collections: collections.leak(), ..HERBARIUM_APP });
    assert!(matches!(realised(&flat, PART_FILTER), KdePartRealisation::FilterBar { opens_folders_up_to: None, .. }));
}

/// 0061 section 7. What such a folder stands for, with everything in it, as Ark has it, and that its row says how much is shown, come together.
#[test]
fn a_folder_that_is_only_on_the_way_says_how_much_of_it_is_shown() {
    fn says(plan: &KdePlan) -> Option<&KdePartlyShownPlan> {
        match realised(plan, PART_FILTER) {
            KdePartRealisation::FilterBar { partly_shown, .. } => partly_shown.as_ref(),
            other => panic!("{other:?}"),
        }
    }
    let plan = plan();
    let partly_shown = says(&plan).expect("the specimens are in folders");
    assert_eq!((partly_shown.stands_for, partly_shown.in_a_cell.as_ref().map(|cell| cell.column)), (KdeFolderOnTheWay::IsTheWholeFolder, Some(COLUMN_SCAN_SIZE)));
    assert_eq!(diogenes_plan::render_message(&partly_shown.text, HERBARIUM_APP.messages), "{files} of {total} files");
    assert_eq!(diogenes_plan::render_message(&partly_shown.text_of_one, HERBARIUM_APP.messages), "{files} of {total} file");
    assert_eq!(diogenes_plan::render_message(&partly_shown.in_a_cell.as_ref().unwrap().text, HERBARIUM_APP.messages), "{more_files}", "what comes along, and no word that would be cut");

    let with = |change: &dyn Fn(&mut CollectionDeclaration)| {
        let mut collections = HERBARIUM_APP.collections.to_vec();
        collections.iter_mut().for_each(change);
        resolve_kde(&AppDefinition { collections: collections.leak(), ..HERBARIUM_APP }, &KdeIdiomRules::STANDARD, &[]).plan
    };
    assert_eq!(says(&with(&|collection| collection.shape = diogenes_ui_hints::CollectionShape::Flat)), None, "nothing has anything in it");
    let without_sizes = with(&|collection| collection.columns = collection.columns.iter().filter(|column| column.value != CellValueType::ByteCount).cloned().collect::<Vec<_>>().leak());
    assert_eq!(says(&without_sizes).expect("there are folders").in_a_cell, None, "it is said where no column says it");

    let spoilt = |spoil: fn(&mut KdePartlyShownPlan)| {
        move |plan: &mut KdePlan| {
            let parts = plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut());
            parts.filter_map(|part| if let KdePartRealisation::FilterBar { partly_shown, .. } = &mut part.realised_as { partly_shown.as_mut() } else { None }).for_each(spoil);
        }
    };
    fn text(text: &'static str) -> diogenes_plan::PlanMessage { diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: false } }
    assert_fails("C21", "it has no `{total}`", spoilt(|says| says.text = text("{files} files")));
    assert_fails("C21", "it has no `{files}`", spoilt(|says| says.text = text("of {total} files")));
    assert_fails("C21", "says “{files} file”: it has no `{total}`", spoilt(|says| says.text_of_one = text("{files} file")));
    let not_said = "does not say how many files are not shown, so the folder looks like one that is shown whole";
    assert_fails("KDE", not_said, spoilt(|says| says.in_a_cell.as_mut().unwrap().text = text("{total} files")));
    assert_fails("KDE", not_said, spoilt(|says| says.in_a_cell.as_mut().unwrap().text = text("{files} files")));
    assert_fails("KDE", "which no list of the plan has", spoilt(|says| says.in_a_cell.as_mut().unwrap().column = ColumnId("toy.nowhere")));
    let mut with_both = plan.clone();
    spoilt(|says| says.in_a_cell.as_mut().unwrap().text = text("{files} of {total}"))(&mut with_both);
    assert!(failed_properties(&with_both).is_empty(), "who has both numbers can tell");
}

#[test]
fn an_empty_document_is_called_what_it_is() {
    assert_eq!(said(&list(&plan()).empty.document_is_empty.told().unwrap().text), "Herbarium is empty");
}

#[test]
fn a_panel_comes_with_what_shows_and_hides_it() {
    let plan = plan();
    assert!(matches!(realised(&plan, PART_DETAILS), KdePartRealisation::InfoPanel { shown_at_first: true, .. }));
    let toggles = |action: &&KdeCatalogActionPlan| action.effect == KdeActionEffect::ToggleInfoPanel;
    let command = plan.catalog_actions.iter().find(toggles).expect("there is a command for it");
    assert!(matches!(&command.made_by, KdeCatalogActionMaker::Custom(custom) if custom.default_shortcuts[..] == [KdeKeySequence("F11".into())]), "{command:?}");

    let mut without_a_command = plan.clone();
    without_a_command.catalog_actions.to_mut().retain(|action| action.effect != KdeActionEffect::ToggleInfoPanel);
    gui_mut(&mut without_a_command).menu_bar.to_mut().iter_mut().for_each(|menu| menu.entries.to_mut().retain(|entry| entry.item != KdeMenuItem::Action(command.name.clone())));
    assert_eq!(failed_properties(&without_a_command), ["KDE"]);
    let mut in_no_menu = plan.clone();
    gui_mut(&mut in_no_menu).menu_bar.to_mut().iter_mut().for_each(|menu| menu.entries.to_mut().retain(|entry| entry.item != KdeMenuItem::Action(command.name.clone())));
    assert_eq!(failed_properties(&in_no_menu), ["KDE"]);

    // Without a panel there is nothing to show.
    let mut scenes = HERBARIUM_APP.scenes.to_vec();
    for scene in &mut scenes {
        if let SceneDeclaration::Browser(browser) = scene {
            browser.detail = None;
        }
    }
    let without = standard(&AppDefinition { scenes: scenes.leak(), ..HERBARIUM_APP });
    assert!(!without.catalog_actions.iter().any(|action| toggles(&action)));
}

/// The herbarium, in which a specimen has a name and another form of that.
fn with_a_name_in_two_forms() -> AppDefinition {
    let mut sheets = HERBARIUM_APP.fact_sheets.to_vec();
    sheets.iter_mut().for_each(|sheet| {
        let name = FactDeclaration { label: PhraseKey("name"), ..FactDeclaration::new(FactId("specimen")) };
        let spelled = FactDeclaration { label: sheet.facts[0].label, another_form_of: Some(FactId("specimen")), ..FactDeclaration::new(FactId("specimen-spelled")) };
        sheet.facts = [&[name, spelled], sheet.facts].concat().leak();
    });
    AppDefinition { fact_sheets: sheets.leak(), ..HERBARIUM_APP }
}

const WHOLE: KdeFactValueLines = KdeFactValueLines::AsManyAsItTakesBrokenAnywhere { most_lines_in_sight: 12, without_its_middle_if_longer_than_a_tool_tip: true };

/// A name often has no place where a line could end, and a date has: the panel is narrow. What the name does not show is not cut out of its other form (0075).
#[test]
fn in_the_panel_a_name_has_one_line_and_every_other_value_what_it_takes() {
    let plan = standard(&with_a_name_in_two_forms());
    let KdePartRealisation::InfoPanel { values: KdeFactValueLines::AsManyAsItTakes, facts, .. } = realised(&plan, PART_DETAILS) else { panic!("{:?}", realised(&plan, PART_DETAILS)) };
    let stands: Vec<_> = facts.iter().map(|fact| (fact.fact, fact.value, fact.place)).collect();
    let (two, others) = stands.split_at(2);
    assert_eq!(
        two,
        [
            (FactId("specimen"), Some(KdeFactValueLines::OneLineCutInItsMiddle), KdeFactValuePlace::BesideItsLabel),
            (FactId("specimen-spelled"), Some(WHOLE), KdeFactValuePlace::BelowItsLabel),
        ],
        "the first is called as the column that says which row is what"
    );
    let as_the_part_has_it = |(_, value, place): &(FactId, Option<KdeFactValueLines>, KdeFactValuePlace)| value.is_none() && *place == KdeFactValuePlace::BesideItsLabel;
    assert!(others.len() > 3 && others.iter().all(as_the_part_has_it), "{others:?}");
    // In a dialog there is room.
    let in_the_dialog = plan.windows.iter().flat_map(|window| window.parts.iter()).find_map(|part| if let KdePartRealisation::FormRows { values, facts } = &part.realised_as { Some((*values, facts)) } else { None });
    assert!(matches!(in_the_dialog, Some((KdeFactValueLines::AsManyAsItTakes, facts)) if facts.iter().all(|fact| as_the_part_has_it(&(fact.fact, fact.value, fact.place)))), "{in_the_dialog:?}");
}

/// The rule is a default. It is written down where it decided something, and nowhere else.
#[test]
fn how_another_form_of_a_name_stands_is_a_rule_that_a_caller_can_set() {
    let definition = with_a_name_in_two_forms();
    // A change that names a rule is refused if that decided nothing there.
    let refused = |definition: &AppDefinition| {
        let another_title = change(DeclaredRef::Part(PART_DETAILS), "kde.detail.another-form-of-a-name-is-whole", KdeOverrideChange::Relabel(PlanLabel::platform("Facts")));
        resolve_kde(definition, &KdeIdiomRules::STANDARD, &[another_title]).diagnostics.len()
    };
    assert_eq!((refused(&definition), refused(&HERBARIUM_APP)), (0, 1));

    let mut rules = KdeIdiomRules::STANDARD;
    rules.detail_in_browser.other_form_of_the_name = KdeOtherFormRule { value: KdeFactValueLines::AsManyAsItTakes, place: KdeFactValuePlace::BesideItsLabel, ..rules.detail_in_browser.other_form_of_the_name };
    let plan = resolve_kde(&definition, &rules, &[]).plan;
    let KdePartRealisation::InfoPanel { facts, .. } = realised(&plan, PART_DETAILS) else { panic!("there is a panel") };
    assert_eq!((facts[1].value, facts[1].place), (None, KdeFactValuePlace::BesideItsLabel));
    assert_eq!(kde_conformance(&plan, &definition), []);
}

/// By itself, or because the part has it so for every fact that says nothing.
#[test]
fn another_form_of_a_fact_that_is_cut_is_refused() {
    let definition = with_a_name_in_two_forms();
    let failures = |change: fn(&mut KdeFactValueLines, &mut KdeFactPlan)| {
        let mut plan = standard(&definition);
        let part = plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut()).find(|part| part.part == PART_DETAILS).unwrap();
        let KdePartRealisation::InfoPanel { values, facts, .. } = &mut part.realised_as else { panic!("{part:?}") };
        change(values, &mut facts.to_mut()[1]);
        kde_conformance(&plan, &definition).into_iter().map(|failure| failure.problem).collect::<Vec<_>>()
    };
    const CUT: KdeFactValueLines = KdeFactValueLines::OneLineCutInItsMiddle;
    let says = ["the fact `specimen-spelled` is another form of `specimen` and is cut in its middle, so the two can read the same and what sets them apart is not seen"];
    assert_eq!(failures(|_, spelled| spelled.value = Some(CUT)), says);
    assert_eq!(failures(|values, spelled| (*values, spelled.value) = (CUT, None)), says);
    assert_eq!(failures(|values, _| *values = CUT), [""; 0], "what it says for itself holds");
}

/// "Properties → Properties for [file name]", say the guidelines.
#[test]
fn properties_say_of_what() {
    let plan = plan();
    let titles: Vec<_> = plan.windows.iter().filter_map(|window| if let KdeWindowFrame::Dialog { title } = &window.frame { Some(said(title)) } else { None }).collect();
    assert_eq!(titles, ["Properties for {document}"]);
}

/// Never by colour alone (0024 item 3).
#[test]
fn a_row_in_doubt_says_so_in_words() {
    let failures = |change: &dyn Fn(&mut KdeRowInDoubtPlan)| {
        let mut plan = plan();
        change(&mut plan.row_in_doubt);
        failed_properties(&plan)
    };
    assert_eq!(failures(&|_| ()), [""; 0]);
    assert_eq!(failures(&|row| row.description = tells("")), ["KDE"]);
}

fn tells(text: &'static str) -> diogenes_plan::PlanMessage {
    diogenes_plan::PlanMessage { text: PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: true }
}

// ---- the end of a job -------------------------------------------------------------------------

#[test]
fn an_end_that_does_not_say_how_many_or_of_what_does_not_conform() {
    let failures = |change: &dyn Fn(&mut KdeJobEndingsPlan)| {
        let mut plan = plan();
        change(&mut plan.job_endings);
        kde_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    assert_eq!(failures(&|_| ()), [""; 0]);
    let without_a_number: [fn(&mut KdeJobEndingsPlan); 6] = [
        |endings| endings.left_out_many = tells("Some were left out."),
        |endings| endings.left_incomplete_many = tells("Some could not be removed."),
        |endings| endings.called_otherwise_many = tells("Some have another name."),
        |endings| endings.kept_as_chosen_many = tells("Some were kept."),
        |endings| endings.in_place_many = tells("Many were finished."),
        |endings| endings.report.not_named_many = tells("More are not named."),
    ];
    for spoil in without_a_number {
        assert_eq!(failures(&spoil), ["C21"]);
    }
    assert_eq!(failures(&|endings| endings.left_out_one = tells("{count} was left out.")), ["KDE"], "“1 was left out”");
    assert_eq!(failures(&|endings| endings.in_place_some = endings.in_place_many.clone()), ["C21"], "nobody knows how many");
    assert_eq!(failures(&|endings| endings.in_place_perhaps = endings.in_place_some.clone()), ["KDE"], "nobody knows whether there are any");
    assert_eq!(failures(&|endings| endings.report.now_called = tells("It has another name.")), ["C21"]);
    // It may be all that anybody sees, over no window.
    assert_eq!(failures(&|endings| endings.report.text = tells("Not everything is as you asked.")), ["C21"]);
    assert_eq!(failures(&|endings| endings.line = PlanLabel::platform("{message}")), ["C21"]);
    assert_eq!(failures(&|endings| endings.line = PlanLabel::platform("{worked_on}")), ["C21"]);
    assert_eq!(failures(&|endings| endings.message.details = PlanLabel::platform("")), ["KDE"]);
}

/// 0059 section 4.
#[test]
fn a_box_about_a_job_says_in_its_title_what_came_of_it() {
    let failures = |change: &dyn Fn(&mut KdePlan)| {
        let mut plan = plan();
        change(&mut plan);
        kde_conformance(&plan, &HERBARIUM_APP).iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    assert_eq!(failures(&|_| ()), [""; 0]);
    let titles: [fn(&mut KdePlan) -> &mut KdeTitleOfWorkedOn; 3] =
        [|plan| &mut plan.not_done.title, |plan| &mut plan.job_endings.left_behind_title, |plan| &mut plan.job_endings.report.title];
    for title in titles {
        let one = |spoil: &dyn Fn(&mut KdeTitleOfWorkedOn), says: &str| {
            let failed = failures(&|plan| spoil(title(plan)));
            assert!(matches!(&failed[..], [only] if only.contains(says)), "{says}: {failed:?}");
        };
        let act = if title(&mut plan()).named.text == plan().not_done.title.named.text { "{act} " } else { "" };
        let words = |text: &str| PlanLabel { text: diogenes_plan::PlanLabelText::Platform { text: format!("{act}{text}").into() }, ..PlanLabel::platform("") };
        one(&|title| title.named = words("Something"), "it has no `{worked_on}`");
        // It would have a hole in it.
        one(&|title| title.nameless = words("from {worked_on}"), "nobody fills `{worked_on}` there");
        // That is what the job was called while it ran.
        one(&|title| title.named = words("{activity} {worked_on}"), "nobody fills `{activity}` there");
        one(&|title| title.nameless = words("{activity}"), "nobody fills `{activity}` there");
    }
    for spoil in [|title: &mut KdeTitleOfWorkedOn| title.named = PlanLabel::platform("No {worked_on}"), |title: &mut KdeTitleOfWorkedOn| title.nameless = PlanLabel::platform("No")] {
        let failed = failures(&|plan| spoil(&mut plan.not_done.title));
        assert!(matches!(&failed[..], [only] if only.contains("it has no `{act}`")), "{failed:?}");
    }
    // Nor may it say nothing at all.
    for spoil in [|plan: &mut KdePlan| plan.job_endings.left_behind_title.nameless = PlanLabel::platform(""), |plan: &mut KdePlan| plan.jobs.to_mut()[0].act = PlanLabel::platform("")] {
        assert_eq!(failures(&spoil).len(), 1);
    }
}

/// "Could Not Export", from "Exporting" beside the job while it runs.
#[test]
fn a_job_has_its_act_as_a_bare_verb() {
    let plan = plan();
    let job = plan.jobs.iter().find(|job| job.operation == HerbariumOperation::Export.id()).unwrap();
    assert_eq!((said(&job.activity).as_str(), said(&job.act).as_str()), ("Exporting", "Export"));
    assert!(plan.jobs.iter().all(|job| job.act.access_key.is_none()), "it is in a title, and on no button");
}

/// One word cannot stand in both places. Neither has an access key, for neither is on a button.
#[test]
fn a_job_is_relabelled_by_both_of_its_words() {
    let of_a_job = |words| change(DeclaredRef::Operation(HerbariumOperation::Export.id()), "kde.job.both-trackers", words);
    let [activity, act] = ["Pressing", "Press"].map(PlanLabel::platform);
    let both = KdeOverrideChange::RelabelJob { activity: activity.clone(), act: act.clone().with_access_key('p') };
    let plan = conformant(&[of_a_job(both)]);
    let job = plan.jobs.iter().find(|job| job.operation == HerbariumOperation::Export.id()).unwrap();
    assert_eq!((&job.activity, &job.act), (&activity, &act));
    let resolution = resolved(&[of_a_job(KdeOverrideChange::Relabel(act))]);
    assert!(matches!(&resolution.diagnostics[..], [IdiomDiagnostic::Unanswered { problem, .. }] if problem.contains("RelabelJob")), "{:?}", resolution.diagnostics);
}

/// "Extracting 1 items".
#[test]
fn one_thing_is_no_number_where_a_job_asks_whether_to_go_ahead() {
    let failures = |change: &dyn Fn(&mut KdeGoAheadPlan)| {
        let mut plan = plan();
        change(&mut plan.job_questions.go_ahead);
        kde_conformance(&plan, &HERBARIUM_APP).iter().map(|failure| failure.property).collect::<Vec<_>>()
    };
    assert_eq!(failures(&|_| ()), [""; 0]);
    let KdeMessageBoxText::Message(of_several) = plan().job_questions.go_ahead.message_box.text else { panic!("it has a text") };
    assert_eq!(failures(&|asks| asks.text_of_one = of_several.clone()), ["C12"]);
    assert_eq!(failures(&|asks| asks.so_far.text_of_one = None), ["C12"]);
    assert_eq!(failures(&|asks| asks.lacks_files.text_of_one = Some(tells("“{worked_on}” makes one file, and there is room for {free}."))), ["C21"], "where?");
}

/// 0051 section 6. The herbarium holds no archive and extracts nothing, so whatever says so here is a rule that took one app's
/// words for the platform's. Its plans had such sentences for days, and nobody noticed.
#[test]
fn the_rules_say_nothing_that_only_an_archive_manager_could() {
    let mut words = platform_words(&plan());
    // The question before quitting is no part of this plan, because nothing on KDE quits with a job undone.
    let KdeQuitWithJobsRule { title, text, proceed, .. } = KdeIdiomRules::STANDARD.quit_with_jobs;
    words.extend([title, text, proceed].map(str::to_owned));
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
    let stated = statements(&KdeIdiomRules::STANDARD);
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

    let fails = |property: &str, says: &str, change: &dyn Fn(&mut KdePlan)| {
        let mut plan = plan();
        change(&mut plan);
        let failures: Vec<String> = kde_conformance(&plan, &HERBARIUM_APP).iter().map(ToString::to_string).collect();
        assert!(failures.len() == 1 && failures[0].starts_with(&format!("{property}: ")) && failures[0].contains(says), "{property}, “{says}”: {failures:#?}");
    };
    let tells = |text: &'static str| diogenes_plan::PlanMessage { text: diogenes_plan::PlanMessageText::Platform { text: text.into() }, shows_final_full_stop: true };
    fails("C12", "has to say `{go_on}`", &|plan: &mut KdePlan| {
        let KdeGuiItem::Custom { label, .. } = &mut plan.job_questions.go_ahead.message_box.buttons.to_mut()[0].gui_item else { panic!("it has words of its own") };
        *label = PlanLabel::platform("Extract Anyway");
    });
    fails("C21", "what says which job asks", &|plan: &mut KdePlan| plan.job_questions.go_ahead.about = PlanLabel::platform("“{worked_on}”"));
    fails("C21", "what says which job asks", &|plan: &mut KdePlan| plan.job_questions.go_ahead.about = PlanLabel::platform("{activity}"));
    fails("C12", "into its own words", &|plan: &mut KdePlan| plan.job_questions.go_ahead.lacks_bytes.title = PlanLabel::platform("{activity} Without Enough Space?"));
    fails("C12", "into its own words", &|plan: &mut KdePlan| plan.job_questions.go_ahead.lacks_files.text = tells("{activity} makes {needed} files, and “{destination}” has room for {free}."));
    fails("C12", "nothing says what the button for that is called", &|plan: &mut KdePlan| plan.jobs.to_mut()[1].go_on = None);
    fails("C12", "never asks whether to go ahead", &|plan: &mut KdePlan| plan.jobs.to_mut()[0].go_on = Some(PlanLabel::platform("Open Anyway")));
}

/// "Cancel" has the letter c in every such question, by `KStandardGuiItem`, and so the other gives way.
#[test]
fn the_button_that_goes_on_has_another_letter_than_cancel() {
    let mut phrases = HERBARIUM_APP.phrases.to_vec();
    phrases.push(PhraseDeclaration { title_style: "Continue Copying", access_key: Some('c'), ..PhraseDeclaration::new(PhraseKey("continue-copying")) });
    phrases.push(PhraseDeclaration { title_style: "Copy the Rest", access_key: Some('c'), ..PhraseDeclaration::new(PhraseKey("copy-the-rest")) });
    let with = |go_on| {
        let mut operations = HERBARIUM_APP.operations.to_vec();
        let export = operations.iter_mut().find(|operation| operation.id == HerbariumOperation::Export.id()).unwrap();
        let OperationRuns::AsJob { doubts, .. } = &mut export.runs else { panic!("it is a job") };
        *doubts = OperationJobDoubts::MayAsk { go_on: PhraseKey(go_on) };
        AppDefinition { phrases: phrases.clone().leak(), operations: operations.leak(), ..HERBARIUM_APP }
    };
    for (go_on, letter) in [("continue-copying", 'o'), ("copy-the-rest", 't')] {
        let app = with(go_on);
        let mut plan = resolve_kde(&app, &KdeIdiomRules::STANDARD, &[]).plan;
        let job = plan.jobs.iter().position(|job| job.operation == HerbariumOperation::Export.id()).unwrap();
        assert_eq!(plan.jobs[job].go_on.as_ref().unwrap().access_key, Some(letter));
        assert_eq!(kde_conformance(&plan, &app), []);

        plan.jobs.to_mut()[job].go_on.as_mut().unwrap().access_key = Some('c');
        let failures: Vec<String> = kde_conformance(&plan, &app).iter().map(ToString::to_string).collect();
        assert!(failures.len() == 1 && failures[0].contains("the access key of KDE's own “Cancel”"), "{failures:?}");
    }
}

// ---- columns by keys (0056) --------------------------------------------------------------

fn supplied<'a>(plan: &'a KdePlan, name: &str) -> &'a KdeCatalogActionPlan {
    plan.catalog_actions.iter().find(|action| action.name.0 == name).unwrap_or_else(|| panic!("there is no `{name}`"))
}

/// The words of a `KActionMenu`, and what is in it.
fn action_menu<'a>(plan: &'a KdePlan, name: &str) -> (String, Vec<&'a str>) {
    let KdeCatalogActionMaker::ActionMenu { label, items, .. } = &supplied(plan, name).made_by else { panic!("`{name}` has no menu") };
    let items = items.iter().map(|item| match item {
        KdeMenuItem::Action(name) => &*name.0,
        KdeMenuItem::Separator => "----",
        KdeMenuItem::Submenu(menu) => &*menu.name,
    });
    (render_label(label, HERBARIUM_APP.phrases), items.collect())
}

#[test]
fn a_list_is_sorted_and_its_columns_are_chosen_in_the_view_menu() {
    let plan = plan();
    // Not by the kind, which is not sortable, though it can be shown; and the name cannot be put away.
    assert_eq!(action_menu(&plan, "sort"), ("Sort By".to_owned(), vec!["sort_by_name", "sort_by_scan-size", "sort_by_collected", "----", "ascending", "descending"]));
    assert_eq!(action_menu(&plan, "additional_info"), ("Show Additional Information".to_owned(), vec!["show_scan-size", "show_collected", "show_kind", "----", "reset_columns"]));

    // One row "Scan Size" in the dialog for shortcuts sorts, and one shows.
    let category = |name| supplied(&plan, name).category.as_ref().map(|category| render_label(category, HERBARIUM_APP.phrases));
    assert_eq!([category("sort_by_scan-size"), category("show_scan-size"), category("sort")], [Some("Sorting".to_owned()), Some("Show Field".to_owned()), None]);

    let list = list(&plan);
    let words = |column| {
        let words = list.columns.iter().find(|planned| planned.column == column)?.sort_words.as_ref()?;
        Some([&words.ascending, &words.descending].map(|words| render_label(words, HERBARIUM_APP.phrases)))
    };
    assert_eq!(words(COLUMN_NAME), Some(["A-Z", "Z-A"].map(str::to_owned)));
    assert_eq!(words(COLUMN_SCAN_SIZE), Some(["Smallest First", "Largest First"].map(str::to_owned)));
    assert_eq!(words(COLUMN_COLLECTED), Some(["Oldest First", "Newest First"].map(str::to_owned)));
    assert_eq!(words(COLUMN_KIND), None);

    let memory = list.column_memory.as_ref().expect("the list has several columns");
    assert_eq!((&*memory.remembered_as, memory.widths), ("specimen-list-columns", diogenes_plan::PlannedWidthMemory::Kept));
    assert_eq!(list.sort_offer, diogenes_plan::PlannedSortOffer::EverySortable);
}

/// 0056 section 5: each thing that would leave somebody without a pointer behind, and what notices.
#[test]
fn a_column_that_no_key_reaches_is_noticed() {
    let cases = [("C18", "sort", "sort_by_scan-size"), ("C18", "sort", "descending"), ("C18", "additional_info", "show_kind"), ("C19", "additional_info", "reset_columns")];
    for (property, menu, gone) in cases {
        let mut plan = plan();
        let action = plan.catalog_actions.to_mut().iter_mut().find(|action| action.name.0 == menu).unwrap();
        let KdeCatalogActionMaker::ActionMenu { items, .. } = &mut action.made_by else { panic!("`{menu}` has no menu") };
        items.to_mut().retain(|item| !matches!(item, KdeMenuItem::Action(name) if name.0 == gone));
        assert_eq!(failed_properties(&plan), [property], "{gone}");
    }

    // Nothing leads to either menu.
    let mut without = plan();
    let KdeWindowFrame::XmlGuiWindow(gui) = &mut without.windows.to_mut()[0].frame else { panic!("it has menus") };
    let view = gui.menu_bar.to_mut().iter_mut().find(|menu| menu.name == "view").unwrap();
    view.entries.to_mut().retain(|entry| !matches!(&entry.item, KdeMenuItem::Action(name) if name.0 == "sort" || name.0 == "additional_info"));
    let failed = failed_properties(&without);
    assert!(failed.contains(&"C18") && failed.contains(&"C19"), "{failed:?}");
}

#[test]
fn two_rows_alike_in_the_dialog_for_shortcuts_are_noticed() {
    let mut plan = plan();
    for action in plan.catalog_actions.to_mut() {
        action.category = None;
    }
    let failures = kde_conformance(&plan, &HERBARIUM_APP);
    let alike: Vec<_> = failures.iter().filter(|failure| failure.problem.contains("dialog for shortcuts")).collect();
    assert_eq!((alike.len(), failures.len()), (2, 2), "the size and the date: {failures:?}");
}

#[test]
fn columns_that_are_kept_as_nothing_are_noticed() {
    let mut plan = plan();
    for part in plan.windows.to_mut()[0].parts.to_mut() {
        if let KdePartRealisation::TreeView(view) = &mut part.realised_as {
            view.column_memory.as_mut().expect("the list has several columns").remembered_as = "".into();
        }
    }
    assert_eq!(failed_properties(&plan), ["KDE"]);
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
        let resolved = resolve_kde(&definition, &KdeIdiomRules::STANDARD, &[]).plan;
        let KdePartRealisation::InfoPanel { several_selected, .. } = &resolved.windows.iter().flat_map(|window| window.parts.iter()).find(|part| part.part == PART_DETAILS).unwrap().realised_as else { panic!("no part with facts") };
        several_selected.is_some()
    };
    assert_eq!([DetailSubject::Document, DetailSubject::Selection, DetailSubject::SelectionElseDocument].map(headed), [false, true, true]);
}

/// What the realiser had in Rust before there was an order (0054): the same `if`s, over every combination of what can be true of a job,
/// those too that never are.
#[test]
fn a_jobs_line_tells_what_it_told_before_there_was_an_order_and_that_it_cleans_up() {
    let before = |holds: &dyn Fn(JobCircumstance) -> bool| {
        // It is shown no more.
        if holds(JobCircumstance::ToldToStop) {
            return None;
        }
        // The one text that is new.
        if holds(JobCircumstance::CleaningUp) {
            return Some(JobCircumstance::CleaningUp);
        }
        if holds(JobCircumstance::AsksSomething) {
            return Some(JobCircumstance::AsksSomething);
        }
        if holds(JobCircumstance::Queued) {
            return Some(JobCircumstance::Queued);
        }
        (holds(JobCircumstance::MakesFolders) && !holds(JobCircumstance::StandsStill)).then_some(JobCircumstance::MakesFolders)
    };
    let plan = plan();
    for combination in 0..1_u32 << JobCircumstance::ALL.len() {
        let members: Vec<_> = JobCircumstance::ALL.iter().enumerate().filter(|(bit, _)| combination & 1 << bit != 0).map(|(_, member)| *member).collect();
        assert_eq!(plan.job_line.told(members.iter().copied().collect()), before(&|circumstance| members.contains(&circumstance)), "{members:?}");
    }
}

fn failures_with(change: impl Fn(&mut KdePlan)) -> Vec<String> {
    let mut plan = plan();
    change(&mut plan);
    kde_conformance(&plan, &HERBARIUM_APP).iter().map(ToString::to_string).collect()
}

fn assert_fails(property: &str, says: &str, change: impl Fn(&mut KdePlan)) {
    let failures = failures_with(change);
    assert!(failures.len() == 1 && failures[0].starts_with(&format!("{property}: ")) && failures[0].contains(says), "{property}, “{says}”: {failures:#?}");
}

/// 0067 section 1. The message has to say enough to mend the plan by.
#[test]
fn a_column_as_wide_as_a_text_that_there_is_not_is_refused() {
    fn columns(plan: &mut KdePlan) -> &mut Vec<KdeColumnPlan> {
        match &mut plan.windows.to_mut()[0].parts.to_mut()[0].realised_as {
            KdePartRealisation::TreeView(view) => view.columns.to_mut(),
            other => panic!("the collection is {other:?}"),
        }
    }
    let says = |column: ColumnId, value: CellValueType| {
        format!("the column `{}` of the part `{}` asks to be as wide as the widest text of a `{value:?}`, and there is none: write `Characters(n)`", column.0, PART_SPECIMENS.0)
    };
    for (column, value) in [(COLUMN_NAME, CellValueType::Text), (COLUMN_KIND, CellValueType::Kind)] {
        assert_fails("C22", &says(column, value), |plan| {
            columns(plan).iter_mut().filter(|planned| planned.column == column).for_each(|planned| planned.width = KdeColumnWidth::WidestOfFormat);
        });
    }
    // Every other has one, and may.
    let failures = failures_with(|plan| {
        columns(plan).iter_mut().filter(|planned| [COLUMN_SCAN_SIZE, COLUMN_COLLECTED].contains(&planned.column)).for_each(|planned| planned.width = KdeColumnWidth::WidestOfFormat);
    });
    assert_eq!(failures, Vec::<String>::new());
}

/// 0062 section 2.
#[test]
fn a_column_is_as_wide_as_what_it_holds_asks_for() {
    let width_of = |rules: &KdeIdiomRules, column| {
        let resolution = resolve_kde(&HERBARIUM_APP, rules, &[]);
        (list(&resolution.plan).columns.iter().find(|planned| planned.column == column).expect("it is offered").width, resolution.diagnostics)
    };
    let rules = KdeIdiomRules::STANDARD;
    let as_the_names = KdeColumnWidth::Contents { rows_looked_at: KdeRowsLookedAt::ToolkitsDefault, least_characters: 16 };
    assert_eq!(width_of(&rules, COLUMN_NAME), (as_the_names, vec![]));
    assert_eq!(width_of(&rules, COLUMN_SCAN_SIZE), (KdeColumnWidth::WidestOfFormat, vec![]));
    assert_eq!(width_of(&rules, COLUMN_COLLECTED), (KdeColumnWidth::WidestOfFormat, vec![]));
    assert_eq!(width_of(&rules, COLUMN_KIND), (KdeColumnWidth::Characters(16), vec![]));
    // The name's own width needs no row in the table, and for what lacks one the fault is said.
    let mut without = KdeIdiomRules::STANDARD;
    without.column_widths = Cow::Borrowed(&[]);
    assert_eq!(width_of(&without, COLUMN_NAME).0, as_the_names);
    let (width, diagnostics) = width_of(&without, COLUMN_COLLECTED);
    assert_eq!(width, KdeColumnWidth::Characters(16));
    assert!(diagnostics.iter().any(|diagnostic| matches!(diagnostic, IdiomDiagnostic::Unanswered { .. })), "{diagnostics:?}");
}

/// The toy asks for its kind only on request. An app that does not still has it so, and can say otherwise in the table.
#[test]
fn what_kind_a_row_is_has_no_column_until_somebody_asks() {
    let mut collections = HERBARIUM_APP.collections.to_vec();
    for collection in &mut collections {
        let mut columns = collection.columns.to_vec();
        columns.iter_mut().filter(|column| column.id == COLUMN_KIND).for_each(|column| column.standing = ColumnStanding::ShownByDefault);
        collection.columns = columns.leak();
    }
    let definition = AppDefinition { collections: collections.leak(), ..HERBARIUM_APP };
    let kind = |rules: &KdeIdiomRules| {
        let plan = resolve_kde(&definition, rules, &[]).plan;
        let planned = list(&plan).columns.iter().find(|planned| planned.column == COLUMN_KIND).expect("it is offered").clone();
        (planned.initially_visible, planned.because)
    };
    let (is_there, because) = kind(&KdeIdiomRules::STANDARD);
    assert!(!is_there && matches!(because, Because::Rule { rule: IdiomRuleId("kde.column.kind-on-request"), .. }), "{because:?}");
    let mut rules = KdeIdiomRules::STANDARD;
    rules.columns.to_mut().retain(|row| row.value.is_none());
    assert!(kind(&rules).0);
}

/// 0054 section 2, "The check".
#[test]
fn whatever_can_be_true_of_a_job_is_told_or_not_for_a_reason() {
    fn step(plan: &mut KdePlan, of: JobCircumstance) -> &mut PlanJobLineStep {
        plan.job_line.steps.to_mut().iter_mut().find(|step| step.circumstance == of).unwrap()
    }
    for circumstance in JobCircumstance::ALL {
        let gone = format!("does not say what becomes of `{circumstance:?}`");
        assert_fails("C20", &gone, |plan| plan.job_line.steps.to_mut().retain(|step| step.circumstance != *circumstance));
        assert_fails("C20", &format!("does not say why `{circumstance:?}`"), |plan| step(plan, *circumstance).because = Because::Rule { rule: IdiomRuleId("kde.job.row"), cites: "" });
    }
    assert_fails("C20", "more than one step for `Stalled`", |plan| {
        let twice = *step(plan, JobCircumstance::Stalled);
        plan.job_line.steps.to_mut().push(twice);
    });
    assert_fails("C20", "stands behind what is passed over", |plan| plan.job_line.steps.to_mut().swap(5, 6));
    // Silence is no answer for what has words, nor words for what has none.
    assert_fails("C20", "has words for `CleaningUp`, and the line of a job never tells it", |plan| step(plan, JobCircumstance::CleaningUp).answer = PlanJobLineAnswer::Silent);
    assert_fails("C20", "tells `StandsStill`, and the plan has no words for it", |plan| step(plan, JobCircumstance::StandsStill).answer = PlanJobLineAnswer::Told);
    let without_words = failures_with(|plan| plan.cleaning_up = PlanLabel::platform(" "));
    assert!(without_words.iter().any(|failure| failure.contains("C20: the line of a job tells `CleaningUp`, and one of its texts is empty")), "{without_words:#?}");
}

/// The table of 0054 section 3, for this platform.
#[test]
fn a_list_without_rows_says_why_or_the_plan_says_why_not() {
    let plan = plan();
    let window = plan.windows.iter().find(|window| window.scene == SCENE_BROWSER).unwrap();
    let told = |case| window.text_without_rows(case).unwrap().told().map(|told| render_label(&told.text, HERBARIUM_APP.phrases));
    assert_eq!(told(EmptyListCase::DocumentIsEmpty).as_deref(), Some("Herbarium is empty"));
    assert_eq!(told(EmptyListCase::FolderIsEmpty), None);
    assert_eq!(told(EmptyListCase::NothingFound).as_deref(), Some("No items matching the search"));
    // Nobody waits for rows that never come.
    assert_eq!(told(EmptyListCase::NothingFoundInWhatWasRead), told(EmptyListCase::NothingFound));
    assert_eq!(told(EmptyListCase::NotAllWasRead), None);

    // A window without a list has nothing in place of its rows.
    let facts = plan.windows.iter().find(|window| window.scene == SCENE_PROPERTIES).unwrap();
    assert!(EmptyListCase::ALL.iter().all(|case| facts.text_without_rows(*case).is_none()));

    assert_fails("C20", "by `NotAllWasRead`, and the plan does not say why", |plan| {
        let nobody_knows = PlanTold::NotTold(Because::Authored { reason: "" });
        for part in plan.windows.to_mut()[0].parts.to_mut() {
            if let KdePartRealisation::TreeView(view) = &mut part.realised_as {
                view.empty.not_all_was_read = nobody_knows.clone();
            }
        }
    });
}

/// 0071 section 4. The words are for a screen reader: `␣` and `⟨U+200B⟩` are for the eye.
#[test]
fn what_is_hidden_in_a_name_is_said_by_kind_and_number() {
    let KdeSpelledNamePlan { spoken, one_space, several_spaces, one_character, several_characters, because } = plan().spelled_name;
    let words = [spoken, one_space, several_spaces, one_character, several_characters].map(|label| said(&label));
    assert_eq!(words, ["Spelled out: {parts}", "1 space", "{count} spaces", "character {number}", "{count} times character {number}"]);
    assert!(matches!(because, Because::Rule { rule: IdiomRuleId("kde.collection.spells-out-what-is-hidden"), .. }), "{because:?}");

    assert_fails("C21", "it has no `{parts}`", |plan| plan.spelled_name.spoken = PlanLabel::platform("Something is hidden in it"));
    assert_fails("C21", "it has no `{count}`", |plan| plan.spelled_name.several_spaces = PlanLabel::platform("spaces"));
    assert_fails("C21", "it has no `{number}`", |plan| plan.spelled_name.one_character = PlanLabel::platform("a character"));
    assert_fails("C21", "it has no `{number}`", |plan| plan.spelled_name.several_characters = PlanLabel::platform("{count} characters"));
    assert_fails("KDE", "say nothing", |plan| plan.spelled_name.one_space = PlanLabel::platform(""));
}

/// 0065 section 3, each way once: a name that there is not, one that nobody fills there beside the right one, and none where one has to be.
#[test]
fn a_text_with_other_arguments_than_its_slot_does_not_conform() {
    assert_eq!(
        failures_with(|plan| plan.job_endings.left_behind_title.named = PlanLabel::platform("Unfinished Files from {archive}")),
        ["C21: the title of a box about a job that has ended says “Unfinished Files from {archive}”: `{archive}` is no argument: a person would see the braces; it has no `{worked_on}`, which is the name of what an operation works on, or was to; it may have `{worked_on}`"],
    );
    assert_eq!(
        failures_with(|plan| plan.refusals.line = PlanLabel::platform("“{name}” ({folder}): {message}")),
        ["C21: the line about one thing that was refused says ““{name}” ({folder}): {message}”: nobody fills `{folder}` there; it may have `{name}`, `{message}`"],
    );
    assert_eq!(
        failures_with(|plan| plan.job_endings.line = PlanLabel::platform("{message}")),
        ["C21: the text of a box about a job says “{message}”: it has no `{worked_on}`, which is the name of what an operation works on, or was to"],
    );
}
