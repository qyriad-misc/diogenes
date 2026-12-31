//! A whole job on any zip, into a folder that has others beside it and links in it.
#![no_main]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use diogenes_archive_model::{BackendCandidate, BackendChoice, BackendId, BackendRule, BackendRuleId, BackendRuleOrigin, BackendRuleScope, EntrySelection};
use diogenes_job_engine::{JobLink, run_job};
use diogenes_job_model::{JobCommand, JobConflictPolicy, JobId, JobOutcome, JobPromptRoute, JobWireOsString, JobWirePath};
use diogenes_job_proto::{JobArchiveHold, JobEvent, JobKind, JobMakes, JobOnSupervisorLoss, JobSpec, JobStagingPlan};
use libfuzzer_sys::fuzz_target;

/// Nobody to ask. Remembers what the job said that it would make.
#[derive(Debug, Default)]
struct Nobody {
    makes: Option<JobMakes>,
    /// The job is told to stop when it has said so many things more. `None`: never.
    stops_after: Option<usize>,
}

impl JobLink for Nobody {
    fn emit(&mut self, event: JobEvent) {
        if let JobEvent::Planned { makes, .. } = event {
            self.makes = makes;
        }
        self.stops_after = self.stops_after.map(|more| more.saturating_sub(1));
    }
    fn poll(&mut self) -> Option<JobCommand> {
        self.stops_after.take_if(|more| *more == 0).map(|_| JobCommand::Cancel)
    }
}

fn wire(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}

/// All that is there, with links as links.
fn below(folder: &Path, but: &Path, found: &mut BTreeMap<PathBuf, String>) {
    use std::os::unix::fs::MetadataExt as _;
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path == but {
            continue;
        }
        let metadata = path.symlink_metadata().unwrap();
        let contents = if metadata.is_file() { fs::read(&path).unwrap() } else { Vec::new() };
        found.insert(path.clone(), format!("{:o} {} {} {contents:?}", metadata.mode(), metadata.nlink(), metadata.mtime_nsec()));
        if metadata.is_dir() {
            below(&path, but, found);
        }
    }
}

fn world() -> &'static PathBuf {
    static WORLD: OnceLock<PathBuf> = OnceLock::new();
    WORLD.get_or_init(|| {
        let world = std::env::temp_dir().join(format!("diogenes-fuzz-{}", std::process::id()));
        let _ = fs::remove_dir_all(&world);
        fs::create_dir_all(world.join("folder/deeper")).unwrap();
        fs::write(world.join("outside.txt"), "the person's").unwrap();
        fs::write(world.join("folder/file"), "the person's").unwrap();
        world
    })
}

fuzz_target!(|bytes: &[u8]| {
    let world = world();
    let out = world.join("destination");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(out.join("links")).unwrap();
    fs::write(out.join("mine.txt"), "the person's").unwrap();
    std::os::unix::fs::symlink("../../folder", out.join("links/to-folder")).unwrap();
    std::os::unix::fs::symlink("../../outside.txt", out.join("links/to-file")).unwrap();
    // Inside, so that writing it is no change beside the destination.
    let archive = world.join("destination/links/a.zip");
    fs::write(&archive, bytes).unwrap();
    let mut before = BTreeMap::new();
    below(world, &out, &mut before);

    let policies = [JobConflictPolicy::Ask, JobConflictPolicy::Overwrite, JobConflictPolicy::KeepBoth, JobConflictPolicy::Skip];
    let staging = out.join(".diogenes-staging-00000000000000000000000000000001");
    let rule = BackendRule {
        id: BackendRuleId("fuzz".to_owned()),
        when: BackendRuleScope::default(),
        order: vec![BackendCandidate::Backend(BackendId("rust-zip".to_owned()))],
        because: "it is what ships".to_owned(),
        origin: BackendRuleOrigin::JobOverride,
    };
    let spec = JobSpec {
        id: JobId(1),
        kind: JobKind::Extract { archive: wire(&archive), fingerprint: None, held_to: JobArchiveHold::NoDocument, selection: EntrySelection::All, destination: wire(&out) },
        backend: BackendChoice::Chain { rules: vec![rule], exclusions: vec![] },
        plan_overrides: Default::default(),
        staging: JobStagingPlan { directories: vec![wire(&staging)] },
        conflicts: policies[bytes.len() % policies.len()],
        prompts: JobPromptRoute::Unattended,
        isolation: None,
        on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
        tuning: Default::default(),
    };
    // A third of them, somewhere between the first word and the last. How far the threads are by then is
    // no matter of the input, so a job that is stopped may do otherwise the next time.
    let mut nobody = Nobody { stops_after: (bytes.len() % 3 == 0).then_some(bytes.len() / 3 % 8), ..Nobody::default() };
    let outcome = run_job(spec, &mut nobody);
    // What was asked for was counted before anything was made, and what was left out is read off the account.
    if let Some(makes) = nobody.makes {
        match &outcome.outcome {
            JobOutcome::Completed { committed, account: _ } => {
                assert_eq!(committed.entries + committed.entries_left_out, makes.entries, "nothing is left out without a word: {outcome:?}");
            }
            // The others it never came to, or took back (0036 amendment 37).
            JobOutcome::Cancelled { committed, .. } | JobOutcome::Failed { committed, .. } => {
                assert!(committed.entries + committed.entries_left_out <= makes.entries, "more than was asked for: {outcome:?}");
            }
        }
    }
    assert!(!staging.exists(), "{outcome:?}");
    let mut after = BTreeMap::new();
    below(world, &out, &mut after);
    assert_eq!(before, after, "{outcome:?}");
});
