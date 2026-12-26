# What a device says about itself

As of 2026-12-26. What `diogenes-job-engine`'s `device/` asks, for the plan of 0008 §4, and how far each answer
can be believed. "Read" and "run" as in `commit-and-containment.md`. None of it is needed for a job to be right. A caller who knows
better overrides the plan (`JobPlanOverrides`) or the facts (`JobDestination::with_facts`).

| Fact | Linux | macOS | Windows |
|---|---|---|---|
| Seek penalty | `/sys/dev/block/<n>/queue/rotational`, of the disk or of all that a logical volume is made of; no, for tmpfs | IOKit: `Medium Type` in `Device Characteristics`, `Solid State` or `Rotational`, searched upwards from the volume | `IOCTL_STORAGE_QUERY_PROPERTY`, `StorageDeviceSeekPenaltyProperty`, on the volume opened for no access |
| Remote | the file system's name in `/proc/self/mountinfo` | `statfs`: `MNT_LOCAL` | `GetDriveTypeW` |
| Removable | `removable`, or `usb` on the way to the disk | `Removable`, `Ejectable` | `GetDriveTypeW`; bus USB, SD or MMC |
| File system | `mountinfo` | `statfs` | `GetVolumeInformationW` |
| Free space | `statvfs`, for this person | `statfs` | `GetDiskFreeSpaceExW`, for this person |
| Files that may still be made | `statvfs`, `f_favail` | `statfs`, `f_ffree` | not asked: no call says it |
| Same volume | `st_dev` | `st_dev` | serial number |
| Rename only if free; case; normalisation; `?` in names | tried, in the staging directory | tried | tried; characters are Windows' always |

Read: `Documentation/ABI/stable/sysfs-block`; proc_pid_mountinfo(5); `IOStorageDeviceCharacteristics.h` (IOStorageFamily, `main`);
<https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-device_seek_penalty_descriptor>.

## How wrong

- **Linux says "rotational" of every disk that does not say otherwise.** 0 can be believed; 1 is also what many USB bridges in front of an SSD give. A
  virtual disk's 1 says nothing: `virtio_blk` sets it always (read: `BLK_FEAT_ROTATIONAL` in `drivers/block/virtio_blk.c`; run: `/dev/vda` here has 1 and is no spinning disk). So of virtio, Xen, loop and
  nbd disks a 1 is "unknown".
- **btrfs** gives files a device number that is in no table. The mount is found by its own number (`statx`, Linux 5.8), and its disk by the source, which is *one* of the disks if there are several. ZFS's source is no disk: unknown.
- **FUSE:** where a program has its files from only it knows. A few names are known to be remote (`fuse.sshfs`); others are unknown, as is a virtual machine's shared folder.
- **overlayfs** (containers): its seek penalty is unknown, although the disk below has one.
- **macOS:** disk images and network volumes have no `Device Characteristics`, so unknown.
- **Windows:** the volume must have a name of its own (`GetVolumeNameForVolumeMountPointW`); a `subst` drive has none, so unknown. A virtual machine's disk says what its host makes it say.
- A volume's serial number can be another's too, if one was copied from the other bit by bit.

**Free of what is not counted** (2026-12-26). A file system that has no number for something says 0, for all of it and for what is free alike, so 0 of 0 is "not known" and not "full" (`device/linux.rs`, `free_of`). Run on Linux 6.18, `os.statvfs`:

| File system | blocks, free | files, free |
|---|---|---|
| ext4, 400 MB | 91,743, 84,569 | 102,400, 102,389 |
| tmpfs | what it was mounted with, or half of the memory | the same |
| tmpfs with `size=0,nr_inodes=0`, which is without limits | 0, 0 | 0, 0 |
| btrfs, 400 MB (made with btrfs-progs 7.3) | 102,400, 81,664 | 0, 0 |

Read, not run: FAT and exFAT on Linux do not fill in the files either. Not known: what APFS and HFS+ say of files, and whether some network file system says that it has files and that none are free, which would have every extraction there asked about.
On macOS `statvfs` has these numbers in 32 bits (`fsfilcnt_t`), so `statfs` is asked.

"Unknown" for the seek penalty means two workers (0008 §4), and that nothing else runs on that disk at once.

**Not asked:** whether files can be cloned (reflink). Nothing in the engine could use it: what is extracted is decoded, and a commit is a rename.

## What the runners said

Printed by the tests ("observed:"), read on 2026-12-26. All three are virtual machines, so none is evidence about a real disk.

| Runner | Seek penalty | Remote | Rename only if free |
|---|---|---|---|
| Linux (ubuntu) | said 1, "rotational", of a Hyper-V disk; unknown since that is not believed | no | yes |
| macOS 26 | no: `Solid State` | no | yes |
| Windows Server 2025 | no, on an NVMe bus (run 51892095490); in run 51885585070 the disk did not answer, and why is not known | no; of `\\localhost\C$`, yes | yes, on both |

**One runner is not like the next** (2026-12-26, a few hours after the table). On the same image, the engine's test printed `seek_penalty: No` (run 51990409803), and in run 51990409729 the host let two extractions write to the disk of
the runner's temporary folder at once. What kind of disk that was is not known. So a test that needs either answer has to bring it: by `JobHostConfig::believe_fast_devices`, or by a place whose answer does not
depend on the machine, such as a tmpfs.
