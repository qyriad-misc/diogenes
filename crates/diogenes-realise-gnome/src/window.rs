//! The window of a scene, with a document or without (0002 D5; 0010 D1).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{
    GnomeActionGroup, GnomeCatalogAction, GnomeColumnViewPlan, GnomePartRealisation, GnomeStatusPagePlan, GnomeWindowPlan, GnomeWindowShape,
};
use diogenes_store::{DocumentId, DocumentLocation, Intent, Store, StoreTurn, StoreView, legible_text};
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
/// It begins without a document or with one, and is given one at most once. It never goes
/// back to having none: when its document leaves the store, it closes.
#[derive(Debug)]
pub(crate) struct GnomeSceneWindow {
    pub(crate) widget: adw::ApplicationWindow,
    plan: &'static GnomeWindowPlan,
    wording: GnomeWording,
    header: GnomeHeaderBar,
    content: adw::ToolbarView,
    actions: GnomeExportedActions,
    /// What stands in for the content, and when, in the plan's order.
    placeholders: Vec<(Observable<bool>, adw::StatusPage)>,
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
                    shell.store.dispatch(Intent::CloseRequested { document });
                    glib::Propagation::Stop
                }
                None => {
                    shell.forget(window);
                    glib::Propagation::Proceed
                }
            }
        });

        let placeholders = plan.parts.iter().filter_map(|part| match &part.realised_as {
            GnomePartRealisation::StatusPage(page) => Some((Observable::new(page.shown_when), status_page(shell, page))),
            GnomePartRealisation::ColumnView(_) | GnomePartRealisation::NotRealisedHere => None,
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

        Self { widget, plan, wording: shell.wording, header, content, actions, placeholders, document, collection: RefCell::default() }
    }

    pub(crate) fn document(&self) -> Option<DocumentId> {
        self.document.get()
    }

    /// Gives an empty window its document.
    pub(crate) fn take_document(&self, shell: &GnomeShell, document: DocumentId) {
        debug_assert!(self.document.get().is_none(), "a window is given a document once");
        self.document.set(Some(document));

        let planned = self.plan.parts.iter().find_map(|part| match &part.realised_as {
            GnomePartRealisation::ColumnView(plan) => Some(plan),
            _ => None,
        });
        let collection = planned.and_then(|plan| collection_adapter(shell, document, plan));
        *self.collection.borrow_mut() = collection;
    }

    /// The first half of a turn: the rows, and which actions can be used.
    pub(crate) fn apply(&self, store: &Store, turn: &StoreTurn) {
        // Borrowed while GTK calls back into the adapter. Nothing it calls reaches this
        // cell: only `take_document` writes it, and that is called from a turn, which cannot begin in a turn.
        if let Some(collection) = &*self.collection.borrow() {
            collection.apply(store, turn);
        }
        self.actions.apply(store.view(), &turn.changed);
    }

    /// Everything that is compared and not announced: title, content, jobs.
    pub(crate) fn show(&self, view: StoreView<'_>, application: &str) {
        let name = self.document.get().and_then(|document| view.location(document)).and_then(name_of);
        let title = GnomeHeaderBar::title_of(self.plan, name.as_deref(), application, self.wording);
        self.header.title.set_title(&title);
        self.widget.set_title(Some(&title));

        let placeholder = self.placeholders.iter().find(|(shown_when, _)| view.get(*shown_when)).map(|(_, page)| page);
        let collection = self.collection.borrow();
        let content: Option<&gtk::Widget> = match placeholder {
            Some(page) => Some(page.upcast_ref()),
            None => collection.as_ref().map(|collection| collection.widget().upcast_ref()),
        };
        if self.content.content().as_ref() != content {
            self.content.set_content(content);
        }

        if let Some(jobs) = &self.header.jobs {
            jobs.show(view, self.document.get());
        }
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
    if let Some(planned) = &plan.button
        && let Some(action) = planned_action(shell.plan, planned.action)
    {
        let button = gtk::Button::builder()
            .label(wording.with_mnemonic(&action.label))
            .use_underline(true)
            .action_name(planned.action.detailed())
            .halign(gtk::Align::Center)
            .css_classes(["pill"])
            .build();
        if planned.suggested {
            button.add_css_class("suggested-action");
        }
        page.set_child(Some(&button));
    }
    page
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
