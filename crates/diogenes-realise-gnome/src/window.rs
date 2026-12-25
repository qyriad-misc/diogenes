//! The window of a scene, with a document or without (0002 D5; 0010 D1).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{
    GnomeActionGroup, GnomeCatalogAction, GnomeColumnViewPlan, GnomePartRealisation, GnomeStatusPageButton, GnomeStatusPagePlan,
    GnomeUnreadablePlan, GnomeWindowPlan, GnomeWindowShape,
};
use diogenes_plan::PlanPlaceholderCondition;
use diogenes_store::{DocumentId, DocumentListing, DocumentLocation, Intent, Store, StoreTurn, StoreView, legible_text};
use diogenes_ui_model::Observable;
use gtk::glib;

use crate::actions::{GnomeExportedActions, export_catalog_actions, planned_action};
use crate::collection::{GnomeCollectionAdapter, GnomeCollectionAdapterParts};
use crate::header::GnomeHeaderBar;
use crate::shell::GnomeShell;
use crate::wording::{GnomeWording, warn_not_written};

/// An `AdwApplicationWindow`: an `AdwToolbarView` with the header bar on top, and as its
/// content the document's list or what stands in for it.
///
/// It begins without a document, and never goes back to that: when its document leaves the store,
/// it closes, unless another takes that one's place in the same turn.
#[derive(Debug)]
pub(crate) struct GnomeSceneWindow {
    pub(crate) widget: adw::ApplicationWindow,
    plan: &'static GnomeWindowPlan,
    wording: GnomeWording,
    header: GnomeHeaderBar,
    content: adw::ToolbarView,
    actions: GnomeExportedActions,
    /// What stands in for the content, and when, in the plan's order.
    placeholders: Vec<(PlanPlaceholderCondition, adw::StatusPage)>,
    /// What says that the document could not be read, if the plan has it.
    unreadable: Option<GnomeUnreadable>,
    document: Rc<Cell<Option<DocumentId>>>,
    /// The document's list. There is one as long as there is a document.
    collection: RefCell<Option<GnomeCollectionAdapter>>,
}

impl GnomeSceneWindow {
    /// An empty window, not yet presented.
    pub(crate) fn new(shell: &GnomeShell, plan: &'static GnomeWindowPlan, view: StoreView<'_>) -> Self {
        match plan.shape {
            GnomeWindowShape::ApplicationWindow => {}
            GnomeWindowShape::Dialog => warn_not_written(format_args!("the scene `{}` as a dialog", plan.scene.0)),
        }
        let document = Rc::new(Cell::new(None));
        let header = GnomeHeaderBar::new(shell.plan, plan, shell.wording);
        let content = adw::ToolbarView::new();
        content.add_top_bar(&header.widget);
        let widget = adw::ApplicationWindow::builder()
            .application(&shell.app)
            .default_width(i32::try_from(plan.default_width).unwrap_or(i32::MAX))
            .default_height(i32::try_from(plan.default_height).unwrap_or(i32::MAX))
            .content(&content)
            .build();

        let of_window = Rc::clone(&document);
        let actions = GnomeExportedActions::export(&widget, GnomeActionGroup::Win, shell, move |_| of_window.get(), view);
        let weak = widget.downgrade();
        export_catalog_actions(&widget, GnomeActionGroup::Win, shell, move |shell, action| {
            if let Some(window) = weak.upgrade() {
                shell.carry_out_catalog(action, Some(&window));
            }
        });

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
                    shell.forget(window);
                    glib::Propagation::Proceed
                }
            }
        });

        let placeholders = plan.parts.iter().filter_map(|part| match &part.realised_as {
            GnomePartRealisation::StatusPage(page) => Some((page.shown_when, status_page(shell, page))),
            GnomePartRealisation::ColumnView(_) | GnomePartRealisation::Unreadable(_) | GnomePartRealisation::NotRealisedHere => None,
            GnomePartRealisation::PathBar
            | GnomePartRealisation::SearchBar { .. }
            | GnomePartRealisation::UtilityPane { .. }
            | GnomePartRealisation::PropertyRows
            | GnomePartRealisation::Banner(_)
            | GnomePartRealisation::HandWritten => {
                warn_not_written(format_args!("the part `{}` of the scene `{}`", part.part.0, plan.scene.0));
                None
            }
        });
        let placeholders = placeholders.collect();
        let unreadable = plan.parts.iter().find_map(|part| match &part.realised_as {
            GnomePartRealisation::Unreadable(planned) => Some(GnomeUnreadable::new(shell, planned)),
            _ => None,
        });
        if let Some(unreadable) = &unreadable {
            content.add_top_bar(&unreadable.banner);
        }

        Self { widget, plan, wording: shell.wording, header, content, actions, placeholders, unreadable, document, collection: RefCell::default() }
    }

    pub(crate) fn document(&self) -> Option<DocumentId> {
        self.document.get()
    }

    /// Gives the window its document: an empty one, or one whose document is given up for this
    /// one.
    pub(crate) fn take_document(&self, shell: &GnomeShell, document: DocumentId) {
        self.document.set(Some(document));

        let planned = self.plan.parts.iter().find_map(|part| match &part.realised_as {
            GnomePartRealisation::ColumnView(plan) => Some(plan),
            _ => None,
        });
        let collection = planned.and_then(|plan| collection_adapter(shell, document, plan));
        let before = self.collection.replace(collection);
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
            collection.apply(store, turn);
        }
        self.actions.apply(store.view(), self.document.get(), &turn.changed);
    }

    /// Everything that is compared and not announced: title, content, jobs.
    pub(crate) fn show(&self, view: StoreView<'_>, application: &str) {
        let name = self.document.get().and_then(|document| view.location(document)).and_then(name_of);
        let title = GnomeHeaderBar::title_of(self.plan, name.as_deref(), application, self.wording);
        self.header.title.set_title(&title);
        self.widget.set_title(Some(&title));

        let shown = self.document.get();
        let listing = shown.and_then(|document| view.listing(document));
        let unreadable = self.unreadable.as_ref().and_then(|unreadable| unreadable.show(listing, self.wording));
        let holds = |condition: PlanPlaceholderCondition| match condition {
            PlanPlaceholderCondition::NoDocument => shown.is_none(),
            PlanPlaceholderCondition::While(observable) => view.get(Observable::new(observable), shown),
        };
        let placeholder = || self.placeholders.iter().find(|(shown_when, _)| holds(*shown_when)).map(|(_, page)| page);
        let collection = self.collection.borrow();
        let list = collection.as_ref().map(GnomeCollectionAdapter::column_view);
        let content: Option<gtk::Widget> = match unreadable.or_else(placeholder) {
            Some(page) => Some(page.clone().upcast()),
            None => collection.as_ref().map(|collection| collection.widget().clone().upcast()),
        };
        let list = list.cloned();
        drop(collection);
        if self.content.content() != content {
            self.content.set_content(content.as_ref());
            self.focus_content(content.as_ref(), list.as_ref());
        }

        if let Some(jobs) = &self.header.jobs {
            jobs.show(view, self.document.get());
        }
    }
}

impl GnomeSceneWindow {
    /// What has just come to be shown has the focus, and in it the list or the page's button.
    fn focus_content(&self, content: Option<&gtk::Widget>, list: Option<&gtk::ColumnView>) {
        // A dialog in the window has it, and gives it back to whatever had it before.
        if self.widget.visible_dialog().is_some() {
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

/// The two ways of a `GnomeUnreadablePlan`: a page for when there is nothing else, and a
/// banner for when there is something and not all.
#[derive(Debug)]
struct GnomeUnreadable {
    page: adw::StatusPage,
    banner: adw::Banner,
}

impl GnomeUnreadable {
    fn new(shell: &GnomeShell, plan: &GnomeUnreadablePlan) -> Self {
        let page = adw::StatusPage::builder().icon_name(&*plan.icon.0).title(shell.wording.plain(&plan.title)).build();
        page.set_child(plan.button.as_ref().and_then(|button| way_out(shell, button)).as_ref());
        let banner = adw::Banner::new(&shell.wording.plain(&plan.incomplete));
        // The words are a phrase of the app's, and not markup.
        banner.set_use_markup(false);
        Self { page, banner }
    }

    /// Brings both up to date. `Some`: the page, which is to be the content.
    fn show(&self, listing: Option<DocumentListing<'_>>, wording: GnomeWording) -> Option<&adw::StatusPage> {
        let (failure, nothing_listed) = match listing {
            Some(DocumentListing::Failed { failure, nothing_listed, .. }) => (Some(failure), nothing_listed),
            Some(DocumentListing::Underway { .. } | DocumentListing::Complete | DocumentListing::Stopped) | None => (None, false),
        };
        let is_incomplete = failure.is_some() && !nothing_listed;
        self.banner.set_revealed(is_incomplete);
        // One that is not revealed is still in the accessibility tree, and says what is not so.
        self.banner.set_visible(is_incomplete);
        let failure = failure.filter(|_| nothing_listed)?;
        self.page.set_description(Some(&wording.failure_as_markup(failure)));
        Some(&self.page)
    }
}

fn collection_adapter(shell: &GnomeShell, document: DocumentId, plan: &'static GnomeColumnViewPlan) -> Option<GnomeCollectionAdapter> {
    let declaration = shell.definition.collections.iter().find(|declared| declared.id == plan.collection);
    if declaration.is_none() {
        glib::g_critical!("diogenes", "the plan lists the collection `{}`, which is not declared; nothing is listed. Regenerate the plan.", plan.collection.0);
    }
    let parts = |declaration| GnomeCollectionAdapterParts { store: shell.store.clone(), document, declaration, plan, phrases: shell.wording.phrases };
    declaration.map(|declaration| GnomeCollectionAdapter::new(parts(declaration)))
}

fn status_page(shell: &GnomeShell, plan: &GnomeStatusPagePlan) -> adw::StatusPage {
    let wording = shell.wording;
    let page = adw::StatusPage::builder().icon_name(&*plan.icon.0).title(wording.plain(&plan.title)).build();
    if let Some(description) = &plan.description {
        page.set_description(Some(&wording.message_as_markup(description)));
    }
    page.set_child(plan.button.as_ref().and_then(|button| way_out(shell, button)).as_ref());
    page
}

/// The button of a page, with the words of its action.
fn way_out(shell: &GnomeShell, plan: &GnomeStatusPageButton) -> Option<gtk::Button> {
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

/// What a person calls the document. `None` for one inside another archive, whose temporary
/// file must not be shown (0006 D1.2) and whose name the store does not say.
fn name_of(location: &DocumentLocation) -> Option<String> {
    match location {
        DocumentLocation::File(path) => {
            let name = path.file_name().unwrap_or(path.as_os_str());
            Some(legible_text(&name.to_string_lossy()).into_owned())
        }
        DocumentLocation::Nested { .. } => None,
    }
}

impl GnomeShell {
    /// Does a command of the platform's, in `window` if it is about one.
    pub(crate) fn carry_out_catalog(&self, action: GnomeCatalogAction, window: Option<&adw::ApplicationWindow>) {
        match action {
            GnomeCatalogAction::KeyboardShortcuts => crate::dialogs::present_shortcuts(self.plan, self.wording, window),
            GnomeCatalogAction::CloseWindow => {
                if let Some(window) = window {
                    window.close();
                }
            }
            GnomeCatalogAction::CopyEntries | GnomeCatalogAction::ToggleUtilityPane => warn_not_written(format_args!("the command {action:?}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use diogenes_store::job::{JobFailure, JobId};

    use super::*;

    /// 0020 item 1: nothing read, a page; something read, a banner; and neither for a document
    /// that is merely empty, or no longer unreadable.
    #[gtk::test]
    fn a_document_that_could_not_be_read_says_so_in_one_of_two_ways() {
        let unreadable = GnomeUnreadable { page: adw::StatusPage::new(), banner: adw::Banner::new("Some Are Missing") };
        let wording = GnomeWording { phrases: &[], messages: &[] };
        let failure = JobFailure { what: "“<b>\0</b>.zip” is damaged.".to_owned(), to: None, remedy: Some("Get it again.".to_owned()), way_past: None };
        let failed = |nothing_listed| Some(DocumentListing::Failed { job: JobId(1), failure: &failure, nothing_listed });
        let shows = |listing| (unreadable.show(listing, wording).is_some(), unreadable.banner.is_revealed() && unreadable.banner.is_visible());

        assert_eq!(shows(Some(DocumentListing::Underway { job: JobId(1) })), (false, false));
        assert_eq!(shows(failed(true)), (true, false));
        assert_eq!(unreadable.page.description().as_deref(), Some("“&lt;b&gt;\u{FFFD}&lt;/b&gt;.zip” is damaged.\n\nGet it again."));
        assert_eq!(shows(failed(false)), (false, true));
        assert_eq!(shows(Some(DocumentListing::Complete)), (false, false));
        assert_eq!(shows(None), (false, false));
    }
}
