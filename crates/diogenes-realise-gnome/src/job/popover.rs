//! Jobs in the header bar: the button, and the popover with a row for each (0002 D6.3), and for what an earlier run has left behind.

use std::collections::BTreeSet;

use diogenes_plan::gnome::GnomeJobSurface;
use diogenes_store::job::JobId;
use diogenes_store::{DocumentId, DocumentListing, StoreHandle, StoreLeftover, StoreView};
use gtk::glib;
use gtk::prelude::*;

use super::report::GnomeJobReports;
use super::row::GnomeJobList;
use super::{GnomeJobWords, ShownJob, is_without_a_document};

/// The `GtkMenuButton` whose popover lists jobs.
///
/// Which jobs have a row, and how long, is what `GnomeHeaderControl::JobsButton` says of
/// every such button.
#[derive(Debug)]
pub(crate) struct GnomeJobsButton {
    button: gtk::MenuButton,
    list: GnomeJobList,
    words: GnomeJobWords,
}

impl GnomeJobsButton {
    pub(crate) fn new(button: gtk::MenuButton, words: GnomeJobWords, store: &StoreHandle, reports: &GnomeJobReports) -> Self {
        let list = GnomeJobList::new(words, store, reports);
        let popover = gtk::Popover::builder().child(list.widget()).build();
        begins_with_the_first_row(&popover, list.rows_box());
        button.set_popover(Some(&popover));
        button.set_visible(false);
        Self { button, list, words }
    }

    pub(crate) fn widget(&self) -> &gtk::MenuButton {
        &self.button
    }

    /// Opens the popover, if it has a row, once the window has been drawn. **Not earlier:** GTK waits for
    /// the compositor to place a popover, and that waits for the first picture of the window, so in one
    /// that has only just been presented both would wait for ever (`docs/research/gnome.md` §10).
    pub(crate) fn open(&self) {
        if self.button.is_visible() {
            // The callback comes at the beginning of a frame. What is idle comes when that is drawn.
            self.button.add_tick_callback(|button, _| {
                let button = button.clone();
                glib::idle_add_local_once(move || button.popup());
                glib::ControlFlow::Break
            });
        }
    }

    /// `untold`: ended with a row to show, when there was no window. `true`: the popover was open and has gone with its last row, and nobody
    /// has the keyboard now.
    pub(crate) fn show(&self, view: StoreView<'_>, document: Option<DocumentId>, untold: &BTreeSet<JobId>) -> bool {
        let told_by_page = match document.and_then(|document| view.listing(document)) {
            Some(DocumentListing::Failed { job, nothing_listed: true, .. }) => Some(job),
            _ => None,
        };
        let outlived: BTreeSet<JobId> = view.jobs_that_outlive_windows().filter(|(_, job)| is_without_a_document(view, job)).map(|(id, _)| id).collect();
        let shown: Vec<ShownJob<'_>> = view
            .jobs()
            .filter(|(id, job)| {
                let is_of_this_window = document.is_some() && job.document == document;
                match self.words.ended(job) {
                    None => is_of_this_window || outlived.contains(id),
                    Some(ended) => ended.has_a_row && !job.put_away && (is_of_this_window || untold.contains(id) || self.list.has(*id)),
                }
            })
            // Why it could not be read is not so any more, or is being found out again.
            .filter(|(id, _)| Some(*id) != told_by_page && !view.is_overtaken_listing(*id))
            .filter(|(_, job)| self.words.is_planned_with_window(job, GnomeJobSurface::JobsPopover))
            .collect();
        self.list.show(&shown, view);
        self.show_the_button()
    }

    /// What an earlier run has left behind, if this is the window that tells of it. Answers as [`show`](Self::show) does.
    pub(crate) fn show_leftovers(&self, leftovers: &[StoreLeftover]) -> bool {
        self.list.show_leftovers(leftovers);
        self.show_the_button()
    }

    fn show_the_button(&self) -> bool {
        let was_open = self.button.popover().is_some_and(|popover| popover.is_visible());
        // Hiding the button closes its popover.
        self.button.set_visible(!self.list.is_empty());
        was_open && self.list.is_empty()
    }
}

/// GTK gives a popover the keyboard as it opens, but not if one of its widgets had it when that was taken out (`gtk_popover_show`, 4.24.1), as a row is
/// that somebody closes. And it goes by where a row *is*, which it does not know of one that has come while the popover was closed.
fn begins_with_the_first_row(popover: &gtk::Popover, rows: &gtk::Box) {
    let rows = rows.downgrade();
    popover.connect_map(move |_| {
        let rows = rows.clone();
        // By then they have their places.
        glib::idle_add_local_once(move || {
            if let Some(first) = rows.upgrade().and_then(|rows| rows.first_child())
                && first.focus_child().is_none()
            {
                first.child_focus(gtk::DirectionType::TabForward);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    /// A row comes and goes in between, as rows of jobs do.
    #[gtk::test]
    fn a_popover_has_the_keyboard_each_time_that_it_opens() {
        let rows = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let popover = gtk::Popover::builder().child(&gtk::ScrolledWindow::builder().child(&rows).build()).build();
        begins_with_the_first_row(&popover, &rows);
        let button = gtk::MenuButton::builder().popover(&popover).build();
        let (list, all) = (gtk::Button::new(), gtk::Box::new(gtk::Orientation::Vertical, 0));
        all.append(&button);
        all.append(&list);
        let window = gtk::Window::builder().child(&all).build();
        window.present();
        let run = |time| {
            let until = Instant::now() + Duration::from_millis(time);
            while Instant::now() < until {
                glib::MainContext::default().iteration(false);
                std::thread::sleep(Duration::from_millis(1));
            }
        };
        run(500);
        let row = || {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            let buttons = [gtk::Button::new(), gtk::Button::new()];
            buttons.iter().for_each(|button| row.append(button));
            rows.append(&row);
            (row, buttons)
        };
        for time in 0..3 {
            let (first, buttons) = row();
            list.grab_focus();
            button.popup();
            run(300);
            assert!(buttons[0].has_focus(), "the first button, the time {time}");
            button.popdown();
            run(300);
            // This one has no place yet when the popover opens.
            let (second, others) = row();
            button.popup();
            run(300);
            assert!(buttons[0].has_focus(), "the first button of the first row, the time {time}");
            others[1].grab_focus();
            // As when the last row is closed: it goes, and the button with it, whose popover is open still.
            rows.remove(&first);
            rows.remove(&second);
            button.set_visible(false);
            run(300);
            button.set_visible(true);
            run(300);
        }
        window.destroy();
    }
}
