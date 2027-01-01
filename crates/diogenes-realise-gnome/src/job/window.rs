//! The small window for jobs that no other window shows (0027 item 3).

use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_store::{StoreHandle, StoreView};
use gtk::glib;

use super::report::GnomeJobReports;
use super::row::GnomeJobList;
use super::{GnomeJobWords, ShownJob};

/// An `AdwWindow`, as `GnomeJobsWindowPlan` has it.
///
/// It is one of the application's windows for GTK, so the process stays while it is there, also when
/// it is only left to tell of what has ended.
#[derive(Debug)]
pub(super) struct GnomeJobsWindow {
    widget: adw::Window,
    list: GnomeJobList,
    /// While no job runs. Else what closing would do is unclear, so there is no button for it, and
    /// a request that comes all the same is refused.
    may_close: Rc<Cell<bool>>,
}

impl GnomeJobsWindow {
    /// `closed` is called when a person closes it, which they can only once every job has ended.
    pub(super) fn new(app: &adw::Application, words: GnomeJobWords, store: &StoreHandle, reports: &GnomeJobReports, closed: impl Fn() + 'static) -> Self {
        let plan = &words.plan.job_presentation.window;
        let list = GnomeJobList::new(words, store, reports);
        let content = adw::ToolbarView::new();
        content.add_top_bar(&adw::HeaderBar::new());
        // Where a row says that its folder could not be shown (0070 amendment 1).
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(list.widget()));
        content.set_content(Some(&toasts));
        let widget = adw::Window::builder()
            .application(app)
            .title(words.wording.plain(&plan.title))
            .default_width(i32::try_from(plan.width).unwrap_or(i32::MAX))
            .resizable(false)
            // Takes the close button out of the header bar.
            .deletable(false)
            .content(&content)
            .build();
        // A window that cannot be resized is as wide as its content, whatever its default is; and an
        // `AdwWindow` asks for 360×200 unless it is told otherwise, which is taller than a row.
        widget.set_size_request(i32::try_from(plan.width).unwrap_or(i32::MAX), 1);

        let may_close = Rc::new(Cell::new(false));
        let may = Rc::clone(&may_close);
        widget.connect_close_request(move |_| {
            if !may.get() {
                return glib::Propagation::Stop;
            }
            closed();
            glib::Propagation::Proceed
        });
        Self { widget, list, may_close }
    }

    /// Presented by the first call.
    pub(super) fn show(&self, rows: &[ShownJob<'_>], view: StoreView<'_>) {
        self.list.show(rows, view);
        let may_close = rows.iter().all(|(_, job)| job.ending.is_some());
        self.may_close.set(may_close);
        self.widget.set_deletable(may_close);
        if !self.widget.is_visible() {
            self.widget.present();
        }
    }

    pub(super) fn widget(&self) -> adw::Window {
        self.widget.clone()
    }

    pub(super) fn destroy(self) {
        self.widget.destroy();
    }
}
