//! The application: its windows, and what happens in them in a turn (0003 D4; 0017 item 4).

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeActionGroup, GnomePlan, GnomeWindowPlan};
use diogenes_store::{
    ChangeSink, DocumentId, DocumentLocation, Intent, PromptAnswer, PromptId, PromptQuestion, RequestOrigin, Store, StoreDiagnostic, StoreHandle, StorePlatformRequest,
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
    /// The questions being asked, and the task that asks each.
    asked: RefCell<BTreeMap<PromptId, Option<glib::JoinHandle<()>>>>,
    /// An app without a window ends. This keeps it while the store still has work: a document
    /// whose window comes in the next turn, a job that outlives its window.
    kept_alive: RefCell<Option<gio::ApplicationHoldGuard>>,
    quitting: Cell<bool>,
    /// How many of the store's diagnostics have been written to the log.
    diagnostics_logged: Cell<u64>,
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
        for file in files {
            // `GFile` has made it absolute against the directory of whoever started us, which
            // may be another process.
            let path = file.path().map(std::path::absolute);
            match path {
                Some(Ok(path)) => self.store.dispatch(Intent::OpenRequested { location: DocumentLocation::File(path), origin: RequestOrigin::FileManager }),
                Some(Err(_)) | None => {
                    glib::g_warning!("diogenes", "“{}” has no path on this machine, and only what has one can be opened. Copy it here first.", file.uri());
                }
            }
        }
        self.keep_alive(true);
    }

    // ---- windows ----------------------------------------------------------

    fn windows(&self) -> Vec<Rc<GnomeSceneWindow>> {
        self.windows.borrow().clone()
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
        self.quitting.set(true);
        self.store.dispatch(Intent::QuitRequested);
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

    /// A window for each document that has none. The empty one takes the first: it is
    /// what is titled after the app "while no document is open".
    fn open_windows_for_new_documents(&self, view: StoreView<'_>) -> Vec<Rc<GnomeSceneWindow>> {
        let mut opened = Vec::new();
        for document in view.documents() {
            let windows = self.windows();
            if windows.iter().any(|window| window.document() == Some(document)) {
                continue;
            }
            let empty = windows.into_iter().find(|window| window.document().is_none());
            let window = empty.or_else(|| self.planned_document_window().map(|plan| self.add_window(plan, view)));
            if let Some(window) = window {
                window.take_document(self, document);
                opened.push(window);
            }
        }
        opened
    }

    fn show_prompts(&self, view: StoreView<'_>) {
        let gone: Vec<_> = {
            let mut asked = self.asked.borrow_mut();
            let ids: Vec<_> = asked.keys().copied().filter(|id| !view.prompts().any(|(open, _)| open == *id)).collect();
            ids.into_iter().filter_map(|id| asked.remove(&id).flatten()).collect()
        };
        // Taking the task down takes its dialog down. For one that has answered it does nothing.
        gone.iter().for_each(glib::JoinHandle::abort);

        for (id, question) in view.prompts() {
            if self.asked.borrow().contains_key(&id) {
                continue;
            }
            let task = self.ask(id, question, view);
            self.asked.borrow_mut().insert(id, task);
        }
    }

    fn ask(&self, prompt: PromptId, question: &PromptQuestion, view: StoreView<'_>) -> Option<glib::JoinHandle<()>> {
        if let PromptQuestion::Gather { action, initial, .. } = question
            && let Some(plan) = self.plan.gathering.iter().find(|planned| planned.action == *action)
        {
            let gathering = GnomeGathering {
                prompt,
                plan,
                definition: self.definition,
                wording: self.wording,
                store: self.store.clone(),
                parent: self.window_for(view.prompt_document(prompt)),
                initial: initial.clone(),
            };
            // Begins from the loop, when this turn is over.
            return Some(glib::spawn_future_local(gathering.ask()));
        }
        // Left alone it would wait for ever, and dismissing is the least destructive of
        // its answers (0002 D7.3).
        warn_not_written(format_args!("an answer to {question:?}"));
        self.store.dispatch(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed });
        None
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

        shell.close_windows_of_closed_documents(view);
        for window in shell.windows() {
            window.apply(store, turn);
        }
        if let Some(actions) = shell.app_actions.get() {
            actions.apply(view, &turn.changed);
        }

        let opened = shell.open_windows_for_new_documents(view);
        for window in shell.windows() {
            window.show(view, shell.definition.identity.display_name);
        }
        for window in opened {
            window.widget.present();
        }
        shell.show_prompts(view);

        for request in &turn.platform_requests {
            match *request {
                StorePlatformRequest::CarryOut { action, document } => carry_out(shell, action, document),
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
