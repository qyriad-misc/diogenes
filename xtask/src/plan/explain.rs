//! `cargo xtask plan --explain <platform> <wire-id>`: why is this where it is?
//! (0001 D3.4; 0002 D10.1)
//!
//! It answers for a person who has not read the rule tables: first where the thing
//! is and is not, then every node of the plan that is about it, with what the rule that
//! decided it says in one sentence, and what shows that the platform does so.
//!
//! **What a node cannot say.** A node names one rule. One that decided a detail of it,
//! such as the wording or a key, and one that left something out, have no node of their
//! own, so no `Because` names them. Which of them had a say in one thing is not
//! recorded anywhere, and is not guessed here: for an action, the rules about its words
//! and about the surfaces it is not on are listed as what they are, candidates. A rule's id can be asked about as well as a wire id,
//! which gives its citation and what it decided, or that no node records it.

use std::fmt::Write;

use diogenes_ui_model::{AppDefinition, MessageKey, ParamConstant, ParamDefault, PhraseKey, Platform, WireIdFamily};

use super::declared::{declared_ids, type_name};
use super::outline::{in_a_word, in_one_line};
use super::platforms::{PlatformRule, ResolvedPlatform};
use super::surfaces::{KdeNames, PlacedCommand, PlannedSurface, surfaces_of};
use super::tree::{PlanNode, PlanReason, PlanValue};

/// The answer, or why there is none: a sentence for the person who asked.
pub fn explain(resolved: &ResolvedPlatform, definition: &AppDefinition, asked: &str) -> Result<String, String> {
    // A rule's id has dots, `kde.toolbar.in-view`, and a wire id has none.
    if asked.contains('.') {
        return explain_rule(resolved, definition, asked);
    }

    let declared = declared_ids(definition);
    let mut answer = String::new();
    for family in FAMILIES {
        let is_declared = declared.iter().find(|one| one.family == *family && one.id == asked);
        let subject = Subject::new(*family, asked, resolved);
        let nodes = nodes_about(resolved, definition, |node| subject.is_named_by(node));
        if is_declared.is_none() && nodes.is_empty() {
            continue;
        }

        if !answer.is_empty() {
            answer.push('\n');
        }
        let _ = writeln!(answer, "The {} `{asked}` on {}", family.noun(), resolved.name);
        if is_declared.is_some_and(|declared| !declared.offered_on.contains(resolved.platform)) {
            let _ = writeln!(answer, "\n  It is not offered there: its `offered_on` says so, in the definition.");
        }
        if *family == WireIdFamily::Action && !nodes.is_empty() {
            answer.push_str(&whereabouts(resolved, asked));
        }
        answer.push_str(&told(&nodes, resolved));
        if nodes.is_empty() {
            answer.push_str(&nothing_names_it(definition, *family, asked, resolved));
        }
        if *family == WireIdFamily::Action && !nodes.is_empty() {
            answer.push_str(&unrecorded(resolved, asked));
        }
        if *family == WireIdFamily::Param {
            answer.push_str(&left_out(definition, asked, resolved.platform));
        }
    }

    if answer.is_empty() {
        return Err(unknown(&declared.iter().map(|one| (one.family, one.id)).collect::<Vec<_>>(), asked));
    }
    Ok(answer)
}

/// In the order in which a person is likely to have meant one.
const FAMILIES: &[WireIdFamily] = &[
    WireIdFamily::Action,
    WireIdFamily::Operation,
    WireIdFamily::Param,
    WireIdFamily::ActionGroup,
    WireIdFamily::Scene,
    WireIdFamily::Part,
    WireIdFamily::Collection,
    WireIdFamily::Column,
    WireIdFamily::FactSheet,
    WireIdFamily::Fact,
    WireIdFamily::Question,
    WireIdFamily::Choice,
    WireIdFamily::DocumentKind,
    WireIdFamily::SettingsPage,
    WireIdFamily::Setting,
    WireIdFamily::Observable,
    WireIdFamily::Phrase,
    WireIdFamily::Message,
];

/// What is asked about, and how a plan names it.
#[derive(Debug)]
struct Subject<'a> {
    type_name: &'static str,
    id: &'a str,
    /// What KDE's action collection calls it.
    kde_name: Option<String>,
}

impl<'a> Subject<'a> {
    fn new(family: WireIdFamily, id: &'a str, resolved: &ResolvedPlatform) -> Self {
        let kde_name = match family {
            WireIdFamily::Action => KdeNames::of(&resolved.tree).name_of(id).map(str::to_owned),
            _ => None,
        };
        Self { type_name: type_name(family), id, kde_name }
    }

    fn is_named_by(&self, node: &PlanNode) -> bool {
        let Some(name) = node.newtype().and_then(PlanValue::as_name) else { return false };
        (node.type_name == self.type_name && name == self.id)
            || (node.type_name == "KdeActionName" && self.kde_name.as_deref() == Some(name))
    }
}

/// A node about the thing asked about.
#[derive(Debug)]
struct ExplainedNode {
    /// "windows, browser, header_bar, start".
    place: String,
    says: String,
    because: Option<PlanReason>,
}

/// The smallest nodes that have a reason of their own and are about the thing, in the
/// plan's order. The nearest `because` around it speaks for it (0018 item 6).
fn nodes_about(resolved: &ResolvedPlatform, definition: &AppDefinition, is_it: impl Fn(&PlanNode) -> bool) -> Vec<ExplainedNode> {
    let mut search = Search { definition, is_it, found: Vec::new() };
    search.look_in(&resolved.tree, &mut Vec::new(), None);
    search.found
}

struct Search<'a, IsIt> {
    definition: &'a AppDefinition,
    is_it: IsIt,
    found: Vec<ExplainedNode>,
}

impl<IsIt> std::fmt::Debug for Search<'_, IsIt> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Search").field("found", &self.found).finish_non_exhaustive()
    }
}

impl<IsIt: Fn(&PlanNode) -> bool> Search<'_, IsIt> {
    fn holds_it(&self, value: &PlanValue) -> bool {
        let mut holds = false;
        value.every_node(&mut |node| holds |= (self.is_it)(node));
        holds
    }

    fn look_in(&mut self, value: &PlanValue, place: &mut Vec<String>, because: Option<&PlanReason>) {
        match value {
            PlanValue::List(values) => {
                for value in values.iter().filter(|value| self.holds_it(value)).collect::<Vec<_>>() {
                    self.look_in(value, place, because);
                }
            }
            PlanValue::Node(node) if self.holds_it(value) => self.look_in_node(node, value, place, because),
            _ => {}
        }
    }

    fn look_in_node(&mut self, node: &PlanNode, value: &PlanValue, place: &mut Vec<String>, because: Option<&PlanReason>) {
        let own = node.because();
        let because = own.as_ref().or(because);

        let deeper: Vec<&(String, PlanValue)> =
            node.fields.iter().filter(|(field, value)| field != "because" && self.holds_it(value) && has_reasons(value)).collect();
        let is_said_here = !has_reasons_within(value)
            || node.fields.iter().any(|(field, value)| field != "because" && self.holds_it(value) && !has_reasons(value));
        // `WindowsActionPlan` names its action in what it says of the action's places, which has
        // a reason of its own. The label beside it is about the same action.
        let is_about_it = own.is_some()
            && node.fields.iter().filter_map(|(_, value)| value.as_node()).any(|part| {
                part.because().is_some() && part.fields.iter().any(|(_, value)| value.as_node().is_some_and(&self.is_it))
            });
        if is_said_here || is_about_it {
            let said = ExplainedNode { place: place.join(", "), says: in_one_line(node, self.definition), because: because.cloned() };
            self.found.push(said);
        }

        let who = in_a_word(node, self.definition);
        let steps = place.len();
        place.extend(who);
        for (field, value) in deeper {
            if !field.is_empty() {
                place.push(field.clone());
            }
            self.look_in(value, place, because);
            if !field.is_empty() {
                place.pop();
            }
        }
        place.truncate(steps);
    }
}

fn has_reasons(value: &PlanValue) -> bool {
    let mut has = false;
    value.every_node(&mut |node| has |= node.field("because").is_some());
    has
}

/// The same, of what is inside a node and not of the node.
fn has_reasons_within(value: &PlanValue) -> bool {
    match value {
        PlanValue::Node(node) => node.fields.iter().any(|(field, value)| field != "because" && has_reasons(value)),
        other => has_reasons(other),
    }
}

/// "In: … Not in: …", for an action.
fn whereabouts(resolved: &ResolvedPlatform, action: &str) -> String {
    let action = PlacedCommand::Declared(action.to_owned());
    let (on, off): (Vec<_>, Vec<_>) = surfaces_of(resolved).into_iter().partition(|surface| surface.commands.contains(&action));
    let names = |surfaces: &mut dyn Iterator<Item = &PlannedSurface>| surfaces.map(|surface| surface.kind.name).collect::<Vec<_>>().join("; ");
    let on = names(&mut on.iter());
    let off = names(&mut off.iter().filter(|surface| surface.kind.is_a_list()));

    let mut said = String::from("\n");
    if !on.is_empty() {
        let _ = writeln!(said, "  It is in:      {on}.");
    }
    if !off.is_empty() {
        let _ = writeln!(said, "  It is not in:  {off}.");
    }
    said
}

fn told(nodes: &[ExplainedNode], resolved: &ResolvedPlatform) -> String {
    let mut told = String::new();
    let mut cited: Vec<&PlanReason> = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        let _ = writeln!(told, "\n{:>3}. {}", index + 1, node.place);
        let _ = writeln!(told, "     {}", node.says);
        let Some(because) = &node.because else {
            let _ = writeln!(told, "     (no reason is recorded around it)");
            continue;
        };
        if cited.contains(&because) {
            let _ = writeln!(told, "     because of {}, as above", because.in_brief());
            continue;
        }
        cited.push(because);
        match because {
            PlanReason::Rule { rule, cites } => {
                let states = resolved.statement_of(rule).unwrap_or("(this rule is not in the tables any more)");
                let _ = writeln!(told, "     because: {states}\n       {rule}: {cites}");
            }
            PlanReason::Override { supersedes, reason, cites } => {
                let states = resolved.statement_of(supersedes).unwrap_or("(that rule is not in the tables any more)");
                let _ = writeln!(told, "     because the app knows better: {reason}\n       {cites}\n       instead of {supersedes}: {states}");
            }
            PlanReason::Authored { reason } => {
                let _ = writeln!(told, "     because it is written by hand: {reason}");
            }
        }
    }
    told
}

/// The rules that may have had a say in an action and that no node records.
fn unrecorded(resolved: &ResolvedPlatform, action: &str) -> String {
    let action = PlacedCommand::Declared(action.to_owned());
    let (on, off): (Vec<_>, Vec<_>) = surfaces_of(resolved).into_iter().partition(|surface| surface.commands.contains(&action));
    // The rules about the header bar put it at the start, and so not at the end.
    let not_on: Vec<&str> = off
        .iter()
        .filter(|surface| surface.kind.is_a_list() && !on.iter().any(|on| on.kind.rules == surface.kind.rules))
        .map(|surface| surface.kind.rules)
        .collect();
    let recorded = rules_on_nodes(&resolved.tree);
    let of = |topics: &[&str]| -> Vec<&PlatformRule> {
        let is_of = |rule: &&PlatformRule| {
            let mut parts = rule.id.split('.').skip(1);
            let (topic, name) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
            // `action.role-find` is about whoever has that role, and says so on a node.
            topics.contains(&topic) && !name.starts_with("role-") && !recorded.iter().any(|recorded| recorded == rule.id)
        };
        resolved.rules.iter().filter(is_of).collect()
    };

    let mut told = String::new();
    let mut list = |heading: &str, rules: Vec<&PlatformRule>| {
        if rules.is_empty() {
            return;
        }
        let _ = writeln!(told, "\n  {heading}");
        let width = rules.iter().map(|rule| rule.id.len()).max().unwrap_or(0);
        for rule in rules {
            let _ = writeln!(told, "    {:<width$}  {}", rule.id, rule.states);
        }
    };
    list(
        "Its words, keys and picture may also be due to one of these, which no node names:",
        of(&["wording", "action", "icon", "symbol", "glyph"]),
    );
    list("And that it is not in one of those places, to one of these, likewise:", of(&not_on));
    if !told.is_empty() {
        let _ = writeln!(told, "\n  What any of them rests on: `cargo xtask plan --explain {} <its id>`.", resolved.key);
    }
    told
}

/// Every rule that some node of the plan names.
pub fn rules_on_nodes(plan: &PlanValue) -> Vec<String> {
    let mut rules = Vec::new();
    plan.every_node(&mut |node| {
        if let Some(PlanReason::Rule { rule, .. }) = node.because()
            && !rules.contains(&rule)
        {
            rules.push(rule);
        }
    });
    rules
}

fn explain_rule(resolved: &ResolvedPlatform, definition: &AppDefinition, asked: &str) -> Result<String, String> {
    let Some(rule) = resolved.rules.iter().find(|rule| rule.id == asked) else {
        let similar: Vec<&str> = resolved.rules.iter().map(|rule| rule.id).filter(|id| shares_a_word(id, asked)).collect();
        return Err(format!(
            "{} has no rule `{asked}`.{}\nThe tables are in crates/diogenes-idiom-{}/src/standard.rs.",
            resolved.name,
            if similar.is_empty() { String::new() } else { format!(" Similar ones: {}.", similar.join(", ")) },
            resolved.key,
        ));
    };

    let mut answer = format!("The rule `{asked}` of {}\n\n  It says:     {}\n  It rests on: {}\n", resolved.name, rule.states, rule.cites);
    let mut decided = Vec::new();
    resolved.tree.every_node(&mut |node| {
        if matches!(node.because(), Some(PlanReason::Rule { rule, .. }) if rule == asked) {
            decided.push(in_one_line(node, definition));
        }
    });
    if decided.is_empty() {
        answer.push_str(
            "\n  No node of the plan names it. Either nothing that is declared calls for it, or it left something out, or it \
             decided a detail\n  (wording, a key, how something is at first) of a node that names another rule.\n",
        );
    } else {
        let _ = writeln!(answer, "\n  It decided:");
        decided.iter().for_each(|said| {
            let _ = writeln!(answer, "    - {said}");
        });
    }
    Ok(answer)
}

/// What comes of not giving the parameter, for each operation that has one of that id: the constant, the
/// setting, or the app's own sentence as it is written (0042 section 8).
fn left_out(definition: &AppDefinition, asked: &str, on: Platform) -> String {
    let sentence = |key: MessageKey| {
        let message = definition.messages.iter().find(|message| message.key == key);
        message.map_or_else(|| format!("the message `{}`, which is not declared", key.0), |message| format!("“{}”", message.text))
    };
    let mut said = String::new();
    for operation in definition.operations.iter().filter(|operation| operation.offered_on.contains(on)) {
        for param in operation.params.iter().filter(|param| param.id.0 == asked && param.offered_on.contains(on)) {
            let default = match param.default {
                ParamDefault::Required => "it is refused: it has to be given".to_owned(),
                ParamDefault::Fixed(constant) => match constant {
                    ParamConstant::Flag(true) => "yes".to_owned(),
                    ParamConstant::Flag(false) => "no".to_owned(),
                    ParamConstant::Choice(choice) => format!("the choice `{}`", choice.0),
                    ParamConstant::Number(number) => number.to_string(),
                    ParamConstant::Text(text) => format!("the text “{text}”"),
                    ParamConstant::Everything => "everything".to_owned(),
                    ParamConstant::NoDirectoryChosen => "no folder".to_owned(),
                },
                ParamDefault::FromSetting(setting) => format!("what the setting `{}` says", setting.0),
                ParamDefault::Computed { described } => format!("the app works it out. {}", sentence(described)),
                ParamDefault::Absent { means } => format!("there is none. {}", sentence(means)),
            };
            let _ = writeln!(said, "    - of `{}`: {default}", operation.id.0);
        }
    }
    if said.is_empty() { said } else { format!("\n  If it is left out:\n{said}") }
}

/// For something declared that the plan has no node about.
fn nothing_names_it(definition: &AppDefinition, family: WireIdFamily, id: &str, resolved: &ResolvedPlatform) -> String {
    let why = match family {
        WireIdFamily::ActionGroup => {
            let members: Vec<&str> = definition.actions.iter().filter(|action| action.group.0 == id).map(|action| action.id.0).collect();
            format!(
                "a group is not a thing in a plan: its rules place its members, and the reason is on them. Ask about one: {}",
                members.join(", ")
            )
        }
        WireIdFamily::Phrase => {
            let phrase = definition.phrases.iter().find(|phrase| phrase.key == PhraseKey(leaked(id)));
            let spelled = phrase.map_or(String::new(), |phrase| format!(" (“{}”)", phrase.title_style));
            format!("{}'s plan has no label that says it{spelled}", resolved.name)
        }
        WireIdFamily::Observable => "the plan shows nothing by it. An action that is enabled by it says so in the definition, where the realiser reads it".to_owned(),
        _ => format!("no node of {}'s plan names it. If it should be there, the rules have no place for it", resolved.name),
    };
    format!("\n  {why}.\n")
}

fn leaked(text: &str) -> &'static str {
    String::leak(text.to_owned())
}

fn unknown(declared: &[(WireIdFamily, &'static str)], asked: &str) -> String {
    let similar: Vec<String> =
        declared.iter().filter(|(_, id)| shares_a_word(id, asked)).map(|(family, id)| format!("{} `{id}`", family.noun())).collect();
    if !similar.is_empty() {
        return format!("nothing is declared as `{asked}`. Similar: {}.", similar.join(", "));
    }
    let actions: Vec<&str> = declared.iter().filter(|(family, _)| *family == WireIdFamily::Action).map(|(_, id)| *id).collect();
    format!("nothing is declared as `{asked}`. The actions are {}; the other ids are in apps/archiver/definition/src/ids.rs.", actions.join(", "))
}

fn shares_a_word(one: &str, other: &str) -> bool {
    // The platform's name in front of a rule's id is shared by all of them.
    let words = |id: &str| -> Vec<String> {
        let id = if id.contains('.') { id.split_once('.').map_or(id, |(_, rest)| rest) } else { id };
        id.split(['.', '-', '_']).filter(|word| word.len() > 2).map(str::to_lowercase).collect()
    };
    let others = words(other);
    words(one).iter().any(|word| others.contains(word))
}
