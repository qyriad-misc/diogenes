//! The running GNOME app against `plans/gnome/plan.rs`.
//!
//! What each comparison can and cannot see is in
//! `docs/research/plan-against-accessibility.md`.

use std::collections::BTreeMap;
use std::path::Path;

use archiver_definition::{ARCHIVER, ArchiverOperation};
use archiver_definition::ids::COLUMN_SIZE;
use archiver_idiom::GNOME_OVERRIDES;
use diogenes_idiom_gnome::{GnomeIdiomRules, resolve_gnome};
use diogenes_plan::gnome::{
    GnomeAccelerator, GnomeActionEffect, GnomeActionGroup, GnomeActionName, GnomeAlertAnswer, GnomeCatalogAction, GnomeCollectionExtent, GnomeColumnViewPlan, GnomeCommand, GnomeFileDialogPlan, GnomeFileFilter, GnomeGatheringStep, GnomeHeaderControl,
    GnomeHeaderItem, GnomeJobAnswer, GnomeMenuEntry, GnomeMenuPlan, GnomePartRealisation, GnomePlan, GnomePlanCondition,
    GnomeStatusPagePlan, GnomeWhenDisabled, GnomeWindowPlan, GnomeWindowTitle,
};
use diogenes_plan::{PlanArgument, PlanLabel, render_label, render_message};
use diogenes_ui_model::{ActionId, ContentsDoubt, JobCircumstance};
use serde::Deserialize;

use crate::stage::StagedProduct;

use super::accessibility::{AccessibleNode, read_applications};
use super::against_plan::Situation;
use super::doubt::DoubtWords;
use super::going_ahead::{self, GoAheadAbout, GoAheadShown};
use super::refusals::{RefusalShown, RefusedThings};
use super::report::{ComparisonOutcome, PlannedItem, VerifyReport, differences_in_order, quoted_list};
use super::screenshot::WindowFrameKind;
use super::session::AppSession;
use super::{
    BusObject, DesktopChecks, ExportedAction, PlannedAction, Scenario, SessionNoise, ShownRow, call, can_be_invoked_in, compare_exported_actions, compare_gone, compare_picture, compare_rows,
    dumped_tree, keep, results_in,
};

/// The accessible name and description libadwaita gives the window's own close button.
pub(super) const CLOSE_BUTTON: (&str, &str) = ("Close", "Close the window");

/// Why GTK complains of a widget's size when an `AdwAlertDialog` is shown.
const MEASURED_ALERT: &str = "libadwaita 1.10.0 lays its alert dialogs out so that GTK 4.24.1 says this of one with nothing but a heading, a body and buttons (docs/research/gnome.md §10)";

#[derive(Debug)]
pub struct GnomeChecks {
    plan: GnomePlan,
}

impl GnomeChecks {
    /// The plan is resolved here and not taken from `archiver-plans`, on which `xtask` may
    /// not depend (0001 D3.5). Staging has just run `plan --check`, so it is the same.
    pub fn new() -> Self {
        Self { plan: resolve_gnome(&ARCHIVER, &GnomeIdiomRules::STANDARD, GNOME_OVERRIDES).plan }
    }

    /// The window that shows in both scenarios.
    pub(super) fn window(&self) -> &GnomeWindowPlan {
        self.plan.windows.iter().find(|window| window.scene == self.plan.empty_start.window).expect("plan --check: an empty start shows a window that is planned")
    }

    pub(super) fn plan(&self) -> &GnomePlan {
        &self.plan
    }

    /// What the button for jobs is called.
    pub(super) fn jobs_button(&self) -> Result<String, String> {
        let bar = &self.window().header_bar;
        let button = bar.start.iter().chain(&*bar.end).find(|item| item.control == GnomeHeaderControl::JobsButton);
        Ok(label(&button.ok_or("the plan has no button for jobs in the header bar")?.tooltip))
    }

    fn command(&self, command: GnomeCommand) -> PlannedCommand<'_> {
        match command {
            GnomeCommand::Action(name) => {
                let action = self.plan.actions.iter().find(|action| action.name == name).expect("plan --check: every command is an action of the plan");
                PlannedCommand { id: name.detailed(), label: &action.label, accelerators: &action.accelerators, role: "menu item" }
            }
            GnomeCommand::Catalog(catalog) => {
                let action = self.plan.catalog_actions.iter().find(|action| action.action == catalog).expect("plan --check: every command is an action of the plan");
                // The one of them with a state, which GTK shows as a tick.
                let role = if catalog == GnomeCatalogAction::ToggleUtilityPane { "check menu item" } else { "menu item" };
                PlannedCommand { id: action.detailed_name(), label: &action.label, accelerators: &action.accelerators, role }
            }
        }
    }

    fn menu_entry<'a>(&'a self, entry: &'a GnomeMenuEntry) -> PlannedCommand<'a> {
        match entry {
            GnomeMenuEntry::Item(item) => self.command(item.command),
            GnomeMenuEntry::Submenu(submenu) => PlannedCommand { id: "submenu".to_owned(), label: &submenu.label, accelerators: &[], role: "menu item" },
        }
    }

    fn planned_actions(&self, group: GnomeActionGroup, has_document: bool) -> Vec<PlannedAction> {
        let own = self.plan.actions.iter().filter(|action| action.name.group == group).map(|action| PlannedAction::declared(action.name.id.0.to_owned(), action.name.id, has_document));
        let catalog = self.plan.catalog_actions.iter().filter(|action| action.group == group).map(|action| match action.action {
            // A document opens at its top, and there is no way up from there.
            // And only what a search has found is anywhere else.
            GnomeCatalogAction::GoUp | GnomeCatalogAction::OpenItemLocation => PlannedAction { name: action.name.to_string(), is_enabled: Some(false) },
            // Of no document there is nothing to tell.
            GnomeCatalogAction::ToggleUtilityPane => PlannedAction { name: action.name.to_string(), is_enabled: Some(has_document) },
            // About a list, and by a column only while that is there.
            GnomeCatalogAction::SortBy(collection, column) => {
                let is_there = |view: &GnomeColumnViewPlan| view.collection == collection && view.columns.iter().any(|planned| planned.column == column && planned.initially_visible);
                let is_there = self.window().parts.iter().any(|part| matches!(&part.realised_as, GnomePartRealisation::ColumnView(view) if is_there(view)));
                PlannedAction { name: action.name.to_string(), is_enabled: Some(has_document && is_there) }
            }
            GnomeCatalogAction::SortDirection(..) | GnomeCatalogAction::ChooseColumns(_) => PlannedAction { name: action.name.to_string(), is_enabled: Some(has_document) },
            _ => PlannedAction::of_the_catalog(action.name.to_string()),
        });
        // Several commands may be one action, each with a target of its own.
        let mut planned: Vec<PlannedAction> = Vec::new();
        for action in own.chain(catalog) {
            if !planned.contains(&action) {
                planned.push(action);
            }
        }
        planned
    }

    /// Where GTK exports a group.
    pub(super) fn path_of(&self, group: GnomeActionGroup) -> String {
        let application = self.plan.automation.object_path.as_ref();
        // GTK counts the windows of an application from 1.
        match group {
            GnomeActionGroup::App => application.to_owned(),
            GnomeActionGroup::Win => format!("{application}/window/1"),
        }
    }

    pub(super) fn activate(&self, session: &AppSession, action: GnomeActionName) -> Result<(), String> {
        self.activate_named(session, action.group, action.id.0)
    }

    pub(super) fn activate_named(&self, session: &AppSession, group: GnomeActionGroup, name: &str) -> Result<(), String> {
        let object = BusObject { bus_name: ARCHIVER.identity.id, path: &self.path_of(group), interface: "org.gtk.Actions" };
        // No parameter, and nothing about the platform.
        call(session, object, "Activate", &["sava{sv}", name, "0", "0"]).map(drop)
    }

    /// Which of the window's actions can be used now, by their names in it.
    pub(super) fn can_be_used(&self, session: &AppSession) -> Result<BTreeMap<String, bool>, String> {
        let object = BusObject { bus_name: ARCHIVER.identity.id, path: &self.path_of(GnomeActionGroup::Win), interface: "org.gtk.Actions" };
        let (described,): (BTreeMap<String, (bool, serde_json::Value, serde_json::Value)>,) = results_in(&call(session, object, "DescribeAll", &[])?)?;
        Ok(described.into_iter().map(|(name, (is_enabled, ..))| (name, is_enabled)).collect())
    }

    fn compare_actions(&self, session: &AppSession, scenario: &Scenario, group: GnomeActionGroup) -> Result<ComparisonOutcome, String> {
        /// Whether it is enabled, the type of its parameter, and its state.
        type Description = (bool, serde_json::Value, serde_json::Value);

        let path = self.path_of(group);
        let answer = call(session, BusObject { bus_name: ARCHIVER.identity.id, path: &path, interface: "org.gtk.Actions" }, "DescribeAll", &[])?;
        keep(session, &format!("actions-{group:?}.json").to_lowercase(), &answer)?;
        let (described,): (BTreeMap<String, Description>,) = results_in(&answer)?;
        let exported: Vec<ExportedAction> = described.into_iter().map(|(name, (is_enabled, ..))| ExportedAction { name, is_enabled }).collect();
        Ok(compare_exported_actions(&self.planned_actions(group, scenario.document.is_some()), &exported, &path))
    }

    /// Without a document nothing has been asked of the app yet, so there can be no jobs.
    fn compare_header_bar(&self, frame: &AccessibleNode, title: &str, has_document: bool) -> Result<[(&'static str, ComparisonOutcome); 2], String> {
        let bar = header_bar(frame, title)?;
        let plan = &self.window().header_bar;
        let (start, end) = split_at_title(bar, title);

        let compare = |place: &str, planned: Vec<&GnomeHeaderItem>, found: Vec<String>| {
            let mut absent = Vec::new();
            let expected: Vec<PlannedItem> = planned
                .into_iter()
                .filter_map(|item| {
                    let named = PlannedItem { id: control_id(&item.control), name: label(&item.tooltip) };
                    let is_for_jobs = item.control == GnomeHeaderControl::JobsButton;
                    // `None`: the app decides whether it is enabled.
                    let is_enabled = match item.control {
                        GnomeHeaderControl::ActionButton(action) => PlannedAction::declared(String::new(), action.id, has_document).is_enabled,
                        _ => Some(true),
                    };
                    let goes = item.when_disabled == GnomeWhenDisabled::Hidden;
                    if (is_for_jobs && !has_document) || (goes && is_enabled == Some(false)) {
                        absent.push(named.name);
                        return None;
                    }
                    let may_be_absent = is_for_jobs || item.shown_when != GnomePlanCondition::Always || (goes && is_enabled.is_none());
                    if may_be_absent && !found.contains(&named.name) {
                        absent.push(named.name);
                        return None;
                    }
                    Some(named)
                })
                .collect();
            ComparisonOutcome::of(differences_in_order(place, "button", &expected, &found), || {
                let waiting = if absent.is_empty() { String::new() } else { format!("; {} is planned for when it has something to show, and is not there", quoted_list(&absent)) };
                format!("buttons {}{waiting}", quoted_list(&found))
            })
        };
        // The plan counts both ends from outside, and an eye reads from the left.
        Ok([
            ("header bar, start", compare("the header bar at start", plan.start.iter().collect(), start)),
            ("header bar, end", compare("the header bar at end", plan.end.iter().rev().collect(), end)),
        ])
    }

    fn compare_primary_menu(&self, session: &AppSession, menu: &GnomeMenuPlan, button: &str) -> Result<ComparisonOutcome, String> {
        session.press("toggle button", button).map_err(|problem| format!("the menu could not be opened: {problem}"))?;
        session.capture_again("primary-menu.png", "primary-menu-accessibility.txt")?;
        let listed = session.ask(&["python3", "-c", include_str!("menu-items.py")])?;
        keep(session, "primary-menu.json", &listed)?;
        let rows: Vec<GtkMenuRow> = serde_json::from_str(&listed).map_err(|error| format!("menu-items.py printed something else than it should: {error}"))?;

        let mut planned: Vec<Option<PlannedCommand>> = Vec::new();
        for section in &*menu.sections {
            if !planned.is_empty() {
                planned.push(None);
            }
            planned.extend(section.items.iter().map(|entry| Some(self.menu_entry(entry))));
        }
        compare_menu(&planned, &rows)
    }

    fn placeholders(&self) -> impl Iterator<Item = &GnomeStatusPagePlan> {
        self.window().parts.iter().filter_map(|part| match &part.realised_as {
            GnomePartRealisation::StatusPage(page) => Some(page),
            _ => None,
        })
    }

    fn compare_placeholder(&self, frame: &AccessibleNode, page: &GnomeStatusPagePlan) -> ComparisonOutcome {
        let title = label(&page.title);
        let Some(shown) = frame.find(|node| node.is_showing() && node.role == "grouping" && node.name == title) else {
            return ComparisonOutcome::Differs(vec![format!("the plan shows a page titled “{title}” here; the accessibility tree has none")]);
        };
        let mut planned = vec![PlannedItem { id: "title".to_owned(), name: title }];
        if let Some(description) = &page.description {
            planned.push(PlannedItem { id: "description".to_owned(), name: render_message(description, ARCHIVER.messages) });
        }
        if let Some(button) = &page.button {
            let command = self.command(GnomeCommand::Action(button.action));
            planned.push(PlannedItem { id: command.id.clone(), name: label(command.label) });
        }
        let found: Vec<String> = shown.walk().filter(|node| node.role == "label" && node.is_showing()).map(|node| node.name.clone()).collect();
        ComparisonOutcome::of(differences_in_order("the page shown while nothing is open", "text", &planned, &found), || quoted_list(&found))
    }

    fn compare_list(&self, frame: &AccessibleNode, report: &mut VerifyReport, scenario: &Scenario) {
        for part in &*self.window().parts {
            let GnomePartRealisation::ColumnView(view) = &part.realised_as else { continue };
            let table = frame.find(|node| node.role == "tree table" && node.is_showing());

            let planned: Vec<PlannedItem> = view
                .columns
                .iter()
                .filter(|column| column.initially_visible)
                .map(|column| PlannedItem { id: column.column.0.to_owned(), name: label(&column.title) })
                .collect();
            let no_table = || format!("the plan shows `{}` as a column view; the accessibility tree has no tree table", part.part.0);
            report.compared(
                scenario.name,
                "columns",
                Ok(match table.and_then(|table| table.children.iter().find(|row| row.role == "table row")) {
                    None => ComparisonOutcome::Differs(vec![no_table()]),
                    Some(header) => {
                        let found: Vec<String> = header.children.iter().map(|cell| cell.name.clone()).collect();
                        ComparisonOutcome::of(differences_in_order("the list's header", "column", &planned, &found), || quoted_list(&found))
                    }
                }),
            );
            let shown = match table.and_then(|table| table.children.iter().find(|child| child.role == "list")) {
                None => Err(no_table()),
                Some(list) => Ok(list),
            };
            let size_column = view.columns.iter().filter(|column| column.initially_visible).position(|column| column.column == COLUMN_SIZE);
            let rows = |list: &AccessibleNode| {
                let row = |row: &AccessibleNode| ShownRow {
                    name: row.name.clone(),
                    size: size_column.map(|at| row.children.iter().filter(|cell| cell.role == "table cell").nth(at).map_or_else(String::new, |cell| cell.name.clone())),
                };
                list.children.iter().filter(|child| child.role == "table row").map(row).collect()
            };
            report.compared(scenario.name, "rows", compare_rows(scenario, view.shows == GnomeCollectionExtent::OneFolder, shown, rows, size_words));
        }
    }
}

impl DesktopChecks for GnomeChecks {
    fn desktop(&self) -> &'static str {
        "gnome"
    }

    fn by_eye(&self) -> &'static [&'static str] {
        &[
            "icons: which picture each control and row has. The tree has no icon's name",
            "the words of the primary menu's items, which GTK gives no accessible name (primary-menu.png)",
            "the page’s suggested button being blue, column widths and alignment, and all other looks",
        ]
    }

    fn out_of_reach(&self) -> &'static [&'static str] {
        &[
            "what is in the About dialog: it is looked through for made-up words, and the plan does not say what it has",
            "the page for an archive that cannot be read: no run has one",
            "a job's question for a password, and the job of a document that has closed while another is open",
            "the menu of the list's header, whose items have neither names nor keys in the tree",
            "what each entry's time is, and which keys do what outside the menus and the dialog of shortcuts",
        ]
    }

    fn session_noise(&self) -> &'static [SessionNoise] {
        &[
            SessionNoise {
                holds: "unable to send notifications through org.freedesktop.Notifications",
                because: "GLib says so where there is no notification server, as in this session unless a run brings one",
            },
            SessionNoise {
                holds: "config/gtk-3.0/bookmarks': ",
                because: "GTK's own folder dialog looks for the bookmarks of a person who has saved none, as nobody has in this session",
            },
            SessionNoise { holds: "Widget reports min ", because: MEASURED_ALERT },
            SessionNoise { holds: "Trying to measure GtkLabel", because: MEASURED_ALERT },
        ]
    }

    fn words_of_doubt(&self) -> Result<DoubtWords, String> {
        let parts = || self.window().parts.iter().map(|part| &part.realised_as);
        let unreadable = parts().find_map(|part| if let GnomePartRealisation::Unreadable(planned) = part { Some(planned) } else { None });
        let in_doubt = parts().find_map(|part| if let GnomePartRealisation::InDoubt(planned) = part { Some(planned) } else { None });
        let (unreadable, in_doubt) = unreadable.zip(in_doubt).ok_or("the plan has no part for an archive that cannot be read, or none for one in doubt")?;
        let way_past = unreadable.way_past.as_ref().ok_or("the plan has no way past a refusal")?;
        let told = |doubt| render_message(in_doubt.message(doubt), ARCHIVER.messages);
        Ok(DoubtWords {
            refused: label(&unreadable.title),
            way_past: label(self.command(GnomeCommand::Action(way_past.action)).label),
            described_in_more_than_one_way: told(ContentsDoubt::DescribedInMoreThanOneWay),
            opened_though_damaged: told(ContentsDoubt::OpenedThoughDamaged),
        })
    }

    fn example_that_refuses(&self) -> (&'static str, &'static str) {
        ("archiver-gnome", "refusing_gnome")
    }

    fn example_where_disks_seek(&self) -> (&'static str, &'static str) {
        ("archiver-gnome", "seeking_gnome")
    }

    fn compare_waits(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, where_disks_seek: &Path, report: &mut VerifyReport) {
        super::gnome_waits::compare_waits(self, staged, captures, settle_seconds, where_disks_seek, report);
    }

    fn extract_selection_here(&self, session: &AppSession) -> Result<(), String> {
        super::gnome_jobs::extract(self, session)
    }

    fn refusal_shown(&self, RefusedThings { operation, things }: &RefusedThings) -> RefusalShown {
        let plan = &self.plan().refusals;
        let act = self.plan().jobs.iter().find(|job| job.operation == *operation).map(|job| label(&job.act)).unwrap_or_default();
        let (heading, body) = match &things[..] {
            [(Some(archive), message)] => (label(&plan.one).replace(&PlanArgument::WorkedOn.to_string(), archive), message.clone()),
            [(None, message)] => (label(&plan.same_operation), message.clone()),
            several => {
                let line = |(archive, message): &(Option<String>, String)| match archive {
                    Some(archive) => label(&plan.line).replace(&PlanArgument::Name.to_string(), archive).replace(&PlanArgument::Message.to_string(), message),
                    None => message.clone(),
                };
                let shown = several.len().min(plan.lines as usize);
                let more = render_message(&plan.more, ARCHIVER.messages).replace(&PlanArgument::Count.to_string(), &(several.len() - shown).to_string());
                (label(&plan.same_operation), several[..shown].iter().map(line).chain((several.len() > shown).then_some(more)).collect::<Vec<_>>().join("\n\n"))
            }
        };
        let heading = heading.replace(&PlanArgument::Act.to_string(), &act);
        // The dump writes a line break so.
        let holds = vec![("label", heading.clone()), ("label", body.replace('\n', "⏎"))];
        RefusalShown { role: "alert", name: heading, holds, button: label(&plan.close) }
    }

    fn go_ahead_shown(&self, about: GoAheadAbout) -> Result<GoAheadShown, String> {
        let plan = &self.plan().job_questions.go_ahead;
        let extraction = self.plan().jobs.iter().find(|job| job.operation == ArchiverOperation::Extract.id()).ok_or("the plan has no job that extracts")?;
        let go_on = extraction.go_on.as_ref().map(label).ok_or("the plan does not say what going on with an extraction is called")?;
        let response = |answer| plan.dialog.responses.iter().find(|response| response.answer == GnomeAlertAnswer::AnswerJob(answer)).map(|response| label(&response.label)).ok_or_else(|| format!("the plan has no button that answers {answer:?}"));
        let (heading, body) = match about {
            GoAheadAbout::ManyFolders => (&plan.dialog.heading, plan.dialog.body.as_ref().ok_or("the plan's question has no body")?),
            GoAheadAbout::TooFewBytes => (&plan.lacks_bytes.heading, &plan.lacks_bytes.body),
        };
        Ok(GoAheadShown {
            heading: ("label", going_ahead::filled(&label(heading))),
            says: going_ahead::with_the_job_above(&label(&plan.about), &label(&extraction.activity), &render_message(body, ARCHIVER.messages)),
            cancel: response(GnomeJobAnswer::StopJob)?,
            proceed: response(GnomeJobAnswer::GoAhead)?.replace(&PlanArgument::GoOn.to_string(), &go_on),
        })
    }

    fn making_folders_shown(&self) -> [String; 2] {
        going_ahead::before_and_between(&label(&self.plan().job_presentation.row.making_folders))
    }

    fn windows_with_jobs(&self, session: &AppSession, capture: &str) -> Result<Vec<AccessibleNode>, String> {
        super::gnome_jobs::show_jobs(self, session, capture)
    }

    fn compare_job_line(&self, windows: &[AccessibleNode], at: usize, job: &'static [JobCircumstance], report: &mut VerifyReport) -> Result<ComparisonOutcome, String> {
        super::against_plan_gnome::compare_job_line(self, windows, at, job, report)
    }

    fn compare_the_window(&self, session: &AppSession, scenario: &'static str, capture: &str, now: &Situation, report: &mut VerifyReport) {
        super::against_plan_gnome::compare_the_window(self, session, scenario, capture, now, report);
    }

    fn stop_the_only_job(&self, session: &AppSession, capture: &str) -> Result<(), String> {
        super::gnome_jobs::show_jobs(self, session, capture)?;
        session.press("button", &label(&self.plan().job_presentation.row.cancel))
    }

    fn opens_files(&self, _session: &AppSession) -> Result<(String, String), String> {
        Ok((ARCHIVER.identity.id.to_owned(), format!("/{}", ARCHIVER.identity.id.replace('.', "/"))))
    }

    fn title_of_a_failed_extraction(&self, archive: &str) -> String {
        super::gnome_jobs::in_words_of(self, &self.plan().job_presentation.ended.failed, archive)
    }

    fn compare_lists(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
        super::gnome_list::compare_lists(self, staged, captures, settle_seconds, report);
    }

    fn compare_jobs(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
        super::gnome_jobs::compare_jobs(self, staged, captures, settle_seconds, report);
    }

    fn compare_whole_plan(&self, staged: &StagedProduct, captures: &Path, settle_seconds: u32, since: std::time::SystemTime, report: &mut VerifyReport) {
        super::against_plan_gnome::compare_whole_plan(self, staged, captures, settle_seconds, since, report);
    }

    fn compare(&self, session: &AppSession, scenario: &Scenario, report: &mut VerifyReport) {
        report.compared(scenario.name, "actions in app.", self.compare_actions(session, scenario, GnomeActionGroup::App));
        report.compared(scenario.name, "actions in win.", self.compare_actions(session, scenario, GnomeActionGroup::Win));

        let window = self.window();
        let title = match &window.header_bar.title {
            GnomeWindowTitle::DocumentElseApplication => scenario.document.clone().unwrap_or_else(|| ARCHIVER.identity.display_name.to_owned()),
            GnomeWindowTitle::Fixed(fixed) | GnomeWindowTitle::OverTheDocument { title: fixed, .. } => label(fixed),
        };

        let tree = match dumped_tree(session) {
            Ok(tree) => tree,
            Err(problem) => {
                for subject in ["window", "header bar", "primary menu", "content"] {
                    report.compared(scenario.name, subject, Err(problem.clone()));
                }
                return;
            }
        };
        let frames: Vec<&AccessibleNode> = tree.children.iter().filter(|child| child.role == "frame").collect();
        let [frame] = frames[..] else {
            let names: Vec<String> = frames.iter().map(|frame| frame.name.clone()).collect();
            report.compared(scenario.name, "window", Ok(ComparisonOutcome::Differs(vec![format!("the plan shows one window; there are {}: {}", names.len(), quoted_list(&names))])));
            return;
        };

        let mut differences = Vec::new();
        if frame.name != title {
            differences.push(format!("the plan titles the window “{title}”; it is titled “{}”", frame.name));
        }
        let planned_size = (window.default_width as i32, window.default_height as i32);
        match frame.extents.map(|extents| (extents.width, extents.height)) {
            Some(size) if size == planned_size => {}
            size => differences.push(format!("the plan opens it at {planned_size:?}; it is {size:?}")),
        }
        report.compared(scenario.name, "window", Ok(ComparisonOutcome::of(differences, || format!("titled “{title}”, {} × {}", planned_size.0, planned_size.1))));

        report.compared(scenario.name, "screenshot", compare_picture(session, frame, WindowFrameKind::DrawnByTheApp));

        match self.compare_header_bar(frame, &title, scenario.document.is_some()) {
            Ok(ends) => ends.into_iter().for_each(|(subject, outcome)| report.compared(scenario.name, subject, Ok(outcome))),
            Err(problem) => report.compared(scenario.name, "header bar", Err(problem)),
        }

        if scenario.document.is_some() {
            for page in self.placeholders() {
                let title = label(&page.title);
                report.compared(scenario.name, format!("the page “{title}”"), compare_gone(frame, &title));
            }
            self.compare_list(frame, report, scenario);
        } else {
            for page in self.placeholders() {
                report.compared(scenario.name, format!("the page “{}”", label(&page.title)), Ok(self.compare_placeholder(frame, page)));
            }
        }

        // Last, since it changes what is on the screen.
        let button = window.header_bar.start.iter().chain(&*window.header_bar.end).find(|item| item.control == GnomeHeaderControl::PrimaryMenuButton);
        if let (Some(menu), Some(button)) = (&window.primary_menu, button) {
            report.compared(scenario.name, "primary menu", self.compare_primary_menu(session, menu, &label(&button.tooltip)));
        }
    }

    fn what_gathers(&self) -> Vec<(ActionId, Option<String>)> {
        let first = |steps: &[GnomeGatheringStep]| match steps.first() {
            Some(GnomeGatheringStep::FileDialog(_)) => None,
            other => Some(format!("{other:?}").split(['(', '{', ' ']).next().unwrap_or_default().to_owned()),
        };
        self.plan.gathering.iter().map(|gathering| (gathering.action, first(&gathering.steps))).collect()
    }

    fn compare_file_dialogs(&self, session: &AppSession, scenario: &Scenario, report: &mut VerifyReport) {
        for gathering in &*self.plan.gathering {
            // What is asked after the first step wants an answer to it.
            let Some(GnomeGatheringStep::FileDialog(dialog)) = gathering.steps.first() else { continue };
            let action = self.plan.actions.iter().find(|action| action.name.id == gathering.action).expect("plan --check: what gathers is an action of the plan").name;
            if !can_be_invoked_in(scenario, action.id) {
                continue;
            }
            let outcome = self.activate(session, action).and_then(|()| {
                session.capture_everything("file-dialog.png", "file-dialog-accessibility.txt")?;
                compare_file_dialog(&read_applications(&session.read_capture("file-dialog-accessibility.txt")?)?, dialog)
            });
            report.compared(scenario.name, format!("the file dialog of `{}`", action.detailed()), outcome);
        }
    }

    fn ask_to_quit(&self, session: &AppSession) -> Result<(), String> {
        let quits = self.plan.actions.iter().find(|action| action.effect == GnomeActionEffect::CloseEveryWindow).ok_or("the plan has no action that quits")?;
        self.activate(session, quits.name)
    }
}

/// A `GtkFileDialog` is shown by the desktop portal, whose process has nothing of ours but
/// the words that the plan gave it.
fn compare_file_dialog(applications: &[AccessibleNode], planned: &GnomeFileDialogPlan) -> Result<ComparisonOutcome, String> {
    let title = label(&planned.title);
    let choosers: Vec<&AccessibleNode> = applications.iter().flat_map(|application| &application.children).filter(|window| window.role == "file chooser" && window.is_showing()).collect();
    let [chooser] = choosers[..] else {
        return Ok(ComparisonOutcome::Differs(vec![format!("the action was activated over the bus, and there are {} file choosers on the accessibility bus", choosers.len())]));
    };
    let mut differences = Vec::new();
    if chooser.name != title {
        differences.push(format!("the plan titles the dialog “{title}”; it is titled “{}”", chooser.name));
    }
    let mut wanted = vec![("button", label(&planned.accept_label))];
    if let GnomeFileFilter::Documents { label: documents, all_files_label, .. } = &planned.offers {
        wanted.extend([("combo box", label(documents)), ("combo box", label(all_files_label))]);
    }
    for (role, name) in &wanted {
        let is_there = chooser.walk().any(|node| node.role == *role && node.is_showing() && node.walk().any(|part| part.name == *name));
        if !is_there {
            differences.push(format!("the plan gives the dialog a {role} that says “{name}”; it has none"));
        }
    }
    Ok(ComparisonOutcome::of(differences, || {
        let has: Vec<String> = wanted.iter().map(|(role, name)| format!("a {role} “{name}”")).collect();
        format!("activated over the bus, it shows a file chooser titled “{title}” with {}", has.join(" and "))
    }))
}

/// As `g_format_size` writes it below a thousand bytes. Above, it rounds, and this does not
/// repeat how.
fn size_words(bytes: u64) -> Option<String> {
    match bytes {
        1 => Some("1 byte".to_owned()),
        0..1000 => Some(format!("{bytes} bytes")),
        _ => None,
    }
}

pub(super) fn label(label: &PlanLabel) -> String {
    render_label(label, ARCHIVER.phrases)
}

fn control_id(control: &GnomeHeaderControl) -> String {
    match control {
        GnomeHeaderControl::ActionButton(action) | GnomeHeaderControl::SearchToggle { action, .. } => action.detailed(),
        GnomeHeaderControl::PrimaryMenuButton => "PrimaryMenuButton".to_owned(),
        GnomeHeaderControl::JobsButton => "JobsButton".to_owned(),
    }
}

/// GTK gives an `AdwHeaderBar` no role of its own. What makes it one is what is in it:
/// the window's title and the window's close button.
fn header_bar<'a>(frame: &'a AccessibleNode, title: &str) -> Result<&'a AccessibleNode, String> {
    frame.smallest_holding(&is_close_button, &|node| is_title(node, title)).ok_or_else(|| {
        format!("no header bar could be made out: nothing in the accessibility tree holds both a label “{title}” and a button “{}” described “{}”", CLOSE_BUTTON.0, CLOSE_BUTTON.1)
    })
}

fn is_close_button(node: &AccessibleNode) -> bool {
    is_button(node) && (node.name.as_str(), node.description.as_str()) == CLOSE_BUTTON
}

/// The label that has it, or the path that stands in its place while a document is open, whose first button is called so.
fn is_title(node: &AccessibleNode, title: &str) -> bool {
    match node.role.as_str() {
        "label" => node.name == title,
        super::gnome_list::PATH => !node.name.is_empty() && node.walk().any(|step| step.role == "button" && step.name == title),
        _ => false,
    }
}

fn is_button(node: &AccessibleNode) -> bool {
    matches!(node.role.as_str(), "button" | "toggle button")
}

/// The names of the buttons before and after the title, without the window's own.
fn split_at_title(bar: &AccessibleNode, title: &str) -> (Vec<String>, Vec<String>) {
    /// A `GtkMenuButton` is a button with a toggle button in it, both of one name, and
    /// anything in a button is part of its face: so nothing below a button is looked at.
    fn collect<'a>(node: &'a AccessibleNode, title: &str, found: &mut Vec<&'a AccessibleNode>) {
        if !node.is_showing() {
            return;
        }
        if is_button(node) || is_title(node, title) {
            found.push(node);
            return;
        }
        node.children.iter().for_each(|child| collect(child, title, found));
    }
    let mut found = Vec::new();
    collect(bar, title, &mut found);
    // By where they stand, since that is what a person sees; the tree has the same order.
    found.sort_by_key(|node| node.extents.map_or(i32::MAX, |extents| extents.x));

    let at = found.iter().position(|node| is_title(node, title)).unwrap_or(found.len());
    let names = |nodes: &[&AccessibleNode]| nodes.iter().filter(|node| is_button(node) && !is_close_button(node)).map(|node| node.name.clone()).collect();
    (names(&found[..at]), names(&found[at..]))
}

/// A command, wherever the plan declares it.
#[derive(Debug)]
struct PlannedCommand<'a> {
    id: String,
    label: &'a PlanLabel,
    accelerators: &'a [GnomeAccelerator],
    /// What GTK makes of it in a menu.
    role: &'static str,
}

/// What `menu-items.py` prints for each row of an open menu.
#[derive(Debug, Clone, Deserialize)]
struct GtkMenuRow {
    role: String,
    name: String,
    keys: String,
}

/// An open menu against a planned one, of which `None` is a line between sections.
///
/// GTK 4.24 gives an item of a popover menu no accessible name. What it does say is the
/// item's keys, access key included; the plan gives each item of a menu an access key of
/// its own, so the keys tell which item it is.
fn compare_menu(planned: &[Option<PlannedCommand>], rows: &[GtkMenuRow]) -> Result<ComparisonOutcome, String> {
    let shown = |row: &GtkMenuRow| match row {
        GtkMenuRow { role, .. } if role == "separator" => "a line".to_owned(),
        GtkMenuRow { name, keys, .. } if name.is_empty() => format!("an item without a name, with the keys “{keys}”"),
        GtkMenuRow { name, .. } => format!("“{name}”"),
    };
    if planned.len() != rows.len() {
        let wanted: Vec<String> = planned.iter().map(|row| row.as_ref().map_or("a line".to_owned(), |command| format!("“{}”", label(command.label)))).collect();
        return Ok(ComparisonOutcome::Differs(vec![format!(
            "the plan has {} there; the open menu has {}",
            wanted.join(", "),
            rows.iter().map(shown).collect::<Vec<_>>().join(", ")
        )]));
    }

    let mut differences = Vec::new();
    let mut nameless = 0;
    for (position, (planned, row)) in planned.iter().zip(rows).enumerate() {
        let position = position + 1;
        let Some(command) = planned else {
            if row.role != "separator" {
                differences.push(format!("the plan has a line at place {position} of the menu; there is {}", shown(row)));
            }
            continue;
        };
        let name = label(command.label);
        if row.role != command.role {
            differences.push(format!("the plan places `{}` (“{name}”) at place {position} of the menu; there is {}", command.id, shown(row)));
            continue;
        }
        if !row.name.is_empty() {
            if row.name != name {
                differences.push(format!("the plan places `{}` at place {position} of the menu and calls it “{name}”; there is “{}”", command.id, row.name));
            }
            continue;
        }
        nameless += 1;
        let keys = keys_as_gtk_says_them(command)
            .ok_or_else(|| format!("GTK gives the item at place {position} no name, and `{}` has no keys that this can compare instead", command.id))?;
        if row.keys != keys {
            differences.push(format!("the plan places `{}` at place {position} of the menu, with the keys “{keys}”; there is an item with the keys “{}”", command.id, row.keys));
        }
    }
    Ok(ComparisonOutcome::of(differences, || {
        let order = planned.iter().map(|row| row.as_ref().map_or("|", |command| command.id.as_str())).collect::<Vec<_>>().join(" ");
        let caveat = if nameless == 0 { "" } else { " (known by their keys: GTK gives the items of a menu no accessible name, so read the words in primary-menu.png)" };
        format!("{order}{caveat}")
    }))
}

/// `Control+O Alt+o`: the first accelerator and the access key, as GTK writes them into the
/// `keyshortcuts` of an item. `None` for a key this does not know how GTK spells.
fn keys_as_gtk_says_them(command: &PlannedCommand) -> Option<String> {
    let access_key = format!("Alt+{}", command.label.access_key?);
    match command.accelerators.first() {
        Some(accelerator) => Some(format!("{} {access_key}", accelerator_as_gtk_says_it(accelerator)?)),
        None => Some(access_key),
    }
}

/// `Control+O`. `None` for a key this does not know how GTK spells.
pub(super) fn accelerator_as_gtk_says_it(GnomeAccelerator(accelerator): &GnomeAccelerator) -> Option<String> {
    let mut said = String::new();
    let mut rest = accelerator.as_ref();
    while let Some((modifier, after)) = rest.strip_prefix('<').and_then(|rest| rest.split_once('>')) {
        said += match modifier {
            "Control" => "Control+",
            "Shift" => "Shift+",
            "Alt" => "Alt+",
            _ => return None,
        };
        rest = after;
    }
    said += &match rest {
        "question" => "?".to_owned(),
        "comma" => ",".to_owned(),
        "Return" => "Enter".to_owned(),
        "Up" => "Up".to_owned(),
        letter if letter.len() == 1 => letter.to_uppercase(),
        function if function.strip_prefix('F').is_some_and(|number| number.parse::<u8>().is_ok()) => function.to_owned(),
        _ => return None,
    };
    Some(said)
}

#[cfg(test)]
mod tests {
    use super::super::accessibility::read_dump;
    use super::*;

    // `accessibility.txt` of both runs, copied from the captures of `verify gnome`. A change of
    // what the plan has in this window wants them copied again.
    const EMPTY: &str = include_str!("seen/gnome-empty.txt");
    const ARCHIVE: &str = include_str!("seen/gnome-archive.txt");

    fn header_of(dump: &str, title: &str) -> [(&'static str, ComparisonOutcome); 2] {
        let tree = read_dump(dump).unwrap();
        GnomeChecks::new().compare_header_bar(&tree.children[0], title, title != "Diogenes").unwrap()
    }

    #[test]
    fn a_dump_of_the_real_window_agrees_with_the_plan() {
        for (dump, title) in [(EMPTY, "Diogenes"), (ARCHIVE, "plain.zip")] {
            for (subject, outcome) in header_of(dump, title) {
                assert!(matches!(outcome, ComparisonOutcome::Pass(_)), "{subject}: {outcome:?}");
            }
        }
        let checks = GnomeChecks::new();
        let tree = read_dump(EMPTY).unwrap();
        let outcome = checks.compare_placeholder(&tree.children[0], checks.placeholders().next().unwrap());
        assert!(matches!(outcome, ComparisonOutcome::Pass(_)), "{outcome:?}");
    }

    #[test]
    fn a_button_that_is_gone_or_on_the_other_side_is_said() {
        let without = EMPTY.replace("button \"Open\" [focusable]", "button \"Unlock\" [focusable]");
        let [(_, start), _] = header_of(&without, "Diogenes");
        let ComparisonOutcome::Differs(differences) = start else { panic!("{start:?}") };
        assert_eq!(
            differences[0],
            "the plan places `app.open` in the header bar at start; the accessibility tree has no button named “Open” there. It has “Unlock”"
        );
        assert!(differences[1].contains("“Unlock”, which the plan does not place there"), "{differences:?}");

        let moved = EMPTY.replace("button \"Open\" [focusable] (click) @-1,0", "button \"Open\" [focusable] (click) @700,0");
        let [(_, start), (_, end)] = header_of(&moved, "Diogenes");
        assert!(matches!((&start, &end), (ComparisonOutcome::Differs(_), ComparisonOutcome::Differs(_))), "{start:?} {end:?}");
    }

    /// As `menu-items.py` printed it on 2026-12-27 with GTK 4.24.1.
    const MENU: &str = r#"[{"role": "menu item", "name": "", "keys": "Control+N Alt+n"}, {"role": "menu item", "name": "", "keys": "Control+O Alt+o"}, {"role": "separator", "name": "", "keys": ""},
        {"role": "menu item", "name": "", "keys": "Control+E Alt+e"}, {"role": "menu item", "name": "", "keys": "Control+F Alt+s"}, {"role": "menu item", "name": "", "keys": "Alt+Enter Alt+r"}, {"role": "separator", "name": "", "keys": ""},
        {"role": "menu item", "name": "", "keys": "Alt+t"}, {"role": "menu item", "name": "", "keys": "Alt+v"}, {"role": "separator", "name": "", "keys": ""},
        {"role": "check menu item", "name": "", "keys": "F9 Alt+d"}, {"role": "separator", "name": "", "keys": ""},
        {"role": "menu item", "name": "", "keys": "Control+, Alt+p"}, {"role": "menu item", "name": "", "keys": "Control+? Alt+k"}, {"role": "menu item", "name": "", "keys": "Alt+a"}]"#;

    fn compare_with(rows: &[GtkMenuRow]) -> Result<ComparisonOutcome, String> {
        let checks = GnomeChecks::new();
        let menu = checks.window().primary_menu.as_ref().unwrap();
        let mut planned = Vec::new();
        for section in &*menu.sections {
            if !planned.is_empty() {
                planned.push(None);
            }
            planned.extend(section.items.iter().map(|entry| Some(checks.menu_entry(entry))));
        }
        compare_menu(&planned, rows)
    }

    #[test]
    fn the_items_of_a_menu_are_known_by_their_keys_while_gtk_names_none() {
        let mut rows: Vec<GtkMenuRow> = serde_json::from_str(MENU).unwrap();
        let agreed = compare_with(&rows).unwrap();
        assert!(matches!(&agreed, ComparisonOutcome::Pass(said) if said.starts_with("app.new-window app.open | win.extract-all win.find win.properties | submenu win.visible-columns | win.side-pane | app.preferences app.shortcuts app.about (known by their keys")), "{agreed:?}");

        // Should GTK name them one day, the name counts.
        rows[14].name = "Credits".to_owned();
        assert!(format!("{:?}", compare_with(&rows)).contains("calls it “About Diogenes”; there is “Credits”"));

        rows[14].name.clear();
        rows.swap(13, 14);
        assert!(format!("{:?}", compare_with(&rows)).contains("`app.shortcuts` at place 14"));
        rows.pop();
        assert!(format!("{:?}", compare_with(&rows)).contains("the open menu has"));
    }
}
