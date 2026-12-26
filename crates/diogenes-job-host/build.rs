//! Works out which build this is, to compare with the worker's (0008 §2).

#[path = "src/shared/build_id.rs"]
mod build_id;

fn main() {
    build_id::tell_cargo_the_build_id();
}
