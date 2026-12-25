//! Spike W1: focus, accelerators, access keys, theme and DPI across the
//! boundary between the Win32 frame and its islands. See `spike::seam`.
#[cfg(windows)]
fn main() {
    std::process::exit(spike::seam::run());
}

#[cfg(not(windows))]
fn main() {}
