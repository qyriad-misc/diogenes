//! Runs one spike on a real Windows desktop and records what happened:
//! launches the spike, waits for its log markers, injects keyboard and mouse
//! input with `SendInput`, takes screenshots, and dumps the UI Automation tree
//! as text. Everything lands in `--out`.
//!
//! ```text
//! spike-driver <w0|w1|w2|w3|w4|w5> --msvc DIR [--gnullvm DIR] --runtime DIR --out DIR
//! ```
//!
//! `--msvc` and `--gnullvm` hold the spike executables built for each target;
//! `--runtime` is the staged Windows App Runtime (`stage-winappsdk --runtime-out`).
//! The driver assembles the directory layouts each run needs from those.
//!
//! It is the prototype of decision 0005's `xtask verify-windows`, and a
//! Windows program only.

#[cfg(windows)]
mod capture;
#[cfg(windows)]
mod harness;
#[cfg(windows)]
mod input;
#[cfg(windows)]
mod scenarios;
#[cfg(windows)]
mod uia;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    harness::main()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("spike-driver drives a Windows desktop; build it for a Windows target.");
}
