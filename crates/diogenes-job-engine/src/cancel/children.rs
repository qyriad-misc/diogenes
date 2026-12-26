//! Processes that must not outlive the job that started them (0008 A3).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use diogenes_archive::JobChildToken;

/// The child processes a job's stages have started and not yet waited for.
///
/// They are ended with the token, and not asked first: what a child wrote is in
/// staging and goes with it. A child's own children are the worker's to end,
/// which leads a process group (0016 "Consequences").
#[derive(Debug, Default)]
pub(crate) struct JobChildren {
    state: Mutex<JobChildrenState>,
}

#[derive(Debug, Default)]
struct JobChildrenState {
    cancelled: bool,
    next: u64,
    running: BTreeMap<u64, u32>,
}

impl JobChildren {
    /// Ended at once if the cancel came between the spawning and this.
    pub(crate) fn started(&self, pid: u32) -> JobChildToken {
        let mut state = self.state();
        let token = state.next;
        state.next += 1;
        state.running.insert(token, pid);
        if state.cancelled {
            end_process(pid);
        }
        JobChildToken(token)
    }

    pub(crate) fn reaped(&self, token: JobChildToken) {
        self.state().running.remove(&token.0);
    }

    /// Under the lock, so that no pid is signalled after its child was reported
    /// reaped, when it may be anybody's.
    pub(crate) fn end_all(&self) {
        let mut state = self.state();
        state.cancelled = true;
        state.running.values().copied().for_each(end_process);
    }

    fn state(&self) -> MutexGuard<'_, JobChildrenState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Without a result: it can only fail for a process that has ended, or that is not
/// this user's any more, and whoever waits for it finds out which.
#[cfg(unix)]
fn end_process(pid: u32) {
    use rustix::process::{Pid, Signal, kill_process};

    if let Some(pid) = i32::try_from(pid).ok().and_then(Pid::from_raw) {
        let _ = kill_process(pid, Signal::KILL);
    }
}

#[cfg(windows)]
fn end_process(pid: u32) {
    use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle};

    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};

    // SAFETY: neither takes a pointer. The handle is checked, new, and closed by
    // its owner.
    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if !handle.is_null() {
            let process = OwnedHandle::from_raw_handle(handle);
            // What a process that was ended from outside exits with is anybody's
            // choice; this is what `std::process::Child::kill` chooses.
            TerminateProcess(process.as_raw_handle(), 1);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::{Child, Command};

    use super::*;

    fn sleeper() -> Child {
        Command::new("sleep").arg("60").spawn().unwrap()
    }

    #[test]
    fn a_cancel_ends_those_that_run_and_those_that_come_after() {
        let children = JobChildren::default();
        let mut before = sleeper();
        children.started(before.id());
        children.end_all();
        assert_eq!(before.wait().unwrap().signal(), Some(9));

        let mut after = sleeper();
        children.started(after.id());
        assert_eq!(after.wait().unwrap().signal(), Some(9));
    }

    /// Its pid may be anybody's by then.
    #[test]
    fn a_child_that_was_waited_for_is_let_be() {
        let children = JobChildren::default();
        let mut child = sleeper();
        let token = children.started(child.id());
        children.reaped(token);
        children.end_all();
        assert_eq!(child.try_wait().unwrap(), None);
        child.kill().unwrap();
        child.wait().unwrap();
    }
}
