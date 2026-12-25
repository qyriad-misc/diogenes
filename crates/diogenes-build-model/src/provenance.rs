//! How a build that happened was made, and which builds somebody has watched run
//! (0009 D6.4, D7.5).

use serde::{Deserialize, Serialize};

use crate::{BuildCapability, BuildDeliverableKind, BuildHostOs, BuildInputId, BuildInputPin, BuildTargetName};

/// How an input was actually satisfied in one build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildInputProvenance {
    AsPinned { pin: BuildInputPin },
    /// `version` is the revision of the package set, which decides the version of
    /// everything in it.
    FromNix { flake_lock_nar_hash: String, version: String },
    /// Found on this machine by a probe. Development only: `xtask package` refuses it
    /// without `--allow-host-sdk <reason>`, and the reason is recorded.
    FromHost { found_by: String, version: String },
}

/// What a product binary knows of how it was built.
///
/// `xtask` writes it as JSON and tells the product binary's build script where, in
/// `DIOGENES_BUILD_PROVENANCE` (0009 D2). The build scripts that embed it, and what
/// shows it, are roadmap package M9.D.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildProvenance {
    pub target: BuildTargetName,
    pub built_on: BuildHostOs,
    pub built_by: BuildRouteTaken,
    pub rustc: String,
    pub inputs: Vec<(BuildInputId, BuildInputProvenance)>,
    pub holes: Vec<BuildCapability>,
}

/// A build that happened took one of these; `BuildRoute::Unsupported` never gets this far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildRouteTaken {
    Native,
    Cross,
    InsideLinuxEnvironment,
}

/// Why a pair of host and target may be called what it is called.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildPairEvidence {
    /// Somebody watched this (host, target, deliverable) produce its artefact and launched it.
    Ran { on: String, date: String, commit: String, saw: String },
    Claimed { cites: String },
}

/// `targets/evidence.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildEvidenceFile {
    #[serde(rename = "record")]
    pub records: Vec<BuildEvidenceRecord>,
}

/// One of its records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildEvidenceRecord {
    pub host: BuildHostOs,
    pub target: BuildTargetName,
    /// Which deliverable was produced and launched. Absent for a run of the staged tree
    /// alone, which shows that the pair builds and that the app runs, and says nothing
    /// of a package.
    pub deliverable: Option<BuildDeliverableKind>,
    pub evidence: BuildPairEvidence,
}
