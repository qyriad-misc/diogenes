//! Actions: the ways of offering something to a person.

use diogenes_ui_hints::{ActionGroupAbout, ActionProminence, SemanticIcon, ShortcutIntent, StandardActionRole};

use crate::{ActionGroupId, ActionId, Observable, OperationId, ParamConstant, ParamId, PhraseKey, PlatformSet, SceneId, Setting};

/// One way of offering something to a person.
///
/// An action says what it is called, what it is about, what it does and when
/// it can be done. Whether it becomes a button, a menu item, a key or all three
/// is each platform's. Several actions may perform one operation (0002 D3).
///
/// Three things an author may look for are deliberately not here:
///
/// - **How important it is.** That depends on where, so it is an
///   [`ActionRelevance`] (0002 D4.1).
/// - **Whether it "opens a dialog" or ends in "…".** Both are derived, per
///   platform, from [`asks`](Self::asks) and the effect (0002 D3.2).
/// - **Whether it is hidden while it cannot be used.** Each surface has its own
///   convention for that (0002 D3.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionDeclaration {
    /// Which action this is: what the store is told when it is invoked.
    pub id: ActionId,
    /// Whether the platform or the app names it.
    pub naming: ActionNaming,
    /// What it is about. Never which menu it goes in.
    pub group: ActionGroupId,
    /// What invoking it does.
    pub effect: ActionEffect,
    /// When it can be invoked.
    pub enabled: ActionAvailability,
    /// Where it exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl ActionDeclaration {
    /// An action that can always be invoked, everywhere.
    ///
    /// Its name, group and effect have no sensible default. Until they are
    /// stated the definition is ill-formed: the name and group refer to
    /// nothing, and an effect of [`RoleDefined`](ActionEffect::RoleDefined)
    /// needs a role.
    pub const fn new(id: ActionId) -> Self {
        Self {
            id,
            naming: ActionNaming::Named { phrase: PhraseKey::UNSTATED, icon: SemanticIcon::Document, shortcut: None },
            group: ActionGroupId::UNSTATED,
            effect: ActionEffect::RoleDefined,
            enabled: ActionAvailability::Always,
            offered_on: PlatformSet::ALL,
        }
    }

    /// Does invoking this gather input before anything happens?
    ///
    /// Derived from the bindings and never declared, so that it cannot
    /// disagree with them. A destructive action does not count: whether the
    /// user is asked about the *consequence* is decided per platform and is in
    /// each plan (0002 D3.2, D7.2).
    pub const fn asks(&self) -> bool {
        let ActionEffect::Performs { bindings, .. } = self.effect else { return false };

        let mut index = 0;
        while index < bindings.len() {
            if matches!(bindings[index].binding, ParamBinding::Ask) {
                return true;
            }
            index += 1;
        }
        false
    }
}

/// Who names an action (0002 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionNaming {
    /// The platform supplies label, icon, shortcut, access key and default
    /// position, or its plan says this role is not an idiom there.
    Standard(StandardActionRole),
    /// The app does, because no platform has a word for it.
    Named {
        /// What it is called.
        phrase: PhraseKey,
        /// What its icon should make a user think of, where it gets one.
        icon: SemanticIcon,
        /// The shortcut the author has in mind, if it deserves one.
        shortcut: Option<ShortcutIntent>,
    },
}

/// What invoking an action does (0002 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionEffect {
    /// Runs an operation. Parameters bound [`Ask`](ParamBinding::Ask) are
    /// gathered first, in the platform's idiom.
    Performs {
        /// The operation to run.
        operation: OperationId,
        /// Where its parameters come from. One that is not listed gets its
        /// default.
        bindings: &'static [ParamBindingEntry],
    },
    /// Brings a scene, or a platform-supplied template, into view.
    Presents(Presentable),
    /// Flips a yes-or-no about how things are shown. The library stores it, so
    /// the observable's declaration must say
    /// [`ToggledByUser`](crate::ObservableSource::ToggledByUser) (0011 D5.3).
    ///
    /// It lasts as long as the process. What should outlive that is a setting:
    /// [`TogglesSetting`](Self::TogglesSetting).
    Toggles(Observable<bool>),
    /// Flips a yes-or-no that the user can also set on a page of settings, and that is
    /// remembered. In the store it is the same change as a page's (0045 section 6).
    ///
    /// Its value is the action's tick. The action cannot be invoked while the setting cannot
    /// be changed: an administrator has locked it, or nothing here can remember it.
    TogglesSetting(Setting<bool>),
    /// Does what the role always does. Only with
    /// [`Standard`](ActionNaming::Standard), and only for the roles whose
    /// effect is fixed: Close, Quit, OpenRecent, SelectAll, Find (reveal and
    /// focus the front scene's filter part), Help.
    RoleDefined,
}

/// What an action can bring into view (0002 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presentable {
    /// One of the app's scenes.
    Scene(SceneId),
    /// The settings, as the platform shows settings (0002 D6.2).
    Settings,
    /// The facts about the app, as the platform shows them (0002 D6.1).
    About,
}

/// Where one parameter of a performed operation comes from (0002 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamBindingEntry {
    /// The parameter, of the operation the action performs.
    pub param: ParamId,
    /// Where its value comes from.
    pub binding: ParamBinding,
}

/// Where a parameter's value comes from when a person invokes the action
/// (0002 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamBinding {
    /// From the person, now. The platform decides how it asks.
    Ask,
    /// The parameter's own default, said out loud.
    Default,
    /// Always this, for this action.
    Fixed(ParamConstant),
    /// What is selected in the front scene's collection.
    CurrentSelection,
}

/// When an action can be invoked (0002 D3).
///
/// It does not say what an action that cannot be invoked looks like: hiding or
/// disabling is each surface's (0002 D3.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionAvailability {
    /// Whenever it is relevant.
    Always,
    /// Wherever there is a document to do it to (0025 item 1), or files, if the operation is done
    /// to those as well (0044 section 4). No observable says
    /// this: whether a window holds a document is not the app's to know.
    InADocument,
    /// While this holds, of the document the action would act on if it is a
    /// [document's](crate::ObservableScope::OfADocument).
    ///
    /// Of files that nobody has opened, no observable of a document says anything. An action that
    /// can be used on those is offered on them whatever this says, so "not on files" cannot be said
    /// with it (0044 amendment 12).
    When(Observable<bool>),
}

/// A set of actions about one subject (0002 D4).
///
/// Every action is in exactly one group. Wherever a surface lists several
/// members they stay adjacent and in declaration order. Groups must be complete
/// enough to yield a whole menu bar, which is not to say that a group is a
/// menu: Ark files Find under Archive, and an override can say so (0002 D4.3,
/// "Why").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionGroupDeclaration {
    /// Which group this is.
    pub id: ActionGroupId,
    /// The kind of subject.
    pub about: ActionGroupAbout,
    /// The subject in the user's words: "Archive", "File". A platform that
    /// makes app-specific menus titles them with it.
    pub noun: Option<PhraseKey>,
    /// Where the group exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl ActionGroupDeclaration {
    /// A group about the document as a whole, with no noun of its own. State
    /// `about`: nothing can notice that it was forgotten.
    pub const fn new(id: ActionGroupId) -> Self {
        Self { id, about: ActionGroupAbout::DocumentContent, noun: None, offered_on: PlatformSet::ALL }
    }
}

/// "In this context, this action matters this much."
///
/// The context is where the list stands in the definition: the app, a scene, a
/// collection's selection. One action may be in several lists with different
/// prominence, as Ark's Extract is first in the toolbar and sixth in the
/// context menu (0002 D4.1). **Order carries meaning:** earlier in a list is
/// more important, and that is what feeds toolbar priority and a context
/// menu's order (0002 D4.2).
///
/// Order a list by what matters to the user. One ordered to get a particular
/// toolbar on one platform is an override in the wrong place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionRelevance {
    /// The action.
    pub action: ActionId,
    /// How much it matters here.
    pub prominence: ActionProminence,
}
