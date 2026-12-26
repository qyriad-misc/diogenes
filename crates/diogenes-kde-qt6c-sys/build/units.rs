//! Which C++ is compiled, how, and what is linked because of it (0004 D2.7).

use std::collections::{BTreeMap, BTreeSet};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::sdk::KdeSdkLocation;

/// `wrappers.toml`, as much of it as compiling needs. `cargo xtask` reads
/// the same file with the rest of its meaning; both refuse unknown keys.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WrapperList {
    supplement: SupplementEntry,
    wrapper: Vec<WrapperEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(dead_code, reason = "keys that `cargo xtask kde-*` reads, declared so that a misspelt one is refused here too")]
struct WrapperEntry {
    unit: String,
    links: Vec<String>,
    feature: UnitFeature,
    because: String,
    #[serde(default)]
    enums: Vec<String>,
    #[serde(default)]
    callbacks: Vec<String>,
    #[serde(default)]
    duplicates: Vec<String>,
    #[serde(default)]
    not_kept: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(dead_code, reason = "as for `WrapperEntry`")]
struct SupplementEntry {
    links: Vec<String>,
    feature: UnitFeature,
    because: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum UnitFeature {
    Core,
    Gui,
}

/// What the enabled features ask for.
#[derive(Debug)]
pub struct SelectedUnits {
    /// Paths below the vendored `src/`, without extension.
    units: Vec<String>,
    /// Functions defined by a unit that does not own them, with that unit.
    duplicates: Vec<(String, String)>,
    supplement: bool,
    /// The union of `links`; nothing else is linked.
    pub libraries: BTreeSet<String>,
}

impl SelectedUnits {
    pub fn read(root: &Path, gui: bool) -> Self {
        let path = root.join("wrappers.toml");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let list: WrapperList = toml::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));

        let enabled = |feature: UnitFeature| gui || feature == UnitFeature::Core;
        let supplement = enabled(list.supplement.feature);
        let mut libraries: BTreeSet<String> =
            if supplement { list.supplement.links.into_iter().collect() } else { BTreeSet::new() };
        let mut units = Vec::new();
        let mut duplicates = Vec::new();
        for wrapper in list.wrapper.into_iter().filter(|wrapper| enabled(wrapper.feature)) {
            libraries.extend(wrapper.links);
            duplicates.extend(wrapper.duplicates.into_iter().map(|function| (function, wrapper.unit.clone())));
            units.push(wrapper.unit);
        }
        SelectedUnits { units, duplicates, supplement, libraries }
    }
}

/// One translation unit and the object it becomes.
#[derive(Debug)]
struct ObjectToBuild {
    source: PathBuf,
    /// Named after everything the object depends on, so that existing means
    /// up to date.
    object: PathBuf,
}

pub fn compile_and_link(root: &Path, selected: &SelectedUnits, sdk: &KdeSdkLocation) {
    let vendored = root.join("vendor/libqt6c/src");
    let objects = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join("objects");
    std::fs::create_dir_all(&objects).unwrap_or_else(|error| panic!("{}: {error}", objects.display()));

    let mut generated = compiler(sdk);
    // Unedited upstream code: its warnings are not ours to act on, and its
    // debug information would be most of the size of a debug build.
    generated.warnings(false).debug(false).flag_if_supported("-w");
    let shared = [vendored.join("qtlibc.h")];
    let object_of = |build: &cc::Build, unit: &str| {
        let files = ["cpp", "hpp", "hxx"].map(|extension| vendored.join(format!("{unit}.{extension}")));
        object_for(build, sdk, &objects, &unit.replace('/', "-"), &files, &shared)
    };

    let has_duplicates = |unit: &str| selected.duplicates.iter().any(|(_, holder)| holder == unit);
    let mut all: Vec<ObjectToBuild> =
        selected.units.iter().filter(|unit| !has_duplicates(unit)).map(|unit| object_of(&generated, unit)).collect();
    build_missing(&generated, &objects, &all);

    // The vendored file is not edited: the preprocessor gives the second
    // definition a name nothing refers to.
    for unit in selected.units.iter().filter(|unit| has_duplicates(unit)) {
        let mut renaming = generated.clone();
        for (function, _) in selected.duplicates.iter().filter(|(_, holder)| holder == unit) {
            renaming.define(function, format!("{function}_defined_twice").as_str());
        }
        let object = object_of(&renaming, unit);
        build_missing(&renaming, &objects, std::slice::from_ref(&object));
        all.push(object);
    }

    if selected.supplement {
        let mut ours = compiler(sdk);
        ours.warnings(true).extra_warnings(true).warnings_into_errors(true);
        // Vendored, so its unused helpers are not warnings about our code.
        ours.flag("-isystem").flag(&vendored);
        if std::env::var("OPT_LEVEL").is_ok_and(|level| level == "0") {
            // Nix's compiler defines _FORTIFY_SOURCE, about which the C
            // library warns when nothing is optimised, and a warning is an error here.
            ours.opt_level(1);
        }
        let files = ["cpp", "h"].map(|extension| root.join(format!("supplement/dio_kde_supplement.{extension}")));
        let supplement = object_for(&ours, sdk, &objects, "supplement", &files, &shared);
        build_missing(&ours, &objects, std::slice::from_ref(&supplement));
        all.push(supplement);
    }

    remove_superseded(&objects, &all);

    let mut archive = cc::Build::new();
    archive.cpp(true);
    for unit in &all {
        archive.object(&unit.object);
    }
    archive.compile("diogenes_kde_qt6c");

    for directory in &sdk.lib_dirs {
        println!("cargo::rustc-link-search=native={}", directory.display());
    }
    for library in &selected.libraries {
        println!("cargo::rustc-link-lib=dylib={library}");
    }
}

fn compiler(sdk: &KdeSdkLocation) -> cc::Build {
    let mut build = cc::Build::new();
    build.cpp(true).std("c++17").pic(true).cargo_warnings(true);
    // As Qt's own CMake files do for every configuration but Debug.
    if std::env::var("OPT_LEVEL").is_ok_and(|level| level != "0") {
        build.define("QT_NO_DEBUG", None);
    }
    for directory in &sdk.include_dirs {
        // The compiler searches this one itself, last; naming it moves it
        // before the C++ library's own headers, whose #include_next then fails.
        if directory != Path::new("/usr/include") {
            build.flag("-isystem").flag(directory);
        }
    }
    // KIO's headers are in a folder below what CMake and KDE's own programs name
    // (`<kio/renamedialog.h>`), and upstream's units include them without it. Last, because they
    // are called `job.h` and `global.h`.
    for of_kio in sdk.include_dirs.iter().map(|directory| directory.join("kio")).filter(|below| below.is_dir()) {
        build.flag("-isystem").flag(of_kio);
    }
    build
}

/// Names the object of one unit after its sources, the compiler, its flags
/// and the SDK, so that adding a class compiles one unit and not all.
fn object_for(build: &cc::Build, sdk: &KdeSdkLocation, objects: &Path, name: &str, files: &[PathBuf], shared: &[PathBuf]) -> ObjectToBuild {
    let mut key = DefaultHasher::new();
    for file in files.iter().chain(shared) {
        std::fs::read(file)
            .unwrap_or_else(|error| panic!("{}: {error}. Run `cargo xtask kde-vendor --check`.", file.display()))
            .hash(&mut key);
    }
    let compiler = build.get_compiler();
    compiler.path().hash(&mut key);
    compiler.args().hash(&mut key);
    (sdk.qt.to_string(), sdk.kf.to_string()).hash(&mut key);
    ObjectToBuild { source: files[0].clone(), object: objects.join(format!("{name}-{:016x}.o", key.finish())) }
}

fn build_missing(build: &cc::Build, objects: &Path, units: &[ObjectToBuild]) {
    let missing: Vec<&ObjectToBuild> = units.iter().filter(|unit| !unit.object.exists()).collect();
    if missing.is_empty() {
        return;
    }

    // `cc` runs these side by side within Cargo's job limit. It chooses its
    // own names; an object gets its real one only once it is complete.
    let mut batch = build.clone();
    batch.out_dir(objects.join("unfinished"));
    batch.files(missing.iter().map(|unit| &unit.source));
    let compiled = batch.compile_intermediates();
    assert_eq!(compiled.len(), missing.len(), "one object per source file");
    for (unit, compiled) in missing.iter().zip(compiled) {
        std::fs::rename(&compiled, &unit.object)
            .unwrap_or_else(|error| panic!("{} to {}: {error}", compiled.display(), unit.object.display()));
    }
}

/// Objects of older sources or another SDK, in this build script's own `OUT_DIR`.
fn remove_superseded(objects: &Path, current: &[ObjectToBuild]) {
    let Ok(entries) = std::fs::read_dir(objects) else { return };
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        if path.extension().is_some_and(|extension| extension == "o") && !current.iter().any(|unit| unit.object == path) {
            // Failing to delete one wastes disk and nothing else.
            let _ = std::fs::remove_file(path);
        }
    }
}
