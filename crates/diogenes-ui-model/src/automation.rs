//! The object model scripts see.

use std::fmt;

use crate::{CollectionId, ColumnId, DocumentKindId, FactId, FactSheetId, ObservableId, PlatformSet, SettingId};

/// The *nouns* of the scripting surface: which objects there are, what can be
/// read from them (and, for a setting, set), and which contain which.
///
/// There is no verb list. The verbs are the operations whose `scripting` is
/// `Scripted`, and their signatures are their `params` (0002 D2.4). The same
/// model becomes the AppleScript dictionary, the D-Bus interface and the COM
/// object model, so it is stated once and in none of their terms.
///
/// The content is ruled (0002 D2.4); **this type's shape and those of the types
/// it is made of are not** (0002 "Amendments", G3). It has no `offered_on`: the
/// scripting surface is the same on all four platforms (0002 D10.4, C9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutomationDeclaration {
    /// The classes: the application, one per kind of document, one per
    /// collection's item.
    pub classes: &'static [AutomationClassDeclaration],
}

/// A class of object that scripts can hold a reference to.
///
/// Names and codes end up in scripts people keep, so, like wire ids, they are
/// written out and must not change (0006 D5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutomationClassDeclaration {
    /// What an object of this class stands for.
    pub represents: AutomationSubject,
    /// What scripts call it: "document".
    pub name: &'static str,
    /// Its Apple event code.
    pub code: FourCharCode,
    /// What can be read from one.
    pub properties: &'static [AutomationPropertyDeclaration],
    /// What one contains: the application its documents, a document its items.
    pub elements: &'static [AutomationSubject],
    /// Where the class exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

/// What in the definition an automation object stands for (0002 D2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
pub enum AutomationSubject {
    /// The running app. There is one.
    Application,
    /// An open document of this kind.
    Document(DocumentKindId),
    /// One item of this collection.
    Item(CollectionId),
}

/// Something that can be read from an automation object, and set if
/// [its source](AutomationPropertySource::is_settable) allows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutomationPropertyDeclaration {
    /// What scripts call it: "packed size".
    pub name: &'static str,
    /// Its Apple event code.
    pub code: FourCharCode,
    /// What it reads. Its type is that thing's.
    pub reads: AutomationPropertySource,
    /// Where the property exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

/// What an automation property reads: something already declared, so that a
/// script and a person are told the same thing (0002 D2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
pub enum AutomationPropertySource {
    /// An observable.
    Observable(ObservableId),
    /// A column of the collection whose item the class represents. Only such a
    /// class has columns to read.
    Column(ColumnId),
    /// A fact.
    Fact {
        /// The sheet it is on.
        sheet: FactSheetId,
        /// The fact.
        fact: FactId,
    },
    /// A setting. The user's, not a document's, so only the class that
    /// represents the application has them (0015 D3).
    Setting(SettingId),
}

impl AutomationPropertySource {
    /// Can a script change it?
    ///
    /// Derived and not declared: a setting is the one source whose value is the
    /// user's to choose, and a script acts for the user. Everything else
    /// reports, and is changed by an operation (0015 D3). A value the setting
    /// cannot have is refused, not clamped.
    pub const fn is_settable(self) -> bool {
        matches!(self, Self::Setting(_))
    }
}

/// Four bytes by which Apple events know a class, a property or an event.
///
/// Written `FourCharCode(*b"DgAr")`. Codes all in lower case are Apple's, to be
/// used only for what Apple means by them
/// (<https://en.wikipedia.org/wiki/Creator_code>; Apple's own wording was not
/// found).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_ui_model))]
pub struct FourCharCode(pub [u8; 4]);

/// Shows the characters, which is how a code is written everywhere else.
impl fmt::Debug for FourCharCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FourCharCode(b\"{}\")", self.0.escape_ascii())
    }
}
