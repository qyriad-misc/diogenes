//! The window of a scene, and the pages in it, each with a document or without
//! (0002 D5; 0004 D1; 0021 items 2, 4 and 5).

use std::cell::RefCell;
use std::rc::Rc;

use diogenes_kde_toolkit::{
    KdeActionCollectionMethods, KdeMainWindowMethods, KdeQtObjectGone, KdeQtParented, KdeStandardWindowOptions, KdeTabWidgetMethods, KdeUiThread,
    KdeWidgetMethods, KdeXmlGuiWindowMethods, new_tab_widget, new_xml_gui_window, qt,
};
use diogenes_plan::PlacedIn;
use diogenes_plan::kde::{KdeActionEffect, KdeSetupGuiOptions, KdeWindowFrame, KdeWindowPlan, KdeXmlGuiPlan};
use diogenes_store::{DocumentId, Intent, Store, StoreTurn, StoreView};

use crate::actions::{KdeWindowActions, make_catalog_actions};
use crate::menu_bar;
use crate::page::{KdePage, KdePageTitle};
use crate::shell::KdeShell;
use crate::wording::{report, report_not_written};

/// Which window: for the handlers that Qt keeps, and for the shell. No two have the same,
/// closed ones included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KdeWindowNumber(pub(crate) u64);

/// A `KXmlGuiWindow`: its menus and toolbars are KXmlGui's, and its central widget holds
/// its pages, each with a tab.
///
/// Its title and its actions are about the document of the page that is shown, the current one.
/// Nothing else about a document is the window's: look it up through the page.
///
/// It has always one page, which is without a document in an empty window. It never goes back to
/// that: when its last document leaves the store, it closes, unless another takes that one's
/// place in the same turn.
#[derive(Debug)]
pub(crate) struct KdeSceneWindow {
    pub(crate) number: KdeWindowNumber,
    pub(crate) widget: KdeQtParented<qt::KXmlGuiWindow>,
    plan: &'static KdeWindowPlan,
    collection: KdeQtParented<qt::KActionCollection>,
    actions: KdeWindowActions,
    pub(crate) tabs: KdeQtParented<qt::QTabWidget>,
    /// In the order they came in. The user may have the tabs in another.
    pages: RefCell<Vec<KdeTab>>,
}

/// A page, and what its tab says now.
#[derive(Debug, Clone)]
struct KdeTab {
    page: Rc<KdePage>,
    says: Rc<RefCell<KdePageTitle>>,
}

impl KdeTab {
    fn new(page: Rc<KdePage>) -> Self {
        Self { page, says: Rc::default() }
    }
}

impl KdeSceneWindow {
    /// An empty window, not yet shown.
    ///
    /// # Errors
    ///
    /// If Qt has deleted it already, which nothing here makes it do.
    pub(crate) fn new(ui: KdeUiThread, shell: &KdeShell, number: KdeWindowNumber, plan: &'static KdeWindowPlan, view: StoreView<'_>) -> Result<Self, KdeQtObjectGone> {
        let widget = new_xml_gui_window(ui);
        Self::ask_the_store_before_closing(ui, shell, &widget, number)?;

        let collection = widget.action_collection(ui)?;
        let actions = KdeWindowActions::make(ui, shell, &collection, number, view)?;
        let weak = shell.weak();
        let for_the_menu_bar = make_catalog_actions(ui, shell, &collection, move |ui, effect| {
            if let Some(shell) = weak.upgrade() {
                let window = shell.window(number);
                let document = window.as_ref().and_then(|window| window.current_document(ui));
                shell.carry_out_effect(ui, effect, window.as_ref(), document);
            }
        })?;

        let tabs = widget.set_central_widget(ui, new_tab_widget(ui))?;
        // What `KdeHousing` says of every one.
        tabs.set_document_mode(ui, true)?;
        tabs.set_tab_bar_auto_hide(ui, true)?;
        tabs.set_movable(ui, true)?;
        tabs.set_tabs_closable(ui, true)?;
        let empty = KdePage::new(ui, shell, plan, &collection, |page| tabs.add_tab(ui, page))?;
        Self::listen_to_tabs(ui, shell, &tabs, number)?;

        match &plan.frame {
            KdeWindowFrame::XmlGuiWindow(gui) => {
                let size = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
                widget.setup_gui_sized(ui, (size(plan.default_width), size(plan.default_height)), options(gui.setup_gui), &gui.xml_file)?;
                menu_bar::join(ui, &widget, gui, for_the_menu_bar)?;
                Self::compare_with_the_plan(ui, shell, gui, &collection)?;
            }
            KdeWindowFrame::Dialog { .. } => report_not_written(format_args!("the scene `{}` as a dialog", plan.scene.0)),
        }
        Ok(Self { number, widget, plan, collection, actions, tabs, pages: RefCell::new(vec![KdeTab::new(Rc::new(empty))]) })
    }

    /// However it is asked for (the button, Close with one tab, Quit, the compositor, the end of
    /// the session), closing goes one way: the store is asked to close every document of the
    /// window at once, and the window goes when they have gone (0006 D4, row 6). That is mostly
    /// at once, and else in the turn that finds them gone. A window without a document has nobody
    /// to ask.
    fn ask_the_store_before_closing(
        ui: KdeUiThread,
        shell: &KdeShell,
        widget: &KdeQtParented<qt::KXmlGuiWindow>,
        number: KdeWindowNumber,
    ) -> Result<(), KdeQtObjectGone> {
        let weak = shell.weak();
        widget.on_close_asked(ui, move |ui| {
            let Some((shell, window)) = weak.upgrade().and_then(|shell| shell.window(number).map(|window| (shell, window))) else { return true };
            // One intent for all of them. The question before several close goes before it
            // (0021 item 5, note 3).
            let documents = window.documents(ui);
            if !documents.is_empty() {
                shell.store.dispatch(Intent::CloseRequested { documents: documents.clone() });
                if shell.store.with(|store| documents.iter().any(|document| store.view().location(*document).is_some())) {
                    return false;
                }
            }
            shell.forget(&window);
            true
        })
    }

    fn listen_to_tabs(ui: KdeUiThread, shell: &KdeShell, tabs: &KdeQtParented<qt::QTabWidget>, number: KdeWindowNumber) -> Result<(), KdeQtObjectGone> {
        let weak = shell.weak();
        tabs.on_current_tab_changed(ui, move |ui| {
            // No turn need follow: which tab is shown is the window's to know.
            if let Some(shell) = weak.upgrade()
                && let Some(window) = shell.window(number)
            {
                let _ = shell.store.with(|store| window.be_about_the_current_page(ui, store.view())); // Gone: it is closing.
            }
        })?;
        let weak = shell.weak();
        tabs.on_tab_close_asked(ui, move |ui, tab| {
            if let Some(shell) = weak.upgrade()
                && let Some(document) = shell.window(number).and_then(|window| window.page_at(ui, tab)).and_then(|page| page.document())
            {
                shell.store.dispatch(Intent::CloseRequested { documents: vec![document] });
            }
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

    // ---- its pages --------------------------------------------------------

    /// Cloned out, so that nothing is borrowed while Qt calls back.
    fn tabs_in_order(&self, ui: KdeUiThread) -> Vec<KdeTab> {
        let mut pages = self.pages.borrow().clone();
        // Gone: then no order is right.
        pages.sort_by_key(|tab| self.tabs.tab_of(ui, &tab.page.widget).ok().flatten());
        pages
    }

    /// In the order of their tabs.
    pub(crate) fn pages(&self, ui: KdeUiThread) -> Vec<Rc<KdePage>> {
        self.tabs_in_order(ui).into_iter().map(|tab| tab.page).collect()
    }

    /// In the order of their tabs. None: the window is empty.
    pub(crate) fn documents(&self, ui: KdeUiThread) -> Vec<DocumentId> {
        self.pages(ui).iter().filter_map(|page| page.document()).collect()
    }

    pub(crate) fn page_of(&self, document: DocumentId) -> Option<Rc<KdePage>> {
        self.pages.borrow().iter().find(|tab| tab.page.document() == Some(document)).map(|tab| Rc::clone(&tab.page))
    }

    fn page_at(&self, ui: KdeUiThread, tab: usize) -> Option<Rc<KdePage>> {
        let is_there = |page: &KdePage| self.tabs.tab_of(ui, &page.widget) == Ok(Some(tab));
        self.pages.borrow().iter().find(|tab| is_there(&tab.page)).map(|tab| Rc::clone(&tab.page))
    }

    /// The one that is shown, and that the window is about.
    pub(crate) fn current_page(&self, ui: KdeUiThread) -> Option<Rc<KdePage>> {
        self.page_at(ui, self.tabs.current_tab(ui).ok()??)
    }

    pub(crate) fn current_document(&self, ui: KdeUiThread) -> Option<DocumentId> {
        self.current_page(ui)?.document()
    }

    pub(crate) fn show_page(&self, ui: KdeUiThread, page: &KdePage) -> Result<(), KdeQtObjectGone> {
        match self.tabs.tab_of(ui, &page.widget)? {
            Some(tab) => self.tabs.show_tab(ui, tab),
            None => Ok(()),
        }
    }

    /// Gives the window a document where [`place_document`](diogenes_plan::place_document) says,
    /// and shows it.
    pub(crate) fn take_document(&self, ui: KdeUiThread, shell: &KdeShell, document: DocumentId, place: PlacedIn<DocumentId>) -> Result<Rc<KdePage>, KdeQtObjectGone> {
        let there_already = match place {
            PlacedIn::InsteadOf { document, .. } => self.page_of(document),
            PlacedIn::Empty { .. } | PlacedIn::NewWindow => self.current_page(ui),
            PlacedIn::AddedTo { .. } => None,
        };
        let page = match there_already {
            Some(page) => page,
            None => {
                let page = Rc::new(KdePage::new(ui, shell, self.plan, &self.collection, |page| self.tabs.add_tab(ui, page))?);
                self.pages.borrow_mut().push(KdeTab::new(Rc::clone(&page)));
                page
            }
        };
        page.take_document(ui, shell, document)?;
        self.show_page(ui, &page)?;
        Ok(page)
    }

    /// Lets go of the documents that have left the store: their tabs, and with the last the
    /// window.
    pub(crate) fn let_go(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let has_left = |tab: &KdeTab| tab.page.document().is_some_and(|document| view.location(document).is_none());
        let pages = self.pages.borrow().clone();
        if !pages.iter().any(has_left) {
            return Ok(());
        }
        if pages.iter().all(has_left) {
            pages.iter().for_each(|tab| tab.page.give_document_up());
            return self.widget.close(ui).map(drop);
        }
        self.pages.borrow_mut().retain(|tab| !has_left(tab));
        for left in pages.iter().filter(|tab| has_left(tab)) {
            self.tabs.remove_tab(ui, &left.page.widget)?;
        }
        Ok(())
    }

    // ---- a turn -----------------------------------------------------------

    /// The first half of a turn: the rows, unless a page has got its list in this turn, and which
    /// actions can be used.
    pub(crate) fn apply(&self, ui: KdeUiThread, store: &Store, turn: &StoreTurn, list_already: &[Rc<KdePage>]) -> Result<(), KdeQtObjectGone> {
        for page in self.pages(ui) {
            // What a list that was made just now shows is of now, and the turn is of before.
            if !list_already.iter().any(|other| Rc::ptr_eq(other, &page)) {
                page.apply(ui, store, turn)?;
            }
        }
        self.actions.apply(ui, store.view(), self.current_document(ui), Some(&turn.changed))
    }

    /// Everything that is compared and not announced: the pages, their tabs, the title.
    pub(crate) fn show(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        for KdeTab { page, says } in self.tabs_in_order(ui) {
            page.show(ui, view)?;
            let title = page.title(view);
            if *says.borrow() != title
                && let Some(tab) = self.tabs.tab_of(ui, &page.widget)?
            {
                self.tabs.set_tab_text(ui, tab, &title.name)?;
                self.tabs.set_tab_tool_tip(ui, tab, &title.location)?;
                *says.borrow_mut() = title;
            }
        }
        self.be_about_the_current_page(ui, view)
    }

    /// What of the window follows which page is shown.
    fn be_about_the_current_page(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let page = self.current_page(ui);
        self.widget.set_caption(ui, &page.as_ref().map(|page| page.title(view)).unwrap_or_default().name)?;
        self.actions.apply(ui, view, page.and_then(|page| page.document()), None)
    }

    /// See [`KdePage::focus_content`].
    pub(crate) fn focus_content(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.current_page(ui).map_or(Ok(()), |page| page.focus_content(ui))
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

impl KdeShell {
    /// Does what a node of the plan says an action makes the toolkit do, in `window`.
    pub(crate) fn carry_out_effect(&self, ui: KdeUiThread, effect: KdeActionEffect, window: Option<&Rc<KdeSceneWindow>>, document: Option<DocumentId>) {
        match effect {
            KdeActionEffect::StoreOnly | KdeActionEffect::FrameworkHandles | KdeActionEffect::OfferRecentDocuments => {}
            // The same `closeEvent` as from the title bar, and so the same `CloseRequested`
            // (`ask_the_store_before_closing`).
            KdeActionEffect::CloseWindow => {
                if let Some(window) = window {
                    let _ = window.widget.close(ui); // Gone: then it has closed.
                }
            }
            KdeActionEffect::Quit => self.quit(),
            KdeActionEffect::SelectAll(collection) => {
                let page = document.and_then(|document| self.window_of(document)?.page_of(document));
                if let Some(page) = page {
                    let _ = page.select_all(ui, collection); // Gone: as above.
                }
            }
            KdeActionEffect::ShowConfigDialog => report_not_written("a settings dialog"),
            KdeActionEffect::ShowWindow(scene) => report_not_written(format_args!("the window of the scene `{}`", scene.0)),
            KdeActionEffect::ShowFilterBar(part) => report_not_written(format_args!("the filter bar `{}`", part.0)),
        }
    }
}
