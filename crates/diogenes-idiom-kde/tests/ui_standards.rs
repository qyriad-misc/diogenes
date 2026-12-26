//! Our table of what `ui_standards.rc` places, against the file.
//!
//! The file is KDE's, and compiled into KXmlGui, so there is no copy here and none
//! to be found on a system. To compare, after a new KDE Frameworks:
//!
//! ```sh
//! curl -O https://invent.kde.org/frameworks/kxmlgui/-/raw/v6.33.0/src/ui_standards.rc
//! DIOGENES_UI_STANDARDS_RC=$PWD/ui_standards.rc cargo test -p diogenes-idiom-kde --test ui_standards -- --ignored
//! ```

use diogenes_idiom_kde::KdeIdiomRules;
use diogenes_idiom_kde::rules::{KdeStandardContainer, KdeStandardEntry};
use diogenes_plan::kde::KdeMergePoint;

/// The tables say of themselves which menus they leave out.
const GAMES: [&str; 2] = ["game", "move"];

/// One line for each thing in the containers, in order.
fn told(containers: &[KdeStandardContainer]) -> Vec<String> {
    let entry = |entry: &KdeStandardEntry| match entry {
        KdeStandardEntry::Action(name) => format!("  {name}"),
        KdeStandardEntry::Separator => "  ----".to_owned(),
        KdeStandardEntry::OwnEntries => "  (ours)".to_owned(),
        KdeStandardEntry::OwnEntriesAt(KdeMergePoint::New) => "  (ours at new_merge)".to_owned(),
    };
    containers.iter().flat_map(|container| std::iter::once(format!("{}: {}", container.name, container.title)).chain(container.entries.iter().map(entry))).collect()
}

/// The same out of the file, which has one element to a line, but for a menu's
/// `<text>`.
fn read(file: &str) -> (Vec<String>, Option<String>) {
    let attribute = |line: &str| line.split_once("name=\"").and_then(|(_, rest)| rest.split_once('"')).map(|(name, _)| name.to_owned());
    let (mut told, mut inside, mut own_menus_before) = (Vec::new(), None::<String>, None);
    let mut awaits_the_next_menu = false;
    for line in file.lines().map(str::trim) {
        if line.starts_with("<Menu ") || line.starts_with("<ToolBar ") {
            let name = attribute(line).expect("a container has a name");
            if awaits_the_next_menu {
                own_menus_before = Some(name.clone());
                awaits_the_next_menu = false;
            }
            let title = line.split_once("<text").and_then(|(_, rest)| rest.split_once('>')).and_then(|(_, rest)| rest.split_once("</text>"));
            if !GAMES.contains(&&*name) {
                told.push(format!("{name}: {}", title.expect("it has a title").0.replace("&amp;", "")));
            }
            inside = Some(name);
        } else if line.starts_with("</Menu>") || line.starts_with("</ToolBar>") {
            inside = None;
        } else if line == "<MergeLocal/>" && inside.is_none() {
            awaits_the_next_menu = true;
        } else if inside.as_ref().is_some_and(|name| !GAMES.contains(&&**name)) {
            match line {
                "<Separator/>" => told.push("  ----".to_owned()),
                "<MergeLocal/>" => told.push("  (ours)".to_owned()),
                r#"<MergeLocal name="new_merge"/>"# => told.push("  (ours at new_merge)".to_owned()),
                _ if line.starts_with("<Action ") => told.push(format!("  {}", attribute(line).expect("an action has a name"))),
                _ => {}
            }
        }
    }
    (told, own_menus_before)
}

#[test]
#[ignore = "needs KDE's file: see the top of this file"]
fn the_table_says_what_the_file_does() {
    let path = std::env::var("DIOGENES_UI_STANDARDS_RC").expect("DIOGENES_UI_STANDARDS_RC names KDE's ui_standards.rc");
    let file = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {path}: {error}"));
    let standards = KdeIdiomRules::STANDARD.standards;

    let (in_the_file, own_menus_before) = read(&file);
    let in_the_table = [told(&standards.menus), told(&[standards.tool_bar])].concat();
    assert_eq!(in_the_table, in_the_file);
    assert_eq!(own_menus_before.as_deref(), Some(standards.own_menus_before));
}
