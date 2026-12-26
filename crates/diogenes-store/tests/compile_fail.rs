//! What the compiler refuses, and what it says. Each `.stderr` is the whole
//! message, so that a fixture cannot pass by failing for another reason; the
//! control is the same application without a mistake.
//!
//! After a toolchain change, `TRYBUILD=overwrite cargo test -p diogenes-store
//! --test compile_fail` rewrites them; read the diff.

#[test]
fn what_an_application_cannot_do() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/compile_fail/control_application.rs");
    // A new `StoreNotice` does not compile until the app says what it does.
    cases.compile_fail("tests/compile_fail/unmatched_notice.rs");
    // "Called only from inside `update`" is a fact about the API (0011 D5).
    cases.compile_fail("tests/compile_fail/scope_of_ones_own.rs");
    // One answer for each thing asked for: a list of another length cannot be written (0029 item 2).
    cases.compile_fail("tests/compile_fail/answers_of_ones_own.rs");
    // No way from what an app or a realiser holds to every entry (0003 D2.3).
    cases.compile_fail("tests/compile_fail/walking_a_document.rs");
}
