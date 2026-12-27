//! "Open Folder": a folder in whatever shows folders here.

use diogenes_store::job::JobWirePath;
use diogenes_store::legible_text;
use gtk::prelude::*;
use gtk::{gio, glib};

/// Nobody waits for it. If it cannot be done the log says so.
pub(super) fn show_folder(folder: &JobWirePath, window: Option<&impl IsA<gtk::Window>>) {
    let called = legible_text(&folder.os.to_string_lossy()).into_owned();
    // By its very name: one that is nearly called this is another folder.
    let Some(path) = folder.os.to_os_string() else {
        glib::g_warning!("diogenes", "the folder “{called}” cannot be shown, since its name is of another operating system");
        return;
    };
    gtk::FileLauncher::new(Some(&gio::File::for_path(path))).launch(window, gio::Cancellable::NONE, move |shown| {
        if let Err(error) = shown
            // Whoever was asked which app is to do it has chosen none.
            && !error.matches(gtk::DialogError::Dismissed)
        {
            glib::g_warning!("diogenes", "no app could be started that shows the folder “{called}”: {error}. Open it in a file manager");
        }
    });
}
