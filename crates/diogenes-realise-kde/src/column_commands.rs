//! Sorting the list and choosing its columns by commands, and what a new list takes over of the columns of the last (0056).

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use diogenes_kde_toolkit::{KdeActionMethods, KdeApplication, KdeQtObjectGone, KdeQtParented, KdeUiThread, KdeXmlGuiWindowMethods, qt};
use diogenes_plan::kde::{KdeActionEffect, KdeTreeViewPlan};
use diogenes_plan::{ColumnThere, KeptColumn, KeptColumns, PlannedColumnMemory};
use diogenes_store::{DocumentId, Intent, SortSpec, StoreView};
use diogenes_ui_model::{ColumnId, SortDirection};

use crate::collection::KdeCollectionAdapter;
use crate::shell::KdeShell;
use crate::window::KdeSceneWindow;
use crate::wording::{KdeWording, report};

/// The catalog's actions about the columns of the list, with what each does.
///
/// They are the window's and tell of its current page's list, and of none without a document.
#[derive(Debug, Default)]
pub(crate) struct KdeColumnActions {
    actions: Vec<(KdeActionEffect, KdeQtParented<qt::QAction>)>,
    /// What they tell of now. The outer `None`: nothing yet.
    told: RefCell<Option<Option<KdeColumnsNow>>>,
}

/// What there is to tell of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
struct KdeColumnsNow {
    sort: Option<SortSpec>,
    there: Vec<ColumnId>,
}

impl KdeColumnActions {
    /// Whether an action that does this is one of them.
    pub(crate) const fn are_for(effect: KdeActionEffect) -> bool {
        matches!(effect, KdeActionEffect::SortBy(..) | KdeActionEffect::SortDirection(..) | KdeActionEffect::ShowColumn(..) | KdeActionEffect::ResetColumns(..))
    }

    pub(crate) fn of(actions: Vec<(KdeActionEffect, KdeQtParented<qt::QAction>)>) -> Self {
        Self { actions, told: RefCell::default() }
    }

    /// `shown` is the list of the current page, and what the plan says of it.
    pub(crate) fn show(&self, ui: KdeUiThread, wording: KdeWording, view: StoreView<'_>, shown: Option<(&KdeCollectionAdapter, &KdeTreeViewPlan)>) -> Result<(), KdeQtObjectGone> {
        let now = shown.map(|(list, plan)| KdeColumnsNow {
            sort: view.sort_requested(list.document(), plan.collection).copied(),
            there: list.columns_on_offer().into_iter().filter_map(|(column, is_there)| is_there.then_some(column)).collect(),
        });
        if self.told.borrow().as_ref() == Some(&now) {
            return Ok(());
        }
        let sort = now.as_ref().and_then(|now| now.sort);
        // Dolphin's: what comes first, in words for what is sorted by.
        let sort_words = shown.zip(sort).and_then(|((_, plan), sort)| plan.columns.iter().find(|planned| planned.column == sort.column)?.sort_words.as_ref());
        for (effect, action) in &self.actions {
            let can_be_used = match *effect {
                KdeActionEffect::SortBy(_, column) => shown.is_some_and(|(list, plan)| plan.sort_offer.offers(column, &list.columns_as_they_stand(), sort.map(|sort| sort.column))),
                _ => now.is_some(),
            };
            action.set_enabled(ui, can_be_used)?;
            match *effect {
                KdeActionEffect::SortBy(_, column) => action.set_checked(ui, sort.is_some_and(|sort| sort.column == column))?,
                KdeActionEffect::SortDirection(_, direction) => {
                    action.set_checked(ui, sort.is_some_and(|sort| sort.direction == direction))?;
                    if let Some(words) = sort_words {
                        let words = match direction {
                            SortDirection::Ascending => &words.ascending,
                            SortDirection::Descending => &words.descending,
                        };
                        action.set_text(ui, &wording.with_mnemonic(words))?;
                    }
                }
                KdeActionEffect::ShowColumn(_, column) => action.set_checked(ui, now.as_ref().is_some_and(|now| now.there.contains(&column)))?,
                _ => {}
            }
        }
        *self.told.borrow_mut() = Some(now);
        Ok(())
    }

    /// Qt has checked one that was chosen, or taken its mark away, before anybody was asked. So they are told of anew.
    fn tell_again(&self) {
        *self.told.borrow_mut() = None;
    }
}

/// How long nothing has to change before it is written: a drag says something for each pixel.
const UNTIL_WRITTEN: Duration = Duration::from_millis(500);

/// The group of KDE's file for the app in which the columns of its lists are, beside `[Panels]`.
const COLUMNS: &str = "Columns";

/// What the last change of columns has left, for the next list and for the next start.
///
/// The app is one process, so what is not written yet is only here.
#[derive(Debug, Default)]
pub(crate) struct KdeColumnMemory {
    unwritten: RefCell<Option<KdeUnwrittenColumns>>,
    last_changed: Cell<Option<Instant>>,
    /// The event loop is to look whether it can be written.
    is_to_look: Cell<bool>,
}

#[derive(Debug, Clone)]
struct KdeUnwrittenColumns {
    memory: &'static PlannedColumnMemory,
    columns: KeptColumns,
}

/// As KConfig writes a list of strings, commas between them. A wire id has neither a comma in it nor a backslash, which it would mark.
fn as_an_entry(columns: &KeptColumns) -> String {
    columns.written().join(",")
}

impl KdeColumnMemory {
    fn changed(&self, memory: &'static PlannedColumnMemory, there: Vec<ColumnThere>) {
        let columns = KeptColumns { columns: there.into_iter().map(KeptColumn::from).collect() };
        *self.unwritten.borrow_mut() = Some(KdeUnwrittenColumns { memory, columns });
        self.last_changed.set(Some(Instant::now()));
    }

    fn is_unwritten(&self) -> bool {
        self.unwritten.borrow().is_some()
    }

    /// Writes what is not written, through any window: all have one file.
    pub(crate) fn write(&self, ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>) {
        let Some(KdeUnwrittenColumns { memory, columns }) = self.unwritten.take() else { return };
        if window.set_note(ui, COLUMNS, &memory.remembered_as, &as_an_entry(&columns)) != Ok(true) {
            report(format_args!("the columns of a list could not be saved as `{}` in [{COLUMNS}]; the next window begins with those of before", memory.remembered_as));
        }
    }

    /// What a new list begins with. Nothing: as planned.
    fn kept(&self, ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>, memory: &PlannedColumnMemory) -> Result<KeptColumns, KdeQtObjectGone> {
        if let Some(unwritten) = self.unwritten.borrow().as_ref().filter(|unwritten| unwritten.memory.remembered_as == memory.remembered_as) {
            return Ok(unwritten.columns.clone());
        }
        let Some(entry) = window.note(ui, COLUMNS, &memory.remembered_as)? else { return Ok(KeptColumns::default()) };
        let (kept, problems) = KeptColumns::read(&entry.split(',').map(str::to_owned).collect::<Vec<_>>());
        problems.iter().for_each(|problem| complain_of(memory, problem));
        Ok(kept)
    }

    /// Takes it all away, so that the next list is as planned, also by a later version's plan.
    fn forget(&self, ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>, memory: &PlannedColumnMemory) {
        self.unwritten.take();
        if window.forget_note(ui, COLUMNS, &memory.remembered_as) != Ok(true) {
            report(format_args!("what is saved as `{}` in [{COLUMNS}] could not be taken away; the next window has the columns of before", memory.remembered_as));
        }
    }
}

fn complain_of(memory: &PlannedColumnMemory, problem: &dyn std::fmt::Display) {
    report(format_args!("of the columns saved as `{}` in [{COLUMNS}]: {problem}", memory.remembered_as));
}

impl KdeShell {
    /// Has a new list begin as the last change left one, and hears of every change from now on.
    pub(crate) fn begin_with_kept_columns(
        &self,
        ui: KdeUiThread,
        window: &KdeQtParented<qt::KXmlGuiWindow>,
        list: &KdeCollectionAdapter,
        plan: &'static KdeTreeViewPlan,
    ) -> Result<(), KdeQtObjectGone> {
        if let Some(memory) = &plan.column_memory {
            let kept = self.columns.kept(ui, window, memory)?;
            if kept != KeptColumns::default() {
                list.begin_with_columns(ui, &kept, |problem| complain_of(memory, problem))?;
            }
        }
        let (shell, document) = (self.weak(), list.document());
        list.follow_columns(move |ui| {
            if let Some(shell) = shell.upgrade() {
                let _ = shell.columns_changed(ui, document, plan); // Gone: it is closing.
            }
        });
        Ok(())
    }

    fn columns_changed(&self, ui: KdeUiThread, document: DocumentId, plan: &'static KdeTreeViewPlan) -> Result<(), KdeQtObjectGone> {
        let Some(window) = self.window_of(document) else { return Ok(()) };
        if let Some(memory) = &plan.column_memory
            && let Some(list) = window.page_of(document).and_then(|page| page.collection())
        {
            self.columns.changed(memory, list.columns_as_they_stand());
            self.look_when_they_have_settled(ui, UNTIL_WRITTEN);
        }
        self.store.with(|store| window.show_columns(ui, self.wording, store.view()))
    }

    fn look_when_they_have_settled(&self, ui: KdeUiThread, wait: Duration) {
        if self.columns.is_to_look.replace(true) {
            return;
        }
        let shell = self.weak();
        KdeApplication::run_after(ui, wait, move |ui| {
            let Some(shell) = shell.upgrade() else { return };
            shell.columns.is_to_look.set(false);
            if !shell.columns.is_unwritten() {
                return;
            }
            let quiet_for = shell.columns.last_changed.get().map_or(UNTIL_WRITTEN, |changed| changed.elapsed());
            match (UNTIL_WRITTEN.checked_sub(quiet_for).filter(|left| !left.is_zero()), shell.front_window(ui)) {
                (Some(left), _) => shell.look_when_they_have_settled(ui, left),
                (None, Some(window)) => shell.columns.write(ui, &window.widget),
                // The last window has written it (`KdeShell::forget`).
                (None, None) => {}
            }
        });
    }

    /// Does one of the [`KdeColumnActions`] in this window, for the list of its current page.
    pub(crate) fn carry_out_on_columns(&self, ui: KdeUiThread, window: &KdeSceneWindow, effect: KdeActionEffect) -> Result<(), KdeQtObjectGone> {
        window.columns.tell_again();
        let Some((list, plan)) = window.current_list(ui) else { return Ok(()) };
        let document = list.document();
        let in_force = self.store.with(|store| store.view().sort_requested(document, plan.collection).copied());
        let asks_for = |sort: SortSpec| {
            if in_force != Some(sort) {
                self.store.dispatch(Intent::SortRequested { document, collection: plan.collection, sort });
            }
        };
        match effect {
            KdeActionEffect::SortBy(_, column) => asks_for(SortSpec { column, direction: in_force.map_or(SortDirection::Ascending, |sort| sort.direction) }),
            KdeActionEffect::SortDirection(_, direction) => {
                if let Some(SortSpec { column, .. }) = in_force {
                    asks_for(SortSpec { column, direction });
                }
            }
            KdeActionEffect::ShowColumn(_, column) => {
                let is_there = list.columns_on_offer().contains(&(column, true));
                list.put_column(ui, column, !is_there)?;
            }
            KdeActionEffect::ResetColumns(_) => {
                list.begin_with_columns(ui, &KeptColumns::default(), |_| {})?;
                if let Some(memory) = &plan.column_memory {
                    self.columns.forget(ui, &window.widget, memory);
                }
            }
            _ => {}
        }
        self.store.with(|store| window.show_columns(ui, self.wording, store.view()))
    }
}
