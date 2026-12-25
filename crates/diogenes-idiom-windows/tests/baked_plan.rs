//! 0001 D3.3, the second half: the checked-in Rust source that `bake_plan.rs`
//! writes compiles to a `static` equal to the plan it was written from, as
//! `archiver-plans` will need.

extern crate alloc; // What `databake` writes names `alloc::borrow::Cow`.

#[path = "../../diogenes-plan/tests/toy_plans/mod.rs"]
mod toy_plans;

/// The checked-in file.
mod baked {
    include!("baked/toy_plan.rs");
}

#[test]
fn a_baked_plan_is_the_plan_it_was_baked_from() {
    let plan = toy_plans::built::windows_plan();
    assert_eq!(baked::WINDOWS_PLAN, plan);
    assert_eq!(baked::WINDOWS_PLAN_DIGEST, diogenes_plan::PlanDigest::of(&plan));
}
