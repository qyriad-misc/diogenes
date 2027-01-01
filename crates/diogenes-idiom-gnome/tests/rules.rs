//! The tables themselves: that every row can be named and checked.

use diogenes_idiom_gnome::GnomeIdiomRules;

#[test]
fn every_row_has_a_name_of_gnomes_and_one_meaning() {
    let rules = GnomeIdiomRules::STANDARD.every_rule();
    for (index, rule) in rules.iter().enumerate() {
        let parts: Vec<&str> = rule.id.0.split('.').collect();
        assert!(matches!(parts.as_slice(), ["gnome", surface, name] if !surface.is_empty() && !name.is_empty()), "{}", rule.id);
        assert!(!rules[..index].iter().any(|other| other.id == rule.id), "{} is two rules", rule.id);
    }
}

/// `cargo xtask plan --explain` shows it to somebody who asks why.
#[test]
fn every_row_says_what_it_does_in_one_sentence() {
    for rule in GnomeIdiomRules::STANDARD.every_rule() {
        let sentence = rule.states;
        assert!(sentence.ends_with('.') && !sentence.contains(". "), "{} states {sentence:?}", rule.id);
        assert!((20..200).contains(&sentence.len()), "{} states {sentence:?}", rule.id);
        assert!(sentence.starts_with(|first: char| first.is_uppercase()), "{} states {sentence:?}", rule.id);
    }
}

/// A claim nobody can check is not a reason (`Because`). A row that has no source
/// says so, and says what it follows instead.
#[test]
fn every_row_cites_something_that_can_be_looked_up() {
    let rules = GnomeIdiomRules::STANDARD.every_rule();
    for rule in &rules {
        let can_be_looked_up = rule.cites.starts_with("https://") || rule.cites.starts_with("docs/") || rule.cites.starts_with("verified by experiment: ");
        assert!(can_be_looked_up == rule.is_sourced(), "{} cites {:?}", rule.id, rule.cites);
        assert!(rule.cites.len() > 24, "{} cites {:?}", rule.id, rule.cites);
        assert!(!rule.cites.contains("  "), "{}: a line of the source is broken badly in {:?}", rule.id, rule.cites);
    }

    // Not a budget: a number that is written down is one that somebody sees rise.
    let unsourced = rules.iter().filter(|rule| !rule.is_sourced()).count();
    assert_eq!((rules.len(), unsourced), (131, 22), "rules, and rules without a source");
}

/// A research file or ruling that is cited is there.
#[test]
fn every_file_that_is_cited_exists() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    for rule in GnomeIdiomRules::STANDARD.every_rule().iter().filter(|rule| rule.cites.starts_with("docs/")) {
        let file = rule.cites.split(' ').next().unwrap_or_default();
        assert!(std::path::Path::new(root).join(file).is_file(), "{} cites {file}, which is not there", rule.id);
    }
}

/// A piece of plan that is written into a table says why by the rule beside it.
#[test]
fn a_piece_of_plan_in_a_table_has_the_reason_of_its_rule() {
    let rules = GnomeIdiomRules::STANDARD;
    let (jobs, asks, told, nothing_found) = (rules.jobs, rules.job_questions, rules.refusals, rules.filter.nothing_found);
    for (because, rule) in [
        (jobs.row.node.because, jobs.row.rule),
        (jobs.toast.node.because, jobs.toast.rule),
        (jobs.report.node.because, jobs.report.rule),
        (jobs.leftover.node.because, jobs.leftover.rule),
        (jobs.notification.node.because, jobs.notification.rule),
        (jobs.window.node.because, jobs.window.rule),
        (jobs.inhibit.node.because, jobs.inhibit.rule),
        (asks.name_taken.node.because, asks.name_taken.rule),
        (asks.name_taken_by_a_folder.node.because, asks.name_taken_by_a_folder.rule),
        (asks.password.node.because, asks.password.rule),
        (asks.entry_failed.node.because, asks.entry_failed.rule),
        (asks.go_ahead.node.because, asks.go_ahead.rule),
        (told.node.because, told.rule),
        (nothing_found.node.because, nothing_found.rule),
        (rules.row_in_doubt.node.because, rules.row_in_doubt.rule),
        (rules.spelled_name.node.because, rules.spelled_name.rule),
    ] {
        assert_eq!(because, rule.because());
    }
}
