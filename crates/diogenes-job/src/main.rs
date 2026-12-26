//! The job worker: the process a job runs in by default, exchanging
//! length-prefixed frames with its host over stdin and stdout, and the
//! headless entry point (`--spec-json … --events json-lines`) (0008 §1.3, §2).
//!
//! It links no GUI library. It registers no backend: the engine runs every
//! job among `diogenes-archive-candidates`' one list, which is where
//! backends are linked. This crate has exactly one Cargo feature,
//! `kde-kio-archive`, which forwards to that crate (0009 D4.3; 0012 C3).
//!
//! - [`hosted`]: with a host.
//! - [`headless`]: without one, for people and scripts.
//! - `shared`: what it does just as the host does; those are the host's own files
//!   (`crates/diogenes-job-host/src/shared/`).

mod children;
mod headless;
mod hosted;
#[path = "../../diogenes-job-host/src/shared/mod.rs"]
mod shared;
mod standard_streams;

use std::ffi::OsString;
use std::io::{IsTerminal as _, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

/// The command line was not understood, or the specification.
const EXIT_NOT_UNDERSTOOD: u8 = 2;

const USAGE: &str = "\
diogenes-job runs one job of Diogenes on an archive.

Diogenes starts it by itself and talks to it over its standard input and output.
To run a job without the app:

    diogenes-job --spec-json <FILE> --events json-lines

  --spec-json <FILE>    The job: a JobSpec as JSON; `-` reads it from standard input
  --events json-lines   Print what happens to standard output, one JobEvent as JSON on each line
  --version             Print which build this is, which must be the app's

Nobody can be asked anything: a name that is taken is skipped, and an entry that needs a
password fails. Ctrl+C stops the job and removes its unfinished files.

Exit codes: 0 all done; 1 failed; 2 the command line or the job was not understood;
3 done, but some entries were left out; 4 stopped.
";

/// What the command line asks for.
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    /// Nothing, or where the journal of the job is.
    ServeAHost { journal: Option<PathBuf> },
    Headless { spec: PathBuf },
    Help,
    Version,
}

fn asked(arguments: impl IntoIterator<Item = OsString>) -> Result<Asked, String> {
    let mut arguments = arguments.into_iter();
    let (mut journal, mut spec, mut has_events) = (None, None, false);
    while let Some(argument) = arguments.next() {
        let mut value = |of: &str| arguments.next().ok_or_else(|| format!("{of} needs a value"));
        match argument.to_str() {
            Some("--help" | "-h") => return Ok(Asked::Help),
            Some("--version") => return Ok(Asked::Version),
            Some("--journal") => journal = Some(PathBuf::from(value("--journal")?)),
            Some("--spec-json") => spec = Some(PathBuf::from(value("--spec-json")?)),
            Some("--events") => match value("--events")? {
                form if form == "json-lines" => has_events = true,
                form => return Err(format!("events can only be printed as `json-lines`, not as `{}`", form.display())),
            },
            _ => return Err(format!("`{}` is not an option of this program", argument.display())),
        }
    }
    match (spec, has_events, journal) {
        (Some(spec), true, None) => Ok(Asked::Headless { spec }),
        (None, false, journal) => Ok(Asked::ServeAHost { journal }),
        (Some(_), false, _) => Err("say how to print what happens: `--events json-lines`".to_owned()),
        (None, true, _) => Err("say which job to run: `--spec-json <FILE>`".to_owned()),
        (Some(_), true, Some(_)) => Err("`--journal` is for the app that starts this program".to_owned()),
    }
}

fn main() -> ExitCode {
    match asked(std::env::args_os().skip(1)) {
        // Somebody has started it to see what it is.
        Ok(Asked::ServeAHost { journal: None }) if std::io::stdin().is_terminal() => {
            complain(USAGE);
            ExitCode::from(EXIT_NOT_UNDERSTOOD)
        }
        Ok(Asked::ServeAHost { journal }) => hosted::serve_a_host(journal),
        Ok(Asked::Headless { spec }) => headless::run(&spec),
        Ok(Asked::Help) => print(USAGE),
        Ok(Asked::Version) => print(&format!("diogenes-job {}\n", shared::BUILD_ID)),
        Err(problem) => {
            complain(&format!("diogenes-job: {problem}.\nSee diogenes-job --help."));
            ExitCode::from(EXIT_NOT_UNDERSTOOD)
        }
    }
}

fn print(text: &str) -> ExitCode {
    match std::io::stdout().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// `eprintln!` panics if nobody reads what it prints, which is just when the host has died
/// and there is cleaning up to do.
fn complain(text: &str) {
    let _ = writeln!(std::io::stderr(), "{text}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked_with(arguments: &[&str]) -> Result<Asked, String> {
        asked(arguments.iter().map(OsString::from))
    }

    #[test]
    fn a_command_line_is_understood_or_said_what_is_wrong_with_it() {
        assert_eq!(asked_with(&[]), Ok(Asked::ServeAHost { journal: None }));
        assert_eq!(asked_with(&["--journal", "/a b"]), Ok(Asked::ServeAHost { journal: Some("/a b".into()) }));
        assert_eq!(asked_with(&["--spec-json", "-", "--events", "json-lines"]), Ok(Asked::Headless { spec: "-".into() }));
        for (wrong, says) in [
            (&["--spec-json", "a"][..], "--events json-lines"),
            (&["--events", "json-lines"], "--spec-json"),
            (&["--events", "xml"], "not as `xml`"),
            (&["--spec-json"], "needs a value"),
            (&["a.zip"], "`a.zip`"),
        ] {
            let problem = asked_with(wrong).unwrap_err();
            assert!(problem.contains(says), "{wrong:?}: {problem}");
        }
    }
}
