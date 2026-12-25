//! Where Qt 6 and KDE Frameworks 6 are: include directories, library
//! directories, two versions (0004 D6).
//!
//! Four probes, in a fixed order; the first that succeeds wins, and what the
//! earlier ones said is always printed. Library *names* are never
//! discovered: they are `wrappers.toml`'s `links`.

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

/// The oldest versions this binding is known to compile against (0004,
/// "Amendments", on the floor). `nix develop .#kde-floor` has exactly these.
///
/// Qt's is the floor of the KDE frontend. The Frameworks' is lower than the
/// frontend's, which is 6.33: it is what the floor shell happens to have.
const FLOOR_QT: SdkVersion = SdkVersion { major: 6, minor: 11, patch: 0 };
const FLOOR_KF: SdkVersion = SdkVersion { major: 6, minor: 26, patch: 0 };

const MANIFEST: &str = "DIOGENES_KDE_SDK";
const INCLUDE_DIRS: &str = "DIOGENES_KDE_INCLUDE_DIRS";
const LIB_DIRS: &str = "DIOGENES_KDE_LIB_DIRS";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SdkVersion {
    major: u32,
    minor: u32,
    patch: u32,
}

impl fmt::Display for SdkVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl SdkVersion {
    fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(|part| part.parse().ok());
        let mut next = || parts.next().flatten();
        Some(SdkVersion { major: next()?, minor: next()?, patch: next()? })
    }
}

#[derive(Debug)]
pub struct KdeSdkLocation {
    pub qt: SdkVersion,
    pub kf: SdkVersion,
    pub include_dirs: Vec<PathBuf>,
    pub lib_dirs: Vec<PathBuf>,
    pub found_by: KdeSdkProbe,
}

/// How the SDK was found.
#[derive(Debug)]
pub enum KdeSdkProbe {
    Manifest { path: PathBuf },
    Environment,
    CMakePackage,
    PkgConfigAndLayout,
}

impl fmt::Display for KdeSdkProbe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KdeSdkProbe::Manifest { path } => write!(f, "the manifest {}", path.display()),
            KdeSdkProbe::Environment => write!(f, "{INCLUDE_DIRS} and {LIB_DIRS}"),
            KdeSdkProbe::CMakePackage => write!(f, "CMake"),
            KdeSdkProbe::PkgConfigAndLayout => write!(f, "pkg-config and the usual directory layout"),
        }
    }
}

#[derive(Debug)]
pub struct KdeSdkProbeFailure {
    pub probe: &'static str,
    pub reason: String,
}

/// Given the libraries that must be there, finds them or says why not.
type Probe = fn(&BTreeSet<String>) -> Result<KdeSdkLocation, String>;

/// What a probe finds before it is checked.
#[derive(Debug)]
struct Directories {
    include: Vec<PathBuf>,
    lib: Vec<PathBuf>,
}

impl KdeSdkLocation {
    /// `libraries`: the names that will be linked, without `lib` and `.so`.
    pub fn find(libraries: &BTreeSet<String>) -> Result<Self, Vec<KdeSdkProbeFailure>> {
        for variable in [
            MANIFEST,
            INCLUDE_DIRS,
            LIB_DIRS,
            "CMAKE_PREFIX_PATH",
            "NIXPKGS_CMAKE_PREFIX_PATH",
            "PKG_CONFIG",
            "PKG_CONFIG_PATH",
            "PKG_CONFIG_LIBDIR",
            "PKG_CONFIG_SYSROOT_DIR",
        ] {
            println!("cargo::rerun-if-env-changed={variable}");
        }

        let probes: [(&'static str, Probe); 4] = [
            ("manifest", probe_manifest),
            ("environment", probe_environment),
            ("CMake", probe_cmake),
            ("pkg-config and layout", probe_pkg_config),
        ];

        let mut failures = Vec::new();
        for (probe, run) in probes {
            match run(libraries) {
                Ok(found) => {
                    found.report(&failures);
                    return Ok(found);
                }
                Err(reason) => failures.push(KdeSdkProbeFailure { probe, reason }),
            }
        }
        Err(failures)
    }

    /// Turns directories into a location, or says what is not in them.
    fn checked(directories: Directories, libraries: &BTreeSet<String>, found_by: KdeSdkProbe) -> Result<Self, String> {
        let include_dirs = without_repeats(directories.include);
        let lib_dirs = without_repeats(directories.lib);

        let missing: Vec<&str> = libraries
            .iter()
            .filter(|name| !lib_dirs.iter().any(|dir| dir.join(format!("lib{name}.so")).exists()))
            .map(String::as_str)
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "no lib{}.so in {} (install the development packages of these libraries)",
                missing.join(".so, lib"),
                list(&lib_dirs)
            ));
        }

        let qt = version_in_header(&include_dirs, &["qtcoreversion.h", "QtCore/qtcoreversion.h"], "QTCORE_VERSION_STR")?;
        // Every binding, `core` ones included, uses KCoreAddons; the
        // Frameworks are released together under one version.
        let kf = version_in_header(&include_dirs, &["kcoreaddons_version.h", "KCoreAddons/kcoreaddons_version.h"], "KCOREADDONS_VERSION_STRING")?;
        Ok(KdeSdkLocation { qt, kf, include_dirs, lib_dirs, found_by })
    }

    /// Loud on purpose: a host's own SDK is an input nobody pinned.
    fn report(&self, passed_over: &[KdeSdkProbeFailure]) {
        let mut said = format!("KDE SDK: Qt {}, KDE Frameworks {}, found by {}", self.qt, self.kf, self.found_by);
        for failure in passed_over {
            said.push_str(&format!("; not by {}: {}", failure.probe, failure.reason.replace('\n', " ")));
        }
        println!("cargo::warning={said}");
        if self.qt < FLOOR_QT || self.kf < FLOOR_KF {
            println!(
                "cargo::warning=The KDE binding is known to compile against Qt {FLOOR_QT} and KDE Frameworks {FLOOR_KF} or \
                 later. What was found is older: compiler errors below are probably that, and not a fault in the binding."
            );
        }
    }
}

pub fn explain_failures(failures: &[KdeSdkProbeFailure]) -> String {
    let mut text = "Qt 6 and KDE Frameworks 6 (development files) were not found. What was tried, in order:".to_owned();
    for failure in failures {
        text.push_str(&format!("\n  {}: {}", failure.probe, failure.reason.replace('\n', "\n      ")));
    }
    text.push_str(&format!(
        "\nThe simplest remedy is the repository's dev shell, which has both: `nix develop`, then build again.\n\
         Otherwise install the development packages of Qt 6 (base) and of KDE Frameworks 6, or say where they are with \
         {MANIFEST}=<file.toml> (keys: qt, kf, include_dirs, lib_dirs).\n\
         To check Rust code only, without compiling or linking the C++, set DIOGENES_KDE_DECLARATIONS_ONLY=1."
    ));
    text
}

fn without_repeats(directories: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = BTreeSet::new();
    directories.into_iter().filter(|directory| seen.insert(directory.clone())).collect()
}

fn list(directories: &[PathBuf]) -> String {
    if directories.is_empty() {
        return "(no directory at all)".to_owned();
    }
    directories.iter().map(|directory| directory.display().to_string()).collect::<Vec<_>>().join(", ")
}

/// Reads `#define <define> "x.y.z"` from the first of `names` that exists.
fn version_in_header(include_dirs: &[PathBuf], names: &[&str], define: &str) -> Result<SdkVersion, String> {
    let path = include_dirs
        .iter()
        .flat_map(|directory| names.iter().map(|name| directory.join(name)))
        .find(|path| path.exists())
        .ok_or_else(|| format!("no {} in {}", names.join(" or "), list(include_dirs)))?;
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    text.lines()
        .find_map(|line| line.trim().strip_prefix("#define")?.trim().strip_prefix(define)?.trim().strip_prefix('"')?.strip_suffix('"'))
        .and_then(SdkVersion::parse)
        .ok_or_else(|| format!("{} does not define {define} as a version", path.display()))
}

// ---------------------------------------------------------------- manifest

/// The file `DIOGENES_KDE_SDK` names: an SDK described by whoever knows it.
/// Relative directories are relative to the file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct KdeSdkManifest {
    qt: String,
    kf: String,
    include_dirs: Vec<PathBuf>,
    lib_dirs: Vec<PathBuf>,
}

fn probe_manifest(libraries: &BTreeSet<String>) -> Result<KdeSdkLocation, String> {
    let path = PathBuf::from(std::env::var_os(MANIFEST).ok_or_else(|| format!("{MANIFEST} is not set; it would name a TOML file that describes an SDK"))?);
    println!("cargo::rerun-if-changed={}", path.display());

    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("{MANIFEST} names {}, which cannot be read: {error}", path.display()))?;
    let manifest: KdeSdkManifest = toml::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    let base = path.parent().unwrap_or(Path::new("")).to_path_buf();
    let resolve = |directories: Vec<PathBuf>| directories.into_iter().map(|directory| base.join(directory)).collect();

    let directories = Directories { include: resolve(manifest.include_dirs), lib: resolve(manifest.lib_dirs) };
    let found = KdeSdkLocation::checked(directories, libraries, KdeSdkProbe::Manifest { path: path.clone() })?;

    for (name, stated, header) in [("qt", &manifest.qt, found.qt), ("kf", &manifest.kf, found.kf)] {
        if SdkVersion::parse(stated) != Some(header) {
            return Err(format!("{} says `{name} = \"{stated}\"`, and the headers it points at are {header}", path.display()));
        }
    }
    Ok(found)
}

// ------------------------------------------------------------- environment

fn probe_environment(libraries: &BTreeSet<String>) -> Result<KdeSdkLocation, String> {
    let paths = |variable: &str| -> Result<Vec<PathBuf>, String> {
        let value = std::env::var_os(variable).ok_or_else(|| format!("{variable} is not set; {INCLUDE_DIRS} and {LIB_DIRS} go together, each a list of directories"))?;
        Ok(std::env::split_paths(&value).collect())
    };
    let directories = Directories { include: paths(INCLUDE_DIRS)?, lib: paths(LIB_DIRS)? };
    KdeSdkLocation::checked(directories, libraries, KdeSdkProbe::Environment)
}

// ------------------------------------------------------------------- CMake

/// The CMake package that defines a library, and the target in it.
///
/// A Framework's package has the library's name, except where one Framework
/// installs several libraries.
fn cmake_target(library: &str) -> (String, String) {
    if let Some(module) = library.strip_prefix("Qt6") {
        return (library.to_owned(), format!("Qt6::{module}"));
    }
    let module = library.strip_prefix("KF6").unwrap_or(library);
    let package = match module {
        "ConfigCore" | "ConfigGui" => "Config",
        kio if kio.starts_with("KIO") => "KIO",
        other => other,
    };
    (format!("KF6{package}"), format!("KF6::{module}"))
}

fn probe_cmake(libraries: &BTreeSet<String>) -> Result<KdeSdkLocation, String> {
    // Two seconds or so per package, nearly all of it CMake starting up, and
    // each in a directory of its own: worth doing side by side.
    let answers: Vec<Result<Directories, String>> = std::thread::scope(|scope| {
        let asked: Vec<_> = libraries.iter().map(|library| scope.spawn(|| ask_cmake(library))).collect();
        asked.into_iter().map(|answer| answer.join().unwrap_or_else(|_| Err("cmake-package panicked".to_owned()))).collect()
    });

    let mut all = Directories { include: Vec::new(), lib: Vec::new() };
    for answer in answers {
        let answer = answer?;
        all.include.extend(answer.include);
        all.lib.extend(answer.lib);
    }
    KdeSdkLocation::checked(all, libraries, KdeSdkProbe::CMakePackage)
}

fn ask_cmake(library: &str) -> Result<Directories, String> {
    let (package, target) = cmake_target(library);
    let found = match cmake_package::find_package(&package).find() {
        Ok(found) => found,
        Err(cmake_package::Error::CMakeNotFound) => return Err("no `cmake` on PATH; install CMake 3.19 or later".to_owned()),
        Err(error) => return Err(format!("find_package({package}) failed ({error}). {}", cmakes_own_words(&package))),
    };
    let target = found.target(&target).ok_or_else(|| format!("the CMake package {package} has no target {target}"))?;

    let location = target.location.ok_or_else(|| format!("CMake knows no file for {}", target.name))?;
    let lib = PathBuf::from(location).parent().map(Path::to_path_buf).into_iter().collect();
    let include = target
        .include_directories
        .into_iter()
        // Generator expressions that CMake would resolve only while generating.
        .filter(|directory| !directory.contains("$<"))
        .map(PathBuf::from)
        .collect();
    Ok(Directories { include, lib })
}

/// The `cmake-package` crate reports only that a package was not found or not
/// compatible, also when the real cause is a dependency of it that is
/// missing. So CMake is asked again and quoted.
fn cmakes_own_words(package: &str) -> String {
    let directory = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join(format!("explain-{package}"));
    let project = format!("cmake_minimum_required(VERSION 3.19)\nproject(explain CXX)\nfind_package({package} REQUIRED)\n");
    let asked = std::fs::create_dir_all(&directory)
        .and_then(|()| std::fs::write(directory.join("CMakeLists.txt"), project))
        .and_then(|()| Command::new("cmake").arg("-B").arg(directory.join("build")).arg("-S").arg(&directory).output());
    match asked {
        Ok(output) if output.status.success() => "Asked again, CMake finds it; the first failure is unexplained.".to_owned(),
        Ok(output) => {
            let said = String::from_utf8_lossy(&output.stderr);
            let said: Vec<&str> = said.lines().map(str::trim).filter(|line| !line.is_empty()).take(12).collect();
            format!("CMake says:\n{}", said.join("\n"))
        }
        Err(error) => format!("CMake could not be asked why: {error}."),
    }
}

// ------------------------------------------------------ pkg-config, layout

/// Qt ships pkg-config files and most Frameworks do not, so they are looked
/// for where distributions put them, beside Qt and under /usr.
fn probe_pkg_config(libraries: &BTreeSet<String>) -> Result<KdeSdkLocation, String> {
    let qt_modules: Vec<&str> = libraries.iter().map(String::as_str).filter(|library| library.starts_with("Qt6")).collect();
    let mut include = prefixed(&pkg_config(&["--cflags-only-I"], &qt_modules)?, "-I");
    let mut lib = prefixed(&pkg_config(&["--libs-only-L"], &qt_modules)?, "-L");
    let prefix = pkg_config(&["--variable=prefix"], &["Qt6Core"])?;
    let libdir = pkg_config(&["--variable=libdir"], &["Qt6Core"])?;
    // pkg-config leaves out what the compiler searches anyway; the check
    // that every library exists needs it said.
    lib.push(PathBuf::from(libdir.trim()));

    let prefixes = [PathBuf::from(prefix.trim()), PathBuf::from("/usr")];
    let frameworks = prefixes
        .iter()
        .find(|prefix| prefix.join("include/KF6/KCoreAddons").is_dir())
        .ok_or_else(|| {
            format!(
                "Qt was found, and no include/KF6/KCoreAddons under {}. Install the development packages of KDE Frameworks 6 \
                 there, or, if they are elsewhere, set {INCLUDE_DIRS} and {LIB_DIRS}",
                list(&prefixes)
            )
        })?;
    let modules = std::fs::read_dir(frameworks.join("include/KF6")).map_err(|error| format!("{}: {error}", frameworks.display()))?;
    include.push(frameworks.join("include/KF6"));
    include.extend(modules.filter_map(Result::ok).map(|module| module.path()).filter(|path| path.is_dir()));
    lib.extend(["lib64", "lib"].map(|name| frameworks.join(name)));

    KdeSdkLocation::checked(Directories { include, lib }, libraries, KdeSdkProbe::PkgConfigAndLayout)
}

fn pkg_config(options: &[&str], modules: &[&str]) -> Result<String, String> {
    let program = std::env::var_os("PKG_CONFIG").filter(|program| !program.is_empty()).unwrap_or_else(|| "pkg-config".into());
    let output = Command::new(&program)
        .args(options)
        .args(modules)
        .output()
        .map_err(|error| format!("`{}` could not be run ({error}); install pkg-config or pkgconf, or set PKG_CONFIG to one", program.display()))?;
    if !output.status.success() {
        return Err(format!(
            "pkg-config does not find {}: {}\nInstall the development packages of Qt 6 (base), or set PKG_CONFIG_PATH to where their .pc files are",
            modules.join(", "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn prefixed(flags: &str, prefix: &str) -> Vec<PathBuf> {
    flags.split_whitespace().filter_map(|flag| flag.strip_prefix(prefix)).map(PathBuf::from).collect()
}
