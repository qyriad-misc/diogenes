//! An `AdwAlertDialog` from the plan, for as long as its question is open.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeAlertAnswer, GnomeAlertDialogPlan, GnomeAlertResponse, GnomeResponseAppearance};
use gtk::{gdk, glib};

use crate::wording::{GnomeWording, fill};

/// A dialog that is not shown yet. Unless it is told otherwise libadwaita gives the focus to its default
/// response, or else to the first, whatever is above them.
#[derive(Debug)]
pub(super) struct GnomeAlert {
    pub(super) dialog: adw::AlertDialog,
    plan: &'static GnomeAlertDialogPlan,
    wording: GnomeWording,
    guard: Option<GnomeAlertGuard>,
}

/// For how long a dialog takes no answer, and what has the focus then.
#[derive(Debug)]
struct GnomeAlertGuard {
    lasts: Duration,
    focus: Option<gtk::Widget>,
}

/// A dialog that is being shown. Dropped, it takes the dialog down, and nobody has answered.
#[derive(Debug)]
pub(super) struct GnomeShownAlert {
    dialog: adw::AlertDialog,
    response: Option<glib::SignalHandlerId>,
    /// Or taken down. Nothing is heard of it after that.
    is_answered: Rc<Cell<bool>>,
}

/// Has the window go that a person has told to close.
pub(super) type GnomeWindowGoes = Box<dyn Fn()>;

/// A response of a dialog.
#[derive(Debug)]
pub(super) struct GnomeResponse {
    /// libadwaita knows it by this.
    pub(super) id: String,
    pub(super) planned: &'static GnomeAlertResponse,
}

/// The `AdwResponseAppearance` that the plan means.
pub(super) fn appearance_of(planned: GnomeResponseAppearance) -> adw::ResponseAppearance {
    match planned {
        GnomeResponseAppearance::Default => adw::ResponseAppearance::Default,
        GnomeResponseAppearance::Suggested => adw::ResponseAppearance::Suggested,
        GnomeResponseAppearance::Destructive => adw::ResponseAppearance::Destructive,
    }
}

impl GnomeAlert {
    /// `arguments` are those of the heading; the body is ready.
    pub(super) fn new(plan: &'static GnomeAlertDialogPlan, wording: GnomeWording, arguments: &[(&str, &str)], body: Option<&str>) -> Self {
        // Neither text is markup, which is the default and is relied on: both may quote an archive.
        let dialog = adw::AlertDialog::new(Some(&fill(&wording.plain(&plan.heading), arguments)), body);
        for (at, response) in plan.responses.iter().enumerate() {
            let id = id_of(at);
            dialog.add_response(&id, &wording.with_mnemonic(&response.label));
            dialog.set_response_appearance(&id, appearance_of(response.appearance));
            if response.is_default {
                dialog.set_default_response(Some(&id));
            }
            // Where no response is it, it stays "close", which none of the ids is.
            if response.is_close {
                dialog.set_close_response(&id);
            }
        }
        Self { dialog, plan, wording, guard: None }
    }

    /// The response that gives `answer`.
    pub(super) fn response(&self, answer: GnomeAlertAnswer) -> Option<GnomeResponse> {
        let (at, planned) = self.plan.responses.iter().enumerate().find(|(_, response)| response.answer == answer)?;
        Some(GnomeResponse { id: id_of(at), planned })
    }

    /// The button of the response that gives `answer`, while it has the words that the plan gives the response.
    pub(super) fn button(&self, answer: GnomeAlertAnswer) -> Option<gtk::Button> {
        let words = self.wording.with_mnemonic(&self.response(answer)?.planned.label);
        // The dialog's own child, since it is not in the tree of widgets before it is shown.
        let button = self.dialog.child().and_then(|child| button_named(&child, &words));
        if button.is_none() {
            glib::g_warning!("diogenes", "libadwaita has no button “{words}” in its dialog where it was looked for; the focus is where it puts it");
        }
        button
    }

    /// From when it is shown the dialog takes no answer for so long, not even by being closed, and
    /// nothing in it can be used. `focus` has the keyboard after that.
    pub(super) fn guard(&mut self, lasts: Duration, focus: Option<gtk::Widget>) {
        self.guard = Some(GnomeAlertGuard { lasts, focus });
    }

    /// Shows it in `parent`, or as a window of its own. `answered` hears once what was chosen, and
    /// `None` if it was closed and the plan has no response for that. Never before this returns.
    pub(super) fn present(self, parent: Option<&adw::ApplicationWindow>, answered: impl Fn(Option<GnomeAlertAnswer>) + 'static) -> GnomeShownAlert {
        let is_answered = Rc::new(Cell::new(false));
        let already = Rc::clone(&is_answered);
        let plan = self.plan;
        let response = self.dialog.connect_response(None, move |_, id| {
            if !already.replace(true) {
                answered(answer_of(plan, id));
            }
        });
        // Escape chooses `close-response` without asking whether that is enabled.
        let dialog = self.guarded(|dialog, is_usable| dialog.set_can_close(is_usable));
        dialog.present(parent);
        GnomeShownAlert { dialog, response: Some(response), is_answered }
    }

    /// Shows it in `window`, which stays for as long as it does: a person who tells the window to close has the error bell for an answer, or, if there is
    /// `goes`, has that called. `answered` is as for [`present`](Self::present), of a button or Escape (0049).
    ///
    /// libadwaita gives a request to close the window to the dialog, as if it were Escape. It cannot make an answer of it while `can-close` is false, so
    /// that this stays so until the dialog is gone. Then libadwaita closes it for no button and no Escape either, and both are done here.
    pub(super) fn present_keeping(self, window: &adw::ApplicationWindow, goes: Option<GnomeWindowGoes>, answered: impl Fn(Option<GnomeAlertAnswer>) + 'static) -> GnomeShownAlert {
        self.dialog.set_can_close(false);
        let is_answered = Rc::new(Cell::new(false));
        let (already, plan) = (Rc::clone(&is_answered), self.plan);
        // Closing it chooses `close-response` once more, which the flag keeps from being heard: so it is set first.
        let answer_once = Rc::new(move |dialog: &adw::AlertDialog, id: &str| {
            if !already.replace(true) {
                answered(answer_of(plan, id));
                dialog.force_close();
            }
        });

        let answers = Rc::clone(&answer_once);
        let response = self.dialog.connect_response(None, move |dialog, id| answers(dialog, id));

        let is_usable = Rc::new(Cell::new(true));
        let (guarded, leaves) = (Rc::clone(&is_usable), self.dialog.downgrade());
        let escape = gtk::CallbackAction::new(move |_, _| {
            if let Some(dialog) = leaves.upgrade().filter(|_| guarded.get()) {
                answer_once(&dialog, &dialog.close_response());
            }
            glib::Propagation::Stop
        });
        let keys = gtk::ShortcutController::new();
        // Not in the capture phase: an input method that is composing in an entry needs Escape for itself. libadwaita's own is further out than the child.
        keys.set_propagation_phase(gtk::PropagationPhase::Bubble);
        keys.add_shortcut(gtk::Shortcut::new(Some(gtk::KeyvalTrigger::new(gdk::Key::Escape, gdk::ModifierType::empty())), Some(escape)));
        match self.dialog.child() {
            Some(child) => child.add_controller(keys),
            None => glib::g_warning!("diogenes", "libadwaita's dialog has no child where it was looked for; Escape does nothing in it, and its buttons do"),
        }

        let already = Rc::clone(&is_answered);
        let goes = goes.map(Rc::<dyn Fn()>::from);
        self.dialog.connect_close_attempt(move |dialog| {
            // A button says this too, just before its response.
            let (dialog, already, goes) = (dialog.downgrade(), Rc::clone(&already), goes.clone());
            glib::idle_add_local_once(move || {
                let Some(dialog) = dialog.upgrade().filter(|_| !already.get()) else { return };
                match goes {
                    Some(goes) => goes(),
                    None => dialog.error_bell(),
                }
            });
        });

        let dialog = self.guarded(move |_, usable| is_usable.set(usable));
        dialog.present(Some(window));
        GnomeShownAlert { dialog, response: Some(response), is_answered }
    }

    /// The dialog, which takes no answer for as long as its guard lasts, if it has one. `can_be_left` has Escape follow that.
    fn guarded(self, can_be_left: impl Fn(&adw::AlertDialog, bool) + 'static) -> adw::AlertDialog {
        let Self { dialog, plan, wording: _, guard } = self;
        if let Some(GnomeAlertGuard { lasts, focus }) = guard {
            let responses = (0..plan.responses.len()).map(id_of).collect();
            unanswerable_at_first(&dialog, responses, lasts, move |dialog, is_usable| {
                can_be_left(dialog, is_usable);
                if let Some(extra) = dialog.extra_child() {
                    extra.set_sensitive(is_usable);
                }
                if let Some(focus) = focus.as_ref().filter(|_| is_usable) {
                    // `set_focus` would give it to an entry itself, and not to the text in it that takes the keys.
                    focus.grab_focus();
                }
            });
        }
        dialog
    }
}

/// For so long from now none of these responses can be pressed: `dialog` may come under the hands of somebody who types (0028 section 5; 0058 section 2).
/// `make_usable` does the rest, now and when the time is over. Escape is among that: libadwaita has it choose `close-response` without asking whether that is enabled.
pub(crate) fn unanswerable_at_first(dialog: &adw::AlertDialog, responses: Vec<String>, lasts: Duration, make_usable: impl Fn(&adw::AlertDialog, bool) + 'static) {
    let make_usable = move |dialog: &adw::AlertDialog, is_usable| {
        responses.iter().for_each(|id| dialog.set_response_enabled(id, is_usable));
        make_usable(dialog, is_usable);
    };
    make_usable(dialog, false);
    let guarded = dialog.downgrade();
    glib::timeout_add_local_once(lasts, move || {
        // Withdrawn meanwhile, or its window has gone.
        if let Some(dialog) = guarded.upgrade() {
            make_usable(&dialog, true);
        }
    });
}

impl GnomeShownAlert {
    pub(super) fn is(&self, dialog: &adw::Dialog) -> bool {
        self.dialog.upcast_ref::<adw::Dialog>() == dialog
    }
}

impl Drop for GnomeShownAlert {
    fn drop(&mut self) {
        if let Some(response) = self.response.take() {
            self.dialog.disconnect(response);
        }
        // Once answered it closes by itself.
        if !self.is_answered.replace(true) {
            self.dialog.force_close();
        }
    }
}

/// What the response `id` says, if the plan has it.
fn answer_of(plan: &GnomeAlertDialogPlan, id: &str) -> Option<GnomeAlertAnswer> {
    plan.responses.iter().enumerate().find(|(at, _)| id_of(*at) == id).map(|(_, response)| response.answer)
}

fn id_of(place: usize) -> String {
    format!("response-{place}")
}

fn button_named(under: &gtk::Widget, label: &str) -> Option<gtk::Button> {
    if let Some(button) = under.downcast_ref::<gtk::Button>()
        && button.label().as_deref() == Some(label)
    {
        return Some(button.clone());
    }
    let mut child = under.first_child();
    while let Some(next) = child {
        if let Some(button) = button_named(&next, label) {
            return Some(button);
        }
        child = next.next_sibling();
    }
    None
}
