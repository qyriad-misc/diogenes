//! ENVIRONMENT SMOKE TEST, not product code.
//!
//! Compiles `cpp/` with CMake and links the result into the Rust binary.
//!
//! The hard part is not compiling, it is knowing what to link. Under Nix
//! every KF6 module lives in its own store path; KF6 ships CMake package
//! files and no pkg-config files; and each module drags in a transitive
//! closure that only its CMake targets describe. So this script does not try
//! to find Qt or KF6 at all. It lets CMake resolve everything (through
//! `CMAKE_PREFIX_PATH`, which the dev shell sets, exactly as for any KDE
//! project), and then asks CMake what it decided, through the CMake file API:
//! https://cmake.org/cmake/help/latest/manual/cmake-file-api.7.html
//!
//! `cpp/CMakeLists.txt` defines an ordinary executable, `diogenes-smoke-kde-cpp`,
//! that links the same static library the Rust binary needs. The file API's
//! "codemodel" reply lists that executable's link line fragment by fragment.
//! Those fragments, minus the executable's own objects, are what rustc needs.

use std::path::{Path, PathBuf};

/// The executable in `cpp/CMakeLists.txt` whose link line we borrow.
const LINK_ORACLE_TARGET: &str = "diogenes-smoke-kde-cpp";
/// The static library that holds the C++ the Rust binary calls into.
const SHIM_TARGET: &str = "diogenes_smoke_kde";

fn main() {
    println!("cargo::rerun-if-changed=cpp");
    // The dev shell tells CMake where everything is through these.
    println!("cargo::rerun-if-env-changed=CMAKE_PREFIX_PATH");
    println!("cargo::rerun-if-env-changed=NIXPKGS_CMAKE_PREFIX_PATH");

    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let build_dir = out_dir.join("build");

    // A file-API query has to exist before CMake configures; CMake answers
    // it as a side effect of generating the build system.
    let query_dir = build_dir.join(".cmake/api/v1/query");
    std::fs::create_dir_all(&query_dir)
        .unwrap_or_else(|error| panic!("cannot create {}: {error}", query_dir.display()));
    for query in ["codemodel-v2", "toolchains-v1"] {
        std::fs::write(query_dir.join(query), "")
            .unwrap_or_else(|error| panic!("cannot write the CMake file-API query: {error}"));
    }

    // Only the static library is built; the oracle executable is configured
    // (so that its link line exists in the reply) but never linked.
    cmake::Config::new("cpp")
        .generator("Ninja")
        .build_target(SHIM_TARGET)
        .build();

    let reply = FileApiReply::read(&build_dir);

    for fragment in reply.oracle_link_line() {
        emit_link_fragment(&fragment, &build_dir);
    }

    // The oracle is linked by the C++ compiler driver, which adds the C++
    // runtime without being asked. rustc drives its own link and does not.
    for directory in reply.cxx_implicit("linkDirectories") {
        println!("cargo::rustc-link-search=native={directory}");
    }
    for library in reply.cxx_implicit("linkLibraries") {
        if !RUSTC_LINKS_ANYWAY.contains(&library.as_str()) {
            println!("cargo::rustc-link-lib={library}");
        }
    }
}

/// Implicit libraries of the C++ driver that every Rust binary on a
/// GNU-ish target already links; repeating them is only noise.
const RUSTC_LINKS_ANYWAY: &[&str] = &["c", "m", "gcc", "gcc_s", "pthread", "dl", "rt", "util"];

/// One piece of the oracle executable's link command, as CMake reports it.
#[derive(Debug)]
struct LinkFragment {
    /// The text as it would appear on the linker command line.
    text: String,
    /// CMake's classification: "flags", "libraries", "libraryPath", ...
    role: String,
}

fn read_json(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{} is not valid JSON: {error}", path.display()))
}

/// CMake's answer to the file-API queries written before configuring.
#[derive(Debug)]
struct FileApiReply {
    reply_dir: PathBuf,
    index: serde_json::Value,
}

impl FileApiReply {
    fn read(build_dir: &Path) -> Self {
        let reply_dir = build_dir.join(".cmake/api/v1/reply");

        let index_path = std::fs::read_dir(&reply_dir)
            .unwrap_or_else(|error| {
                panic!(
                    "CMake wrote no file-API reply in {} ({error}). \
                     The file API needs CMake 3.20 or newer for the toolchains query.",
                    reply_dir.display()
                )
            })
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("index-") && name.ends_with(".json"))
            })
            // A reconfigure writes a new index before removing the old one;
            // the names sort chronologically and the newest is current.
            .max()
            .unwrap_or_else(|| panic!("no index-*.json in {}", reply_dir.display()));

        let index = read_json(&index_path);
        Self { reply_dir, index }
    }

    fn object(&self, kind: &str) -> serde_json::Value {
        let file = self.index["reply"][kind]["jsonFile"]
            .as_str()
            .unwrap_or_else(|| panic!("CMake's file-API reply has no `{kind}` object"));
        read_json(&self.reply_dir.join(file))
    }

    /// The link command of [`LINK_ORACLE_TARGET`], fragment by fragment.
    fn oracle_link_line(&self) -> Vec<LinkFragment> {
        let codemodel = self.object("codemodel-v2");

        // Single-config generator (Ninja), so there is exactly one configuration.
        let targets = codemodel["configurations"][0]["targets"]
            .as_array()
            .expect("the codemodel lists targets");
        let target_file = targets
            .iter()
            .find(|target| target["name"] == LINK_ORACLE_TARGET)
            .and_then(|target| target["jsonFile"].as_str())
            .unwrap_or_else(|| {
                panic!("cpp/CMakeLists.txt no longer defines the target `{LINK_ORACLE_TARGET}`")
            });
        let target = read_json(&self.reply_dir.join(target_file));

        target["link"]["commandFragments"]
            .as_array()
            .unwrap_or_else(|| panic!("target `{LINK_ORACLE_TARGET}` has no link command"))
            .iter()
            .map(|fragment| LinkFragment {
                text: fragment["fragment"].as_str().unwrap_or_default().to_owned(),
                role: fragment["role"].as_str().unwrap_or_default().to_owned(),
            })
            .collect()
    }

    /// What the C++ compiler driver adds to a link on its own:
    /// `which` is `linkLibraries` or `linkDirectories`.
    fn cxx_implicit(&self, which: &str) -> Vec<String> {
        let toolchains = self.object("toolchains-v1");
        let cxx = toolchains["toolchains"]
            .as_array()
            .and_then(|all| all.iter().find(|toolchain| toolchain["language"] == "CXX"))
            .expect("the CMake project enables C++");
        cxx["compiler"]["implicit"][which]
            .as_array()
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Translates one CMake link fragment into cargo directives.
///
/// Libraries become `rustc-link-search` + `rustc-link-lib` where possible,
/// because those two propagate from a library crate to whatever finally
/// links it; `rustc-link-arg` only applies to the crate being built. For this
/// single-crate smoke test either would do. For a `-sys` style crate it is
/// the difference between working and not.
fn emit_link_fragment(fragment: &LinkFragment, build_dir: &Path) {
    let text = fragment.text.trim();
    if text.is_empty() {
        return;
    }

    match fragment.role.as_str() {
        "libraryPath" => {
            if let Some(directory) = text.strip_prefix("-L") {
                println!("cargo::rustc-link-search=native={directory}");
            }
        }
        "libraries" => {
            // Runtime search paths for the shared libraries. Under Nix this
            // is what lets the binary start outside the dev shell.
            if text.starts_with("-Wl,") {
                println!("cargo::rustc-link-arg={text}");
                return;
            }
            if let Some(name) = text.strip_prefix("-l") {
                println!("cargo::rustc-link-lib={name}");
                return;
            }

            // Everything else is a path to a library file, relative to the
            // build directory for our own targets and absolute for imported
            // ones.
            let path = build_dir.join(text);
            let (Some(directory), Some(file_name)) =
                (path.parent(), path.file_name().and_then(|name| name.to_str()))
            else {
                panic!("cannot make sense of link fragment `{text}`");
            };

            if let Some(name) = library_name(file_name, ".a") {
                println!("cargo::rustc-link-search=native={}", directory.display());
                // +whole-archive: Qt's resource and plugin registration live
                // in objects that nothing references by symbol.
                let modifiers = if name == SHIM_TARGET { ":+whole-archive" } else { "" };
                println!("cargo::rustc-link-lib=static{modifiers}={name}");
            } else if let Some(name) = library_name(file_name, ".so") {
                println!("cargo::rustc-link-search=native={}", directory.display());
                println!("cargo::rustc-link-lib=dylib={name}");
            } else {
                // An object file or something equally literal.
                println!("cargo::rustc-link-arg={}", path.display());
            }
        }
        // Compiler-driver flags for C++ (`-g`, `-O2`, `-fuse-ld=...`):
        // rustc drives its own link and they do not apply.
        "flags" => {}
        other => {
            println!("cargo::warning=ignoring CMake link fragment `{text}` with unknown role `{other}`");
        }
    }
}

/// `libKF6XmlGui.so.6.33.0` with suffix `.so` gives `KF6XmlGui`.
fn library_name<'a>(file_name: &'a str, suffix: &str) -> Option<&'a str> {
    let stem = file_name.strip_prefix("lib")?;
    let end = stem.find(suffix)?;
    let after = &stem[end + suffix.len()..];
    // Accept `.so` and `.so.6` and `.so.6.33.0`, not `.sorted`.
    (after.is_empty() || after.starts_with('.')).then_some(&stem[..end])
}
