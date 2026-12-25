//! Identifiers: the stable wire ids, the typed handles over two of them, and
//! the macro with which an app closes a family of them.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// Declares the wire-id families: one newtype each, all of one shape, and one
/// [`WireIdFamily`] member each.
macro_rules! wire_id_families {
    ($( $(#[$meta:meta])* $id:ident = $family:ident, $noun:literal; )+) => {
        $(
            $(#[$meta])*
            ///
            /// A wire id: stable, kebab-case, written out and never derived
            /// from a Rust name, because it ends up in files users keep
            /// (0001 D2.1).
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
            #[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
            pub struct $id(pub &'static str);

            impl $id {
                /// What a declaration's `new` puts where only the author can
                /// say which thing is meant. No declared thing has this id, so
                /// one that is left in is reported as a reference to nothing.
                #[allow(dead_code, reason = "not every family is referred to by a declaration that has a `new`")]
                pub(crate) const UNSTATED: Self = Self("");
            }
        )+

        /// The families of wire ids. Two ids of different families never
        /// clash: an action and the operation it performs may both be
        /// `extract` (0002 D1; `SettingId` and `ObservableId` by 0002
        /// "Amendments", G2).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum WireIdFamily {
            $(
                #[doc = concat!("The family of [`", stringify!($id), "`].")]
                $family,
            )+
        }

        impl WireIdFamily {
            /// What a thing of this family is called in a diagnostic:
            /// "action", "document kind".
            pub const fn noun(self) -> &'static str {
                match self { $( Self::$family => $noun, )+ }
            }
        }
    };
}

wire_id_families! {
    /// Names an action: one way of offering something to a person
    /// ([`ActionDeclaration`](crate::ActionDeclaration)). What a menu item's
    /// name, a `GAction` and a UI Automation id are made of.
    ActionId = Action, "action";
    /// Names an operation: what can be done, and the verb scripts call it by
    /// ([`OperationDeclaration`](crate::OperationDeclaration)).
    OperationId = Operation, "operation";
    /// Names a parameter *of its operation*
    /// ([`ParamDeclaration`](crate::ParamDeclaration)). Two operations may
    /// each have a `destination`.
    ParamId = Param, "parameter";
    /// Names a group of actions about one subject
    /// ([`ActionGroupDeclaration`](crate::ActionGroupDeclaration)).
    ActionGroupId = ActionGroup, "action group";
    /// Names a scene: a kind of window
    /// ([`SceneDeclaration`](crate::SceneDeclaration)).
    SceneId = Scene, "scene";
    /// Names one part of one scene. Unique over the whole definition, because
    /// a platform's binary registers the code of a
    /// [`HandWrittenPart`](crate::HandWrittenPart) under this id alone
    /// (0002 D5.5).
    PartId = Part, "scene part";
    /// Names a collection of items
    /// ([`CollectionDeclaration`](crate::CollectionDeclaration)).
    CollectionId = Collection, "collection";
    /// Names a column *of its collection*
    /// ([`ColumnDeclaration`](crate::ColumnDeclaration)).
    ColumnId = Column, "column";
    /// Names a set of facts shown together
    /// ([`FactSheetDeclaration`](crate::FactSheetDeclaration)).
    FactSheetId = FactSheet, "fact sheet";
    /// Names a fact *of its fact sheet*
    /// ([`FactDeclaration`](crate::FactDeclaration)).
    FactId = Fact, "fact";
    /// Names a question the app itself may ask
    /// ([`QuestionDeclaration`](crate::QuestionDeclaration)).
    QuestionId = Question, "question";
    /// Names one of the choices *of its question, parameter or setting*.
    ChoiceId = Choice, "choice";
    /// Names a kind of document
    /// ([`DocumentKindDeclaration`](crate::DocumentKindDeclaration)).
    DocumentKindId = DocumentKind, "document kind";
    /// Names a page of settings
    /// ([`SettingsPageDeclaration`](crate::SettingsPageDeclaration)).
    SettingsPageId = SettingsPage, "settings page";
    /// Names a setting: the key it is stored under
    /// ([`SettingDeclaration`](crate::SettingDeclaration)). Unique over the
    /// whole definition, whatever page it is on. The erased id under
    /// [`Setting<T>`].
    SettingId = Setting, "setting";
    /// Names a small piece of run-time state the interface follows
    /// ([`ObservableDeclaration`](crate::ObservableDeclaration)). The erased
    /// id under [`Observable<T>`].
    ObservableId = Observable, "observable";
    /// Names what something is called
    /// ([`PhraseDeclaration`](crate::PhraseDeclaration)): every label, title and
    /// heading is referred to by one of these.
    PhraseKey = Phrase, "phrase";
    /// Names something the user is told, in whole sentences
    /// ([`MessageDeclaration`](crate::MessageDeclaration)). A family of its own,
    /// so that a sentence cannot be put where a label goes (0015 D2).
    MessageKey = Message, "message";
}

/// Declares a typed handle over an erased id. `T` appears in no bound: a
/// handle is `Copy` and comparable whatever it points at.
macro_rules! typed_handle {
    ($(#[$meta:meta])* $handle:ident over $id:ident) => {
        $(#[$meta])*
        pub struct $handle<T> {
            id: $id,
            // `fn() -> T`: the handle leads to a `T` and does not hold one, so
            // it is `Send` and `Sync` for any `T` and may sit in a `static`.
            value: PhantomData<fn() -> T>,
        }

        impl<T> $handle<T> {
            /// The handle of the declared thing with this id. The type is a
            /// claim about its declaration. It is checked with the definition
            /// where a definition holds the handle (every `Observable<bool>`);
            /// elsewhere it is the author's to keep true.
            pub const fn new(id: $id) -> Self {
                Self { id, value: PhantomData }
            }

            /// The erased id: what plans, generated files and library code
            /// carry (0001 D2.2).
            pub const fn id(self) -> $id {
                self.id
            }
        }

        impl<T> Clone for $handle<T> {
            fn clone(&self) -> Self {
                *self
            }
        }

        impl<T> Copy for $handle<T> {}

        impl<T> PartialEq for $handle<T> {
            fn eq(&self, other: &Self) -> bool {
                self.id == other.id
            }
        }

        impl<T> Eq for $handle<T> {}

        impl<T> Hash for $handle<T> {
            fn hash<H: Hasher>(&self, state: &mut H) {
                self.id.hash(state);
            }
        }

        /// Shows the type as well as the id: `
        #[doc = concat!(stringify!($handle), "<bool>(\"…\")`.")]
        impl<T> fmt::Debug for $handle<T> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}<{}>({:?})", stringify!($handle), std::any::type_name::<T>(), self.id.0)
            }
        }
    };
}

typed_handle! {
    /// "Whatever this currently is": a handle to a small piece of run-time
    /// state of type `T`, by which a definition says *when* something holds
    /// without containing the code that finds out (0001 D1.1, D2.3).
    ///
    /// The state lives in the store (0003 D7.1). The handle is a `Copy` const;
    /// the thing it names is declared in
    /// [`AppDefinition::observables`](crate::AppDefinition::observables).
    Observable over ObservableId
}

typed_handle! {
    /// "Whatever the user has set this to": a handle to a setting whose value
    /// is a `T` (0001 D2.3). The setting is declared in
    /// [`AppDefinition::settings`](crate::AppDefinition::settings).
    Setting over SettingId
}

/// Any declared thing that an override may change, or that a person may ask
/// `cargo xtask plan --explain` about.
///
/// An override names its subject with this, so that not only an action but a
/// whole group, a scene part or a question can be given a different treatment
/// on one platform (0002 "Consequences", 0001 (a); 0001 "Amendments", 9). The
/// list of variants is ruled; that this type is in this crate is not (G5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DeclaredRef {
    /// An action.
    Action(ActionId),
    /// An operation.
    Operation(OperationId),
    /// A parameter, with its operation: a parameter's id is unique only among
    /// its operation's. No ruling fixes what this variant holds.
    Param {
        /// The operation the parameter belongs to.
        operation: OperationId,
        /// The parameter.
        param: ParamId,
    },
    /// A group of actions.
    Group(ActionGroupId),
    /// A scene.
    Scene(SceneId),
    /// A part of a scene.
    Part(PartId),
    /// A declared question.
    Question(QuestionId),
    /// A setting.
    Setting(SettingId),
}

/// Declares an app's closed list of ids of one family, as an enum.
///
/// The library carries erased ids and is not generic over any app's enum
/// (0001 D2.2). The app closes the list, and then the compiler can hold it to
/// two promises: a new action does not compile until it is declared (an
/// exhaustive `const fn declaration(self)`), and a new operation does not
/// compile until it is handled (an exhaustive match in the app's `perform`).
/// Both failures are E0004. An app does this for its actions, operations,
/// questions and choices; other families may be plain consts (0002 D1).
///
/// The enum is emitted exactly as written, and gains:
///
/// - `pub const ALL: &'static [Self]`, in the order written;
/// - `pub const fn id(self) -> …Id`;
/// - `pub fn from_id(id: …Id) -> Option<Self>`, the way back at the typed edge.
///
/// The wire id is written beside the variant, so that renaming the variant
/// does not rename what is in users' files (0001 D2.1).
///
/// Inside `declaration`, a nested list whose items call a `const fn` (any
/// `..ParamDeclaration::new(id)`) is written `params: const { &[…] }`. Without
/// the block the compiler reports a temporary dropped while borrowed (E0716):
/// it makes a list `'static` by itself only when no function call is in it.
///
/// ```
/// use diogenes_ui_model::{ActionDeclaration, ActionId};
///
/// diogenes_ui_model::closed_keys! {
///     /// Every action of the app.
///     #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
///     pub enum ShelfAction: ActionId {
///         AddBook  = "add-book",
///         LendBook = "lend-book",
///     }
/// }
///
/// impl ShelfAction {
///     /// Exhaustive: a new variant does not compile until it is declared.
///     pub const fn declaration(self) -> ActionDeclaration {
///         match self {
///             Self::AddBook => ActionDeclaration { /* … */ ..ActionDeclaration::new(self.id()) },
///             Self::LendBook => ActionDeclaration { /* … */ ..ActionDeclaration::new(self.id()) },
///         }
///     }
/// }
///
/// /// The table the definition holds, assembled at compile time.
/// const SHELF_ACTIONS: [ActionDeclaration; ShelfAction::ALL.len()] = {
///     let mut table = [ActionDeclaration::new(ActionId("")); ShelfAction::ALL.len()];
///     let mut index = 0;
///     while index < table.len() {
///         table[index] = ShelfAction::ALL[index].declaration();
///         index += 1;
///     }
///     table
/// };
///
/// assert_eq!(SHELF_ACTIONS[1].id, ActionId("lend-book"));
/// assert_eq!(ShelfAction::from_id(ActionId("add-book")), Some(ShelfAction::AddBook));
/// assert_eq!(ShelfAction::from_id(ActionId("burn-book")), None);
/// ```
#[macro_export]
macro_rules! closed_keys {
    (
        $(#[$enum_meta:meta])*
        $visibility:vis enum $name:ident : $id:ident {
            $( $(#[$variant_meta:meta])* $variant:ident = $wire:literal ),+ $(,)?
        }
    ) => {
        $(#[$enum_meta])*
        $visibility enum $name {
            $( $(#[$variant_meta])* $variant, )+
        }

        impl $name {
            /// Every member, in the order written.
            pub const ALL: &'static [Self] = &[$( Self::$variant ),+];

            /// The wire id this member stands for.
            pub const fn id(self) -> $id {
                match self { $( Self::$variant => $id($wire) ),+ }
            }

            /// The member with this wire id, if the app has one.
            pub fn from_id(id: $id) -> ::core::option::Option<Self> {
                Self::ALL.iter().copied().find(|member| member.id() == id)
            }
        }
    };
}
