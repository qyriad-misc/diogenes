//! A toy facility that does whole verbs, and a toy applier.

use std::fs;
use std::io;
use std::io::{Read, Write as _};
use std::path::{Component, Path, PathBuf};

use diogenes_archive_model::{
    ArchiveDelegateCancel, ArchiveDelegateId, ArchiveDelegatePresence, ArchiveDelegateProgress, ArchiveDelegatePrompts, ArchiveDelegateTerms,
    ArchiveOpenOptions, ArchiveReported, ArchiveVerb, BackendCodeKind, BackendRefusal, EntryCompanionRole, EntryKind, EntryMetadata,
};
use diogenes_job_model::{JobSyscall, JobSyscallSite, JobWirePath};
use diogenes_job_proto::{DestinationApplied, DestinationApplierId, JobStagingPlan};

use super::backend::{ToyArchiveBackend, ToyArchiveSource, wire_path};
use super::format::{ToyArchive, toy_format};
use crate::{
    ArchiveBackend as _, ArchiveDelegateReport, ArchiveError, ArchiveOperationDelegate, ArchiveSecrets, ArchiveSourceMarker, ArchiveWholeVerb,
    DestinationApplier, DestinationApplierPlan, DestinationCompanionSource, JobStageContext,
};

/// Extracts and makes whole toy archives, reporting entries and nothing finer.
///
/// It cannot ask for a password and does not do links, so it leaves those out
/// and warns: the staged tree is then not what the listing says, as can happen
/// with a real one (0007 D4.5).
#[derive(Debug, Clone)]
pub struct ToyArchiveDelegate {
    id: ArchiveDelegateId,
}

impl ToyArchiveDelegate {
    pub fn new(id: &str) -> Self {
        Self { id: ArchiveDelegateId(id.to_owned()) }
    }

    fn extract_all(archive: &JobWirePath, staging: &Path, cx: &JobStageContext) -> Result<ArchiveDelegateReport, ArchiveError> {
        let bytes = at(cx, JobSyscall::Read, &local(archive)?, |path| fs::read(path))?;
        let session = ToyArchiveBackend::new("toy")
            .open(&ToyArchiveSource::new(bytes), &ArchiveOpenOptions::default(), cx)
            .map_err(|refusal| ArchiveError::FacilityFailed { what: format!("the toy facility could not open the archive: {refusal:?}") })?;

        let mut warnings = Vec::new();
        let mut entries = session.into_sequential()?;
        while let Some((record, data)) = entries.next_entry(&ArchiveSecrets::Declined)? {
            cx.checkpoint()?;
            let name = record.metadata.path.decoded;
            let relative = Path::new(&name);
            if !relative.components().all(|component| matches!(component, Component::Normal(_))) {
                return Err(ArchiveError::FacilityFailed { what: format!("the toy facility will not write “{name}”, which may be outside the folder") });
            }

            let staged = staging.join(relative);
            match record.metadata.kind {
                ArchiveReported::Reported(EntryKind::Directory) => at(cx, JobSyscall::CreateDirectory, &staged, |path| fs::create_dir_all(path))?,
                ArchiveReported::Reported(EntryKind::File) => {
                    let mut contents = Vec::new();
                    match data.read_to_end(&mut contents).map_err(ArchiveError::from_read_error) {
                        Ok(_) => {
                            let folder = staged.parent().unwrap_or(staging);
                            at(cx, JobSyscall::CreateDirectory, folder, |path| fs::create_dir_all(path))?;
                            at(cx, JobSyscall::Write, &staged, |path| fs::write(path, &contents))?;
                        }
                        Err(ArchiveError::PasswordRequired { .. }) => warnings.push(format!("“{name}” is locked and was left out")),
                        Err(error) => return Err(error),
                    }
                }
                _ => warnings.push(format!("“{name}” is a link and was left out")),
            }
            cx.add_entry();
        }
        Ok(ArchiveDelegateReport { warnings })
    }

    fn compress(inputs: &[JobWirePath], staging: &Path, cx: &JobStageContext) -> Result<ArchiveDelegateReport, ArchiveError> {
        let mut archive = ToyArchive::independent();
        for input in inputs {
            cx.checkpoint()?;
            let path = local(input)?;
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                return Err(ArchiveError::FacilityFailed { what: format!("the toy facility cannot store the name of “{}”", path.display()) });
            };
            let contents = at(cx, JobSyscall::Read, &path, |path| fs::read(path))?;
            archive = archive.file(name, contents);
            cx.add_entry();
        }
        at(cx, JobSyscall::Write, &staging.join("archive.toy"), |path| fs::write(path, archive.to_bytes()))?;
        Ok(ArchiveDelegateReport::default())
    }
}

impl ArchiveOperationDelegate for ToyArchiveDelegate {
    fn id(&self) -> ArchiveDelegateId {
        self.id.clone()
    }

    fn presence(&self) -> Result<ArchiveDelegatePresence, BackendRefusal> {
        Ok(ArchiveDelegatePresence { build: ToyArchiveBackend::build(), code: BackendCodeKind::Rust })
    }

    fn offers(&self, verb: &ArchiveWholeVerb) -> Result<ArchiveDelegateTerms, BackendRefusal> {
        let (verb, format) = match verb {
            ArchiveWholeVerb::ExtractAll { format, .. } => (ArchiveVerb::ExtractAll, format),
            ArchiveWholeVerb::Compress { format, options, .. } => {
                ToyArchiveBackend::refuse_options(options)?;
                (ArchiveVerb::Create, format)
            }
        };
        if *format != toy_format() {
            return Err(BackendRefusal::NotOffered { verb, format: format.clone() });
        }
        Ok(ArchiveDelegateTerms {
            progress: ArchiveDelegateProgress::Entries,
            cancel: ArchiveDelegateCancel::Cooperative,
            prompts: ArchiveDelegatePrompts::Unavailable,
        })
    }

    fn run(&self, verb: &ArchiveWholeVerb, staging: &JobStagingPlan, cx: &JobStageContext) -> Result<ArchiveDelegateReport, ArchiveError> {
        let [directory] = staging.directories.as_slice() else {
            let what = format!("the toy facility needs one staging directory and was given {}", staging.directories.len());
            return Err(ArchiveError::FacilityFailed { what });
        };
        let directory = local(directory)?;
        match verb {
            ArchiveWholeVerb::ExtractAll { archive, .. } => Self::extract_all(archive, &directory, cx),
            ArchiveWholeVerb::Compress { inputs, .. } => Self::compress(inputs, &directory, cx),
        }
    }
}

/// Propagates a marker: if `x.toy` has an `x.toy.marker` beside it, its
/// contents are appended to every file extracted from `x.toy`. It counts as a
/// security marker, so failing to is an error. An inline companion's data is
/// appended too, if the file has one.
#[derive(Debug, Clone)]
pub struct ToyDestinationApplier {
    id: DestinationApplierId,
}

impl ToyDestinationApplier {
    pub fn new(id: &str) -> Self {
        Self { id: DestinationApplierId(id.to_owned()) }
    }
}

impl DestinationApplier for ToyDestinationApplier {
    fn id(&self) -> DestinationApplierId {
        self.id.clone()
    }

    fn prepare(&self, archive: &JobWirePath, cx: &JobStageContext) -> Result<DestinationApplierPlan, ArchiveError> {
        let mut beside = local(archive)?.into_os_string();
        beside.push(".marker");
        let found = at(cx, JobSyscall::Read, Path::new(&beside), |path| match fs::read(path) {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        })?;
        Ok(DestinationApplierPlan { markers: found.into_iter().map(|value| ArchiveSourceMarker { name: "toy marker".to_owned(), value }).collect() })
    }

    fn apply(
        &self,
        plan: &DestinationApplierPlan,
        staged: &Path,
        _entry: &EntryMetadata,
        companions: &mut dyn DestinationCompanionSource,
    ) -> Result<Vec<DestinationApplied>, ArchiveError> {
        let mut to_append: Vec<(String, Vec<u8>)> = plan.markers.iter().map(|marker| (marker.name.clone(), marker.value.clone())).collect();
        if let Some(mut companion) = companions.companion(EntryCompanionRole::AppleDoubleInline)? {
            let mut value = Vec::new();
            companion.read_to_end(&mut value).map_err(ArchiveError::from_read_error)?;
            to_append.push(("companion".to_owned(), value));
        }

        let mut applied = Vec::new();
        for (what, value) in to_append {
            fs::OpenOptions::new()
                .append(true)
                .open(staged)
                .and_then(|mut file| file.write_all(&value))
                .map_err(|error| ArchiveError::io(JobSyscallSite { call: JobSyscall::Write, path: wire_path(staged) }, &error))?;
            applied.push(DestinationApplied::Applied { what });
        }
        Ok(applied)
    }
}

/// The companions of one entry, already in memory.
#[derive(Debug, Clone, Default)]
pub struct ToyCompanionSource {
    pub companions: Vec<(EntryCompanionRole, Vec<u8>)>,
}

impl DestinationCompanionSource for ToyCompanionSource {
    fn companion(&mut self, role: EntryCompanionRole) -> Result<Option<Box<dyn Read + '_>>, ArchiveError> {
        let found = self.companions.iter().find(|(its_role, _)| *its_role == role);
        Ok(found.map(|(_, data)| Box::new(data.as_slice()) as Box<dyn Read>))
    }
}

/// Runs one system call on `path`, marked.
fn at<T>(cx: &JobStageContext, call: JobSyscall, path: &Path, run: impl FnOnce(&Path) -> io::Result<T>) -> Result<T, ArchiveError> {
    let site = JobSyscallSite { call, path: wire_path(path) };
    let _inside = cx.entering(site.clone());
    run(path).map_err(|error| ArchiveError::io(site, &error))
}

fn local(path: &JobWirePath) -> Result<PathBuf, ArchiveError> {
    path.os.to_os_string().map(PathBuf::from).ok_or_else(|| ArchiveError::FacilityFailed {
        what: format!("“{}” is a path from another operating system", path.os.to_string_lossy()),
    })
}
