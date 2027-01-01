//! Windows: `NtCreateFile` and `NtSetInformationFile`, relative to a handle.
//!
//! No documented function of the Win32 API takes a folder's handle and a name in it, and
//! a path is resolved anew each time, through whatever became a junction since it was
//! checked. These two are documented and do. They also know no `MAX_PATH`, no device
//! names and no dots that vanish: a name is what it is.
//!
//! Folders are held without `FILE_SHARE_DELETE`, so on a file system that heeds it
//! nobody renames or removes one that is in use here (0016 item 3.2). Nothing rests on
//! that: what is made is made in the folder that is held, wherever that is by then.

use std::ffi::{OsStr, OsString, c_void};
use std::fs::File;
use std::io;
use std::mem::{offset_of, size_of};
use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
use std::os::windows::fs::OpenOptionsExt as _;
use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::time::Duration;

use windows_sys::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows_sys::Wdk::Storage::FileSystem::{
    FILE_CREATE, FILE_DIRECTORY_FILE, FILE_LINK_INFORMATION, FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_OPEN_FOR_BACKUP_INTENT, FILE_OPEN_REPARSE_POINT,
    FILE_RENAME_IGNORE_READONLY_ATTRIBUTE, FILE_RENAME_INFORMATION, FILE_RENAME_POSIX_SEMANTICS, FILE_RENAME_REPLACE_IF_EXISTS, FILE_SYNCHRONOUS_IO_NONALERT,
    FileLinkInformation, FileRenameInformation, FileRenameInformationEx, NtCreateFile, NtSetInformationFile, SYMLINK_FLAG_RELATIVE,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, HANDLE, LUID, NTSTATUS, OBJ_CASE_INSENSITIVE, RtlNtStatusToDosError, STATUS_ACCESS_DENIED, STATUS_DELETE_PENDING, STATUS_FILE_IS_A_DIRECTORY, STATUS_INVALID_INFO_CLASS,
    STATUS_INVALID_PARAMETER, STATUS_NOT_A_DIRECTORY, STATUS_NOT_SUPPORTED, STATUS_OBJECT_NAME_NOT_FOUND, STATUS_SHARING_VIOLATION, UNICODE_STRING,
};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, ImpersonateSelf, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, RevertToSelf, SE_PRIVILEGE_ENABLED, SecurityImpersonation,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_READONLY,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_TAG_INFO, FILE_BASIC_INFO, FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE,
    FILE_DISPOSITION_FLAG_POSIX_SEMANTICS, FILE_DISPOSITION_INFO, FILE_DISPOSITION_INFO_EX, FILE_FLAG_BACKUP_SEMANTICS, FILE_FULL_DIR_INFO, FILE_GENERIC_READ,
    FILE_GENERIC_WRITE, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TRAVERSE,
    FILE_WRITE_ATTRIBUTES, FileAttributeTagInfo, FileBasicInfo, FileDispositionInfo, FileDispositionInfoEx, FileFullDirectoryInfo,
    GetFileInformationByHandle, GetFileInformationByHandleEx, GetFinalPathNameByHandleW, MAXIMUM_REPARSE_DATA_BUFFER_SIZE, SYNCHRONIZE, SetFileInformationByHandle,
};
use windows_sys::Win32::System::IO::{DeviceIoControl, IO_STATUS_BLOCK};
use windows_sys::Win32::System::Ioctl::{FSCTL_GET_REPARSE_POINT, FSCTL_SET_REPARSE_POINT};
use windows_sys::Win32::System::SystemServices::{IO_REPARSE_TAG_MOUNT_POINT, IO_REPARSE_TAG_SYMLINK};
use windows_sys::Win32::System::Threading::{GetCurrentThread, OpenThreadToken};
use windows_sys::Win32::Foundation::{ERROR_NO_MORE_FILES, ERROR_PRIVILEGE_NOT_HELD};

use super::{ChangedAt, FolderStep, NamedKind, NamedThing, RenamedHow};
use crate::DestinationAccess;

/// Enough to go through a folder and to see what is in it. Whether something may be made
/// in it the system asks when that is done.
const HOLD: u32 = FILE_LIST_DIRECTORY | FILE_TRAVERSE | FILE_READ_ATTRIBUTES | SYNCHRONIZE;
/// Not `FILE_SHARE_DELETE`.
const WHILE_HELD: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE;
const WITH_ANYBODY: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;

/// "If the bit is set, the file or directory represents another named entity in the
/// system": the macro `IsReparseTagNameSurrogate`.
const NAME_SURROGATE: u32 = 0x2000_0000;

/// `IO_REPARSE_TAG_AF_UNIX`, and what Linux under Windows makes of a pipe and of devices
/// ([MS-FSCC] 2.1.2.1).
const NO_ORDINARY_FILES: [u32; 4] = [0x8000_0023, 0x8000_0024, 0x8000_0025, 0x8000_0026];

/// How often something that another program has open is tried again, waiting twice as long
/// each time: a second and a quarter in all. Virus scanners and indexers open each new
/// file, and let go of it soon.
const TRIES: u32 = 9;
/// The same for a folder that somebody opens to rename or remove it: 31 ms in all, since
/// that is not the work of a scanner.
const TRIES_TO_HOLD: u32 = 5;
/// And for one that is to be removed: a second in all, about as long as its removal is tried. Nobody
/// waits for the next entry then, and whatever is given up on stays on the person's disk.
const TRIES_TO_HOLD_FOR_REMOVAL: u32 = 10;

#[derive(Debug)]
pub(crate) struct HeldFolder(OwnedHandle);

impl HeldFolder {
    /// What `UNICODE_STRING` can hold.
    pub(crate) const LONGEST_PATH: usize = 32_767;

    /// By its path, through whatever links lead to it.
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let folder = std::fs::OpenOptions::new().access_mode(HOLD).share_mode(WHILE_HELD).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(path)?;
        if !folder.metadata()?.is_dir() {
            return Err(io::ErrorKind::NotADirectory.into());
        }
        Ok(Self(folder.into()))
    }

    /// There is a flag that would refuse links all the way (`OBJ_DONT_REPARSE`), but it
    /// refuses what is no link too, such as a folder that OneDrive looks after.
    pub(crate) fn descend(&self, _names: &[OsString]) -> Option<Self> {
        None
    }

    pub(crate) fn step(&self, name: &OsStr) -> io::Result<FolderStep> {
        self.step_trying(name, TRIES_TO_HOLD)
    }

    /// The same for whoever removes what is there, and has more patience with others.
    pub(crate) fn step_to_remove(&self, name: &OsStr) -> io::Result<FolderStep> {
        self.step_trying(name, TRIES_TO_HOLD_FOR_REMOVAL)
    }

    fn step_trying(&self, name: &OsStr, tries: u32) -> io::Result<FolderStep> {
        let open = || self.at(name, HOLD, WHILE_HELD, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, FILE_DIRECTORY_FILE);
        let mut opened = open();
        for tried in 0..tries {
            // Somebody is about to rename or remove it, and has done so in a moment, or not.
            if !matches!(opened, Err(STATUS_SHARING_VIOLATION | STATUS_DELETE_PENDING)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(1 << tried));
            opened = open();
        }
        let folder = match opened {
            Ok(folder) => folder,
            Err(STATUS_OBJECT_NAME_NOT_FOUND) => return Ok(FolderStep::Missing),
            Err(STATUS_NOT_A_DIRECTORY) => {
                // A link to a file is no folder either, and is a link first.
                return Ok(match self.look_at(name)?.map(|thing| thing.kind) {
                    None => FolderStep::Missing,
                    Some(NamedKind::Link) => FolderStep::Link,
                    Some(_) => FolderStep::NotAFolder,
                });
            }
            Err(status) => return Err(error_of(status)),
        };
        // Of what is held, so that it cannot become another afterwards.
        Ok(match kind_of(&folder)? {
            NamedKind::Folder => FolderStep::Folder(Self(folder)),
            NamedKind::Link => FolderStep::Link,
            NamedKind::File | NamedKind::Other => FolderStep::NotAFolder,
        })
    }

    pub(crate) fn look_at(&self, name: &OsStr) -> io::Result<Option<NamedThing>> {
        let thing = match self.at(name, FILE_READ_ATTRIBUTES | SYNCHRONIZE, WITH_ANYBODY, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, 0) {
            Ok(thing) => thing,
            Err(STATUS_OBJECT_NAME_NOT_FOUND) => return Ok(None),
            Err(status) => return Err(error_of(status)),
        };
        let information = information_of(&thing)?;
        Ok(Some(NamedThing {
            kind: kind_of(&thing)?,
            file: u64::from(information.nFileIndexHigh) << 32 | u64::from(information.nFileIndexLow),
            names: information.nNumberOfLinks.into(),
        }))
    }

    /// `None`: nothing has the name, or the file system does not say, as FAT does not.
    pub(crate) fn changed_at(&self, name: &OsStr) -> io::Result<Option<ChangedAt>> {
        let thing = match self.at(name, FILE_READ_ATTRIBUTES | SYNCHRONIZE, WITH_ANYBODY, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, 0) {
            Ok(thing) => thing,
            Err(STATUS_OBJECT_NAME_NOT_FOUND) => return Ok(None),
            Err(status) => return Err(error_of(status)),
        };
        let mut information = FILE_BASIC_INFO::default();
        let size = size_of::<FILE_BASIC_INFO>() as u32;
        // SAFETY: the handle is open and there is room for the answer.
        if unsafe { GetFileInformationByHandleEx(thing.as_raw_handle(), FileBasicInfo, (&raw mut information).cast(), size) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok((information.ChangeTime > 0).then_some(ChangedAt(information.ChangeTime, 0)))
    }

    /// The same number for two folders on one volume.
    pub(crate) fn volume(&self) -> io::Result<u64> {
        Ok(information_of(&self.0)?.dwVolumeSerialNumber.into())
    }

    /// Who may use it is what the folder it is in hands down, whatever `_access` is: an
    /// archive says that in Unix' terms, and nobody here is "the group".
    pub(crate) fn make_folder(&self, name: &OsStr, _access: DestinationAccess) -> io::Result<()> {
        self.make_folder_with(name, FILE_ATTRIBUTE_NORMAL)
    }

    pub(crate) fn limit_folder(&self, _name: &OsStr, _access: DestinationAccess) -> io::Result<()> {
        Ok(())
    }

    /// For what is nobody's to see until it is finished: hidden (0008 §5). Who may read it
    /// is what the folder it is in says, and what is in it inherits that and keeps it.
    pub(crate) fn make_private_folder(&self, name: &OsStr) -> io::Result<()> {
        self.make_folder_with(name, FILE_ATTRIBUTE_HIDDEN)
    }

    fn make_folder_with(&self, name: &OsStr, attributes: u32) -> io::Result<()> {
        self.at(name, FILE_READ_ATTRIBUTES | SYNCHRONIZE, WITH_ANYBODY, FILE_CREATE, attributes, FILE_DIRECTORY_FILE).map(drop).map_err(error_of)
    }

    /// `AlreadyExists` if anything has the name, a folder too. `_access` as in [`make_folder`](Self::make_folder).
    pub(crate) fn create_file(&self, name: &OsStr, _access: DestinationAccess) -> io::Result<File> {
        let access = FILE_GENERIC_READ | FILE_GENERIC_WRITE;
        self.at(name, access, FILE_SHARE_READ, FILE_CREATE, FILE_ATTRIBUTE_NORMAL, FILE_NON_DIRECTORY_FILE).map(File::from).map_err(error_of_making)
    }

    /// For reading; and not if it is a link.
    pub(crate) fn open_file(&self, name: &OsStr) -> io::Result<File> {
        let file = patiently(|| self.at(name, FILE_GENERIC_READ, FILE_SHARE_READ, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, FILE_NON_DIRECTORY_FILE))?;
        match kind_of(&file)? {
            NamedKind::File => Ok(file.into()),
            _ => Err(io::ErrorKind::InvalidInput.into()),
        }
    }

    /// A file or a folder that is then made a link, there being no function that makes one
    /// in a folder that is held. Which of the two it is has to be right for the link to
    /// work.
    pub(crate) fn create_link(&self, name: &OsStr, target: &Path, leads_to_a_folder: bool) -> io::Result<()> {
        let (kind, access) = (if leads_to_a_folder { FILE_DIRECTORY_FILE } else { FILE_NON_DIRECTORY_FILE }, FILE_WRITE_ATTRIBUTES | DELETE | SYNCHRONIZE);
        let data = link_data(target)?;
        let link = self.at(name, access, 0, FILE_CREATE, FILE_ATTRIBUTE_NORMAL, kind).map_err(error_of_making)?;
        let made = with_the_privilege_to_make_links(|| {
            let mut returned = 0;
            // SAFETY: `data` is a complete reparse buffer of that length, nothing is
            // returned, and the handle is open.
            let done = unsafe {
                DeviceIoControl(link.as_raw_handle(), FSCTL_SET_REPARSE_POINT, data.as_ptr().cast(), data.len() as u32, null_mut(), 0, &mut returned, null_mut())
            };
            if done == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
        });
        made.map_err(|error| {
            let _ = remove_what_is_open(&link);
            if error.raw_os_error() == Some(ERROR_PRIVILEGE_NOT_HELD as i32) {
                return io::Error::new(io::ErrorKind::PermissionDenied, "Windows lets only administrators make symbolic links, unless Developer Mode is on");
            }
            error
        })
    }

    pub(crate) fn link_target(&self, name: &OsStr) -> io::Result<PathBuf> {
        let link = self.at(name, FILE_READ_ATTRIBUTES | SYNCHRONIZE, WITH_ANYBODY, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, 0).map_err(error_of)?;
        let mut data = vec![0u8; MAXIMUM_REPARSE_DATA_BUFFER_SIZE as usize];
        let mut returned = 0;
        // SAFETY: `data` has room for that many bytes, and the handle is open.
        let done = unsafe {
            DeviceIoControl(link.as_raw_handle(), FSCTL_GET_REPARSE_POINT, null(), 0, data.as_mut_ptr().cast(), data.len() as u32, &mut returned, null_mut())
        };
        if done == 0 {
            return Err(io::Error::last_os_error());
        }
        data.truncate(returned as usize);
        target_in(&data).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "a link that does not say where it leads"))
    }

    pub(crate) fn create_hard_link(&self, name: &OsStr, from: &Self, existing: &OsStr) -> io::Result<()> {
        let file = patiently(|| from.at(existing, FILE_WRITE_ATTRIBUTES | SYNCHRONIZE, WITH_ANYBODY, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, FILE_NON_DIRECTORY_FILE))?;
        patiently(|| name_in(&file, &InformationWithName::LINK, 0, self, name, FileLinkInformation))
    }

    /// `AlreadyExists` if anything has the name.
    pub(crate) fn rename_if_free(&self, name: &OsStr, from: &Self, existing: &OsStr) -> io::Result<RenamedHow> {
        let thing = from.to_be_renamed(existing)?;
        // For a folder this is also what it says while somebody has a file in it open. For a
        // file it means what it says, and waiting would not help.
        let while_in_use: &[NTSTATUS] = if kind_of(&thing)? == NamedKind::Folder { &[STATUS_ACCESS_DENIED] } else { &[] };
        patiently_also_if(while_in_use, || name_in(&thing, &InformationWithName::RENAME, 0, self, name, FileRenameInformation))?;
        Ok(RenamedHow::InOneStep)
    }

    /// Over a file or a link. The caller has seen that it is no folder.
    pub(crate) fn rename_over(&self, name: &OsStr, from: &Self, existing: &OsStr) -> io::Result<()> {
        if self.look_at(name)?.is_some_and(|there| there.kind == NamedKind::Link) {
            // One to a folder is a folder to a rename, which replaces none. The name is free
            // for a moment, which is one of the things it may be.
            self.remove_file(name)?;
        }
        let thing = from.to_be_renamed(existing)?;
        // As on Unix: over a file that is open, whose reader keeps the old one, and over one
        // that is marked as read-only, because somebody was asked. Not on FAT, nor before
        // Windows 10 1709.
        let as_on_unix = FILE_RENAME_REPLACE_IF_EXISTS | FILE_RENAME_POSIX_SEMANTICS | FILE_RENAME_IGNORE_READONLY_ATTRIBUTE;
        match name_in(&thing, &InformationWithName::RENAME, as_on_unix, self, name, FileRenameInformationEx) {
            Ok(()) => return Ok(()),
            Err(STATUS_INVALID_PARAMETER | STATUS_INVALID_INFO_CLASS | STATUS_NOT_SUPPORTED | STATUS_SHARING_VIOLATION | STATUS_ACCESS_DENIED) => {}
            Err(status) => return Err(error_of(status)),
        }
        // The second is what it says if another has the old one open, and of a file that is
        // read-only.
        patiently_also_if(&[STATUS_ACCESS_DENIED], || name_in(&thing, &InformationWithName::RENAME, 1, self, name, FileRenameInformation))
    }

    fn to_be_renamed(&self, name: &OsStr) -> io::Result<OwnedHandle> {
        patiently(|| self.at(name, DELETE | FILE_READ_ATTRIBUTES | SYNCHRONIZE, WITH_ANYBODY, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, 0))
    }

    /// Whatever it is but a folder. Of a link the link, a junction too, and not what it
    /// points to.
    pub(crate) fn remove_file(&self, name: &OsStr) -> io::Result<()> {
        let thing = self.to_be_renamed(name)?;
        if kind_of(&thing)? == NamedKind::Folder {
            return Err(io::ErrorKind::IsADirectory.into());
        }
        remove_what_is_open(&thing)
    }

    /// If it is empty. `NotADirectory` for a link to one, as on Unix: to the system that is
    /// a folder, and an empty one.
    pub(crate) fn remove_folder(&self, name: &OsStr) -> io::Result<()> {
        let folder = patiently(|| self.at(name, DELETE | FILE_READ_ATTRIBUTES | SYNCHRONIZE, WITH_ANYBODY, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, FILE_DIRECTORY_FILE))?;
        if kind_of(&folder)? != NamedKind::Folder {
            return Err(io::ErrorKind::NotADirectory.into());
        }
        remove_what_is_open(&folder)
    }

    /// At most `most` of the things in it, in no order.
    pub(crate) fn names(&self, most: usize) -> io::Result<Vec<(OsString, NamedKind)>> {
        let mut found = Vec::new();
        // Of `u64`s, because the records in it are to begin at multiples of eight.
        let mut buffer = vec![0u64; 8 * 1024];
        // With no name at all it is the folder itself. On a handle of its own, because what
        // one has listed once it may list again (Wine does), whatever has changed.
        let listed = self.at("".as_ref(), HOLD, WHILE_HELD, FILE_OPEN, FILE_ATTRIBUTE_NORMAL, FILE_DIRECTORY_FILE).map_err(error_of)?;
        loop {
            // SAFETY: the buffer has room for that many bytes, and the handle is open.
            let done = unsafe { GetFileInformationByHandleEx(listed.as_raw_handle(), FileFullDirectoryInfo, buffer.as_mut_ptr().cast(), (buffer.len() * 8) as u32) };
            if done == 0 {
                let error = io::Error::last_os_error();
                return if error.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) { Ok(found) } else { Err(error) };
            }

            let mut at = 0;
            loop {
                // SAFETY: the system says that a record begins here, the first at the
                // buffer's start and each other where the one before it says. Its name
                // follows it, within the buffer.
                let (record, name) = unsafe {
                    let record = buffer.as_ptr().cast::<u8>().add(at).cast::<FILE_FULL_DIR_INFO>();
                    let name = std::slice::from_raw_parts((&raw const (*record).FileName).cast::<u16>(), (*record).FileNameLength as usize / 2);
                    (&*record, name)
                };
                let name = OsString::from_wide(name);
                if name != "." && name != ".." {
                    // Whether it is a link takes looking.
                    let kind = match record.FileAttributes {
                        attributes if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 => self.look_at(&name)?.map(|thing| thing.kind),
                        attributes if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 => Some(NamedKind::Folder),
                        _ => Some(NamedKind::File),
                    };
                    found.extend(kind.map(|kind| (name, kind)));
                    if found.len() == most {
                        return Ok(found);
                    }
                }
                if record.NextEntryOffset == 0 {
                    break;
                }
                at += record.NextEntryOffset as usize;
            }
        }
    }

    /// Who may do what is said by lists that whoever made the folder has the last word on.
    pub(crate) fn let_the_owner_into(&self, _name: &OsStr) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    /// "FlushFileBuffers" takes no folder, and the log that the file system keeps is what
    /// says that a rename is done.
    pub(crate) fn sync(&self) -> io::Result<()> {
        Ok(())
    }

    /// `name` in this folder, itself and never what it points to.
    fn at(&self, name: &OsStr, access: u32, share: u32, disposition: u32, attributes: u32, options: u32) -> Result<OwnedHandle, NTSTATUS> {
        let units: Vec<u16> = name.encode_wide().collect();
        let Ok(length) = u16::try_from(units.len() * 2) else { return Err(windows_sys::Win32::Foundation::STATUS_NAME_TOO_LONG) };
        let name = UNICODE_STRING { Length: length, MaximumLength: length, Buffer: units.as_ptr().cast_mut() };
        let attributes_of_object = OBJECT_ATTRIBUTES {
            Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
            RootDirectory: self.0.as_raw_handle(),
            ObjectName: &name,
            Attributes: OBJ_CASE_INSENSITIVE,
            SecurityDescriptor: null(),
            SecurityQualityOfService: null(),
        };
        let mut handle: HANDLE = null_mut();
        let mut said = IO_STATUS_BLOCK::default();
        let options = options | FILE_OPEN_REPARSE_POINT | FILE_OPEN_FOR_BACKUP_INTENT | FILE_SYNCHRONOUS_IO_NONALERT;
        // SAFETY: everything pointed to lives until the call returns, and the call is
        // synchronous. The folder's handle is open.
        let status = unsafe {
            NtCreateFile(&mut handle, access | SYNCHRONIZE, &attributes_of_object, &mut said, null(), attributes, share, disposition, options, null(), 0)
        };
        if status < 0 {
            return Err(status);
        }
        // SAFETY: it succeeded, so this is an open handle, and nobody else has it.
        Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
    }
}

/// Again, a few times, if another program has it open, or is just removing what had the
/// name.
fn patiently<T>(act: impl FnMut() -> Result<T, NTSTATUS>) -> io::Result<T> {
    patiently_also_if(&[], act)
}

fn patiently_also_if<T>(also: &[NTSTATUS], mut act: impl FnMut() -> Result<T, NTSTATUS>) -> io::Result<T> {
    let mut wait = Duration::from_millis(5);
    for _ in 1..TRIES {
        match act() {
            Err(STATUS_SHARING_VIOLATION | STATUS_DELETE_PENDING) => std::thread::sleep(wait),
            Err(status) if also.contains(&status) => std::thread::sleep(wait),
            done => return done.map_err(error_of),
        }
        wait *= 2;
    }
    act().map_err(error_of)
}

/// Of making something that is no folder. Where a folder has the name Windows says that it is one, and not that the name is taken
/// (`MS-FSA` 2.1.5.1, 29.1; the other way round, 28.3.1, it says that). As an error of Win32 that is "Access is denied", so a
/// person was told to see to their permissions, and was not asked.
fn error_of_making(status: NTSTATUS) -> io::Error {
    if status == STATUS_FILE_IS_A_DIRECTORY { io::ErrorKind::AlreadyExists.into() } else { error_of(status) }
}

fn error_of(status: NTSTATUS) -> io::Error {
    // SAFETY: it takes any number.
    io::Error::from_raw_os_error(unsafe { RtlNtStatusToDosError(status) } as i32)
}

fn information_of(thing: &OwnedHandle) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut information = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle is open and there is room for the answer.
    if unsafe { GetFileInformationByHandle(thing.as_raw_handle(), &mut information) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(information)
}

fn kind_of(thing: &OwnedHandle) -> io::Result<NamedKind> {
    let mut information = FILE_ATTRIBUTE_TAG_INFO::default();
    let size = size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32;
    // SAFETY: the handle is open and there is room for the answer.
    let (attributes, tag) = if unsafe { GetFileInformationByHandleEx(thing.as_raw_handle(), FileAttributeTagInfo, (&raw mut information).cast(), size) } != 0 {
        (information.FileAttributes, information.ReparseTag)
    } else {
        // A file system without reparse points, perhaps. If it has one here after all, it
        // cannot be told apart, and is taken for a link.
        (information_of(thing)?.dwFileAttributes, NAME_SURROGATE)
    };
    Ok(if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 && tag & NAME_SURROGATE != 0 {
        NamedKind::Link
    } else if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        NamedKind::Folder
    } else if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 && NO_ORDINARY_FILES.contains(&tag) {
        NamedKind::Other
    } else {
        NamedKind::File
    })
}

/// Where the parts of `FILE_RENAME_INFORMATION` and `FILE_LINK_INFORMATION` are: flags, or
/// `ReplaceIfExists` in the same place; a folder's handle; a name of any length, and that.
#[derive(Debug)]
struct InformationWithName {
    folder_at: usize,
    length_at: usize,
    name_at: usize,
}

impl InformationWithName {
    const RENAME: Self = Self {
        folder_at: offset_of!(FILE_RENAME_INFORMATION, RootDirectory),
        length_at: offset_of!(FILE_RENAME_INFORMATION, FileNameLength),
        name_at: offset_of!(FILE_RENAME_INFORMATION, FileName),
    };
    const LINK: Self = Self {
        folder_at: offset_of!(FILE_LINK_INFORMATION, RootDirectory),
        length_at: offset_of!(FILE_LINK_INFORMATION, FileNameLength),
        name_at: offset_of!(FILE_LINK_INFORMATION, FileName),
    };

    fn filled(&self, flags: u32, folder: HANDLE, name: &[u16]) -> Vec<u64> {
        let name: Vec<u8> = name.iter().copied().flat_map(u16::to_ne_bytes).collect();
        // One unit more than the name, which nobody counts. `u64`s for the handle's sake.
        let mut information = vec![0u64; (self.name_at + name.len() + 2).div_ceil(8)];
        let mut put = |at: usize, bytes: &[u8]| {
            // SAFETY: the vector was made long enough for the last of these, and any byte is
            // part of a `u64`.
            unsafe { information.as_mut_ptr().cast::<u8>().add(at).copy_from_nonoverlapping(bytes.as_ptr(), bytes.len()) };
        };
        put(0, &flags.to_ne_bytes());
        put(self.folder_at, &(folder as usize).to_ne_bytes());
        put(self.length_at, &(name.len() as u32).to_ne_bytes());
        put(self.name_at, &name);
        information
    }
}

/// Gives `thing` the name `name` in `folder`: another one, or one more, as `class` says.
fn name_in(thing: &OwnedHandle, kind: &InformationWithName, flags: u32, folder: &HeldFolder, name: &OsStr, class: i32) -> Result<(), NTSTATUS> {
    let name: Vec<u16> = name.encode_wide().collect();
    let done = set_information(thing, &kind.filled(flags, folder.0.as_raw_handle(), &name), class);
    // "For network operations, this value [the folder] MUST always be zero" ([MS-FSCC]
    // 2.4.42.2), and whether the system sees to that itself is not written anywhere. The
    // folder's path is asked of its handle, and it is held, so that is where it is.
    if done == Err(STATUS_INVALID_PARAMETER) && let Some(path) = path_of(&folder.0) {
        return set_information(thing, &kind.filled(flags, null_mut(), &[&path[..], &[u16::from(b'\\')], &name].concat()), class);
    }
    done
}

/// As the functions of `Nt` want it: with `\??\` in front.
fn path_of(folder: &OwnedHandle) -> Option<Vec<u16>> {
    let mut path = vec![0u16; HeldFolder::LONGEST_PATH + 1];
    // SAFETY: there is as much room as is said, and the handle is open.
    let length = unsafe { GetFinalPathNameByHandleW(folder.as_raw_handle(), path.as_mut_ptr(), path.len() as u32, 0) } as usize;
    if length == 0 || length >= path.len() || path[..4] != *r"\\?\".encode_utf16().collect::<Vec<u16>>() {
        return None;
    }
    path.truncate(length);
    path[1] = u16::from(b'?');
    Some(path)
}

fn set_information(thing: &OwnedHandle, information: &[u64], class: i32) -> Result<(), NTSTATUS> {
    let mut said = IO_STATUS_BLOCK::default();
    // SAFETY: `information` was made for one of these classes and has that many bytes, and
    // the handle is open and synchronous.
    let status = unsafe { NtSetInformationFile(thing.as_raw_handle(), &mut said, information.as_ptr().cast::<c_void>(), (information.len() * 8) as u32, class) };
    if status < 0 { Err(status) } else { Ok(()) }
}

/// `thing` was opened for deleting. Its name is free when this returns, where the file
/// system can do that while others have it open; else when the last of them lets go.
fn remove_what_is_open(thing: &OwnedHandle) -> io::Result<()> {
    let set = |class, information: *const c_void, size: usize| {
        // SAFETY: `information` is of the class it is called and has that size, and the
        // handle is open.
        if unsafe { SetFileInformationByHandle(thing.as_raw_handle(), class, information, size as u32) } == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    };
    let flags = FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE;
    let as_on_unix = FILE_DISPOSITION_INFO_EX { Flags: flags };
    let Err(error) = set(FileDispositionInfoEx, (&raw const as_on_unix).cast(), size_of::<FILE_DISPOSITION_INFO_EX>()) else { return Ok(()) };
    if error.kind() == io::ErrorKind::DirectoryNotEmpty {
        return Err(error);
    }

    let attributes = information_of(thing)?.dwFileAttributes;
    if attributes & FILE_ATTRIBUTE_READONLY != 0 {
        // Works only if it was opened for that; then the next says why not.
        let without = FILE_BASIC_INFO { FileAttributes: (attributes & !FILE_ATTRIBUTE_READONLY).max(FILE_ATTRIBUTE_NORMAL), ..Default::default() };
        let _ = set(FileBasicInfo, (&raw const without).cast(), size_of::<FILE_BASIC_INFO>());
    }
    let removed = FILE_DISPOSITION_INFO { DeleteFile: 1 };
    set(FileDispositionInfo, (&raw const removed).cast(), size_of::<FILE_DISPOSITION_INFO>())
}

// ---- symbolic links ------------------------------------------------------------------------

/// `REPARSE_DATA_BUFFER` for a symbolic link: a tag, the length of what follows eight
/// bytes in, four offsets and lengths of names, flags, and the names.
fn link_data(target: &Path) -> io::Result<Vec<u8>> {
    let units: Vec<u8> = target.as_os_str().encode_wide().map(|unit| if unit == u16::from(b'/') { u16::from(b'\\') } else { unit }).flat_map(u16::to_le_bytes).collect();
    let too_long = |_| io::Error::from(io::ErrorKind::InvalidFilename);
    let name_length = u16::try_from(units.len()).map_err(too_long)?;
    let data_length = u16::try_from(12 + 2 * units.len()).map_err(too_long)?;
    let flags = if target.has_root() || target.is_absolute() { 0 } else { SYMLINK_FLAG_RELATIVE };

    let mut data = IO_REPARSE_TAG_SYMLINK.to_le_bytes().to_vec();
    for number in [data_length, 0, 0, name_length, name_length, name_length] {
        data.extend(number.to_le_bytes());
    }
    data.extend(flags.to_le_bytes());
    // What it leads to, and what is shown for it.
    data.extend(&units);
    data.extend(&units);
    Ok(data)
}

/// The path in such a buffer. A junction's is absolute, and begins with `\??\`.
fn target_in(data: &[u8]) -> Option<PathBuf> {
    let short = |at: usize| Some(usize::from(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?)));
    let names_at = match u32::from_le_bytes(data.get(..4)?.try_into().ok()?) {
        IO_REPARSE_TAG_SYMLINK => 20,
        IO_REPARSE_TAG_MOUNT_POINT => 16,
        _ => return None,
    };
    let start = names_at + short(8)?;
    let units: Vec<u16> = data.get(start..start + short(10)?)?.chunks_exact(2).map(|unit| u16::from_le_bytes([unit[0], unit[1]])).collect();
    Some(OsString::from_wide(&units).into())
}

/// `act` with the right to make symbolic links, if this account has it: an administrator's
/// is not in force until somebody asks for it, which is what `CreateSymbolicLinkW` does.
/// Without it `act` is tried all the same, since in Developer Mode nobody needs it.
fn with_the_privilege_to_make_links<T>(act: impl FnOnce() -> T) -> T {
    /// This thread is itself again when it is dropped.
    #[derive(Debug)]
    struct Impersonation;

    impl Drop for Impersonation {
        fn drop(&mut self) {
            // SAFETY: it takes nothing. If it fails the thread keeps a right that its
            // process has anyway.
            unsafe { RevertToSelf() };
        }
    }

    // SAFETY: it takes a number.
    if unsafe { ImpersonateSelf(SecurityImpersonation) } == 0 {
        return act();
    }
    let _impersonation = Impersonation;

    let privilege: Vec<u16> = "SeCreateSymbolicLinkPrivilege\0".encode_utf16().collect();
    let (mut token, mut luid): (HANDLE, LUID) = (null_mut(), LUID::default());
    // SAFETY: what is pointed to outlives each call, `privilege` ends in a zero, and the
    // token is closed once and only if it was opened.
    unsafe {
        if OpenThreadToken(GetCurrentThread(), TOKEN_QUERY | TOKEN_ADJUST_PRIVILEGES, 0, &mut token) != 0 {
            if LookupPrivilegeValueW(null(), privilege.as_ptr(), &mut luid) != 0 {
                let wanted = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }] };
                AdjustTokenPrivileges(token, 0, &wanted, 0, null_mut(), null_mut());
            }
            CloseHandle(token);
        }
    }
    act()
}

/// Puts the staged archive in the place of one that is there, which keeps "the creation
/// time", its permissions and its named streams (0008 §5). `aside`: what the old one is
/// called until then, and afterwards if it goes wrong.
pub(crate) fn replace_file(replaced: &Path, with: &Path, aside: Option<&Path>) -> io::Result<()> {
    use windows_sys::Win32::Storage::FileSystem::ReplaceFileW;

    let ended = |path: &Path| std::path::absolute(path).map(|path| path.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>());
    let (replaced, with, aside) = (ended(replaced)?, ended(with)?, aside.map(ended).transpose()?);
    // SAFETY: each path ends in a zero and outlives the call.
    if unsafe { ReplaceFileW(replaced.as_ptr(), with.as_ptr(), aside.as_ref().map_or(null(), |aside| aside.as_ptr()), 0, null(), null()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
