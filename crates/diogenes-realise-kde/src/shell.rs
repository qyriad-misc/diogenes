//! The application: what happens in a turn, and which document is in which window.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{KdeApplication, KdeApplicationHold, KdeLogCategory, KdeQtObjectGone, KdeUiThread, KdeWidgetMethods};
use diogenes_plan::kde::{KdePlan, KdeWindowPlan};
use diogenes_plan::{DocumentPlacementPlan, DocumentToPlace, HousedWindow, PlacedIn, place_document};
use diogenes_store::{
    ActionContext, ChangeSink, DocumentId, DocumentLocation, Intent, RequestAttendance, RequestOrigin, Store, StoreDiagnostic, StoreHandle, StorePlatformRequest, StoreTurn,
    StoreView, legible_text,
};
use diogenes_ui_model::{ActionId, AppDefinition, SceneDeclaration, SceneId};

use crate::column_commands::KdeColumnMemory;
use crate::facts::{KdeFactsDialog, KdeWatchedFacts};
use crate::job::KdeShownJobs;
use crate::leftovers::KdeToldLeftover;
use crate::page::KdePage;
use crate::prompt::KdeAskedPrompts;
use crate::refusal::KdeToldRefusals;
use crate::settings::KdeSettingsDialog;
use crate::window::{KdeSceneWindow, KdeWindowNumber};
use crate::wording::{KdeWording, report};

/// Everything the realiser has. One per process, on the UI thread.
#[derive(Debug)]
pub(crate) struct KdeShell {
    this: Weak<Self>,
    pub(crate) plan: &'static KdePlan,
    pub(crate) definition: &'static AppDefinition,
    pub(crate) store: StoreHandle,
    pub(crate) wording: KdeWording,
    windows: RefCell<Vec<Rc<KdeSceneWindow>>>,
    /// How many there have been.
    windows_made: Cell<u64>,
    pub(crate) asked: KdeAskedPrompts,
    pub(crate) jobs: KdeShownJobs,
    pub(crate) refusals: KdeToldRefusals,
    /// The last dialog for the settings there was. [`settings_dialog`](Self::settings_dialog) says whether it is open.
    pub(crate) settings: RefCell<Option<Rc<KdeSettingsDialog>>>,
    /// The windows with facts about a document that are open.
    pub(crate) facts: RefCell<Vec<Rc<KdeFactsDialog>>>,
    /// What the store has been told that somebody can see.
    pub(crate) watched_facts: RefCell<KdeWatchedFacts>,
    /// What earlier runs have left behind, as far as a window says it.
    pub(crate) leftovers: RefCell<Vec<KdeToldLeftover>>,
    /// What a new list takes over of the columns of the last one that somebody changed.
    pub(crate) columns: KdeColumnMemory,
    /// The log of the jobs. It writes what it is given if somebody has asked for it.
    log: RefCell<Option<KdeLogCategory>>,
    /// There is or has been a window, or what this was started with came to nothing.
    has_begun: Cell<bool>,
    /// The program ends with its last window. This keeps it while something waits to be opened (0066 section 6).
    opening: RefCell<Option<KdeApplicationHold>>,
    /// Something outside has asked it to end. What waits to be opened keeps it no longer, also where a window asks first and nothing
    /// has been refused; and it shows no window that nobody has asked for.
    asked_to_end: Cell<bool>,
    /// The gestures that no turn has followed yet.
    invoked: RefCell<Vec<KdeInvocation>>,
    /// The whole app is to end, and not one window.
    quitting: Cell<bool>,
    /// How many of the store's diagnostics have been reported.
    diagnostics_reported: Cell<u64>,
}

/// An action that was invoked in a window. The store hands it back with its document and
/// knows of no window (0021 item 3.6), but what an action does may be about the window: one
/// without a document can be closed too, and a document may have closed or gone to another
/// window meanwhile.
#[derive(Debug)]
pub(crate) struct KdeInvocation {
    pub(crate) action: ActionId,
    document: Option<DocumentId>,
    pub(crate) window: KdeWindowNumber,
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
            windows_made: Cell::default(),
            asked: KdeAskedPrompts::default(),
            jobs: KdeShownJobs::default(),
            refusals: KdeToldRefusals::default(),
            settings: RefCell::default(),
            facts: RefCell::default(),
            watched_facts: RefCell::default(),
            leftovers: RefCell::default(),
            columns: KdeColumnMemory::default(),
            log: RefCell::default(),
            has_begun: Cell::new(false),
            opening: RefCell::default(),
            asked_to_end: Cell::new(false),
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

    /// From a file manager or a command line. The windows come in a turn that follows.
    pub(crate) fn open_files(&self, files: impl IntoIterator<Item = PathBuf>) {
        // One gesture, and so one request, however many files.
        let locations: Vec<_> = files.into_iter().map(DocumentLocation::File).collect();
        if !locations.is_empty() {
            self.asked_to_end.set(false);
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
    pub(crate) fn windows_from_the_front(&self, ui: KdeUiThread) -> Vec<Rc<KdeSceneWindow>> {
        let mut windows = self.windows();
        windows.reverse();
        windows.sort_by_key(|window| window.widget.is_active_window(ui) != Ok(true));
        windows
    }

    pub(crate) fn front_window(&self, ui: KdeUiThread) -> Option<Rc<KdeSceneWindow>> {
        let windows = self.windows();
        windows.iter().find(|window| window.widget.is_active_window(ui) == Ok(true)).or(windows.last()).cloned()
    }

    /// `None`: it has closed.
    pub(crate) fn window(&self, number: KdeWindowNumber) -> Option<Rc<KdeSceneWindow>> {
        self.windows().into_iter().find(|window| window.number == number)
    }

    /// The window that has this document in one of its tabs, shown or not.
    pub(crate) fn window_of(&self, document: DocumentId) -> Option<Rc<KdeSceneWindow>> {
        self.windows().into_iter().find(|window| window.page_of(document).is_some())
    }

    pub(crate) fn planned_window(&self, scene: SceneId) -> Option<&'static KdeWindowPlan> {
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

    pub(crate) fn add_window(&self, ui: KdeUiThread, plan: &'static KdeWindowPlan, view: StoreView<'_>) -> Result<Rc<KdeSceneWindow>, KdeQtObjectGone> {
        let number = KdeWindowNumber(self.windows_made.get());
        self.windows_made.set(number.0 + 1);
        let window = Rc::new(KdeSceneWindow::new(ui, self, number, plan, view)?);
        self.windows.borrow_mut().push(Rc::clone(&window));
        Ok(window)
    }

    /// It is closing. Its caller holds it, so that nothing goes with it while the list is
    /// borrowed.
    pub(crate) fn forget(&self, ui: KdeUiThread, closing: &Rc<KdeSceneWindow>) {
        self.windows.borrow_mut().retain(|window| !Rc::ptr_eq(window, closing));
        // It may be the last one, and then nobody waits until its columns have settled.
        self.columns.write(ui, &closing.widget);
        self.dismiss_what_is_asked_in(ui, closing);
        self.refusals.leave(closing);
    }

    /// Somebody chose an action in this window, and so for the document it shows.
    pub(crate) fn invoke(&self, ui: KdeUiThread, action: ActionId, window: KdeWindowNumber) {
        let document = self.window(window).and_then(|window| window.current_document(ui));
        self.invoked.borrow_mut().push(KdeInvocation { action, document, window });
        self.store.dispatch(Intent::ActionInvoked { action, context: ActionContext { document, locations: Vec::new() } });
    }

    /// Every window, and the app.
    pub(crate) fn quit(&self) {
        self.store.dispatch(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    }

    /// Something that is no person in front of the app has asked it to end: `quit` on the session
    /// bus. Every window closes, and what a job is still doing goes on without one
    /// (`KdeQuitFromOutsidePlan`; 0027 item 5). So does what tells of a refusal, also where that is
    /// by itself (`KdeRefusalsPlan`). How a job ended stays until it has been read, since it is
    /// written down nowhere else yet (0053 section 8).
    pub(crate) fn quit_from_outside(&self, ui: KdeUiThread) {
        let asks = self.plan.quit_from_outside.asks_before_closing_several;
        if !asks {
            // One request for all of them, which refuses what waits to be opened as well. The windows below find nothing left to ask for.
            self.store.dispatch(Intent::CloseEverythingRequested);
        }
        for window in self.windows() {
            let _ = window.close(ui, asks); // Gone: then it has closed.
        }
        self.refusals.close_all(ui);
        self.asked_to_end.set(true);
        self.opening.take();
    }

    /// To be called when every window that this turn has made is on the screen: letting go ends the program if there is none.
    fn stay_while_something_opens(&self, ui: KdeUiThread, view: StoreView<'_>) {
        let hold = (view.is_a_request_waiting() && !self.asked_to_end.get()).then(|| KdeApplication::hold(ui));
        // The new one first, so that it is held all along.
        self.opening.replace(hold);
    }

    // ---- a turn -----------------------------------------------------------

    fn apply(self: &Rc<Self>, ui: KdeUiThread, store: &Store, turn: &StoreTurn) {
        let view = store.view();
        self.report_diagnostics(ui, store);
        // What the turn asks to have carried out came of these. One that is made while it is
        // applied is the next turn's.
        let mut invoked = self.invoked.take();

        let (mut took_documents, filled_pages) = self.place_new_documents(ui, view);
        for window in self.windows() {
            let _ = window.let_go(ui, view); // Gone: it was first.
        }
        // From here on, that a window has gone means that the user closed it while Qt was
        // called: what was to be shown in it need not be.
        for window in self.windows() {
            let _ = window.apply(ui, store, turn, &filled_pages);
        }

        // Started with something that is not done, it says so, and opens no empty window beside that. Nor while what it was
        // started with is still waited for, nor if it was asked to end meanwhile.
        if !view.is_a_request_waiting()
            && !self.asked_to_end.get()
            && !self.has_begun.replace(true)
            && self.windows.borrow().is_empty()
            && turn.refusals.is_empty()
            && let Some(plan) = self.planned_window(self.plan.empty_start.window)
        {
            match self.add_window(ui, plan, view) {
                Ok(window) => took_documents.push(window),
                Err(gone) => report(format_args!("the first window could not be made: {gone}")),
            }
        }
        self.show_windows(ui, view);
        for window in took_documents {
            let _ = window.widget.bring_to_front(ui).and_then(|()| window.focus_content(ui));
        }
        self.show_jobs(ui, view);
        self.show_prompts(ui, view, &invoked);
        if !turn.settings_changed.is_empty() {
            self.settings_changed(ui, view);
        }
        self.tell_refusals(ui, turn);

        for request in &turn.platform_requests {
            match *request {
                // Its documents have their windows by now, like any other.
                StorePlatformRequest::OpenServed { .. } => {}
                StorePlatformRequest::CarryOut { action, document } => self.carry_out(ui, action, document, &mut invoked),
                StorePlatformRequest::QuitDecided { ends } => self.quitting.set(ends),
                StorePlatformRequest::BringForward { document } => {
                    if let Some(window) = self.window_of(document)
                        && let Some(page) = window.page_of(document)
                    {
                        let _ = window.show_page(ui, &page).and_then(|()| window.widget.bring_to_front(ui)); // Gone: closed just now.
                    }
                }
            }
        }

        self.stay_while_something_opens(ui, view);
        if self.quitting.get() && view.documents().next().is_none() {
            // Each closes in its own right, so that KDE remembers its size.
            for window in self.windows() {
                let _ = window.widget.close(ui);
            }
            KdeApplication::quit(ui);
        }
    }

    /// Brings all that is compared, and not announced, up to date.
    pub(crate) fn show_windows(&self, ui: KdeUiThread, view: StoreView<'_>) {
        let windows = self.windows();
        let with_documents = windows.iter().filter(|window| !window.documents(ui).is_empty()).count();
        for window in windows {
            let _ = window.show(ui, self.wording, view).and_then(|()| window.offer_actions_on_tabs(ui, with_documents)); // Gone: closed just now.
        }
        self.show_facts(ui, view);
        self.show_leftovers(ui, view);
    }

    /// Gives every document that has no window the one that [`place_document`] says, and
    /// answers with the windows that took one, each once, and the pages. Before any window or
    /// tab closes: a document may take the place of one that has left the store.
    fn place_new_documents(&self, ui: KdeUiThread, view: StoreView<'_>) -> (Vec<Rc<KdeSceneWindow>>, Vec<Rc<KdePage>>) {
        let (mut took, mut pages) = (Vec::<Rc<KdeSceneWindow>>::new(), Vec::new());
        for (document, opening) in view.documents().filter_map(|document| Some((document, view.opening(document)?))) {
            // Anew for each: the one before may have made a window, or filled an empty one.
            let windows = self.windows_from_the_front(ui);
            let is_placed = |document: DocumentId| windows.iter().any(|window| window.page_of(document).is_some());
            if is_placed(document) {
                continue;
            }
            let Some(plan) = self.planned_document_window() else { continue };

            let held: Vec<Vec<DocumentId>> = windows.iter().map(|window| window.documents(ui)).collect();
            let housed = windows.iter().zip(&held).map(|(window, held)| HousedWindow { documents: held, is_asking: self.is_asking(window, view) });
            let of_the_same_request = |other: DocumentId| view.opening(other).is_some_and(|other| other.request == opening.request);
            let asked_with: Vec<DocumentId> = view.documents().filter(|other| of_the_same_request(*other) && is_placed(*other)).collect();
            let new = DocumentToPlace { instead_of: opening.instead_of, asked_beside: opening.asked_beside, asked_with: &asked_with };
            let placement = plan.housing.as_ref().map_or(DocumentPlacementPlan::ONE_EACH, |housing| housing.housing.placement());

            let place = place_document(placement, &new, &housed.collect::<Vec<_>>());
            let window = match place {
                PlacedIn::InsteadOf { window, .. } | PlacedIn::AddedTo { window } | PlacedIn::Empty { window } => Ok(Rc::clone(&windows[window])),
                PlacedIn::NewWindow => self.add_window(ui, plan, view),
            };
            match window.and_then(|window| Ok((window.take_document(ui, self, document, place)?, window))) {
                Ok((page, window)) => {
                    pages.push(page);
                    if !took.iter().any(|other| Rc::ptr_eq(other, &window)) {
                        took.push(window);
                    }
                }
                Err(gone) => report(format_args!("{document:?} could not be shown: {gone}")),
            }
        }
        (took, pages)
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
                self.window(gesture.window)
            }
            // By something that is in no window.
            (None, Some(document)) => self.window_of(document),
            (None, None) => self.front_window(ui),
        };
        self.carry_out_effect(ui, planned.effect, window.as_ref(), document);
    }

    /// For whoever maintains the app. What a job says of itself is mostly how it is getting on, and goes to a log that is off until
    /// somebody asks for it (`KdeLogPlan`).
    fn report_diagnostics(&self, ui: KdeUiThread, store: &Store) {
        let reported = self.diagnostics_reported.get();
        let mut count = store.diagnostics_forgotten();
        for diagnostic in store.diagnostics() {
            count += 1;
            if count <= reported {
                continue;
            }
            if let StoreDiagnostic::Job { .. } = diagnostic {
                let mut log = self.log.borrow_mut();
                // May quote a name out of an archive, and a terminal obeys control characters.
                log.get_or_insert_with(|| KdeLogCategory::new(ui, &self.plan.log.category)).debug(|| legible_text(&diagnostic.to_string()).into_owned());
            } else {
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
