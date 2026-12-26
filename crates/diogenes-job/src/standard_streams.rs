//! Keeping the host's two pipes to ourselves.
//!
//! Standard input and output are the way to the host. But whatever is linked into this
//! process may print, and whatever it starts inherits them: a program that reads its input
//! would take the host's commands, and one that outlives this process would keep
//! the host waiting for events. So they are moved to where only this program knows them,
//! before anything else runs. Input is empty from then on, and what is printed goes to
//! standard error, which the host keeps for the case of a crash.

use std::fs::File;
use std::io;

/// The pipes, which no child inherits.
#[derive(Debug)]
pub(crate) struct HostPipes {
    pub(crate) commands: File,
    pub(crate) events: File,
}

#[cfg(unix)]
pub(crate) fn take_from_the_host() -> io::Result<HostPipes> {
    use std::os::fd::AsFd as _;

    let commands = io::stdin().as_fd().try_clone_to_owned()?;
    let events = io::stdout().as_fd().try_clone_to_owned()?;
    rustix::stdio::dup2_stdin(File::open("/dev/null")?)?;
    rustix::stdio::dup2_stdout(io::stderr())?;
    Ok(HostPipes { commands: commands.into(), events: events.into() })
}

#[cfg(windows)]
pub(crate) fn take_from_the_host() -> io::Result<HostPipes> {
    use std::os::windows::io::{AsHandle as _, AsRawHandle as _, FromRawHandle as _, IntoRawHandle as _, OwnedHandle};

    use windows_sys::Win32::System::Console::{STD_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle};

    let (stdin, stdout) = (io::stdin(), io::stdout());
    let commands = stdin.as_handle().try_clone_to_owned()?;
    let events = stdout.as_handle().try_clone_to_owned()?;
    let nothing: OwnedHandle = File::open("NUL")?.into();
    let errors = io::stderr().as_handle().try_clone_to_owned()?;

    let replace = |which: STD_HANDLE, old: std::os::windows::io::RawHandle, new: OwnedHandle| {
        // SAFETY: `new` is an open handle, and is given away: it is never closed.
        if unsafe { SetStdHandle(which, new.into_raw_handle()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the handle this process was started with, which std looks up anew each
        // time and nobody else has. The host made it inheritable, so it must be closed.
        drop(unsafe { OwnedHandle::from_raw_handle(old) });
        Ok(())
    };
    let (old_input, old_output) = (stdin.as_raw_handle(), stdout.as_raw_handle());
    replace(STD_INPUT_HANDLE, old_input, nothing)?;
    replace(STD_OUTPUT_HANDLE, old_output, errors)?;
    Ok(HostPipes { commands: commands.into(), events: events.into() })
}
