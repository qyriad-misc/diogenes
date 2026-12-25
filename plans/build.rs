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

use std::fmt::Debug;

use archiver_definition::ARCHIVER;
use archiver_idiom::{GNOME_OVERRIDES, KDE_OVERRIDES, MACOS_OVERRIDES, WINDOWS_OVERRIDES};
use diogenes_idiom_gnome::{GnomeIdiomRules, resolve_gnome};
use diogenes_idiom_kde::{KdeIdiomRules, resolve_kde};
use diogenes_idiom_macos::{MacosIdiomRules, resolve_macos};
use diogenes_idiom_windows::{WindowsIdiomRules, resolve_windows};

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

/// What a stale plan does to the build.
const STALE_PLANS: &str = "DIOGENES_STALE_PLANS";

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

    if stale.is_empty() {
        return;
    }
    // `cargo::error` fails the build by itself. Ending with a failure as well would
    // make Cargo print all of this a second time.
    let (kind, last) = if only_warn {
        ("warning", format!("{STALE_PLANS}=warn is set, so the stale plan is built as it is. Do not ship what comes of it."))
    } else {
        ("error", format!("(To build the stale plan all the same, for a bisection: {STALE_PLANS}=warn.)"))
    };
    let why = "The definition (apps/archiver/definition), the platform's rules (crates/diogenes-idiom-<platform>) or the app's \
               overrides of them (apps/archiver/idiom) changed since the plan was written.";
    let repair = "Run `cargo xtask plan --write`, read `git diff plans/`, and commit it with the change that caused it.";
    for line in stale.iter().flat_map(|plan| plan.lines()).chain([why, repair, last.as_str()]) {
        println!("cargo::{kind}={line}");
    }
}

/// What to say of a plan that is not the one the definition resolves to now.
fn stale<Plan: PartialEq + Debug>(platform: &str, key: &str, checked_in: &Plan, resolved: &Plan) -> Option<String> {
    if checked_in == resolved {
        return None;
    }

    let (checked_in, resolved) = (format!("{checked_in:#?}"), format!("{resolved:#?}"));
    let at = checked_in.lines().zip(resolved.lines()).position(|(then, now)| then != now);
    let at = at.unwrap_or_else(|| checked_in.lines().count().min(resolved.lines().count()));
    let line = |text: &str| text.lines().nth(at).map_or("(nothing more)", str::trim).to_owned();

    Some(format!(
        "\
The plan for {platform} (plans/{key}/plan.rs) is stale: it is not what the definition resolves to now.
    It first differs in {}:
        checked in: {}
        now:        {}",
        fields_around(&checked_in, at),
        line(&checked_in),
        line(&resolved),
    ))
}

/// Which field of which field a line of a `{:#?}` is in: "windows, header_bar, start".
fn fields_around(pretty: &str, at: usize) -> String {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let lines: Vec<&str> = pretty.lines().take(at + 1).collect();

    let mut within = lines.last().map_or(0, |line| indent(line)) + 1;
    let mut fields = Vec::new();
    for line in lines.iter().rev().filter(|line| !line.trim().is_empty()) {
        if indent(line) < within {
            within = indent(line);
            fields.extend(line.trim_start().split_once(": ").map(|(field, _)| field));
        }
    }
    fields.reverse();
    fields.join(", ")
}
