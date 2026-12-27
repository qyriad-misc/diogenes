//! What was compared, and what came of it.

use std::collections::BTreeSet;
use std::fmt;

use super::accessibility::take_what_was_passed_over;

/// The comparisons in which a list is longer than what the dump prints of it, and nothing that is looked for is a row of it: by run and by what is compared,
/// `""` for all of the run; with the reason.
const ROWS_DO_NOT_MATTER: &[(&str, &str, &str)] = &[
    ("job-has-no-room", "without room", QUESTION_OVER_A_LIST),
    ("job-has-no-room", "then quitting", QUESTION_OVER_A_LIST),
    ("job-makes-many-folders", "asked whether to make so many folders", QUESTION_OVER_A_LIST),
    ("notice-comes-late", "the row under the pointer", "the notice is no row, and of the rows one near the top is looked for by its place: if that is not found the comparison is none by itself"),
    ("job-cleans-up", "takes its folders back", "the line of a job is looked for, below the list of an archive with hundreds of files"),
    ("listing-is-stopped", "(stopped)", "the plan has the window around the list, and the rows are those of an archive so large that reading it can be stopped"),
    ("whole-plan", "(asks-", FILES_OF_THE_DIALOG),
    ("whole-plan-of-an-archive", "(asks-", FILES_OF_THE_DIALOG),
    ("every run", "words that nobody planned", "it goes through what is there, and the rows of a list are the archive's names and no words of ours"),
];
const QUESTION_OVER_A_LIST: &str = "what asks, its words and its buttons are looked for, over the list of an archive with hundreds of files";
const FILES_OF_THE_DIALOG: &str = "the plan has the title and the buttons of a file dialog, and the rows are the files of whatever folder of the machine it begins in";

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
    /// `Err` is a comparison that could not be made. Neither could one that has gone through a tree to its end where the dump had left something
    /// out: what it did not find may be a row that was not printed.
    pub fn compared(&mut self, scenario: &'static str, subject: impl Into<String>, outcome: Result<ComparisonOutcome, String>) {
        let (subject, mut outcome) = (subject.into(), outcome.unwrap_or_else(ComparisonOutcome::NotChecked));
        let is_about_no_row = ROWS_DO_NOT_MATTER.iter().any(|(run, part, _)| *run == scenario && subject.contains(part));
        if let Some(left_out) = take_what_was_passed_over()
            && !is_about_no_row
        {
            let without_that = match outcome {
                ComparisonOutcome::Pass(agreed) => format!("it passes: {agreed}"),
                ComparisonOutcome::Differs(differences) => format!("it differs: {}", differences.join("; ")),
                ComparisonOutcome::NotChecked(reason) => reason,
            };
            outcome = ComparisonOutcome::NotChecked(format!(
                "something was looked for in the whole of a dump that does not have everything ({left_out}), so what was not found may be there. By what the dump has, {without_that}"
            ));
        }
        self.comparisons.push(Comparison { scenario, subject, outcome });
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
    use super::super::accessibility::read_dump;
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
    fn a_row_that_was_only_not_printed_neither_passes_nor_differs() {
        let tree = read_dump("application \"a\"\n  tree\n    table cell \"one\"\n    <2 more children not shown; raise --max-children>\n").unwrap();
        let wants = |name: &str| ComparisonOutcome::of(tree.find(|node| node.name == name).is_none().then(|| format!("no “{name}”")).into_iter().collect(), String::new);
        let wants_gone = |name: &str| ComparisonOutcome::of(tree.find(|node| node.name == name).is_some().then(|| format!("“{name}” is still there")).into_iter().collect(), String::new);

        let mut report = VerifyReport::default();
        report.compared("a run", "one", Ok(wants("one")));
        assert!(report.is_success());
        report.compared("a run", "two", Ok(wants("two")));
        report.compared("a run", "two is gone", Ok(wants_gone("two")));
        report.compared("a run", "one is gone", Ok(wants_gone("one")));
        let said = report.to_string();
        assert!(said.contains("1 pass, 1 differ, 2 not checked"), "{said}");
        assert!(said.contains("NOT CHECKED  [a run] two: ") && said.contains("<2 more children not shown") && said.contains("it differs: no “two”"), "{said}");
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
