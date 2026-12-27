//! Provenance: why a node of a plan is as it is.

use std::fmt;

/// Names one rule of one platform: `"<platform>.<surface>.<rule>"`, as in
/// `gnome.header.primary-at-start` (0001 D3.2).
///
/// It joins three things in three crates: the row in an idiom crate's table,
/// the [`Because`] on what the row produced, and an app's override of it. An
/// override that names a rule which did not decide its subject is reported, so
/// renaming a rule cannot strand one silently (0001 D5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct IdiomRuleId(pub &'static str);

impl fmt::Display for IdiomRuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// Why this node of a plan is as it is (0001 D3.2).
///
/// It is what `cargo xtask plan --explain` prints, and what a reviewer reads in
/// the diff of `plans/`. `cites` is a URL, a section of a
/// `docs/research/<file>.md`, or `verified by experiment: <what was run>`: a
/// claim about a platform that nobody can check is not a reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum Because {
    /// The platform's idiom, by this row of its table.
    Rule {
        /// The row.
        rule: IdiomRuleId,
        /// What shows that the platform does this.
        cites: &'static str,
    },
    /// The app knows better here, and says why.
    Override {
        /// The rule that would have decided.
        supersedes: IdiomRuleId,
        /// Why that rule is wrong here.
        reason: &'static str,
        /// The first-party app, guideline or research entry that shows it.
        cites: &'static str,
    },
    /// Written by hand: a fragment of a plan, or a region whose toolkit code
    /// lives in the platform's binary (0001 D5, layers 3 and 4).
    Authored {
        /// Why no rule could have produced it.
        reason: &'static str,
    },
}

impl Because {
    /// Whether it leaves out what it is there to say. Of a rule that is its name and what shows it; its sentence is in the table.
    pub fn is_empty(&self) -> bool {
        let says = match self {
            Self::Rule { rule, cites } => [rule.0, cites],
            Self::Override { supersedes: _, reason, cites } => [*reason, *cites],
            Self::Authored { reason } => [*reason; 2],
        };
        says.iter().any(|text| text.trim().is_empty())
    }
}

/// One line, for `--explain` and for a diagnostic.
impl fmt::Display for Because {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rule { rule, cites } => write!(f, "rule {rule} ({cites})"),
            Self::Override { supersedes, reason, cites } => write!(f, "override of {supersedes}: {reason} ({cites})"),
            Self::Authored { reason } => write!(f, "written by hand: {reason}"),
        }
    }
}
