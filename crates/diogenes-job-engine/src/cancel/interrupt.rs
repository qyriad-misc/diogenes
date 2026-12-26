//! Rung 2: getting a thread out of a system call, where the system has a way.

/// What it takes to interrupt whatever system call one thread is in.
///
/// Windows alone can: `CancelSynchronousIo` ends one thread's synchronous I/O,
/// which then fails with `ERROR_OPERATION_ABORTED`, or finishes as if nothing had
/// been
/// (<https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelsynchronousio>).
/// "Most types of operations": a driver may not support it, and then rung 3 is what
/// is left. Unix has nothing that is as safe with the standard library's calls (0008
/// Deferred 5), so there this does nothing, and says so.
#[derive(Debug)]
pub(crate) struct SyscallInterrupter {
    #[cfg(windows)]
    thread: Option<std::os::windows::io::OwnedHandle>,
}

impl SyscallInterrupter {
    /// For the calling thread. If the system will not give a handle to it, its
    /// calls are not interrupted.
    #[cfg(windows)]
    pub(crate) fn of_this_thread() -> Self {
        use std::os::windows::io::{FromRawHandle as _, OwnedHandle};

        use windows_sys::Win32::System::Threading::{GetCurrentThreadId, OpenThread, THREAD_TERMINATE};

        // SAFETY: neither takes a pointer. The handle, if there is one, is new and
        // nobody else's to close.
        let thread = unsafe {
            let handle = OpenThread(THREAD_TERMINATE, 0, GetCurrentThreadId());
            (!handle.is_null()).then(|| OwnedHandle::from_raw_handle(handle))
        };
        Self { thread }
    }

    #[cfg(not(windows))]
    pub(crate) fn of_this_thread() -> Self {
        Self {}
    }

    /// Whether the system says that it asked a call to end. `false` if the thread
    /// was in none, or there is no such thing here.
    #[cfg(windows)]
    pub(crate) fn interrupt(&self) -> bool {
        use std::os::windows::io::AsRawHandle as _;

        // SAFETY: the handle is open for as long as `self` is, and was opened with
        // the right this needs.
        self.thread.as_ref().is_some_and(|thread| unsafe { windows_sys::Win32::System::IO::CancelSynchronousIo(thread.as_raw_handle()) } != 0)
    }

    #[cfg(not(windows))]
    pub(crate) fn interrupt(&self) -> bool {
        false
    }
}
