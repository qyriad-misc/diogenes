//! The toolkit's promises, tried on the real Qt: `cargo test -p
//! diogenes-kde-toolkit` in the dev shell. No display is needed; it runs on
//! Qt's `offscreen` platform unless `QT_QPA_PLATFORM` says otherwise.

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::process::ExitCode;
    use std::rc::Rc;

    use diogenes_kde_toolkit::{
        KdeActionCollectionMethods, KdeActionMethods, KdeApplication, KdeApplicationIdentity, KdeCellValue, KdeItemModel,
        KdeItemModelSource, KdeMainWindowMethods, KdeQtHandle, KdeRowId, KdeRowPlace, KdeSelectedRows, KdeStandardWindowOptions,
        KdeStartError, KdeTreeViewMethods, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods, KdeXmlGuiWindowMethods, new_tree_view,
        new_xml_gui_window, qt,
    };

    const IDENTITY: KdeApplicationIdentity<'static> = KdeApplicationIdentity {
        component_name: "toolkit-against-qt",
        translation_domain: "toolkit-against-qt",
        display_name: "Toolkit Against Qt",
        version: "0.0.0",
        short_description: "The tests of diogenes-kde-toolkit",
        license: qt::KABOUTLICENSE_LICENSEKEY_UNKNOWN,
        organization_domain: "example.org",
        desktop_file_name: "org.example.toolkit-against-qt",
        bug_address: "https://example.org/bugs",
    };

    type Test = fn(KdeUiThread);

    pub fn run() -> ExitCode {
        if std::env::var_os("QT_QPA_PLATFORM").is_none() {
            // SAFETY: the first statement of the process's only thread.
            unsafe { std::env::set_var("QT_QPA_PLATFORM", "offscreen") };
        }
        assert!(KdeUiThread::current().is_none(), "no thread is the UI thread before there is an application");
        let application = KdeApplication::new(IDENTITY, std::env::args_os()).expect("the application starts");
        let ui = application.ui();
        assert_eq!(KdeApplication::new(IDENTITY, []).unwrap_err(), KdeStartError::AlreadyStarted);
        assert!(std::thread::spawn(|| KdeUiThread::current().is_none()).join().unwrap(), "and only one is afterwards");

        let tests: &[(&str, Test)] = &[
            ("an owned widget is deleted by dropping it", an_owned_widget_is_deleted_by_dropping_it),
            ("actions are in the window's collection", actions_are_in_the_windows_collection),
            ("select all is one range", select_all_is_one_range),
            ("rows come and go, and the selection stays with its rows", rows_come_and_go),
            ("a sort carries selection with the rows", a_sort_carries_selection),
            ("a model may be dropped before its view", a_model_may_be_dropped_before_its_view),
        ];
        for (name, test) in tests {
            test(ui);
            println!("ok  {name}");
        }

        // The rest needs the event loop.
        let steps = in_the_event_loop(ui);
        let status = application.run();
        assert_eq!(steps.get(), 2, "every step in the event loop ran");
        println!("ok  a waker runs once per wake, never at once, from any thread");
        println!("ok  closing a window deletes it, and with it its actions and widgets, replaced ones too");
        status
    }

    fn an_owned_widget_is_deleted_by_dropping_it(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let before = new_tree_view(ui);
        let view = window.set_central_widget(ui, before).unwrap();
        assert!(view.is_alive(ui));
        // Never adopted: dropping deletes it. Sanitizers see it if not.
        drop(new_tree_view(ui));
    }

    /// A liveness probe spelled as what it means here.
    trait Alive: KdeQtHandle {
        fn is_alive(&self, ui: KdeUiThread) -> bool {
            self.raw(ui).is_ok()
        }
    }
    impl<H: KdeQtHandle> Alive for H {}

    fn actions_are_in_the_windows_collection(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let actions = window.action_collection(ui).unwrap();

        let open = actions.add_standard_action(ui, qt::KSTANDARDACTION_STANDARDACTION_OPEN).unwrap().unwrap();
        assert_eq!(open.name(ui).unwrap(), "file_open");
        assert!(actions.add_standard_action(ui, qt::KSTANDARDACTION_STANDARDACTION_ACTIONNONE).unwrap().is_none());

        let ours = actions.add_action(ui, "polish-the-shell").unwrap();
        ours.set_text(ui, "&Polish").unwrap();
        ours.set_icon_name(ui, "edit-clear").unwrap();
        ours.set_default_shortcut(ui, "Ctrl+Shift+P").unwrap();
        assert_eq!(actions.action_names(ui).unwrap(), ["open_kcommand_bar", "file_open", "polish-the-shell"], "the first is the window's own, from birth");
        assert!(actions.action(ui, "polish-the-shell").unwrap().is_some());
        assert!(actions.action(ui, "no-such-action").unwrap().is_none());

        let (first, second) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        ours.on_triggered(ui, counting(&first)).unwrap();
        ours.trigger(ui).unwrap();
        ours.on_triggered(ui, counting(&second)).unwrap();
        ours.trigger(ui).unwrap();
        ours.set_enabled(ui, false).unwrap();
        assert!(!ours.is_enabled(ui).unwrap());
        ours.trigger(ui).unwrap();
        assert_eq!((first.get(), second.get()), (1, 1), "the second handler replaced the first, and a disabled action is not triggered");
        assert_eq!(Rc::strong_count(&first), 1, "the replaced handler was dropped");

        window.setup_gui(ui, KdeStandardWindowOptions::KEYS | KdeStandardWindowOptions::CREATE, "toolkit-against-qtui.rc").unwrap();
        let names = actions.action_names(ui).unwrap();
        assert!(names.iter().any(|name| name == "options_configure_keybinding"), "{names:?}");
        assert!(!names.iter().any(|name| name == "options_configure_toolbars"), "only what was asked for: {names:?}");
    }

    fn counting(counter: &Rc<Cell<u32>>) -> impl Fn(KdeUiThread) + 'static {
        let counter = Rc::clone(counter);
        move |_ui| counter.set(counter.get() + 1)
    }

    // ------------------------------------------------------------- the model

    /// Rows as a list of children per parent, changed in place.
    #[derive(Debug, Default)]
    struct Rows {
        below: RefCell<HashMap<KdeRowId, Vec<KdeRowId>>>,
    }

    impl Rows {
        fn new(below: impl IntoIterator<Item = (usize, Vec<usize>)>) -> Rc<Self> {
            let below = below.into_iter().map(|(parent, rows)| (KdeRowId(parent), rows.into_iter().map(KdeRowId).collect()));
            Rc::new(Rows { below: RefCell::new(below.collect()) })
        }

        fn edit(&self, parent: KdeRowId, edit: impl FnOnce(&mut Vec<KdeRowId>)) {
            edit(self.below.borrow_mut().entry(parent).or_default());
        }
    }

    impl KdeItemModelSource for Rows {
        fn row_count(&self, parent: KdeRowId) -> usize {
            self.below.borrow().get(&parent).map_or(0, Vec::len)
        }

        fn column_count(&self) -> usize {
            2
        }

        fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId> {
            self.below.borrow().get(&parent)?.get(row).copied()
        }

        fn place_of(&self, wanted: KdeRowId) -> Option<KdeRowPlace> {
            self.below
                .borrow()
                .iter()
                .find_map(|(&parent, rows)| Some(KdeRowPlace { parent, row: rows.iter().position(|&row| row == wanted)? }))
        }

        fn cell(&self, row: KdeRowId, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            match role {
                qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(format!("Muschel {} · {column}", row.0)),
                qt::QT_ITEMDATAROLE_DECORATIONROLE if column == 0 => KdeCellValue::ThemeIcon("folder".to_owned()),
                _ => KdeCellValue::Unset,
            }
        }

        fn heading(&self, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            match role {
                qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(["Name", "Size"][column].to_owned()),
                _ => KdeCellValue::Unset,
            }
        }
    }

    const ROOT: KdeRowId = KdeRowId::ROOT;

    /// Shown once, so that the view has laid out and painted: that is when Qt asks for everything.
    fn view_of(ui: KdeUiThread, model: &KdeItemModel) -> diogenes_kde_toolkit::KdeQtParented<qt::QTreeView> {
        let window = new_xml_gui_window(ui);
        let view = window.set_central_widget(ui, new_tree_view(ui)).unwrap();
        view.set_uniform_row_heights(ui, true).unwrap();
        view.set_selection_mode(ui, qt::QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION).unwrap();
        view.set_model(ui, model).unwrap();
        window.show(ui).unwrap();
        KdeApplication::process_events(ui);
        view
    }

    fn select_all_is_one_range(ui: KdeUiThread) {
        let rows = Rows::new([(0, (1..=1000).collect())]);
        let model = KdeItemModel::new(ui, rows);
        let view = view_of(ui, &model);
        assert_eq!(view.selected_rows(ui).unwrap(), []);

        let changes = Rc::new(Cell::new(0));
        view.on_selection_changed(ui, counting(&changes)).unwrap();
        view.select_all(ui).unwrap();
        assert_eq!(view.selected_rows(ui).unwrap(), [KdeSelectedRows { parent: ROOT, top: 0, bottom: 999 }]);
        assert_eq!(changes.get(), 1);
    }

    fn rows_come_and_go(ui: KdeUiThread) {
        let rows = Rows::new([(0, vec![1, 2, 3]), (2, vec![21, 22])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        view.set_expanded(ui, &model, KdeRowId(2), true).unwrap();
        view.select_row(ui, &model, KdeRowId(22), false).unwrap();
        assert_eq!(view.selected_rows(ui).unwrap(), [KdeSelectedRows { parent: KdeRowId(2), top: 1, bottom: 1 }]);

        model.insert_rows(ui, KdeRowId(2), 0, 1, || rows.edit(KdeRowId(2), |rows| drop(rows.splice(0..0, [KdeRowId(23), KdeRowId(24)]))));
        assert_eq!(view.selected_rows(ui).unwrap(), [KdeSelectedRows { parent: KdeRowId(2), top: 3, bottom: 3 }]);

        model.remove_rows(ui, ROOT, 0, 0, || rows.edit(ROOT, |rows| _ = rows.remove(0)));
        model.cells_changed(ui, KdeRowId(2), 0, 3);
        KdeApplication::process_events(ui);
        assert_eq!(view.selected_rows(ui).unwrap(), [KdeSelectedRows { parent: KdeRowId(2), top: 3, bottom: 3 }]);

        model.remove_rows(ui, KdeRowId(2), 3, 3, || rows.edit(KdeRowId(2), |rows| _ = rows.remove(3)));
        assert_eq!(view.selected_rows(ui).unwrap(), [], "a removed row is not selected");

        model.reset(ui, || rows.edit(ROOT, Vec::clear));
        KdeApplication::process_events(ui);
    }

    fn a_sort_carries_selection(ui: KdeUiThread) {
        let rows = Rows::new([(0, (1..=9).collect()), (5, vec![51, 52, 53])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        view.set_expanded(ui, &model, KdeRowId(5), true).unwrap();
        view.select_row(ui, &model, KdeRowId(2), false).unwrap();
        view.select_row(ui, &model, KdeRowId(51), true).unwrap();

        model.permute_rows(ui, || {
            rows.edit(ROOT, |rows| rows.reverse());
            rows.edit(KdeRowId(5), |rows| rows.reverse());
        });
        KdeApplication::process_events(ui);

        let mut selected = view.selected_rows(ui).unwrap();
        selected.sort_by_key(|rows| rows.parent.0);
        assert_eq!(selected, [
            KdeSelectedRows { parent: ROOT, top: 7, bottom: 7 },
            KdeSelectedRows { parent: KdeRowId(5), top: 2, bottom: 2 },
        ]);
    }

    fn a_model_may_be_dropped_before_its_view(ui: KdeUiThread) {
        let rows = Rows::new([(0, vec![1, 2, 3])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        view.select_all(ui).unwrap();
        drop(model);
        KdeApplication::process_events(ui);
        assert_eq!(view.selected_rows(ui).unwrap(), []);
        assert_eq!(Rc::strong_count(&rows), 1, "nothing of the model is left to ask the source");
    }

    // -------------------------------------------------------- the event loop

    /// Counts the steps that finished; the last one ends the loop.
    fn in_the_event_loop(ui: KdeUiThread) -> Rc<Cell<u32>> {
        const FROM_THREADS: u32 = 4 * 250;
        let steps = Rc::new(Cell::new(0));
        let woken = Rc::new(Cell::new(0));

        let waker = KdeUiThreadWaker::new(ui, {
            let (steps, woken) = (Rc::clone(&steps), Rc::clone(&woken));
            move |ui| {
                woken.set(woken.get() + 1);
                if woken.get() == FROM_THREADS + 1 {
                    steps.set(steps.get() + 1);
                    close_a_window(ui, Rc::clone(&steps));
                }
            }
        });
        waker.wake();
        assert_eq!(woken.get(), 0, "waking on the UI thread does not run anything at once");
        for _ in 0..4 {
            std::thread::spawn(move || (0..FROM_THREADS / 4).for_each(|_| waker.wake()));
        }
        steps
    }

    fn close_a_window(ui: KdeUiThread, steps: Rc<Cell<u32>>) {
        let window = new_xml_gui_window(ui);
        let action = window.action_collection(ui).unwrap().add_action(ui, "polish-the-shell").unwrap();
        let handler = Rc::new(Cell::new(0));
        action.on_triggered(ui, counting(&handler)).unwrap();
        let replaced = window.set_central_widget(ui, new_tree_view(ui)).unwrap();
        let central = window.set_central_widget(ui, new_tree_view(ui)).unwrap();
        window.show(ui).unwrap();
        assert!(window.close(ui).unwrap());

        // The window goes in a later turn of the loop; so does each of these.
        let waker = Rc::new(Cell::new(None::<KdeUiThreadWaker>));
        let turns = Cell::new(0);
        waker.set(Some(KdeUiThreadWaker::new(ui, {
            let waker = Rc::clone(&waker);
            move |ui| {
                turns.set(turns.get() + 1);
                if window.is_alive(ui) && turns.get() < 100 {
                    waker.get().expect("set below").wake();
                    return;
                }
                let gone = window.show(ui).expect_err("a closed main window is deleted");
                assert_eq!(gone.to_string(), "the KXmlGuiWindow this handle referred to has been deleted by Qt");
                assert!(!replaced.is_alive(ui) && !central.is_alive(ui) && action.trigger(ui).is_err());
                assert_eq!(Rc::strong_count(&handler), 1, "the handler went with its action");
                steps.set(steps.get() + 1);
                KdeApplication::quit(ui);
            }
        })));
        waker.get().expect("set above").wake();
    }
}
