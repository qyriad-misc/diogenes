//! What was not done, told to whoever has just asked for it: `GnomeRefusalsPlan`, from
//! `StoreTurn::refusals` (0030 item 4).
//!
//! The store keeps nothing of it, so each alert is ours until it has been read, or its window has
//! closed. It asks nothing, and nothing comes of reading it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::GnomePlan;
use diogenes_store::{OperationRefusalReason, SettingRefusalReason, StoreRefusalReport, StoreRefusedThing, StoreTurn, legible_text};
use gtk::gio;

use crate::job::count;
use crate::shell::GnomeShell;
use crate::wording::{GnomeWording, fill, name_of};

/// The alerts that nobody has read yet.
///
/// As in the shell, no cell is borrowed while GTK is called.
#[derive(Debug, Default)]
pub(crate) struct GnomeToldRefusals {
    told: Rc<RefCell<Vec<GnomeToldRefusal>>>,
    /// How many there have been.
    count: Cell<u64>,
}

#[derive(Debug)]
struct GnomeToldRefusal {
    number: u64,
    dialog: adw::AlertDialog,
    /// The one it is on. `None`: it is by itself.
    window: Option<adw::ApplicationWindow>,
    #[expect(dead_code, reason = "held for its end: a window that libadwaita makes for a dialog does not keep the app")]
    held: Option<gio::ApplicationHoldGuard>,
}

impl GnomeToldRefusals {
    /// One alert for each gesture, shown and not waited for.
    pub(crate) fn tell(&self, shell: &GnomeShell, turn: &StoreTurn) {
        for refused in &turn.refusals {
            let GnomeRefusalWords { heading, body } = GnomeRefusalWords::of(shell.plan, shell.wording, refused);
            // Neither text is markup, which is the default and is relied on: both may quote an archive.
            let dialog = adw::AlertDialog::new(Some(&heading), Some(&body));
            dialog.add_response(CLOSE, &shell.wording.with_mnemonic(&shell.plan.refusals.close));
            dialog.set_default_response(Some(CLOSE));
            dialog.set_close_response(CLOSE);

            // On no other window than that of the gesture, which may have closed by now. A setting is changed in no document, and
            // where it is changed is where it has to be said (0045 section 2, rule 4).
            let over_settings = is_about_settings(refused).then(|| shell.settings.shown()).flatten();
            let window = match &over_settings {
                Some((_, window)) => window.clone(),
                None => refused.beside.and_then(|document| shell.window_of(document)),
            };
            let number = self.count.get();
            self.count.set(number + 1);
            let told = Rc::downgrade(&self.told);
            dialog.connect_closed(move |_| {
                if let Some(told) = told.upgrade() {
                    let read = take(&told, |told| told.number == number);
                    drop(read);
                }
            });
            let held = window.is_none().then(|| shell.app.hold());
            let parent: Option<gtk::Widget> = over_settings.map(|(settings, _)| settings.upcast()).or_else(|| window.clone().map(Cast::upcast));
            self.told.borrow_mut().push(GnomeToldRefusal { number, dialog: dialog.clone(), window: window.clone(), held });
            dialog.present(parent.as_ref());
        }
    }

    /// `window` is about to go, and what is on it with it.
    pub(crate) fn leave(&self, window: &adw::ApplicationWindow) {
        let gone = take(&self.told, |told| told.window.as_ref() == Some(window));
        drop(gone);
    }

    /// Every window closes, and nobody is to be kept waiting for one of these.
    pub(crate) fn close_all(&self) {
        let unread: Vec<_> = self.told.borrow().iter().map(|told| told.dialog.clone()).collect();
        for dialog in unread {
            dialog.force_close();
        }
    }
}

/// libadwaita knows the one response by this.
const CLOSE: &str = "close";

fn take(told: &RefCell<Vec<GnomeToldRefusal>>, is_meant: impl Fn(&GnomeToldRefusal) -> bool) -> Vec<GnomeToldRefusal> {
    told.borrow_mut().extract_if(.., |told| is_meant(told)).collect()
}

fn is_about_settings(report: &StoreRefusalReport) -> bool {
    report.refused.iter().all(|thing| matches!(thing.refusal.reason, OperationRefusalReason::Setting { .. }))
}

fn is_in_force_and_not_kept(thing: &StoreRefusedThing) -> bool {
    matches!(thing.refusal.reason, OperationRefusalReason::Setting { because: SettingRefusalReason::NotKept, .. })
}

/// What an alert says.
#[derive(Debug, Clone, PartialEq, Eq)]
struct GnomeRefusalWords {
    heading: String,
    body: String,
}

impl GnomeRefusalWords {
    fn of(plan: &'static GnomePlan, wording: GnomeWording, report: &StoreRefusalReport) -> Self {
        let refused = &report.refused;
        let words = &plan.refusals;
        let operation = refused.first().map(|first| first.refusal.operation).filter(|operation| refused.iter().all(|thing| thing.refusal.operation == *operation));
        let job = operation.and_then(|operation| plan.jobs.iter().find(|planned| planned.operation == operation));
        let called = job.map(|job| (wording.plain(&job.activity), wording.plain(&job.act)));
        let name = |thing: &StoreRefusedThing| thing.about.as_ref().and_then(name_of);

        let heading = match (&called, &refused[..]) {
            // What is said of it is that it holds, so that "not done" would be false (0047 item 3).
            _ if is_about_settings(report) && refused.iter().any(is_in_force_and_not_kept) => wording.plain(&words.settings_not_saved),
            (None, _) => wording.plain(&words.other),
            (Some((activity, act)), [only]) if let Some(archive) = name(only) => fill(&wording.plain(&words.one), &[("activity", activity), ("act", act), ("archive", &archive)]),
            (Some((activity, act)), _) => fill(&wording.plain(&words.same_operation), &[("activity", activity), ("act", act)]),
        };
        let message = |thing: &StoreRefusedThing| match thing.refusal.reason {
            OperationRefusalReason::Undeclared
            | OperationRefusalReason::BadArgument { .. }
            | OperationRefusalReason::BadSubject
            | OperationRefusalReason::Setting { because: SettingRefusalReason::Undeclared, .. } => wording.message(&words.mistake),
            OperationRefusalReason::NotNow | OperationRefusalReason::NoComputedValue { .. } | OperationRefusalReason::AnswerLost | OperationRefusalReason::Setting { .. } => legible_text(&thing.refusal.message).into_owned(),
        };
        let line = |thing: &StoreRefusedThing| match name(thing) {
            Some(archive) => fill(&wording.plain(&words.line), &[("archive", &archive), ("message", &message(thing))]),
            None => message(thing),
        };
        let body = match &refused[..] {
            [only] => message(only),
            several => {
                let shown = several.len().min(words.lines as usize);
                let more = (several.len() > shown).then(|| fill(&wording.message(&words.more), &[("count", &count((several.len() - shown) as u64))]));
                several[..shown].iter().map(line).chain(more).collect::<Vec<_>>().join(BETWEEN_LINES)
            }
        };
        Self { heading, body }
    }
}

/// Each may be several lines long, so that there has to be room between one and the next.
const BETWEEN_LINES: &str = "\n\n";

#[cfg(test)]
mod tests {
    use diogenes_store::{DocumentLocation, OperationRefusal};
    use diogenes_ui_model::{OperationId, ParamId, SettingId};

    use super::*;
    use crate::toy_plans::written::GNOME_PLAN as PLAN;

    const WORDING: GnomeWording = GnomeWording { phrases: &[], messages: &[] };

    fn thing(archive: Option<DocumentLocation>, operation: OperationId, reason: OperationRefusalReason) -> StoreRefusedThing {
        StoreRefusedThing { about: archive, refusal: OperationRefusal { operation, reason, message: "Not now.\nTry <b>later</b>.".to_owned() } }
    }

    fn file(name: &str) -> Option<DocumentLocation> {
        Some(DocumentLocation::File(format!("/somewhere/{name}").into()))
    }

    fn told(refused: Vec<StoreRefusedThing>) -> GnomeRefusalWords {
        GnomeRefusalWords::of(&PLAN, WORDING, &StoreRefusalReport { beside: None, refused })
    }

    /// And what it does, as a bare verb.
    fn job() -> (OperationId, String) {
        (PLAN.jobs[0].operation, WORDING.plain(&PLAN.jobs[0].act))
    }

    #[test]
    fn one_thing_is_named_in_the_heading() {
        let (operation, act) = job();
        let GnomeRefusalWords { heading, body } = told(vec![thing(file("{act}\n.zip"), operation, OperationRefusalReason::NotNow)]);
        assert_eq!(heading, format!("Failed to {act} “{{act}}⏎.zip”"));
        assert_eq!(body, "Not now.⏎Try <b>later</b>.");
    }

    #[test]
    fn of_many_things_three_are_named_and_the_rest_counted() {
        let (operation, act) = job();
        let many = |count| (0..count).map(|at| thing(file(&format!("{at}.zip")), operation, OperationRefusalReason::NotNow)).collect();
        let GnomeRefusalWords { heading, body } = told(many(40));
        assert_eq!(heading, format!("Failed to {act}"));
        let lines: Vec<_> = body.split(BETWEEN_LINES).collect();
        assert_eq!((lines.len(), lines[3]), (4, "And 37 more."));
        assert!(lines[2].starts_with("“2.zip”: "), "{body}");

        assert_eq!(told(many(3)).body.split(BETWEEN_LINES).count(), 3, "and nothing about none");
    }

    /// Of one inside another archive there is only a temporary file, which is not to be shown.
    #[test]
    fn what_has_no_name_is_not_given_one() {
        let (operation, act) = job();
        assert_eq!(told(vec![thing(None, operation, OperationRefusalReason::NotNow)]).heading, format!("Failed to {act}"));

        let nothing = OperationId("");
        let other = WORDING.plain(&PLAN.refusals.other);
        assert_eq!(told(vec![thing(file("a.zip"), nothing, OperationRefusalReason::NotNow)]).heading, other);
        let mixed = vec![thing(file("a.zip"), operation, OperationRefusalReason::NotNow), thing(None, nothing, OperationRefusalReason::NotNow)];
        let GnomeRefusalWords { heading, body } = told(mixed);
        assert_eq!((heading, body.split(BETWEEN_LINES).last()), (other, Some("Not now.⏎Try <b>later</b>.")));
    }

    /// 0047 item 3: by the reason, and not by there being no operation.
    #[test]
    fn of_a_setting_that_holds_and_is_not_saved_it_is_not_said_that_nothing_was_done() {
        let about = |because| thing(None, OperationId(""), OperationRefusalReason::Setting { setting: SettingId("folders-first"), because });
        let (kept_not, locked) = (SettingRefusalReason::NotKept, SettingRefusalReason::LockedByAdministrator);
        let [not_saved, other] = [&PLAN.refusals.settings_not_saved, &PLAN.refusals.other].map(|label| WORDING.plain(label));
        assert_eq!(told(vec![about(kept_not)]).heading, not_saved);
        assert_eq!(told(vec![about(locked), about(kept_not)]).heading, not_saved);
        assert_eq!(told(vec![about(locked)]).heading, other);
        assert_eq!(told(vec![about(kept_not), thing(None, OperationId(""), OperationRefusalReason::NotNow)]).heading, other);
        assert_eq!(told(vec![about(kept_not)]).body, "Not now.⏎Try <b>later</b>.");
    }

    #[test]
    fn what_was_written_for_a_programmer_is_not_shown() {
        for reason in [OperationRefusalReason::Undeclared, OperationRefusalReason::BadArgument { param: ParamId("destination") }, OperationRefusalReason::BadSubject] {
            assert_eq!(told(vec![thing(file("a.zip"), job().0, reason)]).body, WORDING.message(&PLAN.refusals.mistake));
        }
    }
}
