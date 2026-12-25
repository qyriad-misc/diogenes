//! `cargo xtask layout --check | --report` (0009 D4.4).
//!
//! `--check` holds the workspace to the dependency rules that are facts
//! about crates: who may depend on whom, what a crate says it is, which
//! crates a bare `cargo test` covers. It reads `cargo metadata` and each
//! crate's `[package.metadata.diogenes]`. The rules, and why each exists,
//! are in `rules.rs`.
//!
//! `--report` prints lines of Rust per layer and platform: the measure of
//! how much of the codebase is shared.

use crate::failure::{CommandFailure, CommandResult};

mod graph;
mod report;
mod rules;

use graph::WorkspaceGraph;

#[derive(Debug, clap::Args)]
#[group(required = true, multiple = true)]
pub struct LayoutArgs {
    /// Fail, naming the rule, the edge and the decision, if the workspace breaks a dependency rule
    #[arg(long)]
    check: bool,

    /// Print lines of Rust per layer and platform, and the shared fraction
    #[arg(long)]
    report: bool,
}

pub fn run(args: LayoutArgs) -> CommandResult {
    if args.check {
        check()?;
        println!("layout --check: the workspace breaks none of the {} rules.", rules::LAYOUT_RULES.len());
    }
    if args.report {
        report()?;
    }
    Ok(())
}

/// `layout --check`, as `cargo xtask check` runs it too.
pub fn check() -> CommandResult {
    let graph = WorkspaceGraph::load()?;
    let violations = rules::violations(&graph);

    if violations.is_empty() {
        return Ok(());
    }

    let count = match violations.len() {
        1 => "1 violation".to_owned(),
        several => format!("{several} violations"),
    };
    let each: Vec<String> = violations.iter().map(ToString::to_string).collect();
    Err(CommandFailure::CheckFailed {
        check: "layout --check",
        findings: format!(
            "{count} of the dependency rules (ARCHITECTURE.md, \"Dependency rules, and what enforces them\").\n\n{}",
            each.join("\n\n")
        ),
    })
}

/// Where the pure crates are, relative to the workspace's root (0001 D7; 0009 D4.4), for
/// `plan --check`, which reads their source. One list, so that a crate that is new to the
/// layer is held to both halves of the rule.
pub fn pure_crate_directories() -> Result<Vec<String>, CommandFailure> {
    let graph = WorkspaceGraph::load()?;
    Ok(graph.crates.values().filter(|krate| rules::is_pure(krate)).map(|krate| krate.directory.clone()).collect())
}

fn report() -> CommandResult {
    let graph = WorkspaceGraph::load()?;
    let report = report::LayoutReport::of(&graph).map_err(|problem| CommandFailure::CouldNotRun {
        doing: "counting the workspace's Rust for `layout --report`".to_owned(),
        problem,
        remedy: "make the named path readable, or remove it if it should not be in a crate's directory".to_owned(),
    })?;

    print!("{}", report.render());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0009 D4: `[workspace.package] rust-version` is the channel in
    /// rust-toolchain.toml. Two files state one fact; this is what keeps
    /// them from drifting apart.
    #[test]
    fn the_workspace_rust_version_is_the_pinned_toolchain_channel() {
        let graph = WorkspaceGraph::load().unwrap_or_else(|failure| panic!("{failure}"));
        let read = |file: &str| -> toml::Table {
            let path = graph.root.join(file);
            let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            text.parse().unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        };

        let toolchain = read("rust-toolchain.toml");
        let workspace = read("Cargo.toml");

        let channel = toolchain["toolchain"]["channel"].as_str().expect("rust-toolchain.toml names a channel");
        let rust_version = workspace["workspace"]["package"]["rust-version"].as_str().expect("the workspace states a rust-version");

        assert_eq!(rust_version, channel, "Cargo.toml's [workspace.package] rust-version against rust-toolchain.toml's channel");
    }
}
