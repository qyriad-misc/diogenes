//! An `AdwAlertDialog` from the plan, for as long as its question is open.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeAlertAnswer, GnomeAlertDialogPlan, GnomeAlertResponse, GnomeResponseAppearance};
use gtk::glib;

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
    is_answered: Rc<Cell<bool>>,
}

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
        let Self { dialog, plan, wording: _, guard } = self;
        let is_answered = Rc::new(Cell::new(false));
        let already = Rc::clone(&is_answered);
        let response = dialog.connect_response(None, move |_, id| {
            if !already.replace(true) {
                answered(plan.responses.iter().enumerate().find(|(at, _)| id_of(*at) == id).map(|(_, response)| response.answer));
            }
        });
        if let Some(GnomeAlertGuard { lasts, focus }) = guard {
            let make_usable = move |dialog: &adw::AlertDialog, is_usable| {
                (0..plan.responses.len()).for_each(|at| dialog.set_response_enabled(&id_of(at), is_usable));
                // Escape chooses `close-response` without asking whether that is enabled.
                dialog.set_can_close(is_usable);
                if let Some(extra) = dialog.extra_child() {
                    extra.set_sensitive(is_usable);
                }
            };
            make_usable(&dialog, false);
            let guarded = dialog.downgrade();
            glib::timeout_add_local_once(lasts, move || {
                // Withdrawn meanwhile, or its window has gone.
                let Some(dialog) = guarded.upgrade() else { return };
                make_usable(&dialog, true);
                if let Some(focus) = focus {
                    // `set_focus` would give it to an entry itself, and not to the text in it that takes the keys.
                    focus.grab_focus();
                }
            });
        }
        dialog.present(parent);
        GnomeShownAlert { dialog, response: Some(response), is_answered }
    }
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
        if !self.is_answered.get() {
            self.dialog.force_close();
        }
    }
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
