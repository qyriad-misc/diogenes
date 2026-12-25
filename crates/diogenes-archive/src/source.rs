//! Where an archive's bytes come from.

use std::fmt::Debug;
use std::io;
use std::io::{Read, Seek};
use std::path::Path;

/// The archive a job reads (0007 D3). Made by the engine; v1 has only local
/// files. A backend opens it as often as it likes, from any thread, and never
/// learns a password or a selection from it.
#[expect(clippy::len_without_is_empty, reason = "as 0007 D3 writes it; that a file is empty is for a backend's `open` to say")]
pub trait ArchiveSource: Debug + Send + Sync {
    /// A new reader, at the start, with a position of its own.
    ///
    /// Prefer this to [`local_path`](Self::local_path): these readers mark
    /// their system calls and report their errors with the file's name, and the
    /// engine sees an I/O error that a backend can only call a refusal (see
    /// [`ArchiveBackend::open`](crate::ArchiveBackend::open)). An `Err` holds an
    /// [`ArchiveError`](crate::ArchiveError), as the reader's own do.
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>>;

    /// The file, for a facility that can only be given a name. `None`: there is
    /// no such file, and a candidate that needs one refuses with
    /// `NeedsLocalPath` (0007 D3).
    fn local_path(&self) -> Option<&Path>;

    /// Its length in bytes, as it was when the job opened it.
    fn len(&self) -> u64;
}

/// An open archive file, to read from anywhere in it.
///
/// 0007 writes `open_seekable()` without its result; no ruling fixes this
/// shape. `reopen` is here because a session outlives the `&dyn ArchiveSource`
/// it was opened from and must still be able to make another of itself
/// ([`ArchiveSession::try_clone`](crate::ArchiveSession::try_clone)).
pub trait ArchiveSourceReader: Debug + Read + Seek + Send {
    /// Another reader of the same file, at the start, whose position is
    /// independent of this one's.
    ///
    /// Of the same *file*, and not of whatever has its name by now. For an
    /// implementer: `File::try_clone` will not do, since the two handles share
    /// a position; reading at explicit offsets from one shared handle will.
    fn reopen(&self) -> io::Result<Box<dyn ArchiveSourceReader>>;
}
