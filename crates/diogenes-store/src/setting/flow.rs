//! Settings in `update`: a change that is asked for, what the storage answers, and what somebody else
//! has done, with whom to tell of it.

use diogenes_ui_model::{OperationId, SettingId, SettingType};

use super::judge::why_not;
use super::state::{Answered, Misfit, NotKeptNow, SettingsAsked};
use super::storage::{SettingNotKept, SettingsWriteNumber};
use super::value::{ObservedSetting, SettingChange, SettingChangeable, SettingRefusalReason, SettingTarget, SettingValue, in_short, takes};
use crate::answering::IntentOutcome;
use crate::job_flow::refused_while_quitting;
use crate::state::Flow;
use crate::{OperationCompletion, OperationRefusal, OperationRefusalReason, StoreDiagnostic, StoreState};

impl StoreState {
    /// What the storage held when the app started, in place of the declared defaults. For a test that
    /// has no running store; [`Store::new`](crate::Store::new) asks its storage itself.
    #[must_use]
    pub fn with_settings(mut self, held: Vec<(SettingId, ObservedSetting)>) -> Self {
        self.begin_with_settings(held);
        self
    }

    pub(crate) fn begin_with_settings(&mut self, held: Vec<(SettingId, ObservedSetting)>) {
        let mut misfits = Vec::new();
        let unknown = self.settings.begin(held, &mut misfits, self.platform);
        self.log_unknown_settings("SettingStorage::start", unknown);
        self.log_misfits(misfits);

        // Once for each reason, however many settings have it.
        let mut without: Vec<(&String, Vec<SettingId>)> = Vec::new();
        for state in self.settings.iter() {
            if let SettingChangeable::NoStorage { because } = &state.seen().changeable {
                match without.iter_mut().find(|(known, _)| *known == because) {
                    Some((_, settings)) => settings.push(state.declared().id),
                    None => without.push((because, vec![state.declared().id])),
                }
            }
        }
        for (because, settings) in without {
            self.diagnostics.write(StoreDiagnostic::NoSettingStorage { settings, because: because.clone() });
        }
    }

    /// One that is declared and does not exist on this platform is nobody's mistake.
    fn log_unknown_settings(&mut self, input: &'static str, unknown: Vec<SettingId>) {
        for setting in unknown {
            if self.definition.settings.find(setting).is_none() {
                self.diagnostics.write(StoreDiagnostic::UnknownSetting { input, setting });
            }
        }
    }

    fn log_misfits(&mut self, misfits: Vec<Misfit>) {
        for Misfit { setting, stored, is_beneath } in misfits {
            let takes = self.definition.settings.find(setting).map(|declared| takes(declared.value)).unwrap_or_default();
            self.diagnostics.write(StoreDiagnostic::StoredSettingDoesNotFit { setting, stored, is_beneath, takes });
        }
    }

    /// `None`: it can be. Everything is said for the person, who sees the label and not the id; a
    /// program reads which setting it is in the reason.
    fn why_not_changed(&self, change: &SettingChange) -> Option<OperationRefusal> {
        let SettingChange { setting, to } = change;
        let refused = |because, message| Some(refusal(*setting, because, message));
        let Some(state) = self.settings.get(*setting) else {
            let message = format!("There is no setting `{}` here. Look for its name in the scripting dictionary.", setting.0);
            return refused(SettingRefusalReason::Undeclared, message);
        };
        if let SettingTarget::Value(value) = to
            && let Some(because) = why_not(state.declared(), self.platform, value)
        {
            let message = format!("“{}” cannot be {value}: {because}.", self.label_of(*setting));
            return refused(SettingRefusalReason::DoesNotFit, message);
        }
        match &state.seen().changeable {
            SettingChangeable::Yes => None,
            SettingChangeable::LockedByAdministrator => refused(SettingRefusalReason::LockedByAdministrator, self.locked(*setting)),
            SettingChangeable::NoStorage { because } => {
                refused(SettingRefusalReason::NoStorage, format!("“{}” cannot be changed: {because}.", self.label_of(*setting)))
            }
        }
    }

    fn locked(&self, setting: SettingId) -> String {
        format!("“{}” is set by the administrator of this computer, and cannot be changed here.", self.label_of(setting))
    }

    /// As it stands on a page.
    fn label_of(&self, setting: SettingId) -> &'static str {
        let declared = self.definition.settings.find(setting);
        declared.and_then(|declared| self.phrase(declared.label)).unwrap_or(setting.0)
    }

    fn phrase(&self, key: diogenes_ui_model::PhraseKey) -> Option<&'static str> {
        let phrase = self.definition.phrases.iter().find(|phrase| phrase.key == key && phrase.offered_on.contains(self.platform));
        phrase.map(|phrase| phrase.sentence_style)
    }

    /// What a setting is, after its label: "is on".
    fn is_now(&self, setting: SettingId) -> String {
        let Some(state) = self.settings.get(setting) else { return "is as it was".to_owned() };
        match (state.in_force(), state.declared().value) {
            (SettingValue::Flag(true), _) => "is on".to_owned(),
            (SettingValue::Flag(false), _) => "is off".to_owned(),
            (SettingValue::Choice(choice), SettingType::Choice(choices)) => {
                let label = choices.iter().find(|declared| declared.id == *choice).and_then(|declared| self.phrase(declared.label));
                format!("is “{}”", label.unwrap_or(choice.0))
            }
            (SettingValue::Choice(choice), _) => format!("is “{}”", choice.0),
            (SettingValue::Number(number), _) => format!("is {number}"),
            (SettingValue::Directory(None), _) => "names no folder".to_owned(),
            (SettingValue::Directory(Some(folder)), _) => format!("is “{}”", in_short(&folder.to_string_lossy())),
            (SettingValue::Text(text), _) if text.is_empty() => "is empty".to_owned(),
            (SettingValue::Text(text), _) => format!("is “{}”", in_short(text)),
        }
    }
}

fn refusal(setting: SettingId, because: SettingRefusalReason, message: String) -> OperationRefusal {
    OperationRefusal { operation: OperationId(""), reason: OperationRefusalReason::Setting { setting, because }, message }
}

impl Flow<'_> {
    /// Rule 1: all of them, or none. From a page, an action or a script alike.
    pub(crate) fn change_settings(&mut self, changes: Vec<SettingChange>) -> IntentOutcome {
        if self.store.is_ending() {
            return IntentOutcome::Refused(refused_while_quitting());
        }
        if let Some(refusal) = changes.iter().find_map(|change| self.store.why_not_changed(change)) {
            return IntentOutcome::Refused(refusal);
        }

        let (beside, is_a_gesture) = (self.asked.made_in, self.asked.follows_from_a_gesture);
        let asked = |settings| SettingsAsked { settings, beside, is_a_gesture, reply: None };
        match self.store.settings.ask(changes, asked) {
            None => IntentOutcome::Completed,
            Some(write) => {
                let number = write.write;
                self.store.outbox.settings_writes.push(write);
                IntentOutcome::AwaitsSettings(number)
            }
        }
    }

    /// Rules 2 and 4.
    pub(crate) fn settings_kept(&mut self, write: SettingsWriteNumber, outcomes: Vec<(SettingId, Result<ObservedSetting, SettingNotKept>)>) -> Result<(), StoreDiagnostic> {
        let mut misfits = Vec::new();
        let answered = self.store.settings.kept(write, outcomes, &mut misfits, self.store.platform);
        let Answered { asked, not_kept, unknown, is_no_news } = answered.ok_or(StoreDiagnostic::SettingsAnswerNotExpected { write })?;
        self.store.log_unknown_settings("Message::SettingsKept", unknown);
        self.store.log_misfits(misfits);

        let has_caller = asked.as_ref().is_some_and(|asked| asked.reply.is_some());
        let mut first = None;
        for NotKeptNow { setting, to, is_latest, why } in not_kept {
            let concerns_them = asked.as_ref().is_some_and(|asked| asked.settings.contains(&setting));
            // A person has asked for something else since, and will hear of that.
            if concerns_them && (has_caller || is_latest) {
                let refusal = self.not_kept(setting, is_latest, &why);
                self.hear(&refusal, None, has_caller, asked.as_ref().is_some_and(|asked| asked.is_a_gesture));
                first.get_or_insert(refusal);
            } else {
                let because = match why {
                    SettingNotKept::LockedMeanwhile(_) => "an administrator has set it".to_owned(),
                    SettingNotKept::Failed { because } => because,
                };
                self.store.diagnostics.write(StoreDiagnostic::SettingNotKept { setting, to, because });
            }
        }
        match asked {
            Some(SettingsAsked { reply: Some(reply), .. }) => {
                self.store.outbox.answers.push((reply, first.map_or(Ok(OperationCompletion::Done), Err)));
                Ok(())
            }
            None if is_no_news => Err(StoreDiagnostic::SettingsAnswerNotExpected { write }),
            _ => Ok(()),
        }
    }

    fn not_kept(&self, setting: SettingId, is_latest: bool, why: &SettingNotKept) -> OperationRefusal {
        let label = self.store.label_of(setting);
        match why {
            SettingNotKept::LockedMeanwhile(_) => refusal(setting, SettingRefusalReason::LockedByAdministrator, self.store.locked(setting)),
            SettingNotKept::Failed { because } if is_latest => {
                let message = format!("“{label}” {} until you close this app. It could not be saved: {because}.", self.store.is_now(setting));
                refusal(setting, SettingRefusalReason::NotKept, message)
            }
            // Something else holds, which somebody asked for after this.
            SettingNotKept::Failed { because } => {
                refusal(setting, SettingRefusalReason::NotKept, format!("“{label}” could not be saved: {because}. It has been changed again since."))
            }
        }
    }

    /// Rule 3.
    pub(crate) fn settings_observed(&mut self, observed: Vec<(SettingId, ObservedSetting)>) {
        let mut misfits = Vec::new();
        let unknown = self.store.settings.observed(observed, &mut misfits, self.store.platform);
        self.store.log_unknown_settings("Message::SettingsObserved", unknown);
        self.store.log_misfits(misfits);
    }

    /// Has the application say how rows are to be arranged (0045 section 6): in the documents that have
    /// just been opened, and in all once anything in force is another. Where the answer differs, the old
    /// rows stay until the new ones come.
    pub(crate) fn arrange_documents(&mut self) {
        let opened = std::mem::take(&mut self.store.not_arranged);
        let everywhere = self.store.settings.take_others_in_force();
        let documents = if everywhere { self.store.documents.keys().copied().collect() } else { opened.clone() };
        for document in documents {
            for declared in self.store.definition.collections {
                let wanted = self.application.arrangement(document, declared.id, self.store.view());
                let collection = self.store.documents.get_mut(&document).and_then(|document| document.collections.get_mut(&declared.id));
                let Some(collection) = collection.filter(|collection| collection.arrangement != wanted) else { continue };
                collection.arrangement = wanted;
                // It has no rows yet, and the first will come in this order.
                if !opened.contains(&document) {
                    self.store.present_anew(document, declared.id, self.effects);
                }
            }
        }
    }
}
