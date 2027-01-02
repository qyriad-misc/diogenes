//! The running KDE app against `plans/kde/plan.rs`.
//!
//! What each comparison can and cannot see is in
//! `docs/research/plan-against-accessibility.md`.

use std::collections::BTreeMap;
use std::path::Path;

use archiver_definition::{ARCHIVER, ArchiverOperation};
use archiver_definition::ids::COLUMN_SIZE;
use archiver_idiom::KDE_OVERRIDES;
use diogenes_idiom_kde::{KdeIdiomRules, resolve_kde};
use diogenes_plan::kde::{
    KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeCatalogActionMaker, KdeCollectionExtent, KdeFileDialogMode, KdeFileDialogPlan, KdeGatheringDialog, KdeGuiItem, KdeMenuItem, KdeMenuPlan, KdeMessageBoxAnswer, KdeMessageBoxText, KdePartRealisation, KdePlan, KdePlanCondition, KdeStandardAction, KdeTitleOfWorkedOn, KdeToolBarItem, KdeToolBarPlan, KdeWelcomePagePlan,
    KdeWindowFrame, KdeWindowPlan, KdeWithoutASelectionPlan, KdeXmlGuiPlan,
};
use diogenes_plan::{PlanArgument, PlanLabel, render_label, render_message};
use diogenes_ui_model::{ActionId, ContentsDoubt, JobCircumstance, OperationId};

use super::accessibility::{AccessibleNode, read_applications};
use super::against_plan::Situation;
use super::doubt::DoubtWords;
use super::going_ahead::{self, GoAheadAbout, GoAheadShown};
use super::refusals::{RefusalShown, RefusedThings};
use super::report::{ComparisonOutcome, PlannedItem, VerifyReport, differences_in_order, quoted_list};
use super::screenshot::WindowFrameKind;
use super::session::{AppSession, DBUS_DUMP};
use super::{
    BusObject, DesktopChecks, ExportedAction, PlannedAction, Scenario, SessionNoise, ShownRow, call, can_be_invoked_in, compare_exported_actions, compare_gone, compare_picture, compare_rows,
    dumped_tree, keep, results_in,
};
use crate::stage::StagedProduct;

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

impl KdeWindowOnTheBus {
    fn main_window(&self) -> BusObject<'_> {
        BusObject { bus_name: &self.bus_name, path: &self.path, interface: "org.kde.KMainWindow" }
    }
}

/// What KDE Frameworks 6.33 calls the actions that the plan names and does not word, in a
/// menu, without the mark of the access key. `{app}` is the app's name.
///
/// The running app could be asked instead, and was once: then an app that words KDE's Open
/// its own way agrees with itself. When KDE changes a word, `verify` says so, and this table
/// is where to follow. Verified by experiment: `QAction::text` of each on 2026-12-25
/// (`docs/research/plan-against-accessibility.md`).
const KDE_ACTION_WORDS: &[(&str, &str)] = &[
    ("file_open", "Open…"),
    ("file_close", "Close"),
    ("file_quit", "Quit"),
    ("options_configure", "Configure {app}…"),
    ("edit_find", "Find…"),
    ("options_show_menubar", "Show Menubar"),
    ("switch_application_language", "Configure Language…"),
    ("options_configure_keybinding", "Configure Keyboard Shortcuts…"),
    ("options_configure_toolbars", "Configure Toolbars…"),
    ("help_contents", "{app} Handbook"),
    ("help_whats_this", "What's This?"),
    ("open_kcommand_bar", "Find Action…"),
    ("help_report_bug", "Report Bug…"),
    ("help_about_app", "About {app}"),
    ("help_about_kde", "About KDE"),
    ("hamburger_menu", "Open Menu"),
];

/// The words each action should have in a menu, by its name in the collection. `Err` is why
/// one action's are not known, which is told where they are wanted: one such action is no
/// reason to compare nothing else.
pub(super) type ActionWords = BTreeMap<String, Result<String, String>>;

/// `QAction::iconText`, which Qt makes of the text by taking the ellipsis off.
fn on_button(in_menu: &str) -> String {
    in_menu.trim_end_matches('…').to_owned()
}

/// What an action on the selection does while there is none.
fn without_a_selection(action: &KdeActionPlan) -> Option<&KdeWithoutASelectionPlan> {
    match &action.made_by {
        KdeActionMaker::Custom(custom) => custom.without_a_selection.as_ref(),
        KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => None,
    }
}

impl KdeChecks {
    /// As [`GnomeChecks::new`](super::gnome::GnomeChecks::new): staging has just shown that
    /// this is what is checked in.
    pub fn new() -> Self {
        Self { plan: resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD, KDE_OVERRIDES).plan }
    }

    pub(super) fn window(&self) -> (&KdeWindowPlan, &KdeXmlGuiPlan) {
        let window = self.plan.windows.iter().find(|window| window.scene == self.plan.empty_start.window).expect("plan --check: an empty start shows a window that is planned");
        match &window.frame {
            KdeWindowFrame::XmlGuiWindow(gui) => (window, gui),
            KdeWindowFrame::Dialog { .. } => unreachable!("the window of an empty start is a main window"),
        }
    }

    fn planned_actions(&self, has_document: bool) -> Vec<PlannedAction> {
        // Nothing is selected in a window that has just opened.
        let own = self.plan.actions.iter().map(|action| {
            let does = without_a_selection(action).map_or(action.action, |without| without.does);
            PlannedAction::declared(action.name.0.to_string(), does, has_document)
        });
        // Each run has one window with one tab, where these have nothing to do.
        let wants_several = |effect| matches!(effect, KdeActionEffect::DetachTab | KdeActionEffect::MergeAllWindows | KdeActionEffect::ShowNextTab | KdeActionEffect::ShowPreviousTab);
        let supplied = self.plan.catalog_actions.iter().map(|action| match PlannedAction::of_the_catalog(action.name.0.to_string()) {
            planned if wants_several(action.effect) => PlannedAction { is_enabled: Some(false), ..planned },
            // There is a panel only beside a document.
            planned if action.effect == KdeActionEffect::ToggleInfoPanel => PlannedAction { is_enabled: Some(has_document), ..planned },
            // About a list.
            planned if matches!(action.effect, KdeActionEffect::SortBy(..) | KdeActionEffect::SortDirection(..) | KdeActionEffect::ShowColumn(..) | KdeActionEffect::ResetColumns(..)) => {
                PlannedAction { is_enabled: Some(has_document), ..planned }
            }
            planned => planned,
        });
        own.chain(supplied).collect()
    }

    /// The words of every action, from where they are decided: the plan for an action of
    /// the app's own, and KDE for one of KDE's.
    pub(super) fn action_words(&self) -> ActionWords {
        let kde_s = |name: &KdeActionName| match KDE_ACTION_WORDS.iter().find(|(known, _)| *known == name.0) {
            Some((_, words)) => Ok(words.replace(&PlanArgument::App.to_string(), ARCHIVER.identity.display_name)),
            None => Err(format!("KDE words `{}`, and KDE_ACTION_WORDS in xtask/src/verify/kde.rs does not have its words", name.0)),
        };
        let own = self.plan.actions.iter().map(|action| {
            let words = match &action.made_by {
                KdeActionMaker::Custom(custom) => Ok(label(&custom.label)),
                KdeActionMaker::KStandardAction(_) | KdeActionMaker::HelpMenu => kde_s(&action.name),
            };
            (action.name.0.to_string(), words)
        });
        let supplied = self.plan.catalog_actions.iter().map(|action| {
            let words = match &action.made_by {
                KdeCatalogActionMaker::Custom(custom) => Ok(label(&custom.label)),
                KdeCatalogActionMaker::ActionMenu { label: words, .. } => Ok(label(words)),
                _ => kde_s(&action.name),
            };
            (action.name.0.to_string(), words)
        });
        own.chain(supplied).collect()
    }

    fn compare_actions(&self, session: &AppSession, scenario: &Scenario) -> Result<ComparisonOutcome, String> {
        let window = find_window(&session.read_capture(DBUS_DUMP)?)?;
        let mut exported = Vec::new();
        for name in actions_on_the_bus(session)? {
            let (is_enabled,): (bool,) = results_in(&call(session, window.main_window(), "actionIsEnabled", &["s", &name])?)?;
            exported.push(ExportedAction { name, is_enabled });
        }
        Ok(compare_exported_actions(&self.planned_actions(scenario.document.is_some()), &exported, &format!("{} {}", window.bus_name, window.path)))
    }

    pub(super) fn plan(&self) -> &KdePlan {
        &self.plan
    }

    /// The app's name on the session bus.
    pub(super) fn window_on_the_bus(&self, session: &AppSession) -> Result<String, String> {
        Ok(find_window(&session.read_capture(DBUS_DUMP)?)?.bus_name)
    }

    /// Its name, and the path of its window.
    pub(super) fn main_window_on_the_bus(&self, session: &AppSession) -> Result<(String, String), String> {
        find_window(&session.read_capture(DBUS_DUMP)?).map(|window| (window.bus_name, window.path))
    }

    /// As a click would. KDE answers whether there is such an action and it is enabled.
    pub(super) fn activate(&self, session: &AppSession, action: &KdeActionName) -> Result<(), String> {
        let window = find_window(&session.read_capture(DBUS_DUMP)?)?;
        let (was_activated,): (bool,) = results_in(&call(session, window.main_window(), "activateAction", &["s", &action.0])?)?;
        if was_activated { Ok(()) } else { Err(format!("org.kde.KMainWindow.activateAction says that `{}` cannot be activated", action.0)) }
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
                expected.push(PlannedItem { id: name.0.to_string(), name: on_button(words_of(name, words)?) });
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
            planned.push(PlannedItem { id: button.0.to_string(), name: on_button(words_of(button, words)?) });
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
            let size_column = view.columns.iter().filter(|column| column.initially_visible).position(|column| column.column == COLUMN_SIZE);
            let rows = |tree: &AccessibleNode| {
                let cells: Vec<&AccessibleNode> = tree.children.iter().filter(|child| child.role != "table column header").collect();
                let row = |row: &[&AccessibleNode]| ShownRow {
                    name: row[0].name.clone(),
                    size: size_column.map(|at| row.get(at).map_or_else(String::new, |cell| cell.name.clone())),
                };
                cells.chunks(headers(tree).len().max(1)).map(row).collect()
            };
            report.compared(scenario.name, "rows", compare_rows(scenario, view.shows == KdeCollectionExtent::Tree, tree.ok_or_else(missing), rows, size_words));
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
            "what is in KWin's title bar, which is no part of the app's own tree",
            "the lines and the space on the toolbar, which are all “filler” there",
            "the menu of the list, which Qt puts on the screen and not into the tree (whole-plan-of-an-archive/menu-of-a-row.png)",
            "column widths and alignment, and all other looks",
        ]
    }

    fn out_of_reach(&self) -> &'static [&'static str] {
        &[
            "what the shortcuts dialog has beside the commands for columns, and which keys. The About dialog is looked through for made-up words, and the plan does not say what it has",
            "the message for an archive that cannot be read: no run has one",
            "what Plasma makes of a job: its list of them is stood in for, and what that was sent is compared",
            "what a job asks when an entry fails, or for a password: a full disk and a locked archive have no place here",
            "what each entry's time is, and which keys do what, but for those that extract",
            "what the hamburger button opens: KHamburgerMenu fills its menu when it is shown, and Wayland shows no menu to an app that has had no click",
        ]
    }

    fn session_noise(&self) -> &'static [SessionNoise] {
        &[
            SessionNoise {
                holds: "qt.qpa.services: Failed to register with host portal",
                because: "the portal wants an installed .desktop file of the app's id, which is roadmap package M4.H's. Take this row out with it",
            },
            SessionNoise {
                holds: "AtSpiAdaptor::applicationInterface does not implement \"GetApplicationBusAddress\"",
                because: "Qt 6 says it of itself to whoever asks for the tree, as the dump does",
            },
            SessionNoise { holds: "Unsupported return type ", because: "QtDBus says it of KMainWindow's own slots when the bus is introspected, as the dump does" },
            SessionNoise { holds: "Skipped method \"setDefaultShortcuts\"", because: "the same" },
            SessionNoise { holds: "kf.solid.backends.udisks2: Failed to fetch all devices", because: "KDE's file dialog lists the disks, and a headless session has no system bus with UDisks on it" },
            SessionNoise { holds: "qt.qpa.wayland: EGL not available", because: "there is no GPU; Qt 6.11 says it and 6.12 does not" },
            SessionNoise {
                holds: "Warning: fallback to QtQuick software backend.",
                because: "the same, of Plasma's platform theme, which links Qt Quick and is loaded into every KDE app. Ours does not (the closure check)",
            },
            SessionNoise { holds: "kf.kio.widgets: Failed to check which JobView API is supported", because: "KIO says it with the first job wherever Plasma's list of jobs is not there, and then shows a window of its own, which is compared" },
            SessionNoise { holds: "/KStatusBarJobTrackerPrivate::ProgressWidget) Negative sizes", because: "KStatusBarJobTracker asks for the size of a layout that it has not made yet (kstatusbarjobtracker.cpp, 6.33.0)" },
            SessionNoise { holds: "kf.jobwidgets: Failed to inhibit suspend", because: "KIO keeps the computer awake for a job by a service that a headless session does not have" },
            SessionNoise { holds: "kf.notifications: Failed to play sound", because: "KMessageBox has a sound for an error, and a headless session has no sound card" },
            SessionNoise { holds: "Unknown protocol 'archive'", because: "the rename dialog looks for a picture of what is in the archive, and the session has no worker of KIO's that goes into one, by whose name it would be found. It shows the icon of the type" },
            SessionNoise { holds: "QLayout: Attempting to add QLayout", because: "KIO::RenameDialog makes two layouts for one widget (renamedialog.cpp, `createContainerWidget`, 6.33.0)" },
            SessionNoise { holds: "\"applications.menu\"  not found in", because: "the rename dialog asks KDE whether Kompare is installed, and in the shell with the oldest Qt nothing brings the menu that KDE finds apps by" },
            SessionNoise { holds: "kf.notifications: Failed to play sound", because: "a message box has a sound, and a headless session no sound server" },
            SessionNoise { holds: "kf.kio.widgets.kdirmodel: No node found for item that was just removed", because: "KDE's file dialog is still listing a folder from which `verify` has taken its archive away" },
            SessionNoise { holds: " failed: Nobody wants to borrow a shell.", because: "the gallery has a job that fails, and the log says so of any" },
            SessionNoise { holds: " failed: The borrower was carried off by the tide", because: "the gallery has a job whose worker dies, and the log says so of any" },
            SessionNoise {
                holds: "north shore.csv/periwinkle 2.jpg",
                because: "the gallery's file comes from below its cabinet, where the rename dialog looks for it and finds nothing. The file that has the name is not there either, or it would compare nothing (0052 amendment 7)",
            },
            SessionNoise { holds: "what an invented shell is worth", because: "the gallery refuses something, and the log says so of any" },
            SessionNoise { holds: "/shore/periwinkle 2.jpg does not exist", because: "the gallery asks about a file that it has invented, and the rename dialog looks for a picture of it" },
            SessionNoise { holds: "qt.accessibility.atspi: Could not find accessible on path", because: "a dialog has gone while the tree was being read, and Qt says so to whoever asks for more of it" },
            SessionNoise { holds: "kf.kio.core: KFileFilter::fromMimeType() called with empty input", because: "KDE's file dialog says it with a filter selected too (docs/research/kde-first-window.md)" },
        ]
    }

    fn compare(&self, session: &AppSession, scenario: &Scenario, report: &mut VerifyReport) {
        report.compared(scenario.name, "actions", self.compare_actions(session, scenario));
        let words = self.action_words();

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
        report.compared(scenario.name, "screenshot", compare_picture(session, frame, WindowFrameKind::TitleBarOfTheCompositor));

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

        match bar {
            None => report.compared(scenario.name, "menu bar", Ok(ComparisonOutcome::Differs(vec!["the accessibility tree has no menu bar, not even a hidden one".to_owned()]))),
            Some(bar) => self.compare_menu_bar(bar, &words, gui, scenario.name, report),
        }
        for planned in &*gui.tool_bars {
            let outcome = self.compare_tool_bar(frame, planned, &words, menu_bar_shows);
            report.compared(scenario.name, format!("the toolbar `{}`", planned.name), outcome);
        }

        for page in self.welcome_pages() {
            let heading = label(&page.heading);
            let outcome = if scenario.document.is_none() {
                self.compare_welcome_page(frame, page, &words)
            } else {
                compare_gone(frame, &heading)
            };
            report.compared(scenario.name, format!("the page “{heading}”"), outcome);
        }
        if scenario.document.is_some() {
            self.compare_list(frame, scenario, report);
        }
    }

    fn what_gathers(&self) -> Vec<(ActionId, Option<String>)> {
        let by = |dialog: &KdeGatheringDialog| match dialog {
            KdeGatheringDialog::FileDialog(_) => None,
            other => Some(format!("{other:?}").split(['(', '{', ' ']).next().unwrap_or_default().to_owned()),
        };
        self.plan.gathering.iter().map(|gathering| (gathering.action, by(&gathering.dialog))).collect()
    }

    fn compare_file_dialogs(&self, session: &AppSession, scenario: &Scenario, report: &mut VerifyReport) {
        for gathering in &*self.plan.gathering {
            let KdeGatheringDialog::FileDialog(dialog) = &gathering.dialog else { continue };
            let action = self.plan.actions.iter().find(|action| action.action == gathering.action).expect("plan --check: what gathers is an action of the plan");
            if !can_be_invoked_in(scenario, action.action) {
                continue;
            }
            let outcome = self.activate(session, &action.name).and_then(|()| {
                session.capture_everything("file-dialog.png", "file-dialog-accessibility.txt")?;
                Ok(compare_file_dialog(&read_applications(&session.read_capture("file-dialog-accessibility.txt")?)?, dialog))
            });
            report.compared(scenario.name, format!("the file dialog of `{}`", action.name.0), outcome);
        }
    }

    /// KDE's Quit closes one window (0019 D15). Each run has shown by now that there is one
    /// window (`compare`), and so this still ends the app: the last window's closing does.
    fn ask_to_quit(&self, session: &AppSession) -> Result<(), String> {
        let is_quit = |action: &&KdeActionPlan| action.made_by == KdeActionMaker::KStandardAction(KdeStandardAction::Quit);
        let quits = self.plan.actions.iter().find(is_quit).ok_or("the plan has no Quit of KDE's")?;
        self.activate(session, &quits.name)
    }

    fn words_of_doubt(&self) -> Result<DoubtWords, String> {
        let parts = || self.window().0.parts.iter().map(|part| &part.realised_as);
        let unreadable = parts().find_map(|part| if let KdePartRealisation::Unreadable(planned) = part { Some(planned) } else { None });
        let in_doubt = parts().find_map(|part| if let KdePartRealisation::InDoubt(planned) = part { Some(planned) } else { None });
        let (unreadable, in_doubt) = unreadable.zip(in_doubt).ok_or("the plan has no part for an archive that cannot be read, or none for one in doubt")?;
        let way_past = unreadable.way_past.as_ref().ok_or("the plan has no way past a refusal")?;
        let told = |doubt| render_message(in_doubt.message(doubt), ARCHIVER.messages);
        Ok(DoubtWords {
            refused: label(&unreadable.heading),
            way_past: words_of(way_past, &self.action_words())?.to_owned(),
            described_in_more_than_one_way: told(ContentsDoubt::DescribedInMoreThanOneWay),
            opened_though_damaged: told(ContentsDoubt::OpenedThoughDamaged),
        })
    }

    fn example_that_refuses(&self) -> (&'static str, &'static str) {
        ("archiver-kde", "refusing_kde")
    }

    fn example_where_disks_seek(&self) -> (&'static str, &'static str) {
        ("archiver-kde", "seeking_kde")
    }

    fn compare_waits(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, where_disks_seek: &Path, report: &mut VerifyReport) {
        super::kde_waits::compare_waits(self, staged, captures, settle_seconds, where_disks_seek, report);
    }

    fn extract_selection_here(&self, session: &AppSession) -> Result<(), String> {
        super::kde_jobs::extract(self, session)
    }

    fn refusal_shown(&self, RefusedThings { operation, things }: &RefusedThings) -> RefusalShown {
        let plan = &self.plan().refusals;
        // Several are about no one archive.
        let archive = if let [(archive, _)] = &things[..] { archive.as_deref() } else { None };
        let line = |(archive, message): &(Option<String>, String)| match archive {
            Some(archive) => label(&plan.line).replace(&PlanArgument::Name.to_string(), archive).replace(&PlanArgument::Message.to_string(), message),
            None => message.clone(),
        };
        let holds = match &things[..] {
            [only] => vec![("label", line(only))],
            several => [("label", render_message(&plan.several, ARCHIVER.messages))].into_iter().chain(several.iter().map(|thing| ("list item", line(thing)))).collect(),
        };
        // The button is KDE's own.
        RefusalShown { role: "dialog", name: title_of_what_was_not_done(self.plan(), *operation, archive), holds, button: "OK".to_owned() }
    }

    fn go_ahead_shown(&self, about: GoAheadAbout) -> Result<GoAheadShown, String> {
        let plan = &self.plan().job_questions.go_ahead;
        let extraction = self.plan().jobs.iter().find(|job| job.operation == ArchiverOperation::Extract.id()).ok_or("the plan has no job that extracts")?;
        let go_on = extraction.go_on.as_ref().map(label).ok_or("the plan does not say what going on with an extraction is called")?;
        let (title, text) = match (about, &plan.message_box.text) {
            (GoAheadAbout::ManyFolders, KdeMessageBoxText::Message(message)) => (&plan.message_box.title, message),
            (GoAheadAbout::ManyFolders, KdeMessageBoxText::Heading(_)) => return Err("the plan's question has no text of its own".to_owned()),
            (GoAheadAbout::TooFewBytes, _) => (&plan.lacks_bytes.title, &plan.lacks_bytes.text),
        };
        let proceed = plan.message_box.buttons.iter().find_map(|button| match &button.gui_item {
            KdeGuiItem::Custom { label: words, .. } if button.answer == KdeMessageBoxAnswer::Proceed => Some(label(words)),
            _ => None,
        });
        Ok(GoAheadShown {
            heading: ("dialog", format!("{} — {}", going_ahead::filled(&label(title)), ARCHIVER.identity.display_name)),
            says: going_ahead::with_the_job_above(&label(&plan.about), &label(&extraction.activity), &render_message(text, ARCHIVER.messages)),
            cancel: "Cancel".to_owned(),
            proceed: proceed.ok_or("the plan's question has no button that goes ahead")?.replace(&PlanArgument::GoOn.to_string(), &go_on),
        })
    }

    fn making_folders_shown(&self) -> [String; 2] {
        going_ahead::before_and_between(&label(&self.plan().making_folders.of_a_known_total))
    }

    fn windows_with_jobs(&self, session: &AppSession, capture: &str) -> Result<Vec<AccessibleNode>, String> {
        super::job_runs::windows(session, capture)
    }

    fn show_jobs_as_the_desktop_does(&self, session: &AppSession) -> Result<(), String> {
        super::kde_jobs::start_job_view_server(session, &session.capture("job-views.jsonl"))
    }

    fn compare_job_line(&self, windows: &[AccessibleNode], at: usize, job: &'static [JobCircumstance], report: &mut VerifyReport) -> Result<ComparisonOutcome, String> {
        super::against_plan_kde::compare_job_line(self, windows, at, job, report)
    }

    fn compare_the_window(&self, session: &AppSession, scenario: &'static str, capture: &str, now: &Situation, report: &mut VerifyReport) {
        super::against_plan_kde::compare_the_window(self, session, scenario, capture, now, report);
    }

    fn stop_the_only_job(&self, session: &AppSession, _capture: &str) -> Result<(), String> {
        // KDE's own tracker has the button, in our row.
        std::thread::sleep(std::time::Duration::from_secs(1));
        session.press("button", "Stop")
    }

    fn pause_the_last_job(&self, session: &AppSession, is_to_pause: bool) -> Option<Result<(), String>> {
        // Plasma has the button. Its stand-in has a line for each job that was given to it.
        let last = super::kde_jobs::events(&session.capture("job-views.jsonl")).and_then(|events| events.iter().filter(|event| event.did == "requestView").map(|event| event.job).max().ok_or_else(|| "Plasma has no job".to_owned()));
        Some(last.and_then(|job| super::kde_jobs::press_in_the_list(session, job, if is_to_pause { "suspend" } else { "resume" })))
    }

    fn opens_files(&self, session: &AppSession) -> Result<(String, String), String> {
        Ok((self.window_on_the_bus(session)?, super::kde_jobs::path_of_the_app()))
    }

    fn title_of_a_failed_extraction(&self, archive: &str) -> String {
        title_of_what_was_not_done(self.plan(), ArchiverOperation::Extract.id(), Some(archive))
    }

    fn compare_lists(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
        super::kde_list::compare_lists(self, staged, captures, settle_seconds, report);
        super::kde_columns::compare_columns(self, staged, captures, settle_seconds, report);
        super::kde_settings::compare_settings(self, staged, captures, settle_seconds, report);
        super::kde_facts::compare_facts(self, staged, captures, settle_seconds, report);
        super::kde_tabs::compare_tabs(self, staged, captures, settle_seconds, report);
        super::kde_gallery::compare_gallery(self, staged, captures, settle_seconds, report);
    }

    fn compare_whole_plan(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, since: std::time::SystemTime, report: &mut VerifyReport) {
        super::against_plan_kde::compare_whole_plan(self, staged, captures, settle_seconds, since, report);
    }

    fn compare_jobs(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
        super::kde_selection::compare_keys(self, staged, captures, settle_seconds, report);
        super::kde_jobs::compare_jobs(self, staged, captures, settle_seconds, report);
    }
}

/// KDE's own dialog, in our process. Qt has one too, which shows where the platform theme is
/// not found; it words its fields otherwise ("File name:", "Files of type:").
/// What a box is titled that is about this archive, or about one without a name.
pub(super) fn title_about_worked_on(KdeTitleOfWorkedOn { named, nameless }: &KdeTitleOfWorkedOn, archive: Option<&str>) -> String {
    let title = archive.map_or_else(|| label(nameless), |archive| label(named).replace(&PlanArgument::WorkedOn.to_string(), archive));
    format!("{title} — {}", ARCHIVER.identity.display_name)
}

pub(super) fn title_of_what_was_not_done(plan: &KdePlan, operation: OperationId, archive: Option<&str>) -> String {
    let act = plan.jobs.iter().find(|job| job.operation == operation).map(|job| label(&job.act)).unwrap_or_default();
    title_about_worked_on(&plan.not_done.title, archive).replace(&PlanArgument::Act.to_string(), &act)
}

pub(super) fn compare_file_dialog(applications: &[AccessibleNode], planned: &KdeFileDialogPlan) -> ComparisonOutcome {
    const FIELD_OF_KDE_S: &str = "File type:";
    const BUTTON_OF_KDE_S_TREE: &str = "New Folder...";
    let title = format!("{} — {}", label(&planned.title), ARCHIVER.identity.display_name);
    let dialogs: Vec<&AccessibleNode> =
        applications.iter().flat_map(|application| &application.children).filter(|window| window.role == "dialog" && window.is_showing() && window.has_state("active")).collect();
    let [dialog] = dialogs[..] else {
        return ComparisonOutcome::Differs(vec![format!("the action was activated over the bus, and there are {} active dialogs on the accessibility bus", dialogs.len())]);
    };
    let mut differences = Vec::new();
    if dialog.name != title {
        differences.push(format!("the dialog should be titled “{title}”; it is titled “{}”", dialog.name));
    }
    // Before KDE Frameworks 6.27 or so (seen: 6.26), one for a folder is KDE's older `KDirSelectDialog`: a tree, without that field.
    let is_kde_s_tree = planned.mode == KdeFileDialogMode::Directory && dialog.find(|node| node.role == "button" && node.is_showing() && node.name == BUTTON_OF_KDE_S_TREE).is_some();
    if !is_kde_s_tree && dialog.find(|node| node.role == "label" && node.is_showing() && node.name == FIELD_OF_KDE_S).is_none() {
        differences.push(format!("it has no field “{FIELD_OF_KDE_S}”, so it is not KDE's file dialog, or it has no filter"));
    }
    if let Some(accept) = &planned.accept_label
        && dialog.find(|node| node.role == "button" && node.is_showing() && node.name == label(accept)).is_none()
    {
        differences.push(format!("it has no button “{}”", label(accept)));
    }
    ComparisonOutcome::of(differences, || format!("it shows KDE's file dialog titled “{title}”; its filters are KDE's words (file-dialog.png)"))
}

/// As `KFormat::formatByteSize` writes it below a kibibyte. Above, it rounds, and this does not
/// repeat how.
fn size_words(bytes: u64) -> Option<String> {
    (bytes < 1024).then(|| format!("{bytes} B"))
}

pub(super) fn label(label: &PlanLabel) -> String {
    render_label(label, ARCHIVER.phrases)
}

fn menu_title(menu: &KdeMenuPlan) -> String {
    match &menu.title {
        Some(title) => label(title),
        None => STANDARD_MENU_TITLES.iter().find(|(name, _)| *name == menu.name).map_or_else(|| format!("⟨{}⟩", menu.name), |(_, title)| (*title).to_owned()),
    }
}

fn words_of<'a>(name: &KdeActionName, words: &'a ActionWords) -> Result<&'a str, String> {
    match words.get(name.0.as_ref()) {
        Some(words) => words.as_deref().map_err(String::clone),
        None => Err(format!("`{}` is placed by the plan and is not among its actions", name.0)),
    }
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
            KdeMenuItem::Action(name) => PlannedItem { id: name.0.to_string(), name: words_of(name, words)?.to_owned() },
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

/// What the window exports, whichever app it is of.
pub(super) fn actions_on_the_bus(session: &AppSession) -> Result<Vec<String>, String> {
    let window = find_window(&session.read_capture(DBUS_DUMP)?)?;
    let answer = call(session, window.main_window(), "actions", &[])?;
    keep(session, "actions.json", &answer)?;
    let (names,): (Vec<String>,) = results_in(&answer)?;
    Ok(names)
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

    /// The app's part of `accessibility.txt` of the empty run, copied from the captures of `verify kde`. A
    /// change of what the plan has in this window wants it copied again.
    const EMPTY: &str = include_str!("seen/kde-empty.txt");

    fn compare_bars(dump: &str) -> VerifyReport {
        let checks = KdeChecks::new();
        let tree = read_dump(dump).unwrap();
        let frame = &tree.children[0];
        let (_, gui) = checks.window();
        let mut report = VerifyReport::default();
        checks.compare_menu_bar(frame.find(|node| node.role == "menu bar").unwrap(), &checks.action_words(), gui, "empty", &mut report);
        report.compared("empty", "toolbar", checks.compare_tool_bar(frame, &gui.tool_bars[0], &checks.action_words(), false));
        report
    }

    #[test]
    fn a_window_with_the_emitted_rc_agrees_with_the_plan() {
        let report = compare_bars(EMPTY);
        assert_eq!(report.comparisons.len(), 8, "{report}");
        assert!(report.is_success(), "{report}");
    }

    #[test]
    fn a_menu_without_an_entry_and_a_line_too_many_are_said() {
        let without_close = EMPTY.replace("          menu item \"Close\" keys='Ctrl+W' [not-showing] (Press) @4,67 190x29\n", "");
        let said = compare_bars(&without_close).to_string();
        assert!(said.contains("the plan places `file_close` in the menu “File”; the accessibility tree has no entry named “Close” there"), "{said}");
        assert!(!said.contains("an entry named “(line)”"), "both lines are planned: {said}");

        let said = compare_bars(&EMPTY.replace("menu item \"Edit\"", "menu item \"Elsewhere\"")).to_string();
        assert!(said.contains("the plan places `edit` in the menu bar") && said.contains("“Elsewhere”, which the plan does not place there"), "{said}");
    }

    #[test]
    fn an_action_that_kde_has_no_words_for_costs_only_the_menu_it_is_in() {
        let checks = KdeChecks::new();
        let tree = read_dump(EMPTY).unwrap();
        let mut words = checks.action_words();
        words.insert("file_close".to_owned(), Err("no such object".to_owned()));
        let mut report = VerifyReport::default();
        checks.compare_menu_bar(tree.find(|node| node.role == "menu bar").unwrap(), &words, checks.window().1, "empty", &mut report);
        let said = report.to_string();
        assert!(said.contains("NOT CHECKED  [empty] the menu “File”: no such object") && said.contains("6 pass, 0 differ, 1 not checked"), "{said}");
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
    fn every_action_of_the_plan_has_its_words() {
        for (name, words) in KdeChecks::new().action_words() {
            assert!(words.is_ok(), "{name}: {words:?}");
        }
    }

    #[test]
    fn a_menu_the_plan_does_not_title_has_kde_s_title() {
        for menu in &*KdeChecks::new().window().1.menu_bar {
            assert!(!menu_title(menu).starts_with('⟨'), "STANDARD_MENU_TITLES lacks {}", menu.name);
        }
    }
}
