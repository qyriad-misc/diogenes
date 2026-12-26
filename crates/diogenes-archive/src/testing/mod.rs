//! A complete miniature of everything this crate declares, over a toy format:
//! for testing the engine, and whatever else drives backends, without a real
//! format or a platform facility.
//!
//! It is a miniature and not a stub: the backend parses bytes it reads through
//! the [`ArchiveSource`](crate::ArchiveSource), finds truncation and damage,
//! keeps entries of one name apart, wants passwords, and writes archives it can
//! read back. A job that works with it works for the reasons it should. Nothing
//! that ships uses it.
//!
//! ```
//! use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend, ToyArchiveSource};
//! use diogenes_archive::{ArchiveBackend as _, JobStageContext};
//! use std::ops::ControlFlow;
//!
//! let archive = ToyArchive::independent().file("notes.txt", "old").file("notes.txt", "new");
//! let source = ToyArchiveSource::new(archive.to_bytes());
//! let cx = JobStageContext::detached();
//!
//! let mut session = ToyArchiveBackend::new("toy").open(&source, &Default::default(), &cx).unwrap();
//! let mut names = Vec::new();
//! let listing = session.list(&mut |record| { names.push(record.metadata.path.decoded); ControlFlow::Continue(()) }, &cx).unwrap();
//! assert_eq!(names, ["notes.txt", "notes.txt"]);
//! assert_eq!(listing.seal.entries, 2);
//! ```
//!
//! # The format
//!
//! `TOYI` or `TOYS`; then entries, one after another; then `.`. The first four
//! bytes say whether entries are independent or may only be read in sequence,
//! which stands for what sets a zip apart from a `.tar.zst`. An entry is:
//!
//! | Bytes | |
//! |---|---|
//! | 1 | `f` a file, `d` a folder, `l` a link whose target is the data |
//! | 1 | `-`, or `*` if locked |
//! | 8 | FNV-1a 64 of the password; 0 if not locked |
//! | 8 | FNV-1a 64 of the data, before locking |
//! | 4 | length of the name |
//! | 8 | length of the data |
//! | | the name: UTF-8, or it is reported as lossy |
//! | | the data; locked, each byte xor the password's, over and over |
//!
//! `TOYL` is an archive locked as a whole, as a 7z with encrypted headers is: then
//! come 8 bytes, the password's hash, and an archive as above, each byte xor the
//! password's.
//!
//! Integers are little-endian. This protects nothing and is not meant to.

mod backend;
mod delegate;
mod format;
mod session;
mod writer;

pub use backend::{ToyArchiveBackend, ToyArchiveSource, assert_a_dispute_is_answered_by_whoever_found_it};
pub use delegate::{ToyArchiveDelegate, ToyCompanionSource, ToyDestinationApplier};
pub use format::{ToyArchive, toy_format};
