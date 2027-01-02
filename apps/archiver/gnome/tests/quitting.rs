//! Quit, while it is still being found out where a file is that somebody opens: that file gets no window, neither then nor when the
//! disk answers, also if a job keeps the process (0066 section 3, item 6; 0027 item 5).
//!
//! The program's own plan, definition and realiser over a store whose disk answers when the test says so. Needs a display and a session
//! bus with no other instance on it, as `corpus.rs` does. A program of its own, since GTK wants the main thread.

#[cfg(target_os = "linux")]
fn main() {
    linux::quitting_refuses_what_waits();
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::Cell;
    use std::path::PathBuf;
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::Duration;

    use archiver_definition::ARCHIVER;
    use archiver_plans::{GNOME_GSETTINGS_SCHEMA_DIGEST, GNOME_PLAN};
    use diogenes_realise_gnome::{GnomeSettingStorage, GnomeUiThreadWaker, realise_gnome};
    use diogenes_store::testing::{RecordingApplication, RecordingExecutor, each_is_where_it_says};
    use diogenes_store::{AppState, DocumentId, DocumentLocation, Intent, RequestOrigin, Store, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning};
    use diogenes_ui_model::Platform;
    use gtk::prelude::*;
    use gtk::{gio, glib};

    const A_MOMENT: Duration = Duration::from_millis(500);

    /// Says of everything that was asked where it is.
    fn disk_answers(disk: &RecordingExecutor, store: &StoreHandle) {
        disk.take().iter().filter_map(each_is_where_it_says).for_each(|found| store.inbox().post(found));
    }

    fn open(store: &StoreHandle, file: &str) {
        store.dispatch(Intent::OpenRequested { locations: vec![DocumentLocation::File(PathBuf::from(file))], origin: RequestOrigin::FileManager, beside: None });
    }

    fn documents(store: &StoreHandle) -> Vec<DocumentId> {
        store.with(|store| store.view().documents().collect())
    }

    pub fn quitting_refuses_what_waits() {
        // Else GLib would go on after a check in what it runs, and the program would end with what this is not about.
        let says = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            says(panic);
            std::process::exit(101);
        }));

        let disk = RecordingExecutor::default();
        let inbox = StoreInbox::new(Arc::new(GnomeUiThreadWaker));
        let settings = GnomeSettingStorage::new(&GNOME_PLAN, GNOME_GSETTINGS_SCHEMA_DIGEST);
        let memory = settings.window_memory();
        let state = AppState { store: StoreState::new(&ARCHIVER, Platform::Gnome, StoreInstanceNonce(0)), application: RecordingApplication::default() };
        let store = StoreHandle::new(Store::new(state, Box::new(disk.clone()), Box::new(settings), inbox, StoreTuning::default()));
        let app = realise_gnome(&GNOME_PLAN, &ARCHIVER, store.clone(), memory);

        let is_done = Rc::new(Cell::new(false));
        glib::spawn_future_local({
            let (store, is_done) = (store.clone(), Rc::clone(&is_done));
            async move {
                let program = || gio::Application::default().and_downcast::<gtk::Application>().expect("it runs");
                glib::timeout_future(A_MOMENT).await;
                open(&store, "/first.zip");
                disk_answers(&disk, &store);
                glib::timeout_future(A_MOMENT).await;
                assert_eq!((documents(&store).len(), program().windows().len()), (1, 1));
                open(&store, "/second.zip");
                assert_eq!(documents(&store).len(), 1, "the second waits");

                // As a job does that somebody still wants.
                let job = program().hold();
                program().activate_action("quit", None);
                glib::timeout_future(A_MOMENT).await;
                assert_eq!((documents(&store).len(), program().windows().len()), (0, 0), "and nothing says why it was not opened");
                disk_answers(&disk, &store);
                glib::timeout_future(A_MOMENT).await;
                assert_eq!((documents(&store).len(), program().windows().len()), (0, 0), "a window came after everything was closed");

                // The process is there still, and opens what somebody opens from now on.
                open(&store, "/third.zip");
                glib::timeout_future(A_MOMENT).await;
                assert_eq!((documents(&store).len(), program().windows().len()), (1, 1));
                program().activate_action("quit", None);
                is_done.set(true);
                drop(job);
            }
        });
        // It has to end by that alone.
        glib::timeout_add_seconds_local_once(60, || panic!("the program still runs a minute later"));
        assert_eq!(app.run(), ExitCode::SUCCESS);
        assert!(is_done.get(), "the program ended before it was told to");
    }
}
