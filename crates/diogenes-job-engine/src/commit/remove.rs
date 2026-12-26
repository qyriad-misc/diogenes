//! Removing a staged tree, whatever is in it.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::Path;

use super::held::{FolderStep, HeldFolder, NamedKind};

/// Names read at a time: what waits here does not grow with the tree.
const AT_ONCE: usize = 4096;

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
    let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    let is_absence = |error: &io::Error| matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory);
    let folder = match HeldFolder::open(folder) {
        // Also if it is a file by now.
        Err(error) if is_absence(&error) => return Ok(false),
        folder => folder?,
    };
    if folder.look_at(name)?.is_none() {
        return Ok(false);
    }
    remove_tree(&folder, name)?;
    Ok(true)
}

/// Removes `name` in `parent` with all that is in it, as far as it can, and goes through
/// no link. The first thing that went wrong, if anything is left.
///
/// An archive decides how deep the tree is, so this neither calls itself nor holds a
/// folder for each level: a folder that is not empty is first moved up, beside its
/// parent, and is then the next in the row.
pub(super) fn remove_tree(parent: &HeldFolder, name: &OsStr) -> io::Result<()> {
    let removed = match step_into(parent, name)? {
        FolderStep::Missing => return Ok(()),
        FolderStep::Link | FolderStep::NotAFolder => return heed(parent.remove_file(name)),
        FolderStep::Folder(top) => empty(&top),
    };
    // The folder is let go of by now, as Windows wants it.
    match heed(parent.remove_folder(name)) {
        Ok(()) => Ok(()),
        Err(error) => Err(removed.err().unwrap_or(error)),
    }
}

/// Everything in `top`.
fn empty(top: &HeldFolder) -> io::Result<()> {
    let mut stuck: HashSet<OsString> = HashSet::new();
    let mut first_error = None;
    let mut moved_up = 0u64;
    loop {
        // What is stuck is found again each time.
        let names = top.names(AT_ONCE + stuck.len())?;
        let mut is_done = true;
        for (name, kind) in names {
            if stuck.contains(&name) {
                continue;
            }
            is_done = false;
            let removed = match kind {
                NamedKind::Folder => remove_level(top, &name, &mut moved_up),
                NamedKind::File | NamedKind::Link | NamedKind::Other => heed(top.remove_file(&name)),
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
fn remove_level(top: &HeldFolder, name: &OsStr, moved_up: &mut u64) -> io::Result<()> {
    if top.remove_folder(name).is_ok() {
        return Ok(());
    }
    if let FolderStep::Folder(folder) = step_into(top, name)? {
        loop {
            let names = folder.names(AT_ONCE)?;
            if names.is_empty() {
                break;
            }
            for (inner, kind) in names {
                if kind != NamedKind::Folder {
                    heed(folder.remove_file(&inner))?;
                } else if folder.remove_folder(&inner).is_err() {
                    move_up(top, &folder, &inner, moved_up)?;
                }
            }
        }
    }
    heed(top.remove_folder(name))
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
fn step_into(parent: &HeldFolder, name: &OsStr) -> io::Result<FolderStep> {
    // A folder that can be held may still not be read or changed, and it is a call each.
    if parent.look_at(name)?.is_some_and(|thing| thing.kind == NamedKind::Folder) {
        let _ = parent.let_the_owner_into(name);
    }
    parent.step(name)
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

        remove_tree(&parent, "tree".as_ref()).unwrap();
        assert!(!scratch.join("tree").exists());
        assert_eq!(std::fs::read(scratch.join("outside/file")).unwrap(), b"kept");
        // Twice is once.
        remove_tree(&parent, "tree".as_ref()).unwrap();
        std::fs::remove_dir_all(&scratch).unwrap();
    }
}
