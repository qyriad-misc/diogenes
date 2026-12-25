//! Spike W5: package identity. This binary is W0's window with one difference
//! in its manifest (the `<msix>` element naming the identity package) and one
//! probe at start: does the process have a package identity?
//!
//! Decision 0005 D8.2 asks two things of it: with the package registered,
//! identity is reported (and WinUI, still self-contained, still starts); with
//! nothing registered, the `<msix>` element changes nothing.
#[cfg(windows)]
fn main() {
    use spike::hello::{HelloOptions, run};
    use spike::runtime::RuntimeLayout;
    use spike::say;
    use windows::Win32::Foundation::{APPMODEL_ERROR_NO_PACKAGE, ERROR_INSUFFICIENT_BUFFER};
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;

    // The documented probe: ERROR_INSUFFICIENT_BUFFER with a length means
    // "packaged", APPMODEL_ERROR_NO_PACKAGE means "no identity".
    let mut length = 0u32;
    let status = unsafe { GetCurrentPackageFullName(&mut length, None) };
    if status == APPMODEL_ERROR_NO_PACKAGE {
        say!("IDENTITY Absent {{ NotRegistered }} (GetCurrentPackageFullName -> APPMODEL_ERROR_NO_PACKAGE)");
    } else if status == ERROR_INSUFFICIENT_BUFFER {
        let mut name = vec![0u16; length as usize];
        let status = unsafe { GetCurrentPackageFullName(&mut length, Some(windows::core::PWSTR(name.as_mut_ptr()))) };
        let name = String::from_utf16_lossy(&name[..(length as usize).saturating_sub(1)]);
        say!("IDENTITY Packaged {{ full_name: {name:?} }} (status {})", status.0);
    } else {
        say!("IDENTITY Absent {{ ProbeFailed {{ win32: {} }} }}", status.0);
    }
    std::process::exit(run(HelloOptions { layout: RuntimeLayout::BesideExe, title: "Diogenes spike W5 (w5-identity)" }));
}

#[cfg(not(windows))]
fn main() {}
