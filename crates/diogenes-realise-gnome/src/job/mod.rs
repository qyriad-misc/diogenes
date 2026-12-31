//! Where a job shows, and what it keeps from ending (0002 D6.3; 0027 items 3, 4, 6).
//!
//! | Module | What it has |
//! |---|---|
//! | `words` | what a job is called, and how it is said that it has ended |
//! | `ending` | what is told of one that is done: a sentence for each class, and the lines of the report |
//! | `row` | the rows, which the popover and the window have in common |
//! | `toast`, `report` | how a window says that one is done, and which things are not as asked |
//! | `not_done` | the alert that says that one has failed, or has left something behind |
//! | `folder` | "Open Folder" |
//! | `popover` | the button in a header bar |
//! | `window` | the small window for when there is no other and notifications do not last |
//! | `notification` | what is sent, and whether the session's notifications last |
//! | this | all that is the application's and no window's |
//!
//! Each is a view of `StoreJobState` and holds nothing about a job that it could not read there
//! again (0012 C8). None decides anything: which places there are, and when, is the plan's.

mod ending;
mod folder;
mod not_done;
mod notification;
mod popover;
mod report;
mod row;
mod toast;
mod window;
mod words;

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeInhibitFlag, GnomeJobSurface, GnomeJobsWindowShown, GnomePlan};
use diogenes_store::job::JobId;
use diogenes_store::{StoreHandle, StoreJobState, StoreView};
use diogenes_ui_model::AppDefinition;
use gtk::{gio, glib};

use crate::window::GnomeSceneWindow;
use crate::wording::{GnomeWording, warn_not_written};

use not_done::{GnomeJobNotDone, GnomeJobsNotDone};
use notification::{GnomeNotificationServer, GnomeRunningNotification};
use toast::GnomeJobToasts;
use window::GnomeJobsWindow;
use words::GnomeJobEndTold;

pub(crate) use popover::GnomeJobsButton;
pub(crate) use report::GnomeJobReports;
pub(crate) use words::{GnomeJobWords, count};

/// A job and what the store says of it.
type ShownJob<'a> = (JobId, &'a StoreJobState);

/// What the application, and not one of its windows, does for its jobs.
///
/// As in the shell, no cell is borrowed while GTK is called.
#[derive(Debug)]
pub(crate) struct GnomeJobPresence {
    app: adw::Application,
    plan: &'static GnomePlan,
    store: StoreHandle,
    words: GnomeJobWords,
    pub(crate) reports: GnomeJobReports,
    toasts: GnomeJobToasts,
    pub(crate) not_done: GnomeJobsNotDone,
    server: GnomeNotificationServer,
    /// The jobs whose end has been seen, of those that the store still knows.
    ends_seen: RefCell<BTreeSet<JobId>>,
    /// Those whose end has a row, and that no window has shown since.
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
        let words = GnomeJobWords { plan, wording: GnomeWording::of(definition) };
        Self {
            app: app.clone(),
            plan,
            store: store.clone(),
            words,
            reports: GnomeJobReports::new(words, store),
            toasts: GnomeJobToasts::default(),
            not_done: GnomeJobsNotDone::new(app, words),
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

    /// The first thing in a turn: takes note of the jobs that have ended since the last, and answers with them. Each is in
    /// the store for at least one turn after its end.
    pub(crate) fn hear_of_ends(&self, view: StoreView<'_>) -> Vec<JobId> {
        let new: Vec<_> = {
            let mut seen = self.ends_seen.borrow_mut();
            seen.retain(|job| view.job(*job).is_some());
            view.jobs().filter(|(id, job)| job.ending.is_some() && seen.insert(*id)).filter(|(id, _)| view.serves_the_person(*id)).collect()
        };
        let mut untold = self.untold.borrow_mut();
        untold.retain(|job| view.job(*job).is_some_and(|job| !job.put_away));
        // An open document's window speaks for it.
        untold.extend(new.iter().filter(|(_, job)| self.words.ended(job).is_some_and(|ended| ended.has_a_row) && is_without_a_document(view, job)).map(|(id, _)| *id));
        new.into_iter().map(|(id, _)| id).collect()
    }

    /// Says how these have ended (0058 sections 1 and 3): in a toast, if a window is active, or in an alert over the job's own window, active or not, for which
    /// [`not_done`](Self::not_done) finds the time. In a notification if nobody has that in front of them. To be called when every window that closes in
    /// the turn has gone, since one that goes says nothing to anybody.
    pub(crate) fn tell_ends(&self, view: StoreView<'_>, ends: &[JobId], windows: &[Rc<GnomeSceneWindow>]) {
        self.toasts.take_back(view);
        let active = windows.iter().find(|window| window.widget.is_active());
        for (id, job) in ends.iter().filter_map(|id| Some((*id, view.job(*id)?))) {
            let (Some(ended), Some(told)) = (self.words.ended(job), self.words.told(job)) else { continue };
            let own = windows.iter().find(|window| job.document.is_some() && window.document() == job.document);
            let is_told_in = match &told {
                GnomeJobEndTold::InAToast { .. } => own.filter(|own| own.widget.is_active()).or(active),
                GnomeJobEndTold::InAnAlert { .. } => own.or(active),
                GnomeJobEndTold::KnownToWhoeverDidIt => active,
            };
            let is_in_front = is_told_in.is_some_and(|window| window.widget.is_active());
            let is_notified = !is_in_front && self.words.is_planned_without_window(job, |surface| surface == GnomeJobSurface::Notification);
            if is_notified {
                notification::say_ended(&self.app, &self.server, id, &ended);
            }
            let Some(window) = is_told_in else { continue };
            match told {
                GnomeJobEndTold::InAToast { title } => self.toasts.tell(view, (id, job), &title, self.words, &self.reports, window),
                GnomeJobEndTold::InAnAlert { heading, body } => self.not_done.tell(&window.widget, GnomeJobNotDone::of((id, job), heading, body, is_notified)),
                GnomeJobEndTold::KnownToWhoeverDidIt => {}
            }
        }
    }

    /// Brings everything here up to date. The last thing in a turn, and besides whenever a window
    /// comes or goes outside of one. `has_window`: there is a window of a scene, which has shown
    /// what was [`untold`](Self::untold).
    pub(crate) fn show(&self, view: StoreView<'_>, has_window: bool) {
        let running: Vec<ShownJob<'_>> = view.jobs_that_outlive_windows().collect();
        if has_window {
            self.untold.take();
        }

        self.hold(!running.is_empty());
        self.inhibit(&running);
        self.notify(view, if has_window { &[] } else { &running });
        self.show_window(view, if has_window { &[] } else { &running });
    }

    /// The report over the small window goes when the app is told to quit, as every other does. The row that opened it stays, and with it
    /// the window: "Details" opens it again.
    pub(crate) fn close_report_by_itself(&self) {
        let widget = self.window.borrow().as_ref().map(GnomeJobsWindow::widget);
        if let Some(widget) = widget {
            self.reports.leave(widget.upcast_ref());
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

    fn notify(&self, view: StoreView<'_>, running: &[ShownJob<'_>]) {
        let planned: Vec<_> = running.iter().copied().filter(|(_, job)| self.words.is_planned_without_window(job, |surface| surface == GnomeJobSurface::Notification)).collect();
        let waiting = planned.iter().map(|(id, _)| *id).filter(|id| view.is_waiting_for_an_answer(*id)).collect();
        let next = (!planned.is_empty()).then(|| GnomeRunningNotification::of(&planned, &waiting, self.words));
        if *self.running.borrow() == next {
            return;
        }
        match &next {
            Some(next) => next.send(&self.app, &self.server, self.plan, self.words.wording),
            None => notification::withdraw_running(&self.app),
        }
        self.running.replace(next);
    }

    fn show_window(&self, view: StoreView<'_>, running: &[ShownJob<'_>]) {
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
                self.reports.leave(gone.widget().upcast_ref());
                gone.destroy();
            }
            return;
        }
        if !is_open {
            // Only a person closes it, and has read then what it had to tell. A quit does not (`close_report_by_itself`).
            let (untold, slot, reports) = (Rc::clone(&self.untold), Rc::downgrade(&self.window), self.reports.clone());
            let window = GnomeJobsWindow::new(&self.app, self.words, &self.store, &self.reports, move || {
                untold.take();
                let gone = slot.upgrade().and_then(|slot| slot.take());
                if let Some(gone) = &gone {
                    reports.leave(gone.widget().upcast_ref());
                }
                drop(gone);
            });
            self.window.replace(Some(window));
        }
        if let Some(window) = &*self.window.borrow() {
            window.show(&rows, view);
        }
    }
}

/// It never had one, or that has closed: then no window is the job's own.
fn is_without_a_document(view: StoreView<'_>, job: &StoreJobState) -> bool {
    job.document.is_none_or(|document| view.location(document).is_none())
}
