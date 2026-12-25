//! Spike W2: the virtual list-view on real comctl32. See `spike::listbench`.
#[cfg(windows)]
fn main() {
    std::process::exit(spike::listbench::run());
}

#[cfg(not(windows))]
fn main() {}
