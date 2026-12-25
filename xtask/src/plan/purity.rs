//! The half of 0001 D1.4 that clippy cannot see: a pure crate may not ask which
//! machine it is compiled for.
//!
//! `clippy.toml` at the root bans the functions, types and macros. It cannot ban an
//! attribute or a constant, so this reads the source for `#[cfg]`, `#[cfg_attr]` and
//! `cfg!` with a predicate about the target, and for `std::env::consts`. A plan that
//! depended on one would come out differently on another host.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::failure::CommandFailure;

/// The pure crates (0001 D7; 0009 D4.4), each by its directory. `layout --check`
/// holds the same crates to their dependencies, by their metadata.
const PURE_CRATES: &[&str] = &[
    "crates/diogenes-ui-hints",
    "crates/diogenes-ui-model",
    "crates/diogenes-plan",
    "crates/diogenes-idiom-macos",
    "crates/diogenes-idiom-windows",
    "crates/diogenes-idiom-kde",
    "crates/diogenes-idiom-gnome",
    "crates/diogenes-build-model",
    "apps/archiver/definition",
    "apps/archiver/idiom",
];

/// Every place where a pure crate asks about the machine.
pub fn impurities(root: &Path) -> Result<Vec<String>, CommandFailure> {
    let mut found = Vec::new();
    for krate in PURE_CRATES {
        for path in rust_files(&root.join(krate).join("src"))? {
            let source = std::fs::read_to_string(&path).map_err(|error| could_not_read(&path, &error.to_string()))?;
            let shown = path.strip_prefix(root).unwrap_or(&path).display().to_string();
            found.extend(impurities_in(&source).map_err(|error| could_not_read(&path, &error.to_string()))?.into_iter().map(|(line, asks)| {
                format!(
                    "{shown}:{line} asks about the machine it is compiled for: `{asks}`. A pure crate may not (0001 D1.4), or a plan \
                     would differ between hosts. If platforms differ here, take a `Platform` as a value"
                )
            }));
        }
    }
    Ok(found)
}

fn rust_files(directory: &Path) -> Result<Vec<PathBuf>, CommandFailure> {
    let mut files = Vec::new();
    let entries = std::fs::read_dir(directory).map_err(|error| could_not_read(directory, &error.to_string()))?;
    for entry in entries {
        let path = entry.map_err(|error| could_not_read(directory, &error.to_string()))?.path();
        if path.is_dir() {
            files.append(&mut rust_files(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files.sort(); // A directory lists in an order of its own.
    Ok(files)
}

fn could_not_read(path: &Path, problem: &str) -> CommandFailure {
    CommandFailure::CouldNotRun {
        doing: format!("reading {} for `plan --check`", path.display()),
        problem: problem.to_owned(),
        remedy: "make it readable Rust. If a pure crate was moved or renamed, correct PURE_CRATES in xtask/src/plan/purity.rs".to_owned(),
    }
}

/// The line, and what is asked there.
fn impurities_in(source: &str) -> syn::Result<Vec<(usize, String)>> {
    let mut scan = Scan::default();
    scan.visit_file(&syn::parse_file(source)?);
    Ok(scan.found)
}

#[derive(Debug, Default)]
struct Scan {
    found: Vec<(usize, String)>,
}

impl Scan {
    fn condition(&mut self, line: usize, condition: &proc_macro2::TokenStream) {
        if names_the_target(condition) {
            self.found.push((line, format!("cfg({condition})")));
        }
    }
}

impl<'ast> Visit<'ast> for Scan {
    fn visit_attribute(&mut self, attribute: &'ast syn::Attribute) {
        if (attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr"))
            && let syn::Meta::List(list) = &attribute.meta
        {
            // Of `cfg_attr`, only what comes before the first comma is a question.
            let is_comma = |token: &proc_macro2::TokenTree| matches!(token, proc_macro2::TokenTree::Punct(mark) if mark.as_char() == ',');
            let asks = list.tokens.clone().into_iter().take_while(|token| !is_comma(token)).collect();
            self.condition(attribute.span().start().line, &asks);
        }
    }

    fn visit_macro(&mut self, invoked: &'ast syn::Macro) {
        if invoked.path.segments.last().is_some_and(|name| name.ident == "cfg") {
            self.condition(invoked.span().start().line, &invoked.tokens);
        }
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let names: Vec<String> = path.segments.iter().map(|segment| segment.ident.to_string()).collect();
        if names.windows(2).any(|pair| pair == ["env", "consts"]) {
            self.found.push((path.span().start().line, names.join("::")));
        }
        syn::visit::visit_path(self, path);
    }

    fn visit_use_path(&mut self, used: &'ast syn::UsePath) {
        if used.ident == "env" && imports_consts(&used.tree) {
            self.found.push((used.span().start().line, "env::consts".to_owned()));
        }
        syn::visit::visit_use_path(self, used);
    }
}

fn imports_consts(tree: &syn::UseTree) -> bool {
    match tree {
        syn::UseTree::Path(path) => path.ident == "consts",
        syn::UseTree::Name(name) => name.ident == "consts",
        syn::UseTree::Rename(rename) => rename.ident == "consts",
        syn::UseTree::Group(group) => group.items.iter().any(imports_consts),
        syn::UseTree::Glob(_) => false,
    }
}

/// `target_*`, `unix` or `windows`, at any depth. A feature of that name is a string
/// and not a word, so `feature = "windows"` is not one.
fn names_the_target(condition: &proc_macro2::TokenStream) -> bool {
    condition.clone().into_iter().any(|token| match token {
        proc_macro2::TokenTree::Ident(word) => word == "unix" || word == "windows" || word.to_string().starts_with("target_"),
        proc_macro2::TokenTree::Group(group) => names_the_target(&group.stream()),
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_about_the_target_is_found_where_it_stands() {
        let found = |source: &str| -> Vec<usize> { impurities_in(source).expect("the test's source is Rust").iter().map(|(line, _)| *line).collect() };

        assert_eq!(found("\n#[cfg(windows)]\nfn a() {}"), [2]);
        assert_eq!(found("#[cfg_attr(not(target_os = \"macos\"), allow(dead_code))]\nfn a() {}"), [1]);
        assert_eq!(found("fn a() -> bool {\n    cfg!(any(test, unix))\n}"), [2]);
        assert_eq!(found("fn a() -> &'static str { std::env::consts::OS }"), [1]);
        assert_eq!(found("use std::env::{consts, var};"), [1]);

        assert_eq!(found("#[cfg(test)]\nmod tests {}\n#[cfg(feature = \"windows\")]\nfn windows() {}"), [] as [usize; 0]);
        assert_eq!(found("#[cfg_attr(feature = \"databake\", databake(path = plan::windows))]\nstruct A;"), [] as [usize; 0]);
    }

    #[test]
    fn the_pure_crates_do_not_ask() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask is under the root");
        assert_eq!(impurities(root).expect("the pure crates can be read"), [] as [String; 0]);
    }
}
