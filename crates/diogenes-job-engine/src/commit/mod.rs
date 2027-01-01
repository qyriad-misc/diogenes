//! How what a job made gets its final name (0008 §5).
//!
//! | `JobCommitUnit` | Here |
//! |---|---|
//! | `StagedRoot` | [`JobDestination::commit`] of the one top folder |
//! | `PerFile` | [`JobDestination::commit`] of each file, or [`JobDestination::replace`] |
//! | `WholeArchive` | [`JobArchivePlace::commit`] |
//! | `InPlaceBestEffort` | [`JobDestination::create_file`] in the destination itself |
//!
//! **G1, name atomicity,** holds because a final name is only ever given by one rename
//! (or, where there is none that refuses a taken name, by a second name and the removal
//! of the first). Where it does not hold a `JobDiagnostic::GuaranteeDegraded` says so
//! (G4): files are written in place, or copied to another disk that is mounted inside the
//! destination.
//!
//! Only this module and [`crate::destination_root`] make, move or remove anything.

mod archive_place;
pub(crate) mod held;
mod job_destination;
mod made_folders;
pub(crate) mod moved;
mod probe;
mod remove;

pub use archive_place::{JobArchiveCommit, JobArchiveCommitError, JobArchivePlace};
pub use job_destination::{JobDestination, JobDestinationEnding, JobDestinationFacts, JobDestinationReplaced, JobDestinationTree};
pub use remove::remove_staged;
