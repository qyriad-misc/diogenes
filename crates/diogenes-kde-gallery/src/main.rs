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
//! ruling states it. The gallery's plan is resolved by its build script (G7).
//!
//! | Module | |
//! |---|---|
//! | `definition` | the app: a cabinet of invented shells |
//! | `application` | what its operations do |
//! | `cabinet` | its rows, and who does what the store asks for |
//! | `played_job` | a job that does nothing, and says all that a job can say |
//! | `gallery` | all of it, and the plan, joined to the realiser |
//!
//! To see it: `nix develop --command tools/headless-run --desktop kde --screenshot out.png -- cargo run -p
//! diogenes-kde-gallery -- /any/file`, or without `headless-run` on a desktop. Cabinet > Lend Out goes through
//! every state of a job and every question.

// What needs `unsafe` belongs into `diogenes-kde-toolkit`, behind a safe function (0038 item 5.1).
#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(target_os = "linux")]
mod application;
#[cfg(target_os = "linux")]
mod cabinet;
#[cfg(target_os = "linux")]
mod definition;
#[cfg(target_os = "linux")]
mod gallery;
#[cfg(target_os = "linux")]
mod played_job;

/// How long a person has to look at each thing that a job says.
#[cfg(target_os = "linux")]
const PACE: std::time::Duration = std::time::Duration::from_millis(1500);

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use diogenes_realise_kde::{KdeSettingStorage, start_kde};

    let arguments: Vec<_> = std::env::args_os().collect();
    // For whoever compares it with what the running program exports (`tests/gallery.rs`).
    if arguments.get(1).is_some_and(|argument| argument == "--list-planned-actions") {
        let plan = &gallery::planned::GALLERY_PLAN;
        for name in plan.actions.iter().map(|action| &action.name).chain(plan.catalog_actions.iter().map(|action| &action.name)) {
            println!("{}", name.0);
        }
        return ExitCode::SUCCESS;
    }
    if let Some(problem) = start_again_where_kde_finds_us(&arguments) {
        eprintln!("diogenes-kde-gallery: it could not be started where KDE finds its menus: {problem}");
        return ExitCode::FAILURE;
    }

    let application = match start_kde(&definition::GALLERY, arguments) {
        Ok(application) => application,
        Err(problem) => {
            eprintln!("diogenes-kde-gallery: {problem}");
            return ExitCode::FAILURE;
        }
    };
    gallery::Gallery::new(application, Box::new(KdeSettingStorage::new(&gallery::planned::GALLERY_PLAN)), cabinet::JobPace::Every(PACE)).run()
}

/// KXmlGui reads the menus from a file in a directory of `XDG_DATA_DIRS`. Nothing installs the gallery, so its own
/// directory has to be among them before Qt starts, and a process may not change its environment safely. `None`: it
/// is there. Otherwise this returns only if it fails.
#[cfg(target_os = "linux")]
fn start_again_where_kde_finds_us(arguments: &[std::ffi::OsString]) -> Option<String> {
    use std::os::unix::process::CommandExt as _;
    use std::path::Path;

    let others = std::env::var_os("XDG_DATA_DIRS").filter(|list| !list.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    if std::env::split_paths(&others).any(|directory| directory == Path::new(gallery::DATA_DIRECTORY)) {
        return None;
    }
    let ours = std::iter::once(gallery::DATA_DIRECTORY.into()).chain(std::env::split_paths(&others));
    let (directories, program) = match (std::env::join_paths(ours), std::env::current_exe()) {
        (Ok(directories), Ok(program)) => (directories, program),
        (Err(problem), _) => return Some(problem.to_string()),
        (_, Err(problem)) => return Some(problem.to_string()),
    };
    Some(std::process::Command::new(program).args(arguments.iter().skip(1)).env("XDG_DATA_DIRS", directories).exec().to_string())
}

/// What this program is when it has been compiled for an OS KDE Plasma does
/// not run on (0009 D4.5): it says which platform it is for and how to build
/// for it, and exits 2. The crate still compiles there so that an editor's
/// whole-workspace check is clean on any host.
///
/// `cargo xtask build kde` builds the archiver and not this: nobody ships the
/// gallery, and 0009 D7.3's product table does not list it.
#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!(
        "diogenes-kde-gallery is the Diogenes KDE gallery for KDE Plasma, and this executable was compiled for {}, where it \
         has nothing to run.",
        std::env::consts::OS
    );
    eprintln!("To build it for KDE Plasma:");
    eprintln!("    nix develop --command cargo build -p diogenes-kde-gallery");
    ExitCode::from(EXIT_BUILT_FOR_THE_WRONG_OS)
}

/// The exit status 0009 D4.5 rules for a product binary built for the wrong OS.
#[cfg(not(target_os = "linux"))]
const EXIT_BUILT_FOR_THE_WRONG_OS: u8 = 2;
