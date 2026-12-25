//! Comparing a checked-in plan with the resolved one, and what to say if they differ.
//!
//! By itself, so that `tests/stale.rs` can include what `build.rs` does: the test may
//! not depend on the crates the build script resolves with (0001 D7).

use std::fmt::Debug;

/// What a stale plan does to the build: fails it, or with `warn` not.
pub const STALE_PLANS: &str = "DIOGENES_STALE_PLANS";

/// What Cargo is told about the stale plans: nothing, if there are none.
pub fn verdict(stale: &[String], only_warn: bool) -> Vec<String> {
    if stale.is_empty() {
        return Vec::new();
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
    stale.iter().flat_map(|plan| plan.lines()).chain([why, repair, last.as_str()]).map(|line| format!("cargo::{kind}={line}")).collect()
}

/// What to say of a plan that is not the one the definition resolves to now.
pub fn stale<Plan: PartialEq + Debug>(platform: &str, key: &str, checked_in: &Plan, resolved: &Plan) -> Option<String> {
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
