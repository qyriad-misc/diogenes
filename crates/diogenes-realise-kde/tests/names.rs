//! How wide the columns of a list are, what somebody with a keyboard sees of a deep tree (0062), and how they close its folders (0072), on the real Qt and with the store's own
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
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use diogenes_kde_toolkit::{
        KdeApplication, KdeCellValue, KdeItemModel, KdeItemModelSource, KdeRowId, KdeRowPlace, KdeTextElideMode, KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods, new_tree_view, qt,
    };
    use diogenes_plan::kde::{KdeColumnWidth, KdeOutwardArrowOnOpenFolder, KdePartRealisation, KdePlan, KdeRowsLookedAt, KdeTreeViewPlan};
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
        ("every widest text is painted whole in the column that is planned for it", (AS_THE_RULES, every_widest_text_is_painted_whole)),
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
        ("the outward arrow closes an open folder, however deep it is, and then leads out", (AS_THE_RULES, the_outward_arrow_closes)),
        ("and for who reads from the right it is Right, and Left goes in", (AS_THE_RULES, the_outward_arrow_closes_from_the_right)),
        ("a folder that is closed by an arrow has its name in view, wherever somebody had scrolled", (AS_THE_RULES, what_the_arrow_closes_is_in_view)),
        ("while Qt shows how a folder closes nothing moves, and then the room is given back", (AS_THE_RULES, nothing_moves_while_a_folder_closes)),
        ("the outward arrow leads from a file that was found to its folder at the first press", (AS_THE_RULES, the_outward_arrow_leads_from_a_find)),
        ("a plan can leave the outward arrow to Qt", (the_arrow_is_qts, a_plan_can_leave_the_arrow_to_qt)),
    ];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |(change, case)| {
            let mut plan = plan_with_a_search(50_000);
            change(&mut plan);
            let archive = start(plan);
            archive.resize(700, 500);
            // Or every folder that is closed would take a quarter of a second. One case is about that.
            archive.list_shown().view().set_animated(archive.ui, false).unwrap();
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

        /// As on the keyboard, and whether anything in the window has answered it before the window itself.
        fn press(&self, key: qt::Qt__Key) -> bool {
            let answered = self.list_shown().view().press_key(self.ui, key).unwrap();
            settle(self.ui);
            answered
        }

        fn is_open(&self, folder: KdeRowId) -> bool {
            let list = self.list_shown();
            let in_the_view = list.view().is_expanded(self.ui, list.model(), folder).unwrap();
            let in_the_store = self.store.with(|store| store.view().expanded(self.document, COLLECTION).any(|open| KdeCollectionAdapter::row_of(open) == folder));
            assert_eq!(in_the_view, in_the_store, "the store knows what is open");
            in_the_view
        }

        fn has_the_keyboard(&self, row: KdeRowId) -> bool {
            self.list_shown().view().current_row(self.ui).unwrap() == Some(row)
        }

        fn sideways(&self) -> i32 {
            self.list_shown().view().scrolled_sideways_by(self.ui).unwrap()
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

    /// Texts in three columns, for what Breeze leaves free beside one depends on whether its column is the first, the last or between others.
    #[derive(Debug)]
    struct Texts(Vec<String>);

    impl KdeItemModelSource for Texts {
        fn row_count(&self, parent: KdeRowId) -> usize {
            if parent == KdeRowId::ROOT { self.0.len() } else { 0 }
        }

        fn column_count(&self) -> usize {
            3
        }

        fn row_at(&self, _parent: KdeRowId, row: usize) -> Option<KdeRowId> {
            (row < self.0.len()).then_some(KdeRowId(row + 1))
        }

        fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace> {
            Some(KdeRowPlace { parent: KdeRowId::ROOT, row: row.0.checked_sub(1)? })
        }

        fn cell(&self, row: KdeRowId, _column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            match role {
                qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(self.0[row.0 - 1].clone()),
                qt::QT_ITEMDATAROLE_TEXTALIGNMENTROLE => KdeCellValue::Integer((qt::QT_ALIGNMENTFLAG_ALIGNRIGHT | qt::QT_ALIGNMENTFLAG_ALIGNVCENTER) as i32),
                _ => KdeCellValue::Unset,
            }
        }

        fn heading(&self, _column: usize, _role: qt::Qt__ItemDataRole) -> KdeCellValue {
            KdeCellValue::Unset
        }
    }

    /// 0074 section 4. It is looked at what is painted: Breeze cuts a text by a rule of its own, and a width that was right by our sums was not.
    fn every_widest_text_is_painted_whole(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        assert!(KdeApplication::set_style(ui, "breeze"), "the dev shell has KDE's own style");
        let format = KdeCellFormat::new(ui);
        let pictures = std::env::temp_dir().join(format!("diogenes-widest-texts-{}", std::process::id()));
        std::fs::create_dir_all(&pictures).unwrap();
        let mut cut = Vec::new();
        for points in [10, 14] {
            KdeApplication::set_font_size(ui, points);
            settle(ui);
            for value in [CellValueType::ByteCount, CellValueType::Timestamp, CellValueType::Ratio, CellValueType::Flag] {
                let texts = format.widest_samples(value).unwrap();
                let model = KdeItemModel::new_flat(ui, Rc::new(Texts(texts.clone())));
                let view = new_tree_view(ui);
                view.set_root_is_decorated(ui, false).unwrap();
                view.set_text_elide(ui, KdeTextElideMode::Middle).unwrap();
                view.set_last_column_stretches(ui, false).unwrap();
                view.set_model(ui, &model).unwrap();
                view.resize(ui, 1500, 400).unwrap();
                let planned = view.width_of_widest_text(ui, &texts).unwrap();
                let around_a_text = view.width_of_widest_text(ui, &[String::new()]).unwrap();
                assert_eq!(view.width_of_characters(ui, 16).unwrap() - view.characters(ui, 16).unwrap(), around_a_text, "so many characters have as much around them");
                let painted = |nth: usize, column: usize, file: &str| {
                    let (row, file) = (KdeRowId(nth + 1), pictures.join(file));
                    view.scroll_to_row(ui, &model, row).unwrap();
                    assert!(view.save_picture_of_cell(ui, &model, row, column, planned, &file).unwrap(), "{}", file.display());
                    std::fs::read(file).unwrap()
                };
                for (nth, text) in texts.iter().enumerate() {
                    (0..3).for_each(|column| view.set_column_width(ui, column, planned).unwrap());
                    let in_what_is_planned = [0, 1, 2].map(|column| painted(nth, column, "planned.png"));
                    (0..3).for_each(|column| view.set_column_width(ui, column, planned + 100).unwrap());
                    let with_room_to_spare = [0, 1, 2].map(|column| painted(nth, column, "with-room.png"));
                    let differs = (0..3).filter(|column| in_what_is_planned[*column] != with_room_to_spare[*column]);
                    cut.extend(differs.map(|column| format!("“{text}” of {value:?} in column {column} at {points} points, {planned} wide")));
                }
            }
        }
        std::fs::remove_dir_all(&pictures).unwrap();
        assert!(cut.is_empty(), "{} are painted otherwise than where there is room to spare:\n{}", cut.len(), cut.join("\n"));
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
        let widest = KdeCellFormat::new(ui).widest_samples(CellValueType::Timestamp).unwrap();
        assert_eq!(others[1], list.view().width_of_widest_text(ui, &widest).unwrap().max(list.view().width_of_title(ui, MODIFIED).unwrap()));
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

    /// 40 levels, each with files behind its folder, gone down by keys, and the keyboard on the innermost folder, which is open.
    fn gone_down(archive: &Archive, inward: qt::Qt__Key, at_the_top: Option<&str>) -> Vec<KdeRowId> {
        let mut paths = vec![branch(40, "the-leaf.txt")];
        paths.extend(at_the_top.map(str::to_owned));
        paths.extend((0..40).flat_map(|level| ["notes", "weather"].map(|name| branch(level, &format!("{name}-{level:02}.txt")))));
        archive.list_all(&paths);
        let way = archive.way(40);
        archive.go_to(way[0]);
        for folder in &way {
            assert!(archive.has_the_keyboard(*folder));
            assert!(archive.press(inward) && archive.is_open(*folder), "it opens");
            assert!(archive.press(inward), "and then leads in");
        }
        assert!(archive.has_the_keyboard(archive.row_called("the-leaf.txt")));
        way
    }

    /// 0072 section 1.
    fn the_outward_arrow_closes(archive: Archive) -> ExitCode {
        goes_out(&archive, qt::QT_KEY_Key_Right, qt::QT_KEY_Key_Left);
        ExitCode::SUCCESS
    }

    fn the_outward_arrow_closes_from_the_right(archive: Archive) -> ExitCode {
        KdeApplication::set_reads_from_the_right(archive.ui, true);
        settle(archive.ui);
        goes_out(&archive, qt::QT_KEY_Key_Left, qt::QT_KEY_Key_Right);
        ExitCode::SUCCESS
    }

    fn goes_out(archive: &Archive, inward: qt::Qt__Key, outward: qt::Qt__Key) {
        let list = archive.list_shown();
        let way = gone_down(archive, inward, None);
        assert!(archive.press(outward), "out of the leaf");
        for (level, folder) in way.iter().enumerate().rev() {
            assert!(archive.has_the_keyboard(*folder) && archive.is_open(*folder));
            let (measured, selected) = (list.names_measured().0, list.view().selected_rows(archive.ui).unwrap());
            assert!(archive.press(outward), "at level {level} the window gets a key that has closed a folder");
            assert!(!archive.is_open(*folder) && archive.has_the_keyboard(*folder), "level {level}");
            assert!(archive.shows_the_name_of(*folder), "level {level}");
            assert_eq!(list.view().selected_rows(archive.ui).unwrap(), selected);
            assert_eq!(list.names_measured().0, measured + 1, "one closing, and one measurement for it");
            if level > 0 {
                assert!(archive.press(outward), "the next one leads out");
            }
        }
        assert!(!archive.press(outward), "of a closed folder at the top, in a list that stands at its beginning, nothing is to be made");
        assert!(way[1..].iter().all(|folder| !list.view().is_expanded(archive.ui, list.model(), *folder).unwrap()));
    }

    /// Where the brief against the ruling had its best case: somebody reads the dates, and presses an arrow.
    fn what_the_arrow_closes_is_in_view(archive: Archive) -> ExitCode {
        const FAR: i32 = 100_000;
        let ui = archive.ui;
        // So long that even the deepest folder is out of view once one has scrolled to the dates.
        let way = gone_down(&archive, qt::QT_KEY_Key_Right, Some(&format!("{LONG}-{LONG}")));
        let list = archive.list_shown();
        let closes = |folder: KdeRowId, column: usize, from: i32| {
            list.view().set_current_cell(ui, list.model(), folder, column).unwrap();
            list.view().scroll_sideways_to(ui, from).unwrap();
            let from = archive.sideways();
            assert!(archive.is_open(folder));
            assert!(!archive.shows_the_name_of(folder), "{folder:?} is in view from {from}, {column}");
            assert!(archive.press(qt::QT_KEY_Key_Left));
            assert!(!archive.is_open(folder) && archive.shows_the_name_of(folder), "from {from}");
            assert_eq!((list.view().current_row(ui).unwrap(), list.view().current_column(ui).unwrap()), (Some(folder), Some(column)));
        };
        closes(way[35], NAME, FAR);
        closes(way[34], NAME, 0);
        closes(way[33], MODIFIED, FAR);
        // Only that one, whatever else is selected.
        list.view().select_row(ui, list.model(), way[20], false).unwrap();
        list.view().select_row(ui, list.model(), way[32], true).unwrap();
        closes(way[32], SIZE, FAR);
        assert!(archive.is_open(way[20]));
        // At the top, where Qt would go back by a step and leave it open.
        closes(way[0], NAME, FAR);
        ExitCode::SUCCESS
    }

    /// Rows would stand beside the picture of those below them.
    fn nothing_moves_while_a_folder_closes(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        let way = gone_down(&archive, qt::QT_KEY_Key_Right, None);
        let list = archive.list_shown();
        // From the beginning too, where Qt's own closing lays the rows out at once.
        for sideways in [60, 0] {
            list.view().set_animated(ui, false).unwrap();
            archive.go_to(way[4]);
            if !archive.is_open(way[4]) {
                archive.press(qt::QT_KEY_Key_Right);
            }
            // The deepest rows make the list long, and the keyboard's row goes to its top: what is left does not reach down to the end.
            archive.go_to(way[39]);
            archive.go_to(way[4]);
            list.view().scroll_sideways_to(ui, sideways).unwrap();
            assert!(archive.shows_the_name_of(way[4]));
            rest(ui);
            list.view().set_animated(ui, true).unwrap();
            let stands = || (archive.widths(), archive.sideways(), list.view().scrolled_down_by(ui).unwrap());
            let (before, measured) = (stands(), list.names_measured().0);
            assert!(before.1 == sideways && before.2 > 0, "{before:?}");
            assert!(archive.press(qt::QT_KEY_Key_Left));
            assert!(list.view().is_animating(ui).unwrap() && !archive.is_open(way[4]));
            while list.view().is_animating(ui).unwrap() {
                assert_eq!((stands(), list.names_measured().0), (before.clone(), measured));
                settle(ui);
            }
            rest(ui);
            assert_eq!((list.names_measured().0, archive.widths()[NAME], archive.sideways()), (measured + 1, archive.left(), 0));
            assert!(archive.shows_the_name_of(way[4]));
        }
        let measured = list.names_measured().0;

        // Who presses it again at once goes on at once.
        assert!(archive.press(qt::QT_KEY_Key_Left) && archive.has_the_keyboard(way[3]));
        assert!(archive.press(qt::QT_KEY_Key_Left) && !archive.is_open(way[3]));
        assert!(list.view().is_animating(ui).unwrap());
        assert!(archive.press(qt::QT_KEY_Key_Left) && archive.has_the_keyboard(way[2]));
        assert!(!list.view().is_animating(ui).unwrap());
        rest(ui);
        assert_eq!(list.names_measured().0, measured + 1);
        ExitCode::SUCCESS
    }

    /// 0072, Deferred 1: a search opens every row there is, files too.
    fn the_outward_arrow_leads_from_a_find(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        archive.list_all(&["docs/letters/reply.txt".to_owned(), branch(40, "replies.txt"), "z.txt".to_owned()]);
        choose(ui, &archive.window().widget, "edit_find");
        settle(ui);
        archive.type_in("repl");
        archive.until("what is found", |archive| archive.rows().len() == 44);
        let list = archive.list_shown();
        let (shallow, deep) = (archive.row_called("reply.txt"), archive.row_called("replies.txt"));
        for (file, folder) in [(shallow, archive.row_called("letters")), (deep, archive.way(40)[39])] {
            assert!(list.view().is_expanded(ui, list.model(), file).unwrap(), "Qt says so of a file");
            archive.go_to(file);
            assert_eq!(archive.sideways() == 0, file == shallow);
            assert!(archive.press(qt::QT_KEY_Key_Left));
            assert!(archive.has_the_keyboard(folder));
            assert!(list.view().is_expanded(ui, list.model(), folder).unwrap());
            archive.press(qt::QT_KEY_Key_Left);
            assert!(archive.has_the_keyboard(folder) && !list.view().is_expanded(ui, list.model(), folder).unwrap(), "and the next closes that");
        }
        ExitCode::SUCCESS
    }

    fn the_arrow_is_qts(plan: &mut KdePlan) {
        list_plan(plan).outward_arrow_on_open_folder = KdeOutwardArrowOnOpenFolder::ToolkitsOwn;
    }

    /// Pins the condition of `QTreeView::moveCursor` (QTBUG-118515). If this fails, Qt has changed it, and the override in the toolkit can go once
    /// the oldest Qt that we support has that (0072, "Revisit if").
    fn a_plan_can_leave_the_arrow_to_qt(archive: Archive) -> ExitCode {
        let way = gone_down(&archive, qt::QT_KEY_Key_Right, None);
        archive.press(qt::QT_KEY_Key_Left);
        assert!(archive.has_the_keyboard(way[39]) && archive.sideways() > 0);
        archive.press(qt::QT_KEY_Key_Left);
        assert!(archive.has_the_keyboard(way[38]) && archive.is_open(way[39]) && archive.is_open(way[38]), "scrolled sideways, it leads out and closes nothing");
        archive.list_shown().view().scroll_sideways_to(archive.ui, 0).unwrap();
        archive.press(qt::QT_KEY_Key_Left);
        assert!(archive.has_the_keyboard(way[38]) && !archive.is_open(way[38]), "from the beginning it closes");
        ExitCode::SUCCESS
    }
}
