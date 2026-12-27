//! What a user can set.

use diogenes_ui_hints::{SemanticIcon, StandardSettingRole};

use crate::{ChoiceDeclaration, MessageKey, ParamConstant, PhraseKey, Platform, PlatformSet, SettingId, SettingsPageId};

/// Everything the user can set, as a schema.
///
/// The schema yields both the storage (GSettings, `KConfig`, defaults) and the
/// interface. Which control shows a setting, whether changes apply at once, and
/// whether settings are a window, a dialog or a page are each plan's
/// (0002 D6.2).
///
/// No `offered_on`: a platform without settings is one where none is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsDeclaration {
    /// The pages, in reading order.
    pub pages: &'static [SettingsPageDeclaration],
    /// Settings that are stored, and that scripts and the command line can
    /// reach, but that no page shows: such as one no [`SettingType`] can show
    /// yet (the order of archive backends, 0002 Deferred 8). Not a place for
    /// what would merely crowd a page; that is what a second group is for
    /// (0015 D3).
    pub without_page: &'static [SettingDeclaration],
}

impl SettingsDeclaration {
    /// Every setting that exists on `platform`, in reading order: what a storage there holds.
    /// One on a page or in a group that does not exist there does not either (0015 D5).
    pub fn offered_on(&self, platform: Platform) -> impl Iterator<Item = &'static SettingDeclaration> + use<> {
        let pages = self.pages.iter().filter(move |page| page.offered_on.contains(platform));
        let groups = pages.flat_map(|page| page.groups).filter(move |group| group.offered_on.contains(platform));
        groups.flat_map(|group| group.settings).chain(self.without_page).filter(move |setting| setting.offered_on.contains(platform))
    }

    /// The setting with this id, wherever it is offered.
    pub fn find(&self, id: SettingId) -> Option<&'static SettingDeclaration> {
        let on_pages = self.pages.iter().flat_map(|page| page.groups).flat_map(|group| group.settings);
        on_pages.chain(self.without_page).find(|declared| declared.id == id)
    }
}

/// Settings about one subject, which a platform with pages or tabs shows
/// together (0002 D6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsPageDeclaration {
    /// Which page this is.
    pub id: SettingsPageId,
    /// What the user reads on its tab or in its list.
    pub title: PhraseKey,
    /// What its icon should make a user think of, where it gets one.
    pub icon: SemanticIcon,
    /// Its groups, in reading order.
    pub groups: &'static [SettingsGroupDeclaration],
    /// Where the page exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl SettingsPageDeclaration {
    /// An empty page. Its title must be stated.
    pub const fn new(id: SettingsPageId) -> Self {
        Self { id, title: PhraseKey::UNSTATED, icon: SemanticIcon::Settings, groups: &[], offered_on: PlatformSet::ALL }
    }
}

/// Settings on a page that a user would consider together (0002 D6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsGroupDeclaration {
    /// What they have in common, if it needs saying.
    pub title: Option<PhraseKey>,
    /// The settings, in reading order.
    pub settings: &'static [SettingDeclaration],
    /// Where the group exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

/// One thing the user can set (0002 D6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingDeclaration {
    /// Which setting this is; the id under a [`Setting<T>`](crate::Setting)
    /// handle, and the key it is stored under.
    pub id: SettingId,
    /// What the user reads beside it.
    pub label: PhraseKey,
    /// What it changes, where the label does not say it.
    pub explanation: Option<MessageKey>,
    /// What it can be set to.
    pub value: SettingType,
    /// The habit that it stands for, on one setting at most. `None`, the usual case: its default is the app's own
    /// opinion (0048 section 1).
    pub role: Option<StandardSettingRole>,
    /// What it is until the user sets it, where it has no role or the platform has no habit for that.
    pub default: ParamConstant,
    /// Where it exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl SettingDeclaration {
    /// A yes-or-no that is off. Its label must be stated.
    pub const fn new(id: SettingId) -> Self {
        Self {
            id,
            label: PhraseKey::UNSTATED,
            explanation: None,
            value: SettingType::Flag,
            role: None,
            default: ParamConstant::Flag(false),
            offered_on: PlatformSet::ALL,
        }
    }
}

/// What a setting can be set to (0002 D6.2). Which control that takes is each
/// platform's.
///
/// There is deliberately no member for an ordered choice out of a set found at
/// run time, such as the order of archive backends (0002 Deferred 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingType {
    /// Yes or no.
    Flag,
    /// One of these.
    Choice(&'static [ChoiceDeclaration]),
    /// A whole number from `min` to `max`, both included.
    Number {
        /// The least it may be.
        min: i64,
        /// The most it may be.
        max: i64,
    },
    /// A folder on the user's machine, or none yet
    /// ([`ParamConstant::NoDirectoryChosen`]).
    Directory,
    /// Text.
    Text,
}
