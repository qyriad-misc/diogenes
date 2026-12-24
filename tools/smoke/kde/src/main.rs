//! ENVIRONMENT SMOKE TEST, not product code.
//!
//! A Rust `main` that hands control to C++ compiled by build.rs. All of the
//! KDE application lives in `cpp/smoke.cpp`; this file only proves the link.

use std::ffi::{CString, c_char, c_int};

unsafe extern "C" {
    /// Defined in `cpp/smoke.cpp`. `argv` must outlive the call.
    fn diogenes_smoke_kde_run(argc: c_int, argv: *mut *mut c_char) -> c_int;
}

fn main() {
    let arguments: Vec<CString> = std::env::args_os()
        .map(|argument| {
            CString::new(argument.into_encoded_bytes())
                .expect("a process argument cannot contain an interior NUL")
        })
        .collect();

    // argv is conventionally NULL-terminated, and Qt is entitled to rely on it.
    let mut argv: Vec<*mut c_char> = arguments
        .iter()
        .map(|argument| argument.as_ptr().cast_mut())
        .chain(std::iter::once(std::ptr::null_mut()))
        .collect();
    let argc = c_int::try_from(arguments.len()).expect("argument count fits in a C int");

    println!("smoke: Rust main, calling into C++");

    // SAFETY: `argv` holds `argc` pointers to NUL-terminated strings followed
    // by a null pointer, and both `arguments` and `argv` live until after the
    // call returns.
    let status = unsafe { diogenes_smoke_kde_run(argc, argv.as_mut_ptr()) };
    std::process::exit(status);
}
