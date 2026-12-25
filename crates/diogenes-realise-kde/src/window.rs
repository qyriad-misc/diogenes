//! The window of a scene, with a document or without (0002 D5; 0004 D1).

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use diogenes_kde_toolkit::{
    KdeActionCollectionMethods, KdeColumnMethods, KdeMainWindowMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeStackedWidgetMethods,
    KdeStandardWindowOptions, KdeTreeViewMethods, KdeUiThread, KdeWidgetMethods, KdeXmlGuiWindowMethods, lay_out_as_column, new_action_button,
    new_centred_label, new_centred_title, new_picture, new_stacked_widget, new_widget, new_xml_gui_window, qt,
};
use diogenes_plan::kde::{KdeActionEffect, KdePartRealisation, KdeSetupGuiOptions, KdeWelcomePagePlan, KdeWindowFrame, KdeWindowPlan, KdeXmlGuiPlan};
use diogenes_plan::PlanPlaceholderCondition;
use diogenes_store::{DocumentId, DocumentLocation, Intent, Store, StoreTurn, StoreView, legible_text};
use diogenes_ui_model::{CollectionId, Observable};

use crate::actions::{KdeWindowActions, make_catalog_actions};
use crate::collection::{KdeCollectionAdapter, KdeCollectionAdapterParts};
use crate::failure::{KdeInDoubt, KdeUnreadable};
use crate::menu_bar;
use crate::shell::KdeShell;
use crate::wording::{report, report_not_written};

/// The picture on a page that stands in for content: `KIconLoader::SizeEnormous`, as Ark's
/// welcome page has it (`app/welcomeview/welcomeview.cpp`, 26.12.0). `KdeWelcomePagePlan`
/// says which picture, and "as Ark's" of the rest.
const PICTURE_EXTENT: i32 = 128;

/// A `KXmlGuiWindow`: its menus and toolbars are KXmlGui's, and its central widget holds
/// the document's list or what stands in for it.
///
/// It begins without a document, and never goes back to that: when its document leaves the store,
/// it closes, unless another takes that one's place in the same turn.
#[derive(Debug)]
pub(crate) struct KdeSceneWindow {
    pub(crate) widget: KdeQtParented<qt::KXmlGuiWindow>,
    plan: &'static KdeWindowPlan,
    actions: KdeWindowActions,
    pages: KdeQtParented<qt::QStackedWidget>,
    /// What stands in for the content, and when, in the plan's order.
    placeholders: Vec<(PlanPlaceholderCondition, KdeQtParented<qt::QWidget>)>,
    unreadable: Option<KdeUnreadable>,
    in_doubt: Option<KdeInDoubt>,
    document: Rc<Cell<Option<DocumentId>>>,
    /// The document's list. There is one as long as there is a document.
    collection: RefCell<Option<Rc<KdeCollectionAdapter>>>,
}

impl KdeSceneWindow {
    /// An empty window, not yet shown.
    ///
    /// # Errors
    ///
    /// If Qt has deleted it already, which nothing here makes it do.
    pub(crate) fn new(ui: KdeUiThread, shell: &KdeShell, plan: &'static KdeWindowPlan, view: StoreView<'_>) -> Result<Self, KdeQtObjectGone> {
        let widget = new_xml_gui_window(ui);
        let document: Rc<Cell<Option<DocumentId>>> = Rc::default();
        Self::ask_the_store_before_closing(ui, shell, &widget, &document)?;

        let collection = widget.action_collection(ui)?;
        let actions = KdeWindowActions::make(ui, shell, &collection, &document, view)?;
        let (weak, of_window, window) = (shell.weak(), Rc::clone(&document), widget.clone());
        let for_the_menu_bar = make_catalog_actions(ui, shell, &collection, move |ui, effect| {
            if let Some(shell) = weak.upgrade() {
                shell.carry_out_effect(ui, effect, Some(&window), of_window.get());
            }
        })?;

        let content = widget.set_central_widget(ui, new_widget(ui))?;
        let column = lay_out_as_column(ui, &content)?;
        column.set_seamless(ui)?;
        // Above the pages, wherever in the plan it is.
        let (mut unreadable, mut in_doubt) = (None, None);
        for part in &*plan.parts {
            match &part.realised_as {
                KdePartRealisation::Unreadable(planned) => {
                    unreadable = Some(KdeUnreadable::new(ui, shell.wording, planned, &column, &collection)?);
                }
                KdePartRealisation::InDoubt(planned) => in_doubt = Some(KdeInDoubt::new(ui, shell.wording, planned, &column)?),
                _ => {}
            }
        }
        let pages = column.add_row(ui, new_stacked_widget(ui), 1, KdeRowFill::FullWidth)?;
        let mut placeholders = Vec::new();
        for part in &*plan.parts {
            match &part.realised_as {
                KdePartRealisation::WelcomePage(page) => {
                    let built = pages.add_page(ui, new_widget(ui))?;
                    fill_page(ui, shell, page, &built, &collection)?;
                    placeholders.push((page.shown_when, built));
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

        match &plan.frame {
            KdeWindowFrame::XmlGuiWindow(gui) => {
                let size = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
                widget.setup_gui_sized(ui, (size(plan.default_width), size(plan.default_height)), options(gui.setup_gui), &gui.xml_file)?;
                menu_bar::join(ui, &widget, gui, for_the_menu_bar)?;
                Self::compare_with_the_plan(ui, shell, gui, &collection)?;
            }
            KdeWindowFrame::Dialog { .. } => report_not_written(format_args!("the scene `{}` as a dialog", plan.scene.0)),
        }
        Ok(Self { widget, plan, actions, pages, placeholders, unreadable, in_doubt, document, collection: RefCell::default() })
    }

    /// However it is asked for (the button, Close, Quit, the compositor, the end of the
    /// session), closing goes one way: the store is asked to close the document, and the
    /// window goes when that has gone (0006 D4, row 6). That is mostly at once, and else in
    /// the turn that finds it gone. A window without a document has nobody to ask.
    fn ask_the_store_before_closing(
        ui: KdeUiThread,
        shell: &KdeShell,
        widget: &KdeQtParented<qt::KXmlGuiWindow>,
        document: &Rc<Cell<Option<DocumentId>>>,
    ) -> Result<(), KdeQtObjectGone> {
        let (weak, of_window) = (shell.weak(), Rc::clone(document));
        widget.on_close_asked(ui, move |_ui| {
            let Some(shell) = weak.upgrade() else { return true };
            // One intent for all the window's documents, of which there is one until there are
            // tabs. The question before several close goes before it (0021 item 5, note 3).
            if let Some(document) = of_window.get() {
                shell.store.dispatch(Intent::CloseRequested { documents: vec![document] });
                if shell.store.with(|store| store.view().location(document).is_some()) {
                    return false;
                }
            }
            shell.forget(&of_window);
            true
        })
    }

    /// Whether KDE has made the actions the plan leaves to it (0018, "Consequences").
    fn compare_with_the_plan(
        ui: KdeUiThread,
        shell: &KdeShell,
        gui: &KdeXmlGuiPlan,
        collection: &KdeQtParented<qt::KActionCollection>,
    ) -> Result<(), KdeQtObjectGone> {
        let there = collection.action_names(ui)?;
        let planned: Vec<&str> =
            shell.plan.actions.iter().map(|action| &*action.name.0).chain(shell.plan.catalog_actions.iter().map(|action| &*action.name.0)).collect();
        for missing in planned.iter().filter(|name| !there.iter().any(|known| known == *name)) {
            report(format_args!("the plan has an action `{missing}`, and the window has none after `setupGUI` with `{}`", gui.xml_file));
        }
        for unplanned in there.iter().filter(|name| !planned.contains(&name.as_str())) {
            report(format_args!("the window has an action `{unplanned}` that the plan does not know of; this KDE Frameworks may be newer than its rules"));
        }
        Ok(())
    }

    pub(crate) fn document(&self) -> Option<DocumentId> {
        self.document.get()
    }

    pub(crate) fn is_of(&self, document: &Rc<Cell<Option<DocumentId>>>) -> bool {
        Rc::ptr_eq(&self.document, document)
    }

    /// Its document has left the store.
    pub(crate) fn close_after_its_document(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.document.set(None);
        self.widget.close(ui).map(drop)
    }

    /// Gives the window its document: an empty one, or one whose document is given up for this
    /// one.
    pub(crate) fn take_document(&self, ui: KdeUiThread, shell: &KdeShell, document: DocumentId) -> Result<(), KdeQtObjectGone> {
        self.document.set(Some(document));
        if let Some(before) = self.collection.take() {
            // The view first: its model goes with the adapter.
            self.pages.remove_page(ui, before.view())?;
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
        let adapter = KdeCollectionAdapter::new(ui, parts, |view| self.pages.add_page(ui, view))?;
        *self.collection.borrow_mut() = Some(Rc::new(adapter));
        Ok(())
    }

    /// Cloned out, so that nothing is borrowed while Qt calls back.
    fn collection(&self) -> Option<Rc<KdeCollectionAdapter>> {
        self.collection.borrow().clone()
    }

    pub(crate) fn select_all(&self, ui: KdeUiThread, collection: CollectionId) -> Result<(), KdeQtObjectGone> {
        let shown = self.plan.parts.iter().any(|part| matches!(&part.realised_as, KdePartRealisation::TreeView(plan) if plan.collection == collection));
        match self.collection().filter(|_| shown) {
            Some(adapter) => adapter.view().select_all(ui),
            None => Ok(()),
        }
    }

    /// The first half of a turn: the rows, unless the list has been made in this turn, and which
    /// actions can be used.
    pub(crate) fn apply(&self, ui: KdeUiThread, store: &Store, turn: &StoreTurn, lists_already: bool) -> Result<(), KdeQtObjectGone> {
        if let Some(collection) = self.collection().filter(|_| !lists_already) {
            collection.apply(ui, store, turn)?;
        }
        self.actions.apply(ui, store.view(), self.document.get(), &turn.changed)
    }

    /// The keyboard goes to the document's list, so that arrow keys and Ctrl+A work
    /// without a click first. Once it is shown: Qt gives nothing hidden the focus.
    pub(crate) fn focus_content(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.collection().map_or(Ok(()), |collection| collection.view().set_focus(ui))
    }

    /// Everything that is compared and not announced: title, content, failure.
    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let shown = self.document.get();
        let name = shown.and_then(|document| view.location(document)).and_then(name_of);
        self.widget.set_caption(ui, &legible_text(&name.unwrap_or_default()))?;

        let holds = |condition: PlanPlaceholderCondition| match condition {
            PlanPlaceholderCondition::NoDocument => shown.is_none(),
            PlanPlaceholderCondition::While(observable) => view.get(Observable::new(observable), shown),
        };
        let placeholder = self.placeholders.iter().find(|(shown_when, _)| holds(*shown_when)).map(|(_, page)| page);
        match (placeholder, self.collection()) {
            (Some(page), _) => self.pages.show_page(ui, page)?,
            (None, Some(collection)) => self.pages.show_page(ui, collection.view())?,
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
}

const fn options(planned: KdeSetupGuiOptions) -> KdeStandardWindowOptions {
    let KdeSetupGuiOptions { tool_bar, keys, status_bar, save, create } = planned;
    KdeStandardWindowOptions::NONE
        .with(tool_bar, KdeStandardWindowOptions::TOOL_BAR)
        .with(keys, KdeStandardWindowOptions::KEYS)
        .with(status_bar, KdeStandardWindowOptions::STATUS_BAR)
        .with(save, KdeStandardWindowOptions::SAVE)
        .with(create, KdeStandardWindowOptions::CREATE)
}

/// Picture, heading, text and button, one below the other in the middle.
fn fill_page(
    ui: KdeUiThread,
    shell: &KdeShell,
    plan: &KdeWelcomePagePlan,
    page: &KdeQtParented<qt::QWidget>,
    actions: &KdeQtParented<qt::KActionCollection>,
) -> Result<(), KdeQtObjectGone> {
    let column = lay_out_as_column(ui, page)?;
    column.add_empty(ui, 1)?;
    column.add_row(ui, new_picture(ui, &plan.icon.0, PICTURE_EXTENT), 0, KdeRowFill::FullWidth)?;
    column.add_row(ui, new_centred_title(ui, &shell.wording.plain(&plan.heading)), 0, KdeRowFill::FullWidth)?;
    if let Some(explanation) = &plan.explanation {
        column.add_row(ui, new_centred_label(ui, &shell.wording.message(explanation)), 0, KdeRowFill::FullWidth)?;
    }
    if let Some(name) = &plan.button {
        match actions.action(ui, &name.0)? {
            Some(action) => {
                column.add_row(ui, new_action_button(ui, &action)?, 0, KdeRowFill::Centred)?;
            }
            None => report(format_args!("a page is to have a button for `{}`, and the window has no such action", name.0)),
        }
    }
    column.add_empty(ui, 1)
}

/// What a person calls the document. `None` for one inside another archive, whose temporary
/// file must not be shown (0006 D1.2) and whose name the store does not say.
fn name_of(location: &DocumentLocation) -> Option<String> {
    match location {
        DocumentLocation::File(path) => Some(path.file_name().map_or_else(|| path.to_string_lossy(), |name| Path::new(name).to_string_lossy()).into_owned()),
        DocumentLocation::Nested { .. } => None,
    }
}

impl KdeShell {
    /// Does what a node of the plan says an action makes the toolkit do, in `window`.
    pub(crate) fn carry_out_effect(
        &self,
        ui: KdeUiThread,
        effect: KdeActionEffect,
        window: Option<&KdeQtParented<qt::KXmlGuiWindow>>,
        document: Option<DocumentId>,
    ) {
        match effect {
            KdeActionEffect::StoreOnly | KdeActionEffect::FrameworkHandles | KdeActionEffect::OfferRecentDocuments => {}
            // The same `closeEvent` as from the title bar, and so the same `CloseRequested`
            // (`ask_the_store_before_closing`).
            KdeActionEffect::CloseWindow => {
                if let Some(window) = window {
                    let _ = window.close(ui); // Gone: then it has closed.
                }
            }
            KdeActionEffect::Quit => self.quit(),
            KdeActionEffect::SelectAll(collection) => {
                if let Some(window) = document.and_then(|document| self.window_of(document)) {
                    let _ = window.select_all(ui, collection); // Gone: as above.
                }
            }
            KdeActionEffect::ShowConfigDialog => report_not_written("a settings dialog"),
            KdeActionEffect::ShowWindow(scene) => report_not_written(format_args!("the window of the scene `{}`", scene.0)),
            KdeActionEffect::ShowFilterBar(part) => report_not_written(format_args!("the filter bar `{}`", part.0)),
        }
    }
}
