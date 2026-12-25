//! Platform semantics applied to staged files, whoever decoded them (0007 D1,
//! D3, D6).

use std::fmt::Debug;
use std::io::Read;
use std::path::Path;

use diogenes_archive_model::{EntryCompanionRole, EntryMetadata};
use diogenes_job_model::JobWirePath;
use diogenes_job_proto::{DestinationApplied, DestinationApplierId};
use serde::{Deserialize, Serialize};

use crate::{ArchiveError, JobStageContext};

/// One thing a platform wants of an extracted file: its mode and attributes,
/// the quarantine marker or `Zone.Identifier` of the archive it came from, the
/// macOS metadata stored beside it (0007 D1).
///
/// Appliers run on staged files before commit, in a fixed order, for every
/// backend and every delegate (0007 D6). One value per process, shared by the
/// job's threads.
pub trait DestinationApplier: Debug + Send + Sync {
    /// The same every time, and no other applier's.
    fn id(&self) -> DestinationApplierId;

    /// Once per job, before any `apply`: read what the SOURCE archive carries
    /// (0007 D3). An applier that needs nothing of the archive, or finds
    /// nothing, returns an empty plan; not being able to look is an error,
    /// because a marker that may be there must not be dropped in silence.
    fn prepare(&self, archive: &JobWirePath, cx: &JobStageContext) -> Result<DestinationApplierPlan, ArchiveError>;

    /// Per staged file, before commit. Returns what was applied and what could
    /// not be (0007 D3); nothing, if this applier has nothing to do with the
    /// file. Concurrent for different files.
    ///
    /// `staged` is complete and closed, and is the only thing to change. It may
    /// be a link: then act on the link itself or not at all, and never on what it
    /// points to, which can be any file the person owns (0016 item 3). `entry`
    /// is what the backend said; a fact it did not report is not applied and is
    /// not an error.
    ///
    /// There is no context here, so the engine marks the whole call as one that
    /// may never return; keep it short.
    ///
    /// `CouldNotApply` lets the entry be committed without it: this destination
    /// has no such thing. `Err` fails the entry, and is the answer when a
    /// *security* marker cannot be propagated (0007 D6).
    fn apply(
        &self,
        plan: &DestinationApplierPlan,
        staged: &Path,
        entry: &EntryMetadata,
        companions: &mut dyn DestinationCompanionSource,
    ) -> Result<Vec<DestinationApplied>, ArchiveError>;
}

/// What [`DestinationApplier::prepare`] found, for every `apply` of the job:
/// data, so that it can be shared between threads and looked at. No ruling
/// fixes this shape. `Default` is an archive that carries nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DestinationApplierPlan {
    pub markers: Vec<ArchiveSourceMarker>,
}

/// Something attached to the archive file and not in it. No ruling fixes this
/// shape: both that 0007 D3 names are named bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveSourceMarker {
    /// "com.apple.quarantine", "Zone.Identifier".
    pub name: String,
    pub value: Vec<u8>,
}

/// The archive's other entries that describe the one being applied (0007 D3,
/// D6). Implemented by the engine, for one entry at a time. No ruling fixes
/// this shape.
pub trait DestinationCompanionSource: Debug {
    /// The data of this entry's companion of that role, from the start. `None`:
    /// it has none. The engine pairs them, by `classify_entry_companion`; an
    /// applier never sees the archive.
    fn companion(&mut self, role: EntryCompanionRole) -> Result<Option<Box<dyn Read + '_>>, ArchiveError>;
}
