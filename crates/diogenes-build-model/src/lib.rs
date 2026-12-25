//! The build as data: what a target is (platform, architecture, and what
//! it is compiled against), the table of build steps, and [`resolve_build`],
//! the pure function that says what a host can produce for a target and
//! which holes it leaves (0009 D5–D6).
//!
//! It is pure in 0001 D1.4's sense, with the ui-pure crates (0009 D4.4): no
//! environment, file system, clock or process (0009 D5).
//!
//! What is resolved so far is what staging and running the two Linux targets of the
//! Nix dev shell needs (roadmap M1.P). Every other step and platform answers
//! *not yet resolved*, with the roadmap package that will; none answers with a guess.

// A pure crate (0001 D1.4): nothing here may observe the machine it runs on.
// The deny-list these lints read is the `clippy.toml` at the repository root;
// `cargo xtask layout --check` fails if this attribute is removed.
#![deny(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros,
    clippy::iter_over_hash_type
)]

mod provenance;
mod resolve;
mod steps;
mod target;

pub use provenance::{BuildEvidenceFile, BuildEvidenceRecord, BuildInputProvenance, BuildPairEvidence, BuildProvenance, BuildRouteTaken};
pub use resolve::{BuildPlanResolution, BuildRoute, BuildStepDisposition, resolve_build};
pub use steps::{
    BUILD_STEPS, BuildCapability, BuildHostRequirement, BuildHostSet, BuildStepAbsence, BuildStepDeclaration, BuildStepId, BuildStepNotYetResolved, BuildStepRow,
    BuildStepScope,
};
pub use target::{
    BuildDeliverableKind, BuildHostOs, BuildInputDigests, BuildInputId, BuildInputPin, BuildInputSource, BuildPinnedInput, BuildRuntimeDescription, BuildTargetArch,
    BuildTargetDescription, BuildTargetFile, BuildTargetName, FacilityAbsentByDecision,
};
