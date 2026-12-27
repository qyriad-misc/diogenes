//! What is in force, what is remembered, and who is told (0045 sections 1, 2, 5 and 6), through
//! `update` and a storage that does nothing until the test says so.

mod common;

use std::path::PathBuf;

use common::{Bench, extract_job, open, rename, started};
use diogenes_job_model::{JobEnd, JobOutcome};
use diogenes_store::job::JobPromptRoute;
use diogenes_store::testing::{
    ACTION_FILE_AWAY, ACTION_FOLDERS_FIRST, OPERATION_FILE_AWAY, PARAM_COPIES, PARAM_FOLDER, RecordedApplicationCall, RecordingApplication, RecordingSettingStorage, RecordingSink,
    SETTING_COPIES, SETTING_FOLDER, SETTING_FOLDERS_FIRST, SETTING_NOTE, SETTING_OPENS_AS, SYNTHETIC_APP, answer_callers, platform_requests, refusals, remote, settings_changed, settings_writes,
};
use diogenes_store::{
    ActionContext, AppState, DerivationRequest, Effect, Intent, Message, NoSettingStorage, ObservedSetting, OpenDisposition, OpenDispositionPolicy, OpenDispositionSetting,
    OperationCompletion, OperationRefusal, OperationRefusalReason, OperationSubject, ParamValue, PendingOutcome, PromptAnswer, RefusalHearer, RequestAttendance, RequestOrigin, SettingChange, SettingChangeable, SettingChanger, SettingDefaults, SettingDefaultsProblem,
    SettingKeeping, SettingNotKept, SettingRefusalReason, SettingStorage, SettingTarget, SettingValue, SettingsForm, Store, StoreDiagnostic, StoreHandle, StoreInbox, StoreInput, StorePlatformRequest, StoreState,
    StoreTuning, StoredSetting,
};
use diogenes_ui_model::{ChoiceId, ParamConstant, Setting, SettingId};

const FOLDERS: SettingId = SETTING_FOLDERS_FIRST.id();
const COPIES: SettingId = SETTING_COPIES.id();

/// A bench whose state goes with a storage.
#[derive(Debug)]
struct Kept {
    bench: Bench,
    storage: RecordingSettingStorage,
}

impl Kept {
    fn new() -> Self {
        Self::holding([])
    }

    fn holding(held: impl IntoIterator<Item = (SettingId, ObservedSetting)>) -> Self {
        let mut storage = RecordingSettingStorage::holding(held);
        let state = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE).with_settings(storage.start(&SYNTHETIC_APP, inbox()));
        let application = RecordingApplication { folders_first: Some(SETTING_FOLDERS_FIRST), ..Default::default() };
        Self { bench: Bench::with_store(state, application), storage }
    }

    /// Hands the storage what a running store would.
    fn feed(&mut self, input: StoreInput) -> Vec<Effect> {
        let effects = self.bench.feed(input);
        for write in settings_writes(&mut self.bench.state.store) {
            self.storage.keep(write);
        }
        answer_callers(&mut self.bench.state.store);
        effects
    }

    fn page(&mut self, changes: Vec<SettingChange>) -> Vec<Effect> {
        self.feed(StoreInput::Intent(Intent::SettingsChangeRequested { changes, by: SettingChanger::SettingsPage }))
    }

    fn script(&mut self, changes: Vec<SettingChange>) -> PendingOutcome {
        let (input, pending) = remote(Intent::SettingsChangeRequested { changes, by: SettingChanger::Script });
        self.feed(input);
        pending
    }

    fn hears(&mut self, message: Message) {
        self.feed(StoreInput::Message(message));
    }

    /// The storage does the oldest write.
    fn is_kept(&mut self) {
        let message = self.storage.keeps();
        self.hears(message);
    }

    fn fails(&mut self) {
        let message = self.storage.fails("the disk is full");
        self.hears(message);
    }

    fn changed_outside(&mut self, setting: SettingId, to: ObservedSetting) {
        let message = self.storage.is_changed_outside(setting, to);
        self.hears(message);
    }

    fn folders_first(&self) -> bool {
        self.bench.view().setting(SETTING_FOLDERS_FIRST)
    }

    fn copies(&self) -> i64 {
        self.bench.view().setting(SETTING_COPIES)
    }

    fn keeping(&self, setting: SettingId) -> SettingKeeping {
        self.bench.view().setting_state(setting).unwrap().keeping().clone()
    }

    fn told(&self) -> Vec<String> {
        refusals(&self.bench.state.store).iter().flat_map(|report| &report.refused).map(|thing| thing.refusal.message.clone()).collect()
    }

    fn count(&self, is_it: impl Fn(&StoreDiagnostic) -> bool) -> usize {
        self.bench.diagnostics().iter().filter(|said| is_it(said)).count()
    }
}

fn inbox() -> StoreInbox {
    StoreInbox::new(std::sync::Arc::new(diogenes_store::testing::CountingWaker::default()))
}

fn to(setting: SettingId, value: SettingValue) -> SettingChange {
    SettingChange { setting, to: SettingTarget::Value(value) }
}

fn folders(first: bool) -> SettingChange {
    to(FOLDERS, SettingValue::Flag(first))
}

fn copies(number: i64) -> SettingChange {
    to(COPIES, SettingValue::Number(number))
}

fn to_default(setting: SettingId) -> SettingChange {
    SettingChange { setting, to: SettingTarget::Default }
}

fn holds(value: SettingValue) -> ObservedSetting {
    ObservedSetting { stored: StoredSetting::Value(value), ..ObservedSetting::NEVER_SET }
}

fn flag(flag: bool) -> ObservedSetting {
    holds(SettingValue::Flag(flag))
}

fn locked(beneath: SettingValue) -> ObservedSetting {
    ObservedSetting { beneath: StoredSetting::Value(beneath), changeable: SettingChangeable::LockedByAdministrator, ..ObservedSetting::NEVER_SET }
}

fn refused(because: SettingRefusalReason, setting: SettingId, outcome: &PendingOutcome) -> OperationRefusal {
    let refusal = outcome.outcome().expect("it is answered").expect_err("it is refused");
    assert_eq!((refusal.operation.0, refusal.reason), ("", OperationRefusalReason::Setting { setting, because }));
    refusal
}

// ---- Rule 1: a change is asked for ----

#[test]
fn a_change_is_in_force_at_once_and_remembered_after_that() {
    let mut kept = Kept::new();
    assert!(!kept.folders_first());
    kept.page(vec![folders(true)]);
    assert!(kept.folders_first(), "before the storage has said anything");
    let [write] = &kept.storage.underway()[..] else { panic!() };
    assert_eq!(write.changes, [folders(true)]);
    assert_eq!(kept.keeping(FOLDERS), SettingKeeping::Underway { write: write.write, to: folders(true).to });
    assert_eq!(settings_changed(&kept.bench.state.store), [FOLDERS]);

    kept.is_kept();
    assert_eq!((kept.folders_first(), kept.keeping(FOLDERS)), (true, SettingKeeping::Kept));
    assert_eq!(kept.told(), [""; 0]);
}

/// One Apply is one intent, one write, and all or nothing. The refusal names the first that cannot be.
#[test]
fn one_that_cannot_be_refuses_all() {
    let mut kept = Kept::holding([(COPIES, locked(SettingValue::Number(3)))]);
    let missing = SettingId("missing");
    for (bad, because) in [
        (copies(5), SettingRefusalReason::LockedByAdministrator),
        (to_default(COPIES), SettingRefusalReason::LockedByAdministrator),
        (copies(10), SettingRefusalReason::DoesNotFit),
        (to(COPIES, SettingValue::Flag(true)), SettingRefusalReason::DoesNotFit),
        (to(SETTING_OPENS_AS.id(), SettingValue::Choice(ChoiceId("gone"))), SettingRefusalReason::DoesNotFit),
        (to(SETTING_FOLDER.id(), SettingValue::Directory(Some("Downloads".into()))), SettingRefusalReason::DoesNotFit),
        (to(SETTING_NOTE.id(), SettingValue::Text("a\0b".to_owned())), SettingRefusalReason::DoesNotFit),
        (to_default(missing), SettingRefusalReason::Undeclared),
    ] {
        let setting = bad.setting;
        let answer = kept.script(vec![folders(true), bad]);
        refused(because, setting, &answer);
    }
    assert_eq!((kept.folders_first(), kept.copies()), (false, 3), "nothing was done, and nothing was clamped");
    assert_eq!((kept.storage.underway(), settings_changed(&kept.bench.state.store)), (vec![], vec![]));
}

/// 0015 D3.3: an error that names the setting and what it takes.
#[test]
fn what_does_not_fit_is_told_what_does() {
    let mut kept = Kept::new();
    let answer = kept.script(vec![copies(99)]);
    let said = refused(SettingRefusalReason::DoesNotFit, COPIES, &answer).message;
    assert_eq!(said, "“copies” cannot be 99: it takes a whole number from 1 to 9.");
}

#[test]
fn two_flips_in_one_inbox_give_what_one_began_with() {
    let mut kept = Kept::new();
    let flip = || StoreInput::Intent(Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() });
    kept.feed(flip());
    assert!(kept.folders_first());
    kept.feed(flip());
    assert!(!kept.folders_first());
    assert_eq!(kept.storage.underway().len(), 2);

    // The first answer is about what has been overtaken.
    kept.is_kept();
    assert!(!kept.folders_first(), "what was read back for the first is not what was asked for last");
    assert!(matches!(kept.keeping(FOLDERS), SettingKeeping::Underway { .. }));
    kept.is_kept();
    assert_eq!((kept.folders_first(), kept.keeping(FOLDERS)), (false, SettingKeeping::Kept));
    assert_eq!(kept.storage.held(FOLDERS), flag(false));
}

#[test]
fn the_same_value_again_is_done_without_a_write() {
    let mut kept = Kept::holding([(FOLDERS, flag(true))]);
    let answer = kept.script(vec![folders(true), to_default(COPIES)]);
    assert_eq!(answer.outcome(), Some(Ok(OperationCompletion::Done)), "at once: it is so already");
    assert_eq!((kept.storage.underway(), settings_changed(&kept.bench.state.store)), (vec![], vec![]));

    // What is in force is the same, and nobody has stored it: the person chooses it now.
    kept.page(vec![copies(1)]);
    assert_eq!(kept.storage.underway().len(), 1);
    // And while that is underway, the storage does not have it yet.
    let answer = kept.script(vec![copies(1)]);
    assert_eq!((answer.outcome(), kept.storage.underway().len()), (None, 2));
    kept.is_kept();
    assert_eq!(answer.outcome(), None, "that was the page's");
    kept.is_kept();
    assert_eq!(answer.outcome(), Some(Ok(OperationCompletion::Done)));
}

#[test]
fn of_two_for_one_setting_in_one_intent_the_later_holds() {
    let mut kept = Kept::new();
    kept.page(vec![copies(3), folders(true), copies(4)]);
    let [write] = &kept.storage.underway()[..] else { panic!() };
    assert_eq!(write.changes, [folders(true), copies(4)], "each setting once, in the order declared");
    assert_eq!(kept.copies(), 4);
    kept.page(vec![]);
    assert_eq!(kept.storage.underway().len(), 1, "nothing was asked for");
}

/// Not the declared default, if an administrator has set another without locking it.
#[test]
fn the_default_is_what_lies_beneath() {
    let beneath = ObservedSetting { beneath: StoredSetting::Value(SettingValue::Number(7)), ..holds(SettingValue::Number(2)) };
    let mut kept = Kept::holding([(COPIES, beneath.clone())]);
    kept.page(vec![to_default(COPIES)]);
    assert_eq!(kept.copies(), 7);
    kept.is_kept();
    assert_eq!((kept.copies(), kept.storage.held(COPIES).stored), (7, StoredSetting::Nothing));
}

#[test]
fn nothing_is_changed_while_the_app_quits() {
    let mut kept = Kept::new();
    kept.feed(StoreInput::Intent(Intent::QuitRequested { attendance: RequestAttendance::Attended }));
    let answer = kept.script(vec![folders(true)]);
    assert_eq!(answer.outcome().unwrap().unwrap_err().reason, OperationRefusalReason::NotNow);
    assert!(!kept.folders_first() && kept.storage.underway().is_empty());
}

// ---- Rule 2 and 4: what the storage answers ----

#[test]
fn what_could_not_be_kept_holds_until_the_end_and_is_said() {
    let mut kept = Kept::new();
    kept.page(vec![folders(true)]);
    kept.fails();
    assert!(kept.folders_first(), "the switch does not flip back under anybody's finger");
    assert_eq!(kept.keeping(FOLDERS), SettingKeeping::NotKept { to: folders(true).to, because: "the disk is full".to_owned() });
    assert_eq!(kept.told(), ["“folders-first” is on until you close this app. It could not be saved: the disk is full."]);
    assert_eq!(kept.count(|said| matches!(said, StoreDiagnostic::OperationRefused(refusal) if refusal.message.contains("the disk is full"))), 1, "and in the log");
}

#[test]
fn what_could_not_be_kept_goes_along_with_the_next_write() {
    let mut kept = Kept::new();
    kept.page(vec![folders(true)]);
    kept.fails();
    kept.page(vec![copies(4)]);
    let [write] = &kept.storage.underway()[..] else { panic!() };
    assert_eq!(write.changes, [folders(true), copies(4)]);

    // Of one that only goes along they have been told.
    kept.fails();
    let told = kept.told();
    assert_eq!((told.len(), told[1].as_str()), (2, "“copies” is 4 until you close this app. It could not be saved: the disk is full."));
    assert_eq!(kept.count(|said| matches!(said, StoreDiagnostic::SettingNotKept { setting: FOLDERS, .. })), 1);

    // A script is not told of what was not its own.
    let answer = kept.script(vec![to(SETTING_NOTE.id(), SettingValue::Text("b".to_owned()))]);
    assert_eq!(kept.storage.underway()[0].changes.len(), 3);
    kept.is_kept();
    assert_eq!(answer.outcome(), Some(Ok(OperationCompletion::Done)));
    for setting in [FOLDERS, COPIES, SETTING_NOTE.id()] {
        assert_eq!(kept.keeping(setting), SettingKeeping::Kept);
    }
    // Trying the very same once more is a write too.
    kept.page(vec![copies(5)]);
    kept.fails();
    kept.page(vec![copies(5)]);
    assert_eq!(kept.storage.underway().len(), 1);
}

#[test]
fn several_that_could_not_be_kept_are_one_report() {
    let mut kept = Kept::new();
    kept.page(vec![folders(true), copies(4)]);
    kept.fails();
    let [report] = refusals(&kept.bench.state.store) else { panic!("once for a write") };
    assert_eq!((report.refused.len(), report.beside), (2, None));
}

/// An action in a window is answered over that window, as anything done there is.
#[test]
fn an_action_that_could_not_be_kept_is_told_where_it_was_invoked() {
    let mut kept = Kept::new();
    let document = kept.bench.open("/a.zip");
    kept.feed(StoreInput::Intent(Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::of_document(document) }));
    kept.fails();
    assert_eq!(refusals(&kept.bench.state.store).iter().map(|report| report.beside).collect::<Vec<_>>(), [Some(document)]);
}

#[test]
fn a_script_is_answered_when_the_storage_has_answered() {
    let mut kept = Kept::new();
    let answer = kept.script(vec![folders(true)]);
    assert!(kept.folders_first(), "in force all the same");
    assert_eq!(answer.outcome(), None);
    kept.is_kept();
    assert_eq!(answer.outcome(), Some(Ok(OperationCompletion::Done)));

    let answer = kept.script(vec![folders(false)]);
    kept.fails();
    let said = refused(SettingRefusalReason::NotKept, FOLDERS, &answer).message;
    assert_eq!(said, "“folders-first” is off until you close this app. It could not be saved: the disk is full.");
    assert_eq!(kept.told(), [""; 0], "whoever waits hears it, and nobody else");

    // One that does not wait is told nothing, and the log is.
    kept.feed(StoreInput::Intent(Intent::SettingsChangeRequested { changes: vec![copies(9)], by: SettingChanger::Script }));
    kept.fails();
    assert_eq!((kept.told().len(), kept.copies()), (0, 9));
}

/// A script's own value could not be saved, though somebody has set another since, which was.
#[test]
fn a_script_hears_of_its_own_write_and_not_of_the_next() {
    let mut kept = Kept::new();
    let answer = kept.script(vec![copies(3)]);
    kept.page(vec![copies(4)]);
    kept.fails();
    assert_eq!(answer.outcome().unwrap().unwrap_err().message, "“copies” could not be saved: the disk is full. It has been changed again since.");
    kept.is_kept();
    assert_eq!((kept.copies(), kept.keeping(COPIES)), (4, SettingKeeping::Kept));
    // A person's that has been overtaken is not worth telling them of.
    kept.page(vec![copies(5)]);
    kept.page(vec![copies(6)]);
    kept.fails();
    assert_eq!((kept.told().len(), kept.keeping(COPIES) == SettingKeeping::Kept), (0, false));
    assert_eq!(kept.count(|said| matches!(said, StoreDiagnostic::SettingNotKept { setting: COPIES, to: None, .. })), 1);
}

/// Two were changed at once, and one of them again since: they are told of the other.
#[test]
fn of_a_write_that_is_overtaken_in_part_the_rest_is_told() {
    let mut kept = Kept::new();
    kept.page(vec![folders(true), copies(3)]);
    kept.page(vec![copies(4)]);
    kept.fails();
    assert_eq!(kept.told(), ["“folders-first” is on until you close this app. It could not be saved: the disk is full."]);
    kept.is_kept();
    assert_eq!((kept.copies(), kept.told().len()), (4, 1));
}

#[test]
fn somebody_else_was_quicker() {
    let mut kept = Kept::new();
    kept.page(vec![copies(3)]);
    let write = kept.storage.underway()[0].write;
    kept.hears(Message::SettingsKept { write, outcomes: vec![(COPIES, Ok(holds(SettingValue::Number(8))))] });
    assert_eq!((kept.copies(), kept.keeping(COPIES)), (8, SettingKeeping::Kept), "what was read back is in force");
}

#[test]
fn a_lock_that_arrives_meanwhile_wins() {
    for person in [true, false] {
        let mut kept = Kept::holding([(FOLDERS, flag(false))]);
        let answer = if person {
            kept.page(vec![folders(true)]);
            None
        } else {
            Some(kept.script(vec![folders(true)]))
        };
        // The storage finds it when it writes.
        kept.storage.is_changed_outside(FOLDERS, locked(SettingValue::Flag(false)));
        kept.is_kept();
        assert_eq!((kept.folders_first(), kept.keeping(FOLDERS)), (false, SettingKeeping::Kept));
        assert!(!kept.bench.view().setting_state(FOLDERS).unwrap().can_be_changed());
        let said = match answer {
            Some(answer) => refused(SettingRefusalReason::LockedByAdministrator, FOLDERS, &answer).message,
            None => kept.told().remove(0),
        };
        assert_eq!(said, "“folders-first” is set by the administrator of this computer, and cannot be changed here.");
    }
}

/// The notice of the lock comes first, and the write then fails without knowing why. It would else stay
/// in force over an administrator.
#[test]
fn a_lock_that_is_heard_of_before_the_write_fails_wins_too() {
    let mut kept = Kept::new();
    kept.page(vec![folders(true)]);
    kept.changed_outside(FOLDERS, locked(SettingValue::Flag(false)));
    assert!(kept.folders_first(), "it is still underway");
    kept.fails();
    assert_eq!((kept.folders_first(), kept.keeping(FOLDERS)), (false, SettingKeeping::Kept));
    assert_eq!(kept.told().len(), 1);
}

/// 0047, on 0045 no. 2. A storage that has gone is a broken installation and no decision of an administrator's: the
/// value holds until the end, as after any failure, and what a person or a script hears is why.
#[test]
fn a_storage_that_goes_away_before_the_write_fails_is_not_blamed_on_the_administrator() {
    let gone = SettingChangeable::NoStorage { because: "the settings service has stopped".to_owned() };
    let gone = ObservedSetting { changeable: gone, ..ObservedSetting::NEVER_SET };
    let mut kept = Kept::new();
    kept.page(vec![folders(true)]);
    kept.changed_outside(FOLDERS, gone.clone());
    kept.fails();
    assert!(kept.folders_first(), "it is what they asked for");
    assert_eq!(kept.keeping(FOLDERS), SettingKeeping::NotKept { to: folders(true).to, because: "the disk is full".to_owned() });
    assert_eq!(kept.told(), ["“folders-first” is on until you close this app. It could not be saved: the disk is full."]);

    let mut kept = Kept::new();
    let answer = kept.script(vec![folders(true)]);
    kept.changed_outside(FOLDERS, gone);
    kept.fails();
    refused(SettingRefusalReason::NotKept, FOLDERS, &answer);
}

// ---- Rule 3: somebody else ----

#[test]
fn a_notice_before_a_write_wins_and_the_write_wins_after_it() {
    let mut kept = Kept::new();
    kept.changed_outside(FOLDERS, flag(true));
    assert!(kept.folders_first());
    assert_eq!(settings_changed(&kept.bench.state.store), [FOLDERS]);
    kept.page(vec![folders(false)]);
    kept.is_kept();
    assert!(!kept.folders_first());
}

/// It was read before the write, so the person's change is the later one.
#[test]
fn a_notice_during_a_write_changes_nothing_that_is_in_force() {
    let mut kept = Kept::new();
    kept.page(vec![copies(3)]);
    kept.changed_outside(COPIES, holds(SettingValue::Number(8)));
    assert_eq!(kept.copies(), 3);
    kept.is_kept();
    assert_eq!((kept.copies(), kept.keeping(COPIES)), (3, SettingKeeping::Kept));
}

#[test]
fn a_notice_after_a_write_wins_and_our_own_echo_is_none() {
    let mut kept = Kept::new();
    kept.page(vec![copies(3)]);
    kept.is_kept();
    let echo = kept.storage.reads([COPIES]);
    kept.hears(echo);
    assert_eq!(kept.copies(), 3);
    kept.changed_outside(COPIES, holds(SettingValue::Number(8)));
    assert_eq!(kept.copies(), 8);
    // Somebody takes it away again.
    kept.changed_outside(COPIES, ObservedSetting::NEVER_SET);
    assert_eq!(kept.copies(), 1);
}

#[test]
fn an_unrelated_notice_does_not_undo_what_could_not_be_kept_and_news_does() {
    let mut kept = Kept::holding([(COPIES, holds(SettingValue::Number(2)))]);
    kept.page(vec![copies(3)]);
    kept.fails();
    // Everything is read whenever anything has changed.
    let everything = kept.storage.reads([FOLDERS, COPIES]);
    kept.hears(everything);
    assert_eq!(kept.copies(), 3);
    assert!(matches!(kept.keeping(COPIES), SettingKeeping::NotKept { .. }));

    kept.changed_outside(COPIES, holds(SettingValue::Number(8)));
    assert_eq!((kept.copies(), kept.keeping(COPIES)), (8, SettingKeeping::Kept));
}

/// The storage kept the first of two and lost the second: what it holds is the first, and reading that
/// again is no news.
#[test]
fn what_an_overtaken_write_left_behind_is_no_news() {
    let mut kept = Kept::new();
    kept.page(vec![copies(3)]);
    kept.page(vec![copies(4)]);
    kept.is_kept();
    kept.fails();
    let everything = kept.storage.reads([COPIES]);
    kept.hears(everything);
    assert_eq!(kept.copies(), 4, "it is in force until the process ends");
}

#[test]
fn a_notice_of_a_lock_greys_what_flips_it() {
    let mut kept = Kept::new();
    assert!(kept.bench.view().is_available(ACTION_FOLDERS_FIRST, None));
    kept.changed_outside(FOLDERS, locked(SettingValue::Flag(true)));
    assert!(kept.folders_first());
    assert!(!kept.bench.view().is_available(ACTION_FOLDERS_FIRST, None));
    kept.feed(StoreInput::Intent(Intent::ActionInvoked { action: ACTION_FOLDERS_FIRST, context: ActionContext::default() }));
    assert!(kept.folders_first() && kept.storage.underway().is_empty());

    // What the person had chosen is still stored, and does not count.
    let over_their_own = ObservedSetting { stored: StoredSetting::Value(SettingValue::Flag(false)), ..locked(SettingValue::Flag(true)) };
    kept.changed_outside(FOLDERS, over_their_own.clone());
    assert!(kept.folders_first());
    // And counts again once the lock has gone.
    kept.changed_outside(FOLDERS, ObservedSetting { changeable: SettingChangeable::Yes, ..over_their_own });
    assert!(!kept.folders_first());

    // The lock alone is a change, with the same value.
    kept.changed_outside(COPIES, locked(SettingValue::Number(1)));
    assert_eq!(settings_changed(&kept.bench.state.store), [FOLDERS, COPIES]);
}

// ---- Rule 5: what does not fit ----

#[test]
fn what_does_not_fit_falls_back_and_is_logged_once() {
    let misfit = |stored: &str| ObservedSetting { stored: StoredSetting::DoesNotFit { stored: stored.to_owned() }, ..ObservedSetting::NEVER_SET };
    let beneath = ObservedSetting { beneath: StoredSetting::Value(SettingValue::Number(7)), ..misfit("99") };
    let mut kept = Kept::holding([(COPIES, beneath.clone())]);
    let logged = |kept: &Kept| kept.count(|said| matches!(said, StoreDiagnostic::StoredSettingDoesNotFit { .. }));
    assert_eq!((kept.copies(), logged(&kept)), (7, 1), "what lies beneath it, and not the nearest that would do");
    let line = kept.bench.diagnostics()[0].to_string();
    assert!(["`copies`", "“99”", "from 1 to 9"].iter().all(|part| line.contains(part)), "{line}");

    let again = kept.storage.reads([COPIES]);
    kept.hears(again);
    assert_eq!(logged(&kept), 1);
    kept.changed_outside(COPIES, misfit("0"));
    assert_eq!((kept.copies(), logged(&kept)), (1, 2), "another text, and nothing beneath it");
    assert!(kept.storage.underway().is_empty(), "it is not written over");
    // Until somebody changes that setting: also to what is in force already, and to the default.
    kept.page(vec![to_default(COPIES)]);
    kept.is_kept();
    assert_eq!(kept.storage.held(COPIES), ObservedSetting::NEVER_SET);

    // An administrator can be wrong as well.
    kept.changed_outside(COPIES, ObservedSetting { beneath: StoredSetting::DoesNotFit { stored: "many".to_owned() }, ..locked(SettingValue::Number(1)) });
    assert_eq!((kept.copies(), logged(&kept)), (1, 3));
}

/// A storage has everything judged. One that has not gets nothing into force that its setting cannot be.
#[test]
fn a_value_that_nobody_judged_is_judged_here() {
    let mut kept = Kept::holding([(COPIES, holds(SettingValue::Number(99))), (FOLDERS, holds(SettingValue::Text("yes".to_owned())))]);
    assert_eq!((kept.copies(), kept.folders_first()), (1, false));
    kept.changed_outside(COPIES, holds(SettingValue::Flag(true)));
    assert_eq!(kept.copies(), 1);
}

// ---- A storage that breaks its promises ----

#[test]
fn a_setting_that_does_not_exist_is_nobodys() {
    let mut kept = Kept::new();
    kept.changed_outside(SettingId("missing"), flag(true));
    kept.page(vec![folders(true)]);
    let write = kept.storage.underway()[0].write;
    kept.hears(Message::SettingsKept { write, outcomes: vec![(SettingId("missing"), Ok(flag(true))), (FOLDERS, Ok(flag(true)))] });
    assert_eq!(kept.keeping(FOLDERS), SettingKeeping::Kept);
    assert_eq!(kept.count(|said| matches!(said, StoreDiagnostic::UnknownSetting { setting: SettingId("missing"), .. })), 2);
}

#[test]
fn an_answer_that_is_given_twice_counts_once() {
    let mut kept = Kept::new();
    kept.page(vec![copies(3)]);
    let write = kept.storage.underway()[0].write;
    kept.is_kept();
    kept.page(vec![copies(4)]);
    kept.hears(Message::SettingsKept { write, outcomes: vec![(COPIES, Ok(holds(SettingValue::Number(3))))] });
    kept.hears(Message::SettingsKept { write, outcomes: vec![(COPIES, Err(SettingNotKept::Failed { because: "it is late".to_owned() }))] });
    assert_eq!(kept.copies(), 4);
    kept.is_kept();
    assert_eq!((kept.copies(), kept.keeping(COPIES), kept.told().len()), (4, SettingKeeping::Kept, 0));
    assert_eq!(kept.count(|said| matches!(said, StoreDiagnostic::SettingsAnswerNotExpected { .. })), 2);
}

/// What was read back for the older write is older too. Were it believed, setting the older value once
/// more would do nothing.
#[test]
fn answers_that_come_out_of_order_do_not_bring_the_older_value_back() {
    let mut kept = Kept::new();
    let first = kept.script(vec![copies(3)]);
    kept.page(vec![copies(4)]);
    let (one, two) = (kept.storage.keeps(), kept.storage.keeps());
    kept.hears(two);
    assert_eq!((first.outcome(), kept.copies()), (None, 4));
    kept.hears(one);
    assert_eq!((first.outcome(), kept.copies()), (Some(Ok(OperationCompletion::Done)), 4));
    kept.page(vec![copies(3)]);
    assert_eq!((kept.copies(), kept.storage.underway().len()), (3, 1));

    // And a failure that comes late is still the caller's to hear.
    let mut kept = Kept::new();
    let first = kept.script(vec![copies(3)]);
    kept.page(vec![copies(4)]);
    let (one, two) = (kept.storage.fails("the disk is full"), kept.storage.keeps());
    kept.hears(two);
    kept.hears(one);
    refused(SettingRefusalReason::NotKept, COPIES, &first);
    assert_eq!((kept.copies(), kept.keeping(COPIES)), (4, SettingKeeping::Kept));
}

#[test]
fn an_answer_to_a_write_that_never_was_does_nothing() {
    let mut other = Kept::new();
    other.page(vec![copies(3)]);
    let mut kept = Kept::new();
    kept.hears(other.storage.keeps());
    assert_eq!((kept.copies(), kept.count(|said| matches!(said, StoreDiagnostic::SettingsAnswerNotExpected { .. }))), (1, 1));
}

/// Nobody is left waiting for something that the answer leaves out.
#[test]
fn an_answer_that_leaves_something_out_is_a_failure_of_that() {
    let mut kept = Kept::new();
    let answer = kept.script(vec![folders(true), copies(3)]);
    let write = kept.storage.underway()[0].write;
    kept.hears(Message::SettingsKept { write, outcomes: vec![(COPIES, Ok(holds(SettingValue::Number(3))))] });
    refused(SettingRefusalReason::NotKept, FOLDERS, &answer);
    assert!(matches!(kept.keeping(FOLDERS), SettingKeeping::NotKept { .. }));
    assert_eq!(kept.keeping(COPIES), SettingKeeping::Kept);
}

/// A storage that hangs: everything works, and a script that goes on asking does not fill the store.
#[test]
fn a_storage_that_never_answers_costs_nothing_but_the_memory_of_settings() {
    let mut kept = Kept::new();
    let waiting = kept.script(vec![folders(true)]);
    for round in 0..5000 {
        drop(kept.script(vec![copies(1 + round % 9)]));
    }
    assert_eq!(waiting.outcome(), None);
    assert!(kept.folders_first() && kept.copies() == 1 + 4999 % 9);
    let remembered = format!("{:?}", kept.bench.state.store).matches("SettingsAsked").count();
    assert!(remembered <= 3, "{remembered} writes are remembered that nobody waits for");

    // It wakes up: every answer finds its place, or is of no use to anybody.
    for _ in 0..5001 {
        kept.is_kept();
    }
    assert_eq!(waiting.outcome(), Some(Ok(OperationCompletion::Done)));
    assert_eq!((kept.keeping(COPIES), kept.copies()), (SettingKeeping::Kept, 1 + 4999 % 9));
    assert_eq!(kept.count(|said| matches!(said, StoreDiagnostic::SettingsAnswerNotExpected { .. })), 0);
}

#[test]
fn a_storage_that_remembers_nothing_says_so_once_and_the_app_goes_on() {
    let mut nowhere = NoSettingStorage::new("no storage has been written for this platform");
    let state = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE).with_settings(nowhere.start(&SYNTHETIC_APP, inbox()));
    let mut kept = Kept { bench: Bench::with_store(state, RecordingApplication::default()), storage: RecordingSettingStorage::default() };
    let said = kept.bench.diagnostics();
    assert!(matches!(&said[..], [StoreDiagnostic::NoSettingStorage { settings, .. }] if settings.len() == 5), "{said:?}");
    assert_eq!((kept.folders_first(), kept.copies()), (false, 1), "as declared");

    let answer = kept.script(vec![folders(true)]);
    let refusal = refused(SettingRefusalReason::NoStorage, FOLDERS, &answer);
    assert_eq!(refusal.message, "“folders-first” cannot be changed: no storage has been written for this platform.");
    assert!(!kept.folders_first() && !kept.bench.view().is_available(ACTION_FOLDERS_FIRST, None));
    kept.page(vec![folders(true)]);
    assert_eq!(kept.told(), [refusal.message]);

    // A state that nobody has given a storage is no different, and one that is silent about a setting neither.
    let silent = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE).with_settings(vec![(FOLDERS, flag(true))]);
    let view = silent.view();
    assert!(view.setting(SETTING_FOLDERS_FIRST) && view.setting_state(FOLDERS).unwrap().can_be_changed());
    assert!(!view.setting_state(COPIES).unwrap().can_be_changed());
    assert!(matches!(&silent.diagnostics().collect::<Vec<_>>()[..], [StoreDiagnostic::NoSettingStorage { settings, .. }] if settings.len() == 4));
}

// ---- What a change does (section 6) ----

#[test]
fn a_parameter_is_what_the_setting_is_when_it_is_taken() {
    let folder = PathBuf::from(if cfg!(windows) { r"C:\filed" } else { "/filed" });
    let mut kept = Kept::new();
    let file_away = || Intent::OperationRequested { operation: OPERATION_FILE_AWAY, subject: OperationSubject::Application, arguments: vec![], origin: RequestOrigin::Automation };
    let (input, answer) = remote(file_away());
    kept.feed(input);
    let refusal = answer.outcome().unwrap().unwrap_err();
    assert_eq!(refusal.reason, OperationRefusalReason::BadArgument { param: PARAM_FOLDER }, "none has been chosen (0017 item 7)");

    // A script that sets something and calls what takes its default from it gets what it has set.
    kept.script(vec![to(SETTING_FOLDER.id(), SettingValue::Directory(Some(folder.clone()))), copies(3)]);
    kept.feed(StoreInput::Intent(Intent::ActionInvoked { action: ACTION_FILE_AWAY, context: ActionContext::default() }));
    // What waits for an answer keeps what it was given.
    kept.page(vec![copies(4)]);
    let (prompt, _) = kept.bench.view().prompts().next().unwrap();
    kept.feed(StoreInput::Intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed }));
    kept.feed(StoreInput::Intent(file_away()));
    let given = kept.bench.state.application.calls.to_vec().into_iter().filter_map(|call| match call {
        RecordedApplicationCall::Perform { arguments, .. } => Some((arguments.get(PARAM_FOLDER).cloned(), arguments.get(PARAM_COPIES).cloned())),
        _ => None,
    });
    let given: Vec<_> = given.collect();
    let expected = |number| (Some(ParamValue::Directory(folder.clone())), Some(ParamValue::Number(number)));
    assert_eq!(given, [expected(3), expected(4)]);
}

/// It says how rows compare, so it is about every open document (0045 section 6).
#[test]
fn an_arrangement_reaches_every_open_document_and_every_later_one() {
    let mut kept = Kept::new();
    let documents = [kept.bench.open("/a.zip"), kept.bench.open("/b.zip")];
    let presented = |effects: &[Effect]| {
        let bases = effects.iter().filter_map(|effect| match effect {
            Effect::Derive(DerivationRequest::Present(basis)) => Some((basis.document, basis.arrangement.folders_first)),
            _ => None,
        });
        bases.collect::<Vec<_>>()
    };
    let effects = kept.page(vec![folders(true)]);
    assert_eq!(presented(&effects), documents.map(|document| (document, true)));
    assert_eq!(presented(&kept.page(vec![copies(4)])), [], "nothing about the rows is another");
    kept.is_kept();
    assert_eq!(presented(&kept.page(vec![folders(true)])), []);

    // One that is opened now has no rows yet, and its first are asked for in this order.
    let effects = kept.feed(StoreInput::Intent(open("/c.zip", RequestOrigin::FileManager)));
    assert_eq!(presented(&effects), []);
    let third = kept.bench.view().document_at(&common::file("/c.zip")).unwrap();
    let message = kept.storage.is_changed_outside(FOLDERS, flag(false));
    let effects = kept.feed(StoreInput::Message(message));
    assert_eq!(presented(&effects), [documents[0], documents[1], third].map(|document| (document, false)), "somebody else's change too");
}

#[test]
fn how_a_file_managers_open_is_taken_is_a_setting() {
    const AS_SET: OpenDispositionSetting = OpenDispositionSetting {
        from_file_manager: SETTING_OPENS_AS,
        means: &[(ChoiceId("show"), OpenDisposition::Browse), (ChoiceId("extract"), OpenDisposition::ExtractBeside)],
    };
    let mut storage = RecordingSettingStorage::holding([(SETTING_OPENS_AS.id(), holds(SettingValue::Choice(ChoiceId("extract"))))]);
    let state = || StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE);
    let mut bench = Bench::with_store(state().with_open_disposition_setting(AS_SET).with_settings(storage.start(&SYNTHETIC_APP, inbox())), Default::default());
    let opened = |bench: &mut Bench, path: &str, origin| {
        bench.intent(open(path, origin));
        bench.view().document_at(&common::file(path)).is_some()
    };
    assert!(!opened(&mut bench, "/a.zip", RequestOrigin::FileManager), "it is extracted, from the first input on");
    assert!(opened(&mut bench, "/b.zip", RequestOrigin::OpenPanel));
    bench.intent(Intent::SettingsChangeRequested { changes: vec![to_default(SETTING_OPENS_AS.id())], by: SettingChanger::SettingsPage });
    assert!(opened(&mut bench, "/c.zip", RequestOrigin::FileManager));

    // Whoever says it in the program's own code knows better.
    let fixed = OpenDispositionPolicy { from_file_manager: OpenDisposition::ExtractBeside };
    let mut bench = Bench::with_store(state().with_open_disposition_setting(AS_SET).with_open_disposition_policy(fixed), Default::default());
    assert!(!opened(&mut bench, "/a.zip", RequestOrigin::FileManager));
}

#[test]
#[should_panic(expected = "offers Some")]
fn a_choice_that_means_nothing_is_found_when_the_app_starts() {
    let half = OpenDispositionSetting { from_file_manager: SETTING_OPENS_AS, means: &[(ChoiceId("show"), OpenDisposition::Browse)] };
    let _ = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE).with_open_disposition_setting(half);
}

#[test]
#[should_panic(expected = "is declared Number")]
fn a_handle_of_another_type_than_declared_is_a_mistake() {
    let _: bool = Kept::new().bench.view().setting(Setting::new(COPIES));
}

/// 0030's table, with the new reason.
#[test]
fn who_hears_of_a_setting() {
    let because = [
        SettingRefusalReason::Undeclared,
        SettingRefusalReason::DoesNotFit,
        SettingRefusalReason::LockedByAdministrator,
        SettingRefusalReason::NoStorage,
        SettingRefusalReason::NotKept,
    ];
    for reason in because.map(|because| OperationRefusalReason::Setting { setting: FOLDERS, because }) {
        assert_eq!(RefusalHearer::of(true, true, reason), RefusalHearer::Caller);
        assert_eq!(RefusalHearer::of(false, true, reason), RefusalHearer::Person);
        assert_eq!(RefusalHearer::of(false, false, reason), RefusalHearer::LogAlone);
    }
}

// ---- What holds until somebody sets it (0048 section 4) ----

fn declared() -> Vec<(SettingId, ParamConstant)> {
    SYNTHETIC_APP.settings.offered_on(common::PLATFORM).map(|declared| (declared.id, declared.default)).collect()
}

/// As declared, but with folders first.
fn a_platforms_own() -> SettingDefaults {
    let defaults = declared().into_iter().map(|(setting, default)| (setting, if setting == FOLDERS { ParamConstant::Flag(true) } else { default }));
    SettingDefaults::new(&SYNTHETIC_APP, common::PLATFORM, defaults).unwrap()
}

#[test]
fn defaults_are_one_for_each_setting_and_fit_it() {
    let check = |change: fn(&mut Vec<(SettingId, ParamConstant)>)| {
        let mut defaults = declared();
        change(&mut defaults);
        SettingDefaults::new(&SYNTHETIC_APP, common::PLATFORM, defaults)
    };
    assert_eq!(check(|_| {}), Ok(SettingDefaults::as_declared(&SYNTHETIC_APP, common::PLATFORM)));
    assert_eq!(check(|defaults| defaults.retain(|(setting, _)| *setting != COPIES)), Err(SettingDefaultsProblem::Missing(COPIES)));
    let nobodys = SettingId("nobodys");
    assert_eq!(check(|defaults| defaults.push((SettingId("nobodys"), ParamConstant::Flag(true)))), Err(SettingDefaultsProblem::NotOffered(nobodys)));
    let misfit = Err(SettingDefaultsProblem::DoesNotFit(COPIES));
    assert_eq!(check(|defaults| defaults.push((COPIES, ParamConstant::Flag(true)))), misfit, "of another type");
    assert_eq!(check(|defaults| defaults.push((COPIES, ParamConstant::Number(1_000_000)))), misfit, "more than it may be");
    assert_eq!(check(|defaults| defaults.push((COPIES, ParamConstant::Everything))), misfit);
    assert!(SettingDefaultsProblem::Missing(COPIES).to_string().contains(COPIES.0));
}

/// The order of 0045 section 2 stands: the person's value, what an administrator has put beneath it, and then this.
#[test]
fn a_platforms_own_default_holds_wherever_nothing_is_stored() {
    let held = |held: Vec<(SettingId, ObservedSetting)>| {
        let mut storage = RecordingSettingStorage::holding(held);
        let state = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE).with_setting_defaults(a_platforms_own()).with_settings(storage.start(&SYNTHETIC_APP, inbox()));
        let application = RecordingApplication { folders_first: Some(SETTING_FOLDERS_FIRST), ..Default::default() };
        Kept { bench: Bench::with_store(state, application), storage }
    };
    let mut kept = held(vec![]);
    assert!(kept.folders_first());
    let form = SettingsForm::filled_from(kept.bench.view());
    let row = form.rows().iter().find(|row| row.setting == FOLDERS).unwrap();
    assert_eq!((&row.value, &row.default), (&SettingValue::Flag(true), &SettingValue::Flag(true)));

    // What they set wins, what is taken back gives the platform's own again, and that is stored as nothing.
    kept.page(vec![folders(false)]);
    kept.is_kept();
    assert!(!kept.folders_first());
    kept.page(vec![to_default(FOLDERS)]);
    assert!(kept.folders_first());
    kept.is_kept();
    assert_eq!((kept.folders_first(), kept.storage.held(FOLDERS).stored), (true, StoredSetting::Nothing));

    assert!(!held(vec![(FOLDERS, flag(false))]).folders_first());
    let beneath = ObservedSetting { beneath: StoredSetting::Value(SettingValue::Flag(false)), ..ObservedSetting::NEVER_SET };
    assert!(!held(vec![(FOLDERS, beneath)]).folders_first(), "an administrator's");
    let misfit = ObservedSetting { stored: StoredSetting::DoesNotFit { stored: "many".to_owned() }, ..ObservedSetting::NEVER_SET };
    assert!(held(vec![(FOLDERS, misfit)]).folders_first());

    // Without a storage too (0010 D6.1), and before a storage has said anything.
    let state = StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE).with_setting_defaults(a_platforms_own());
    assert!(state.view().setting(SETTING_FOLDERS_FIRST));
    let state = state.with_settings(NoSettingStorage::new("this is a test").start(&SYNTHETIC_APP, inbox()));
    assert!(state.view().setting(SETTING_FOLDERS_FIRST));
}

// ---- A dialog that is a form (section 5) ----

#[test]
fn a_form_asks_for_what_was_edited_and_for_nothing_else() {
    let beneath = ObservedSetting { beneath: StoredSetting::Value(SettingValue::Number(7)), ..holds(SettingValue::Number(2)) };
    let mut kept = Kept::holding([(COPIES, beneath), (FOLDERS, locked(SettingValue::Flag(true)))]);
    let form = SettingsForm::filled_from(kept.bench.view());
    let shown = |form: &SettingsForm| form.rows().iter().map(|row| (row.setting, row.value.clone())).collect::<Vec<_>>();
    assert_eq!(form.changes(shown(&form)), []);
    let row = |setting| form.rows().iter().find(|row| row.setting == setting).unwrap().clone();
    assert_eq!((row(COPIES).default, row(COPIES).can_be_changed), (SettingValue::Number(7), true), "not the declared one");
    assert_eq!((row(FOLDERS).default, row(FOLDERS).can_be_changed), (SettingValue::Flag(true), false), "so that \"Defaults\" does not move it");

    // Also where nothing can be remembered and something else is stored than declared.
    let nowhere = ObservedSetting { changeable: SettingChangeable::NoStorage { because: "it is read-only".to_owned() }, ..flag(true) };
    let greyed = SettingsForm::filled_from(Kept::holding([(FOLDERS, nowhere)]).bench.view());
    assert_eq!((greyed.rows()[0].setting, greyed.rows()[0].default.clone()), (FOLDERS, SettingValue::Flag(true)));

    // Somebody else changes a row that nobody has touched here: it is not put back.
    kept.changed_outside(SETTING_NOTE.id(), holds(SettingValue::Text("theirs".to_owned())));
    let mut edited = shown(&form);
    edited.iter_mut().find(|(setting, _)| *setting == COPIES).unwrap().1 = SettingValue::Number(4);
    assert_eq!(form.changes(edited.clone()), [copies(4)]);

    // "Defaults", then Apply: all that differs, and it follows the default from now on.
    let defaults: Vec<_> = form.rows().iter().map(|row| (row.setting, row.default.clone())).collect();
    let changes = form.changes(defaults);
    assert_eq!(changes, [to_default(COPIES)]);
    kept.page(changes);
    kept.is_kept();
    assert_eq!((kept.copies(), kept.told().len(), kept.storage.held(COPIES).stored), (7, 0, StoredSetting::Nothing));
}

// ---- The running store ----

#[derive(Debug)]
struct Running {
    store: StoreHandle,
    storage: RecordingSettingStorage,
    sink: RecordingSink,
}

fn running(held: impl IntoIterator<Item = (SettingId, ObservedSetting)>) -> Running {
    let storage = RecordingSettingStorage::holding(held);
    let state = AppState { store: StoreState::new(&SYNTHETIC_APP, common::PLATFORM, common::NONCE), application: RecordingApplication::default() };
    let store = Store::new(state, Box::new(diogenes_store::testing::RecordingExecutor::default()), Box::new(storage.clone()), inbox(), StoreTuning::default());
    Running { store: StoreHandle::new(store), storage, sink: RecordingSink::default() }
}

impl Running {
    fn turn(&mut self) -> Vec<SettingId> {
        self.store.run_turn(&mut self.sink);
        self.sink.turns.last().map(|turn| turn.settings_changed.clone()).unwrap_or_default()
    }

    fn folders_first(&self) -> bool {
        self.store.with(|store| store.view().setting(SETTING_FOLDERS_FIRST))
    }
}

/// 0017 item 7: a verb of the file manager may be the first thing that arrives.
#[test]
fn what_is_stored_holds_before_the_first_input() {
    let mut running = running([(FOLDERS, flag(true))]);
    assert!(running.folders_first());
    assert_eq!(running.turn(), [], "a page reads its first values itself");
}

#[test]
fn a_read_straight_after_a_dispatch_sees_it_and_the_next_turn_says_so() {
    let mut running = running([]);
    running.turn();
    let change = |first| Intent::SettingsChangeRequested { changes: vec![folders(first)], by: SettingChanger::SettingsPage };
    running.store.dispatch(change(true));
    assert!(running.folders_first());
    assert_eq!(running.storage.underway().len(), 1, "the storage has it before `dispatch` returns");
    assert_eq!(running.turn(), [FOLDERS]);
    running.store.inbox().post(running.storage.keeps());
    assert_eq!(running.turn(), [FOLDERS], "now it is kept");
    running.store.inbox().post(running.storage.reads([FOLDERS]));
    assert_eq!(running.turn(), [], "and that is no news");

    running.store.read_settings_again();
    assert_eq!(running.storage.times_read_again(), 1);
}

/// 0045 section 8: Quit does not wait, and what was asked for just before is waited for afterwards.
#[test]
fn a_quit_does_not_wait_for_a_write_and_the_end_does() {
    let mut running = running([]);
    let change = Intent::SettingsChangeRequested { changes: vec![folders(true)], by: SettingChanger::SettingsPage };
    let waiting = running.store.inbox().request(Intent::SettingsChangeRequested { changes: vec![copies(3)], by: SettingChanger::Script });
    running.store.dispatch(change.clone());
    running.store.dispatch(Intent::QuitRequested { attendance: RequestAttendance::Attended });
    running.turn();
    let decided = running.sink.turns.last().unwrap().platform_requests.clone();
    assert_eq!(decided, [StorePlatformRequest::QuitDecided { ends: true }]);
    assert_eq!(waiting.outcome().unwrap().unwrap_err().reason, OperationRefusalReason::NotNow, "it came after that was decided");

    let left = running.store.finish_settings();
    let [left] = &left[..] else { panic!("{left:?}") };
    assert_eq!(left.to_string(), "the setting `folders-first` was to be true and was not saved: nothing had become of it in time");
    assert_eq!(running.store.finish_settings(), []);
    // Whatever still asks now does no harm.
    running.store.dispatch(change);
    running.store.read_settings_again();
}

/// A caller whose write is underway when the process ends is not told that nothing was done.
#[test]
fn a_caller_whose_answer_never_came_is_told_that_nobody_knows() {
    let mut running = running([]);
    let waiting = running.store.inbox().request(Intent::SettingsChangeRequested { changes: vec![copies(3)], by: SettingChanger::Script });
    running.turn();
    assert_eq!(waiting.outcome(), None);
    drop(running.store);
    assert_eq!(waiting.outcome().unwrap().unwrap_err().reason, OperationRefusalReason::AnswerLost);
}

/// While jobs stop, the storage goes on answering.
#[test]
fn an_answer_that_comes_while_the_app_stops_is_taken() {
    let mut kept = Kept::new();
    kept.bench.state.application.jobs_on_perform.push_back(extract_job(None, JobPromptRoute::Interactive));
    let (job, _) = started(&kept.feed(StoreInput::Intent(rename(RequestOrigin::FileManager))))[0];
    kept.page(vec![folders(true)]);
    kept.feed(StoreInput::Intent(Intent::QuitRequested { attendance: RequestAttendance::Attended }));
    let (prompt, _) = kept.bench.view().prompts().next().unwrap();
    kept.feed(StoreInput::Intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Proceed }));
    kept.is_kept();
    assert_eq!((kept.keeping(FOLDERS), platform_requests(&kept.bench.state.store).len()), (SettingKeeping::Kept, 0));
    kept.hears(Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris: vec![] }), archive: None });
    assert_eq!(platform_requests(&kept.bench.state.store), [StorePlatformRequest::QuitDecided { ends: true }]);
}
