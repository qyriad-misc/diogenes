//! Removing a staged tree, whatever is in it.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io;
use std::path::Path;

use diogenes_archive::JobStageContext;
use diogenes_job_model::{JobSyscall, JobSyscallSite};
use diogenes_job_proto::JobDiagnostic;

use super::held::{FolderStep, HeldFolder, NamedKind};
use crate::destination_root::wire;

/// Names read at a time: what waits here does not grow with the tree.
const AT_ONCE: usize = 4096;

/// Who hears of each thing that is removed.
///
/// Whether a device has stopped answering is told by how long nothing was heard, and a tree
/// can take minutes. So each call is marked by itself, and never a whole tree as one (0036
/// §5).
#[derive(Debug, Clone, Copy)]
pub(super) struct Removing<'j> {
    /// `None`: nobody.
    job: Option<&'j JobStageContext>,
}

impl<'j> Removing<'j> {
    /// Outside a job, or as a part of something that is marked already and is small.
    pub(super) const UNHEARD: Self = Self { job: None };

    pub(super) fn of(job: &'j JobStageContext) -> Self {
        Self { job: Some(job) }
    }

    /// One call that may never return.
    pub(super) fn call<T>(&self, call: JobSyscall, path: &Path, act: impl FnOnce() -> T) -> T {
        let _inside = self.job.map(|cx| cx.entering(JobSyscallSite { call, path: wire(path) }));
        act()
    }

    /// One that takes something away, which is counted if it does.
    pub(super) fn remove(&self, path: &Path, act: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        let removed = self.call(JobSyscall::Remove, path, act);
        if let (Ok(()), Some(cx)) = (&removed, self.job) {
            cx.add_removed();
        }
        removed
    }

    /// Whether the job was told to stop. One that is cleaning up because of that is not told
    /// again.
    pub(super) fn is_to_stop(&self) -> bool {
        self.job.is_some_and(|cx| cx.checkpoint().is_err())
    }
}

/// Removes what a job staged at `path`, a directory or a single file, and goes through no
/// link. `Ok(false)`: there was nothing.
///
/// For whoever cleans up after a job that cannot any more: its host, and the next launch
/// of the app (0008 §5 G2). It is the engine's own way of doing it, because a removal that
/// calls itself for each folder, as the standard library's does, holds each of them open,
/// and the archive says how many there are.
pub fn remove_staged(path: &Path) -> io::Result<bool> {
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else { return Err(io::ErrorKind::InvalidInput.into()) };
    // Of a path with one part, which is in the current folder.
    let folder_path = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    let is_absence = |error: &io::Error| matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory);
    let folder = match HeldFolder::open(folder_path) {
        // Also if it is a file by now.
        Err(error) if is_absence(&error) => return Ok(false),
        folder => folder?,
    };
    if folder.look_at(name)?.is_none() {
        return Ok(false);
    }
    remove_tree(&folder, folder_path, name, Removing::UNHEARD)?;
    Ok(true)
}

/// The staging at `path` is still there, though it was to be gone, because of `error`. Whoever is
/// given the path as debris would otherwise never learn why.
pub(super) fn staging_stays(path: &Path, error: &impl fmt::Display) -> JobDiagnostic {
    JobDiagnostic::GuaranteeDegraded { because: format!("“{}”, where this job kept unfinished files, could not be removed by it: {error}", path.display()) }
}

/// Removes `name` in `parent` with all that is in it, as far as it can, and goes through
/// no link. The first thing that went wrong, if anything is left. `parent_path` is for
/// whoever hears of it.
///
/// An archive decides how deep the tree is, so this neither calls itself nor holds a
/// folder for each level: a folder that is not empty is first moved up, beside its
/// parent, and is then the next in the row.
pub(super) fn remove_tree(parent: &HeldFolder, parent_path: &Path, name: &OsStr, removing: Removing<'_>) -> io::Result<()> {
    let path = &parent_path.join(name);
    let removed = match step_into(parent, name, path, removing)? {
        FolderStep::Missing => return Ok(()),
        FolderStep::Link | FolderStep::NotAFolder => return heed(removing.remove(path, || parent.remove_file(name))),
        FolderStep::Folder(top) => empty(&top, path, removing),
    };
    // The folder is let go of by now, as Windows wants it.
    match heed(removing.remove(path, || parent.remove_folder(name))) {
        Ok(()) => Ok(()),
        Err(error) => Err(removed.err().unwrap_or(error)),
    }
}

/// Everything in `top`.
fn empty(top: &HeldFolder, path: &Path, removing: Removing<'_>) -> io::Result<()> {
    let mut stuck: HashSet<OsString> = HashSet::new();
    let mut first_error = None;
    let mut moved_up = 0u64;
    loop {
        // What is stuck is found again each time.
        let names = removing.call(JobSyscall::ReadMetadata, path, || top.names(AT_ONCE + stuck.len()))?;
        let mut is_done = true;
        for (name, kind) in names {
            if stuck.contains(&name) {
                continue;
            }
            is_done = false;
            let inner_path = path.join(&name);
            let removed = match kind {
                NamedKind::Folder => remove_level(top, &name, &inner_path, &mut moved_up, removing),
                NamedKind::File | NamedKind::Link | NamedKind::Other => heed(removing.remove(&inner_path, || top.remove_file(&name))),
            };
            if let Err(error) = removed {
                first_error.get_or_insert(error);
                stuck.insert(name);
            }
        }
        if is_done {
            return first_error.map_or(Ok(()), Err);
        }
    }
}

/// The folder `name` in `top`. What it holds that is no empty folder or file is in `top`
/// afterwards.
fn remove_level(top: &HeldFolder, name: &OsStr, path: &Path, moved_up: &mut u64, removing: Removing<'_>) -> io::Result<()> {
    if removing.remove(path, || top.remove_folder(name)).is_ok() {
        return Ok(());
    }
    if let FolderStep::Folder(folder) = step_into(top, name, path, removing)? {
        loop {
            let names = removing.call(JobSyscall::ReadMetadata, path, || folder.names(AT_ONCE))?;
            if names.is_empty() {
                break;
            }
            for (inner, kind) in names {
                let inner_path = path.join(&inner);
                if kind != NamedKind::Folder {
                    heed(removing.remove(&inner_path, || folder.remove_file(&inner)))?;
                } else if removing.remove(&inner_path, || folder.remove_folder(&inner)).is_err() {
                    removing.call(JobSyscall::Rename, &inner_path, || move_up(top, &folder, &inner, moved_up))?;
                }
            }
        }
    }
    heed(removing.remove(path, || top.remove_folder(name)))
}

fn move_up(top: &HeldFolder, folder: &HeldFolder, inner: &OsStr, moved_up: &mut u64) -> io::Result<()> {
    // To be given another parent a folder has to let its owner change it.
    let mut was_let_in = false;
    loop {
        *moved_up += 1;
        match top.rename_if_free(format!(".diogenes-removing-{moved_up}").as_ref(), folder, inner) {
            Ok(_) => return Ok(()),
            // The archive had one of that name.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied && !was_let_in => {
                was_let_in = true;
                folder.let_the_owner_into(inner).map_err(|_| error)?;
            }
            Err(error) => return heed(Err(error)),
        }
    }
}

/// Lets the owner in first if that is what it takes.
fn step_into(parent: &HeldFolder, name: &OsStr, path: &Path, removing: Removing<'_>) -> io::Result<FolderStep> {
    removing.call(JobSyscall::Open, path, || {
        // A folder that can be held may still not be read or changed, and it is a call each.
        if parent.look_at(name)?.is_some_and(|thing| thing.kind == NamedKind::Folder) {
            let _ = parent.let_the_owner_into(name);
        }
        parent.step_to_remove(name)
    })
}

/// Somebody else was quicker: that is no failure.
fn heed(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;
    use crate::DestinationAccess;

    /// A tree that nobody could remove by its paths: deeper than a path can say, and with
    /// folders that let nobody in.
    #[test]
    fn a_staged_tree_is_removed_however_deep_and_closed_it_is_and_nothing_else_is() {
        let scratch = std::env::temp_dir().join(format!("diogenes-remove-{}", std::process::id()));
        std::fs::create_dir_all(scratch.join("outside")).unwrap();
        std::fs::write(scratch.join("outside/file"), "kept").unwrap();
        let parent = HeldFolder::open(&scratch).unwrap();
        parent.make_folder("tree".as_ref(), DestinationAccess::AS_USUAL).unwrap();
        let enter = |folder: &HeldFolder, name: &str| match folder.step(name.as_ref()).unwrap() {
            FolderStep::Folder(folder) => folder,
            other => panic!("{other:?}"),
        };
        let tree = enter(&parent, "tree");
        tree.create_link("link".as_ref(), Path::new("../outside"), false).unwrap();
        tree.make_folder(".diogenes-removing-1".as_ref(), DestinationAccess::AS_USUAL).unwrap();
        tree.make_folder("closed".as_ref(), DestinationAccess::AS_USUAL).unwrap();
        let mut at = enter(&tree, "closed");
        for depth in 0..3000 {
            at.create_file("file".as_ref(), DestinationAccess::AS_USUAL).unwrap();
            at.make_folder("deeper-and-deeper".as_ref(), DestinationAccess::AS_USUAL).unwrap();
            let next = enter(&at, "deeper-and-deeper");
            if depth == 0 {
                next.make_folder("nobody".as_ref(), DestinationAccess::AS_USUAL).unwrap();
                enter(&next, "nobody").create_file("file".as_ref(), DestinationAccess::AS_USUAL).unwrap();
            }
            at = next;
        }
        for closed in ["closed/deeper-and-deeper/nobody", "closed"] {
            std::fs::set_permissions(scratch.join("tree").join(closed), std::fs::Permissions::from_mode(0o0)).unwrap();
        }
        drop((at, tree));

        remove_tree(&parent, &scratch, "tree".as_ref(), Removing::UNHEARD).unwrap();
        assert!(!scratch.join("tree").exists());
        assert_eq!(std::fs::read(scratch.join("outside/file")).unwrap(), b"kept");
        // Twice is once.
        remove_tree(&parent, &scratch, "tree".as_ref(), Removing::UNHEARD).unwrap();
        std::fs::remove_dir_all(&scratch).unwrap();
    }
}
