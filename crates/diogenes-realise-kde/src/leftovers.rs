//! What an earlier run of the app has left behind: `KdeLeftoverMessagePlan`.
//!
//! It is about no document, and is above the tabs of the first window there is. No window is opened for it.

use std::rc::Rc;

use diogenes_kde_toolkit::{
    KdeActionMethods, KdeColumnMethods, KdeMessagePosition, KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods,
    new_action_within, new_message_widget, qt, show_folder,
};
use diogenes_plan::kde::KdeLeftoverMessagePlan;
use diogenes_store::job::JobWirePath;
use diogenes_store::{Intent, StoreLeftover, StoreLeftoverId, StoreLeftoverStanding, StoreView, legible_text};

use crate::failure::kind_of;
use crate::shell::KdeShell;
use crate::window::{KdeSceneWindow, KdeWindowNumber};
use crate::wording::report;

/// One of them, where it is told.
#[derive(Debug, Clone)]
pub(crate) struct KdeToldLeftover {
    id: StoreLeftoverId,
    window: KdeWindowNumber,
    pub(crate) message: KdeQtParented<qt::KMessageWidget>,
}

impl KdeShell {
    /// Each that nobody has put away is in a window, if there is one. If that closes it goes to another.
    pub(crate) fn show_leftovers(&self, ui: KdeUiThread, view: StoreView<'_>) {
        let told = self.leftovers.take();
        let (stay, go): (Vec<_>, Vec<_>) = told.into_iter().partition(|told| view.leftovers().iter().any(|leftover| leftover.id == told.id) && self.window(told.window).is_some());
        for told in go {
            let _ = told.message.discard(ui); // Gone: with its window.
        }
        *self.leftovers.borrow_mut() = stay;
        let Some(window) = self.windows().into_iter().next() else { return };
        for leftover in view.leftovers() {
            let is_told = self.leftovers.borrow().iter().any(|told| told.id == leftover.id);
            if !is_told && let Ok(told) = self.tell_leftover(ui, &window, leftover) {
                self.leftovers.borrow_mut().push(told);
            }
        }
    }

    fn tell_leftover(&self, ui: KdeUiThread, window: &Rc<KdeSceneWindow>, leftover: &StoreLeftover) -> Result<KdeToldLeftover, KdeQtObjectGone> {
        let plan = &self.plan.job_endings.leftover;
        let KdeLeftoverMessagePlan { message_type, heading, will_try_again, folder_not_there, given_up, open_folder, open_folder_icon, because: _ } = plan;
        let message = window.above_the_tabs.add_row(ui, new_message_widget(ui, KdeMessagePosition::Header), 0, KdeRowFill::FullWidth)?;
        let becomes = match leftover.standing {
            StoreLeftoverStanding::WillTryAgain => will_try_again,
            StoreLeftoverStanding::FolderNotThere => folder_not_there,
            StoreLeftoverStanding::GivenUp => given_up,
        };
        let places = leftover.places.iter().map(|place| legible_text(&place.os.to_string_lossy()).into_owned());
        let text = places.chain([self.wording.message(becomes)]).collect::<Vec<_>>().join("\n");
        message.set_message(ui, kind_of(*message_type), Some(&self.wording.plain(heading)), &text)?;

        if let Some(folder) = leftover.folder_to_show.as_ref().and_then(folder_by_name) {
            let open = new_action_within(ui, &message, &self.wording.with_mnemonic(open_folder), &open_folder_icon.0, "")?;
            let over = window.widget.upcast();
            open.on_triggered(ui, move |ui| show_folder_over(ui, &folder, &over))?;
            message.set_buttons(ui, [&open])?;
        }
        let (store, id) = (self.store.clone(), leftover.id);
        message.let_it_be_closed(ui, move |_ui| store.dispatch(Intent::LeftoverPutAway { leftover: id }))?;
        message.set_visible(ui, true)?;
        Ok(KdeToldLeftover { id, window: window.number, message })
    }
}

/// By its very name, or not at all: a folder that is nearly called this is another folder.
pub(crate) fn folder_by_name(folder: &JobWirePath) -> Option<String> {
    folder.os.to_os_string()?.into_string().ok()
}

/// Shows it in the file manager, for whoever pressed a button in the window `over`. KDE says it to them if that cannot be done.
pub(crate) fn show_folder_over(ui: KdeUiThread, folder: &str, over: &KdeQtParented<qt::QWidget>) {
    let called = legible_text(folder).into_owned();
    let not_shown = move |_ui, because: String| report(format_args!("the folder {called} could not be shown: {}", legible_text(&because)));
    let _ = show_folder(ui, folder, Some(over), not_shown); // Gone: with the window that the button is in.
}
