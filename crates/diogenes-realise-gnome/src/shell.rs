//! The application: its windows, and what happens in them in a turn (0003 D4; 0017 item 4).

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeSet;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeActionGroup, GnomePlan, GnomeWindowPlan};
use diogenes_plan::{DocumentPlacementPlan, DocumentToPlace, HousedWindow, PlacedIn, place_document};
use diogenes_store::{
    ChangeSink, DocumentId, DocumentLocation, Intent, RequestOrigin, Store, StoreDiagnostic, StoreHandle, StorePlatformRequest, StoreTurn, StoreView, legible_text,
};
use diogenes_ui_model::{AppDefinition, SceneDeclaration, SceneId};
use gtk::{gio, glib};

use crate::actions::{GnomeExportedActions, carry_out, export_catalog_actions, set_accelerators};
use crate::facts::GnomeFactDialogs;
use crate::job::GnomeJobPresence;
use crate::prompt::GnomePrompts;
use crate::refusal::{GnomeToldRefusals, GnomeUnreachable, operation_that_opens};
use crate::setting_storage::GnomeWindowMemory;
use crate::settings::GnomeSettingsSurface;
use crate::window::GnomeSceneWindow;
use crate::wording::{GnomeWording, warn_not_written};

/// The running app, on the UI thread.
///
/// Everything here is reached through a shared reference, because GTK calls back while it is
/// being called: closing a window, presenting one or moving the focus runs our own handlers
/// before it returns. Hence the rule for the cells: **none is borrowed while GTK is called.**
/// A list that is gone through is copied out first.
#[derive(Debug)]
pub(crate) struct GnomeShell {
    this: Weak<Self>,
    pub(crate) app: adw::Application,
    pub(crate) plan: &'static GnomePlan,
    pub(crate) definition: &'static AppDefinition,
    pub(crate) store: StoreHandle,
    pub(crate) wording: GnomeWording,
    app_actions: OnceCell<GnomeExportedActions>,
    windows: RefCell<Vec<Rc<GnomeSceneWindow>>>,
    prompts: GnomePrompts,
    pub(crate) refusals: GnomeToldRefusals,
    pub(crate) settings: GnomeSettingsSurface,
    pub(crate) facts: GnomeFactDialogs,
    pub(crate) memory: GnomeWindowMemory,
    pub(crate) jobs: GnomeJobPresence,
    /// An app without a window ends. This keeps it until a turn in which nothing waits to be opened any more: by then a
    /// document that was asked for has its window (0066 section 6). What keeps it for a job is in `jobs`, and for what is
    /// told by itself in `refusals`.
    opening: RefCell<Option<gio::ApplicationHoldGuard>>,
    /// How many of the store's diagnostics have been written to the log.
    diagnostics_logged: Cell<u64>,
}

impl GnomeShell {
    pub(crate) fn new(plan: &'static GnomePlan, definition: &'static AppDefinition, store: StoreHandle, memory: GnomeWindowMemory) -> Rc<Self> {
        let app = adw::Application::builder().application_id(definition.identity.id).flags(gio::ApplicationFlags::HANDLES_OPEN).build();
        let shell = Rc::new_cyclic(|this| Self {
            this: this.clone(),
            jobs: GnomeJobPresence::new(&app, plan, definition, &store),
            app,
            plan,
            definition,
            store,
            wording: GnomeWording::of(definition),
            app_actions: OnceCell::new(),
            windows: RefCell::default(),
            prompts: GnomePrompts::default(),
            refusals: GnomeToldRefusals::default(),
            settings: GnomeSettingsSurface::default(),
            facts: GnomeFactDialogs::default(),
            memory,
            opening: RefCell::default(),
            diagnostics_logged: Cell::new(0),
        });

        // GTK's handlers hold it weakly: it holds the application, and so them.
        let weak = shell.weak();
        shell.app.connect_startup(move |_| {
            if let Some(shell) = weak.upgrade() {
                shell.start();
            }
        });
        let weak = shell.weak();
        shell.app.connect_activate(move |_| {
            if let Some(shell) = weak.upgrade() {
                shell.activated();
            }
        });
        let weak = shell.weak();
        shell.app.connect_open(move |_, files, _| {
            if let Some(shell) = weak.upgrade() {
                shell.open(files);
            }
        });
        shell
    }

    pub(crate) fn weak(&self) -> Weak<Self> {
        self.this.clone()
    }

    fn start(&self) {
        glib::set_application_name(self.definition.identity.display_name);
        // An action of the application's is about the document in front, and only here is
        // it known which that is (`ActionContext::document`).
        let in_front = |shell: &Self| shell.front_window().and_then(|window| window.document());
        let actions = self.store.with(|store| GnomeExportedActions::export(&self.app, GnomeActionGroup::App, self, in_front, store.view()));
        self.app_actions.set(actions).expect("GApplication starts up once");
        let _never_disabled = export_catalog_actions(&self.app, GnomeActionGroup::App, self, |shell, action| shell.carry_out_catalog(action, shell.window_for(None).as_ref()));
        set_accelerators(&self.app, self.plan);
        let weak = self.weak();
        self.jobs.begin(move || {
            if let Some(shell) = weak.upgrade() {
                shell.store.with(|store| shell.show_jobs(store.view()));
            }
        });
        let weak = self.weak();
        self.jobs.not_done.begin(move || {
            if let Some(shell) = weak.upgrade() {
                shell.store.with(|store| shell.tell_what_was_not_done(store.view()));
            }
        });
    }

    /// Started with nothing to open, or started again while it runs: then it comes to the front.
    fn activated(&self) {
        if let Some(window) = self.front_window() {
            window.widget.present();
            return;
        }
        self.open_empty_window();
    }

    /// One more window, without a document, whatever else is open.
    pub(crate) fn open_empty_window(&self) -> Option<Rc<GnomeSceneWindow>> {
        let plan = self.planned_window(self.plan.empty_start.window)?;
        let window = self.store.with(|store| {
            let window = self.add_window(plan, store.view());
            window.show(store.view(), self.definition.identity.display_name, &self.jobs.untold());
            window
        });
        window.widget.present();
        // There is a window again, for jobs that had none.
        self.store.with(|store| self.show_jobs(store.view()));
        Some(window)
    }

    /// `GnomeCatalogAction::ShowOperations`.
    pub(crate) fn show_operations(&self) {
        let window = match self.front_window() {
            Some(window) => {
                window.widget.present();
                Some(window)
            }
            None => self.open_empty_window(),
        };
        if let Some(window) = window {
            window.show_operations();
        }
    }

    /// From a file manager or a command line. The windows come in a turn that follows.
    fn open(&self, files: &[gio::File]) {
        let (mut locations, mut unreachable) = (Vec::with_capacity(files.len()), Vec::new());
        for file in files {
            // `GFile` has made it absolute against the directory of whoever started us, which
            // may be another process.
            let path = file.path().map(std::path::absolute);
            match path {
                Some(Ok(path)) => locations.push(DocumentLocation::File(path)),
                Some(Err(_)) | None => unreachable.push(file.clone()),
            }
        }
        if !unreachable.is_empty() {
            // From outside, and so on none of our windows: with none open, this is all there is to see, and it keeps the app.
            let unreachable = GnomeUnreachable::Opened { by: operation_that_opens(self.plan, self.definition), files: unreachable };
            match locations.is_empty() {
                true => self.refusals.tell_of_the_unreachable(self, &unreachable, None, None),
                false => self.refusals.tell_when_the_rest_is_open(unreachable),
            }
        }
        if locations.is_empty() {
            return;
        }
        // One gesture, and so one request, however many files.
        self.opening.replace(Some(self.app.hold()));
        self.store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
    }

    // ---- windows ----------------------------------------------------------

    fn windows(&self) -> Vec<Rc<GnomeSceneWindow>> {
        self.windows.borrow().clone()
    }

    /// The one in front first. GTK keeps an app's windows by when each last had the focus.
    fn windows_from_the_front(&self) -> Vec<Rc<GnomeSceneWindow>> {
        let by_focus = self.app.windows();
        let mut windows = self.windows();
        windows.sort_by_key(|window| by_focus.iter().position(|other| other == window.widget.upcast_ref::<gtk::Window>()).unwrap_or(usize::MAX));
        windows
    }

    fn front_window(&self) -> Option<Rc<GnomeSceneWindow>> {
        let windows = self.windows();
        let active = self.app.active_window();
        windows.iter().find(|window| active.as_ref() == Some(window.widget.upcast_ref())).or(windows.last()).cloned()
    }

    /// The window of `document`; else the one in front.
    pub(crate) fn window_for(&self, document: Option<DocumentId>) -> Option<adw::ApplicationWindow> {
        document.and_then(|document| self.window_of(document)).or_else(|| self.front_window().map(|window| window.widget.clone()))
    }

    /// The window of `document`, and no other.
    pub(crate) fn window_of(&self, document: DocumentId) -> Option<adw::ApplicationWindow> {
        self.scene_window_of(document).map(|window| window.widget.clone())
    }

    pub(crate) fn scene_window(&self, widget: &adw::ApplicationWindow) -> Option<Rc<GnomeSceneWindow>> {
        self.windows().into_iter().find(|window| window.widget == *widget)
    }

    pub(crate) fn scene_window_of(&self, document: DocumentId) -> Option<Rc<GnomeSceneWindow>> {
        self.windows().into_iter().find(|window| window.document() == Some(document))
    }

    pub(crate) fn planned_window(&self, scene: SceneId) -> Option<&'static GnomeWindowPlan> {
        let planned = self.plan.windows.iter().find(|window| window.scene == scene);
        if planned.is_none() {
            glib::g_critical!("diogenes", "the plan has no window for the scene `{}`. This is a mistake in the resolver.", scene.0);
        }
        planned
    }

    /// The scene a document is shown in: the one the definition declares for browsing one.
    ///
    /// The store does not say which *kind* of document has opened. With two kinds, and
    /// a scene for each, this could not choose.
    fn planned_document_window(&self) -> Option<&'static GnomeWindowPlan> {
        let is_browser = |scene: SceneId| self.definition.scenes.iter().any(|declared| matches!(declared, SceneDeclaration::Browser(browser) if browser.id == scene));
        let planned = self.plan.windows.iter().find(|window| is_browser(window.scene));
        if planned.is_none() {
            glib::g_critical!("diogenes", "a document has opened and the plan has no window for one. This is a mistake in the resolver.");
        }
        planned
    }

    fn add_window(&self, plan: &'static GnomeWindowPlan, view: StoreView<'_>) -> Rc<GnomeSceneWindow> {
        let window = Rc::new(GnomeSceneWindow::new(self, plan, view));
        self.windows.borrow_mut().push(Rc::clone(&window));
        window
    }

    /// A command closes `window`. With a job's question in front no key and no click gets to a command, so it is a program that asks,
    /// and a question does not hold up a program (0027 item 2.2). It is put again when the window has gone (0027 item 2.3).
    ///
    /// What a person's request to close comes to is the plan's to say, and `prompt::alert`'s to do (0049).
    pub(crate) fn close_by_command(&self, window: &adw::ApplicationWindow) {
        match self.scene_window(window).and_then(|ours| ours.document()) {
            Some(document) if self.prompts.a_job_asks_in_front_of(window) => self.store.dispatch(Intent::CloseRequested { documents: vec![document] }),
            _ => window.close(),
        }
    }

    /// `window`, which has no document, is closing of itself.
    pub(crate) fn closing(&self, window: &adw::ApplicationWindow) {
        self.store.with(|store| {
            self.forget(window, store.view());
            self.show_jobs(store.view());
        });
    }

    /// `window` is not ours any more. To be called before it is destroyed, since what asks in it would
    /// take that for an answer.
    fn forget(&self, window: &adw::ApplicationWindow, view: StoreView<'_>) {
        self.prompts.leave(self, window, view);
        self.refusals.leave(window);
        self.settings.leave(window);
        self.facts.leave(window);
        self.jobs.reports.leave(window.upcast_ref());
        self.jobs.not_done.leave(window);
        let gone = {
            let mut windows = self.windows.borrow_mut();
            let at = windows.iter().position(|known| known.widget == *window);
            at.map(|at| windows.remove(at))
        };
        // Dropped with the list released, for the widgets that go with it.
        drop(gone);
    }

    /// `GnomeActionEffect::CloseEveryWindow`. Those with a document go in the turn that finds it closed.
    /// Nothing ends the process: it ends by itself, once nothing holds it.
    ///
    /// The small window for jobs stays, with whatever runs in it and with an end that nobody has read: that is written down nowhere
    /// else yet (0053 section 8).
    pub(crate) fn close_every_window(&self) {
        self.store.with(|store| {
            let documents: Vec<_> = store.view().documents().collect();
            for window in self.windows().iter().filter(|window| window.document().is_none()) {
                self.forget(&window.widget, store.view());
                window.widget.destroy();
            }
            if !documents.is_empty() {
                self.store.dispatch(Intent::CloseRequested { documents });
            }
        });
        self.jobs.close_report_by_itself();
        self.jobs.not_done.close_all();
        self.refusals.close_all();
        self.settings.close();
    }

    /// To be called whenever a window has come or gone, with every window up to date.
    fn show_jobs(&self, view: StoreView<'_>) {
        for (at, window) in self.windows().iter().enumerate() {
            window.show_leftovers(if at == 0 { view.leftovers() } else { &[] });
        }
        self.jobs.show(view, !self.windows.borrow().is_empty());
    }

    /// Jobs that failed, or left something behind, over each window in which nothing else is asked or told. A file dialog of the desktop asks too, though
    /// it is none of libadwaita's.
    fn tell_what_was_not_done(&self, view: StoreView<'_>) {
        self.jobs.not_done.show(|window| self.prompts.is_asking_in(window, view));
    }

    // ---- a turn -----------------------------------------------------------

    fn close_windows_of_closed_documents(&self, view: StoreView<'_>) {
        for window in self.windows() {
            if window.document().is_some_and(|document| view.location(document).is_none()) {
                self.forget(&window.widget, view);
                // Not `close`, which would ask the store again.
                window.widget.destroy();
            }
        }
    }

    /// Gives every document that has no window the one that [`place_document`] says, and
    /// answers with the windows that took one. Before any window closes: a document may take
    /// the place of one that has left the store.
    fn place_new_documents(&self, view: StoreView<'_>) -> Vec<Rc<GnomeSceneWindow>> {
        let mut took = Vec::new();
        for (document, opening) in view.documents().filter_map(|document| Some((document, view.opening(document)?))) {
            // Anew for each: the one before may have made a window, or filled an empty one.
            let windows = self.windows_from_the_front();
            let is_placed = |document: DocumentId| windows.iter().any(|window| window.document() == Some(document));
            if is_placed(document) {
                continue;
            }
            let Some(plan) = self.planned_document_window() else { continue };

            let held: Vec<Option<DocumentId>> = windows.iter().map(|window| window.document()).collect();
            let housed = windows.iter().zip(&held).map(|(window, held)| HousedWindow { documents: held.as_slice(), is_asking: self.prompts.is_asking_in(&window.widget, view) });
            let of_the_same_request = |other: DocumentId| view.opening(other).is_some_and(|other| other.request == opening.request);
            let asked_with: Vec<DocumentId> = view.documents().filter(|other| of_the_same_request(*other) && is_placed(*other)).collect();
            let new = DocumentToPlace { instead_of: opening.instead_of, asked_beside: opening.asked_beside, asked_with: &asked_with };
            let placement = plan.housing.as_ref().map_or(DocumentPlacementPlan::ONE_EACH, |housing| housing.housing.placement());

            let window = match place_document(placement, &new, &housed.collect::<Vec<_>>()) {
                PlacedIn::InsteadOf { window, document: _ } | PlacedIn::Empty { window } => Rc::clone(&windows[window]),
                PlacedIn::NewWindow => self.add_window(plan, view),
                PlacedIn::AddedTo { .. } => {
                    warn_not_written(format_args!("a window with several documents, as the plan has for the scene `{}`", plan.scene.0));
                    self.add_window(plan, view)
                }
            };
            window.take_document(self, document);
            took.push(window);
        }
        took
    }

    /// Into the log, for whoever maintains the app. What a job says of itself is mostly how it is
    /// getting on, and shows only when asked for (`G_MESSAGES_DEBUG=diogenes`).
    fn log_diagnostics(&self, store: &Store) {
        let logged = self.diagnostics_logged.get();
        let forgotten = store.diagnostics_forgotten();
        let mut count = forgotten;
        for diagnostic in store.diagnostics() {
            count += 1;
            if count > logged {
                let line = diagnostic.to_string();
                let line = legible_text(&line);
                match diagnostic {
                    StoreDiagnostic::Job { .. } => glib::g_info!("diogenes", "{line}"),
                    _ => glib::g_message!("diogenes", "{line}"),
                }
            }
        }
        self.diagnostics_logged.set(count);
    }
}

/// Brings the app up to date with the store, in the order that
/// [`ChangeSink::apply`] rules.
#[derive(Debug)]
pub(crate) struct GnomeChangeSink(pub(crate) Rc<GnomeShell>);

impl ChangeSink for GnomeChangeSink {
    fn apply(&mut self, store: &Store, turn: &StoreTurn) {
        let (shell, view) = (&*self.0, store.view());
        shell.log_diagnostics(store);
        let ends = shell.jobs.hear_of_ends(view);

        let took_documents = shell.place_new_documents(view);
        shell.close_windows_of_closed_documents(view);
        for window in shell.windows() {
            // What a list that was made just now shows is of now, and the turn is of before.
            let lists_already = took_documents.iter().any(|other| Rc::ptr_eq(other, &window));
            window.apply(store, turn, lists_already);
        }
        if let Some(actions) = shell.app_actions.get() {
            // Of no document: what waits for one is not among them (0025 item 1, C14).
            actions.apply(view, None, turn);
        }

        let untold: BTreeSet<_> = shell.jobs.untold();
        for window in shell.windows() {
            window.show(view, shell.definition.identity.display_name, &untold);
            window.show_facts(view, turn);
        }
        shell.jobs.tell_ends(view, &ends, &shell.windows());
        let opened = took_documents.last().map(|window| window.widget.clone());
        for window in took_documents {
            window.widget.present();
        }
        shell.facts.apply(view, turn);
        shell.settings.apply(view, &turn.settings_changed);
        shell.prompts.show(shell, view);
        shell.refusals.tell(shell, turn, opened.as_ref());
        // After whatever answers somebody, so that it is over none of that.
        shell.tell_what_was_not_done(view);

        for request in &turn.platform_requests {
            match *request {
                // Its documents have their windows by now, like any other.
                StorePlatformRequest::OpenServed { .. } => {}
                StorePlatformRequest::CarryOut { action, document } => carry_out(shell, action, document),
                // Every document has closed by now, and each job that outlives windows has ended.
                StorePlatformRequest::QuitDecided { ends: true } => shell.close_every_window(),
                StorePlatformRequest::QuitDecided { ends: false } => {}
                StorePlatformRequest::BringForward { document } => {
                    if let Some(window) = shell.window_for(Some(document)) {
                        window.present();
                    }
                }
            }
        }

        // Only now, when every document has its window: this is what may end the process.
        shell.show_jobs(view);
        let hold = view.is_a_request_waiting().then(|| shell.app.hold());
        // The new one first, so that it is held all along.
        let opened = shell.opening.replace(hold);
        drop(opened);
    }
}
