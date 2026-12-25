//! Many files opened by one gesture, which is one `update` (0021 item 3.1), and closed by another
//! (0026 item 1). Alone in its binary, as `scale.rs` is, and measured as that is.

use diogenes_store::testing::{OPERATION_OPEN, RecordingApplication, SYNTHETIC_APP, assert_one_gesture_costs_the_same_for_each_file};

#[test]
fn a_file_costs_the_same_however_many_come_with_it() {
    let application = || RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() };
    assert_one_gesture_costs_the_same_for_each_file(&SYNTHETIC_APP, application);
}
