//! Several documents in one window, on the real Qt: `cargo test -p diogenes-realise-kde` in the
//! dev shell. Offscreen, as `collection.rs`.

#[cfg(target_os = "linux")]
#[path = "common/app.rs"]
mod app;
#[cfg(target_os = "linux")]
mod common;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::borrow::Cow;
    use std::process::ExitCode;
    use std::rc::Rc;

    use diogenes_kde_toolkit::{
        KdeActionMenuMethods, KdeActionMethods, KdeMessageDialogAnswer, KdeMessageDialogMethods, KdeRowId, KdeSelectedRows, KdeTabWidgetMethods, KdeTreeViewColumnMethods, KdeTreeViewMethods,
        KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods, qt,
    };
    use diogenes_plan::kde::{
        KdeActionEffect, KdeActionMaker, KdeActionName, KdeActionPlan, KdeBeforeClosingSeveral, KdeCatalogActionMaker, KdeCatalogActionPlan, KdeCatalogCustomAction,
        KdeCloseSeveralPlan, KdeCollectionExtent, KdeCustomAction, KdeFileDialogMode, KdeFileDialogPlan, KdeFileFilter, KdeGatheringDialog, KdeGatheringPlan, KdeGuiItem, KdeHousing, KdeKeySequence, KdeMenuButton, KdeMenuItem,
        KdePartPlan, KdePartRealisation, KdePlan, KdeStandardAction, KdeStandardShortcut, KdeTabsPlan, KdeTreeViewPlan, KdeWindowFrame, KdeWindowHousingPlan, KdeWithoutASelectionPlan,
    };
    use diogenes_plan::{DocumentPlacement, DocumentPlacementPlan, KeptColumn, PlanLabel, PlanMessage, PlanMessageText, PlannedSortOffer};
    use diogenes_realise_kde::collection::KdeCollectionAdapter;
    use diogenes_realise_kde::{KdeRealisedApp, KdeWindowAndTabs};
    use diogenes_store::testing::{self, ACTION_OPEN, COLLECTION, COLUMN_NAME, COLUMN_SIZE, PARAM_FILE, PROTECTED, SYNTHETIC_APP, SyntheticCollection, SyntheticStep};
    use diogenes_store::{DocumentId, SnapshotRow, Splice, StoreHandle};
    use diogenes_ui_model::{ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, ColumnId, PartId, SceneDeclaration, SortDirection};

    use crate::app::{BECAUSE, QUIT, SCENE, TAB_NAMES, action, choose, closed, documents, open_from_outside, plan, settings_file, settle, start};
    use crate::common::{self, DECLARATION};

    /// One that wants a document.
    const INSPECT: ActionId = ActionId("inspect");
    /// What can be done to everything, and what does the same to the selection if there is one.
    const PACK_ALL: ActionId = ActionId("pack-all");
    const PACK_SELECTION: ActionId = ActionId("pack-selection");
    const KIND: ColumnId = ColumnId("kind");
    const REMEMBERED_AS: &str = "CloseWindowWithSeveralTabs";

    static DEFINITION: AppDefinition = AppDefinition {
        component: "tabs",
        identity: AppIdentityDeclaration::new("org.example.Tabs"),
        actions: &[
            ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) },
            ActionDeclaration { effect: ActionEffect::RoleDefined, enabled: ActionAvailability::InADocument, ..ActionDeclaration::new(INSPECT) },
            ActionDeclaration { effect: ActionEffect::RoleDefined, enabled: ActionAvailability::InADocument, ..ActionDeclaration::new(PACK_ALL) },
            ActionDeclaration { effect: ActionEffect::RoleDefined, enabled: ActionAvailability::When(PROTECTED), ..ActionDeclaration::new(PACK_SELECTION) },
            open(),
        ],
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
        ..SYNTHETIC_APP
    };

    const fn open() -> ActionDeclaration {
        let mut nth = 0;
        while !is(SYNTHETIC_APP.actions[nth].id.0.as_bytes(), ACTION_OPEN.0.as_bytes()) {
            nth += 1;
        }
        SYNTHETIC_APP.actions[nth]
    }

    const fn is(one: &[u8], other: &[u8]) -> bool {
        let mut nth = 0;
        while nth < one.len() && nth < other.len() && one[nth] == other[nth] {
            nth += 1;
        }
        nth == one.len() && nth == other.len()
    }

    type Case = fn(KdeUiThread, KdeRealisedApp, StoreHandle) -> ExitCode;

    const CASES: &[(&str, Case)] = &[
        ("three files from outside are three tabs of one window", three_files_are_three_tabs),
        ("a tab has as much of a long name as is planned, and no letter of it is a key", a_tab_has_as_much_of_a_name_as_is_planned),
        ("Close closes a tab, and with the last one the window and the app", close_closes_a_tab_and_then_the_window),
        ("the window is about the tab that is shown", the_window_is_about_the_tab_that_is_shown),
        ("an item is about the selection of the tab that is shown, or else about everything", an_item_follows_the_selection),
        ("a detached tab keeps its rows, its selection and its place", a_detached_tab_keeps_what_it_shows),
        ("windows become tabs of one", windows_become_tabs_of_one),
        ("a window with several tabs asks before it closes", a_window_with_several_tabs_asks),
        ("a window that is told not to ask again does not", a_window_does_not_ask_again),
        ("a new window is empty, and takes its question with it", a_new_window_takes_its_question_with_it),
        ("the commands for sorting and columns are about the tab that is shown", commands_for_columns_are_about_the_tab_that_is_shown),
        ("the order stays if its column is put away", the_order_stays_if_its_column_is_put_away),
        ("a new list has the columns of the last change, until they are put back as planned", a_new_list_has_the_columns_of_the_last_change),
    ];

    /// With a value that is not KDE's own, by which alone one can tell that the plan is read (0063 section 5).
    const WITHOUT_ORDERS_THAT_NO_TITLE_SAYS: (&str, Case) = ("a list goes back to its own order if the plan wants none without a title", a_list_goes_back_to_its_own_order);

    pub fn run() -> ExitCode {
        let as_kde_has_it = CASES.iter().map(|&(name, case)| (name, (PlannedSortOffer::EverySortable, case)));
        let (name, case) = WITHOUT_ORDERS_THAT_NO_TITLE_SAYS;
        let cases: Vec<_> = as_kde_has_it.chain([(name, (PlannedSortOffer::ShownColumns, case))]).collect();
        crate::app::run(&cases, |(sort_offer, case)| {
            let (ui, app, store) = start(&DEFINITION, plan_with_tabs(sort_offer));
            case(ui, app, store)
        })
    }

    fn three_files_are_three_tabs(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/shore/first.zip", "/shore/<b>second & more.zip", "/shore/third.zip"]);
        let window = the_only_window(&app);
        assert_eq!(window.documents, documents(&store));
        assert_eq!(window.current, window.documents.last().copied(), "the last one added is shown");
        let says = |tab| window.tabs.tab_text(ui, tab).unwrap();
        assert_eq!([says(0), says(1), says(2)], ["first.zip", "<b>second & more.zip", "third.zip"]);
        // Which a screen reader is told, too. What Qt could take for a tag has something in it that nobody sees.
        assert_eq!([0, 1].map(|tab| window.tabs.tab_tool_tip(ui, tab).unwrap()), ["/shore/first.zip", "/shore/<\u{2060}b>second & more.zip"]);

        // Another request is another window (0021 item 4), and one that is open is shown where it is.
        open_from_outside(ui, &store, &["/shore/fourth.zip"]);
        assert_eq!(app.windows_and_tabs().iter().map(|window| window.documents.len()).collect::<Vec<_>>(), [3, 1]);
        open_from_outside(ui, &store, &["/shore/first.zip"]);
        let [first, second] = &app.windows_and_tabs()[..] else { panic!("no window was added") };
        assert_eq!((first.current, second.documents.len()), (Some(first.documents[0]), 1));
        ExitCode::SUCCESS
    }

    fn a_tab_has_as_much_of_a_name_as_is_planned(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        let long = format!("{}.zip", "n".repeat(200));
        open_from_outside(ui, &store, &["/shore/first & last.zip", &format!("/shore/{long}")]);
        let window = the_only_window(&app);
        // What the platform theme does with a window that is shown on KDE.
        window.widget.share_out_access_keys(ui).unwrap();
        let says = |tab| window.tabs.tab_text(ui, tab).unwrap();
        assert_eq!([says(0), says(1)], ["first & last.zip".to_owned(), format!("{}…", "n".repeat(39))]);
        // All of it is where there is room for it.
        assert_eq!(window.tabs.tab_tool_tip(ui, 1).unwrap(), format!("/shore/{long}"));
        assert!(window.widget.window_title(ui).unwrap().starts_with(&long));
        ExitCode::SUCCESS
    }

    fn close_closes_a_tab_and_then_the_window(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip", "/second.zip", "/third.zip"]);
        let [first, second, third] = documents(&store)[..] else { panic!("three files are open") };
        choose(ui, &the_only_window(&app).widget, "file_close");
        settle(ui);
        let window = the_only_window(&app);
        assert_eq!((window.documents, closed(&store)), (vec![first, second], vec![third]));

        // By the button of a tab that is not shown.
        assert_eq!(window.current, Some(second));
        window.tabs.ask_to_close_tab(ui, 0).unwrap();
        settle(ui);
        let window = the_only_window(&app);
        assert_eq!((window.documents, window.current, window.question.is_none()), (vec![second], Some(second), true));

        // And the last one, from inside the event loop, which has to end by that alone.
        KdeUiThreadWaker::new(ui, move |ui| choose(ui, &window.widget, "file_close")).wake();
        let status = app.run();
        assert_eq!(closed(&store), [third, first, second]);
        status
    }

    fn the_window_is_about_the_tab_that_is_shown(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip", "/second.zip"]);
        let window = the_only_window(&app).widget;
        let [first, second] = documents(&store)[..] else { panic!("two files are open") };
        let is_about = |document, name| {
            let title = window.window_title(ui).unwrap();
            assert!(the_only_window(&app).current == Some(document) && title.starts_with(name), "{title}, and not {name}");
        };
        is_about(second, "second.zip");
        assert!(action(ui, &window, "inspect").is_enabled(ui).unwrap());

        // At once, and round about.
        for (name, shown) in [("activate_next_tab", first), ("activate_next_tab", second), ("activate_prev_tab", first), ("activate_prev_tab", second)] {
            choose(ui, &window, name);
            is_about(shown, if shown == first { "first.zip" } else { "second.zip" });
        }

        choose(ui, &window, "new_window");
        let empty = app.windows_and_tabs().pop().unwrap();
        assert_eq!(empty.current, None);
        assert!(!action(ui, &empty.widget, "inspect").is_enabled(ui).unwrap(), "there is nothing to inspect");
        let can = |window, name| action(ui, window, name).is_enabled(ui).unwrap();
        assert!(can(&window, "detach_tab") && can(&window, "activate_next_tab") && !can(&window, "merge_all_windows"));
        assert!(!can(&empty.widget, "detach_tab") && !can(&empty.widget, "activate_next_tab") && !can(&empty.widget, "merge_all_windows"));
        ExitCode::SUCCESS
    }

    /// What 0021 is to be revisited for if it does not hold.
    /// `KdeWithoutASelectionPlan`.
    fn an_item_follows_the_selection(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        let can_be_used = || {
            let window = the_only_window(&app).widget;
            let item = action(ui, &window, PACK_SELECTION.0);
            assert!(action(ui, &window, PACK_ALL.0).is_enabled(ui).unwrap(), "that is for everything, whatever is selected");
            item.is_enabled(ui).unwrap()
        };
        open_from_outside(ui, &store, &["/first.zip", "/second.zip"]);
        let [first, second] = documents(&store)[..] else { panic!("two files are open") };
        show_rows(ui, &store, first, 5);
        show_rows(ui, &store, second, 5);
        assert!(can_be_used(), "for everything");

        // Nothing can be done to it yet, as while an archive is being read; it is no reason to do
        // the same to everything.
        the_only_window(&app).list.unwrap().view().select_all(ui).unwrap();
        settle(ui);
        assert!(!can_be_used());

        choose(ui, &the_only_window(&app).widget, "activate_prev_tab");
        assert_eq!((the_only_window(&app).current, can_be_used()), (Some(first), true));
        choose(ui, &the_only_window(&app).widget, "activate_next_tab");
        assert_eq!((the_only_window(&app).current, can_be_used()), (Some(second), false));
        ExitCode::SUCCESS
    }

    fn a_detached_tab_keeps_what_it_shows(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip", "/large.zip"]);
        let [first, large] = documents(&store)[..] else { panic!("two files are open") };
        show_rows(ui, &store, large, 100_000);
        let window = the_only_window(&app);
        let list = window.list.as_ref().expect("a document has a list");
        let range = |top, bottom| KdeSelectedRows { parent: KdeRowId::ROOT, top, bottom };
        let row = |row: u32| {
            let entry = store.with(|store| store.view().snapshot(large, COLLECTION).unwrap().child_at(None, SnapshotRow::new(row)));
            KdeCollectionAdapter::row_of(entry)
        };
        list.view().set_current_row(ui, list.model(), row(70_010)).unwrap();
        list.view().select_only_rows(ui, list.model(), &[range(12, 12), range(70_010, 70_012)]).unwrap();
        list.view().scroll_row_to_top(ui, list.model(), row(70_000)).unwrap();
        settle(ui);
        let shown = |list: &KdeCollectionAdapter| (list.view().row_at_top(ui).unwrap(), list.view().current_row(ui).unwrap(), list.view().selected_rows(ui).unwrap());
        let selected = || store.with(|store| store.view().collection_selection(large, COLLECTION).unwrap().by_parent.clone());
        let (before, selected_before) = (shown(list), selected());
        assert_eq!(before, (Some(row(70_000)), Some(row(70_010)), vec![range(12, 12), range(70_010, 70_012)]));
        assert_eq!(selected_before.values().map(|rows| rows.row_count()).sum::<u64>(), 4, "the store has heard of it");

        choose(ui, &window.widget, "detach_tab");
        settle(ui);
        let [left, detached] = &app.windows_and_tabs()[..] else { panic!("there are two windows now") };
        assert_eq!((left.documents.clone(), detached.documents.clone()), (vec![first], vec![large]));
        assert_eq!(shown(detached.list.as_ref().unwrap()), before);
        assert_eq!(selected(), selected_before);
        assert!(closed(&store).is_empty(), "the store learns of no window");
        assert_eq!((left.tabs.tab_count(ui).unwrap(), detached.tabs.tab_count(ui).unwrap()), (1, 1), "the page for no document has given way");
        assert!(detached.widget.window_title(ui).unwrap().starts_with("large.zip"));

        // It is the new window's: it outlives the one it was in, follows the store, and what is
        // done in it is about it.
        assert!(left.widget.close(ui).unwrap());
        settle(ui);
        let detached = the_only_window(&app);
        assert_eq!(shown(detached.list.as_ref().unwrap()), before);
        let rest_goes = SyntheticStep::Splice(Splice { parent: None, at: SnapshotRow::new(50), removed: 99_950, inserted: 0 });
        let message = store.with(|store| testing::derived(store.view(), large, COLLECTION, &rest_goes));
        store.inbox().post(message);
        settle(ui);
        assert_eq!(shown(detached.list.as_ref().unwrap()).2, [range(12, 12)], "of the rows selected one is left");
        KdeUiThreadWaker::new(ui, move |ui| choose(ui, &detached.widget, "file_close")).wake();
        let status = app.run();
        assert_eq!(closed(&store), [first, large]);
        status
    }

    fn windows_become_tabs_of_one(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        for files in [&["/a.zip", "/b.zip"][..], &["/c.zip"], &["/d.zip", "/e.zip"]] {
            open_from_outside(ui, &store, files);
        }
        let [a, b, c, d, e] = documents(&store)[..] else { panic!("five files are open") };
        choose(ui, &app.windows()[0], "new_window");
        settle(ui);
        let windows = app.windows_and_tabs();
        assert_eq!(windows.iter().map(|window| window.documents.clone()).collect::<Vec<_>>(), [vec![a, b], vec![c], vec![d, e], vec![]]);
        let shown = windows[1].list.clone();

        // The one in front comes first, and a compositor may have put any there; then the newest.
        // While the activation goes from one window to another Qt says of both that they are.
        let is_active = |window: &KdeWindowAndTabs| window.widget.is_active_window(ui).unwrap();
        let is_before = |older: &KdeWindowAndTabs, newer: &KdeWindowAndTabs| is_active(older) && !is_active(newer);
        let expected = if is_before(&windows[0], &windows[2]) { [c, a, b, d, e] } else { [c, d, e, a, b] };
        choose(ui, &windows[1].widget, "merge_all_windows");
        settle(ui);
        let [merged, empty] = &app.windows_and_tabs()[..] else { panic!("the others have closed, but for the one without a document") };
        assert_eq!((merged.documents.clone(), empty.documents.len()), (expected.to_vec(), 0));
        assert_eq!(merged.current, Some(c), "what was shown there still is");
        assert!(Rc::ptr_eq(merged.list.as_ref().unwrap(), shown.as_ref().unwrap()));
        assert!(closed(&store).is_empty());

        // An empty window can take them too, and its page gives way.
        open_from_outside(ui, &store, &["/f.zip"]);
        choose(ui, &app.windows()[0], "new_window");
        let windows = app.windows_and_tabs();
        let mut taken = [windows[1].documents.clone(), windows[0].documents.clone()];
        if is_before(&windows[0], &windows[1]) {
            taken.reverse();
        }
        choose(ui, &windows[2].widget, "merge_all_windows");
        settle(ui);
        let window = the_only_window(&app);
        assert_eq!((window.documents.clone(), window.tabs.tab_count(ui).unwrap()), (taken.concat(), 6));
        assert!(!action(ui, &window.widget, "merge_all_windows").is_enabled(ui).unwrap());
        ExitCode::SUCCESS
    }

    fn a_window_with_several_tabs_asks(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip", "/second.zip", "/third.zip"]);
        let [first, second, third] = documents(&store)[..] else { panic!("three files are open") };
        let window = the_only_window(&app).widget;
        let question = || the_only_window(&app).question;
        assert!(question().is_none());

        // From its title bar. Asked twice, there is one question.
        assert!(!window.close(ui).unwrap() && !window.close(ui).unwrap());
        assert_eq!(closed(&store), []);
        question().unwrap().answer(ui, KdeMessageDialogAnswer::Cancel).unwrap();
        settle(ui);
        assert_eq!((question().is_none(), documents(&store).len()), (true, 3));

        // By Quit, which is the same gesture.
        choose(ui, &window, "file_quit");
        settle(ui);
        assert_eq!(closed(&store), []);
        question().unwrap().answer(ui, KdeMessageDialogAnswer::Secondary).unwrap();
        settle(ui);
        assert_eq!((closed(&store), the_only_window(&app).documents), (vec![third], vec![first, second]));

        // One answer is about them all.
        let window = the_only_window(&app).widget;
        assert!(!window.close(ui).unwrap());
        question().unwrap().answer(ui, KdeMessageDialogAnswer::Primary).unwrap();
        settle(ui);
        assert_eq!((closed(&store), app.windows().len()), (vec![third, first, second], 0));
        assert!(!is_remembered(), "nobody said so");
        ExitCode::SUCCESS
    }

    fn a_window_does_not_ask_again(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip", "/second.zip", "/third.zip"]);
        open_from_outside(ui, &store, &["/other.zip", "/another.zip"]);
        let answer = |answer| {
            let window = &app.windows_and_tabs()[0];
            assert!(!window.widget.close(ui).unwrap());
            let question = app.windows_and_tabs()[0].question.clone().unwrap();
            question.check_not_to_ask_again(ui, true).unwrap();
            question.answer(ui, answer).unwrap();
            settle(ui);
        };
        // Who thinks better of it has decided nothing.
        answer(KdeMessageDialogAnswer::Cancel);
        assert!(!is_remembered());
        answer(KdeMessageDialogAnswer::Secondary);
        assert!(is_remembered());
        let [window, other] = &app.windows_and_tabs()[..] else { panic!("one tab was closed, and no window") };
        assert_eq!((window.documents.len(), other.documents.len()), (2, 2));

        // What is not asked is done (0021 item 5, note 3), in every window.
        assert!(window.widget.close(ui).unwrap() && other.widget.close(ui).unwrap());
        settle(ui);
        assert_eq!((documents(&store).len(), app.windows().len()), (0, 0));
        ExitCode::SUCCESS
    }

    /// 0021 item 5, note 4.
    fn a_new_window_takes_its_question_with_it(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip"]);
        choose(ui, &app.windows()[0], "new_window");
        settle(ui);
        let [_, empty] = &app.windows()[..] else { panic!("there are two windows") };
        choose(ui, empty, "file_open");
        settle(ui);
        let asks = || store.with(|store| store.view().prompts().count());
        assert_eq!(asks(), 1);
        // The one that is asking is not given what comes from outside (0021 item 4, row 4).
        open_from_outside(ui, &store, &["/second.zip"]);
        assert_eq!(app.windows_and_tabs().iter().map(|window| window.documents.len()).collect::<Vec<_>>(), [1, 0, 1]);

        assert!(empty.close(ui).unwrap());
        settle(ui);
        assert_eq!((asks(), app.windows().len(), documents(&store).len()), (0, 2, 2));
        ExitCode::SUCCESS
    }

    /// 0056 section 1: all act on the view in front, and are disabled without a document.
    fn commands_for_columns_are_about_the_tab_that_is_shown(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip", "/second.zip"]);
        let window = the_only_window(&app);
        choose(ui, &window.widget, "new_window");
        settle(ui);
        let empty = &app.windows()[1];
        for name in ["sort_by_size", "ascending", "show_size", "reset_columns"] {
            assert!(!action(ui, empty, name).is_enabled(ui).unwrap(), "`{name}` has no list to act on");
        }

        let [first, second] = window.documents[..] else { panic!("two files are open") };
        let of = |name: &str| action(ui, &window.widget, name);
        let checked = || ["sort_by_name", "sort_by_size", "ascending", "descending", "show_size", "show_kind"].map(|name| of(name).is_checked(ui).unwrap());
        let sort = |document| store.with(|store| store.view().sort_requested(document, COLLECTION).map(|sort| (sort.column, sort.direction)));
        assert_eq!(checked(), [true, false, true, false, true, false]);
        assert_eq!(of("descending").text(ui).unwrap(), "Z-A");
        // As a button on a toolbar, where only somebody who wants it there has it, it does nothing but open.
        assert!(of("sort").downcast::<qt::KActionMenu>(ui).unwrap().expect("it is a menu").opens_on_a_click(ui).unwrap());

        // The direction stays, and has other words.
        choose(ui, &window.widget, "descending");
        choose(ui, &window.widget, "sort_by_size");
        settle(ui);
        assert_eq!((sort(second), sort(first)), (Some((COLUMN_SIZE, SortDirection::Descending)), Some((COLUMN_NAME, SortDirection::Ascending))));
        assert_eq!((checked(), of("descending").text(ui).unwrap()), ([false, true, false, true, true, false], "Largest First".to_owned()));
        // What it is sorted by already is not asked for again, and keeps its mark.
        choose(ui, &window.widget, "sort_by_size");
        settle(ui);
        assert_eq!(checked(), [false, true, false, true, true, false]);

        // It can be sorted by what is not there: the mark says by what (0056 section 2).
        choose(ui, &window.widget, "show_size");
        choose(ui, &window.widget, "show_kind");
        settle(ui);
        assert_eq!((checked(), sort(second)), ([false, true, false, true, false, true], Some((COLUMN_SIZE, SortDirection::Descending))));

        window.tabs.show_tab(ui, 0).unwrap();
        settle(ui);
        assert_eq!((checked(), of("descending").text(ui).unwrap()), ([true, false, true, false, true, false], "Z-A".to_owned()), "the other tab is as it was");
        ExitCode::SUCCESS
    }

    /// The list of the only window, sorted by size with the largest first: what it is sorted by once "Size" is put away, and again once it is back; and each
    /// time which of these can be used: by name, by size, the largest first.
    fn with_size_put_away_and_back(ui: KdeUiThread, app: &KdeRealisedApp, store: &StoreHandle) -> [(ColumnId, SortDirection, [bool; 3]); 2] {
        open_from_outside(ui, store, &["/first.zip"]);
        let window = the_only_window(app);
        let now = || {
            let sort = store.with(|store| *store.view().sort_requested(window.documents[0], COLLECTION).unwrap());
            (sort.column, sort.direction, ["sort_by_name", "sort_by_size", "descending"].map(|name| action(ui, &window.widget, name).is_enabled(ui).unwrap()))
        };
        choose(ui, &window.widget, "sort_by_size");
        choose(ui, &window.widget, "descending");
        settle(ui);
        assert_eq!(now(), (COLUMN_SIZE, SortDirection::Descending, [true; 3]));
        // Another column says nothing about the order.
        choose(ui, &window.widget, "show_kind");
        settle(ui);
        assert_eq!(now(), (COLUMN_SIZE, SortDirection::Descending, [true; 3]));
        [(), ()].map(|()| {
            choose(ui, &window.widget, "show_size");
            settle(ui);
            now()
        })
    }

    /// 0063 section 1.
    fn the_order_stays_if_its_column_is_put_away(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        assert_eq!(with_size_put_away_and_back(ui, &app, &store), [(COLUMN_SIZE, SortDirection::Descending, [true; 3]); 2]);
        ExitCode::SUCCESS
    }

    fn a_list_goes_back_to_its_own_order(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        let [away, back] = with_size_put_away_and_back(ui, &app, &store);
        assert_eq!(away, (COLUMN_NAME, SortDirection::Ascending, [true, false, true]));
        assert_eq!(back, (COLUMN_NAME, SortDirection::Ascending, [true; 3]), "it can be sorted by again, and is not");

        // By the menu of the header too.
        let window = the_only_window(&app);
        let list = window.list.as_ref().expect("it has a document");
        let sorted_by = || store.with(|store| store.view().sort_requested(window.documents[0], COLLECTION).unwrap().column);
        choose(ui, &window.widget, "sort_by_size");
        settle(ui);
        assert_eq!(sorted_by(), COLUMN_SIZE);
        list.put_column(ui, COLUMN_SIZE, false).unwrap();
        settle(ui);
        assert_eq!(sorted_by(), COLUMN_NAME);
        ExitCode::SUCCESS
    }

    /// 0056 section 4.
    fn a_new_list_has_the_columns_of_the_last_change(ui: KdeUiThread, app: KdeRealisedApp, store: StoreHandle) -> ExitCode {
        open_from_outside(ui, &store, &["/first.zip"]);
        let list = |file: &str| {
            open_from_outside(ui, &store, &[file]);
            let window = app.windows_and_tabs().into_iter().max_by_key(|window| window.documents.last().copied()).unwrap();
            (window.widget, window.list.expect("it has a document"))
        };
        let (window, first) = list("/first.zip");
        let stand = |list: &KdeCollectionAdapter| list.columns_as_they_stand().into_iter().map(|there| KeptColumn::from(there).to_string()).collect::<Vec<_>>();
        let as_planned = ["name", "size", "modified", "ratio", "-kind"];
        assert_eq!(stand(&first), as_planned);
        let first_widths = first.view().column_width(ui, 0).unwrap();

        // As a person would: "Size" behind "Modified", the edge of "Ratio" dragged, "Size" put away and "Kind" asked for.
        first.view().move_column(ui, 1, 2).unwrap();
        first.view().set_column_width(ui, 3, 95).unwrap();
        choose(ui, &window, "show_size");
        choose(ui, &window, "show_kind");
        let left = stand(&first);
        assert_eq!(left, ["name", "modified", "-size", "ratio=95", "kind"], "only the one that was dragged has a width of its own");

        // Before anything is written, for a new list is of the same process.
        let kept = || std::fs::read_to_string(settings_file(&DEFINITION)).unwrap_or_default().lines().find_map(|line| line.strip_prefix("list-columns=").map(str::to_owned));
        assert_eq!(kept(), None);
        let (_, second) = list("/second.zip");
        assert_eq!(stand(&second), left);
        // It comes back to where the person had it, and not where the plan has it.
        second.put_column(ui, COLUMN_SIZE, true).unwrap();
        assert_eq!(second.view().columns_as_they_stand(ui).unwrap(), [0, 2, 1, 3, 4], "the model has them in the plan's order");
        assert_eq!(stand(&first), left, "one that is open does not change with another");

        wait_until(ui, || kept().is_some());
        assert_eq!(kept(), Some(stand(&second).join(",")));
        second.view().set_column_width(ui, 3, 96).unwrap();
        wait_until(ui, || kept().is_some_and(|kept| kept.contains("ratio=96")));

        let (window, third) = list("/third.zip");
        choose(ui, &window, "reset_columns");
        settle(ui);
        assert_eq!((stand(&third), kept()), (as_planned.map(str::to_owned).to_vec(), None));
        assert_eq!(third.view().columns_as_they_stand(ui).unwrap(), [0, 1, 2, 3]);
        assert_eq!(third.view().column_width(ui, 0).unwrap(), first_widths, "the first takes what the others leave again");
        assert_eq!(stand(&list("/fourth.zip").1), as_planned);

        // And what is not written yet is written when its window closes.
        third.put_column(ui, KIND, true).unwrap();
        assert!(window.close(ui).unwrap());
        assert_eq!(kept().as_deref(), Some("name,size,modified,ratio,kind"));
        settle(ui);
        ExitCode::SUCCESS
    }

    fn wait_until(ui: KdeUiThread, is_so: impl Fn() -> bool) {
        let began = std::time::Instant::now();
        while !is_so() {
            assert!(began.elapsed().as_secs() < 10, "it did not come");
            settle(ui);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    // ---- what the cases use ---------------------------------------------------------------

    fn the_only_window(app: &KdeRealisedApp) -> KdeWindowAndTabs {
        let mut windows = app.windows_and_tabs();
        assert_eq!(windows.len(), 1);
        windows.remove(0)
    }

    fn is_remembered() -> bool {
        std::fs::read_to_string(settings_file(&DEFINITION)).is_ok_and(|settings| settings.contains(REMEMBERED_AS))
    }

    /// As far as the realiser looks at one.
    fn plan_with_tabs(sort_offer: PlannedSortOffer) -> KdePlan {
        let named = |name: &'static str| KdeActionName(Cow::Borrowed(name));
        let item = |name| KdeMenuItem::Action(named(name));
        let button = |text| KdeGuiItem::Custom { label: PlanLabel::platform(text), icon: None };
        let own = |id: ActionId, made_by, effect| KdeActionPlan { action: id, name: named(id.0), made_by, effect, description: None, because: BECAUSE };
        let supplied = |name, made_by, effect| KdeCatalogActionPlan { name: named(name), made_by, effect, category: None, because: BECAUSE };
        let ours = |text, keys_of| {
            KdeCatalogActionMaker::Custom(KdeCatalogCustomAction { label: PlanLabel::platform(text), icon: None, keys_of, default_shortcuts: Cow::Borrowed(&[]) })
        };

        let mut plan = plan(KdeActionEffect::CloseWindow);
        plan.actions.to_mut().extend([
            KdeActionPlan { name: named("file_open"), ..own(ACTION_OPEN, KdeActionMaker::KStandardAction(KdeStandardAction::Open), KdeActionEffect::StoreOnly) },
            own(
                INSPECT,
                KdeActionMaker::Custom(KdeCustomAction { label: PlanLabel::platform("Inspect"), icon: None, default_shortcuts: Cow::Borrowed(&[]), without_a_selection: None, tool_bar_menu: None }),
                KdeActionEffect::StoreOnly,
            ),
        ]);
        let pack = |text, keys, without_a_selection| {
            KdeActionMaker::Custom(KdeCustomAction { label: PlanLabel::platform(text), icon: None, default_shortcuts: vec![KdeKeySequence(Cow::Borrowed(keys))].into(), without_a_selection, tool_bar_menu: None })
        };
        // Before the one it does, as nothing says in which order they are.
        plan.actions.to_mut().extend([
            own(PACK_SELECTION, pack("Pack", "Ctrl+E", Some(KdeWithoutASelectionPlan { collection: COLLECTION, does: PACK_ALL, because: BECAUSE })), KdeActionEffect::StoreOnly),
            own(PACK_ALL, pack("Pack All", "Ctrl+Shift+E", None), KdeActionEffect::StoreOnly),
        ]);
        plan.catalog_actions = Cow::Owned(vec![
            supplied("file_close", KdeCatalogActionMaker::KStandardAction(KdeStandardAction::Close), KdeActionEffect::CloseTabElseWindow),
            supplied("new_window", ours("New Window", None), KdeActionEffect::NewWindow),
            supplied("detach_tab", ours("Detach Tab", None), KdeActionEffect::DetachTab),
            supplied("merge_all_windows", ours("Merge All Windows", None), KdeActionEffect::MergeAllWindows),
            supplied("activate_next_tab", ours("Next", Some(KdeStandardShortcut::TabNext)), KdeActionEffect::ShowNextTab),
            supplied("activate_prev_tab", ours("Previous", Some(KdeStandardShortcut::TabPrev)), KdeActionEffect::ShowPreviousTab),
            supplied(
                "sort",
                KdeCatalogActionMaker::ActionMenu { label: PlanLabel::platform("Sort By"), icon: None, items: vec![item("sort_by_name"), item("sort_by_size"), KdeMenuItem::Separator, item("descending")].into(), button: KdeMenuButton::OpensOnAClick },
                KdeActionEffect::FrameworkHandles,
            ),
            KdeCatalogActionPlan { category: Some(PlanLabel::platform("Sorting")), ..supplied("sort_by_name", ours("Name", None), KdeActionEffect::SortBy(COLLECTION, COLUMN_NAME)) },
            KdeCatalogActionPlan { category: Some(PlanLabel::platform("Sorting")), ..supplied("sort_by_size", ours("Size", None), KdeActionEffect::SortBy(COLLECTION, COLUMN_SIZE)) },
            supplied("ascending", ours("Ascending", None), KdeActionEffect::SortDirection(COLLECTION, SortDirection::Ascending)),
            supplied("descending", ours("Descending", None), KdeActionEffect::SortDirection(COLLECTION, SortDirection::Descending)),
            KdeCatalogActionPlan { category: Some(PlanLabel::platform("Show Field")), ..supplied("show_size", ours("Size", None), KdeActionEffect::ShowColumn(COLLECTION, COLUMN_SIZE)) },
            supplied("show_kind", ours("Kind", None), KdeActionEffect::ShowColumn(COLLECTION, KIND)),
            supplied("reset_columns", ours("Reset Columns", None), KdeActionEffect::ResetColumns(COLLECTION)),
        ]);
        plan.gathering = Cow::Owned(vec![KdeGatheringPlan {
            action: ACTION_OPEN,
            dialog: KdeGatheringDialog::FileDialog(KdeFileDialogPlan {
                param: PARAM_FILE,
                mode: KdeFileDialogMode::ExistingFile,
                offers: KdeFileFilter::Anything,
                title: PlanLabel::platform("Open"),
                accept_label: None,
            }),
            because: BECAUSE,
        }]);
        let window = &mut plan.windows.to_mut()[0];
        window.parts = Cow::Owned(vec![KdePartPlan {
            part: PartId("list"),
            realised_as: KdePartRealisation::TreeView(KdeTreeViewPlan { sort_offer, ..common::plan(KdeCollectionExtent::Flat) }),
            because: BECAUSE,
        }]);
        // Or KDE keeps nothing of a window, nor what is noted beside it.
        let KdeWindowFrame::XmlGuiWindow(gui) = &mut window.frame else { panic!("it is a main window") };
        gui.setup_gui.save = true;
        window.housing = Some(KdeWindowHousingPlan {
            housing: KdeHousing::Tabs(KdeTabsPlan {
                placement: DocumentPlacementPlan { asked_in_a_window: DocumentPlacement::SameWindow, rest_of_a_request: DocumentPlacement::SameWindow },
                detach: named("detach_tab"),
                merge_all: named("merge_all_windows"),
                tab_menu: Cow::Borrowed(&[]),
                names: TAB_NAMES,
                before_closing_several: KdeBeforeClosingSeveral::Ask(KdeCloseSeveralPlan {
                    title: PlanLabel::platform("Confirm Close"),
                    message: PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed("Close all of them?") }, shows_final_full_stop: true },
                    close_window: button("Close Window"),
                    close_tab: button("Close Current Tab"),
                    do_not_ask_again: PlanLabel::platform("Do not ask again"),
                    remembered_as: Cow::Borrowed(REMEMBERED_AS),
                    because: BECAUSE,
                }),
            }),
            because: BECAUSE,
        });
        plan
    }

    fn show_rows(ui: KdeUiThread, store: &StoreHandle, document: DocumentId, rows: u32) {
        let snapshot = SyntheticCollection::new(DECLARATION).entries(rows).snapshot();
        let message = store.with(|store| testing::rebuilt(store.view(), document, COLLECTION, snapshot));
        store.inbox().post(message);
        settle(ui);
    }
}
