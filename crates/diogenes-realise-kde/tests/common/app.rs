//! A whole app over a synthetic definition, for the tests of windows and tabs. An app ends once
//! in a process, so each case is one: a test program starts itself for each.

#![allow(dead_code, reason = "each binary that includes this uses a part of it")]

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use diogenes_kde_toolkit::{KdeActionCollectionMethods, KdeActionMethods, KdeApplication, KdeQtParented, KdeUiThread, KdeXmlGuiWindowMethods, qt};
use diogenes_plan::kde::{
    KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeAutomationPlan, KdeEmptyStartPlan, KdeEntryFailedPlan, KdeGoAheadPlan, KdeGoAheadWords, KdeGuiItem, KdeHamburgerMenuPlan, KdeIconName, KdeJobEndMessagePlan, KdeJobEndingsPlan, KdeJobMakingFoldersWords, KdeJobPasswordPlan,
    KdeMessageBoxAnswer, KdeMessageBoxButton, KdeMessageBoxKind, KdeMessageBoxPlan, KdeMessageBoxPosition, KdeMessageBoxText,
    KdeJobQuestionCancel, KdeJobQuestionsPlan, KdeJobQueuedWords, KdeJobReportPlan, KdeJobUnit, KdeLeftoverMessagePlan, KdeLogPlan, KdeMessageType, KdeNameTakenByAFolderPlan, KdeNameTakenPlan, KdeNameTakenSource, KdeNotDonePlan, KdePlan, KdeQuitFromOutsidePlan, KdeRefusalsPlan, KdeRowInDoubtPlan, KdeSettingNotWrittenPlan, KdeSetupGuiOptions, KdeSpelledNamePlan, KdeStandardAction, KdeWindowFrame, KdeWindowPlan, KdeXmlGuiPlan, KdeTabNamesPlan, KdeTextElide, KdeTitleOfWorkedOn,
};
use diogenes_plan::{Because, PlanDigest, PlanJobLineOrder, PlanLabel, PlanMessage, PlanMessageText};
use diogenes_realise_kde::{KdeRealisedApp, realise_kde, start_kde};
use diogenes_store::testing::{RecordedApplicationCall, RecordingApplication, RecordingExecutor};
use diogenes_store::{
    AppState, DocumentId, EffectExecutor, DocumentLocation, Intent, RequestOrigin, SettingStorage, Store, StoreApplication, StoreDiagnostic, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning,
};
use diogenes_ui_model::{ActionId, AppDefinition, Platform, SceneId};

const CASE: &str = "DIOGENES_APP_TEST_CASE";

/// What a case ends with that passed, and in which an `update` was over its budget.
const WAS_SLOW: u8 = 3;
/// Which those were, for the program that started the case: a line for each, its input and what the store said. Beside the case's settings.
const SLOW_UPDATES: &str = "slow-updates";
/// How often an `update` has to be over its budget, each time that the same is done, to be believed slow (0040 item 1).
const SESSIONS_TO_JUDGE_BY: usize = 5;

pub const QUIT: ActionId = ActionId("quit");
pub const SCENE: SceneId = SceneId("browser");
pub const BECAUSE: Because = Because::Authored { reason: "a test has no definition a plan could be resolved from" };

/// As KDE's rules have them.
pub const TAB_NAMES: KdeTabNamesPlan = KdeTabNamesPlan { longest: 40, elides: KdeTextElide::Right, have_access_keys: false, because: BECAUSE };

/// Runs every case in a process of its own, with settings of its own.
pub fn run<Case: Copy>(cases: &[(&str, Case)], run_here: impl Fn(Case) -> ExitCode) -> ExitCode {
    if let Ok(asked) = std::env::var(CASE) {
        let (_, case) = cases.iter().find(|(name, _)| *name == asked).expect("this program names its own cases");
        return run_here(*case);
    }

    // KDE remembers the size of a window. Not in the files of whoever runs this.
    let all_settings = std::env::temp_dir().join(format!("diogenes-app-test-{}", std::process::id()));
    let mut all_passed = true;
    for (nth, (name, _)) in cases.iter().enumerate() {
        let outcome = run_until_judged(name, &all_settings.join(nth.to_string()));
        println!("{}  {name}", if outcome.is_ok() { "ok" } else { "FAILED" });
        if let Err(problem) = outcome {
            println!("    {problem}");
            all_passed = false;
        }
    }
    std::fs::remove_dir_all(&all_settings).expect("the directory is this test's own");
    if all_passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// For the end of a case that passed: whether every `update` in it kept its budget.
///
/// The budget goes by the clock on the wall, so a machine that is held up for a moment puts an `update` over it that is not slow. So one case
/// does not decide. Whoever started it does the same again, and only an input that is over each time fails the test.
pub fn judged_by_its_budget(store: &StoreHandle) -> ExitCode {
    let slow: String = store.with(|store| {
        let over = store.diagnostics().filter_map(|said| if let StoreDiagnostic::UpdateOverBudget { input, .. } = said { Some(format!("{input}\t{said}\n")) } else { None });
        over.collect()
    });
    if slow.is_empty() {
        return ExitCode::SUCCESS;
    }
    std::fs::write(slow_updates_file(&PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").expect("`run` sets it"))), slow).expect("the directory is this case's own");
    ExitCode::from(WAS_SLOW)
}

fn slow_updates_file(settings: &Path) -> PathBuf {
    settings.join(SLOW_UPDATES)
}

/// A case, and again while an `update` was over its budget in it that was so each time before, up to [`SESSIONS_TO_JUDGE_BY`] times.
fn run_until_judged(name: &str, all_settings: &Path) -> Result<(), String> {
    let mut always_slow: Option<BTreeMap<String, String>> = None;
    for session in 0..SESSIONS_TO_JUDGE_BY {
        let settings = all_settings.join(session.to_string());
        std::fs::create_dir_all(&settings).expect("there is room for a test's files");
        let mut slow = run_in_its_own_process(name, &settings)?;
        slow.retain(|input, _| always_slow.as_ref().is_none_or(|always| always.contains_key(input)));
        if slow.is_empty() {
            return Ok(());
        }
        always_slow = Some(slow);
    }
    let said: Vec<String> = always_slow.unwrap_or_default().into_values().collect();
    Err(format!("over its budget in each of {SESSIONS_TO_JUDGE_BY} sessions, and in the last: {}", said.join("; ")))
}

/// Every `update` that was over its budget in it, by its input, with what the store said.
fn run_in_its_own_process(name: &str, settings: &Path) -> Result<BTreeMap<String, String>, String> {
    const DEADLINE: Duration = Duration::from_secs(60);
    let mut command = Command::new(std::env::current_exe().map_err(|problem| problem.to_string())?);
    command.env(CASE, name).env("XDG_CONFIG_HOME", settings).stdin(Stdio::null());
    if std::env::var_os("QT_QPA_PLATFORM").is_none() {
        command.env("QT_QPA_PLATFORM", "offscreen");
    }
    let mut app = command.spawn().map_err(|problem| problem.to_string())?;
    let started = Instant::now();
    loop {
        match app.try_wait().map_err(|problem| problem.to_string())? {
            Some(status) if status.success() => return Ok(BTreeMap::new()),
            Some(status) if status.code() == Some(i32::from(WAS_SLOW)) => {
                let slow = std::fs::read_to_string(slow_updates_file(settings)).map_err(|problem| problem.to_string())?;
                return Ok(slow.lines().filter_map(|line| line.split_once('\t')).map(|(input, said)| (input.to_owned(), said.to_owned())).collect());
            }
            Some(status) => return Err(format!("the app ended with {status}")),
            None if started.elapsed() > DEADLINE => {
                app.kill().and_then(|()| app.wait()).map_err(|problem| problem.to_string())?;
                return Err(format!("the app still ran after {DEADLINE:?}"));
            }
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

/// The app's settings, once something is in them.
pub fn settings_file(definition: &AppDefinition) -> PathBuf {
    PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").expect("`run` sets it")).join(format!("{}rc", definition.component))
}

pub fn start(definition: &'static AppDefinition, plan: KdePlan) -> (KdeUiThread, KdeRealisedApp, StoreHandle) {
    start_with(definition, plan, RecordingApplication::default(), RecordingExecutor::default())
}

pub fn start_with(definition: &'static AppDefinition, plan: KdePlan, app: impl StoreApplication, executor: RecordingExecutor) -> (KdeUiThread, KdeRealisedApp, StoreHandle) {
    start_over(definition, plan, app, |inbox| {
        executor.find_places_for(inbox.clone());
        executor
    })
}

/// With an executor that answers the store.
pub fn start_over<E: EffectExecutor + 'static>(definition: &'static AppDefinition, plan: KdePlan, app: impl StoreApplication, executor: impl FnOnce(&StoreInbox) -> E) -> (KdeUiThread, KdeRealisedApp, StoreHandle) {
    start_with_settings(definition, plan, app, executor, Box::new(diogenes_store::testing::RecordingSettingStorage::default()))
}

/// The same, and what is set is kept there.
pub fn start_with_settings<E: EffectExecutor + 'static>(
    definition: &'static AppDefinition,
    plan: KdePlan,
    app: impl StoreApplication,
    executor: impl FnOnce(&StoreInbox) -> E,
    settings: Box<dyn SettingStorage>,
) -> (KdeUiThread, KdeRealisedApp, StoreHandle) {
    let application = start_kde(definition, std::env::args_os().take(1)).expect("the application starts");
    let state = AppState { store: StoreState::new(definition, Platform::Kde, StoreInstanceNonce(0)), application: app };
    let inbox = StoreInbox::new(Arc::new(application.waker()));
    let store = StoreHandle::new(Store::new(state, Box::new(executor(&inbox)), settings, inbox, StoreTuning::default()));
    let app = realise_kde(Box::leak(Box::new(plan)), definition, store.clone(), application, &PlanDigest(Cow::Borrowed("none")));
    // There is a thread to prove: this one, with an application.
    (KdeUiThread::current().expect("this is the thread the application was made on"), app, store)
}

/// What a turn dispatches is the next turn's, and its event the next round's.
pub fn settle(ui: KdeUiThread) {
    for _ in 0..4 {
        KdeApplication::process_events(ui);
    }
}

/// One request for these files, as from a file manager.
pub fn open_from_outside(ui: KdeUiThread, store: &StoreHandle, files: &[&str]) {
    let locations = files.iter().map(|path| DocumentLocation::File(path.into())).collect();
    store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
    settle(ui);
}

pub fn action(ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>, name: &str) -> KdeQtParented<qt::QAction> {
    let actions = window.action_collection(ui).expect("the window is open");
    actions.action(ui, name).expect("the window is open").unwrap_or_else(|| panic!("the plan has `{name}`"))
}

/// As if it had been chosen in the menu.
pub fn choose(ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>, name: &str) {
    action(ui, window, name).trigger(ui).expect("it was there just now");
}

pub fn documents(store: &StoreHandle) -> Vec<DocumentId> {
    store.with(|store| store.view().documents().collect())
}

/// The documents that the app was told are closing, in that order.
pub fn closed(store: &StoreHandle) -> Vec<DocumentId> {
    let calls = store.with(|store| store.application::<RecordingApplication>().expect("it was given one").calls.to_vec());
    let closing = calls.into_iter().filter_map(|call| match call {
        RecordedApplicationCall::DocumentClosing { document } => Some(document),
        _ => None,
    });
    closing.collect()
}

/// A plan with one window, for a definition with [`SCENE`] and [`QUIT`], which has the effect
/// given. Its caller puts in what else it wants.
pub fn plan(quit: KdeActionEffect) -> KdePlan {
    // There is no job here, and nothing of this is ever said.
    let says = |text: &'static str| PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: true };
    let nothing = || says("");
    let cancel = KdeJobQuestionCancel::Dismiss;
    KdePlan {
        actions: Cow::Owned(vec![KdeActionPlan {
            action: QUIT,
            name: KdeActionName(Cow::Borrowed("file_quit")),
            made_by: KdeActionMaker::KStandardAction(KdeStandardAction::Quit),
            effect: quit,
            description: Some(PlanLabel::platform("Close this window")),
            because: BECAUSE,
        }]),
        catalog_actions: Cow::Borrowed(&[]),
        windows: Cow::Owned(vec![KdeWindowPlan {
            scene: SCENE,
            frame: KdeWindowFrame::XmlGuiWindow(KdeXmlGuiPlan {
                xml_file: Cow::Borrowed("testui.rc"),
                setup_gui: KdeSetupGuiOptions { tool_bar: false, keys: false, status_bar: false, save: false, create: true },
                menu_bar_initially_visible: true,
                hamburger_menu: KdeHamburgerMenuPlan { items: Cow::Borrowed(&[]), because: BECAUSE },
                menu_bar: Cow::Borrowed(&[]),
                tool_bars: Cow::Borrowed(&[]),
                because: BECAUSE,
            }),
            default_width: 400,
            default_height: 300,
            parts: Cow::Borrowed(&[]),
            housing: None,
            because: BECAUSE,
        }]),
        empty_start: KdeEmptyStartPlan { window: SCENE, because: BECAUSE },
        gathering: Cow::Borrowed(&[]),
        consequences: Cow::Borrowed(&[]),
        questions: Cow::Borrowed(&[]),
        jobs: Cow::Borrowed(&[]),
        job_questions: KdeJobQuestionsPlan {
            name_taken: KdeNameTakenPlan { title: PlanLabel::platform("File Already Exists"), refused_title: PlanLabel::platform(""), source: KdeNameTakenSource::InTheArchive, cancel, because: BECAUSE },
            name_taken_by_a_folder: KdeNameTakenByAFolderPlan { title: PlanLabel::platform("Already Exists as Folder"), because: BECAUSE },
            password: KdeJobPasswordPlan { prompt_for_entry: nothing(), prompt_for_the_whole: nothing(), after_a_wrong_one: nothing(), cancel, because: BECAUSE },
            entry_failed: KdeEntryFailedPlan { cancel, because: BECAUSE },
            go_ahead: KdeGoAheadPlan {
                message_box: KdeMessageBoxPlan {
                    kind: KdeMessageBoxKind::Warning,
                    title: PlanLabel::platform("{folders}"),
                    text: KdeMessageBoxText::Message(nothing()),
                    dangerous: true,
                    buttons: vec![
                        KdeMessageBoxButton { position: KdeMessageBoxPosition::Primary, answer: KdeMessageBoxAnswer::Proceed, gui_item: KdeGuiItem::Custom { label: PlanLabel::platform("{go_on}"), icon: None } },
                        KdeMessageBoxButton { position: KdeMessageBoxPosition::Cancel, answer: KdeMessageBoxAnswer::Dismiss, gui_item: KdeGuiItem::StandardCancel },
                    ]
                    .into(),
                },
                about: PlanLabel::platform("{activity} at {worked_on}"),
                text_of_one: nothing(),
                so_far: KdeGoAheadWords { title: PlanLabel::platform("more than {folders}"), text: nothing(), text_of_one: None },
                lacks_bytes: KdeGoAheadWords { title: PlanLabel::platform("{needed} into {destination}"), text: nothing(), text_of_one: None },
                lacks_files: KdeGoAheadWords { title: PlanLabel::platform("{needed} of {worked_on}, {free}"), text: nothing(), text_of_one: None },
                cancel: KdeJobQuestionCancel::StopJob,
                because: BECAUSE,
            },
            while_unanswered: PlanLabel::platform(""),
        },
        job_line: PlanJobLineOrder::NO_STEPS,
        cleaning_up: PlanLabel::platform(""),
        queued: KdeJobQueuedWords { at_once: PlanLabel::platform(""), same_device: PlanLabel::platform(""), unfinished: PlanLabel::platform("") },
        making_folders: KdeJobMakingFoldersWords { of_a_known_total: PlanLabel::platform(""), of_an_unknown_total: PlanLabel::platform(""), bar_measures: KdeJobUnit::Bytes },
        job_endings: KdeJobEndingsPlan {
            left_out_one: says("One is missing."),
            left_out_many: says("{count} are missing."),
            left_incomplete_one: says("One is unfinished."),
            left_incomplete_many: says("{count} are unfinished."),
            called_otherwise_one: says("One has another name."),
            called_otherwise_many: says("{count} have other names."),
            kept_as_chosen_one: says("One was kept."),
            kept_as_chosen_many: says("{count} were kept."),
            in_place_one: says("One was finished."),
            in_place_many: says("{count} were finished."),
            in_place_some: says("Some were finished."),
            in_place_perhaps: says("Some may have been finished."),
            line: PlanLabel::platform("{worked_on}: {message}"),
            left_behind_title: KdeTitleOfWorkedOn { named: PlanLabel::platform("Remains of {worked_on}"), nameless: PlanLabel::platform("Remains") },
            message: KdeJobEndMessagePlan {
                if_something_is_missing: KdeMessageType::Warning,
                if_only_names_differ: KdeMessageType::Information,
                if_as_chosen: KdeMessageType::Information,
                if_things_were_left: KdeMessageType::Information,
                details: PlanLabel::platform("Details"),
                details_icon: KdeIconName(Cow::Borrowed("")),
                because: BECAUSE,
            },
            report: KdeJobReportPlan { title: KdeTitleOfWorkedOn { named: PlanLabel::platform("More on {worked_on}"), nameless: PlanLabel::platform("More") }, text: says("Not everything in {worked_on}:"), now_called: says("Now {name}."), not_named_one: says("One more."), not_named_many: says("{count} more."), because: BECAUSE },
            leftover: KdeLeftoverMessagePlan {
                message_type: KdeMessageType::Information,
                heading: PlanLabel::platform("Left behind"),
                will_try_again: says("Tried again."),
                folder_not_there: says("No disk."),
                given_up: says("Given up."),
                open_folder: PlanLabel::platform("Open Folder"),
                open_folder_icon: KdeIconName(Cow::Borrowed("")),
                because: BECAUSE,
            },
            because: BECAUSE,
        },
        settings: None,
        row_in_doubt: KdeRowInDoubtPlan { emblem: KdeIconName(Cow::Borrowed("")), description: nothing(), because: BECAUSE },
        spelled_name: KdeSpelledNamePlan { spoken: PlanLabel::platform(""), one_space: PlanLabel::platform(""), several_spaces: PlanLabel::platform(""), one_character: PlanLabel::platform(""), several_characters: PlanLabel::platform(""), because: BECAUSE },
        log: KdeLogPlan { category: Cow::Borrowed("org.example.Test"), because: BECAUSE },
        not_done: KdeNotDonePlan { title: KdeTitleOfWorkedOn { named: PlanLabel::platform("Cannot {act} {worked_on}"), nameless: PlanLabel::platform("Cannot {act}") }, because: BECAUSE },
        refusals: KdeRefusalsPlan {
            line: PlanLabel::platform("{name}: {message}"),
            several: says("Not done:"),
            settings_not_saved: says("Not saved:"),
            mistake: nothing(),
            // Not the words of any rule, so that a sentence of the realiser's own is noticed.
            setting_not_written: KdeSettingNotWrittenPlan {
                disk_full: PlanLabel::platform("full"),
                disk_read_only: PlanLabel::platform("read-only"),
                not_allowed: PlanLabel::platform("not yours: {folder}"),
                no_folder: PlanLabel::platform("not there: {folder}"),
                folder: PlanLabel::platform("wrong with {folder}: {error}"),
                file: PlanLabel::platform("in the way: {file}"),
                gone_again: PlanLabel::platform("gone again"),
                not_in_time: PlanLabel::platform("not within {seconds} s"),
                not_known: PlanLabel::platform("not known"),
                not_said: PlanLabel::platform("not said"),
                because: BECAUSE,
            },
            because: BECAUSE,
        },
        setting_defaults: Cow::Borrowed(&[]),
        quit_with_jobs: None,
        quit_from_outside: KdeQuitFromOutsidePlan { asks_before_closing_several: false, because: BECAUSE },
        automation: KdeAutomationPlan {
            interface: Cow::Borrowed("org.example.Test"),
            object_path: Cow::Borrowed("/Test"),
            methods: Cow::Borrowed(&[]),
            because: BECAUSE,
        },
    }
}
