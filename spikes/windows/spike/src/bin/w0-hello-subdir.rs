//! Spike W0 with the runtime Subdirectory. See `spike::hello`.
#[cfg(windows)]
fn main() {
    use spike::hello::{HelloOptions, run};
    use spike::runtime::RuntimeLayout;
    std::process::exit(run(HelloOptions { layout: RuntimeLayout::Subdirectory, title: "Diogenes spike W0 (w0-hello-subdir)" }));
}

#[cfg(not(windows))]
fn main() {}
