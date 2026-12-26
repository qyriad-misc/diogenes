//! `wrappers.toml`: which generated units the KDE binding is made of, as
//! the `kde-*` commands read it.
//!
//! The `-sys` crate's build script reads the same file with a reader of its
//! own, because a build script may not depend on `xtask`; both refuse a key
//! they do not know, so the two cannot drift apart unnoticed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::read_text;
use crate::failure::CommandFailure;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WrapperFeature {
    /// Links no GUI library, so the job worker may use it (0004 D2.8).
    Core,
    Gui,
}

/// One generated C++ unit.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wrapper {
    /// Below libqt6c's `src/`, without extension.
    pub unit: String,
    pub links: Vec<String>,
    pub feature: WrapperFeature,
    pub because: String,
    #[serde(default)]
    pub enums: Vec<String>,
    #[serde(default)]
    pub callbacks: Vec<String>,
    /// Functions the unit defines and another unit owns.
    #[serde(default)]
    pub duplicates: Vec<String>,
    /// Functions with a string, list or map parameter that is not `const`, each with
    /// why C++ neither keeps nor writes to what it is given (0038 item 3).
    #[serde(default)]
    pub not_kept: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Supplement {
    pub links: Vec<String>,
    pub feature: WrapperFeature,
    pub because: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wrappers {
    pub supplement: Supplement,
    #[serde(rename = "wrapper")]
    pub units: Vec<Wrapper>,
}

/// Where the parts of the `-sys` crate are.
#[derive(Debug)]
pub struct SysCrate {
    pub root: PathBuf,
}

impl SysCrate {
    pub fn locate() -> Self {
        // Compiled into `xtask`, which `cargo xtask` always builds from the
        // tree it is run on.
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask/ is in the repository root");
        SysCrate { root: repository.join("crates/diogenes-kde-qt6c-sys") }
    }

    pub fn toolkit_sources(&self) -> PathBuf {
        self.root.with_file_name("diogenes-kde-toolkit").join("src")
    }

    /// The vendored part of the upstream tree, laid out as upstream lays it out.
    pub fn vendored(&self) -> PathBuf {
        self.root.join("vendor/libqt6c")
    }

    pub fn vendor_record(&self) -> PathBuf {
        self.root.join("vendor/VENDOR.toml")
    }

    pub fn wrappers(&self) -> Result<Wrappers, CommandFailure> {
        let path = self.root.join("wrappers.toml");
        let wrappers: Wrappers = toml::from_str(&read_text(&path)?).map_err(|error| CommandFailure::CouldNotRun {
            doing: format!("reading {}", path.display()),
            problem: error.to_string(),
            remedy: "correct the entry; the head of the file says what each key means".to_owned(),
        })?;
        wrappers.validate(&path)?;
        Ok(wrappers)
    }
}

/// Files every unit needs, whichever units there are, relative to the root
/// of the upstream tree.
const SHARED_FILES: &[&str] = &[
    "LICENSE",
    // Which classes have a second base, and so may not be cast by pointer (0004 D3).
    "INHERITANCE.md",
    "src/qtlibc.h",
];

/// The type names every C-layer header includes. Vendored when some unit's
/// enums are wanted.
const C_LAYER_TYPEDEFS: &str = "src/libqttypedefs.h";

impl Wrappers {
    fn validate(&self, path: &Path) -> Result<(), CommandFailure> {
        let mut problems = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for wrapper in &self.units {
            if !seen.insert(&wrapper.unit) {
                problems.push(format!("`{}` is listed twice", wrapper.unit));
            }
            if wrapper.because.trim().is_empty() {
                problems.push(format!("`{}` has an empty `because`: say what needs it (0004 D2.3)", wrapper.unit));
            }
            if wrapper.links.is_empty() {
                problems.push(format!("`{}` names no library in `links`", wrapper.unit));
            }
        }
        if self.supplement.because.trim().is_empty() {
            problems.push("`[supplement]` has an empty `because`".to_owned());
        }
        for (name, links, feature) in self
            .units
            .iter()
            .map(|wrapper| (wrapper.unit.as_str(), &wrapper.links, wrapper.feature))
            .chain([("[supplement]", &self.supplement.links, self.supplement.feature)])
        {
            for library in links {
                if feature == WrapperFeature::Core && !CORE_LIBRARIES.contains(&library.as_str()) {
                    problems.push(format!(
                        "`{name}` is `core` and links {library}, which is not known to be free of GUI libraries. If \
                         `readelf -d` shows it is, add it to CORE_LIBRARIES in {}; otherwise make the unit `gui` (0004 D2.8)",
                        file!()
                    ));
                }
            }
        }

        if problems.is_empty() {
            return Ok(());
        }
        Err(CommandFailure::CheckFailed {
            check: "the KDE binding's wrappers.toml",
            findings: format!("{}: {}", path.display(), super::list_problems(&problems)),
        })
    }

    /// Every file that should be vendored, relative to the root of the
    /// upstream tree, sorted.
    pub fn vendored_files(&self) -> Vec<String> {
        let mut files: Vec<String> = SHARED_FILES.iter().map(|&file| file.to_owned()).collect();
        if self.units.iter().any(|wrapper| !wrapper.enums.is_empty()) {
            files.push(C_LAYER_TYPEDEFS.to_owned());
        }
        for wrapper in &self.units {
            files.extend(["cpp", "hpp", "hxx"].map(|extension| wrapper.file(extension)));
            if !wrapper.enums.is_empty() {
                files.push(wrapper.file("h"));
            }
        }
        files.sort();
        files
    }
}

impl Wrapper {
    /// One of the unit's files, relative to the root of the upstream tree.
    pub fn file(&self, extension: &str) -> String {
        format!("src/{}.{extension}", self.unit)
    }
}

/// The libraries a `core` unit may link: their own `NEEDED` entries reach no
/// GUI library. Checked with `readelf -d` on Qt 6.12.1 and KF 6.33.0
/// (docs/research/kde-binding.md).
const CORE_LIBRARIES: &[&str] = &["Qt6Core", "Qt6DBus", "KF6CoreAddons", "KF6ConfigCore", "KF6I18n"];
