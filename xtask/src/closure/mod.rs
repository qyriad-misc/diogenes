//! That the worker loads no GUI library (0008 §2; 0009 D7.4), read from the executable
//! itself, for all three systems and on any of them.
//!
//! `cargo xtask stage` holds every Linux product binary to its row of `ARCHIVER_PRODUCT`
//! before it lays it out. This holds the worker, which needs no toolkit to be built, on
//! whatever machine this runs on: as part of `cargo xtask check`, and as a test, by which it
//! runs on Linux, Windows and macOS for every push. The rule is held to by the same function,
//! `diogenes_buildkit::closure::check_linked_closure`.
//!
//! # How far each is followed
//!
//! - **Linux:** all the way: what the program needs, what that needs, and so on.
//! - **Windows:** the program's import table, and that for loading on first use, which is as
//!   much a link; and those of every DLL that lies beside the program. Not into the system's
//!   own. Which DLLs those load is Windows' affair and changes with it, and no other system has
//!   them to look at.
//! - **macOS:** the program's load commands, weak and lazy ones too. The system's libraries are
//!   in no file since macOS 11, but in the loader's cache, so what they load cannot be read. A
//!   library of the app's own, which would be found by `@rpath`, is not followed: there is none.
//!
//! What is opened later, with `dlopen` or `LoadLibrary`, is in none of these.

mod reading;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use diogenes_buildkit::closure::{ForbiddenLibrary, LinkedLibraryRule, check_linked_closure};

use crate::failure::{CommandFailure, CommandResult};
use crate::stage::repository_root;
use reading::{ExecutableFormat, linked_closure};

const CHECK: &str = "the worker's linked closure (0009 D7.4)";
const WORKER: &str = "diogenes-job";

const NO_GUI: &str = "the worker links no GUI library (0008; 0009 D7.4)";

const fn gui(name: &'static str, comes_through: &'static str) -> ForbiddenLibrary {
    ForbiddenLibrary { name, because: NO_GUI, comes_through }
}

/// Both toolkits, as in `ARCHIVER_PRODUCT`, and what a window on Linux is made with by whatever
/// else makes one.
const LINUX_GUI_LIBRARIES: &[ForbiddenLibrary] = &[
    gui("libQt6Gui.so", "diogenes-kde-qt6c-sys"),
    gui("libQt6Widgets.so", "diogenes-kde-qt6c-sys"),
    gui("libgtk-", "gtk4-sys"),
    gui("libadwaita-", "libadwaita-sys"),
    gui("libX11.so", "x11"),
    gui("libxcb.so", "xcb"),
    gui("libwayland-client.so", "wayland-sys"),
];

/// In lower case, as they are compared.
///
/// `shell32.dll` and `ole32.dll` are not here, although each loads `user32.dll` for itself: they
/// are also the way to what is no window, such as the mark that says where a file came from.
const WINDOWS_GUI_LIBRARIES: &[ForbiddenLibrary] = &[
    gui("user32", "windows-sys"),
    gui("gdi32", "windows-sys"),
    gui("comctl32", "windows-sys"),
    gui("comdlg32", "windows-sys"),
    gui("uxtheme", "windows-sys"),
    gui("dwmapi", "windows-sys"),
    gui("dcomp", "windows-sys"),
    gui("d2d1", "windows-sys"),
    gui("d3d11", "windows-sys"),
    gui("uiautomationcore", "windows-sys"),
    gui("coremessaging", "windows-sys"),
    gui("microsoft.ui", "diogenes-winui-sys"),
    gui("microsoft.windowsappruntime", "diogenes-winui-sys"),
];

/// Frameworks, by the name of their binary.
const MACOS_GUI_LIBRARIES: &[ForbiddenLibrary] = &[
    gui("AppKit", "objc2-app-kit"),
    gui("Cocoa", "objc2-app-kit"),
    gui("Carbon", "objc2-app-kit"),
    gui("HIToolbox", "objc2-app-kit"),
    gui("SwiftUI", "diogenes-realise-macos"),
    gui("UIKit", "objc2-ui-kit"),
    gui("QuartzCore", "objc2-quartz-core"),
    gui("CoreGraphics", "objc2-core-graphics"),
];

/// What the worker may load. `links` is what every Rust program on that system asks for: a
/// reader that finds nothing would otherwise find nothing wrong.
fn worker_rule(format: ExecutableFormat) -> LinkedLibraryRule {
    let (links, never_loads): (&[&str], _) = match format {
        ExecutableFormat::Elf => (&["libc.so"], LINUX_GUI_LIBRARIES),
        ExecutableFormat::Pe => (&["kernel32"], WINDOWS_GUI_LIBRARIES),
        ExecutableFormat::MachO => (&["libSystem"], MACOS_GUI_LIBRARIES),
    };
    LinkedLibraryRule { links, never_loads, never_links: &[] }
}

/// For `cargo xtask check`.
pub fn check() -> CommandResult {
    println!("closure: {}", look_at_the_worker()?);
    Ok(())
}

/// Looks at the worker that `DIOGENES_JOB_WORKER` names, of whichever system it is, or else
/// builds this one's.
fn look_at_the_worker() -> Result<String, CommandFailure> {
    let worker = match std::env::var_os("DIOGENES_JOB_WORKER").filter(|named| !named.is_empty()) {
        Some(named) => PathBuf::from(named),
        None => built_worker()?,
    };
    check_worker(&worker)
}

/// What was found, if nothing is wrong with it.
fn check_worker(worker: &Path) -> Result<String, CommandFailure> {
    let (format, closure) = linked_closure(worker).map_err(|error| CommandFailure::CouldNotRun {
        doing: format!("reading what {WORKER} loads"),
        problem: error.to_string(),
        remedy: "it has to be a 64-bit executable of Linux, Windows or macOS. If DIOGENES_JOB_WORKER is set, it says which file".to_owned(),
    })?;
    let violations = check_linked_closure(&closure, &worker_rule(format), WORKER);
    if violations.is_empty() {
        let names: Vec<&str> = closure.libraries.keys().map(String::as_str).collect();
        return Ok(format!("{} loads no GUI library, but {}", worker.display(), names.join(", ")));
    }
    let violations: Vec<String> = violations.into_iter().map(|violation| format!("- {}", violation.0)).collect();
    Err(CommandFailure::CheckFailed { check: CHECK, findings: format!("{}\n{}", worker.display(), violations.join("\n")) })
}

/// By an invocation of Cargo of its own: built together with an app, the worker would get the
/// app's features (0009 D7.2).
fn built_worker() -> Result<PathBuf, CommandFailure> {
    let doing = || format!("building {WORKER}");
    let cargo = std::env::var_os("CARGO").unwrap_or("cargo".into());
    let output = Command::new(cargo)
        .current_dir(repository_root())
        .args(["build", "--locked", "--package", WORKER, "--message-format", "json-render-diagnostics"])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| CommandFailure::CouldNotRun {
            doing: doing(),
            problem: format!("Cargo did not start: {error}"),
            remedy: "install Rust with rustup (https://rustup.rs)".to_owned(),
        })?;
    let executable = String::from_utf8_lossy(&output.stdout).lines().rev().find_map(|line| {
        let message: serde_json::Value = serde_json::from_str(line).ok()?;
        (message["target"]["name"] == WORKER).then(|| message["executable"].as_str().map(PathBuf::from))?
    });
    executable.filter(|_| output.status.success()).ok_or_else(|| CommandFailure::CouldNotRun {
        doing: doing(),
        problem: format!("Cargo ended with {}; what it says is above", output.status),
        remedy: format!("mend that, or see it alone with: cargo build -p {WORKER}"),
    })
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use super::*;

    /// The check itself, on every system that the bare-host suite runs on. What it found is
    /// printed past the harness, which keeps what a passing test prints: nobody here has the
    /// other two systems to look on.
    #[test]
    #[expect(clippy::explicit_write, reason = "`eprintln!` is what the harness keeps")]
    fn the_worker_loads_no_gui_library() {
        let found = look_at_the_worker().unwrap_or_else(|failure| panic!("{failure}"));
        writeln!(std::io::stderr(), "observed: {found}").unwrap();
    }

    fn refused(name: &str, bytes: &[u8]) -> String {
        let path = std::env::temp_dir().join(format!("diogenes-closure-{}-{name}", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        let checked = check_worker(&path);
        std::fs::remove_file(&path).unwrap();
        checked.map_or_else(|failure| failure.to_string(), |found| panic!("{found}"))
    }

    /// Neither has a linker here, so the smallest files that say it are made by hand.
    #[test]
    fn a_window_library_is_refused_on_the_systems_that_this_is_not() {
        let windows = refused("windows.exe", &reading::tests::pe(&["KERNEL32.dll", "USER32.dll"], &["COMCTL32.dll"]));
        assert!(windows.contains("it loads user32.dll") && windows.contains("cargo tree -p diogenes-job -i windows-sys"), "{windows}");
        assert!(windows.contains("it loads comctl32.dll"), "loading it later is linking it, too: {windows}");

        let system = "/usr/lib/libSystem.B.dylib";
        let macos = refused("macos", &reading::tests::macho(&[system, "/System/Library/Frameworks/AppKit.framework/Versions/C/AppKit"]));
        assert!(macos.contains("it loads AppKit") && !macos.contains("libSystem"), "{macos}");
    }

    #[test]
    fn a_file_in_which_nothing_is_found_does_not_pass() {
        assert!(refused("empty.exe", &reading::tests::pe(&[], &[])).contains("it is not linked with kernel32*"));
        assert!(refused("empty", &reading::tests::macho(&[])).contains("it is not linked with libSystem*"));
        assert!(refused("script", b"#!/bin/sh\n").contains("could not"));
    }
}
