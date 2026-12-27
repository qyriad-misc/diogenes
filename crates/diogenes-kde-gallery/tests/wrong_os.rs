//! 0009 D4.5: built for an OS KDE Plasma does not run on, `diogenes-kde-gallery` says
//! which platform it is for and the command that builds it, and
//! exits 2. This test exists only in such a build.

#![cfg(not(target_os = "linux"))]

use std::process::Command;

#[test]
fn says_which_platform_it_is_for_and_how_to_build_then_exits_2() {
    let output = Command::new(env!("CARGO_BIN_EXE_diogenes-kde-gallery"))
        .output()
        .expect("the binary under test was built by Cargo for this test");

    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "exit status; it said:\n{said}");
    assert!(said.contains("KDE Plasma"), "names the platform it is for; it said:\n{said}");
    assert!(said.contains("cargo build -p diogenes-kde-gallery"), "gives the build command; it said:\n{said}");
}
