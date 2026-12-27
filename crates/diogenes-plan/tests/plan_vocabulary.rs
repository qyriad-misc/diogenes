//! The plan vocabulary, tried on the toy definition: that one `static` per
//! platform can say all of it, and that the same value built at run time is
//! equal to it (0001 D3.2).

mod toy_plans;

use std::borrow::Cow;
use std::fmt::Debug;

use diogenes_ui_model::{ActionId, OperationId, PartId};
use toy_plans::ids::*;
use toy_plans::{built, written};

fn assert_one_value<P: Debug + PartialEq>(written: &P, built: &P) {
    assert_eq!(written, built);
}

#[test]
fn a_plan_written_as_a_static_equals_the_same_plan_built() {
    assert_one_value(&written::GNOME_PLAN, &built::gnome_plan());
    assert_one_value(&written::KDE_PLAN, &built::kde_plan());
    assert_one_value(&written::MACOS_PLAN, &built::macos_plan());
    assert_one_value(&written::WINDOWS_PLAN, &built::windows_plan());

    // The two really are the two forms.
    assert!(matches!(written::KDE_PLAN.windows, Cow::Borrowed(_)));
    assert!(matches!(built::kde_plan().windows, Cow::Owned(_)));
}

// ---- that the hand-written plans leave nothing of the toy out -----------------
//
// Not the conformance check, which reads the definition and belongs to the idiom
// crates (0001 D3.6; ARCHITECTURE.md, G5). This crate may not name a hint and so
// may not see the toy's definition; its closed enums and part ids are enough to
// notice a hole.

/// Every part on every platform, the two scenes' in order.
const PARTS_EVERYWHERE: [PartId; 7] =
    [PART_SPECIMENS, PART_LOCATION, PART_FILTER, PART_DETAILS, PART_NOTHING_OPEN, PART_LOCKED, PART_PROPERTIES];

/// Offered on macOS and GNOME only.
const PARTS_WITH_FLOWER: [PartId; 8] = [
    PART_SPECIMENS,
    PART_LOCATION,
    PART_FILTER,
    PART_DETAILS,
    PART_NOTHING_OPEN,
    PART_LOCKED,
    PART_PRESSED_FLOWER,
    PART_PROPERTIES,
];

/// And what 0020 item 1 has planned for KDE and GNOME so far; GNOME has a region written
/// by hand besides.
const PARTS_ON_KDE: [PartId; 9] = [
    PART_SPECIMENS,
    PART_LOCATION,
    PART_FILTER,
    PART_DETAILS,
    PART_NOTHING_OPEN,
    PART_UNREADABLE,
    PART_IN_DOUBT,
    PART_LOCKED,
    PART_PROPERTIES,
];
const PARTS_ON_GNOME: [PartId; 10] = [
    PART_SPECIMENS,
    PART_LOCATION,
    PART_FILTER,
    PART_DETAILS,
    PART_NOTHING_OPEN,
    PART_UNREADABLE,
    PART_IN_DOUBT,
    PART_LOCKED,
    PART_PRESSED_FLOWER,
    PART_PROPERTIES,
];

const ASKING: [HerbariumAction; 4] =
    [HerbariumAction::Open, HerbariumAction::AddSpecimens, HerbariumAction::ExportTo, HerbariumAction::Unlock];
const AS_JOBS: [HerbariumOperation; 4] =
    [HerbariumOperation::Open, HerbariumOperation::AddSpecimens, HerbariumOperation::Export, HerbariumOperation::Discard];
const SCRIPTED: [HerbariumOperation; 5] = [
    HerbariumOperation::Open,
    HerbariumOperation::AddSpecimens,
    HerbariumOperation::Export,
    HerbariumOperation::Discard,
    HerbariumOperation::Unlock,
];

fn every_action() -> Vec<ActionId> {
    HerbariumAction::ALL.iter().map(|action| action.id()).collect()
}

fn ids_of(actions: &[HerbariumAction]) -> Vec<ActionId> {
    actions.iter().map(|action| action.id()).collect()
}

fn operations(operations: &[HerbariumOperation]) -> Vec<OperationId> {
    operations.iter().map(|operation| operation.id()).collect()
}

/// `collect!(plan.actions, action)`: that field of every item.
macro_rules! collect {
    ($items:expr, $($field:tt)+) => { $items.iter().map(|item| item.$($field)+).collect::<Vec<_>>() };
}

#[test]
fn the_gnome_plan_covers_the_toy() {
    let plan = &written::GNOME_PLAN;
    assert_eq!(collect!(plan.actions, name.id), every_action());
    assert_eq!(plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| part.part).collect::<Vec<_>>(), PARTS_ON_GNOME);
    assert_eq!(collect!(plan.gathering, action), ids_of(&ASKING));
    assert_eq!(collect!(plan.consequences, action), [HerbariumAction::Discard.id()]);
    assert_eq!(collect!(plan.questions, question), [HerbariumQuestion::UnknownSpecies.id()]);
    assert_eq!(collect!(plan.jobs, operation), operations(&AS_JOBS));
    assert_eq!(collect!(plan.automation.methods, operation), operations(&SCRIPTED));
}

#[test]
fn the_kde_plan_covers_the_toy() {
    let plan = &written::KDE_PLAN;
    assert_eq!(collect!(plan.actions, action), every_action());
    assert_eq!(plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| part.part).collect::<Vec<_>>(), PARTS_ON_KDE);
    assert_eq!(collect!(plan.gathering, action), ids_of(&ASKING));
    assert_eq!(collect!(plan.consequences, action), [HerbariumAction::Discard.id()]);
    assert_eq!(collect!(plan.questions, question), [HerbariumQuestion::UnknownSpecies.id()]);
    assert_eq!(collect!(plan.jobs, operation), operations(&AS_JOBS));
    assert_eq!(collect!(plan.automation.methods, operation), operations(&SCRIPTED));
}

#[test]
fn the_macos_plan_covers_the_toy() {
    let plan = &written::MACOS_PLAN;
    assert_eq!(collect!(plan.actions, action), every_action());
    assert_eq!(plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| part.part).collect::<Vec<_>>(), PARTS_WITH_FLOWER);
    assert_eq!(collect!(plan.gathering, action), ids_of(&ASKING));
    assert_eq!(collect!(plan.consequences, action), [HerbariumAction::Discard.id()]);
    assert_eq!(collect!(plan.questions, question), [HerbariumQuestion::UnknownSpecies.id()]);
    assert_eq!(collect!(plan.jobs, operation), operations(&AS_JOBS));
    assert_eq!(collect!(plan.automation.dictionary.commands, operation), operations(&SCRIPTED));
}

/// 0006 and the HIG want every command in the menu bar; a complete one is what
/// the roadmap asks of this vocabulary.
#[test]
fn the_macos_menu_bar_can_hold_every_action() {
    use diogenes_plan::macos::{MacosMenuItem, MacosMenuPlan};

    fn actions_in(menu: &MacosMenuPlan, found: &mut Vec<ActionId>) {
        for item in menu.items.iter() {
            match &item.item {
                MacosMenuItem::Action(action) => found.push(*action),
                MacosMenuItem::Submenu(submenu) => actions_in(submenu, found),
                MacosMenuItem::Catalog(_) | MacosMenuItem::Separator => {}
            }
        }
    }

    let mut found = Vec::new();
    for menu in written::MACOS_PLAN.menu_bar.menus.iter() {
        actions_in(menu, &mut found);
    }
    found.sort();
    let mut every = every_action();
    every.sort();
    assert_eq!(found, every);
}

#[test]
fn the_windows_plan_covers_the_toy() {
    let plan = &written::WINDOWS_PLAN;
    assert_eq!(collect!(plan.actions, placed.action), every_action());
    assert_eq!(plan.scenes.iter().flat_map(|scene| scene.parts.iter()).map(|part| part.part).collect::<Vec<_>>(), PARTS_EVERYWHERE);
    assert_eq!(collect!(plan.gathering, action), ids_of(&ASKING));
    assert_eq!(collect!(plan.consequences, action), [HerbariumAction::Discard.id()]);
    assert_eq!(collect!(plan.questions, question), [HerbariumQuestion::UnknownSpecies.id()]);
    assert_eq!(collect!(plan.jobs, operation), operations(&AS_JOBS));
    assert_eq!(collect!(plan.automation.methods, operation), operations(&SCRIPTED));
}

/// 0005 D5.5: every action offered on Windows is in the classic menu bar.
#[test]
fn the_classic_menu_bar_can_hold_every_action() {
    use diogenes_plan::windows::WindowsClassicMenuItem;

    let menus = written::WINDOWS_PLAN.scenes.iter().flat_map(|scene| scene.frame.classic_menu_bar.iter());
    let mut found: Vec<ActionId> = menus
        .flat_map(|menu| menu.items.iter())
        .filter_map(|item| match item {
            WindowsClassicMenuItem::Action { action, .. } => Some(*action),
            WindowsClassicMenuItem::Catalog { .. } | WindowsClassicMenuItem::Separator => None,
        })
        .collect();
    found.sort();
    let mut every = every_action();
    every.sort();
    assert_eq!(found, every);
}

/// What `org.kde.KMainWindow.actions` will be compared with (roadmap M1.N): no
/// two actions of one collection may share a name.
#[test]
fn every_kde_action_has_a_name_of_its_own() {
    let plan = &written::KDE_PLAN;
    let mut names: Vec<&str> =
        plan.actions.iter().map(|action| &*action.name.0).chain(plan.catalog_actions.iter().map(|action| &*action.name.0)).collect();
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count);
}

/// What `org.gtk.Actions` will be compared with (0010 "Consequences").
#[test]
fn a_gnome_action_has_a_detailed_name() {
    let detailed: Vec<String> = written::GNOME_PLAN.actions.iter().take(3).map(|action| action.name.detailed()).collect();
    assert_eq!(detailed, ["app.open", "app.open-recent", "win.close"]);
    let catalog: Vec<String> = written::GNOME_PLAN.catalog_actions.iter().map(|action| action.detailed_name()).collect();
    assert_eq!(catalog, ["app.shortcuts", "win.copy"]);
}
