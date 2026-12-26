//! The table of 0008 §4, for machines this is not running on (0016 item 4).

use std::num::NonZeroU32;

use diogenes_archive_model::{ArchiveReported, EntryIndependence};
use diogenes_job_proto::{JobCommitUnit, JobDurability, JobExecutionPlan, JobPipelineShape, JobPlanOverrides, JobPlanReason};

use super::*;

#[test]
fn each_power_of_two_starts_a_bucket() {
    let mut sizes = JobEntrySizeHistogram::EMPTY;
    for bytes in [0, 1, 2, 3, 4, u64::MAX] {
        sizes.add(ArchiveReported::Reported(bytes));
    }
    sizes.add(ArchiveReported::NotStored);
    sizes.add(ArchiveReported::NotReportedByBackend);

    assert_eq!(sizes.by_bit_length[..5], [1, 1, 2, 1, 0]);
    assert_eq!(sizes.by_bit_length[64], 1);
    assert_eq!(sizes.unknown, 2);
}

const SSD: JobDeviceFacts = JobDeviceFacts { seek_penalty: JobDeviceAnswer::No, remote: JobDeviceAnswer::No, atomic_no_replace: JobDeviceAnswer::Yes };

/// Many small entries of a zip, into a folder that has files, on a local SSD of a
/// machine of 64 cores.
fn facts() -> JobPlanFacts {
    let mut entry_sizes = JobEntrySizeHistogram::EMPTY;
    (0..1000).for_each(|_| entry_sizes.add(ArchiveReported::Reported(1000)));
    JobPlanFacts {
        archive: Some(JobOpenedArchiveFacts { independence: EntryIndependence::Independent, indexed: true }),
        entry_sizes,
        source: SSD,
        output: Some(JobOutputFacts { device: SSD, kind: JobOutputKind::ExistingFolder, can_stage: true }),
        machine: JobMachineFacts { cores: NonZeroU32::new(64).unwrap(), closing_is_slow: false },
    }
}

fn plan(facts: &JobPlanFacts) -> JobExecutionPlan {
    DefaultJobExecutionPlanner.plan(facts)
}

fn says(plan: &JobExecutionPlan, what: &str) -> bool {
    plan.reasons.iter().any(|JobPlanReason(reason)| reason.contains(what))
}

#[test]
fn the_destination_decides_how_many_work_at_once() {
    use JobDeviceAnswer::{No, Unknown, Yes};
    let cases = [
        // seek penalty, remote, cores, workers, why
        (Yes, No, 64, 1, "slow to go from one place"),
        (Yes, Yes, 64, 1, "slow to go from one place"),
        (Unknown, Yes, 64, 4, "on the network"),
        (No, Yes, 1, 4, "on the network"),
        (Unknown, Unknown, 64, 2, "not known"),
        (Unknown, No, 64, 2, "not known"),
        (No, Unknown, 64, 2, "not known"),
        (No, No, 64, 8, "64 cores"),
        (No, No, 3, 3, "3 cores"),
    ];
    for (seek_penalty, remote, cores, workers, why) in cases {
        let mut facts = facts();
        facts.machine.cores = NonZeroU32::new(cores).unwrap();
        // The other disk must not be what is looked at.
        facts.source = JobDeviceFacts::default();
        facts.output.as_mut().unwrap().device = JobDeviceFacts { seek_penalty, remote, ..SSD };
        let plan = plan(&facts);
        assert_eq!(plan.shape, JobPipelineShape::PerEntryFanOut { workers, closers: 0 }, "{seek_penalty:?} {remote:?} {cores}");
        assert!(says(&plan, why), "{:?}", plan.reasons);
    }
}

#[test]
fn where_closing_is_slow_others_do_it() {
    let mut facts = facts();
    facts.machine.closing_is_slow = true;
    assert_eq!(plan(&facts).shape, JobPipelineShape::PerEntryFanOut { workers: 8, closers: 16 });
    facts.output = None;
    assert_eq!(plan(&facts).shape, JobPipelineShape::PerEntryFanOut { workers: 8, closers: 0 }, "nothing is written, so nothing is closed");
}

#[test]
fn nobody_is_started_who_has_nothing_to_do() {
    let mut facts = facts();
    facts.entry_sizes = JobEntrySizeHistogram::EMPTY;
    facts.entry_sizes.add(ArchiveReported::Reported(5));
    facts.entry_sizes.add(ArchiveReported::NotStored);
    assert_eq!(plan(&facts).shape, JobPipelineShape::PerEntryFanOut { workers: 2, closers: 0 });

    // One of exactly the threshold, for which there is the lane.
    facts.entry_sizes = JobEntrySizeHistogram::EMPTY;
    facts.entry_sizes.add(ArchiveReported::Reported(64 << 20));
    let plan = plan(&facts);
    assert_eq!(plan.shape, JobPipelineShape::PerEntryFanOut { workers: 1, closers: 0 });
    assert!(says(&plan, "stream lane"), "{:?}", plan.reasons);
}

#[test]
fn what_can_only_be_read_in_order_has_one_decoder() {
    let archives = [
        (EntryIndependence::Independent, false, "from start to end"),
        (EntryIndependence::SolidBlocks, true, "compressed together"),
        (EntryIndependence::Sequential, false, "after all the data before it"),
    ];
    for (independence, indexed, why) in archives {
        let mut facts = facts();
        facts.archive = Some(JobOpenedArchiveFacts { independence, indexed });
        let extracted = plan(&facts);
        assert_eq!(extracted.shape, JobPipelineShape::SequentialDecode { writers: 4 });
        assert!(says(&extracted, why), "{:?}", extracted.reasons);

        facts.output = None;
        assert_eq!(plan(&facts).shape, JobPipelineShape::SequentialDecode { writers: 0 });
    }
}

#[test]
fn what_is_written_decides_how_it_gets_its_name() {
    let cases = [
        (JobOutputKind::NewFolder, JobCommitUnit::StagedRoot, JobDurability::None),
        (JobOutputKind::ExistingFolder, JobCommitUnit::PerFile, JobDurability::None),
        (JobOutputKind::NewArchive, JobCommitUnit::WholeArchive, JobDurability::None),
        (JobOutputKind::ReplacedArchive, JobCommitUnit::WholeArchive, JobDurability::SyncOnCommit),
    ];
    for (kind, commit, durability) in cases {
        let mut facts = facts();
        facts.output.as_mut().unwrap().kind = kind;
        assert_eq!((plan(&facts).commit, plan(&facts).durability), (commit, durability), "{kind:?}");

        facts.output.as_mut().unwrap().can_stage = false;
        let degraded = plan(&facts);
        assert_eq!(degraded.commit, JobCommitUnit::InPlaceBestEffort);
        assert!(says(&degraded, "half-written"), "{:?}", degraded.reasons);
    }

    let mut facts = facts();
    facts.output.as_mut().unwrap().device.atomic_no_replace = JobDeviceAnswer::No;
    assert!(says(&plan(&facts), "only if it is free"), "0008 §5 G4: never silently");

    facts.output = None;
    let nothing = plan(&facts);
    assert_eq!((nothing.commit, nothing.durability), (JobCommitUnit::PerFile, JobDurability::None));
    assert!(says(&nothing, "writes nothing"));
}

/// The row "Add": reading is what is done at once.
#[test]
fn an_archive_is_made_from_as_many_files_at_once_as_their_disk_allows() {
    let mut facts = facts();
    facts.archive = None;
    facts.output.as_mut().unwrap().kind = JobOutputKind::NewArchive;
    facts.output.as_mut().unwrap().device = JobDeviceFacts::default();
    assert_eq!(plan(&facts).shape, JobPipelineShape::PerEntryFanOut { workers: 8, closers: 0 });
    facts.source.seek_penalty = JobDeviceAnswer::Yes;
    assert_eq!(plan(&facts).shape, JobPipelineShape::PerEntryFanOut { workers: 1, closers: 0 });
}

#[test]
fn every_field_can_be_overridden_and_the_reasons_are_kept() {
    let mut facts = facts();
    facts.output.as_mut().unwrap().kind = JobOutputKind::NewFolder;
    let planned = plan(&facts);
    let overrides = JobPlanOverrides {
        shape: Some(JobPipelineShape::PerEntryFanOut { workers: 64, closers: 3 }),
        stream_threshold: Some(1),
        chunk: Some(2),
        depth: Some(3),
        commit: Some(JobCommitUnit::PerFile),
        durability: Some(JobDurability::SyncEveryFile),
        reasons: Some(vec![JobPlanReason("I know this disk".to_owned())]),
    };
    let expected = JobExecutionPlan {
        shape: JobPipelineShape::PerEntryFanOut { workers: 64, closers: 3 },
        stream_threshold: 1,
        chunk: 2,
        depth: 3,
        commit: JobCommitUnit::PerFile,
        durability: JobDurability::SyncEveryFile,
        reasons: [planned.reasons.clone(), vec![JobPlanReason("I know this disk".to_owned())]].concat(),
    };
    assert_eq!(overridden(planned.clone(), overrides, &facts), expected);
    assert_eq!(overridden(planned.clone(), JobPlanOverrides::default(), &facts), planned);
}

/// A shape may not be right for the archive, which whoever asked for it had not
/// opened. The job is done all the same, and says how.
#[test]
fn what_cannot_be_done_is_not_done_and_is_said() {
    let mut facts = facts();
    let asked = |facts: &JobPlanFacts, overrides| {
        let plan = overridden(plan(facts), overrides, facts);
        assert!(says(&plan, "not as asked for"), "{:?}", plan.reasons);
        plan
    };
    let shaped = |shape| JobPlanOverrides { shape: Some(shape), ..Default::default() };

    assert_eq!(asked(&facts, shaped(JobPipelineShape::PerEntryFanOut { workers: 0, closers: 0 })).shape, JobPipelineShape::PerEntryFanOut { workers: 1, closers: 0 });
    assert_eq!(asked(&facts, shaped(JobPipelineShape::SequentialDecode { writers: 0 })).shape, JobPipelineShape::SequentialDecode { writers: 1 });
    let no_chunks = asked(&facts, JobPlanOverrides { chunk: Some(0), depth: Some(0), ..Default::default() });
    assert_eq!((no_chunks.chunk, no_chunks.depth), (1, 1));
    // Something is there already, so it cannot all appear at once.
    let commit = JobPlanOverrides { commit: Some(JobCommitUnit::StagedRoot), ..Default::default() };
    assert_eq!(asked(&facts, commit).commit, JobCommitUnit::PerFile);

    facts.archive.as_mut().unwrap().indexed = false;
    let fan_out = shaped(JobPipelineShape::PerEntryFanOut { workers: 9, closers: 0 });
    assert_eq!(asked(&facts, fan_out).shape, JobPipelineShape::SequentialDecode { writers: 4 });
}
