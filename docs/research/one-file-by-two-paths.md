# When a file that is open is opened again by another path

As of 2026-12-27, for motion 64. Read in source and in pages; **nothing was run**.

| | How it knows that a file is open | A link to it | Other capitals, where the disk does not mind |
|---|---|---|---|
| **Kate 26.12.0** | by a URL made comparable first: symbolic links are resolved with `QFileInfo::canonicalFilePath`, **except on a network mount that is marked slow** (`KNetworkMounts … StrongSideEffectsOptimizations`), and drive letters are made alike ([ktexteditor_utils.cpp](https://github.com/KDE/kate/blob/v26.12.0/apps/lib/ktexteditor_utils.cpp#L363), `normalizeUrl`; [katedocmanager.cpp](https://github.com/KDE/kate/blob/v26.12.0/apps/lib/katedocmanager.cpp#L125), `findDocument`) | the same document; a hard link is another | not looked up |
| **Dolphin 26.12.0** | a tab whose URL is equal ([dolphintabwidget.cpp](https://github.com/KDE/dolphin/blob/v26.12.0/src/dolphintabwidget.cpp#L675), `viewOpenAtDirectory`) | another tab | another |
| **Ark 26.12.0** | not at all: each start is a process of its own (`KDBusService::Multiple`, [main.cpp](https://github.com/KDE/ark/blob/v26.12.0/app/main.cpp#L163)) with one archive | – | – |
| **Files 50.5** | `g_file_equal` on what each tab shows ([nautilus-window.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-window.c#L443)) | another | another |
| **Text Editor**, `main` or 50.0 | `g_file_equal` ([editor-session.c](https://gitlab.gnome.org/GNOME/gnome-text-editor/-/blob/main/src/editor-session.c), `editor_session_find_page_by_file`) | another | another |
| **macOS, AppKit** | `NSDocumentController.document(for:)` "queries each open document to find one whose URL matches, and returns the first one whose URL does match" ([Apple](https://developer.apple.com/documentation/appkit/nsdocumentcontroller/document(for:)-i5zi)). What "matches" means is not said | **not verified** | **not verified** |
| **Windows** | nothing of the system's. Microsoft's sample of a single instance registers "a key that includes that filename" ([app instancing](https://learn.microsoft.com/windows/apps/windows-app-sdk/applifecycle/applifecycle-instancing)) | by that sample, another | another, if the key is the name as given |

**GLib says so itself** of `g_file_equal`: "two GFiles which point to different hard or soft links will not be considered equal … This call does no blocking I/O", and names the attribute `id::file` for whoever wants to know ([gfile.c, 2.88.0](https://github.com/GNOME/glib/blob/2.88.0/gio/gfile.c#L779)).

**What an identity is:**

- **Windows:** `FILE_ID_INFO`, 128 bits and the volume's serial number: "To determine whether two open handles represent the same file, combine the identifier and the volume serial number for each file and compare them" ([Microsoft](https://learn.microsoft.com/windows/win32/api/winbase/ns-winbase-file_id_info)). FAT, exFAT, CDFS and UDFS make no 128-bit one ([MS-FSCC](https://learn.microsoft.com/openspecs/windows_protocols/ms-fscc/d4bc551b-7aaf-4b4f-ba0e-3a75e7c528f0)); the older 64-bit index "can change over time" on FAT ([Microsoft](https://learn.microsoft.com/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information)).
- **macOS:** `fileResourceIdentifierKey`: "Two resources are equal if they have the same file-system path or if their paths link to the same inode on the same file system. The value of this identifier isn't persistent across system restarts" ([Apple](https://developer.apple.com/documentation/foundation/urlresourcekey/fileresourceidentifierkey)). Shortcuts gives a path with `/.nofollow/` before it for a file that Finder gives without (`macos-spikes.md`).
- **Linux:** device and inode. A bind mount shows the same pair by two paths, and `realpath` does not make them one (from the meaning of the two, not run).

**What our own code does to a path:** `std::path::absolute` "makes the path absolute without accessing the filesystem"; on POSIX it keeps `..` and does not resolve links ([Rust](https://doc.rust-lang.org/std/path/fn.absolute.html)). So `/a/x/../b.zip` and `/a/b.zip` are two.

**To falsify:** `ln -s a.zip b.zip`, open both with Kate (as text), Files' "Open With" and ours; on a Mac open `A.zip` and `/tmp/a.zip` in Preview or TextEdit with files of theirs.

## Run on 2027-01-01, for M4.L: a path whose disk does not answer, on Linux

Linux 6.18, x86-64, a file system written for it over FUSE that answers a lookup late or never. **It is no network share:** what NFS does is below, and SMB was not looked at.

- `realpath` on such a path does not return for as long as the file system says nothing, and nothing in the process can call it back. So a place is asked for on a thread that nobody joins.
- **A process with a thread in such a call cannot be ended,** by `SIGKILL` neither: it stays as a defunct process until the file system answers or its daemon ends. Its other threads and its name on the session bus are gone at once. A worker that opens such an archive is the same. Whether NFS lets such a process be killed was neither run nor found in its manual.
- **NFS by default never gives up:** "If no option is specified (or if the hard option is specified), NFS requests are retried indefinitely"; with `soft` the call fails with `EIO`, with `softerr` with `ETIMEDOUT` ([nfs(5)](https://man7.org/linux/man-pages/man5/nfs.5.html), read 2027-01-01). So a place on a dead NFS server is stuck by default, as in the imitation.

**To falsify:** open an archive on a mount of `sshfs` or NFS whose server was stopped, and then quit the app.

## Run on 2027-01-01, for M4.L: what Windows and macOS say of a path, on hosted runners

Workflow `other hosts`, [run 53191997177](https://github.com/qyriad-misc/diogenes/actions/runs/53191997177), at `e6022cba`; the tests are those of `resolved_place` in `crates/diogenes-job-engine` and of `places` in `crates/diogenes-job-host`. All of them passed. Temporary folders on the runner's own disk; no share, no second volume, and no app on a screen.

| | Windows Server 2025, 10.0.26100 (image `windows-2025-vs2026` 20261213.340.1) | macOS 26.7.3, 25G342, arm64 (image `macos-26-arm64` 20261215.0569.1) |
|---|---|---|
| the place of a file | `\\?\C:\Users\runneradmin\…\Set.zip`, where the path as given began with `C:\Users\RUNNER~1`: a short name is written out | `/private/var/folders/…/Set.zip` for `/var/folders/…/Set.zip` |
| `..`, and a symbolic link | the same place. The runner may make links | the same place |
| a link that was moved | the place that it leads to now | the same |
| another file put under the same name | the same place | the same |
| a hard link | another place, as ruled | the same |
| a missing file, and a link to one | `NotFound` | `NotFound` |
| `sET.ZIP` for `Set.zip` | the place, spelled `Set.zip` | the place, spelled `Set.zip` |

**macOS, `/.nofollow`:** `realpath` *keeps* the prefix: of `/.nofollow/private/var/…/Set.zip` it says `/.nofollow/private/var/…/Set.zip`. `F_GETPATH` on the opened file says `/private/var/…/Set.zip`. So without a step of our own a path from Shortcuts would be another document, and with it, it is the same. The prefixed path was written by the test; **what Shortcuts itself hands over was not run** (0066 Deferred 1).

**Not shown by a runner:** the stored capitals on exFAT, on FAT32 and on a share (0066 Deferred 2), a network drive beside its UNC path, a Mac's disk that tells capitals apart.
