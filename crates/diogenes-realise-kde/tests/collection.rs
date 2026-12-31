//! The collection adapter on the real Qt: `cargo test -p diogenes-realise-kde` in the
//! dev shell. No display is needed; it runs on Qt's `offscreen` platform unless
//! `QT_QPA_PLATFORM` says otherwise.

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
    use std::sync::Arc;

    use diogenes_kde_toolkit::{
        KdeApplication, KdeCellValue, KdeRowId, KdeSelectedRows, KdeSortOrder, KdeTreeViewColumnMethods, KdeTreeViewMethods, KdeUiThread, qt,
    };
    use diogenes_plan::kde::KdeCollectionExtent;
    use diogenes_realise_kde::collection::{KdeCellFormat, KdeCollectionAdapter};
    use diogenes_store::job::JobTimestamp;
    use diogenes_store::testing::{self, CountingWaker, SyntheticCollection, SyntheticStep};
    use diogenes_store::{CellKind, CellValue, EntryId, Intent, RowRanges, SelectionEdit, SnapshotRow, Splice, StoreDiagnostic};
    use diogenes_ui_model::{ColumnId, SortDirection};

    use crate::common::{DECLARATION, Stage, identity};

    type Test = fn(KdeUiThread);

    pub fn run() -> ExitCode {
        if std::env::var_os("QT_QPA_PLATFORM").is_none() {
            // SAFETY: the first statement of the process's only thread.
            unsafe { std::env::set_var("QT_QPA_PLATFORM", "offscreen") };
        }
        let application = KdeApplication::new(identity("collection-against-qt"), std::env::args_os().take(1)).expect("the application starts");
        let tests: &[(&str, Test)] = &[
            ("a flat list has the snapshot's rows after every change", a_flat_list_has_the_snapshots_rows_after_every_change),
            ("a tree has the snapshot's rows after every change", a_tree_has_the_snapshots_rows_after_every_change),
            ("a selection reaches the store as ranges, once", a_selection_reaches_the_store_as_ranges_once),
            ("a selection the store has set reaches the view", a_selection_the_store_has_set_reaches_the_view),
            ("a large selection goes through a sort, and is not an edit", a_large_selection_goes_through_a_sort),
            ("a header asks the store to sort, and sorts nothing", a_header_asks_the_store_to_sort),
            ("opening a row selects it and invokes the planned action", opening_a_row_selects_it_and_invokes_the_planned_action),
            ("a list that nobody has touched stays at its beginning", a_list_that_nobody_has_touched_stays_at_its_beginning),
            ("the current row and the place stay with their entries", the_current_row_and_the_place_stay_with_their_entries),
            ("the first column takes what is left until somebody drags it", the_first_column_takes_what_is_left),
            ("which folders are open is told, and comes back", open_folders_are_told_and_come_back),
            ("rows that come and go in every folder at once cost no more than a list made anew", many_splices_cost_no_more_than_a_list_made_anew),
            ("a column is asked for and put away", a_column_is_asked_for_and_put_away),
            ("an adapter made late replays nothing", an_adapter_made_late_replays_nothing),
            ("values read as Ark writes them", values_read_as_ark_writes_them),
        ];
        for (name, test) in tests {
            test(application.ui());
            println!("ok  {name}");
        }
        ExitCode::SUCCESS
    }

    fn stage(ui: KdeUiThread, entries: u32) -> Stage {
        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Flat);
        stage.show(SyntheticCollection::new(DECLARATION).entries(entries).snapshot());
        stage.settle();
        stage
    }

    fn row(position: u32) -> SnapshotRow {
        SnapshotRow::new(position)
    }

    fn splice(parent: Option<EntryId>, at: u32, removed: u32, inserted: u32) -> Splice {
        Splice { parent, at: row(at), removed, inserted }
    }

    fn at_the_root(stage: &Stage, position: u32) -> KdeRowId {
        KdeCollectionAdapter::row_of(stage.snapshot().child_at(None, row(position)))
    }

    /// `(first, last)` of what the store has selected at the root.
    fn selected_in_the_store(stage: &Stage) -> Vec<(u32, u32)> {
        stage.view(|view| {
            let selection = view.collection_selection(stage.document, DECLARATION.id).unwrap();
            selection.by_parent.get(&None).map_or(Vec::new(), |rows| rows.iter().map(|rows| (rows.start.get(), rows.end.get() - 1)).collect())
        })
    }

    fn a_flat_list_has_the_snapshots_rows_after_every_change(ui: KdeUiThread) {
        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Flat);
        stage.check_against_snapshot();
        stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 50)));
        stage.check_against_snapshot();
        stage.settle();

        // Selected, so that Qt follows rows through each change, in both halves of it.
        let view = stage.adapter.view();
        for position in [0, 3, 4, 20, 49] {
            view.select_row(ui, stage.adapter.model(), at_the_root(&stage, position), true).unwrap();
        }
        stage.turn();
        let steps = [
            SyntheticStep::Splice(splice(None, 50, 0, 200)),
            SyntheticStep::Splice(splice(None, 3, 10, 5)),
            SyntheticStep::Splice(splice(None, 0, 1, 0)),
            SyntheticStep::Reverse,
            SyntheticStep::ChangeCells { parent: None, at: row(7), rows: 100 },
            SyntheticStep::Splice(splice(None, 0, 0, 0)),
            SyntheticStep::Reverse,
            SyntheticStep::Splice(splice(None, 0, 244, 3000)),
            SyntheticStep::Splice(splice(None, 0, 3000, 0)),
        ];
        for step in steps {
            stage.step(&step);
            stage.check_against_snapshot();
            stage.settle();
            stage.check_against_snapshot();
        }
        stage.show(SyntheticCollection::new(DECLARATION).entries(10).snapshot());
        stage.check_against_snapshot();
    }

    fn a_tree_has_the_snapshots_rows_after_every_change(ui: KdeUiThread) {
        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Tree);
        stage.show(SyntheticCollection::new(DECLARATION).entries(200).folder_every(20).snapshot());
        stage.check_against_snapshot();

        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        let folders: Vec<EntryId> = (0..4).map(|folder| stage.snapshot().child_at(None, row(folder))).collect();
        for folder in &folders {
            view.set_expanded(ui, model, KdeCollectionAdapter::row_of(*folder), true).unwrap();
        }
        stage.settle();
        let inside = |folder: usize, at: u32| KdeCollectionAdapter::row_of(stage.snapshot().child_at(Some(folders[folder]), row(at)));
        for chosen in [inside(0, 2), inside(1, 0), inside(1, 18), inside(3, 5)] {
            view.select_row(ui, model, chosen, true).unwrap();
        }
        stage.turn();

        let everywhere = vec![
            splice(Some(folders[0]), 0, 1, 3),
            splice(Some(folders[1]), 5, 0, 7),
            splice(Some(folders[2]), 0, 19, 0),
            // Takes the last folders of the root away, with all that is in them.
            splice(None, 4, 6, 2),
        ];
        for step in [SyntheticStep::SpliceEach(everywhere), SyntheticStep::Reverse, SyntheticStep::ChangeCells { parent: Some(folders[1]), at: row(1), rows: 3 }] {
            stage.step(&step);
            stage.check_against_snapshot();
            stage.settle();
        }
    }

    fn a_selection_reaches_the_store_as_ranges_once(ui: KdeUiThread) {
        let stage = stage(ui, 1000);
        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        view.select_all(ui).unwrap();
        // At once, before any turn.
        assert_eq!(selected_in_the_store(&stage), [(0, 999)]);
        stage.turn();

        view.select_row(ui, model, at_the_root(&stage, 5), false).unwrap();
        view.select_row(ui, model, at_the_root(&stage, 6), true).unwrap();
        view.select_row(ui, model, at_the_root(&stage, 9), true).unwrap();
        assert_eq!(selected_in_the_store(&stage), [(5, 6), (9, 9)]);
        stage.turn();

        // What Qt says of the selection while rows change is not an edit of the user's.
        let revision = || stage.view(|view| view.collection_selection(stage.document, DECLARATION.id).unwrap().revision);
        let before = revision();
        for step in [SyntheticStep::Splice(splice(None, 0, 6, 1)), SyntheticStep::Reverse, SyntheticStep::Splice(splice(None, 0, 995, 4))] {
            stage.step(&step);
            assert_eq!(revision(), before, "after {step:?}");
            stage.check_against_snapshot();
        }
        assert!(selected_in_the_store(&stage).is_empty());
        // Of what it says otherwise only a slow `update` is to be expected, on a busy machine.
        let is_refusal = |said: &&StoreDiagnostic| !matches!(said, StoreDiagnostic::UpdateOverBudget { .. });
        let refused = stage.store.with(|store| store.diagnostics().filter(is_refusal).cloned().collect::<Vec<StoreDiagnostic>>());
        assert!(refused.is_empty(), "{refused:?}");
    }

    fn a_selection_the_store_has_set_reaches_the_view(ui: KdeUiThread) {
        let stage = stage(ui, 100);
        stage.adapter.view().select_row(ui, stage.adapter.model(), at_the_root(&stage, 1), false).unwrap();
        stage.turn();
        // Of another snapshot than the one there is: the store refuses it, and has the
        // view given the selection again (0003 D6.5).
        let stale = stage.snapshot().generation();
        stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 1)));
        let edit = SelectionEdit::ReplaceAll([(None, RowRanges::from_ranges([row(0)..row(50)]))].into());
        stage.store.dispatch(Intent::SelectionEdited { document: stage.document, collection: DECLARATION.id, generation: stale, edit });
        stage.turn();
        stage.check_against_snapshot();
        assert_eq!(stage.adapter.view().selected_rows(ui).unwrap(), [KdeSelectedRows { parent: KdeRowId::ROOT, top: 2, bottom: 2 }]);

        // An edit from elsewhere, as a script's would be, is not the view's own.
        let generation = stage.snapshot().generation();
        let edit = SelectionEdit::ReplaceAll([(None, RowRanges::from_ranges([row(10)..row(20), row(30)..row(31)]))].into());
        stage.store.dispatch(Intent::SelectionEdited { document: stage.document, collection: DECLARATION.id, generation, edit });
        stage.step(&SyntheticStep::Reverse);
        stage.check_against_snapshot();
        assert_eq!(selected_in_the_store(&stage), [(70, 70), (81, 90)]);
    }

    /// Taken off and put back, where Qt would carry a small one.
    fn a_large_selection_goes_through_a_sort(ui: KdeUiThread) {
        let stage = stage(ui, 5000);
        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        let rows = |top, bottom| KdeSelectedRows { parent: KdeRowId::ROOT, top, bottom };
        view.select_only_rows(ui, model, &[rows(0, 1999), rows(3000, 3000)]).unwrap();
        view.set_current_row(ui, model, at_the_root(&stage, 7)).unwrap();
        let current = view.current_row(ui).unwrap();
        stage.turn();

        let revision = || stage.view(|view| view.collection_selection(stage.document, DECLARATION.id).unwrap().revision);
        let before = revision();
        stage.step(&SyntheticStep::Reverse);
        assert_eq!(revision(), before);
        assert_eq!(selected_in_the_store(&stage), [(1999, 1999), (3000, 4999)]);
        let mut in_the_view = view.selected_rows(ui).unwrap();
        in_the_view.sort_by_key(|rows| rows.top);
        assert_eq!(in_the_view, [rows(1999, 1999), rows(3000, 4999)]);
        assert_eq!(view.current_row(ui).unwrap(), current);
        stage.check_against_snapshot();
    }

    fn a_header_asks_the_store_to_sort(ui: KdeUiThread) {
        let stage = stage(ui, 100);
        let view = stage.adapter.view();
        assert_eq!(view.sort_indicator(ui).unwrap(), Some((0, KdeSortOrder::Ascending)), "the declared order, from the start");
        assert_eq!(stage.sort_asked_for(), None);

        // What a click does (`QHeaderView::mouseReleaseEvent`): it moves the arrow.
        view.set_sort_indicator(ui, Some((1, KdeSortOrder::Descending))).unwrap();
        let asked = stage.sort_asked_for().expect("the store was asked");
        assert_eq!((asked.column, asked.direction), (testing::COLUMN_SIZE, SortDirection::Descending));
        stage.turn();
        stage.check_against_snapshot();
        assert_eq!(view.sort_indicator(ui).unwrap(), Some((1, KdeSortOrder::Descending)));

        // Column 4 cannot be sorted by: the arrow goes back.
        view.set_sort_indicator(ui, Some((4, KdeSortOrder::Ascending))).unwrap();
        assert_eq!(view.sort_indicator(ui).unwrap(), Some((1, KdeSortOrder::Descending)));
        assert_eq!(stage.sort_asked_for(), None);
    }

    fn opening_a_row_selects_it_and_invokes_the_planned_action(ui: KdeUiThread) {
        let stage = stage(ui, 100);
        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        let details_shown = || stage.store.read(testing::DETAILS_SHOWN, None);
        assert!(details_shown());

        view.activate_row(ui, model, at_the_root(&stage, 42)).unwrap();
        assert!(!details_shown(), "the plan's activation is the action that toggles it");
        assert_eq!(selected_in_the_store(&stage), [(42, 42)]);
        // One of several that are selected: all of them are meant.
        view.select_row(ui, model, at_the_root(&stage, 50), true).unwrap();
        view.activate_row(ui, model, at_the_root(&stage, 42)).unwrap();
        assert!(details_shown());
        assert_eq!(selected_in_the_store(&stage), [(42, 42), (50, 50)]);
    }

    fn the_current_row_and_the_place_stay_with_their_entries(ui: KdeUiThread) {
        let stage = stage(ui, 5000);
        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        let (current, top) = (at_the_root(&stage, 2005), at_the_root(&stage, 2000));
        view.set_current_row(ui, model, current).unwrap();
        view.scroll_row_to_top(ui, model, top).unwrap();
        stage.settle();

        // Put in above, and a covering splice that takes both out and brings them back
        // would lose them; a synthetic one brings new entries only, so above and below.
        for step in [splice(None, 0, 0, 300), splice(None, 10, 5, 0), splice(None, 4000, 1000, 10)] {
            stage.step(&SyntheticStep::Splice(step));
            assert_eq!(view.row_at_top(ui).unwrap(), Some(top), "after {step:?}");
            assert_eq!(view.current_row(ui).unwrap(), Some(current), "after {step:?}");
        }

        // A row that is half out of sight stays so.
        let half = 7;
        view.scroll_down_by(ui, half).unwrap();
        stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 20)));
        stage.settle();
        assert_eq!((view.row_at_top(ui).unwrap(), view.hidden_above(ui).unwrap()), (Some(top), half));

        stage.step(&SyntheticStep::Reverse);
        assert_eq!(view.current_row(ui).unwrap(), Some(current));
        stage.settle();
        let top = view.row_at_top(ui).unwrap().expect("there are rows");
        let position = |row: KdeRowId| stage.adapter.answers().place_of(row).unwrap().row;
        assert!(position(current) >= position(top) && position(current) < position(top) + 60, "the current row can be seen");

        // A list at its top stays there.
        view.scroll_row_to_top(ui, model, at_the_root(&stage, 0)).unwrap();
        view.set_current_row(ui, model, at_the_root(&stage, 0)).unwrap();
        stage.step(&SyntheticStep::Splice(splice(None, 1, 0, 40)));
        assert_eq!(view.row_at_top(ui).unwrap(), Some(at_the_root(&stage, 0)));
    }

    /// Who opens an archive and sorts it by size, the largest first, wants to see those.
    fn a_list_that_nobody_has_touched_stays_at_its_beginning(ui: KdeUiThread) {
        let stage = stage(ui, 5000);
        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        // As Qt has it, once the list has the keyboard.
        view.set_current_row(ui, model, at_the_root(&stage, 0)).unwrap();
        for _ in 0..2 {
            stage.step(&SyntheticStep::Reverse);
            stage.settle();
            let first = Some(at_the_root(&stage, 0));
            assert_eq!((view.row_at_top(ui).unwrap(), view.current_row(ui).unwrap()), (first, first));
        }

        // A selected row was chosen, also the first.
        let chosen = at_the_root(&stage, 0);
        view.select_row(ui, model, chosen, false).unwrap();
        stage.step(&SyntheticStep::Reverse);
        stage.settle();
        assert_eq!(view.current_row(ui).unwrap(), Some(chosen));
        assert_ne!(view.row_at_top(ui).unwrap(), Some(at_the_root(&stage, 0)));
    }

    fn the_first_column_takes_what_is_left(ui: KdeUiThread) {
        let stage = stage(ui, 5000);
        let view = stage.adapter.view();
        let widths = || -> Vec<i32> { (0..4).map(|column| view.column_width(ui, column).unwrap()).collect() };
        let room = || view.viewport_width(ui).unwrap();
        let others = widths()[1..].to_vec();
        let left = || room() - others.iter().sum::<i32>();
        assert_eq!(widths()[0], left());

        stage.resize(700, 500);
        assert!(room() < 700);
        assert_eq!((widths()[0], &widths()[1..]), (left(), &others[..]));

        view.set_column_width(ui, 0, 200).unwrap();
        let before = room();
        stage.resize(900, 500);
        assert!(room() > before, "there is more to share out");
        assert_eq!((widths()[0], &widths()[1..]), (200, &others[..]), "whoever has made it otherwise has it so");
    }

    /// Which folders are open is the person's doing, and a list that is made anew has them open again.
    fn open_folders_are_told_and_come_back(ui: KdeUiThread) {
        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Tree);
        let listed = SyntheticCollection::new(DECLARATION).entries(200).folder_every(20);
        stage.show(listed.snapshot());
        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        let (first, second) = (stage.snapshot().child_at(None, row(0)), stage.snapshot().child_at(None, row(1)));
        let is_open = |folder| view.is_expanded(ui, model, KdeCollectionAdapter::row_of(folder)).unwrap();
        let in_the_store = || stage.view(|view| view.expanded(stage.document, DECLARATION.id).collect::<Vec<_>>());
        view.set_expanded(ui, model, KdeCollectionAdapter::row_of(first), true).unwrap();
        view.set_expanded(ui, model, KdeCollectionAdapter::row_of(second), true).unwrap();
        view.set_expanded(ui, model, KdeCollectionAdapter::row_of(first), false).unwrap();
        assert_eq!(in_the_store(), [second]);

        // Qt closes all of them.
        stage.show(listed.snapshot());
        assert!(!is_open(first) && is_open(second));
        stage.step(&SyntheticStep::Reverse);
        assert!(!is_open(first) && is_open(second));
        assert_eq!(in_the_store(), [second], "what the adapter opens and closes is nobody's gesture");
    }

    /// What closing a search in a large archive is: every row was opened for it, and each folder gets back what was not found. Carried through one splice
    /// after another, 100 folders with 40,000 rows held the window up for five seconds. What is counted is what that time was spent on.
    fn many_splices_cost_no_more_than_a_list_made_anew(ui: KdeUiThread) {
        const FOLDERS: u32 = 60;
        const EACH: u32 = 50;
        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Tree);
        stage.show(SyntheticCollection::new(DECLARATION).entries(FOLDERS * EACH).folder_every(EACH).snapshot());
        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        let folders: Vec<EntryId> = (0..FOLDERS).map(|folder| stage.snapshot().child_at(None, row(folder))).collect();
        let opened = KdeCollectionAdapter::row_of(folders[30]);
        view.set_expanded(ui, model, opened, true).unwrap();
        view.expand_all(ui).unwrap();
        stage.settle();
        assert_eq!(model.indexes_held_by_views(), (FOLDERS * EACH) as usize, "Qt holds on to every row that expandAll has been at, files too");
        let inside = |at: u32| KdeCollectionAdapter::row_of(stage.snapshot().child_at(Some(folders[30]), row(at)));
        let (chosen, top) = (inside(7), inside(3));
        view.select_row(ui, model, chosen, false).unwrap();
        view.set_current_row(ui, model, chosen).unwrap();
        view.scroll_row_to_top(ui, model, top).unwrap();
        stage.turn();
        stage.settle();

        let before = model.indexes_carried();
        stage.step(&SyntheticStep::SpliceEach(folders.iter().map(|folder| splice(Some(*folder), 20, 0, 30)).collect()));
        stage.settle();
        let carried = model.indexes_carried() - before;
        assert!(carried <= 50_000, "Qt and the toolkit went through {carried} indexes for one change of the list");
        stage.check_against_snapshot();
        // What somebody was looking at is where it was, and what they had open is open.
        assert!(view.is_expanded(ui, model, opened).unwrap());
        assert_eq!((view.current_row(ui).unwrap(), view.row_at_top(ui).unwrap()), (Some(chosen), Some(top)));
        assert_eq!(view.selected_rows(ui).unwrap(), [KdeSelectedRows { parent: opened, top: 7, bottom: 7 }]);

        // In a few folders, as a listing brings them, Qt is told of each: nobody's selection has to be put back.
        let before = model.indexes_carried();
        stage.step(&SyntheticStep::SpliceEach(folders[..2].iter().map(|folder| splice(Some(*folder), 0, 0, 1)).collect()));
        assert!(model.indexes_carried() > before);
        stage.check_against_snapshot();
    }

    /// A column that is put away is not there for a screen reader either, and nothing else is lost by it.
    fn a_column_is_asked_for_and_put_away(ui: KdeUiThread) {
        let stage = Stage::new(ui, Arc::new(CountingWaker::default()), KdeCollectionExtent::Tree);
        stage.show(SyntheticCollection::new(DECLARATION).entries(60).folder_every(20).snapshot());
        let (view, model) = (stage.adapter.view(), stage.adapter.model());
        let folder = stage.snapshot().child_at(None, row(1));
        view.set_expanded(ui, model, KdeCollectionAdapter::row_of(folder), true).unwrap();
        let inside = KdeCollectionAdapter::row_of(stage.snapshot().child_at(Some(folder), row(3)));
        view.select_row(ui, model, inside, false).unwrap();
        view.set_current_row(ui, model, inside).unwrap();
        stage.turn();

        let size = view.column_width(ui, 1).unwrap();
        let headings = || (0..stage.adapter.answers().column_count()).map(|column| stage.adapter.answers().heading(column, qt::QT_ITEMDATAROLE_DISPLAYROLE)).collect::<Vec<_>>();
        let text = |words: &str| KdeCellValue::Text(words.to_owned());
        assert_eq!(headings(), [text("Name"), text("Size"), text("Modified"), text("Ratio")], "the plan has one more, which is not there at first");
        let kind = ColumnId("kind");
        assert_eq!(stage.adapter.columns_on_offer(), [(testing::COLUMN_SIZE, true), (testing::COLUMN_MODIFIED, true), (testing::COLUMN_RATIO, true), (kind, false)]);

        for (column, there, expected) in [(kind, true, 5), (testing::COLUMN_SIZE, false, 4), (kind, false, 3), (testing::COLUMN_SIZE, true, 4)] {
            stage.adapter.put_column(ui, column, there).unwrap();
            stage.settle();
            assert_eq!(headings().len(), expected, "{column:?}");
            stage.check_against_snapshot();
            assert_eq!(view.selected_rows(ui).unwrap(), [KdeSelectedRows { parent: KdeCollectionAdapter::row_of(folder), top: 3, bottom: 3 }], "{column:?}");
            assert_eq!(view.current_row(ui).unwrap(), Some(inside), "{column:?}");
            assert!(view.is_expanded(ui, model, KdeCollectionAdapter::row_of(folder)).unwrap());
            assert_eq!(view.sort_indicator(ui).unwrap(), Some((0, KdeSortOrder::Ascending)));
        }
        assert_eq!(headings(), [text("Name"), text("Size"), text("Modified"), text("Ratio")]);
        assert_eq!(view.column_width(ui, 1).unwrap(), size, "it has its width again");
        assert_eq!(view.column_width(ui, 0).unwrap(), view.viewport_width(ui).unwrap() - (1..4).map(|column| view.column_width(ui, column).unwrap()).sum::<i32>(), "and the first what is left");

        // Sorted by one that then goes: the order stays, and nothing says by what.
        view.set_sort_indicator(ui, Some((1, KdeSortOrder::Descending))).unwrap();
        stage.turn();
        stage.adapter.put_column(ui, testing::COLUMN_SIZE, false).unwrap();
        assert_eq!(view.sort_indicator(ui).unwrap(), None);
        stage.adapter.put_column(ui, testing::COLUMN_SIZE, true).unwrap();
        assert_eq!(view.sort_indicator(ui).unwrap(), Some((1, KdeSortOrder::Descending)));
        assert!(stage.sort_asked_for().is_none_or(|sort| sort.column == testing::COLUMN_SIZE), "and nobody asked for another");
    }

    fn an_adapter_made_late_replays_nothing(ui: KdeUiThread) {
        let stage = stage(ui, 100);
        stage.post(&SyntheticStep::Splice(splice(None, 0, 0, 5)));
        // Nothing is shown of it until the turn, which goes to a sink that ignores it.
        stage.store.run_turn(&mut testing::RecordingSink::default());
        stage.step(&SyntheticStep::Splice(splice(None, 0, 0, 5)));
        // The adapter has missed a step: it shows the whole anew, and says so.
        stage.check_against_snapshot();
    }

    fn values_read_as_ark_writes_them(ui: KdeUiThread) {
        let format = KdeCellFormat::new(ui);
        let texts = [
            (CellValue::Text("a & b"), "a & b"),
            (CellValue::ByteCount(0), "0 B"),
            (CellValue::ByteCount(4096), "4.0 KiB"),
            (CellValue::Ratio { part: 2, whole: 3 }, "67%"),
            (CellValue::Ratio { part: 0, whole: 3 }, "0%"),
            (CellValue::Ratio { part: 3, whole: 3 }, "100%"),
            (CellValue::Ratio { part: 13, whole: 2880 }, "0.5%"),
            (CellValue::Ratio { part: 4, whole: 10_000 }, "<0.1%"),
            (CellValue::Ratio { part: 9996, whole: 10_000 }, ">99.9%"),
            (CellValue::Ratio { part: 1_000_012, whole: 1_000_000 }, ">100%"),
            (CellValue::Ratio { part: 1004, whole: 1000 }, "100.4%"),
            (CellValue::Ratio { part: 5, whole: 0 }, ""),
            (CellValue::Kind(CellKind::Special), ""),
            (CellValue::Flag(false), ""),
            (CellValue::Absent, ""),
            (CellValue::Timestamp(JobTimestamp { seconds: i64::MAX, nanos: 0 }), "@9223372036854775807"),
        ];
        for (value, expected) in texts {
            assert_eq!(format.text(value), expected, "{value:?}");
        }
        assert!(!format.text(CellValue::Kind(CellKind::Directory)).is_empty());
        assert!(!format.text(CellValue::Kind(CellKind::File { name: "a.zip" })).is_empty());
        println!("    a time: {}", format.text(CellValue::Timestamp(JobTimestamp { seconds: 1_798_202_096, nanos: 0 })));
    }
}
