//! A window with a million synthetic rows in it, for looking at the collection
//! adapter and measuring it (roadmap M1.L).
//!
//! ```sh
//! nix develop -c cargo build --release -p diogenes-realise-gnome --example gnome_collection_at_scale
//! tools/headless-run --desktop gnome --screenshot out.png --a11y-dump out.txt -- \
//!     target/release/examples/gnome_collection_at_scale --rows 1000000
//! ```
//!
//! With `--measure` it goes through every kind of change once, checks after each that
//! the list model says what the snapshot does, prints what each cost, and exits.
//! With `--search` it types into a search of as many entries, letter by letter, in one of their folders and laid out by
//! the store's own threads, prints how long each letter waited for its rows and what these cost, and exits.
//! Without either the window stays, and its `win.` actions (`ACTIONS`, below) can be invoked
//! over D-Bus with `org.gtk.Actions`.

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("gnome_collection_at_scale: this example is for GNOME, on Linux");
    std::process::exit(2);
}

#[cfg(target_os = "linux")]
#[path = "../tests/common/mod.rs"]
mod common;

#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    probe::main()
}

#[cfg(target_os = "linux")]
mod probe {
    use std::cell::{Cell, OnceCell};
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use adw::prelude::*;
    use diogenes_store::testing::{SyntheticCollection, SyntheticStep};
    use diogenes_store::{EntryId, Intent, SnapshotRow, Splice, StoreTuning, UiThreadWaker};
    use gtk::{gio, glib};

    use crate::common::listed::ListedArchive;
    use crate::common::{DECLARATION, Stage};

    const APP_ID: &str = "org.example.DiogenesCollectionAtScale";

    #[derive(Debug, Clone, Copy)]
    struct Options {
        rows: u32,
        folder_every: Option<u32>,
        measure: bool,
        search: bool,
    }

    thread_local! {
        static STAGE: OnceCell<Stage> = const { OnceCell::new() };
    }

    /// Enough of a waker for a probe; the product's is roadmap M1.K's.
    #[derive(Debug)]
    struct ProbeWaker;

    impl UiThreadWaker for ProbeWaker {
        fn wake(&self) {
            // Never inline, and from any thread: an idle source of the default context.
            glib::idle_add_once(|| {
                STAGE.with(|stage| {
                    if let Some(stage) = stage.get() {
                        stage.turn();
                        stage.sort_as_asked();
                    }
                });
            });
        }
    }

    pub fn main() -> glib::ExitCode {
        let mut options = Options { rows: 1_000_000, folder_every: None, measure: false, search: false };
        let mut arguments = std::env::args().skip(1);
        while let Some(argument) = arguments.next() {
            let mut number = || arguments.next().and_then(|text| text.parse().ok()).unwrap_or_else(|| panic!("{argument} takes a number"));
            match argument.as_str() {
                "--rows" => options.rows = number(),
                "--folder-every" => options.folder_every = Some(number()),
                "--measure" => options.measure = true,
                "--search" => options.search = true,
                _ => panic!("{argument}? There are --rows N, --folder-every N, --measure and --search"),
            }
        }

        // A failed check ends the program; GLib would go on without the task that failed.
        let report = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            report(panic);
            std::process::exit(101);
        }));

        let app = adw::Application::builder().application_id(APP_ID).build();
        app.connect_activate(move |app| open(app, options));
        app.run_with_args::<&str>(&[])
    }

    fn open(app: &adw::Application, options: Options) {
        println!(
            "probe: GTK {}.{}.{}, libadwaita {}.{}.{}, {options:?}",
            gtk::major_version(),
            gtk::minor_version(),
            gtk::micro_version(),
            adw::major_version(),
            adw::minor_version(),
            adw::micro_version(),
        );
        if options.search {
            return open_and_search(app, options);
        }
        let stage = Stage::new(Arc::new(ProbeWaker));
        STAGE.with(|slot| slot.set(stage.clone()).expect("activated once"));

        let elsewhere = gtk::Button::builder().icon_name("edit-find-symbolic").tooltip_text("Somewhere else to have the focus").build();
        let header = adw::HeaderBar::builder().title_widget(&adw::WindowTitle::new("Collection at Scale", "synthetic.zip")).build();
        header.pack_end(&elsewhere);
        let content = adw::ToolbarView::builder().content(stage.adapter.widget()).build();
        content.add_top_bar(&header);
        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Collection at Scale")
            .default_width(900)
            .default_height(600)
            .content(&content)
            .build();
        add_actions(&window, &stage, &elsewhere);
        window.present();

        glib::spawn_future_local(async move {
            let run = Run { stage, window, elsewhere };
            run.painted().await;
            run.first_show(options).await;
            if options.measure {
                run.measure(options).await;
                run.window.close();
            } else {
                println!("probe: ready");
            }
        });
    }

    fn open_and_search(app: &adw::Application, options: Options) {
        let archive = ListedArchive::new(StoreTuning::default());
        let content = adw::ToolbarView::builder().content(archive.adapter.widget()).build();
        content.add_top_bar(&adw::HeaderBar::new());
        let window = adw::ApplicationWindow::builder().application(app).title("Search at Scale").default_width(900).default_height(600).content(&content).build();
        window.present();
        glib::spawn_future_local(async move {
            painted(&window).await;
            archive.send_many(u64::from(options.rows));
            let folder = |archive: &ListedArchive, inside: Option<EntryId>| (archive.shown().child_count(inside) > 0).then(|| archive.shown().child_at(inside, SnapshotRow::new(0)));
            // One folder with all the others in it, and in the last of them the last entries.
            let folders = options.rows.div_ceil(1000);
            let is_listed = |archive: &ListedArchive| {
                let shown = archive.shown();
                folder(archive, None).is_some_and(|all| shown.child_count(Some(all)) == folders && {
                    let last = shown.child_at(Some(all), SnapshotRow::new(folders - 1));
                    shown.child_count(Some(last)) == options.rows - (folders - 1) * 1000
                })
            };
            wait(&archive, &window, "the listing", is_listed).await;
            let inside = folder(&archive, folder(&archive, None)).expect("a folder in the folder");
            archive.store.dispatch(Intent::LocationRequested { document: archive.document, collection: DECLARATION.id, parent: Some(inside) });
            wait(&archive, &window, "into a folder of 1000", |archive| archive.folder() == Some(inside)).await;

            let typed = |text: &str| {
                let filter = archive.ask_for(text);
                move |archive: &ListedArchive| *archive.shown().filter() == filter
            };
            for text in ["s", "so", "som", "some", "some file 0", "some file 00", "some file 000", "some file 00000", "some file 000001", "some file 00000", "some file", "e", "folder", "folder/", "nothing is called this", "some"] {
                wait(&archive, &window, &format!("{text:?}"), typed(text)).await;
                let shown = archive.shown();
                println!("probe:   {} rows, near: {:?}", shown.child_count(None), shown.nearest_rows());
            }
            let model = archive.adapter.model();
            assert!(model.select_all());
            wait(&archive, &window, "\"e\", with everything selected", typed("e")).await;
            archive.ask_for("");
            wait(&archive, &window, "\"\", out of the search", |archive| !archive.shown().filter().narrows()).await;
            window.close();
        });
    }

    /// Takes turns until this holds. Says how long it waited, and of the turn that brought it how long that kept the interface, by itself and until
    /// it was painted.
    async fn wait(archive: &ListedArchive, window: &adw::ApplicationWindow, what: &str, holds: impl Fn(&ListedArchive) -> bool) {
        let asked = Instant::now();
        loop {
            let began = Instant::now();
            archive.turn();
            let turn = began.elapsed();
            if holds(archive) {
                painted(window).await;
                let (arrived, shown) = (began - asked, began.elapsed());
                println!("probe: {what}: came after {:.0} ms; {:.1} ms, painted after {:.1} ms", milliseconds(arrived), milliseconds(turn), milliseconds(shown));
                return;
            }
            glib::timeout_future(Duration::from_millis(1)).await;
        }
    }

    /// Done to the stage, or to the button outside the list.
    type ProbeAction = fn(&Stage, &gtk::Button);

    /// What can be asked for from outside, as nothing can be typed or clicked in a
    /// headless session.
    const ACTIONS: &[(&str, ProbeAction)] = &[
        // As a click on the Name header, which toggles the arrow.
        ("click-name-header", |stage, _| {
            let view = stage.adapter.column_view();
            let column = view.columns().item(0).and_downcast::<gtk::ColumnViewColumn>().expect("a name column");
            let order = view.sorter().and_downcast::<gtk::ColumnViewSorter>().map(|sorter| sorter.primary_sort_order());
            let other = if order == Some(gtk::SortType::Ascending) { gtk::SortType::Descending } else { gtk::SortType::Ascending };
            view.sort_by_column(Some(&column), other);
        }),
        ("select-all", |stage, _| _ = stage.adapter.model().select_all()),
        ("unselect-all", |stage, _| _ = stage.adapter.model().unselect_all()),
        ("select-some", |stage, _| {
            let model = stage.adapter.model();
            model.select_range(1, 3, true);
            model.select_item(6, false);
            model.select_item(9, false);
        }),
        ("focus-third", |stage, _| focus(stage, 2)),
        ("focus-elsewhere", |_, elsewhere| _ = elsewhere.grab_focus()),
        ("open-first", |stage, _| stage.adapter.column_view().emit_by_name::<()>("activate", &[&0_u32])),
        ("change-cells", |stage, _| {
            stage.step(&SyntheticStep::ChangeCells { parent: stage.folder(), at: SnapshotRow::new(0), rows: 5 });
        }),
    ];

    fn focus(stage: &Stage, position: u32) {
        let view = stage.adapter.column_view();
        view.scroll_to(position, None, gtk::ListScrollFlags::FOCUS, None);
        view.grab_focus();
    }

    fn add_actions(window: &adw::ApplicationWindow, stage: &Stage, elsewhere: &gtk::Button) {
        for (name, perform) in ACTIONS {
            let action = gio::SimpleAction::new(name, None);
            let (stage, elsewhere) = (stage.clone(), elsewhere.clone());
            action.connect_activate(move |_, _| perform(&stage, &elsewhere));
            window.add_action(&action);
        }
    }

    #[derive(Debug)]
    struct Run {
        stage: Stage,
        window: adw::ApplicationWindow,
        elsewhere: gtk::Button,
    }

    impl Run {
        async fn first_show(&self, options: Options) {
            let before = resident_kib();
            let mut collection = SyntheticCollection::new(DECLARATION).entries(options.rows);
            if let Some(n) = options.folder_every {
                collection = collection.folder_every(n);
            }
            let snapshot = collection.snapshot();
            let with_snapshot = resident_kib();
            self.stage.post_rebuilt(snapshot);
            self.timed("first show", || self.stage.turn()).await;
            println!(
                "probe:   resident: {} MiB with an empty window, {} MiB with the snapshot, {} MiB shown",
                before / 1024,
                with_snapshot / 1024,
                resident_kib() / 1024,
            );
        }

        async fn measure(&self, options: Options) {
            let n = options.rows;
            let (stage, parent) = (&self.stage, None);
            let splice = |at, removed, inserted| SyntheticStep::Splice(Splice { parent, at: SnapshotRow::new(at), removed, inserted });
            self.check();

            self.step("append 4096", &splice(n, 0, 4096)).await;
            self.step("insert 100 above", &splice(0, 0, 100)).await;
            self.step("remove 100 in the middle", &splice(n / 2, 100, 0)).await;
            self.step("change the cells of 1000 rows", &SyntheticStep::ChangeCells { parent, at: SnapshotRow::new(0), rows: 1000 }).await;

            self.scroll("three rows at a time", 200, |_, at| at + 102.0).await;
            self.scroll("by a two-hundredth of the list, so that every row is new", 200, |end, at| at + end / 201.0).await;
            stage.adapter.widget().vadjustment().set_value(0.0);
            self.painted().await;

            // Nothing selected and nobody focused, at the top.
            self.step("sort, nothing focused", &SyntheticStep::Reverse).await;

            focus(stage, n / 3);
            self.painted().await;
            self.step("sort, a row focused", &SyntheticStep::Reverse).await;

            self.elsewhere.grab_focus();
            self.step("sort, focus outside the list", &SyntheticStep::Reverse).await;
            assert!(self.elsewhere.is_focus(), "the list took the focus from somewhere else");

            self.timed("select all", || assert!(stage.adapter.model().select_all())).await;
            println!("probe:   the selection is {} range(s)", self.selected_ranges());
            self.step("sort, everything selected", &SyntheticStep::Reverse).await;
            self.timed("unselect all", || assert!(stage.adapter.model().unselect_all())).await;

            let every_other: diogenes_store::RowRanges = diogenes_store::RowRanges::from_ranges(
                (0..n / 2).map(|at| SnapshotRow::new(at * 2)..SnapshotRow::new(at * 2 + 1)),
            );
            stage.store.dispatch(diogenes_store::Intent::SelectionEdited {
                document: stage.document,
                collection: DECLARATION.id,
                generation: stage.snapshot().generation(),
                edit: diogenes_store::SelectionEdit::ReplaceAll([(parent, every_other)].into_iter().collect()),
            });
            self.timed("show a selection of every other row", || stage.turn()).await;
            focus(stage, n / 3);
            self.painted().await;
            self.step("sort, every other row selected, one focused", &SyntheticStep::Reverse).await;
            self.timed("unselect every other row", || assert!(stage.adapter.model().unselect_all())).await;

            // What a listing does while it streams in an order that is not the archive's.
            focus(stage, n / 3);
            self.painted().await;
            self.step("a splice that covers every row, one focused", &splice(0, stage.snapshot().child_count(None), n)).await;

            stage.post_rebuilt(SyntheticCollection::new(DECLARATION).entries(n).snapshot());
            self.timed("rebuilt", || stage.turn()).await;
            self.check();
            println!("probe: every check passed");
        }

        async fn step(&self, what: &str, step: &SyntheticStep) {
            let adapter = &self.stage.adapter;
            let (focused, had_focus) = (adapter.focused_entry(), self.list_has_focus());
            self.stage.post(step);
            self.timed(what, || self.stage.turn()).await;
            println!(
                "probe:   focus in the list: {had_focus} before, {} after; focused entry {focused:?} before, {:?} after, {}",
                self.list_has_focus(),
                adapter.focused_entry(),
                match adapter.focused_entry().map(|entry| self.is_in_view(entry)) {
                    Some(true) => "in view",
                    Some(false) => "NOT in view",
                    None => "no place to look for",
                },
            );
            self.check();
        }

        /// The time `act` itself takes, and that until the frame that shows it is painted.
        async fn timed(&self, what: &str, act: impl FnOnce()) {
            let before = self.stage.adapter.model().row_object_census();
            let began = Instant::now();
            act();
            let done = began.elapsed();
            self.painted().await;
            let shown = began.elapsed();
            let after = self.stage.adapter.model().row_object_census();
            println!(
                "probe: {what}: {:.1} ms, painted after {:.1} ms; rows asked for {}, objects made {}, alive {}",
                milliseconds(done),
                milliseconds(shown),
                after.asked - before.asked,
                after.made - before.made,
                after.alive,
            );
        }

        /// What GTK does for each frame of a scroll: layout, binding of cells, drawing.
        async fn scroll(&self, how: &str, frames: u32, next: impl Fn(f64, f64) -> f64) {
            let clock = self.window.frame_clock().expect("a presented window has a clock");
            let began = Rc::new(Cell::new(Instant::now()));
            let begins = Rc::clone(&began);
            let handler = clock.connect_before_paint(move |_| begins.set(Instant::now()));
            let along = self.stage.adapter.widget().vadjustment();
            let mut took = Vec::new();
            for _ in 0..frames {
                along.set_value(next(along.upper(), along.value()));
                self.painted().await;
                took.push(began.get().elapsed());
            }
            clock.disconnect(handler);
            took.sort();
            println!(
                "probe: scroll {how}: {frames} frames, median {:.1} ms, slowest {:.1} ms",
                milliseconds(took[took.len() / 2]),
                milliseconds(took[took.len() - 1]),
            );
        }

        fn check(&self) {
            self.stage.check_against_snapshot();
        }

        async fn painted(&self) {
            painted(&self.window).await;
        }

        fn selected_ranges(&self) -> usize {
            self.stage.view(|view| {
                let selection = view.collection_selection(self.stage.document, DECLARATION.id).expect("the document is open");
                selection.by_parent.values().map(|rows| rows.iter().len()).sum()
            })
        }

        fn list_has_focus(&self) -> bool {
            gtk::prelude::GtkWindowExt::focus(&self.window).is_some_and(|focus| focus.is_ancestor(self.stage.adapter.column_view()))
        }

        /// Is a widget that is named after this entry within the scrolled window?
        fn is_in_view(&self, entry: EntryId) -> bool {
            let name = match self.stage.snapshot().cell(entry, diogenes_store::testing::COLUMN_NAME) {
                diogenes_store::CellValue::Text(name) => name.to_owned(),
                other => panic!("{other:?} is no name"),
            };
            let viewport = self.stage.adapter.widget();
            find_label(viewport.upcast_ref(), &name).and_then(|label| label.compute_bounds(viewport)).is_some_and(|bounds| {
                bounds.y() >= 0.0 && bounds.y() + bounds.height() <= viewport.height() as f32
            })
        }
    }

    /// Until a frame that was asked for now has been painted.
    async fn painted(window: &adw::ApplicationWindow) {
        let (send, painted) = futures_channel();
        window.queue_draw();
        let clock = window.frame_clock().expect("a presented window has a clock");
        let handler = clock.connect_after_paint(move |_| send());
        painted.await;
        clock.disconnect(handler);
    }

    fn find_label(under: &gtk::Widget, text: &str) -> Option<gtk::Label> {
        if let Some(label) = under.downcast_ref::<gtk::Label>().filter(|label| label.is_mapped() && label.text() == text) {
            return Some(label.clone());
        }
        std::iter::successors(under.first_child(), WidgetExt::next_sibling).find_map(|child| find_label(&child, text))
    }

    /// A future, and what makes it ready.
    fn futures_channel() -> (impl Fn(), impl Future<Output = ()>) {
        let (ready, waiting) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(None::<std::task::Waker>)));
        let (set, waker) = (Rc::clone(&ready), Rc::clone(&waiting));
        let send = move || {
            set.set(true);
            if let Some(waker) = waker.take() {
                waker.wake();
            }
        };
        let wait = std::future::poll_fn(move |context| {
            if ready.get() {
                return std::task::Poll::Ready(());
            }
            waiting.set(Some(context.waker().clone()));
            std::task::Poll::Pending
        });
        (send, wait)
    }

    fn milliseconds(duration: Duration) -> f64 {
        duration.as_secs_f64() * 1000.0
    }

    fn resident_kib() -> u64 {
        let status = std::fs::read_to_string("/proc/self/status").expect("Linux says how large a process is");
        let line = status.lines().find_map(|line| line.strip_prefix("VmRSS:")).expect("VmRSS is always there");
        line.trim().trim_end_matches(" kB").parse().expect("a number of kB")
    }
}
