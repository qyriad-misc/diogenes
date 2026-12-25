//! 0001 D3.3, the first half: a plan built at run time, written as Rust source
//! by `databake` and `prettyplease`, is the checked-in file. `baked_plan.rs` is
//! the second half.
//!
//! The plan is the hand-written one of the toy definition, until the resolver
//! returns one. This is a test crate of its own, and does not include the file,
//! so that it can still write it after a change to the plan types has stopped the
//! old one from compiling.

#[path = "../../diogenes-plan/tests/baking/mod.rs"]
mod baking;
#[path = "../../diogenes-plan/tests/toy_plans/mod.rs"]
mod toy_plans;

#[test]
fn the_checked_in_plan_is_what_the_plan_is_written_as() {
    baking::assert_checked_in(
        &toy_plans::built::windows_plan(),
        "windows::WindowsPlan",
        "WINDOWS_PLAN",
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/baked/toy_plan.rs"),
        "DIOGENES_WRITE_BAKED_PLANS=1 cargo test -p diogenes-idiom-windows --test bake_plan",
    );
}
