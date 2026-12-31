//! The window of a scene, with a document or without (0002 D5; 0010 D1).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{
    GnomeActionGroup, GnomeActionName, GnomeBannerPlan, GnomeCatalogAction, GnomeColumnViewPlan, GnomeFoundRowsPlan, GnomeInDoubtPlan, GnomePartRealisation, GnomeSearchEscape, GnomeStatusPageButton, GnomeStatusPagePlan,
    GnomeUnreadablePlan, GnomeWindowPlan, GnomeWindowShape,
};
use diogenes_plan::PlanPlaceholderCondition;
use diogenes_store::job::JobId;
use diogenes_store::{DocumentId, DocumentListing, EntryId, FilterSpec, Intent, Store, StoreLeftover, StoreTurn, StoreView};
use diogenes_ui_model::{EmptyListCase, CollectionId, ColumnId, ContentsDoubt, Observable};
use gtk::{gio, glib};

use crate::actions::{GnomeExportedActions, export_catalog_actions, planned_action};
use crate::collection::{GnomeCollectionAdapter, GnomeCollectionAdapterParts, GnomeSteadyList};
use crate::column_commands::{GnomeColumnCommands, choose_columns};
use crate::context_menu::GnomeContextMenu;
use crate::facts::{GnomeFactsPane, pane_conditions};
use crate::header::GnomeHeaderBar;
use crate::location::GnomePathBar;
use crate::search::GnomeSearch;
use crate::setting_storage::GnomeWindowMemory;
use crate::shell::GnomeShell;
use crate::width::GnomeWindowWidth;
use crate::wording::{GnomeWording, name_of, warn_not_written};

/// An `AdwApplicationWindow`: in an `AdwToastOverlay` an `AdwToolbarView` with the header bar on top, and as its
/// content the document's list or what stands in for it.
///
/// Its top bars are, in this order: the header bar, the search bar, and a banner for each condition that is told.
///
/// It begins without a document, and never goes back to that: when its document leaves the store,
/// it closes, unless another takes that one's place in the same turn.
#[derive(Debug)]
pub(crate) struct GnomeSceneWindow {
    pub(crate) widget: adw::ApplicationWindow,
    plan: &'static GnomeWindowPlan,
    wording: GnomeWording,
    header: GnomeHeaderBar,
    /// Around all of it. What is said here of a job that is done.
    pub(crate) toasts: adw::ToastOverlay,
    content: adw::ToolbarView,
    actions: GnomeExportedActions,
    /// With which its list is sorted and has its columns chosen.
    column_commands: Rc<GnomeColumnCommands>,
    /// The dialog for that, as long as there is one.
    chooser: glib::WeakRef<adw::Dialog>,
    /// The way out of a folder, if the plan has one: enabled while there is a folder to come out of.
    go_up: Option<gio::SimpleAction>,
    /// There is something to go to only while one thing is selected that a search has found.
    show_find: Option<gio::SimpleAction>,
    /// Where in the document's folders one is, in place of the title.
    path: Option<GnomePathBar>,
    search: Option<GnomeSearch>,
    /// What stands in place of the rows if there are none.
    empty: Option<GnomeEmptyPages>,
    /// What stands in for the content, and when, in the plan's order.
    placeholders: Vec<(PlanPlaceholderCondition, adw::StatusPage)>,
    /// What says that the document could not be read, if the plan has it.
    unreadable: Option<GnomeUnreadable>,
    /// What says that other programs may show other contents, if the plan has it.
    in_doubt: Option<GnomeInDoubt>,
    /// What is told for as long as something is so, and by what it is known.
    notices: Vec<(Observable<bool>, adw::Banner)>,
    document: Rc<Cell<Option<DocumentId>>>,
    /// What is known of the document or of what is selected in it, beside or over what is shown, if the plan has it.
    pane: Option<GnomeFactsPane>,
    /// The document's list. There is one as long as there is a document.
    collection: RefCell<Option<GnomeShownCollection>>,
}

/// A list and what is attached to it.
#[derive(Debug)]
struct GnomeShownCollection {
    // Before the list, to which it is attached.
    _context_menu: Option<GnomeContextMenu>,
    /// Holds the list, and the menu hangs on it.
    widget: adw::Bin,
    steady: GnomeSteadyList,
    adapter: Rc<GnomeCollectionAdapter>,
    _remembers: GnomeRemembersAtTheEnd,
}

/// What somebody did to the columns of a list is written when the list goes, however lately they did it (0056 section 4).
#[derive(Debug)]
struct GnomeRemembersAtTheEnd(GnomeWindowMemory);

impl Drop for GnomeRemembersAtTheEnd {
    fn drop(&mut self) {
        self.0.write_columns();
    }
}

impl GnomeSceneWindow {
    /// An empty window, not yet presented.
    pub(crate) fn new(shell: &GnomeShell, plan: &'static GnomeWindowPlan, view: StoreView<'_>) -> Self {
        match plan.shape {
            GnomeWindowShape::ApplicationWindow => {}
            GnomeWindowShape::Dialog => warn_not_written(format_args!("the scene `{}` as a dialog", plan.scene.0)),
        }
        let document = Rc::new(Cell::new(None));
        let content = adw::ToolbarView::new();
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&content));
        let widget = adw::ApplicationWindow::builder()
            .application(&shell.app)
            .default_width(i32::try_from(plan.default_width).unwrap_or(i32::MAX))
            .default_height(i32::try_from(plan.default_height).unwrap_or(i32::MAX))
            .content(&toasts)
            .build();
        let conditions = plan.header_bar.start.iter().chain(&*plan.header_bar.end).map(|item| item.shown_when);
        let width = GnomeWindowWidth::of(&widget, conditions.chain(pane_conditions(plan)));
        let header = GnomeHeaderBar::new(shell.plan, plan, shell.wording, &shell.store, &shell.jobs.reports, &width);
        content.add_top_bar(&header.widget);

        let of_window = Rc::clone(&document);
        let actions = GnomeExportedActions::export(&widget, GnomeActionGroup::Win, shell, move |_| of_window.get(), view);
        let weak = widget.downgrade();
        let catalog = export_catalog_actions(&widget, GnomeActionGroup::Win, shell, move |shell, action| {
            if let Some(window) = weak.upgrade() {
                shell.carry_out_catalog(action, Some(&window));
            }
        });

        let of_the_catalog = |wanted| catalog.iter().find(|(action, _)| *action == wanted).map(|(_, action)| action.clone());
        let pane = GnomeFactsPane::new(plan, shell.wording, &shell.store, &shell.memory, planned_list(plan).map(|list| list.collection), of_the_catalog(GnomeCatalogAction::ToggleUtilityPane), &width);
        if let Some(pane) = &pane {
            content.set_content(Some(&pane.split));
        }
        let column_commands = GnomeColumnCommands::of(&catalog);
        let go_up = of_the_catalog(GnomeCatalogAction::GoUp);
        if let Some(go_up) = &go_up {
            go_up.set_enabled(false);
        }
        let show_find = of_the_catalog(GnomeCatalogAction::OpenItemLocation);
        if let Some(show_find) = &show_find {
            show_find.set_enabled(false);
        }

        // However it is asked for (the button, the key, the compositor), closing goes one way: the store
        // is asked to close the document, and the window goes in the turn that finds it
        // gone (0006 D4, row 6). A window without a document has nobody to ask.
        let (weak_shell, of_window) = (shell.weak(), Rc::clone(&document));
        widget.connect_close_request(move |window| {
            let Some(shell) = weak_shell.upgrade() else { return glib::Propagation::Proceed };
            match of_window.get() {
                Some(document) => {
                    shell.store.dispatch(Intent::CloseRequested { documents: vec![document] });
                    glib::Propagation::Stop
                }
                None => {
                    shell.closing(window);
                    glib::Propagation::Proceed
                }
            }
        });

        // libadwaita gives the keyboard back to the widget that had it before a dialog. If that was a row, and the list has been arranged anew
        // behind the dialog, the widget is gone, and Return would press the first button of the window.
        let weak_shell = shell.weak();
        widget.connect_visible_dialog_notify(move |window| {
            if window.visible_dialog().is_none()
                // Still in the dialog that is going; or back in the popover from which that was opened, and which has gone.
                && gtk::prelude::RootExt::focus(window).is_none_or(|focus| focus.ancestor(adw::Dialog::static_type()).is_some() || !focus.is_mapped())
                && let Some(ours) = weak_shell.upgrade().and_then(|shell| shell.scene_window(window))
            {
                ours.focus_what_is_shown();
            }
        });

        let placeholders = plan.parts.iter().filter_map(|part| match &part.realised_as {
            GnomePartRealisation::StatusPage(page) => Some((page.shown_when, status_page(shell, page))),
            GnomePartRealisation::ColumnView(_)
            | GnomePartRealisation::PathBar { .. }
            | GnomePartRealisation::SearchBar { .. }
            | GnomePartRealisation::Unreadable(_)
            | GnomePartRealisation::InDoubt(_)
            | GnomePartRealisation::Banner(_)
            | GnomePartRealisation::UtilityPane { .. }
            | GnomePartRealisation::NotRealisedHere => None,
            // A dialog has these, which is no window of this kind (`facts`).
            GnomePartRealisation::PropertyRows { .. }
            | GnomePartRealisation::HandWritten => {
                warn_not_written(format_args!("the part `{}` of the scene `{}`", part.part.0, plan.scene.0));
                None
            }
        });
        let placeholders = placeholders.collect();

        let view_planned = planned_list(plan);
        let (mut path, mut search, mut ends_by_escape) = (None, None, false);
        if let Some(list) = view_planned {
            for part in &*plan.parts {
                match &part.realised_as {
                    GnomePartRealisation::PathBar { name } => path = Some(GnomePathBar::new(&shell.wording.plain(name), shell.store.clone(), list.collection)),
                    GnomePartRealisation::SearchBar { placeholder, ignoring_case, escape, found, .. } => {
                        search = Some(GnomeSearch::new(&shell.wording.plain(placeholder), *ignoring_case, found, list.collection, shell.store.clone()));
                        ends_by_escape = escape.from == GnomeSearchEscape::AnywhereInTheWindow;
                    }
                    _ => {}
                }
            }
        }
        if let Some(search) = &search {
            content.add_top_bar(&search.bar);
            if ends_by_escape {
                search.end_by_escape_in(&widget);
            }
            if let Some((button, action)) = &header.search {
                follow_search(button, *action, &search.bar);
            }
        }
        let empty = view_planned.map(|list| GnomeEmptyPages::new(shell, plan, list.collection));
        let unreadable = plan.parts.iter().find_map(|part| match &part.realised_as {
            GnomePartRealisation::Unreadable(planned) => Some(GnomeUnreadable::new(shell, planned)),
            _ => None,
        });
        if let Some(unreadable) = &unreadable {
            content.add_top_bar(&unreadable.banner);
        }
        let in_doubt = plan.parts.iter().find_map(|part| match &part.realised_as {
            GnomePartRealisation::InDoubt(planned) => Some(GnomeInDoubt { banner: hidden_banner(""), plan: planned }),
            _ => None,
        });
        if let Some(in_doubt) = &in_doubt {
            content.add_top_bar(&in_doubt.banner);
        }
        let notices: Vec<_> = plan.parts.iter().filter_map(|part| if let GnomePartRealisation::Banner(planned) = &part.realised_as { Some(notice(shell, planned)) } else { None }).collect();
        for (_, banner) in &notices {
            content.add_top_bar(banner);
        }

        Self {
            widget,
            plan,
            wording: shell.wording,
            header,
            toasts,
            content,
            actions,
            column_commands,
            chooser: glib::WeakRef::new(),
            go_up,
            show_find,
            path,
            search,
            empty,
            placeholders,
            unreadable,
            in_doubt,
            notices,
            document,
            pane,
            collection: RefCell::default(),
        }
    }

    pub(crate) fn document(&self) -> Option<DocumentId> {
        self.document.get()
    }

    /// Gives the window its document: an empty one, or one whose document is given up for this
    /// one.
    pub(crate) fn take_document(&self, shell: &GnomeShell, document: DocumentId) {
        self.document.set(Some(document));
        // It is about the columns of a list that goes.
        if let Some(chooser) = self.chooser.upgrade() {
            chooser.force_close();
        }

        let collection = planned_list(self.plan).and_then(|plan| {
            let adapter = Rc::new(collection_adapter(shell, document, plan, planned_search(self.plan))?);
            let columns = adapter.columns();
            if let Some(kept) = &plan.column_memory {
                shell.memory.begin_columns(columns, kept);
            }
            self.column_commands.take(columns, &shell.store, document);
            let steady = GnomeSteadyList::new(adapter.widget());
            let widget = adw::Bin::builder().child(&steady).build();
            let context_menu = plan.context_menu.as_ref().map(|menu| GnomeContextMenu::attach(&adapter, &widget, shell.plan, menu, shell.wording));
            if let Some(search) = &self.search {
                search.look_through(document, adapter.column_view(), &widget);
            }
            Some(GnomeShownCollection { _context_menu: context_menu, widget, steady, adapter, _remembers: GnomeRemembersAtTheEnd(shell.memory.clone()) })
        });
        let before = self.collection.replace(collection);
        if let Some(pane) = &self.pane {
            pane.take_document(document);
        }
        // With the cell released, for the widgets that go with it. If the window shows the old
        // list, it does so until `show`.
        drop(before);
    }

    /// The first half of a turn: the rows, unless the list has been made in this turn, and which
    /// actions can be used.
    pub(crate) fn apply(&self, store: &Store, turn: &StoreTurn, lists_already: bool) {
        // Borrowed while GTK calls back into the adapter. Nothing it calls reaches this
        // cell: only `take_document` writes it, and that is called from a turn, which cannot begin in a turn.
        if let Some(collection) = &*self.collection.borrow()
            && !lists_already
        {
            collection.adapter.apply(store, turn);
        }
        self.actions.apply(store.view(), self.document.get(), turn);
        self.column_commands.show(store.view(), self.document.get());
        if let Some(show_find) = &self.show_find {
            show_find.set_enabled(self.the_find_selected(store.view()).is_some());
        }
        // Somebody has gone somewhere out of a search, and what they went to is there now.
        if let Some(search) = &self.search
            && let Some((document, list)) = self.document.get().zip(planned_list(self.plan))
            && !store.view().filter_requested(document, list.collection).is_some_and(FilterSpec::narrows)
            && !store.view().snapshot(document, list.collection).is_some_and(|snapshot| snapshot.filter().narrows())
        {
            search.put_away();
        }
    }

    /// If a search shows what it found in one list, and one of it is selected alone: that.
    fn the_find_selected(&self, view: StoreView<'_>) -> Option<(DocumentId, CollectionId, EntryId)> {
        let (document, collection) = (self.document.get()?, planned_list(self.plan)?.collection);
        // Whoever is on the way out of it already has asked for something else.
        view.filter_requested(document, collection).filter(|filter| filter.is_one_list())?;
        let snapshot = view.snapshot(document, collection).filter(|snapshot| snapshot.filter().is_one_list())?;
        let selection = view.collection_selection(document, collection).filter(|selection| selection.summary.rows == 1)?;
        let row = selection.by_parent.get(&None)?.iter().next()?.start;
        Some((document, collection, snapshot.child_at(None, row)))
    }

    /// `GnomeCatalogAction::OpenItemLocation`.
    pub(crate) fn show_find(&self, shell: &GnomeShell) {
        if let Some((document, collection, entry)) = shell.store.with(|store| self.the_find_selected(store.view())) {
            shell.store.dispatch(Intent::FoundEntryShownInFolder { document, collection, entry });
        }
    }

    /// `GnomeCatalogAction::SortBy` and `SortDirection`.
    pub(crate) fn sort(&self, shell: &GnomeShell, command: GnomeCatalogAction) {
        if let Some(document) = self.document.get() {
            GnomeColumnCommands::sort(command, &shell.store, document);
        }
    }

    /// `GnomeCatalogAction::ChooseColumns`.
    pub(crate) fn choose_columns(&self, shell: &GnomeShell) {
        let columns = self.collection.borrow().as_ref().map(|collection| Rc::clone(collection.adapter.columns()));
        let list = planned_list(self.plan);
        if let (Some(columns), Some(list), Some(chooser)) = (columns, list, list.and_then(|list| list.chooser.as_ref())) {
            let dialog = choose_columns(&self.widget, list, chooser, &columns, &shell.memory, self.wording);
            self.chooser.set(Some(&dialog));
        }
    }

    /// Reveals what narrows the list.
    pub(crate) fn search(&self) {
        if let Some(search) = &self.search {
            search.reveal();
        }
    }

    /// Opens the popover of the button for jobs, if there is something in it.
    pub(crate) fn show_operations(&self) {
        if let Some(jobs) = &self.header.jobs {
            jobs.open();
        }
    }

    /// Everything that is compared and not announced: title, content, jobs. `untold` are the jobs that
    /// have ended with something to tell when no window was there to show it.
    pub(crate) fn show(&self, view: StoreView<'_>, application: &str, untold: &BTreeSet<JobId>) {
        let name = self.document.get().and_then(|document| view.location(document)).and_then(name_of);
        let title = GnomeHeaderBar::title_of(self.plan, name.as_deref(), application, self.wording);
        self.header.title.set_title(&title);
        self.widget.set_title(Some(&title));
        let lost_the_keyboard = self.show_path(view, &title);
        if let Some((button, action)) = &self.header.search {
            let can_search = view.is_available(action.id, self.document.get());
            button.set_sensitive(can_search);
            // It may have been opened while the archive was still being read, and that has failed.
            if let Some(search) = self.search.as_ref().filter(|search| !can_search && search.bar.is_search_mode()) {
                search.bar.set_search_mode(false);
            }
        }

        let shown = self.document.get();
        let listing = shown.and_then(|document| view.listing(document));
        let banners_before = self.banners_shown();
        let unreadable = self.unreadable.as_ref().and_then(|unreadable| unreadable.show(listing, self.wording));
        if let Some(in_doubt) = &self.in_doubt {
            in_doubt.show(shown.and_then(|document| view.contents_doubt(document)), self.wording);
        }
        for (shown_when, banner) in &self.notices {
            reveal(banner, view.get(*shown_when, shown));
        }
        if self.banners_shown() != banners_before
            && let Some(collection) = &*self.collection.borrow()
        {
            // Nobody has asked for it, so it moves no row under a pointer.
            collection.steady.hold();
        }
        let holds = |condition: PlanPlaceholderCondition| match condition {
            PlanPlaceholderCondition::NoDocument => shown.is_none(),
            PlanPlaceholderCondition::While(observable) => view.get(Observable::new(observable), shown),
        };
        let placeholder = || self.placeholders.iter().find(|(shown_when, _)| holds(*shown_when)).map(|(_, page)| page);
        let empty = || self.empty.as_ref().and_then(|pages| pages.of(view, shown?));
        let collection = self.collection.borrow();
        let list = collection.as_ref().map(|collection| collection.adapter.column_view());
        let content: Option<gtk::Widget> = match unreadable.or_else(placeholder).or_else(empty) {
            Some(page) => Some(page.clone().upcast()),
            None => collection.as_ref().map(|collection| collection.widget.clone().upcast()),
        };
        let list = list.cloned();
        drop(collection);
        if self.shown_content() != content {
            match &self.pane {
                Some(pane) => pane.split.set_content(content.as_ref()),
                None => self.content.set_content(content.as_ref()),
            }
            self.focus_content(content.as_ref(), list.as_ref());
        } else if lost_the_keyboard {
            self.focus_content(content.as_ref(), list.as_ref());
        }

        if self.header.jobs.as_ref().is_some_and(|jobs| jobs.show(view, self.document.get(), untold)) {
            self.focus_what_is_shown();
        }
    }

    /// What an earlier run has left behind; nothing in a window that is not the one to tell of it.
    pub(crate) fn show_leftovers(&self, leftovers: &[StoreLeftover]) {
        if self.header.jobs.as_ref().is_some_and(|jobs| jobs.show_leftovers(leftovers)) {
            self.focus_what_is_shown();
        }
    }
}

impl GnomeSceneWindow {
    /// Brings the path up to date, and whether there is a way up. `true`: whoever pressed a button in it has the keyboard nowhere now.
    fn show_path(&self, view: StoreView<'_>, title: &str) -> bool {
        let list = planned_list(self.plan);
        let shown = self.document.get().zip(list).and_then(|(document, list)| Some((document, list, view.snapshot(document, list.collection)?)));
        let folder = shown.and_then(|(document, list, _)| view.current_folder(document, list.collection));
        if let Some(go_up) = &self.go_up {
            go_up.set_enabled(folder.is_some());
        }
        let Some(path) = &self.path else { return false };
        let Some((document, list, snapshot)) = shown else {
            self.header.widget.set_title_widget(Some(&self.header.title));
            return false;
        };
        self.header.widget.set_title_widget(Some(path.widget()));
        path.show(document, title, snapshot, named_by(list), folder)
    }

    /// `GnomeCatalogAction::GoUp`.
    pub(crate) fn go_up(&self, shell: &GnomeShell) {
        let (Some(document), Some(list)) = (self.document.get(), planned_list(self.plan)) else { return };
        let above = shell.store.with(|store| {
            let view = store.view();
            let folder = view.current_folder(document, list.collection)?;
            Some(view.snapshot(document, list.collection)?.folder_of(folder))
        });
        if let Some(parent) = above {
            shell.store.dispatch(Intent::LocationRequested { document, collection: list.collection, parent });
        }
    }

    /// Which banners are there, whatever they say.
    fn banners_shown(&self) -> Vec<bool> {
        let banners = self.unreadable.iter().map(|unreadable| &unreadable.banner).chain(self.in_doubt.iter().map(|in_doubt| &in_doubt.banner));
        banners.chain(self.notices.iter().map(|(_, banner)| banner)).map(adw::Banner::is_revealed).collect()
    }

    /// The list, or the page that stands in for it.
    fn shown_content(&self) -> Option<gtk::Widget> {
        self.pane.as_ref().map_or_else(|| self.content.content(), |pane| pane.split.content())
    }

    pub(crate) fn show_facts(&self, view: StoreView<'_>, turn: &StoreTurn) {
        if let Some(pane) = &self.pane {
            pane.show(view, turn);
        }
    }

    /// `GnomeCatalogAction::ToggleUtilityPane`.
    pub(crate) fn toggle_pane(&self) {
        if let Some(pane) = &self.pane {
            pane.toggle();
        }
    }

    fn focus_what_is_shown(&self) {
        let list = self.collection.borrow().as_ref().map(|collection| collection.adapter.column_view().clone());
        self.focus_content(self.shown_content().as_ref(), list.as_ref());
    }

    /// What has just come to be shown has the focus, and in it the list or the page's button.
    fn focus_content(&self, content: Option<&gtk::Widget>, list: Option<&gtk::ColumnView>) {
        // A dialog in the window has it, and gives it back to whatever had it before.
        if self.widget.visible_dialog().is_some() {
            return;
        }
        // Whoever types goes on typing, whatever is found.
        if self.search.as_ref().is_some_and(GnomeSearch::has_focus) {
            return;
        }
        match (content, list) {
            (Some(content), Some(list)) if list.is_ancestor(content) => {
                list.grab_focus();
            }
            (Some(content), _) => {
                content.child_focus(gtk::DirectionType::TabForward);
            }
            (None, _) => {}
        }
    }
}

/// What stands in place of the rows if there are none, for each case for which the plan has something.
#[derive(Debug)]
struct GnomeEmptyPages {
    collection: CollectionId,
    pages: Vec<(EmptyListCase, adw::StatusPage)>,
}

impl GnomeEmptyPages {
    fn new(shell: &GnomeShell, plan: &GnomeWindowPlan, collection: CollectionId) -> Self {
        let page = |case: &EmptyListCase| {
            let planned = plan.page_without_rows(*case)?;
            let page = planned.told()?;
            let description = page.description.map(|description| shell.wording.message_as_markup(description));
            Some((*case, compact_page(&page.icon.0, &shell.wording.plain(page.title), description.as_deref())))
        };
        Self { collection, pages: EmptyListCase::ALL.iter().filter_map(page).collect() }
    }

    /// `None`: there are rows, or some may still come, or the plan tells nothing of why there are none.
    fn of(&self, view: StoreView<'_>, document: DocumentId) -> Option<&adw::StatusPage> {
        let snapshot = view.snapshot(document, self.collection)?;
        // Until the rows for what was typed last have come, these say nothing about it (`GnomeNothingFoundPlan`).
        if view.filter_requested(document, self.collection) != Some(snapshot.filter()) {
            return None;
        }
        let why = view.empty_list_case(document, snapshot, view.current_folder(document, self.collection))?;
        self.pages.iter().find(|(case, _)| *case == why).map(|(_, page)| page)
    }
}

/// The two ways of a `GnomeUnreadablePlan`: a page for when there is nothing else, and a
/// banner for when there is something and not all.
#[derive(Debug)]
struct GnomeUnreadable {
    page: adw::StatusPage,
    /// The second button of the page, if the plan has one. Not there at all unless the failure
    /// names a way past it.
    way_past: Option<gtk::Button>,
    banner: adw::Banner,
}

impl GnomeUnreadable {
    fn new(shell: &GnomeShell, plan: &GnomeUnreadablePlan) -> Self {
        let page = adw::StatusPage::builder().icon_name(&*plan.icon.0).title(shell.wording.plain(&plan.title)).build();
        let button = |planned: &Option<GnomeStatusPageButton>| planned.as_ref().and_then(|button| page_button(shell, button));
        let (way_out, way_past) = (button(&plan.button), button(&plan.way_past));
        // One under the other, as wide as the wider: GNOME's pages have them so (`GtkBox` with
        // the spacing of a dialog's buttons).
        let buttons = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).halign(gtk::Align::Center).build();
        for button in way_out.iter().chain(&way_past) {
            button.set_halign(gtk::Align::Fill);
            buttons.append(button);
        }
        page.set_child(Some(&buttons));
        Self { page, way_past, banner: hidden_banner(&shell.wording.plain(&plan.incomplete)) }
    }

    /// Brings both up to date. `Some`: the page, which is to be the content.
    fn show(&self, listing: Option<DocumentListing<'_>>, wording: GnomeWording) -> Option<&adw::StatusPage> {
        let (failure, nothing_listed) = match listing {
            Some(DocumentListing::Failed { failure, nothing_listed, .. }) => (Some(failure), nothing_listed),
            Some(DocumentListing::Underway { .. } | DocumentListing::Complete | DocumentListing::Stopped) | None => (None, false),
        };
        let is_incomplete = failure.is_some() && !nothing_listed;
        reveal(&self.banner, is_incomplete);
        let failure = failure.filter(|_| nothing_listed)?;
        if let Some(button) = &self.way_past {
            button.set_visible(failure.way_past.is_some());
        }
        self.page.set_description(Some(&wording.failure_as_markup(failure)));
        Some(&self.page)
    }
}

/// Its words are the app's, and not markup.
/// What says that other programs may show other contents: a `GnomeInDoubtPlan`.
#[derive(Debug)]
struct GnomeInDoubt {
    banner: adw::Banner,
    plan: &'static GnomeInDoubtPlan,
}

impl GnomeInDoubt {
    fn show(&self, doubt: Option<ContentsDoubt>, wording: GnomeWording) {
        if let Some(doubt) = doubt {
            self.banner.set_title(&wording.message(self.plan.message(doubt)));
        }
        reveal(&self.banner, doubt.is_some());
    }
}

fn notice(shell: &GnomeShell, plan: &GnomeBannerPlan) -> (Observable<bool>, adw::Banner) {
    let banner = hidden_banner(&shell.wording.message(&plan.message));
    if let Some((name, action)) = plan.button.and_then(|name| Some((name, planned_action(shell.plan, name)?))) {
        banner.set_button_label(Some(&shell.wording.with_mnemonic(&action.label)));
        banner.set_action_name(Some(&name.detailed()));
    }
    (Observable::new(plan.shown_when), banner)
}

fn hidden_banner(title: &str) -> adw::Banner {
    let banner = adw::Banner::new(title);
    banner.set_use_markup(false);
    banner.set_visible(false);
    banner
}

/// One that is not revealed is still in the accessibility tree, and says what is not so. So it
/// is hidden besides.
fn reveal(banner: &adw::Banner, is_so: bool) {
    banner.set_revealed(is_so);
    banner.set_visible(is_so);
}

fn collection_adapter(shell: &GnomeShell, document: DocumentId, plan: &'static GnomeColumnViewPlan, found: Option<&'static GnomeFoundRowsPlan>) -> Option<GnomeCollectionAdapter> {
    let declaration = shell.definition.collections.iter().find(|declared| declared.id == plan.collection);
    if declaration.is_none() {
        glib::g_critical!("diogenes", "the plan lists the collection `{}`, which is not declared; nothing is listed. Regenerate the plan.", plan.collection.0);
    }
    let parts = |declaration| GnomeCollectionAdapterParts {
        store: shell.store.clone(),
        document,
        declaration,
        plan,
        phrases: shell.wording.phrases,
        row_in_doubt: &shell.plan.row_in_doubt,
        found,
        messages: shell.wording.messages,
    };
    declaration.map(|declaration| GnomeCollectionAdapter::new(parts(declaration)))
}

fn planned_list(plan: &'static GnomeWindowPlan) -> Option<&'static GnomeColumnViewPlan> {
    plan.parts.iter().find_map(|part| match &part.realised_as {
        GnomePartRealisation::ColumnView(plan) => Some(plan),
        _ => None,
    })
}

/// How what is found by the search of this window is shown.
fn planned_search(plan: &'static GnomeWindowPlan) -> Option<&'static GnomeFoundRowsPlan> {
    plan.parts.iter().find_map(|part| if let GnomePartRealisation::SearchBar { found, .. } = &part.realised_as { Some(found) } else { None })
}

/// The column that a row is known by: the one with its icon.
fn named_by(list: &GnomeColumnViewPlan) -> ColumnId {
    list.columns.iter().find(|column| column.shows_icon).or(list.columns.first()).map_or(ColumnId(""), |column| column.column)
}

/// The button is pressed while the bar is open, by whatever way that was opened, and pressing it opens or closes the bar.
fn follow_search(button: &gtk::ToggleButton, action: GnomeActionName, bar: &gtk::SearchBar) {
    bar.bind_property("search-mode-enabled", button, "active").sync_create().build();
    let bar = bar.clone();
    button.connect_clicked(move |button| {
        // GTK has pressed it for the click already.
        if bar.is_search_mode() {
            bar.set_search_mode(false);
        } else {
            let _ = button.activate_action(&action.detailed(), None);
        }
        button.set_active(bar.is_search_mode());
    });
}

/// A page in place of rows. It is as small as it can be, since a bar with an entry may be above it.
fn compact_page(icon: &str, title: &str, description: Option<&str>) -> adw::StatusPage {
    adw::StatusPage::builder().icon_name(icon).title(title).description(description.unwrap_or_default()).css_classes(["compact"]).build()
}

fn status_page(shell: &GnomeShell, plan: &GnomeStatusPagePlan) -> adw::StatusPage {
    let wording = shell.wording;
    let page = adw::StatusPage::builder().icon_name(&*plan.icon.0).title(wording.plain(&plan.title)).build();
    if let Some(description) = &plan.description {
        page.set_description(Some(&wording.message_as_markup(description)));
    }
    page.set_child(plan.button.as_ref().and_then(|button| page_button(shell, button)).as_ref());
    page
}

/// The button of a page, with the words of its action.
fn page_button(shell: &GnomeShell, plan: &GnomeStatusPageButton) -> Option<gtk::Button> {
    let action = planned_action(shell.plan, plan.action)?;
    let button = gtk::Button::builder()
        .label(shell.wording.with_mnemonic(&action.label))
        .use_underline(true)
        .action_name(plan.action.detailed())
        .halign(gtk::Align::Center)
        .css_classes(["pill"])
        .build();
    if plan.suggested {
        button.add_css_class("suggested-action");
    }
    Some(button)
}

impl GnomeShell {
    /// Does a command of the platform's, in `window` if it is about one.
    pub(crate) fn carry_out_catalog(&self, action: GnomeCatalogAction, window: Option<&adw::ApplicationWindow>) {
        match action {
            GnomeCatalogAction::KeyboardShortcuts => crate::dialogs::present_shortcuts(self.plan, self.wording, window),
            GnomeCatalogAction::CloseWindow => {
                if let Some(window) = window {
                    self.close_by_command(window);
                }
            }
            GnomeCatalogAction::NewWindow => {
                self.open_empty_window();
            }
            GnomeCatalogAction::ShowOperations => self.show_operations(),
            GnomeCatalogAction::GoUp => {
                if let Some(window) = window.and_then(|window| self.scene_window(window)) {
                    window.go_up(self);
                }
            }
            GnomeCatalogAction::ToggleUtilityPane => {
                if let Some(window) = window.and_then(|window| self.scene_window(window)) {
                    window.toggle_pane();
                }
            }
            GnomeCatalogAction::SortBy(..) | GnomeCatalogAction::SortDirection(..) => {
                if let Some(window) = window.and_then(|window| self.scene_window(window)) {
                    window.sort(self, action);
                }
            }
            GnomeCatalogAction::ChooseColumns(_) => {
                if let Some(window) = window.and_then(|window| self.scene_window(window)) {
                    window.choose_columns(self);
                }
            }
            GnomeCatalogAction::OpenItemLocation => {
                if let Some(window) = window.and_then(|window| self.scene_window(window)) {
                    window.show_find(self);
                }
            }
            GnomeCatalogAction::CopyEntries => {
                warn_not_written(format_args!("the command {action:?}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use diogenes_store::job::{JobFailure, JobFailureWayPast};

    use super::*;

    /// 0020 item 1: nothing read, a page; something read, a banner; and neither for a document
    /// that is merely empty, or no longer unreadable.
    #[gtk::test]
    fn a_document_that_could_not_be_read_says_so_in_one_of_two_ways() {
        let unreadable = GnomeUnreadable { page: adw::StatusPage::new(), way_past: Some(gtk::Button::new()), banner: adw::Banner::new("Some Are Missing") };
        let wording = GnomeWording { phrases: &[], messages: &[] };
        let failure = JobFailure { what: "“<b>\0</b>.zip” is damaged.".to_owned(), to: None, remedy: Some("Get it again.".to_owned()), way_past: None };
        let failed = |nothing_listed| Some(DocumentListing::Failed { job: JobId(1), failure: &failure, nothing_listed });
        let shows = |listing| (unreadable.show(listing, wording).is_some(), unreadable.banner.is_revealed() && unreadable.banner.is_visible());

        assert_eq!(shows(Some(DocumentListing::Underway { job: JobId(1) })), (false, false));
        assert_eq!(shows(failed(true)), (true, false));
        assert_eq!(unreadable.page.description().as_deref(), Some("“&lt;b&gt;\u{FFFD}&lt;/b&gt;.zip” is damaged.\n\nGet it again."));
        assert_eq!(shows(failed(false)), (false, true));

        // The button is there for a failure that has a way past it, and gone for the next that has not.
        let way_past = unreadable.way_past.as_ref().unwrap();
        for offered in [Some(JobFailureWayPast::OpenPreferredReading), None] {
            let failure = JobFailure { way_past: offered, ..failure.clone() };
            unreadable.show(Some(DocumentListing::Failed { job: JobId(2), failure: &failure, nothing_listed: true }), wording);
            assert_eq!(way_past.is_visible(), offered.is_some());
        }
        assert_eq!(shows(Some(DocumentListing::Complete)), (false, false));
        assert_eq!(shows(None), (false, false));
    }
}
