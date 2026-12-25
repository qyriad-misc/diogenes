//! How a subcommand ends when it does not succeed, and the one shape every
//! subcommand nobody has written yet takes.
//!
//! A command that did not do its work never exits 0 (CLAUDE.md: "Never
//! swallow an error into a fallback"; the roadmap: a stub fails loudly and
//! says which package implements it).

use std::fmt;

/// What every subcommand's `run` returns. `main` prints a failure and turns
/// it into the process's exit status.
pub type CommandResult = Result<(), CommandFailure>;

/// Why a subcommand did not succeed.
#[derive(Debug)]
pub enum CommandFailure {
    /// The subcommand is ruled, has its name and its place in the dispatch,
    /// and nobody has written it yet.
    NotYetImplemented(&'static UnwrittenCommand),

    /// A check ran to its end and found what it exists to find. `findings`
    /// is the whole report, already worded for the person who must act on it.
    CheckFailed { check: &'static str, findings: String },

    /// The command could not do its work at all: a tool would not start, a
    /// file could not be read. Distinct from `CheckFailed` because nothing
    /// was learned about what the command examines.
    CouldNotRun { doing: String, problem: String, remedy: String },
}

impl CommandFailure {
    /// A check found something, or a command could not run.
    pub const EXIT_FAILED: u8 = 1;

    // 2 is clap's: the command line itself was not understood.

    /// The subcommand does not exist yet. Its own status, so that a script
    /// (and `cargo xtask check`) can tell "not written" from "found a fault".
    pub const EXIT_NOT_YET_IMPLEMENTED: u8 = 3;

    pub fn exit_status(&self) -> u8 {
        match self {
            CommandFailure::NotYetImplemented(_) => Self::EXIT_NOT_YET_IMPLEMENTED,
            CommandFailure::CheckFailed { .. } | CommandFailure::CouldNotRun { .. } => Self::EXIT_FAILED,
        }
    }
}

impl fmt::Display for CommandFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandFailure::NotYetImplemented(unwritten) => unwritten.fmt(f),

            CommandFailure::CheckFailed { check, findings } => {
                writeln!(f, "{check}: FAILED")?;
                write!(f, "{findings}")
            }

            CommandFailure::CouldNotRun { doing, problem, remedy } => {
                writeln!(f, "could not finish {doing}")?;
                writeln!(f, "  what went wrong: {problem}")?;
                write!(f, "  what to do:      {remedy}")
            }
        }
    }
}

/// A subcommand that a ruling names and nobody has written yet.
///
/// Every ruled subcommand is dispatched from the first commit, so that the
/// package which writes one owns one module and edits nothing shared
/// (docs/roadmap.md, "How to use this file").
#[derive(Debug)]
pub struct UnwrittenCommand {
    /// As typed after `cargo xtask`, with its arguments as the ruling spells them.
    pub spelling: &'static str,
    /// What it will do, in the ruling's words.
    pub will: &'static str,
    /// The ruling and section that name it.
    pub ruled_by: &'static str,
    /// The roadmap package that writes it.
    pub roadmap_package: &'static str,
    /// The module that package owns, relative to the repository root.
    pub module: &'static str,
}

impl fmt::Display for UnwrittenCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "`cargo xtask {}` is not implemented yet. Nothing was done.", self.spelling)?;
        writeln!(f, "  what it will do: {} ({})", self.will, self.ruled_by)?;
        write!(
            f,
            "  who writes it:   roadmap package {} (docs/roadmap.md), in {}",
            self.roadmap_package, self.module
        )
    }
}

/// The arguments of a subcommand nobody has written yet: whatever was typed,
/// accepted unread.
///
/// It accepts anything so that every spelling of the command reaches the
/// message saying who will write it, instead of a usage error about flags
/// that do not exist yet. The package that writes the command replaces this
/// with the command's real arguments.
#[derive(Debug, clap::Args)]
pub struct UnwrittenCommandArgs {
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, hide = true)]
    typed: Vec<String>,
}
