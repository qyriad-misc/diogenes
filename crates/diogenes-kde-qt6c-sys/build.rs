//! Finds Qt 6 and KDE Frameworks 6, compiles the generated units
//! `wrappers.toml` lists and the hand-written supplement, and tells Cargo
//! what to link (0004 D2.7, D6).
//!
//! It writes only to `OUT_DIR` and fetches nothing (0009 D2). The Rust
//! declarations are checked in; `cargo xtask kde-bindings` writes them.

use std::path::PathBuf;

#[path = "build/sdk.rs"]
mod sdk;
#[path = "build/units.rs"]
mod units;

/// Set to skip the C++ entirely: the crate then has its declarations and
/// nothing behind them, which is enough for `cargo check` and `cargo clippy`
/// on a machine without Qt, and cannot link.
const DECLARATIONS_ONLY: &str = "DIOGENES_KDE_DECLARATIONS_ONLY";

fn main() {
    println!("cargo::rerun-if-env-changed={DECLARATIONS_ONLY}");
    for input in ["wrappers.toml", "vendor", "supplement"] {
        println!("cargo::rerun-if-changed={input}");
    }

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").expect("Cargo sets CARGO_CFG_TARGET_OS");
    let gui = std::env::var_os("CARGO_FEATURE_GUI").is_some();
    let core = std::env::var_os("CARGO_FEATURE_CORE").is_some();
    if target_os != "linux" || !core {
        return;
    }

    if std::env::var_os(DECLARATIONS_ONLY).is_some_and(|value| !value.is_empty() && value != "0") {
        println!(
            "cargo::warning={DECLARATIONS_ONLY} is set: the C++ of the KDE binding is not compiled. This is enough to \
             check Rust code against it; anything linked from this build will miss every Qt symbol."
        );
        return;
    }

    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR"));
    let selected = units::SelectedUnits::read(&root, gui);

    let sdk = match sdk::KdeSdkLocation::find(&selected.libraries) {
        Ok(sdk) => sdk,
        Err(failures) => {
            // A panic prints a location and a backtrace hint, which bury the
            // message; an error line is what a person should see.
            println!("cargo::error={}", sdk::explain_failures(&failures).replace('\n', "\ncargo::error="));
            std::process::exit(1);
        }
    };
    println!("cargo::rustc-env=DIOGENES_KDE_BUILT_AGAINST_QT={}", sdk.qt);
    println!("cargo::rustc-env=DIOGENES_KDE_BUILT_AGAINST_KF={}", sdk.kf);

    units::compile_and_link(&root, &selected, &sdk);
}
