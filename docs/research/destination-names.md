# What a file may be called, and when two names are one

As of 2026-12-26. What `diogenes-job-engine`'s `destination_name` rests on (0007 D6, 0016
item 3). "Read" is a page or source file read that day; "run" says what was run. Hosted
runners are described in `hosted-runners.md`.

## Windows

### Reserved names

| Claim | Evidence |
|---|---|
| Reserved: `CON PRN AUX NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, and both ports with `¹ ² ³`. "`NUL.txt` and `NUL.tar.gz` are both equivalent to `NUL`" | read: <https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file>. It names no version for the superscripts |
| `CONIN$` and `CONOUT$` open the console too, and are not in that list | read: <https://projectzero.google/2016/02/the-definitive-guide-on-win32-to-nt.html> ("not documented as being reserved"); Go's `filepathlite/path_windows.go`, citing `CreateFile`'s "Consoles"; Python's `ntpath.isreserved` |
| `COM0`, `LPT0`, `COM10`, `COM⁴`: not reserved | not in any of the lists above |
| Windows 10 and before: a *last* component is a device if what stands before the first `.` or `:`, without the spaces at its end, is one. So `NUL .txt` is | read: Project Zero as above; Wine 11's `RtlIsDosDeviceName_U`; <https://chrisdenton.github.io/omnipath/Special%20Dos%20Device%20Names.html> |
| Windows 11: a device name with an extension is no longer one, and `C:\path\COM1` is a file. `NUL` as a last component still is a device | read: omnipath as above; <https://learn.microsoft.com/en-us/dotnet/standard/io/file-path-formats> ("this no longer applies with Windows 11"); Go's comment. **No build number, and no Microsoft page for the Win32 functions, was found** |
| `\\?\` turns all of this off, for reserved names and for trailing dots | read: "Naming Files", "Win32 File Namespaces" |

The rules follow Windows 10's reading everywhere. A folder made on Windows 11 is copied to other
machines, and Microsoft's page still says to avoid these names. That the engine could make `NUL.txt`
through `\\?\` is no reason to: the person's other programs could not open it. Seen under Wine 11.0
(run: `tests/destination_names_on_disk.rs`): creating `nul.txt` succeeds, what is written is gone, and
the folder is empty.

### Characters, dots and spaces

- Not allowed: `< > : " / \ | ? *` and 0–31. NTFS, FAT and exFAT agree (read: "Naming Files";
  [MS-FSCC] 2.1.5.2 <https://learn.microsoft.com/openspecs/windows_protocols/ms-fscc/2917da5c-253c-4c0e-aaf6-9dddc37d2e6e>;
  exFAT specification, table 35 <https://learn.microsoft.com/en-us/windows/win32/fileio/exfat-specification>).
  `:` names an alternate stream, where 1–31 are allowed.
- "Do not end a file or directory name with a space or a period" (read: "Naming Files"). The ordinary functions drop
  them from the end of the path: `ends. .` makes `ends` (run, Wine 11.0). Only U+0020 is dropped, not U+00A0.
- A name is at most 255 UTF-16 units ([MS-FSCC] 2.1.5.2). A path is at most 260 without `\\?\` or the opt-in of Windows 10
  1607; with it about 32,767 (read: <https://learn.microsoft.com/en-us/windows/win32/fileio/maximum-file-path-limitation>).

### Case and normalisation

- **Normalisation counts.** "The file system treats path and file names as an opaque sequence of WCHARs"
  (read: the page on maximum path length). `é` composed and decomposed are two files.
- **Case does not**, by default. Since Windows 10 build 17107 a *folder* can be made case-sensitive, and
  new folders in it inherit that (read: <https://learn.microsoft.com/en-us/windows/wsl/case-sensitivity>). So one destination can
  have both, and only a probe of the folder can tell.
- **The table is on the volume** (`$UpCase`; exFAT has one too), written when it was formatted. It maps one UTF-16 unit
  to one. So `ß` is not `SS`, and characters above U+FFFF have no case.
- Compared, every character of the BMP, with `capital_one_for_one` (run; tables from ntfs-3g's
  `libntfs-3g/unistr.c` as built for Windows 7, and from the exFAT specification, table 25, whose checksum `E619D30Dh` came out right):
  - Windows 7: the rule misses nothing the table equates.
  - exFAT's, which has as many entries as Vista's: it misses one pair, `ς`/`Σ`.
  - It equates more than either in scripts and letters that came to Unicode later (Georgian capitals, small
    Cherokee, U+A7xx and others). There a conflict can be reported that the disk would not have had.
  - A plain "capital of the character" is wrong: it makes `ı` and `I` one name, and `µ` and `μ`.
- The table of a volume formatted by Windows 8 or later was not read. What one does is below, under "What real disks said".

### Short names

With 8.3 names on, a file also answers to one like `LONGFI~1.TXT`, given by the file system (read: "Naming
Files", "Short vs. Long Names"). An entry with such a name can therefore meet a file of another name. No rule about
names can see it: whether it is so, and with which number, is on the disk. The commit does, since it never replaces unasked. Git refuses `GIT~1` for
the same reason. Not tried here.

## macOS

- **APFS takes valid UTF-8 only**, keeps the spelling it is given, and ignores normalisation in both variants, case only
  in the default one (read: Apple's APFS FAQ, a *retired* document,
  <https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/APFS_Guide/FAQ/FAQ.html>; and
  `APFS_INCOMPAT_NORMALIZATION_INSENSITIVE` in the Apple File System Reference).
- **By which folding:** xnu's `bsd/vfs/vfs_unicode.c` says "canonical caseless form (case-folded NFD, … definition D145)", which is
  *full* folding: `straße` and `STRASSE` are one name. Eclectic Light found the same by trying, and
  that HFS+ does not do it (<https://eclecticlight.co/2026/12/07/hfs-and-apfs-handle-case-insensitivity-differentlly/>).
- **Compared** with that function itself, built on Linux from xnu `main` (run): every code point it accepts (292,529), and two million random strings of letters and marks. The rule here answers
  alike for all of them. That APFS, whose source is closed, uses this function is an inference.
- **It refuses characters it does not know**: "APFS doesn't allow files to be created with filenames that contain
  unassigned codepoints" (the FAQ, for Unicode 9). The version moves with the system. In xnu: 14.0 in 8792 (macOS 13), 15.0 in 10002 (14),
  15.1 in 11215 and 11417 (15), 16.0 in 12377 (26). So a new emoji in an archive can fail to extract on an older Mac. 0007 D6 has no
  change for that; the entry fails with the system's error.
- **`:` is a letter** to the functions we use, and the Finder shows it as `/` (read: QA1392,
  <https://developer.apple.com/library/mac/qa/qa1392/_index.html>, old). It is not changed.
- **HFS+** stores names decomposed, by Unicode 3.2, and folds less. A collision may be reported there that is none (`ß`, `ss`). Not tried.

## Unix

- A name is 1 to `NAME_MAX` bytes, without NUL or `/`, and "not necessarily a character string" (read: POSIX.1-2024, 3.146,
  <https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap03.html>). `NAME_MAX` is 255 bytes on the usual Linux file systems, so 85 Chinese characters.
- An empty link target is refused with `ENOENT` (read: POSIX, `symlink`).
- A FAT stick, and an ext4 folder with `casefold`, ignore case on Linux too. Which table Linux uses for FAT depends on mount options. Not tried.

## What real disks said

Run by CI on each push (`tests/destination_names_on_disk.rs`: about 6,400 names, every character that has a case or a decomposition, created in one
folder). See the runs' "observed:" lines.

Read on 2026-12-26 from run 51877361179 (commit 1b38714), and run by hand under Wine:

| | Windows Server 2025 runner | macOS 26 runner | Wine 11.0 on Linux |
|---|---|---|---|
| Names the disk took for one it had | 1,364, all of them so by the rules too | 3,653, likewise | 1,562, likewise |
| Taken by the rules only | 198 | 0 | 0 |
| Every name the rules make is what the file is called | yes | yes | yes |

- **Windows, the 198:** Cherokee, Georgian capitals, U+A7xx, some Coptic and Cyrillic: what came to Unicode after Windows 7. So
  the table on that volume is no newer in this than Windows 7's.
- **Windows, names left as they are**, created in a folder by their full path: `CON`, `COM1`, `COM¹`, `CONIN$`, `nul.txt`, `NUL .txt`, `Aux.c` all
  became ordinary files. Only `NUL` still was the device: creating it succeeded and the folder stayed empty. `ends.` and
  `ends ` became `ends`; `file:stream` became `file`. This is the build of Windows 11 24H2 (10.0.26100), and agrees with what is said of
  Windows 11 above. Windows 10 was not tried; Wine behaves like it.
- **macOS:** a name that is not UTF-8, and one with U+0378 (unassigned), fail with `EILSEQ`, "Illegal byte sequence". Letters that are new in
  Unicode 17 (U+A7CE) were accepted, so that kernel's tables are newer than the 16.0 of the xnu sources read.

## What this costs

`DestinationNameClaims`, a million entries three deep, release build on the Linux sandbox (run, one run each): 66 MiB, and 0.5 s if names
are ASCII, 1.2 s with an `é` in each under Windows' rules, 2.1 s under macOS'.
