//! Where an archive's bytes come from.

use std::fmt::Debug;
use std::io;
use std::io::{Read, Seek};
use std::path::Path;

use diogenes_job_model::JobTimestamp;

/// The archive a job reads (0007 D3). Made by the engine; v1 has only local
/// files. A backend opens it as often as it likes, from any thread, and never
/// learns a password or a selection from it.
#[expect(clippy::len_without_is_empty, reason = "as 0007 D3 writes it; that a file is empty is for a backend's `open` to say")]
pub trait ArchiveSource: Debug + Send + Sync {
    /// A new reader, at the start, with a position of its own.
    ///
    /// Prefer this to [`local_path`](Self::local_path): these readers mark
    /// their system calls and report their errors with the file's name. An `Err`
    /// holds an [`ArchiveError`](crate::ArchiveError), as the reader's own do.
    fn open_seekable(&self) -> io::Result<Box<dyn ArchiveSourceReader>>;

    /// The file, for a facility that can only be given a name. `None`: there is
    /// no such file, and a candidate that needs one refuses with
    /// `NeedsLocalPath` (0007 D3).
    ///
    /// Whoever uses it does the I/O, so it is also theirs to mark the calls and
    /// to tell a file that cannot be read from an archive that makes no sense. A
    /// facility that does not say which it was gets `BackendRefusal::Failed`: if
    /// it was the file, the next candidate that reads through
    /// [`open_seekable`](Self::open_seekable) finds out (0016 item 1).
    fn local_path(&self) -> Option<&Path>;

    /// Its length in bytes, as it was when the job opened it.
    fn len(&self) -> u64;

    /// When the file was last changed, as it was when the job opened it. `None`:
    /// the file system would not say. For a listing's seal, which without it
    /// would say something its maker does not know (0016 item 9).
    fn modified(&self) -> Option<JobTimestamp>;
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
