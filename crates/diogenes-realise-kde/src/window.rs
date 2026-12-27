//! The window of a scene, and the pages in it, each with a document or without
//! (0002 D5; 0004 D1; 0021 items 2, 4 and 5).
//!
//! What a window shows that is about none of its pages in particular, the jobs of them all, is
//! below its tabs and not in a page.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use diogenes_kde_toolkit::{
    KdeActionCollectionMethods, KdeActionMethods, KdeApplication, KdeColumnMethods, KdeDialogMethods, KdeGuiItemOf, KdeMainWindowMethods, KdeMenuMethods,
    KdeMessageDialogAnswer, KdeMessageDialogButtons, KdeMessageDialogKind, KdeMessageDialogMethods, KdeMessageDialogReturn, KdeQtObjectGone, KdeQtParented, KdeRowFill,
    KdeScreenPlace, KdeStandardWindowOptions, KdeTabWidgetMethods, KdeUiThread, KdeWidgetMethods, KdeXmlGuiWindowMethods, is_still_to_be_asked,
    lay_out_as_column, never_ask_again, new_menu, new_message_dialog, new_tab_widget, new_widget, new_xml_gui_window, qt,
};
use diogenes_plan::PlacedIn;
use diogenes_plan::kde::{
    KdeActionEffect, KdeBeforeClosingSeveral, KdeCloseSeveralPlan, KdeHousing, KdeSetupGuiOptions, KdeTabCommand, KdeTabNamesPlan, KdeTextElide, KdeTreeViewPlan, KdeWindowFrame, KdeWindowPlan,
    KdeXmlGuiPlan,
};
use diogenes_store::{DocumentId, Intent, Store, StoreTurn, StoreView};

use crate::actions::{KdeActionsOnTabs, KdeWindowActions, make_catalog_actions};
use crate::collection::{KdeCollectionAdapter, elide};
use crate::column_commands::KdeColumnActions;
use crate::facts::KdeInfoPanel;
use crate::job::KdeJobRows;
use crate::menu_bar;
use crate::page::{KdePage, KdePageTitle, planned_list};
use crate::prompt::message_box::KdeButtonWords;
use crate::shell::KdeShell;
use crate::wording::{KdeWording, report, report_not_written};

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
    /// What is said that is about none of the tabs.
    pub(crate) above_the_tabs: KdeQtParented<qt::QVBoxLayout>,
    pub(crate) tabs: KdeQtParented<qt::QTabWidget>,
    on_tabs: KdeActionsOnTabs,
    /// In the order they came in. The user may have the tabs in another.
    pages: RefCell<Vec<KdeTab>>,
    /// What asks whether to close with several tabs, while it does.
    question: RefCell<Option<KdeQtParented<qt::KMessageDialog>>>,
    tab_menu: RefCell<Option<KdeQtParented<qt::QMenu>>>,
    /// That has been answered, or nobody is to be asked: it is closing.
    may_close: Cell<bool>,
    /// What there is to do with the columns of the current page's list.
    pub(crate) columns: KdeColumnActions,
    /// At its side, about the current page.
    pub(crate) panel: Option<KdeInfoPanel>,
    /// The jobs of its documents.
    pub(crate) jobs: KdeJobRows,
    /// The action that is the button on its toolbar.
    pub(crate) hamburger_menu: Option<KdeQtParented<qt::KHamburgerMenu>>,
    /// The context menu that begins with it.
    pub(crate) led_menu: RefCell<Option<KdeQtParented<qt::QMenu>>>,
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
        // Before `setupGUI`, which finds in the window's state whether it is there.
        let panel = KdeInfoPanel::new(ui, shell, plan, &widget, number)?;
        let weak = shell.weak();
        let (for_the_menu_bar, on_tabs, columns) = make_catalog_actions(ui, shell, &collection, panel.as_ref().map(|panel| &panel.panel), move |ui, effect| {
            if let Some(shell) = weak.upgrade() {
                let window = shell.window(number);
                let document = window.as_ref().and_then(|window| window.current_document(ui));
                shell.carry_out_effect(ui, effect, window.as_ref(), document);
            }
        })?;

        let area = widget.set_central_widget(ui, new_widget(ui))?;
        let column = lay_out_as_column(ui, &area)?;
        column.set_seamless(ui)?;
        let above = column.add_row(ui, new_widget(ui), 0, KdeRowFill::FullWidth)?;
        let above_the_tabs = lay_out_as_column(ui, &above)?;
        above_the_tabs.set_seamless(ui)?;
        let tabs = column.add_row(ui, new_tab_widget(ui), 1, KdeRowFill::FullWidth)?;
        // After the area it has its rows in (`new_window_job_tracker`).
        let jobs = KdeJobRows::new(ui, &widget, column)?;
        let hamburger_menu = for_the_menu_bar.hamburger_menu.clone();
        // What `KdeTabsPlan` says of every one. A window for one document has one tab, and so
        // no bar.
        tabs.set_document_mode(ui, true)?;
        tabs.set_tab_bar_auto_hide(ui, true)?;
        tabs.let_tab_go_past_a_hidden_bar(ui)?;
        tabs.set_movable(ui, true)?;
        tabs.set_tabs_closable(ui, true)?;
        if let Some(names) = tab_names(plan) {
            tabs.set_tab_elide(ui, elide(names.elides))?;
            if !names.have_access_keys {
                tabs.give_tabs_no_access_keys(ui)?;
            }
        }
        let empty = KdePage::new(ui, shell, plan, &collection, |page| tabs.add_tab(ui, page))?;
        Self::listen_to_tabs(ui, shell, &tabs, number)?;

        match &plan.frame {
            KdeWindowFrame::XmlGuiWindow(gui) => {
                let size = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
                widget.setup_gui_sized(ui, (size(plan.default_width), size(plan.default_height)), options(gui.setup_gui), &gui.xml_file)?;
                menu_bar::join(ui, &widget, gui, for_the_menu_bar)?;
                panel.as_ref().map_or(Ok(()), |panel| panel.recall(ui, &widget))?;
                Self::compare_with_the_plan(ui, shell, gui, &collection)?;
            }
            KdeWindowFrame::Dialog { .. } => report_not_written(format_args!("the scene `{}` as a dialog", plan.scene.0)),
        }
        let pages = RefCell::new(vec![KdeTab::new(Rc::new(empty))]);
        Ok(Self { number, widget, plan, collection, actions, above_the_tabs, tabs, on_tabs, pages, question: RefCell::default(), tab_menu: RefCell::default(), may_close: Cell::default(), columns, panel, jobs, hamburger_menu, led_menu: RefCell::default() })
    }

    /// However it is asked for (the button, Close with one tab, Quit, the compositor, the end of
    /// the session), closing goes one way: the store is asked to close every document of the
    /// window at once, and the window goes when they have gone (0006 D4, row 6). That is mostly
    /// at once, and else in the turn that finds them gone. A window without a document has nobody
    /// to ask.
    ///
    /// Before that a person is asked, if there are several tabs (0021 item 5, note 3), and not
    /// because a job runs (0027 item 2). The end of the session waits for nobody.
    fn ask_the_store_before_closing(
        ui: KdeUiThread,
        shell: &KdeShell,
        widget: &KdeQtParented<qt::KXmlGuiWindow>,
        number: KdeWindowNumber,
    ) -> Result<(), KdeQtObjectGone> {
        let weak = shell.weak();
        widget.on_close_asked(ui, move |ui| {
            let Some((shell, window)) = weak.upgrade().and_then(|shell| shell.window(number).map(|window| (shell, window))) else { return true };
            // Those of a page that has not heard yet that its document has gone are nobody's.
            let documents: Vec<_> = window.documents(ui).into_iter().filter(|document| shell.store.with(|store| store.view().location(*document).is_some())).collect();
            let is_unasked = documents.len() > 1 && !window.may_close.get() && !KdeApplication::is_session_ending(ui);
            if is_unasked && window.ask_whether_to_close(ui, &shell) {
                return false;
            }
            // One intent for all of them.
            if !documents.is_empty() {
                shell.store.dispatch(Intent::CloseRequested { documents: documents.clone() });
                if shell.store.with(|store| documents.iter().any(|document| store.view().location(*document).is_some())) {
                    return false;
                }
            }
            shell.forget(ui, &window);
            true
        })
    }

    /// Asks whether to close with several tabs, or has done so already. `false`: nobody is to be
    /// asked.
    fn ask_whether_to_close(&self, ui: KdeUiThread, shell: &KdeShell) -> bool {
        let Some(KdeHousing::Tabs(tabs)) = self.plan.housing.as_ref().map(|planned| &planned.housing) else { return false };
        let KdeBeforeClosingSeveral::Ask(asks) = &tabs.before_closing_several else { return false };
        if self.question().is_some_and(|question| question.bring_to_front(ui).is_ok()) {
            return true;
        }
        if !is_still_to_be_asked(ui, &asks.remembered_as) {
            return false;
        }
        match self.put_question(ui, shell, asks) {
            Ok(question) => {
                *self.question.borrow_mut() = Some(question);
                true
            }
            Err(gone) => {
                report(format_args!("nobody could be asked whether to close several tabs: {gone}"));
                false
            }
        }
    }

    /// As its own button does; or if nobody `is_asked`, whatever tabs it has.
    pub(crate) fn close(&self, ui: KdeUiThread, is_asked: bool) -> Result<(), KdeQtObjectGone> {
        self.may_close.set(!is_asked);
        let closed = self.widget.close(ui);
        self.may_close.set(false);
        closed.map(drop)
    }

    fn put_question(&self, ui: KdeUiThread, shell: &KdeShell, asks: &'static KdeCloseSeveralPlan) -> Result<KdeQtParented<qt::KMessageDialog>, KdeQtObjectGone> {
        let (all, one) = (KdeButtonWords::of(shell.wording, &asks.close_window), KdeButtonWords::of(shell.wording, &asks.close_tab));
        let buttons = KdeMessageDialogButtons { primary: all.item(), secondary: Some(one.item()), cancel: Some(KdeGuiItemOf::KdeCancel) };
        let question = new_message_dialog(ui, Some(&self.widget.upcast()), KdeMessageDialogKind::Question, KdeMessageDialogReturn::GoesAhead, &shell.wording.message(&asks.message), buttons)?;
        question.set_message_caption(ui, &shell.wording.plain(&asks.title))?;
        question.offer_not_to_ask_again(ui, &shell.wording.plain(&asks.do_not_ask_again))?;
        let (weak, number) = (shell.weak(), self.number);
        question.on_answered_or_not_again(ui, move |ui, answer, not_again| {
            let Some((shell, window)) = weak.upgrade().and_then(|shell| shell.window(number).map(|window| (shell, window))) else { return };
            window.question.take();
            if not_again && answer != KdeMessageDialogAnswer::Cancel {
                never_ask_again(ui, &asks.remembered_as);
            }
            match answer {
                KdeMessageDialogAnswer::Primary => {
                    let _ = window.close(ui, false); // Gone: then it has closed.
                }
                KdeMessageDialogAnswer::Secondary => window.close_tab_else_window(ui, &shell),
                KdeMessageDialogAnswer::Cancel => {}
            }
        })?;
        question.open_over_its_parent(ui)?;
        Ok(question)
    }

    /// What it asks before it closes, while it does.
    pub(crate) fn question(&self) -> Option<KdeQtParented<qt::KMessageDialog>> {
        self.question.borrow().clone()
    }

    fn close_tab_else_window(&self, ui: KdeUiThread, shell: &KdeShell) {
        match self.current_document(ui).filter(|_| self.has_several_tabs(ui)) {
            Some(document) => shell.store.dispatch(Intent::CloseRequested { documents: vec![document] }),
            None => {
                let _ = self.widget.close(ui); // Gone: then it has closed.
            }
        }
    }

    fn listen_to_tabs(ui: KdeUiThread, shell: &KdeShell, tabs: &KdeQtParented<qt::QTabWidget>, number: KdeWindowNumber) -> Result<(), KdeQtObjectGone> {
        let weak = shell.weak();
        tabs.on_current_tab_changed(ui, move |ui| {
            // No turn need follow: which tab is shown is the window's to know.
            if let Some(shell) = weak.upgrade()
                && let Some(window) = shell.window(number)
            {
                let _ = shell.store.with(|store| window.be_about_the_current_page(ui, shell.wording, store.view())); // Gone: it is closing.
                if let Some(page) = window.current_page(ui) {
                    let _ = page.came_to_the_front(ui); // Gone: as above.
                }
                shell.watch_facts(ui);
            }
        })?;
        let weak = shell.weak();
        tabs.on_tab_close_asked(ui, move |ui, tab| {
            if let Some(shell) = weak.upgrade()
                && let Some(page) = shell.window(number).and_then(|window| window.page_at(ui, tab))
            {
                shell.close_tab(&page);
            }
        })?;
        let weak = shell.weak();
        tabs.on_tab_menu_asked(ui, move |ui, tab, place| {
            if let Some(shell) = weak.upgrade()
                && let Some(window) = shell.window(number)
                && let Some(page) = window.page_at(ui, tab)
            {
                let _ = window.show_tab_menu(ui, &shell, &page, place); // Gone: it is closing.
            }
        })
    }

    /// The menu of a tab, whichever is shown. Filled each time, for it is about another.
    fn show_tab_menu(&self, ui: KdeUiThread, shell: &KdeShell, page: &Rc<KdePage>, place: KdeScreenPlace) -> Result<(), KdeQtObjectGone> {
        let Some(KdeHousing::Tabs(tabs)) = self.plan.housing.as_ref().map(|planned| &planned.housing) else { return Ok(()) };
        let kept = self.tab_menu.borrow().clone();
        let menu = match kept {
            Some(menu) => menu,
            None => self.tab_menu.borrow_mut().insert(new_menu(ui, &self.widget)?).clone(),
        };
        menu.clear(ui)?;
        for item in &*tabs.tab_menu {
            let action = menu.add_item(ui, &shell.wording.with_mnemonic(&item.label), item.icon.as_ref().map(|icon| &*icon.0))?;
            let (weak, number, page, does) = (shell.weak(), self.number, Rc::downgrade(page), item.does);
            action.on_triggered(ui, move |ui| {
                // Closed or moved while the menu was open: then the menu is about nothing.
                let Some((shell, page)) = weak.upgrade().zip(page.upgrade()) else { return };
                match (does, shell.window(number)) {
                    (KdeTabCommand::Close, _) => shell.close_tab(&page),
                    (KdeTabCommand::Detach, Some(window)) => shell.detach(ui, &window, &page),
                    (KdeTabCommand::Detach, None) => {}
                }
            })?;
        }
        menu.popup(ui, place)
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

    /// The list of the page that is shown, with what the plan says of it.
    pub(crate) fn current_list(&self, ui: KdeUiThread) -> Option<(Rc<KdeCollectionAdapter>, &'static KdeTreeViewPlan)> {
        self.current_page(ui)?.collection().zip(planned_list(self.plan))
    }

    /// Has the actions about columns tell of the list that is shown.
    pub(crate) fn show_columns(&self, ui: KdeUiThread, wording: KdeWording, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let list = self.current_list(ui);
        self.columns.show(ui, wording, view, list.as_ref().map(|(list, plan)| (&**list, *plan)))
    }

    pub(crate) fn has_several_tabs(&self, ui: KdeUiThread) -> bool {
        self.tabs.tab_count(ui).is_ok_and(|count| count > 1)
    }

    /// Has a page of another window as its last, just as it is there. An empty page gives way.
    fn take_page_from(&self, ui: KdeUiThread, other: &Self, page: &Rc<KdePage>) -> Result<(), KdeQtObjectGone> {
        let gives_way: Vec<KdeTab> = self.pages.borrow().iter().filter(|tab| tab.page.document().is_none()).cloned().collect();
        other.pages.borrow_mut().retain(|tab| !Rc::ptr_eq(&tab.page, page));
        self.pages.borrow_mut().push(KdeTab::new(Rc::clone(page)));
        self.tabs.take_tab_from(ui, &other.tabs, &page.widget)?;
        page.moved_to(ui, &self.collection)?;
        for tab in gives_way {
            self.pages.borrow_mut().retain(|other| !Rc::ptr_eq(&other.page, &tab.page));
            self.tabs.remove_tab(ui, &tab.page.widget)?;
        }
        Ok(())
    }

    /// The next tab, or the previous, and after the last the first (`activateNextTab` in
    /// Dolphin's `dolphintabwidget.cpp`).
    fn change_tab(&self, ui: KdeUiThread, forwards: bool) -> Result<(), KdeQtObjectGone> {
        let count = self.tabs.tab_count(ui)?;
        match self.tabs.current_tab(ui)? {
            Some(tab) => self.tabs.show_tab(ui, if forwards { tab + 1 } else { tab + count - 1 } % count),
            None => Ok(()),
        }
    }

    /// Which of the actions on tabs can be used, with this many windows that have a document.
    pub(crate) fn offer_actions_on_tabs(&self, ui: KdeUiThread, windows_with_documents: usize) -> Result<(), KdeQtObjectGone> {
        let has_several_tabs = self.has_several_tabs(ui);
        for (effect, action) in &self.on_tabs {
            action.set_enabled(ui, if *effect == KdeActionEffect::MergeAllWindows { windows_with_documents > 1 } else { has_several_tabs })?;
        }
        Ok(())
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
        if let Some((list, plan)) = page.collection().zip(planned_list(self.plan)) {
            shell.begin_with_kept_columns(ui, &self.widget, &list, plan)?;
        }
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
        if !turn.settings_changed.is_empty() {
            // An action that flips a setting can be used as long as that can be changed.
            self.actions.read_again();
        }
        self.actions.apply(ui, store.view(), self.current_document(ui), Some(&turn.changed))
    }

    /// Everything that is compared and not announced: the pages, their tabs, the title.
    pub(crate) fn show(&self, ui: KdeUiThread, wording: KdeWording, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        for KdeTab { page, says } in self.tabs_in_order(ui) {
            page.show(ui, view)?;
            let title = page.title(view);
            if *says.borrow() != title
                && let Some(tab) = self.tabs.tab_of(ui, &page.widget)?
            {
                self.tabs.set_tab_text(ui, tab, &tab_names(self.plan).map_or(Cow::Borrowed(&*title.name), |names| cut_for_a_tab(&title.name, names)))?;
                self.tabs.set_tab_tool_tip(ui, tab, &title.location)?;
                *says.borrow_mut() = title;
            }
        }
        self.be_about_the_current_page(ui, wording, view)
    }

    /// What of the window follows which page is shown.
    fn be_about_the_current_page(&self, ui: KdeUiThread, wording: KdeWording, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let page = self.current_page(ui);
        self.widget.set_caption(ui, &page.as_ref().map(|page| page.title(view)).unwrap_or_default().name)?;
        self.show_facts(ui, view)?;
        self.show_columns(ui, wording, view)?;
        self.actions.apply(ui, view, page.and_then(|page| page.document()), None)
    }

    pub(crate) fn panel_shown_or_hidden(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        // Without a document it is away whatever anybody wants.
        let panel = self.panel.as_ref().filter(|_| self.current_document(ui).is_some());
        panel.map_or(Ok(()), |panel| panel.shown_or_hidden(ui, &self.widget))
    }

    pub(crate) fn show_facts(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        self.panel.as_ref().map_or(Ok(()), |panel| panel.show(ui, view, self.current_document(ui)))
    }

    /// See [`KdePage::focus_content`].
    pub(crate) fn focus_content(&self, ui: KdeUiThread) -> Result<(), KdeQtObjectGone> {
        self.current_page(ui).map_or(Ok(()), |page| page.focus_content(ui))
    }
}

/// How names stand on the tabs of a window that has any.
fn tab_names(plan: &'static KdeWindowPlan) -> Option<&'static KdeTabNamesPlan> {
    match &plan.housing.as_ref()?.housing {
        KdeHousing::Tabs(tabs) => Some(&tabs.names),
        KdeHousing::OneDocument => None,
    }
}

/// `name`, or if it is longer than the plan has room for, what is left of it and "…".
fn cut_for_a_tab<'a>(name: &'a str, names: &KdeTabNamesPlan) -> Cow<'a, str> {
    let (longest, characters) = (names.longest as usize, name.chars().count());
    if characters <= longest {
        return Cow::Borrowed(name);
    }
    let kept = longest.saturating_sub(1);
    let at_the_end = match names.elides {
        KdeTextElide::Right => 0,
        KdeTextElide::Middle => kept / 2,
    };
    let beginning = name.chars().take(kept - at_the_end);
    Cow::Owned(beginning.chain(['…']).chain(name.chars().skip(characters - at_the_end)).collect())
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

/// What there is to do with tabs and windows of which the store learns nothing (0021 item 3.6).
impl KdeShell {
    /// As the button of its tab does.
    fn close_tab(&self, page: &KdePage) {
        if let Some(document) = page.document() {
            self.store.dispatch(Intent::CloseRequested { documents: vec![document] });
        }
    }

    /// Gives a tab of `window` a window of its own.
    fn detach(&self, ui: KdeUiThread, window: &Rc<KdeSceneWindow>, page: &Rc<KdePage>) {
        if !window.has_several_tabs(ui) || !window.pages(ui).iter().any(|other| Rc::ptr_eq(other, page)) {
            return;
        }
        self.rearrange(ui, |view| {
            let detached = self.add_window(ui, window.plan, view)?;
            detached.take_page_from(ui, window, page)?;
            Ok(detached)
        });
    }

    /// Has the tabs of all other windows in this one, in front to back order, and closes them. One
    /// that is asking or telling something keeps its own: that would go with it.
    fn merge_all_into(&self, ui: KdeUiThread, window: &Rc<KdeSceneWindow>) {
        self.rearrange(ui, |view| {
            for other in self.windows_from_the_front(ui) {
                if Rc::ptr_eq(&other, window) || other.documents(ui).is_empty() || other.question().is_some() || self.is_asking(&other, view) || self.refusals.is_over(&other) {
                    continue;
                }
                for page in other.pages(ui) {
                    window.take_page_from(ui, &other, &page)?;
                }
                other.widget.close(ui)?;
            }
            Ok(Rc::clone(window))
        });
    }

    fn open_empty_window(&self, ui: KdeUiThread) {
        if let Some(plan) = self.planned_window(self.plan.empty_start.window) {
            self.rearrange(ui, |view| self.add_window(ui, plan, view));
        }
    }

    /// Shows what a change of the windows has come to, for no turn follows one. The window that is
    /// answered comes to the front.
    fn rearrange(&self, ui: KdeUiThread, change: impl FnOnce(StoreView<'_>) -> Result<Rc<KdeSceneWindow>, KdeQtObjectGone>) {
        let changed = self.store.with(|store| {
            let front = change(store.view())?;
            self.show_windows(ui, store.view());
            // Which are in the window of their document, wherever that is now.
            if let Some(shell) = self.weak().upgrade() {
                shell.show_jobs(ui, store.view());
                shell.show_prompts(ui, store.view(), &[]);
            }
            front.widget.bring_to_front(ui)?;
            front.focus_content(ui)
        });
        if let Err(gone) = changed {
            report(format_args!("the windows could not be rearranged: {gone}"));
        }
    }

    /// Does what a node of the plan says an action makes the toolkit do, in `window`.
    pub(crate) fn carry_out_effect(&self, ui: KdeUiThread, effect: KdeActionEffect, window: Option<&Rc<KdeSceneWindow>>, document: Option<DocumentId>) {
        match effect {
            KdeActionEffect::StoreOnly | KdeActionEffect::FrameworkHandles | KdeActionEffect::OfferRecentDocuments => {}
            // The panel's own action has done it already (`make_catalog_actions`).
            KdeActionEffect::ToggleInfoPanel => {}
            // The same `closeEvent` as from the title bar, and so the same `CloseRequested`
            // (`ask_the_store_before_closing`).
            KdeActionEffect::CloseWindow => {
                if let Some(window) = window {
                    let _ = window.widget.close(ui); // Gone: then it has closed.
                }
            }
            KdeActionEffect::CloseTabElseWindow => {
                if let Some(window) = window {
                    window.close_tab_else_window(ui, self);
                }
            }
            KdeActionEffect::NewWindow => self.open_empty_window(ui),
            KdeActionEffect::DetachTab => {
                if let Some(window) = window
                    && let Some(page) = window.current_page(ui)
                {
                    self.detach(ui, window, &page);
                }
            }
            KdeActionEffect::MergeAllWindows => {
                if let Some(window) = window {
                    self.merge_all_into(ui, window);
                }
            }
            KdeActionEffect::ShowNextTab | KdeActionEffect::ShowPreviousTab => {
                if let Some(window) = window {
                    let _ = window.change_tab(ui, effect == KdeActionEffect::ShowNextTab); // Gone: as above.
                }
            }
            KdeActionEffect::Quit => self.quit(),
            KdeActionEffect::SortBy(..) | KdeActionEffect::SortDirection(..) | KdeActionEffect::ShowColumn(..) | KdeActionEffect::ResetColumns(..) => {
                if let Some(window) = window {
                    let _ = self.carry_out_on_columns(ui, window, effect); // Gone: as above.
                }
            }
            KdeActionEffect::SelectAll(collection) => {
                let page = document.and_then(|document| self.window_of(document)?.page_of(document));
                if let Some(page) = page {
                    let _ = page.select_all(ui, collection); // Gone: as above.
                }
            }
            KdeActionEffect::ShowConfigDialog => {
                if let Some(window) = window {
                    self.show_settings(ui, window);
                }
            }
            KdeActionEffect::ShowWindow(scene) => {
                if let Some(document) = document {
                    self.open_facts(ui, scene, document);
                }
            }
            KdeActionEffect::ShowFilterBar(part) => {
                if let Some(page) = window.and_then(|window| window.current_page(ui)) {
                    let _ = page.open_search(ui, part); // Gone: as above.
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use diogenes_plan::Because;

    use super::*;

    #[test]
    fn a_long_name_is_cut_by_its_characters() {
        let names = |elides| KdeTabNamesPlan { longest: 8, elides, have_access_keys: false, because: Because::Authored { reason: "a test" } };
        assert_eq!(cut_for_a_tab("eight.zi", &names(KdeTextElide::Right)), "eight.zi");
        assert_eq!(cut_for_a_tab("naïve & long.zip", &names(KdeTextElide::Right)), "naïve &…");
        assert_eq!(cut_for_a_tab("naïve & long.zip", &names(KdeTextElide::Middle)), "naïv…zip");
    }
}
