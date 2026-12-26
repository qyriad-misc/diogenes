//! Which device a job writes to, as far as the host needs to know: whether it is the
//! same one as another job's, and whether that matters to it (0008 §3 "Host scheduling").
//!
//! Finding out is a system call on a path that may be on a dead network mount, where it
//! never returns. So it is made on a thread that nobody waits for longer than
//! [`ANSWERS_WITHIN`], and at most [`MOST_ASKED_AT_ONCE`] such threads exist: here, in the
//! app, a stuck one stays.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use diogenes_job_engine::{JobDeviceAnswer, device_facts};
use diogenes_job_model::JobWirePath;
use diogenes_job_proto::{JobKind, JobSpec};

/// Long for a device that is there, spun down or not far away.
pub(crate) const ANSWERS_WITHIN: Duration = Duration::from_secs(2);

const MOST_ASKED_AT_ONCE: u32 = 4;

/// Equal for two folders on one device.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum DestinationDevice {
    /// `st_dev`.
    #[cfg_attr(not(unix), expect(dead_code, reason = "the other family's"))]
    Number(u64),
    /// Where Windows has it mounted: `C:\`, `\\server\share\`.
    #[cfg_attr(not(windows), expect(dead_code, reason = "the other family's"))]
    MountedAt(PathBuf),
    /// It did not say. Another job into the same folder waits for this one.
    Silent(PathBuf),
}

/// What a device has said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KnownDevice {
    pub(crate) device: DestinationDevice,
    /// Two jobs that write to it take longer than one after the other.
    pub(crate) seeks: JobDeviceAnswer,
}

impl KnownDevice {
    pub(crate) fn silent(folder: PathBuf) -> Self {
        Self { device: DestinationDevice::Silent(folder), seeks: JobDeviceAnswer::Unknown }
    }
}

/// Where the job will write, if it does.
pub(crate) fn destination_of(spec: &JobSpec) -> Option<PathBuf> {
    let (path, is_folder) = match &spec.kind {
        JobKind::Extract { destination, .. } => (destination, true),
        JobKind::Add { archive, .. } | JobKind::Delete { archive, .. } => (archive, false),
        JobKind::List { .. } | JobKind::Test { .. } | JobKind::ProbeBackends => return None,
    };
    let path = local(path)?;
    Some(if is_folder { path } else { path.parent().map(Path::to_owned).unwrap_or_default() })
}

/// Every path a job in this process would go to first.
pub(crate) fn paths_of(spec: &JobSpec) -> Vec<PathBuf> {
    let archive = match &spec.kind {
        JobKind::List { archive, .. }
        | JobKind::Extract { archive, .. }
        | JobKind::Add { archive, .. }
        | JobKind::Delete { archive, .. }
        | JobKind::Test { archive, .. } => local(archive),
        JobKind::ProbeBackends => None,
    };
    archive.into_iter().chain(destination_of(spec)).collect()
}

fn local(path: &JobWirePath) -> Option<PathBuf> {
    path.os.to_os_string().map(PathBuf::from)
}

/// Asks devices, a few at a time.
#[derive(Debug, Clone, Default)]
pub(crate) struct DeviceQuestions {
    /// How many have not come back.
    asked: Arc<AtomicU32>,
}

impl DeviceQuestions {
    #[cfg(test)]
    pub(crate) fn nobody_is_left_to_ask(&self) {
        self.asked.store(MOST_ASKED_AT_ONCE, Ordering::Relaxed);
    }

    /// Has `answered` called, on another thread, when the device of `folder` has said
    /// which it is, or that it cannot. `false` if too many others are being waited for:
    /// ask again later, or do without.
    pub(crate) fn ask(&self, folder: PathBuf, answered: impl FnOnce(io::Result<KnownDevice>) + Send + 'static) -> bool {
        if self.asked.fetch_add(1, Ordering::Relaxed) >= MOST_ASKED_AT_ONCE {
            self.asked.fetch_sub(1, Ordering::Relaxed);
            return false;
        }
        let asked = self.asked.clone();
        let asking = std::thread::Builder::new().name("job-device".to_owned()).spawn(move || {
            let answer = device_of(&folder);
            asked.fetch_sub(1, Ordering::Relaxed);
            answered(answer);
        });
        if asking.is_err() {
            self.asked.fetch_sub(1, Ordering::Relaxed);
        }
        asking.is_ok()
    }
}

/// The device of `folder`, or of what there is of the way to it: it may be the job that
/// makes it.
fn device_of(folder: &Path) -> io::Result<KnownDevice> {
    let folder = std::path::absolute(folder)?;
    let mut last_error = None;
    for ancestor in folder.ancestors() {
        match which(ancestor) {
            Ok(device) => return Ok(KnownDevice { device, seeks: device_facts(ancestor).seek_penalty }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => last_error = Some(error),
            Err(error) => return Err(error),
        }
    }
    Err(last_error.unwrap_or_else(|| io::ErrorKind::NotFound.into()))
}

#[cfg(unix)]
fn which(path: &Path) -> io::Result<DestinationDevice> {
    use std::os::unix::fs::MetadataExt as _;
    Ok(DestinationDevice::Number(path.metadata()?.dev()))
}

/// A folder's volume is found by where it is mounted, since a volume can be mounted in a
/// folder of another and has no drive letter then.
#[cfg(windows)]
fn which(path: &Path) -> io::Result<DestinationDevice> {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};

    use windows_sys::Win32::Storage::FileSystem::GetVolumePathNameW;

    // The function takes the nearest folder that exists for an answer, and this has to be
    // the caller's to say.
    path.metadata()?;
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // "A safe size": no mount point's path is longer than the path that is asked about, but
    // for a separator.
    let mut mounted_at = vec![0u16; name.len().max(260) + 1];
    let length = u32::try_from(mounted_at.len()).map_err(io::Error::other)?;
    // SAFETY: `name` ends in a zero, and `mounted_at` has room for `length` units.
    if unsafe { GetVolumePathNameW(name.as_ptr(), mounted_at.as_mut_ptr(), length) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let end = mounted_at.iter().position(|unit| *unit == 0).unwrap_or(mounted_at.len());
    Ok(DestinationDevice::MountedAt(OsString::from_wide(&mounted_at[..end]).into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_is_not_there_yet_is_on_the_device_of_the_one_it_will_be_in() {
        let here = std::env::temp_dir();
        assert_eq!(device_of(&here.join("not").join("there yet")).unwrap(), device_of(&here).unwrap());
    }

    /// `/proc` is a device of its own on every Linux.
    #[cfg(target_os = "linux")]
    #[test]
    fn two_devices_are_two() {
        assert_ne!(device_of(Path::new("/proc")).unwrap().device, device_of(&std::env::temp_dir()).unwrap().device);
    }

    /// The device that never answers, of which there may be many paths.
    #[test]
    fn no_more_than_a_few_wait_for_an_answer() {
        let questions = DeviceQuestions::default();
        questions.nobody_is_left_to_ask();
        assert!(!questions.ask(std::env::temp_dir(), |_| panic!("nobody was to be asked")));

        questions.asked.store(MOST_ASKED_AT_ONCE - 1, Ordering::Relaxed);
        let (answered, answer) = std::sync::mpsc::channel();
        assert!(questions.ask(std::env::temp_dir(), move |device| answered.send(device).unwrap()));
        assert_eq!(answer.recv().unwrap().unwrap(), device_of(&std::env::temp_dir()).unwrap());
        assert_eq!(questions.asked.load(Ordering::Relaxed), MOST_ASKED_AT_ONCE - 1);
    }
}
