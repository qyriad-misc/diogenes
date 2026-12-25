//! That the build script refuses a stale plan, whichever platform's it is.
//!
//! What is tried is the build script's own comparison (`verifier.rs`), given plans with
//! one number changed. That Cargo then fails the build is what `cargo::error` means, and was
//! seen once for all four platforms, on the host and with two foreign `--target`s
//! (`docs/research/plan-vocabulary.md`, "The build script, tried").
//!
//! A bare `cargo test` does not run this: `archiver-plans` is no default member. CI and
//! whoever changes `verifier.rs` run `cargo test -p archiver-plans`.

#[path = "../verifier.rs"]
#[allow(dead_code, reason = "only the build script reads the environment variable")]
mod verifier;

use archiver_plans::{GNOME_PLAN, KDE_PLAN, MACOS_PLAN, WINDOWS_PLAN};

/// The plan as it is, and with its first window one unit wider.
macro_rules! spoilt {
    ($plan:expr, $windows:ident) => {{
        let mut spoilt = $plan.clone();
        spoilt.$windows.to_mut()[0].default_width += 1;
        spoilt
    }};
}

#[test]
fn a_spoilt_plan_fails_the_build_and_says_whose_and_where() {
    let said = [
        ("GNOME", "gnome", verifier::stale("GNOME", "gnome", &spoilt!(GNOME_PLAN, windows), &GNOME_PLAN)),
        ("KDE Plasma", "kde", verifier::stale("KDE Plasma", "kde", &spoilt!(KDE_PLAN, windows), &KDE_PLAN)),
        ("macOS", "macos", verifier::stale("macOS", "macos", &spoilt!(MACOS_PLAN, windows), &MACOS_PLAN)),
        ("Windows", "windows", verifier::stale("Windows", "windows", &spoilt!(WINDOWS_PLAN, scenes), &WINDOWS_PLAN)),
    ];
    for (platform, key, stale) in said {
        let stale = stale.unwrap_or_else(|| panic!("{platform}'s plan is stale"));
        assert!(stale.contains(&format!("{platform} (plans/{key}/plan.rs) is stale")), "{stale}");
        assert!(stale.contains("default_width"), "{stale}");

        let told = verifier::verdict(&[stale], false);
        assert!(told.iter().all(|line| line.starts_with("cargo::error=")), "{told:?}");
        assert!(told.iter().any(|line| line.contains("cargo xtask plan --write")), "{told:?}");
    }
}

#[test]
fn a_fresh_plan_says_nothing_and_a_bisection_only_warns() {
    assert_eq!(verifier::stale("GNOME", "gnome", &GNOME_PLAN, &GNOME_PLAN), None);
    assert_eq!(verifier::verdict(&[], false), Vec::<String>::new());

    let told = verifier::verdict(&["a stale plan".to_owned()], true);
    assert!(told.iter().all(|line| line.starts_with("cargo::warning=")), "{told:?}");
}
