//! The toy definition: that one `static` can hold every kind of declaration,
//! and that what is derived from it is derived as ruled.
//!
//! That it is well-formed is checked where it is declared, by the compiler.

mod toy;

use diogenes_ui_model::*;
use toy::HERBARIUM_APP;
use toy::ids::*;

fn action(action: HerbariumAction) -> &'static ActionDeclaration {
    HERBARIUM_APP.actions.iter().find(|declared| declared.id == action.id()).expect("every member of the enum is declared")
}

#[test]
fn a_well_formed_definition_has_no_problems() {
    let problems: Vec<String> = HERBARIUM_APP.problems().map(|problem| problem.to_string()).collect();
    assert_eq!(problems, Vec::<String>::new());
}

/// Moves the definition to another thread, as a `static` must allow, and
/// prints it, as every type must.
#[test]
fn a_definition_is_shareable_data_with_a_debug_form() {
    let printed = std::thread::spawn(|| format!("{HERBARIUM_APP:?}")).join().unwrap();

    assert!(printed.contains(r#"Observable<bool>("details-shown")"#), "a handle shows its type and id");
    assert!(printed.contains(r#"FourCharCode(b"HeSp")"#), "a code shows its characters");
    assert!(printed.contains("offered_on: {Macos, Gnome}"), "a platform set shows its members");
}

/// 0002 D3.1: "Extract Here" and "Extract To…" are two actions over one
/// operation, and only the one that binds a parameter `Ask` asks.
#[test]
fn asking_is_derived_from_the_bindings() {
    // In a `const`, where an app may want to state it.
    const { assert!(HerbariumAction::ExportTo.declaration().asks()) };
    assert!(!action(HerbariumAction::ExportHere).asks());

    // Destructive, so some platform may ask about the consequence. That is in
    // its plan and is not this question (0002 D3.2).
    assert!(!action(HerbariumAction::Discard).asks());
    assert!(!action(HerbariumAction::Properties).asks());
}

#[test]
fn a_parameter_is_found_by_the_action_that_asks_for_it() {
    let label = |action: HerbariumAction, param| HERBARIUM_APP.param_of(action.id(), param).map(|param| param.label);
    assert_eq!(label(HerbariumAction::Unlock, PARAM_PASSWORD), Some(PhraseKey("password")));
    assert_eq!(label(HerbariumAction::Unlock, PARAM_DESTINATION), None, "it is another operation's");
    assert_eq!(label(HerbariumAction::Quit, PARAM_PASSWORD), None);
}

#[test]
fn the_tables_follow_the_closed_enums() {
    let declared: Vec<ActionId> = HERBARIUM_APP.actions.iter().map(|action| action.id).collect();
    let closed: Vec<ActionId> = HerbariumAction::ALL.iter().map(|action| action.id()).collect();
    assert_eq!(declared, closed);

    for operation in HerbariumOperation::ALL {
        assert_eq!(HerbariumOperation::from_id(operation.id()), Some(*operation));
    }
    assert_eq!(HerbariumOperation::from_id(OperationId("water")), None);
}

#[test]
fn a_scene_says_which_it_is_whatever_its_shape() {
    let scenes: Vec<SceneId> = HERBARIUM_APP.scenes.iter().map(SceneDeclaration::id).collect();
    assert_eq!(scenes, [SCENE_BROWSER, SCENE_PROPERTIES]);
    assert!(HERBARIUM_APP.scenes.iter().all(|scene| scene.offered_on() == PlatformSet::ALL));
}

#[test]
fn a_platform_set_holds_what_it_was_given() {
    let linux = PlatformSet::of(&[Platform::Gnome, Platform::Kde]);
    assert!(linux.contains(Platform::Kde) && !linux.contains(Platform::Windows));
    assert_eq!(linux.iter().collect::<Vec<_>>(), [Platform::Kde, Platform::Gnome]);
    assert_eq!(PlatformSet::ALL.without(Platform::Macos).without(Platform::Windows), linux);

    let not_gnome = PlatformSet::ALL.without(Platform::Gnome);
    assert_eq!(linux.intersection(not_gnome), PlatformSet::of(&[Platform::Kde]));
    assert_eq!(linux.difference(not_gnome), PlatformSet::of(&[Platform::Gnome]));
    assert!(linux.difference(PlatformSet::ALL).is_empty());
}

/// The override subjects of 0002 "Consequences", 0001 (a), all eight.
#[test]
fn any_declared_thing_can_be_named() {
    let subjects = [
        DeclaredRef::Action(HerbariumAction::Open.id()),
        DeclaredRef::Operation(HerbariumOperation::Open.id()),
        DeclaredRef::Param { operation: HerbariumOperation::Export.id(), param: PARAM_DESTINATION },
        DeclaredRef::Group(GROUP_SPECIMEN),
        DeclaredRef::Scene(SCENE_BROWSER),
        DeclaredRef::Part(PART_FILTER),
        DeclaredRef::Question(HerbariumQuestion::UnknownSpecies.id()),
        DeclaredRef::Setting(SETTING_RESOLUTION.id()),
    ];
    for (index, subject) in subjects.iter().enumerate() {
        assert_eq!(subjects.iter().position(|other| other == subject), Some(index), "{subject:?} equals another subject");
    }
    assert_eq!(
        format!("{:?}", subjects[2]),
        r#"Param { operation: OperationId("export"), param: ParamId("destination") }"#,
    );
}

/// The store asks before a destructive operation and may not name the hint
/// that says so (0017 item 3).
#[test]
fn what_is_destructive_can_be_asked_without_naming_a_hint() {
    let destructive: Vec<_> = HERBARIUM_APP.operations.iter().filter(|operation| operation.is_destructive()).map(|operation| operation.id.0).collect();
    assert_eq!(destructive, ["discard"]);
    assert!(diogenes_ui_model::OperationDeclaration::new(diogenes_ui_model::OperationId("new")).is_destructive(), "until somebody says otherwise");
}
