//! Writes the archives in `tests/corpus`, or checks that the ones there are the
//! ones this program writes. See `tests/corpus/README.md`.
//!
//! ```text
//! cargo run -p diogenes-backend-rust-zip --example generate-corpus -- --write
//! cargo run -p diogenes-backend-rust-zip --example generate-corpus -- --check
//! cargo run -p diogenes-backend-rust-zip --example generate-corpus          # says what each is for
//! ```

mod fixtures;

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus");
    let argument = std::env::args().nth(1);
    let mut differ = 0;
    for fixture in fixtures::all() {
        let path = corpus.join(fixture.path);
        match argument.as_deref() {
            None => println!("{}\n    {}\n", fixture.path, fixture.interesting.replace('\n', "\n    ")),
            Some("--write") => {
                if let Err(error) = std::fs::write(&path, &fixture.bytes) {
                    eprintln!("could not write {}: {error}", path.display());
                    return ExitCode::FAILURE;
                }
            }
            Some("--check") => match std::fs::read(&path) {
                Ok(found) if found == fixture.bytes => {}
                Ok(_) => {
                    eprintln!("{} is not what the generator writes", path.display());
                    differ += 1;
                }
                Err(error) => {
                    eprintln!("could not read {}: {error}", path.display());
                    differ += 1;
                }
            },
            Some(other) => {
                eprintln!("“{other}”? Say --write, --check, or nothing to see what each fixture is for.");
                return ExitCode::from(2);
            }
        }
    }
    if differ > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
