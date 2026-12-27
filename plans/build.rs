//! Refuses to build a stale plan (0001 D3.5).
//!
//! It verifies and never writes: it includes each checked-in `plan.rs`, resolves the
//! definition again, and compares the two values with `==`. `cargo xtask plan
//! --write` is what writes them, and does not depend on this crate, so it can always
//! run (0001 D7).
//!
//! This runs on the host and platform is a value, so a cross build makes the same
//! four comparisons as any other, whichever of the plans it goes on to use.
//!
//! What it does not look at is the artifacts beside the plans: `cargo xtask plan
//! --check` does, in CI and before packaging.

extern crate alloc; // What `databake` writes names `alloc::borrow::Cow`.

use archiver_definition::ARCHIVER;
use archiver_idiom::{GNOME_OVERRIDES, KDE_OVERRIDES, MACOS_OVERRIDES, WINDOWS_OVERRIDES};
use diogenes_idiom_gnome::{GnomeIdiomRules, resolve_gnome};
use diogenes_idiom_kde::{KdeIdiomRules, resolve_kde};
use diogenes_idiom_macos::{MacosIdiomRules, resolve_macos};
use diogenes_idiom_windows::{WindowsIdiomRules, resolve_windows};

/// The comparison, and what is said of it. A test includes the same file.
mod verifier;

use verifier::{STALE_PLANS, stale, verdict};

#[allow(dead_code, reason = "the digest beside the plan is for the binary")]
mod gnome {
    include!("gnome/plan.rs");
}
#[allow(dead_code, reason = "the digest beside the plan is for the binary")]
mod kde {
    include!("kde/plan.rs");
}
mod macos {
    include!("macos/plan.rs");
}
mod windows {
    include!("windows/plan.rs");
}

fn main() {
    // The included files and the crates resolved with are part of this program, so
    // Cargo runs it again when they change. Nothing else is read but the variable.
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed={STALE_PLANS}");

    let stale: Vec<String> = [
        stale("GNOME", "gnome", &gnome::GNOME_PLAN, &resolve_gnome(&ARCHIVER, &GnomeIdiomRules::STANDARD, GNOME_OVERRIDES).plan),
        stale("KDE Plasma", "kde", &kde::KDE_PLAN, &resolve_kde(&ARCHIVER, &KdeIdiomRules::STANDARD, KDE_OVERRIDES).plan),
        stale("macOS", "macos", &macos::MACOS_PLAN, &resolve_macos(&ARCHIVER, &MacosIdiomRules::STANDARD, MACOS_OVERRIDES).plan),
        stale("Windows", "windows", &windows::WINDOWS_PLAN, &resolve_windows(&ARCHIVER, &WindowsIdiomRules::STANDARD, WINDOWS_OVERRIDES).plan),
    ]
    .into_iter()
    .flatten()
    .collect();

    let asked = std::env::var_os(STALE_PLANS);
    let only_warn = asked.as_deref().is_some_and(|asked| asked == "warn");
    if let Some(asked) = asked.filter(|_| !only_warn) {
        println!("cargo::warning={STALE_PLANS} is {asked:?}, which means nothing: the one value it has is `warn`. A stale plan still fails the build.");
    }

    for said in verdict(&stale, only_warn) {
        println!("{said}");
    }
}
