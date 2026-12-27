# Motion 46 — Where is somebody told that "Open Folder" did not work?

(Raised by the second reading of M3, reader C, proposal 3, and its findings N1 and N2. Ruled by nobody.)

**Recommendation: mend, no litigation.** Three of the four parts below are mistakes against what is ruled or planned already. The fourth, where a failure is told, has an answer in each desktop's own practice once the facts are in, costs a sentence in two plans, and is easy to change later. The proposition is written all the same, in case somebody disagrees.

## Question
*A job has ended, or an earlier run left something behind, and there is a button "Open Folder". The folder has been deleted, or its disk is not connected. Somebody presses the button. Who tells them, and is the button there at all? Is the answer the same on all four platforms?*

## What the code does today
Read at `bfadd1c`, unless marked.

- **GNOME:** `show_folder` (`crates/diogenes-realise-gnome/src/job/folder.rs`) uses `GtkFileLauncher::launch` and writes an error to the log: "Nobody waits for it. If it cannot be done the log says so." Used by the toast of a job that went well (`job/toast.rs`, with `StoreJobState::destination`) and by a leftover's row (`job/row.rs`, `leftover_row`). *Run, by M3.G, on a leftover:* "nothing is seen, and the log says so" (`docs/milestones/m3/gnome.md`).
- **KDE:** `KdeApplication::show_folder` is `QDesktopServices::openUrl`; if it answers `false`, the log. Used by a leftover's message only (`crates/diogenes-realise-kde/src/leftovers.rs`): a job that went well says nothing on KDE. *Not run:* "“Open Folder”, for no file manager is in the session" (`docs/milestones/m3/kde.md`).
- **macOS and Windows:** plans only. A leftover has "Show in Finder" (`activateFileViewerSelectingURLs:`) and "Show in folder" (`SHOpenFolderAndSelectItems`). The end of a job has no such button.

**The premise is half wrong.** Reader C had it that nothing is seen on GNOME *and KDE*, and that KDE depends on whether `openUrl` answers `false`. By the sources (`docs/research/opening-a-folder-that-is-gone.md`, new with this motion):
- On Wayland `openUrl` answers `true` always. So our log line can hardly ever be written there, and the code that waits for `false` is no safeguard.
- On Plasma it ends in `kde-open`, which shows a box of KDE's own: "The file or folder … does not exist." So there somebody *is* told, though not over our window. On another desktop, and probably in a Flatpak, nobody is.

## Two buttons that cannot work, and one that opens the wrong thing
These are reader C's N1 and N2, read again, and one more.

1. **A leftover that is `GivenUp`** is made only if the folder *around* its places is missing at that moment (`sweep_one`, `crates/diogenes-job-host/src/journal.rs`: `missing`, and `KEPT_FOR`). "If these folders come back, remove what is in them yourself", and beside it "Open Folder". It fails by definition.
2. **One that is `WillTryAgain` can be the same, which reader C did not have.** Before the time is up, the same missing folder is reported as `CouldNotRemove` with "the folder it is in is not there; is its disk connected?", and the store makes `WillTryAgain` of every `CouldNotRemove` (`job_flow/put_away.rs`). So the disk that is not connected, the commonest case of all, has the button too. **`standing` cannot tell the two apart; the reason can, and the store drops it.**
3. **The place itself is opened, and not the folder with it.** Both plans say "the button that shows the folder **with** the first of the places"; `0033` no. 43 says "opens the first of its places itself", and so do both realisers. The place is a staging folder with a name that begins with a dot, or, from M5.A on, may be a *file* (`….part`), which the system would then open in some application. macOS' and Windows' plans show it *in* its folder already.

## What has been ruled
- **`0033` section 6:** a leftover has its places, one of two sentences, "“Open Folder”, and a close button. It never opens a window, is never an alert". No word on a folder that is not there; that `GivenUp` means just that was not in view. No. 31: "Show in Finder" and "Show in folder" on the other two. No. 42: the button stands below the text. No. 43: as above.
- **`0033` section 5:** the toast's "Open Folder" opens `StoreJobState::destination`; "without one there is no button". So a button that is not there is a form already in use. It also quotes KDE: "Silent failure: Never ever ever".
- **`0030`:** whoever makes a gesture and is refused is told by an alert over the window of the gesture. Its scope is operations: a `StoreRefusalReport` is of an *intent* that the store refused. "Open Folder" is no intent; the realiser does it by itself. So `0030` gives the principle and not the mechanism.
- **`0025` item 5.5, `ARCHITECTURE.md`:** nothing may look at a disk on the UI thread. A network disk that does not answer would hold the window.
- **`CLAUDE.md`:** "Never swallow an error into a fallback without recording that it happened." It is recorded. "Say what happened, to what, and what the user can do": to nobody.
- **The owner:** nothing on this was found in `0019`.

## What the platforms do
| | A folder that is gone | Told where |
|---|---|---|
| **Files**, its own "Open Folder" toast | "Unable to find “%s”. Please check the spelling and try again." | a dialog over its window |
| **GNOME's guidelines** | error dialogs "should be avoided where possible …. For simple non-critical errors, toasts can be a good alternative" | a toast |
| **Dolphin** | the error, with "Create missing folder" | a message in the window that opens |
| **Ark** | nothing itself; Dolphin is started and speaks | Dolphin's window |
| **`kde-open`** | "The file or folder … does not exist." | a box by itself |
| **Finder, Explorer** | **not verified** | – |
| `ShowItems` on either desktop | success, always | the file manager's window |

Common to all that were read: **somebody says it, and where a file manager is reached, it is the file manager.** Only `GtkFileLauncher` reports to the caller and shows nothing, so there the caller has to.

## The options

### (a) The realiser tells it, where the gesture was made
GNOME: a toast in the window, "“{folder}” could not be opened. It may have been moved or deleted, or its disk may not be connected"; over the small window for jobs, which has no place for toasts, the alert. KDE: `KIO::OpenUrlJob` with a delegate over our window in place of `openUrl`, and no words of ours.
- **Types.** `folder_not_shown: PlanMessage` in GNOME's toast plan. On KDE one more class for the binding (`OpenUrlJob`, which `0004` has in its list of what the app will need).
- **Gives.** Nobody presses a button in vain.
- **Objection.** GNOME's sentence is one more; and in a Flatpak `OpenUrlJob` goes the same blind way as now.

### (b) The button is there only while the folder is
For a leftover the fact is known: the sweep looked, off the UI thread. For a toast somebody would have to look again.
- **Types.** `StoreLeftover` says of each place whether the folder around it was there, from `JobSweepFinding`.
- **Gives.** No false offer. KDE's guidelines want this before any message: "Strive to prevent error messages by keeping the user from entering an error or failure state in the first place" ([status changes](https://develop.kde.org/hig/status_changes/)).
- **Objection.** It was so when the app started. A disk that is connected since has no button, and one that was pulled out still has it. So it does not replace (a).

### (c) The log alone, as built on GNOME
*For it:* a folder that vanishes within the five seconds of a toast is rare. *Objection:* a leftover is not rare in this, it is about a missing disk; and a log on stderr is read by nobody who pressed a button.

### (d) Always through the file manager
`ShowItems`, on both. It cannot fail to us, and Files or Dolphin says what is wrong, in its own words.
- **Gives.** No words of ours, and what is shown is the leftover *in* its folder, as on macOS and Windows. It mends part 3 at the same time.
- **Objection.** It needs a file manager that has the interface; without one there is an error, and (a) again. For a *destination* it is the wrong act: it would show the folder in its parent (`ShowFolders` would do, which GTK does not offer). In a Flatpak the bus name has to be allowed, or the portal used.

## Proposition (a strawman, written to be attacked)

**Whoever presses "Open Folder" and gets none is told, in the window where they pressed it, and the log has it as well. Each platform tells it in its own way: GNOME by a toast, since nothing else there would, KDE by the box that `KIO::OpenUrlJob` brings, macOS and Windows by the alert or prompt of `0030` where the system reports a failure and shows none.
A leftover whose folder was not there when the app looked has no such button (b), whatever its standing. Where it has one, it shows the folder *around* the place, as all four plans mean it.
None of this is an operation, so the store hears nothing of it, and `0030` is not amended.**

## What a ruling, or whoever mends it, must decide
1. That a failure is told, and by which surface on each platform. On GNOME: toast or alert, and what over the small window for jobs.
2. GNOME's sentence, which names the folder and what can be done.
3. That a leftover's button depends on whether the folder was there, and how the store learns it (part 2 above): a field on `StoreLeftover`, or a third standing, for which a sentence of its own would be better than either of today's: "Its disk may not be connected. The app will try again when it next starts."
4. "Around" or "itself" (part 3): `0033` no. 43 is withdrawn, or the plans' text is changed.
5. That `openUrl`'s answer is not relied on, on KDE. Its documentation in the toolkit ("`false`: nobody would") promises more than Qt keeps.

## The mend, if it is one
| What | Where |
|---|---|
| No button where the folder was missing | `StoreLeftover`, `earlier_run_was_swept`; `leftover_row`; `tell_leftover`; the documentation of `open_folder` in the four plans; an amendment to `0033` section 6 |
| The folder around the place | the same two functions; an amendment to `0033` no. 43 |
| GNOME: a toast on an error | `job/folder.rs`, which needs the window's overlay; a message in the plan, with its rule |
| KDE: look first, on a real Plasma session, at what is seen today; then `OpenUrlJob` | `crates/diogenes-kde-toolkit/src/application.rs`, `show_folder` |
| `verify`: the destination is deleted before the button is pressed | `xtask/src/verify/gnome_ends.rs` |

## Things to weigh
- **Two may tell the same.** Where a file manager speaks, we should not as well. So KDE needs no words of ours, and GNOME needs them only since GTK asks for the folder's type before it starts anything.
- **A folder that is there and may not be read** is the file manager's to say, on every platform: it can offer what we cannot.
- **`GtkFileLauncher`'s reason** is GLib's or the portal's and not written for a person ("Failed to open file"). It belongs in the log.

## Meanwhile
As built.

## Not checked
Nothing was run for this motion. Above all not **that Plasma shows KDE's box**: it is read from four programs' sources in a row, and one of them may differ as packaged. Not a Flatpak of either. Not Finder nor Explorer, so the half of the proposition about macOS and Windows says what to do *if* the system is silent, and M8 has to find out whether it is.
