//! When a spike dies inside the toolkit, the exit code alone (0xC0000005) says
//! nothing. This logs the first fatal exception: its code, the module and
//! offset it happened at, and a backtrace of the faulting thread.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::Diagnostics::Debug::{AddVectoredExceptionHandler, EXCEPTION_POINTERS};
use windows::Win32::System::LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW, GetModuleHandleExW};
use windows::core::PCWSTR;

use crate::say;

static REPORTED: AtomicBool = AtomicBool::new(false);

/// Access violation, illegal instruction, stack overflow, fail-fast, and the
/// stowed-exception code WinRT uses when it gives up.
const FATAL_CODES: [u32; 6] = [0xC000_0005, 0xC000_001D, 0xC000_00FD, 0xC000_0409, 0xC000_027B, 0xC000_0374];

pub fn install() {
    unsafe { AddVectoredExceptionHandler(1, Some(on_exception)) };
}

/// "module.dll+0x1234" for an address in a loaded module.
pub fn module_and_offset(address: usize) -> String {
    let mut module = HMODULE::default();
    let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    if unsafe { GetModuleHandleExW(flags, PCWSTR(address as *const u16), &mut module) }.is_err() {
        return format!("{address:#x} (in no module)");
    }
    let mut path = [0u16; 512];
    let length = unsafe { GetModuleFileNameW(Some(module), &mut path) } as usize;
    let path = String::from_utf16_lossy(&path[..length]);
    let name = path.rsplit(['\\', '/']).next().unwrap_or(&path);
    format!("{name}+{:#x}", address - module.0 as usize)
}

unsafe extern "system" fn on_exception(info: *mut EXCEPTION_POINTERS) -> i32 {
    const EXCEPTION_CONTINUE_SEARCH: i32 = 0;
    let record = unsafe { &*(*info).ExceptionRecord };
    let code = record.ExceptionCode.0 as u32;
    if FATAL_CODES.contains(&code) && !REPORTED.swap(true, Ordering::SeqCst) {
        say!("CRASH exception {code:#010x} at {}", module_and_offset(record.ExceptionAddress as usize));
        if code == 0xC000_0005 && record.NumberParameters >= 2 {
            let kind = match record.ExceptionInformation[0] {
                0 => "read",
                1 => "write",
                8 => "execute",
                _ => "access",
            };
            say!("CRASH {kind} of address {:#x}", record.ExceptionInformation[1]);
        }
        for line in std::backtrace::Backtrace::force_capture().to_string().lines() {
            say!("CRASH   {line}");
        }
    }
    EXCEPTION_CONTINUE_SEARCH
}
