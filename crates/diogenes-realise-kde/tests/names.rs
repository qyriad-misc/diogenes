//! How wide the columns of a list are, and what somebody with a keyboard sees of a deep tree (0062), on the real Qt and with the store's own
//! derivations: `cargo test -p diogenes-realise-kde` in the dev shell. Offscreen, as `collection.rs`.

#[cfg(target_os = "linux")]
#[path = "common/app.rs"]
mod app;
#[cfg(target_os = "linux")]
#[path = "common/archive.rs"]
mod archive;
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
    use std::process::ExitCode;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{KdeApplication, KdeRowId, KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods};
    use diogenes_plan::kde::{KdeColumnWidth, KdePartRealisation, KdePlan, KdeRowsLookedAt, KdeTreeViewPlan};
    use diogenes_plan::{KeptColumn, has_a_widest_text};
    use diogenes_realise_kde::collection::{KdeCellFormat, KdeCollectionAdapter};
    use diogenes_store::testing::{COLLECTION, job_has_compared, job_has_listed};
    use diogenes_store::{CellValue, Intent, SnapshotRow, SortSpec};
    use diogenes_ui_model::{CellValueType, ColumnId, SortDirection};

    use crate::archive::{Archive, plan_with_a_search, start};
    use crate::app::{choose, settle};

    const NAME: usize = 0;
    const SIZE: usize = 1;
    const MODIFIED: usize = 2;

    /// Longer than what an ordinary window leaves for it.
    const LONG: &str = "InventoryReplenishmentExternalValuationCorrectionServiceIntegrationTestWithAPostgresDatabaseInAContainerAndOneMoreWord.java";

    /// What a case has another plan say, and the case.
    type Case = (fn(&mut KdePlan), fn(Archive) -> ExitCode);

    const AS_THE_RULES: fn(&mut KdePlan) = |_| {};

    const CASES: &[(&str, Case)] = &[
        ("a value has a widest text exactly if a plan may ask for it", (AS_THE_RULES, a_value_has_a_widest_text_exactly_if_a_plan_may_ask)),
        ("a column of values without one is as wide as its title", (its_kind_as_wide_as_a_text_that_there_is_not, a_plan_that_c22_refuses_gets_a_title)),
        ("a plan can have fewer rows looked at", (only_two_hundred_rows, a_plan_can_look_at_fewer_rows)),
        ("the names are whole, and the others as wide as what they hold", (AS_THE_RULES, the_names_are_whole)),
        ("a folder that is opened widens the names, and one that is closed gives the room back", (AS_THE_RULES, folders_widen_and_give_back)),
        ("scrolling moves no column for a name that is merely long", (AS_THE_RULES, scrolling_moves_no_column)),
        ("a row with no room for its name gets some once nobody scrolls", (AS_THE_RULES, a_row_without_a_name_gets_one)),
        ("a search that opens a thousand folders measures once", (AS_THE_RULES, a_search_measures_once)),
        ("another order only widens", (AS_THE_RULES, another_order_only_widens)),
        ("who drags one column has that one", (AS_THE_RULES, who_drags_one_has_that_one)),
        ("a name that was dragged goes on having room for how deep it is", (AS_THE_RULES, a_dragged_name_follows_the_depth)),
        ("a double click on an edge gives the column back", (AS_THE_RULES, a_double_click_gives_back)),
        ("a larger font makes every column wider that nobody has dragged", (AS_THE_RULES, a_larger_font_widens)),
        ("keys bring the name of a row into view, however deep it is", (AS_THE_RULES, keys_reveal_the_name)),
        ("and also for who reads from the right", (AS_THE_RULES, keys_reveal_the_name_from_the_right)),
        ("rows that come leave a list where it was scrolled to sideways", (AS_THE_RULES, rows_that_come_move_nothing_sideways)),
    ];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |(change, case)| {
            let mut plan = plan_with_a_search(50_000);
            change(&mut plan);
            let archive = start(plan);
            archive.resize(700, 500);
            case(archive)
        })
    }

    impl Archive {
        /// All there is, compared too, and the rows for it shown.
        fn list_all(&self, paths: &[String]) {
            self.list(0, &paths.iter().map(String::as_str).collect::<Vec<_>>());
            self.end(paths.len());
        }

        fn end(&self, files: usize) {
            self.send(job_has_listed(self.listing, files as u64));
            self.send(job_has_compared(self.listing, files as u64, []));
            wait(self.ui, || self.store.with(|store| store.view().has_every_row(self.document)));
            settle(self.ui);
        }

        fn widths(&self) -> Vec<i32> {
            let list = self.list_shown();
            (0..4).map(|column| list.view().column_width(self.ui, column).unwrap()).collect()
        }

        /// What the others leave.
        /// A compositor may send an older size after ours (`common::Stage::resize`), so this asks until the window has kept it for a while.
        fn resize(&self, width: i32, height: i32) {
            let window = &self.window().widget;
            let has = || window.width(self.ui).unwrap();
            window.resize(self.ui, width, height).unwrap();
            let (began, mut kept_since) = (Instant::now(), None);
            while kept_since.is_none_or(|since: Instant| since.elapsed() < Duration::from_millis(100)) {
                assert!(began.elapsed() < Duration::from_secs(10), "the window was asked to be {width} wide and is {} wide each time", has());
                if has() == width {
                    kept_since.get_or_insert_with(Instant::now);
                } else {
                    kept_since = None;
                    window.resize(self.ui, width, height).unwrap();
                }
                std::thread::sleep(Duration::from_millis(2));
                settle(self.ui);
            }
        }

        fn left(&self) -> i32 {
            self.list_shown().view().viewport_width(self.ui).unwrap() - self.widths()[1..].iter().sum::<i32>()
        }

        fn is_whole(&self, column: usize) -> bool {
            let list = self.list_shown();
            let asked = list.view().width_of_contents(self.ui, column, Some(1_000_000)).unwrap();
            asked <= Some(list.view().column_width(self.ui, column).unwrap())
        }

        fn open(&self, folder: KdeRowId, open: bool) {
            let list = self.list_shown();
            list.view().set_expanded(self.ui, list.model(), folder, open).unwrap();
            settle(self.ui);
        }

        /// As a key would.
        fn go_to(&self, row: KdeRowId) {
            let list = self.list_shown();
            list.view().set_current_row(self.ui, list.model(), row).unwrap();
        }

        /// The way down a branch of folders, each with one name.
        fn way(&self, folders: usize) -> Vec<KdeRowId> {
            let snapshot = self.store.with(|store| store.view().shared_snapshot(self.document, COLLECTION)).unwrap();
            let named = |parent, wanted: &str| {
                let row = (0..snapshot.child_count(parent)).find(|row| {
                    let entry = snapshot.child_at(parent, SnapshotRow::new(*row));
                    snapshot.cell(entry, ColumnId("name")) == CellValue::Text(wanted)
                });
                snapshot.child_at(parent, SnapshotRow::new(row.unwrap_or_else(|| panic!("there is no `{wanted}`"))))
            };
            let mut way = Vec::new();
            let mut parent = None;
            for level in 0..folders {
                let folder = named(parent, &format!("level-{level:02}"));
                way.push(KdeCollectionAdapter::row_of(folder));
                parent = Some(folder);
            }
            way
        }

        /// Whether the icon and the name of the row are in the view, or if they are wider than it their beginning.
        fn shows_the_name_of(&self, row: KdeRowId) -> bool {
            let list = self.list_shown();
            let before = list.view().scrolled_sideways_by(self.ui).unwrap();
            list.view().reveal_cell(self.ui, list.model(), row, NAME).unwrap();
            let after = list.view().scrolled_sideways_by(self.ui).unwrap();
            list.view().scroll_sideways_to(self.ui, before).unwrap();
            before == after
        }

        fn stand(&self) -> Vec<String> {
            self.list_shown().columns_as_they_stand().into_iter().map(|there| KeptColumn::from(there).to_string()).collect()
        }
    }

    fn wait(ui: KdeUiThread, is_so: impl Fn() -> bool) {
        let began = Instant::now();
        while !is_so() {
            assert!(began.elapsed() < Duration::from_secs(20), "it never came");
            std::thread::sleep(Duration::from_millis(1));
            settle(ui);
        }
    }

    /// Longer than a list takes to come to rest.
    fn rest(ui: KdeUiThread) {
        let began = Instant::now();
        while began.elapsed() < Duration::from_millis(400) {
            std::thread::sleep(Duration::from_millis(5));
            settle(ui);
        }
    }

    fn branch(levels: usize, leaf: &str) -> String {
        (0..levels).map(|level| format!("level-{level:02}/")).chain([leaf.to_owned()]).collect()
    }

    fn list_plan(plan: &mut KdePlan) -> &mut KdeTreeViewPlan {
        match &mut plan.windows.to_mut()[0].parts.to_mut()[0].realised_as {
            KdePartRealisation::TreeView(view) => view,
            other => panic!("the list is {other:?}"),
        }
    }

    /// 0067 section 1.
    fn a_value_has_a_widest_text_exactly_if_a_plan_may_ask(archive: Archive) -> ExitCode {
        const EVERY: [CellValueType; 7] =
            [CellValueType::Text, CellValueType::ByteCount, CellValueType::Timestamp, CellValueType::Kind, CellValueType::Count, CellValueType::Ratio, CellValueType::Flag];
        let format = KdeCellFormat::new(archive.ui);
        for value in EVERY {
            let samples = format.widest_samples(value);
            assert_eq!(samples.is_some(), has_a_widest_text(value), "{value:?}");
            assert!(samples.is_none_or(|samples| !samples.is_empty() && samples.iter().all(|sample| !sample.is_empty())), "{value:?}");
        }
        assert_eq!(format.widest_samples(CellValueType::Ratio).unwrap(), ["999%", ">99.9%", "100.4%"]);
        // Some locales group the digits.
        let sizes: Vec<String> = format.widest_samples(CellValueType::ByteCount).unwrap().iter().map(|size| size.replace("1,0", "10")).collect();
        assert!(["1023 B", "1023.9 KiB", "1023.9 TiB", "16.0 EiB"].iter().all(|size| sizes.iter().any(|sample| sample == size)), "{sizes:?}");
        assert_eq!(format.widest_samples(CellValueType::Timestamp).unwrap().len(), 12 * 7 * 2);

        ExitCode::SUCCESS
    }

    fn its_kind_as_wide_as_a_text_that_there_is_not(plan: &mut KdePlan) {
        let kind = list_plan(plan).columns.to_mut().iter_mut().find(|column| column.column == ColumnId("kind")).unwrap();
        (kind.width, kind.initially_visible) = (KdeColumnWidth::WidestOfFormat, true);
    }

    /// C22 refuses such a plan. No number of ours stands in for what it lacks.
    fn a_plan_that_c22_refuses_gets_a_title(archive: Archive) -> ExitCode {
        archive.list_all(&["a.txt".to_owned()]);
        let list = archive.list_shown();
        assert_eq!(list.view().column_width(archive.ui, 4).unwrap(), list.view().width_of_title(archive.ui, 4).unwrap());
        ExitCode::SUCCESS
    }

    fn only_two_hundred_rows(plan: &mut KdePlan) {
        list_plan(plan).columns.to_mut()[0].width = KdeColumnWidth::Contents { rows_looked_at: KdeRowsLookedAt::AtMost { rows: 200 }, least_characters: 16 };
    }

    /// 0067 section 3: it is seen.
    fn a_plan_can_look_at_fewer_rows(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        archive.list_all(&(0..2000).map(|row| if row == 600 { format!("file-0600-{LONG}") } else { format!("file-{row:04}.txt") }).collect::<Vec<_>>());
        let list = archive.list_shown();
        assert_eq!(archive.widths()[NAME], archive.left());
        assert!(list.view().width_of_contents(ui, NAME, None).unwrap() > Some(archive.left()), "Qt's own thousand finds it, and is Qt's again");
        ExitCode::SUCCESS
    }

    fn the_names_are_whole(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        archive.list_all(&["a.txt".to_owned(), "b/c.txt".to_owned()]);
        assert_eq!(archive.widths()[NAME], archive.left(), "short names have what is left");
        assert!((0..4).all(|column| archive.is_whole(column)));
        let others = archive.widths()[1..].to_vec();

        // One that comes later widens nothing while the listing goes on, for it would go on and on.
        let measured = archive.list_shown().names_measured().0;
        archive.resize(900, 500);
        assert_eq!((archive.widths()[NAME], &archive.widths()[1..]), (archive.left(), &others[..]), "a wider window is the names'");
        assert_eq!(archive.list_shown().names_measured().0, measured, "and nobody has asked for them");

        // The size is as wide as the widest there can be, and not as what is there.
        let list = archive.list_shown();
        let widest = KdeCellFormat::new(ui).widest_samples(CellValueType::ByteCount).unwrap();
        assert_eq!(others[0], list.view().width_of_widest_text(ui, &widest).unwrap().max(list.view().width_of_title(ui, SIZE).unwrap()));
        ExitCode::SUCCESS
    }

    fn folders_widen_and_give_back(archive: Archive) -> ExitCode {
        archive.list_all(&["a.txt".to_owned(), format!("deep/{LONG}"), "deep/b.txt".to_owned(), "short/b.txt".to_owned()]);
        let (left, others) = (archive.left(), archive.widths()[1..].to_vec());
        assert_eq!(archive.widths()[NAME], left);
        let measured = || archive.list_shown().names_measured().0;

        let before = measured();
        archive.open(archive.row_called("deep"), true);
        let wide = archive.widths()[NAME];
        assert!(wide > left && archive.is_whole(NAME), "{wide} of {left}");
        assert_eq!((measured(), &archive.widths()[1..]), (before + 1, &others[..]));
        archive.open(archive.row_called("short"), true);
        assert_eq!(archive.widths()[NAME], wide);
        archive.open(archive.row_called("short"), false);
        assert_eq!(archive.widths()[NAME], wide, "the long one is still there");
        archive.open(archive.row_called("deep"), false);
        assert_eq!((archive.widths()[NAME], measured()), (left, before + 4), "it is out of sight, and what it took is free");
        ExitCode::SUCCESS
    }

    /// 0062 section 6: one long name in row 2500.
    fn scrolling_moves_no_column(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        let paths: Vec<String> = (0..5000).map(|row| if row == 2500 { format!("file-2500-{LONG}") } else { format!("file-{row:04}.txt") }).collect();
        archive.list_all(&paths);
        let list = archive.list_shown();
        let (widths, measured) = (archive.widths(), list.names_measured().0);
        let stands_still = |after: &str| {
            assert_eq!(archive.widths(), widths, "straight after {after}");
            rest(ui);
            assert_eq!((archive.widths(), list.names_measured().0), (widths.clone(), measured), "some time after {after}");
        };
        archive.go_to(archive.row_called("file-4999.txt"));
        stands_still("End");
        archive.go_to(archive.row_called("file-4980.txt"));
        stands_still("Page Up");
        for _ in 0..20 {
            list.view().scroll_down_by(ui, -60).unwrap();
            settle(ui);
        }
        stands_still("the wheel");
        let long = archive.row_called(&format!("file-2500-{LONG}"));
        archive.go_to(long);
        assert_eq!(list.view().current_row(ui).unwrap(), Some(long));
        stands_still("going to the long name");
        ExitCode::SUCCESS
    }

    /// 30 levels behind 5000 rows.
    fn a_row_without_a_name_gets_one(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        let mut paths: Vec<String> = (0..5000).map(|row| format!("docs/file-{row:04}.txt")).collect();
        paths.push(branch(30, "a-leaf-with-a-name.txt"));
        archive.list_all(&paths);
        archive.open(archive.row_called("docs"), true);
        for folder in archive.way(30) {
            archive.open(folder, true);
        }
        let list = archive.list_shown();
        rest(ui);
        assert_eq!(archive.widths()[NAME], archive.left(), "nobody pays for a branch that is open somewhere");
        assert_eq!(list.view().scrolled_sideways_by(ui).unwrap(), 0);

        let measured = list.names_measured().0;
        let leaf = archive.row_called("a-leaf-with-a-name.txt");
        archive.go_to(leaf);
        assert_eq!(list.names_measured().0, measured);
        rest(ui);
        assert_eq!(list.names_measured().0, measured + 1, "once it has come to rest");
        assert!(archive.widths()[NAME] > archive.left());
        assert!(archive.shows_the_name_of(leaf));
        assert!(list.view().scrolled_sideways_by(ui).unwrap() > 0, "it is a deep one");
        assert!(list.view().is_as_high_as_it_is_in_view(ui, list.model(), leaf).unwrap(), "and the last one, where the scroll bar has come");
        // And again nothing for what comes to rest elsewhere.
        archive.go_to(archive.row_called("file-0000.txt"));
        rest(ui);
        assert_eq!(list.names_measured().0, measured + 1);

        // At the end of a list Qt leaves the last row out, but only if the first in view begins at certain heights.
        for height in 480..500 {
            archive.resize(700, height);
            archive.go_to(leaf);
            list.view().double_click_edge(ui, NAME).unwrap();
            let cells = list.view().cells_in_view(ui, list.model(), NAME).unwrap();
            let widest = cells.iter().map(|cell| cell.indentation + cell.around_the_text + cell.text).max();
            assert!(widest <= Some(archive.widths()[NAME]), "with a window {height} high the last name is cut");
        }
        ExitCode::SUCCESS
    }

    /// 0062 section 6: a counter shows one measurement.
    fn a_search_measures_once(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        let paths: Vec<String> = (0..2000).map(|file| format!("folder-{:04}/{}-{file:04}.txt", file / 2, if file % 2 == 0 { "even" } else { "odd" })).collect();
        archive.list_all(&paths);
        choose(ui, &archive.window().widget, "edit_find");
        settle(ui);
        let list = archive.list_shown();
        let found = |rows: usize| {
            let count = || {
                let snapshot = archive.store.with(|store| store.view().shared_snapshot(archive.document, COLLECTION)).unwrap();
                (0..snapshot.child_count(None)).map(|row| 1 + snapshot.child_count(Some(snapshot.child_at(None, SnapshotRow::new(row)))) as usize).sum::<usize>()
            };
            wait(ui, || count() == rows);
            rest(ui);
        };
        let before = list.names_measured().0;
        archive.type_in("even");
        found(2000);
        assert!(list.view().is_expanded(ui, list.model(), archive.row_called("folder-0999")).unwrap());
        assert_eq!(list.names_measured().0, before + 1);
        archive.type_in("");
        found(3000);
        assert_eq!(list.names_measured().0, before + 2, "and one for what is there when it is closed");

        // As `*` does: Qt says of each that it is open. Then a search that is closed opens each of them again.
        let folders: Vec<_> = (0..1000).map(|folder| archive.row_called(&format!("folder-{folder:04}"))).collect();
        for folder in folders {
            list.view().set_expanded(ui, list.model(), folder, true).unwrap();
        }
        rest(ui);
        assert_eq!(list.names_measured().0, before + 3);
        archive.type_in("even");
        found(2000);
        archive.type_in("");
        found(3000);
        assert!(list.view().is_expanded(ui, list.model(), archive.row_called("folder-0999")).unwrap());
        assert_eq!(list.names_measured().0, before + 5);
        ExitCode::SUCCESS
    }

    fn another_order_only_widens(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        // The long one is beyond what is looked at, in this order.
        let mut paths: Vec<String> = (0..3000).map(|row| format!("a-{row:04}.txt")).collect();
        paths.push(format!("z-{LONG}"));
        archive.list_all(&paths);
        assert_eq!(archive.widths()[NAME], archive.left());
        let sort = |direction| {
            archive.store.dispatch(Intent::SortRequested { document: archive.document, collection: COLLECTION, sort: SortSpec { column: ColumnId("name"), direction } });
            wait(ui, || archive.store.with(|store| store.view().shared_snapshot(archive.document, COLLECTION)).unwrap().sort().direction == direction);
            settle(ui);
        };
        sort(SortDirection::Descending);
        let wide = archive.widths()[NAME];
        assert!(wide > archive.left() && archive.is_whole(NAME));
        sort(SortDirection::Ascending);
        assert_eq!(archive.widths()[NAME], wide);
        ExitCode::SUCCESS
    }

    /// 0062 section 4.
    fn who_drags_one_has_that_one(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        archive.list_all(&["a.txt".to_owned(), format!("deep/{LONG}")]);
        assert_eq!(archive.stand(), ["name", "size", "modified", "ratio", "-kind"]);
        let list = archive.list_shown();
        let before = archive.widths();
        list.view().set_column_width(ui, SIZE, before[SIZE] + 20).unwrap();
        assert_eq!(archive.widths()[NAME], before[NAME], "nothing moves by itself while the pointer has an edge");

        archive.open(archive.row_called("deep"), true);
        assert!(archive.widths()[NAME] > before[NAME] && archive.is_whole(NAME), "the name has grown");
        assert_eq!(archive.stand(), ["name".to_owned(), format!("size={}", before[SIZE] + 20), "modified".into(), "ratio".into(), "-kind".into()]);
        archive.open(archive.row_called("deep"), false);
        assert_eq!(archive.widths()[NAME], archive.left(), "and goes on filling the window");
        assert_eq!(archive.widths()[SIZE], before[SIZE] + 20);
        ExitCode::SUCCESS
    }

    fn a_dragged_name_follows_the_depth(archive: Archive) -> ExitCode {
        const NARROW: i32 = 90;
        let ui = archive.ui;
        archive.list_all(&["a-flat-row-with-a-long-name.txt".to_owned(), branch(12, "a-leaf-with-a-long-name.txt")]);
        let list = archive.list_shown();
        list.view().set_column_width(ui, NAME, NARROW).unwrap();
        archive.resize(800, 500);
        assert_eq!(archive.widths()[NAME], NARROW, "it does not take what is left any more");
        let way = archive.way(12);
        archive.open(way[0], true);
        let indentation = archive.widths()[NAME] - NARROW;
        assert!(indentation > 0);
        for folder in &way[1..] {
            archive.open(*folder, true);
        }
        assert_eq!(archive.widths()[NAME], NARROW + 12 * indentation, "each level has its indentation beside");
        assert_eq!(archive.stand()[0], format!("name={NARROW}"), "what is kept is what the hand gave");
        archive.open(way[0], false);
        assert_eq!(archive.widths()[NAME], NARROW, "however narrow that is");
        assert_eq!(list.names_measured().0, 1 + usize::from(list.names_measured().0 == 2), "and nobody measures names for it");
        ExitCode::SUCCESS
    }

    fn a_double_click_gives_back(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        archive.list_all(&["a.txt".to_owned(), "b.txt".to_owned()]);
        let list = archive.list_shown();
        let planned = archive.widths();
        for column in [NAME, SIZE, MODIFIED] {
            list.view().set_column_width(ui, column, 50).unwrap();
        }
        assert_eq!(archive.stand()[..4], ["name=50", "size=50", "modified=50", "ratio"]);
        list.view().double_click_edge(ui, SIZE).unwrap();
        settle(ui);
        assert_eq!(archive.stand()[..4], ["name=50", "size", "modified=50", "ratio"]);
        assert_eq!(archive.widths()[SIZE], planned[SIZE]);
        list.view().double_click_edge(ui, NAME).unwrap();
        settle(ui);
        assert_eq!((archive.stand()[0].as_str(), archive.widths()[NAME]), ("name", archive.left()));
        ExitCode::SUCCESS
    }

    fn a_larger_font_widens(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        archive.list_all(&[format!("{LONG}.txt"), "b.txt".to_owned()]);
        let list = archive.list_shown();
        list.view().set_column_width(ui, 3, 120).unwrap();
        let before = archive.widths();
        KdeApplication::set_font_size(ui, 18);
        settle(ui);
        let after = archive.widths();
        assert!((0..3).all(|column| after[column] > before[column] * 5 / 4), "{before:?}, then {after:?}");
        assert_eq!(after[3], 120, "a drag is a distance on somebody's screen");
        assert!([NAME, SIZE, MODIFIED].into_iter().all(|column| archive.is_whole(column)));
        ExitCode::SUCCESS
    }

    fn keys_reveal_the_name(archive: Archive) -> ExitCode {
        goes_down_and_up_again(&archive);
        ExitCode::SUCCESS
    }

    fn keys_reveal_the_name_from_the_right(archive: Archive) -> ExitCode {
        KdeApplication::set_reads_from_the_right(archive.ui, true);
        settle(archive.ui);
        goes_down_and_up_again(&archive);
        ExitCode::SUCCESS
    }

    /// 0062 section 5: 40 levels.
    fn goes_down_and_up_again(archive: &Archive) {
        let ui = archive.ui;
        archive.list_all(&[branch(40, "the-leaf.txt"), "z.txt".to_owned()]);
        let list = archive.list_shown();
        let way = archive.way(40);
        let mut furthest = 0;
        for folder in &way {
            archive.go_to(*folder);
            assert!(archive.shows_the_name_of(*folder));
            archive.open(*folder, true);
            assert!(archive.shows_the_name_of(*folder), "it is still there once it is open");
            let sideways = list.view().scrolled_sideways_by(ui).unwrap();
            assert!(sideways >= furthest, "no way back while one goes on");
            furthest = sideways;
        }
        assert!(furthest > 150, "{furthest}");
        archive.go_to(archive.row_called("the-leaf.txt"));
        assert!(archive.shows_the_name_of(archive.row_called("the-leaf.txt")));
        for folder in way.iter().rev() {
            archive.go_to(*folder);
            assert!(archive.shows_the_name_of(*folder));
        }
        assert!(list.view().scrolled_sideways_by(ui).unwrap() < furthest / 4);
    }

    fn rows_that_come_move_nothing_sideways(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        let mut paths = vec![LONG.to_owned()];
        paths.extend((0..100).map(|row| format!("m-{row:03}.txt")));
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        archive.list(0, &paths);
        archive.until("the first rows", |archive| archive.rows().len() == 101);
        let list = archive.list_shown();
        assert!(archive.widths()[NAME] > archive.left());
        // Down a bit, so that whatever brings its rows back has something to do.
        archive.go_to(archive.row_called("m-050.txt"));
        list.view().scroll_sideways_to(ui, 100).unwrap();
        let down = list.view().scrolled_down_by(ui).unwrap();
        assert!(down > 0);
        archive.list(1000, &["b.txt", "z.txt"]);
        archive.until("two more rows", |archive| archive.rows().len() == 103);
        assert!(list.view().scrolled_down_by(ui).unwrap() > down, "one of them is further up");
        assert_eq!(list.view().scrolled_sideways_by(ui).unwrap(), 100, "somebody reads the dates meanwhile");
        ExitCode::SUCCESS
    }
}
