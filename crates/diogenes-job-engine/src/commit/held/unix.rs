//! Linux and macOS: the `*at` calls, relative to a descriptor.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, CWD, Dir, FileType, Mode, OFlags, RenameFlags, Stat};
use rustix::io::Errno;

use super::{ChangedAt, FolderStep, NamedKind, NamedThing, RenamedHow};
use crate::DestinationAccess;

/// Enough to go through a folder and to make something in it. On Linux that takes no
/// permission to list it, which macOS has no flag for.
#[cfg(target_os = "linux")]
const FOLDER: OFlags = OFlags::PATH.union(OFlags::DIRECTORY).union(OFlags::CLOEXEC);
#[cfg(not(target_os = "linux"))]
const FOLDER: OFlags = OFlags::RDONLY.union(OFlags::DIRECTORY).union(OFlags::CLOEXEC);

#[derive(Debug)]
pub(crate) struct HeldFolder(OwnedFd);

impl HeldFolder {
    /// The longest path that another program could still open, with the zero at its end.
    #[cfg(target_os = "linux")]
    pub(crate) const LONGEST_PATH: usize = 4096;
    #[cfg(not(target_os = "linux"))]
    pub(crate) const LONGEST_PATH: usize = 1024;

    /// By its path, through whatever links lead to it.
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        Ok(Self(rustix::fs::openat(CWD, path, FOLDER, Mode::empty())?))
    }

    /// All of `names` at once, if each is a folder that is there and none a link; the
    /// kernel sees to that in one call (`openat2`, Linux 5.6). `None` says nothing about
    /// why: a kernel without it, or a sandbox that forbids it, is no different from a
    /// link in the way. Whoever is refused goes [step](Self::step) by step, which finds
    /// out.
    #[cfg(target_os = "linux")]
    pub(crate) fn descend(&self, names: &[OsString]) -> Option<Self> {
        use rustix::fs::ResolveFlags;

        let path: PathBuf = names.iter().collect();
        let resolve = ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS;
        rustix::fs::openat2(&self.0, &path, FOLDER, Mode::empty(), resolve).ok().map(Self)
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn descend(&self, _names: &[OsString]) -> Option<Self> {
        None
    }

    /// For whoever removes what is there. Nobody can be in the way of that here.
    pub(crate) fn step_to_remove(&self, name: &OsStr) -> io::Result<FolderStep> {
        self.step(name)
    }

    pub(crate) fn step(&self, name: &OsStr) -> io::Result<FolderStep> {
        match rustix::fs::openat(&self.0, name, FOLDER | OFlags::NOFOLLOW, Mode::empty()) {
            Ok(folder) => Ok(FolderStep::Folder(Self(folder))),
            Err(Errno::NOENT) => Ok(FolderStep::Missing),
            // Which of the two a link gets differs by system.
            Err(error @ (Errno::NOTDIR | Errno::LOOP | Errno::MLINK)) => match self.look_at(name)?.map(|thing| thing.kind) {
                None => Ok(FolderStep::Missing),
                Some(NamedKind::Link) => Ok(FolderStep::Link),
                Some(NamedKind::File | NamedKind::Other) => Ok(FolderStep::NotAFolder),
                // It was something else a moment ago.
                Some(NamedKind::Folder) => Err(error.into()),
            },
            Err(error) => Err(error.into()),
        }
    }

    pub(crate) fn look_at(&self, name: &OsStr) -> io::Result<Option<NamedThing>> {
        match self.stat(name) {
            Ok(stat) => Ok(Some(NamedThing {
                kind: kind_of(FileType::from_raw_mode(stat.st_mode)),
                file: stat.st_ino,
                #[allow(clippy::useless_conversion, clippy::unnecessary_cast, reason = "its size differs by system")]
                names: stat.st_nlink as u64,
            })),
            Err(Errno::NOENT) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// `None`: nothing has the name.
    pub(crate) fn changed_at(&self, name: &OsStr) -> io::Result<Option<ChangedAt>> {
        match self.stat(name) {
            #[allow(clippy::useless_conversion, clippy::unnecessary_cast, reason = "their sizes differ by system")]
            Ok(stat) => Ok(Some(ChangedAt(stat.st_ctime as i64, stat.st_ctime_nsec as i64))),
            Err(Errno::NOENT) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn stat(&self, name: &OsStr) -> Result<Stat, Errno> {
        rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW)
    }

    /// The same number for two folders on one volume.
    pub(crate) fn volume(&self) -> io::Result<u64> {
        #[allow(clippy::unnecessary_cast, reason = "its type differs by system")]
        Ok(rustix::fs::fstat(&self.0)?.st_dev as u64)
    }

    /// Less whatever the person's `umask` says, as for any folder, and as for a file below.
    pub(crate) fn make_folder(&self, name: &OsStr, access: DestinationAccess) -> io::Result<()> {
        Ok(rustix::fs::mkdirat(&self.0, name, mode(access.folder_mode()))?)
    }

    /// Takes away from the folder `name` what `access` does not have, and gives it nothing.
    pub(crate) fn limit_folder(&self, name: &OsStr, access: DestinationAccess) -> io::Result<()> {
        let there = Mode::from_raw_mode(self.stat(name)?.st_mode);
        let limited = there & mode(access.folder_mode());
        if limited == there & Mode::from_raw_mode(0o777) { Ok(()) } else { self.set_folder_mode(name, limited) }
    }

    /// For what is nobody else's to see until it is finished.
    pub(crate) fn make_private_folder(&self, name: &OsStr) -> io::Result<()> {
        Ok(rustix::fs::mkdirat(&self.0, name, Mode::RWXU)?)
    }

    /// `O_EXCL`: "If O_EXCL and O_CREAT are set, and path names a symbolic link, open()
    /// shall fail", whatever the link points to.
    pub(crate) fn create_file(&self, name: &OsStr, access: DestinationAccess) -> io::Result<File> {
        let flags = OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        Ok(rustix::fs::openat(&self.0, name, flags, mode(access.file_mode()))?.into())
    }

    /// For reading; and not if it is a link.
    pub(crate) fn open_file(&self, name: &OsStr) -> io::Result<File> {
        Ok(rustix::fs::openat(&self.0, name, OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC, Mode::empty())?.into())
    }

    /// `_leads_to_a_folder` matters on Windows.
    pub(crate) fn create_link(&self, name: &OsStr, target: &Path, _leads_to_a_folder: bool) -> io::Result<()> {
        Ok(rustix::fs::symlinkat(target, &self.0, name)?)
    }

    pub(crate) fn link_target(&self, name: &OsStr) -> io::Result<PathBuf> {
        let target = rustix::fs::readlinkat(&self.0, name, Vec::new())?;
        Ok(OsString::from_vec(target.into_bytes()).into())
    }

    /// Without `AT_SYMLINK_FOLLOW` a link is not followed: it gets the second name itself.
    pub(crate) fn create_hard_link(&self, name: &OsStr, from: &Self, existing: &OsStr) -> io::Result<()> {
        Ok(rustix::fs::linkat(&from.0, existing, &self.0, name, AtFlags::empty())?)
    }

    /// `AlreadyExists` if anything has the name, a dangling link too.
    pub(crate) fn rename_if_free(&self, name: &OsStr, from: &Self, existing: &OsStr) -> io::Result<RenamedHow> {
        // `renameat2` on Linux, `renameatx_np` with `RENAME_EXCL` on macOS.
        match rustix::fs::renameat_with(&from.0, existing, &self.0, name, RenameFlags::NOREPLACE) {
            Ok(()) => return Ok(RenamedHow::InOneStep),
            // The file system has no such rename (NFS, most of FUSE), or the kernel.
            // (Two of these are one number on Linux and two on macOS.)
            Err(error) if [Errno::INVAL, Errno::NOSYS, Errno::NOTSUP, Errno::OPNOTSUPP].contains(&error) => {}
            Err(error) => return Err(error.into()),
        }

        let staged = from.look_at(existing)?.ok_or(Errno::NOENT)?;
        if staged.kind != NamedKind::Folder {
            // A second name is given only if it is free, and then the first is taken away.
            match rustix::fs::linkat(&from.0, existing, &self.0, name, AtFlags::empty()) {
                Ok(()) => return self.take_first_name_away(name, from, existing),
                // On NFS a call can have been done and its answer lost, and the second try
                // then finds what the first one made.
                Err(Errno::EXIST) if staged.kind == NamedKind::File && self.look_at(name)?.is_some_and(|there| there.file == staged.file) && self.volume()? == from.volume()? => {
                    return self.take_first_name_away(name, from, existing);
                }
                Err(error @ (Errno::EXIST | Errno::NOENT | Errno::XDEV)) => return Err(error.into()),
                // FAT has no second names; some systems forbid them.
                Err(_) => {}
            }
        }
        if self.look_at(name)?.is_some() {
            return Err(Errno::EXIST.into());
        }
        // If the staged thing is a folder, what can be lost here is an empty one: a rename
        // replaces no other.
        rustix::fs::renameat(&from.0, existing, &self.0, name)?;
        Ok(RenamedHow::AfterLooking)
    }

    fn take_first_name_away(&self, name: &OsStr, from: &Self, existing: &OsStr) -> io::Result<RenamedHow> {
        if let Err(error) = rustix::fs::unlinkat(&from.0, existing, AtFlags::empty()) {
            let _ = rustix::fs::unlinkat(&self.0, name, AtFlags::empty());
            return Err(error.into());
        }
        Ok(RenamedHow::InOneStep)
    }

    /// Over a file or a link. The caller has seen that it is no folder.
    pub(crate) fn rename_over(&self, name: &OsStr, from: &Self, existing: &OsStr) -> io::Result<()> {
        Ok(rustix::fs::renameat(&from.0, existing, &self.0, name)?)
    }

    /// Whatever it is but a folder. Of a link the link, and not what it points to.
    pub(crate) fn remove_file(&self, name: &OsStr) -> io::Result<()> {
        Ok(rustix::fs::unlinkat(&self.0, name, AtFlags::empty())?)
    }

    /// If it is empty.
    pub(crate) fn remove_folder(&self, name: &OsStr) -> io::Result<()> {
        Ok(rustix::fs::unlinkat(&self.0, name, AtFlags::REMOVEDIR)?)
    }

    /// At most `most` of the things in it, in no order.
    pub(crate) fn names(&self, most: usize) -> io::Result<Vec<(OsString, NamedKind)>> {
        let mut found = Vec::new();
        for entry in Dir::new(self.readable()?)? {
            let entry = entry?;
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            if name == "." || name == ".." {
                continue;
            }
            let kind = match entry.file_type() {
                // Not every file system says it here.
                FileType::Unknown => match self.look_at(name)? {
                    Some(thing) => thing.kind,
                    None => continue,
                },
                known => kind_of(known),
            };
            found.push((name.to_owned(), kind));
            if found.len() == most {
                break;
            }
        }
        Ok(found)
    }

    /// So that what is in the folder `name` can be removed: an archive may hold folders
    /// that not even their owner may change. Not through a link.
    pub(crate) fn let_the_owner_into(&self, name: &OsStr) -> io::Result<()> {
        self.set_folder_mode(name, Mode::RWXU)
    }

    fn set_folder_mode(&self, name: &OsStr, mode: Mode) -> io::Result<()> {
        // A descriptor that only holds has no `fchmod`, and `fchmodat` follows links on most
        // kernels. This is the descriptor's own name and not the folder's.
        #[cfg(target_os = "linux")]
        {
            use std::os::fd::AsRawFd as _;
            let FolderStep::Folder(folder) = self.step(name)? else { return Err(Errno::NOTDIR.into()) };
            Ok(rustix::fs::chmod(format!("/proc/self/fd/{}", folder.0.as_raw_fd()), mode)?)
        }
        // There a folder that may not be read cannot be held either.
        #[cfg(not(target_os = "linux"))]
        Ok(rustix::fs::chmodat(&self.0, name, mode, AtFlags::SYMLINK_NOFOLLOW)?)
    }

    /// The names in it have reached the device when this returns.
    pub(crate) fn sync(&self) -> io::Result<()> {
        File::from(self.readable()?).sync_all()
    }

    fn readable(&self) -> io::Result<OwnedFd> {
        Ok(rustix::fs::openat(self.0.as_fd(), ".", OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC, Mode::empty())?)
    }
}

#[allow(clippy::unnecessary_cast, reason = "its size differs by system")]
fn mode(bits: u32) -> Mode {
    Mode::from_raw_mode(bits as _)
}

fn kind_of(file_type: FileType) -> NamedKind {
    match file_type {
        FileType::RegularFile => NamedKind::File,
        FileType::Directory => NamedKind::Folder,
        FileType::Symlink => NamedKind::Link,
        _ => NamedKind::Other,
    }
}
