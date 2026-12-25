//! `layout --report`: lines of Rust per layer and platform (0009 D4.4).
//!
//! This is the number VISION.md's "a developer reading the codebase should
//! find most of it shared" is judged by. If the shared fraction falls
//! milestone over milestone, that is a result of the experiment and should be
//! said (0009 "Revisit if"; docs/roadmap.md, risk 10).
//!
//! What is counted, none of it fixed by a ruling: every `.rs` file under a
//! workspace crate's directory, outside any `target/`. `code` leaves out
//! blank lines and lines holding only a `//` comment; `lines` is every line.
//! Generated and vendored Rust (the plans, the committed bindings) is
//! counted like any other, because no ruling says to set it apart; the
//! report says so in its own output so that nobody reads the number as
//! hand-written code.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use super::graph::{CrateLayer, CratePlatform, CrateRole, WorkspaceGraph};
use super::rules::ALLOWED_UI_TO_ENGINE_EDGES;

/// Lines of Rust in some set of files.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RustLineCount {
    /// Neither blank nor only a `//` comment. A doc comment is a comment.
    pub code: usize,
    /// Every line.
    pub lines: usize,
}

impl RustLineCount {
    pub fn of_source(source: &str) -> RustLineCount {
        let is_code = |line: &&str| {
            let line = line.trim();
            !line.is_empty() && !line.starts_with("//")
        };
        RustLineCount { code: source.lines().filter(is_code).count(), lines: source.lines().count() }
    }

    fn add(&mut self, other: RustLineCount) {
        self.code += other.code;
        self.lines += other.lines;
    }
}

/// One row of the report: the crates of one layer written for one platform.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutReportRow {
    pub crates: usize,
    pub count: RustLineCount,
}

/// The whole report, as data; `render` words it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutReport {
    pub rows: BTreeMap<CrateRole, LayoutReportRow>,
    /// Crates left out because their metadata does not say what they are.
    pub crates_without_a_role: Vec<String>,
}

impl LayoutReport {
    pub fn of(graph: &WorkspaceGraph) -> Result<LayoutReport, String> {
        let mut report = LayoutReport::default();

        for krate in graph.crates.values() {
            let Ok(role) = krate.role else {
                report.crates_without_a_role.push(krate.name.clone());
                continue;
            };
            let row = report.rows.entry(role).or_default();
            row.crates += 1;
            row.count.add(count_rust_under(&graph.root.join(&krate.directory))?);
        }

        Ok(report)
    }

    fn total(&self, of: impl Fn(&CrateRole) -> bool) -> RustLineCount {
        let mut total = RustLineCount::default();
        for (role, row) in &self.rows {
            if of(role) {
                total.add(row.count);
            }
        }
        total
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        // Writing to a String cannot fail.
        let mut line = |text: String| writeln!(out, "{text}").expect("writing to a String");

        line("Lines of Rust per layer and platform (0009 D4.4)".to_owned());
        line("  counted: every .rs file under each workspace crate, generated and vendored files included.".to_owned());
        line("  code:    lines that are neither blank nor only a `//` comment.".to_owned());
        line(String::new());

        line(format!("{:<16}{:<10}{:>7}{:>10}{:>10}", "layer", "platform", "crates", "code", "lines"));
        for layer in CrateLayer::EVERY {
            for platform in CratePlatform::EVERY {
                if let Some(row) = self.rows.get(&CrateRole { layer, platform }) {
                    line(format!("{layer:<16}{platform:<10}{:>7}{:>10}{:>10}", row.crates, row.count.code, row.count.lines));
                }
            }
        }

        let everything = self.total(|_| true);
        line(String::new());
        line("by platform:".to_owned());
        for platform in CratePlatform::EVERY {
            let count = self.total(|role| role.platform == platform);
            line(format!("  {platform:<10}{:>10} code{:>8}", count.code, percent(count.code, everything.code)));
        }

        // The build's own code is not the product: the fraction is of what ships.
        let product = self.total(|role| role.layer != CrateLayer::Build);
        let shared = self.total(|role| role.layer != CrateLayer::Build && role.platform == CratePlatform::All);
        line(String::new());
        line(format!(
            "shared: {} of {} code lines outside the build layer are in crates for all platforms ({}).",
            shared.code,
            product.code,
            percent(shared.code, product.code).trim()
        ));

        line(String::new());
        line("UI-to-engine edges on the allow-list (0009 D4.4):".to_owned());
        for allowed in ALLOWED_UI_TO_ENGINE_EDGES {
            line(format!("  {} → {} ({}): {}", allowed.from, allowed.to, allowed.decision, allowed.reason));
        }

        if !self.crates_without_a_role.is_empty() {
            line(String::new());
            line(format!(
                "NOT COUNTED, because their metadata does not say what they are (run `cargo xtask layout --check`): {}",
                self.crates_without_a_role.join(", ")
            ));
        }

        out
    }
}

fn percent(part: usize, whole: usize) -> String {
    if whole == 0 {
        return format!("{:>6}", "n/a");
    }
    format!("{:>5.1}%", part as f64 * 100.0 / whole as f64)
}

/// Counts the `.rs` files under `directory`, outside any `target/`.
fn count_rust_under(directory: &Path) -> Result<RustLineCount, String> {
    let mut total = RustLineCount::default();

    let entries = std::fs::read_dir(directory).map_err(|error| format!("could not list {}: {error}", directory.display()))?;
    for entry in entries {
        let path = entry.map_err(|error| format!("could not list {}: {error}", directory.display()))?.path();

        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                total.add(count_rust_under(&path)?);
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            // Read as bytes: a vendored or generated file need not be UTF-8 for its lines to count.
            let bytes = std::fs::read(&path).map_err(|error| format!("could not read {}: {error}", path.display()))?;
            total.add(RustLineCount::of_source(&String::from_utf8_lossy(&bytes)));
        }
    }

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_leaves_out_blank_lines_and_comment_lines() {
        let source = "//! What this is for.\n\nuse std::fmt;\n\n// Why.\nfn main() {} // trailing\n";

        assert_eq!(RustLineCount::of_source(source), RustLineCount { code: 2, lines: 6 });
    }

    #[test]
    fn the_report_has_a_row_per_layer_and_platform_and_says_the_shared_fraction() {
        let mut report = LayoutReport::default();
        let mut put = |layer, platform, crates, code| {
            report.rows.insert(CrateRole { layer, platform }, LayoutReportRow { crates, count: RustLineCount { code, lines: code + 10 } });
        };
        put(CrateLayer::UiPure, CratePlatform::All, 3, 300);
        put(CrateLayer::UiPure, CratePlatform::Kde, 1, 50);
        put(CrateLayer::UiToolkit, CratePlatform::Kde, 3, 50);
        put(CrateLayer::Build, CratePlatform::All, 3, 1000);

        let said = report.render();

        assert!(said.contains("ui-pure         all             3       300       310"), "{said}");
        assert!(said.contains("ui-toolkit      kde             3        50        60"), "{said}");
        // The build layer is not part of what ships, so it is not in the fraction.
        assert!(said.contains("shared: 300 of 400 code lines outside the build layer are in crates for all platforms (75.0%)."), "{said}");
        assert!(said.contains("diogenes-store → diogenes-job-proto"), "{said}");
    }
}
