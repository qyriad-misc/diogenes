//! The required scale test (0003 D2.5). Alone in its binary, because `cargo test`
//! runs one of those at a time, and another test would compete with it. If it fails,
//! that is not the machine being busy: what counts, and what does not, is in the
//! documentation of `run_scale_session`.

use diogenes_store::StoreTuning;
use diogenes_store::testing::{OPERATION_OPEN, RecordingApplication, SYNTHETIC_APP, run_scale_session};

#[test]
fn a_million_entries_cost_no_update_its_budget() {
    let application = || RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() };
    let report = run_scale_session(&SYNTHETIC_APP, application, StoreTuning::default());
    println!("{report:#?}");
    // An `EntryRecord` is 720 bytes and more, which is what must not be kept.
    assert!(report.table_bytes_per_entry < 200, "{report:?}");
}
