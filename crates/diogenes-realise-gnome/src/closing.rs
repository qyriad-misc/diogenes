//! Whether a window closes with a question of a job in it (0027 item 2.3; 0028, amendment 24).
//!
//! libadwaita answers the request to close a window that has a dialog by closing the dialog, and stops there: its handler stands before any of ours
//! (`adw-dialog-host.c`, 1.10.0, `close_request_cb`). That closes the question as Escape does, and so stops a job that is to outlive the window. Only an
//! emission hook hears of the request earlier.

use gtk::glib;
use gtk::glib::translate::IntoGlib as _;
use gtk::prelude::*;

type BeforeClosing = Box<dyn Fn(&gtk::Window) -> glib::ControlFlow>;

/// Has `heard` hear of every request to close a window of this process, before anybody else does. `Break`: it is not to hear of another.
///
/// To be called on the thread of GTK, once that is initialised.
pub(crate) fn before_a_window_closes(heard: impl Fn(&gtk::Window) -> glib::ControlFlow + 'static) {
    // Its signals are not there before its class is.
    let class = glib::Class::<gtk::Window>::from_type(gtk::Window::static_type());
    let Some(signal) = glib::subclass::SignalId::lookup("close-request", gtk::Window::static_type()) else {
        glib::g_critical!("diogenes", "GTK's windows have no signal `close-request`; a window that is closed while a job asks something in it stops that job");
        return;
    };
    drop(class);
    let data: *mut BeforeClosing = Box::into_raw(Box::new(Box::new(heard)));
    // SAFETY: the signal is one of GtkWindow's, which allows hooks. `data` is what the two functions take it for, and is freed by the second alone,
    // which GObject calls once, after the last call of the first.
    unsafe {
        glib::gobject_ffi::g_signal_add_emission_hook(signal.into_glib(), 0, Some(hears), data.cast(), Some(forgets));
    }
}

unsafe extern "C" fn hears(_: *mut glib::gobject_ffi::GSignalInvocationHint, count: u32, values: *const glib::gobject_ffi::GValue, data: glib::ffi::gpointer) -> glib::ffi::gboolean {
    if count == 0 {
        return glib::ControlFlow::Continue.into_glib();
    }
    // SAFETY: GObject hands over as many values as it says, and the first is the object that emits. `glib::Value` is a `GValue`, and is only borrowed.
    let window = unsafe { &*values.cast::<glib::Value>() }.get::<gtk::Window>();
    // SAFETY: made by `before_a_window_closes`, and not freed yet.
    let heard = unsafe { &*data.cast::<BeforeClosing>() };
    window.map_or(glib::ControlFlow::Continue, |window| heard(&window)).into_glib()
}

unsafe extern "C" fn forgets(data: glib::ffi::gpointer) {
    // SAFETY: as above, and GObject calls this once.
    drop(unsafe { Box::from_raw(data.cast::<BeforeClosing>()) });
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use adw::prelude::*;

    use super::*;

    /// What the hook does is done before libadwaita looks for a dialog, so that the window goes with the first request.
    #[gtk::test]
    fn a_question_that_makes_way_does_not_keep_its_window() {
        adw::init().unwrap();
        let answers: Rc<RefCell<Vec<String>>> = Rc::default();
        let window = |question: &adw::AlertDialog| {
            let window = adw::ApplicationWindow::builder().content(&gtk::Label::new(None)).build();
            window.present();
            question.add_response("cancel", "Cancel");
            question.set_close_response("cancel");
            let heard = Rc::clone(&answers);
            question.connect_response(None, move |_, answer| heard.borrow_mut().push(answer.to_owned()));
            question.present(Some(&window));
            window
        };
        let requests: Rc<RefCell<Vec<gtk::Window>>> = Rc::default();
        let is_closed = |window: &adw::ApplicationWindow| !gtk::Window::list_toplevels().contains(window.upcast_ref());

        // As it is without it: Escape, and no more.
        let left = adw::AlertDialog::new(None, None);
        let kept = window(&left);
        kept.close();
        assert_eq!((answers.take(), is_closed(&kept)), (vec!["cancel".to_owned()], false));

        let question = adw::AlertDialog::new(None, None);
        let (heard, making_way) = (Rc::clone(&requests), question.clone());
        before_a_window_closes(move |window| {
            heard.borrow_mut().push(window.clone());
            making_way.force_close();
            glib::ControlFlow::Break
        });
        let goes = window(&question);
        goes.close();
        assert_eq!(requests.take(), [goes.clone().upcast::<gtk::Window>()]);
        assert!(is_closed(&goes), "it went with the first request");
        kept.close();
        assert!(requests.take().is_empty(), "it wanted to hear of no other");
        kept.destroy();
    }
}
