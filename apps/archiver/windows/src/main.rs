//! The Windows composition root: joins the definition, the checked-in
//! Windows plan, the store and the Windows realiser into the
//! program a user runs, and holds this app's hand-written regions for that
//! platform (0001 D7; 0009 D4.1).
//!
//! Cargo calls the executable `archiver-windows`; `cargo xtask stage` installs it
//! as `diogenes`, because KDE and GNOME share a target triple and two
//! executables of one name would collide in Cargo's output (0009 D4.2).
//!
//! Nothing is implemented here yet: roadmap package M8.Win-b
//! (`docs/roadmap.md`).

use std::process::ExitCode;

#[cfg(target_os = "windows")]
fn main() -> ExitCode {
    eprintln!(
        "archiver-windows: there is nothing to run yet. This program is roadmap package M8.Win-b \
         (docs/roadmap.md)."
    );
    ExitCode::from(EXIT_NOT_YET_IMPLEMENTED)
}

/// What this program is when it has been compiled for an OS Windows does
/// not run on (0009 D4.5): it says which platform it is for and how to build
/// for it, and exits 2. The crate still compiles there so that an editor's
/// whole-workspace check is clean on any host.
#[cfg(not(target_os = "windows"))]
fn main() -> ExitCode {
    eprintln!(
        "archiver-windows is Diogenes for Windows, and this executable was compiled for {}, where it \
         has nothing to run.",
        std::env::consts::OS
    );
    eprintln!("To build it for Windows:");
    eprintln!("    cargo xtask build windows");
    eprintln!("To build Diogenes for the platform you are on, name that platform instead:");
    eprintln!("    cargo xtask build <macos|kde|gnome>");
    ExitCode::from(EXIT_BUILT_FOR_THE_WRONG_OS)
}

/// Not success: nothing here may look as if it had worked.
#[cfg(target_os = "windows")]
const EXIT_NOT_YET_IMPLEMENTED: u8 = 1;

/// The exit status 0009 D4.5 rules for a product binary built for the wrong OS.
#[cfg(not(target_os = "windows"))]
const EXIT_BUILT_FOR_THE_WRONG_OS: u8 = 2;
