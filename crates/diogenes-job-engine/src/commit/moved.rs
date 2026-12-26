//! A move that no rename can do: to another volume.

use std::io::{self, Read as _, Write as _};

use diogenes_archive::JobStageContext;
use diogenes_job_model::JobSyscall;

use super::held::NamedKind;
use crate::destination_root::{failed, marked};
use crate::{DestinationAccess, DestinationError, DestinationSlot};

const CHUNK: usize = 1024 * 1024;

/// For a folder of the destination on which another disk is mounted. Under the final
/// name, for there is no staging on that disk that anybody would find again after a crash
/// (0008 §5 G2); so G1 does not hold there, which the caller has said.
///
/// A folder is not moved this way. The one that a job commits as a whole lies in the
/// destination itself, beside its staging.
pub(crate) fn move_across(staged: &DestinationSlot, to: &DestinationSlot, cx: &JobStageContext) -> Result<(), DestinationError> {
    let (from, name) = staged.held();
    let path = staged.path();
    match staged.kind(cx)? {
        Some(NamedKind::Link) => {
            let target = marked(cx, JobSyscall::ReadMetadata, &path, || from.link_target(name))?;
            to.create_link(&target, cx)?;
        }
        Some(NamedKind::File) => {
            let mut source = marked(cx, JobSyscall::Open, &path, || from.open_file(name))?;
            // Until it has the access of the staged one, below.
            let mut copy = to.create_file_for(DestinationAccess::OWNER_ALONE, cx)?;
            let copied = (|| {
                let mut chunk = vec![0; CHUNK];
                loop {
                    cx.checkpoint().map_err(|cancelled| DestinationError::Failed(cancelled.into()))?;
                    match marked(cx, JobSyscall::Read, &path, || source.read(&mut chunk))? {
                        0 => break,
                        count => marked(cx, JobSyscall::Write, &to.path(), || copy.write_all(&chunk[..count]))?,
                    }
                }
                // What an applier gave it, and what a full network disk has to say.
                marked(cx, JobSyscall::Write, &to.path(), || {
                    let metadata = source.metadata()?;
                    copy.set_permissions(metadata.permissions())?;
                    copy.set_modified(metadata.modified()?)?;
                    copy.sync_data()
                })
            })();
            drop(copy);
            if let Err(error) = copied {
                let _ = to.remove(cx);
                return Err(error);
            }
        }
        Some(NamedKind::Folder | NamedKind::Other) => return Err(failed(JobSyscall::Rename, &to.path(), &io::ErrorKind::CrossesDevices.into())),
        None => return Err(failed(JobSyscall::Rename, &path, &io::ErrorKind::NotFound.into())),
    }
    staged.remove(cx)
}
