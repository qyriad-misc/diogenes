//! Jobs at the bottom of a window: `KdeJobSurface::WindowJobTracker`.

use std::time::Duration;

use diogenes_kde_toolkit::{
    KdeApplication, KdeColumnMethods, KdeLabelMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods, new_job_row, new_window_job_tracker, qt,
};

use crate::shell::KdeShell;
use crate::window::KdeWindowNumber;

/// As long as KDE's own trackers wait, so that what is done at once does not flash up.
pub(super) const BEFORE_IT_SHOWS: Duration = Duration::from_millis(500);

/// Where a window has its rows: below its tabs, and for whichever of them they are.
#[derive(Debug)]
pub(crate) struct KdeJobRows {
    column: KdeQtParented<qt::QVBoxLayout>,
    tracker: KdeQtParented<qt::KStatusBarJobTracker>,
}

impl KdeJobRows {
    /// Rows go to the end of `column`, which is in `window`.
    pub(crate) fn new(ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>, column: KdeQtParented<qt::QVBoxLayout>) -> Result<Self, KdeQtObjectGone> {
        Ok(Self { column, tracker: new_window_job_tracker(ui, window)? })
    }

    pub(super) fn add_row(
        &self,
        ui: KdeUiThread,
        window: KdeWindowNumber,
        job: &KdeQtParented<qt::KJob>,
        activity: &str,
        about: &str,
        wait: Duration,
    ) -> Result<KdeJobRow, KdeQtObjectGone> {
        let (row, activity) = new_job_row(ui, &self.tracker, job, activity, about)?;
        let row = self.column.add_row(ui, row, 0, KdeRowFill::FullWidth)?;
        let waiting = row.clone();
        KdeApplication::run_after(ui, wait, move |ui| {
            let _ = waiting.set_visible(ui, true); // Gone: the job was done sooner.
        });
        Ok(KdeJobRow { window, widget: row, activity })
    }
}

/// The row of one job.
#[derive(Debug, Clone)]
pub(super) struct KdeJobRow {
    window: KdeWindowNumber,
    widget: KdeQtParented<qt::QWidget>,
    activity: KdeQtParented<qt::QLabel>,
}

impl KdeJobRow {
    pub(super) fn is_in(&self, window: KdeWindowNumber) -> bool {
        self.window == window
    }

    /// In the place of the activity.
    pub(super) fn say(&self, ui: KdeUiThread, words: &str) -> Result<(), KdeQtObjectGone> {
        self.activity.set_label_text(ui, words)
    }

    /// If somebody has just pressed "Stop", that button had the keyboard, and it would be nowhere.
    pub(super) fn take_down(self, ui: KdeUiThread, shell: &KdeShell) {
        let _ = self.widget.discard(ui); // Gone: with its window.
        let shell = shell.weak();
        // Once Qt has deleted it.
        KdeApplication::run_after(ui, Duration::ZERO, move |ui| {
            if let Some(window) = shell.upgrade().and_then(|shell| shell.window(self.window))
                && window.widget.has_a_place_for_the_keyboard(ui) == Ok(false)
            {
                let _ = window.focus_content(ui); // Gone: closed just now.
            }
        });
    }
}
