//! Spike W0 with the runtime BesideExe. See `spike::hello`.
#[cfg(windows)]
fn main() {
    use spike::hello::{HelloOptions, run};
    use spike::runtime::RuntimeLayout;
    std::process::exit(run(HelloOptions { layout: RuntimeLayout::BesideExe, title: "Diogenes spike W0 (w0-hello)" }));
}

#[cfg(not(windows))]
fn main() {}
