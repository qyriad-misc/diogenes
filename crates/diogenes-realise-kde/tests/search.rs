//! What a window makes of a tree that somebody searches in, and of one with nothing in it, on the real Qt and with the store's own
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

    use diogenes_kde_toolkit::{KdeCellValue, KdeTreeViewColumnMethods, KdeTreeViewMethods, qt};
    use diogenes_realise_kde::collection::KdeCellFormat;
    use diogenes_store::CellValue;
    use diogenes_store::testing::{job_has_compared, job_has_listed};

    use crate::archive::{Archive, plan_with_a_search, start};
    use crate::app::{choose, open_from_outside, settle};

    const MOST_ROWS_OPENED: u32 = 10;
    /// Where the plan has the column of the size.
    const SIZE: usize = 1;
    const PATHS: &[&str] = &["readme.txt", "docs/", "docs/a.txt", "docs/letters/reply.txt", "docs/letters/draft.txt", "src/main.rs"];

    type Case = fn(Archive) -> ExitCode;

    const CASES: &[(&str, Case)] = &[
        ("a search opens the folders with what it finds, whatever the case, and closes them again", a_search_opens_folders_and_closes_them),
        ("what was found and is selected stays in sight", what_was_found_and_is_selected_stays_in_sight),
        ("rows that come later are searched too", rows_that_come_later_are_searched_too),
        ("more rows than the plan says are not opened", too_many_rows_are_not_opened),
        ("a folder that is alone is open, once everything is there", a_folder_that_is_alone_is_open),
        ("a view with nothing in it says why, once it is known", a_view_with_nothing_in_it_says_why),
        ("a row in doubt says so by an emblem and in words", a_row_in_doubt_says_so),
        ("what is hidden in a name is in the tool tip, and a screen reader is told", what_is_hidden_in_a_name_is_told),
        ("a folder on the way says how many of its files are not shown, and is the whole folder", a_folder_on_the_way_says_how_much_is_shown),
        ("a folder with one file, of which none is shown, says so", of_one_file_none_is_shown),
    ];

    pub fn run() -> ExitCode {
        crate::app::run(CASES, |case| case(start(plan_with_a_search(MOST_ROWS_OPENED))))
    }

    const AT_FIRST: [&str; 3] = ["docs>", "readme.txt", "src>"];

    fn a_search_opens_folders_and_closes_them(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        assert!(archive.window().search.is_none(), "it is there once it is asked for");
        let list = archive.list_shown();
        list.view().set_expanded(archive.ui, list.model(), archive.row_called("src"), true).unwrap();

        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        archive.type_in("LETTER");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  draft.txt", "  reply.txt"]);
        archive.type_in("LETTERS/R");
        archive.until("what is found then", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        // One that somebody closes is closed, until something else is found.
        list.view().set_expanded(archive.ui, list.model(), archive.row_called("letters"), false).unwrap();
        settle(archive.ui);
        assert_eq!(archive.rows(), ["docs", " letters>"]);
        archive.type_in("reply");
        archive.until("the folder that was closed", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);

        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == ["docs>", "readme.txt", "src", " main.rs"]);

        // Every path has one, so the rows are the same, and only the folders open and close.
        archive.type_in(".");
        archive.until("all of it", |archive| archive.rows().len() == 8);
        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == ["docs>", "readme.txt", "src", " main.rs"]);
        ExitCode::SUCCESS
    }

    fn what_was_found_and_is_selected_stays_in_sight(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        archive.type_in("reply");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        let list = archive.list_shown();
        let found = archive.row_called("reply.txt");
        list.view().set_current_row(archive.ui, list.model(), found).unwrap();
        list.view().select_row(archive.ui, list.model(), found, false).unwrap();
        settle(archive.ui);

        archive.type_in("");
        let around_it = ["docs", " a.txt", " letters", "  draft.txt", "  reply.txt", "readme.txt", "src>"];
        archive.until("everything", |archive| archive.rows() == around_it);
        assert_eq!(list.view().current_row(archive.ui).unwrap(), Some(found));
        // And goes on doing so when more comes.
        archive.list(10, &["zebra.txt"]);
        archive.until("one more", |archive| archive.rows().last().is_some_and(|last| last == "zebra.txt"));
        assert_eq!(archive.rows()[..6], around_it[..6]);

        // Without having chosen anything, the keyboard is on what can be seen.
        archive.type_in("reply");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        list.view().select_only_rows(archive.ui, list.model(), &[]).unwrap();
        settle(archive.ui);
        for folder in ["docs", "letters"] {
            list.view().set_expanded(archive.ui, list.model(), archive.row_called(folder), false).unwrap();
        }
        settle(archive.ui);
        archive.type_in("reply.");
        archive.until("the same", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == ["docs>", "readme.txt", "src>", "zebra.txt"]);
        assert_eq!(list.view().current_row(archive.ui).unwrap(), Some(archive.row_called("docs")));
        ExitCode::SUCCESS
    }

    fn rows_that_come_later_are_searched_too(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        archive.type_in("draft");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  draft.txt"]);
        archive.list(10, &["old/draft.txt", "old/other.txt", "docs/letters/draft 2.txt"]);
        archive.until("more", |archive| archive.rows() == ["docs", " letters", "  draft 2.txt", "  draft.txt", "old", " draft.txt"]);
        ExitCode::SUCCESS
    }

    /// To open the folders of a million rows holds everything up for more than a second.
    fn too_many_rows_are_not_opened(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        archive.type_in("r");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  draft.txt", "  reply.txt", "readme.txt", "src", " main.rs"]);
        let others: Vec<String> = (0..4).map(|nth| format!("docs/letters/r{nth}.txt")).collect();
        archive.list(10, &others.iter().map(String::as_str).collect::<Vec<_>>());
        archive.until("more than are opened", |archive| archive.rows() == AT_FIRST);
        archive.type_in("r1");
        archive.until("few again", |archive| archive.rows() == ["docs", " letters", "  r1.txt"]);
        ExitCode::SUCCESS
    }

    fn a_folder_that_is_alone_is_open(archive: Archive) -> ExitCode {
        archive.list(0, &["project/readme.txt", "project/src/main.rs"]);
        archive.until("rows", |archive| archive.rows() == ["project>"]);
        settle(archive.ui);
        assert_eq!(archive.rows(), ["project>"], "more may come");
        archive.send(job_has_listed(archive.listing, 2));
        archive.until("the folder", |archive| archive.rows() == ["project", " readme.txt", " src>"]);

        let list = archive.list_shown();
        list.view().set_expanded(archive.ui, list.model(), archive.row_called("project"), false).unwrap();
        settle(archive.ui);
        assert_eq!(archive.rows(), ["project>"], "whoever closes it has it closed");
        ExitCode::SUCCESS
    }

    fn a_view_with_nothing_in_it_says_why(archive: Archive) -> ExitCode {
        let says = |archive: &Archive| archive.list_shown().says_that_it_is_empty(archive.ui);
        settle(archive.ui);
        assert_eq!(says(&archive), None, "nothing is known yet");
        archive.send(job_has_listed(archive.listing, 0));
        archive.until("that there is nothing", |archive| says(archive).as_deref() == Some("Nothing is in it"));

        // Then there is something after all: a second window has it, and nobody says that it is empty.
        open_from_outside(archive.ui, &archive.store, &["/other.zip"]);
        ExitCode::SUCCESS
    }

    fn a_row_in_doubt_says_so(archive: Archive) -> ExitCode {
        archive.list(0, PATHS);
        archive.send(job_has_listed(archive.listing, PATHS.len() as u64));
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        choose(archive.ui, &archive.window().widget, "edit_find");
        settle(archive.ui);
        let list = archive.list_shown();
        archive.type_in("nowhere");
        archive.until("that nothing is found", |archive| archive.rows().is_empty() && list.says_that_it_is_empty(archive.ui).as_deref() == Some("Nothing found"));
        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == AT_FIRST);
        assert_eq!(list.says_that_it_is_empty(archive.ui), None);

        let emblem = |archive: &Archive, name: &str| match list.answers().cell(archive.row_called(name), 0, qt::QT_ITEMDATAROLE_DECORATIONROLE) {
            KdeCellValue::ThemeIconUnder { emblem, .. } => Some(emblem),
            _ => None,
        };
        assert_eq!(emblem(&archive, "readme.txt"), None);
        archive.send(job_has_compared(archive.listing, PATHS.len() as u64, [0]));
        archive.until("the doubt", |archive| emblem(archive, "readme.txt").as_deref() == Some("emblem-warning"));
        for role in [qt::QT_ITEMDATAROLE_TOOLTIPROLE, qt::QT_ITEMDATAROLE_ACCESSIBLEDESCRIPTIONROLE] {
            let said = |name| list.answers().cell(archive.row_called(name), 0, role);
            assert_eq!((said("readme.txt"), said("src")), (KdeCellValue::Text("It is in doubt".to_owned()), KdeCellValue::Unset));
        }
        ExitCode::SUCCESS
    }

    /// 0071 section 4. The list itself shows the name as it is.
    fn what_is_hidden_in_a_name_is_told(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        let paths = ["readme.txt", "   ", "report.pdf ", "over\u{202e}txt.exe", "\u{feff}first", "docs /a.txt", "docs /b.txt", "<b>bold\u{200b}", &"a\u{200f}".repeat(3000)];
        archive.list(0, &paths);
        archive.send(job_has_listed(archive.listing, paths.len() as u64));
        archive.until("the listing", |archive| archive.rows().len() == 8);
        let list = archive.list_shown();
        let says = |name: &str, column: usize, role| match list.answers().cell(archive.row_called(name), column, role) {
            KdeCellValue::Text(text) => Some(text),
            _ => None,
        };
        let [tip, called, described] = [qt::QT_ITEMDATAROLE_TOOLTIPROLE, qt::QT_ITEMDATAROLE_ACCESSIBLETEXTROLE, qt::QT_ITEMDATAROLE_ACCESSIBLEDESCRIPTIONROLE];
        let all = |name: &str| [tip, called, described].map(|role| says(name, 0, role));
        let some = |text: &str| Some(text.to_owned());
        assert_eq!(all("readme.txt"), [None, None, None]);
        assert_eq!(all("   "), [some("␣␣␣"), some("3 spaces"), None], "what it is called is not said again");
        assert_eq!(all("report.pdf "), [some("report.pdf␣"), None, some("Spelled out: report.pdf, 1 space")]);
        assert_eq!(all("over\u{202e}txt.exe"), [some("over⟨U+202E⟩txt.exe"), None, some("Spelled out: over, character U+202E, txt.exe")]);
        assert_eq!(all("\u{feff}first"), [some("⟨U+FEFF⟩first"), None, some("Spelled out: character U+FEFF, first")]);
        assert_eq!(says(paths[8], 0, tip).map(|tip| tip.chars().count()), Some(2048), "one that is longer covers the screen");
        assert_eq!(says("report.pdf ", 0, qt::QT_ITEMDATAROLE_DISPLAYROLE).as_deref(), Some("report.pdf "));
        for column in 1..list.answers().column_count() {
            assert_eq!([tip, called, described].map(|role| says("   ", column, role)), [None, None, None], "only the column that says which row it is");
        }

        // The doubt first, then what is hidden, and how much is shown last.
        archive.send(job_has_compared(archive.listing, paths.len() as u64, [1, 2, 5]));
        archive.until("the doubt", |_| says("   ", 0, tip).is_some_and(|says| says.contains("doubt")));
        assert_eq!(all("   "), [some("It is in doubt\n␣␣␣"), some("3 spaces"), some("It is in doubt")]);
        assert_eq!(all("report.pdf "), [some("It is in doubt\nreport.pdf␣"), None, some("It is in doubt Spelled out: report.pdf, 1 space")]);
        choose(ui, &archive.window().widget, "edit_find");
        settle(ui);
        archive.type_in("a.txt");
        archive.until("what is found", |archive| archive.rows() == ["docs ", " a.txt"]);
        assert_eq!(all("docs "), [some("docs␣\n1 of 2 files"), None, some("Spelled out: docs, 1 space. 1 of 2 files")]);
        assert_eq!(says("docs ", SIZE, tip).as_deref(), Some("1 of 2 files"));
        ExitCode::SUCCESS
    }

    /// A search that finds a folder with nothing in it, beside one file (0074). Then there is one file, and none is shown.
    fn of_one_file_none_is_shown(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        archive.list(0, &["box/empty/", "box/paper.txt", "other.txt"]);
        archive.send(job_has_listed(archive.listing, 3));
        archive.until("the listing", |archive| archive.rows().len() == 2);
        choose(ui, &archive.window().widget, "edit_find");
        settle(ui);
        archive.type_in("empty");
        archive.until("what is found", |archive| archive.rows() == ["box", " empty"]);
        let list = archive.list_shown();
        let says = |column, role| list.answers().cell(archive.row_called("box"), column, role);
        // Once it is closed there is no row below it to compare with, and it says the same.
        for is_open in [true, false] {
            list.view().set_expanded(ui, list.model(), archive.row_called("box"), is_open).unwrap();
            settle(ui);
            assert_eq!(list.view().is_expanded(ui, list.model(), archive.row_called("box")), Ok(is_open));
            assert_eq!(says(SIZE, qt::QT_ITEMDATAROLE_DISPLAYROLE), KdeCellValue::Text("+1".to_owned()));
            for (column, role) in [(0, qt::QT_ITEMDATAROLE_TOOLTIPROLE), (SIZE, qt::QT_ITEMDATAROLE_TOOLTIPROLE), (0, qt::QT_ITEMDATAROLE_ACCESSIBLEDESCRIPTIONROLE), (SIZE, qt::QT_ITEMDATAROLE_ACCESSIBLETEXTROLE)] {
                assert_eq!(says(column, role), KdeCellValue::Text("0 of 1 file".to_owned()), "{column} {role}");
            }
        }
        ExitCode::SUCCESS
    }

    fn a_folder_on_the_way_says_how_much_is_shown(archive: Archive) -> ExitCode {
        let ui = archive.ui;
        let hidden: Vec<String> = (0..1_200).map(|nth| format!("src/generated/{nth:04}.rs")).collect();
        archive.list(0, PATHS);
        archive.list(10, &hidden.iter().map(String::as_str).collect::<Vec<_>>());
        archive.until("the listing", |archive| archive.rows() == AT_FIRST);
        settle(ui);
        choose(ui, &archive.window().widget, "edit_find");
        settle(ui);
        let list = archive.list_shown();
        let says = |name: &str, column: usize, role| match list.answers().cell(archive.row_called(name), column, role) {
            KdeCellValue::Text(text) => Some(text),
            _ => None,
        };
        let cell = |name: &str| says(name, SIZE, qt::QT_ITEMDATAROLE_DISPLAYROLE).unwrap();
        let called = |name: &str| (0..list.answers().column_count()).map(|column| says(name, column, qt::QT_ITEMDATAROLE_ACCESSIBLETEXTROLE)).collect::<Vec<_>>();
        let of_the_whole_row = |name: &str| (0..list.answers().column_count()).map(|column| says(name, column, qt::QT_ITEMDATAROLE_TOOLTIPROLE)).collect::<Vec<_>>();
        let to_a_reader = |name: &str| (0..list.answers().column_count()).map(|column| says(name, column, qt::QT_ITEMDATAROLE_ACCESSIBLEDESCRIPTIONROLE)).collect::<Vec<_>>();
        let width = || list.view().column_width(ui, SIZE).unwrap();
        let width_before = width();
        assert_eq!((cell("docs"), &of_the_whole_row("docs")[..2], &to_a_reader("docs")[..2]), (String::new(), &[None, None][..], &[None, None][..]));

        archive.type_in("reply");
        archive.until("what is found", |archive| archive.rows() == ["docs", " letters", "  reply.txt"]);
        assert_eq!((cell("docs"), cell("letters")), ("+2".to_owned(), "+1".to_owned()), "what comes along with each and is not to be seen");
        assert!(!cell("reply.txt").contains('+'), "its own size: {}", cell("reply.txt"));
        // Of the cell itself a screen reader is told the whole of it, and of no other cell.
        assert_eq!((called("docs")[SIZE].as_deref(), called("docs").iter().flatten().count()), (Some("1 of 3 files"), 1));
        assert!(called("reply.txt").iter().all(Option::is_none), "what it shows");
        assert!(of_the_whole_row("docs").iter().all(|says| says.as_deref() == Some("1 of 3 files")), "{:?}", of_the_whole_row("docs"));
        assert_eq!(to_a_reader("docs").iter().flatten().collect::<Vec<_>>(), ["1 of 3 files"], "once, and with the name");
        assert_eq!(to_a_reader("docs")[0].as_deref(), Some("1 of 3 files"));
        assert!(of_the_whole_row("reply.txt").into_iter().chain(to_a_reader("reply.txt")).all(|says| says.is_none()));

        // Beside a doubt: what is wrong with the thing first, and then how much of it is shown.
        archive.send(job_has_listed(archive.listing, 6 + 1_200));
        archive.send(job_has_compared(archive.listing, 6 + 1_200, [1]));
        archive.until("the doubt", |_| of_the_whole_row("docs")[0].as_deref() == Some("It is in doubt\n1 of 3 files"));
        assert_eq!(to_a_reader("docs")[0].as_deref(), Some("It is in doubt 1 of 3 files"));
        assert_eq!(of_the_whole_row("docs")[SIZE].as_deref(), Some("1 of 3 files"));

        // What is selected is the whole folder, as the plan has it.
        list.view().select_row(ui, list.model(), archive.row_called("docs"), false).unwrap();
        settle(ui);
        assert_eq!(archive.taken(), [1, 2, 3, 4]);

        // Numbers as the person writes them, and a column that is no wider for it.
        archive.type_in("main");
        archive.until("one of many", |archive| archive.rows() == ["src", " main.rs"]);
        settle(ui);
        let written = |count| KdeCellFormat::new(ui).text(CellValue::Count(count));
        assert_eq!(cell("src"), format!("+{}", written(1_200)));
        assert_eq!(called("src")[SIZE], Some(format!("1 of {} files", written(1_201))));
        assert_eq!(width(), width_before);
        archive.type_in("");
        archive.until("everything", |archive| archive.rows() == AT_FIRST);
        assert_eq!(cell("src"), "");
        ExitCode::SUCCESS
    }
}
