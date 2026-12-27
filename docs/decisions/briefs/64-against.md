# Motion 64, against: a document is a place, not a file

**Summary.** The proposition keys a document by "equal path text, or equal file identity"; both halves can bring the *wrong archive* forward, and the pair fails for a link as soon as the archive has been saved once. I champion a completed option (b): **a document is a place, and its place is the path as the system itself resolves and spells it**, asked for off the interface's thread before the store decides, and compared only for *opening*, never to redirect an operation on a file. That handles links, `..`, capitals and `/.nofollow/`, and it follows what an edit replaces under `0008`; hard links and bind mounts stay two documents, for hard links on purpose.

## What the proposition gets right

- The path as reported is not enough. `std::path::absolute` keeps `..` and links, and Shortcuts spells the same file differently every time.
- The store must compare values and never ask the disk (`0003` D2.6).
- The path shown is the one the person used. A relative path in a script's `open` is refused, as `extract` refuses it.
- An answer needs a limit. My alternative needs one too, so I claim no advantage there.
- An inode or a file ID is the better answer to "are these the same *bytes*?", and it alone unites a bind mount. I dispute that this is the question.

## The question is which place

What the app does with a document's location depends on the *place*: the title names it, "beside" is its folder (`0042` section 1), and M5.A will replace what is there. The last is already ruled:

- `WholeArchive` is a "replace-rename of the staged archive over the original" (`0008` §5).
- "If the archive is a link, what it leads to is replaced and the link stays" (`0008` amendment 69).
- The host already has to resolve an archive that is a link, on a thread nobody waits for longer than 2 s, so that the staging is on the right disk (`0032` item 12).

So two spellings are one document exactly when an edit through either replaces the same directory entry. That is the resolved path. An inode does not have this property: **every edit of ours gives the place a new one.** Microsoft says the same of `ReplaceFile`: "the file ID of the replacement file, not the replaced file, is retained" ([BY_HANDLE_FILE_INFORMATION](https://learn.microsoft.com/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information)).

## Where the proposition goes wrong

**1. The link stops working after a save (all four platforms).** `~/Desktop/l.zip` leads to `~/Projects/a.zip`, which is open with identity *I₁*. Something saves `a.zip` by replacing it: M5.A's own commit, or another program. The person opens the desktop link. The path text differs, and the identity is now *I₂*, so *both* tests fail and a second window opens. That is the motion's first example. Run on ext4 with `mv` over the open file:

```
at open:  inode 1573160   realpath …/r/a.zip
by link:  inode 1573259   realpath …/r/a.zip
```

It can be patched by asking for the identity again after each commit of ours and each outside change. That is a cache that must be kept true, and nothing in the proposition says so. A place needs no refreshing.

**2. A new archive opens somebody else's window (GNOME and KDE, on ext4).** `holiday.zip` is open and is then deleted for good. `invoices.zip` is created and opened. If ext4 gave it the freed inode, the paths differ and the identities match: the window of `holiday.zip` comes forward, a script is told "already open", and `invoices.zip` cannot be opened until that window closes. I ran create, delete, create on this machine's ext4: **the inode was reused 100 times in 100**; on tmpfs, 0 in 100. That was the very next file made, so a busy disk will do it less often. Microsoft gives the same warning in general: "File IDs are not guaranteed to be unique over time, because file systems are free to reuse them" (same page). On NTFS it is "possible, though rare" ([MS-FSCC](https://learn.microsoft.com/openspecs/windows_protocols/ms-fscc/d4bc551b-7aaf-4b4f-ba0e-3a75e7c528f0)).

The motion lists reuse as something to rule on, and the proposition does not rule on it. The remedies are to hold every archive open, or to add a generation or birth time. Each is another fact per platform.

**3. A link that was pointed elsewhere (macOS, KDE, GNOME; Windows where links are made).** `backup-latest.zip` led to `backup-26.zip` when it was opened. Tonight's backup points it at `backup-27.zip`. The person opens `backup-latest.zip` again. "Their paths are equal", so the proposition brings yesterday's archive forward and never asks for an identity. Today's code has the same fault. Comparing resolved places gives two places and two documents, which is right.

**4. Capitals on a stick (Windows).** `FILE_ID_INFO` does not exist on FAT or exFAT, "and so most sticks", as the motion says. By the proposition an absent identity means another document, so `E:\Photos.zip` and a script's `e:\photos.zip` are two documents of one file, on the usual removable format, in the motion's own example. A resolved name does not need the file system to have identities: a system that can list a folder can say how a name in it is stored.

**5. "Extract Here" on a link lands on the share (all four).** `~/Downloads/a.zip` is a link to `/mnt/share/a.zip`, which is open. The file manager's verb or a script extracts `~/Downloads/a.zip`. If `thing_at` uses the proposition's equality, the thing becomes the open document and "beside" becomes `/mnt/share`. With the window closed, the same call extracts into Downloads. The destination then depends on whether a window is open, and the caller cannot see that. `0044` amendment 6 already has the right answer: a path "written another way … is a file that is not open, passed on as it was written". The proposition would silently reverse it. Mine leaves it alone.

**6. A hard link is not a second name for one document here.** `Backup/a.zip` is a hard link to `Projects/a.zip`, as link-based backups make them. With the project open, the person opens the backup and is shown the project. From M5.A on, deleting an entry there replaces `Projects/a.zip` and leaves the backup as it was. I ran the rename: afterwards the two names have different inodes and the other name keeps the old bytes. They were two documents that happened to share bytes.

**The Flatpak question that the motion left open.** I read the portal's source; I did not run it. Its file system makes each inode number by hashing the backing device and inode *together with the document id and app id*, "since the same backing dev/ino should be different inodes in the fuse filesystem" ([document-portal-fuse.c](https://github.com/flatpak/xdg-desktop-portal/blob/main/document-portal/document-portal-fuse.c), `generate_persistent_ino`). So device and inode do **not** unite a portal's path with the file's own. `realpath` does not either. The same source does offer the host's *path*, as the attribute `user.document-portal.host-path`: what could unite them is a place.

## The alternative: resolved places

```rust
// crates/diogenes-store/src/open.rs

/// Where a file is, as its system resolves and spells it: no link, no `..`, the stored
/// capitals. For comparing only. It is never opened, never shown, and "beside" is not
/// taken from it: all three use the path as it was given.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentPlace(PathBuf);

/// What was found out about the files that one request names. The store asks no disk; this
/// comes with the request.
#[derive(Debug, Clone, Default)]
pub struct RequestedFilePlaces { found: Vec<(PathBuf, Result<DocumentPlace, PlaceNotResolved>)> }

/// Why a file is compared by the path as given. Each is written as a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceNotResolved {
    /// The disk did not say within the limit.
    TookTooLong,
    /// The person has marked this mount as slow (KDE: `KNetworkMounts`).
    MarkedAsSlow,
    /// The system refused, in its own words: not there, not permitted.
    System(String),
}

// Intent::OpenRequested and Intent::OperationRequested gain `places: RequestedFilePlaces`.
// DocumentLocation::File(PathBuf) is unchanged: it is the path as given.
// `open_document` keeps its signature, so no app changes.

pub(crate) struct OpenLocations {
    files: HashMap<DocumentPlace, Vec<DocumentId>>,
    nested: HashMap<(DocumentId, EntryId), Vec<DocumentId>>,
}
```

The disk is asked in one shared place, outside the pure crates:

```rust
pub trait PlaceResolver: Debug + Send + Sync {
    /// Blocks. Called on a thread that nobody waits for beyond the limit.
    fn resolve(&self, given: &Path) -> Result<DocumentPlace, PlaceNotResolved>;
}
```

| System | How | Status |
|---|---|---|
| GNOME, KDE | `std::fs::canonicalize`, which is `realpath`; KDE first honours `KNetworkMounts`, as Kate does | links and `..` run on Linux |
| Windows | `std::fs::canonicalize`, which is `CreateFile` and `GetFinalPathNameByHandle` ([Rust](https://doc.rust-lang.org/std/fs/fn.canonicalize.html)). "A final path is the path that is returned when a path is fully resolved" ([Microsoft](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfinalpathnamebyhandlew)). Its `\\?\` form stays inside the key | read; capitals on exFAT **not run**. If it does not give them, each component's stored name is read from its folder |
| macOS | open the path **exactly as given**, then ask the descriptor with `fcntl(F_GETPATH)` ([man page](https://keith.github.io/xcode-man-pages/fcntl.2.html)); or `canonicalPathKey`, "the URL's path as a canonical absolute file system path" ([Apple](https://developer.apple.com/documentation/foundation/urlresourcekey/canonicalpathkey)) | read, **not run on a Mac** |

On macOS plain `realpath` should not be used. The kernel treats `/.nofollow/` as a prefix of the whole path (`lookup_check_for_resolve_prefix`, [vfs_lookup.c](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_lookup.c)), while Apple's `realpath` looks up one component at a time ([realpath.c](https://github.com/apple-oss-distributions/Libc/blob/main/stdlib/FreeBSD/realpath.c)) and would look for a file called `.nofollow`. That is inferred from the two sources.

**Rules for the ruling:**

1. *One document:* a symbolic link, `..`, other capitals where the disk ignores them, `/.nofollow/`. *Two:* a hard link, a bind mount.
2. Every open waits for its places, 2 s at most as in `0032` item 12, and has no window meanwhile. On a disk that answers this is a few system calls. After the limit the path as given is the place, with a diagnostic. No window ever has to give way to another.
3. `thing_at` goes on comparing the path as given, so `0044` amendment 6 stands and "beside" is the folder of the path that was named. In a window, "beside" is that of the path it was first opened by.
4. A file replaced at the same place is the same document, and its listing is out of date, as now. No identity is kept, so none can be used again.
5. `open` answers `AlreadyOpen` or `Created` by place. A relative path is that item's `BadSubject`.
6. Title, recents and messages use the path as given; the macOS realiser hides `/.nofollow/`.
7. Nothing is remembered on disk. `DocumentFileEvent::MovedTo` carries the new place with the new path.
8. Tests give `RequestedFilePlaces` as values. One test each: a link, a link after a replacement, a link pointed elsewhere, capitals, too slow, extraction by a link while its target is open.

## The conflict with `0006`, stated plainly

`0006`'s amendment says "already open" must be decided "by file identity, not by comparing path text". Read literally, this ruling must amend that phrase. The same passage says that no ruling covers it yet and that one is needed, so this motion is the place to do so. Its finding is met: the path goes through untouched, and what is compared is not the caller's text but the system's answer to "where is this?". If `F_GETPATH` turns out to keep the prefix, the prefix is removed *from the key only*, and the file is still opened by the path as given.

## What this costs

- A bind mount, or one share mounted twice, gives two windows.
- After the limit, a slow share gives two windows. So does the proposition.
- `F_GETPATH` on a file with several hard links may name another of them; I found no statement either way. It needs one check on a Mac before M8.Mac-c.
- There is no way to ask for a second window on one place. Neither design gives one.

**The errors are not symmetrical.** When a place is not recognised, a person gets a second window on the right archive, and `JobArchiveFingerprint` stops a stale job. When an identity is reused, or equal text hides a changed link, a person asks for one archive and is shown another. A rule for "already open" should fail in the first way. The proposition can fail in both.
