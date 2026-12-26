//! The application: what happens in a turn, and which document is in which window.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{KdeApplication, KdeQtObjectGone, KdeQtParented, KdeUiThread, KdeWidgetMethods, qt};
use diogenes_plan::kde::{KdeBeforeConsequence, KdeGatheringDialog, KdePlan, KdeWindowPlan};
use diogenes_plan::{DocumentPlacementPlan, DocumentToPlace, HousedWindow, PlacedIn, place_document};
use diogenes_store::{
    ActionContext, ChangeSink, DocumentId, DocumentLocation, Intent, PromptAnswer, PromptId, PromptQuestion, RequestAttendance, RequestOrigin, Store, StoreDiagnostic, StoreHandle,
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
    /// The prompts that have been shown.
    asked: RefCell<BTreeMap<PromptId, KdeAskedPrompt>>,
    /// The first turn is over, and so there is or has been a window.
    has_begun: Cell<bool>,
    /// The gestures that no turn has followed yet.
    invoked: RefCell<Vec<KdeInvocation>>,
    /// The whole app is to end, and not one window.
    quitting: Cell<bool>,
    /// How many of the store's diagnostics have been reported.
    diagnostics_reported: Cell<u64>,
}

/// A question that has been put.
#[derive(Debug, Default)]
struct KdeAskedPrompt {
    /// What asks it, until it is answered. `None`: nobody could be asked.
    dialog: Option<KdeQtParented<qt::QFileDialog>>,
    /// The window it is asked in, which is not to be given a document meanwhile. The store does
    /// not know it: a question that is about no document is put in the window in front.
    window: Weak<KdeSceneWindow>,
}

/// An action that was invoked in a window. The store hands it back with its document and
/// knows of no window (0021 item 3.6), but what an action does may be about the window: one
/// without a document can be closed too, and a document may have left its own meanwhile.
#[derive(Debug)]
struct KdeInvocation {
    action: ActionId,
    document: Option<DocumentId>,
    /// Which window: see [`KdeSceneWindow::is_of`].
    window: Rc<Cell<Option<DocumentId>>>,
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
            invoked: RefCell::default(),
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
        // One gesture, and so one request, however many files.
        let locations: Vec<_> = files.into_iter().map(DocumentLocation::File).collect();
        if !locations.is_empty() {
            self.store.dispatch(Intent::OpenRequested { locations, origin: RequestOrigin::FileManager, beside: None });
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

    pub(crate) fn windows(&self) -> Vec<Rc<KdeSceneWindow>> {
        self.windows.borrow().clone()
    }

    /// The one in front first, then the newest first: Qt does not say in which order the
    /// others lie.
    fn windows_from_the_front(&self, ui: KdeUiThread) -> Vec<Rc<KdeSceneWindow>> {
        let mut windows = self.windows();
        windows.reverse();
        windows.sort_by_key(|window| window.widget.is_active_window(ui) != Ok(true));
        windows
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

    /// Somebody chose an action in the window that this is the document of.
    pub(crate) fn invoke(&self, action: ActionId, window: &Rc<Cell<Option<DocumentId>>>) {
        let document = window.get();
        self.invoked.borrow_mut().push(KdeInvocation { action, document, window: Rc::clone(window) });
        self.store.dispatch(Intent::ActionInvoked { action, context: ActionContext { document, locations: Vec::new() } });
    }

    /// Every window, and the app.
    pub(crate) fn quit(&self) {
        self.store.dispatch(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    }

    // ---- prompts ----------------------------------------------------------

    /// Notes that this prompt has its answer. `false`: it has gone, and wants none.
    pub(crate) fn has_been_answered(&self, prompt: PromptId) -> bool {
        self.asked.borrow_mut().get_mut(&prompt).is_some_and(|asked| asked.dialog.take().is_some())
    }

    fn show_prompts(self: &Rc<Self>, ui: KdeUiThread, view: StoreView<'_>) {
        let gone: Vec<_> = {
            let mut asked = self.asked.borrow_mut();
            let ids: Vec<_> = asked.keys().copied().filter(|id| !view.prompts().any(|(open, _)| open == *id)).collect();
            ids.into_iter().filter_map(|id| asked.remove(&id)?.dialog).collect()
        };
        for dialog in gone {
            let _ = dialog.close(ui); // Gone: with its window.
        }

        for (id, question) in view.prompts() {
            if self.asked.borrow().contains_key(&id) {
                continue;
            }
            let asked = self.ask(ui, id, question, view);
            self.asked.borrow_mut().insert(id, asked);
        }
    }

    fn ask(self: &Rc<Self>, ui: KdeUiThread, prompt: PromptId, question: &PromptQuestion, view: StoreView<'_>) -> KdeAskedPrompt {
        let answer = match question {
            PromptQuestion::Gather { action, initial, .. } => {
                let planned = self.plan.gathering.iter().find(|planned| planned.action == *action).map(|planned| &planned.dialog);
                if let (Some(KdeGatheringDialog::FileDialog(plan)), Some(window)) = (planned, self.window_for(ui, view.prompt_document(prompt))) {
                    match ask_for_file(ui, self, prompt, plan, initial, &window.widget) {
                        Ok(dialog) => return KdeAskedPrompt { dialog: Some(dialog), window: Rc::downgrade(&window) },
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
            PromptQuestion::Consequence { .. } | PromptQuestion::Job { .. } | PromptQuestion::JobsUnfinished { .. } | PromptQuestion::Declared { .. } => {
                report_not_written(format_args!("an answer to {question:?}"));
                PromptAnswer::Dismissed
            }
        };
        self.store.dispatch(Intent::PromptAnswered { prompt, answer });
        KdeAskedPrompt::default()
    }

    fn proceeds_without_asking(&self, action: ActionId) -> bool {
        self.plan.consequences.iter().any(|planned| planned.action == action && planned.before == KdeBeforeConsequence::ProceedWithoutAsking)
    }

    // ---- a turn -----------------------------------------------------------

    fn apply(self: &Rc<Self>, ui: KdeUiThread, store: &Store, turn: &StoreTurn) {
        let view = store.view();
        self.report_diagnostics(store);
        // What the turn asks to have carried out came of these. One that is made while it is
        // applied is the next turn's.
        let mut invoked = self.invoked.take();

        let mut took_documents = self.place_new_documents(ui, view);
        for window in self.windows() {
            if window.document().is_some_and(|document| view.location(document).is_none()) {
                let _ = window.close_after_its_document(ui); // Gone: it was first.
            }
        }
        // From here on, that a window has gone means that the user closed it while Qt was
        // called: what was to be shown in it need not be.
        for window in self.windows() {
            // What a list that was made just now shows is of now, and the turn is of before.
            let lists_already = took_documents.iter().any(|other| Rc::ptr_eq(other, &window));
            let _ = window.apply(ui, store, turn, lists_already);
        }

        if !self.has_begun.replace(true)
            && self.windows.borrow().is_empty()
            && let Some(plan) = self.planned_window(self.plan.empty_start.window)
        {
            match self.add_window(ui, plan, view) {
                Ok(window) => took_documents.push(window),
                Err(gone) => report(format_args!("the first window could not be made: {gone}")),
            }
        }
        for window in self.windows() {
            let _ = window.show(ui, view);
        }
        for window in took_documents {
            let _ = window.widget.bring_to_front(ui).and_then(|()| window.focus_content(ui));
        }
        self.show_prompts(ui, view);

        for request in &turn.platform_requests {
            match *request {
                StorePlatformRequest::CarryOut { action, document } => self.carry_out(ui, action, document, &mut invoked),
                // Roadmap package M2.M puts the question and closes the windows instead (0027 item 5).
                // Until then a job that must not be cut off keeps the app.
                StorePlatformRequest::QuitDecided { ends } => self.quitting.set(ends),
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

    /// Gives every document that has no window the one that [`place_document`] says, and
    /// answers with the windows that took one. Before any window closes: a document may take
    /// the place of one that has left the store.
    fn place_new_documents(&self, ui: KdeUiThread, view: StoreView<'_>) -> Vec<Rc<KdeSceneWindow>> {
        let mut took = Vec::new();
        for (document, opening) in view.documents().filter_map(|document| Some((document, view.opening(document)?))) {
            // Anew for each: the one before may have made a window, or filled an empty one.
            let windows = self.windows_from_the_front(ui);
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
                PlacedIn::InsteadOf { window, document: _ } | PlacedIn::Empty { window } => Ok(Rc::clone(&windows[window])),
                PlacedIn::NewWindow => self.add_window(ui, plan, view),
                PlacedIn::AddedTo { .. } => {
                    report_not_written(format_args!("a window with several documents, as the plan has for the scene `{}`", plan.scene.0));
                    self.add_window(ui, plan, view)
                }
            };
            match window.and_then(|window| window.take_document(ui, self, document).map(|()| window)) {
                Ok(window) => took.push(window),
                Err(gone) => report(format_args!("{document:?} could not be shown: {gone}")),
            }
        }
        took
    }

    /// Whether a question that is still open was put in this window.
    fn is_asking(&self, window: &Rc<KdeSceneWindow>, view: StoreView<'_>) -> bool {
        let asked = self.asked.borrow();
        view.prompts().filter_map(|(prompt, _)| asked.get(&prompt)).any(|asked| std::ptr::eq(asked.window.as_ptr(), Rc::as_ptr(window)))
    }

    /// In the window it was invoked in, and in no other if that one has closed: then there is
    /// nothing left to do.
    fn carry_out(&self, ui: KdeUiThread, action: ActionId, document: Option<DocumentId>, invoked: &mut Vec<KdeInvocation>) {
        let Some(planned) = self.plan.actions.iter().find(|planned| planned.action == action) else {
            return report(format_args!("the store asks for `{}`, which is not in the plan. This is a mistake in the resolver.", action.0));
        };
        let window = match (invoked.iter().position(|gesture| (gesture.action, gesture.document) == (action, document)), document) {
            (Some(at), _) => {
                let gesture = invoked.remove(at);
                self.windows().into_iter().find(|window| window.is_of(&gesture.window))
            }
            // By something that is in no window.
            (None, Some(document)) => self.window_of(document),
            (None, None) => self.front_window(ui),
        };
        let window = window.map(|window| window.widget.clone());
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
