//! A `List` job: open the archive, say how, and send its entries on. Then the listing is
//! complete, whatever happens, and what is left is to compare what the archive says twice of
//! each entry, for which nobody waits (0037 item 3).

use std::ops::ControlFlow;
use std::time::{Duration, Instant};

use diogenes_archive::{ArchiveCandidateSet, ArchiveError, ArchiveListingDigest, ArchiveSession, OwnHeaderComparison};
use diogenes_archive_model::{
    ArchiveListingSeal, ArchiveOpenOptions, ArchiveOwnHeaders, ArchiveReported, ArchiveVerb, BackendChoice, BackendRefusal, BackendResolution, EntryCheck,
    EntryChecksum, EntryDisagreementCounts, EntryIndependence, EntryKind, EntryMetadata, EntryOwnHeaderDisagreement, EntryPath, EntryRecord, EntryStoredName,
    EntryUnixAttributes, OwnHeaderComparisonEnd,
};
use diogenes_job_model::{JobCommitReport, JobIsolation, JobSyscall, JobSyscallSite, JobWirePath};
use diogenes_job_proto::{
    EntryOwnHeaderRemark, JobCommitUnit, JobDurability, JobEntryBatch, JobError, JobEvent, JobExecutionPlan, JobPipelineShape, JobPlanOverrides,
    JobPlanReason,
};

use crate::local_archive::LocalArchive;
use crate::plan::{JobDeviceFacts, JobEntrySizeHistogram, JobMachineFacts, JobOpenedArchiveFacts, JobPlanFacts, overridden};
use crate::resolve::{ArchiveToOpen, open_archive};
use crate::sniff::sniff_format;
use crate::pipeline::stage::{JobStage, JobStop};

/// A `List` job's own part of its specification.
#[derive(Debug)]
pub(crate) struct ListingRequest {
    pub(crate) archive: JobWirePath,
    pub(crate) options: ArchiveOpenOptions,
    pub(crate) backend: BackendChoice,
    pub(crate) isolation: Option<JobIsolation>,
    pub(crate) plan_overrides: JobPlanOverrides,
    pub(crate) candidates: ArchiveCandidateSet,
}

/// The whole job, on the stage's thread.
pub(crate) fn list_archive(request: ListingRequest, stage: &JobStage) -> Result<JobCommitReport, JobStop> {
    let ListingRequest { archive, options, backend, isolation, plan_overrides, candidates } = request;
    let source_trouble = |error: ArchiveError| stop_for(error, &archive, None);

    let source = LocalArchive::open(&archive, &stage.cx).map_err(|error| not_opened(error, &archive))?;
    let format = sniff_format(&source).map_err(source_trouble)?;
    let wanted = ArchiveToOpen { archive: &archive, source: &source, format, options: &options, verb: ArchiveVerb::List, isolation };
    let (mut session, resolution) = open_archive(&wanted, &backend, &candidates, stage)?;
    stage.emit(JobEvent::Planned { plan: plan_of_a_listing(session.facts().independence, plan_overrides), resolution: resolution.clone(), makes: None })?;

    let mut outgoing = OutgoingEntries::new(stage);
    let listing = session
        .list(&mut |record| outgoing.send(record), &stage.cx)
        .map_err(|error| stop_for(error, &archive, Some(&resolution)))?;
    if let Err(FalseSeal { sealed, sent }) = outgoing.finish(&listing.seal)? {
        let what = format!("it vouched for {} entries (digest {:016x}) and gave {} ({:016x})", sealed.0, sealed.1, sent.0, sent.1);
        return Err(stop_for(ArchiveError::FacilityFailed { what }, &archive, Some(&resolution)));
    }
    let compares_descriptions = session.facts().compares_descriptions;
    stage.emit(JobEvent::Listed(listing))?;

    // Nothing can make the listing fail any more.
    if compares_descriptions {
        compare_own_headers(&mut *session, stage)?;
    }
    Ok(stage.ledger().report())
}

/// The second half of the job. How it went is in the ledger, whatever this returns, and `Err`
/// says only that somebody has cancelled it: that the archive cannot be read to the end of this
/// is no failure of the listing.
fn compare_own_headers(session: &mut dyn ArchiveSession, stage: &JobStage) -> Result<(), JobStop> {
    let mut remarks = OutgoingRemarks::new(stage);
    let ended = session.compare_own_headers(&mut |ordinal, disagrees| remarks.send(ordinal, disagrees), &stage.cx);
    let end = match ended {
        Ok(OwnHeaderComparison::NotCompared) => {
            stage.ledger().own_headers_are(ArchiveOwnHeaders::NotCompared);
            return Ok(());
        }
        Ok(OwnHeaderComparison::Finished) => OwnHeaderComparisonEnd::Finished,
        Ok(OwnHeaderComparison::LongerThanTheFile) => OwnHeaderComparisonEnd::LongerThanTheFile,
        Err(ArchiveError::Cancelled | ArchiveError::ListingStopped) => {
            remarks.note(OwnHeaderComparisonEnd::Stopped { because: "it was cancelled".to_owned() });
            return Err(JobStop::Cancelled);
        }
        Err(error) => OwnHeaderComparisonEnd::Stopped { because: error.to_string() },
    };
    let sent = remarks.close_batch();
    remarks.note(end);
    sent
}

/// What an error of opening the archive's own file means for the job. What the system refuses to say of a file that is open is no such thing.
pub(crate) fn not_opened(error: ArchiveError, archive: &JobWirePath) -> JobStop {
    match error {
        ArchiveError::Io { site: JobSyscallSite { call: JobSyscall::Open, .. }, error } => JobError::ArchiveNotOpened { archive: archive.clone(), error }.into(),
        error => stop_for(error, archive, None),
    }
}

/// What an error means for the job. `opened_by`: who was reading, if anyone was
/// yet.
pub(crate) fn stop_for(error: ArchiveError, archive: &JobWirePath, opened_by: Option<&BackendResolution>) -> JobStop {
    let archive = archive.clone();
    // It accepted the archive and then could not go on: the last of those who
    // could not do it.
    let refused = |archive, refusal| {
        let last = opened_by.map(|resolution| (resolution.chosen.clone(), refusal));
        let passed_over = opened_by.iter().flat_map(|resolution| resolution.passed_over.clone()).chain(last).collect();
        JobError::NoBackendAccepted { archive, passed_over }
    };
    let error = match error {
        // The second: only a sink stops a listing, and ours does when nobody
        // listens any more.
        ArchiveError::Cancelled | ArchiveError::ListingStopped => return JobStop::Cancelled,
        ArchiveError::Io { site, error } => JobError::Io { site, error },
        ArchiveError::Damaged { what } => JobError::ArchiveDamaged { archive, what },
        ArchiveError::PasswordRequired { for_entry } => JobError::PasswordRequired { archive, for_entry: for_entry.map(|entry| *entry) },
        ArchiveError::Unsupported(feature) => refused(archive, BackendRefusal::Unsupported(feature)),
        ArchiveError::FacilityFailed { what } => refused(archive, BackendRefusal::Failed { what }),
        ArchiveError::EntryDoesNotMatch(mismatch) => JobError::ListingNoLongerMatches { archive, wanted: mismatch.wanted, found: mismatch.found },
    };
    error.into()
}

/// 0016 item 4: "the plan of a job that writes nothing says `PerFile` and `None`,
/// and a reason says that it writes nothing". No planner is asked, since there is
/// nothing to decide: a backend lists on one thread. The numbers for the stream lane are
/// 0008 §4's defaults, and nothing reads them.
fn plan_of_a_listing(independence: EntryIndependence, overrides: JobPlanOverrides) -> JobExecutionPlan {
    let plan = JobExecutionPlan {
        shape: JobPipelineShape::SequentialDecode { writers: 0 },
        stream_threshold: 64 * 1024 * 1024,
        chunk: 1024 * 1024,
        depth: 8,
        commit: JobCommitUnit::PerFile,
        durability: JobDurability::None,
        reasons: vec![JobPlanReason("one thread and no writers: a listing reads the archive's entries in order and writes nothing".to_owned())],
    };
    let facts = JobPlanFacts {
        // Of a listing: there is no reading in another order.
        archive: Some(JobOpenedArchiveFacts { independence, indexed: false }),
        entry_sizes: JobEntrySizeHistogram::EMPTY,
        source: JobDeviceFacts::default(),
        output: None,
        machine: JobMachineFacts::here(),
    };
    overridden(plan, overrides, &facts)
}

/// 0008 §3: "<= 4096 entries or 50 ms per batch".
const MOST_ENTRIES: usize = 4096;
const LONGEST_WAIT: Duration = Duration::from_millis(50);

/// And a size, since a batch must fit a frame of 16 MiB whatever its names and
/// comments are (0014 Deferred 1). Half of a frame, of which [`encoded_size`]
/// counts more than there will be.
const MOST_BYTES: usize = 8 * 1024 * 1024;

/// A seal that is not of the listing it came with: number of entries, and digest.
/// Every later job would address entries by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FalseSeal {
    sealed: (u64, u64),
    sent: (u64, u64),
}

/// Records on their way out, folded into the digest and never kept (0014).
#[derive(Debug)]
struct OutgoingEntries<'s> {
    stage: &'s JobStage,
    digest: ArchiveListingDigest,
    batch: JobEntryBatch,
    batch_bytes: usize,
    batch_started: Instant,
}

impl<'s> OutgoingEntries<'s> {
    fn new(stage: &'s JobStage) -> Self {
        Self { stage, digest: ArchiveListingDigest::new(), batch: Vec::new(), batch_bytes: 0, batch_started: Instant::now() }
    }

    /// Time is looked at when a record comes, so what a batch holds waits for the
    /// next one, however long that takes to read.
    fn send(&mut self, record: EntryRecord) -> ControlFlow<()> {
        let bytes = encoded_size(&record);
        if self.batch_bytes + bytes > MOST_BYTES && self.close_batch().is_err() {
            return ControlFlow::Break(());
        }

        if self.batch.is_empty() {
            self.batch_started = Instant::now();
        }
        self.digest.add(&record);
        self.batch.push(record);
        self.batch_bytes += bytes;
        self.stage.cx.add_entry();

        if (self.batch.len() == MOST_ENTRIES || self.batch_started.elapsed() >= LONGEST_WAIT) && self.close_batch().is_err() {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }

    fn close_batch(&mut self) -> Result<(), JobStop> {
        self.batch_bytes = 0;
        if !self.batch.is_empty() {
            self.stage.emit(JobEvent::Entries(std::mem::take(&mut self.batch)))?;
        }
        Ok(())
    }

    /// Sends the last batch, and compares what was sent with what the backend
    /// vouches for.
    fn finish(mut self, seal: &ArchiveListingSeal) -> Result<Result<(), FalseSeal>, JobStop> {
        self.close_batch()?;
        let sealed = (seal.entries, seal.digest);
        let sent = (self.digest.entries(), self.digest.digest());
        Ok(if sealed == sent { Ok(()) } else { Err(FalseSeal { sealed, sent }) })
    }
}

/// "At least every 500 ms while there is progress" (0037 item 1).
const LONGEST_SILENCE: Duration = Duration::from_millis(500);

/// What was found out about entries' own headers, on its way out.
#[derive(Debug)]
struct OutgoingRemarks<'s> {
    stage: &'s JobStage,
    compared: u64,
    disagree: EntryDisagreementCounts,
    differ: Vec<EntryOwnHeaderRemark>,
    batch_started: Instant,
}

impl<'s> OutgoingRemarks<'s> {
    fn new(stage: &'s JobStage) -> Self {
        let remarks = Self { stage, compared: 0, disagree: EntryDisagreementCounts::default(), differ: Vec::new(), batch_started: Instant::now() };
        remarks.note(OwnHeaderComparisonEnd::Underway);
        remarks
    }

    /// Time is looked at when an entry comes, as for a batch of entries. A remark waits no longer
    /// than those do: it may be what a person has to be told (0037 item 4.2).
    fn send(&mut self, ordinal: u64, disagrees: EntryOwnHeaderDisagreement) -> ControlFlow<()> {
        self.compared += 1;
        if disagrees.is_any() {
            self.disagree.add(disagrees);
            self.differ.push(EntryOwnHeaderRemark { ordinal, disagrees });
        }
        let longest = if self.differ.is_empty() { LONGEST_SILENCE } else { LONGEST_WAIT };
        if (self.differ.len() == MOST_ENTRIES || self.batch_started.elapsed() >= longest) && self.close_batch().is_err() {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }

    fn close_batch(&mut self) -> Result<(), JobStop> {
        self.batch_started = Instant::now();
        self.note(OwnHeaderComparisonEnd::Underway);
        self.stage.emit(JobEvent::OwnHeaders { compared: self.compared, differ: std::mem::take(&mut self.differ) })?;
        Ok(())
    }

    /// Puts down how far it has come, for the outcome of the job, which may be another's to say.
    fn note(&self, end: OwnHeaderComparisonEnd) {
        self.stage.ledger().own_headers_are(ArchiveOwnHeaders::Compared { entries: self.compared, disagree: self.disagree, end });
    }
}

/// No less than the bytes a record takes in a frame (0008 §2: `postcard`): its
/// text, in full, and room for everything of a fixed size.
fn encoded_size(record: &EntryRecord) -> usize {
    let EntryRecord { ordinal: _, metadata, check } = record;
    // Spelled out, so that a field that is added is thought about here.
    let EntryMetadata {
        path,
        kind,
        size: _,
        packed_size: _,
        modified: _,
        created: _,
        accessed: _,
        unix,
        dos_attributes: _,
        method: _,
        encryption: _,
        checksum,
        xattr_names,
        ntfs_stream_names,
        comment,
    } = metadata;
    let EntryCheck { stored_name_hash: _, size: _, checksum: check_checksum, entry_offset: _ } = check;

    let target = match kind {
        ArchiveReported::Reported(EntryKind::Symlink { target } | EntryKind::Hardlink { target }) => path_size(target),
        _ => 0,
    };
    let owners = match unix {
        ArchiveReported::Reported(EntryUnixAttributes { owner, group, .. }) => [owner, group].into_iter().flatten().map(String::len).sum(),
        _ => 0,
    };
    let checksums: usize = [checksum, check_checksum]
        .into_iter()
        .map(|checksum| match checksum {
            ArchiveReported::Reported(EntryChecksum::Other { algorithm, value }) => algorithm.len() + value.len(),
            _ => 0,
        })
        .sum();
    let names: usize = [xattr_names, ntfs_stream_names]
        .into_iter()
        .map(|names| match names {
            ArchiveReported::Reported(names) => names.iter().map(|name| name.len() + LENGTH).sum(),
            _ => 0,
        })
        .sum();
    let comment = match comment {
        ArchiveReported::Reported(comment) => comment.len(),
        _ => 0,
    };
    FIXED + path_size(path) + target + owners + checksums + names + comment
}

/// Everything in a record but its text. 720 bytes in memory, of which a frame
/// takes about a hundred; the rest is for the names of methods and schemes, which
/// are short, being a backend's own words.
const FIXED: usize = 512;
/// The most that a length before a text or a list takes.
const LENGTH: usize = 10;

fn path_size(path: &EntryPath) -> usize {
    let EntryPath { stored, decoded, decoding, alternates, hazards } = path;
    let stored_size = |stored: &EntryStoredName| match stored {
        EntryStoredName::Utf8SameAsDecoded => 0,
        EntryStoredName::Bytes(bytes) => bytes.len(),
        // Each unit in up to three bytes.
        EntryStoredName::Wide(units) => 3 * units.len(),
    };
    let stored = match stored {
        ArchiveReported::Reported(stored) => stored_size(stored),
        _ => 0,
    };
    let alternates: usize = alternates.iter().map(|alternate| stored_size(&alternate.stored) + 4 * LENGTH).sum();
    decoded.len() + decoding.encoding.0.len() + stored + alternates + LENGTH * hazards.len()
}

#[cfg(test)]
mod tests {
    use diogenes_archive_model::{
        ArchiveEncryptionScheme, EntryAlternateName, EntryAlternateNameSource, EntryCompressionMethod, EntryEncryption, EntryNameDecoding,
        EntryNameDecodingBasis, EntryNameEncoding, EntryPathHazard, EntryTimestamp, EntryTimestampPrecision, EntryTimestampZone,
    };

    use super::*;

    const LONG: usize = 10_000;

    fn path(name: &str) -> EntryPath {
        EntryPath {
            stored: ArchiveReported::Reported(EntryStoredName::Utf8SameAsDecoded),
            alternates: vec![],
            decoded: name.to_owned(),
            decoding: EntryNameDecoding { encoding: EntryNameEncoding("UTF-8".to_owned()), basis: EntryNameDecodingBasis::ValidUtf8, lossy: true },
            hazards: vec![],
        }
    }

    /// Every number as large as it gets, and no text to speak of.
    fn record() -> EntryRecord {
        let time = EntryTimestamp { seconds: i64::MIN, nanos: u32::MAX, precision: EntryTimestampPrecision::Nanos, zone: EntryTimestampZone::LocalUnspecified };
        let number = ArchiveReported::Reported(u64::MAX);
        let unix = EntryUnixAttributes { mode: Some(u32::MAX), uid: Some(u64::MAX), gid: Some(u64::MAX), owner: None, group: None };
        let scheme = ArchiveEncryptionScheme::Other("PKWARE strong encryption".to_owned());
        EntryRecord {
            ordinal: u64::MAX,
            metadata: EntryMetadata {
                path: path("a"),
                kind: ArchiveReported::Reported(EntryKind::File),
                size: number,
                packed_size: number,
                modified: ArchiveReported::Reported(time),
                created: ArchiveReported::Reported(time),
                accessed: ArchiveReported::Reported(time),
                unix: ArchiveReported::Reported(unix),
                dos_attributes: ArchiveReported::Reported(u32::MAX),
                method: ArchiveReported::Reported(EntryCompressionMethod::Other("WavPack (zip method 97)".to_owned())),
                encryption: ArchiveReported::Reported(EntryEncryption::Encrypted { scheme: ArchiveReported::Reported(scheme) }),
                checksum: ArchiveReported::Reported(EntryChecksum::Crc32(u32::MAX)),
                xattr_names: ArchiveReported::NotStored,
                ntfs_stream_names: ArchiveReported::NotStored,
                comment: ArchiveReported::NotStored,
            },
            check: EntryCheck { stored_name_hash: u64::MAX, size: number, checksum: ArchiveReported::NotStored, entry_offset: number },
        }
    }

    /// Each kind of text by itself, or one that is counted twice would make up for
    /// one that is forgotten.
    #[test]
    fn a_record_takes_no_more_room_in_a_frame_than_is_reckoned() {
        let long = "n".repeat(LONG);
        let odd_checksum = || ArchiveReported::Reported(EntryChecksum::Other { algorithm: "a".repeat(LONG), value: vec![0xff; LONG] });
        let many = || ArchiveReported::Reported(vec!["x".to_owned(); LONG]);
        let owners = EntryUnixAttributes { owner: Some(long.clone()), group: Some(long.clone()), ..Default::default() };
        let alternate = EntryAlternateName { source: EntryAlternateNameSource::PaxPath, stored: EntryStoredName::Bytes(vec![0xff; 3]), used: true };
        type Change<'c> = &'c dyn Fn(&mut EntryRecord);
        let cases: [(&str, Change<'_>); 15] = [
            ("numbers", &|_| ()),
            ("name", &|record| record.metadata.path = path(&long)),
            ("stored name", &|record| record.metadata.path.stored = ArchiveReported::Reported(EntryStoredName::Bytes(vec![0xff; LONG]))),
            ("wide name", &|record| record.metadata.path.stored = ArchiveReported::Reported(EntryStoredName::Wide(vec![0xffff; LONG]))),
            ("alternate names", &|record| record.metadata.path.alternates = vec![alternate.clone(); LONG]),
            ("encoding", &|record| record.metadata.path.decoding.encoding.0 = long.clone()),
            ("hazards", &|record| record.metadata.path.hazards = vec![EntryPathHazard::Nul; LONG]),
            ("symlink", &|record| record.metadata.kind = ArchiveReported::Reported(EntryKind::Symlink { target: path(&long) })),
            ("hard link", &|record| record.metadata.kind = ArchiveReported::Reported(EntryKind::Hardlink { target: path(&long) })),
            ("owners", &|record| record.metadata.unix = ArchiveReported::Reported(owners.clone())),
            ("checksum", &|record| record.metadata.checksum = odd_checksum()),
            ("checksum to compare", &|record| record.check.checksum = odd_checksum()),
            ("attributes", &|record| record.metadata.xattr_names = many()),
            ("streams", &|record| record.metadata.ntfs_stream_names = many()),
            ("comment", &|record| record.metadata.comment = ArchiveReported::Reported(long.clone())),
        ];
        for (what, change) in cases {
            let mut record = record();
            change(&mut record);
            let (reckoned, takes) = (encoded_size(&record), postcard::to_stdvec(&record).expect("it is data").len());
            assert!(takes <= reckoned, "{what}: {takes} bytes, and {reckoned} were reckoned");
        }
    }
}
