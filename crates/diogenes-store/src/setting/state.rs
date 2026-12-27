//! The rule (0045 section 2): what is in force after a change, an answer or a notice. Pure, and the
//! only code that writes a [`SettingState`].

use std::collections::BTreeMap;

use diogenes_ui_model::{AppDefinition, Platform, SettingDeclaration, SettingId};

use super::defaults::SettingDefaults;
use super::judge::why_not;
use super::storage::{SettingNotKept, SettingsWrite, SettingsWriteNumber};
use super::value::{ObservedSetting, SettingChange, SettingChangeable, SettingTarget, SettingValue, StoredSetting};
use crate::{DocumentId, ReplySlot};

/// One setting, as the store has it. Read it with
/// [`StoreView::setting_state`](crate::StoreView::setting_state).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingState {
    declared: &'static SettingDeclaration,
    /// What it is where neither the person nor an administrator has said anything: the plan's word, or the
    /// declaration's (0048 section 4).
    default: SettingValue,
    in_force: SettingValue,
    seen: ObservedSetting,
    keeping: SettingKeeping,
    /// The latest write of which the storage has said what became of this setting.
    answered: SettingsWriteNumber,
}

/// Whether the storage has what is in force (0045 section 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingKeeping {
    /// It has.
    Kept,
    /// It has been asked to, and has not answered.
    Underway {
        /// The latest write that this setting is in.
        write: SettingsWriteNumber,
        /// What it is to become.
        to: SettingTarget,
    },
    /// It could not. In force until the process ends, and gone after that, unless somebody changes
    /// a setting again: this one is tried once more then.
    NotKept {
        /// What it was to become.
        to: SettingTarget,
        /// Why not, as in [`SettingNotKept::Failed`].
        because: String,
    },
}

impl SettingState {
    fn new(declared: &'static SettingDeclaration, default: SettingValue) -> Self {
        let changeable = SettingChangeable::NoStorage { because: "there is no place to remember it in".to_owned() };
        Self {
            declared,
            in_force: default.clone(),
            default,
            seen: ObservedSetting { changeable, ..ObservedSetting::NEVER_SET },
            keeping: SettingKeeping::Kept,
            answered: SettingsWriteNumber(0),
        }
    }

    /// Its declaration.
    pub fn declared(&self) -> &'static SettingDeclaration {
        self.declared
    }

    /// What holds now.
    pub fn in_force(&self) -> &SettingValue {
        &self.in_force
    }

    /// What the storage last said that it holds.
    pub fn seen(&self) -> &ObservedSetting {
        &self.seen
    }

    /// Whether that is what holds now.
    pub fn keeping(&self) -> &SettingKeeping {
        &self.keeping
    }

    /// Whether a control for it can be used, and an action that flips it. If not, `seen` says why.
    pub fn can_be_changed(&self) -> bool {
        self.seen.changeable == SettingChangeable::Yes
    }

    /// What it would be if the person had never set it: what [`SettingTarget::Default`] leads to,
    /// and the default of a row in a dialog that is a form.
    pub fn without_the_persons_own(&self) -> SettingValue {
        match &self.seen.beneath {
            StoredSetting::Value(value) => value.clone(),
            StoredSetting::Nothing | StoredSetting::DoesNotFit { .. } => self.default.clone(),
        }
    }

    /// What the last observation comes to.
    fn comes_to(&self) -> SettingValue {
        match &self.seen {
            ObservedSetting { stored: StoredSetting::Value(value), changeable: SettingChangeable::Yes | SettingChangeable::NoStorage { .. }, .. } => value.clone(),
            _ => self.without_the_persons_own(),
        }
    }

    /// The storage has it so already.
    fn is_kept_as(&self, to: &SettingTarget) -> bool {
        self.keeping == SettingKeeping::Kept
            && match (to, &self.seen.stored) {
                (SettingTarget::Value(wanted), StoredSetting::Value(stored)) => wanted == stored,
                (SettingTarget::Default, StoredSetting::Nothing) => true,
                _ => false,
            }
    }

    /// The write that is this setting's latest and has not been answered.
    fn is_underway_in(&self, write: SettingsWriteNumber) -> bool {
        matches!(self.keeping, SettingKeeping::Underway { write: latest, .. } if latest == write)
    }

    fn adopt_what_is_seen(&mut self) {
        self.keeping = SettingKeeping::Kept;
        self.in_force = self.comes_to();
    }
}

/// Who is to hear what becomes of a write.
#[derive(Debug)]
pub(crate) struct SettingsAsked {
    /// Of the write, those that were asked for, and not those that only go along.
    pub settings: Vec<SettingId>,
    /// In whose window an action was invoked.
    pub beside: Option<DocumentId>,
    pub is_a_gesture: bool,
    /// Of a caller who waits.
    pub reply: Option<ReplySlot>,
}

/// Something about one setting, for the flow to pass on: into the log, or to whoever asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NotKeptNow {
    pub setting: SettingId,
    pub to: Option<SettingTarget>,
    /// It is this setting's latest write, so that this decides what holds.
    pub is_latest: bool,
    pub why: SettingNotKept,
}

/// What came of an answer.
#[derive(Debug, Default)]
pub(super) struct Answered {
    /// `None`: nobody asked for it, or whoever did needs no answer any more.
    pub asked: Option<SettingsAsked>,
    pub not_kept: Vec<NotKeptNow>,
    /// Settings that do not exist here.
    pub unknown: Vec<SettingId>,
    /// It told of nothing that had not been told of before.
    pub is_no_news: bool,
}

/// Every setting that exists on this platform, in the order declared.
#[derive(Debug)]
pub(crate) struct SettingStates {
    states: Vec<SettingState>,
    last_write: u64,
    /// Those that have not been answered and that somebody wants to hear of. At most one for each
    /// setting, and those for which a caller waits: a script that sets something every second, on a
    /// storage that never answers, adds none for good.
    asked: BTreeMap<SettingsWriteNumber, SettingsAsked>,
    /// Since the last turn: the value, the lock or `keeping` of these is another. Positions.
    changed: std::collections::BTreeSet<usize>,
    /// What is in force of any, since this was last looked at.
    others_in_force: bool,
}

impl SettingStates {
    pub fn new(definition: &'static AppDefinition, platform: Platform) -> Self {
        let states = definition.settings.offered_on(platform).map(|declared| SettingState::new(declared, SettingValue::of_constant(declared.default))).collect();
        Self { states, last_write: 0, asked: BTreeMap::new(), changed: Default::default(), others_in_force: false }
    }

    /// Before anything was asked for or observed.
    ///
    /// # Panics
    ///
    /// If one is missing.
    pub fn begin_from(&mut self, defaults: &SettingDefaults) {
        for state in &mut self.states {
            let id = state.declared.id;
            let default = defaults.get(id).unwrap_or_else(|| panic!("the setting `{}` has no default among {defaults:?}, which are another platform's", id.0));
            state.default = default.clone();
            state.adopt_what_is_seen();
        }
    }

    pub fn get(&self, id: SettingId) -> Option<&SettingState> {
        self.states.iter().find(|state| state.declared.id == id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &SettingState> {
        self.states.iter()
    }

    pub fn take_changed(&mut self) -> Vec<SettingId> {
        std::mem::take(&mut self.changed).into_iter().map(|position| self.states[position].declared.id).collect()
    }

    pub fn changed(&self) -> Vec<SettingId> {
        self.changed.iter().map(|position| self.states[*position].declared.id).collect()
    }

    /// Whether anything in force is other than when this was last asked.
    pub fn take_others_in_force(&mut self) -> bool {
        std::mem::take(&mut self.others_in_force)
    }

    /// Where it stands, for [`change`](Self::change).
    pub(super) fn position(&self, id: SettingId) -> Option<usize> {
        self.states.iter().position(|state| state.declared.id == id)
    }

    fn change<R>(&mut self, position: usize, how: impl FnOnce(&mut SettingState) -> R) -> R {
        let state = &mut self.states[position];
        let before = (state.in_force.clone(), state.can_be_changed(), state.keeping.clone());
        let result = how(state);
        self.others_in_force |= before.0 != state.in_force;
        if before != (state.in_force.clone(), state.can_be_changed(), state.keeping.clone()) {
            self.changed.insert(position);
        }
        result
    }

    /// Rule 1, once everything in `changes` has been checked. Of two for one setting the later holds.
    /// `None`: the storage has it all so already.
    pub(super) fn ask(&mut self, changes: Vec<SettingChange>, by: impl FnOnce(Vec<SettingId>) -> SettingsAsked) -> Option<SettingsWrite> {
        let mut wanted: BTreeMap<usize, SettingTarget> = BTreeMap::new();
        for SettingChange { setting, to } in changes {
            if let Some(position) = self.position(setting) {
                wanted.insert(position, to);
            }
        }
        wanted.retain(|position, to| !self.states[*position].is_kept_as(to));
        if wanted.is_empty() {
            return None;
        }
        let asked = by(wanted.keys().map(|position| self.states[*position].declared.id).collect());

        // What could not be kept is tried again with whatever is written next.
        for (position, state) in self.states.iter().enumerate() {
            if let SettingKeeping::NotKept { to, .. } = &state.keeping
                && state.can_be_changed()
            {
                wanted.entry(position).or_insert_with(|| to.clone());
            }
        }

        self.last_write += 1;
        let write = SettingsWriteNumber(self.last_write);
        let changes = wanted.into_iter().map(|(position, to)| {
            self.change(position, |state| {
                state.in_force = match &to {
                    SettingTarget::Value(value) => value.clone(),
                    SettingTarget::Default => state.without_the_persons_own(),
                };
                state.keeping = SettingKeeping::Underway { write, to: to.clone() };
                SettingChange { setting: state.declared.id, to }
            })
        });
        let changes = changes.collect();
        self.asked.insert(write, asked);
        self.let_go_of_what_nobody_waits_for();
        Some(SettingsWrite { write, changes })
    }

    /// Whoever waits for the answer to this write.
    pub fn wait_for(&mut self, write: SettingsWriteNumber, reply: ReplySlot) {
        if let Some(asked) = self.asked.get_mut(&write) {
            asked.reply = Some(reply);
        }
    }

    pub fn asked(&self, write: SettingsWriteNumber) -> Option<&SettingsAsked> {
        self.asked.get(&write)
    }

    /// Of a write that a later one has overtaken in all its settings, a person needs to hear
    /// nothing, and a caller who has given up neither.
    fn let_go_of_what_nobody_waits_for(&mut self) {
        let states = &self.states;
        self.asked.retain(|write, asked| {
            let is_latest = |id: &SettingId| states.iter().any(|state| state.declared.id == *id && state.is_underway_in(*write));
            asked.reply.as_ref().is_some_and(|reply| !reply.is_abandoned()) || asked.settings.iter().any(is_latest)
        });
    }

    /// Rule 2. `None`: there never was such a write.
    ///
    /// A storage answers once and in order. One that does not must not undo anything: of each setting
    /// an answer counts only if it is to a later write than the last that was heard.
    pub(super) fn kept(&mut self, write: SettingsWriteNumber, outcomes: Vec<(SettingId, Result<ObservedSetting, SettingNotKept>)>, misfits: &mut Vec<Misfit>, platform: Platform) -> Option<Answered> {
        if write.0 == 0 || write.0 > self.last_write {
            return None;
        }
        let mut answered = Answered { asked: self.asked.remove(&write), is_no_news: true, ..Default::default() };
        let mut said = Vec::with_capacity(outcomes.len());
        for (id, outcome) in outcomes {
            match self.position(id) {
                Some(position) => said.push((position, outcome)),
                None => answered.unknown.push(id),
            }
        }
        // Whoever waits for something that was left out would wait for ever.
        let not_said: Vec<usize> = (0..self.states.len())
            .filter(|position| {
                let state = &self.states[*position];
                let is_awaited = state.is_underway_in(write) || answered.asked.as_ref().is_some_and(|asked| asked.settings.contains(&state.declared.id));
                is_awaited && !said.iter().any(|(said, _)| said == position)
            })
            .collect();
        let nothing = SettingNotKept::Failed { because: "it is not known whether it was".to_owned() };
        said.extend(not_said.into_iter().map(|position| (position, Err(nothing.clone()))));

        for (position, outcome) in said {
            let id = self.states[position].declared.id;
            if self.states[position].answered >= write {
                // Whoever waits for this write is told what became of it all the same.
                answered.not_kept.extend(outcome.err().map(|why| NotKeptNow { setting: id, to: None, is_latest: false, why }));
                continue;
            }
            answered.is_no_news = false;
            let why = self.change(position, |state| {
                state.answered = write;
                let latest = match &state.keeping {
                    SettingKeeping::Underway { write: latest, to } if *latest == write => Some(to.clone()),
                    _ => None,
                };
                let not_kept = |why, to: Option<SettingTarget>| Some(NotKeptNow { setting: id, is_latest: to.is_some(), to, why });
                match outcome {
                    Ok(observed) => {
                        see(state, observed, misfits, platform);
                        if latest.is_some() {
                            state.adopt_what_is_seen();
                        }
                        None
                    }
                    Err(SettingNotKept::LockedMeanwhile(observed)) => {
                        see(state, observed, misfits, platform);
                        if latest.is_some() {
                            state.adopt_what_is_seen();
                        }
                        not_kept(SettingNotKept::LockedMeanwhile(state.seen.clone()), latest)
                    }
                    // A lock has been heard of while it was underway, and that is why, or as good as. Not so a storage
                    // that has gone meanwhile, which is nobody's decision.
                    Err(SettingNotKept::Failed { .. }) if latest.is_some() && state.seen.changeable == SettingChangeable::LockedByAdministrator => {
                        state.adopt_what_is_seen();
                        not_kept(SettingNotKept::LockedMeanwhile(state.seen.clone()), latest)
                    }
                    Err(SettingNotKept::Failed { because }) => {
                        if let Some(to) = &latest {
                            state.keeping = SettingKeeping::NotKept { to: to.clone(), because: because.clone() };
                        }
                        not_kept(SettingNotKept::Failed { because }, latest)
                    }
                }
            });
            answered.not_kept.extend(why);
        }
        Some(answered)
    }

    /// Rule 3. Answers with the settings that do not exist here.
    pub(super) fn observed(&mut self, observed: Vec<(SettingId, ObservedSetting)>, misfits: &mut Vec<Misfit>, platform: Platform) -> Vec<SettingId> {
        let mut unknown = Vec::new();
        for (id, observed) in observed {
            let Some(position) = self.position(id) else {
                unknown.push(id);
                continue;
            };
            self.change(position, |state| {
                let is_news = see(state, observed, misfits, platform);
                if is_news && !matches!(state.keeping, SettingKeeping::Underway { .. }) {
                    state.adopt_what_is_seen();
                }
            });
        }
        unknown
    }

    /// What the storage held when the app started. What it says nothing about cannot be changed.
    pub(super) fn begin(&mut self, observed: Vec<(SettingId, ObservedSetting)>, misfits: &mut Vec<Misfit>, platform: Platform) -> Vec<SettingId> {
        let unknown = self.observed(observed, misfits, platform);
        // Nobody has read anything yet that this would change.
        self.changed.clear();
        self.others_in_force = false;
        unknown
    }
}

/// Something is stored that its setting cannot be (0045 section 2, rule 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Misfit {
    pub setting: SettingId,
    pub stored: String,
    /// It is not the person's own.
    pub is_beneath: bool,
}

/// `true`: it is another than was seen before.
fn see(state: &mut SettingState, observed: ObservedSetting, misfits: &mut Vec<Misfit>, platform: Platform) -> bool {
    let ObservedSetting { stored, beneath, changeable } = observed;
    // A storage has every value judged. One that has not must not get anything into force.
    let judged = |stored: StoredSetting| match stored {
        StoredSetting::Value(value) if why_not(state.declared, platform, &value).is_some() => StoredSetting::DoesNotFit { stored: value.to_string() },
        stored => stored,
    };
    let observed = ObservedSetting { stored: judged(stored), beneath: judged(beneath), changeable };
    for (now, before, is_beneath) in [(&observed.stored, &state.seen.stored, false), (&observed.beneath, &state.seen.beneath, true)] {
        if let StoredSetting::DoesNotFit { stored } = now
            && now != before
        {
            misfits.push(Misfit { setting: state.declared.id, stored: stored.clone(), is_beneath });
        }
    }
    let is_news = observed != state.seen;
    state.seen = observed;
    is_news
}
