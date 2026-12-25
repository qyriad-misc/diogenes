//! A build target: a checked-in description of what is built, and against what
//! (0009 D5). One file in `targets/` each.

use std::collections::BTreeMap;
use std::fmt;

use diogenes_ui_model::Platform;
use serde::{Deserialize, Serialize};

/// The operating system of the machine that builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildHostOs {
    Linux,
    Macos,
    Windows,
}

/// The processor of the machine that will run what is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildTargetArch {
    #[serde(rename = "x86_64")]
    X86_64,
    #[serde(rename = "aarch64")]
    Aarch64,
}

impl fmt::Display for BuildTargetArch {
    /// As in a target's name and in a Rust triple.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::X86_64 => "x86_64",
            Self::Aarch64 => "aarch64",
        })
    }
}

/// `kde-nix-x86_64`: the stem of the target's file, and the name of its directories.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BuildTargetName(pub String);

impl fmt::Display for BuildTargetName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// `gnome-libraries`: what one thing a target is compiled against is called.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BuildInputId(pub String);

/// One target: `(platform, arch, what it is compiled against)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildTargetDescription {
    pub name: BuildTargetName,
    /// A value, never a `cfg`.
    pub platform: Platform,
    pub arch: BuildTargetArch,
    pub rust_triple: String,
    /// Everything it is compiled against.
    pub inputs: Vec<BuildPinnedInput>,
    /// What a user of the deliverable has.
    pub runtime: BuildRuntimeDescription,
    pub deliverables: Vec<BuildDeliverableKind>,
}

/// A target's file as it is written: everything but the name, which is the file's.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildTargetFile {
    #[serde(deserialize_with = "platform_by_name")]
    platform: Platform,
    arch: BuildTargetArch,
    rust_triple: String,
    deliverables: Vec<BuildDeliverableKind>,
    #[serde(rename = "input")]
    inputs: Vec<BuildPinnedInput>,
    runtime: BuildRuntimeDescription,
}

impl BuildTargetFile {
    pub fn named(self, name: BuildTargetName) -> BuildTargetDescription {
        let Self { platform, arch, rust_triple, deliverables, inputs, runtime } = self;
        BuildTargetDescription { name, platform, arch, rust_triple, inputs, runtime, deliverables }
    }
}

/// `Platform` is the vocabulary's and knows nothing of files.
fn platform_by_name<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Platform, D::Error> {
    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "kebab-case")]
    enum PlatformName {
        Macos,
        Windows,
        Kde,
        Gnome,
    }
    Ok(match PlatformName::deserialize(deserializer)? {
        PlatformName::Macos => Platform::Macos,
        PlatformName::Windows => Platform::Windows,
        PlatformName::Kde => Platform::Kde,
        PlatformName::Gnome => Platform::Gnome,
    })
}

/// Something a target is compiled against, and exactly which one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildPinnedInput {
    pub id: BuildInputId,
    pub pin: BuildInputPin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildInputPin {
    /// A published archive, fetched by `xtask sdk fetch` and verified. One digest per build
    /// host where the archive differs by host (a cross toolchain), one otherwise (a nupkg).
    Fetched { source: BuildInputSource, version: String, digests: BuildInputDigests },
    /// A vendor Flatpak SDK at an OSTree commit.
    FlatpakRuntime { sdk: String, branch: String, commit: String },
    /// Whatever `flake.lock` pins. Exists only where Nix runs.
    NixClosure { flake_lock_node: String },
    /// Supplied by the person building; we pin a version and never redistribute (the macOS SDK).
    UserSupplied { version: String, licence_note: String },
}

/// Where a published archive is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildInputSource(pub String);

/// SHA-256 digests, in hexadecimal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildInputDigests {
    SameOnEveryHost(String),
    /// By the build host's name (`linux`, `macos`, `windows`).
    PerHost(BTreeMap<String, String>),
}

/// What is there on the machine of somebody who has installed the deliverable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildRuntimeDescription {
    pub provides: Vec<String>,
    #[serde(default)]
    pub absent_by_decision: Vec<FacilityAbsentByDecision>,
}

/// Something that could have been there and is not, on purpose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FacilityAbsentByDecision {
    pub facility: String,
    pub reason: String,
}

/// The forms in which a target reaches a user (0009 D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildDeliverableKind {
    InstallTree,
    Flatpak,
    NixPackage,
    AppBundle,
    DiskImage,
    AppDirectory,
    IdentityPackage,
}
