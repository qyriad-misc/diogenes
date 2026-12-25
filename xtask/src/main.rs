//! `cargo xtask`: the only orchestrator of the Diogenes build (0009 D1).
//!
//! Nothing sits above Cargo, and no shell runs in the build, stage or package
//! path, because that path must run on a Windows host too: whatever is not a
//! plain `cargo` command is a subcommand here, written in Rust.
//!
//! This crate is app-specific: it resolves the archiver's plans, so it links
//! the definition (0001 D7; 0009 D4).
//!
//! Layout: one module per subcommand, `src/<command>/`, each owned by the
//! roadmap package that writes it (docs/roadmap.md, "How to use this file").
//! Every subcommand a ruling names is dispatched below from the start; one
//! that nobody has written yet says so, names its package, and exits
//! non-zero. Code that is not a subcommand of its own (the linked-closure
//! check of roadmap package M2.F, for one) gets a module beside these and a
//! `mod` line here.
//!
//! Exit status: 0, the command did what it says; 1, a check found a fault or
//! the command could not run; 2, the command line was not understood; 3, the
//! subcommand is not written yet.

use std::process::ExitCode;

use clap::Parser;

mod failure;

mod build;
mod check;
mod check_platform_sources;
mod doctor;
mod explain;
mod kde;
mod layout;
mod matrix;
mod package;
mod plan;
mod sdk;
mod stage;
mod stage_winappsdk;
mod verify;
mod windows_identity;

use failure::{CommandResult, UnwrittenCommandArgs};

/// The only orchestrator of the Diogenes build.
#[derive(Debug, Parser)]
#[command(name = "cargo xtask", bin_name = "cargo xtask", disable_help_subcommand = true)]
struct Xtask {
    #[command(subcommand)]
    command: XtaskCommand,
}

/// Every subcommand a ruling names: 0009 D8's table, the commands it lists as
/// "ruled earlier and unchanged", and the two old spellings it keeps.
#[derive(Debug, clap::Subcommand)]
enum XtaskCommand {
    /// This host's route, holes and probe results for each target
    Doctor(UnwrittenCommandArgs),
    /// Each build step for a target, its disposition and why; before anything compiles
    Explain(UnwrittenCommandArgs),
    /// Write or check docs/build-matrix.md
    Matrix(UnwrittenCommandArgs),
    /// Fetch what a target is compiled against: the only networked step
    Sdk(UnwrittenCommandArgs),
    /// Build one target's product binaries
    Build(UnwrittenCommandArgs),
    /// Lay a built target out as installed, under target/stage/<target>/
    Stage(UnwrittenCommandArgs),
    /// Stage a target, run it, and capture what it shows
    Verify(UnwrittenCommandArgs),
    /// Produce a target's deliverables
    Package(UnwrittenCommandArgs),

    /// Check the workspace against the dependency rules, or count its Rust per layer and platform
    Layout(layout::LayoutArgs),
    /// Run every check that needs no toolkit
    Check(check::CheckArgs),

    /// Resolve the definition for all four platforms: write, check, explain or summarise the plans
    Plan(UnwrittenCommandArgs),
    /// Vendor or check the generated C++ units of the KDE binding
    KdeVendor(kde::vendor::KdeVendorArgs),
    /// Write or check the raw Rust declarations of the KDE binding
    KdeBindings(kde::bindings::KdeBindingsArgs),
    /// Hold the KDE binding's hand-written supplement to its budget
    KdeCheck(kde::check::KdeCheckArgs),
    /// Unpack the Windows App SDK into what a Windows build stages
    StageWinappsdk(UnwrittenCommandArgs),
    /// Pack, and given a certificate sign, the Windows identity package
    WindowsIdentity(UnwrittenCommandArgs),
    /// Fail on any non-Rust source file that is not on the allow-list
    CheckPlatformSources(UnwrittenCommandArgs),

    /// Old spelling of `package macos-aarch64 --require shortcuts`
    Bundle(UnwrittenCommandArgs),
    /// Old spelling of the tier-2 driver of `verify windows-*`
    VerifyWindows(UnwrittenCommandArgs),
}

fn run(command: XtaskCommand) -> CommandResult {
    match command {
        XtaskCommand::Doctor(typed) => doctor::run(typed),
        XtaskCommand::Explain(typed) => explain::run(typed),
        XtaskCommand::Matrix(typed) => matrix::run(typed),
        XtaskCommand::Sdk(typed) => sdk::run(typed),
        XtaskCommand::Build(typed) => build::run(typed),
        XtaskCommand::Stage(typed) => stage::run(typed),
        XtaskCommand::Verify(typed) => verify::run(typed),
        XtaskCommand::Package(typed) => package::run(typed),

        XtaskCommand::Layout(args) => layout::run(args),
        XtaskCommand::Check(args) => check::run(args),

        XtaskCommand::Plan(typed) => plan::run(typed),
        XtaskCommand::KdeVendor(args) => kde::vendor::run(args),
        XtaskCommand::KdeBindings(args) => kde::bindings::run(args),
        XtaskCommand::KdeCheck(args) => kde::check::run(args),
        XtaskCommand::StageWinappsdk(typed) => stage_winappsdk::run(typed),
        XtaskCommand::WindowsIdentity(typed) => windows_identity::run(typed),
        XtaskCommand::CheckPlatformSources(typed) => check_platform_sources::run(typed),

        XtaskCommand::Bundle(typed) => package::run_bundle(typed),
        XtaskCommand::VerifyWindows(typed) => verify::run_verify_windows(typed),
    }
}

fn main() -> ExitCode {
    let xtask = Xtask::parse();

    match run(xtask.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::from(failure.exit_status())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0009 D8's command names, as rulings spell them. A rename here is a
    /// change to a ruled name.
    const RULED_SPELLINGS: &[&str] = &[
        "doctor", "explain", "matrix", "sdk", "build", "stage", "verify", "package",
        "layout", "check",
        "plan", "kde-vendor", "kde-bindings", "kde-check",
        "stage-winappsdk", "windows-identity", "check-platform-sources",
        "bundle", "verify-windows",
    ];

    #[test]
    fn every_ruled_subcommand_is_dispatched_under_its_ruled_name() {
        use clap::CommandFactory;

        let command = Xtask::command();
        let dispatched: Vec<&str> = command.get_subcommands().map(|sub| sub.get_name()).collect();

        assert_eq!(dispatched, RULED_SPELLINGS);
    }

    #[test]
    fn an_unwritten_subcommand_fails_and_names_its_roadmap_package() {
        // Whatever is typed after it, so that no spelling ends in a usage error instead.
        let xtask = Xtask::try_parse_from(["cargo xtask", "package", "kde", "--destdir", "/tmp/x", "--require", "shortcuts"])
            .expect("an unwritten subcommand accepts whatever is typed after it");

        let failure = run(xtask.command).expect_err("an unwritten subcommand must not succeed");

        assert_eq!(failure.exit_status(), failure::CommandFailure::EXIT_NOT_YET_IMPLEMENTED);
        let said = failure.to_string();
        assert!(said.contains("not implemented yet"), "{said}");
        assert!(said.contains("roadmap package M9.C"), "{said}");
        assert!(said.contains("xtask/src/package/"), "{said}");
    }
}
