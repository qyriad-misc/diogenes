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
use diogenes_plan::kde::{KdeActionName, KdePartRealisation, KdeWelcomePagePlan, KdeWindowPlan};
use diogenes_store::{DocumentId, DocumentLocation, Store, StoreTurn, StoreView, legible_text};
use diogenes_ui_model::{CollectionId, Observable};

use crate::collection::{KdeCollectionAdapter, KdeCollectionAdapterParts};
use crate::context_menu::offer_context_menu;
use crate::failure::{KdeInDoubt, KdeUnreadable};
use crate::shell::KdeShell;
use crate::wording::{report, report_not_written};

/// The picture on a page that stands in for content: `KIconLoader::SizeEnormous`, as Ark's
/// welcome page has it (`app/welcomeview/welcomeview.cpp`, 26.12.0). `KdeWelcomePagePlan`
/// says which picture, and "as Ark's" of the rest.
const PICTURE_EXTENT: i32 = 128;

type Actions = KdeQtParented<qt::KActionCollection>;

/// One document's part of a window, from the parts of a `KdeWindowPlan`.
#[derive(Debug)]
pub(crate) struct KdePage {
    pub(crate) widget: KdeQtParented<qt::QWidget>,
    plan: &'static KdeWindowPlan,
    /// The list, or one of the placeholders.
    contents: KdeQtParented<qt::QStackedWidget>,
    /// What stands in for the list, and when, in the plan's order.
    placeholders: Vec<KdePlaceholder>,
    unreadable: Option<KdeUnreadable>,
    in_doubt: Option<KdeInDoubt>,
    document: Cell<Option<DocumentId>>,
    /// The document's list. There is one as long as there is a document.
    collection: RefCell<Option<Rc<KdeCollectionAdapter>>>,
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
        actions: &Actions,
        adopt: impl FnOnce(KdeQtOwned<qt::QWidget>) -> Result<KdeQtParented<qt::QWidget>, KdeQtObjectGone>,
    ) -> Result<Self, KdeQtObjectGone> {
        let widget = adopt(new_widget(ui))?;
        let column = lay_out_as_column(ui, &widget)?;
        column.set_seamless(ui)?;
        // Above the contents, wherever in the plan it is.
        let (mut unreadable, mut in_doubt) = (None, None);
        for part in &*plan.parts {
            match &part.realised_as {
                KdePartRealisation::Unreadable(planned) => {
                    unreadable = Some(KdeUnreadable::new(ui, shell.wording, planned, &column, actions)?);
                }
                KdePartRealisation::InDoubt(planned) => in_doubt = Some(KdeInDoubt::new(ui, shell.wording, planned, &column)?),
                _ => {}
            }
        }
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
                | KdePartRealisation::NotRealisedHere => {}
                KdePartRealisation::Breadcrumb
                | KdePartRealisation::FilterBar { .. }
                | KdePartRealisation::InfoPanel { .. }
                | KdePartRealisation::FormRows
                | KdePartRealisation::MessageWidget(_)
                | KdePartRealisation::HandWritten => report_not_written(format_args!("the part `{}` of the scene `{}`", part.part.0, plan.scene.0)),
            }
        }
        Ok(Self { widget, plan, contents, placeholders, unreadable, in_doubt, document: Cell::default(), collection: RefCell::default() })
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

        let planned = self.plan.parts.iter().find_map(|part| match &part.realised_as {
            KdePartRealisation::TreeView(plan) => Some(plan),
            _ => None,
        });
        let Some(plan) = planned else { return Ok(()) };
        let Some(declaration) = shell.definition.collections.iter().find(|declared| declared.id == plan.collection) else {
            report(format_args!("the plan lists the collection `{}`, which is not declared; nothing is listed. Regenerate the plan.", plan.collection.0));
            return Ok(());
        };
        let parts = KdeCollectionAdapterParts { store: shell.store.clone(), document, declaration, plan, phrases: shell.wording.phrases };
        let adapter = KdeCollectionAdapter::new(ui, parts, |view| self.contents.add_page(ui, view))?;
        if let Some(menu) = &plan.context_menu {
            offer_context_menu(ui, shell, &adapter, document, menu)?;
        }
        *self.collection.borrow_mut() = Some(Rc::new(adapter));
        Ok(())
    }

    /// Its buttons do what the window with these actions does, and nothing for the window it was
    /// in, whose actions go with that one. [`show`](Self::show) it afterwards.
    pub(crate) fn moved_to(&self, ui: KdeUiThread, actions: &Actions) -> Result<(), KdeQtObjectGone> {
        if let Some(unreadable) = &self.unreadable {
            unreadable.offer_actions_of(ui, actions)?;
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

    /// The first half of a turn: the rows. Not for a list that was made in this turn.
    pub(crate) fn apply(&self, ui: KdeUiThread, store: &Store, turn: &StoreTurn) -> Result<(), KdeQtObjectGone> {
        self.collection().map_or(Ok(()), |collection| collection.apply(ui, store, turn))
    }

    /// The keyboard goes to the document's list, so that arrow keys and Ctrl+A work
    /// without a click first. Once it is shown: Qt gives nothing hidden the focus.
    pub(crate) fn focus_content(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.collection().map_or(Ok(()), |collection| collection.view().set_focus(ui))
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
            (Some(placeholder), _) => self.contents.show_page(ui, &placeholder.widget)?,
            (None, Some(collection)) => self.contents.show_page(ui, collection.view())?,
            // The plan has nothing for a window without a document.
            (None, None) => {}
        }
        if let Some(in_doubt) = &self.in_doubt {
            in_doubt.show(ui, view, shown)?;
        }
        match &self.unreadable {
            Some(unreadable) => unreadable.show(ui, view, shown),
            None => Ok(()),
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
    actions: &Actions,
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
