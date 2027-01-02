# M4.L: a document is a place

Built on 2027-01-01, by 0066 and by 0068, sections 1, 2 and 5. What was ruled is there, and what was filled in is in their amendments; here is what was run, on Linux, and what it looked like.

## How long a request waits

Headless, in a debug build, with the store, `FilePlaces` and its threads as the app has them. The share was imitated by a file system over FUSE that answers late, or not at all. It is not a network share; `docs/research/one-file-by-two-paths.md` says what that leaves open.

| What was opened | It waited |
|---|---|
| the first file, with nothing open | 0.2 ms: it does not wait |
| one more on the local disk, 199 times | 0.5 ms in the middle, 2.5 ms for 95 of 100, 3.9 ms at most |
| 100 files in one request | 4.0 ms |
| one on a share that takes 200 ms, or 900 ms | 204 ms, 902 ms |
| one on a share that takes 1.5 s, or never answers | 1.00 s, then it is compared by its path |
| the same one on the dead share again, afterwards | 0.6 ms |
| a file on the local disk, with one path stuck | 0.6 ms |
| a file on the local disk, with four paths stuck | 2.9 ms, and it is compared by its path, though its disk is well |

## What a person sees of a place that is stuck

Looked at with the staged apps in headless sessions of GNOME and KDE. For a second nothing changes at all: no window, no pointer, no word. Then the file that is open by that same path comes forward, or a file by another path gets a window of its own, whose list stays empty while its listing waits for the same disk; the button for jobs is there and the job can be cancelled. An archive on the local disk that is opened meanwhile appears at once. The log has:

> “…/set.zip” is compared by its path alone, because the disk did not say in time where it is. If it is open by another path it may be shown in a second window, and a job on it cannot be held to its place: should the path lead elsewhere before that begins, only what was listed is a guard

An app that is asked to quit in that second closes its windows, gives its name on the bus back and refuses what waited, so no window comes after them (since 2027-01-02: until then nothing was refused, and on GNOME the window came when the disk answered). The log says "This app is quitting. Open it again when it has, and ask once more." With the FUSE file system the process itself stays, defunct, until the file system answers or is ended: a thread that the kernel holds cannot be killed.

## One window for an archive and a link to it

`verify gnome` and `verify kde` open `backup.zip` and then `latest.zip`, a link to it, and see one window called "backup.zip" (`by-a-link-is-one-window`).

## An extraction by the link that fails (0068, Deferred 2)

`backup.zip` is open, its folder cannot be written to, and an extraction that names `latest.zip` is asked for. Both programs are the examples that `verify` has for what the apps cannot do yet, since no gesture leads there: a file that is open is shown, whatever "when a file manager opens" is set to.

| | |
|---|---|
| ![GNOME's alert](gnome-by-a-link-failed.png) | ![KDE's box](kde-by-a-link-failed.png) |

Each names "latest.zip", over a window that is called "backup.zip". What is rough in them:

- Nothing says that the two are one archive. Whoever made the link knows; for anybody else there are two archives.
- "A file could not be opened", where it is the folder that cannot be written to, and neither says which folder.
- "Operation not permitted" comes from `chattr +i`, without which root can write anywhere. For anybody else the system says "Permission denied".
