//! What the archive manager is on macOS, pinned.
//!
//! `snapshots/macos_plan.txt` is the whole plan as `{:#?}` writes it, so that a
//! change to a rule or to the definition shows here as a diff. Once
//! `cargo xtask plan` writes `plans/macos/plan.rs` (roadmap M1.E), that file is the
//! review surface, and this one can go.
//!
//! To accept a change:
//! `DIOGENES_WRITE_PLAN_SNAPSHOTS=1 cargo test -p archiver-idiom --test macos_plan`

use archiver_definition::ARCHIVER;
use archiver_idiom::MACOS_OVERRIDES;
use diogenes_idiom_macos::{MacosIdiomRules, macos_conformance, resolve_macos};

const SNAPSHOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/macos_plan.txt");

#[test]
fn the_plan_is_the_one_that_was_reviewed() {
    let plan = format!("{:#?}\n", resolve_macos(&ARCHIVER, &MacosIdiomRules::STANDARD, MACOS_OVERRIDES).plan);
    if std::env::var_os("DIOGENES_WRITE_PLAN_SNAPSHOTS").is_some() {
        std::fs::write(SNAPSHOT, &plan).expect("the snapshot can be written");
    }
    let reviewed = std::fs::read_to_string(SNAPSHOT).unwrap_or_default();
    // Not all of both: the first line that differs says where to look.
    let difference = plan.lines().zip(reviewed.lines()).enumerate().find(|(_, (now, then))| now != then);
    assert!(
        plan == reviewed,
        "the archiver's macOS plan is not the one in {SNAPSHOT}. First difference (line from 0, now, then): {difference:?}. \
         If it was meant to change: DIOGENES_WRITE_PLAN_SNAPSHOTS=1 cargo test -p archiver-idiom --test macos_plan, and read the diff",
    );
}

/// C5 of 0001 D3.6 is in the diagnostics; the others are here.
#[test]
fn it_is_conformant_and_nothing_is_left_unanswered() {
    let resolution = resolve_macos(&ARCHIVER, &MacosIdiomRules::STANDARD, MACOS_OVERRIDES);
    assert_eq!(resolution.diagnostics, []);
    assert_eq!(macos_conformance(&resolution.plan, &ARCHIVER), []);
}
