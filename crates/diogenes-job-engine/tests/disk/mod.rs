//! A folder with things in it that must not change, and what makes links and trouble.
#![allow(dead_code, reason = "each test uses its own part of it")]

#[cfg(target_os = "linux")]
pub mod refusing;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use diogenes_archive::{JobCancelled, JobChildToken, JobStageContext, JobStageControl, JobStageCounters, JobSyscallToken};
use diogenes_job_engine::DestinationName;
use diogenes_job_model::{JobPromptAnswer, JobPromptQuestion, JobSyscallSite, JobWireOsString, JobWirePath};
use diogenes_job_proto::JobDiagnostic;

/// Past the test harness, which keeps what a passing test prints to itself.
#[expect(clippy::explicit_write, reason = "`eprintln!` is what the harness keeps")]
pub fn observed(what: &str) {
    writeln!(std::io::stderr(), "observed: {what}").unwrap();
}

/// A new folder in the system's temporary one, gone when this is dropped.
#[derive(Debug)]
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let folder = loop {
            let folder = std::env::temp_dir().join(format!("diogenes-disk-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&folder) {
                Ok(()) => break folder,
                // Left by a run that was killed, whose number this one has again.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("{}: {error}", folder.display()),
            }
        };
        // As the system calls it itself: `/tmp` is a link on macOS.
        Self(folder.canonicalize().unwrap())
    }

    pub fn write(&self, path: &str, contents: &str) -> PathBuf {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contents).unwrap();
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn wire(path: &Path) -> JobWirePath {
    JobWirePath { os: JobWireOsString::from_os_str(path.as_os_str()), access_grant: None }
}

/// `a/b/c`, not looked at any further.
pub fn name(path: &str) -> DestinationName {
    DestinationName { components: path.split('/').map(OsString::from).collect(), changes: Vec::new() }
}

/// A context that keeps what it is told.
#[derive(Debug, Default)]
pub struct Told(Mutex<Vec<JobDiagnostic>>, Mutex<MarkedCalls>, Option<AtomicU32>);

/// The calls that may never return, as they were marked.
#[derive(Debug, Default, Clone)]
pub struct MarkedCalls {
    pub sites: Vec<JobSyscallSite>,
    inside: usize,
    /// At the most, of one in another. Tests have one thread.
    pub in_each_other: usize,
}

impl Told {
    pub fn context() -> (JobStageContext, Arc<Self>) {
        let told = Arc::new(Self::default());
        (JobStageContext::new(Arc::new(JobStageCounters::default()), told.clone()), told)
    }

    /// The job is cancelled when it has asked so many times whether it is.
    pub fn cancelling_after(times: u32) -> Self {
        Self(Mutex::default(), Mutex::default(), Some(AtomicU32::new(times)))
    }

    /// Those since the last time that this was asked.
    pub fn marked(&self) -> MarkedCalls {
        std::mem::take(&mut *self.1.lock().unwrap())
    }

    /// All that was said.
    pub fn noted(&self) -> Vec<JobDiagnostic> {
        self.0.lock().unwrap().clone()
    }

    /// Why which guarantee does not hold, each time it was said.
    pub fn degraded(&self) -> Vec<String> {
        let because = |diagnostic: &JobDiagnostic| match diagnostic {
            JobDiagnostic::GuaranteeDegraded { because } => because.clone(),
            other => panic!("{other:?}"),
        };
        self.0.lock().unwrap().iter().map(because).collect()
    }
}

impl JobStageControl for Told {
    fn checkpoint(&self) -> Result<(), JobCancelled> {
        let is_over = |times: &AtomicU32| times.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1)).is_err();
        if self.2.as_ref().is_some_and(is_over) { Err(JobCancelled) } else { Ok(()) }
    }
    fn entering(&self, site: JobSyscallSite) -> JobSyscallToken {
        let mut marked = self.1.lock().unwrap();
        marked.sites.push(site);
        marked.inside += 1;
        marked.in_each_other = marked.in_each_other.max(marked.inside);
        JobSyscallToken(0)
    }
    fn left(&self, _token: JobSyscallToken) {
        self.1.lock().unwrap().inside -= 1;
    }
    fn ask(&self, _question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        Ok(JobPromptAnswer::Dismissed)
    }
    fn note(&self, diagnostic: JobDiagnostic) {
        self.0.lock().unwrap().push(diagnostic);
    }
    fn child_started(&self, _pid: u32) -> JobChildToken {
        JobChildToken(0)
    }
    fn child_reaped(&self, _token: JobChildToken) {}
}

/// Everything below a folder: what it is, what is in it, its mode, its time, how many
/// names it has, and on Windows its stream called `stream`.
pub fn snapshot(root: &Path, leaving_out: Option<&Path>) -> BTreeMap<PathBuf, String> {
    fn walk(folder: &Path, leaving_out: Option<&Path>, found: &mut BTreeMap<PathBuf, String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if Some(&*path) == leaving_out {
                continue;
            }
            let metadata = path.symlink_metadata().unwrap();
            let what = if metadata.is_symlink() { format!("-> {:?}", fs::read_link(&path)) } else if metadata.is_dir() { "folder".to_owned() } else { format!("{:?}", fs::read(&path)) };
            found.insert(path.clone(), format!("{what} {}", more_of(&path, &metadata)));
            if metadata.is_dir() {
                walk(&path, leaving_out, found);
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(root, leaving_out, &mut found);
    found
}

#[cfg(unix)]
fn more_of(_path: &Path, metadata: &fs::Metadata) -> String {
    use std::os::unix::fs::MetadataExt as _;
    // A folder's names are its subfolders, and its time that of the last change of a name in
    // it, both of which would show what the names do.
    format!("mode {:o} names {} inode {} changed {:?}", metadata.mode(), metadata.nlink(), metadata.ino(), metadata.modified().unwrap())
}

#[cfg(windows)]
fn more_of(path: &Path, metadata: &fs::Metadata) -> String {
    let mut stream = path.as_os_str().to_owned();
    stream.push(":stream");
    // Writing beside it changes a folder's time a little later than one would think.
    let changed = metadata.is_file().then(|| metadata.modified().unwrap());
    format!("read-only {} stream {:?} changed {changed:?}", metadata.permissions().readonly(), fs::read(stream).ok())
}

#[cfg(unix)]
pub fn link_to(target: &Path, at: &Path, _is_a_folder: bool) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, at)
}

#[cfg(windows)]
pub fn link_to(target: &Path, at: &Path, is_a_folder: bool) -> std::io::Result<()> {
    // One with a `/` leads nowhere.
    let target = target.to_string_lossy().replace('/', "\\");
    if is_a_folder { std::os::windows::fs::symlink_dir(target, at) } else { std::os::windows::fs::symlink_file(target, at) }
}

/// Whether the system goes where a link leads that begins with `..`. Wine 11 does for some
/// names and finds nothing for others; any other that does not is no place to test this.
pub fn links_climb() -> bool {
    if std::env::var_os("WINEUSERNAME").is_some() {
        return false;
    }
    let scratch = Scratch::new();
    scratch.write("folder/file", "");
    scratch.write("beside/file", "");
    link_to(&Path::new("..").join("folder"), &scratch.0.join("beside").join("link"), true).unwrap();
    assert!(scratch.0.join("beside").join("link").join("file").exists());
    true
}

/// Takes no privilege. `target` is absolute.
#[cfg(windows)]
pub fn junction_to(target: &Path, at: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt as _;
    use std::os::windows::fs::OpenOptionsExt as _;
    use std::os::windows::io::AsRawHandle as _;

    use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT};
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::FSCTL_SET_REPARSE_POINT;
    use windows_sys::Win32::System::SystemServices::IO_REPARSE_TAG_MOUNT_POINT;

    fs::create_dir(at)?;
    let target: Vec<u16> = target.as_os_str().encode_wide().collect();
    // What `canonicalize` gives begins with `\\?\`, and this wants `\??\`.
    let plain = target.strip_prefix(&r"\\?\".encode_utf16().collect::<Vec<u16>>()[..]).unwrap_or(&target);
    let name: Vec<u8> = r"\??\".encode_utf16().chain(plain.iter().copied()).flat_map(u16::to_le_bytes).collect();
    let mut data = IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes().to_vec();
    for number in [8 + name.len() + 4, 0, 0, name.len(), name.len() + 2, 0] {
        data.extend((number as u16).to_le_bytes());
    }
    data.extend(name);
    data.extend([0; 4]);
    let folder = fs::OpenOptions::new().write(true).custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).open(at)?;
    let mut returned = 0;
    // SAFETY: `data` is a whole reparse buffer of that length, nothing is returned, and the
    // handle is open.
    let done = unsafe {
        DeviceIoControl(folder.as_raw_handle(), FSCTL_SET_REPARSE_POINT, data.as_ptr().cast(), data.len() as u32, std::ptr::null_mut(), 0, &mut returned, std::ptr::null_mut())
    };
    if done == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
}
