//! An `AdwAlertDialog` from the plan, for as long as its question is open.

use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeAlertAnswer, GnomeAlertDialogPlan, GnomeResponseAppearance};
use gtk::glib;

use crate::wording::{GnomeWording, fill};

/// A dialog that is not shown yet.
#[derive(Debug)]
pub(super) struct GnomeAlert {
    pub(super) dialog: adw::AlertDialog,
    plan: &'static GnomeAlertDialogPlan,
    wording: GnomeWording,
}

/// A dialog that is being shown. Dropped, it takes the dialog down, and nobody has answered.
#[derive(Debug)]
pub(super) struct GnomeShownAlert {
    dialog: adw::AlertDialog,
    response: Option<glib::SignalHandlerId>,
    is_answered: Rc<Cell<bool>>,
}

impl GnomeAlert {
    /// `arguments` are those of the heading; the body is ready.
    pub(super) fn new(plan: &'static GnomeAlertDialogPlan, wording: GnomeWording, arguments: &[(&str, &str)], body: Option<&str>) -> Self {
        // Neither text is markup, which is the default and is relied on: both may quote an archive.
        let dialog = adw::AlertDialog::new(Some(&fill(&wording.plain(&plan.heading), arguments)), body);
        for (at, response) in plan.responses.iter().enumerate() {
            let id = id_of(at);
            dialog.add_response(&id, &wording.with_mnemonic(&response.label));
            dialog.set_response_appearance(&id, match response.appearance {
                GnomeResponseAppearance::Default => adw::ResponseAppearance::Default,
                GnomeResponseAppearance::Suggested => adw::ResponseAppearance::Suggested,
                GnomeResponseAppearance::Destructive => adw::ResponseAppearance::Destructive,
            });
            if response.is_default {
                dialog.set_default_response(Some(&id));
            }
            // Where no response is it, it stays "close", which none of the ids is.
            if response.is_close {
                dialog.set_close_response(&id);
            }
        }
        Self { dialog, plan, wording }
    }

    /// The id of the response that gives `answer`.
    pub(super) fn response_id(&self, answer: GnomeAlertAnswer) -> Option<String> {
        self.plan.responses.iter().position(|response| response.answer == answer).map(id_of)
    }

    /// Gives the keyboard focus to the first response, and not to what is above it.
    pub(super) fn focus_first_response(&self) {
        let Some(first) = self.plan.responses.first() else { return };
        let words = self.wording.with_mnemonic(&first.label);
        // The dialog's own child, since it is not in the tree of widgets before it is shown.
        let button = self.dialog.child().and_then(|child| button_named(&child, &words));
        if button.is_none() {
            glib::g_warning!("diogenes", "libadwaita has no button “{words}” in its dialog where it was looked for; the focus is where it puts it");
        }
        self.dialog.set_focus(button.as_ref());
    }

    /// Shows it in `parent`, or as a window of its own. `answered` hears once what was chosen, and
    /// `None` if it was closed and the plan has no response for that. Never before this returns.
    pub(super) fn present(self, parent: Option<&adw::ApplicationWindow>, answered: impl Fn(Option<GnomeAlertAnswer>) + 'static) -> GnomeShownAlert {
        let Self { dialog, plan, .. } = self;
        let is_answered = Rc::new(Cell::new(false));
        let already = Rc::clone(&is_answered);
        let response = dialog.connect_response(None, move |_, id| {
            if !already.replace(true) {
                answered(plan.responses.iter().enumerate().find(|(at, _)| id_of(*at) == id).map(|(_, response)| response.answer));
            }
        });
        dialog.present(parent);
        GnomeShownAlert { dialog, response: Some(response), is_answered }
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
