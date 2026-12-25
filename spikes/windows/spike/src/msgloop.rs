//! The message loop of decision 0005 D2, and small process facts the spikes log.

use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, TranslateMessage};

use crate::runtime::WinuiRuntime;

/// Runs until `WM_QUIT`; returns its exit code.
///
/// `translate_accelerator` is the frame's own accelerator table; it runs after
/// the islands have had their look at the message, as in the ruling.
pub fn run(runtime: Option<&WinuiRuntime>, translate_accelerator: impl FnMut(&MSG) -> bool) -> i32 {
    run_observed(runtime, translate_accelerator, |_, _| {})
}

/// `run`, telling `observe` how long each message took to handle. The spikes
/// use it to time what a keystroke costs (select-all on a million rows).
pub fn run_observed(runtime: Option<&WinuiRuntime>, mut translate_accelerator: impl FnMut(&MSG) -> bool, mut observe: impl FnMut(&MSG, std::time::Duration)) -> i32 {
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        if let Some(runtime) = runtime {
            if runtime.pretranslate(&message) {
                continue;
            }
        }
        if translate_accelerator(&message) {
            continue;
        }
        let started = std::time::Instant::now();
        unsafe {
            _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        observe(&message, started.elapsed());
    }
    message.wParam.0 as i32
}

fn filetime_100ns(time: FILETIME) -> u64 {
    (time.dwHighDateTime as u64) << 32 | time.dwLowDateTime as u64
}

/// Milliseconds since the kernel created this process: the honest zero for
/// "cold start", since it includes the loader and everything before `main`.
pub fn ms_since_process_creation() -> f64 {
    let (mut created, mut exited, mut kernel, mut user) = Default::default();
    if unsafe { GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) }.is_err() {
        return f64::NAN;
    }
    let now = unsafe { GetSystemTimeAsFileTime() };
    (filetime_100ns(now).saturating_sub(filetime_100ns(created))) as f64 / 10_000.0
}

#[derive(Debug, Clone, Copy)]
pub struct MemoryUse {
    pub working_set: usize,
    pub peak_working_set: usize,
    pub private_bytes: usize,
}

pub fn memory_use() -> Option<MemoryUse> {
    let mut counters = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut counters).cast::<PROCESS_MEMORY_COUNTERS>(), counters.cb) }.ok()?;
    Some(MemoryUse { working_set: counters.WorkingSetSize, peak_working_set: counters.PeakWorkingSetSize, private_bytes: counters.PrivateUsage })
}

pub fn mib(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}
