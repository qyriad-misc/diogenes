//! The definition itself, and the facts in it that are about the app as a
//! whole.

use crate::{
    ActionDeclaration, ActionEffect, ActionGroupDeclaration, ActionId, ActionRelevance, AutomationDeclaration, CellValueType, CollectionDeclaration,
    DocumentKindDeclaration, FactSheetDeclaration, MessageDeclaration, ObservableId, OperationDeclaration, ParamDeclaration, ParamId, PhraseDeclaration, PlatformSet, QuestionDeclaration,
    SceneDeclaration, SettingsDeclaration,
};

/// An application, defined: what can be done, what there is to show, and how
/// those relate. Every platform's interface, scripting surface and packaging
/// facts are resolved from this one value.
///
/// It is a `static` and not the result of a builder, because it is a fact
/// fixed when the program is compiled and the spelling should say so
/// (0001 D1.2). Everything in it is data: `&'static` slices and strings,
/// `Copy` handles, enums; no closures, function pointers or trait objects
/// (0001 D1.1). Behaviour is referred to by a declared id and lives in the
/// app's `StoreApplication`.
///
/// The fields are the complete list of what is central (0002 D1). There is no
/// container, layout, size, breakpoint, "dialog", "confirm", "menu",
/// "toolbar" or "progress scene": the definition asks the author for what only
/// the author knows and leaves unsaid what only a platform knows (0002 "Why").
///
/// An app checks its definition where it declares it:
///
/// ```ignore
/// pub static ARCHIVER: AppDefinition = AppDefinition { /* … */ };
/// const _: () = ARCHIVER.assert_well_formed();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppDefinition {
    /// The short name everything generated for this app is filed under: the
    /// KXMLGUI component name, for one (`plans/kde/<component>ui.rc`,
    /// 0001 D6.4).
    pub component: &'static str,
    /// What the app says about itself.
    pub identity: AppIdentityDeclaration,
    /// What everything is called.
    pub phrases: &'static [PhraseDeclaration],
    /// What the user is told, in whole sentences (0015 D2).
    pub messages: &'static [MessageDeclaration],
    /// The small run-time state the interface follows.
    pub observables: &'static [ObservableDeclaration],
    /// The kinds of document the app works on.
    pub documents: &'static [DocumentKindDeclaration],
    /// The collections of items its documents hold.
    pub collections: &'static [CollectionDeclaration],
    /// The sets of labelled facts it can show.
    pub fact_sheets: &'static [FactSheetDeclaration],
    /// What can be done: the verbs.
    pub operations: &'static [OperationDeclaration],
    /// What actions are about, in the order a complete surface should list
    /// them (0002 D4.3).
    pub groups: &'static [ActionGroupDeclaration],
    /// The ways of offering something to a person. A group's members are
    /// listed in this order wherever a surface lists several (0002 D4.3).
    pub actions: &'static [ActionDeclaration],
    /// The actions that are relevant whenever the app runs, whatever is in
    /// front, most important first (0002 D4.1–D4.2).
    pub app_actions: &'static [ActionRelevance],
    /// The kinds of window.
    pub scenes: &'static [SceneDeclaration],
    /// The questions the app itself may ask. Not gathering an operation's
    /// parameters and not confirming a destructive one: both are derived
    /// (0002 D7.1).
    pub questions: &'static [QuestionDeclaration],
    /// What the user can set.
    pub settings: SettingsDeclaration,
    /// The object model scripts see. The verbs are the operations.
    pub automation: AutomationDeclaration,
}

/// What the app says about itself: the About facts.
///
/// About is not a scene. Each platform hands these facts whole to its own
/// facility (`AdwAboutDialog`, `KAboutData`, the standard About panel), and the
/// same facts feed AppStream metainfo, `Info.plist` and the Windows package
/// manifest, so they are stated once (0002 D6.1).
///
/// The *list* of facts is ruled; their types are **not fixed by any ruling**
/// (0002 "Amendments", G3). They are plain strings and not phrases, because
/// packaging metadata needs them before any catalogue is loaded. There is no
/// `offered_on`: an app that did not exist on a platform would have no
/// identity there to withhold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppIdentityDeclaration {
    /// The app's identity in reverse-DNS form: bundle identifier, desktop file
    /// name, D-Bus name.
    pub id: &'static str,
    /// What the app is called: "Diogenes".
    pub display_name: &'static str,
    /// The version a user would quote in a bug report.
    pub version: &'static str,
    /// What the app is for, in one line.
    pub summary: &'static str,
    /// Where to read more: a URL.
    pub website: &'static str,
    /// Where to report a problem: a URL.
    pub issue_tracker: &'static str,
    /// The licence, as an SPDX expression: "MPL-2.0".
    pub licence: &'static str,
    /// The copyright notice, whole: "© 2026 The Diogenes contributors".
    pub copyright: &'static str,
    /// Who made it, one name each.
    pub credits: &'static [&'static str],
}

impl AppIdentityDeclaration {
    /// An identity of which nothing but the reverse-DNS id is stated yet.
    pub const fn new(id: &'static str) -> Self {
        Self {
            id,
            display_name: "",
            version: "",
            summary: "",
            website: "",
            issue_tracker: "",
            licence: "",
            copyright: "",
            credits: &[],
        }
    }
}

impl AppDefinition {
    /// The parameter of the operation that this action performs: for whoever asks a person for it. An id
    /// alone does not say which, since two operations may each have such a one.
    pub fn param_of(&self, action: ActionId, param: ParamId) -> Option<&'static ParamDeclaration> {
        let action = self.actions.iter().find(|declared| declared.id == action)?;
        let ActionEffect::Performs { operation, .. } = action.effect else { return None };
        self.operations.iter().find(|declared| declared.id == operation)?.params.iter().find(|declared| declared.id == param)
    }

    /// Is this action named as the way past an [`UnreadablePart`](crate::UnreadablePart) and in no other
    /// context? Then it is placed there and nowhere else, and no surface that otherwise
    /// has everything owes it a place (0024 item 3).
    pub fn is_only_a_way_past(&self, action: ActionId) -> bool {
        let lists = |relevances: &[ActionRelevance]| relevances.iter().any(|relevance| relevance.action == action);
        let mut is_a_way_past = false;
        for scene in self.scenes {
            let is_named_otherwise = match scene {
                SceneDeclaration::FactSheet(sheet) => lists(sheet.actions),
                SceneDeclaration::Browser(browser) => {
                    is_a_way_past |= browser.unreadable.is_some_and(|part| part.way_past == Some(action));
                    lists(browser.actions)
                        || lists(browser.collection.selection_actions)
                        || browser.collection.activation == action
                        || browser.placeholders.iter().any(|part| part.way_out == Some(action))
                        || browser.unreadable.is_some_and(|part| part.way_out == Some(action))
                        || browser.notices.iter().any(|part| part.remedy == Some(action))
                }
            };
            if is_named_otherwise {
                return false;
            }
        }
        is_a_way_past && !lists(self.app_actions)
    }
}

/// A small piece of run-time state that the interface follows: whether the
/// document is read-only, whether anything is selected.
///
/// Actions are enabled by one, notices and placeholders are shown by one, and
/// automation can read one. The definition names it; the store holds its value
/// (0003 D7.1). Each is about the app or about a document, and says which
/// ([`ObservableScope`]).
///
/// It never says that a document is open. That is said where it is needed, by
/// [`InADocument`](crate::ActionAvailability::InADocument) and
/// [`NoDocument`](crate::PlaceholderCondition::NoDocument) (0025 item 1).
///
/// **No ruling fixes this shape** (0002 "Amendments", G3). What is ruled is
/// that it lets the library tell an observable that some action toggles from
/// one the app derives (0011 D5.3): that is [`source`](Self::source).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservableDeclaration {
    /// Which observable this is; the id under an
    /// [`Observable<T>`](crate::Observable) handle.
    pub id: ObservableId,
    /// What kind of value it has. [`Flag`](CellValueType::Flag) is the only one
    /// that can enable an action, show a part or be toggled. The types are
    /// those of cells and facts, because automation properties are drawn from
    /// observables, columns and facts alike (0002 D2.4).
    pub value: CellValueType,
    /// Who decides its value.
    pub source: ObservableSource,
    /// Where it exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl ObservableDeclaration {
    /// A yes-or-no the app derives from its state, everywhere: what most
    /// observables are. `scope` has no default, because either would hide a
    /// choice (0025 item 1).
    pub const fn new(id: ObservableId, scope: ObservableScope) -> Self {
        Self { id, value: CellValueType::Flag, source: ObservableSource::DerivedByApp { scope }, offered_on: PlatformSet::ALL }
    }

    /// What it is about. What a user toggles is the app's (0025 item 4).
    pub const fn scope(&self) -> ObservableScope {
        match self.source {
            ObservableSource::DerivedByApp { scope } => scope,
            ObservableSource::ToggledByUser { .. } => ObservableScope::OfTheApp,
        }
    }
}

/// What an observable is about (0025 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservableScope {
    /// One value, whatever is open.
    OfTheApp,
    /// One for each open document. It comes and goes with the document.
    OfADocument,
}

/// Who decides an observable's value (0011 D5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservableSource {
    /// The app restates it from its state after every input, in
    /// `StoreApplication::derive_observables`.
    DerivedByApp {
        /// Whether there is one value or one for each document.
        scope: ObservableScope,
    },
    /// The user flips it, through an action whose effect is
    /// [`Toggles`](crate::ActionEffect::Toggles). The library stores it; the
    /// app only reads it, and a write of the app's is refused. One value, in
    /// every window: there is no document's toggle (0025 item 4).
    ToggledByUser {
        /// Its value until the user first flips it.
        initially: bool,
    },
}
