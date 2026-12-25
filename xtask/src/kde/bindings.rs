//! `cargo xtask kde-bindings --write | --check` (0004 D2.5, D2.6).
//!
//! Writes three files of raw Rust declarations into the `-sys` crate, or
//! checks that the ones checked in are what it would write:
//!
//! - `bindings.rs`: the functions and types of the vendored units, and the
//!   enums `wrappers.toml` names, by bindgen;
//! - `supplement.rs`: the same for the hand-written supplement's header;
//! - `callback_signatures.rs`: the callback registrations (`callbacks.rs`).
//!
//! The output depends on the vendored files and on Cargo.lock, and on nothing
//! of the machine: the headers are read as C, for one fixed target, against
//! the few stand-ins for system headers below. So any host with a libclang
//! can check it, without Qt and without Linux's headers.

use std::path::{Path, PathBuf};

use super::wrappers::{SysCrate, Wrapper, WrapperFeature, Wrappers};
use super::{callbacks, read_text, vendor, write_file};
use crate::failure::{CommandFailure, CommandResult};

#[derive(Debug, clap::Args)]
#[group(id = "kde-bindings-mode", required = true, multiple = false, args = ["write", "check"])]
pub struct KdeBindingsArgs {
    /// Write the raw declarations of the KDE binding
    #[arg(long)]
    write: bool,

    /// Fail if the checked-in declarations are not what --write would write
    #[arg(long)]
    check: bool,
}

pub fn run(args: KdeBindingsArgs) -> CommandResult {
    if args.write {
        return write();
    }
    check()?;
    println!("kde-bindings --check: the declarations are what the vendored units say, and every cast is in the table.");
    Ok(())
}

/// One generated file.
#[derive(Debug)]
struct GeneratedFile {
    path: PathBuf,
    text: String,
}

fn write() -> CommandResult {
    // Declarations of files nobody vouches for would be worse than stale ones.
    vendor::check()?;
    let sys = SysCrate::locate();
    for file in generate(&sys)? {
        write_file(&file.path, file.text.as_bytes())?;
        println!("kde-bindings: wrote {} ({} lines)", file.path.display(), file.text.lines().count());
    }
    Ok(())
}

/// `kde-bindings --check`, as `cargo xtask check` runs it too (0009 D8).
pub fn check() -> CommandResult {
    let sys = SysCrate::locate();
    super::check::check_upcasts(&sys)?;

    let mut stale = Vec::new();
    for file in generate(&sys)? {
        let found = read_text(&file.path)?;
        if found != file.text {
            let at = found.lines().zip(file.text.lines()).position(|(found, wanted)| found != wanted);
            let line = at.unwrap_or_else(|| found.lines().count().min(file.text.lines().count()));
            stale.push(format!(
                "{} differs from line {} on:\n        checked in: {}\n        generated:  {}",
                file.path.display(),
                line + 1,
                found.lines().nth(line).unwrap_or("(end of file)"),
                file.text.lines().nth(line).unwrap_or("(end of file)"),
            ));
        }
    }
    if stale.is_empty() {
        return Ok(());
    }
    Err(CommandFailure::CheckFailed {
        check: "kde-bindings --check",
        findings: format!("{}\nRun `cargo xtask kde-bindings --write` and commit the result.", super::list_problems(&stale)),
    })
}

fn generate(sys: &SysCrate) -> Result<Vec<GeneratedFile>, CommandFailure> {
    let wrappers = sys.wrappers()?;
    let source = |name: &str| sys.root.join("src").join(name);

    // First, because it needs no libclang and its problems say more.
    let callback_signatures = callbacks::render(sys, &wrappers)?;

    let scratch = Scratch::prepare(sys, &wrappers)?;
    let core = scratch.declare(&wrappers, WrapperFeature::Core, &[])?;
    let known = declared_types(&core);
    let gui = scratch.declare(&wrappers, WrapperFeature::Gui, &known)?;
    let mut bindings = format!("{BINDINGS_HEADER}\n{core}");
    bindings.push_str("\n/// The units that link a GUI library (0004 D2.8).\n#[cfg(feature = \"gui\")]\npub use gui_units::*;\n");
    bindings.push_str("#[cfg(feature = \"gui\")]\nmod gui_units {\nuse super::*;\n\n");
    bindings.push_str(&gui);
    bindings.push_str("}\n");

    let mut known = known;
    known.extend(declared_types(&gui));
    let supplement = format!("{SUPPLEMENT_HEADER}\n{}", scratch.declare_supplement(&known)?);

    Ok(vec![
        GeneratedFile { path: source("bindings.rs"), text: bindings },
        GeneratedFile { path: source("supplement.rs"), text: supplement },
        GeneratedFile { path: source("callback_signatures.rs"), text: callback_signatures },
    ])
}

const BINDINGS_HEADER: &str = "\
// Written by `cargo xtask kde-bindings --write` from the vendored units. Do not edit.
//
// Declarations of the units `wrappers.toml` lists, `core` ones first and `gui`
// ones in a module of their own. Registrations of callbacks are absent: see
// `callback_signatures.rs`.
";

const SUPPLEMENT_HEADER: &str = "\
// Written by `cargo xtask kde-bindings --write` from
// `supplement/dio_kde_supplement.h`. Do not edit.

use crate::bindings::*;
";

/// Every type a piece of bindgen's output declares.
fn declared_types(text: &str) -> Vec<String> {
    let name_after = |line: &str, keyword: &str| {
        let rest = line.strip_prefix(keyword)?;
        let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(rest.len());
        Some(rest[..end].to_owned())
    };
    text.lines()
        .filter_map(|line| ["pub struct ", "pub union ", "pub type "].iter().find_map(|keyword| name_after(line, keyword)))
        .collect()
}

/// A directory of headers laid out for one bindgen run: the vendored ones
/// without their untyped callback registrations, and stand-ins for the
/// system's.
#[derive(Debug)]
struct Scratch {
    root: PathBuf,
}

/// The target the headers are read for. The declarations hold for every
/// 64-bit Linux; bindgen's layout assertions, compiled into the crate, are
/// what would say otherwise.
const CLANG_TARGET: &str = "--target=x86_64-unknown-linux-gnu";

/// All that the vendored headers use of the system's: `size_t`, the integer
/// types, `bool`, and the functions `qtlibc.h`'s inline helpers call. The
/// types come from the compiler's own macros, so they are the target's.
const SYSTEM_HEADERS: &[(&str, &str)] = &[
    ("stddef.h", "#pragma once\ntypedef __SIZE_TYPE__ size_t;\ntypedef __PTRDIFF_TYPE__ ptrdiff_t;\n#define NULL ((void*)0)\n"),
    ("stdbool.h", "#pragma once\n#define bool _Bool\n#define true 1\n#define false 0\n"),
    (
        "stdint.h",
        "#pragma once\n\
         typedef __INT8_TYPE__ int8_t;\ntypedef __INT16_TYPE__ int16_t;\ntypedef __INT32_TYPE__ int32_t;\ntypedef __INT64_TYPE__ int64_t;\n\
         typedef __UINT8_TYPE__ uint8_t;\ntypedef __UINT16_TYPE__ uint16_t;\ntypedef __UINT32_TYPE__ uint32_t;\ntypedef __UINT64_TYPE__ uint64_t;\n\
         typedef __INTPTR_TYPE__ intptr_t;\ntypedef __UINTPTR_TYPE__ uintptr_t;\n",
    ),
    ("stdio.h", "#pragma once\n#define stderr ((void*)0)\nint fprintf(void*, const char*, ...);\n"),
    ("stdlib.h", "#pragma once\n#include <stddef.h>\nvoid* malloc(size_t);\nvoid free(void*);\nvoid abort(void);\n"),
    ("string.h", "#pragma once\n#include <stddef.h>\nsize_t strlen(const char*);\nvoid* memcpy(void*, const void*, size_t);\n"),
    ("unistd.h", "#pragma once\ntypedef int pid_t;\ntypedef unsigned long dev_t;\ntypedef unsigned gid_t;\ntypedef unsigned uid_t;\ntypedef unsigned mode_t;\n"),
    ("xcb/xproto.h", "#pragma once\n"),
];

impl Scratch {
    fn prepare(sys: &SysCrate, wrappers: &Wrappers) -> Result<Self, CommandFailure> {
        let repository = sys.root.parent().and_then(Path::parent).expect("the -sys crate is in crates/");
        // By process, so that two agents in one tree do not share it.
        let root = repository.join("target/xtask").join(format!("kde-bindings-{}", std::process::id()));
        let scratch = Scratch { root };

        for (name, text) in SYSTEM_HEADERS {
            write_file(&scratch.root.join("system").join(name), text.as_bytes())?;
        }
        for file in wrappers.vendored_files() {
            let text = match Path::new(&file).extension().and_then(|extension| extension.to_str()) {
                Some("hpp") => {
                    let holder = wrappers.units.iter().find(|wrapper| wrapper.file("hpp") == file);
                    let duplicates = holder.map_or(&[][..], |wrapper| &wrapper.duplicates);
                    let text = read_text(&sys.vendored().join(&file))?;
                    // `callback_signatures.rs` declares the ones that are used, with their types.
                    let absent = |line: &str| {
                        line.contains("intptr_t slot)") || duplicates.iter().any(|function| line.contains(&format!(" {function}(")))
                    };
                    text.lines().filter(|line| !absent(line)).map(|line| format!("{line}\n")).collect()
                }
                Some("h") => read_text(&sys.vendored().join(&file))?,
                _ => continue,
            };
            write_file(&scratch.root.join("vendor/libqt6c").join(&file), text.as_bytes())?;
        }
        let supplement = "supplement/dio_kde_supplement.h";
        write_file(&scratch.root.join(supplement), read_text(&sys.root.join(supplement))?.as_bytes())?;
        Ok(scratch)
    }

    /// bindgen, set up the way all three runs share.
    fn builder(&self, known_types: &[String]) -> bindgen::Builder {
        let mut builder = bindgen::Builder::default()
            .clang_args(["-x", "c", "-std=c11", CLANG_TARGET, "-nostdinc"])
            .clang_arg("-isystem")
            .clang_arg(self.root.join("system").to_string_lossy())
            .clang_arg("-isystem")
            .clang_arg(self.root.join("vendor/libqt6c/src").to_string_lossy())
            .detect_include_paths(false)
            .formatter(bindgen::Formatter::Prettyplease)
            .disable_header_comment()
            .generate_comments(false)
            .derive_debug(true)
            // The union in `libqt_list` cannot derive it; the crate implements it by hand (0004 D2.5).
            .no_debug("libqt_list.*")
            // A C++ object is not copied by copying its address's first byte.
            .no_copy("[QK][A-Z].*")
            .default_enum_style(bindgen::EnumVariation::Consts)
            .prepend_enum_name(false)
            .merge_extern_blocks(true)
            .rust_target(bindgen::RustTarget::stable(85, 0).expect("bindgen knows Rust 1.85, the first with edition 2024"))
            .rust_edition(bindgen::RustEdition::Edition2024);
        for known in known_types {
            builder = builder.blocklist_type(known);
        }
        builder
    }

    fn declare(&self, wrappers: &Wrappers, feature: WrapperFeature, known_types: &[String]) -> Result<String, CommandFailure> {
        let mut builder = self.builder(known_types);
        let mut headers = Vec::new();
        let of_this_feature: Vec<&Wrapper> = wrappers.units.iter().filter(|wrapper| wrapper.feature == feature).collect();
        for wrapper in of_this_feature {
            headers.push(self.root.join("vendor/libqt6c").join(wrapper.file("hpp")));
            builder = builder.allowlist_file(format!(".*/{}\\.hpp", wrapper.unit));
            if !wrapper.enums.is_empty() {
                headers.push(self.root.join("vendor/libqt6c").join(wrapper.file("h")));
            }
            for name in &wrapper.enums {
                builder = builder.allowlist_type(name);
            }
        }
        generate_with(builder, &headers, "the vendored units")
    }

    fn declare_supplement(&self, known_types: &[String]) -> Result<String, CommandFailure> {
        let header = self.root.join("supplement/dio_kde_supplement.h");
        let builder = self.builder(known_types).allowlist_file(".*/dio_kde_supplement\\.h");
        generate_with(builder, &[header], "the supplement")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Only this process's own scratch copy; left behind, it is litter in target/.
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn generate_with(builder: bindgen::Builder, headers: &[PathBuf], of: &str) -> Result<String, CommandFailure> {
    // Loading libclang panics inside bindgen when there is none.
    if std::panic::catch_unwind(bindgen::clang_version).is_err() {
        return Err(CommandFailure::CouldNotRun {
            doing: format!("declaring {of} in Rust"),
            problem: "libclang, which reads the C headers, could not be loaded (the message above names what was tried)".to_owned(),
            remedy: "install libclang 18 or later (Debian and Ubuntu: `libclang-dev`; Fedora: `clang-libs`; Nix: \
                     `llvmPackages.libclang`), or set LIBCLANG_PATH to the directory that holds it"
                .to_owned(),
        });
    }
    let includes: String = headers.iter().map(|header| format!("#include \"{}\"\n", header.display())).collect();
    let bindings = builder.header_contents("diogenes_kde_bindings.h", &includes).generate().map_err(|error| CommandFailure::CouldNotRun {
        doing: format!("declaring {of} in Rust"),
        problem: error.to_string(),
        remedy: "if clang names a missing header, add a stand-in for it to SYSTEM_HEADERS in xtask/src/kde/bindings.rs".to_owned(),
    })?;
    Ok(bindings.to_string())
}
