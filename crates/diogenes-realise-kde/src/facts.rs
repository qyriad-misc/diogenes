//! What is known of an archive or of what is selected in it: beside the list, and in a window to be read (0025 item 5; 0033 "Facts").
//!
//! Both are the same rows, [`KdeFactRows`]. Which facts are worked out follows from what is in view, and is compared once for the
//! whole app ([`KdeShell::watch_facts`]): a document can go from one window to another, and then neither of the two may take the
//! other's word back.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use diogenes_kde_toolkit::{
    KdeActionMethods, KdeColumnMethods, KdeFactRowsMethods, KdeLabelMethods, KdeLocaleFormat, KdeQtDeletable, KdeQtObjectGone, KdeQtOwned, KdeQtParented, KdeRowFill, KdeSidePanelMethods, KdeTextInLinesMethods, KdeUiThread, KdeUpcastsTo,
    KdeSqueezedLabelMethods, KdeWidgetMethods, KdeXmlGuiWindowMethods, lay_out_as_column, lay_out_as_fact_rows, new_centred_label, new_close_button, new_dialog_to_read, new_label, new_picture, new_scrolled, new_side_panel, new_squeezed_label,
    new_text_in_lines, new_widget, qt, when_dialog_closed,
};
use diogenes_plan::{PlanArgument, PlanLabel};
use diogenes_plan::kde::{KdeFactPlan, KdeFactValueLines, KdeFactValuePlace, KdePartPlan, KdePartRealisation, KdeWindowFrame, KdeWindowPlan};
use diogenes_store::{CellKind, CellValue, DocumentId, DocumentLocation, Intent, StoreView, fit_for_a_tooltip};
use diogenes_ui_model::{AppDefinition, CollectionId, DetailDescribes, DetailPart, FactId, PartId, SceneDeclaration, SceneId};

use crate::collection::KdeCellFormat;
use crate::page::KdePageTitle;
use crate::shell::KdeShell;
use crate::window::{KdeSceneWindow, KdeWindowNumber};
use crate::wording::{KdeWording, fill, report};

/// Which facts of which document somebody can see.
pub(crate) type KdeWatchedFacts = BTreeSet<(DocumentId, PartId)>;

/// A row for each fact of a sheet, of which those are there that have a value.
#[derive(Debug)]
struct KdeFactRows {
    part: PartId,
    rows: Vec<KdeFactRow>,
    format: KdeCellFormat,
}

#[derive(Debug)]
struct KdeFactRow {
    fact: FactId,
    label: KdeQtParented<qt::QLabel>,
    value: KdeFactValue,
    /// `None`: it is not there.
    says: RefCell<Option<String>>,
}

/// What a value is read in: a [`KdeFactValueLines`].
#[derive(Debug)]
enum KdeFactValue {
    InOneLine(KdeQtParented<qt::KSqueezedTextLabel>),
    InLines(KdeQtParented<qt::QLabel>),
    BrokenAnywhere { value: KdeQtParented<qt::QTextEdit>, without_its_middle_if_longer_than_a_tool_tip: bool },
}

impl KdeFactRow {
    /// Below the others, not there yet.
    fn add(ui: KdeUiThread, all: &KdeQtParented<qt::QGridLayout>, fact: FactId, label: &str, lines: KdeFactValueLines, place: KdeFactValuePlace) -> Result<Self, KdeQtObjectGone> {
        let label = new_label(ui, label);
        let (label, value) = match lines {
            KdeFactValueLines::OneLineCutInItsMiddle => {
                let (label, value) = put(ui, all, place, label, new_squeezed_label(ui))?;
                value.upcast::<qt::QLabel>().let_it_be_copied(ui)?;
                (label, KdeFactValue::InOneLine(value))
            }
            KdeFactValueLines::AsManyAsItTakes => {
                let (label, value) = put(ui, all, place, label, new_label(ui, ""))?;
                value.break_lines(ui)?;
                value.let_it_be_copied(ui)?;
                (label, KdeFactValue::InLines(value))
            }
            KdeFactValueLines::AsManyAsItTakesBrokenAnywhere { most_lines_in_sight, without_its_middle_if_longer_than_a_tool_tip } => {
                let (label, value) = put(ui, all, place, label, new_text_in_lines(ui, most_lines_in_sight))?;
                (label, KdeFactValue::BrokenAnywhere { value, without_its_middle_if_longer_than_a_tool_tip })
            }
        };
        let row = Self { fact, label, value, says: RefCell::default() };
        row.show(ui, None)?;
        Ok(row)
    }

    /// `None`: it is not there.
    fn show(&self, ui: KdeUiThread, text: Option<&str>) -> Result<(), KdeQtObjectGone> {
        self.label.set_visible(ui, text.is_some())?;
        match &self.value {
            KdeFactValue::InOneLine(value) => {
                value.set_visible(ui, text.is_some())?;
                text.map_or(Ok(()), |text| value.set_full_text(ui, text))
            }
            KdeFactValue::InLines(value) => {
                value.set_visible(ui, text.is_some())?;
                text.map_or(Ok(()), |text| value.set_label_text(ui, text))
            }
            KdeFactValue::BrokenAnywhere { value, without_its_middle_if_longer_than_a_tool_tip } => {
                value.set_visible(ui, text.is_some())?;
                let fitted = |text| if *without_its_middle_if_longer_than_a_tool_tip { fit_for_a_tooltip(text) } else { Cow::Borrowed(text) };
                text.map_or(Ok(()), |text| value.set_text_in_lines(ui, &fitted(text)))
            }
        }
    }
}

/// The two where the plan has the value.
fn put<W>(ui: KdeUiThread, all: &KdeQtParented<qt::QGridLayout>, place: KdeFactValuePlace, label: KdeQtOwned<qt::QLabel>, value: KdeQtOwned<W>) -> Result<(KdeQtParented<qt::QLabel>, KdeQtParented<W>), KdeQtObjectGone>
where
    W: KdeQtDeletable + KdeUpcastsTo<qt::QWidget> + KdeUpcastsTo<qt::QObject>,
{
    match place {
        KdeFactValuePlace::BesideItsLabel => all.add_fact(ui, label, value),
        KdeFactValuePlace::BelowItsLabel => {
            let (label, value) = all.add_fact_below(ui, label, value)?;
            // It is as wide as the panel, and no wider for being long in some language.
            label.break_lines(ui)?;
            Ok((label, value))
        }
    }
}

impl KdeFactRows {
    /// All of them absent, laid out in `area`.
    fn new(ui: KdeUiThread, wording: KdeWording, part: PartId, facts: &[KdeFactPlan], values: KdeFactValueLines, area: &KdeQtParented<qt::QWidget>) -> Result<Self, KdeQtObjectGone> {
        let all = lay_out_as_fact_rows(ui, area)?;
        let row = |KdeFactPlan { fact, label, value, place }: &KdeFactPlan| KdeFactRow::add(ui, &all, *fact, &format!("{}:", wording.plain(label)), value.unwrap_or(values), *place);
        let rows = facts.iter().map(row).collect::<Result<_, _>>()?;
        all.end_with_empty(ui)?;
        Ok(Self { part, rows, format: KdeCellFormat::new(ui) })
    }

    fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        let facts = document.and_then(|document| view.facts(document, self.part)).unwrap_or_default();
        for row in &self.rows {
            let now = facts.iter().find(|(id, _)| *id == row.fact).map(|(_, value)| self.format.text(value.as_cell())).filter(|text| !text.is_empty());
            // What somebody has selected in it to copy stays selected if nothing is new.
            if *row.says.borrow() == now {
                continue;
            }
            row.show(ui, now.as_deref())?;
            *row.says.borrow_mut() = now;
        }
        Ok(())
    }

    /// What is there now, by the ids of the facts.
    fn shown(&self) -> Vec<(FactId, String)> {
        self.rows.iter().filter_map(|row| Some((row.fact, row.says.borrow().clone()?))).collect()
    }
}

/// The panel at the side of a window, about what is selected in its current page or else about that one's document.
#[derive(Debug)]
pub(crate) struct KdeInfoPanel {
    pub(crate) panel: KdeQtParented<qt::QDockWidget>,
    /// That somebody wants it, though it is not there in a window without a document. It is noted, for `KMainWindow` keeps only
    /// what is there.
    is_wanted: Cell<bool>,
    plan: KdeInfoPanelPlan,
    declared: DetailPart,
    collection: CollectionId,
    picture: KdeQtParented<qt::QLabel>,
    /// The names of the icon that is shown, and of the one that would be if the theme had it not.
    pictured: RefCell<(String, String)>,
    several: KdeQtParented<qt::QLabel>,
    rows: KdeFactRows,
    locale: KdeLocaleFormat,
    wording: KdeWording,
}

/// The group of KDE's file for the app in which is noted, by its part's id, whether a panel is wanted.
const PANELS: &str = "Panels";
const IS_THERE: &str = "true";
const IS_AWAY: &str = "false";

/// The fields of [`KdePartRealisation::InfoPanel`].
#[derive(Debug, Clone, Copy)]
struct KdeInfoPanelPlan {
    icon_size: i32,
    several_selected: Option<&'static PlanLabel>,
    icon_of_several: &'static str,
}

impl KdeInfoPanel {
    /// The one the plan has for this window, if it has one. How wide it is and at which side, `KMainWindow` finds in the window's state
    /// in `setupGUI`; whether it is there, [`show`](Self::show) knows.
    pub(crate) fn new(ui: KdeUiThread, shell: &KdeShell, plan: &'static KdeWindowPlan, widget: &KdeQtParented<qt::KXmlGuiWindow>, number: KdeWindowNumber) -> Result<Option<Self>, KdeQtObjectGone> {
        let planned = plan.parts.iter().find_map(|KdePartPlan { part, realised_as, .. }| match realised_as {
            KdePartRealisation::InfoPanel { title, shown_at_first, characters_at_first, icon_size, several_selected, icon_of_several, values, facts } => {
                let planned = KdeInfoPanelPlan { icon_size: i32::try_from(*icon_size).unwrap_or(i32::MAX), several_selected: several_selected.as_ref(), icon_of_several: &icon_of_several.0 };
                Some((*part, title, (*shown_at_first, *characters_at_first), planned, (*values, facts)))
            }
            _ => None,
        });
        let Some((part, title, (shown_at_first, characters_at_first), planned, (values, facts))) = planned else { return Ok(None) };
        let Some((declared, collection)) = declared_part(shell.definition, part) else { return Ok(None) };

        let (area, content) = new_scrolled(ui, new_widget(ui))?;
        let column = lay_out_as_column(ui, &content)?;
        let picture = column.add_row(ui, new_picture(ui, "", planned.icon_size), 0, KdeRowFill::FullWidth)?;
        let several = column.add_row(ui, new_centred_label(ui, ""), 0, KdeRowFill::FullWidth)?;
        let rows = column.add_row(ui, new_widget(ui), 0, KdeRowFill::FullWidth)?;
        column.add_empty(ui, 1)?;
        let rows = KdeFactRows::new(ui, shell.wording, part, facts, values, &rows)?;

        let panel = new_side_panel(ui, widget, part.0, &shell.wording.plain(title), area)?;
        let given = Rc::new(Cell::new(panel.be_as_wide_as(ui, widget, characters_at_first)?));
        let (of, window) = (panel.clone(), widget.clone());
        panel.on_look_changed(ui, move |ui| {
            // Another font. One that is not as wide as it was made here is as somebody has dragged it, and stays.
            if of.width(ui).is_ok_and(|width| width == given.get())
                && let Ok(width) = of.be_as_wide_as(ui, &window, characters_at_first)
            {
                given.set(width);
            }
        })?;
        let weak = shell.weak();
        panel.on_shown_or_hidden(ui, move |ui| {
            // No turn need follow: whether it is there is the window's to know.
            if let Some(shell) = weak.upgrade()
                && let Some(window) = shell.window(number)
            {
                let _ = window.panel_shown_or_hidden(ui); // Gone: it is closing.
                let _ = shell.store.with(|store| window.show_facts(ui, store.view())); // As above.
                shell.watch_facts(ui);
            }
        })?;
        let locale = KdeLocaleFormat::new(ui);
        Ok(Some(Self { panel, is_wanted: Cell::new(shown_at_first), plan: planned, declared, collection, picture, pictured: RefCell::default(), several, rows, locale, wording: shell.wording }))
    }

    /// As somebody left it last. After `setupGUI`: the window has no file to note something in before.
    pub(crate) fn recall(&self, ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>) -> Result<(), KdeQtObjectGone> {
        if let Some(noted) = window.note(ui, PANELS, self.declared.id.0)? {
            self.is_wanted.set(noted == IS_THERE);
        }
        Ok(())
    }

    /// Somebody has closed it or brought it back, in a window that has a document; or [`show`](Self::show) has, which is no news.
    pub(crate) fn shown_or_hidden(&self, ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>) -> Result<(), KdeQtObjectGone> {
        let is_there = self.panel.is_wanted_visible(ui)?;
        if self.is_wanted.replace(is_there) != is_there && !window.set_note(ui, PANELS, self.declared.id.0, if is_there { IS_THERE } else { IS_AWAY })? {
            report(format_args!("whether the panel `{}` is shown could not be saved; the next window begins as before", self.declared.id.0));
        }
        Ok(())
    }

    /// The part whose facts somebody can see in it.
    fn watches(&self, ui: KdeUiThread) -> Option<PartId> {
        self.panel.is_wanted_visible(ui).is_ok_and(|is_there| is_there).then_some(self.declared.id)
    }

    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>, document: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        // There is nothing to know without a document, and what stands in for the list has the window to itself, as in Ark.
        let is_there = self.is_wanted.get() && document.is_some();
        self.panel.toggle_action(ui)?.set_enabled(ui, document.is_some())?;
        if self.panel.is_wanted_visible(ui)? != is_there {
            self.panel.set_visible(ui, is_there)?;
        }
        if !is_there {
            return Ok(());
        }
        self.rows.show(ui, view, document)?;
        let selected = document.map_or(0, |document| view.selection_summary(document, self.collection).rows);
        let several = self.plan.several_selected.filter(|_| selected > 1);
        self.several.set_visible(ui, several.is_some())?;
        if let Some(several) = several {
            self.several.set_label_text(ui, &how_many_are_selected(several, self.wording, &self.locale.count(selected)))?;
        }
        let pictured = match document {
            None => None,
            Some(_) if several.is_some() => Some((self.plan.icon_of_several.to_owned(), String::new())),
            Some(document) => self.picture_of_one(view, document, selected == 1),
        };
        if let Some(pictured) = pictured
            && *self.pictured.borrow() != pictured
        {
            self.picture.set_picture(ui, &pictured.0, &pictured.1, self.plan.icon_size)?;
            *self.pictured.borrow_mut() = pictured;
        }
        Ok(())
    }

    /// As the list has it. `None`: what it is has not been worked out yet, and it stays as it is until that has.
    fn picture_of_one(&self, view: StoreView<'_>, document: DocumentId, is_selected: bool) -> Option<(String, String)> {
        let format = &self.rows.format;
        if is_selected && self.declared.describes_now(true) == DetailDescribes::TheSelection {
            return view.facts(document, self.declared.id)?.iter().find_map(|(_, value)| match value.as_cell() {
                CellValue::Kind(kind) => Some(format.icon_of(kind)),
                _ => None,
            });
        }
        Some(match view.location(document) {
            Some(DocumentLocation::File(path)) => format.icon_of(CellKind::File { name: &path.file_name().unwrap_or_default().to_string_lossy() }),
            Some(DocumentLocation::Nested { .. }) | None => format.icon_of_anything(),
        })
    }

    pub(crate) fn shown(&self) -> Vec<(FactId, String)> {
        self.rows.shown()
    }

    /// The name of its icon.
    pub(crate) fn pictured(&self) -> String {
        self.pictured.borrow().0.clone()
    }
}

/// A window of facts about one document, over the one that has it.
#[derive(Debug)]
pub(crate) struct KdeFactsDialog {
    pub(crate) dialog: KdeQtParented<qt::QDialog>,
    pub(crate) document: DocumentId,
    scene: SceneId,
    over: KdeWindowNumber,
    rows: KdeFactRows,
}

impl KdeFactsDialog {
    fn new(ui: KdeUiThread, shell: &KdeShell, scene: SceneId, document: DocumentId, over: &KdeSceneWindow, view: StoreView<'_>) -> Result<Option<Self>, KdeQtObjectGone> {
        let Some(plan) = shell.planned_window(scene) else { return Ok(None) };
        let rows = plan.parts.iter().find_map(|part| if let KdePartRealisation::FormRows { values, facts } = &part.realised_as { Some((part.part, *values, facts)) } else { None });
        let (KdeWindowFrame::Dialog { title }, Some((part, values, facts))) = (&plan.frame, rows) else {
            report(format_args!("the scene `{}` is planned as no dialog with rows of facts, which is all that the KDE realiser can open over a window", scene.0));
            return Ok(None);
        };
        let name = view.location(document).map(|location| KdePageTitle::of(location).name).unwrap_or_default();
        let title = about_which_document(title, shell.wording, &name);

        let dialog = new_dialog_to_read(ui, &over.widget, &title)?;
        let column = lay_out_as_column(ui, &dialog)?;
        // A name can be longer than the screen is wide, and what is told of an odd archive long.
        let (area, content) = new_scrolled(ui, new_widget(ui))?;
        column.add_row(ui, area, 1, KdeRowFill::FullWidth)?;
        let rows = KdeFactRows::new(ui, shell.wording, part, facts, values, &content)?;
        let size = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
        dialog.resize(ui, size(plan.default_width), size(plan.default_height))?;
        column.add_row(ui, new_close_button(ui), 0, KdeRowFill::FullWidth)?;
        let weak = shell.weak();
        when_dialog_closed(ui, &dialog, move |ui| {
            if let Some(shell) = weak.upgrade() {
                let closed = shell.facts.borrow_mut().extract_if(.., |open| (open.scene, open.document) == (scene, document)).collect::<Vec<_>>();
                drop(closed);
                shell.watch_facts(ui);
            }
        })?;
        Ok(Some(Self { dialog, document, scene, over: over.number, rows }))
    }

    fn show(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        self.rows.show(ui, view, Some(self.document))
    }

    pub(crate) fn shown(&self) -> Vec<(FactId, String)> {
        self.rows.shown()
    }
}

/// The part of a browser that shows facts, as it is declared, and the collection beside it.
fn declared_part(definition: &AppDefinition, part: PartId) -> Option<(DetailPart, CollectionId)> {
    let declared = definition.scenes.iter().find_map(|scene| match scene {
        SceneDeclaration::Browser(browser) => browser.detail.filter(|declared| declared.id == part).map(|declared| (declared, browser.collection.collection)),
        SceneDeclaration::FactSheet(_) => None,
    });
    if declared.is_none() {
        report(format_args!("the plan shows facts in the part `{}`, which is not declared; it is left out. Regenerate the plan.", part.0));
    }
    declared
}

impl KdeShell {
    /// Opens the window of this scene about a document, or brings it to the front.
    pub(crate) fn open_facts(&self, ui: KdeUiThread, scene: SceneId, document: DocumentId) {
        let there = self.facts.borrow().iter().find(|open| (open.scene, open.document) == (scene, document)).cloned();
        if there.is_some_and(|open| open.dialog.bring_to_front(ui).is_ok()) {
            return;
        }
        let Some(over) = self.window_of(document) else { return };
        let opened = self.store.with(|store| self.open_facts_over(ui, scene, document, &over, store.view()));
        if let Err(gone) = opened {
            report(format_args!("the window of the scene `{}` could not be opened: {gone}", scene.0));
        }
        self.watch_facts(ui);
    }

    fn open_facts_over(&self, ui: KdeUiThread, scene: SceneId, document: DocumentId, over: &KdeSceneWindow, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let Some(open) = KdeFactsDialog::new(ui, self, scene, document, over, view)? else { return Ok(()) };
        open.show(ui, view)?;
        // Not modal: it is there to be read beside the window.
        open.dialog.show(ui)?;
        self.facts.borrow_mut().push(Rc::new(open));
        Ok(())
    }

    /// Brings what is in those windows up to date. One goes with its document; if that has gone to another window it is over that
    /// one, since it would close with the one it was over.
    pub(crate) fn show_facts(&self, ui: KdeUiThread, view: StoreView<'_>) {
        let there = self.facts.borrow().clone();
        for open in there {
            let over = self.window_of(open.document);
            if over.as_ref().is_some_and(|over| over.number == open.over) {
                let _ = open.show(ui, view); // Gone: closed just now.
                continue;
            }
            self.facts.borrow_mut().retain(|other| !Rc::ptr_eq(other, &open));
            let _ = open.dialog.discard(ui); // Gone: with its window.
            if let Some(over) = over {
                let _ = self.open_facts_over(ui, open.scene, open.document, &over, view); // Gone: it is closing.
            }
        }
        self.watch_facts(ui);
    }

    /// Tells the store which facts somebody can see, as far as that has changed.
    pub(crate) fn watch_facts(&self, ui: KdeUiThread) {
        let beside = self.windows().into_iter().filter_map(|window| Some((window.current_document(ui)?, window.panel.as_ref()?.watches(ui)?)));
        let in_dialogs = self.facts.borrow().iter().map(|open| (open.document, open.rows.part)).collect::<Vec<_>>();
        let now: KdeWatchedFacts = beside.chain(in_dialogs).collect();
        let before = self.watched_facts.replace(now.clone());
        let is_open = |document: DocumentId| self.store.with(|store| store.view().location(document).is_some());
        for (watched, those) in [(false, before.difference(&now)), (true, now.difference(&before))] {
            for &(document, part) in those {
                // One that has left the store has taken its facts along.
                if is_open(document) {
                    self.store.dispatch(Intent::FactsWatched { document, part, watched });
                }
            }
        }
    }
}

fn how_many_are_selected(several: &PlanLabel, wording: KdeWording, count: &str) -> String {
    fill(&wording.plain(several), |argument| (argument == PlanArgument::Count).then(|| count.to_owned()))
}

fn about_which_document(title: &PlanLabel, wording: KdeWording, name: &str) -> String {
    fill(&wording.plain(title), |argument| (argument == PlanArgument::Document).then(|| name.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wording::in_slots::{assert_filled, label_of};

    /// 0065 section 4.
    #[test]
    fn whatever_the_headings_of_facts_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;

        let wording = KdeWording { phrases: &[], messages: &[] };
        assert_filled(&Slot::SEVERAL_SELECTED, &how_many_are_selected(&label_of(&Slot::SEVERAL_SELECTED), wording, "2"));
        assert_filled(&Slot::TITLE_OF_A_DOCUMENTS_FACTS, &about_which_document(&label_of(&Slot::TITLE_OF_A_DOCUMENTS_FACTS), wording, "a.zip"));
    }
}
