# M3 on KDE, run and looked at

Qt 6.12.1, KDE Frameworks 6.33.0, KWin nested in sway, a debug build staged by `cargo xtask verify kde`, under `tools/headless-run --desktop kde`. Every picture named here was opened and looked at.
"In `verify`" is done by that command every time, "by hand" was done once. What M2 has is in `../m2/kde.md` and not repeated.

## Jobs that wait, and an archive beside them (M3.L; 0034)

2026-12-26. `gnome.md` says what a slow job is here and what the disk has to do with it. In `verify` it is `apps/archiver/kde/examples/seeking_kde.rs`, by hand the staged app. `tools/headless/job-view-server.py` stands in for Plasma's list of jobs, and its buttons were pressed over the bus.

| What | Run | Seen | Capture `kde-…` |
|---|---|---|---|
| an extraction behind another on the same disk | in `verify` | its row says "Waiting for another task on the same disk" in place of "Extracting", and Plasma is sent the same as `infoMessage` | `waits-for-the-disk.png` |
| cancelling that one | in `verify` | it goes at once, while the one in front of it is held | – |
| another, and the one in front is done | in `verify` | it begins, and Plasma is sent an empty `infoMessage` | – |
| eight paused extractions on one disk | in `verify` | each begins, though the one before it has not ended | – |
| the ninth | in `verify` | "Waiting for tasks that are paused or need attention". The bar keeps as many pixels as the words take | `waits-for-those-that-are-paused.png`, by hand on a higher screen |
| an archive opened beside them | in `verify` | its window lists what is in it | `opened-beside.png` |
| the first is resumed | in `verify` | it runs to its end, and then the ninth begins | – |
| the same as the first line, without Plasma | by hand | the row says it. KDE's own window does not, unless its arrow is pressed: that is where it puts a job's message | `waits-without-plasma.png` |

**Found, and not of this package:** each row makes the window higher. With nine jobs and a screen of 800 pixels the last row is below its edge.

**Not checked:** a Plasma session, and so what its list makes of the message; `nix develop .#kde-floor` by hand (CI runs `verify kde` there); a disk that spins.

## The folder dialogs have the operation's verb (M3.T; 0042)

2026-12-26. All of it in `verify`, which also accepts each dialog by its button and looks at the disk.

| Selected | Keys | Seen | Out came | Capture `kde-…` |
|---|---|---|---|---|
| nothing | Ctrl+E | titled "Extract All"; its button says "Extract" | all three files | `extract-all-dialog.png` |
| one row | Ctrl+E | titled "Extract Selection"; the same button | that file | `extract-selection-dialog.png` |
| two rows | Ctrl+E | the same | these two | – |
| one row | Ctrl+Shift+E | titled "Extract All"; the same button | all three | – |

"Extract Here" where only the file itself was shared with the app (`refusing_kde`): "Only “photos-01.zip” itself was shared with this app, and not the folder it is in. Choose where to extract to." (`no-folder-beside.png`)

`cargo xtask verify kde`: 132 pass on Qt 6.12, and 132 in `nix develop .#kde-floor` (Qt 6.11).

**Not checked:** a password dialog that is left empty. No action of the archiver asks for a password that may be absent, so what KDE's dialog answers then is tested without a window (`ParamValue::of_field`).
