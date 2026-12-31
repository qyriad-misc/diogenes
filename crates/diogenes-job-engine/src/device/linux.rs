//! Linux: the mount table and what the kernel says of block devices in `/sys`.

use std::fs::read_to_string;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, CWD, StatVfs, StatxFlags, major, minor};

use super::{JobDeviceReport, answer};
use crate::JobDeviceAnswer::{self, No, Unknown, Yes};
use crate::JobDeviceFacts;

pub(super) fn report(path: &Path) -> JobDeviceReport {
    report_by(path, "/proc/self/mountinfo")
}

fn report_by(path: &Path, mount_table: &str) -> JobDeviceReport {
    let mut report = JobDeviceReport::default();
    let space = report.read("the free space", rustix::fs::statvfs(path).map_err(Into::into));
    (report.free_bytes, report.free_files) = space.map(|space| free_of(&space)).unwrap_or_default();
    report.volume = report.read("the number of the volume", path.metadata()).map(|metadata| metadata.dev());
    let table = report.read("the table of what is mounted", read_to_string(mount_table)).unwrap_or_default();
    let volume = report.volume;
    let Some(mount) = mount_of(path, volume, &table, &mut report) else {
        if report.not_read.is_empty() {
            report.not_read.push(format!("the file system: “{mount_table}” does not have the one that this is on"));
        }
        return report;
    };

    let disk = mount.disk(Path::new("/sys/dev/block"), &mut report);
    let in_memory = matches!(mount.file_system, "tmpfs" | "ramfs");
    report.facts = JobDeviceFacts {
        seek_penalty: if in_memory { No } else { disk.as_deref().map_or(Unknown, |disk| seek_penalty(disk, 0, &mut report)) },
        remote: is_remote(mount.file_system),
        atomic_no_replace: Unknown,
    };
    report.removable = if in_memory { No } else { disk.as_deref().map_or(Unknown, |disk| is_removable(disk, &mut report)) };
    report.file_system = Some(mount.file_system.to_owned());
    report
}

/// What the kernel says in a file of `/sys`; nothing if it has no such file, as of a disk that is no disk.
fn said_in(file: &Path, report: &mut JobDeviceReport) -> String {
    is_there(file, read_to_string(file), report).unwrap_or_default()
}

/// `None` if there is none, and also if it cannot be looked at, which is put down.
fn is_there<T>(file: &Path, looked: io::Result<T>, report: &mut JobDeviceReport) -> Option<T> {
    match looked {
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => None,
        looked => report.read(&format!("“{}”", file.display()), looked),
    }
}

/// Bytes, and files. A file system that does not count something says that there is none of it at all,
/// and so none free: btrfs and FAT of their files, a tmpfs without a limit of either, and one that
/// a program serves which does not say.
fn free_of(space: &StatVfs) -> (Option<u64>, Option<u64>) {
    let free_bytes = (space.f_blocks > 0).then(|| space.f_bavail.saturating_mul(space.f_frsize));
    (free_bytes, (space.f_files > 0).then_some(space.f_favail))
}

/// One line of `/proc/self/mountinfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Mount<'t> {
    id: u64,
    device: (u32, u32),
    file_system: &'t str,
    source: &'t str,
}

impl<'t> Mount<'t> {
    /// `36 35 98:0 /mnt1 /mnt2 rw,noatime master:1 - ext3 /dev/root rw,errors=continue`
    /// (proc_pid_mountinfo(5)).
    fn of_line(line: &'t str) -> Option<Self> {
        let (before, after) = line.split_once(" - ")?;
        let mut before = before.split(' ');
        let id = before.next()?.parse().ok()?;
        let (major, minor) = before.nth(1)?.split_once(':')?;
        let mut after = after.split(' ');
        Some(Self { id, device: (major.parse().ok()?, minor.parse().ok()?), file_system: after.next()?, source: after.next().unwrap_or_default() })
    }

    /// Where `/sys` describes the disk that this is on.
    fn disk(&self, by_number: &Path, report: &mut JobDeviceReport) -> Option<PathBuf> {
        let (major, minor) = match self.device {
            // btrfs and others that may be on several disks have a number that is no
            // disk's. The source is one of them.
            (0, _) if self.source.starts_with("/dev/") => {
                use std::os::unix::fs::FileTypeExt as _;
                let source = Path::new(self.source);
                let device = is_there(source, source.metadata(), report).filter(|metadata| metadata.file_type().is_block_device())?;
                (major(device.rdev()), minor(device.rdev()))
            }
            device => device,
        };
        let block = by_number.join(format!("{major}:{minor}"));
        let block = is_there(&block, block.canonicalize(), report)?;
        // A partition lies in its disk's folder.
        if block.join("partition").exists() { block.parent().map(Path::to_owned) } else { Some(block) }
    }
}

/// By the mount's own number (Linux 5.8), since btrfs gives its files a device that is in
/// no table; or by the device.
fn mount_of<'t>(path: &Path, device: Option<u64>, table: &'t str, report: &mut JobDeviceReport) -> Option<Mount<'t>> {
    let asked = rustix::fs::statx(CWD, path, AtFlags::empty(), StatxFlags::MNT_ID).map_err(Into::into);
    let id = report.read("the number of the mount", asked).filter(|answer| answer.stx_mask & StatxFlags::MNT_ID.bits() != 0).map(|answer| answer.stx_mnt_id);
    let mounts = || table.lines().filter_map(Mount::of_line);
    match id {
        Some(id) => mounts().find(|mount| mount.id == id),
        None => mounts().find(|mount| device.is_some_and(|device| mount.device == (major(device), minor(device)))),
    }
}

/// `disk` is a folder of `/sys/devices`.
///
/// The kernel says "rotational" of every disk that did not say it is not, so 0 can be
/// believed and 1 less so. A virtual disk's 1 says nothing at all of what is behind it.
fn seek_penalty(disk: &Path, depth: u32, report: &mut JobDeviceReport) -> JobDeviceAnswer {
    // What an encrypted or a logical volume is made of.
    let slaves = disk.join("slaves");
    let slaves = is_there(&slaves, std::fs::read_dir(&slaves).and_then(Iterator::collect::<io::Result<Vec<_>>>), report).unwrap_or_default();
    let below: Vec<PathBuf> = slaves.iter().filter_map(|slave| is_there(&slave.path(), slave.path().canonicalize(), report)).collect();
    if !below.is_empty() && depth < 8 {
        let answers: Vec<JobDeviceAnswer> = below.iter().map(|disk| seek_penalty(&whole(disk), depth + 1, report)).collect();
        return [Yes, Unknown].into_iter().find(|answer| answers.contains(answer)).unwrap_or(No);
    }
    match said_in(&disk.join("queue/rotational"), report).trim() {
        "0" => No,
        "1" if !is_virtual(disk, report) => Yes,
        _ => Unknown,
    }
}

/// A machine that is itself in a machine has a disk that is a file, or anything.
fn is_virtual(disk: &Path, report: &mut JobDeviceReport) -> bool {
    let on_a_virtual_bus = disk.components().any(|component| {
        let name = component.as_os_str().as_encoded_bytes();
        [&b"virtio"[..], b"vbd-", b"loop", b"nbd", b"VMBUS"].iter().any(|bus| name.starts_with(bus))
    });
    // What a SCSI disk says of itself.
    let said = ["device/vendor", "device/model"].map(|file| said_in(&disk.join(file), report)).concat();
    on_a_virtual_bus || ["Msft", "VMware", "QEMU", "VBOX", "Virtual"].iter().any(|maker| said.contains(maker))
}

fn whole(block: &Path) -> PathBuf {
    match block.parent() {
        Some(disk) if block.join("partition").exists() => disk.to_owned(),
        _ => block.to_owned(),
    }
}

/// The kernel's flag is about the medium: a card in its reader has it, and a hard disk on
/// a cable has not. So how it is connected counts too.
fn is_removable(disk: &Path, report: &mut JobDeviceReport) -> JobDeviceAnswer {
    let is_on_a_cable = disk.components().any(|component| component.as_os_str().as_encoded_bytes().starts_with(b"usb"));
    match said_in(&disk.join("removable"), report).trim() {
        "1" => Yes,
        "0" => answer(is_on_a_cable),
        _ => Unknown,
    }
}

/// By the name of the file system, which is all there is to go by.
fn is_remote(file_system: &str) -> JobDeviceAnswer {
    match file_system {
        "nfs" | "nfs4" | "cifs" | "smb3" | "smbfs" | "ncpfs" | "ceph" | "afs" | "coda" | "fuse.sshfs" | "fuse.curlftpfs" | "fuse.davfs" | "fuse.glusterfs" | "fuse.rclone"
        | "fuse.s3fs" | "davfs" => Yes,
        // ntfs-3g, exfat-fuse: a disk.
        "fuseblk" => No,
        // A program answers, and where it has it from only it knows: what GNOME mounts, a
        // document portal, a host's folder in a virtual machine.
        other if other.starts_with("fuse") || matches!(other, "9p" | "virtiofs" | "vboxsf" | "vmhgfs") => Unknown,
        _ => No,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "\
22 28 0:21 / /proc rw,nosuid shared:12 - proc proc rw
28 1 254:0 / / rw,relatime shared:1 - ext4 /dev/vda rw
40 28 0:35 /@home /home rw,relatime shared:20 - btrfs /dev/sda2 rw,subvol=/@home
41 28 0:50 / /mnt/a\\040share rw - cifs //server/share rw
42 28 0:51 / /mnt/ssh rw - fuse.sshfs me@there: rw
a line that is none
";

    #[test]
    fn a_line_of_the_mount_table_is_read() {
        let mounts: Vec<Mount<'_>> = TABLE.lines().filter_map(Mount::of_line).collect();
        assert_eq!(mounts.len(), 5);
        assert_eq!(mounts[2], Mount { id: 40, device: (0, 35), file_system: "btrfs", source: "/dev/sda2" });
        let remote: Vec<JobDeviceAnswer> = mounts.iter().map(|mount| is_remote(mount.file_system)).collect();
        assert_eq!(remote, [No, No, No, Yes, Yes]);
        assert_eq!(["fuse.portal", "9p", "fuseblk"].map(is_remote), [Unknown, Unknown, No]);
    }

    /// Disks as `/sys` has them, in a folder of our own.
    #[test]
    fn what_a_disk_is_follows_from_what_it_is_made_of() {
        let sys = std::env::temp_dir().join(format!("diogenes-sys-{}", std::process::id()));
        let disk = |path: &str, rotational: &str, removable: &str| {
            let disk = sys.join(path);
            std::fs::create_dir_all(disk.join("queue")).unwrap();
            std::fs::write(disk.join("queue/rotational"), rotational).unwrap();
            std::fs::write(disk.join("removable"), removable).unwrap();
            disk
        };
        let made_of = |disk: &Path, parts: &[&Path]| {
            std::fs::create_dir_all(disk.join("slaves")).unwrap();
            for (number, part) in parts.iter().enumerate() {
                std::os::unix::fs::symlink(part, disk.join("slaves").join(number.to_string())).unwrap();
            }
        };
        let nvme = disk("pci0/nvme/nvme0n1", "0\n", "0\n");
        let partition = nvme.join("nvme0n1p2");
        std::fs::create_dir_all(&partition).unwrap();
        std::fs::write(partition.join("partition"), "2\n").unwrap();
        let spinning = disk("pci0/ata1/host0/block/sda", "1\n", "0\n");
        let on_a_cable = disk("pci0/usb2/2-1/host6/block/sdb", "1\n", "0\n");
        let card = disk("pci0/usb1/1-2/host7/block/sdc", "1\n", "1\n");
        let in_a_machine = disk("pci0/virtio1/block/vda", "1\n", "0\n");
        let in_another = disk("pci0/host2/block/sdd", "1\n", "0\n");
        let (encrypted, mixed, on_virtual) = (disk("virtual/block/dm-0", "1\n", "0\n"), disk("virtual/block/dm-1", "0\n", "0\n"), disk("virtual/block/dm-2", "1\n", "0\n"));
        made_of(&encrypted, &[&partition]);
        made_of(&mixed, &[&encrypted, &spinning]);
        made_of(&on_virtual, &[&in_a_machine]);

        std::fs::create_dir(in_another.join("device")).unwrap();
        std::fs::write(in_another.join("device/model"), "Virtual Disk    \n").unwrap();

        let mut report = JobDeviceReport::default();
        let penalties = [&nvme, &spinning, &on_a_cable, &in_a_machine, &in_another, &encrypted, &mixed, &on_virtual, &sys].map(|disk| seek_penalty(disk, 0, &mut report));
        assert_eq!(penalties, [No, Yes, Yes, Unknown, Unknown, No, Yes, Unknown, Unknown]);
        assert_eq!([&nvme, &on_a_cable, &card, &sys].map(|disk| is_removable(disk, &mut report)), [No, Yes, Yes, Unknown]);

        // By its number, from a partition to its disk.
        let by_number = sys.join("dev");
        std::fs::create_dir(&by_number).unwrap();
        std::os::unix::fs::symlink(&partition, by_number.join("259:2")).unwrap();
        let mount = Mount { id: 1, device: (259, 2), file_system: "ext4", source: "/dev/nvme0n1p2" };
        assert_eq!(mount.disk(&by_number, &mut report).unwrap(), nvme.canonicalize().unwrap());
        assert_eq!(Mount { device: (0, 9), source: "none", ..mount }.disk(&by_number, &mut report), None);
        assert_eq!(report.not_read, [""; 0], "that something is not said is no refusal");

        // A file that is there and cannot be read: it is a folder.
        std::fs::remove_file(spinning.join("queue/rotational")).unwrap();
        std::fs::create_dir(spinning.join("queue/rotational")).unwrap();
        assert_eq!(seek_penalty(&spinning, 0, &mut report), Unknown);
        assert!(matches!(&report.not_read[..], [only] if only.contains("sda/queue/rotational")), "{report:?}");
        std::fs::remove_dir_all(&sys).unwrap();
    }

    /// 0036 §3: what is not counted is not known, and not used up.
    #[test]
    fn what_a_file_system_does_not_count_is_not_known() {
        let some = rustix::fs::statvfs("/").unwrap();
        let of = |f_blocks, f_bavail, f_files, f_favail| free_of(&StatVfs { f_frsize: 4096, f_blocks, f_bavail, f_files, f_favail, ..some });
        assert_eq!(of(100, 10, 7, 3), (Some(40_960), Some(3)));
        assert_eq!(of(100, 0, 7, 0), (Some(0), Some(0)), "full");
        assert_eq!(of(100, 10, 0, 0), (Some(40_960), None), "btrfs");
        assert_eq!(of(0, 0, 0, 0), (None, None), "a tmpfs without a limit");
        assert_eq!(of(u64::MAX, u64::MAX, 1, 1), (Some(u64::MAX), Some(1)));
    }

    #[test]
    fn this_machine_says_something() {
        let memory = report(Path::new("/dev/shm"));
        assert_eq!((memory.facts.seek_penalty, memory.facts.remote, memory.file_system.as_deref()), (No, No, Some("tmpfs")));
        let here = report(&std::env::temp_dir());
        assert!(here.free_bytes.is_some_and(|free| free > 0) && here.volume.is_some() && here.file_system.is_some(), "{here:?}");
        assert_ne!(here.volume, memory.volume);
        // Of the disk that is here it is not known whether it refuses something.
        assert_eq!(memory.not_read, [""; 0]);

        let nowhere = report(Path::new("/not there"));
        assert_eq!(JobDeviceReport { not_read: Vec::new(), ..nowhere.clone() }, JobDeviceReport::default());
        assert_eq!(nowhere.not_read.len(), 3, "the space, the volume and the mount: {nowhere:?}");
        let without_a_table = report_by(Path::new("/dev/shm"), "/not there");
        assert!(matches!(&without_a_table.not_read[..], [only] if only.starts_with("the table of what is mounted: ")), "{without_a_table:?}");
        assert_eq!((without_a_table.free_bytes.is_some(), without_a_table.facts), (memory.free_bytes.is_some(), JobDeviceFacts::default()), "the rest is known");
        let in_no_line = report_by(Path::new("/dev/shm"), "/dev/null");
        assert!(matches!(&in_no_line.not_read[..], [only] if only.starts_with("the file system: ")), "{in_no_line:?}");
    }
}
