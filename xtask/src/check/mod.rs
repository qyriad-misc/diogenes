//! `cargo xtask check`: everything that can be checked without a toolkit, on
//! any host (0009 D8).
//!
//! It runs every constituent check, in the order 0009 D8 lists them, to the
//! end: one failing check does not hide the next. It succeeds only when all
//! of them pass. A constituent nobody has written yet is reported as exactly
//! that and counts against success, so this command cannot go green before
//! the checks it promises exist.
//!
//! Each constituent is the `check()` of the module that owns it; the package
//! that writes a check fills that function and edits nothing here.

use crate::failure::{CommandFailure, CommandResult, UnwrittenCommand};
use crate::{check_platform_sources, closure, kde, layout, matrix, plan};

#[derive(Debug, clap::Args)]
pub struct CheckArgs {}

/// One row of 0009 D8's list for `check`.
#[derive(Debug)]
struct ConstituentCheck {
    /// As a person would run it alone.
    spelling: &'static str,
    check: fn() -> CommandResult,
}

const CONSTITUENT_CHECKS: &[ConstituentCheck] = &[
    ConstituentCheck { spelling: "plan --check", check: plan::check },
    ConstituentCheck { spelling: "layout --check", check: layout::check },
    ConstituentCheck { spelling: "matrix --check", check: matrix::check },
    ConstituentCheck { spelling: "check-platform-sources", check: check_platform_sources::check },
    ConstituentCheck { spelling: "kde-vendor --check", check: kde::vendor::check },
    ConstituentCheck { spelling: "kde-bindings --check", check: kde::bindings::check },
    ConstituentCheck { spelling: "kde-check", check: kde::check::check },
    ConstituentCheck { spelling: "check (targets against backends, 0009 D5.4)", check: targets_account_for_backends },
    // Not in D8's list: 0009, amendment 17.
    ConstituentCheck { spelling: "check (the worker's linked closure, 0009 D7.4)", check: closure::check },
];

/// 0009 D5.4: a backend candidate declared for a platform must name a
/// facility that platform's target either provides or lists as absent by
/// decision. It has no spelling of its own; it runs only as part of `check`.
const UNWRITTEN_TARGETS_CHECK: UnwrittenCommand = UnwrittenCommand {
    spelling: "check",
    will: "fail when a backend candidate declared for a platform names a facility its target \
           neither provides nor lists under `absent_by_decision`",
    ruled_by: "0009 D5.4",
    roadmap_package: "M6.K",
    module: "xtask/src/check/",
};

fn targets_account_for_backends() -> CommandResult {
    Err(CommandFailure::NotYetImplemented(&UNWRITTEN_TARGETS_CHECK))
}

pub fn run(_args: CheckArgs) -> CommandResult {
    let mut passed = 0;
    let mut failed = Vec::new();
    let mut unwritten = Vec::new();

    for constituent in CONSTITUENT_CHECKS {
        match (constituent.check)() {
            Ok(()) => {
                println!("ok               {}", constituent.spelling);
                passed += 1;
            }
            Err(CommandFailure::NotYetImplemented(command)) => {
                println!(
                    "not written yet  {}  (roadmap package {})",
                    constituent.spelling, command.roadmap_package
                );
                unwritten.push(constituent.spelling);
            }
            Err(failure) => {
                println!("FAILED           {}", constituent.spelling);
                failed.push(format!("{failure}"));
            }
        }
    }

    let total = CONSTITUENT_CHECKS.len();
    println!();
    println!(
        "{passed} of {total} checks passed, {} failed, {} are not written yet.",
        failed.len(),
        unwritten.len()
    );

    if !failed.is_empty() {
        return Err(CommandFailure::CheckFailed { check: "check", findings: failed.join("\n\n") });
    }
    if !unwritten.is_empty() {
        return Err(CommandFailure::CheckFailed {
            check: "check",
            findings: format!(
                "Nothing that ran found a fault, but `check` promises {total} checks and {} of them do not \
                 exist yet:\n  {}\nUntil they do, run the ones that exist by name (`cargo xtask layout --check`).",
                unwritten.len(),
                unwritten.join("\n  ")
            ),
        });
    }
    Ok(())
}
