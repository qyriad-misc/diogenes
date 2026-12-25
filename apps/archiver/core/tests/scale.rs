//! The store's required scale session, with the archiver's own behaviour in it
//! (0011 D8.4; 0013 "Where the app's scale session runs"). It guards against
//! anything here that takes longer for a longer archive.
//!
//! Alone in its binary, because `cargo test` runs one of those at a time: nothing else
//! then takes the processor away in the middle of an `update`, which is measured by
//! the clock on the wall. It takes some twenty seconds in a debug build, nearly all of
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
