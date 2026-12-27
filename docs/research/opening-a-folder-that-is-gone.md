# Asking the desktop to show a folder that is not there

As of 2026-12-27, for motion 46. **Read in sources, not run,** but for one line of GNOME's. GTK 4.24.1, GLib `main`, Qt 6.11 (branch), KIO 6.33.0, kde-cli-tools 6.8.4, xdg-utils `master`, Dolphin and Ark 26.12.0, Files 51.1, File Roller 44.8.

## What the calls report

| Call | A folder that is gone | Who is told |
|---|---|---|
| `gtk_file_launcher_launch` | **an error to the caller.** Without the portal, by `g_app_info_launch_default_for_uri_async`, which asks for the folder's type first and fails there ([gappinfo.c](https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gappinfo.c), [gfile.c](https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gfile.c), `query_default_handler_query_info_cb`). With it, `g_open` fails: "Failed to open file" ([gtkopenuriportal.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkopenuriportal.c)) | **nobody**, if the caller says nothing. *Run, by M3.G:* "nothing is seen, and the log says so" (`docs/milestones/m3/gnome.md`) |
| `gtk_file_launcher_open_containing_folder` | calls `FileManager1.ShowItems` without the portal ([gtkfilelauncher.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkfilelauncher.c), `show_item`); so see there | the file manager |
| `org.freedesktop.FileManager1.ShowItems`, `ShowFolders` | **success, always.** Files opens the location and answers ([nautilus-freedesktop-dbus.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-freedesktop-dbus.c)); Dolphin checks only that the URL is well formed (`validateUris`) | the file manager, in its own window |
| `QDesktopServices::openUrl`, a local folder, not sandboxed | starts `xdg-open` detached. **On Wayland it answers `true` whatever happens,** since it waits for an activation token first; on X11 it answers whether the *program* could be started ([qdesktopunixservices.cpp](https://github.com/qt/qtbase/blob/6.11/src/gui/platform/unix/qdesktopunixservices.cpp), `openDocument`) | next line |
| ↳ on Plasma: `xdg-open`, then `kde-open` | a `KIO::OpenUrlJob` with `AutoHandlingEnabled` ([kioclient.cpp](https://invent.kde.org/plasma/kde-cli-tools/-/blob/v6.8.4/kioclient/kioclient.cpp)). It asks for the folder's type and fails with `ERR_DOES_NOT_EXIST` | **the person, by a box of KDE's that is not over our window:** "The file or folder %1 does not exist." |
| ↳ on another desktop | `xdg-open`'s own error, on stderr | nobody |
| ↳ in a sandbox | Qt opens the folder for the portal, fails, and falls back to `xdg-open` in there | not found out; probably nobody |
| `KIO::OpenUrlJob` without a type | `ERR_DOES_NOT_EXIST`, from a stat first ([mimetypefinderjob.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/mimetypefinderjob.cpp)); with a delegate, a box over the window it was given. In a sandbox it goes to `QDesktopServices` and has the same blindness ([openurljob.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/gui/openurljob.cpp)) | as its delegate says |
| `KIO::OpenUrlJob` with the type `inode/directory`, as Ark | nothing is asked; the file manager starts | the file manager |
| `KIO::highlightInFileManager` | `ShowItems`; an error only if the *call* fails, and then `OpenUrlJob` on the folder around ([openfilemanagerwindowjob.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/gui/openfilemanagerwindowjob.cpp)) | the file manager |
| `NSWorkspace.activateFileViewerSelecting` | no result ([Apple](https://developer.apple.com/documentation/appkit/nsworkspace/activatefileviewerselecting(_:))) | not verified |
| `NSWorkspace.selectFile(_:inFileViewerRootedAtPath:)`, `open(_:)` | `false` | nobody, as far as the documentation says |
| `SHOpenFolderAndSelectItems` | an `HRESULT`. It takes item ids, which have to be made of the path first ([Microsoft](https://learn.microsoft.com/windows/win32/api/shlobj_core/nf-shlobj_core-shopenfolderandselectitems)) | not verified |
| `Launcher.LaunchFolderPathAsync` | "will fail if the path does not point to a folder" ([Microsoft](https://learn.microsoft.com/uwp/api/windows.system.launcher.launchfolderpathasync)) | not verified |

## What apps do

- **Files:** its own toast has "Open Folder" too, and opens the folder in the same window. For one that is gone there is a dialog: "Oops! Something went wrong." and "Unable to find “%s”. Please check the spelling and try again." ([nautilus-window-slot.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-window-slot.c), `nautilus_window_slot_display_view_selection_failure`).
- **Dolphin:** the window opens at that address with a message of the error kind and the button "**Create missing folder**" (`dolphinviewcontainer.cpp`, `slotErrorMessageFromView`). A folder that goes while it is on view: it shows the nearest one above that is there, and "Current location changed, %1 is no longer accessible."
- **Ark:** opens the destination after extracting, if that is set, by `OpenUrlJob` with the type given and a delegate over its window (`part/part.cpp`, 1267). So for a missing folder Dolphin speaks.
- **File Roller:** opens files by `gtk_show_uri`, which has no way to report (`fr-window.c`, 8439).
- **Finder and Explorer** were not seen, and no vendor's page was found. *Accounts:* a search found people in Apple's forum to whom Safari said, of a download, that the file had moved since they downloaded it; the threads could not be opened to read its words. Explorer's "Location is not available" is described by third parties only.
- **Firefox's kin** decided it the other way: Camino disables "reveal in Finder" for a download that is gone ([bug 307753](https://bugzilla.mozilla.org/show_bug.cgi?id=307753), of 2005).

GNOME's guidelines: error dialogs "should be avoided where possible, since they are disruptive. For simple non-critical errors, toasts can be a good alternative" ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)). KDE's: silent failure is "Never ever ever"; "Strive to prevent error messages by keeping the user from entering an error or failure state in the first place"; "All error messages must be actionable" ([status changes](https://develop.kde.org/hig/status_changes/)).

To falsify: on Plasma, `kde-open /nowhere`, and our app's "Open Folder" after the destination was deleted; the same in a Flatpak, and under GNOME.

## Run (2026-12-27, M3.AA)

In `tools/headless-run`, GTK 4.24.1 and Qt 6.12.1, KIO 6.33.0, on Wayland; no Plasma, no GNOME Shell, no sandbox.

| Done | Seen |
|---|---|
| GNOME: `GtkFileLauncher::launch`, the folder deleted before | the error "Failed to open file" to the caller, at once; nothing on the screen |
| GNOME: the same, the folder there, a program for `inode/directory` | that is started with the folder |
| KDE: `QDesktopServices::openUrl`, no `xdg-open` on the machine, the folder gone | `true`. **Qt starts the first web browser that it finds** with the folder (here `google-chrome`, by its complaints on stderr); nothing was on the screen after four seconds |
| KDE: the same with xdg-utils 1.2.1 and kde-cli-tools 6.8.4 on `PATH` | a box "Error — KIO Client", "The file or folder … does not exist.", of another process and beside our window (`docs/milestones/m3/kde-folder-gone-before.png`). So the row of the table above that was read is right |
| KDE: `KIO::OpenUrlJob` without a type, delegate over our window | the same words in "Error — Diogenes", over our window (`kde-folder-gone.png`); `KJob::errorString` has them for the log |
| KDE: the same, the folder there | the program for `inode/directory` is started with the folder |

That box has an event loop of its own (`KMessageBox::error`). A `quit` over the bus while it stands ends the app with status 0 (`crates/diogenes-realise-kde/tests/jobs.rs`).
