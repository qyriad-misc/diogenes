//! What can be wrong with a definition, and how each problem reads.

use std::fmt;

use diogenes_ui_hints::{StandardActionRole, StandardSettingRole};

use crate::{ActionId, AutomationSubject, CollectionId, MessageKey, ObservableId, ObservableScope, OperationId, ParamConstant, PartId, PhraseKey, Platform, PlatformSet, QuestionId, SceneId, SettingId, WireIdFamily};

/// Something that makes a definition ill-formed: what is wrong, with which
/// declared thing, and what to do about it.
///
/// `Display` is the whole diagnostic, and the same text is what a failed
/// [`AppDefinition::assert_well_formed`](crate::AppDefinition::assert_well_formed)
/// prints at compile time. Each variant cites the rule it reports.
///
/// The variants are this crate's; 0002 D10.5 rules what is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionProblem {
    /// Ids are unique within a family, or within the thing that owns them for
    /// a parameter, column, fact or choice (0001 D1.1; 0002 D10.5).
    DuplicateId {
        /// The id declared twice.
        name: DeclaredName,
    },
    /// Wire ids are kebab-case (0002 D1), because they become D-Bus names,
    /// file contents and command-line words.
    MalformedId {
        /// The thing with such an id.
        name: DeclaredName,
    },
    /// Every reference resolves (0002 D10.5).
    UnresolvedReference {
        /// What is referred to and does not exist. An empty id is one a
        /// declaration's `new` left for the author to state.
        to: DeclaredName,
        /// What refers to it.
        from: DefinitionSite,
    },
    /// Something exists on a platform where a thing it cannot do without does
    /// not: an action whose operation is not offered there (0015 D5; see
    /// [`PlatformSet`]).
    NotOfferedWhereNeeded {
        /// The thing that is needed.
        to: DeclaredName,
        /// What needs it.
        from: DefinitionSite,
        /// Where `from` exists and `to` does not.
        missing_on: PlatformSet,
    },
    /// An `Observable<bool>` refers to an observable declared to be something
    /// else, so the reference does not resolve to what it says
    /// (0002 D10.5, read with 0001 D2.3).
    ObservableIsNotAFlag {
        /// The observable.
        observable: ObservableId,
        /// What takes it for a yes-or-no.
        from: DefinitionSite,
    },
    /// An action toggles an observable that is declared as the app's to derive.
    /// Library and app would each believe the value is theirs (0011 D5.3).
    ToggledObservableIsDerived {
        /// The action.
        action: ActionId,
        /// The observable.
        observable: ObservableId,
    },
    /// A `Setting<bool>` refers to a setting declared to be something else, so an action
    /// would flip what has no other side (0045 section 6).
    SettingIsNotAFlag {
        /// The setting.
        setting: SettingId,
        /// What takes it for a yes-or-no.
        from: DefinitionSite,
    },
    /// Two settings stand for one habit of the platforms, which then sets both (0048 section 1).
    SettingRoleTaken {
        /// The second or later setting.
        setting: SettingId,
        /// The first.
        by: SettingId,
        /// The habit.
        role: StandardSettingRole,
    },
    /// A setting of another type than its role has, so that no platform's answer fits (0048 section 1).
    SettingRoleDoesNotFit {
        /// The setting.
        setting: SettingId,
        /// The habit it is said to stand for.
        role: StandardSettingRole,
    },
    /// A browser of a hierarchical collection declares a location part, because
    /// no platform has to show a tree (0002 D5.3).
    HierarchyWithoutLocation {
        /// The browser scene.
        scene: SceneId,
        /// Its collection.
        collection: CollectionId,
    },
    /// `RoleDefined` is for the standard roles whose effect is fixed
    /// (0002 D3).
    EffectNotDefinedByRole {
        /// The action.
        action: ActionId,
        /// Its role, if it has one.
        role: Option<StandardActionRole>,
    },
    /// A collection has an identifying column (0002 D1).
    NoIdentifyingColumn {
        /// The collection.
        collection: CollectionId,
    },
    /// A collection has only one identifying column (0002 D1).
    ExtraIdentifyingColumn {
        /// The second or later such column.
        column: DeclaredName,
    },
    /// Both casings of a phrase are written out, and neither carries what a
    /// platform adds (0002 D8.1).
    PhraseBreach {
        /// The phrase.
        phrase: PhraseKey,
        /// Which casing of it.
        style: PhraseStyle,
        /// What is wrong with it.
        breach: PhraseBreach,
    },
    /// A phrase ends in a question mark, and is used as something other than a
    /// question's heading (0015 D2).
    QuestionUsedAsLabel {
        /// The phrase.
        phrase: PhraseKey,
        /// What uses it.
        from: DefinitionSite,
    },
    /// A message is not written as whole sentences (0015 D2).
    MessageBreach {
        /// The message.
        message: MessageKey,
        /// What is wrong with it.
        breach: MessageBreach,
    },
    /// Dismissing a question never does the destructive thing (0002 D7.3).
    DismissalIsDestructive {
        /// The question.
        question: QuestionId,
        /// The choice it is dismissed to.
        choice: DeclaredName,
    },
    /// An action says twice where one parameter comes from, and so perhaps two
    /// different things (0002 D3). **No ruling asks for the check.**
    ParamBoundTwice {
        /// The action.
        action: ActionId,
        /// The parameter.
        param: DeclaredName,
    },
    /// Something supplies a parameter with a kind of value it does not take: a
    /// drop's files to a yes-or-no, the selection to a folder. The id resolves
    /// and the reference still means nothing. **No ruling asks for the check.**
    ParamTakesSomethingElse {
        /// Where the parameter is named.
        from: DefinitionSite,
        /// The parameter.
        param: DeclaredName,
        /// What is supplied there.
        supplied: SuppliedValue,
    },
    /// An operation says that it answers for each value of a parameter that takes no list of
    /// files (0029 item 1).
    AnswersForEachOfOne {
        /// The operation.
        operation: OperationId,
        /// The parameter.
        param: DeclaredName,
    },
    /// An action of the role Open performs an operation that takes several files, and that does not
    /// answer for each of them. Whoever asked would not learn which could not be opened
    /// (0029 item 1).
    OpensSeveralAndAnswersAsOne {
        /// The action.
        action: ActionId,
        /// The parameter that takes the files.
        param: DeclaredName,
    },
    /// An operation that can be done to files answers for each value of a parameter. Of files each
    /// is answered for by itself already, and an answer for each file *and* each value has no form
    /// (0044 section 1).
    AnswersForEachOfFiles {
        /// The operation.
        operation: OperationId,
    },
    /// An operation that can be done to files is destructive. A script is never asked, and a
    /// person could not be told how much is lost in an archive that nobody has listed (0044
    /// section 1).
    DestroysInFiles {
        /// The operation.
        operation: OperationId,
    },
    /// An action that has a name of its own asks for something, and its operation has no
    /// [`verb`](crate::OperationDeclaration::verb) for the button that finishes the asking
    /// (0042 section 3).
    VerbMissing {
        /// The action.
        action: ActionId,
        /// The operation it performs.
        operation: OperationId,
    },
    /// To leave out this parameter of a destructive operation is to destroy everything, and
    /// whoever leaves it out in a script is never asked (0042 section 3).
    EverythingByDefaultDestroys {
        /// The parameter.
        param: DeclaredName,
    },
    /// A parameter is declared `Absent` by default whose type has a value that says so already: a
    /// yes-or-no, or entries (0042 section 3).
    AbsentDoesNotFit {
        /// The parameter.
        param: DeclaredName,
    },
    /// An action asks for a parameter that may be absent and that no form has a way to leave out
    /// yet: only an empty field for text or a secret says "none" (0042 section 3, Deferred 2).
    AskedMayBeAbsent {
        /// The action.
        action: ActionId,
        /// The parameter.
        param: DeclaredName,
    },
    /// What is said of leaving a parameter out has a `{…}` in it, and nobody has a value for that
    /// where it is read (0042 section 2).
    DescriptionHasArguments {
        /// The parameter.
        param: DeclaredName,
    },
    /// A fact sheet scene is about one document and nothing else (0002 D5), so
    /// its detail part has no selection to describe.
    DetailWithoutSelection {
        /// The fact sheet scene.
        scene: SceneId,
        /// Its detail part.
        part: PartId,
    },
    /// A column says something about its values that is not true of their
    /// type. **No ruling asks for the check**; it exists because the sort order
    /// a column's `new` fills in is right for text and wrong for quantities.
    ColumnClaimDoesNotFit {
        /// The column.
        column: DeclaredName,
        /// What it says.
        claim: ColumnClaim,
    },
    /// A class that does not represent the application has a property that reads
    /// a setting (0015 D3).
    SettingOutsideApplication {
        /// The setting.
        setting: SettingId,
        /// The property.
        from: DefinitionSite,
    },
    /// An automation class for the application reads what is the app's, one for a
    /// document what is a document's, and one for an item no observable (0025
    /// item 1).
    ObservableOfAnotherScope {
        /// The observable.
        observable: ObservableId,
        /// The property.
        from: DefinitionSite,
        /// Whose the observable is.
        scope: ObservableScope,
        /// What the class stands for.
        of: AutomationSubject,
    },
    /// A fact is a document's or an item's, and the class that reads it represents the
    /// application, which has none (0025 item 1).
    FactOutsideDocument {
        /// The fact, of its sheet.
        fact: DeclaredName,
        /// The property.
        from: DefinitionSite,
    },
    /// The way out of a window without a document waits for a document, so it
    /// would always be shut (0025 item 1).
    WayOutNeedsADocument {
        /// The placeholder, whose condition is `NoDocument`.
        part: PartId,
        /// Its way out.
        action: ActionId,
    },
    /// What an action does is done to a document, and it is offered where there is
    /// none: `Always`, or while something of the app's holds. The second is what
    /// an observable for "a document is open" comes to, and it would light the
    /// action in an empty window beside a full one (0025 "Amendments").
    OfferedWithoutItsDocument {
        /// The action.
        action: ActionId,
    },
    /// Scripts would find two things under one name or code. These are ids too,
    /// kept in other people's files (0006 D5.1), though of no wire-id family.
    NotDistinctForScripts {
        /// The later of the two, and whether it is its name or its code.
        from: DefinitionSite,
    },
    /// A constant is not a value its parameter or setting can take. For a
    /// choice this is a reference that does not resolve (0002 D10.5); for the
    /// other types **no ruling asks for the check**.
    ConstantDoesNotFit {
        /// Where the constant stands.
        from: DefinitionSite,
        /// The constant.
        constant: ParamConstant,
        /// What could stand there.
        takes: ConstantTaken,
    },
}

/// Which constants a parameter or setting can take: what a
/// [`ConstantDoesNotFit`](DefinitionProblem::ConstantDoesNotFit) tells the
/// author to write instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstantTaken {
    /// A yes or no.
    Flag,
    /// One of the choices declared for it.
    DeclaredChoice,
    /// A number within these bounds, both included.
    Number {
        /// The least it may be.
        min: i64,
        /// The most it may be.
        max: i64,
    },
    /// Text.
    Text,
    /// Only [`ParamConstant::Everything`].
    Everything,
    /// Only [`ParamConstant::NoDirectoryChosen`].
    NoDirectoryChosen,
    /// None: its value is known only at run time.
    Nothing,
}

/// What is supplied for a parameter by something other than a constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuppliedValue {
    /// Items of a collection, from a selection or a drag.
    Entries,
    /// Files from outside the app, dropped on it.
    DroppedFiles,
    /// The folder something was dropped into.
    DropDestination,
    /// The value of a setting, of another type or with other choices or bounds.
    Setting(SettingId),
}

/// Something a column says about its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnClaim {
    /// `sort: ByCollatedText`.
    SortsAsText,
    /// `summable: true`.
    Summable,
}

/// A declared thing as a diagnostic names it: "parameter `destination` of
/// operation `extract`".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeclaredName {
    /// What sort of thing it is.
    pub family: WireIdFamily,
    /// Its wire id.
    pub id: &'static str,
    /// What its id is unique within.
    pub within: DeclaredWithin,
}

/// What a declared thing's id is unique within, and so what it has to be named
/// together with.
///
/// 0002 D10.5 rules "unique within a family". **No ruling says how that reads
/// for things declared inside another**; over the whole definition it would
/// forbid two operations each to have a `destination`, a word scripts see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclaredWithin {
    /// The whole definition.
    Definition,
    /// One declared thing: a parameter's operation, a column's collection, a
    /// fact's sheet, a choice's question or setting.
    Owner(WireIdFamily, &'static str),
    /// One parameter of one operation: a choice of that parameter's.
    Param {
        /// The operation's id.
        operation: &'static str,
        /// The parameter's id.
        param: &'static str,
    },
}

/// A place in a definition: a field of something declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefinitionSite {
    /// The thing.
    pub holder: DefinitionHolder,
    /// The field, as written in Rust: "way_out".
    pub field: &'static str,
}

/// What a [`DefinitionSite`]'s field is a field of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionHolder {
    /// The [`AppDefinition`](crate::AppDefinition) itself.
    Definition,
    /// Something with a wire id.
    Declared(DeclaredName),
    /// The automation class scripts know by this name.
    AutomationClass(&'static str),
    /// A property of an automation class.
    AutomationProperty {
        /// The class's name.
        class: &'static str,
        /// The property's name.
        property: &'static str,
    },
}

/// One of the two casings of a phrase (0002 D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhraseStyle {
    /// `title_style`.
    Title,
    /// `sentence_style`.
    Sentence,
}

/// What a phrase carries, or lacks, that it must not (0002 D8.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhraseBreach {
    /// Nothing is written.
    NotWritten,
    /// It has an ellipsis, `…` or `...`.
    Ellipsis,
    /// It has a `&` or `_` directly before a letter or digit, which toolkits
    /// read as "this is the access key".
    MnemonicMarker,
    /// It ends in `.`, `,`, `:`, `;` or `!`. A question mark is not one of
    /// them: it is part of a question's heading (0015 D2).
    TrailingPunctuation,
    /// It ends in a question mark and the other casing does not, so the two do
    /// not say the same thing (0015 D2).
    QuestionInOneCasing,
}

/// What a message lacks (0015 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageBreach {
    /// Nothing is written.
    NotWritten,
    /// Its last sentence does not end in `.`, `!` or `?`.
    LastSentenceOpen,
}

impl fmt::Display for DefinitionProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.text().pieces().iter().try_for_each(|piece| f.write_str(piece))
    }
}

/// A diagnostic, as the pieces it is made of.
///
/// A `const fn` cannot format, but it can gather pieces. One text therefore
/// serves both the runtime diagnostic and the compile error, and the two
/// cannot come to say different things.
#[derive(Debug)]
struct ProblemText {
    pieces: [&'static str; Self::MOST_PIECES],
    count: usize,
}

impl ProblemText {
    /// Comfortably more than the longest message needs. Going over it is a
    /// panic in whatever test or build has that problem.
    const MOST_PIECES: usize = 100;

    const fn new() -> Self {
        Self { pieces: [""; Self::MOST_PIECES], count: 0 }
    }

    fn pieces(&self) -> &[&'static str] {
        &self.pieces[..self.count]
    }

    const fn say(&mut self, piece: &'static str) {
        self.pieces[self.count] = piece;
        self.count += 1;
    }

    /// One piece per digit: the pieces must be `'static`, and a number's digits
    /// are not.
    const fn say_number(&mut self, number: i64) {
        const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];

        if number < 0 {
            self.say("-");
        }
        let number = number.unsigned_abs();
        let mut place: u64 = 1;
        while number / place >= 10 {
            place *= 10;
        }
        while place > 0 {
            self.say(DIGITS[(number / place % 10) as usize]);
            place /= 10;
        }
    }

    const fn say_id(&mut self, noun: &'static str, id: &'static str) {
        self.say(noun);
        self.say(" `");
        self.say(id);
        self.say("`");
    }

    const fn say_name(&mut self, name: &DeclaredName) {
        self.say_id(name.family.noun(), name.id);
        match name.within {
            DeclaredWithin::Definition => {}
            DeclaredWithin::Owner(family, id) => {
                self.say(" of ");
                self.say_id(family.noun(), id);
            }
            DeclaredWithin::Param { operation, param } => {
                self.say(" of ");
                self.say_id(WireIdFamily::Param.noun(), param);
                self.say(" of ");
                self.say_id(WireIdFamily::Operation.noun(), operation);
            }
        }
    }

    /// "Windows, KDE"
    const fn say_platforms(&mut self, platforms: PlatformSet) {
        let mut first = true;
        let mut index = 0;
        while index < Platform::ALL.len() {
            let platform = Platform::ALL[index];
            if platforms.contains(platform) {
                if !first {
                    self.say(", ");
                }
                first = false;
                self.say(match platform {
                    Platform::Macos => "macOS",
                    Platform::Windows => "Windows",
                    Platform::Kde => "KDE",
                    Platform::Gnome => "GNOME",
                });
            }
            index += 1;
        }
    }

    /// "the `way_out` of scene part `nothing-open`"
    const fn say_site(&mut self, site: &DefinitionSite) {
        self.say("the `");
        self.say(site.field);
        self.say("` of ");
        match &site.holder {
            DefinitionHolder::Definition => self.say("the definition"),
            DefinitionHolder::Declared(name) => self.say_name(name),
            DefinitionHolder::AutomationClass(class) => self.say_id("automation class", class),
            DefinitionHolder::AutomationProperty { class, property } => {
                self.say_id("automation property", property);
                self.say(" of ");
                self.say_id("class", class);
            }
        }
    }
}

/// Where a thing of this family is declared, for "declare it in …".
const fn where_declared(family: WireIdFamily) -> &'static str {
    match family {
        WireIdFamily::Action => "`AppDefinition::actions`",
        WireIdFamily::Operation => "`AppDefinition::operations`",
        WireIdFamily::Param => "that operation's `params`",
        WireIdFamily::ActionGroup => "`AppDefinition::groups`",
        WireIdFamily::Scene | WireIdFamily::Part => "`AppDefinition::scenes`",
        WireIdFamily::Collection => "`AppDefinition::collections`",
        WireIdFamily::Column => "that collection's `columns`",
        WireIdFamily::FactSheet => "`AppDefinition::fact_sheets`",
        WireIdFamily::Fact => "that fact sheet's `facts`",
        WireIdFamily::Question => "`AppDefinition::questions`",
        WireIdFamily::Choice => "the `choices` it is one of",
        WireIdFamily::DocumentKind => "`AppDefinition::documents`",
        WireIdFamily::SettingsPage | WireIdFamily::Setting => "`AppDefinition::settings`",
        WireIdFamily::Observable => "`AppDefinition::observables`",
        WireIdFamily::Phrase => "`AppDefinition::phrases`",
        WireIdFamily::Message => "`AppDefinition::messages`",
    }
}

impl DefinitionProblem {
    const fn text(&self) -> ProblemText {
        let mut text = ProblemText::new();
        match self {
            Self::DuplicateId { name } => {
                text.say_name(name);
                text.say(" is declared more than once. An id stands for one thing, in files users keep: give one of them another id, or remove it.");
            }
            Self::MalformedId { name } => {
                text.say_name(name);
                text.say(
                    " does not have a kebab-case id. Write lower-case letters and digits, starting with a letter, in words joined by \
                     single hyphens, like `extract-here`.",
                );
            }
            Self::UnresolvedReference { to, from } => {
                text.say_site(from);
                if to.id.is_empty() {
                    text.say(" is not stated. Name a declared ");
                    text.say(to.family.noun());
                    text.say(".");
                } else if matches!(to.family, WireIdFamily::Column) && matches!(to.within, DeclaredWithin::Definition) {
                    text.say(" names ");
                    text.say_name(to);
                    text.say(", but the class does not represent an item. Only a class that represents a collection's item has columns to read.");
                } else {
                    text.say(" names ");
                    text.say_name(to);
                    text.say(", which is not declared. Declare it in ");
                    text.say(where_declared(to.family));
                    text.say(", or correct the id.");
                }
            }
            Self::NotOfferedWhereNeeded { to, from, missing_on } => {
                text.say_site(from);
                text.say(" needs ");
                text.say_name(to);
                text.say(" on ");
                text.say_platforms(*missing_on);
                text.say(", where it is not offered and so does not exist. Widen the `offered_on` of ");
                text.say_name(to);
                text.say(", or narrow that of what needs it.");
            }
            Self::ObservableIsNotAFlag { observable, from } => {
                text.say_site(from);
                text.say(" needs a yes or no, and ");
                text.say_id("observable", observable.0);
                text.say(" is declared with another type. Declare it as `CellValueType::Flag`, or name one that is.");
            }
            Self::ToggledObservableIsDerived { action, observable } => {
                text.say_id("action", action.0);
                text.say(" toggles ");
                text.say_id("observable", observable.0);
                text.say(
                    ", which is declared as derived by the app. What a user toggles is stored by the library: declare its `source` as \
                     `ObservableSource::ToggledByUser`, or do not toggle it.",
                );
            }
            Self::SettingIsNotAFlag { setting, from } => {
                text.say_site(from);
                text.say(" flips ");
                text.say_id("setting", setting.0);
                text.say(", which is declared with another type and so has no other side. Declare it as `SettingType::Flag`, or name one that is.");
            }
            Self::SettingRoleTaken { setting, by, role } => {
                text.say_id("setting", setting.0);
                text.say(" has the role `");
                text.say(name_of_setting_role(*role));
                text.say("`, which ");
                text.say_id("setting", by.0);
                text.say(" has already. A platform has one habit, and one setting stands for it: leave the other without a `role`.");
            }
            Self::SettingRoleDoesNotFit { setting, role } => {
                text.say_id("setting", setting.0);
                text.say(" has the role `");
                text.say(name_of_setting_role(*role));
                text.say(match role {
                    StandardSettingRole::FoldersBeforeFiles => "`, which is a yes or no, and is declared with another type. Declare it as `SettingType::Flag`",
                });
                text.say(", or leave it without a `role`.");
            }
            Self::HierarchyWithoutLocation { scene, collection } => {
                text.say_id("scene", scene.0);
                text.say(" browses ");
                text.say_id("collection", collection.0);
                text.say(
                    ", whose items contain items, and has no `location`. A platform that shows one level at a time would have no way to \
                     move between levels: add a `LocationPart`.",
                );
            }
            Self::EffectNotDefinedByRole { action, role } => {
                text.say_id("action", action.0);
                text.say(match role {
                    None => " has the effect `RoleDefined` and no standard role to define it. ",
                    Some(_) => " has the effect `RoleDefined`, and its standard role does not fix one. ",
                });
                text.say(
                    "Only Close, Quit, OpenRecent, SelectAll, Find and Help do. State what it does: `Performs`, `Presents`, `Toggles` or `TogglesSetting`.",
                );
            }
            Self::NoIdentifyingColumn { collection } => {
                text.say_id("collection", collection.0);
                text.say(
                    " has no identifying column, so nothing says which item is which or carries its icon. Give the column that names the \
                     item the standing `Identifying`.",
                );
            }
            Self::ExtraIdentifyingColumn { column } => {
                text.say_name(column);
                text.say(
                    " is identifying, and so is an earlier column. Exactly one can carry the icon and be matched by typing: give this one \
                     another standing.",
                );
            }
            Self::PhraseBreach { phrase, style, breach } => {
                text.say("the `");
                text.say(match style {
                    PhraseStyle::Title => "title_style",
                    PhraseStyle::Sentence => "sentence_style",
                });
                text.say("` of ");
                text.say_id("phrase", phrase.0);
                text.say(match breach {
                    PhraseBreach::NotWritten => " is empty. Write out both casings; neither is computed from the other.",
                    PhraseBreach::Ellipsis => " has an ellipsis. Remove it: each platform's plan adds one where its own rule asks for it.",
                    PhraseBreach::MnemonicMarker => {
                        " has a `&` or `_` directly before a letter or digit, which toolkits read as an access key. Remove it, and state \
                         the letter in `access_key`."
                    }
                    PhraseBreach::TrailingPunctuation => {
                        " ends in punctuation. A phrase is what something is called: remove it, or, if this is a sentence the user is \
                         told, declare it in `AppDefinition::messages`."
                    }
                    PhraseBreach::QuestionInOneCasing => {
                        " ends in a question mark, and the other casing does not. Write it in both: it is part of the question, not of \
                         the style."
                    }
                });
            }
            Self::QuestionUsedAsLabel { phrase, from } => {
                text.say_site(from);
                text.say(" is ");
                text.say_id("phrase", phrase.0);
                text.say(
                    ", which ends in a question mark. Only the `heading` of a question may: remove the mark, or name a phrase without one.",
                );
            }
            Self::MessageBreach { message, breach } => {
                text.say_id("message", message.0);
                text.say(match breach {
                    MessageBreach::NotWritten => " is empty. Write its `text`, in whole sentences.",
                    MessageBreach::LastSentenceOpen => {
                        " does not end in `.`, `!` or `?`. Write every sentence out, its full stop included: a platform that shows none \
                         there leaves it out."
                    }
                });
            }
            Self::DismissalIsDestructive { question, choice } => {
                text.say_id("question", question.0);
                text.say(" is dismissed to ");
                text.say_id("choice", choice.id);
                text.say(
                    ", which proceeds destructively. Closing a question must be the least destructive answer: name another choice in \
                     `if_dismissed`.",
                );
            }
            Self::ParamBoundTwice { action, param } => {
                text.say_id("action", action.0);
                text.say(" binds ");
                text.say_name(param);
                text.say(" more than once. A parameter's value comes from one place: remove all but one of the bindings.");
            }
            Self::ParamTakesSomethingElse { from, param, supplied } => {
                text.say_site(from);
                text.say(" supplies ");
                match supplied {
                    SuppliedValue::Entries => text.say("items of a collection"),
                    SuppliedValue::DroppedFiles => text.say("the files that were dropped"),
                    SuppliedValue::DropDestination => text.say("the folder dropped into"),
                    SuppliedValue::Setting(setting) => {
                        text.say("the value of ");
                        text.say_id("setting", setting.0);
                    }
                }
                text.say(" for ");
                text.say_name(param);
                text.say(match supplied {
                    SuppliedValue::Entries => ", which does not take items of that collection. Name a parameter of type `Entries` of it.",
                    SuppliedValue::DroppedFiles => {
                        ", which does not take several files. Name a parameter of type `ExistingFiles` with `many: true`."
                    }
                    SuppliedValue::DropDestination => ", which does not take a folder. Name a parameter of type `DestinationDirectory`.",
                    SuppliedValue::Setting(_) => {
                        ", which cannot take every value the setting can have. Give both the same type, with the same choices or bounds."
                    }
                });
            }
            Self::AnswersForEachOfOne { operation, param } => {
                text.say_id("operation", operation.0);
                text.say(" answers for each value of ");
                text.say_name(param);
                text.say(
                    ", which does not take several files. Name a parameter of type `ExistingFiles` with `many: true`, or say \
                     `OperationAnswers::AsOne`.",
                );
            }
            Self::AnswersForEachOfFiles { operation } => {
                text.say_id("operation", operation.0);
                text.say(
                    " can be done to files, each of which is answered for by itself, and it answers for each value of a parameter \
                     too: an answer for each of both has no form. Say `OperationAnswers::AsOne`, or `OperationTarget::Document`.",
                );
            }
            Self::DestroysInFiles { operation } => {
                text.say_id("operation", operation.0);
                text.say(
                    " is destructive and can be done to files that are not open: nobody could be told how much would be lost in \
                     them, and a script is never asked. Say `OperationTarget::Document`, or, if it destroys nothing, that it is \
                     `Benign`.",
                );
            }
            Self::OpensSeveralAndAnswersAsOne { action, param } => {
                text.say_id("action", action.0);
                text.say(" has the role Open, and each file given for ");
                text.say_name(param);
                text.say(
                    " becomes a document of its own; the operation does not say what became of each. Say `OperationAnswers::ForEach` \
                     of that parameter.",
                );
            }
            Self::VerbMissing { action, operation } => {
                text.say_id("action", action.0);
                text.say(" has a name of its own and asks for something, and ");
                text.say_id("operation", operation.0);
                text.say(
                    " has no `verb` for the button that finishes the asking. State on the operation what it does in one word, like \
                     \"Extract\".",
                );
            }
            Self::EverythingByDefaultDestroys { param } => {
                text.say_name(param);
                text.say(
                    " is `Everything` by default, and the operation is destructive: a script that forgot the parameter would destroy \
                     everything, and is never asked. Make it `Required`. An action may still bind `Everything`, since a person is asked.",
                );
            }
            Self::AbsentDoesNotFit { param } => {
                text.say_name(param);
                text.say(
                    " is `Absent` by default, and its type has a value for that already. Say `Fixed`: of a yes or no \
                     `ParamConstant::Flag(false)`, of entries `ParamConstant::Everything`. Or make it `Required`.",
                );
            }
            Self::AskedMayBeAbsent { action, param } => {
                text.say_id("action", action.0);
                text.say(" asks for ");
                text.say_name(param);
                text.say(
                    ", which may be absent, and no form can say \"none\" for its type yet: only for text and secrets, by an empty field. \
                     Do not ask for it, or give it another default.",
                );
            }
            Self::DescriptionHasArguments { param } => {
                text.say("what is said of leaving out ");
                text.say_name(param);
                text.say(
                    " has a `{…}` in it. It is read where there is nothing to put in its place: write a sentence that is true without.",
                );
            }
            Self::DetailWithoutSelection { scene, part } => {
                text.say_id("scene part", part.0);
                text.say(" of ");
                text.say_id("scene", scene.0);
                text.say(
                    " describes the selection, and a fact sheet scene has none: it is about one document. Say `DetailSubject::Document`.",
                );
            }
            Self::ColumnClaimDoesNotFit { column, claim } => {
                text.say_name(column);
                text.say(match claim {
                    ColumnClaim::SortsAsText => {
                        " is sorted as text, and its values are not text: 10 would come before 9. Say `ColumnSort::ByValue`, or \
                         `NotSortable`."
                    }
                    ColumnClaim::Summable => " is summable, and adding up values of its type means nothing. Remove `summable`.",
                });
            }
            Self::SettingOutsideApplication { setting, from } => {
                text.say_site(from);
                text.say(" is ");
                text.say_id("setting", setting.0);
                text.say(
                    ", and the class does not represent the application. A setting belongs to the user and not to a document or an item: \
                     move the property to the class that represents `AutomationSubject::Application`.",
                );
            }
            Self::ObservableOfAnotherScope { observable, from, scope, of } => {
                text.say_site(from);
                text.say(" is ");
                text.say_id("observable", observable.0);
                text.say(match scope {
                    ObservableScope::OfTheApp => ", which is declared `OfTheApp`, and the class represents ",
                    ObservableScope::OfADocument => ", which is declared `OfADocument`, and the class represents ",
                });
                text.say(match of {
                    AutomationSubject::Application => {
                        "the application, which cannot say whose value to read. Move the property to the class that represents the document."
                    }
                    AutomationSubject::Document(_) => {
                        "a document. Move the property to the class that represents `AutomationSubject::Application`, or declare the \
                         observable `OfADocument` if each document has its own."
                    }
                    AutomationSubject::Item(_) => {
                        "an item, of which no observable is true or false. Read a column or a fact, or move the property to the class of \
                         what the observable is about."
                    }
                });
            }
            Self::FactOutsideDocument { fact, from } => {
                text.say_site(from);
                text.say(" is ");
                text.say_name(fact);
                text.say(
                    ", and the class represents the application. A fact is a document's or an item's, and the application may have several \
                     documents open or none: move the property to the class that represents the document.",
                );
            }
            Self::WayOutNeedsADocument { part, action } => {
                text.say_id("scene part", part.0);
                text.say(" is shown where there is no document, and its `way_out` is ");
                text.say_id("action", action.0);
                text.say(
                    ", which can be used only where there is one: it would always be shut. Name an action that gets the user a document.",
                );
            }
            Self::OfferedWithoutItsDocument { action } => {
                text.say_id("action", action.0);
                text.say(
                    " does something to a document, and its `enabled` holds where there is none. Say `ActionAvailability::InADocument`, or \
                     `When` with an observable that is declared `OfADocument`. An observable of the app's that says \"a document is open\" \
                     would light the action in an empty window.",
                );
            }
            Self::NotDistinctForScripts { from } => {
                text.say_site(from);
                text.say(
                    " is already taken by an earlier one. Scripts, and the files compiled scripts are kept in, tell things apart by it: \
                     give this one another.",
                );
            }
            Self::ConstantDoesNotFit { from, constant, takes } => {
                text.say_site(from);
                match constant {
                    ParamConstant::Flag(_) => text.say(" is a yes or no"),
                    ParamConstant::Choice(choice) => {
                        text.say(" is ");
                        text.say_id("choice", choice.0);
                    }
                    ParamConstant::Number(number) => {
                        text.say(" is ");
                        text.say_number(*number);
                    }
                    ParamConstant::Text(_) => text.say(" is text"),
                    ParamConstant::Everything => text.say(" is `Everything`"),
                    ParamConstant::NoDirectoryChosen => text.say(" is `NoDirectoryChosen`"),
                }
                text.say(", and what stands there can only be ");
                match takes {
                    ConstantTaken::Flag => text.say("a yes or no"),
                    ConstantTaken::DeclaredChoice => text.say("one of the declared choices"),
                    ConstantTaken::Number { min, max } => {
                        text.say("a number from ");
                        text.say_number(*min);
                        text.say(" to ");
                        text.say_number(*max);
                    }
                    ConstantTaken::Text => text.say("text"),
                    ConstantTaken::Everything => text.say("`Everything`"),
                    ConstantTaken::NoDirectoryChosen => text.say("`NoDirectoryChosen`"),
                    ConstantTaken::Nothing => text.say("something known only at run time"),
                }
                text.say(". Change the constant, or the declared type.");
            }
        }
        text
    }

    /// Fails the build with this problem as the compiler's message.
    ///
    /// 0002 D10.5 takes it that "a const panic cannot compose a message". It
    /// cannot format one, but it can print a string that a `const fn` has
    /// assembled, so the compile error names the id too.
    #[track_caller]
    pub(crate) const fn panic_at_compile_time(&self) -> ! {
        const LONGEST: usize = 1024;
        const AND_THE_REST: &str = " (`cargo xtask plan --check` lists every problem of the definition.)";

        let mut text = self.text();
        text.say(AND_THE_REST);

        let mut message = [0u8; LONGEST];
        let mut length = 0;
        let mut index = 0;
        while index < text.count {
            let piece = text.pieces[index].as_bytes();
            let mut at = 0;
            while at < piece.len() && length < LONGEST {
                message[length] = piece[at];
                length += 1;
                at += 1;
            }
            index += 1;
        }

        match std::str::from_utf8(message.split_at(length).0) {
            Ok(message) => panic!("{}", message),
            // Only a message cut off inside a character ends here.
            Err(_) => panic!("the definition is ill-formed; `cargo xtask plan --check` says how"),
        }
    }
}

const fn name_of_setting_role(role: StandardSettingRole) -> &'static str {
    match role {
        StandardSettingRole::FoldersBeforeFiles => "FoldersBeforeFiles",
    }
}
