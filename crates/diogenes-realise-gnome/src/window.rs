//! The window of a scene, with a document or without (0002 D5; 0010 D1).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{
    GnomeActionGroup, GnomeCatalogAction, GnomeColumnViewPlan, GnomeInDoubtPlan, GnomePartRealisation, GnomeStatusPageButton, GnomeStatusPagePlan,
    GnomeUnreadablePlan, GnomeWindowPlan, GnomeWindowShape,
};
use diogenes_plan::PlanPlaceholderCondition;
use diogenes_store::job::JobId;
use diogenes_store::{DocumentId, DocumentListing, Intent, Store, StoreTurn, StoreView};
use diogenes_ui_model::{ContentsDoubt, Observable};
use gtk::glib;

use crate::actions::{GnomeExportedActions, export_catalog_actions, planned_action};
use crate::collection::{GnomeCollectionAdapter, GnomeCollectionAdapterParts};
use crate::header::GnomeHeaderBar;
use crate::shell::GnomeShell;
use crate::context_menu::GnomeContextMenu;
use crate::wording::{GnomeWording, name_of, warn_not_written};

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
    /// What says that other programs may show other contents, if the plan has it.
    in_doubt: Option<GnomeInDoubt>,
    document: Rc<Cell<Option<DocumentId>>>,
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
    adapter: Rc<GnomeCollectionAdapter>,
}

impl GnomeSceneWindow {
    /// An empty window, not yet presented.
    pub(crate) fn new(shell: &GnomeShell, plan: &'static GnomeWindowPlan, view: StoreView<'_>) -> Self {
        match plan.shape {
            GnomeWindowShape::ApplicationWindow => {}
            GnomeWindowShape::Dialog => warn_not_written(format_args!("the scene `{}` as a dialog", plan.scene.0)),
        }
        let document = Rc::new(Cell::new(None));
        let header = GnomeHeaderBar::new(shell.plan, plan, shell.wording, &shell.store);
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
                    shell.closing(window);
                    glib::Propagation::Proceed
                }
            }
        });

        let placeholders = plan.parts.iter().filter_map(|part| match &part.realised_as {
            GnomePartRealisation::StatusPage(page) => Some((page.shown_when, status_page(shell, page))),
            GnomePartRealisation::ColumnView(_)
            | GnomePartRealisation::Unreadable(_)
            | GnomePartRealisation::InDoubt(_)
            | GnomePartRealisation::NotRealisedHere => None,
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
        let in_doubt = plan.parts.iter().find_map(|part| match &part.realised_as {
            GnomePartRealisation::InDoubt(planned) => Some(GnomeInDoubt { banner: hidden_banner(""), plan: planned }),
            _ => None,
        });
        if let Some(in_doubt) = &in_doubt {
            content.add_top_bar(&in_doubt.banner);
        }

        Self { widget, plan, wording: shell.wording, header, content, actions, placeholders, unreadable, in_doubt, document, collection: RefCell::default() }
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
        let collection = planned.and_then(|plan| {
            let adapter = Rc::new(collection_adapter(shell, document, plan)?);
            let widget = adw::Bin::builder().child(adapter.widget()).build();
            let context_menu = plan.context_menu.as_ref().map(|menu| GnomeContextMenu::attach(&adapter, &widget, shell.plan, menu, shell.wording));
            Some(GnomeShownCollection { _context_menu: context_menu, widget, adapter })
        });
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
            collection.adapter.apply(store, turn);
        }
        self.actions.apply(store.view(), self.document.get(), &turn.changed);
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

        let shown = self.document.get();
        let listing = shown.and_then(|document| view.listing(document));
        let unreadable = self.unreadable.as_ref().and_then(|unreadable| unreadable.show(listing, self.wording));
        if let Some(in_doubt) = &self.in_doubt {
            in_doubt.show(shown.and_then(|document| view.contents_doubt(document)), self.wording);
        }
        let holds = |condition: PlanPlaceholderCondition| match condition {
            PlanPlaceholderCondition::NoDocument => shown.is_none(),
            PlanPlaceholderCondition::While(observable) => view.get(Observable::new(observable), shown),
        };
        let placeholder = || self.placeholders.iter().find(|(shown_when, _)| holds(*shown_when)).map(|(_, page)| page);
        let collection = self.collection.borrow();
        let list = collection.as_ref().map(|collection| collection.adapter.column_view());
        let content: Option<gtk::Widget> = match unreadable.or_else(placeholder) {
            Some(page) => Some(page.clone().upcast()),
            None => collection.as_ref().map(|collection| collection.widget.clone().upcast()),
        };
        let list = list.cloned();
        drop(collection);
        if self.content.content() != content {
            self.content.set_content(content.as_ref());
            self.focus_content(content.as_ref(), list.as_ref());
        }

        if let Some(jobs) = &self.header.jobs {
            jobs.show(view, self.document.get(), untold);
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
                    window.close();
                }
            }
            GnomeCatalogAction::NewWindow => {
                self.open_empty_window();
            }
            GnomeCatalogAction::ShowOperations => self.show_operations(),
            GnomeCatalogAction::CopyEntries | GnomeCatalogAction::ToggleUtilityPane => {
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
