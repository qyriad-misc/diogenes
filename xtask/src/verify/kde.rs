//! The running KDE app against `plans/kde/plan.rs`.
//!
//! What each comparison can and cannot see is in
//! `docs/research/plan-against-accessibility.md`.

use std::collections::BTreeMap;

use archiver_definition::ARCHIVER;
use archiver_idiom::KDE_OVERRIDES;
use diogenes_idiom_kde::{KdeIdiomRules, resolve_kde};
use diogenes_plan::kde::{
    KdeActionMaker, KdeActionName, KdeCatalogActionMaker, KdeMenuItem, KdeMenuPlan, KdePartRealisation, KdePlan, KdePlanCondition, KdeToolBarItem, KdeToolBarPlan, KdeWelcomePagePlan,
    KdeWindowFrame, KdeWindowPlan, KdeXmlGuiPlan,
};
use diogenes_plan::{PlanLabel, render_label, render_message};

use super::accessibility::AccessibleNode;
use super::report::{ComparisonOutcome, PlannedItem, VerifyReport, differences_as_sets, differences_in_order, quoted_list};
use super::session::{AppSession, DBUS_DUMP};
use super::{DesktopChecks, Scenario, bus_strings, compare_row_names, dumped_tree};

/// What stands for a line in a menu where names are listed.
const LINE: &str = "(line)";

/// What `ui_standards.rc` calls the menus that the plan leaves to it. No interface of the
/// running app tells a menu's title by its name, so it is repeated here from
/// <https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/ui_standards.rc>.
const STANDARD_MENU_TITLES: &[(&str, &str)] =
    &[("file", "File"), ("edit", "Edit"), ("view", "View"), ("go", "Go"), ("bookmarks", "Bookmarks"), ("tools", "Tools"), ("settings", "Settings"), ("help", "Help")];

/// `KToggleToolBarAction`. `KXmlGuiWindow` puts it into the Settings menu for a window that
/// has a toolbar, by itself and in no collection, so no plan can name it
/// (`docs/research/kde-idiom-rules.md`, "Tried").
const SHOW_TOOLBAR: &str = "Show Toolbar";

#[derive(Debug)]
pub struct KdeChecks {
    plan: KdePlan,
}

/// Where the window is on the session bus. The name carries what `KDBusService` makes of
/// the app's id, and the path the component's; both are read from the bus.
#[derive(Debug, Clone, PartialEq, Eq)]
struct KdeWindowOnTheBus {
    bus_name: String,
    path: String,
}

/// The words KDE and the app give each action, without the mark of the access key. By the
/// action's name in the collection. `Err` is why one action's could not be had, which is
/// told where they are wanted: one missing action is no reason to compare nothing else.
type ActionWords = BTreeMap<String, Result<KdeActionWords, String>>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct KdeActionWords {
    /// `QAction::text`, or without its ellipsis where that is not to be had.
    in_menus: String,
    /// `QAction::iconText`, which Qt makes of the text by taking the ellipsis off.
    on_buttons: String,
    /// Whether `in_menus` has the ellipsis if there is one.
    says_ellipsis: bool,
}

impl KdeActionWords {
    /// The words as they should stand among `found`: with an ellipsis that nobody could
    /// tell us of, if it is there.
    fn in_menu_with(&self, found: &[String]) -> String {
        let with_ellipsis = format!("{}…", self.in_menus);
        if !self.says_ellipsis && found.contains(&with_ellipsis) { with_ellipsis } else { self.in_menus.clone() }
    }
}

impl KdeChecks {
    /// As [`GnomeChecks::new`](super::gnome::GnomeChecks::new): staging has just shown that
    /// this is what is checked in.
    pub fn new() -> Self {
        Self { plan: resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD, KDE_OVERRIDES).plan }
    }

    fn window(&self) -> (&KdeWindowPlan, &KdeXmlGuiPlan) {
        let window = self.plan.windows.iter().find(|window| window.scene == self.plan.empty_start.window).expect("plan --check: an empty start shows a window that is planned");
        match &window.frame {
            KdeWindowFrame::XmlGuiWindow(gui) => (window, gui),
            KdeWindowFrame::Dialog { .. } => unreachable!("the window of an empty start is a main window"),
        }
    }

    fn planned_actions(&self) -> Vec<String> {
        let own = self.plan.actions.iter().map(|action| action.name.0.to_string());
        own.chain(self.plan.catalog_actions.iter().map(|action| action.name.0.to_string())).collect()
    }

    /// The words of every action, from where they are decided: the plan for an action of
    /// the app's own, and KDE for one of KDE's, which the plan names and does not word.
    fn action_words(&self, session: &AppSession, window: &KdeWindowOnTheBus) -> ActionWords {
        let mut words = ActionWords::new();
        for action in &*self.plan.actions {
            let name = action.name.0.as_ref();
            let said = match &action.made_by {
                KdeActionMaker::Custom(custom) => {
                    let in_menus = label(&custom.label);
                    Ok(KdeActionWords { on_buttons: in_menus.trim_end_matches('…').to_owned(), in_menus, says_ellipsis: true })
                }
                KdeActionMaker::KStandardAction(_) => words_of_object(session, window, name),
                KdeActionMaker::HelpMenu => words_of_tool_tip(session, window, name),
            };
            words.insert(name.to_owned(), said);
        }
        for action in &*self.plan.catalog_actions {
            let name = action.name.0.as_ref();
            let said = match action.made_by {
                KdeCatalogActionMaker::HelpMenu => words_of_tool_tip(session, window, name),
                _ => words_of_object(session, window, name),
            };
            words.insert(name.to_owned(), said);
        }
        words
    }

    fn compare_menu_bar(&self, bar: &AccessibleNode, words: &ActionWords, gui: &KdeXmlGuiPlan, scenario: &'static str, report: &mut VerifyReport) {
        let titles: Vec<String> = bar.children.iter().filter(|child| child.role == "menu item").map(|menu| menu.name.clone()).collect();
        let planned: Vec<PlannedItem> = gui.menu_bar.iter().map(|menu| PlannedItem { id: menu.name.to_string(), name: menu_title(menu) }).collect();
        report.compared(scenario, "menu bar", Ok(ComparisonOutcome::of(differences_in_order("the menu bar", "menu", &planned, &titles), || quoted_list(&titles))));

        for menu in &*gui.menu_bar {
            let title = menu_title(menu);
            // A menu that is missing has been reported above.
            let Some(shown) = bar.children.iter().find(|child| child.role == "menu item" && child.name == title) else { continue };
            report.compared(scenario, format!("the menu “{title}”"), compare_menu(menu, shown, words, gui.setup_gui.tool_bar));
        }
    }

    fn compare_tool_bar(&self, frame: &AccessibleNode, planned: &KdeToolBarPlan, words: &ActionWords, menu_bar_shows: bool) -> Result<ComparisonOutcome, String> {
        let bars: Vec<&AccessibleNode> = frame.walk().filter(|node| node.role == "tool bar" && node.is_showing()).collect();
        let [bar] = bars[..] else {
            return Ok(ComparisonOutcome::Differs(vec![format!("the plan has the toolbar `{}`; the accessibility tree shows {} toolbars", planned.name, bars.len())]));
        };
        let mut expected = Vec::new();
        for entry in &*planned.entries {
            let is_there = match entry.shown_when {
                KdePlanCondition::Always => true,
                KdePlanCondition::MenuBarHidden => !menu_bar_shows,
            };
            if let (KdeToolBarItem::Action { name, .. }, true) = (&entry.item, is_there) {
                expected.push(PlannedItem { id: name.0.to_string(), name: words_of(name, words)?.on_buttons.clone() });
            }
        }
        let mut found: Vec<&AccessibleNode> =
            bar.children.iter().filter(|node| node.is_showing() && matches!(node.role.as_str(), "button" | "push button menu" | "toggle button")).collect();
        found.sort_by_key(|node| node.extents.map_or(i32::MAX, |extents| extents.x));
        let found: Vec<String> = found.into_iter().map(|node| node.name.clone()).collect();
        Ok(ComparisonOutcome::of(differences_in_order(&format!("the toolbar `{}`", planned.name), "button", &expected, &found), || format!("buttons {}", quoted_list(&found))))
    }

    fn welcome_pages(&self) -> impl Iterator<Item = &KdeWelcomePagePlan> {
        self.window().0.parts.iter().filter_map(|part| match &part.realised_as {
            KdePartRealisation::WelcomePage(page) => Some(page),
            _ => None,
        })
    }

    fn compare_welcome_page(&self, frame: &AccessibleNode, page: &KdeWelcomePagePlan, words: &ActionWords) -> Result<ComparisonOutcome, String> {
        let mut planned = vec![PlannedItem { id: "heading".to_owned(), name: label(&page.heading) }];
        if let Some(explanation) = &page.explanation {
            planned.push(PlannedItem { id: "explanation".to_owned(), name: render_message(explanation, ARCHIVER.messages) });
        }
        if let Some(button) = &page.button {
            planned.push(PlannedItem { id: button.0.to_string(), name: words_of(button, words)?.on_buttons.clone() });
        }
        let found = texts_of_content(frame);
        Ok(ComparisonOutcome::of(differences_in_order("the page shown while nothing is open", "text", &planned, &found), || quoted_list(&found)))
    }

    fn compare_list(&self, frame: &AccessibleNode, scenario: &Scenario, report: &mut VerifyReport) {
        for part in &*self.window().0.parts {
            let KdePartRealisation::TreeView(view) = &part.realised_as else { continue };
            let tree = frame.find(|node| matches!(node.role.as_str(), "tree" | "tree table" | "table") && node.is_showing());
            let missing = || format!("the plan shows `{}` as a tree view; the accessibility tree has none", part.part.0);

            let planned: Vec<PlannedItem> = view
                .columns
                .iter()
                .filter(|column| column.initially_visible)
                .map(|column| PlannedItem { id: column.column.0.to_owned(), name: label(&column.title) })
                .collect();
            let headers = |tree: &AccessibleNode| tree.children.iter().filter(|child| child.role == "table column header").map(|header| header.name.clone()).collect::<Vec<_>>();
            report.compared(
                scenario.name,
                "columns",
                Ok(match tree {
                    None => ComparisonOutcome::Differs(vec![missing()]),
                    Some(tree) => {
                        let found = headers(tree);
                        ComparisonOutcome::of(differences_in_order("the list's header", "column", &planned, &found), || quoted_list(&found))
                    }
                }),
            );
            // Qt has no accessible for a row: its cells follow one another, as many to a
            // row as there are columns, and the name is in the first.
            report.compared(
                scenario.name,
                "rows",
                compare_row_names(scenario, tree.ok_or_else(missing), |tree| {
                    let cells: Vec<&AccessibleNode> = tree.children.iter().filter(|child| child.role != "table column header").collect();
                    cells.chunks(headers(tree).len().max(1)).map(|row| row[0].name.clone()).collect()
                }),
            );
        }
    }
}

impl DesktopChecks for KdeChecks {
    fn desktop(&self) -> &'static str {
        "kde"
    }

    fn by_eye(&self) -> &'static [&'static str] {
        &[
            "icons, and which toolbar button has its text beside it. The tree has no icon's name and no priority",
            "KWin's title bar, which is no part of the app's own tree",
            "the lines and the space on the toolbar, which are all “filler” there",
            "column widths and alignment, and all other looks",
        ]
    }

    fn out_of_reach(&self) -> &'static [&'static str] {
        &[
            "the About, shortcuts and file dialogs: verify does not open them",
            "what the hamburger button opens: KHamburgerMenu fills its menu when it is shown, and Wayland shows no menu to an app that has had no click",
        ]
    }

    fn compare(&self, session: &AppSession, scenario: &Scenario, report: &mut VerifyReport) {
        let on_the_bus = session.read_capture(DBUS_DUMP).and_then(|dump| find_window(&dump));
        report.compared(
            scenario.name,
            "actions",
            on_the_bus.clone().and_then(|window| {
                let exported = bus_strings(session, "actions.json", &window.bus_name, &window.path, "org.kde.KMainWindow", "actions")?;
                let planned = self.planned_actions();
                Ok(ComparisonOutcome::of(differences_as_sets(&planned, &exported), || format!("exactly the plan's {} at {} {}", planned.len(), window.bus_name, window.path)))
            }),
        );
        let words = on_the_bus.map(|window| self.action_words(session, &window));

        let tree = match dumped_tree(session) {
            Ok(tree) => tree,
            Err(problem) => {
                for subject in ["window", "menu bar", "toolbar", "content"] {
                    report.compared(scenario.name, subject, Err(problem.clone()));
                }
                return;
            }
        };
        let frames: Vec<&AccessibleNode> = tree.children.iter().filter(|child| child.role == "frame" && child.is_showing()).collect();
        let [frame] = frames[..] else {
            let names: Vec<String> = frames.iter().map(|frame| frame.name.clone()).collect();
            report.compared(scenario.name, "window", Ok(ComparisonOutcome::Differs(vec![format!("the plan shows one window; there are {}: {}", names.len(), quoted_list(&names))])));
            return;
        };

        let (window, gui) = self.window();
        report.compared(scenario.name, "window", Ok(compare_frame(frame, window, scenario)));

        let bar = frame.children.iter().find(|child| child.role == "menu bar");
        let menu_bar_shows = bar.is_some_and(AccessibleNode::is_showing);
        let as_text = |shows: bool| if shows { "shown" } else { "hidden" };
        report.compared(
            scenario.name,
            "whether a new user sees the menu bar",
            Ok(if menu_bar_shows == gui.menu_bar_initially_visible {
                ComparisonOutcome::Pass(as_text(menu_bar_shows).to_owned())
            } else {
                ComparisonOutcome::Differs(vec![format!("the plan has it {} at first; it is {}", as_text(gui.menu_bar_initially_visible), as_text(menu_bar_shows))])
            }),
        );

        match (&words, bar) {
            (Err(problem), _) => report.compared(scenario.name, "menu bar", Err(problem.clone())),
            (Ok(_), None) => report.compared(scenario.name, "menu bar", Ok(ComparisonOutcome::Differs(vec!["the accessibility tree has no menu bar, not even a hidden one".to_owned()]))),
            (Ok(words), Some(bar)) => self.compare_menu_bar(bar, words, gui, scenario.name, report),
        }
        for planned in &*gui.tool_bars {
            let outcome = words.clone().and_then(|words| self.compare_tool_bar(frame, planned, &words, menu_bar_shows));
            report.compared(scenario.name, format!("the toolbar `{}`", planned.name), outcome);
        }

        for page in self.welcome_pages() {
            let heading = label(&page.heading);
            let outcome = if scenario.document.is_none() {
                words.clone().and_then(|words| self.compare_welcome_page(frame, page, &words))
            } else {
                let is_shown = frame.find(|node| node.is_showing() && node.name == heading).is_some();
                let differences = if is_shown { vec![format!("“{heading}” is still shown while a document is open")] } else { vec![] };
                Ok(ComparisonOutcome::of(differences, || "gone, as a document is open".to_owned()))
            };
            report.compared(scenario.name, format!("the page “{heading}”"), outcome);
        }
        if scenario.document.is_some() {
            self.compare_list(frame, scenario, report);
        }
    }
}

/// Asks the action's own object on the bus.
fn words_of_object(session: &AppSession, window: &KdeWindowOnTheBus, action: &str) -> Result<KdeActionWords, String> {
    #[derive(Debug, serde::Deserialize)]
    struct Property {
        data: String,
    }
    let path = format!("{}/actions/{action}", window.path);
    let said = session
        .ask(&["busctl", "--user", "--json=short", "get-property", &window.bus_name, &path, "org.qtproject.Qt.QAction", "text", "iconText"])
        .map_err(|problem| format!("KDE's words for `{action}` could not be read: {problem}"))?;
    let texts: Vec<String> = said.lines().filter_map(|line| serde_json::from_str::<Property>(line).ok()).map(|property| without_mnemonic(&property.data)).collect();
    match <[String; 2]>::try_from(texts) {
        Ok([in_menus, on_buttons]) => Ok(KdeActionWords { in_menus, on_buttons, says_ellipsis: true }),
        Err(_) => Err(format!("KDE's words for `{action}` could not be read: busctl printed {said:?}")),
    }
}

/// Asks the window. The actions of the Help menu are in the collection and have no object
/// of their own; but a tool tip that nobody has set is the text, without its ellipsis.
fn words_of_tool_tip(session: &AppSession, window: &KdeWindowOnTheBus, action: &str) -> Result<KdeActionWords, String> {
    #[derive(Debug, serde::Deserialize)]
    struct Reply {
        data: (String,),
    }
    let said = session
        .ask(&["busctl", "--user", "--json=short", "call", &window.bus_name, &window.path, "org.kde.KMainWindow", "actionToolTip", "s", action])
        .map_err(|problem| format!("KDE's words for `{action}` could not be read: {problem}"))?;
    let reply: Reply = serde_json::from_str(&said).map_err(|error| format!("KDE's words for `{action}`: {error}: {said}"))?;
    Ok(KdeActionWords { in_menus: reply.data.0.clone(), on_buttons: reply.data.0, says_ellipsis: false })
}

fn label(label: &PlanLabel) -> String {
    render_label(label, ARCHIVER.phrases)
}

fn menu_title(menu: &KdeMenuPlan) -> String {
    match &menu.title {
        Some(title) => label(title),
        None => STANDARD_MENU_TITLES.iter().find(|(name, _)| *name == menu.name).map_or_else(|| format!("⟨{}⟩", menu.name), |(_, title)| (*title).to_owned()),
    }
}

fn words_of<'a>(name: &KdeActionName, words: &'a ActionWords) -> Result<&'a KdeActionWords, String> {
    match words.get(name.0.as_ref()) {
        Some(words) => words.as_ref().map_err(String::clone),
        None => Err(format!("`{}` is placed by the plan and is not among its actions", name.0)),
    }
}

/// `&Open…` as a person sees it. A doubled mark is a real one.
fn without_mnemonic(text: &str) -> String {
    let mut shown = String::new();
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        shown.extend(if character == '&' { characters.next() } else { Some(character) });
    }
    shown
}

/// `setCaption`: KDE puts the app's name after the document's.
fn compare_frame(frame: &AccessibleNode, window: &KdeWindowPlan, scenario: &Scenario) -> ComparisonOutcome {
    let app = ARCHIVER.identity.display_name;
    let title = scenario.document.as_ref().map_or_else(|| app.to_owned(), |document| format!("{document} — {app}"));

    let mut differences = Vec::new();
    if frame.name != title {
        differences.push(format!("the window should be titled “{title}”; it is titled “{}”", frame.name));
    }
    let planned = (window.default_width as i32, window.default_height as i32);
    match frame.extents.map(|extents| (extents.width, extents.height)) {
        Some(size) if size == planned => {}
        size => differences.push(format!("the plan opens it at {planned:?}; it is {size:?}")),
    }
    ComparisonOutcome::of(differences, || format!("titled “{title}”, {} × {}", planned.0, planned.1))
}

/// One menu of the bar. Its entries are in the tree whether or not it has been opened.
fn compare_menu(planned: &KdeMenuPlan, shown: &AccessibleNode, words: &ActionWords, window_has_tool_bar: bool) -> Result<ComparisonOutcome, String> {
    let popup = shown.children.iter().find(|child| child.role == "popup menu").ok_or("the accessibility tree has nothing under its title")?;
    let mut found: Vec<String> = popup.children.iter().map(|entry| if entry.role == "separator" { LINE.to_owned() } else { entry.name.clone() }).collect();
    let mut expected = Vec::new();
    for entry in &*planned.entries {
        expected.push(match &entry.item {
            KdeMenuItem::Action(name) => PlannedItem { id: name.0.to_string(), name: words_of(name, words)?.in_menu_with(&found) },
            KdeMenuItem::Separator => PlannedItem { id: "Separator".to_owned(), name: LINE.to_owned() },
            KdeMenuItem::Submenu(menu) => PlannedItem { id: menu.name.to_string(), name: menu_title(menu) },
        });
    }

    let mut besides = "";
    if planned.name == "settings"
        && window_has_tool_bar
        && let Some(at) = found.iter().position(|name| name == SHOW_TOOLBAR)
    {
        found.remove(at);
        besides = "; and “Show Toolbar”, which KDE adds and no plan can name";
    }
    let place = format!("the menu “{}”", menu_title(planned));
    Ok(ComparisonOutcome::of(differences_in_order(&place, "entry", &expected, &found), || format!("{}{besides}", quoted_list(&found))))
}

/// The words shown between the bars, from the top down.
fn texts_of_content(frame: &AccessibleNode) -> Vec<String> {
    fn collect<'a>(node: &'a AccessibleNode, found: &mut Vec<&'a AccessibleNode>) {
        if !node.is_showing() || matches!(node.role.as_str(), "menu bar" | "tool bar" | "status bar") {
            return;
        }
        if matches!(node.role.as_str(), "label" | "static" | "text" | "button" | "push button menu") && !node.name.is_empty() {
            found.push(node);
            return;
        }
        node.children.iter().for_each(|child| collect(child, found));
    }
    let mut found = Vec::new();
    collect(frame, &mut found);
    found.sort_by_key(|node| node.extents.map_or(i32::MAX, |extents| extents.y));
    found.into_iter().map(|node| node.name.clone()).collect()
}

/// The main window in a dump of `tools/headless-run --dbus-dump`.
fn find_window(dump: &str) -> Result<KdeWindowOnTheBus, String> {
    let (mut bus_name, mut path) = (None, None);
    for line in dump.lines() {
        if !line.starts_with(' ') {
            // `me.qyriad.diogenes-123, other.name  [connection :1.3, pid 1, comm]`
            bus_name = line.split(['[', ',']).next().map(str::trim).filter(|name| !name.is_empty() && !name.starts_with('('));
        } else if let Some(object) = line.strip_prefix("  /") {
            path = Some(format!("/{}", object.trim_end()));
        } else if line.trim() == "interface org.kde.KMainWindow"
            && let (Some(bus_name), Some(path)) = (bus_name, &path)
        {
            return Ok(KdeWindowOnTheBus { bus_name: bus_name.to_owned(), path: path.clone() });
        }
    }
    Err("no object on the session bus has the interface org.kde.KMainWindow, so the window or its D-Bus service is not there; see dbus.txt".to_owned())
}

#[cfg(test)]
mod tests {
    use super::super::accessibility::read_dump;
    use super::*;

    /// A window with the plan's actions and the emitted `.rc`, made by hand in C++ before
    /// there was a realiser; with the menu bar showing.
    const STAND_IN: &str = include_str!("../../../docs/milestones/m1/kde-xmlgui-rc-close-a11y.txt");

    /// What KDE Frameworks 6.33.0 said the texts were.
    fn kde_words() -> ActionWords {
        [
            ("file_open", "&Open…"),
            ("file_close", "&Close"),
            ("file_quit", "&Quit"),
            ("open-entry", "Open"),
            ("options_show_menubar", "Show &Menubar"),
            ("switch_application_language", "Configure &Language…"),
            ("options_configure_keybinding", "Configure Keyboard S&hortcuts…"),
            ("options_configure_toolbars", "Configure Tool&bars…"),
            ("help_contents", "Diogenes &Handbook"),
            ("help_whats_this", "What's &This?"),
            ("open_kcommand_bar", "Find Action…"),
            ("help_report_bug", "&Report Bug…"),
            ("help_about_app", "&About Diogenes"),
            ("help_about_kde", "About &KDE"),
            ("hamburger_menu", "Open &Menu"),
        ]
        .map(|(name, text)| {
            let in_menus = without_mnemonic(text);
            let on_buttons = in_menus.trim_end_matches('…').to_owned();
            // As the bus tells them: of an action of the Help menu only the tool tip.
            let is_help = name.starts_with("help_") || name == "switch_application_language";
            (name.to_owned(), Ok(KdeActionWords { in_menus: if is_help { on_buttons.clone() } else { in_menus }, on_buttons, says_ellipsis: !is_help }))
        })
        .into()
    }

    fn compare_bars(dump: &str) -> VerifyReport {
        let checks = KdeChecks::new();
        let tree = read_dump(dump).unwrap();
        let frame = &tree.children[0];
        let (_, gui) = checks.window();
        let mut report = VerifyReport::default();
        checks.compare_menu_bar(frame.find(|node| node.role == "menu bar").unwrap(), &kde_words(), gui, "empty", &mut report);
        report.compared("empty", "toolbar", checks.compare_tool_bar(frame, &gui.tool_bars[0], &kde_words(), false));
        report
    }

    #[test]
    fn a_window_with_the_emitted_rc_agrees_with_the_plan() {
        let report = compare_bars(STAND_IN);
        assert_eq!(report.comparisons.len(), 6, "{report}");
        assert!(report.is_success(), "{report}");
    }

    #[test]
    fn a_menu_without_an_entry_and_a_line_too_many_are_said() {
        let without_close = STAND_IN.replace("          menu item \"Close\" [not-showing] (Press) @4,68 153x29\n", "");
        let said = compare_bars(&without_close).to_string();
        assert!(said.contains("the plan places `file_close` in the menu “File”; the accessibility tree has no entry named “Close” there"), "{said}");
        assert!(!said.contains("a entry named “(line)”"), "both lines are planned: {said}");

        let said = compare_bars(&STAND_IN.replace("menu item \"Edit\"", "menu item \"Archive\"")).to_string();
        assert!(said.contains("the plan places `edit` in the menu bar") && said.contains("“Archive”, which the plan does not place there"), "{said}");
    }

    #[test]
    fn an_action_that_kde_has_no_words_for_costs_only_the_menu_it_is_in() {
        let checks = KdeChecks::new();
        let tree = read_dump(STAND_IN).unwrap();
        let mut words = kde_words();
        words.insert("file_close".to_owned(), Err("no such object".to_owned()));
        let mut report = VerifyReport::default();
        checks.compare_menu_bar(tree.find(|node| node.role == "menu bar").unwrap(), &words, checks.window().1, "empty", &mut report);
        let said = report.to_string();
        assert!(said.contains("NOT CHECKED  [empty] the menu “File”: no such object") && said.contains("4 pass, 0 differ, 1 not checked"), "{said}");
    }

    #[test]
    fn the_window_is_found_on_the_bus() {
        let dump = include_str!("../../../docs/milestones/m1/kde-empty-window-dbus.txt");
        assert_eq!(
            find_window(dump).unwrap(),
            KdeWindowOnTheBus { bus_name: "org.example.kde-empty-window".to_owned(), path: "/kde_empty_window/MainWindow_1".to_owned() }
        );
        assert!(find_window("# No connections on the session bus.\n").unwrap_err().contains("KMainWindow"));
    }

    #[test]
    fn an_access_key_s_mark_is_not_part_of_the_words() {
        assert_eq!(without_mnemonic("&Save && Quit"), "Save & Quit");
    }

    #[test]
    fn a_menu_the_plan_does_not_title_has_kde_s_title() {
        for menu in &*KdeChecks::new().window().1.menu_bar {
            assert!(!menu_title(menu).starts_with('⟨'), "STANDARD_MENU_TITLES lacks {}", menu.name);
        }
    }
}
