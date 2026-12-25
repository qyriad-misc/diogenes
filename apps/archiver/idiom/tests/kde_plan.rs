//! What the archive manager is on KDE Plasma, pinned.
//!
//! `snapshots/kde_plan.txt` is the whole plan as `{:#?}` writes it, and
//! `snapshots/kde_diogenesui.rc` the KXMLGUI file emitted from it, so that a change
//! to a rule or to the definition shows here as a diff. Once `cargo xtask plan`
//! writes `plans/kde/` (roadmap M1.E), those files are the review surface, and these
//! can go.
//!
//! To accept a change:
//! `DIOGENES_WRITE_PLAN_SNAPSHOTS=1 cargo test -p archiver-idiom --test kde_plan`

use archiver_definition::ARCHIVER;
use archiver_idiom::KDE_OVERRIDES;
use diogenes_idiom_kde::{KdeIdiomRules, emit_kde_xmlgui_rc, kde_conformance, resolve_kde};

fn assert_reviewed(now: &str, snapshot: &str) {
    if std::env::var_os("DIOGENES_WRITE_PLAN_SNAPSHOTS").is_some() {
        std::fs::write(snapshot, now).expect("the snapshot can be written");
    }
    let reviewed = std::fs::read_to_string(snapshot).unwrap_or_default();
    // Not all of both: the first line that differs says where to look.
    let difference = now.lines().zip(reviewed.lines()).enumerate().find(|(_, (now, then))| now != then);
    assert!(
        now == reviewed,
        "the archiver's KDE plan is not the one in {snapshot}. First difference (line from 0, now, then): {difference:?}. \
         If it was meant to change: DIOGENES_WRITE_PLAN_SNAPSHOTS=1 cargo test -p archiver-idiom --test kde_plan, and read the diff",
    );
}

#[test]
fn the_plan_is_the_one_that_was_reviewed() {
    let plan = resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD, KDE_OVERRIDES).plan;
    assert_reviewed(&format!("{:#?}\n", plan), concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/kde_plan.txt"));
}

#[test]
fn the_xmlgui_file_is_the_one_that_was_seen_in_a_window() {
    let plan = resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD, KDE_OVERRIDES).plan;
    let file = emit_kde_xmlgui_rc(&plan, &ARCHIVER, 1);
    assert_reviewed(&file.text, concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/kde_diogenesui.rc"));
}

/// C5 of 0001 D3.6 is in the diagnostics; the others are here.
#[test]
fn it_is_conformant_and_nothing_is_left_unanswered() {
    let resolution = resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD, KDE_OVERRIDES);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(kde_conformance(&resolution.plan, &ARCHIVER), []);
}
