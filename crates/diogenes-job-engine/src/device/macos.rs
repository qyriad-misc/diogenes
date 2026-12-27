//! macOS: the mount, and what the registry of devices says of the disk behind it.

use std::ffi::{CStr, CString, c_char, c_void};
use std::io;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use super::{JobDeviceReport, answer};
use crate::JobDeviceAnswer::{self, No, Unknown, Yes};
use crate::JobDeviceFacts;

pub(super) fn report(path: &Path) -> JobDeviceReport {
    let mut report = JobDeviceReport::default();
    report.volume = report.read("the number of the volume", path.metadata()).map(|metadata| metadata.dev());
    let Some(mount) = report.read("the file system and its free space", mount_of(path)) else { return report };

    let text = |characters: &[c_char]| -> String {
        // SAFETY: the kernel ends both in a zero, within the array they were given in.
        unsafe { CStr::from_ptr(characters.as_ptr()) }.to_string_lossy().into_owned()
    };
    let is_local = mount.f_flags & libc::MNT_LOCAL as u32 != 0;
    let source = text(&mount.f_mntfromname);
    let disk = source.strip_prefix("/dev/").filter(|_| is_local).map(ask_the_registry).unwrap_or_default();
    JobDeviceReport {
        facts: JobDeviceFacts { seek_penalty: disk.seek_penalty, remote: answer(!is_local), atomic_no_replace: Unknown },
        removable: disk.removable,
        file_system: Some(text(&mount.f_fstypename)),
        // Whatever is counted is not nothing in all. `statvfs` would say the second in 32 bits.
        free_bytes: (mount.f_blocks > 0).then(|| mount.f_bavail.saturating_mul(mount.f_bsize.into())),
        free_files: (mount.f_files > 0).then_some(mount.f_ffree),
        ..report
    }
}

fn mount_of(path: &Path) -> io::Result<libc::statfs> {
    let path = CString::new(path.as_os_str().as_bytes())?;
    let mut mount = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: the path ends in a zero, and there is room for the answer, which is whole if
    // the call says that it succeeded.
    unsafe { if libc::statfs(path.as_ptr(), mount.as_mut_ptr()) == 0 { Ok(mount.assume_init()) } else { Err(io::Error::last_os_error()) } }
}

#[derive(Debug, Default)]
struct AnsweredDisk {
    seek_penalty: JobDeviceAnswer,
    removable: JobDeviceAnswer,
}

/// The few functions of IOKit and Core Foundation that it takes. `ioctl` could say it too
/// (`DKIOCISSOLIDSTATE`), but only to whoever may open the disk itself.
#[allow(non_upper_case_globals, reason = "the system's names")]
mod sys {
    use super::{c_char, c_void};

    pub(super) type CFTypeRef = *const c_void;
    pub(super) const kCFStringEncodingUTF8: u32 = 0x0800_0100;
    /// `kIORegistryIterateRecursively | kIORegistryIterateParents`.
    pub(super) const UPWARDS: u32 = 1 | 2;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        pub(super) fn CFRelease(object: CFTypeRef);
        pub(super) fn CFGetTypeID(object: CFTypeRef) -> usize;
        pub(super) fn CFDictionaryGetTypeID() -> usize;
        pub(super) fn CFStringGetTypeID() -> usize;
        pub(super) fn CFBooleanGetTypeID() -> usize;
        pub(super) fn CFBooleanGetValue(boolean: CFTypeRef) -> u8;
        pub(super) fn CFDictionaryGetValue(dictionary: CFTypeRef, key: *const c_void) -> CFTypeRef;
        pub(super) fn CFStringCreateWithCString(allocator: CFTypeRef, text: *const c_char, encoding: u32) -> CFTypeRef;
        pub(super) fn CFStringGetCString(string: CFTypeRef, buffer: *mut c_char, size: isize, encoding: u32) -> u8;
    }

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        pub(super) fn IOBSDNameMatching(port: u32, options: u32, name: *const c_char) -> CFTypeRef;
        pub(super) fn IOServiceGetMatchingService(port: u32, matching: CFTypeRef) -> u32;
        pub(super) fn IORegistryEntrySearchCFProperty(entry: u32, plane: *const c_char, key: CFTypeRef, allocator: CFTypeRef, options: u32) -> CFTypeRef;
        pub(super) fn IOObjectRelease(object: u32) -> i32;
    }
}

/// An object of Core Foundation's that is ours to release.
#[derive(Debug)]
struct OwnedCf(sys::CFTypeRef);

impl OwnedCf {
    fn new(object: sys::CFTypeRef) -> Option<Self> {
        (!object.is_null()).then_some(Self(object))
    }

    fn text(text: &CStr) -> Option<Self> {
        // SAFETY: the text ends in a zero, and null is the usual allocator.
        Self::new(unsafe { sys::CFStringCreateWithCString(std::ptr::null(), text.as_ptr(), sys::kCFStringEncodingUTF8) })
    }
}

impl Drop for OwnedCf {
    fn drop(&mut self) {
        // SAFETY: it is not null, and whoever made it left this one reference to us.
        unsafe { sys::CFRelease(self.0) };
    }
}

/// `bsd_name`: `disk3s1s1`, a volume or a snapshot of one, whose disk is somewhere above
/// it.
fn ask_the_registry(bsd_name: &str) -> AnsweredDisk {
    let Ok(bsd_name) = CString::new(bsd_name) else { return AnsweredDisk::default() };
    // SAFETY: the name ends in a zero, 0 is the default port, and the second call takes the
    // dictionary that the first one made, which it copes with being null.
    let service = unsafe {
        let matching = sys::IOBSDNameMatching(0, 0, bsd_name.as_ptr());
        if matching.is_null() { 0 } else { sys::IOServiceGetMatchingService(0, matching) }
    };
    if service == 0 {
        return AnsweredDisk::default();
    }
    let property = |key: &CStr| {
        let key = OwnedCf::text(key)?;
        // SAFETY: the service and the key are alive, and what is returned is ours.
        OwnedCf::new(unsafe { sys::IORegistryEntrySearchCFProperty(service, c"IOService".as_ptr(), key.0, std::ptr::null(), sys::UPWARDS) })
    };

    let medium = property(c"Device Characteristics").and_then(|characteristics| {
        let key = OwnedCf::text(c"Medium Type")?;
        let mut text = [0 as c_char; 64];
        // SAFETY: each object is asked for its kind before it is used as one. The value is
        // the dictionary's, which outlives this, and `text` has as much room as is said.
        let is_said = unsafe {
            sys::CFGetTypeID(characteristics.0) == sys::CFDictionaryGetTypeID() && {
                let value = sys::CFDictionaryGetValue(characteristics.0, key.0);
                !value.is_null()
                    && sys::CFGetTypeID(value) == sys::CFStringGetTypeID()
                    && sys::CFStringGetCString(value, text.as_mut_ptr(), text.len() as isize, sys::kCFStringEncodingUTF8) != 0
            }
        };
        // SAFETY: the call that says it wrote a string ends it in a zero.
        is_said.then(|| unsafe { CStr::from_ptr(text.as_ptr()) }.to_owned())
    });
    // SAFETY: as above.
    let is_true = |object: OwnedCf| unsafe { (sys::CFGetTypeID(object.0) == sys::CFBooleanGetTypeID()).then(|| sys::CFBooleanGetValue(object.0) != 0) };
    // Of the medium, and of the drive around it.
    let removable = [c"Removable", c"Ejectable"].map(|key| property(key).and_then(is_true));
    // SAFETY: it was given to us, and is not used again.
    unsafe { sys::IOObjectRelease(service) };

    AnsweredDisk {
        seek_penalty: match medium.as_deref().map(CStr::to_bytes) {
            Some(b"Solid State") => No,
            Some(b"Rotational") => Yes,
            _ => Unknown,
        },
        removable: match removable {
            [Some(true), _] | [_, Some(true)] => Yes,
            [Some(false), _] | [_, Some(false)] => No,
            [None, None] => Unknown,
        },
    }
}
