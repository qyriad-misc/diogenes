//! The application: its windows, and what happens in them in a turn (0003 D4; 0017 item 4).

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeActionGroup, GnomePlan, GnomeWindowPlan};
use diogenes_plan::{DocumentPlacementPlan, DocumentToPlace, HousedWindow, PlacedIn, place_document};
use diogenes_store::{
    ChangeSink, DocumentId, DocumentLocation, Intent, PromptAnswer, PromptId, PromptQuestion, RequestAttendance, RequestOrigin, Store, StoreDiagnostic, StoreHandle, StorePlatformRequest,
    StoreTurn, StoreView, legible_text,
};
use diogenes_ui_model::{AppDefinition, SceneDeclaration, SceneId};
use gtk::{gio, glib};

use crate::actions::{GnomeExportedActions, carry_out, export_catalog_actions, set_accelerators};
use crate::gather::GnomeGathering;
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
    /// The questions being asked.
    asked: RefCell<BTreeMap<PromptId, GnomeAskedPrompt>>,
    /// An app without a window ends. This keeps it while the store still has work: a document
    /// whose window comes in the next turn, a job that outlives its window.
    kept_alive: RefCell<Option<gio::ApplicationHoldGuard>>,
    quitting: Cell<bool>,
    /// How many of the store's diagnostics have been written to the log.
    diagnostics_logged: Cell<u64>,
}

/// A question that has been put.
#[derive(Debug, Default)]
struct GnomeAskedPrompt {
    /// What asks it. `None`: nobody could be asked.
    task: Option<glib::JoinHandle<()>>,
    /// The window it is asked in, which is not to be given a document meanwhile. The store does
    /// not know it: a question that is about no document is put in the window in front.
    window: Option<adw::ApplicationWindow>,
}

impl GnomeShell {
    pub(crate) fn new(plan: &'static GnomePlan, definition: &'static AppDefinition, store: StoreHandle) -> Rc<Self> {
        let app = adw::Application::builder().application_id(definition.identity.id).flags(gio::ApplicationFlags::HANDLES_OPEN).build();
        let shell = Rc::new_cyclic(|this| Self {
            this: this.clone(),
            app,
            plan,
            definition,
            store,
            wording: GnomeWording::of(definition),
            app_actions: OnceCell::new(),
            windows: RefCell::default(),
            asked: RefCell::default(),
            kept_alive: RefCell::default(),
            quitting: Cell::new(false),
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
        export_catalog_actions(&self.app, GnomeActionGroup::App, self, |shell, action| shell.carry_out_catalog(action, shell.window_for(None).as_ref()));
        set_accelerators(&self.app, self.plan);
        crate::jobs::warn_of_surfaces_not_written(self.plan);
    }

    /// Started with nothing to open, or started again while it runs: then it comes to the front.
    fn activated(&self) {
        if let Some(window) = self.front_window() {
            window.widget.present();
            return;
        }
        let Some(plan) = self.planned_window(self.plan.empty_start.window) else { return };
        let window = self.store.with(|store| {
            let window = self.add_window(plan, store.view());
            window.show(store.view(), self.definition.identity.display_name);
            window
        });
        window.widget.present();
    }

    /// From a file manager or a command line. The windows come in the turn that follows.
    fn open(&self, files: &[gio::File]) {
        let mut locations = Vec::with_capacity(files.len());
        for file in files {
            // `GFile` has made it absolute against the directory of whoever started us, which
            // may be another process.
            let path = file.path().map(std::path::absolute);
            match path {
                Some(Ok(path)) => locations.push(DocumentLocation::File(path)),
                Some(Err(_)) | None => {
                    glib::g_warning!("diogenes", "“{}” has no path on this machine, and only what has one can be opened. Copy it here first.", file.uri());
                }
            }
        }
        if locations.is_empty() {
            return;
        }
        // One gesture, and so one request, however many files.
        self.store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
        self.keep_alive(true);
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
        let of_document = document.and_then(|document| self.windows().into_iter().find(|window| window.document() == Some(document)));
        of_document.or_else(|| self.front_window()).map(|window| window.widget.clone())
    }

    fn planned_window(&self, scene: SceneId) -> Option<&'static GnomeWindowPlan> {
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

    /// `window` is closing of itself.
    pub(crate) fn forget(&self, window: &adw::ApplicationWindow) {
        let gone = {
            let mut windows = self.windows.borrow_mut();
            let at = windows.iter().position(|known| known.widget == *window);
            at.map(|at| windows.remove(at))
        };
        // Dropped with the list released, for the widgets that go with it.
        drop(gone);
    }

    pub(crate) fn quit(&self) {
        self.store.dispatch(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    }

    fn keep_alive(&self, needed: bool) {
        let let_go = {
            let mut kept = self.kept_alive.borrow_mut();
            match (needed, kept.is_some()) {
                (true, false) => {
                    *kept = Some(self.app.hold());
                    None
                }
                (false, true) => kept.take(),
                (true, true) | (false, false) => None,
            }
        };
        drop(let_go);
    }

    // ---- a turn -----------------------------------------------------------

    fn close_windows_of_closed_documents(&self, view: StoreView<'_>) {
        for window in self.windows() {
            if window.document().is_some_and(|document| view.location(document).is_none()) {
                self.forget(&window.widget);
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
            let housed = windows.iter().zip(&held).map(|(window, held)| HousedWindow { documents: held.as_slice(), is_asking: self.is_asking(window, view) });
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

    /// Whether a question that is still open was put in this window.
    fn is_asking(&self, window: &GnomeSceneWindow, view: StoreView<'_>) -> bool {
        let asked = self.asked.borrow();
        view.prompts().filter_map(|(prompt, _)| asked.get(&prompt)).any(|asked| asked.window.as_ref() == Some(&window.widget))
    }

    fn show_prompts(&self, view: StoreView<'_>) {
        let gone: Vec<_> = {
            let mut asked = self.asked.borrow_mut();
            let ids: Vec<_> = asked.keys().copied().filter(|id| !view.prompts().any(|(open, _)| open == *id)).collect();
            ids.into_iter().filter_map(|id| asked.remove(&id)?.task).collect()
        };
        // Taking the task down takes its dialog down. For one that has answered it does nothing.
        gone.iter().for_each(glib::JoinHandle::abort);

        for (id, question) in view.prompts() {
            if self.asked.borrow().contains_key(&id) {
                continue;
            }
            let asked = self.ask(id, question, view);
            self.asked.borrow_mut().insert(id, asked);
        }
    }

    fn ask(&self, prompt: PromptId, question: &PromptQuestion, view: StoreView<'_>) -> GnomeAskedPrompt {
        if let PromptQuestion::Gather { action, initial, .. } = question
            && let Some(plan) = self.plan.gathering.iter().find(|planned| planned.action == *action)
        {
            let window = self.window_for(view.prompt_document(prompt));
            let gathering = GnomeGathering {
                prompt,
                plan,
                definition: self.definition,
                wording: self.wording,
                store: self.store.clone(),
                parent: window.clone(),
                initial: initial.clone(),
            };
            // Begins from the loop, when this turn is over.
            return GnomeAskedPrompt { task: Some(glib::spawn_future_local(gathering.ask())), window };
        }
        // Left alone it would wait for ever, and dismissing is the least destructive of
        // its answers (0002 D7.3).
        warn_not_written(format_args!("an answer to {question:?}"));
        self.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed });
        GnomeAskedPrompt::default()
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

        let took_documents = shell.place_new_documents(view);
        shell.close_windows_of_closed_documents(view);
        for window in shell.windows() {
            // What a list that was made just now shows is of now, and the turn is of before.
            let lists_already = took_documents.iter().any(|other| Rc::ptr_eq(other, &window));
            window.apply(store, turn, lists_already);
        }
        if let Some(actions) = shell.app_actions.get() {
            // Of no document: what waits for one is not among them (0025 item 1, C14).
            actions.apply(view, None, &turn.changed);
        }

        for window in shell.windows() {
            window.show(view, shell.definition.identity.display_name);
        }
        for window in took_documents {
            window.widget.present();
        }
        shell.show_prompts(view);

        for request in &turn.platform_requests {
            match *request {
                StorePlatformRequest::CarryOut { action, document } => carry_out(shell, action, document),
                // Roadmap package M2.L puts the question and closes the windows instead (0027 item 5).
                // Until then a job that must not be cut off keeps the app.
                StorePlatformRequest::QuitDecided { ends } => shell.quitting.set(ends),
                StorePlatformRequest::BringForward { document } => {
                    if let Some(window) = shell.window_for(Some(document)) {
                        window.present();
                    }
                }
            }
        }

        // Only now, when every document has its window.
        shell.keep_alive(view.jobs().any(|(_, job)| job.ending.is_none()));
        if shell.quitting.get() && view.documents().next().is_none() {
            shell.app.quit();
        }
    }
}
