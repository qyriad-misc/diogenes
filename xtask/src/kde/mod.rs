//! The three commands that keep the KDE binding honest (0004 D2, D4):
//! `kde-vendor`, `kde-bindings` and `kde-check`. They share this directory
//! because one roadmap package, M1.M, owns all three.
//!
//! All three read `wrappers.toml`, the list of generated C++ units the
//! binding is made of (`wrappers.rs`).

pub mod bindings;
pub mod check;
pub mod vendor;

mod callbacks;
mod toolkit;
mod wrappers;

use std::path::Path;

use crate::failure::CommandFailure;

fn read_text(path: &Path) -> Result<String, CommandFailure> {
    std::fs::read_to_string(path).map_err(|error| CommandFailure::CouldNotRun {
        doing: format!("reading {}", path.display()),
        problem: error.to_string(),
        remedy: "restore the file from git; every file the KDE binding commands read is checked in".to_owned(),
    })
}

fn write_file(path: &Path, content: &[u8]) -> Result<(), CommandFailure> {
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, content));
    written.map_err(|error| CommandFailure::CouldNotRun {
        doing: format!("writing {}", path.display()),
        problem: error.to_string(),
        remedy: "make the path writable".to_owned(),
    })
}

/// "1 problem:" or "3 problems:", then one per line.
fn list_problems(problems: &[String]) -> String {
    let count = match problems.len() {
        1 => "1 problem".to_owned(),
        several => format!("{several} problems"),
    };
    format!("{count}:\n  - {}", problems.join("\n  - "))
}
