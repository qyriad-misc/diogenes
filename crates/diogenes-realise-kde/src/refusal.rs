//! What was not done, told to whoever has just asked for it: `KdeRefusalsPlan`, from
//! `StoreTurn::refusals` (0030 item 4).
//!
//! The store keeps nothing of it, so each box is ours until it has been read, or its window has
//! closed. It asks nothing, and nothing comes of reading it.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{KdeDialogMethods, KdeNoticeKind, KdeNoticeTitle, KdeQtParented, KdeUiThread, KdeWidgetMethods, new_notice_dialog, qt};
use diogenes_plan::kde::KdePlan;
use diogenes_plan::PlanArgument;
use diogenes_store::{OperationRefusalReason, SettingRefusalReason, StoreRefusalReport, StoreRefusedThing, StoreTurn, legible_text};

use crate::page::KdePageTitle;
use crate::shell::KdeShell;
use crate::window::KdeSceneWindow;
use crate::wording::{KdeWording, report};

/// The boxes that nobody has read yet.
#[derive(Debug, Default)]
pub(crate) struct KdeToldRefusals {
    told: RefCell<Vec<KdeToldRefusal>>,
    /// How many there have been.
    count: Cell<u64>,
}

#[derive(Debug)]
struct KdeToldRefusal {
    number: u64,
    dialog: KdeQtParented<qt::QDialog>,
    /// The one it is over, whichever tabs that has by now. Of one that is by itself, nothing.
    window: Weak<KdeSceneWindow>,
}

impl KdeToldRefusals {
    /// See [`KdeRealisedApp::refusals`](crate::KdeRealisedApp::refusals).
    pub(crate) fn dialogs(&self) -> Vec<(KdeQtParented<qt::QDialog>, Option<KdeQtParented<qt::KXmlGuiWindow>>)> {
        self.told.borrow().iter().map(|told| (told.dialog.clone(), told.window.upgrade().map(|window| window.widget.clone()))).collect()
    }

    /// Whether one is over this window, with which it would go.
    pub(crate) fn is_over(&self, window: &Rc<KdeSceneWindow>) -> bool {
        self.told.borrow().iter().any(|told| std::ptr::eq(told.window.as_ptr(), Rc::as_ptr(window)))
    }

    /// The window closes, and Qt deletes what is over it.
    pub(crate) fn leave(&self, closing: &Rc<KdeSceneWindow>) {
        self.told.borrow_mut().retain(|told| !std::ptr::eq(told.window.as_ptr(), Rc::as_ptr(closing)));
    }

    /// Told to quit, which waits for none of them. Closing one runs its `read`, so the list is not borrowed meanwhile.
    pub(crate) fn close_all(&self, ui: KdeUiThread) {
        for told in self.told.take() {
            let _ = told.dialog.close(ui); // Gone: with its window.
        }
    }

    fn has_been_read(&self, number: u64) {
        self.told.borrow_mut().retain(|told| told.number != number);
    }
}

impl KdeShell {
    /// One box for each gesture, shown and not waited for.
    pub(crate) fn tell_refusals(&self, ui: KdeUiThread, turn: &StoreTurn) {
        for refused in &turn.refusals {
            let KdeRefusalWords { title, text, list } = KdeRefusalWords::of(self.plan, self.wording, refused);
            let list: Vec<&str> = list.iter().map(String::as_str).collect();
            // In no other window than that of the gesture, which may have closed by now.
            let window = refused.beside.and_then(|document| self.window_of(document));
            // Of a setting, over what it was set with.
            let settings = self.settings_dialog().filter(|_| refused.refused.iter().all(is_of_a_setting));
            let parent = settings.map(|open| open.dialog.upcast()).or_else(|| window.as_ref().map(|window| window.widget.upcast()));

            let number = self.refusals.count.get();
            self.refusals.count.set(number + 1);
            let shell = self.weak();
            let read = move |_ui| {
                if let Some(shell) = shell.upgrade() {
                    shell.refusals.has_been_read(number);
                }
            };
            let told = new_notice_dialog(ui, parent.as_ref(), KdeNoticeKind::Error, title.as_deref().map_or(KdeNoticeTitle::OfItsKind, KdeNoticeTitle::Ours), &text, &list, read).and_then(|dialog| {
                let window = window.as_ref().map(Rc::downgrade).unwrap_or_default();
                self.refusals.told.borrow_mut().push(KdeToldRefusal { number, dialog: dialog.clone(), window });
                // By itself as well: somebody has just done something and waits to see what comes of it.
                dialog.open_over_its_parent(ui)
            });
            if let Err(gone) = told {
                self.refusals.has_been_read(number);
                report(format_args!("nobody could be told what was not done ({title:?}: {text} {list:?}): {gone}"));
            }
        }
    }
}

/// What a box says.
#[derive(Debug, Clone, PartialEq, Eq)]
struct KdeRefusalWords {
    /// `None`: KDE's own for an error.
    title: Option<String>,
    text: String,
    /// Empty if there is one thing, which the text says.
    list: Vec<String>,
}

impl KdeRefusalWords {
    fn of(plan: &'static KdePlan, wording: KdeWording, StoreRefusalReport { beside: _, refused }: &StoreRefusalReport) -> Self {
        let operation = refused.first().map(|first| first.refusal.operation).filter(|operation| refused.iter().all(|thing| thing.refusal.operation == *operation));
        // Several are about no one archive.
        let archive = if let [only] = &refused[..] { name_of(only) } else { String::new() };
        let title = operation.and_then(|operation| wording.title_of_what_was_not_done(plan, operation, &archive));
        let line = |thing| line_of(plan, wording, thing);
        let (text, list) = match &refused[..] {
            [only] => (line(only), Vec::new()),
            // By the reason: what was not saved holds all the same, and was done (0047 item 3).
            several if several.iter().all(is_of_a_setting) && several.iter().any(|thing| matches!(thing.refusal.reason, OperationRefusalReason::Setting { because: SettingRefusalReason::NotKept, .. })) => {
                (wording.message(&plan.refusals.settings_not_saved), several.iter().map(line).collect())
            }
            several => (wording.message(&plan.refusals.several), several.iter().map(line).collect()),
        };
        Self { title, text, list }
    }
}

const fn is_of_a_setting(thing: &StoreRefusedThing) -> bool {
    matches!(thing.refusal.reason, OperationRefusalReason::Setting { .. })
}

/// Empty if it has none that may be shown.
fn name_of(StoreRefusedThing { about, .. }: &StoreRefusedThing) -> String {
    about.as_ref().map(|location| KdePageTitle::of(location).name).unwrap_or_default()
}

fn line_of(plan: &'static KdePlan, wording: KdeWording, thing: &StoreRefusedThing) -> String {
    let refusal = &thing.refusal;
    let message = match refusal.reason {
        OperationRefusalReason::Undeclared
        | OperationRefusalReason::BadArgument { .. }
        | OperationRefusalReason::BadSubject
        | OperationRefusalReason::Setting { because: SettingRefusalReason::Undeclared, .. } => wording.message(&plan.refusals.mistake),
        OperationRefusalReason::NotNow | OperationRefusalReason::NoComputedValue { .. } | OperationRefusalReason::AnswerLost | OperationRefusalReason::Setting { .. } => legible_text(&refusal.message).into_owned(),
    };
    wording.about_a_thing(&plan.refusals.line, (PlanArgument::Name, &name_of(thing)), message)
}

#[cfg(test)]
mod tests {
    use diogenes_store::{DocumentId, DocumentLocation, OperationRefusal};
    use diogenes_ui_model::{OperationId, ParamId, SettingId};

    use super::*;
    use crate::toy_plans::written::KDE_PLAN as PLAN;

    const WORDING: KdeWording = KdeWording { phrases: &[], messages: &[] };

    fn thing(archive: Option<DocumentLocation>, operation: OperationId, reason: OperationRefusalReason) -> StoreRefusedThing {
        StoreRefusedThing { about: archive, refusal: OperationRefusal { operation, reason, message: "Not now.\nTry <b>later</b>.".to_owned() } }
    }

    fn file(name: &str) -> Option<DocumentLocation> {
        Some(DocumentLocation::File(format!("/somewhere/{name}").into()))
    }

    fn told(refused: Vec<StoreRefusedThing>) -> KdeRefusalWords {
        KdeRefusalWords::of(&PLAN, WORDING, &StoreRefusalReport { beside: None::<DocumentId>, refused })
    }

    #[test]
    fn one_thing_is_named_in_the_text() {
        let job = &PLAN.jobs[0];
        let KdeRefusalWords { title, text, list } = told(vec![thing(file("{message}\n.zip"), job.operation, OperationRefusalReason::NotNow)]);
        let act = WORDING.plain(&job.act);
        assert_eq!((title, text.as_str()), (Some(format!("Could Not {act} {{message}}⏎.zip")), "“{message}⏎.zip”: Not now.⏎Try <b>later</b>."));
        assert_eq!(list, [""; 0]);
        // One that is called as a hole in the title is.
        assert_eq!(told(vec![thing(file("{act}.zip"), job.operation, OperationRefusalReason::NotNow)]).title, Some(format!("Could Not {act} {{act}}.zip")));
    }

    #[test]
    fn many_things_are_a_list_of_all() {
        let operation = PLAN.jobs[0].operation;
        let many = (0..40).map(|at| thing(file(&format!("{at}.zip")), operation, OperationRefusalReason::NotNow)).collect();
        let KdeRefusalWords { title, text, list } = told(many);
        assert_eq!(title, Some(format!("Could Not {}", WORDING.plain(&PLAN.jobs[0].act))), "it names none of them");
        assert_eq!((text, list.len()), (WORDING.message(&PLAN.refusals.several), 40));
        assert!(list[39].starts_with("“39.zip”: "), "{}", list[39]);
    }

    /// Two that one Apply has changed and that could not be saved hold all the same; one that only was refused does not.
    #[test]
    fn settings_that_were_not_saved_are_not_called_undone() {
        let setting = |because| thing(None, OperationId(""), OperationRefusalReason::Setting { setting: SettingId("some"), because });
        let not_kept = || setting(SettingRefusalReason::NotKept);
        let (saved, undone) = (WORDING.message(&PLAN.refusals.settings_not_saved), WORDING.message(&PLAN.refusals.several));
        assert_ne!(saved, undone);
        assert_eq!(told(vec![not_kept(), not_kept()]).text, saved);
        assert_eq!(told(vec![setting(SettingRefusalReason::LockedByAdministrator), not_kept()]).text, saved, "that one could not be saved either");
        assert_eq!(told(vec![setting(SettingRefusalReason::LockedByAdministrator), setting(SettingRefusalReason::DoesNotFit)]).text, undone);
        assert_eq!(told(vec![not_kept(), thing(file("a.zip"), PLAN.jobs[0].operation, OperationRefusalReason::NotNow)]).text, undone, "an archive is no setting");
        assert_eq!(told(vec![not_kept()]).list, [""; 0], "one alone says it by itself");
    }

    /// KDE has a title for an error, and the text of one inside another archive names nothing: its file is not to be shown.
    #[test]
    fn what_has_no_name_is_not_given_one() {
        let nothing = OperationId("");
        assert_eq!(told(vec![thing(None, nothing, OperationRefusalReason::NotNow)]), KdeRefusalWords { title: None, text: "Not now.⏎Try <b>later</b>.".to_owned(), list: vec![] });
        let mixed = vec![thing(file("a.zip"), PLAN.jobs[0].operation, OperationRefusalReason::NotNow), thing(file("b.zip"), nothing, OperationRefusalReason::NotNow)];
        assert_eq!(told(mixed).title, None);
        let of_a_job = told(vec![thing(None, PLAN.jobs[0].operation, OperationRefusalReason::NotNow)]);
        assert_eq!(of_a_job.title, Some(format!("Could Not {}", WORDING.plain(&PLAN.jobs[0].act))), "it ends in no hole");
    }

    #[test]
    fn what_was_written_for_a_programmer_is_not_shown() {
        for reason in [OperationRefusalReason::Undeclared, OperationRefusalReason::BadArgument { param: ParamId("destination") }, OperationRefusalReason::BadSubject] {
            let text = told(vec![thing(file("a.zip"), PLAN.jobs[0].operation, reason)]).text;
            assert_eq!(text, format!("“a.zip”: {}", WORDING.message(&PLAN.refusals.mistake)));
        }
    }
}
