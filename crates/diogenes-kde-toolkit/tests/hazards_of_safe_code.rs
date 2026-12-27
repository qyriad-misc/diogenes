//! What safe code can do to Qt behind its back, and what then happens:
//! `cargo test -p diogenes-kde-toolkit --test hazards_of_safe_code`.
//!
//! Every hazard here once made Qt touch freed memory, or could. Each runs in
//! a process of its own, because an abort is a legitimate answer: it must
//! then come with the sentence that says what was done wrong. A crash is
//! never one. Qt's libraries are not instrumented, so to see that a survivor
//! really survived, run the program under valgrind (`--trace-children=yes`).

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod support;

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::{Cell, RefCell};
    use std::fmt;
    use std::os::unix::process::ExitStatusExt as _;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::process::{Command, ExitCode};
    use std::rc::Rc;

    use diogenes_kde_toolkit::{
        KdeActionCollectionMethods, KdeActionMethods, KdeApplication, KdeButtonMethods, KdeCellValue, KdeColumnMethods, KdeConfigDialogMethods, KdeConfigSkeletonMethods, KdeDialogMethods, KdeFileChoice, KdeFileDialogMethods, KdeFormControlMethods, KdeSettingsButton,
        KdeHamburgerMenuMethods, KdeItemModel, KdeItemModelSource, KdeMainWindowMethods, KdeMenuMethods, KdeQtOwned, KdeQtParented,
        KdeRowFill, KdeRowGesture, KdeRowId, KdeRowPlace, KdeSortOrder, KdeStackedWidgetMethods, KdeStandardWindowOptions, KdeTreeViewColumnMethods, KdeTreeViewMethods,
        KdeConfigDialogFace, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods, KdeXmlGuiWindowMethods, lay_out_as_column, new_check_box, new_config_dialog, new_file_dialog, new_menu,
        new_stacked_widget, new_tree_view, new_widget, new_xml_gui_window, qt,
    };

    use crate::support::{Alive as _, IDENTITY, Rows, counting, view_of};

    #[derive(Debug)]
    enum Outcome {
        /// Runs to its end, and the event loop after it does too.
        Survives,
        /// Ends in `abort()`, having printed this.
        AbortsSaying(&'static str),
    }
    use Outcome::{AbortsSaying, Survives};

    type Hazard = (&'static str, fn(KdeUiThread), Outcome);

    const HAZARDS: &[Hazard] = &[
        ("view-dropped-in-its-own-selection-callback", view_dropped_in_its_own_selection_callback, Survives),
        ("model-dropped-while-qt-asks-it-for-a-cell", model_dropped_while_asked, Survives),
        ("window-used-while-its-children-are-destroyed", window_used_while_its_children_are_destroyed, Survives),
        ("handler-replaces-itself-and-its-action", handler_replaces_itself_and_its_action, Survives),
        ("standard-action-of-every-number", standard_action_of_every_number, Survives),
        ("rows-that-moved-unannounced-are-then-sorted", rows_that_moved_unannounced, AbortsSaying("without the model being told")),
        ("indexes-that-are-not-there", indexes_that_are_not_there, Survives),
        ("another-models-row-is-selected", another_models_row_is_selected, Survives),
        ("cell-changes-the-view", cell_changes_the_view, AbortsSaying("a KdeItemModelSource called the toolkit")),
        ("cell-runs-the-event-loop", cell_runs_the_event_loop, AbortsSaying("a KdeItemModelSource called the toolkit")),
        ("model-changed-inside-its-own-change", model_changed_inside_its_own_change, AbortsSaying("while a model is being changed")),
        ("switch-panics", switch_panics, AbortsSaying("a change of the item model's rows")),
        ("fewer-rows-than-announced", fewer_rows_than_announced, AbortsSaying("announced")),
        ("borrowed-source", borrowed_source, AbortsSaying("happened in QAbstractItemModel::")),
        ("event-loop-is-begun-in-a-callback", event_loop_is_begun_in_a_callback, AbortsSaying("was called in a callback of Qt's")),
        ("dialog-with-a-loop-of-its-own-in-a-callback", dialog_with_a_loop_of_its_own_in_a_callback, Survives),
        ("view-dropped-in-each-of-its-callbacks", view_dropped_in_each_of_its_callbacks, Survives),
        ("window-closed-while-it-asks-whether-it-may", window_closed_while_it_asks, Survives),
        ("window-closed-when-its-dialog-is-answered", window_closed_when_its_dialog_is_answered, Survives),
        ("menu-deleted-under-its-hamburger", menu_deleted_under_its_hamburger, Survives),
        ("widget-put-inside-itself", widget_put_inside_itself, Survives),
        ("flat-model-whose-rows-have-rows", flat_model_whose_rows_have_rows, Survives),
        ("window-goes-as-its-settings-are-applied", window_goes_as_its_settings_are_applied, Survives),
        ("settings-of-one-name", settings_of_one_name, Survives),
        ("handler-panics", handler_panics, AbortsSaying("the slot of QAction::triggered")),
    ];

    const HAZARD: &str = "DIOGENES_KDE_TEST_HAZARD";

    pub fn run() -> ExitCode {
        if let Some(name) = std::env::var_os(HAZARD) {
            let (_, hazard, _) = HAZARDS.iter().find(|(known, ..)| name == *known).expect("the parent names a hazard of the table");
            return meet(*hazard);
        }

        let wanted: Vec<String> = std::env::args().skip(1).filter(|argument| !argument.starts_with('-')).collect();
        let mut failed = false;
        for (name, _, expected) in HAZARDS {
            if !wanted.is_empty() && !wanted.iter().any(|wanted| name.contains(wanted.as_str())) {
                continue;
            }
            let this = std::env::current_exe().expect("the test program knows its own path");
            let mut child = Command::new(this);
            child.env(HAZARD, name);
            if std::env::var_os("QT_QPA_PLATFORM").is_none() {
                child.env("QT_QPA_PLATFORM", "offscreen");
            }
            let output = child.output().expect("the test program can start itself");
            let said = String::from_utf8_lossy(&output.stderr);
            const SIGABRT: i32 = 6;
            let as_expected = match expected {
                Survives => output.status.success(),
                AbortsSaying(sentence) => output.status.signal() == Some(SIGABRT) && said.contains(sentence),
            };
            println!("{}  {name}", if as_expected { "ok " } else { "BAD" });
            if !as_expected || said.contains("==ERROR") {
                failed = true;
                println!("     expected: {expected:?}\n     ended with: {}\n     and said:\n{said}", output.status);
            } else if std::env::var_os("DIOGENES_KDE_TEST_SHOW").is_some() {
                println!("{said}");
            }
        }
        if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
    }

    /// The hazard, then an event loop that handles everything it left behind.
    fn meet(hazard: fn(KdeUiThread)) -> ExitCode {
        let application = KdeApplication::new(IDENTITY, std::env::args_os()).expect("the application starts");
        let ui = application.ui();
        APPLICATION.set(Some(application));
        hazard(ui);
        let application = APPLICATION.take().expect("a hazard that takes it does not return");

        // Enough turns for a window that is closed to be deleted.
        let turns = Cell::new(0);
        again(ui, move |ui| {
            turns.set(turns.get() + 1);
            if turns.get() == 200 {
                KdeApplication::quit(ui);
            }
            turns.get() < 200
        });
        let status = application.run();
        assert_eq!(EXPECTED_IN_THE_LOOP.get(), 0, "what the hazard looks at in the event loop, it saw");
        status
    }

    thread_local! {
        static APPLICATION: RefCell<Option<KdeApplication>> = const { RefCell::new(None) };
        /// Things a hazard will look at in the event loop, and has not yet.
        static EXPECTED_IN_THE_LOOP: Cell<u32> = const { Cell::new(0) };
    }

    /// Runs `turn` in one turn of the event loop after another, while it says so.
    fn again(ui: KdeUiThread, turn: impl Fn(KdeUiThread) -> bool + 'static) {
        let waker: Rc<Cell<Option<KdeUiThreadWaker>>> = Rc::default();
        waker.set(Some(KdeUiThreadWaker::new(ui, {
            let waker = Rc::clone(&waker);
            move |ui| {
                if turn(ui) {
                    waker.get().expect("set below").wake();
                }
            }
        })));
        waker.get().expect("set above").wake();
    }

    const ROOT: KdeRowId = KdeRowId::ROOT;

    /// Rows that do something once, the next time Qt asks for a cell.
    struct Trap {
        rows: Rc<Rows>,
        sprung_by_a_cell: RefCell<Option<Box<dyn FnOnce()>>>,
    }

    impl fmt::Debug for Trap {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("Trap").field("rows", &self.rows).finish_non_exhaustive()
        }
    }

    impl Trap {
        fn new() -> Rc<Self> {
            Rc::new(Trap { rows: Rows::new([(0, (1..=100).collect())]), sprung_by_a_cell: RefCell::default() })
        }

        /// Sets the trap and has the view painted.
        fn spring(&self, ui: KdeUiThread, action: impl FnOnce() + 'static) {
            *self.sprung_by_a_cell.borrow_mut() = Some(Box::new(action));
            for _ in 0..100 {
                KdeApplication::process_events(ui);
                if self.sprung_by_a_cell.borrow().is_none() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("Qt never asked for a cell");
        }
    }

    impl KdeItemModelSource for Trap {
        fn row_count(&self, parent: KdeRowId) -> usize {
            self.rows.row_count(parent)
        }
        fn column_count(&self) -> usize {
            self.rows.column_count()
        }
        fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId> {
            self.rows.row_at(parent, row)
        }
        fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace> {
            self.rows.place_of(row)
        }
        fn cell(&self, row: KdeRowId, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            let action = self.sprung_by_a_cell.borrow_mut().take();
            if let Some(action) = action {
                action();
            }
            self.rows.cell(row, column, role)
        }
        fn heading(&self, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            self.rows.heading(column, role)
        }
    }

    /// A window over a trap that has been painted once.
    fn trapped_view(ui: KdeUiThread) -> (Rc<Trap>, KdeItemModel, KdeQtParented<qt::QTreeView>) {
        let trap = Trap::new();
        let model = KdeItemModel::new(ui, Rc::clone(&trap) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        (trap, model, view)
    }

    // ------------------------------------------------- deleting under Qt's feet

    /// Removing a selected row makes the view change the selection, in the
    /// middle of which the callback drops the view.
    fn view_dropped_in_its_own_selection_callback(ui: KdeUiThread) {
        let rows = Rows::new([(0, vec![1, 2, 3])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = new_tree_view(ui);
        view.set_model(ui, &model).unwrap();
        view.show(ui).unwrap();
        KdeApplication::process_events(ui);
        view.select_row(ui, &model, KdeRowId(1), false).unwrap();

        let kept: Rc<RefCell<Option<KdeQtOwned<qt::QTreeView>>>> = Rc::default();
        view.on_selection_changed(ui, {
            let kept = Rc::clone(&kept);
            move |_ui| drop(kept.take())
        })
        .unwrap();
        *kept.borrow_mut() = Some(view);

        model.remove_rows(ui, ROOT, 0, 0, || rows.edit(ROOT, |rows| _ = rows.remove(0)));
        assert!(kept.borrow().is_none(), "the callback ran");
        KdeApplication::process_events(ui);
    }

    fn model_dropped_while_asked(ui: KdeUiThread) {
        let (trap, model, _view) = trapped_view(ui);
        model.cells_changed(ui, ROOT, 0, 99);
        trap.spring(ui, move || drop(model));
        KdeApplication::process_events(ui);
    }

    /// `~QWidget` deletes the children, whose handlers' captured values are
    /// dropped, one of which has a `Drop` that uses the window.
    fn window_used_while_its_children_are_destroyed(ui: KdeUiThread) {
        #[derive(Debug)]
        struct UsesTheWindow {
            window: KdeQtParented<qt::KXmlGuiWindow>,
            found_it_gone: Rc<Cell<Option<bool>>>,
        }
        impl Drop for UsesTheWindow {
            fn drop(&mut self) {
                let ui = KdeUiThread::current().expect("dropped by Qt, on its thread");
                let title = self.window.set_window_title(ui, "I am being destroyed");
                self.found_it_gone.set(Some(title.is_err()));
                let _ = self.window.setup_gui(ui, KdeStandardWindowOptions::DEFAULT, "none.rc");
            }
        }

        let window = new_xml_gui_window(ui);
        let model = KdeItemModel::new(ui, Rows::new([(0, vec![1, 2, 3])]));
        let view = window.set_central_widget(ui, new_tree_view(ui)).unwrap();
        view.set_model(ui, &model).unwrap();
        let found_it_gone = Rc::new(Cell::new(None));
        let user = UsesTheWindow { window: window.clone(), found_it_gone: Rc::clone(&found_it_gone) };
        view.on_selection_changed(ui, move |_ui| _ = &user).unwrap();
        window.show(ui).unwrap();
        KdeApplication::process_events(ui);
        window.close(ui).unwrap();

        // The window is deleted in the event loop, so what was found is looked at there.
        EXPECTED_IN_THE_LOOP.set(1);
        again(ui, move |ui| {
            let _keep = &model;
            if window.is_alive(ui) {
                return true;
            }
            assert_eq!(found_it_gone.get(), Some(true), "a window under destruction is gone");
            EXPECTED_IN_THE_LOOP.set(0);
            false
        });
    }

    fn handler_replaces_itself_and_its_action(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let actions = window.action_collection(ui).unwrap();
        let first = actions.add_action(ui, "polish").unwrap();
        let ran = Rc::new(Cell::new(0));
        first
            .on_triggered(ui, {
                let (first, actions, ran) = (first.clone(), actions.clone(), Rc::clone(&ran));
                move |ui| {
                    first.on_triggered(ui, counting(&ran)).unwrap();
                    let second = actions.add_action(ui, "polish").unwrap();
                    second.set_text(ui, "Second").unwrap();
                    // What was captured is still here although nothing else holds it.
                    ran.set(ran.get() + 1);
                }
            })
            .unwrap();
        first.trigger(ui).unwrap();
        assert_eq!(ran.get(), 1);
        println!("the replaced action is {}", if first.is_alive(ui) { "alive" } else { "gone" });
        actions.action(ui, "polish").unwrap().unwrap().trigger(ui).unwrap();
    }

    fn standard_action_of_every_number(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let actions = window.action_collection(ui).unwrap();
        for id in 0..200 {
            for _ in 0..2 {
                if let Some(action) = actions.add_standard_action(ui, id).unwrap() {
                    action.set_text(ui, "x").unwrap();
                }
            }
        }
        actions.add_action(ui, "").unwrap();
        actions.action_names(ui).unwrap();
    }

    // ------------------------------------------------------ rows that are untrue

    /// Two persistent indexes of one row at different places would become one
    /// after a sort, and Qt would forget the first and leave it dangling. What
    /// follows the sort is what then read freed memory.
    fn rows_that_moved_unannounced(ui: KdeUiThread) {
        let rows = Rows::new([(0, (1..=9).collect())]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        view.select_row(ui, &model, KdeRowId(1), false).unwrap();
        rows.edit(ROOT, |rows| rows.swap(0, 5));
        view.select_row(ui, &model, KdeRowId(1), true).unwrap();
        model.permute_rows(ui, || rows.edit(ROOT, |rows| rows.reverse()));
        drop(model);
        KdeApplication::process_events(ui);
        view.selected_rows(ui).unwrap();
        // Lets go of the persistent indexes that the selection held.
        let other = KdeItemModel::new(ui, Rows::new([(0, vec![1])]));
        view.set_model(ui, &other).unwrap();
    }

    fn indexes_that_are_not_there(ui: KdeUiThread) {
        let rows = Rows::new([(0, vec![1, 2, 3])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        view.set_column_width(ui, 1_000_000, -5).unwrap();
        view.set_expanded(ui, &model, KdeRowId(77), true).unwrap();
        view.select_row(ui, &model, KdeRowId(77), false).unwrap();
        model.cells_changed(ui, ROOT, 2, 0);
        model.cells_changed(ui, KdeRowId(77), 0, 5);

        // Refused before Qt hears of them, so that a caller may catch it.
        let refused = |change: &dyn Fn()| assert!(catch_unwind(AssertUnwindSafe(change)).is_err());
        refused(&|| model.insert_rows(ui, KdeRowId(77), 0, 0, || {}));
        refused(&|| model.insert_rows(ui, ROOT, 4, 4, || {}));
        refused(&|| model.insert_rows(ui, ROOT, 1, 0, || {}));
        refused(&|| model.remove_rows(ui, ROOT, 0, 3, || {}));
        KdeApplication::process_events(ui);
        view.select_all(ui).unwrap();
        assert_eq!(view.selected_rows(ui).unwrap().len(), 1);
    }

    fn another_models_row_is_selected(ui: KdeUiThread) {
        let shown = KdeItemModel::new(ui, Rows::new([(0, vec![1, 2, 3])]));
        let other = KdeItemModel::new(ui, Rows::new([(0, vec![7, 8, 9])]));
        let view = view_of(ui, &shown);
        view.select_row(ui, &other, KdeRowId(9), false).unwrap();
        view.set_expanded(ui, &other, KdeRowId(9), true).unwrap();
        assert_eq!(view.selected_rows(ui).unwrap(), [], "the row is not one of this view's");
        drop(other);
        KdeApplication::process_events(ui);
    }

    // ------------------------------------------------- calling back at a bad time

    fn cell_changes_the_view(ui: KdeUiThread) {
        let (trap, model, view) = trapped_view(ui);
        let other = KdeItemModel::new(ui, Rows::new([]));
        model.cells_changed(ui, ROOT, 0, 99);
        trap.spring(ui, move || view.set_model(ui, &other).unwrap());
    }

    fn cell_runs_the_event_loop(ui: KdeUiThread) {
        let (trap, model, _view) = trapped_view(ui);
        model.cells_changed(ui, ROOT, 0, 99);
        trap.spring(ui, move || KdeApplication::process_events(ui));
    }

    fn model_changed_inside_its_own_change(ui: KdeUiThread) {
        let rows = Rows::new([(0, (1..=9).collect())]);
        let model = Rc::new(KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>));
        let view = view_of(ui, &model);
        view.select_row(ui, &model, KdeRowId(1), false).unwrap();
        view.on_selection_changed(ui, {
            let (model, rows) = (Rc::clone(&model), Rc::clone(&rows));
            move |ui| model.reset(ui, || rows.edit(ROOT, Vec::clear))
        })
        .unwrap();
        model.remove_rows(ui, ROOT, 0, 0, || rows.edit(ROOT, |rows| _ = rows.remove(0)));
    }

    /// `beginInsertRows` without its end, if it were let through.
    fn switch_panics(ui: KdeUiThread) {
        let model = KdeItemModel::new(ui, Rows::new([(0, vec![1])]));
        let _view = view_of(ui, &model);
        let _ = catch_unwind(AssertUnwindSafe(|| model.insert_rows(ui, ROOT, 0, 0, || panic!("no rows today"))));
        println!("it was let through");
    }

    fn fewer_rows_than_announced(ui: KdeUiThread) {
        let rows = Rows::new([(0, vec![1])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let _view = view_of(ui, &model);
        model.insert_rows(ui, ROOT, 0, 999, || rows.edit(ROOT, |rows| rows.push(KdeRowId(2))));
    }

    /// The compiler does not stop this; the `RefCell` does.
    fn borrowed_source(ui: KdeUiThread) {
        let rows = Rows::new([(0, vec![1])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        let _borrow = rows.below.borrow_mut();
        view.select_all(ui).unwrap();
    }

    /// Drops what the view is in.
    type DropsAll = Rc<dyn Fn()>;

    /// A view in a widget of ours, which the function returned with it drops.
    fn view_in_an_owned_widget(ui: KdeUiThread) -> (KdeQtParented<qt::QTreeView>, KdeItemModel, DropsAll) {
        let outer = new_widget(ui);
        let view = lay_out_as_column(ui, &outer).unwrap().add_row(ui, new_tree_view(ui), 1, KdeRowFill::FullWidth).unwrap();
        let model = KdeItemModel::new(ui, Rows::new([(0, vec![1, 2, 3])]));
        view.set_model(ui, &model).unwrap();
        outer.show(ui).unwrap();
        KdeApplication::process_events(ui);
        let kept = RefCell::new(Some(outer));
        (view, model, Rc::new(move || drop(kept.take())))
    }

    /// What a callback drops waits for the event loop, and so none may begin inside it.
    fn event_loop_is_begun_in_a_callback(ui: KdeUiThread) {
        let (view, _model, drop_all) = view_in_an_owned_widget(ui);
        view.on_viewport_resized(ui, move |ui| {
            drop_all();
            let turns = Cell::new(0);
            again(ui, move |ui| {
                turns.set(turns.get() + 1);
                if turns.get() == 9 {
                    KdeApplication::quit(ui);
                }
                turns.get() < 9
            });
            if let Some(application) = APPLICATION.take() {
                application.run();
            }
        })
        .unwrap();
        view.resize(ui, 123, 456).unwrap();
        println!("the loop ran in the callback");
    }

    /// KDE's shortcut editor runs a loop until it is closed, here before there is another.
    fn dialog_with_a_loop_of_its_own_in_a_callback(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        window.setup_gui(ui, KdeStandardWindowOptions::KEYS | KdeStandardWindowOptions::CREATE, "none.rc").unwrap();
        let shortcuts = window.action_collection(ui).unwrap().action(ui, "options_configure_keybinding").unwrap().unwrap();
        let (view, _model, drop_all) = view_in_an_owned_widget(ui);
        view.on_viewport_resized(ui, {
            let view = view.clone();
            move |ui| {
                drop_all();
                let (turns, view) = (Cell::new(0), view.clone());
                again(ui, move |ui| {
                    turns.set(turns.get() + 1);
                    if turns.get() == 9 {
                        assert!(view.is_alive(ui), "Qt is still resizing it");
                        // Nothing here can close the dialog.
                        std::process::exit(0);
                    }
                    true
                });
                shortcuts.trigger(ui).unwrap();
            }
        })
        .unwrap();
        view.resize(ui, 123, 456).unwrap();
        panic!("the dialog did not wait");
    }

    /// The other callbacks a view has, as `view_dropped_in_its_own_selection_callback`.
    fn view_dropped_in_each_of_its_callbacks(ui: KdeUiThread) {
        type View = KdeQtParented<qt::QTreeView>;
        type Connect = fn(KdeUiThread, &View, DropsAll);
        type Provoke = fn(KdeUiThread, &View, &KdeItemModel);

        let callbacks: [(Connect, Provoke); 4] = [
            (|ui, view, drop_all| view.on_viewport_resized(ui, move |_ui| drop_all()).unwrap(), |ui, view, _| view.resize(ui, 123, 456).unwrap()),
            (|ui, view, drop_all| view.on_column_resized(ui, move |_ui, _, _| drop_all()).unwrap(), |ui, view, _| view.set_column_width(ui, 0, 77).unwrap()),
            (
                |ui, view, drop_all| view.on_sort_asked(ui, move |_ui, _, _| drop_all()).unwrap(),
                |ui, view, _| view.set_sort_indicator(ui, Some((1, KdeSortOrder::Descending))).unwrap(),
            ),
            (
                |ui, view, drop_all| view.on_row_activated(ui, KdeRowGesture::AsTheUserHasSet, move |_ui, _| drop_all()).unwrap(),
                |ui, view, model| view.activate_row(ui, model, KdeRowId(2)).unwrap(),
            ),
        ];
        for (connect, provoke) in callbacks {
            let (view, model, drop_all) = view_in_an_owned_widget(ui);
            let ran = Rc::new(Cell::new(0));
            connect(ui, &view, {
                let ran = Rc::clone(&ran);
                Rc::new(move || {
                    ran.set(ran.get() + 1);
                    drop_all();
                })
            });
            provoke(ui, &view, &model);
            KdeApplication::process_events(ui);
            assert!(ran.get() > 0, "the callback ran");
        }
    }

    fn window_closed_while_it_asks(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        window.show(ui).unwrap();
        window
            .on_close_asked(ui, {
                let window = window.clone();
                move |ui| {
                    // Replaced, closed again, and its content deleted, before it has answered.
                    window.on_close_asked(ui, |_ui| true).unwrap();
                    window.close(ui).unwrap();
                    window.set_central_widget(ui, new_widget(ui)).unwrap();
                    KdeApplication::process_events(ui);
                    true
                }
            })
            .unwrap();
        window.set_central_widget(ui, new_tree_view(ui)).unwrap();
        window.close(ui).unwrap();
        KdeApplication::process_events(ui);
    }

    fn window_closed_when_its_dialog_is_answered(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        window.show(ui).unwrap();
        let dialog = new_file_dialog(ui, &window, KdeFileChoice::OneFile).unwrap();
        let answered = Rc::new(Cell::new(false));
        dialog
            .on_chosen(ui, {
                let (window, dialog, answered) = (window.clone(), dialog.clone(), Rc::clone(&answered));
                move |ui, chosen| {
                    assert_eq!(chosen, None);
                    window.close(ui).unwrap();
                    dialog.on_chosen(ui, |_ui, _| {}).unwrap();
                    dialog.open_over_its_parent(ui).unwrap();
                    answered.set(true);
                }
            })
            .unwrap();
        dialog.open_over_its_parent(ui).unwrap();
        KdeApplication::process_events(ui);
        dialog.close(ui).unwrap();
        assert!(answered.get());
    }

    /// The menu belongs to one window and the button that shows it to another.
    fn menu_deleted_under_its_hamburger(ui: KdeUiThread) {
        let (with_menu, with_button) = (new_xml_gui_window(ui), new_xml_gui_window(ui));
        let menu = new_menu(ui, &with_menu).unwrap();
        let actions = with_button.action_collection(ui).unwrap();
        let hamburger = actions.add_standard_action(ui, qt::KSTANDARDACTION_STANDARDACTION_HAMBURGERMENU).unwrap().unwrap();
        let hamburger: KdeQtParented<qt::KHamburgerMenu> = hamburger.downcast(ui).unwrap().unwrap();
        let of_the_other = with_menu.action_collection(ui).unwrap().add_action(ui, "polish").unwrap();
        hamburger.set_menu(ui, &menu).unwrap();
        hamburger.set_show_menu_bar_action(ui, &of_the_other).unwrap();
        menu.add_action(ui, &of_the_other).unwrap();
        menu.add_separator(ui).unwrap();
        for window in [&with_menu, &with_button] {
            window.show(ui).unwrap();
        }
        with_menu.close(ui).unwrap();

        EXPECTED_IN_THE_LOOP.set(1);
        again(ui, move |ui| {
            if menu.is_alive(ui) {
                return true;
            }
            let another = new_menu(ui, &with_button).unwrap();
            hamburger.set_menu(ui, &another).unwrap();
            with_button.close(ui).unwrap();
            EXPECTED_IN_THE_LOOP.set(0);
            false
        });
    }

    /// Qt would walk up from parent to parent for ever.
    fn widget_put_inside_itself(ui: KdeUiThread) {
        let refused = |put: &dyn Fn()| assert!(catch_unwind(AssertUnwindSafe(put)).is_err(), "it was let through");
        let whole = || {
            let outer = new_widget(ui);
            let column = lay_out_as_column(ui, &outer).unwrap();
            let stack = column.add_row(ui, new_stacked_widget(ui), 0, KdeRowFill::FullWidth).unwrap();
            let page = stack.add_page(ui, new_widget(ui)).unwrap();
            let inner = lay_out_as_column(ui, &page).unwrap();
            (outer, column, stack, inner)
        };
        refused(&|| {
            let (outer, _, _, inner) = whole();
            inner.add_row(ui, outer, 0, KdeRowFill::FullWidth).unwrap();
        });
        refused(&|| {
            let (outer, column, ..) = whole();
            column.add_row(ui, outer, 0, KdeRowFill::FullWidth).unwrap();
        });
        refused(&|| {
            let (outer, _, stack, _) = whole();
            stack.add_page(ui, outer).unwrap();
        });
        // A second layout would own nothing that is put in it.
        refused(&|| _ = lay_out_as_column(ui, &whole().0));
        refused(&|| _ = lay_out_as_column(ui, &new_stacked_widget(ui)));
    }

    /// Qt is told that no row has a parent, and must not be shown one that has.
    fn flat_model_whose_rows_have_rows(ui: KdeUiThread) {
        let rows = Rows::new([(0, vec![1, 2]), (1, vec![3, 4])]);
        let model = KdeItemModel::new_flat(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        assert_eq!(model.row_count_qt_sees(ui, KdeRowId(1)), 0);
        view.set_expanded(ui, &model, KdeRowId(1), true).unwrap();
        view.select_row(ui, &model, KdeRowId(3), true).unwrap();
        assert_eq!(view.selected_rows(ui).unwrap(), []);
        view.select_all(ui).unwrap();
        model.permute_rows(ui, || rows.edit(ROOT, |rows| rows.reverse()));
        model.remove_rows(ui, ROOT, 0, 0, || rows.edit(ROOT, |rows| _ = rows.remove(0)));
        assert_eq!(view.selected_rows(ui).unwrap().len(), 1);
        KdeApplication::process_events(ui);
    }

    /// What C++ writes into belongs to the skeleton, which goes with the window; whoever still has it reads its last value.
    fn window_goes_as_its_settings_are_applied(ui: KdeUiThread) {
        let window = Rc::new(RefCell::new(Some(new_widget(ui))));
        let (dialog, skeleton) = new_config_dialog(ui, window.borrow().as_ref().unwrap(), "going", KdeConfigDialogFace::Auto, false).unwrap();
        let value = skeleton.add_flag(ui, "polished", false, false).unwrap();
        let page = new_widget(ui);
        let column = lay_out_as_column(ui, &page).unwrap();
        let check_box = column.add_row(ui, new_check_box(ui, "Polished"), 0, KdeRowFill::FullWidth).unwrap();
        check_box.be_the_control_of(ui, "polished").unwrap();
        dialog.add_settings_page(ui, page, "Bowls", "configure", "Bowls").unwrap();
        dialog.on_settings_applied(ui, {
            let window = Rc::clone(&window);
            move |_ui| drop(window.borrow_mut().take())
        }).unwrap();
        dialog.show(ui).unwrap();
        check_box.set_on(ui, true).unwrap();
        assert!(dialog.press_settings_button(ui, KdeSettingsButton::Apply).unwrap());
        KdeApplication::process_events(ui);
        assert!(window.borrow().is_none(), "nothing was applied");
        assert!(value.get());
        value.set(false);
        // A window that is dropped in a callback goes in the event loop, which runs after this: the slot of the click has returned by then.
        assert!(dialog.is_alive(ui));
    }

    /// The second takes the place of the first in the skeleton, and both are still written to.
    fn settings_of_one_name(ui: KdeUiThread) {
        let window = new_widget(ui);
        let (dialog, skeleton) = new_config_dialog(ui, &window, "twice", KdeConfigDialogFace::Auto, false).unwrap();
        let first = skeleton.add_flag(ui, "polished", true, false).unwrap();
        let second = skeleton.add_position(ui, "polished", 3, 0).unwrap();
        dialog.show(ui).unwrap();
        dialog.press_settings_button(ui, KdeSettingsButton::Defaults).unwrap();
        drop(first);
        KdeApplication::process_events(ui);
        drop(window);
        assert_eq!(second.get(), 3);
    }

    fn handler_panics(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let action = window.action_collection(ui).unwrap().add_action(ui, "polish").unwrap();
        action.on_triggered(ui, |_ui| panic!("the polish is empty")).unwrap();
        action.trigger(ui).unwrap();
    }
}
