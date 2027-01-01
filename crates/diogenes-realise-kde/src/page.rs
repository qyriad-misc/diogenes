//! What a window shows of one document, or of none: its list, what stands in for that, and
//! what is said over it (0021 item 2).
//!
//! A page belongs to a tab and not to a window. It can go to another window as it is, with its
//! rows, its selection and its place, so what it holds of a window is only the actions behind
//! its buttons, which [`KdePage::moved_to`] exchanges.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use diogenes_kde_toolkit::{
    KdeActionCollectionMethods, KdeColumnMethods, KdeQtObjectGone, KdeQtOwned, KdeQtParented, KdeRowFill, KdeStackedWidgetMethods, KdeToolButtonMethods,
    KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods, lay_out_as_column, new_action_button, new_centred_label, new_centred_title, new_picture,
    new_stacked_widget, new_widget, qt,
};
use diogenes_plan::PlanPlaceholderCondition;
use diogenes_plan::kde::{KdeActionName, KdeFolderOnTheWay, KdePartRealisation, KdeTreeViewPlan, KdeWelcomePagePlan, KdeWindowPlan};
use diogenes_store::{DocumentId, DocumentLocation, FolderOnTheWay, FoundRowsLayout, Store, StoreTurn, StoreView, legible_text};
use diogenes_ui_model::{EmptyListCase, CollectionId, Observable, PartId};

use crate::collection::{KdeCollectionAdapter, KdeCollectionAdapterParts, KdeCollectionSearch};
use crate::context_menu::offer_context_menu;
use crate::failure::{KdeInDoubt, KdeNotice, KdeUnreadable};
use crate::job::KdeJobEndMessage;
use crate::search::{KdeSearchBar, KdeSearchBarPlan};
use crate::shell::KdeShell;
use crate::wording::{report, report_not_written};

/// The picture on a page that stands in for content: `KIconLoader::SizeEnormous`, as Ark's
/// welcome page has it (`app/welcomeview/welcomeview.cpp`, 26.12.0). `KdeWelcomePagePlan`
/// says which picture, and "as Ark's" of the rest.
const PICTURE_EXTENT: i32 = 128;

/// About what Qt has any view that scrolls keep for itself (`QAbstractScrollArea::minimumSizeHint`): the header and two rows.
const LEAST_HEIGHT_OF_A_LIST: i32 = 80;

/// One document's part of a window, from the parts of a `KdeWindowPlan`.
#[derive(Debug)]
pub(crate) struct KdePage {
    pub(crate) widget: KdeQtParented<qt::QWidget>,
    plan: &'static KdeWindowPlan,
    /// The list, or one of the placeholders.
    contents: KdeQtParented<qt::QStackedWidget>,
    /// What stands in for the list, and when, in the plan's order.
    placeholders: Vec<KdePlaceholder>,
    /// What is above it, one below the other.
    column: KdeQtParented<qt::QVBoxLayout>,
    unreadable: Option<KdeUnreadable>,
    in_doubt: Option<KdeInDoubt>,
    notices: Vec<KdeNotice>,
    pub(crate) job_ended: KdeJobEndMessage,
    search: Option<KdeSearchBar>,
    document: Cell<Option<DocumentId>>,
    /// The document's list. There is one as long as there is a document.
    collection: RefCell<Option<Rc<KdeCollectionAdapter>>>,
    /// It was given the keyboard once ([`focus_content`](Self::focus_content)).
    had_the_keyboard: Cell<bool>,
}

#[derive(Debug)]
struct KdePlaceholder {
    shown_when: PlanPlaceholderCondition,
    widget: KdeQtParented<qt::QWidget>,
    button: Option<(&'static KdeActionName, KdeQtParented<qt::QToolButton>)>,
}

impl KdePage {
    /// A page without a document, which `adopt` puts in a window. Its buttons are for that
    /// window's `actions`.
    ///
    /// # Errors
    ///
    /// If the window has gone already.
    pub(crate) fn new(
        ui: KdeUiThread,
        shell: &KdeShell,
        plan: &'static KdeWindowPlan,
        actions: &KdeQtParented<qt::KActionCollection>,
        adopt: impl FnOnce(KdeQtOwned<qt::QWidget>) -> Result<KdeQtParented<qt::QWidget>, KdeQtObjectGone>,
    ) -> Result<Self, KdeQtObjectGone> {
        let widget = adopt(new_widget(ui))?;
        let column = lay_out_as_column(ui, &widget)?;
        column.set_seamless(ui)?;
        // Above the contents, wherever in the plan it is.
        let (mut unreadable, mut in_doubt, mut notices) = (None, None, Vec::new());
        for part in &*plan.parts {
            match &part.realised_as {
                KdePartRealisation::Unreadable(planned) => {
                    unreadable = Some(KdeUnreadable::new(ui, shell.wording, planned, &column, actions)?);
                }
                KdePartRealisation::InDoubt(planned) => in_doubt = Some(KdeInDoubt::new(ui, shell.wording, planned, &column)?),
                KdePartRealisation::MessageWidget(planned) => notices.push(KdeNotice::new(ui, shell.wording, planned, &column, actions)?),
                _ => {}
            }
        }
        let job_ended = KdeJobEndMessage::new(ui, shell, &column)?;
        // Next to what it narrows.
        let search = match planned_search(plan).zip(planned_list(plan)) {
            Some(((planned, _), list)) => Some(KdeSearchBar::new(ui, &shell.store, shell.wording, planned, list.collection, &widget, &column)?),
            None => None,
        };
        let contents = column.add_row(ui, new_stacked_widget(ui), 1, KdeRowFill::FullWidth)?;
        let mut placeholders = Vec::new();
        for part in &*plan.parts {
            match &part.realised_as {
                KdePartRealisation::WelcomePage(planned) => {
                    let widget = contents.add_page(ui, new_widget(ui))?;
                    let button = fill_placeholder(ui, shell, planned, &widget, actions)?;
                    placeholders.push(KdePlaceholder { shown_when: planned.shown_when, widget, button });
                }
                // Made when there is a document whose collection it shows.
                KdePartRealisation::TreeView(_)
                | KdePartRealisation::Unreadable(_)
                | KdePartRealisation::InDoubt(_)
                | KdePartRealisation::MessageWidget(_)
                | KdePartRealisation::FilterBar { .. }
                // The window's (`facts.rs`).
                | KdePartRealisation::InfoPanel { .. }
                | KdePartRealisation::NotRealisedHere => {}
                KdePartRealisation::Breadcrumb
                | KdePartRealisation::FormRows { .. }
                | KdePartRealisation::HandWritten => report_not_written(format_args!("the part `{}` of the scene `{}`", part.part.0, plan.scene.0)),
            }
        }
        Ok(Self { widget, plan, contents, placeholders, column, unreadable, in_doubt, notices, job_ended, search, document: Cell::default(), collection: RefCell::default(), had_the_keyboard: Cell::default() })
    }

    pub(crate) fn document(&self) -> Option<DocumentId> {
        self.document.get()
    }

    /// It is a page without a document from now on, and shows what it showed. For one whose
    /// window is about to go.
    pub(crate) fn give_document_up(&self) {
        self.document.set(None);
    }

    /// Shows this document: in a page without one, or in the place of one that is given up for it.
    pub(crate) fn take_document(&self, ui: KdeUiThread, shell: &KdeShell, document: DocumentId) -> Result<(), KdeQtObjectGone> {
        self.document.set(Some(document));
        if let Some(before) = self.collection.take() {
            // The view first: its model goes with the adapter.
            self.contents.remove_page(ui, before.view())?;
        }

        let Some(plan) = planned_list(self.plan) else { return Ok(()) };
        let Some(declaration) = shell.definition.collections.iter().find(|declared| declared.id == plan.collection) else {
            report(format_args!("the plan lists the collection `{}`, which is not declared; nothing is listed. Regenerate the plan.", plan.collection.0));
            return Ok(());
        };
        let parts = KdeCollectionAdapterParts {
            store: shell.store.clone(),
            document,
            declaration,
            plan,
            row_in_doubt: &shell.plan.row_in_doubt,
            spelled_name: &shell.plan.spelled_name,
            search: planned_search(self.plan).map(|(_, search)| search),
            without_rows: EmptyListCase::ALL.iter().filter_map(|case| Some((*case, *self.plan.text_without_rows(*case)?.told()?))).collect(),
            phrases: shell.wording.phrases,
            messages: shell.wording.messages,
        };
        let adapter = KdeCollectionAdapter::new(ui, parts, |view| self.contents.add_page(ui, view))?;
        if let Some(menu) = &plan.context_menu {
            offer_context_menu(ui, shell, &adapter, document, menu)?;
        }
        let adapter = Rc::new(adapter);
        *self.collection.borrow_mut() = Some(Rc::clone(&adapter));
        self.search.as_ref().map_or(Ok(()), |search| search.take_document(ui, document, &adapter))
    }

    /// Its buttons do what the window with these actions does, and nothing for the window it was
    /// in, whose actions go with that one. [`show`](Self::show) it afterwards.
    pub(crate) fn moved_to(&self, ui: KdeUiThread, actions: &KdeQtParented<qt::KActionCollection>) -> Result<(), KdeQtObjectGone> {
        if let Some(unreadable) = &self.unreadable {
            unreadable.offer_actions_of(ui, actions)?;
        }
        for notice in &self.notices {
            notice.offer_actions_of(ui, actions)?;
        }
        for (name, button) in self.placeholders.iter().filter_map(|placeholder| placeholder.button.as_ref()) {
            if let Some(action) = actions.action(ui, &name.0)? {
                button.set_default_action(ui, &action)?;
            }
        }
        Ok(())
    }

    /// Cloned out, so that nothing is borrowed while Qt calls back.
    pub(crate) fn collection(&self) -> Option<Rc<KdeCollectionAdapter>> {
        self.collection.borrow().clone()
    }

    pub(crate) fn select_all(&self, ui: KdeUiThread, collection: CollectionId) -> Result<(), KdeQtObjectGone> {
        let shown = self.plan.parts.iter().any(|part| matches!(&part.realised_as, KdePartRealisation::TreeView(plan) if plan.collection == collection));
        match self.collection().filter(|_| shown) {
            Some(adapter) => adapter.view().select_all(ui),
            None => Ok(()),
        }
    }

    /// Shows the line that narrows its list, if it is the plan's `part` and there is a list.
    pub(crate) fn open_search(&self, ui: KdeUiThread, part: PartId) -> Result<(), KdeQtObjectGone> {
        match self.search.as_ref().filter(|search| search.part() == part && self.document.get().is_some()) {
            Some(search) => search.open(ui),
            None => Ok(()),
        }
    }

    pub(crate) fn search_line(&self, ui: KdeUiThread) -> Option<KdeQtParented<qt::QLineEdit>> {
        self.search.as_ref()?.line(ui)
    }

    /// The first half of a turn: the rows. Not for a list that was made in this turn.
    pub(crate) fn apply(&self, ui: KdeUiThread, store: &Store, turn: &StoreTurn) -> Result<(), KdeQtObjectGone> {
        self.collection().map_or(Ok(()), |collection| collection.apply(ui, store, turn))
    }

    /// The keyboard goes to the document's list, so that arrow keys and Ctrl+A work
    /// without a click first. Once it is shown: Qt gives nothing hidden the focus.
    ///
    /// Of a document that could not be read there is nothing in the list, and it goes to the button of the message that says so. Without a document it goes to the one button there is, so that Space presses it, as GTK does it by itself on GNOME. Left alone, nothing in a new
    /// window has it.
    pub(crate) fn focus_content(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.had_the_keyboard.set(true);
        if self.unreadable.as_ref().map_or(Ok(false), |unreadable| unreadable.focus_on_button(ui))? {
            return Ok(());
        }
        if let Some(collection) = self.collection() {
            return collection.view().set_focus(ui);
        }
        for placeholder in &self.placeholders {
            if let Some((_, button)) = &placeholder.button
                && placeholder.widget.is_wanted_visible(ui)?
            {
                return button.set_focus(ui);
            }
        }
        Ok(())
    }

    /// Its tab has come to the front. If the keyboard came along, Qt has put it where it was in this page the last time, and the first time on the first thing
    /// that takes it: the text of a message, if there is one.
    pub(crate) fn came_to_the_front(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // On the tabs, somebody goes through them with the arrow keys.
        if !self.widget.has_the_keyboard(ui)? {
            return Ok(());
        }
        if self.had_the_keyboard.get() {
            // The list had it while nobody knew yet that nothing would come.
            return self.unreadable.as_ref().map_or(Ok(()), |unreadable| unreadable.focus_on_button(ui).map(drop));
        }
        self.focus_content(ui)
    }

    /// Everything that is compared and not announced: content, failure, doubt.
    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let shown = self.document.get();
        let holds = |condition: PlanPlaceholderCondition| match condition {
            PlanPlaceholderCondition::NoDocument => shown.is_none(),
            PlanPlaceholderCondition::While(observable) => view.get(Observable::new(observable), shown),
        };
        let placeholder = self.placeholders.iter().find(|placeholder| holds(placeholder.shown_when));
        match (placeholder, self.collection()) {
            (Some(placeholder), _) => {
                self.contents.set_least_height(ui, 0)?;
                self.contents.show_page(ui, &placeholder.widget)?;
            }
            (None, Some(collection)) => {
                // Else it is as high as the highest of its pages, shown or not, and the rows of jobs below take from the screen what
                // the list could give.
                self.contents.set_least_height(ui, LEAST_HEIGHT_OF_A_LIST)?;
                self.contents.show_page(ui, collection.view())?;
            }
            // The plan has nothing for a window without a document.
            (None, None) => {}
        }
        self.keeping_the_row_under_the_pointer(ui, || {
            if let Some(in_doubt) = &self.in_doubt {
                in_doubt.show(ui, view, shown)?;
            }
            for notice in &self.notices {
                notice.show(ui, view, shown)?;
            }
            self.job_ended.show(ui, view, shown)?;
            self.unreadable.as_ref().map_or(Ok(()), |unreadable| unreadable.show(ui, view, shown))
        })
    }

    /// What comes over the list by itself, or goes, moves no row away from under the pointer: the list is scrolled by as much
    /// as it has moved, before anything is painted (0047 item 1). As far as there is something to scroll; else its rows move.
    fn keeping_the_row_under_the_pointer(&self, ui: KdeUiThread, show: impl FnOnce() -> Result<(), KdeQtObjectGone>) -> Result<(), KdeQtObjectGone> {
        let list = self.collection();
        let Some(view) = list.as_ref().map(|list| list.view()).filter(|view| view.is_under_the_pointer(ui) == Ok(true)) else { return show() };
        let before = view.top_in_its_window(ui)?;
        show()?;
        self.column.lay_out_now(ui)?;
        match view.top_in_its_window(ui)? - before {
            0 => Ok(()),
            further_down => view.scroll_down_by(ui, further_down),
        }
    }

    /// What its tab and its window are called. Without a document, nothing.
    pub(crate) fn title(&self, view: StoreView<'_>) -> KdePageTitle {
        match self.document.get().and_then(|document| view.location(document)) {
            Some(location) => KdePageTitle::of(location),
            None => KdePageTitle::default(),
        }
    }
}

pub(crate) fn planned_list(plan: &'static KdeWindowPlan) -> Option<&'static KdeTreeViewPlan> {
    plan.parts.iter().find_map(|part| if let KdePartRealisation::TreeView(plan) = &part.realised_as { Some(plan) } else { None })
}

/// The line that narrows the list, and what becomes of the list meanwhile.
fn planned_search(plan: &'static KdeWindowPlan) -> Option<(KdeSearchBarPlan, KdeCollectionSearch<'static>)> {
    plan.parts.iter().find_map(|part| match &part.realised_as {
        KdePartRealisation::FilterBar { placeholder, close, leads_to_the_view, ignoring_case, opens_folders_up_to, partly_shown, .. } => {
            let found_rows = partly_shown.as_ref().map_or_else(FoundRowsLayout::default, |plan| FoundRowsLayout::InTheirFolders {
                a_folder_on_the_way: match plan.stands_for {
                    KdeFolderOnTheWay::IsTheWholeFolder => FolderOnTheWay::IsTheWholeFolder,
                    KdeFolderOnTheWay::IsWhatIsShownOfIt => FolderOnTheWay::IsWhatIsShownOfIt,
                },
            });
            let bar = KdeSearchBarPlan { part: part.part, placeholder, close, leads_to_the_view, ignoring_case: *ignoring_case, found_rows };
            Some((bar, KdeCollectionSearch { opens_folders_up_to: *opens_folders_up_to, partly_shown: partly_shown.as_ref() }))
        }
        _ => None,
    })
}

/// What a page is called, legible whatever a file is named.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct KdePageTitle {
    /// What a person calls the document. Empty for one inside another archive, whose temporary
    /// file must not be shown (0006 D1.2) and whose name the store does not say.
    pub(crate) name: String,
    /// Where it is, for two of one name.
    pub(crate) location: String,
}

impl KdePageTitle {
    pub(crate) fn of(location: &DocumentLocation) -> Self {
        let legible = |path: &Path| legible_text(&path.to_string_lossy()).into_owned();
        match location {
            DocumentLocation::File(path) => Self { name: path.file_name().map_or_else(|| legible(path), |name| legible(Path::new(name))), location: legible(path) },
            DocumentLocation::Nested { .. } => Self::default(),
        }
    }
}

/// Picture, heading, text and button, one below the other in the middle.
fn fill_placeholder(
    ui: KdeUiThread,
    shell: &KdeShell,
    plan: &'static KdeWelcomePagePlan,
    widget: &KdeQtParented<qt::QWidget>,
    actions: &KdeQtParented<qt::KActionCollection>,
) -> Result<Option<(&'static KdeActionName, KdeQtParented<qt::QToolButton>)>, KdeQtObjectGone> {
    let column = lay_out_as_column(ui, widget)?;
    column.add_empty(ui, 1)?;
    column.add_row(ui, new_picture(ui, &plan.icon.0, PICTURE_EXTENT), 0, KdeRowFill::FullWidth)?;
    column.add_row(ui, new_centred_title(ui, &shell.wording.plain(&plan.heading)), 0, KdeRowFill::FullWidth)?;
    if let Some(explanation) = &plan.explanation {
        column.add_row(ui, new_centred_label(ui, &shell.wording.message(explanation)), 0, KdeRowFill::FullWidth)?;
    }
    let mut button = None;
    if let Some(name) = &plan.button {
        match actions.action(ui, &name.0)? {
            Some(action) => button = Some((name, column.add_row(ui, new_action_button(ui, &action)?, 0, KdeRowFill::Centred)?)),
            None => report(format_args!("a page is to have a button for `{}`, and the window has no such action", name.0)),
        }
    }
    column.add_empty(ui, 1)?;
    Ok(button)
}
