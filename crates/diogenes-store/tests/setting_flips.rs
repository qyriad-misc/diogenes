//! A setting by which hundreds of documents are arranged, and that flips (0045 section 6). Alone in its
//! binary, as `scale.rs` is and for the same reason; what counts against the budget is the same, too.

use diogenes_store::StoreTuning;
use diogenes_store::testing::{RecordingApplication, SETTING_FOLDERS_FIRST, SYNTHETIC_APP, run_setting_flips_session};

const DOCUMENTS: usize = 500;
const FLIPS: usize = 100;

#[test]
fn a_setting_that_flips_costs_no_update_its_budget() {
    let application = || RecordingApplication { folders_first: Some(SETTING_FOLDERS_FIRST), ..Default::default() };
    let report = run_setting_flips_session(&SYNTHETIC_APP, application, StoreTuning::default(), (DOCUMENTS, FLIPS), SETTING_FOLDERS_FIRST);
    println!("{report:#?}");
}
