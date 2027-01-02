//! What was not done, told to whoever has just asked for it: `GnomeRefusalsPlan`, from
//! `StoreTurn::refusals` (0030 item 4), and of things without a path, of which the store never hears.
//!
//! The store keeps nothing of it, so each alert is ours until it has been read, or its window has
//! closed. It asks nothing, and nothing comes of reading it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeFileDialogPlan, GnomeFileFilter, GnomeGatheringPlan, GnomeGatheringStep, GnomePlan};
use diogenes_plan::PlanArgument;
use diogenes_store::{OperationRefusalReason, SettingRefusalReason, StoreRefusalReport, StoreRefusedThing, StoreTurn, legible_text};
use diogenes_ui_model::{ActionEffect, ActionId, AppDefinition, OperationId};
use gtk::prelude::FileExt;
use gtk::{gio, glib};

use crate::job::count;
use crate::shell::GnomeShell;
use crate::wording::{GnomeWording, fill, name_of};

/// The alerts that nobody has read yet.
///
/// As in the shell, no cell is borrowed while GTK is called.
#[derive(Debug, Default)]
pub(crate) struct GnomeToldRefusals {
    told: Rc<RefCell<Vec<GnomeToldRefusal>>>,
    /// What came together with something that can be opened, and is told of in the turn that brings the window for that.
    waiting: RefCell<Vec<GnomeUnreachable>>,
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
    /// One alert for each gesture, shown and not waited for. `opened`: a window that has come in this turn.
    pub(crate) fn tell(&self, shell: &GnomeShell, turn: &StoreTurn, opened: Option<&adw::ApplicationWindow>) {
        for refused in &turn.refusals {
            let words = GnomeRefusalWords::of(shell.plan, shell.wording, refused);
            // On no other window than that of the gesture, which may have closed by now. A setting is changed in no document, and
            // where it is changed is where it has to be said (0045 section 2, rule 4).
            let over_settings = is_about_settings(refused).then(|| shell.settings.shown()).flatten();
            let window = match &over_settings {
                Some((_, window)) => window.clone(),
                None => refused.beside.and_then(|document| shell.window_of(document)),
            };
            self.present(shell, words, window, over_settings.map(|(settings, _)| settings.upcast()), opened);
        }
        for unreachable in self.waiting.take() {
            self.tell_of_the_unreachable(shell, &unreachable, None, opened);
        }
    }

    /// Tells it in the next turn, over whatever window comes in that.
    pub(crate) fn tell_when_the_rest_is_open(&self, unreachable: GnomeUnreachable) {
        self.waiting.borrow_mut().push(unreachable);
    }

    /// The same of things that have no path, and so cannot be so much as asked of the store. `window` is that of the gesture.
    pub(crate) fn tell_of_the_unreachable(&self, shell: &GnomeShell, unreachable: &GnomeUnreachable, window: Option<adw::ApplicationWindow>, opened: Option<&adw::ApplicationWindow>) {
        // Whoever maintains the app wants the address, which is not for a person: it may have their name on a server in it.
        for file in unreachable.files() {
            glib::g_message!("diogenes", "“{}” has no path on this machine, and only what has one can be used", legible_text(&file.uri()));
        }
        self.present(shell, unreachable.words(shell.plan, shell.wording), window, None, opened);
    }

    /// `over`: what it is on, if that is not the window itself.
    fn present(&self, shell: &GnomeShell, GnomeRefusalWords { heading, body }: GnomeRefusalWords, window: Option<adw::ApplicationWindow>, over: Option<gtk::Widget>, opened: Option<&adw::ApplicationWindow>) {
        // Neither text is markup, which is the default and is relied on: both may quote an archive.
        let dialog = adw::AlertDialog::new(Some(&heading), Some(&body));
        dialog.add_response(CLOSE, &shell.wording.with_mnemonic(&shell.plan.refusals.close));
        dialog.set_default_response(Some(CLOSE));
        dialog.set_close_response(CLOSE);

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
        let parent = over.or_else(|| window.clone().map(Cast::upcast));
        self.told.borrow_mut().push(GnomeToldRefusal { number, dialog: dialog.clone(), window, held });
        match opened {
            // It is small and drawn at once. The window that came with it is not, and would come up over it.
            Some(opened) if parent.is_none() => {
                let told = Rc::downgrade(&self.told);
                once_drawn(opened, move || {
                    let is_still_to_be_read = told.upgrade().is_some_and(|told| told.borrow().iter().any(|told| told.number == number));
                    if is_still_to_be_read {
                        dialog.present(None::<&gtk::Widget>);
                    }
                });
            }
            _ => dialog.present(parent.as_ref()),
        }
    }

    /// `window` is about to go, and what is on it with it.
    pub(crate) fn leave(&self, window: &adw::ApplicationWindow) {
        let gone = take(&self.told, |told| told.window.as_ref() == Some(window));
        drop(gone);
    }

    /// Every window closes, and nobody is to be kept waiting for one of these.
    pub(crate) fn close_all(&self) {
        // Taken first, and not when each has closed: of one by itself libadwaita does not say so if it is forced (`adw_dialog_force_close`,
        // 1.10.0), and what it holds would keep an app that has nothing left to show.
        for told in take(&self.told, |_| true) {
            told.dialog.force_close();
        }
    }
}

/// Calls `then` when `window`, which has just been presented, is on the screen; or after a while, for a compositor asks for no
/// picture of a window that nobody can see.
fn once_drawn(window: &adw::ApplicationWindow, then: impl FnOnce() + 'static) {
    let then = Rc::new(Cell::new(Some(then)));
    let after_a_while = Rc::clone(&then);
    // The first is before the first picture, and the second after it.
    let ticks = Cell::new(0);
    window.add_tick_callback(move |_, _| {
        ticks.set(ticks.get() + 1);
        if ticks.get() < 2 {
            return glib::ControlFlow::Continue;
        }
        if let Some(then) = then.take() {
            then();
        }
        glib::ControlFlow::Break
    });
    glib::timeout_add_local_once(DRAWN_BY_NOW, move || {
        if let Some(then) = after_a_while.take() {
            then();
        }
    });
}

const DRAWN_BY_NOW: Duration = Duration::from_secs(1);

/// libadwaita knows the one response by this.
pub(crate) const CLOSE: &str = "close";

fn take(told: &RefCell<Vec<GnomeToldRefusal>>, is_meant: impl Fn(&GnomeToldRefusal) -> bool) -> Vec<GnomeToldRefusal> {
    told.borrow_mut().extract_if(.., |told| is_meant(told)).collect()
}

fn is_about_settings(report: &StoreRefusalReport) -> bool {
    report.refused.iter().all(|thing| matches!(thing.refusal.reason, OperationRefusalReason::Setting { .. }))
}

fn is_in_force_and_not_kept(thing: &StoreRefusedThing) -> bool {
    matches!(thing.refusal.reason, OperationRefusalReason::Setting { because: SettingRefusalReason::NotKept, .. })
}

/// What was opened or chosen and is in no folder of this computer: a `GFile` without a path.
#[derive(Debug)]
pub(crate) enum GnomeUnreachable {
    /// Files that somebody has opened. Never none.
    Opened { by: Option<OperationId>, files: Vec<gio::File> },
    /// A folder that somebody has chosen for what comes out of the archive.
    Destination { of: Option<OperationId>, archive: Option<String>, folder: gio::File },
}

impl GnomeUnreachable {
    fn files(&self) -> &[gio::File] {
        match self {
            Self::Opened { files, .. } => files,
            Self::Destination { folder, .. } => std::slice::from_ref(folder),
        }
    }

    fn words(&self, plan: &'static GnomePlan, wording: GnomeWording) -> GnomeRefusalWords {
        let words = &plan.refusals;
        let not_done: Vec<_> = match self {
            Self::Opened { by, files } => files.iter().map(|file| GnomeNotDone { operation: *by, name: name_of_a_file(file), message: wording.message(&words.not_in_a_folder) }).collect(),
            Self::Destination { of, archive, folder } => {
                let folder = name_of_a_file(folder).unwrap_or_else(|| legible_text(&folder.uri()).into_owned());
                vec![GnomeNotDone { operation: *of, name: archive.clone(), message: fill(&wording.message(&words.no_such_destination), &[(PlanArgument::Folder, &folder)]) }]
            }
        };
        GnomeRefusalWords::of_what_was_not_done(plan, wording, &not_done, None)
    }
}

/// What that action does, if it is one that does something.
pub(crate) fn performed_by(definition: &AppDefinition, action: ActionId) -> Option<OperationId> {
    match definition.actions.iter().find(|declared| declared.id == action)?.effect {
        ActionEffect::Performs { operation, .. } => Some(operation),
        _ => None,
    }
}

/// What somebody does who opens something from outside: the same as with the command whose dialog offers documents.
pub(crate) fn operation_that_opens(plan: &GnomePlan, definition: &AppDefinition) -> Option<OperationId> {
    let offers_documents = |step: &GnomeGatheringStep| matches!(step, GnomeGatheringStep::FileDialog(GnomeFileDialogPlan { offers: GnomeFileFilter::Documents { .. }, .. }));
    let opens = |gathering: &&GnomeGatheringPlan| gathering.steps.iter().any(offers_documents);
    plan.gathering.iter().find(opens).and_then(|gathering| performed_by(definition, gathering.action))
}

/// `None`: its address ends in nothing that could be one.
fn name_of_a_file(file: &gio::File) -> Option<String> {
    let name = file.basename()?;
    let name = name.to_string_lossy();
    Some(legible_text(&name).into_owned()).filter(|name| !name.is_empty() && name != "/")
}

/// One thing that was not done, as an alert says it.
#[derive(Debug)]
pub(crate) struct GnomeNotDone {
    pub(crate) operation: Option<OperationId>,
    /// What it was to be done to, if that has a name to show.
    pub(crate) name: Option<String>,
    pub(crate) message: String,
}

/// What an alert says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GnomeRefusalWords {
    pub(crate) heading: String,
    pub(crate) body: String,
}

impl GnomeRefusalWords {
    fn of(plan: &'static GnomePlan, wording: GnomeWording, report: &StoreRefusalReport) -> Self {
        let words = &plan.refusals;
        let message = |thing: &StoreRefusedThing| match thing.refusal.reason {
            OperationRefusalReason::Undeclared
            | OperationRefusalReason::BadArgument { .. }
            | OperationRefusalReason::BadSubject
            | OperationRefusalReason::Setting { because: SettingRefusalReason::Undeclared, .. } => wording.message(&words.mistake),
            OperationRefusalReason::NotNow | OperationRefusalReason::NoComputedValue { .. } | OperationRefusalReason::AnswerLost | OperationRefusalReason::Setting { .. } => legible_text(&thing.refusal.message).into_owned(),
        };
        let not_done: Vec<_> = (report.refused.iter())
            .map(|thing| GnomeNotDone { operation: Some(thing.refusal.operation), name: thing.about.as_ref().and_then(name_of), message: message(thing) })
            .collect();
        // What is said of it is that it holds, so that "not done" would be false (0047 item 3).
        let heading = (is_about_settings(report) && report.refused.iter().any(is_in_force_and_not_kept)).then(|| wording.plain(&words.settings_not_saved));
        Self::of_what_was_not_done(plan, wording, &not_done, heading)
    }

    /// `heading`: instead of what the plan has for these. Of jobs that have failed, too (0058 section 3).
    pub(crate) fn of_what_was_not_done(plan: &'static GnomePlan, wording: GnomeWording, not_done: &[GnomeNotDone], heading: Option<String>) -> Self {
        let words = &plan.refusals;
        let operation = not_done.first().and_then(|first| first.operation).filter(|operation| not_done.iter().all(|thing| thing.operation == Some(*operation)));
        let job = operation.and_then(|operation| plan.jobs.iter().find(|planned| planned.operation == operation));
        let called = job.map(|job| (wording.plain(&job.activity), wording.plain(&job.act)));
        let heading = heading.unwrap_or_else(|| match (&called, not_done) {
            (None, _) => wording.plain(&words.other),
            (Some((activity, act)), [GnomeNotDone { name: Some(archive), .. }]) => fill(&wording.plain(&words.one), &[(PlanArgument::Activity, activity), (PlanArgument::Act, act), (PlanArgument::WorkedOn, archive)]),
            (Some((activity, act)), _) => fill(&wording.plain(&words.same_operation), &[(PlanArgument::Activity, activity), (PlanArgument::Act, act)]),
        });
        let line = |thing: &GnomeNotDone| match &thing.name {
            Some(name) => fill(&wording.plain(&words.line), &[(PlanArgument::Name, name), (PlanArgument::Message, &thing.message)]),
            None => thing.message.clone(),
        };
        let body = match not_done {
            [only] => only.message.clone(),
            several => {
                let shown = several.len().min(words.lines as usize);
                let more = (several.len() > shown).then(|| fill(&wording.message(&words.more), &[(PlanArgument::Count, &count((several.len() - shown) as u64))]));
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

    /// What somebody opens from a server or chooses in a dialog need not be in any folder here. `GFile` needs no display for that.
    #[test]
    fn what_has_no_path_is_named_and_the_rest_is_not_spoken_of() {
        let (operation, act) = job();
        let words = |files: &[&str]| GnomeUnreachable::Opened { by: Some(operation), files: files.iter().map(|uri| gio::File::for_uri(uri)).collect() }.words(&PLAN, WORDING);
        let says = WORDING.message(&PLAN.refusals.not_in_a_folder);
        assert_eq!(words(&["http://example.org/a%20%3Cb%3E.zip"]), GnomeRefusalWords { heading: format!("Failed to {act} “a <b>.zip”"), body: says.clone() });
        assert_eq!(words(&["http://example.org/a.zip", "http://example.org/b.zip"]), GnomeRefusalWords { heading: format!("Failed to {act}"), body: format!("“a.zip”: {says}\n\n“b.zip”: {says}") });

        // Of a folder it is the archive that nothing came out of, and the folder is in the sentence.
        let destination = GnomeUnreachable::Destination { of: Some(operation), archive: Some("a.zip".to_owned()), folder: gio::File::for_uri("http://example.org/some/where") };
        let says = fill(&WORDING.message(&PLAN.refusals.no_such_destination), &[(PlanArgument::Folder, "where")]);
        assert_eq!(destination.words(&PLAN, WORDING), GnomeRefusalWords { heading: format!("Failed to {act} “a.zip”"), body: says });
    }

    #[test]
    fn what_was_written_for_a_programmer_is_not_shown() {
        for reason in [OperationRefusalReason::Undeclared, OperationRefusalReason::BadArgument { param: ParamId("destination") }, OperationRefusalReason::BadSubject] {
            assert_eq!(told(vec![thing(file("a.zip"), job().0, reason)]).body, WORDING.message(&PLAN.refusals.mistake));
        }
    }

    /// 0065 section 4.
    #[test]
    fn whatever_the_words_of_a_refusal_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;
        use crate::wording::in_slots::{assert_filled, label_of, message_of};

        let mut plan = PLAN.clone();
        let words = &mut plan.refusals;
        (words.one, words.same_operation) = (label_of(&Slot::GNOME_HEADING_OF_A_REFUSAL), label_of(&Slot::GNOME_HEADING_OF_SEVERAL_REFUSALS));
        (words.line, words.more, words.no_such_destination) = (label_of(&Slot::LINE_OF_A_REFUSAL), message_of(&Slot::REFUSALS_NOT_NAMED), message_of(&Slot::GNOME_NO_SUCH_DESTINATION));
        let plan: &'static GnomePlan = Box::leak(Box::new(plan));
        let refused = |count| StoreRefusalReport { beside: None, refused: (0..count).map(|_| thing(file("a.zip"), job().0, OperationRefusalReason::NotNow)).collect() };
        assert_filled(&Slot::GNOME_HEADING_OF_A_REFUSAL, &GnomeRefusalWords::of(plan, WORDING, &refused(1)).heading);
        let GnomeRefusalWords { heading, body } = GnomeRefusalWords::of(plan, WORDING, &refused(9));
        assert_filled(&Slot::GNOME_HEADING_OF_SEVERAL_REFUSALS, &heading);
        assert_filled(&Slot::LINE_OF_A_REFUSAL, body.split(BETWEEN_LINES).next().unwrap());
        assert_filled(&Slot::REFUSALS_NOT_NAMED, body.split(BETWEEN_LINES).last().unwrap());
        let destination = GnomeUnreachable::Destination { of: Some(job().0), archive: None, folder: gio::File::for_path("/nowhere") };
        assert_filled(&Slot::GNOME_NO_SUCH_DESTINATION, &destination.words(plan, WORDING).body);
    }
}
