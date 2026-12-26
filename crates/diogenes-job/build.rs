//! Works out which build this is, to compare with the host's (0008 §2).

#[path = "../diogenes-job-host/src/shared/build_id.rs"]
mod build_id;

fn main() {
    build_id::tell_cargo_the_build_id();
}
