//! The KDE gallery: a small application that is not the archiver, with its
//! own definition and plan of invented actions. A realiser feature the
//! gallery cannot exercise with invented data is not app-independent
//! (0004 D7).
//!
//! It has no engine: it plays the job host itself, posting the messages a
//! job would, and so depends on `diogenes-job-model` and
//! `diogenes-job-proto` and never on `diogenes-archive-model`. The day its
//! job view needs an archive type to compile, the library has failed the
//! test, and the remedy is not to add the edge (0012 C5.5, E3).
//!
//! The layer `product-binary` is `ARCHITECTURE.md`'s assignment (G8); no
//! ruling states it. Who resolves the gallery's plan is open (G7).
//!
//! Nothing is implemented here yet: roadmap package M3.I
//! (`docs/roadmap.md`).

// What needs `unsafe` belongs into `diogenes-kde-toolkit`, behind a safe function (0038 item 5.1).
#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    eprintln!(
        "diogenes-kde-gallery: there is nothing to run yet. This program is roadmap package M3.I \
         (docs/roadmap.md)."
    );
    ExitCode::from(EXIT_NOT_YET_IMPLEMENTED)
}

/// What this program is when it has been compiled for an OS KDE Plasma does
/// not run on (0009 D4.5): it says which platform it is for and how to build
/// for it, and exits 2. The crate still compiles there so that an editor's
/// whole-workspace check is clean on any host.
///
/// Not fixed by a ruling: that `cargo xtask build kde` is the command which
/// builds the gallery. 0009 D4.5 speaks of product binaries, the gallery is
/// one only by `ARCHITECTURE.md`'s assignment (G8), and 0009 D7.3's product
/// table does not list it. Correct this message when roadmap package M3.I
/// knows the command.
#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!(
        "diogenes-kde-gallery is the Diogenes KDE gallery for KDE Plasma, and this executable was compiled for {}, where it \
         has nothing to run.",
        std::env::consts::OS
    );
    eprintln!("To build it for KDE Plasma:");
    eprintln!("    cargo xtask build kde");
    ExitCode::from(EXIT_BUILT_FOR_THE_WRONG_OS)
}

/// Not success: nothing here may look as if it had worked.
#[cfg(target_os = "linux")]
const EXIT_NOT_YET_IMPLEMENTED: u8 = 1;

/// The exit status 0009 D4.5 rules for a product binary built for the wrong OS.
#[cfg(not(target_os = "linux"))]
const EXIT_BUILT_FOR_THE_WRONG_OS: u8 = 2;
