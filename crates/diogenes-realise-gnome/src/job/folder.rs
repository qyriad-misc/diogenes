//! "Open Folder": a folder in whatever shows folders here.

use adw::prelude::*;
use diogenes_plan::PlanArgument;
use diogenes_store::job::JobWirePath;
use diogenes_store::legible_text;
use gtk::{gio, glib};

use super::GnomeJobWords;
use crate::wording::fill;

fn that_it_is_not_shown(words: &GnomeJobWords, folder: &str) -> String {
    fill(&words.wording.message(&words.plan.job_presentation.toast.folder_not_shown), &[(PlanArgument::Folder, folder)])
}

/// Whoever pressed the button is told if it cannot be done, in `toasts`, which is their window's: GTK asks for the folder before it starts
/// anything, and says what came of it to nobody but us. The reason is the system's and in the log.
pub(super) fn show_folder(folder: &JobWirePath, words: GnomeJobWords, window: Option<&impl IsA<gtk::Window>>, toasts: Option<&adw::ToastOverlay>) {
    let called = legible_text(&folder.os.to_string_lossy()).into_owned();
    let name = legible_text(&folder.last_name_lossy()).into_owned();
    let toasts = toasts.map(ObjectExt::downgrade);
    let not_shown = move |because: &str| {
        glib::g_warning!("diogenes", "the folder “{called}” could not be shown: {because}");
        // Gone: with the window, and then nobody waits for it.
        if let Some(toasts) = toasts.and_then(|toasts| toasts.upgrade()) {
            let says = that_it_is_not_shown(&words, &name);
            // Not markup: it is a name.
            toasts.add_toast(adw::Toast::builder().title(says).use_markup(false).build());
        }
    };
    // By its very name: one that is nearly called this is another folder.
    let Some(path) = folder.os.to_os_string() else { return not_shown("its name is of another operating system") };
    gtk::FileLauncher::new(Some(&gio::File::for_path(path))).launch(window, gio::Cancellable::NONE, move |shown| {
        if let Err(error) = shown
            // Whoever was asked which app is to do it has chosen none.
            && !error.matches(gtk::DialogError::Dismissed)
        {
            not_shown(&error.to_string());
        }
    });
}

#[cfg(test)]
mod tests {
    use diogenes_plan::PlanTextSlot;

    use super::*;
    use crate::wording::GnomeWording;
    use crate::wording::in_slots::{assert_filled, message_of};

    /// 0065 section 4.
    #[test]
    fn whatever_is_said_of_a_folder_that_is_not_shown_is_filled() {
        let mut plan = crate::toy_plans::written::GNOME_PLAN.clone();
        plan.job_presentation.toast.folder_not_shown = message_of(&PlanTextSlot::GNOME_FOLDER_NOT_SHOWN);
        let words = GnomeJobWords { plan: Box::leak(Box::new(plan)), wording: GnomeWording { phrases: &[], messages: &[] } };
        assert_filled(&PlanTextSlot::GNOME_FOLDER_NOT_SHOWN, &that_it_is_not_shown(&words, "docs"));
    }
}
