//! `cargo xtask kde-check` (0004 D4), and the check of the cast table that
//! `kde-bindings --check` runs (0004 D3.2).
//!
//! The supplement is the only C++ of ours. What keeps it a supplement and
//! not a second frontend is mechanical: a line budget, no string literal, a
//! row per function saying what it projects. What keeps the toolkit generic
//! is that it depends on the raw binding and on nothing else of ours; what else
//! it is held to is in `toolkit.rs` (0038).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::toolkit::{ToolkitAsFound, ToolkitFigures};
use super::wrappers::SysCrate;
use super::{list_problems, read_text};
use crate::failure::{CommandFailure, CommandResult};

/// 0004 D4: `.h` and `.cpp` together, blank and comment lines not counted.
/// Passing it needs an amendment to that record.
const SUPPLEMENT_LINE_BUDGET: usize = 300;

const SUPPLEMENT_SOURCES: &[&str] = &["dio_kde_supplement.h", "dio_kde_supplement.cpp"];

#[derive(Debug, clap::Args)]
pub struct KdeCheckArgs {}

pub fn run(_args: KdeCheckArgs) -> CommandResult {
    let Checked { supplement_lines, toolkit } = check_all()?;
    println!("kde-check: the supplement is {supplement_lines} of {SUPPLEMENT_LINE_BUDGET} lines, holds no string, and explains every function.");
    println!("kde-check: {toolkit}");
    Ok(())
}

/// This command's check, as `cargo xtask check` runs it (0009 D8).
pub fn check() -> CommandResult {
    check_all().map(drop)
}

/// What was counted, when no rule is broken.
#[derive(Debug)]
struct Checked {
    supplement_lines: usize,
    toolkit: ToolkitFigures,
}

fn check_all() -> Result<Checked, CommandFailure> {
    let sys = SysCrate::locate();
    let supplement = sys.root.join("supplement");
    let mut problems = Vec::new();
    let mut counted = 0;

    for name in SUPPLEMENT_SOURCES {
        let source = without_comments(&read_text(&supplement.join(name))?);
        for (number, line) in source.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            counted += 1;
            if holds_string_literal(line) {
                problems.push(format!(
                    "{name}:{}: a string literal: `{}`. Text belongs to the plan, which reaches C++ as an argument (0004 D4)",
                    number + 1,
                    line.trim()
                ));
            }
        }
    }
    if counted > SUPPLEMENT_LINE_BUDGET {
        problems.push(format!(
            "{counted} counted lines, over the budget of {SUPPLEMENT_LINE_BUDGET}: re-argue hand-written against generated \
             for the class that needed them, and amend 0004 (its D4 and \"Revisit if\")"
        ));
    }
    for entry in list_directory(&supplement)? {
        let name = entry.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if name != "SUPPLEMENT.md" && !SUPPLEMENT_SOURCES.contains(&name.as_str()) {
            problems.push(format!("supplement/{name} is not one of the files whose lines are counted (0004 D2.3)"));
        }
    }

    let header = without_comments(&read_text(&supplement.join("dio_kde_supplement.h"))?);
    let exported = exported_functions(&header);
    let explained = explained_functions(&read_text(&supplement.join("SUPPLEMENT.md"))?);
    for function in exported.difference(&explained) {
        problems.push(format!("`{function}` has no row in SUPPLEMENT.md: name the symbol it projects and what the generator lacks"));
    }
    for function in explained.difference(&exported) {
        problems.push(format!("SUPPLEMENT.md explains `{function}`, which the header does not export"));
    }

    problems.extend(foreign_toolkit_dependencies(&sys)?);

    let toolkit = ToolkitAsFound::read(&sys)?;
    problems.extend(toolkit.problems()?);

    if problems.is_empty() {
        return Ok(Checked { supplement_lines: counted, toolkit: toolkit.figures()? });
    }
    Err(CommandFailure::CheckFailed { check: "kde-check", findings: list_problems(&problems) })
}

/// The text with every comment blanked, line numbers unchanged. The
/// supplement may hold no string literal, so a `//` inside one is not a case
/// this has to get right.
pub(super) fn without_comments(source: &str) -> String {
    let mut text = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(at) = rest.find("//").into_iter().chain(rest.find("/*")).min() {
        text.push_str(&rest[..at]);
        let (comment, after) = if rest[at..].starts_with("//") {
            rest[at..].split_at(rest[at..].find('\n').unwrap_or(rest.len() - at))
        } else {
            rest[at..].split_at(rest[at..].find("*/").map_or(rest.len() - at, |end| end + 2))
        };
        text.extend(comment.chars().filter(|&c| c == '\n'));
        rest = after;
    }
    text.push_str(rest);
    text
}

/// `#include "…"` and `extern "C"` use the character without being text.
fn holds_string_literal(line: &str) -> bool {
    let line = line.trim();
    !line.starts_with("#include") && line.replace("extern \"C\"", "").contains('"')
}

/// Names of the functions a C header declares, given without comments.
fn exported_functions(header: &str) -> BTreeSet<String> {
    header
        .match_indices("dio_kde_")
        .map(|(at, _)| &header[at..])
        .filter_map(|rest| {
            let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')?;
            rest[end..].starts_with('(').then(|| rest[..end].to_owned())
        })
        .collect()
}

/// Names in the first column of SUPPLEMENT.md's table.
fn explained_functions(markdown: &str) -> BTreeSet<String> {
    markdown
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split_once('`').map(|(name, _)| name.to_owned()))
        .collect()
}

/// 0004 D3: of our own crates, the toolkit depends on the `-sys` crate only.
fn foreign_toolkit_dependencies(sys: &SysCrate) -> Result<Vec<String>, CommandFailure> {
    let path = sys.toolkit_sources().with_file_name("Cargo.toml");
    let manifest: toml::Table = read_text(&path)?.parse().map_err(|error: toml::de::Error| CommandFailure::CouldNotRun {
        doing: format!("reading {}", path.display()),
        problem: error.to_string(),
        remedy: "correct the manifest".to_owned(),
    })?;
    let foreign = manifest
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(toml::Table::keys)
        .filter(|name| name.starts_with("diogenes-") || name.starts_with("archiver-"))
        .filter(|name| *name != "diogenes-kde-qt6c-sys")
        .map(|name| format!("diogenes-kde-toolkit depends on {name}; it may know the raw binding and nothing else of ours (0004 D3)"));
    Ok(foreign.collect())
}

/// Where the toolkit states which pointer casts are sound.
const UPCASTS: &str = "upcasts.rs";

/// The cast table against upstream's list of classes with a second base,
/// and every other file against the table (0004 D3.2).
///
/// A class with several bases is in INHERITANCE.md with its first base and
/// the others, so a chain through it is checked in full. One with a single
/// base is not listed there; that its table row names the right base is
/// checked at run time instead, where the toolkit compares each pointer with
/// what `QObject::qt_metacast` says.
pub fn check_upcasts(sys: &SysCrate) -> CommandResult {
    let table = sys.toolkit_sources().join(UPCASTS);
    let chains = read_chains(&read_text(&table)?);
    let bases = read_inheritance(&read_text(&sys.vendored().join("INHERITANCE.md"))?);
    let mut problems = Vec::new();

    if chains.is_empty() {
        problems.push(format!("{} holds no `primary_base_chains!` this command can read", table.display()));
    }
    for step in chains.iter().flat_map(|chain| chain.windows(2)) {
        let (derived, base) = (&step[0], &step[1]);
        if let Some(known) = bases.iter().find(|known| known.class == *derived)
            && known.first_base != *base
        {
            problems.push(format!(
                "{UPCASTS}: `{derived} => {base}`: the first base of {derived} is {}, and a pointer may be cast to that \
                 alone. Its other bases ({}) are reached through its own functions, never by a cast",
                known.first_base, known.other_bases
            ));
        }
    }

    let repository = sys.root.parent().and_then(Path::parent).expect("the -sys crate is in crates/");
    for directory in ["crates", "apps"] {
        for file in rust_files_below(&repository.join(directory))? {
            if file == table {
                continue;
            }
            for (number, line) in read_text(&file)?.lines().enumerate() {
                if line.trim_start().starts_with("unsafe impl") && line.contains("KdeUpcastsTo<") {
                    problems.push(format!("{}:{}: implements `KdeUpcastsTo` outside the table in {UPCASTS}", file.display(), number + 1));
                }
            }
        }
    }

    if problems.is_empty() {
        return Ok(());
    }
    Err(CommandFailure::CheckFailed { check: "the KDE toolkit's cast table", findings: list_problems(&problems) })
}

/// The rows `A => B => C;` of the `primary_base_chains!` invocation.
fn read_chains(source: &str) -> Vec<Vec<String>> {
    let Some((_, table)) = source.split_once("\nprimary_base_chains! {") else {
        return Vec::new();
    };
    let table = table.split_once("\n}").map_or(table, |(table, _)| table);
    without_comments(table)
        .split(';')
        .filter(|row| row.contains("=>"))
        .map(|row| row.split("=>").map(|class| class.trim().to_owned()).collect())
        .collect()
}

#[derive(Debug)]
struct SeveralBases {
    class: String,
    first_base: String,
    other_bases: String,
}

/// The rows of INHERITANCE.md's one table.
fn read_inheritance(markdown: &str) -> Vec<SeveralBases> {
    markdown
        .lines()
        .filter(|line| line.contains("<tr><td>"))
        .filter_map(|line| {
            let mut cells = line.split("<td>").skip(1).map(|cell| cell.replace("<code>", "").replace("</code>", ""));
            let mut next = || Some(cells.next()?.split("</td>").next()?.to_owned());
            Some(SeveralBases { class: next()?, first_base: next()?, other_bases: next()? })
        })
        .collect()
}

fn list_directory(directory: &Path) -> Result<Vec<PathBuf>, CommandFailure> {
    let listing = std::fs::read_dir(directory).and_then(|entries| entries.map(|entry| Ok(entry?.path())).collect());
    listing.map_err(|error: std::io::Error| CommandFailure::CouldNotRun {
        doing: format!("listing {}", directory.display()),
        problem: error.to_string(),
        remedy: "restore the directory from git".to_owned(),
    })
}

pub(super) fn rust_files_below(root: &Path) -> Result<Vec<PathBuf>, CommandFailure> {
    let mut files = Vec::new();
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for path in list_directory(&directory)? {
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// These need no libclang, so the bare suite runs them on every push.
    #[test]
    fn the_supplement_and_the_toolkit_keep_their_rules() {
        check().unwrap_or_else(|failure| panic!("{failure}"));
    }

    #[test]
    fn the_cast_table_agrees_with_upstream() {
        check_upcasts(&SysCrate::locate()).unwrap_or_else(|failure| panic!("{failure}"));
    }

    #[test]
    fn comments_are_not_counted_and_do_not_move_lines() {
        let blanked = without_comments("a; // \"b\"\n/* c\n d */ e;\n");
        assert_eq!(blanked, "a; \n\n e;\n");
    }

    #[test]
    fn a_string_is_a_string_and_a_linkage_specification_is_not() {
        assert!(holds_string_literal("\treturn QStringLiteral(\"Extract\");"));
        assert!(!holds_string_literal("extern \"C\" {"));
        assert!(!holds_string_literal("#include \"dio_kde_supplement.h\""));
    }

    #[test]
    fn a_second_base_is_read_from_upstreams_table() {
        let row = "  <tr><td><code>KXmlGuiWindow</code></td><td><code>KMainWindow</code></td>\
                   <td><code>KXMLGUIBuilder</code>, <code>KXMLGUIClient</code></td></tr>";
        let read = read_inheritance(row);
        assert_eq!((read[0].class.as_str(), read[0].first_base.as_str()), ("KXmlGuiWindow", "KMainWindow"));
        assert_eq!(read[0].other_bases, "KXMLGUIBuilder, KXMLGUIClient");
    }

    #[test]
    fn chains_are_read_across_lines() {
        let read = read_chains("macro_rules! x {}\n\nprimary_base_chains! {\n    // why\n    A => B\n        => C;\n    D => C;\n}\n");
        assert_eq!(read, [vec!["A", "B", "C"], vec!["D", "C"]]);
    }
}
