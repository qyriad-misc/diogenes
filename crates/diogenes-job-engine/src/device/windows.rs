//! Windows: the volume that a path is on, and the disk behind it.

use std::fs::File;
use std::io;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::fs::OpenOptionsExt as _;
use std::os::windows::io::AsRawHandle as _;
use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{ERROR_INVALID_FUNCTION, ERROR_NOT_SUPPORTED};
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
    let mut report = JobDeviceReport::default();
    let Some(path) = report.read("what is there", std::path::absolute(path).and_then(|path| path.metadata().map(|_| path))) else { return report };
    let units: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut mounted_at = vec![0u16; units.len().max(260) + 1];
    // SAFETY: `units` ends in a zero, and `mounted_at` has as much room as is said.
    if unsafe { GetVolumePathNameW(units.as_ptr(), mounted_at.as_mut_ptr(), mounted_at.len() as u32) } == 0 {
        report.read::<()>("where its volume is mounted", Err(io::Error::last_os_error()));
        return report;
    }

    let mut free = 0;
    // SAFETY: the path ends in a zero, and the unwanted answers may be null.
    let has_free = unsafe { GetDiskFreeSpaceExW(units.as_ptr(), &mut free, null_mut(), null_mut()) } != 0;
    let has_free = report.read("the free space", if has_free { Ok(()) } else { Err(io::Error::last_os_error()) }).is_some();
    let (mut serial, mut name) = (0, [0u16; 32]);
    // SAFETY: the path ends in a zero and `name` has as much room as is said.
    let has_name = unsafe {
        GetVolumeInformationW(mounted_at.as_ptr(), null_mut(), 0, &mut serial, null_mut(), null_mut(), name.as_mut_ptr(), name.len() as u32)
    } != 0;
    let has_name = report.read("the file system", if has_name { Ok(()) } else { Err(io::Error::last_os_error()) }).is_some();
    // SAFETY: the path ends in a zero.
    let kind = unsafe { GetDriveTypeW(mounted_at.as_ptr()) };
    let remote = match kind {
        DRIVE_REMOTE => Yes,
        DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_CDROM | DRIVE_RAMDISK => No,
        _ => Unknown,
    };
    let disk = if remote == No { ask_the_disk(&mounted_at, &mut report) } else { AnsweredDisk::default() };
    JobDeviceReport {
        facts: JobDeviceFacts { seek_penalty: if kind == DRIVE_RAMDISK { No } else { disk.seek_penalty }, remote, atomic_no_replace: Unknown },
        removable: match (kind, disk.is_on_a_cable) {
            (DRIVE_REMOVABLE | DRIVE_CDROM, _) => Yes,
            (DRIVE_FIXED, is_on_a_cable) => is_on_a_cable,
            _ => Unknown,
        },
        file_system: has_name.then(|| String::from_utf16_lossy(&name[..name.iter().position(|unit| *unit == 0).unwrap_or(name.len())])),
        free_bytes: has_free.then_some(free),
        // NTFS has a limit of 2³² of them, and nobody says how many there are.
        free_files: None,
        volume: has_name.then_some(serial.into()),
        not_read: report.not_read,
    }
}

#[derive(Debug, Default)]
struct AnsweredDisk {
    seek_penalty: JobDeviceAnswer,
    is_on_a_cable: JobDeviceAnswer,
}

fn ask_the_disk(mounted_at: &[u16], report: &mut JobDeviceReport) -> AnsweredDisk {
    let Some(volume) = report.read("the disk", open_volume(mounted_at)) else { return AnsweredDisk::default() };
    let penalty: Option<DEVICE_SEEK_PENALTY_DESCRIPTOR> = answered("whether the disk seeks", ask(&volume, StorageDeviceSeekPenaltyProperty), report);
    let device: Option<STORAGE_DEVICE_DESCRIPTOR> = answered("how the disk is connected", ask(&volume, StorageDeviceProperty), report);
    AnsweredDisk {
        seek_penalty: penalty.map_or(Unknown, |penalty| answer(penalty.IncursSeekPenalty != 0)),
        is_on_a_cable: device.map_or(Unknown, |device| answer([BusTypeUsb, BusTypeSd, BusTypeMmc].contains(&device.BusType))),
    }
}

/// A driver that does not know the question has refused nothing: it has nothing to say.
fn answered<T>(what: &str, answer: io::Result<T>, report: &mut JobDeviceReport) -> Option<T> {
    match answer {
        Err(error) if [ERROR_INVALID_FUNCTION, ERROR_NOT_SUPPORTED].iter().any(|known| error.raw_os_error() == Some(*known as i32)) => None,
        answer => report.read(what, answer),
    }
}

/// Without asking for any access, which any account may.
fn open_volume(mounted_at: &[u16]) -> io::Result<File> {
    let mut volume = [0u16; 64];
    // SAFETY: the path ends in a zero and in a backslash, as it was given, and there is
    // room for the 50 units that such a name has.
    if unsafe { GetVolumeNameForVolumeMountPointW(mounted_at.as_ptr(), volume.as_mut_ptr(), volume.len() as u32) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let name = String::from_utf16_lossy(&volume);
    // With the backslash at the end it would be the volume's root folder.
    let name = name.trim_end_matches('\0').trim_end_matches('\\');
    std::fs::OpenOptions::new().access_mode(0).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).open(name)
}

/// `T` is the structure that `property` is answered with, and is made of numbers alone.
fn ask<T: Default>(volume: &File, property: STORAGE_PROPERTY_ID) -> io::Result<T> {
    let query = STORAGE_PROPERTY_QUERY { PropertyId: property, QueryType: PropertyStandardQuery, AdditionalParameters: [0] };
    let (mut answer, mut returned) = (T::default(), 0);
    // SAFETY: the query and the room for the answer are of the sizes that are said, and the
    // handle is open and synchronous.
    let done = unsafe {
        DeviceIoControl(
            volume.as_raw_handle(),
            IOCTL_STORAGE_QUERY_PROPERTY,
            (&raw const query).cast(),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            (&raw mut answer).cast(),
            size_of::<T>() as u32,
            &mut returned,
            null_mut(),
        )
    };
    match done {
        0 => Err(io::Error::last_os_error()),
        _ if (returned as usize) < size_of::<T>() => Err(io::ErrorKind::UnexpectedEof.into()),
        _ => Ok(answer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What it says is the machine's affair; that it says something, or why not, is for
    /// `docs/research/device-facts.md`.
    #[test]
    fn the_disk_here_is_asked() {
        use std::io::Write as _;

        let mounted_at: Vec<u16> = "C:\\\0".encode_utf16().collect();
        let volume = open_volume(&mounted_at);
        let said = volume.as_ref().map(|volume| {
            let penalty = ask::<DEVICE_SEEK_PENALTY_DESCRIPTOR>(volume, StorageDeviceSeekPenaltyProperty).map(|penalty| penalty.IncursSeekPenalty);
            let bus = ask::<STORAGE_DEVICE_DESCRIPTOR>(volume, StorageDeviceProperty).map(|device| device.BusType);
            (penalty, bus)
        });
        writeln!(io::stderr(), "observed: the disk of C: says of its seek penalty and its bus: {said:?}; so {:?}", report(Path::new("C:\\"))).unwrap();
        assert_eq!(report(Path::new("C:\\")).facts.remote, No);
        let nowhere = report(Path::new("C:\\not there"));
        assert_eq!(JobDeviceReport { not_read: Vec::new(), ..nowhere.clone() }, JobDeviceReport::default());
        assert_eq!(nowhere.not_read.len(), 1, "{nowhere:?}");
    }
}
