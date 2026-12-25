//! The application: what happens in a turn, and which document is in which window.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{KdeApplication, KdeQtObjectGone, KdeQtParented, KdeUiThread, KdeWidgetMethods, qt};
use diogenes_plan::kde::{KdeBeforeConsequence, KdeGatheringDialog, KdePlan, KdeWindowPlan};
use diogenes_store::{
    ChangeSink, DocumentId, DocumentLocation, Intent, PromptAnswer, PromptId, PromptQuestion, RequestOrigin, Store, StoreDiagnostic, StoreHandle,
    StorePlatformRequest, StoreTurn, StoreView,
};
use diogenes_ui_model::{ActionId, AppDefinition, SceneDeclaration, SceneId};

use crate::gather::ask_for_file;
use crate::window::KdeSceneWindow;
use crate::wording::{KdeWording, report, report_not_written};

/// Everything the realiser has. One per process, on the UI thread.
#[derive(Debug)]
pub(crate) struct KdeShell {
    this: Weak<Self>,
    pub(crate) plan: &'static KdePlan,
    pub(crate) definition: &'static AppDefinition,
    pub(crate) store: StoreHandle,
    pub(crate) wording: KdeWording,
    windows: RefCell<Vec<Rc<KdeSceneWindow>>>,
    /// The prompts that have been shown, each with the dialog that asks, if one does.
    asked: RefCell<BTreeMap<PromptId, Option<KdeQtParented<qt::QFileDialog>>>>,
    /// The first turn is over, and so there is or has been a window.
    has_begun: Cell<bool>,
    quitting: Cell<bool>,
    /// How many of the store's diagnostics have been reported.
    diagnostics_reported: Cell<u64>,
}

impl KdeShell {
    pub(crate) fn new(plan: &'static KdePlan, definition: &'static AppDefinition, store: StoreHandle) -> Rc<Self> {
        Rc::new_cyclic(|this| Self {
            this: this.clone(),
            plan,
            definition,
            store,
            wording: KdeWording::of(definition),
            windows: RefCell::default(),
            asked: RefCell::default(),
            has_begun: Cell::new(false),
            quitting: Cell::new(false),
            diagnostics_reported: Cell::new(0),
        })
    }

    pub(crate) fn weak(&self) -> Weak<Self> {
        self.this.clone()
    }

    pub(crate) fn run_turn(self: &Rc<Self>, ui: KdeUiThread) {
        self.store.run_turn(&mut KdeChangeSink { ui, shell: Rc::clone(self) });
    }

    /// From a file manager or a command line. The windows come in the turn that follows.
    pub(crate) fn open_files(&self, files: impl IntoIterator<Item = PathBuf>) {
        for file in files {
            self.store.dispatch(Intent::OpenRequested { location: DocumentLocation::File(file), origin: RequestOrigin::FileManager });
        }
    }

    /// The program was started while it runs. With nothing to open, it comes to the front.
    pub(crate) fn started_again(&self, ui: KdeUiThread, files: Vec<PathBuf>) {
        if !files.is_empty() {
            return self.open_files(files);
        }
        if let Some(window) = self.front_window(ui) {
            let _ = window.widget.bring_to_front(ui); // Gone: closed just now.
        }
    }

    // ---- windows ----------------------------------------------------------

    fn windows(&self) -> Vec<Rc<KdeSceneWindow>> {
        self.windows.borrow().clone()
    }

    fn front_window(&self, ui: KdeUiThread) -> Option<Rc<KdeSceneWindow>> {
        let windows = self.windows();
        windows.iter().find(|window| window.widget.is_active_window(ui) == Ok(true)).or(windows.last()).cloned()
    }

    pub(crate) fn window_of(&self, document: DocumentId) -> Option<Rc<KdeSceneWindow>> {
        self.windows().into_iter().find(|window| window.document() == Some(document))
    }

    /// The window of `document`; else the one in front.
    fn window_for(&self, ui: KdeUiThread, document: Option<DocumentId>) -> Option<Rc<KdeSceneWindow>> {
        document.and_then(|document| self.window_of(document)).or_else(|| self.front_window(ui))
    }

    fn planned_window(&self, scene: SceneId) -> Option<&'static KdeWindowPlan> {
        let planned = self.plan.windows.iter().find(|window| window.scene == scene);
        if planned.is_none() {
            report(format_args!("the plan has no window for the scene `{}`. This is a mistake in the resolver.", scene.0));
        }
        planned
    }

    /// The scene a document is shown in: the one the definition declares for browsing one.
    ///
    /// The store does not say which *kind* of document has opened. With two kinds, and
    /// a scene for each, this could not choose.
    fn planned_document_window(&self) -> Option<&'static KdeWindowPlan> {
        let browser = self.definition.scenes.iter().find_map(|declared| match declared {
            SceneDeclaration::Browser(browser) => Some(browser.id),
            SceneDeclaration::FactSheet(_) => None,
        });
        browser.and_then(|scene| self.planned_window(scene))
    }

    fn add_window(&self, ui: KdeUiThread, plan: &'static KdeWindowPlan, view: StoreView<'_>) -> Result<Rc<KdeSceneWindow>, KdeQtObjectGone> {
        let window = Rc::new(KdeSceneWindow::new(ui, self, plan, view)?);
        self.windows.borrow_mut().push(Rc::clone(&window));
        Ok(window)
    }

    /// The window that this is the document of is closing.
    pub(crate) fn forget(&self, document: &Rc<Cell<Option<DocumentId>>>) {
        let gone = {
            let mut windows = self.windows.borrow_mut();
            let at = windows.iter().position(|window| window.is_of(document));
            at.map(|at| windows.remove(at))
        };
        // Dropped with the list released, for the model that goes with it.
        drop(gone);
    }

    pub(crate) fn quit(&self) {
        self.quitting.set(true);
        self.store.dispatch(Intent::QuitRequested);
    }

    // ---- prompts ----------------------------------------------------------

    /// Notes that this prompt has its answer. `false`: it has gone, and wants none.
    pub(crate) fn has_been_answered(&self, prompt: PromptId) -> bool {
        self.asked.borrow_mut().get_mut(&prompt).is_some_and(|dialog| dialog.take().is_some())
    }

    fn show_prompts(self: &Rc<Self>, ui: KdeUiThread, view: StoreView<'_>) {
        let gone: Vec<_> = {
            let mut asked = self.asked.borrow_mut();
            let ids: Vec<_> = asked.keys().copied().filter(|id| !view.prompts().any(|(open, _)| open == *id)).collect();
            ids.into_iter().filter_map(|id| asked.remove(&id).flatten()).collect()
        };
        for dialog in gone {
            let _ = dialog.close(ui); // Gone: with its window.
        }

        for (id, question) in view.prompts() {
            if self.asked.borrow().contains_key(&id) {
                continue;
            }
            let dialog = self.ask(ui, id, question, view);
            self.asked.borrow_mut().insert(id, dialog);
        }
    }

    fn ask(self: &Rc<Self>, ui: KdeUiThread, prompt: PromptId, question: &PromptQuestion, view: StoreView<'_>) -> Option<KdeQtParented<qt::QFileDialog>> {
        let answer = match question {
            PromptQuestion::Gather { action, initial, .. } => {
                let planned = self.plan.gathering.iter().find(|planned| planned.action == *action).map(|planned| &planned.dialog);
                if let (Some(KdeGatheringDialog::FileDialog(plan)), Some(window)) = (planned, self.window_for(ui, view.prompt_document(prompt))) {
                    match ask_for_file(ui, self, prompt, plan, initial, &window.widget) {
                        Ok(dialog) => return Some(dialog),
                        Err(gone) => report(format_args!("nobody could be asked for a file: {gone}")),
                    }
                } else {
                    report_not_written(format_args!("a way to ask for what `{}` needs: {planned:?}", action.0));
                }
                PromptAnswer::Dismissed
            }
            PromptQuestion::Consequence { action, .. } if self.proceeds_without_asking(*action) => PromptAnswer::Proceed,
            // Left alone it would wait for ever, and dismissing is the least destructive
            // of its answers (0002 D7.3).
            PromptQuestion::Consequence { .. } | PromptQuestion::Job { .. } | PromptQuestion::Declared { .. } => {
                report_not_written(format_args!("an answer to {question:?}"));
                PromptAnswer::Dismissed
            }
        };
        self.store.dispatch(Intent::PromptAnswered { prompt, answer });
        None
    }

    fn proceeds_without_asking(&self, action: ActionId) -> bool {
        self.plan.consequences.iter().any(|planned| planned.action == action && planned.before == KdeBeforeConsequence::ProceedWithoutAsking)
    }

    // ---- a turn -----------------------------------------------------------

    fn apply(self: &Rc<Self>, ui: KdeUiThread, store: &Store, turn: &StoreTurn) {
        let view = store.view();
        self.report_diagnostics(store);

        for window in self.windows() {
            if window.document().is_some_and(|document| view.location(document).is_none()) {
                let _ = window.close_after_its_document(ui); // Gone: it was first.
            }
        }
        // From here on, that a window has gone means that the user closed it while Qt was
        // called: what was to be shown in it need not be.
        for window in self.windows() {
            let _ = window.apply(ui, store, turn);
        }

        let mut opened = self.open_windows_for_new_documents(ui, view);
        if !self.has_begun.replace(true)
            && self.windows.borrow().is_empty()
            && let Some(plan) = self.planned_window(self.plan.empty_start.window)
        {
            match self.add_window(ui, plan, view) {
                Ok(window) => opened.push(window),
                Err(gone) => report(format_args!("the first window could not be made: {gone}")),
            }
        }
        for window in self.windows() {
            let _ = window.show(ui, view);
        }
        for window in opened {
            let _ = window.widget.bring_to_front(ui).and_then(|()| window.focus_content(ui));
        }
        self.show_prompts(ui, view);

        for request in &turn.platform_requests {
            match *request {
                StorePlatformRequest::CarryOut { action, document } => self.carry_out(ui, action, document),
                StorePlatformRequest::BringForward { document } => {
                    if let Some(window) = self.window_of(document) {
                        let _ = window.widget.bring_to_front(ui);
                    }
                }
            }
        }

        if self.quitting.get() && view.documents().next().is_none() {
            // Each closes in its own right, so that KDE remembers its size.
            for window in self.windows() {
                let _ = window.widget.close(ui);
            }
            KdeApplication::quit(ui);
        }
    }

    /// A window for each document that has none. The empty one takes the first: it is the
    /// window that asked for it.
    fn open_windows_for_new_documents(&self, ui: KdeUiThread, view: StoreView<'_>) -> Vec<Rc<KdeSceneWindow>> {
        let mut opened = Vec::new();
        for document in view.documents() {
            if self.window_of(document).is_some() {
                continue;
            }
            let empty = self.windows().into_iter().find(|window| window.document().is_none());
            let window = match empty {
                Some(empty) => Ok(empty),
                None => match self.planned_document_window() {
                    Some(plan) => self.add_window(ui, plan, view),
                    None => continue,
                },
            };
            match window.and_then(|window| window.take_document(ui, self, document).map(|()| window)) {
                Ok(window) => opened.push(window),
                Err(gone) => report(format_args!("{document:?} could not be shown: {gone}")),
            }
        }
        opened
    }

    fn carry_out(&self, ui: KdeUiThread, action: ActionId, document: Option<DocumentId>) {
        let Some(planned) = self.plan.actions.iter().find(|planned| planned.action == action) else {
            return report(format_args!("the store asks for `{}`, which is not in the plan. This is a mistake in the resolver.", action.0));
        };
        let window = self.window_for(ui, document).map(|window| window.widget.clone());
        self.carry_out_effect(ui, planned.effect, window.as_ref(), document);
    }

    /// For whoever maintains the app. What a job says of itself is mostly how it is
    /// getting on, and is left out.
    fn report_diagnostics(&self, store: &Store) {
        let reported = self.diagnostics_reported.get();
        let mut count = store.diagnostics_forgotten();
        for diagnostic in store.diagnostics() {
            count += 1;
            if count > reported && !matches!(diagnostic, StoreDiagnostic::Job { .. }) {
                report(diagnostic);
            }
        }
        self.diagnostics_reported.set(count);
    }
}

/// Brings the app up to date with the store, in the order that [`ChangeSink::apply`]
/// rules.
#[derive(Debug)]
struct KdeChangeSink {
    ui: KdeUiThread,
    shell: Rc<KdeShell>,
}

impl ChangeSink for KdeChangeSink {
    fn apply(&mut self, store: &Store, turn: &StoreTurn) {
        self.shell.apply(self.ui, store, turn);
    }
}
