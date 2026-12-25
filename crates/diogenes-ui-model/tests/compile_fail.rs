//! What the compiler refuses, and what it says.
//!
//! Each fixture's `.stderr` is the compiler's whole message, so a fixture that
//! stops compiling for some other reason fails its test. Each has a control:
//! the same file without the mistake, which must compile.
//!
//! The messages are those of the toolchain `rust-toolchain.toml` pins. After a
//! toolchain change, `TRYBUILD=overwrite cargo test -p diogenes-ui-model
//! --test compile_fail` rewrites them; read the diff.

#[test]
fn mistakes_a_definition_cannot_be_compiled_with() {
    let cases = trybuild::TestCases::new();

    cases.compile_fail("tests/compile_fail/duplicate_id.rs");
    cases.pass("tests/compile_fail/control_distinct_ids.rs");

    cases.compile_fail("tests/compile_fail/undeclared_action.rs");
    cases.pass("tests/compile_fail/control_declared_actions.rs");
}
