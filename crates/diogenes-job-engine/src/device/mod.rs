//! What a device says about itself, for the plan (0008 §4).
//!
//! Every answer can be wrong, and "unknown" is one: what each system is asked, and how far
//! it can be believed, is in `docs/research/device-facts.md`. None of it is needed for a
//! job to be right, only for it to be fast. A caller who knows better says so of the
//! plan (`JobPlanOverrides`), or of the facts
//! ([`JobDestination::with_facts`](crate::JobDestination::with_facts)).

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::io;
use std::path::Path;

use diogenes_archive::JobStageContext;
use diogenes_job_model::{JobSyscall, JobSyscallSite};

use diogenes_job_proto::JobDiagnostic;

use crate::destination_root::wire;
use crate::{JobDeviceAnswer, JobDeviceFacts};

/// The device that a file or folder lies on. `Default` is one that said nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobDeviceReport {
    /// What a plan is made from. `atomic_no_replace` is always unknown here: only trying
    /// tells ([`JobDestination::facts`](crate::JobDestination::facts)).
    pub facts: JobDeviceFacts,
    /// It can be pulled out: a stick, a card, a drive on a cable.
    pub removable: JobDeviceAnswer,
    /// As the system calls it: `ext4`, `apfs`, `NTFS`.
    pub file_system: Option<String>,
    /// That this person may still use. `None` too of a file system without a limit, or that says
    /// nothing about it: it has no size then either.
    pub free_bytes: Option<u64>,
    /// Files and folders that this person may still make. `None`: there is no such limit, or it is
    /// not said (0036 §3).
    pub free_files: Option<u64>,
    /// Two paths with the same number are on one volume, and one can be renamed to the
    /// other. Two numbers may still be one disk.
    pub volume: Option<u64>,
    /// What the system refused to say, each with its error, for the log. That it has nothing to say
    /// of something is no refusal, and is not here: the answer is unknown then, and nobody can do
    /// anything about it.
    pub not_read: Vec<String>,
}

impl JobDeviceReport {
    /// `None` if the system refused, which is put down.
    fn read<T>(&mut self, what: &str, answer: io::Result<T>) -> Option<T> {
        answer.map_err(|error| self.not_read.push(format!("{what}: {error}"))).ok()
    }
}

/// Asks about the device of `path`, which must be there. It may take as long as the device
/// does, and is marked; whatever cannot be learnt is unknown, and no error. What the system refused to
/// say is told to `cx` as well: a plan that was made without it, or a question about room that was
/// not asked, can be understood then.
pub fn device_report(path: &Path, cx: &JobStageContext) -> JobDeviceReport {
    let report = {
        let _inside = cx.entering(JobSyscallSite { call: JobSyscall::ReadMetadata, path: wire(path) });
        ask_the_system(path)
    };
    if !report.not_read.is_empty() {
        cx.note(JobDiagnostic::DeviceNotKnown { path: wire(path), not_read: report.not_read.clone() });
    }
    report
}

fn ask_the_system(path: &Path) -> JobDeviceReport {
    #[cfg(target_os = "linux")]
    return linux::report(path);
    #[cfg(target_os = "macos")]
    return macos::report(path);
    #[cfg(windows)]
    return windows::report(path);
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    JobDeviceReport::default()
}

/// The same for a caller that is no job: a host, which goes by it when it decides which
/// jobs wait for each other (0008 §3; 0032 item 20). It may never return either, and
/// nobody marks that: ask on a thread that can be done without. What could not be read is not told here: the job, which asks the
/// same, tells it.
pub fn device_facts(path: &Path) -> JobDeviceFacts {
    device_report(path, &JobStageContext::detached()).facts
}

fn answer(is_so: bool) -> JobDeviceAnswer {
    if is_so { JobDeviceAnswer::Yes } else { JobDeviceAnswer::No }
}
