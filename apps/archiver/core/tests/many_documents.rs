//! Many archives open at once, and many opened by one gesture, with the archiver's own behaviour
//! in it (0025 item 2; 0026 item 1): that nothing the archiver does for one document goes through
//! all the others, or through every job there ever was.
//!
//! Alone in its binary, as `scale.rs` is, and one test, so that its parts do not compete.

use archiver_core::ArchiverApplication;
use archiver_definition::ids::{GROUP_FOLDERS_FIRST, PARAM_ARCHIVE};
use archiver_definition::{ARCHIVER, ArchiverOperation};
use diogenes_store::{Intent, OperationSubject, ParamValue, RequestOrigin, StoreTuning};
use diogenes_store::testing::{assert_one_call_costs_the_same_for_each_file, assert_one_gesture_costs_the_same_for_each_file, run_many_documents_session, run_one_call_session, run_setting_flips_session};

#[test]
fn many_archives_cost_the_archiver_no_update_its_budget() {
    let report = run_many_documents_session(&ARCHIVER, ArchiverApplication::default, StoreTuning::default(), 100, 200);
    println!("{report:#?}");
    assert_one_gesture_costs_the_same_for_each_file(&ARCHIVER, ArchiverApplication::default);
    // A setting that all of them are arranged by (0045 section 6).
    let report = run_setting_flips_session(&ARCHIVER, ArchiverApplication::default, StoreTuning::default(), (500, 50), GROUP_FOLDERS_FIRST);
    println!("{report:#?}");
    // A script's, which is answered file by file (0029).
    let origin = RequestOrigin::Automation;
    let open = |files| {
        let arguments = vec![(PARAM_ARCHIVE, ParamValue::Files(files))];
        Intent::OperationRequested { operation: ArchiverOperation::Open.id(), subject: OperationSubject::Application, arguments, origin }
    };
    assert_one_call_costs_the_same_for_each_file(&ARCHIVER, ArchiverApplication::default, open);
    // And one that is done to files that are not open, for each of which a folder is worked out (0044).
    let extract = |files| {
        Intent::OperationRequested { operation: ArchiverOperation::Extract.id(), subject: OperationSubject::Files(files), arguments: vec![], origin }
    };
    let report = run_one_call_session(&ARCHIVER, ArchiverApplication::default, StoreTuning::default(), extract, 100);
    println!("a hundred files extracted in one call: {report:#?}");
    assert_one_call_costs_the_same_for_each_file(&ARCHIVER, ArchiverApplication::default, extract);
}
