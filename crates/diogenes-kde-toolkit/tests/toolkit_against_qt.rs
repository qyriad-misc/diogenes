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
mod support;

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::{Cell, RefCell};
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::time::Duration;

    use diogenes_kde_toolkit::{
        KdeActionCollectionMethods, KdeActionMethods, KdeApplication, KdeCellValue, KdeItemModel, KdeItemModelSource, KdeMainWindowMethods,
        KdeColumnMethods, KdeDialogMethods, KdeGuiItemOf, KdeGuiItemText, KdeIncomingFile, KdeNameHolder, KdeJobAmount, KdeJobHandlers, KdeJobMethods, KdeJobProgress, KdeLabelMethods, KdeLocaleFormat, KdeMessageDialogAnswer, KdeMessageDialogButtons, KdeMessageDialogKind, KdeMessageDialogMethods, KdeMessageDialogReturn, KdeNoticeKind, KdeNoticeTitle, KdeRenameDialogResult, KdeRowFill, KdeSkipDialogResult, KdeMenuMethods, KdeMimeDatabase, KdeStandardKeys, KdeTabWidgetMethods, KdeRowGesture, KdeRowId, KdeRowPlace, KdeSeen, KdeSelectedRows, KdeSortOrder, KdeStackedWidgetMethods, KdeStandardWindowOptions, KdeStartError, KdeFactRowsMethods,
        KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, KdeUiThreadWaker,
        KdeWidgetMethods, KdeXmlGuiWindowMethods, is_still_to_be_asked, never_ask_again, lay_out_as_column, new_job, new_job_row, new_label, new_message_dialog, new_notice_dialog, new_rename_dialog, new_skip_dialog, new_stacked_widget, new_tab_widget, new_text_in_lines, new_tree_view, new_widget, new_window_job_tracker, new_xml_gui_window, qt, what_is_seen_in, what_return_presses, lay_out_as_fact_rows,
    };

    use diogenes_kde_qt6c_sys as sys;
    use diogenes_kde_toolkit::{KdeQtHandle as _, KdeQtOwned, KdeQtParented, KdeTextInLinesMethods as _};

    use crate::support::{Alive as _, IDENTITY, Rows, counting, view_of};

    type Test = fn(KdeUiThread);

    pub fn run() -> ExitCode {
        if std::env::var_os("QT_QPA_PLATFORM").is_none() {
            // SAFETY: the first statement of the process's only thread.
            unsafe { std::env::set_var("QT_QPA_PLATFORM", "offscreen") };
        }
        // What a window remembers goes nowhere near the user's own settings.
        let settings = std::env::temp_dir().join(format!("toolkit-against-qt-{}", std::process::id()));
        // SAFETY: as above.
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &settings) };
        write_a_theme(&settings.join("data/icons").join(A_THEME));
        // SAFETY: as above.
        unsafe { std::env::set_var("XDG_DATA_HOME", settings.join("data")) };
        assert!(KdeUiThread::current().is_none(), "no thread is the UI thread before there is an application");
        let application = KdeApplication::new(IDENTITY, std::env::args_os()).expect("the application starts");
        let ui = application.ui();
        assert_eq!(KdeApplication::new(IDENTITY, []).unwrap_err(), KdeStartError::AlreadyStarted);
        assert!(std::thread::spawn(|| KdeUiThread::current().is_none()).join().unwrap(), "and only one is afterwards");

        let tests: &[(&str, Test)] = &[
            ("an owned widget is deleted by dropping it", an_owned_widget_is_deleted_by_dropping_it),
            ("actions are in the window's collection", actions_are_in_the_windows_collection),
            ("select all is one range", select_all_is_one_range),
            ("a value has room for all of its lines, however it changes", a_value_has_room_for_all_of_its_lines),
            ("a text in lines is whole, as high as it is and no wider than there is room", a_text_in_lines_is_whole),
            ("a text in lines is copied as it is", a_text_in_lines_is_copied_as_it_is),
            ("Ctrl and the wheel do not enlarge a text in lines", ctrl_and_the_wheel_do_not_enlarge_a_text_in_lines),
            ("rows come and go, and the selection stays with its rows", rows_come_and_go),
            ("a sort carries selection with the rows", a_sort_carries_selection),
            ("a view says when it is resized, asked to sort and opened", a_view_says_what_was_done_to_it),
            ("the outward arrow closes a folder once, after what was to run before", the_outward_arrow_closes_a_folder_once),
            ("rows in a closed folder paint nothing until somebody asks", rows_in_a_closed_folder_paint_nothing),
            ("a window is asked before it closes, and remembers a note", a_window_is_asked_before_it_closes),
            ("a selection is replaced by ranges, and the current row stays", a_selection_is_replaced_by_ranges),
            ("a name with any character in it crosses whole", a_name_with_any_character_crosses_whole),
            ("a type without a picture has the one for any file", a_type_without_a_picture_has_the_one_for_any_file),
            ("a count that is added has the sign of its locale, and its digits", a_count_that_is_added_has_its_locales_sign),
            ("a model may be dropped before its view", a_model_may_be_dropped_before_its_view),
            ("a page goes to another window as it is", a_page_goes_to_another_window_as_it_is),
            ("tabs say what was asked of them", tabs_say_what_was_asked_of_them),
            ("Return in a message dialog presses what is asked for", return_presses_what_is_asked_for),
            ("a notice has our title, or KDE's for its kind", a_notice_has_a_title),
            ("a message dialog answers once, and KDE remembers what not to ask", a_message_dialog_answers_once),
            ("an action has the keys KDE has for changing tabs", an_action_has_kdes_keys_for_tabs),
            ("KDE's dialogs for a job's questions say what was pressed", dialogs_for_a_jobs_questions_say_what_was_pressed),
            ("a file that is called like markup is called so everywhere", names_are_no_markup),
            ("a job shows in a window, and asks before it is killed or suspended", a_job_shows_in_a_window_and_asks),
            ("an action that others drop down from is an action like any other", an_action_with_a_menu_is_an_action),
        ];
        for (name, test) in tests {
            test(ui);
            println!("ok  {name}");
        }

        // The rest needs the event loop.
        let steps = in_the_event_loop(ui);
        let status = application.run();
        std::fs::remove_dir_all(settings).expect("a test above has written there");
        assert_eq!(steps.get(), 2, "every step in the event loop ran");
        println!("ok  a waker runs once per wake, never at once, from any thread");
        println!("ok  a page is deleted by removing it from its stack");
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

    fn actions_are_in_the_windows_collection(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let actions = window.action_collection(ui).unwrap();

        let open = actions.add_standard_action(ui, qt::KSTANDARDACTION_STANDARDACTION_OPEN).unwrap().unwrap();
        assert_eq!(open.name(ui).unwrap(), "file_open");
        assert!(actions.add_standard_action(ui, qt::KSTANDARDACTION_STANDARDACTION_ACTIONNONE).unwrap().is_none());

        let ours = actions.add_action(ui, "polish-the-shell").unwrap();
        ours.set_text(ui, "&Polish").unwrap();
        ours.set_icon_name(ui, "edit-clear").unwrap();
        ours.set_default_shortcuts(ui, &["Ctrl+Shift+P"]).unwrap();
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

    // ------------------------------------------------------------- the model

    const ROOT: KdeRowId = KdeRowId::ROOT;

    /// Qt lays out what is inside before what it is in or after it, as it comes. The widget of the rows asks for as much as they need at one width,
    /// and gets another.
    fn a_value_has_room_for_all_of_its_lines(ui: KdeUiThread) {
        let place = new_widget(ui);
        place.resize(ui, 230, 400).unwrap();
        let column = lay_out_as_column(ui, &place).unwrap();
        let rows = column.add_row(ui, new_widget(ui), 0, KdeRowFill::FullWidth).unwrap();
        column.add_empty(ui, 1).unwrap();
        let facts = lay_out_as_fact_rows(ui, &rows).unwrap();
        let values: Vec<_> = ["Changed:", "A longer label:"].into_iter().map(|label| facts.add_fact(ui, new_label(ui, label), new_label(ui, "")).unwrap().1).collect();
        for value in &values {
            value.break_lines(ui).unwrap();
        }
        place.show(ui).unwrap();
        // No more than the window has room for in the font of a KDE session, which is larger than the one without.
        for words in 1..20 {
            let text = vec!["shore"; words].join(" ");
            for (value, text) in values.iter().zip([&*text, "one"]) {
                value.set_label_text(ui, text).unwrap();
            }
            // SAFETY: on the UI thread; the label and the layout, which starts with its QLayout, are alive.
            let [has, needs] = unsafe {
                sys::QLayout_Activate(facts.raw(ui).unwrap().as_ptr().cast());
                sys::QCoreApplication_ProcessEvents();
                let value = values[0].raw(ui).unwrap().as_ptr().cast::<sys::QWidget>();
                [sys::QWidget_Height(value), sys::QWidget_HeightForWidth(value, sys::QWidget_Width(value))]
            };
            assert!(has >= needs, "{words} words need {needs} and have {has}");
        }
    }

    /// A place so many pixels wide, with one such text in it below its label.
    /// A window, a place in it that is so wide, and a text in lines in that.
    ///
    /// The place is no window itself. How wide a window is the compositor says too: in a session it may answer late with the size that the window had
    /// before, and a test that had made it narrower would measure that, for good.
    fn in_lines(ui: KdeUiThread, width: i32) -> (KdeQtOwned<qt::QWidget>, KdeQtParented<qt::QWidget>, KdeQtParented<qt::QTextEdit>) {
        let window = new_widget(ui);
        window.resize(ui, width + 100, 600).unwrap();
        let place = lay_out_as_column(ui, &window).unwrap().add_row(ui, new_widget(ui), 0, KdeRowFill::Centred).unwrap();
        be_as_wide_as(ui, &place, width);
        let rows = lay_out_as_fact_rows(ui, &place).unwrap();
        let (_, field) = rows.add_fact_below(ui, new_label(ui, "A label:"), new_text_in_lines(ui, MOST_LINES)).unwrap();
        rows.end_with_empty(ui).unwrap();
        window.show(ui).unwrap();
        (window, place, field)
    }

    fn be_as_wide_as(ui: KdeUiThread, place: &KdeQtParented<qt::QWidget>, width: i32) {
        // SAFETY: on the UI thread; the place is alive.
        unsafe { sys::QWidget_SetFixedWidth(place.raw(ui).unwrap().as_ptr(), width) };
    }

    const MOST_LINES: u32 = 12;

    /// # Safety
    ///
    /// It was just returned by the C interface, for us to free.
    unsafe fn text_of(returned: sys::libqt_string) -> String {
        // SAFETY: the caller's promise.
        unsafe {
            let text = if returned.len == 0 { String::new() } else { String::from_utf8_lossy(std::slice::from_raw_parts(returned.data.cast(), returned.len)).into_owned() };
            sys::libqt_free(returned.data.cast_mut().cast());
            text
        }
    }

    fn a_text_in_lines_is_whole(ui: KdeUiThread) {
        let (_window, place, field) = in_lines(ui, 300);
        let raw: *mut sys::QWidget = field.raw(ui).unwrap().as_ptr().cast();
        // SAFETY: on the UI thread; the field is alive, and Qt is not in the middle of anything. The measures are a value for us to delete.
        let lines = || unsafe {
            sys::QCoreApplication_ProcessEvents();
            let measures = sys::QFontMetricsF_New(sys::QWidget_Font(raw));
            let lines = f64::from(sys::QWidget_Height(raw)) / sys::QFontMetricsF_LineSpacing(measures);
            sys::QFontMetricsF_Delete(measures);
            lines.round()
        };
        // SAFETY: as above; its scroll bar is its own and starts with its QAbstractSlider.
        let scrolls = || unsafe { sys::QAbstractSlider_Maximum(sys::QAbstractScrollArea_VerticalScrollBar(raw.cast()).cast()) > 0 };
        // SAFETY: as above; the string is for us to free.
        let shown = || unsafe { text_of(sys::QTextEdit_ToPlainText(raw.cast())) };

        // Without a place where a line could end.
        let long = "a".repeat(120);
        for text in ["<b>one</b>", &long, "one", ""] {
            field.set_text_in_lines(ui, text).unwrap();
            let (lines, scrolls) = (lines(), scrolls());
            assert!(if text == long { lines > 1.0 } else { lines == 1.0 }, "{text}: {lines} lines");
            assert_eq!((shown().as_str(), scrolls), (text, false));
        }

        field.set_text_in_lines(ui, &long).unwrap();
        let before = lines();
        be_as_wide_as(ui, &place, 150);
        let narrow = lines();
        assert!(narrow > before && !scrolls(), "{before} lines, and {narrow} in half of the width");
        be_as_wide_as(ui, &place, 300);
        assert_eq!(lines(), before, "the height goes back too");

        field.set_text_in_lines(ui, &"a\u{200f}".repeat(2_000)).unwrap();
        assert_eq!((lines(), scrolls()), (f64::from(MOST_LINES), true), "the rest is there to be scrolled to");
        // SAFETY: as above; the size is a value for us to delete.
        let (least, tool_tip) = unsafe {
            let least = sys::QLayout_MinimumSize(sys::QWidget_Layout(place.raw(ui).unwrap().as_ptr()));
            let width = sys::QSize_Width(least);
            sys::QSize_Delete(least);
            (width, text_of(sys::QWidget_ToolTip(raw)))
        };
        assert!(least < 150, "it would make what it is in {least} wide");
        assert_eq!(tool_tip, "");

        // SAFETY: as above; the font is copied and is ours to delete.
        unsafe {
            let font = sys::QFont_New5(sys::QWidget_Font(raw));
            sys::QFont_SetPointSize(font, 2 * sys::QFont_PointSize(font));
            sys::QWidget_SetFont(raw, font);
            sys::QFont_Delete(font);
        }
        assert_eq!((lines(), scrolls()), (f64::from(MOST_LINES), true), "as many lines of larger letters");
        field.set_text_in_lines(ui, "one").unwrap();
        assert_eq!(lines(), 1.0);
    }

    /// Qt's own turns every U+00A0 into a space.
    fn a_text_in_lines_is_copied_as_it_is(ui: KdeUiThread) {
        let (_window, _place, field) = in_lines(ui, 300);
        let raw = field.raw(ui).unwrap().as_ptr();
        for text in ["a\u{a0}b⟨U+202E⟩c", "<b>one</b>", "one\ntwo"] {
            field.set_text_in_lines(ui, text).unwrap();
            // SAFETY: on the UI thread; the field is alive, and what it copies is ours to delete.
            let (copied, has_markup) = unsafe {
                sys::QTextEdit_SelectAll(raw);
                let copied = sys::QTextEdit_CreateMimeDataFromSelection(raw);
                let what = (text_of(sys::QMimeData_Text(copied)), sys::QMimeData_HasHtml(copied));
                sys::QMimeData_Delete(copied);
                what
            };
            assert_eq!((copied.as_str(), has_markup), (text, false));
        }
    }

    fn ctrl_and_the_wheel_do_not_enlarge_a_text_in_lines(ui: KdeUiThread) {
        let (_window, _place, field) = in_lines(ui, 300);
        field.set_text_in_lines(ui, &"a\u{200f}".repeat(2_000)).unwrap();
        let raw: *mut sys::QWidget = field.raw(ui).unwrap().as_ptr().cast();
        // SAFETY: on the UI thread; the field is alive, the event and its points are ours to delete, and it is read before the call returns.
        let turn = |modifiers: sys::Qt__KeyboardModifier| unsafe {
            sys::QCoreApplication_ProcessEvents();
            let (at, none, down) = (sys::QPointF_New3(), sys::QPoint_New3(), sys::QPoint_New4(0, -120));
            let event = sys::QWheelEvent_New(at, at, none, down, 0, modifiers as _, 0, false);
            sys::QCoreApplication_SendEvent(sys::QAbstractScrollArea_Viewport(raw.cast()).cast(), event.cast());
            sys::QWheelEvent_Delete(event);
            sys::QPointF_Delete(at);
            sys::QPoint_Delete(none);
            sys::QPoint_Delete(down);
            (sys::QFont_PointSize(sys::QWidget_Font(raw)), sys::QAbstractSlider_Value(sys::QAbstractScrollArea_VerticalScrollBar(raw.cast()).cast()))
        };
        let (size, scrolled) = turn(0);
        assert!(scrolled > 0, "the wheel alone scrolls it");
        assert_eq!(turn(sys::QT_KEYBOARDMODIFIER_CONTROLMODIFIER), (size, scrolled));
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

    /// `QTreeView::resizeEvent` is an override (0004 D3.6: each is counted by a test).
    fn a_view_says_what_was_done_to_it(ui: KdeUiThread) {
        let rows = Rows::new([(0, vec![1, 2, 3])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);

        let resized = Rc::new(Cell::new(0));
        view.on_viewport_resized(ui, counting(&resized)).unwrap();
        view.resize(ui, 300, 200).unwrap();
        assert_eq!(resized.get(), 1);
        assert!(view.viewport_width(ui).unwrap() > 0, "the overridden function still does its work");

        let asked = Rc::new(Cell::new(None));
        view.on_sort_asked(ui, { let asked = Rc::clone(&asked); move |_ui, column, order| asked.set(Some((column, order))) }).unwrap();
        view.set_sort_indicator(ui, Some((1, KdeSortOrder::Descending))).unwrap();
        assert_eq!(asked.get(), Some((1, KdeSortOrder::Descending)));
        assert_eq!(view.sort_indicator(ui).unwrap(), Some((1, KdeSortOrder::Descending)));

        let opened = Rc::new(Cell::new(None));
        view.on_row_activated(ui, KdeRowGesture::AsTheUserHasSet, { let opened = Rc::clone(&opened); move |_ui, row| opened.set(Some(row)) }).unwrap();
        view.activate_row(ui, &model, KdeRowId(2)).unwrap();
        assert_eq!(opened.take(), Some(KdeRowId(2)));
        view.activate_row(ui, &model, KdeRowId(99)).unwrap();
        assert_eq!(opened.take(), None);
    }

    /// `QTreeView::moveCursor` and `keyPressEvent` are overrides, as above.
    fn the_outward_arrow_closes_a_folder_once(ui: KdeUiThread) {
        const WIDE: i32 = 2000;
        let rows = Rows::new([(0, vec![1, 5]), (5, vec![51, 52])]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        view.resize(ui, 300, 200).unwrap();
        view.set_column_width(ui, 0, WIDE).unwrap();
        let closed = Rc::new(Cell::new(0));
        view.on_expansion_changed(ui, { let closed = Rc::clone(&closed); move |_ui, row, is_open| if !is_open && row == KdeRowId(5) { closed.set(closed.get() + 1) } }).unwrap();
        let ran_before = Rc::new(Cell::new(0));
        view.close_open_folders_by_the_outward_arrow(ui, {
            let (ran_before, closed) = (Rc::clone(&ran_before), Rc::clone(&closed));
            move |_ui| {
                assert_eq!(closed.get(), ran_before.get(), "the folder is still open");
                ran_before.set(ran_before.get() + 1);
            }
        })
        .unwrap();

        // From the beginning Qt closes it, and from elsewhere we do.
        for (nth, sideways) in [(1, 0), (2, 700)] {
            view.set_expanded(ui, &model, KdeRowId(5), true).unwrap();
            view.set_current_cell(ui, &model, KdeRowId(5), 1).unwrap();
            view.scroll_sideways_to(ui, sideways).unwrap();
            assert_eq!(view.scrolled_sideways_by(ui).unwrap(), sideways);
            assert!(view.press_key(ui, qt::QT_KEY_Key_Left).unwrap(), "it was answered");
            assert!(!view.is_expanded(ui, &model, KdeRowId(5)).unwrap());
            assert_eq!((view.current_row(ui).unwrap(), view.current_column(ui).unwrap()), (Some(KdeRowId(5)), Some(1)));
            assert_eq!((closed.get(), ran_before.get()), (nth, nth));
        }

        // Every other key is Qt's.
        assert!(view.press_key(ui, qt::QT_KEY_Key_Up).unwrap());
        assert_eq!(view.current_row(ui).unwrap(), Some(KdeRowId(1)));
        assert!(!view.press_key(ui, qt::QT_KEY_Key_Up).unwrap(), "there is nothing above it");
        assert_eq!(ran_before.get(), 2);

        // What runs before may take the folder away.
        view.set_expanded(ui, &model, KdeRowId(5), true).unwrap();
        view.set_current_row(ui, &model, KdeRowId(5)).unwrap();
        view.scroll_sideways_to(ui, 700).unwrap();
        let model = Rc::new(model);
        view.close_open_folders_by_the_outward_arrow(ui, { let model = Rc::clone(&model); move |ui| model.remove_rows(ui, ROOT, 1, 1, || rows.edit(ROOT, |rows| _ = rows.pop())) }).unwrap();
        view.press_key(ui, qt::QT_KEY_Key_Left).unwrap();
        assert_eq!(view.current_row(ui).unwrap(), Some(KdeRowId(1)));
        assert_eq!(closed.get(), 2);
    }

    /// Whoever writes on a folder how much of it is shown has to ask for it.
    fn rows_in_a_closed_folder_paint_nothing(ui: KdeUiThread) {
        #[derive(Debug)]
        struct Painted {
            rows: Rc<Rows>,
            texts: Cell<usize>,
        }
        impl KdeItemModelSource for Painted {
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
                if role == qt::QT_ITEMDATAROLE_DISPLAYROLE {
                    self.texts.set(self.texts.get() + 1);
                }
                self.rows.cell(row, column, role)
            }
            fn heading(&self, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
                self.rows.heading(column, role)
            }
        }
        let painted = Rc::new(Painted { rows: Rows::new([(0, vec![1, 5]), (5, vec![51])]), texts: Cell::new(0) });
        let model = KdeItemModel::new(ui, Rc::clone(&painted) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        let rounds = || (0..20).for_each(|_| KdeApplication::process_events(ui));
        // A compositor says when there is something to paint for.
        let paints = || {
            let began = std::time::Instant::now();
            while painted.texts.get() == 0 && began.elapsed() < std::time::Duration::from_secs(10) {
                std::thread::sleep(std::time::Duration::from_millis(1));
                KdeApplication::process_events(ui);
            }
            rounds();
            painted.texts.replace(0) != 0
        };
        assert!(paints(), "the view is there");

        model.insert_rows(ui, KdeRowId(5), 1, 1, || painted.rows.edit(KdeRowId(5), |rows| rows.push(KdeRowId(52))));
        rounds();
        // In a session it may paint for the keyboard or the pointer meanwhile.
        if std::env::var_os("QT_QPA_PLATFORM").is_some_and(|platform| platform == "offscreen") {
            assert_eq!(painted.texts.get(), 0, "if Qt does it by now, the realiser need not ask");
        }
        painted.texts.set(0);
        view.paint_rows_again(ui).unwrap();
        assert!(paints());
    }

    /// `KXmlGuiWindow::queryClose` is an override, as above.
    fn a_window_is_asked_before_it_closes(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        window.setup_gui_sized(ui, (400, 300), KdeStandardWindowOptions::DEFAULT, "none.rc").unwrap();
        window.show(ui).unwrap();

        let (asked, may_close) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(false)));
        window
            .on_close_asked(ui, {
                let (asked, may_close) = (Rc::clone(&asked), Rc::clone(&may_close));
                move |_ui| {
                    asked.set(asked.get() + 1);
                    may_close.get()
                }
            })
            .unwrap();
        assert!(!window.close(ui).unwrap(), "it was refused");
        assert!(window.is_alive(ui) && window.is_wanted_visible(ui).unwrap());

        assert_eq!(window.note(ui, "Notes", "shell").unwrap(), None);
        assert!(window.set_note(ui, "Notes", "shell", "a jar").unwrap());
        assert_eq!(window.note(ui, "Notes", "shell").unwrap().as_deref(), Some("a jar"));

        may_close.set(true);
        assert!(window.close(ui).unwrap());
        assert_eq!(asked.get(), 2);
    }

    fn a_selection_is_replaced_by_ranges(ui: KdeUiThread) {
        let rows = Rows::new([(0, (1..=20).collect())]);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let view = view_of(ui, &model);
        view.set_current_row(ui, &model, KdeRowId(7)).unwrap();
        assert!(view.selected_rows(ui).unwrap().is_empty(), "the keyboard's place selects nothing");

        let ranges = [KdeSelectedRows { parent: KdeRowId::ROOT, top: 1, bottom: 3 }, KdeSelectedRows { parent: KdeRowId::ROOT, top: 9, bottom: 9 }];
        view.select_only_rows(ui, &model, &ranges).unwrap();
        assert_eq!(view.selected_rows(ui).unwrap(), ranges);
        view.select_only_rows(ui, &model, &ranges[1..]).unwrap();
        assert_eq!(view.selected_rows(ui).unwrap(), ranges[1..]);
        assert_eq!(view.current_row(ui).unwrap(), Some(KdeRowId(7)));
        view.select_only_rows(ui, &model, &[]).unwrap();
        assert!(view.selected_rows(ui).unwrap().is_empty());
    }

    /// An archive names its entries as it likes. A NUL, which ends a C string, is one
    /// character of a `QString`, whose length crosses with it.
    fn a_name_with_any_character_crosses_whole(ui: KdeUiThread) {
        const NAME: &str = "a\0b\n\u{202e}gpj.exe \u{fffd}\u{10ffff} &c";
        #[derive(Debug)]
        struct Named;
        impl KdeItemModelSource for Named {
            fn row_count(&self, parent: KdeRowId) -> usize {
                usize::from(parent == KdeRowId::ROOT)
            }
            fn column_count(&self) -> usize {
                1
            }
            fn row_at(&self, _parent: KdeRowId, row: usize) -> Option<KdeRowId> {
                (row == 0).then_some(KdeRowId(1))
            }
            fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace> {
                (row == KdeRowId(1)).then_some(KdeRowPlace { parent: KdeRowId::ROOT, row: 0 })
            }
            fn cell(&self, _row: KdeRowId, _column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
                match role {
                    qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(NAME.to_owned()),
                    qt::QT_ITEMDATAROLE_TOOLTIPROLE => KdeCellValue::Text("<b>a".to_owned()),
                    qt::QT_ITEMDATAROLE_DECORATIONROLE => KdeCellValue::ThemeIconOr { name: NAME.to_owned(), otherwise: NAME.to_owned() },
                    _ => KdeCellValue::Unset,
                }
            }
            fn heading(&self, _column: usize, _role: qt::Qt__ItemDataRole) -> KdeCellValue {
                KdeCellValue::Text(NAME.to_owned())
            }
        }
        let model = KdeItemModel::new(ui, Rc::new(Named));
        view_of(ui, &model);
        assert_eq!(model.row_qt_sees(ui, KdeRowId::ROOT, 0, 0), Some((KdeRowId(1), NAME.to_owned())));
        let (_, tip) = model.tool_tip_qt_sees(ui, KdeRowId::ROOT, 0, 0).unwrap();
        assert!(tip.contains("&lt;b&gt;a"), "`QToolTip` would take it for markup: {tip}");

        let types = KdeMimeDatabase::new(ui);
        assert!(!types.type_of_name(NAME).icon.is_empty());
        let window = new_xml_gui_window(ui);
        window.set_window_title(ui, NAME).unwrap();
        let action = window.action_collection(ui).unwrap().add_action(ui, "named").unwrap();
        action.set_text(ui, NAME).unwrap();
    }

    /// An icon theme that has a picture for any file and for text, and no other.
    const A_THEME: &str = "of-two-pictures";

    fn write_a_theme(folder: &std::path::Path) {
        const SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16"/></svg>"#;
        std::fs::create_dir_all(folder.join("types")).unwrap();
        std::fs::write(folder.join("index.theme"), "[Icon Theme]\nName=Of Two Pictures\nDirectories=types\n\n[types]\nSize=16\nType=Scalable\nMinSize=8\nMaxSize=512\n").unwrap();
        for name in ["unknown", "text-plain"] {
            std::fs::write(folder.join("types").join(format!("{name}.svg")), SQUARE).unwrap();
        }
    }

    /// 0074. The mark of direction says on which side of the number the sign stands, whichever way the line is read.
    fn a_count_that_is_added_has_its_locales_sign(ui: KdeUiThread) {
        for (locale, written) in [
            ("en_US", "+12,356"),
            ("de_DE", "+12.356"),
            ("he_IL", "\u{200e}+12,356"),
            ("fa_IR", "\u{200e}+\u{6f1}\u{6f2}\u{66c}\u{6f3}\u{6f5}\u{6f6}"),
            ("ar_EG", "\u{61c}+\u{661}\u{662}\u{66c}\u{663}\u{665}\u{666}"),
        ] {
            assert_eq!(KdeLocaleFormat::of_locale(ui, locale).count_added(12_356), written, "{locale}");
        }
    }

    /// Breeze has none for "Raw disk image", and neither for `application-x-generic`.
    fn a_type_without_a_picture_has_the_one_for_any_file(ui: KdeUiThread) {
        let as_qt_takes_it = |text: &str| sys::libqt_string { len: text.len(), data: text.as_ptr().cast() };
        // SAFETY: there is an application, and the text is copied.
        unsafe { sys::QIcon_SetThemeName(as_qt_takes_it(A_THEME)) };
        // SAFETY: as above; nothing is deleted that is used again.
        let is_there = |name: &str| unsafe { sys::QIcon_HasThemeIcon(as_qt_takes_it(name)) };
        assert_eq!(["unknown", "text-plain", "application-vnd.efi.img"].map(is_there), [true, true, false], "the theme is the one that was written");

        let label = new_label(ui, "");
        let shows_a_picture = |name, otherwise| {
            label.set_picture(ui, name, otherwise, 16).unwrap();
            // SAFETY: the label is alive, and the pixmap is a copy for us to delete.
            unsafe {
                let pixmap = sys::QLabel_Pixmap2(label.raw(ui).unwrap().as_ptr());
                let is_null = sys::QPixmap_IsNull(pixmap);
                sys::QPixmap_Delete(pixmap);
                !is_null
            }
        };
        assert!(shows_a_picture("text-plain", "text-x-generic"));
        assert!(shows_a_picture("application-vnd.efi.img", "application-x-generic"));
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

    /// What 0021 rests on: nothing of a page is made anew when a tab becomes a window.
    fn a_page_goes_to_another_window_as_it_is(ui: KdeUiThread) {
        let tabs_in_a_window = || {
            let window = new_xml_gui_window(ui);
            let tabs = window.set_central_widget(ui, new_tab_widget(ui)).unwrap();
            window.resize(ui, 500, 400).unwrap();
            window.show(ui).unwrap();
            (window, tabs)
        };
        let ((window, tabs), (_, others)) = (tabs_in_a_window(), tabs_in_a_window());
        let rows = Rows::new([(0, (1..=100_000).collect())]);
        let model = KdeItemModel::new_flat(ui, rows);
        let view = tabs.add_tab(ui, new_tree_view(ui)).unwrap();
        tabs.add_tab(ui, new_widget(ui)).unwrap();
        view.set_uniform_row_heights(ui, true).unwrap();
        view.set_selection_mode(ui, qt::QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION).unwrap();
        view.set_model(ui, &model).unwrap();
        KdeApplication::process_events(ui);

        let ranges = [KdeSelectedRows { parent: ROOT, top: 3, bottom: 5 }, KdeSelectedRows { parent: ROOT, top: 70_000, bottom: 70_009 }];
        view.set_current_row(ui, &model, KdeRowId(70_003)).unwrap();
        view.select_only_rows(ui, &model, &ranges).unwrap();
        view.scroll_row_to_top(ui, &model, KdeRowId(69_990)).unwrap();
        KdeApplication::process_events(ui);
        let seen = || (view.row_at_top(ui).unwrap(), view.current_row(ui).unwrap(), view.selected_rows(ui).unwrap());
        let before = seen();
        assert_eq!(before, (Some(KdeRowId(69_990)), Some(KdeRowId(70_003)), ranges.to_vec()));

        others.take_tab_from(ui, &tabs, &view).unwrap();
        KdeApplication::process_events(ui);
        assert_eq!((tabs.tab_count(ui).unwrap(), tabs.tab_of(ui, &view).unwrap()), (1, None));
        assert_eq!((others.tab_count(ui).unwrap(), others.tab_of(ui, &view).unwrap()), (1, Some(0)));
        assert_eq!(seen(), before);

        // It is no longer the first window's to delete, and goes back as it came.
        assert!(window.close(ui).unwrap());
        let (_, third) = tabs_in_a_window();
        third.take_tab_from(ui, &others, &view).unwrap();
        KdeApplication::process_events(ui);
        assert_eq!(seen(), before);
    }

    fn tabs_say_what_was_asked_of_them(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let tabs = window.set_central_widget(ui, new_tab_widget(ui)).unwrap();
        let (changes, asked) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(None)));
        tabs.on_current_tab_changed(ui, counting(&changes)).unwrap();
        tabs.on_tab_close_asked(ui, { let asked = Rc::clone(&asked); move |_ui, tab| asked.set(Some(tab)) }).unwrap();
        assert_eq!(tabs.current_tab(ui).unwrap(), None);

        let [first, second] = [(); 2].map(|()| tabs.add_tab(ui, new_widget(ui)).unwrap());
        assert_eq!((tabs.current_tab(ui).unwrap(), changes.get()), (Some(0), 1), "the first is shown by itself, and no other");
        tabs.show_tab(ui, 1).unwrap();
        assert_eq!((tabs.current_tab(ui).unwrap(), changes.get()), (Some(1), 2));

        tabs.set_tab_text(ui, 1, "Crab & Shell.zip").unwrap();
        tabs.set_tab_tool_tip(ui, 1, "/a <b>/Crab & Shell.zip").unwrap();
        assert_eq!(tabs.tab_text(ui, 1).unwrap(), "Crab & Shell.zip");

        tabs.ask_to_close_tab(ui, 1).unwrap();
        assert_eq!((asked.get(), tabs.tab_count(ui).unwrap()), (Some(1), 2), "it asks, and closes nothing");
        tabs.remove_tab(ui, &second).unwrap();
        assert_eq!((tabs.tab_count(ui).unwrap(), tabs.current_tab(ui).unwrap(), changes.get()), (1, Some(0), 3));
        assert!(second.is_alive(ui), "it may be what has called us");
        tabs.remove_tab(ui, &second).unwrap();
        assert_eq!(tabs.tab_of(ui, &first).unwrap(), Some(0), "removing what is no tab removes none");
    }

    /// Whatever its picture is, and however many buttons it has.
    fn return_presses_what_is_asked_for(ui: KdeUiThread) {
        for kind in [KdeMessageDialogKind::Question, KdeMessageDialogKind::Warning] {
            for (secondary, cancel, last) in [(Some("Keep"), true, "Cancel"), (Some("Keep"), false, "Keep"), (None, true, "Cancel")] {
                for (on_return, pressed) in [(KdeMessageDialogReturn::GoesAhead, "Burn"), (KdeMessageDialogReturn::DoesNothing, last)] {
                    let app = |text| KdeGuiItemOf::App(KdeGuiItemText { text, icon: None });
                    let buttons = KdeMessageDialogButtons { primary: app("&Burn"), secondary: secondary.map(app), cancel: cancel.then_some(KdeGuiItemOf::KdeCancel) };
                    let dialog = new_message_dialog(ui, None, kind, on_return, "Burn the shell?", buttons).unwrap();
                    dialog.open_without_activating(ui).unwrap();
                    KdeApplication::process_events(ui);
                    assert_eq!(what_return_presses(ui, &dialog).unwrap().as_deref(), Some(pressed), "{kind:?}, {on_return:?}, {secondary:?}, {cancel}");
                    dialog.close(ui).unwrap();
                }
            }
        }
    }

    fn a_notice_has_a_title(ui: KdeUiThread) {
        let titled = |kind, title| new_notice_dialog(ui, None, kind, title, "It is torn.", &[], |_ui| {}).unwrap().window_title(ui).unwrap();
        assert_eq!(titled(KdeNoticeKind::Error, KdeNoticeTitle::OfItsKind), "Error");
        assert_eq!(titled(KdeNoticeKind::Information, KdeNoticeTitle::OfItsKind), "Information");
        assert_eq!(titled(KdeNoticeKind::Error, KdeNoticeTitle::Ours("Could Not Open a[*].zip")), "Could Not Open a[*].zip");
    }

    fn a_message_dialog_answers_once(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        window.show(ui).unwrap();
        let answers = Rc::new(RefCell::new(Vec::new()));
        let ask = |not_again| {
            let (close, keep) = (KdeGuiItemText { text: "Close &Window", icon: Some("window-close") }, KdeGuiItemText { text: "Close &Tab", icon: None });
            let buttons = KdeMessageDialogButtons { primary: KdeGuiItemOf::App(close), secondary: Some(KdeGuiItemOf::App(keep)), cancel: Some(KdeGuiItemOf::KdeCancel) };
            let dialog = new_message_dialog(ui, Some(&window.upcast()), KdeMessageDialogKind::Question, KdeMessageDialogReturn::GoesAhead, "Close all of it?", buttons).unwrap();
            dialog.set_message_caption(ui, "Close").unwrap();
            dialog.offer_not_to_ask_again(ui, "Do not ask again").unwrap();
            dialog.check_not_to_ask_again(ui, not_again).unwrap();
            let answers = Rc::clone(&answers);
            dialog.on_answered_or_not_again(ui, move |_ui, answer, not_again| answers.borrow_mut().push((answer, not_again))).unwrap();
            dialog.open_over_its_parent(ui).unwrap();
            assert!(dialog.is_wanted_visible(ui).unwrap());
            dialog
        };
        ask(true).answer(ui, KdeMessageDialogAnswer::Primary).unwrap();
        ask(false).answer(ui, KdeMessageDialogAnswer::Secondary).unwrap();
        // As Escape does, after which it finishes twice.
        ask(false).close(ui).unwrap();
        assert_eq!(answers.take(), [
            (KdeMessageDialogAnswer::Primary, true),
            (KdeMessageDialogAnswer::Secondary, false),
            (KdeMessageDialogAnswer::Cancel, false),
        ]);

        assert!(is_still_to_be_asked(ui, "CloseSeveral"));
        never_ask_again(ui, "CloseSeveral");
        assert!(!is_still_to_be_asked(ui, "CloseSeveral") && is_still_to_be_asked(ui, "SomethingElse"));
        // It is in the app's settings, and so there the next time.
        let settings = std::path::PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").unwrap()).join("toolkit-against-qtrc");
        let kept = std::fs::read_to_string(&settings).unwrap_or_default();
        assert!(kept.contains("[Notification Messages]") && kept.contains("CloseSeveral="), "{}: {kept:?}", settings.display());
    }

    fn an_action_has_kdes_keys_for_tabs(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let next = window.action_collection(ui).unwrap().add_action(ui, "activate_next_tab").unwrap();
        next.set_default_shortcuts_like(ui, KdeStandardKeys::NextTab, &["Ctrl+Tab"]).unwrap();
        assert_eq!(next.shortcuts(ui).unwrap(), ["Ctrl+PgDown", "Ctrl+]", "Ctrl+Tab"]);
        next.set_default_shortcuts_like(ui, KdeStandardKeys::PreviousTab, &[]).unwrap();
        assert_eq!(next.shortcuts(ui).unwrap(), ["Ctrl+PgUp", "Ctrl+["]);
    }

    fn dialogs_for_a_jobs_questions_say_what_was_pressed(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        window.show(ui).unwrap();
        let parent = window.upcast();
        let answers = Rc::new(RefCell::new(Vec::new()));
        for (over, press) in [
            (Some(&parent), KdeRenameDialogResult::Skip),
            (Some(&parent), KdeRenameDialogResult::AutoSkip),
            (None, KdeRenameDialogResult::Overwrite),
            (None, KdeRenameDialogResult::OverwriteAll),
            // Nobody has typed: its field has the name of what is there.
            (Some(&parent), KdeRenameDialogResult::Rename { name: "null".to_owned() }),
            (None, KdeRenameDialogResult::AutoRename),
            (None, KdeRenameDialogResult::Cancel),
        ] {
            let incoming = KdeIncomingFile { scheme: "ark", path: "/shore.zip/shell <1>", size: Some(5) };
            let (kept, pressed) = (Rc::clone(&answers), press.clone());
            let dialog = new_rename_dialog(ui, over, "File Already Exists", incoming, KdeNameHolder::File("/dev/null"), move |_ui, result| kept.borrow_mut().push((pressed, result))).unwrap();
            dialog.open_without_activating(ui).unwrap();
            assert!(dialog.is_wanted_visible(ui).unwrap());
            dialog.finish_with(ui, press.number()).unwrap();
        }
        let answered = answers.take();
        assert!(answered.len() == 7 && answered.iter().all(|(pressed, result)| pressed == result), "{answered:?}");

        let answers = Rc::new(RefCell::new(Vec::new()));
        for press in [Some(KdeSkipDialogResult::Retry), Some(KdeSkipDialogResult::Skip), Some(KdeSkipDialogResult::AutoSkip), None] {
            let kept = Rc::clone(&answers);
            let dialog = new_skip_dialog(ui, Some(&parent), "The shell is occupied.", move |_ui, result| kept.borrow_mut().push(result)).unwrap();
            dialog.open_over_its_parent(ui).unwrap();
            match press {
                Some(press) => dialog.finish_with(ui, press.number()).unwrap(),
                // As Escape does.
                None => drop(dialog.close(ui).unwrap()),
            }
        }
        assert_eq!(answers.take(), [KdeSkipDialogResult::Retry, KdeSkipDialogResult::Skip, KdeSkipDialogResult::AutoSkip, KdeSkipDialogResult::Cancel]);
    }

    fn names_are_no_markup(ui: KdeUiThread) {
        const NAME: &str = "a <img src=x> &amp; [*] that is much longer than what KDE has room for in one of the two halves of this dialog.txt";
        let window = new_xml_gui_window(ui);
        window.set_window_title(ui, NAME).unwrap();
        assert_eq!(window.window_title(ui).unwrap(), NAME);

        let incoming = KdeIncomingFile { scheme: "ark", path: &format!("/shore.zip/{NAME}"), size: Some(5) };
        let dialog = new_rename_dialog(ui, None, "File Already Exists", incoming, KdeNameHolder::File(&format!("/nowhere/{NAME}")), |_ui, _result| ()).unwrap();
        dialog.open_without_activating(ui).unwrap();
        KdeApplication::process_events(ui);
        let seen = what_is_seen_in(ui, &dialog).unwrap();
        let tool_tips = || seen.iter().filter_map(|seen| if let KdeSeen::Label { tool_tip, .. } = seen { Some(tool_tip) } else { None }).filter(|tool_tip| !tool_tip.is_empty());
        assert_eq!(tool_tips().count(), 2, "each place is cut, and is there whole: {seen:?}");
        assert!(tool_tips().all(|tool_tip| !tool_tip.contains("<img")) && tool_tips().any(|tool_tip| tool_tip.contains("&lt;img src=x&gt; &amp;amp; [*]")), "{seen:?}");
        dialog.close(ui).unwrap();

        // Where a folder has the name nothing offers to overwrite it, and the times say which of the two is the older.
        for (times, says) in [(None, "A similar file named"), (Some([2, 1]), "An older item named"), (Some([1, 2]), "A more recent item named")] {
            let path = format!("/nowhere/{NAME}");
            let dialog = new_rename_dialog(ui, None, "Already Exists as Folder", incoming, KdeNameHolder::Folder { path: &path, times }, |_ui, _result| ()).unwrap();
            dialog.open_without_activating(ui).unwrap();
            KdeApplication::process_events(ui);
            let seen = what_is_seen_in(ui, &dialog).unwrap();
            let has = |wanted: &str| seen.iter().any(|seen| matches!(seen, KdeSeen::Button { text } if text.replace('&', "") == wanted));
            assert!(["Skip", "Rename", "Cancel"].into_iter().all(has) && !has("Overwrite") && !has("Write Into"), "{seen:?}");
            let sentences: Vec<_> = seen.iter().filter_map(|seen| if let KdeSeen::Label { tool_tip, .. } = seen { Some(tool_tip) } else { None }).filter(|tool_tip| !tool_tip.is_empty()).collect();
            assert!(matches!(sentences[..], [sentence] if sentence.contains(says) && sentence.contains("&lt;img src=x&gt; &amp;amp; [*]")), "{seen:?}");
            dialog.close(ui).unwrap();
        }

        let nothing = || Box::new(|_ui| true);
        let job = new_job(ui, KdeJobHandlers { kill: nothing(), suspend: nothing(), resume: nothing() });
        job.finish(ui, Some("“<img src=x>” & more is damaged.")).unwrap();
        assert_eq!(job.error_text(ui).unwrap(), "“&lt;img src=x&gt;” &amp; more is damaged.");
    }

    fn a_job_shows_in_a_window_and_asks(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let area = window.set_central_widget(ui, new_widget(ui)).unwrap();
        let column = lay_out_as_column(ui, &area).unwrap();
        let tracker = new_window_job_tracker(ui, &window).unwrap();
        let (may_be_killed, asked) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())));
        let note = |what: &'static str| {
            let asked = Rc::clone(&asked);
            Box::new(move |_ui| {
                asked.borrow_mut().push(what);
                true
            })
        };
        let kill = {
            let may_be_killed = Rc::clone(&may_be_killed);
            Box::new(move |_ui| may_be_killed.get())
        };
        let new = || new_job(ui, KdeJobHandlers { kill: kill.clone(), suspend: note("suspend"), resume: note("resume") });
        let job = new();
        let (row, _) = new_job_row(ui, &tracker, &job, "Extracting", "shore.zip").unwrap();
        let row = column.add_row(ui, row, 0, KdeRowFill::FullWidth).unwrap();
        row.set_visible(ui, true).unwrap();
        window.show(ui).unwrap();

        job.describe(ui, "Extracting", ("Archive", "/shore.zip"), None).unwrap();
        let progress = KdeJobProgress { bytes: KdeJobAmount { done: 25, total: Some(100) }, items: KdeJobAmount { done: 1, total: None }, folders: None, bytes_per_second: Some(5) };
        job.set_progress(ui, progress).unwrap();
        assert_eq!(job.percent(ui).unwrap(), 25);
        // While folders are made they are what is measured, and then the bytes again.
        let folders = KdeJobAmount { done: 3, total: Some(4) };
        job.set_progress(ui, KdeJobProgress { bytes: KdeJobAmount { done: 0, total: Some(100) }, items: KdeJobAmount { done: 0, total: None }, folders: Some(folders), bytes_per_second: None }).unwrap();
        assert_eq!(job.percent(ui).unwrap(), 75);
        job.set_progress(ui, progress).unwrap();
        assert_eq!(job.percent(ui).unwrap(), 25);
        for suspended in [true, false] {
            job.set_suspended(ui, suspended).unwrap();
            assert_eq!(job.is_suspended(ui).unwrap(), suspended);
        }
        assert_eq!(asked.take(), ["suspend", "resume"]);
        assert!(!job.kill(ui).unwrap(), "it was refused, and goes on");
        may_be_killed.set(true);
        assert!(job.kill(ui).unwrap());

        // The row before the job it shows, and the window before either.
        let (first, second) = (new(), new());
        let (gone, _) = new_job_row(ui, &tracker, &first, "Extracting", "a.zip").unwrap();
        drop(gone);
        first.finish(ui, None).unwrap();
        let (left, _) = new_job_row(ui, &tracker, &second, "Extracting", "b.zip").unwrap();
        column.add_row(ui, left, 0, KdeRowFill::FullWidth).unwrap();
        window.close(ui).unwrap();
        second.finish(ui, Some("The shore is gone.")).unwrap();
    }

    fn an_action_with_a_menu_is_an_action(ui: KdeUiThread) {
        let window = new_xml_gui_window(ui);
        let actions = window.action_collection(ui).unwrap();
        let (polish, menu) = actions.add_popup_action(ui, "polish").unwrap();
        menu.add_action(ui, &actions.add_action(ui, "polish-with").unwrap()).unwrap();
        polish.set_text(ui, "Polish").unwrap();
        let polished = Rc::new(Cell::new(0));
        polish.on_triggered(ui, counting(&polished)).unwrap();
        actions.action(ui, "polish").unwrap().expect("it is in the collection").trigger(ui).unwrap();
        assert_eq!((polished.get(), polish.name(ui).unwrap().as_str()), (1, "polish"));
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
        // A page that is taken out of a stack which stays.
        let stack = new_stacked_widget(ui);
        let (removed, kept) = (stack.add_page(ui, new_tree_view(ui)).unwrap(), stack.add_page(ui, new_widget(ui)).unwrap());
        stack.remove_page(ui, &removed).unwrap();
        assert!(removed.is_alive(ui), "it may be what has called us");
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
                assert!(!removed.is_alive(ui) && kept.is_alive(ui) && stack.is_alive(ui));
                steps.set(steps.get() + 1);
                // Not at once: KIO may still be looking at the file of a rename dialog above, in a
                // thread that must not outlive what the process destroys (kde-binding.md, trap 20).
                KdeApplication::run_after(ui, Duration::from_millis(700), KdeApplication::quit);
            }
        })));
        waker.get().expect("set above").wake();
    }
}
