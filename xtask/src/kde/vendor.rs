//! `cargo xtask kde-vendor --from <checkout> | --check` (0004 D2.3, D2.4).
//!
//! `--from` copies the units `wrappers.toml` names out of a checkout of
//! libqt6c into the `-sys` crate and records what it copied, with a hash of
//! every file. `--check` verifies the record: every listed unit is there,
//! nothing else is, and no byte was edited.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::wrappers::SysCrate;
use super::{list_problems, read_text, write_file};
use crate::failure::{CommandFailure, CommandResult};

/// Where the vendored files come from.
const UPSTREAM: &str = "https://github.com/rcalixte/libqt6c";

#[derive(Debug, clap::Args)]
#[group(id = "kde-vendor-mode", required = true, multiple = false, args = ["from", "check"])]
pub struct KdeVendorArgs {
    /// Copy the units wrappers.toml names from this git checkout of libqt6c, and record their hashes
    #[arg(long, value_name = "CHECKOUT")]
    from: Option<PathBuf>,

    /// Verify that what is vendored is what wrappers.toml and VENDOR.toml say, unedited
    #[arg(long)]
    check: bool,

    /// With --from: take the checkout's HEAD even though it is not the pinned commit
    ///
    /// Moving the pin is a commit of its own, whose message lists every
    /// binding whose signature changed (0004 D2.4).
    #[arg(long, requires = "from")]
    move_pin: bool,
}

/// `VENDOR.toml`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VendorRecord {
    upstream: String,
    commit: String,
    /// SHA-256 by path, relative to the root of the upstream tree.
    sha256: BTreeMap<String, String>,
}

const RECORD_HEADER: &str = "\
# What `vendor/libqt6c/` holds, and from where. Written by `cargo xtask
# kde-vendor --from <checkout>`; `--check` verifies every hash. The files are
# never edited (0004 D2.4): a fix is a supplement entry or an upstream change.
";

pub fn run(args: KdeVendorArgs) -> CommandResult {
    match args.from {
        Some(checkout) => vendor_from(&checkout, args.move_pin),
        None => {
            check()?;
            println!("kde-vendor --check: every vendored file is listed, and is what upstream published.");
            Ok(())
        }
    }
}

fn vendor_from(checkout: &Path, move_pin: bool) -> CommandResult {
    let sys = SysCrate::locate();
    let wanted = sys.wrappers()?.vendored_files();
    let head = String::from_utf8_lossy(&git(checkout, &["rev-parse", "HEAD"])?).trim().to_owned();

    let previous = sys.vendor_record().exists().then(|| read_record(&sys)).transpose()?;
    if let Some(previous) = &previous
        && previous.commit != head
        && !move_pin
    {
        return Err(CommandFailure::CouldNotRun {
            doing: format!("vendoring from {}", checkout.display()),
            problem: format!("its HEAD is {head}, and the pinned commit is {}", previous.commit),
            remedy: format!(
                "`git -C {} checkout {}`; or, to move the pin on purpose, add --move-pin and commit the result on its \
                 own, with a message that lists every binding whose signature changed (0004 D2.4)",
                checkout.display(),
                previous.commit
            ),
        });
    }

    // Read from the commit, not from the work tree: a checkout someone has
    // edited still yields exactly what upstream published.
    let mut contents = Vec::new();
    for file in &wanted {
        contents.push((file, git(checkout, &["cat-file", "blob", &format!("{head}:{file}")])?));
    }

    let mut sha256 = BTreeMap::new();
    for (file, content) in contents {
        write_file(&sys.vendored().join(file), &content)?;
        sha256.insert(file.clone(), hex_sha256(&content));
    }

    // Only what this command itself once recorded is removed.
    for stale in previous.iter().flat_map(|record| record.sha256.keys()).filter(|file| !sha256.contains_key(*file)) {
        let path = sys.vendored().join(stale);
        if path.exists() {
            std::fs::remove_file(&path).map_err(|error| CommandFailure::CouldNotRun {
                doing: format!("removing {}, which wrappers.toml no longer lists", path.display()),
                problem: error.to_string(),
                remedy: "remove it by hand and run the command again".to_owned(),
            })?;
        }
    }

    let count = sha256.len();
    let record = VendorRecord { upstream: UPSTREAM.to_owned(), commit: head, sha256 };
    let text = toml::to_string(&record).expect("a table of strings is always representable in TOML");
    write_file(&sys.vendor_record(), format!("{RECORD_HEADER}{text}").as_bytes())?;
    println!("kde-vendor: {count} files from {UPSTREAM} at {}", record.commit);
    println!("Now run `cargo xtask kde-bindings --write`.");
    Ok(())
}

/// `kde-vendor --check`, as `cargo xtask check` runs it too (0009 D8).
pub fn check() -> CommandResult {
    let sys = SysCrate::locate();
    let wanted = sys.wrappers()?.vendored_files();
    let record = read_record(&sys)?;

    let mut problems = Vec::new();
    for file in &wanted {
        let Some(recorded) = record.sha256.get(file) else {
            problems.push(format!("{file} is needed by wrappers.toml and was never vendored"));
            continue;
        };
        match std::fs::read(sys.vendored().join(file)) {
            Ok(content) if hex_sha256(&content) == *recorded => {}
            Ok(_) => problems.push(format!("{file} was edited: its hash is not the recorded one")),
            Err(error) => problems.push(format!("{file} cannot be read: {error}")),
        }
    }
    for file in record.sha256.keys().filter(|file| !wanted.contains(file)) {
        problems.push(format!("{file} is recorded in VENDOR.toml and wrappers.toml does not need it"));
    }
    for file in files_below(&sys.vendored())? {
        if !record.sha256.contains_key(&file) {
            problems.push(format!("{file} is in vendor/libqt6c/ and VENDOR.toml does not record it"));
        }
    }

    if problems.is_empty() {
        return Ok(());
    }
    Err(CommandFailure::CheckFailed {
        check: "kde-vendor --check",
        findings: format!(
            "{}\n\
             Vendored files are never edited by hand. To make them match wrappers.toml again:\n    \
             git clone {UPSTREAM} && git -C libqt6c checkout {}\n    \
             cargo xtask kde-vendor --from libqt6c",
            list_problems(&problems),
            record.commit
        ),
    })
}

fn read_record(sys: &SysCrate) -> Result<VendorRecord, CommandFailure> {
    let path = sys.vendor_record();
    toml::from_str(&read_text(&path)?).map_err(|error| CommandFailure::CouldNotRun {
        doing: format!("reading {}", path.display()),
        problem: error.to_string(),
        remedy: "restore it from git; `cargo xtask kde-vendor --from <checkout>` writes it".to_owned(),
    })
}

fn git(checkout: &Path, arguments: &[&str]) -> Result<Vec<u8>, CommandFailure> {
    let failed = |problem: String| CommandFailure::CouldNotRun {
        doing: format!("running `git {}` in {}", arguments.join(" "), checkout.display()),
        problem,
        remedy: format!("give --from a git checkout of {UPSTREAM}, and only units that exist in it"),
    };
    let output = Command::new("git").arg("-C").arg(checkout).args(arguments).output().map_err(|error| failed(error.to_string()))?;
    if !output.status.success() {
        return Err(failed(String::from_utf8_lossy(&output.stderr).trim().to_owned()));
    }
    Ok(output.stdout)
}

fn hex_sha256(content: &[u8]) -> String {
    Sha256::digest(content).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Every file below `root`, relative to it, with `/` between components on every host.
fn files_below(root: &Path) -> Result<Vec<String>, CommandFailure> {
    let mut files = Vec::new();
    let mut directories = vec![PathBuf::new()];
    while let Some(directory) = directories.pop() {
        let listing = std::fs::read_dir(root.join(&directory)).and_then(Iterator::collect::<Result<Vec<_>, _>>);
        let entries = listing.map_err(|error| CommandFailure::CouldNotRun {
            doing: format!("listing {}", root.join(&directory).display()),
            problem: error.to_string(),
            remedy: "restore the directory from git".to_owned(),
        })?;
        for entry in entries {
            let relative = directory.join(entry.file_name());
            if entry.path().is_dir() {
                directories.push(relative);
            } else {
                let components: Vec<_> = relative.components().map(|part| part.as_os_str().to_string_lossy()).collect();
                files.push(components.join("/"));
            }
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    /// So that the bare suite, which every push runs, notices an edited
    /// vendored file even before `cargo xtask check` can be green.
    #[test]
    fn the_vendored_units_are_what_the_record_says() {
        super::check().unwrap_or_else(|failure| panic!("{failure}"));
    }
}
