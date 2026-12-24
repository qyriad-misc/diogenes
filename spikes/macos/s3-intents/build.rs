//! Links the Swift static library into the Rust executable when one was
//! built, and says so loudly when it was not (decision 0006 D6.4's two tiers,
//! in miniature).
//!
//! `scripts/build-s3.sh` compiles the Swift with `swiftc` first and passes
//! what it produced through these environment variables:
//!
//! - `S3_SWIFT_LIB_DIR`: directory holding `libDiogenesSpikeIntents.a`
//! - `S3_SWIFT_SEARCH_PATHS`: colon-separated directories for the Swift
//!   runtime's import libraries (the SDK's and the toolchain's)
//! - `S3_LINK_DEPENDENCY_INFO`: where the linker should write its dependency
//!   info, which `appintentsmetadataprocessor` reads
//!
//! Without `S3_SWIFT_LIB_DIR` the app builds with no App Intents at all.

fn main() {
    println!("cargo:rerun-if-env-changed=S3_SWIFT_LIB_DIR");
    println!("cargo:rerun-if-env-changed=S3_SWIFT_SEARCH_PATHS");
    println!("cargo:rerun-if-env-changed=S3_LINK_DEPENDENCY_INFO");
    println!("cargo:rustc-check-cfg=cfg(spike_intents_linked)");

    let Some(library_dir) = std::env::var_os("S3_SWIFT_LIB_DIR") else {
        println!("cargo:warning=S3_SWIFT_LIB_DIR is not set: building s3-intents WITHOUT the Swift App Intents library. Shortcuts will list nothing for this build.");
        return;
    };
    let library_dir = std::path::PathBuf::from(library_dir);
    let library = library_dir.join("libDiogenesSpikeIntents.a");
    println!("cargo:rerun-if-changed={}", library.display());

    println!("cargo:rustc-cfg=spike_intents_linked");
    println!("cargo:rustc-link-search=native={}", library_dir.display());
    // Nothing in Rust refers to the Swift intent types; the system finds them
    // by name at run time. Without whole-archive the linker would drop them.
    println!("cargo:rustc-link-lib=static:+whole-archive=DiogenesSpikeIntents");

    // The Swift object names the libraries it needs (swiftCore, AppIntents, …)
    // in its own autolink entries; the linker only has to be told where the
    // Swift import libraries are.
    if let Some(paths) = std::env::var_os("S3_SWIFT_SEARCH_PATHS") {
        for path in std::env::split_paths(&paths) {
            println!("cargo:rustc-link-search=native={}", path.display());
        }
    }
    println!("cargo:rustc-link-arg-bins=-Wl,-rpath,/usr/lib/swift");

    if let Some(dependency_info) = std::env::var_os("S3_LINK_DEPENDENCY_INFO") {
        println!("cargo:rustc-link-arg-bins=-Wl,-dependency_info,{}", std::path::Path::new(&dependency_info).display());
    }
}
