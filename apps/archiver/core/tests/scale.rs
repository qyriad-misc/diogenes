//! The store's required scale session, with the archiver's own behaviour in it
//! (0011 D8.4; 0013 "Where the app's scale session runs"). It guards against
//! anything here that takes longer for a longer archive.
//!
//! If it fails, that is not the machine being busy: time in which the system ran something
//! else is not counted, and waiting for a lock is. What counts, and why, is in the
//! documentation of `run_scale_session`.
//!
//! Alone in its binary, because `cargo test` runs one of those at a time, and another test
//! would compete with it. It takes some twenty seconds in a debug build, nearly all of
//! it making and sorting a million entries. It is not `#[ignore]`d, by ruling (0013
//! Deferred 5). While working on something else, `cargo test -p archiver-core --test
//! open --test perform` leaves it out.

use archiver_core::ArchiverApplication;
use archiver_definition::ARCHIVER;
use diogenes_store::StoreTuning;
use diogenes_store::testing::run_scale_session;

#[test]
fn a_million_entries_cost_the_archiver_no_update_its_budget() {
    let report = run_scale_session(&ARCHIVER, ArchiverApplication::default(), StoreTuning::default());
    println!("{report:#?}");
}
