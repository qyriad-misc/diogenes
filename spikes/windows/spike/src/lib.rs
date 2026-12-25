//! Scaffolding shared by the W0–W5 spikes of decision 0005 (D11).
//!
//! None of this is product code. It is the smallest honest version of the
//! pieces the ruling names (a Win32 frame we own, the WinUI runtime started
//! without `Application::Start`, an island, the virtual list-view), written so
//! that each spike binary can ask its one question and log what Windows did.
#![cfg(windows)]

pub mod crash;
pub mod drag;
pub mod frame;
pub mod island;
pub mod listbench;
pub mod listview;
pub mod log;
pub mod msgloop;
pub mod prompt;
pub mod hello;
pub mod runtime;
pub mod seam;
pub mod ui_thread;
pub mod xaml;

pub use spike_winui_sys as winui;

/// UTF-16, NUL-terminated, for Win32 calls that take a `PCWSTR`.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Value of `--name=value` on the command line, if present.
pub fn arg_value(name: &str) -> Option<String> {
    let prefix = format!("--{name}=");
    std::env::args().find_map(|arg| arg.strip_prefix(&prefix).map(str::to_owned))
}

/// Whether the bare flag `--name` is on the command line.
pub fn arg_flag(name: &str) -> bool {
    let flag = format!("--{name}");
    std::env::args().any(|arg| arg == flag)
}
