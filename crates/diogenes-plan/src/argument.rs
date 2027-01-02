//! Arguments: what a platform's words leave open, and which of them each place in a plan takes (0065).
//!
//! An argument is named for where its value comes from. Two values that can differ have two names, also on a platform where they
//! happen to be equal.
//!
//! The words of a plan are plain strings, `"{activity} “{worked_on}”"`. Which names may stand in such a text is not written in the
//! plan: a [`PlanTextSlot`] says it, one for each place that has words, and conformance check C21 holds the words to it
//! ([`argument_faults`]). Whoever fills the text is held to the same slot by a test of its own.

use std::fmt;

use crate::{PlanLabel, PlanLabelText, PlanMessage, PlanMessageText};

mod slots;

/// One row for each argument: its variant, its name, and what it is filled with.
macro_rules! arguments {
    ($($(#[$documentation:meta])* $variant:ident = $name:literal, $filled_with:literal;)+) => {
        /// A value that exists only at run time. A platform's words have its name in braces.
        ///
        /// What an app says in its own words, in a declared phrase or message, is not among them: such an argument has the name that
        /// the app gives it, and the app supplies its value (0015 D2.5).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum PlanArgument {
            $($(#[$documentation])* #[doc = ""] #[doc = concat!("`{", $name, "}`: ", $filled_with, ".")] $variant,)+
        }

        impl PlanArgument {
            /// Every one there is.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// Without braces: "worked_on".
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }

            /// For authors of rules, and the note to a translator: part of speech and meaning. It follows "`{worked_on}` is".
            pub const fn filled_with(self) -> &'static str {
                match self {
                    $(Self::$variant => $filled_with,)+
                }
            }
        }
    };
}

arguments! {
    /// It need not be open, and may have been closed since: fill it from the job or the refusal, never from a window. It is the name of
    /// the path that the request named, and the document's own if it named none (0068).
    WorkedOn = "worked_on", "the name of what an operation works on, or was to";
    /// The document's own name. What a job works on may be called otherwise in the same window (0068).
    Document = "document", "the name of an open document, as its window says it";
    /// Of a question about more than one the name is another.
    Item = "item", "the name of the one item that a question is about";
    /// Not the app's word for them.
    ItemCount = "item_count", "how many items, a number";

    /// Of a job that runs, or of one that has ended where a platform goes on calling it so.
    Activity = "activity", "what the operation is called while it runs, a phrase such as “Extracting”";
    /// Not computed from the activity (0057, 0059).
    Act = "act", "what the operation does, a bare verb such as “Extract”, which follows “Failed to” or “Could Not”";
    /// What the button says that goes on with a job.
    GoOn = "go_on", "what it is called to go on with this operation, a verb such as “Extract”";
    /// As its row calls it, whole.
    Job = "job", "what a job is called, such as “Extracting “a.zip””";
    /// One after another.
    Jobs = "jobs", "what each job that runs is called, one after another";
    /// As its windows call it.
    App = "app", "the name of the app";

    /// Of whatever a question, a line of a report or a refusal is about, a setting too (0060 section 4).
    Name = "name", "the name of the one thing that is spoken of: a file, a folder, or a setting";
    /// An item, or all that a job works on.
    Locked = "locked", "the name of what the password is for, an item or the whole of what is worked on";
    /// Not what a job writes into: that is the destination.
    Folder = "folder", "the name of a folder";
    /// Where what a job makes goes.
    Destination = "destination", "the name of the folder that a job writes into";
    /// Of the file that settings are kept in.
    File = "file", "the name of a file";
    /// The form of a name in which everything that cannot be seen is written out (0071).
    Parts = "parts", "a name with what is hidden in it written out, a list with commas";
    /// Not a count: it tells one character from another (0071).
    Number = "number", "the number of a character in Unicode, such as “U+200B”";

    /// It was made where the failure was, and is shown whole.
    Message = "message", "why something was not done, one sentence or more";
    /// It follows a colon.
    Because = "because", "why, a clause without a capital and without a full stop";
    /// In the system's own words.
    Error = "error", "what the system calls the error";

    /// Of whatever the text counts, in its own words.
    Count = "count", "how many, a number";
    /// Bytes, or folders.
    Done = "done", "how much is done, a size or a number";
    /// In the same unit as what is done; of a folder that a search shows in part, its files.
    Total = "total", "how much there is in all, a size or a number";
    /// Of a folder that a search shows in part (0061).
    Files = "files", "how many files of a folder are shown, a number";
    /// The others of that folder (0074).
    MoreFiles = "more_files", "how many files of a folder are not shown, a number with the sign for an addition, such as “+12”";
    /// Those that a job makes and its document does not list.
    Folders = "folders", "how many folders, a number";
    /// Bytes, or files and folders together.
    Needed = "needed", "how much room is wanted, a size or a number";
    /// In the same unit as what is needed.
    Free = "free", "how much room is left, a size or a number";
    /// Of one file.
    Size = "size", "the size of a file";
    /// Of one file.
    Modified = "modified", "when a file was last changed, a date and a time";
    /// The sign is the text's.
    Percent = "percent", "how much of a hundred, a number without a sign";
    /// How long something was waited for.
    Seconds = "seconds", "how many seconds, a number";
}

impl PlanArgument {
    /// The one that is called so, without braces.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|argument| argument.name() == name)
    }

    /// Whether `text` has it.
    pub fn is_in(self, text: &str) -> bool {
        text.contains(&self.to_string())
    }

    /// Whether it is an amount. `verify` lets nothing else stand in its place.
    pub const fn is_an_amount(self) -> bool {
        match self {
            Self::ItemCount
            | Self::Count
            | Self::Done
            | Self::Total
            | Self::Files
            | Self::MoreFiles
            | Self::Folders
            | Self::Needed
            | Self::Free
            | Self::Size
            | Self::Percent
            | Self::Seconds => true,
            Self::WorkedOn
            | Self::Document
            | Self::Item
            | Self::Activity
            | Self::Act
            | Self::GoOn
            | Self::Job
            | Self::Jobs
            | Self::App
            | Self::Name
            | Self::Locked
            | Self::Folder
            | Self::Destination
            | Self::File
            | Self::Parts
            | Self::Number
            | Self::Message
            | Self::Because
            | Self::Error
            | Self::Modified => false,
        }
    }
}

/// As it stands in a text: `{worked_on}`.
impl fmt::Display for PlanArgument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{{}}}", self.name())
    }
}

/// One place for words in a plan, and what whoever shows them puts in.
///
/// The slots are associated constants: those that mean the same on several platforms, and with the platform's name in front those
/// that only one has. They are here and not beside the rules, because a realiser is held to them as well and may not depend on an
/// idiom crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanTextSlot {
    /// "the title of a job that failed". A sentence about the text begins with it.
    pub what: &'static str,
    /// The text is wrong without these.
    pub needs: &'static [PlanArgument],
    /// Whoever shows it has these as well. The words may use them, unless another check says why not here.
    pub may_have: &'static [PlanArgument],
}

/// What is wrong with the arguments of one text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanArgumentProblem {
    /// This stands in the text, with its braces, and is no argument on any platform.
    Unknown(String),
    /// There is one, and whoever shows this text does not fill it.
    NotFilledHere(PlanArgument),
    /// The text does not say what it has to.
    Missing(PlanArgument),
}

impl fmt::Display for PlanArgumentProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(piece) => write!(f, "`{piece}` is no argument: a person would see the braces"),
            Self::NotFilledHere(argument) => write!(f, "nobody fills `{argument}` there"),
            Self::Missing(argument) => write!(f, "it has no `{argument}`, which is {}", argument.filled_with()),
        }
    }
}

impl PlanTextSlot {
    /// Nothing is put into it. Every text has this one that is given no other.
    pub const WORDS_ONLY: Self = Self { what: "a text that nothing is put into", needs: &[], may_have: &[] };

    /// It does not compile if an argument is in both lists, or twice in one.
    const fn new(what: &'static str, needs: &'static [PlanArgument], may_have: &'static [PlanArgument]) -> Self {
        let all = needs.len() + may_have.len();
        let mut first = 0;
        while first < all {
            let mut second = first + 1;
            while second < all {
                let (one, other) = (nth(needs, may_have, first), nth(needs, may_have, second));
                assert!(one as u8 != other as u8, "a slot has one argument twice");
                second += 1;
            }
            first += 1;
        }
        Self { what, needs, may_have }
    }

    /// Everything that it takes: first what it needs.
    pub fn takes(&self) -> impl Iterator<Item = PlanArgument> + use<> {
        self.needs.iter().chain(self.may_have).copied()
    }

    /// What is wrong with `text` in this place, each thing once: in the order of the text, and then what is not there.
    pub fn problems_of(&self, text: &str) -> Vec<PlanArgumentProblem> {
        let mut problems = Vec::new();
        for piece in pieces_in_braces(text) {
            let named = piece.strip_prefix('{').and_then(|piece| piece.strip_suffix('}')).and_then(PlanArgument::named);
            let problem = match named {
                None => PlanArgumentProblem::Unknown(piece.to_owned()),
                Some(argument) if !self.takes().any(|taken| taken == argument) => PlanArgumentProblem::NotFilledHere(argument),
                Some(_) => continue,
            };
            if !problems.contains(&problem) {
                problems.push(problem);
            }
        }
        let is_missing = |argument: &PlanArgument| !argument.is_in(text);
        problems.extend(self.needs.iter().copied().filter(is_missing).map(PlanArgumentProblem::Missing));
        problems
    }

    /// A text with each argument that it takes, for whoever fills it to be tried with: nothing in braces may be left.
    pub fn text_with_all(&self) -> String {
        self.takes().map(|argument| argument.to_string()).collect::<Vec<_>>().join(" and ")
    }

    /// The sentence of C21 about `text`, if it does not take the arguments of this slot.
    fn fault_of(&self, text: &str) -> Option<String> {
        let problems = self.problems_of(text);
        if problems.is_empty() {
            return None;
        }
        let mut says = format!("{} says “{text}”: {}", self.what, problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "));
        // What could stand there instead, if something does that may not.
        if problems.iter().any(|problem| !matches!(problem, PlanArgumentProblem::Missing(_))) {
            let takes = self.takes().map(|argument| format!("`{argument}`")).collect::<Vec<_>>();
            says += &match &takes[..] {
                [] => "; it takes no argument, and if one is filled there now, this place needs a `PlanTextSlot` that says so".to_owned(),
                _ => format!("; it may have {}", takes.join(", ")),
            };
        }
        Some(says)
    }
}

const fn nth(needs: &[PlanArgument], may_have: &[PlanArgument], index: usize) -> PlanArgument {
    if index < needs.len() { needs[index] } else { may_have[index - needs.len()] }
}

/// What stands in braces in `text`, and the braces. One that is not closed has the rest of the text after it, which is the name of nothing.
fn pieces_in_braces(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices('{').map(|(start, _)| &text[start..text[start..].find('}').map_or(text.len(), |end| start + end + 1)])
}

/// The labels, or the messages, of a plan, each with its slot.
#[derive(Debug)]
pub struct PlanSaid<'a, T>(Vec<(&'a T, &'static PlanTextSlot)>);

impl<T> Default for PlanSaid<'_, T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<'a, T> PlanSaid<'a, T> {
    /// As [`WORDS_ONLY`](PlanTextSlot::WORDS_ONLY): a text whose slot was forgotten fails as soon as it has an argument.
    pub fn push(&mut self, said: &'a T) {
        self.extend([said]);
    }

    /// The same of several.
    pub fn extend(&mut self, said: impl IntoIterator<Item = &'a T>) {
        self.with(&PlanTextSlot::WORDS_ONLY, said);
    }

    /// Of what has arguments, or may have.
    pub fn with(&mut self, slot: &'static PlanTextSlot, said: impl IntoIterator<Item = &'a T>) {
        self.0.extend(said.into_iter().map(|said| (said, slot)));
    }

    /// Without the slots.
    pub fn said(&self) -> impl Iterator<Item = &'a T> {
        self.0.iter().map(|(said, _)| *said)
    }

    /// Each with its slot.
    pub fn in_slots(&self) -> impl Iterator<Item = (&'a T, &'static PlanTextSlot)> {
        self.0.iter().copied()
    }
}

/// Conformance check C21 (0065 section 3): every text of the platform's own takes the arguments of its slot, all that it needs and no
/// other. One sentence for each text that does not, in the order of the plan.
///
/// The app's own words are not looked at: their arguments are the app's. Neither is a text without a word, of which each platform has a
/// check that says so.
pub fn argument_faults(labels: &PlanSaid<'_, PlanLabel>, messages: &PlanSaid<'_, PlanMessage>) -> Vec<String> {
    let of_labels = labels.in_slots().filter_map(|(label, slot)| match &label.text {
        PlanLabelText::Platform { text } => Some((text, slot)),
        PlanLabelText::Phrase { .. } => None,
    });
    let of_messages = messages.in_slots().filter_map(|(message, slot)| match &message.text {
        PlanMessageText::Platform { text } => Some((text, slot)),
        PlanMessageText::Declared(_) => None,
    });
    of_labels.chain(of_messages).filter(|(text, _)| !text.is_empty()).filter_map(|(text, slot)| slot.fault_of(text)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TITLE: PlanTextSlot = PlanTextSlot::new("the title of a job", &[PlanArgument::WorkedOn], &[PlanArgument::Activity]);

    /// Two with one name would be filled by whichever comes first.
    #[test]
    fn each_argument_is_found_by_its_name_alone() {
        for argument in PlanArgument::ALL {
            assert_eq!(PlanArgument::named(argument.name()), Some(*argument));
        }
        assert_eq!(PlanArgument::named("archive"), None);
    }

    #[test]
    fn each_fault_of_a_text_is_named_once() {
        let problems = |text| TITLE.problems_of(text).iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(problems("{activity} “{worked_on}”"), [""; 0]);
        assert_eq!(problems("“{worked_on}”"), [""; 0]);
        assert_eq!(problems("“{archive}”, {archive}"), ["`{archive}` is no argument: a person would see the braces", "it has no `{worked_on}`, which is the name of what an operation works on, or was to"]);
        assert_eq!(problems("{document}: “{worked_on}”"), ["nobody fills `{document}` there"]);
        assert_eq!(problems("{worked_on"), ["`{worked_on` is no argument: a person would see the braces", "it has no `{worked_on}`, which is the name of what an operation works on, or was to"]);
    }

    #[test]
    fn a_text_has_an_argument_if_it_is_in_braces() {
        assert!(PlanArgument::Count.is_in("{count} items"));
        assert!(!PlanArgument::Count.is_in("the count"));
        assert!(!PlanArgument::Item.is_in("{item_count} items"));
    }
}
