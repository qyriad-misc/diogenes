//! The archiver's definition with nothing held back, on all four platforms.
//!
//! Some of what it declares is not offered on GNOME and KDE while their realisers lack it, or a command on
//! the screen would do nothing (`archiver_definition`, `content.rs`). So the plans in `plans/` do not show what those
//! platforms' rules make of it. This does: each plan has a node for all of it, and is sound.
//!
//! To read what comes out, for whoever writes the rules or the realiser:
//!
//! ```sh
//! cargo test -p xtask --test nothing_held_back -- --nocapture
//! ```

use std::fmt::Debug;

use archiver_definition::ids::{PART_DETAILS, PART_FILTER, PART_IN_DOUBT, PART_LOCATION, PART_NOT_ALL_CAN_BE_EXTRACTED, PART_PROPERTIES, PART_UNREADABLE, SCENE_PROPERTIES};
use archiver_definition::{ARCHIVER, ArchiverAction};
use archiver_idiom::{GNOME_OVERRIDES, KDE_OVERRIDES, MACOS_OVERRIDES, WINDOWS_OVERRIDES};
use diogenes_idiom_gnome::{GnomeIdiomRules, gnome_conformance, resolve_gnome};
use diogenes_idiom_kde::{KdeIdiomRules, kde_conformance, resolve_kde};
use diogenes_idiom_macos::{MacosIdiomRules, macos_conformance, resolve_macos};
use diogenes_idiom_windows::{WindowsIdiomRules, resolve_windows, windows_conformance};
use diogenes_ui_model::{ActionDeclaration, AppDefinition, CollectionDeclaration, ColumnDeclaration, FilterPart, DetailPart, NoticePart, PartId, PlatformSet, SceneDeclaration};

/// What has waited for a realiser. Nothing does now; whoever holds something back again puts it here. What waits for a *node* is not among it: there is none to be had.
const HELD_BACK: [ArchiverAction; 2] = [ArchiverAction::Properties, ArchiverAction::Preferences];

/// `ARCHIVER`, with all that is held back for want of a realiser offered everywhere.
fn whole() -> &'static AppDefinition {
    const EVERYWHERE: PlatformSet = PlatformSet::ALL;
    let actions = ARCHIVER.actions.iter().map(|action| match HELD_BACK.iter().any(|held| held.id() == action.id) {
        true => ActionDeclaration { offered_on: EVERYWHERE, ..*action },
        false => *action,
    });
    let columns = |columns: &[ColumnDeclaration]| columns.iter().map(|column| ColumnDeclaration { offered_on: EVERYWHERE, ..*column }).collect::<Vec<_>>().leak();
    let collections = ARCHIVER.collections.iter().map(|collection| CollectionDeclaration { columns: columns(collection.columns), ..*collection });
    let scenes = ARCHIVER.scenes.iter().map(|scene| {
        let mut scene = *scene;
        match &mut scene {
            SceneDeclaration::Browser(browser) => {
                browser.filter = browser.filter.map(|filter| FilterPart { offered_on: EVERYWHERE, ..filter });
                browser.detail = browser.detail.map(|detail| DetailPart { offered_on: EVERYWHERE, ..detail });
                browser.notices = browser.notices.iter().map(|notice| NoticePart { offered_on: EVERYWHERE, ..*notice }).collect::<Vec<_>>().leak();
            }
            SceneDeclaration::FactSheet(sheet) => sheet.offered_on = EVERYWHERE,
        }
        scene
    });
    Box::leak(Box::new(AppDefinition {
        actions: actions.collect::<Vec<_>>().leak(),
        collections: collections.collect::<Vec<_>>().leak(),
        scenes: scenes.collect::<Vec<_>>().leak(),
        ..ARCHIVER
    }))
}

/// The parts that M1 and M2 did not have, each with what the plan makes of it.
fn assert_has_all(platform: &str, parts: &[(PartId, String)], diagnostics: &[impl Debug], failures: &[impl Debug]) {
    println!("\n{platform}");
    for (part, realised_as) in parts {
        println!("  {}: {realised_as}", part.0);
    }
    for part in [PART_LOCATION, PART_FILTER, PART_DETAILS, PART_UNREADABLE, PART_IN_DOUBT, PART_NOT_ALL_CAN_BE_EXTRACTED, PART_PROPERTIES] {
        assert_eq!(parts.iter().filter(|(planned, _)| *planned == part).count(), 1, "{platform} and the part `{}`", part.0);
    }
    assert!(diagnostics.is_empty(), "{platform}: {diagnostics:#?}");
    assert!(failures.is_empty(), "{platform}: {failures:#?}");
}

#[test]
fn it_is_well_formed() {
    assert_eq!(whole().problems().map(|problem| problem.to_string()).collect::<Vec<_>>(), Vec::<String>::new());
}

#[test]
fn every_platform_has_a_place_for_all_of_it() {
    let definition = whole();

    let gnome = resolve_gnome(definition, &GnomeIdiomRules::STANDARD, GNOME_OVERRIDES);
    let parts: Vec<_> = gnome.plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| (part.part, format!("{:?}", part.realised_as))).collect();
    assert_has_all("GNOME", &parts, &gnome.diagnostics, &gnome_conformance(&gnome.plan, definition));

    let kde = resolve_kde(definition, &KdeIdiomRules::STANDARD, KDE_OVERRIDES);
    let parts: Vec<_> = kde.plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| (part.part, format!("{:?}", part.realised_as))).collect();
    assert_has_all("KDE Plasma", &parts, &kde.diagnostics, &kde_conformance(&kde.plan, definition));

    let macos = resolve_macos(definition, &MacosIdiomRules::STANDARD, MACOS_OVERRIDES);
    let parts: Vec<_> = macos.plan.windows.iter().flat_map(|window| window.parts.iter()).map(|part| (part.part, format!("{:?}", part.realised_as))).collect();
    assert_has_all("macOS", &parts, &macos.diagnostics, &macos_conformance(&macos.plan, definition));

    let windows = resolve_windows(definition, &WindowsIdiomRules::STANDARD, WINDOWS_OVERRIDES);
    let parts: Vec<_> = windows.plan.scenes.iter().flat_map(|scene| scene.parts.iter()).map(|part| (part.part, format!("{:?}", part.realised_as))).collect();
    assert_has_all("Windows", &parts, &windows.diagnostics, &windows_conformance(&windows.plan, definition));

    // Properties is a window of its own on each.
    assert!(gnome.plan.windows.iter().any(|window| window.scene == SCENE_PROPERTIES) && kde.plan.windows.iter().any(|window| window.scene == SCENE_PROPERTIES));
}

/// What GNOME's plan says of the settings: each that is on a page has a row
/// (0047 item 10), and what they are until somebody sets them is in the plan whether or not they have a page.
#[test]
fn gnome_has_a_row_for_every_setting() {
    use archiver_definition::ids::{GROUP_FOLDERS_FIRST, ORDER_OF_NAMES, WHEN_A_FILE_MANAGER_OPENS};

    let plan = resolve_gnome(whole(), &GnomeIdiomRules::STANDARD, GNOME_OVERRIDES).plan;
    let settings = plan.settings.expect("an action presents them");
    println!("\n{settings:#?}");
    let rows: Vec<_> = settings.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter()).map(|row| row.setting).collect();
    assert_eq!(rows, [GROUP_FOLDERS_FIRST.id(), ORDER_OF_NAMES.id(), WHEN_A_FILE_MANAGER_OPENS.id()]);

    let shipped = resolve_gnome(&ARCHIVER, &GnomeIdiomRules::STANDARD, GNOME_OVERRIDES).plan;
    assert_eq!(shipped.setting_defaults, plan.setting_defaults);
}

/// The same of KDE, with what each row is there (0045 section 5). That there are three choices at the most in each keeps them all in sight.
#[test]
fn kde_has_a_control_for_every_setting() {
    use archiver_definition::ids::{GROUP_FOLDERS_FIRST, ORDER_OF_NAMES, WHEN_A_FILE_MANAGER_OPENS};
    use diogenes_plan::kde::KdeSettingControl;

    let plan = resolve_kde(whole(), &KdeIdiomRules::STANDARD, KDE_OVERRIDES).plan;
    let settings = plan.settings.expect("an action presents them");
    println!("\n{settings:#?}\n{:#?}", plan.catalog_actions);
    let rows: Vec<_> = settings.pages.iter().flat_map(|page| page.groups.iter()).flat_map(|group| group.rows.iter()).collect();
    assert_eq!(rows.iter().map(|row| row.setting).collect::<Vec<_>>(), [GROUP_FOLDERS_FIRST.id(), ORDER_OF_NAMES.id(), WHEN_A_FILE_MANAGER_OPENS.id()]);
    assert_eq!(rows[0].control, KdeSettingControl::CheckBox);
    assert!(rows[1..].iter().all(|row| matches!(row.control, KdeSettingControl::RadioButtons { .. })), "{rows:?}");

    let shipped = resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD, KDE_OVERRIDES).plan;
    assert_eq!(shipped.setting_defaults, plan.setting_defaults);
}

/// 0019 D17: the setting stands for a habit, and each platform's own rule says what that is. No app's override has a hand in it.
#[test]
fn folders_stand_first_until_somebody_sets_it_but_on_macos() {
    use archiver_definition::ids::GROUP_FOLDERS_FIRST;
    use diogenes_plan::{Because, SettingDefaultPlan};
    use diogenes_ui_model::ParamConstant;

    let gnome = resolve_gnome(&ARCHIVER, &GnomeIdiomRules::STANDARD, GNOME_OVERRIDES).plan.setting_defaults;
    let kde = resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD, KDE_OVERRIDES).plan.setting_defaults;
    let macos = resolve_macos(&ARCHIVER, &MacosIdiomRules::STANDARD, MACOS_OVERRIDES).plan.setting_defaults;
    let windows = resolve_windows(&ARCHIVER, &WindowsIdiomRules::STANDARD, WINDOWS_OVERRIDES).plan.setting_defaults;
    for (wanted_rule, defaults, starts_on) in [
        ("gnome.setting.folders-before-files", &gnome, true),
        ("kde.setting.folders-before-files", &kde, true),
        ("macos.setting.folders-before-files", &macos, false),
        ("windows.setting.folders-before-files", &windows, true),
    ] {
        let default: &SettingDefaultPlan = defaults.iter().find(|default| default.setting == GROUP_FOLDERS_FIRST.id()).expect("it is offered everywhere");
        assert_eq!(default.value, ParamConstant::Flag(starts_on), "{wanted_rule}");
        let Because::Rule { rule, cites } = &default.because else { panic!("{wanted_rule}: {}", default.because) };
        assert!(rule.0 == wanted_rule && cites.contains("0019-owner-directions-2026-12-25.md D17"), "{}", default.because);
    }
}
