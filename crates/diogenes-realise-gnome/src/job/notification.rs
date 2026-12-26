//! What is sent about jobs while no window of the app is in front, and whether the session's
//! notifications last (0027 items 3.2, 4.6).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::Path;
use std::rc::Rc;

use diogenes_plan::gnome::{GnomeCommand, GnomePlan};
use diogenes_store::job::JobId;
use gtk::prelude::*;
use gtk::{gio, glib};

use super::words::GnomeJobEnded;
use super::{GnomeJobWords, ShownJob};
use crate::actions::resolve_command;
use crate::wording::{GnomeWording, fill};

/// The one that stands for all jobs that run.
const RUNNING: &str = "jobs";

/// What the notification of the jobs that run says. It is sent again when this changes.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct GnomeRunningNotification {
    title: String,
    body: Option<String>,
}

impl GnomeRunningNotification {
    /// `running` is not empty.
    pub(super) fn of(running: &[ShownJob<'_>], waiting: &BTreeSet<JobId>, words: GnomeJobWords) -> Self {
        let presentation = &words.plan.job_presentation;
        let body = match running {
            [(only, _)] => waiting.contains(only).then(|| words.wording.plain(&presentation.waiting)),
            several => {
                let line = |(id, job): &ShownJob<'_>| {
                    let called = words.called(job);
                    if waiting.contains(id) { fill(&words.wording.plain(&presentation.notification.waiting_line), &[("job", &called)]) } else { called }
                };
                Some(several.iter().map(line).collect::<Vec<_>>().join("\n"))
            }
        };
        Self { title: words.together(running), body }
    }

    pub(super) fn send(&self, app: &adw::Application, plan: &GnomePlan, wording: GnomeWording) {
        let planned = &plan.job_presentation.notification;
        let notification = gio::Notification::new(&self.title);
        if let Some(body) = &self.body {
            notification.set_body(Some(body));
        }
        if let Some((action, _)) = resolve_command(plan, GnomeCommand::Catalog(planned.invokes)) {
            notification.set_default_action(&action);
            notification.add_button(&wording.plain(&planned.button), &action);
        }
        app.send_notification(Some(RUNNING), &notification);
    }
}

pub(super) fn withdraw_running(app: &adw::Application) {
    app.withdraw_notification(RUNNING);
}

/// One for each job, so that a success does not take the place of a failure.
pub(super) fn say_ended(app: &adw::Application, job: JobId, ended: &GnomeJobEnded) {
    let notification = gio::Notification::new(&ended.sentence);
    if let Some(more) = &ended.more {
        notification.set_body(Some(more));
    }
    app.send_notification(Some(&format!("job-ended-{:032x}", job.0)), &notification);
}

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
/// How long a server may take to say what it can do. A window for a job is not to wait for one
/// that hangs.
const PATIENCE_MS: i32 = 2000;

/// What is known of who shows notifications in this session.
#[derive(Debug, Default)]
pub(super) struct GnomeNotificationServer {
    persists: Rc<Cell<GnomeNotificationsPersist>>,
    /// For as long as the app runs.
    watch: RefCell<Option<gio::WatcherId>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum GnomeNotificationsPersist {
    /// Nobody has answered yet, or it cannot be asked.
    #[default]
    NotKnown,
    Yes,
    No,
}

impl GnomeNotificationServer {
    /// `GnomeJobsWindowShown::WhileNotificationsDoNotPersist`, which does not hold while that is not
    /// known.
    pub(super) fn is_known_not_to_persist(&self) -> bool {
        self.persists.get() == GnomeNotificationsPersist::No
    }

    /// Asks now, and again whenever another server takes over. `bus` is the session's.
    pub(super) fn watch(&self, bus: Option<&gio::DBusConnection>, changed: impl Fn() + 'static) {
        if is_in_a_sandbox() {
            // The bus is filtered there, and says of a name that we may not talk to that nobody has it.
            glib::g_message!("diogenes", "in a sandbox it cannot be found out whether notifications last; it is taken that they do, and a job without a window is shown by nothing else");
            return;
        }
        let Some(bus) = bus else {
            // Without a bus there are no notifications either.
            self.persists.set(GnomeNotificationsPersist::No);
            return;
        };
        let changed = Rc::new(changed);
        let learnt = {
            let persists = Rc::clone(&self.persists);
            move |now| {
                if persists.replace(now) != now {
                    changed();
                }
            }
        };
        // Whose answer counts. One of a server that has gone since is late.
        let asked = Rc::new(Cell::new(0_u32));
        let appeared = {
            let (learnt, asked) = (learnt.clone(), Rc::clone(&asked));
            move |bus: gio::DBusConnection, _: &str, owner: &str| {
                asked.set(asked.get() + 1);
                let (learnt, asked, this) = (learnt.clone(), Rc::clone(&asked), asked.get());
                let reply_type = glib::VariantTy::new("(as)").expect("it is written correctly");
                let question = bus.call_future(Some(owner), PATH, NAME, "GetCapabilities", None, Some(reply_type), gio::DBusCallFlags::NONE, PATIENCE_MS);
                glib::spawn_future_local(async move {
                    let answer = question.await;
                    if asked.get() == this {
                        learnt(match answer {
                            Ok(answer) => can_persist(&answer),
                            Err(error) => {
                                glib::g_message!("diogenes", "the notification server does not say what it can do ({error}); it is taken that its notifications last");
                                GnomeNotificationsPersist::NotKnown
                            }
                        });
                    }
                });
            }
        };
        let vanished = move |_: gio::DBusConnection, _: &str| {
            asked.set(asked.get() + 1);
            learnt(GnomeNotificationsPersist::No);
        };
        self.watch.replace(Some(gio::bus_watch_name_on_connection(bus, NAME, gio::BusNameWatcherFlags::NONE, appeared, vanished)));
    }
}

fn can_persist(answer: &glib::Variant) -> GnomeNotificationsPersist {
    let (capabilities,): (Vec<String>,) = answer.get().unwrap_or_default();
    if capabilities.iter().any(|capability| capability == "persistence") { GnomeNotificationsPersist::Yes } else { GnomeNotificationsPersist::No }
}

fn is_in_a_sandbox() -> bool {
    // As GLib tells it of a Flatpak (gsandbox.c).
    Path::new("/.flatpak-info").exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_server_that_says_so_keeps_notifications() {
        let says = |capabilities: &[&str]| can_persist(&(capabilities.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>(),).to_variant());
        assert_eq!(says(&["body", "persistence"]), GnomeNotificationsPersist::Yes);
        assert_eq!(says(&["body", "actions"]), GnomeNotificationsPersist::No);
        assert_eq!(says(&[]), GnomeNotificationsPersist::No);
    }
}
