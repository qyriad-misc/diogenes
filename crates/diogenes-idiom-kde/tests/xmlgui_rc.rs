//! The KXMLGUI file. What a real window makes of it was looked at by hand
//! (`docs/research/kde-idiom-rules.md`, "Tried").

#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use diogenes_idiom_kde::rules::KdeStandardEntry;
use diogenes_idiom_kde::{KdeIdiomRules, KdeOverride, KdeOverrideChange, KdeSurface, emit_kde_xmlgui_rc, resolve_kde};
use diogenes_plan::kde::{KdePlan, KdeWindowFrame};
use diogenes_plan::{Because, IdiomRuleId, PlanDigest, PlanLabel};
use diogenes_ui_model::DeclaredRef;
use toy::HERBARIUM_APP;
use toy::ids::*;

fn plan(overrides: &[KdeOverride]) -> KdePlan {
    let resolution = resolve_kde(&HERBARIUM_APP, &KdeIdiomRules::STANDARD, overrides);
    assert_eq!(resolution.diagnostics, []);
    resolution.plan
}

fn emitted(plan: &KdePlan, version: u32) -> String {
    emit_kde_xmlgui_rc(plan, &HERBARIUM_APP, version).text
}

/// The file line by line, without its indentation.
fn lines(file: &str) -> Vec<&str> {
    file.lines().map(str::trim).collect()
}

/// What is between the lines `from` and `to`.
fn within<'a>(file: &'a str, from: &str, to: &str) -> Vec<&'a str> {
    let lines = lines(file);
    let start = lines.iter().position(|line| *line == from).unwrap_or_else(|| panic!("{from} is not in {file}"));
    let length = lines[start..].iter().position(|line| *line == to).unwrap_or_else(|| panic!("{to} is not in {file}"));
    lines[start + 1..start + length].to_vec()
}

#[test]
fn it_says_what_is_ours() {
    let file = emitted(&plan(&[]), 1);
    assert_eq!(
        within(&file, r#"<Menu name="herbarium">"#, "</Menu>"),
        ["<text>Herbarium</text>", r#"<Action name="add-specimens"/>"#, r#"<Action name="unlock"/>"#, r#"<Action name="properties"/>"#],
    );
    assert_eq!(
        within(&file, r#"<ToolBar name="mainToolBar">"#, "</ToolBar>"),
        [
            r#"<Action name="file_open_recent"/>"#,
            r#"<Action name="add-specimens"/>"#,
            "<Separator/>",
            r#"<Action name="view-specimen"/>"#,
            r#"<Action name="export-to"/>"#,
            "<Spacer/>",
            r#"<Action name="hamburger_menu"/>"#,
        ],
    );
    assert!(within(&file, r#"<ActionProperties scheme="Default">"#, "</ActionProperties>").contains(&r#"<Action name="export-to" priority="0"/>"#));
    assert!(lines(&file).contains(&r#"<Menu name="context_menu">"#));
}

/// 0004 "Consequences": or it would be there twice.
#[test]
fn it_places_nothing_that_ui_standards_rc_places() {
    let file = emitted(&plan(&[]), 1);
    let standards = KdeIdiomRules::STANDARD.standards;
    let placed_in = |entries: &[KdeStandardEntry]| {
        entries
            .iter()
            .filter_map(|entry| match entry {
                KdeStandardEntry::Action(name) => Some(format!(r#"<Action name="{name}"/>"#)),
                KdeStandardEntry::Separator | KdeStandardEntry::OwnEntries | KdeStandardEntry::OwnEntriesAt(_) => None,
            })
            .collect::<Vec<_>>()
    };

    let in_our_menus = within(&file, "<MenuBar>", "</MenuBar>");
    for menu in standards.menus.iter() {
        assert!(!placed_in(menu.entries).iter().any(|action| in_our_menus.contains(&&**action)), "something of KDE's menu {}", menu.name);
    }
    let on_our_tool_bar = within(&file, r#"<ToolBar name="mainToolBar">"#, "</ToolBar>");
    assert!(!placed_in(standards.tool_bar.entries).iter().any(|action| on_our_tool_bar.contains(&&**action)));

    // They are in the plan all the same, so there was something to leave out.
    let KdeWindowFrame::XmlGuiWindow(gui) = &plan(&[]).windows[0].frame else { panic!("the first window has menus") };
    assert!(format!("{:?}", gui.menu_bar).contains("file_quit") && !file.contains("file_quit"));
}

/// 0001 D6.4 as 0018 item 3 has it done: a file is stale if emitting it again *with
/// its own version* gives another text, and is then emitted with the next one.
#[test]
fn a_new_version_is_needed_when_the_body_changes_and_only_then() {
    let checked_in = emitted(&plan(&[]), 7);
    assert!(lines(&checked_in).contains(&r#"<gui name="herbarium" version="7">"#));
    assert_eq!(emitted(&plan(&[]), 7), checked_in, "nothing changed, so nothing is written");

    // A corrected citation is not in the file, and must not cost a version: users'
    // toolbars are merged anew for each.
    let mut better_cited = plan(&[]);
    better_cited.windows.to_mut()[0].because = Because::Authored { reason: "somebody found the source" };
    assert_eq!(emitted(&better_cited, 7), checked_in);

    let relabelled = plan(&[KdeOverride {
        subject: DeclaredRef::Group(GROUP_HERBARIUM),
        supersedes: IdiomRuleId("kde.menu.group-with-noun-is-top-level"),
        change: KdeOverrideChange::TopLevelMenu { name: "herbarium", title: PlanLabel::platform("Plants & Papers") },
        reason: "a test",
        cites: "a test",
    }]);
    let now = emitted(&relabelled, 7);
    assert_ne!(now, checked_in, "it is stale");
    assert!(lines(&now).contains(&"<text>Plants &amp;&amp; Papers</text>"), "a literal & is doubled for Qt, and escaped for XML");
    assert!(lines(&emitted(&relabelled, 8)).contains(&r#"<gui name="herbarium" version="8">"#));
}

#[test]
fn it_carries_its_digest() {
    let file = emit_kde_xmlgui_rc(&plan(&[]), &HERBARIUM_APP, 1);
    assert_eq!(PlanDigest::found_in_xml(&file.text), Some(file.digest.clone()));
    // Of the whole text, its version included.
    assert_ne!(emit_kde_xmlgui_rc(&plan(&[]), &HERBARIUM_APP, 2).digest, file.digest);
}

/// The file cannot drift from the menus the plan shows a reviewer.
#[test]
fn an_override_reaches_the_file() {
    let moved = plan(&[KdeOverride {
        subject: DeclaredRef::Action(HerbariumAction::ShowDetails.id()),
        supersedes: IdiomRuleId("kde.menu.by-subject"),
        change: KdeOverrideChange::Place { on: KdeSurface::Menu("settings"), before: None },
        reason: "a test",
        cites: "a test",
    }]);
    let file = emitted(&moved, 1);
    assert_eq!(within(&file, r#"<Menu name="settings">"#, "</Menu>"), [r#"<Action name="show-details"/>"#]);
    assert!(!within(&file, r#"<Menu name="view">"#, "</Menu>").contains(&r#"<Action name="show-details"/>"#));
}

/// Beside what KDE's file calls `new_merge`, or it would be below Open.
#[test]
fn new_window_goes_where_kdes_file_has_what_is_new() {
    let file = emitted(&plan(&[]), 1);
    assert_eq!(within(&file, r#"<Menu name="file">"#, "</Menu>"), [r#"<Action name="new_window" append="new_merge"/>"#]);
}
