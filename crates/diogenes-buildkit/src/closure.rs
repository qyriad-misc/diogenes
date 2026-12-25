//! What a linked file asks the loader for, read from the file, on any host (0009 D7.4).
//!
//! Two questions are kept apart. What a binary was *linked* with is its own `NEEDED`
//! list; that is where a wrong Cargo feature shows. What it *loads* is that list and
//! theirs, followed through each file's `RUNPATH`; that is what "loads no GUI library"
//! means to a user's memory. A library opened later with `dlopen` is in neither.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};

use object::Endianness;
use object::elf;
use object::read::elf::{Dyn, FileHeader, ProgramHeader, SectionHeader};

use crate::BuildFileError;

/// What one ELF file says of its own loading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElfLinkage {
    /// `PT_INTERP`: the loader. A shared library has none.
    pub interpreter: Option<String>,
    /// `DT_NEEDED`, in order.
    pub needed: Vec<String>,
    /// `DT_RUNPATH`, or the older `DT_RPATH`, with `$ORIGIN` as it stands.
    pub run_path: Vec<String>,
}

/// Reads a 64-bit ELF file: the only kind there is a target for.
pub fn read_elf_linkage(path: &Path) -> Result<ElfLinkage, BuildFileError> {
    let bytes = std::fs::read(path).map_err(|error| BuildFileError::new("read", path, error))?;
    linkage(&bytes).map_err(|error| BuildFileError::new("read the ELF headers of", path, error))
}

fn linkage(bytes: &[u8]) -> object::read::Result<ElfLinkage> {
    let header = elf::FileHeader64::<Endianness>::parse(bytes)?;
    let endian = header.endian()?;

    let mut interpreter = None;
    for segment in header.program_headers(endian, bytes)? {
        if let Some(path) = segment.interpreter(endian, bytes)? {
            interpreter = Some(text(path));
        }
    }

    let mut found = ElfLinkage { interpreter, needed: Vec::new(), run_path: Vec::new() };
    let sections = header.sections(endian, bytes)?;
    for section in sections.iter() {
        let Some((entries, strings)) = section.dynamic(endian, bytes)? else { continue };
        let strings = sections.strings(endian, bytes, strings)?;
        for entry in entries {
            match entry.d_tag(endian) {
                tag if tag == elf::DT_NEEDED => found.needed.push(text(entry.string(endian, strings)?)),
                tag if tag == elf::DT_RUNPATH || tag == elf::DT_RPATH => {
                    found.run_path.extend(text(entry.string(endian, strings)?).split(':').filter(|at| !at.is_empty()).map(str::to_owned));
                }
                _ => {}
            }
        }
    }
    Ok(found)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Everything a program loads at start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedClosure {
    pub program: ElfLinkage,
    /// Each library by its `NEEDED` name.
    pub libraries: BTreeMap<String, LoadedLibrary>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedLibrary {
    /// Where the loader finds it, or `None` where nothing that asks for it says where.
    pub found_at: Option<PathBuf>,
    /// Whose `NEEDED` list first led to it: the program's file name, or a library's.
    pub needed_by: String,
}

impl LinkedClosure {
    /// How the program comes to load `library`: the program first, the library last.
    pub fn way_to(&self, library: &str) -> Vec<&str> {
        let mut way = Vec::new();
        let mut at = self.libraries.get_key_value(library);
        while let Some((name, loaded)) = at {
            way.push(name.as_str());
            at = self.libraries.get_key_value(&loaded.needed_by);
            if at.is_none() {
                way.push(loaded.needed_by.as_str());
            }
        }
        way.reverse();
        way
    }
}

/// Follows `NEEDED` from `program` as glibc's loader does: each file's own `RUNPATH`,
/// then the directory of the loader itself (glibc's, under Nix), then the system's.
pub fn linked_closure(program: &Path) -> Result<LinkedClosure, BuildFileError> {
    let own = read_elf_linkage(program)?;
    let name = program.file_name().map_or_else(|| program.display().to_string(), |name| name.to_string_lossy().into_owned());
    let mut system: Vec<PathBuf> = own.interpreter.iter().filter_map(|loader| Path::new(loader).parent().map(Path::to_owned)).collect();
    system.extend(["/lib64", "/usr/lib64", "/lib", "/usr/lib"].map(PathBuf::from));

    let mut libraries: BTreeMap<String, LoadedLibrary> = BTreeMap::new();
    let mut to_follow = VecDeque::from([(name, program.to_owned(), own.clone())]);
    while let Some((asker, asker_path, linkage)) = to_follow.pop_front() {
        let origin = asker_path.parent().unwrap_or(Path::new("/")).to_string_lossy().into_owned();
        let searched: Vec<PathBuf> =
            linkage.run_path.iter().map(|at| PathBuf::from(at.replace("${ORIGIN}", &origin).replace("$ORIGIN", &origin))).chain(system.iter().cloned()).collect();

        for needed in &linkage.needed {
            if libraries.contains_key(needed) {
                continue;
            }
            let found_at = searched.iter().map(|directory| directory.join(needed)).find(|candidate| candidate.is_file());
            if let Some(path) = &found_at {
                to_follow.push_back((needed.clone(), path.clone(), read_elf_linkage(path)?));
            }
            libraries.insert(needed.clone(), LoadedLibrary { found_at, needed_by: asker.clone() });
        }
    }
    Ok(LinkedClosure { program: own, libraries })
}

/// Which libraries a product binary has to load, and which it may not.
///
/// Names are the beginning of a `NEEDED` entry: `libQt6` covers every library of Qt 6.
#[derive(Debug, Clone, Copy)]
pub struct LinkedLibraryRule {
    /// Each has to be in the program's own `NEEDED`: without it the program is not what
    /// it says it is.
    pub links: &'static [&'static str],
    /// None may be loaded, by the program or by anything it loads.
    pub never_loads: &'static [ForbiddenLibrary],
    /// None may be in the program's own `NEEDED`: they are opened when they are there
    /// (0007 D7). A toolkit library may load one of them for itself.
    pub never_links: &'static [ForbiddenLibrary],
}

#[derive(Debug, Clone, Copy)]
pub struct ForbiddenLibrary {
    pub name: &'static str,
    pub because: &'static str,
    /// The Cargo package through which it would come, for `cargo tree -i`.
    pub comes_through: &'static str,
}

/// A way in which a linked file is not what its rule says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedLibraryViolation(pub String);

/// Holds a closure to its rule. `cargo_package` is whose binary it is.
pub fn check_linked_closure(closure: &LinkedClosure, rule: &LinkedLibraryRule, cargo_package: &str) -> Vec<LinkedLibraryViolation> {
    let mut violations = Vec::new();
    let mut found = |text: String| violations.push(LinkedLibraryViolation(text));
    let find_the_edge = |forbidden: &ForbiddenLibrary| format!("to find the edge: cargo tree -p {cargo_package} -i {}", forbidden.comes_through);

    for expected in rule.links {
        if !closure.program.needed.iter().any(|needed| needed.starts_with(expected)) {
            found(format!("it is not linked with {expected}*, without which it is not this product"));
        }
    }
    for forbidden in rule.never_links {
        for needed in closure.program.needed.iter().filter(|needed| needed.starts_with(forbidden.name)) {
            found(format!("it is linked with {needed}: {}\n  {}", forbidden.because, find_the_edge(forbidden)));
        }
    }
    for forbidden in rule.never_loads {
        for library in closure.libraries.keys().filter(|library| library.starts_with(forbidden.name)) {
            found(format!("it loads {library} ({}): {}\n  {}", closure.way_to(library).join(" → "), forbidden.because, find_the_edge(forbidden)));
        }
    }
    for (library, loaded) in &closure.libraries {
        if loaded.found_at.is_none() {
            found(format!(
                "{library}, which {} needs, is in no directory its RUNPATH names, so the program would not start\n  \
                 in the Nix dev shell this happens when rust-lld links instead of Nixpkgs' wrapped linker \
                 (docs/research/linux-dev-environment.md §4)",
                loaded.needed_by
            ));
        }
    }
    violations
}

/// A program that asks the loader to look in the directory it was built from first runs
/// differently on the builder's machine than on any other.
pub fn run_path_into(closure: &LinkedClosure, checkout: &Path) -> Vec<LinkedLibraryViolation> {
    let within = closure.program.run_path.iter().filter(|entry| Path::new(entry).starts_with(checkout));
    within
        .map(|entry| {
            LinkedLibraryViolation(format!(
                "its RUNPATH has {entry}, which is in the checkout: whatever library lies there is loaded instead of the target's\n  \
                 in the Nix dev shell this happens when NIX_NO_SELF_RPATH is not set, as nix/devshell.nix does; enter the shell again"
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_path_into_the_checkout_is_said() {
        let mut built = closure(&[], &[]);
        built.program.run_path = vec!["/work/diogenes-tools/lib".to_owned(), "/nix/store/x-gtk4/lib".to_owned()];
        assert_eq!(run_path_into(&built, Path::new("/work/diogenes")), []);
        built.program.run_path.push("/work/diogenes/outputs/out/lib".to_owned());
        let said = run_path_into(&built, Path::new("/work/diogenes"));
        assert!(said.len() == 1 && said[0].0.contains("outputs/out/lib"), "{said:?}");
    }

    fn closure(libraries: &[(&str, &str)], needed: &[&str]) -> LinkedClosure {
        LinkedClosure {
            program: ElfLinkage { interpreter: None, needed: needed.iter().map(|name| (*name).to_owned()).collect(), run_path: vec![] },
            libraries: libraries
                .iter()
                .map(|(name, by)| ((*name).to_owned(), LoadedLibrary { found_at: Some(PathBuf::from("/x").join(name)), needed_by: (*by).to_owned() }))
                .collect(),
        }
    }

    const NO_GUI: LinkedLibraryRule = LinkedLibraryRule {
        links: &["libQt6Core.so"],
        never_loads: &[ForbiddenLibrary { name: "libQt6Gui.so", because: "a worker has no windows", comes_through: "diogenes-kde-qt6c-sys" }],
        never_links: &[ForbiddenLibrary { name: "libarchive.so", because: "it is opened when it is there", comes_through: "diogenes-backend-libarchive" }],
    };

    #[test]
    fn a_library_that_comes_through_another_is_found_and_the_way_is_said() {
        let bad = closure(
            &[("libQt6Core.so.6", "diogenes-job"), ("libKF6KIOGui.so.6", "diogenes-job"), ("libQt6Gui.so.6", "libKF6KIOGui.so.6"), ("libarchive.so.13", "libKF6KIOGui.so.6")],
            &["libQt6Core.so.6", "libKF6KIOGui.so.6"],
        );
        let violations = check_linked_closure(&bad, &NO_GUI, "diogenes-job");
        assert_eq!(violations.len(), 1, "libarchive is somebody else's here: {violations:?}");
        let said = &violations[0].0;
        assert!(said.contains("diogenes-job → libKF6KIOGui.so.6 → libQt6Gui.so.6"), "{said}");
        assert!(said.contains("cargo tree -p diogenes-job -i diogenes-kde-qt6c-sys"), "{said}");
    }

    #[test]
    fn what_should_be_linked_and_what_should_only_be_opened_are_both_held() {
        let bad = closure(&[("libarchive.so.13", "diogenes-job")], &["libarchive.so.13"]);
        let said = format!("{:?}", check_linked_closure(&bad, &NO_GUI, "diogenes-job"));
        assert!(said.contains("not linked with libQt6Core.so*") && said.contains("linked with libarchive.so.13"), "{said}");
    }

    /// This test's own executable is an ELF file that starts.
    #[cfg(target_os = "linux")]
    #[test]
    fn this_program_s_own_closure_is_found_whole() {
        let closure = linked_closure(&std::env::current_exe().unwrap()).unwrap();
        assert!(closure.program.interpreter.is_some());
        assert!(closure.libraries.contains_key("libc.so.6"), "{closure:?}");
    }
}
