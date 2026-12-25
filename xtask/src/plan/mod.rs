//! `cargo xtask plan --write | --check | --explain <platform> <wire-id> | --report`
//! (0001 D3.3–D3.5; 0002 D10).

use crate::failure::{CommandFailure, CommandResult};

mod files;
#[expect(dead_code, reason = "`--explain`, the next commit, uses the rest of it")]
mod outline;
#[expect(dead_code, reason = "`--explain` and `--report`, the next commit, read the rest of it")]
mod platforms;
mod source;
#[expect(dead_code, reason = "`--explain`, the next commit, reads the rest of it")]
mod tree;

use files::{FileState, planned_files, plans_directory, strangers};
use platforms::ResolvedPlatform;

#[derive(Debug, clap::Args)]
#[group(id = "plan-mode", required = true, multiple = false, args = ["write", "check"])]
pub struct PlanArgs {
    /// Resolve all four platforms and rewrite `plans/`
    #[arg(long)]
    write: bool,

    /// Fail if `plans/` is not what --write would write, or a plan has something wrong with it
    #[arg(long)]
    check: bool,
}

pub fn run(args: PlanArgs) -> CommandResult {
    if args.write {
        return write();
    }
    check()?;
    println!("plan --check: all four plans are sound, and `plans/` is what the definition, the rules and the overrides give.");
    Ok(())
}

fn write() -> CommandResult {
    let resolved = ResolvedPlatform::all();
    let faults: Vec<String> = resolved.iter().flat_map(faults).collect();
    if !faults.is_empty() {
        return Err(CommandFailure::CheckFailed {
            check: "plan --write",
            findings: format!("{}\nNothing was written. `plans/` is as it was.", list(&faults)),
        });
    }

    let plans = plans_directory();
    for platform in &resolved {
        let files = planned_files(platform, &plans)?;
        for file in &files {
            let said = match file.state()? {
                FileState::Current => "unchanged",
                FileState::Missing => "new",
                FileState::Stale { .. } => "rewritten",
            };
            if said != "unchanged" {
                file.write()?;
            }
            println!("{said:<10} {}", file.path.strip_prefix(plans.parent().unwrap_or(&plans)).unwrap_or(&file.path).display());
        }
        for stranger in strangers(platform, &plans, &files)? {
            println!("not ours   {}: delete it, or `plan --check` fails", stranger.display());
        }
    }
    println!("\nRead `git diff plans/`, the outlines first: it is what the change does on each platform.");
    Ok(())
}

/// `plan --check`, as `cargo xtask check` runs it too (0009 D8).
pub fn check() -> CommandResult {
    let plans = plans_directory();
    let mut problems = Vec::new();
    let mut is_stale = false;

    for platform in ResolvedPlatform::all() {
        problems.extend(faults(&platform));

        let files = planned_files(&platform, &plans)?;
        for file in &files {
            match file.state()? {
                FileState::Current => {}
                FileState::Missing => {
                    is_stale = true;
                    problems.push(format!("{}: {} is missing", platform.name, file.path.display()));
                }
                FileState::Stale { difference } => {
                    is_stale = true;
                    problems.push(format!("{}: {} is stale, {difference}", platform.name, file.path.display()));
                }
            }
        }
        for stranger in strangers(&platform, &plans, &files)? {
            problems.push(format!(
                "{}: {} is not a file `cargo xtask plan` writes, and only those live there: delete it",
                platform.name,
                stranger.display()
            ));
        }
    }

    if problems.is_empty() {
        return Ok(());
    }
    let mut findings = list(&problems);
    if is_stale {
        findings.push_str(
            "\nThe definition, a platform's rules or the app's overrides changed since `plans/` was written, or it was edited \
             by hand. Run `cargo xtask plan --write`, read `git diff plans/`, and commit it with the change that caused it.",
        );
    }
    Err(CommandFailure::CheckFailed { check: "plan --check", findings })
}

/// What is wrong with a plan whatever is checked in: what its resolver reported, and
/// the properties it does not have.
fn faults(resolved: &ResolvedPlatform) -> Vec<String> {
    let mut faults = Vec::new();
    for diagnostic in &resolved.diagnostics {
        faults.push(format!("{}: {diagnostic}", resolved.name));
    }
    for failure in &resolved.conformance {
        faults.push(format!("{}: {} (conformance property {})", resolved.name, failure.problem, failure.property));
    }
    faults
}

fn list(problems: &[String]) -> String {
    let count = match problems.len() {
        1 => "1 problem".to_owned(),
        several => format!("{several} problems"),
    };
    format!("{count}:\n  - {}", problems.join("\n  - "))
}
