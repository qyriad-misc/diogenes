//! Spike W3: dragging virtual files out of the list (and, with `--target`,
//! the test window that receives them). See `spike::drag`.
#[cfg(windows)]
fn main() {
    std::process::exit(spike::drag::run());
}

#[cfg(not(windows))]
fn main() {}
