//! Ending what this process has started together with it (0016 "Consequences").
//!
//! - **Unix.** The host makes this process the leader of a group, and ends the group after
//!   this process, or with it. If the host is gone, [`Children::end_with_this_process`] does it.
//! - **Windows.** This process puts itself into a job object that ends its members when it
//!   closes, and it closes with this process, by whatever death.
//!
//! What a job started is ended when the job is cancelled, one by one, by the engine; this is
//! for whatever is left.

use std::io;

/// Whatever this process starts from now on.
#[derive(Debug)]
pub(crate) struct Children {}

impl Children {
    /// For when they cannot be held together.
    pub(crate) fn on_their_own() -> Self {
        Self {}
    }

    #[cfg(unix)]
    pub(crate) fn end_together() -> io::Result<Self> {
        use rustix::process::{getpgrp, getpid, setpgid};
        // Started by something else than the host, it would be in that one's group.
        if getpgrp() != getpid() {
            setpgid(None, None)?;
        }
        Ok(Self {})
    }

    #[cfg(windows)]
    pub(crate) fn end_together() -> io::Result<Self> {
        use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, IntoRawHandle as _, OwnedHandle};
        use std::ptr::null;

        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectExtendedLimitInformation, SetInformationJobObject,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        // SAFETY: no attributes, so the handle is not inherited, and no name.
        let job = unsafe { CreateJobObjectW(null(), null()) };
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: just made, and nobody else's.
        let job = unsafe { OwnedHandle::from_raw_handle(job) };

        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `limits` is of the type that this class of information asks for.
        let is_set = unsafe {
            SetInformationJobObject(job.as_raw_handle(), JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32)
        };
        // SAFETY: both handles are open; the second is a constant that stands for this process.
        if is_set == 0 || unsafe { AssignProcessToJobObject(job.as_raw_handle(), GetCurrentProcess()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // Never closed but by the system, when this process has ended. Closed here, on the way
        // out of `main` or by a panic, it would end this process at once and with exit code 0,
        // which tells the host that all went well.
        let _ = job.into_raw_handle();
        Ok(Self {})
    }

    /// Ends this process, and with it all that it started and that is still there. For when no
    /// host is left to do it.
    pub(crate) fn end_with_this_process(self) -> ! {
        // Not a group that somebody else leads.
        #[cfg(unix)]
        if rustix::process::getpgrp() == rustix::process::getpid() {
            let _ = rustix::process::kill_current_process_group(rustix::process::Signal::KILL);
        }
        std::process::exit(0)
    }
}
