//! A plan as a tree that can be walked without knowing its type.
//!
//! The four plan types share nothing but ids and provenance, on purpose
//! (0001 D3.2), so a walker written against the types would be four walkers of
//! some forty types each, and a new field would be missing from all of them until
//! somebody noticed. What `databake` writes is a complete account of the value,
//! made by a derive: reading *that* back leaves nothing out. `--explain`,
//! `--report` and the outline are all made from this tree.

use diogenes_plan::{PlanCasing, PlanLabel, PlanLabelText, PlanMessage, PlanMessageText, render_label, render_message};
use diogenes_ui_model::{AppDefinition, MessageKey, PhraseKey};
use syn::{Expr, Lit};

/// Any value in a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanValue {
    /// A struct, or an enum variant with something in it.
    Node(PlanNode),
    List(Vec<PlanValue>),
    /// A variant with nothing in it: `Always`.
    Word(String),
    Text(String),
    Character(char),
    /// A number or a truth value, as written.
    Literal(String),
    /// `None`.
    Nothing,
}

/// A struct or a variant, with its fields. Those of a tuple have no name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanNode {
    /// `KdeMenuItem`.
    pub type_name: String,
    /// `Submenu`, if it is one of an enum's.
    pub variant: Option<String>,
    pub fields: Vec<(String, PlanValue)>,
}

/// A [`Because`](diogenes_plan::Because), read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanReason {
    Rule { rule: String, cites: String },
    Override { supersedes: String, reason: String, cites: String },
    Authored { reason: String },
}

impl PlanValue {
    /// Reads what `databake` wrote.
    ///
    /// # Panics
    ///
    /// On an expression of a shape no plan type has given rise to yet: a plan type
    /// has gained one, and this must learn to read it before anything else is said
    /// about that plan.
    pub fn read(expression: &Expr) -> Self {
        match expression {
            Expr::Reference(reference) => Self::read(&reference.expr),
            Expr::Array(array) => Self::List(array.elems.iter().map(Self::read).collect()),
            Expr::Path(path) => {
                let (type_name, variant) = names(&path.path);
                match variant {
                    Some(variant) => Self::Word(variant),
                    None if type_name == "None" => Self::Nothing,
                    None => Self::Word(type_name),
                }
            }
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Self::Text(text.value()),
                Lit::Char(character) => Self::Character(character.value()),
                Lit::Int(number) => Self::Literal(number.base10_digits().to_owned()),
                Lit::ByteStr(bytes) => Self::List(bytes.value().iter().map(|byte| Self::Literal(byte.to_string())).collect()),
                Lit::Bool(truth) => Self::Literal(truth.value.to_string()),
                other => panic!("a plan holds a literal `xtask/src/plan/tree.rs` cannot read yet: {other:?}"),
            },
            // `*b"DgAr"`: a code, held as an array.
            Expr::Unary(syn::ExprUnary { op: syn::UnOp::Deref(_), expr, .. }) => Self::read(expr),
            Expr::Unary(negative) => match Self::read(&negative.expr) {
                Self::Literal(number) => Self::Literal(format!("-{number}")),
                other => panic!("a plan negates something that is not a number: {other:?}"),
            },
            Expr::Call(call) => {
                let Expr::Path(path) = &*call.func else { panic!("a plan calls something that has no name") };
                let (type_name, variant) = names(&path.path);
                let mut arguments: Vec<Self> = call.args.iter().map(Self::read).collect();

                // Two wrappers that say how a value is held, and nothing about it.
                let is_wrapper = type_name == "Some" || (type_name == "Cow" && variant.as_deref() == Some("Borrowed"));
                if is_wrapper && arguments.len() == 1 {
                    return arguments.remove(0);
                }
                // `NotTold(Because::Rule { … })`: what has nothing but a reason in it has that as its own.
                let name = |value: &Self| if matches!(value, Self::Node(node) if node.type_name == "Because") { "because".to_owned() } else { String::new() };
                Self::Node(PlanNode { type_name, variant, fields: arguments.into_iter().map(|value| (name(&value), value)).collect() })
            }
            Expr::Struct(structure) => {
                let (type_name, variant) = names(&structure.path);
                let field = |field: &syn::FieldValue| match &field.member {
                    syn::Member::Named(name) => (name.to_string(), Self::read(&field.expr)),
                    syn::Member::Unnamed(_) => (String::new(), Self::read(&field.expr)),
                };
                Self::Node(PlanNode { type_name, variant, fields: structure.fields.iter().map(field).collect() })
            }
            Expr::Group(group) => Self::read(&group.expr),
            Expr::Paren(group) => Self::read(&group.expr),
            other => panic!("a plan holds an expression `xtask/src/plan/tree.rs` cannot read yet: {other:?}"),
        }
    }

    pub fn as_node(&self) -> Option<&PlanNode> {
        match self {
            Self::Node(node) => Some(node),
            _ => None,
        }
    }

    /// The text of a string, or of a newtype around one: an id, an icon's name.
    pub fn as_name(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Node(node) => node.newtype().and_then(Self::as_name),
            _ => None,
        }
    }

    /// The list at `a.b.c`, for a test that wants another plan.
    #[cfg(test)]
    pub fn list_mut(&mut self, at: &str) -> Option<&mut Vec<Self>> {
        let list = at.split('.').try_fold(self, |value, name| match value {
            Self::Node(node) => node.fields.iter_mut().find(|(field, _)| field == name).map(|(_, value)| value),
            _ => None,
        })?;
        if let Self::List(values) = list { Some(values) } else { None }
    }

    /// Every node in here, this one first, those in a list in its order.
    pub fn every_node<'a>(&'a self, visit: &mut impl FnMut(&'a PlanNode)) {
        match self {
            Self::Node(node) => {
                visit(node);
                node.fields.iter().for_each(|(_, value)| value.every_node(visit));
            }
            Self::List(values) => values.iter().for_each(|value| value.every_node(visit)),
            _ => {}
        }
    }
}

impl PlanNode {
    pub fn field(&self, name: &str) -> Option<&PlanValue> {
        self.fields.iter().find(|(field, _)| field == name).map(|(_, value)| value)
    }

    /// What is inside, if this is a tuple struct of one field: `ActionId("open")`.
    pub fn newtype(&self) -> Option<&PlanValue> {
        match self.fields.as_slice() {
            [(name, value)] if name.is_empty() && self.variant.is_none() => Some(value),
            _ => None,
        }
    }

    /// Why it is as it is, if it says so itself.
    pub fn because(&self) -> Option<PlanReason> {
        self.field("because").and_then(PlanValue::as_node).and_then(Self::as_reason)
    }

    /// The reason that this node is: what a field holds that says why of the field beside it.
    pub fn as_reason(&self) -> Option<PlanReason> {
        (self.type_name == "Because").then(|| PlanReason::read(self)).flatten()
    }

    /// The words of a label or a message, in quotes and as the platform will show
    /// them, with the key that invokes it. `None` for any other node.
    pub fn wording(&self, definition: &AppDefinition) -> Option<String> {
        let (words, access_key) = self.words(definition)?;
        Some(match access_key {
            Some(key) => format!("“{words}” (access key {key})"),
            None => format!("“{words}”"),
        })
    }

    /// The same as they are, and the key by itself.
    pub fn words(&self, definition: &AppDefinition) -> Option<(String, Option<char>)> {
        let text = self.field("text").and_then(PlanValue::as_node)?;
        match self.type_name.as_str() {
            "PlanLabel" => {
                let label = self.label(text)?;
                Some((render_label(&label, definition.phrases), label.access_key))
            }
            "PlanMessage" => {
                let text = match text.variant.as_deref()? {
                    "Declared" => PlanMessageText::Declared(MessageKey(leaked(text.fields.first()?.1.as_name()?))),
                    _ => PlanMessageText::Platform { text: text.field("text")?.as_name()?.to_owned().into() },
                };
                let shows_final_full_stop = self.field("shows_final_full_stop") == Some(&PlanValue::Literal("true".to_owned()));
                Some((render_message(&PlanMessage { text, shows_final_full_stop }, definition.messages), None))
            }
            _ => None,
        }
    }

    fn label(&self, text: &PlanNode) -> Option<PlanLabel> {
        let text = match text.variant.as_deref()? {
            "Phrase" => PlanLabelText::Phrase {
                key: PhraseKey(leaked(text.field("key")?.as_name()?)),
                casing: match text.field("casing")? {
                    PlanValue::Word(casing) if casing == "Title" => PlanCasing::Title,
                    _ => PlanCasing::Sentence,
                },
            },
            _ => PlanLabelText::Platform { text: text.field("text")?.as_name()?.to_owned().into() },
        };
        let access_key = match self.field("access_key")? {
            PlanValue::Character(key) => Some(*key),
            _ => None,
        };
        Some(PlanLabel { text, ellipsis: self.field("ellipsis")? == &PlanValue::Literal("true".to_owned()), access_key })
    }
}

impl PlanReason {
    fn read(node: &PlanNode) -> Option<Self> {
        let said = |field: &str| node.field(field).and_then(PlanValue::as_name).unwrap_or_default().to_owned();
        match node.variant.as_deref()? {
            "Rule" => Some(Self::Rule { rule: said("rule"), cites: said("cites") }),
            "Override" => Some(Self::Override { supersedes: said("supersedes"), reason: said("reason"), cites: said("cites") }),
            "Authored" => Some(Self::Authored { reason: said("reason") }),
            _ => None,
        }
    }

    /// A few words for the margin: which rule, or that it was not one.
    pub fn in_brief(&self) -> String {
        match self {
            Self::Rule { rule, .. } => rule.clone(),
            Self::Override { supersedes, .. } => format!("OVERRIDE of {supersedes}"),
            Self::Authored { .. } => "WRITTEN BY HAND".to_owned(),
        }
    }
}

/// `diogenes_plan::kde::KdeMenuItem::Submenu` as the type's name and the variant's.
/// A type begins with a capital, and what comes before a type does not.
fn names(path: &syn::Path) -> (String, Option<String>) {
    let mut segments = path.segments.iter().rev().map(|segment| segment.ident.to_string());
    let last = segments.next().unwrap_or_default();
    match segments.next() {
        Some(owner) if owner.starts_with(char::is_uppercase) => (owner, Some(last)),
        _ => (last, None),
    }
}

/// A wire id is `&'static str` by type, because every real one is written in the
/// definition. This one was read back from text. The command ends in a moment.
fn leaked(text: &str) -> &'static str {
    String::leak(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(source: &str) -> PlanValue {
        PlanValue::read(&syn::parse_str(source).expect("the test's source is Rust"))
    }

    #[test]
    fn wrappers_go_and_names_stay() {
        let value = read(r#"p::kde::KdeMenuEntry { item: p::KdeMenuItem::Action(p::KdeActionName(alloc::borrow::Cow::Borrowed("quit"))), icon: None, wide: Some(true) }"#);
        let node = value.as_node().expect("a struct is a node");

        assert_eq!((node.type_name.as_str(), &node.variant), ("KdeMenuEntry", &None));
        let item = node.field("item").and_then(PlanValue::as_node).expect("a variant with something in it is a node");
        assert_eq!((item.type_name.as_str(), item.variant.as_deref()), ("KdeMenuItem", Some("Action")));
        assert_eq!(item.fields[0].1.as_name(), Some("quit"));
        assert_eq!(node.field("icon"), Some(&PlanValue::Nothing));
        assert_eq!(node.field("wide"), Some(&PlanValue::Literal("true".to_owned())));
    }
}
