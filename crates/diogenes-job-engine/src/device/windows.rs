//! Windows: the volume that a path is on, and the disk behind it.

use std::mem::size_of;
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::fs::OpenOptionsExt as _;
use std::os::windows::io::AsRawHandle as _;
use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Storage::FileSystem::{
    BusTypeMmc, BusTypeSd, BusTypeUsb, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDiskFreeSpaceExW, GetDriveTypeW, GetVolumeInformationW, GetVolumeNameForVolumeMountPointW, GetVolumePathNameW,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{
    DEVICE_SEEK_PENALTY_DESCRIPTOR, IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_ID,
    STORAGE_PROPERTY_QUERY, StorageDeviceProperty, StorageDeviceSeekPenaltyProperty,
};
use windows_sys::Win32::System::WindowsProgramming::{DRIVE_CDROM, DRIVE_FIXED, DRIVE_RAMDISK, DRIVE_REMOTE, DRIVE_REMOVABLE};

use super::{JobDeviceReport, answer};
use crate::JobDeviceAnswer::{self, No, Unknown, Yes};
use crate::JobDeviceFacts;

pub(super) fn report(path: &Path) -> JobDeviceReport {
    // The next function takes the nearest folder that exists for an answer.
    let Ok(path) = std::path::absolute(path).and_then(|path| path.metadata().map(|_| path)) else { return JobDeviceReport::default() };
    let units: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut mounted_at = vec![0u16; units.len().max(260) + 1];
    // SAFETY: `units` ends in a zero, and `mounted_at` has as much room as is said.
    if unsafe { GetVolumePathNameW(units.as_ptr(), mounted_at.as_mut_ptr(), mounted_at.len() as u32) } == 0 {
        return JobDeviceReport::default();
    }

    let mut free = 0;
    // SAFETY: the path ends in a zero, and the unwanted answers may be null.
    let has_free = unsafe { GetDiskFreeSpaceExW(units.as_ptr(), &mut free, null_mut(), null_mut()) } != 0;
    let (mut serial, mut name) = (0, [0u16; 32]);
    // SAFETY: the path ends in a zero and `name` has as much room as is said.
    let has_name = unsafe {
        GetVolumeInformationW(mounted_at.as_ptr(), null_mut(), 0, &mut serial, null_mut(), null_mut(), name.as_mut_ptr(), name.len() as u32)
    } != 0;
    // SAFETY: the path ends in a zero.
    let kind = unsafe { GetDriveTypeW(mounted_at.as_ptr()) };
    let remote = match kind {
        DRIVE_REMOTE => Yes,
        DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_CDROM | DRIVE_RAMDISK => No,
        _ => Unknown,
    };
    let disk = if remote == No { ask_the_disk(&mounted_at) } else { AnsweredDisk::default() };
    JobDeviceReport {
        facts: JobDeviceFacts { seek_penalty: if kind == DRIVE_RAMDISK { No } else { disk.seek_penalty }, remote, atomic_no_replace: Unknown },
        removable: match (kind, disk.is_on_a_cable) {
            (DRIVE_REMOVABLE | DRIVE_CDROM, _) => Yes,
            (DRIVE_FIXED, is_on_a_cable) => is_on_a_cable,
            _ => Unknown,
        },
        file_system: has_name.then(|| String::from_utf16_lossy(&name[..name.iter().position(|unit| *unit == 0).unwrap_or(name.len())])),
        free_bytes: has_free.then_some(free),
        volume: has_name.then_some(serial.into()),
    }
}

#[derive(Debug, Default)]
struct AnsweredDisk {
    seek_penalty: JobDeviceAnswer,
    is_on_a_cable: JobDeviceAnswer,
}

/// Opened without asking for any access, which any account may.
fn ask_the_disk(mounted_at: &[u16]) -> AnsweredDisk {
    let mut volume = [0u16; 64];
    // SAFETY: the path ends in a zero and in a backslash, as it was given, and there is
    // room for the 50 units that such a name has.
    if unsafe { GetVolumeNameForVolumeMountPointW(mounted_at.as_ptr(), volume.as_mut_ptr(), volume.len() as u32) } == 0 {
        return AnsweredDisk::default();
    }
    let name = String::from_utf16_lossy(&volume);
    // With the backslash at the end it would be the volume's root folder.
    let name = name.trim_end_matches('\0').trim_end_matches('\\');
    let Ok(volume) = std::fs::OpenOptions::new().access_mode(0).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).open(name) else {
        return AnsweredDisk::default();
    };
    let ask = |property: STORAGE_PROPERTY_ID, answer: *mut core::ffi::c_void, size: usize| {
        let query = STORAGE_PROPERTY_QUERY { PropertyId: property, QueryType: PropertyStandardQuery, AdditionalParameters: [0] };
        let mut returned = 0;
        // SAFETY: the query and the room for the answer are of the sizes that are said, and
        // the handle is open and synchronous.
        let done = unsafe {
            DeviceIoControl(volume.as_raw_handle(), IOCTL_STORAGE_QUERY_PROPERTY, (&raw const query).cast(), size_of::<STORAGE_PROPERTY_QUERY>() as u32, answer, size as u32, &mut returned, null_mut())
        };
        done != 0 && returned as usize >= size
    };

    let mut penalty = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
    let said_penalty = ask(StorageDeviceSeekPenaltyProperty, (&raw mut penalty).cast(), size_of::<DEVICE_SEEK_PENALTY_DESCRIPTOR>());
    let mut device = STORAGE_DEVICE_DESCRIPTOR::default();
    let said_device = ask(StorageDeviceProperty, (&raw mut device).cast(), size_of::<STORAGE_DEVICE_DESCRIPTOR>());
    AnsweredDisk {
        seek_penalty: if said_penalty { answer(penalty.IncursSeekPenalty != 0) } else { Unknown },
        is_on_a_cable: if said_device { answer([BusTypeUsb, BusTypeSd, BusTypeMmc].contains(&device.BusType)) } else { Unknown },
    }
}
