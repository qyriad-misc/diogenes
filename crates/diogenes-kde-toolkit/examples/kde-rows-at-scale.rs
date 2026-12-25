//! What a million rows cost, against the budgets of 0004 D5.2, and what a
//! window leaves behind when it is closed.
//!
//! ```sh
//! cargo run --release -p diogenes-kde-toolkit --example kde-rows-at-scale [rows] [windows]
//! ```
//!
//! The rows are computed, not stored: what is measured is Qt, the crossing
//! and the toolkit. Fails when a budget is missed.

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("kde-rows-at-scale measures a KDE window and runs on Linux only.");
    ExitCode::from(2)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::Cell;
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{
        KdeApplication, KdeApplicationIdentity, KdeCellValue, KdeItemModel, KdeItemModelSource, KdeMainWindowMethods, KdeQtHandle,
        KdeQtParented, KdeRowId, KdeRowPlace, KdeTreeViewMethods, KdeUiThread, KdeUiThreadWaker, KdeWidgetMethods, new_tree_view,
        new_xml_gui_window, qt,
    };

    /// 0004 D5.2.
    const SHOWN_WITHIN: Duration = Duration::from_millis(250);
    const SCROLLED_WITHIN: Duration = Duration::from_millis(16);

    /// Rows named by their number, upwards or downwards.
    #[derive(Debug)]
    struct Numbers {
        count: usize,
        downwards: Cell<bool>,
        /// Texts asked for, except the first row's, which the view measures
        /// before it paints anything: proof that something was painted.
        texts: Cell<u64>,
    }

    impl Numbers {
        fn new(count: usize) -> Rc<Self> {
            Rc::new(Numbers { count, downwards: Cell::new(false), texts: Cell::new(0) })
        }

        /// From id to row and back; the same both ways.
        fn mirrored(&self, position: usize) -> usize {
            if self.downwards.get() { self.count - 1 - position } else { position }
        }
    }

    impl KdeItemModelSource for Numbers {
        fn row_count(&self, parent: KdeRowId) -> usize {
            if parent == KdeRowId::ROOT { self.count } else { 0 }
        }

        fn column_count(&self) -> usize {
            4
        }

        fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId> {
            (parent == KdeRowId::ROOT && row < self.count).then(|| KdeRowId(self.mirrored(row) + 1))
        }

        fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace> {
            let number = row.0.checked_sub(1).filter(|&number| number < self.count)?;
            Some(KdeRowPlace { parent: KdeRowId::ROOT, row: self.mirrored(number) })
        }

        fn cell(&self, row: KdeRowId, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            match role {
                qt::QT_ITEMDATAROLE_DISPLAYROLE => {
                    if self.mirrored(row.0 - 1) > 0 {
                        self.texts.set(self.texts.get() + 1);
                    }
                    KdeCellValue::Text(format!("entry {:07} column {column}", row.0))
                }
                qt::QT_ITEMDATAROLE_DECORATIONROLE if column == 0 => KdeCellValue::ThemeIcon("text-x-generic".to_owned()),
                _ => KdeCellValue::Unset,
            }
        }

        fn heading(&self, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            match role {
                qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(format!("Column {column}")),
                _ => KdeCellValue::Unset,
            }
        }
    }

    /// Runs `action` and what it leaves in the event queue until the rows
    /// have been painted, and says how long that took.
    fn until_painted(ui: KdeUiThread, rows: &Numbers, action: impl FnOnce()) -> Duration {
        let texts = rows.texts.get();
        let begun = Instant::now();
        action();
        while rows.texts.get() == texts {
            KdeApplication::process_events(ui);
            assert!(begun.elapsed() < Duration::from_secs(20), "the view did not paint within 20 s");
        }
        begun.elapsed()
    }

    fn window_over(ui: KdeUiThread, model: &KdeItemModel) -> (KdeQtParented<qt::KXmlGuiWindow>, KdeQtParented<qt::QTreeView>) {
        let window = new_xml_gui_window(ui);
        let view = window.set_central_widget(ui, new_tree_view(ui)).expect("a new window is there");
        let filled = (|| {
            view.set_uniform_row_heights(ui, true)?;
            view.set_root_is_decorated(ui, false)?;
            view.set_selection_mode(ui, qt::QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION)?;
            view.set_model(ui, model)?;
            window.resize(ui, 1000, 700)?;
            window.show(ui)
        })();
        filled.expect("a new window is there");
        (window, view)
    }

    pub fn run() -> ExitCode {
        let identity = KdeApplicationIdentity {
            component_name: "kde-rows-at-scale",
            translation_domain: "kde-rows-at-scale",
            display_name: "Rows at Scale",
            version: "0.0.0",
            short_description: "Measures the KDE item model",
            licence: "EUPL-1.2",
            copyright: "",
            homepage: "",
            authors: &[],
            organization_domain: "example.org",
            desktop_file_name: "org.example.kde-rows-at-scale",
            bug_address: "https://example.org/bugs",
        };
        let number = |position: usize, default: usize| {
            std::env::args().nth(position).map_or(default, |text| text.parse().unwrap_or_else(|_| panic!("`{text}` is not a number of rows or windows")))
        };
        let (rows, windows) = (number(1, 1_000_000), number(2, 50));

        let application = KdeApplication::new(identity, std::env::args_os().take(1)).expect("the application starts");
        let ui = application.ui();

        // What only the first window of a process pays for: plugins, fonts, icons.
        let small = Numbers::new(10);
        let small_model = KdeItemModel::new(ui, Rc::clone(&small) as Rc<dyn KdeItemModelSource>);
        let first = until_painted(ui, &small, || _ = window_over(ui, &small_model));
        println!("the process's first window, 10 rows: {first:?}");

        let within_budget = measure(ui, rows);
        open_and_close(ui, rows, windows);
        let status = application.run();
        if within_budget { status } else { ExitCode::FAILURE }
    }

    fn measure(ui: KdeUiThread, count: usize) -> bool {
        let rows = Numbers::new(count);
        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
        let mut shown = None;
        let painted = until_painted(ui, &rows, || shown = Some(window_over(ui, &model)));
        let (window, view) = shown.expect("made in the line above");
        println!("{count} rows shown and painted: {painted:?} (budget {SHOWN_WITHIN:?})");

        // Far jumps, so that nothing on screen is kept.
        let mut scrolls: Vec<Duration> = (1..=200)
            .map(|step| {
                let row = KdeRowId(1 + step * 7919 * 13 % count);
                until_painted(ui, &rows, || view.scroll_to_row(ui, &model, row).expect("the window is open"))
            })
            .collect();
        scrolls.sort();
        let (median, slowest) = (scrolls[scrolls.len() / 2], scrolls[scrolls.len() - 1]);
        println!("scrolled and repainted, 200 times: median {median:?}, slowest {slowest:?} (budget {SCROLLED_WITHIN:?})");

        let begun = Instant::now();
        view.select_all(ui).expect("the window is open");
        println!("all selected: {:?}", begun.elapsed());
        println!("sorted, all selected: {:?}", until_painted(ui, &rows, || model.permute_rows(ui, || rows.downwards.set(true))));

        // Single rows apart from each other: the most ranges for the fewest rows.
        const RANGES: usize = 2_000;
        let apart = count / RANGES;
        for range in 0..RANGES.min(count) {
            view.select_row(ui, &model, KdeRowId(1 + range * apart), range > 0).expect("the window is open");
        }
        let sorted = until_painted(ui, &rows, || model.permute_rows(ui, || rows.downwards.set(false)));
        let ranges = view.selected_rows(ui).expect("the window is open").len();
        println!("sorted, {ranges} separate rows selected: {sorted:?}");

        window.close(ui).expect("the window is open");
        painted <= SHOWN_WITHIN && slowest <= SCROLLED_WITHIN
    }

    /// One window after another, each with its model, in the event loop,
    /// which is what deletes them.
    fn open_and_close(ui: KdeUiThread, count: usize, windows: usize) {
        #[derive(Debug)]
        struct Open {
            window: KdeQtParented<qt::KXmlGuiWindow>,
            rows: Rc<Numbers>,
            _model: KdeItemModel,
        }

        let waker: Rc<Cell<Option<KdeUiThreadWaker>>> = Rc::default();
        let open: Cell<Option<Open>> = Cell::new(None);
        let done = Cell::new(0);
        let after_a_few = Cell::new(0);
        waker.set(Some(KdeUiThreadWaker::new(ui, {
            let waker = Rc::clone(&waker);
            move |ui| {
                match open.take() {
                    // Painted, so closed next.
                    Some(shown) if shown.window.raw(ui).is_ok() => {
                        if shown.rows.texts.get() > 0 {
                            shown.window.close(ui).expect("alive one line above");
                        }
                        open.set(Some(shown));
                    }
                    Some(closed) => {
                        assert_eq!(Rc::strong_count(&closed.rows), 3, "only the model and its state know the rows");
                        done.set(done.get() + 1);
                        if done.get() == windows / 5 {
                            after_a_few.set(resident_kib());
                        }
                    }
                    None if done.get() < windows => {
                        let rows = Numbers::new(count);
                        let model = KdeItemModel::new(ui, Rc::clone(&rows) as Rc<dyn KdeItemModelSource>);
                        let (window, view) = window_over(ui, &model);
                        view.select_all(ui).expect("just made");
                        open.set(Some(Open { window, rows, _model: model }));
                    }
                    None => {
                        println!("resident after {} windows: {} KiB, after {windows}: {} KiB", windows / 5, after_a_few.get(), resident_kib());
                        return KdeApplication::quit(ui);
                    }
                }
                waker.get().expect("set below").wake();
            }
        })));
        waker.get().expect("set above").wake();
    }

    fn resident_kib() -> u64 {
        let status = std::fs::read_to_string("/proc/self/status").expect("Linux has /proc");
        let line = status.lines().find_map(|line| line.strip_prefix("VmRSS:")).expect("Linux says VmRSS");
        line.trim().trim_end_matches("kB").trim().parse().expect("a number of kB")
    }
}
