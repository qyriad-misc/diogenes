//! What a job's staging is called, and how it is removed (0008 §5).

use std::io;
use std::path::{Path, PathBuf};

use diogenes_job_model::{JobId, JobWireOsString, JobWirePath};
use diogenes_job_proto::{JobError, JobKind, JobOutcome, JobSpec, JobStagingPlan};

/// `.diogenes-staging-<job-id-hex>` (0008 §5).
pub(crate) fn staging_name(job: JobId) -> String {
    format!(".diogenes-staging-{:032x}", job.0)
}

/// Names the job's staging directory, unless whoever wrote the specification has:
/// in the folder that is extracted into, or beside the archive that is made or
/// changed. A job that writes nothing gets none.
///
/// `Err` is for a directory that somebody named otherwise. Whatever has the right
/// name is removed without a question if this job dies, by a later launch too, and
/// nothing else is.
pub(crate) fn name_staging(spec: &mut JobSpec) -> Result<(), String> {
    let name = staging_name(spec.id);
    for directory in &spec.staging.directories {
        let is_named_right = directory.os.to_os_string().is_some_and(|directory| Path::new(&directory).file_name() == Some(name.as_ref()));
        if !is_named_right {
            return Err(format!("the staging directory “{}” is not called “{name}”, so nothing could tell later that it may be removed", directory.os.to_string_lossy()));
        }
    }
    if !spec.staging.directories.is_empty() {
        return Ok(());
    }

    let (beside, is_folder) = match &spec.kind {
        JobKind::Extract { destination, .. } => (destination, true),
        JobKind::Add { archive, .. } | JobKind::Delete { archive, .. } => (archive, false),
        JobKind::List { .. } | JobKind::Test { .. } | JobKind::ProbeBackends => return Ok(()),
    };
    // A path from another kind of system names nothing here, and the engine says so.
    let Some(beside) = beside.os.to_os_string().map(PathBuf::from) else { return Ok(()) };
    let folder = if is_folder { &beside } else { beside.parent().unwrap_or(Path::new("")) };
    let directory = JobWirePath { os: JobWireOsString::from_os_str(folder.join(name).as_os_str()), access_grant: None };
    spec.staging.directories.push(directory);
    Ok(())
}

/// Everything a job with this plan may leave: the directories, and the files that a
/// `WholeArchive` job may have staged as instead (0008 A26).
pub(crate) fn staged_places(staging: &JobStagingPlan) -> Vec<JobWirePath> {
    [staging.directories.clone(), staging.sibling_files()].concat()
}

/// Whether what is staged is a finished archive that could not be put in its place, and the
/// person is told to do that by hand (0014 Deferred 4). Then neither this nor a later launch
/// may remove it.
pub(crate) fn is_told_to_be_kept(outcome: &JobOutcome) -> bool {
    matches!(outcome, JobOutcome::Failed { error: JobError::ReplaceLeftOriginal { .. } | JobError::ReplaceLeftNameVacant { .. }, .. })
}

/// Something that is still there, and why.
#[derive(Debug)]
pub(crate) struct LeftInPlace {
    pub(crate) place: JobWirePath,
    pub(crate) error: io::Error,
}

/// What removing came to.
#[derive(Debug, Default)]
pub(crate) struct StagingRemoval {
    /// Was there, and is gone.
    pub(crate) removed: Vec<JobWirePath>,
    pub(crate) left: Vec<LeftInPlace>,
}

/// Removes what there is of `places`. May take as long as the disk does, or for ever.
///
/// It goes through no link: a link in a staged tree is removed and what it leads to
/// is not looked at.
pub(crate) fn remove_staged(places: Vec<JobWirePath>) -> StagingRemoval {
    let mut removal = StagingRemoval::default();
    for place in places {
        let Some(path) = place.os.to_os_string().map(PathBuf::from) else { continue };
        match remove_whatever_it_is(&path) {
            Ok(true) => removal.removed.push(place),
            Ok(false) => {}
            Err(error) => removal.left.push(LeftInPlace { place, error }),
        }
    }
    removal
}

/// `Ok(false)`: there was nothing.
fn remove_whatever_it_is(path: &Path) -> io::Result<bool> {
    let is_directory = match path.symlink_metadata() {
        Ok(metadata) => metadata.is_dir(),
        Err(error) if is_absence(&error) => return Ok(false),
        Err(error) => return Err(error),
    };
    let removed = if is_directory { remove_tree(path) } else { std::fs::remove_file(path) };
    match removed {
        // Somebody else, the job itself perhaps, was quicker.
        Err(error) if !is_absence(&error) => Err(error),
        _ => Ok(true),
    }
}

/// `NotADirectory`: the folder it was in is a file by now.
fn is_absence(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)
}

#[cfg(not(unix))]
fn remove_tree(directory: &Path) -> io::Result<()> {
    std::fs::remove_dir_all(directory)
}

/// An archive may hold folders that not even their owner may change, and then nothing in
/// them can be removed before that is changed.
#[cfg(unix)]
fn remove_tree(directory: &Path) -> io::Result<()> {
    match std::fs::remove_dir_all(directory) {
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            let_the_owner_in(directory)?;
            std::fs::remove_dir_all(directory)
        }
        other => other,
    }
}

#[cfg(unix)]
fn let_the_owner_in(directory: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;

    let mut directories = vec![directory.to_owned()];
    while let Some(directory) = directories.pop() {
        std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700))?;
        for entry in std::fs::read_dir(&directory)? {
            let entry = entry?;
            // Of the entry itself, not of what a link leads to.
            if entry.file_type()?.is_dir() {
                directories.push(entry.path());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use diogenes_archive_model::{ArchiveOpenOptions, BackendChoice, EntrySelection};
    use diogenes_job_model::{JobConflictPolicy, JobPromptRoute};
    use diogenes_job_proto::{JobOnSupervisorLoss, JobPlanOverrides, JobTuning};

    use super::*;

    fn wire(path: &Path) -> JobWirePath {
        JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
    }

    fn spec(kind: JobKind) -> JobSpec {
        JobSpec {
            id: JobId(0xabc),
            kind,
            backend: BackendChoice::Chain { rules: Vec::new(), exclusions: Vec::new() },
            plan_overrides: JobPlanOverrides::default(),
            staging: JobStagingPlan { directories: Vec::new() },
            conflicts: JobConflictPolicy::Ask,
            prompts: JobPromptRoute::Unattended,
            isolation: None,
            on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
            tuning: JobTuning::default(),
        }
    }

    fn extraction_to(destination: &Path) -> JobSpec {
        spec(JobKind::Extract { archive: wire(Path::new("a.zip")), fingerprint: None, selection: EntrySelection::All, destination: wire(destination) })
    }

    #[test]
    fn staging_is_beside_what_will_be_committed_and_a_job_that_writes_nothing_has_none() {
        let name = ".diogenes-staging-00000000000000000000000000000abc";
        let mut extraction = extraction_to(Path::new("out"));
        name_staging(&mut extraction).unwrap();
        assert_eq!(extraction.staging.directories, [wire(&Path::new("out").join(name))]);

        let archive = wire(&Path::new("folder").join("a.zip"));
        let mut listing = spec(JobKind::List { archive: archive.clone(), options: ArchiveOpenOptions::default() });
        name_staging(&mut listing).unwrap();
        assert_eq!(listing.staging.directories, []);
        let format = diogenes_archive_model::ArchiveFormat { container: diogenes_archive_model::ArchiveContainer::Zip, filters: Vec::new() };
        let mut addition = spec(JobKind::Add { archive, fingerprint: None, inputs: Vec::new(), format, options: Default::default() });
        name_staging(&mut addition).unwrap();
        assert_eq!(staged_places(&addition.staging), [name.to_owned(), format!("{name}.part")].map(|name| wire(&Path::new("folder").join(name))));
    }

    #[test]
    fn a_caller_may_say_where_and_not_what_it_is_called() {
        let mut spec = extraction_to(Path::new("out"));
        let elsewhere = wire(&Path::new("elsewhere").join(staging_name(spec.id)));
        spec.staging.directories = vec![elsewhere.clone()];
        name_staging(&mut spec).unwrap();
        assert_eq!(spec.staging.directories, [elsewhere]);

        spec.staging.directories = vec![wire(Path::new("Documents"))];
        assert!(name_staging(&mut spec).unwrap_err().contains("Documents"));
    }

    /// An archive can hold a folder that nobody may write to, and a link to anywhere.
    #[cfg(unix)]
    #[test]
    fn a_staged_tree_is_removed_whatever_is_in_it_and_nothing_outside_is() {
        use std::os::unix::fs::PermissionsExt as _;

        let folder = std::env::temp_dir().join(format!("diogenes-staging-{}", std::process::id()));
        let (staging, outside) = (folder.join("staging"), folder.join("outside"));
        std::fs::create_dir_all(staging.join("closed/inner")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        for file in [staging.join("closed/inner/file"), outside.join("file"), folder.join("a single file")] {
            std::fs::write(file, "").unwrap();
        }
        std::os::unix::fs::symlink(&outside, staging.join("closed/link")).unwrap();
        for closed in ["closed/inner", "closed"] {
            std::fs::set_permissions(staging.join(closed), std::fs::Permissions::from_mode(0o500)).unwrap();
        }

        let mode = || std::fs::metadata(&outside).unwrap().permissions().mode();
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o750)).unwrap();
        let before = mode();
        let places = [&staging, &folder.join("a single file"), &folder.join("nothing")].map(|place| wire(place));
        let removal = remove_staged(places.to_vec());
        assert_eq!((removal.removed, removal.left.len()), (places[..2].to_vec(), 0));
        assert!(!staging.exists() && outside.join("file").exists());
        assert_eq!(mode(), before, "a link was not followed");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
