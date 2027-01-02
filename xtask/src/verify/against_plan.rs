//! A whole plan against the accessibility tree of the running app, without knowing the plan (0001 Deferred 1).
//!
//! The plan is read as a tree of nodes (`crate::plan::as_tree`), so whatever of it has words is found, a field that somebody adds tomorrow too.
//! Two questions are asked:
//!
//! 1. **Is what is planned there?** A *surface* is a node of the plan and the accessible that is to be it: a window, a menu, a dialog.
//!    Everything in the node that has words has to be in the accessible, with that name, one of the roles that the toolkit gives such a thing, in the
//!    plan's order, its keys where the toolkit tells them, and enabled exactly if its action is. ([`compare_surface`])
//! 2. **Is what is there planned?** Every name and description in every capture of every run has to be something that the plan says. What is not was
//!    made up by a realiser. ([`Sweep`])
//!
//! Where that takes something that the plan does not say, it is a [`SpecialCase`]: a row of a table, with its reason. The tables are all there is of
//! knowledge about a desktop in the comparison, and are in `against_plan_gnome` and `against_plan_kde`. Each row that was needed is counted and
//! printed; what they come to is in `docs/research/plan-against-accessibility.md`.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

use archiver_definition::ARCHIVER;
use diogenes_ui_model::{EmptyListCase, JobCircumstance};
use diogenes_plan::PlanArgument;

use super::accessibility::{AccessibleNode, read_applications};
use super::report::{ComparisonOutcome, VerifyReport};
use crate::plan::{PlanNode, PlanValue, in_a_word};
use crate::stage::repository_root;

// ---- what the plan says -------------------------------------------------------

/// Words with holes in them: "{count} items were left out".
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct WordPattern(Vec<PatternPiece>);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum PatternPiece {
    Words(String),
    /// The name of an argument, without its braces. A sentence of the engine's calls its own as it likes.
    Argument(String),
}

impl WordPattern {
    pub(super) fn read(text: &str) -> Self {
        let mut pieces = Vec::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{').and_then(|(before, after)| Some((before, after.split_once('}')?))) {
            if !before.is_empty() {
                pieces.push(PatternPiece::Words(plain(before)));
            }
            pieces.push(PatternPiece::Argument(after.0.to_owned()));
            rest = after.1;
        }
        if !rest.is_empty() {
            pieces.push(PatternPiece::Words(plain(rest)));
        }
        Self(pieces)
    }

    /// Whether it says something of its own. "{worked_on}" alone would allow anything.
    fn has_words(&self) -> bool {
        self.0.iter().any(|piece| match piece {
            PatternPiece::Words(words) => words.chars().any(char::is_alphabetic),
            // One of a few words that the plan has, and what the engine can say.
            PatternPiece::Argument(name) => matches!(PlanArgument::named(name), Some(PlanArgument::Activity | PlanArgument::Act | PlanArgument::Message)),
        })
    }

        pub(super) fn is(&self, text: &str, known: &KnownWords) -> bool {
        let text = plain(text);
        // Before every way of filling the holes is tried.
        let has_each = self.0.iter().all(|piece| matches!(piece, PatternPiece::Argument(_)) || matches!(piece, PatternPiece::Words(words) if text.contains(words.as_str())));
        has_each && matches(&self.0, &text, known)
    }

    /// The same with anything in any hole, in one pass: of the engine's texts there are thousands, and some are little but holes.
    fn may_be(&self, plain: &str) -> bool {
        let mut rest = plain;
        let mut is_after_a_hole = false;
        for (at, piece) in self.0.iter().enumerate() {
            match piece {
                PatternPiece::Argument(_) => is_after_a_hole = true,
                PatternPiece::Words(words) => {
                    let is_last = at + 1 == self.0.len();
                    let found = match (is_after_a_hole, is_last) {
                        (false, _) => rest.starts_with(words.as_str()).then_some(0),
                        (true, true) => rest.ends_with(words.as_str()).then(|| rest.len() - words.len()),
                        (true, false) => rest.find(words.as_str()),
                    };
                    let Some(found) = found else { return false };
                    rest = &rest[found + words.len()..];
                    is_after_a_hole = false;
                }
            }
        }
        is_after_a_hole || rest.is_empty()
    }

    /// Whether it is one of several texts in one label. A sentence that others follow has its full stop, whatever the plan says of it alone.
    pub(super) fn is_among(&self, text: &str, known: &KnownWords) -> bool {
        let texts = stand_together(text);
        // A message may be of several sentences itself.
        let runs = (0..texts.len()).flat_map(|from| (from + 1..=texts.len()).map(move |to| (from, to)));
        runs.into_iter().any(|(from, to)| {
            let run = texts[from..to].join(" ");
            self.is(&run, known) || run.strip_suffix('.').is_some_and(|run| self.is(run, known))
        })
    }
}

impl std::fmt::Display for WordPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.iter().try_for_each(|piece| match piece {
            PatternPiece::Words(words) => f.write_str(words),
            PatternPiece::Argument(name) => write!(f, "{{{name}}}"),
        })
    }
}

/// What some of the holes can hold.
#[derive(Debug, Default)]
pub(super) struct KnownWords {
    /// `{activity}`: those of the plan's jobs.
    activities: Vec<String>,
    /// `{act}`: the same jobs, as bare verbs (0057, 0059).
    acts: Vec<String>,
    /// `{message}`: whatever the crates which do the work can say, and the application's own half of the store: the text of each literal in
    /// their sources, sentence by sentence. A realiser that makes something up is in none of them.
    engine: Vec<WordPattern>,
    /// What the plan has, for where the engine leaves the end of a sentence to it.
    planned: Vec<WordPattern>,
    /// What was asked of the engine before: most texts are in most captures.
    asked: RefCell<BTreeMap<String, bool>>,
}

impl KnownWords {
    /// Whether it consists of sentences of the engine.
    fn is_of_the_engine(&self, text: &str) -> bool {
        if let Some(answer) = self.asked.borrow().get(text) {
            return *answer;
        }
        let sentences = stand_together(text);
        let is_one = |sentence: &String| {
            let is = |text: &str| self.engine.iter().any(|pattern| pattern.may_be(text) && self.may_end_so(pattern, text));
            // "A file could not be opened: Too many open files.", of which the system says the second half.
            is(sentence.trim_end_matches('.')) || sentence.split_once(": ").is_some_and(|(what, _)| is(what))
        };
        let answer = !sentences.is_empty() && (is_one(&plain(text)) || sentences.iter().all(is_one));
        self.asked.borrow_mut().insert(text.to_owned(), answer);
        answer
    }
}

/// The hole that a realiser fills, whose toolkit alone knows why something could not be saved.
const LEFT_TO_THE_REALISER: PlanArgument = PlanArgument::Because;

impl KnownWords {
    /// What a realiser puts into a sentence of the engine has to be the plan's, or the engine's too.
    fn may_end_so(&self, pattern: &WordPattern, text: &str) -> bool {
        let [.., PatternPiece::Words(before), PatternPiece::Argument(last)] = &pattern.0[..] else { return true };
        if PlanArgument::named(last) != Some(LEFT_TO_THE_REALISER) {
            return true;
        }
        let Some((_, because)) = text.split_once(before.as_str()) else { return true };
        self.planned.iter().any(|planned| planned.may_be(because.trim_end_matches('.'))) || self.engine.iter().any(|pattern| pattern.may_be(because))
    }
}

fn matches(pieces: &[PatternPiece], text: &str, known: &KnownWords) -> bool {
    match pieces.split_first() {
        None => text.is_empty(),
        Some((PatternPiece::Words(words), rest)) => text.strip_prefix(words.as_str()).is_some_and(|text| matches(rest, text, known)),
        Some((PatternPiece::Argument(name), rest)) => {
            let argument = PlanArgument::named(name);
            let ends = text.char_indices().map(|(at, character)| at + character.len_utf8());
            ends.into_iter().any(|end| fits(argument, &text[..end], known) && matches(rest, &text[end..], known))
        }
    }
}

/// A name that is none of these may be anything: an archive can be called so.
fn fits(argument: Option<PlanArgument>, value: &str, known: &KnownWords) -> bool {
    match argument {
        Some(PlanArgument::Activity) => known.activities.iter().any(|activity| activity == value),
        Some(PlanArgument::Act) => known.acts.iter().any(|act| act == value),
        Some(PlanArgument::Message) => known.is_of_the_engine(value),
        // "+12". The sign is the locale's, and may have a mark of direction on either side (docs/research/kde-idiom-rules.md).
        Some(PlanArgument::MoreFiles) => {
            let without_marks = |text| str::trim_start_matches(text, ['\u{61c}', '\u{200e}', '\u{200f}']);
            without_marks(value).strip_prefix('+').is_some_and(|number| without_marks(number).starts_with(char::is_numeric)) && value.len() < 24
        }
        // "4.2 MB", "150000".
        Some(amount) if amount.is_an_amount() => value.starts_with(|first: char| first.is_ascii_digit()) && value.len() < 24,
        _ => true,
    }
}

/// The kinds of white space that a toolkit or a formatter puts in place of a space, and how the dump writes a line break, as a space.
fn plain(text: &str) -> String {
    text.replace(['\u{a0}', '\u{202f}', '\n', '⏎'], " ")
}

/// The texts that stand together in one label: a line for each, or sentence after sentence. One alone if there are no others.
fn stand_together(text: &str) -> Vec<String> {
    let mut texts = Vec::new();
    for line in text.split('⏎').map(plain).filter(|line| !line.trim().is_empty()) {
        let mut sentence = String::new();
        for piece in line.split_inclusive(". ") {
            sentence.push_str(piece.trim_end());
            texts.push(std::mem::take(&mut sentence));
        }
    }
    texts
}

/// Something in the plan that has words.
#[derive(Debug, Clone)]
pub(super) struct PlannedText {
    /// Which kind of thing it is: the type and the field, `GnomeFactRowPlan.title`. The tables of a desktop go by it.
    pub kind: String,
    /// Which one: `windows[browser].header_bar.start[app.open].tooltip`.
    pub at: String,
    pub words: WordPattern,
    /// The action it invokes, as the desktop names it: `app.open`.
    pub invokes: Option<String>,
    /// How it is invoked from the keyboard.
    pub access_key: Option<char>,
    /// What the plan has it wait for: every `shown_when` around it.
    pub conditions: Vec<PlanValue>,
    /// It is there only while its action can be invoked: `when_disabled: Hidden`.
    pub goes_when_disabled: bool,
}

/// What is handed down from a node of the plan to what is in it.
#[derive(Debug, Clone, Default)]
struct PlaceInPlan {
    kind: String,
    at: String,
    invokes: Option<String>,
    conditions: Vec<PlanValue>,
    goes_when_disabled: bool,
}

/// A condition that stands for `initially_visible: false`.
pub(super) const ASKED_FOR: &str = "AskedFor";

/// An action of the plan, for the places that name one and have its words.
#[derive(Debug, Clone)]
pub(super) struct PlannedCommandText {
    pub words: WordPattern,
    pub access_key: Option<char>,
    /// As the accessibility tree tells them. `None`: it does not, or this does not know how.
    pub keys: Option<String>,
    /// As a person reads them.
    pub keys_in_words: Option<String>,
}

/// A plan, read for its words.
#[derive(Debug)]
pub(super) struct PlannedTexts {
    pub plan: PlanValue,
    /// By the name that [`command_named`](Self::command_named) gives a node.
    pub commands: BTreeMap<String, PlannedCommandText>,
    /// The name of the action that a node of the plan refers to, if it is a reference to one.
    pub command_named: fn(&PlanNode) -> Option<String>,
    pub known: KnownWords,
}

/// The crates without a widget in them, by how their names begin.
const WITHOUT_WIDGETS: &[&str] = &["crates/diogenes-archive", "crates/diogenes-backend-", "crates/diogenes-job", "crates/diogenes-store", "apps/archiver/core", "apps/archiver/definition"];

/// So many letters that a text is a sentence and not a name.
const LETTERS_OF_A_SENTENCE: usize = 12;

/// Read once: it is a second's work, and each run with a job asks.
fn said_without_widgets() -> Vec<WordPattern> {
    static SAID: OnceLock<Vec<WordPattern>> = OnceLock::new();
    SAID.get_or_init(read_what_is_said_without_widgets).clone()
}

fn read_what_is_said_without_widgets() -> Vec<WordPattern> {
    fn literals(tokens: proc_macro2::TokenStream, found: &mut Vec<WordPattern>) {
        for token in tokens {
            match token {
                proc_macro2::TokenTree::Group(group) => literals(group.stream(), found),
                proc_macro2::TokenTree::Literal(literal) => {
                    if let Ok(syn::Lit::Str(text)) = syn::parse_str::<syn::Lit>(&literal.to_string()) {
                        // Line by line, and each sentence of a line: "Try again." alone says too little to be known by.
                        let text = text.value().replace('\n', "⏎");
                        let lines = text.split('⏎').map(plain);
                        for sentence in stand_together(&text).into_iter().chain(lines) {
                            let pattern = WordPattern::read(sentence.trim().trim_end_matches('.'));
                            let letters: usize = pattern.0.iter().map(|piece| if let PatternPiece::Words(words) = piece { words.chars().filter(|letter| letter.is_alphabetic()).count() } else { 0 }).sum();
                            if letters >= LETTERS_OF_A_SENTENCE {
                                found.push(pattern);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    fn sources(directory: &Path, found: &mut Vec<WordPattern>) {
        for path in std::fs::read_dir(directory).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                sources(&path, found);
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && let Ok(text) = std::fs::read_to_string(&path)
                && let Ok(tokens) = text.parse()
            {
                literals(tokens, found);
            }
        }
    }
    let mut found = Vec::new();
    for beginning in WITHOUT_WIDGETS {
        let (parent, name) = beginning.rsplit_once('/').expect("each is in a folder");
        for directory in std::fs::read_dir(repository_root().join(parent)).into_iter().flatten().flatten().filter(|entry| entry.file_name().to_string_lossy().starts_with(name)) {
            sources(&directory.path().join("src"), &mut found);
        }
    }
    found.sort();
    found.dedup();
    found
}

impl PlannedTexts {
    pub(super) fn new(plan: PlanValue, commands: BTreeMap<String, PlannedCommandText>, command_named: fn(&PlanNode) -> Option<String>) -> Self {
        let mut planned = Vec::new();
        plan.every_node(&mut |node| planned.extend(node.words(&ARCHIVER).map(|(words, _)| WordPattern::read(words.trim_end_matches('.'))).filter(WordPattern::has_words)));
        let every = |field: &str| {
            let mut found = Vec::new();
            plan.every_node(&mut |node| found.extend(node.field(field).and_then(PlanValue::as_node).and_then(|label| label.words(&ARCHIVER)).map(|(words, _)| words)));
            found.sort();
            found.dedup();
            found
        };
        let [activities, acts] = ["activity", "act"].map(every);
        Self { plan, commands, command_named, known: KnownWords { activities, acts, engine: said_without_widgets(), planned, asked: RefCell::default() } }
    }

    /// Everything with words in the whole plan, in its order.
    pub(super) fn all(&self) -> Vec<PlannedText> {
        let mut found = Vec::new();
        if let PlanValue::Node(plan) = &self.plan {
            plan.fields.iter().for_each(|(field, value)| self.collect(value, PlaceInPlan { kind: format!("{}.{field}", plan.type_name), at: field.clone(), ..PlaceInPlan::default() }, &mut found));
        }
        found
    }

    /// Everything with words in a piece of it: `windows[browser].header_bar`.
    pub(super) fn under(&self, at: &str) -> Vec<PlannedText> {
        self.all().into_iter().filter(|text| text.at.strip_prefix(at).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))).collect()
    }

    fn collect(&self, value: &PlanValue, place: PlaceInPlan, found: &mut Vec<PlannedText>) {
        match value {
            PlanValue::Node(node) => {
                let words = node.words(&ARCHIVER).map(|(words, access_key)| (WordPattern::read(&words), access_key, place.invokes.clone()));
                // One that is in no list of actions is `plan --check`'s to find.
                let of_a_command = || (self.command_named)(node).map(|name| self.commands.get(&name).map(|command| (command.words.clone(), command.access_key, Some(name))));
                match words.map(Some).or_else(of_a_command) {
                    Some(Some((words, access_key, invokes))) => {
                        let PlaceInPlan { kind, at, conditions, goes_when_disabled, .. } = place;
                        found.push(PlannedText { kind, at, words, invokes, access_key, conditions, goes_when_disabled });
                    }
                    Some(None) => {}
                    None => self.collect_fields(node, &place, found),
                }
            }
            PlanValue::List(values) => {
                for (index, value) in values.iter().enumerate() {
                    let which = value.as_node().and_then(|node| self.which(node)).unwrap_or_else(|| index.to_string());
                    self.collect(value, PlaceInPlan { at: format!("{}[{which}]", place.at), ..place.clone() }, found);
                }
            }
            _ => {}
        }
    }

    fn collect_fields(&self, node: &PlanNode, place: &PlaceInPlan, found: &mut Vec<PlannedText>) {
        let of = match &node.variant {
            Some(variant) => format!("{}::{variant}", node.type_name),
            None => node.type_name.clone(),
        };
        let mut conditions = place.conditions.clone();
        conditions.extend(node.field("shown_when").cloned());
        if node.field("initially_visible") == Some(&PlanValue::Literal("false".to_owned())) {
            conditions.push(PlanValue::Word(ASKED_FOR.to_owned()));
        }
        let invokes = node.fields.iter().find_map(|(_, value)| self.names_a_command(value));
        let goes_when_disabled = node.field("when_disabled") == Some(&PlanValue::Word("Hidden".to_owned()));
        for (field, value) in node.fields.iter().filter(|(field, _)| field != "because") {
            // `Told(PlanLabel { … })`: that it is told says nothing of what it is.
            // `StatusPage(GnomeStatusPagePlan { … })`: what is inside says what it is.
            let (kind, at) = if node.type_name == "PlanTold" { (place.kind.clone(), place.at.clone()) } else if field.is_empty() { (of.clone(), place.at.clone()) } else { (format!("{of}.{field}"), format!("{}.{field}", place.at)) };
            self.collect(value, PlaceInPlan { kind, at, invokes: invokes.clone(), conditions: conditions.clone(), goes_when_disabled }, found);
        }
    }

    /// What a job's line tells of these, by the order that is printed in the plan: the first that is not passed over and holds. `None`: nothing.
    ///
    /// A few lines of its own, and not `PlanJobLineOrder::told`: what is wrong there is to be seen here.
    pub(super) fn told_of_a_job(&self, order: &str, holds: &[JobCircumstance]) -> Result<Option<String>, String> {
        let holds: Vec<String> = holds.iter().map(|circumstance| format!("{circumstance:?}")).collect();
        for (circumstance, answer) in self.steps_of(order)? {
            match answer.as_str() {
                "PassedOver" => {}
                _ if !holds.contains(&circumstance) => {}
                "Told" => return Ok(Some(circumstance)),
                "Silent" => return Ok(None),
                other => return Err(format!("the plan's `{order}` answers `{circumstance}` with `{other}`, which this cannot read")),
            }
        }
        Ok(None)
    }

    /// Each step of the order, and its answer.
    fn steps_of(&self, order: &str) -> Result<Vec<(String, String)>, String> {
        let at = order.split('.').try_fold(&self.plan, |value, field| value.as_node()?.field(field));
        let Some(PlanValue::List(steps)) = at else { return Err(format!("the plan has no list `{order}`")) };
        let word = |step: &PlanValue, field| match step.as_node().and_then(|step| step.field(field)) {
            Some(PlanValue::Word(word)) => Ok(word.clone()),
            other => Err(format!("a step of the plan's `{order}` has {other:?} for its `{field}`")),
        };
        steps.iter().map(|step| Ok((word(step, "circumstance")?, word(step, "answer")?))).collect()
    }

    /// Which one of a list it is, if it can be said better than by counting.
    fn which(&self, node: &PlanNode) -> Option<String> {
        // `Item(GnomeMenuItem { … })`: what is inside says which it is.
        if let (Some(_), [(field, PlanValue::Node(inner))]) = (&node.variant, node.fields.as_slice())
            && field.is_empty()
            && inner.variant.is_none()
        {
            return self.which(inner).or_else(|| (self.command_named)(node));
        }
        let first = node.fields.first().map(|(_, value)| value);
        in_a_word(node, &ARCHIVER).or_else(|| node.fields.iter().find_map(|(_, value)| self.names_a_command(value))).or_else(|| match first {
            Some(PlanValue::Word(word)) => Some(word.clone()),
            _ => None,
        })
    }

    /// The action that a field names: by itself, or in a variant that says what kind of control has it.
    fn names_a_command(&self, value: &PlanValue) -> Option<String> {
        let node = value.as_node()?;
        (self.command_named)(node).or_else(|| node.fields.iter().filter(|_| node.variant.is_some()).find_map(|(_, value)| self.names_a_command(value)))
    }
}

// ---- what the plan does not say -----------------------------------------------

/// Why the comparison has to know something that no plan has. Each is a row of a table, and is printed with how often it was needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum SpecialCaseKind {
    /// The toolkit words or names something otherwise than it was told, or not at all.
    ToolkitChangesIt,
    /// The toolkit or the desktop has words of its own there.
    WordsOfTheToolkit,
    /// What stands there comes from the archive, the system or the engine at run time.
    WordsOfTheData,
    /// When it shows is said in the documentation of the plan's type, which only a person can read.
    OnlyInProse,
    /// What a person can do with a pointer and not with keys, though the plan is followed.
    NeedsAPointer,
    /// The realiser does something else than the plan. No excuse: it is here so that nothing new hides behind it, and goes when that is mended.
    #[expect(dead_code, reason = "none is known now, and the next one goes here")]
    KnownFault,
}

impl SpecialCaseKind {
    fn heading(self) -> &'static str {
        match self {
            Self::ToolkitChangesIt => "the toolkit tells it otherwise than it was told it",
            Self::WordsOfTheToolkit => "the toolkit's own words",
            Self::WordsOfTheData => "what comes at run time",
            Self::OnlyInProse => "when it shows is said in the plan's documentation, and not in the plan",
            Self::NeedsAPointer => "what still needs a pointer",
            Self::KnownFault => "KNOWN FAULTS: the realiser does something else than the plan",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct SpecialCase {
    pub name: &'static str,
    pub kind: SpecialCaseKind,
    pub because: &'static str,
}

/// Words on the screen that the plan does not have, and which they are.
#[derive(Debug, Clone, Copy)]
pub(super) struct UnplannedWords {
    pub case: SpecialCase,
    pub are: fn(&SeenText<'_>) -> bool,
}

/// How a kind of text of the plan is in the tree.
#[derive(Debug, Clone, Copy)]
pub(super) struct ShownAs {
    /// `GnomeFactRowPlan.title`; or, without a capital, a piece of where in the plan it is: `[JobsButton]`. The first row that fits counts.
    pub kind: &'static str,
    /// The roles that the toolkit gives it. None: it is in no tree, and `when` says why.
    pub roles: &'static [&'static str],
    pub when: Presence,
}

impl ShownAs {
    pub(super) fn is_of(&self, text: &PlannedText) -> bool {
        self.kind == text.kind || (!self.kind.starts_with(char::is_uppercase) && text.at.contains(self.kind))
    }
}

/// Whether something of the plan is to be there.
#[derive(Debug, Clone, Copy)]
pub(super) enum Presence {
    /// Whenever what it is part of is.
    Always,
    /// In that situation, and in no other. The reason is a special case.
    When(&'static str, fn(&Situation) -> bool),
    /// Only something that this does not know decides it. If it is there it is compared, and if not, nothing is said.
    Perhaps(&'static str),
    /// It is what a job's line says of this, and there exactly if the plan's own order has the line tell that ([`PlannedTexts::told_of_a_job`]).
    /// Where several texts are for one, as for three kinds of queue, one of them is there. Beside no job it is compared if it is there.
    InAJobsLine(JobCircumstance),
    /// Another node of the plan has the words, or they are for something else than a screen.
    InOtherWords,
    /// It is on the screen, and the toolkit does not tell the tree of it. The reason is a special case.
    NotInTheTree(&'static str),
}

/// A whole piece of the plan that is there only at times, which is said in prose.
#[derive(Debug, Clone, Copy)]
pub(super) struct PlaceShown {
    /// A piece of where it is in the plan: `parts[details]`.
    pub at: &'static str,
    pub because: &'static str,
    pub holds: fn(&Situation) -> bool,
}

/// What is known of the moment that is looked at, beside the plan.
#[derive(Debug, Clone, Default)]
pub(super) struct Situation {
    pub has_document: bool,
    /// The window's, in the pixels of the plan.
    pub width: u32,
    /// How many rows are selected.
    pub selected: usize,
    pub searches: bool,
    /// Which parts of a divided list of finds have rows: `near`, `elsewhere`. Empty where it is not divided.
    pub found: &'static [&'static str],
    /// Why the list has no rows, if it has none: what the scenario has brought about, and never what the app says.
    pub empty: Option<EmptyListCase>,
    /// What is true of the job whose row is looked at, likewise: "queued, then told to stop". Empty where there is no such row.
    pub job: &'static [JobCircumstance],
    pub has_jobs: bool,
    /// Beside the list.
    pub has_pane: bool,
    pub every_column: bool,
    /// The menu "Sort" of the primary menu is open, in place of that.
    pub has_submenu: bool,
    /// The dialog in which columns are chosen is what is looked at.
    pub chooses_columns: bool,
    /// The parts that the document has occasion for: `in-doubt`.
    pub notices: &'static [&'static str],
}

/// The tables of one desktop.
#[derive(Debug)]
pub(super) struct DesktopTables {
    pub shown_as: &'static [ShownAs],
    pub places: &'static [PlaceShown],
    /// Whether one of the plan's own conditions holds.
    pub holds: fn(&PlanValue, &Situation) -> bool,
    pub unplanned: &'static [UnplannedWords],
    /// Where in the plan is what a job's line tells first: a list of `PlanJobLineStep`.
    pub job_line: &'static str,
    /// Where in the plan is what a job's row can have.
    pub job_row: &'static [&'static str],
    /// Labels in a job's row that say nothing which the store knows of.
    pub of_the_bar: &'static [&'static str],
    /// Lists that the plan counts from the other side: `end` of a header bar.
    pub from_the_end: &'static [&'static str],
    /// How a toolkit words what the plan has as `{0}`, if it does not say it as it is: KDE's "Destination:" for "Destination".
    pub reworded: &'static [Rewording],
    /// Where one thing of the plan stands in for another.
    pub instead: &'static [InPlaceOf],
    /// Roles that tell by which keys their action is invoked.
    pub tells_keys: &'static [&'static str],
    /// If the toolkit tells of one way only, the action's keys before the access key.
    pub one_key: Option<SpecialCase>,
    /// Kinds of thing beside which the keys stand as words: a list of shortcuts.
    pub has_keys_beside_it: &'static [&'static str],
    /// Lists of the plan whose order is not that of the screen: `parts`.
    pub in_no_order: &'static [&'static str],
    /// That a label may have several texts of the plan, and where.
    pub together: Together,
    /// What tells an accessible by its access key if it has no name.
    pub nameless: Option<Nameless>,
    /// Where something says what the engine has said: why it failed, and what can be done.
    pub of_the_engine: SpecialCase,
    /// Kinds of thing that Tab should lead to, since a person can do something with them, and why it does not where that is known.
    pub by_tab: &'static [ReachedByTab],
    /// What no key does in a window with a list, for whoever reads this.
    pub needs_a_pointer: SpecialCase,
    /// Roles that a person can do something with, so that one that nothing planned accounts for is a control too many.
    pub controls: &'static [&'static str],
}

/// A way in which a toolkit changes the words it was given.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rewording {
    pub case: SpecialCase,
    /// Where: the role of the accessible.
    pub roles: &'static [&'static str],
    /// Of which kinds of thing. All, if it says none.
    pub of: &'static [&'static str],
    pub change: fn(&str) -> String,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ReachedByTab {
    pub kind: &'static str,
    /// Why it does not, where that is known.
    pub passed_by: Option<SpecialCase>,
}

/// A stop of the keyboard on its way through a window (`tab-walk.py`).
#[derive(Debug, Clone, serde::Deserialize)]
pub(super) struct TabStop {
    pub role: String,
    pub name: String,
}

/// Two texts of which only one is there at a time.
#[derive(Debug, Clone, Copy)]
pub(super) struct InPlaceOf {
    pub kind: &'static str,
    pub instead: &'static [&'static str],
    pub because: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Together {
    pub case: SpecialCase,
    pub roles: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Nameless {
    pub case: SpecialCase,
    pub roles: &'static [&'static str],
}

/// Which special cases were needed, and how often.
#[derive(Debug, Default)]
pub(super) struct SpecialCasesMet {
    /// By their reason, which several kinds of thing may have in common.
    times: RefCell<BTreeMap<&'static str, usize>>,
    /// Where in the plan the things were that a surface had.
    found: RefCell<BTreeSet<String>>,
}

impl SpecialCasesMet {
    fn met(&self, case: &SpecialCase) {
        self.count(case.because);
    }

    fn count(&self, because: &'static str) {
        *self.times.borrow_mut().entry(because).or_default() += 1;
    }

    /// The table, as it is printed. One reason is one special case, for however many kinds of thing it holds.
    pub(super) fn table(&self, tables: &DesktopTables) -> Vec<String> {
        let times = self.times.borrow();
        let mut known: Vec<(SpecialCase, usize)> = Vec::new();
        for case in tables.cases() {
            match known.iter_mut().find(|(other, _)| other.because == case.because) {
                Some((_, others)) => *others += 1,
                None => known.push((case, 0)),
            }
        }
        let kinds: BTreeSet<SpecialCaseKind> = known.iter().map(|(case, _)| case.kind).collect();
        let counts: Vec<String> = kinds.iter().map(|kind| format!("{} {kind:?}", known.iter().filter(|(case, _)| case.kind == *kind).count())).collect();
        let mut lines = vec![format!("Special cases of the comparison with the whole plan: {} ({}), and {} kinds of thing with the role that the toolkit gives each. How often each was needed:", known.len(), counts.join(", "), tables.shown_as.len())];
        let mut last = None;
        for (case, others) in known {
            if last != Some(case.kind) {
                lines.push(format!("  {}", case.kind.heading()));
                last = Some(case.kind);
            }
            let others = if others == 0 { String::new() } else { format!(" (and {others} more)") };
            lines.push(format!("  {:>6}  {}{others}: {}", times.get(case.because).copied().unwrap_or_default(), case.name, case.because));
        }
        lines
    }
}

impl DesktopTables {
    pub(super) fn shown_as(&self, text: &PlannedText) -> Option<&'static ShownAs> {
        self.shown_as.iter().find(|shown| shown.is_of(text))
    }

    /// Every special case there is, those of a kind together.
    pub(super) fn cases(&self) -> Vec<SpecialCase> {
        let in_prose = self.shown_as.iter().filter_map(|shown| match shown.when {
            Presence::When(because, _) | Presence::Perhaps(because) => Some(SpecialCase { name: shown.kind, kind: SpecialCaseKind::OnlyInProse, because }),
            Presence::NotInTheTree(because) => Some(SpecialCase { name: shown.kind, kind: SpecialCaseKind::ToolkitChangesIt, because }),
            Presence::Always | Presence::InAJobsLine(_) | Presence::InOtherWords => None,
        });
        let places = self.places.iter().map(|place| SpecialCase { name: place.at, kind: SpecialCaseKind::OnlyInProse, because: place.because });
        let instead = self.instead.iter().map(|one| SpecialCase { name: one.kind, kind: SpecialCaseKind::OnlyInProse, because: one.because });
        let of_the_toolkit = self.reworded.iter().map(|rewording| rewording.case).chain(self.nameless.map(|nameless| nameless.case)).chain([self.together.case, self.of_the_engine, self.needs_a_pointer]).chain(self.one_key).chain(self.by_tab.iter().filter_map(|reached| reached.passed_by));
        let mut cases: Vec<SpecialCase> = self.unplanned.iter().map(|words| words.case).chain(of_the_toolkit).chain(in_prose).chain(places).chain(instead).collect();
        cases.sort_by_key(|case| case.kind);
        cases
    }
}

// ---- 1. is what is planned there? ---------------------------------------------

/// What a comparison with the plan needs, on either desktop.
#[derive(Debug)]
pub(super) struct AgainstPlan<'a> {
    pub texts: &'a PlannedTexts,
    pub tables: &'static DesktopTables,
    pub met: &'a SpecialCasesMet,
}

/// A piece of the plan and what should be it.
#[derive(Debug)]
pub(super) struct Surface<'a> {
    pub planned: Vec<PlannedText>,
    pub root: &'a AccessibleNode,
    /// It is in the tree and not on the screen, as the menus of Qt are before anybody has opened them.
    pub is_hidden: bool,
    pub situation: &'a Situation,
    /// Whether each action is enabled at this moment, by what the bus says. The plan does not have it: the state decides.
    pub enabled: &'a BTreeMap<String, bool>,
}

impl AgainstPlan<'_> {
    pub(super) fn compare_surface(&self, surface: &Surface<'_>) -> ComparisonOutcome {
        let mut differences = Vec::new();
        let there: Vec<(&AccessibleNode, bool)> = showing(surface.root, surface.is_hidden);
        let mut claimed: BTreeSet<usize> = BTreeSet::new();
        let mut agreed = 0;
        // For each list of the plan, where the last thing of it was.
        let mut last_in: BTreeMap<String, (usize, String)> = BTreeMap::new();
        let mut absent = Vec::new();
        // What the line of the job has to say, and whether it does. By the plan alone: the app is not asked what is true of its job.
        let told = match surface.situation.job {
            [] => None,
            job => match self.texts.told_of_a_job(self.tables.job_line, job) {
                Ok(told) => told,
                Err(problem) => {
                    differences.push(problem);
                    None
                }
            },
        };
        let (mut line, mut is_told) = (Vec::new(), false);

        for text in &surface.planned {
            let Some(shown) = self.tables.shown_as(text) else {
                differences.push(format!("the plan has `{}` (“{}”), and verify does not know what a `{}` is in the tree: it wants a row in SHOWN_AS", text.at, text.words, text.kind));
                continue;
            };
            match shown.when {
                Presence::InOtherWords => continue,
                Presence::NotInTheTree(because) => {
                    self.met.count(because);
                    continue;
                }
                _ => {}
            }
            let is_of_the_line = match shown.when {
                Presence::InAJobsLine(circumstance) if !surface.situation.job.is_empty() => {
                    if told.as_deref() != Some(&*format!("{circumstance:?}")) {
                        absent.push((text, shown));
                        continue;
                    }
                    true
                }
                _ => false,
            };
            if !self.should_be_there(text, shown, surface.situation, surface.enabled) {
                absent.push((text, shown));
                continue;
            }
            let has_words = |node: &AccessibleNode| self.says(text, node);
            let candidate = |claimed: &BTreeSet<usize>| there.iter().enumerate().find(|(at, (node, _))| (!claimed.contains(at) || self.is_one_of_several(text, node)) && shown.roles.contains(&node.role.as_str()) && has_words(node)).map(|(at, (node, _))| (at, *node));
            let Some((at, node)) = candidate(&claimed) else {
                let has_in_place = |one: &&InPlaceOf| {
                    let others = surface.planned.iter().filter(|other| one.instead.contains(&other.kind.as_str()));
                    others.into_iter().any(|other| there.iter().any(|(node, _)| shown.roles.contains(&node.role.as_str()) && self.says(other, node)))
                };
                if let Some(one) = self.tables.instead.iter().filter(|one| one.kind == text.kind).find(has_in_place) {
                    self.met.count(one.because);
                    continue;
                }
                if let Presence::Perhaps(because) = shown.when {
                    self.met.count(because);
                    continue;
                }
                if matches!(shown.when, Presence::InAJobsLine(_)) {
                    line.push(format!("“{}”", text.words));
                    continue;
                }
                let otherwise: Vec<String> = there.iter().filter(|(node, _)| has_words(node)).map(|(node, _)| format!("a {}", node.role)).collect();
                differences.push(match otherwise.is_empty() {
                    true => format!("the plan has `{}`: a {} “{}”; the tree has nothing that says so", text.at, shown.roles.join(" or "), text.words),
                    false => format!("the plan has `{}`: a {} “{}”; the tree has it as {}, or once too seldom", text.at, shown.roles.join(" or "), text.words, otherwise.join(", ")),
                });
                continue;
            };
            claimed.insert(at);
            is_told |= is_of_the_line;
            self.met.found.borrow_mut().insert(text.at.clone());
            agreed += 1;
            differences.extend(self.differences_in_state(text, node, there[at].1, surface.enabled));
            if self.tables.has_keys_beside_it.contains(&text.kind.as_str())
                && let Some(keys) = text.invokes.as_ref().and_then(|action| self.texts.commands.get(action)).and_then(|command| command.keys_in_words.as_ref())
            {
                let row = surface.root.walk().filter(|row| row.role == "list item").find(|row| row.walk().any(|below| std::ptr::eq(below, node)));
                if !row.is_some_and(|row| row.walk().any(|beside| beside.name == *keys)) {
                    differences.push(format!("the plan has `{}` invoked by {keys}, and that does not stand beside it", text.at));
                }
            }

            // Each list that it is in: `sections` and `items` of `sections[0].items[1].command`.
            for (end, _) in text.at.match_indices(']') {
                let which = &text.at[..=end];
                let Some(start) = opening_of(which) else { continue };
                let list = &which[..start];
                if self.tables.in_no_order.contains(&field_of(list)) {
                    continue;
                }
                match last_in.get(list) {
                    Some((last, of)) if of != which && (at < *last) != self.tables.from_the_end.contains(&field_of(list)) => {
                        differences.push(format!("the plan has `{which}` after `{of}`, and the tree has them the other way round"));
                    }
                    _ => {}
                }
                last_in.insert(list.to_owned(), (at, which.to_owned()));
            }
        }
        if let Some(told) = told.filter(|_| !is_told) {
            differences.push(format!("by the plan's order the line of a job of which {:?} are true tells `{told}`: {}; the row has nothing that says so", surface.situation.job, if line.is_empty() { "and the plan has no words for that".to_owned() } else { line.join(" or ") }));
        }
        for (text, shown) in absent {
            let is_there = there.iter().enumerate().any(|(at, (node, _))| !claimed.contains(&at) && shown.roles.contains(&node.role.as_str()) && self.says(text, node));
            if is_there {
                differences.push(format!("`{}` (“{}”) is there, and by the plan's documentation it should not be at this moment", text.at, text.words));
            }
        }
        differences.extend(self.controls_too_many(surface, &there, &claimed));
        if differences.is_empty() && agreed == 0 {
            // About half of what a plan has may be absent for a reason. If all of it is, then this was no comparison, or it was looked for in the wrong place.
            return ComparisonOutcome::NotChecked(format!("nothing that the plan has there was found, and each of {} things may be absent for some reason: so nothing was compared", surface.planned.len()));
        }
        ComparisonOutcome::of(differences, || format!("each of {agreed} things of the plan is there, as what the plan has it, in its order, and enabled as its action is; and no control is there that is not planned"))
    }

    /// The row of one job against what the plan has for a job of which this is true: what `job` says is what the scenario has done to it.
    pub(super) fn compare_job_row(&self, row: &AccessibleNode, job: &'static [JobCircumstance]) -> ComparisonOutcome {
        let planned = self.texts.all().into_iter().filter(|text| self.tables.job_row.iter().any(|at| text.at == *at || text.at.strip_prefix(at).is_some_and(|rest| rest.starts_with('.')))).collect();
        let situation = Situation { job, ..Situation::default() };
        match self.compare_surface(&Surface { planned, root: row, is_hidden: false, situation: &situation, enabled: &BTreeMap::new() }) {
            ComparisonOutcome::Pass(_) => {
                let told = self.texts.told_of_a_job(self.tables.job_line, job).ok().flatten();
                let says: Vec<&str> = row.walk().filter(|node| node.role == "label" && node.is_showing() && !node.name.is_empty()).map(|node| node.name.as_str()).collect();
                ComparisonOutcome::Pass(format!("of a job of which {job:?} are true it tells {}: {says:?}", told.as_deref().unwrap_or("nothing")))
            }
            other => other,
        }
    }

    /// By what the plan says itself first, and then by what only its documentation does.
    fn should_be_there(&self, text: &PlannedText, shown: &ShownAs, situation: &Situation, enabled: &BTreeMap<String, bool>) -> bool {
        let has_gone = text.goes_when_disabled && text.invokes.as_ref().is_some_and(|action| enabled.get(action) == Some(&false));
        let waits = text.conditions.iter().any(|condition| !(self.tables.holds)(condition, situation));
        let mut is_there = !has_gone && !waits;
        for place in self.tables.places.iter().filter(|place| text.at.contains(place.at)) {
            self.met.count(place.because);
            is_there &= (place.holds)(situation);
        }
        if let Presence::When(because, holds) = shown.when {
            self.met.count(because);
            is_there &= holds(situation);
        }
        is_there
    }

    /// Whether Tab leads to everything in the window that a person can do something with.
    pub(super) fn compare_tab_stops(&self, planned: &[PlannedText], situation: &Situation, enabled: &BTreeMap<String, bool>, stops: &[TabStop]) -> ComparisonOutcome {
        let mut differences = Vec::new();
        let mut reached = Vec::new();
        if situation.has_document {
            self.met.met(&self.tables.needs_a_pointer);
        }
        // Two buttons of one name are two stops.
        let mut left: Vec<&TabStop> = stops.iter().collect();
        for text in planned {
            let (Some(by_tab), Some(shown)) = (self.tables.by_tab.iter().find(|by_tab| by_tab.kind == text.kind), self.tables.shown_as(text)) else { continue };
            let cannot_be_used = text.invokes.as_ref().is_some_and(|action| enabled.get(action) == Some(&false));
            if cannot_be_used || !self.should_be_there(text, shown, situation, enabled) {
                continue;
            }
            let is_it = |stop: &&TabStop| shown.roles.contains(&stop.role.as_str()) && (text.words.is(&stop.name, &self.texts.known) || self.is_reworded(text, &stop.role, &stop.name));
            let is_a_stop = left.iter().position(is_it).map(|at| left.remove(at)).is_some();
            match (&by_tab.passed_by, is_a_stop) {
                (_, true) => reached.push(format!("“{}”", text.words)),
                (Some(why), false) => self.met.met(why),
                (None, false) => differences.push(format!("Tab goes round the window and never comes to `{}` (“{}”), with which a person can do something", text.at, text.words)),
            }
        }
        ComparisonOutcome::of(differences, || format!("{}, in {} stops", reached.join(", "), stops.len()))
    }

    /// Whether the accessible is called so, by its name or by what a person sees in an empty entry.
    fn says(&self, text: &PlannedText, node: &AccessibleNode) -> bool {
        if text.words.is(&node.name, &self.texts.known) || (node.name.is_empty() && text.words.is(&node.description, &self.texts.known)) {
            return true;
        }
        if self.is_one_of_several(text, node) {
            self.met.met(&self.tables.together.case);
            return true;
        }
        if let (Some(nameless), Some(access_key), Some(keys)) = (self.tables.nameless, text.access_key, &node.keys)
            && node.name.is_empty()
            && nameless.roles.contains(&node.role.as_str())
        {
            self.met.met(&nameless.case);
            return keys.split(' ').any(|key| key == format!("Alt+{access_key}"));
        }
        self.is_reworded(text, &node.role, &node.name)
    }

    /// Whether the toolkit has made this name of these words.
    fn is_reworded(&self, text: &PlannedText, role: &str, name: &str) -> bool {
        self.tables.reworded.iter().any(|rewording| {
            let is_so = (rewording.of.is_empty() || rewording.of.contains(&text.kind.as_str())) && rewording.roles.contains(&role) && WordPattern::read(&(rewording.change)(&text.words.to_string())).is(name, &self.texts.known);
            if is_so {
                self.met.met(&rewording.case);
            }
            is_so
        })
    }

    fn is_one_of_several(&self, text: &PlannedText, node: &AccessibleNode) -> bool {
        self.tables.together.roles.contains(&node.role.as_str()) && stand_together(&node.name).len() > 1 && !text.words.is(&node.name, &self.texts.known) && text.words.is_among(&node.name, &self.texts.known)
    }

    fn differences_in_state(&self, text: &PlannedText, node: &AccessibleNode, is_insensitive: bool, enabled: &BTreeMap<String, bool>) -> Vec<String> {
        let mut differences = Vec::new();
        let Some(action) = &text.invokes else { return differences };
        let control = self.tables.controls.contains(&node.role.as_str());
        if let Some(enabled) = enabled.get(action)
            && control
            && *enabled == is_insensitive
        {
            let as_text = |enabled| if enabled { "can" } else { "cannot" };
            differences.push(format!("`{action}` {} be invoked at this moment, and its {} at `{}` {}", as_text(*enabled), node.role, text.at, as_text(!is_insensitive)));
        }
        // What tells of no key at all says nothing wrong.
        let (Some(said), Some(command)) = (&node.keys, self.texts.commands.get(action)) else { return differences };
        let keys = command.keys.clone().filter(|_| self.tables.tells_keys.contains(&node.role.as_str()));
        let access_key = text.access_key.map(|key| format!("Alt+{key}"));
        let wants: Vec<String> = match &self.tables.one_key {
            Some(case) if keys.is_some() => {
                self.met.met(case);
                keys.into_iter().collect()
            }
            _ => keys.into_iter().chain(access_key).collect(),
        };
        for wanted in wants {
            if !said.split(' ').any(|key| key.eq_ignore_ascii_case(&wanted)) {
                differences.push(format!("the plan has `{action}` invoked by {wanted}, and its {} at `{}` says “{said}”", node.role, text.at));
            }
        }
        differences
    }

    /// What a person can do something with, and nothing of this piece of the plan accounts for: planned words in the wrong place, for one.
    fn controls_too_many(&self, surface: &Surface<'_>, there: &[(&AccessibleNode, bool)], claimed: &BTreeSet<usize>) -> Vec<String> {
        let claimed: Vec<&AccessibleNode> = claimed.iter().map(|at| there[*at].0).collect();
        let mut differences = Vec::new();
        visit(surface.root, &mut Vec::new(), &mut |node, ancestors| {
            if !self.tables.controls.contains(&node.role.as_str()) || !(surface.is_hidden || node.is_showing()) || node.name.is_empty() {
                return;
            }
            // GTK's menu button is a button in a button.
            let is_part_of = |of: &&AccessibleNode| std::ptr::eq(*of, node) || (of.name == node.name && (of.walk().any(|below| std::ptr::eq(below, node)) || node.walk().any(|below| std::ptr::eq(below, *of))));
            if claimed.iter().any(is_part_of) {
                return;
            }
            let seen = SeenText { text: &node.name, is_description: false, node, ancestors };
            if let Some(words) = self.tables.unplanned.iter().find(|words| (words.are)(&seen)) {
                self.met.met(&words.case);
                return;
            }
            differences.push(format!("there is a {} “{}”, which this piece of the plan does not have", node.role, node.name));
        });
        differences
    }
}

/// The rows of jobs in a window, from the top: around each bar as much as has a button too, and a label that is not the bar's.
pub(super) fn rows_of_jobs<'a>(window: &'a AccessibleNode, of_the_bar: &[&str]) -> Vec<&'a AccessibleNode> {
    let has = |node: &AccessibleNode, role: &str| node.walk().any(|below| below.role == role && below.is_showing() && !below.name.is_empty() && !of_the_bar.contains(&below.name.trim()));
    let mut rows = Vec::new();
    visit(window, &mut Vec::new(), &mut |node, ancestors| {
        if node.role == "progress bar" && node.is_showing() {
            rows.extend(ancestors.iter().rev().find(|around| has(around, "button") && has(around, "label")).copied());
        }
    });
    rows
}

/// `items` of `sections[0].items`.
fn field_of(list: &str) -> &str {
    list.rsplit_once('.').map_or(list, |(_, field)| field)
}

/// Where the bracket opens that ends the text. What is in it may have brackets of its own.
fn opening_of(text: &str) -> Option<usize> {
    let mut depth = 0;
    text.char_indices().rev().find_map(|(at, character)| {
        depth += match character {
            ']' => 1,
            '[' => -1,
            _ => 0,
        };
        (depth == 0).then_some(at)
    })
}

/// Everything that is on the screen, with whether it or something around it is insensitive.
fn showing(root: &AccessibleNode, hidden_too: bool) -> Vec<(&AccessibleNode, bool)> {
    fn collect<'a>(node: &'a AccessibleNode, is_insensitive: bool, hidden_too: bool, found: &mut Vec<(&'a AccessibleNode, bool)>) {
        if !hidden_too && !node.is_showing() {
            return;
        }
        let is_insensitive = is_insensitive || node.has_state("insensitive");
        found.push((node, is_insensitive));
        node.children.iter().for_each(|child| collect(child, is_insensitive, hidden_too, found));
    }
    let mut found = Vec::new();
    collect(root, false, hidden_too, &mut found);
    found
}

fn visit<'a>(node: &'a AccessibleNode, ancestors: &mut Vec<&'a AccessibleNode>, look: &mut impl FnMut(&'a AccessibleNode, &[&'a AccessibleNode])) {
    look(node, ancestors);
    ancestors.push(node);
    node.children.iter().for_each(|child| visit(child, ancestors, look));
    ancestors.pop();
}

// ---- 2. is what is there planned? ---------------------------------------------

/// A name or a description in a tree.
#[derive(Debug, Clone, Copy)]
pub(super) struct SeenText<'a> {
    pub text: &'a str,
    pub is_description: bool,
    pub node: &'a AccessibleNode,
    /// From the application down.
    pub ancestors: &'a [&'a AccessibleNode],
}

impl SeenText<'_> {
    pub(super) fn is_in(&self, role: &str) -> bool {
        self.ancestors.iter().any(|ancestor| ancestor.role == role)
    }

    pub(super) fn is_in_named(&self, role: &str, name: &str) -> bool {
        self.ancestors.iter().any(|ancestor| ancestor.role == role && ancestor.name == name)
    }
}

/// Every capture of every run, looked through for words that nobody planned.
#[derive(Debug)]
pub(super) struct Sweep<'a> {
    pub against: &'a AgainstPlan<'a>,
    planned: Vec<PlannedText>,
    /// The words of the plan that were on a screen.
    seen: BTreeSet<usize>,
    /// Each text that nothing accounts for, with its role: where it was first, and how often it was there.
    made_up: BTreeMap<(String, String), (String, usize)>,
    captures: usize,
    texts: usize,
    /// Already looked at: most things are in most captures.
    known: BTreeSet<(String, String)>,
}

impl<'a> Sweep<'a> {
    pub(super) fn new(against: &'a AgainstPlan<'a>) -> Self {
        Self { planned: against.texts.all(), against, seen: BTreeSet::new(), made_up: BTreeMap::new(), captures: 0, texts: 0, known: BTreeSet::new() }
    }

    /// Looks through what one capture shows of the app itself.
    pub(super) fn look_at(&mut self, capture: &str, applications: &[AccessibleNode]) {
        self.captures += 1;
        for application in applications {
            visit(application, &mut Vec::new(), &mut |node, ancestors| {
                for (text, is_description) in [(&node.name, false), (&node.description, true)] {
                    if !text.trim().is_empty() {
                        self.look_at_text(capture, &SeenText { text, is_description, node, ancestors });
                    }
                }
            });
        }
    }

    fn look_at_text(&mut self, capture: &str, seen: &SeenText<'_>) {
        self.texts += 1;
        let key = (seen.node.role.clone(), seen.text.to_owned());
        let known = &self.against.texts.known;
        let planned: Vec<usize> = self.planned.iter().enumerate().filter(|(_, planned)| planned.words.has_words() && planned.words.is(seen.text, known)).map(|(at, _)| at).collect();
        if !planned.is_empty() {
            self.seen.extend(planned);
            return;
        }
        for rewording in self.against.tables.reworded.iter().filter(|rewording| rewording.roles.contains(&seen.node.role.as_str())) {
            let planned: Vec<usize> = self.planned.iter().enumerate().filter(|(_, planned)| (rewording.of.is_empty() || rewording.of.contains(&planned.kind.as_str())) && planned.words.has_words() && WordPattern::read(&(rewording.change)(&planned.words.to_string())).is(seen.text, known)).map(|(at, _)| at).collect();
            if !planned.is_empty() {
                self.against.met.met(&rewording.case);
                self.seen.extend(planned);
                return;
            }
        }
        if self.is_of_several(seen) {
            return;
        }
        // What is around or in something that has the same words is looked at there.
        let says_the_same = |other: &AccessibleNode| !std::ptr::eq(other, seen.node) && other.name == seen.text;
        if !seen.is_description && seen.node.walk().any(says_the_same) {
            return;
        }
        if let Some(words) = self.against.tables.unplanned.iter().find(|words| (words.are)(seen)) {
            self.against.met.met(&words.case);
            return;
        }
        if self.known.insert(key.clone()) {
            self.made_up.insert(key, (capture.to_owned(), 1));
        } else if let Some((_, times)) = self.made_up.get_mut(&key) {
            *times += 1;
        }
    }

    /// Whether all that stands in the label is known, piece by piece: the plan's, the engine's, or a special case of its own.
    fn is_of_several(&mut self, seen: &SeenText<'_>) -> bool {
        let AgainstPlan { texts: plan, tables, met } = self.against;
        if !tables.together.roles.contains(&seen.node.role.as_str()) && !seen.is_description {
            return false;
        }
        let pieces = stand_together(seen.text);
        /// What a run of sentences is.
        enum KnownRun {
            Planned(usize),
            OfTheEngine,
            Unplanned(SpecialCase),
        }
        let what_is = |run: &str| {
            let is = |pattern: &WordPattern| pattern.is(run, &plan.known) || run.strip_suffix('.').is_some_and(|run| pattern.is(run, &plan.known));
            let planned = self.planned.iter().position(|planned| planned.words.has_words() && is(&planned.words)).map(KnownRun::Planned);
            planned.or_else(|| plan.known.is_of_the_engine(run).then_some(KnownRun::OfTheEngine)).or_else(|| tables.unplanned.iter().find(|words| (words.are)(&SeenText { text: run, ..*seen })).map(|words| KnownRun::Unplanned(words.case)))
        };
        /// The runs that make up all of it, the longest first.
        fn made_up_of(pieces: &[String], what_is: &impl Fn(&str) -> Option<KnownRun>) -> Option<Vec<KnownRun>> {
            if pieces.is_empty() {
                return Some(Vec::new());
            }
            (1..=pieces.len()).rev().find_map(|to| {
                let run = what_is(&pieces[..to].join(" "))?;
                let mut rest = made_up_of(&pieces[to..], what_is)?;
                rest.push(run);
                Some(rest)
            })
        }
        let Some(runs) = made_up_of(&pieces, &what_is).filter(|runs| !runs.is_empty()) else { return false };
        if pieces.len() > 1 {
            met.met(&tables.together.case);
        }
        let mut found = Vec::new();
        for run in runs {
            match run {
                KnownRun::Planned(at) => found.push(at),
                KnownRun::OfTheEngine => met.met(&tables.of_the_engine),
                KnownRun::Unplanned(case) => met.met(&case),
            }
        }
        self.seen.extend(found);
        true
    }

    pub(super) fn made_up(&self) -> ComparisonOutcome {
        if self.captures == 0 {
            return ComparisonOutcome::NotChecked("no run has left a capture".to_owned());
        }
        let differences = self.made_up.iter().map(|((role, text), (capture, times))| format!("a {role} says “{text}”, which neither the plan nor a special case has ({capture}{})", if *times > 1 { format!(", and {} times more", times - 1) } else { String::new() })).collect();
        ComparisonOutcome::of(differences, || format!("each of {} names and descriptions in {} captures is something that the plan says, or a special case below", self.texts, self.captures))
    }

    /// The words of the plan that no run has had on a screen, one for each kind of thing with how many.
    pub(super) fn never_seen(&self) -> Vec<String> {
        let found = self.against.met.found.borrow();
        let mut never: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (_, planned) in self.planned.iter().enumerate().filter(|(at, planned)| !self.seen.contains(at) && !found.contains(&planned.at) && planned.words.has_words()) {
            let is_on_no_screen = self.against.tables.shown_as(planned).is_some_and(|shown| matches!(shown.when, Presence::InOtherWords | Presence::NotInTheTree(_)));
            let words = planned.words.to_string();
            let known = never.entry(&planned.kind).or_default();
            if !is_on_no_screen && !known.contains(&words) {
                known.push(words);
            }
        }
        never.into_iter().filter(|(_, words)| !words.is_empty()).map(|(kind, words)| format!("{kind}: “{}”", words.join("”, “"))).collect()
    }
}

/// What the plan tells of a job, or in place of rows, and what of that no run has brought about. `cases`: those for which it has something.
pub(super) fn never_caused(against: &AgainstPlan<'_>, cases: &[EmptyListCase], report: &VerifyReport) -> Vec<String> {
    let steps = against.texts.steps_of(against.tables.job_line).unwrap_or_default();
    let of_a_job = steps.into_iter().filter(|(circumstance, answer)| answer == "Told" && !report.lines_told.contains(circumstance)).map(|(circumstance, _)| format!("a job's line for `{circumstance}`"));
    let of_a_list = cases.iter().filter(|case| !report.lists_without_rows.contains(&format!("{case:?}"))).map(|case| format!("a list without rows for `{case:?}`"));
    of_a_job.chain(of_a_list).collect()
}

/// The accessibility dumps below a directory.
#[derive(Debug, Default)]
pub(super) struct DumpsBelow {
    /// Where each is, and what it says.
    pub dumps: Vec<(PathBuf, String)>,
    /// Those that should be one and cannot be read, each with why. What they would have shown nobody has looked at.
    pub unreadable: Vec<String>,
}

impl DumpsBelow {
    /// Of what was found out by looking through all of them.
    pub(super) fn judged(&self, outcome: Result<ComparisonOutcome, String>) -> Result<ComparisonOutcome, String> {
        match outcome? {
            ComparisonOutcome::Pass(agreed) if !self.unreadable.is_empty() => Err(format!("{} captures could not be looked through: {}. Of the others: {agreed}", self.unreadable.len(), self.unreadable.join("; "))),
            ComparisonOutcome::Differs(mut differences) => {
                differences.extend(self.unreadable.iter().map(|problem| format!("a capture could not be looked through: {problem}")));
                Ok(ComparisonOutcome::Differs(differences))
            }
            outcome => Ok(outcome),
        }
    }
}

/// Of the texts among the captures, those that are none: what the bus says, and this command's own report.
const NO_DUMPS: &[&str] = &["dbus.txt", "report.txt"];

/// Those that were written since. The files of an older run may lie beside them.
pub(super) fn dumps_below(directory: &Path, since: Option<SystemTime>, leave_out: &[&str]) -> DumpsBelow {
    fn look(directory: &Path, since: Option<SystemTime>, leave_out: &[&str], found: &mut DumpsBelow) -> std::io::Result<()> {
        for entry in std::fs::read_dir(directory)? {
            let path = entry?.path();
            if path.is_dir() {
                if !leave_out.iter().any(|name| path.file_name().is_some_and(|own| own == *name))
                    && let Err(error) = look(&path, since, leave_out, found)
                {
                    found.unreadable.push(format!("{}: {error}", path.display()));
                }
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "txt") || since.is_some_and(|since| path.metadata().and_then(|metadata| metadata.modified()).is_ok_and(|written| written < since)) {
                continue;
            }
            match std::fs::read_to_string(&path) {
                Ok(text) if text.starts_with("# application ") => found.dumps.push((path, text)),
                Ok(_) if NO_DUMPS.iter().any(|name| path.file_name().is_some_and(|own| own == *name)) => {}
                Ok(_) => found.unreadable.push(format!("{}: it is no dump of the accessibility tree, and should be one", path.display())),
                Err(error) => found.unreadable.push(format!("{}: {error}", path.display())),
            }
        }
        Ok(())
    }
    let mut found = DumpsBelow::default();
    if let Err(error) = look(directory, since, leave_out, &mut found) {
        found.unreadable.push(format!("{}: {error}", directory.display()));
    }
    found.dumps.sort();
    found.unreadable.sort();
    found
}

/// What came of the dialogs that come by themselves, in every capture.
#[derive(Debug, Default)]
pub(super) struct DialogsThatCame {
    /// Each difference, and the first capture that has it.
    pub differences: BTreeMap<String, String>,
    /// How often each came, by where it is in the plan.
    pub came: BTreeMap<&'static str, usize>,
}

impl DialogsThatCame {
    /// Holds one that came against the plan of it.
    pub(super) fn hold(&mut self, against: &AgainstPlan<'_>, at: &'static str, planned: &[PlannedText], dialog: &AccessibleNode, capture: &str) {
        *self.came.entry(at).or_default() += 1;
        let (situation, enabled) = (Situation::default(), BTreeMap::new());
        let found = match against.compare_surface(&Surface { planned: planned.to_vec(), root: dialog, is_hidden: false, situation: &situation, enabled: &enabled }) {
            ComparisonOutcome::Pass(_) => Vec::new(),
            ComparisonOutcome::Differs(found) => found,
            ComparisonOutcome::NotChecked(problem) => vec![format!("`{at}`: {problem}")],
        };
        found.into_iter().for_each(|difference| self.differs(difference, capture));
    }

    pub(super) fn differs(&mut self, difference: String, capture: &str) {
        self.differences.entry(difference).or_insert_with(|| capture.to_owned());
    }

    /// `planned`: every dialog that the plan has, by where it is. `never_brought_up`: those that no run brings up, each with the reason.
    pub(super) fn judged(self, planned: &[&str], never_brought_up: &[(&'static str, &'static str)]) -> Result<ComparisonOutcome, String> {
        let mut differences: Vec<String> = self.differences.into_iter().map(|(difference, capture)| format!("{difference} ({capture})")).collect();
        for (at, because) in never_brought_up.iter().filter(|(at, _)| self.came.contains_key(at)) {
            differences.push(format!("`{at}` came, and verify has it among those that no run brings up, because {because}: take it out there"));
        }
        if !differences.is_empty() {
            return Ok(ComparisonOutcome::Differs(differences));
        }
        let absent: Vec<String> = planned.iter().filter(|at| !self.came.contains_key(*at) && !never_brought_up.iter().any(|(known, _)| known == *at)).map(|at| format!("`{at}`")).collect();
        let came = self.came.iter().map(|(at, times)| format!("`{at}` {times} times")).collect::<Vec<_>>().join(", ");
        if !absent.is_empty() {
            return Err(format!("{} came in no capture, so nothing is known of them; those that came are as planned: {}", absent.join(", "), if came.is_empty() { "none" } else { &came }));
        }
        let known = never_brought_up.iter().map(|(at, because)| format!("; no run brings up `{at}`, because {because}")).collect::<String>();
        Ok(ComparisonOutcome::Pass(format!("each is the whole of the one that the plan has: {came}{known}")))
    }
}

/// Looks through all of them. The desktop's own helpers are other processes with other people's words.
pub(super) fn sweep_dumps(sweep: &mut Sweep<'_>, captures: &Path, dumps: &[(PathBuf, String)]) -> Result<(), String> {
    for (path, text) in dumps {
        let capture = path.strip_prefix(captures).unwrap_or(path).with_extension("").display().to_string();
        let mut applications = read_applications(text).map_err(|problem| format!("{capture}: {problem}"))?;
        applications.retain(|application| !application.name.starts_with("xdg-desktop-portal"));
        sweep.look_at(&capture, &applications);
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> KnownWords {
        KnownWords { activities: vec!["Extracting".to_owned()], acts: vec!["Extract".to_owned()], engine: vec![WordPattern::read("A file could not be opened"), WordPattern::read("One description has {}, {}"), WordPattern::read("It could not be saved: {because}")], planned: vec![WordPattern::read("the system did not store it")], asked: RefCell::default() }
    }

    #[test]
    fn a_hole_takes_what_it_is_for() {
        let is = |pattern: &str, text: &str| WordPattern::read(pattern).is(text, &known());
        assert!(is("Finished {activity} “{worked_on}”", "Finished Extracting “a “b”.zip”"));
        assert!(!is("Finished {activity} “{worked_on}”", "Finished Unlocking “a.zip”"));
        // The bare verb is a word of its own, and not its gerund.
        assert!(is("Failed to {act} “{worked_on}”", "Failed to Extract “a.zip”") && !is("Failed to {act} “{worked_on}”", "Failed to Extracting “a.zip”"));
        assert!(is("Size: {size}", "Size: 1.0\u{a0}MB") && !is("Size: {size}", "Size: large"));
        assert!(!is("Open", "Open…") && !is("Open…", "Open"));
        // What it says has to be the engine's.
        assert!(is("“{name}”: {message}", "“a.zip”: A file could not be opened: Too many open files."));
        assert!(!is("“{name}”: {message}", "“a.zip”: Oh dear."));
        assert!(!WordPattern::read("{worked_on}").has_words());
        // As each of the four kinds of locale writes it.
        for added in ["+1", "+12,356", "\u{61c}+١٢٬٣٥٦", "\u{200e}+12,356", "\u{200e}+\u{200e}۱۲٬۳۵۶"] {
            assert!(is("{more_files}", added), "{added:?}");
        }
        for other in ["1", "-1", "+", "+ one", "1 file", "1 of 13"] {
            assert!(!is("{more_files}", other), "{other:?}");
        }
        // The end of this one is the realiser's to fill, from the plan.
        assert!(known().is_of_the_engine("It could not be saved: the system did not store it."));
        assert!(!known().is_of_the_engine("It could not be saved: the disk is having a bad day."));
    }

    #[test]
    fn several_texts_in_a_label_are_told_apart() {
        assert_eq!(stand_together("Size: 9 bytes⏎Last modified: today"), ["Size: 9 bytes", "Last modified: today"]);
        let pattern = WordPattern::read("{count} items were left out");
        assert!(pattern.is_among("2 items were left out. One item was kept.", &known()));
        assert!(!pattern.is_among("2 items were left alone. One item was kept.", &known()));
    }

    #[test]
    fn a_capture_that_cannot_be_read_is_missed() {
        let folder = std::env::temp_dir().join(format!("diogenes-dumps-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("run")).unwrap();
        let write = |name: &str, bytes: &[u8]| std::fs::write(folder.join("run").join(name), bytes).unwrap();
        write("window.txt", b"# application \"a\"\napplication \"a\"\n");
        write("dbus.txt", b"what the bus says");
        let agreed = || Ok(ComparisonOutcome::Pass("all".to_owned()));
        let whole = dumps_below(&folder, None, &[]);
        assert_eq!((whole.dumps.len(), &whole.unreadable), (1, &Vec::new()));
        assert_eq!(whole.judged(agreed()), agreed());

        write("question.txt", b"# application \"\xff\"");
        write("empty.txt", b"");
        let holed = dumps_below(&folder, None, &[]);
        assert_eq!((holed.dumps.len(), holed.unreadable.len()), (1, 2), "{holed:?}");
        assert!(holed.judged(agreed()).is_err_and(|problem| problem.contains("question.txt") && problem.contains("empty.txt")));
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(dumps_below(&folder, None, &[]).unreadable.len(), 1, "a folder that is not there has shown nothing");
    }

    #[test]
    fn a_list_is_found_around_what_has_brackets_in_its_name() {
        assert_eq!(opening_of("rows[“a [b]”]"), Some(4));
        assert_eq!(opening_of("sections[0].items[1]"), Some(17));
    }
}
