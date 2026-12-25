//! Spike W4: a prompt as an owned frame whose client area is one island.
//! See `spike::prompt`.
#[cfg(windows)]
fn main() {
    std::process::exit(spike::prompt::run());
}

#[cfg(not(windows))]
fn main() {}
