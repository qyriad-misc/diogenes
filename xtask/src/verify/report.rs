//! What was compared, and what came of it.

use std::collections::BTreeSet;
use std::fmt;

/// Everything one `verify` found out.
#[derive(Debug, Default)]
pub struct VerifyReport {
    pub comparisons: Vec<Comparison>,
    /// What the plan says and no dump shows, so that only a person can compare it.
    pub by_eye: Vec<&'static str>,
    /// What the plan says and this command shows to nobody. Printed each time, so that a
    /// success is not read as more than it is.
    pub out_of_reach: Vec<&'static str>,
    /// What the comparison with the whole plan had to know that the plan does not say (`against_plan`): lines of a table.
    pub special_cases: Vec<String>,
    /// The words of the plan that were on no screen in any run, those of a kind in a line.
    pub never_seen: Vec<String>,
    /// What the line of a job has told in some run, by the name of the circumstance, and why a list had no rows: what the scenarios have
    /// brought about.
    pub lines_told: BTreeSet<String>,
    pub lists_without_rows: BTreeSet<String>,
    /// What the plan has something for and no run has brought about. For whoever writes the next scenario, and no failure.
    pub never_caused: Vec<String>,
}

/// One thing the plan or the corpus says, held against the running app.
#[derive(Debug)]
pub struct Comparison {
    /// The run it is about: `empty` or `archive`.
    pub scenario: &'static str,
    pub subject: String,
    pub outcome: ComparisonOutcome,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ComparisonOutcome {
    /// They agree; in what, for a reader who wants to know what was looked at.
    Pass(String),
    /// They do not; each difference in a sentence.
    Differs(Vec<String>),
    /// Nothing was learnt. Counts against success: it is not a pass.
    NotChecked(String),
}

impl ComparisonOutcome {
    pub fn of(differences: Vec<String>, agreed: impl FnOnce() -> String) -> Self {
        if differences.is_empty() { Self::Pass(agreed()) } else { Self::Differs(differences) }
    }
}

impl VerifyReport {
    /// `Err` is a comparison that could not be made.
    pub fn compared(&mut self, scenario: &'static str, subject: impl Into<String>, outcome: Result<ComparisonOutcome, String>) {
        let outcome = outcome.unwrap_or_else(ComparisonOutcome::NotChecked);
        self.comparisons.push(Comparison { scenario, subject: subject.into(), outcome });
    }

    /// Whether anything of this run was otherwise than it should be, or could not be found out.
    pub fn has_differed(&self, scenario: &str) -> bool {
        self.comparisons.iter().any(|comparison| comparison.scenario == scenario && !matches!(comparison.outcome, ComparisonOutcome::Pass(_)))
    }

    pub fn is_success(&self) -> bool {
        // A verification that compared nothing has verified nothing.
        !self.comparisons.is_empty() && self.comparisons.iter().all(|comparison| matches!(comparison.outcome, ComparisonOutcome::Pass(_)))
    }
}

impl fmt::Display for VerifyReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (mut passed, mut differed, mut unchecked) = (0, 0, 0);
        for Comparison { scenario, subject, outcome } in &self.comparisons {
            match outcome {
                ComparisonOutcome::Pass(agreed) => {
                    passed += 1;
                    writeln!(f, "PASS         [{scenario}] {subject}: {agreed}")?;
                }
                ComparisonOutcome::Differs(differences) => {
                    differed += 1;
                    writeln!(f, "DIFFERS      [{scenario}] {subject}:")?;
                    for difference in differences {
                        writeln!(f, "             - {difference}")?;
                    }
                }
                ComparisonOutcome::NotChecked(reason) => {
                    unchecked += 1;
                    writeln!(f, "NOT CHECKED  [{scenario}] {subject}: {}", reason.replace('\n', "\n             "))?;
                }
            }
        }
        writeln!(f, "{passed} pass, {differed} differ, {unchecked} not checked")?;
        for (heading, things) in [("Only the screenshots show, so look at them for:", &self.by_eye), ("Neither compared nor captured:", &self.out_of_reach)] {
            if !things.is_empty() {
                writeln!(f, "{heading}")?;
                things.iter().try_for_each(|thing| writeln!(f, "    {thing}"))?;
            }
        }
        if !self.never_seen.is_empty() {
            writeln!(f, "Words of the plan that no run had on a screen, so nothing is known of them:")?;
            self.never_seen.iter().try_for_each(|words| writeln!(f, "    {words}"))?;
        }
        if !self.never_caused.is_empty() {
            writeln!(f, "Told by the plan, and brought about by no run: {}", self.never_caused.join(", "))?;
        }
        self.special_cases.iter().try_for_each(|line| writeln!(f, "{line}"))
    }
}

/// Something the plan puts in a row with others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedItem {
    /// As the plan has it: `app.open`.
    pub id: String,
    /// As a person reads it: "Open…".
    pub name: String,
}

/// The differences between a planned row of things and the one that is there. `place` is
/// where they are ("the header bar at start"), `kind` what they are ("button").
pub fn differences_in_order(place: &str, kind: &str, planned: &[PlannedItem], found: &[String]) -> Vec<String> {
    let is_in = quoted_list(found);
    let mut differences: Vec<String> = Vec::new();

    let mut unclaimed: Vec<&String> = found.iter().collect();
    let mut in_plan_order = Vec::new();
    for item in planned {
        match unclaimed.iter().position(|name| **name == item.name) {
            Some(at) => in_plan_order.push(unclaimed.remove(at).clone()),
            None => differences.push(format!("the plan places `{}` in {place}; the accessibility tree has no {kind} named “{}” there. It has {is_in}", item.id, item.name)),
        }
    }
    for name in unclaimed {
        let article = if kind.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
        differences.push(format!("{place} has {article} {kind} named “{name}”, which the plan does not place there"));
    }
    if differences.is_empty() && in_plan_order != found {
        differences.push(format!("{place} has {is_in}; the plan orders them {}", quoted_list(&in_plan_order)));
    }
    differences
}

pub fn quoted_list(names: &[String]) -> String {
    if names.is_empty() { "none".to_owned() } else { names.iter().map(|name| format!("“{name}”")).collect::<Vec<_>>().join(", ") }
}

/// The differences between two sets of names of which neither has an order.
pub fn differences_as_sets(planned: &[String], exported: &[String]) -> Vec<String> {
    let missing = planned.iter().filter(|name| !exported.contains(name)).map(|name| format!("the plan has `{name}`; the running app does not export it"));
    let extra = exported.iter().filter(|name| !planned.contains(name)).map(|name| format!("the running app exports `{name}`; the plan does not have it"));
    missing.chain(extra).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn planned(items: &[(&str, &str)]) -> Vec<PlannedItem> {
        items.iter().map(|(id, name)| PlannedItem { id: (*id).to_owned(), name: (*name).to_owned() }).collect()
    }

    fn found(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn a_missing_an_unplanned_and_a_misplaced_item_are_told_apart() {
        let plan = planned(&[("app.open", "Open"), ("app.about", "About")]);
        let differences = |names: &[&str]| differences_in_order("the menu", "menu item", &plan, &found(names));

        assert!(differences(&["Open", "About"]).is_empty());
        assert_eq!(
            differences(&["About"]),
            ["the plan places `app.open` in the menu; the accessibility tree has no menu item named “Open” there. It has “About”"]
        );
        assert_eq!(differences(&["Open", "About", "Quit"]), ["the menu has a menu item named “Quit”, which the plan does not place there"]);
        assert_eq!(differences(&["About", "Open"]), ["the menu has “About”, “Open”; the plan orders them “Open”, “About”"]);
        // The same name twice is two things.
        assert_eq!(differences(&["Open", "About", "Open"]).len(), 1);
    }

    #[test]
    fn what_was_not_checked_is_not_a_success_and_neither_is_nothing() {
        let mut report = VerifyReport::default();
        assert!(!report.is_success());
        report.compared("empty", "actions", Ok(ComparisonOutcome::Pass("2".to_owned())));
        assert!(report.is_success());
        report.compared("empty", "menu", Err("it did not open".to_owned()));
        assert!(!report.is_success());
        assert!(report.to_string().contains("NOT CHECKED  [empty] menu: it did not open"), "{report}");
    }
}
