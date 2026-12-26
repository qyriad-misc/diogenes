//! Where a job shows, and what it keeps from ending (0002 D6.3; 0027 items 3, 4, 6).
//!
//! | Module | What it has |
//! |---|---|
//! | `words` | what a job is called, and how it is said that it has ended |
//! | `row` | the rows, which the popover and the window have in common |
//! | `popover` | the button in a header bar |
//! | `window` | the small window for when there is no other and notifications do not last |
//! | `notification` | what is sent, and whether the session's notifications last |
//! | this | all that is the application's and no window's |
//!
//! Each is a view of `StoreJobState` and holds nothing about a job that it could not read there
//! again (0012 C8). None decides anything: which places there are, and when, is the plan's.

mod notification;
mod popover;
mod row;
mod window;
mod words;

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeInhibitFlag, GnomeJobSurface, GnomeJobsWindowShown, GnomePlan};
use diogenes_store::job::JobId;
use diogenes_store::{PromptQuestion, StoreHandle, StoreJobState, StoreView};
use diogenes_ui_model::{AppDefinition, OperationJobServes, OperationRuns};
use gtk::{gio, glib};

use crate::wording::{GnomeWording, warn_not_written};

use notification::{GnomeNotificationServer, GnomeRunningNotification};
use window::GnomeJobsWindow;

pub(crate) use popover::GnomeJobsButton;
pub(crate) use words::GnomeJobWords;

/// A job and what the store says of it.
type ShownJob<'a> = (JobId, &'a StoreJobState);

/// What the application, and not one of its windows, does for its jobs.
///
/// As in the shell, no cell is borrowed while GTK is called.
#[derive(Debug)]
pub(crate) struct GnomeJobPresence {
    app: adw::Application,
    plan: &'static GnomePlan,
    definition: &'static AppDefinition,
    store: StoreHandle,
    words: GnomeJobWords,
    server: GnomeNotificationServer,
    /// The jobs whose end has been seen, of those that the store still knows.
    ends_seen: RefCell<BTreeSet<JobId>>,
    /// Those that ended with something to tell, and that no window has shown since.
    untold: Rc<RefCell<BTreeSet<JobId>>>,
    running: RefCell<Option<GnomeRunningNotification>>,
    window: Rc<RefCell<Option<GnomeJobsWindow>>>,
    /// The reason that the session has been given, and GTK's number for it, which is 0 if
    /// nobody took it.
    inhibited: RefCell<Option<(String, u32)>>,
    /// An app without a window ends. This keeps it for the jobs that outlive windows.
    held: RefCell<Option<gio::ApplicationHoldGuard>>,
    said_that_nobody_inhibits: Cell<bool>,
}

impl GnomeJobPresence {
    pub(crate) fn new(app: &adw::Application, plan: &'static GnomePlan, definition: &'static AppDefinition, store: &StoreHandle) -> Self {
        Self {
            app: app.clone(),
            plan,
            definition,
            store: store.clone(),
            words: GnomeJobWords { plan, wording: GnomeWording::of(definition) },
            server: GnomeNotificationServer::default(),
            ends_seen: RefCell::default(),
            untold: Rc::default(),
            running: RefCell::default(),
            window: Rc::default(),
            inhibited: RefCell::default(),
            held: RefCell::default(),
            said_that_nobody_inhibits: Cell::new(false),
        }
    }

    /// Once, as the application starts up. `changed` is called when it is found out whether
    /// notifications last, and must have [`show`](Self::show) called.
    pub(crate) fn begin(&self, changed: impl Fn() + 'static) {
        for job in &*self.plan.jobs {
            if job.with_window.contains(&GnomeJobSurface::HeaderBarProgress) {
                warn_not_written(format_args!("a progress bar in the header bar for `{}`", job.operation.0));
            }
        }
        // One of an earlier run that did not come to its end says what is no longer so.
        notification::withdraw_running(&self.app);
        if self.plan.jobs.iter().any(|job| job.without_window.iter().any(|surface| matches!(surface, GnomeJobSurface::JobsWindow { .. }))) {
            self.server.watch(self.app.dbus_connection().as_ref(), changed);
        }
    }

    /// The jobs that ended with something to tell when there was no window to show it.
    pub(crate) fn untold(&self) -> BTreeSet<JobId> {
        self.untold.borrow().clone()
    }

    /// The first thing in a turn: takes note of the jobs that have ended since the last. Each is in
    /// the store for at least one turn after its end. Says so in a notification, if no window of
    /// ours is active.
    pub(crate) fn hear_of_ends(&self, view: StoreView<'_>) {
        let new: Vec<_> = {
            let mut seen = self.ends_seen.borrow_mut();
            seen.retain(|job| view.job(*job).is_some());
            view.jobs().filter(|(id, job)| job.ending.is_some() && seen.insert(*id)).collect()
        };
        let is_active = self.app.windows().iter().any(gtk::Window::is_active);
        let mut untold = self.untold.borrow().clone();
        untold.retain(|job| view.job(*job).is_some());
        for (id, job) in new.into_iter().filter(|(_, job)| self.serves_the_person(job)) {
            let Some(ended) = self.words.ended(job) else { continue };
            // An open document's window speaks for it.
            if ended.more.is_some() && is_without_a_document(view, job) {
                untold.insert(id);
            }
            if !is_active && self.words.is_planned_without_window(job, |surface| surface == GnomeJobSurface::Notification) {
                notification::say_ended(&self.app, id, &ended);
            }
        }
        self.untold.replace(untold);
    }

    /// Brings everything here up to date. The last thing in a turn, and besides whenever a window
    /// comes or goes outside of one. `has_window`: there is a window of a scene, which has shown
    /// what was [`untold`](Self::untold).
    pub(crate) fn show(&self, view: StoreView<'_>, has_window: bool) {
        let running: Vec<ShownJob<'_>> = view.jobs_that_outlive_windows().collect();
        let waiting = waiting_jobs(view);
        if has_window {
            self.untold.take();
        }

        self.hold(!running.is_empty());
        self.inhibit(&running);
        self.notify(if has_window { &[] } else { &running }, &waiting);
        self.show_window(view, if has_window { &[] } else { &running }, &waiting);
    }

    /// Closes the small window if it is only there to tell of what has ended: with every other one,
    /// when the app is told to quit.
    pub(crate) fn close_window(&self) {
        // Its handler empties the cell.
        let widget = self.window.borrow().as_ref().map(GnomeJobsWindow::widget);
        if let Some(widget) = widget {
            widget.close();
        }
    }

    fn hold(&self, needed: bool) {
        let is_held = self.held.borrow().is_some();
        if needed != is_held {
            let before = self.held.replace(needed.then(|| self.app.hold()));
            drop(before);
        }
    }

    fn inhibit(&self, running: &[ShownJob<'_>]) {
        let reason = (!running.is_empty()).then(|| self.words.together(running));
        if self.inhibited.borrow().as_ref().map(|(reason, _)| reason) == reason.as_ref() {
            return;
        }
        // The new one first, so that there is no moment without.
        let next = reason.map(|reason| {
            let flags = self.plan.job_presentation.inhibit.flags.iter().map(|flag| match flag {
                GnomeInhibitFlag::Logout => gtk::ApplicationInhibitFlags::LOGOUT,
                GnomeInhibitFlag::Suspend => gtk::ApplicationInhibitFlags::SUSPEND,
            });
            let cookie = self.app.inhibit(None::<&gtk::Window>, flags.collect(), Some(&reason));
            if cookie == 0 && !self.said_that_nobody_inhibits.replace(true) {
                glib::g_message!("diogenes", "this session takes no request to wait for “{reason}”; whoever logs out now cuts it off");
            }
            (reason, cookie)
        });
        if let Some((_, cookie)) = self.inhibited.replace(next).filter(|(_, cookie)| *cookie != 0) {
            self.app.uninhibit(cookie);
        }
    }

    fn notify(&self, running: &[ShownJob<'_>], waiting: &BTreeSet<JobId>) {
        let planned: Vec<_> = running.iter().copied().filter(|(_, job)| self.words.is_planned_without_window(job, |surface| surface == GnomeJobSurface::Notification)).collect();
        let next = (!planned.is_empty()).then(|| GnomeRunningNotification::of(&planned, waiting, self.words));
        if *self.running.borrow() == next {
            return;
        }
        match &next {
            Some(next) => next.send(&self.app, self.plan, self.words.wording),
            None => notification::withdraw_running(&self.app),
        }
        self.running.replace(next);
    }

    fn show_window(&self, view: StoreView<'_>, running: &[ShownJob<'_>], waiting: &BTreeSet<JobId>) {
        let holds = |shown: GnomeJobsWindowShown| match shown {
            GnomeJobsWindowShown::WhileNotificationsDoNotPersist => self.server.is_known_not_to_persist(),
        };
        let planned = |job: &StoreJobState| self.words.is_planned_without_window(job, |surface| matches!(surface, GnomeJobSurface::JobsWindow { shown } if holds(shown)));
        let is_open = self.window.borrow().is_some();
        // An end that is still to be told keeps a window that is there, even if notifications have
        // begun to last meanwhile. It opens one only where they do not.
        let ended = self.untold();
        let ended = ended.iter().filter_map(|id| Some((*id, view.job(*id)?))).filter(|(_, job)| is_open || planned(job));
        let mut rows: Vec<_> = ended.chain(running.iter().copied().filter(|(_, job)| planned(job))).collect();
        rows.sort_by_key(|(id, _)| *id);

        if rows.is_empty() {
            let gone = self.window.take();
            if let Some(gone) = gone {
                gone.destroy();
            }
            return;
        }
        if !is_open {
            // Whoever closes it has read what it had to tell.
            let (untold, slot) = (Rc::clone(&self.untold), Rc::downgrade(&self.window));
            let window = GnomeJobsWindow::new(&self.app, self.words, &self.store, move || {
                untold.take();
                let gone = slot.upgrade().and_then(|slot| slot.take());
                drop(gone);
            });
            self.window.replace(Some(window));
        }
        if let Some(window) = &*self.window.borrow() {
            window.show(&rows, waiting);
        }
    }

    /// Whom the job is for, by the rule of the store (0027 item 1.3), which does not say it of a job that has
    /// ended: whoever looks at a document, only if there was one and the operation says so.
    fn serves_the_person(&self, job: &StoreJobState) -> bool {
        let declared = self.definition.operations.iter().find(|declared| declared.id == job.operation).map(|declared| declared.runs);
        job.document.is_none() || !matches!(declared, Some(OperationRuns::AsJob { serves: OperationJobServes::TheDocument, .. }))
    }
}

/// The jobs that have a question open.
fn waiting_jobs(view: StoreView<'_>) -> BTreeSet<JobId> {
    let asking = |question: &PromptQuestion| match question {
        PromptQuestion::Job { job, .. } => Some(*job),
        _ => None,
    };
    view.prompts().filter_map(|(_, question)| asking(question)).collect()
}

/// It never had one, or that has closed: then no window is the job's own.
fn is_without_a_document(view: StoreView<'_>, job: &StoreJobState) -> bool {
    job.document.is_none_or(|document| view.location(document).is_none())
}
