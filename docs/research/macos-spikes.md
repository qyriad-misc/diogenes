# macOS spikes S1–S3: what a real Mac did

As of 2026-12-25. Everything here is **verified by experiment** unless marked
otherwise: the apps under `spikes/macos/`, run by
`.github/workflows/spike-macos.yml` on GitHub's `macos-latest`: macOS 26.7.3
(25G342), arm64, Xcode 26.6 (17F113), SDK 26.5, Swift 6.3.3, Rust 1.97.0,
`objc2` 0.6.5, `block2` 0.6.2, `objc2-app-kit` and `objc2-foundation` 0.3.2.
Nothing here says anything about macOS 27.

These are the spikes decision 0006 (`docs/decisions/0006-macos-frontend.md`)
says gate further macOS work.

| Spike | Verdict | Consequence |
|---|---|---|
| S1, the never-dirty `NSDocument` shell | **Passes**, with one unexplained failure (the Move To panel) | The shell stands. The plain-window fallback is not needed. |
| S2, Cocoa Scripting from Rust | **Passes** | No fallback needed: no dynamic KVC, no Objective-C shim. The sdef generator must emit `responds-to`. |
| S3, App Intents built outside Xcode | **Listed: passes. Run: needs a person** with a signing identity | In-process static library stands. An ad-hoc signed build cannot run its actions. |

## Runs

| # | Run | Job time | What it was for |
|---|---|---|---|
| 1 | 51663004404 | 16 min 18 s | all three, first contact |
| – | 51767531654 | 0 | never got a machine ("not acquired by Runner … capacity constraints") |
| 2 | 51769946117 | 10 min 10 s | all three, reworked; S2 did not start because of a bug in its script |
| 3 | 51771740562 | 7 min 38 s | panels, S2, S3 with a control app |
| 4 | 51774069708 | 3 min 40 s | panels with a control, S2 again |
| 5 | 51787312997 | 3 min 43 s | the Move To panel, one difference at a time |

Six dispatches, about 42 minutes of machine time. Artifacts are kept for 14 days. The log lines that matter are quoted below.

## S1: the document shell

**Question.** Is an `NSDocument` subclass that never becomes dirty and never
does I/O, declared in Rust, a usable file-identity shell?

**Built.** `spikes/macos/s1-document`: decision 0006 D2–D4 in miniature, no nib,
no Swift, no Objective-C, a toolbar, and a log line with the thread for every
override.

| Checklist item | Verdict | What was seen |
|---|---|---|
| Opened from Finder and from `open` | pass | Both arrive at `openDocumentWithContentsOfURL:display:completionHandler:` (Finder: file selected, ⌘O; run 3) |
| Open Recent without a nib | pass | AppKit inserts and fills it by itself if the File menu has an `openDocument:` item |
| Window restored after relaunch | pass | `+restoreWindowWithIdentifier:state:completionHandler:` → `reopenDocumentForURL:withContentsOfURL:display:completionHandler:` (`display` false) → `restoreDocumentWindow…` → `makeWindowControllers` (run 2). Needs `NSQuitAlwaysKeepsWindows`, which is the user's setting |
| Renamed in Finder | pass | `presentedItemDidMoveToURL:`, then `setFileURL:` about 0.5 s later on main; title and proxy follow |
| Renamed by `mv`, no file coordination | pass | same callback, within about 1 s |
| Title-bar rename and move | rename pass, **Move To panel fails** | see below |
| Replaced by a worker's `rename(2)` | pass | no alert; the document stays bound and still follows a later Finder rename |
| From `~/Downloads`, with quarantine | pass | not locked, no alert |
| Read-only file | pass | opens; subtitle "Locked", `isLocked` true, no alert |
| Extract disposition (open completed with `NSUserCancelledError`) | pass | AppKit does call `presentError:` with it, and shows nothing |
| `windowShouldClose:` consulted | pass | order: `shouldCloseWindowController:…` → `canCloseDocumentWithDelegate:…` → about 100 ms → `windowShouldClose:`. "No" holds |
| `NSTerminateLater`, then no; again, then yes | pass | app stays, then exits |
| Cross-volume move of a large file | **blocks the main thread** | 700 MB to a disk image: 3.9 s (run 1) and 7.0 s (run 2) with no main-thread heartbeat. `moveToURL:completionHandler:` returns at once; the stall comes after |
| SDK in the binary | pass | `vtool`: `sdk 26.5` |
| AppKit demanding I/O on its own schedule | pass | `writeToURL:…` was only ever reached by pressing ⌘S |

![The title-bar popover on the Rust-declared shell](assets/macos-spike-s1-title-popover.png)

The title shows no icon at rest; hovering brings the proxy icon and the
chevron, clicking opens Name, Tags and Where.

### Facts to build on

- **Do not supply an Open Recent item.** With our own submenu holding a
  `clearRecentDocuments:` item, AppKit adds its own anyway and there are two.
  Neither variant needs a private menu name.

  ![Two Open Recent items](assets/macos-spike-s1-open-recent-doubled.png)

- **Replacing a file by `rename(2)` drops it from Open Recent** (runs 1 and 2:
  `recentDocumentURLs` loses the entry at once). It returns when the document
  is closed, because `NSDocument` notes it again then, or when we call
  `noteNewRecentDocumentURL:` after the commit, which works. A commit by
  `renamex_np(RENAME_SWAP)` or `replaceItemAtURL:` kept the entry (seen once
  each, run 2).
- **Save, Duplicate, Rename and Move To are all enabled** for a shell with no
  writable types, never dirty. "Empty writable types" disables nothing;
  `validateUserInterfaceItem:` must.
- **What ⌘S does to the shell** (runs 2–4), if we ever let it through:
  - after our own job replaced the file and `fileModificationDate` is stale,
    the "changed by another application" sheet with Save As, Save Anyway,
    Revert:

    ![The alert](assets/macos-spike-s1-save-alert.png)

  - the same sheet when the date was handed over as decimal seconds with
    microseconds (`1798195811.103669`);
  - no sheet when the date was the `NSDate` Foundation reads from the file.
    AppKit then calls `writeToURL:…`, and answering `NSUserCancelledError`
    shows nothing.

  So D2.4 works, but the date must reach AppKit without losing precision.
- **A file deleted with `rm` is not reported.** No callback arrives and the
  window goes on showing the name, also after reactivation (runs 1 and 2).
  Moving to the Trash in Finder arrives as a move to `~/.Trash/…`, and closing
  that document then notes the Trash path as a recent item.
- **A spurious `presentedItemDidChange` arrives about 1 s after every open.**
- `-close` runs twice per close, the second time from inside the first: the
  window closes, which closes its document.
- Deactivating the app calls `autosaveWithImplicitCancellability:` on every
  document. On a clean shell it writes nothing.
- An open document did not stop Finder from ejecting its volume, and no
  warning appeared, although `isEntireFileLoaded` answers false.
- AppKit also adds Close All, Share, Quit and Keep Windows, the window tiling
  and the tab items to menus made in code.
- Telling Finder to `open` a file through AppleScript is refused on this
  system ("The application “osascript” does not have permission to open …").
  Tests should select the file and press ⌘O.

### Threads (decision 0006 D3.3)

Queue for every off-main call: `NSDocument File Presenting`. Union of all runs.

| Override | Main | Off main |
|---|---|---|
| `presentedItemDidChange` | never | always |
| `presentedItemDidMoveToURL:` | never | always |
| `relinquishPresentedItemToReader:`, `…ToWriter:` | never | always |
| `+autosavesInPlace` | mostly | 3 of about 220 |
| every other override that was called | always | never |

Never called: `accommodatePresentedItemDeletionWithCompletionHandler:`,
`savePresentedItemChangesWithCompletionHandler:`, `updateChangeCount:`,
`revertToContentsOfURL:ofType:error:`. That is five off-main selectors against the ruling's
alarm level of about a dozen. "Main" is what was observed, not a promise by
Apple.

### The Move To panel

`moveDocument:` on the shell shows "Cannot display the move panel. …
(com.apple.ViewBridge error 14.)", log name `NSViewBridgeErrorServiceBootstrap`,
every time it was tried (runs 1–5). What it is **not**:

- not the machine: TextEdit shows the panel there (run 2);
- not the ad-hoc signature, and not autosaving in place: an Xcode-built,
  ad-hoc signed Swift app with a small `NSDocument` shows it (run 4);
- not the empty writable types: the same with AppKit's default (runs 3, 4);
- not panels in general: our Open panel appears (run 2).

- none of these, each undone alone and then most of them together
  (`scripts/s1-move-panel.sh`, run 5): sending the action from the command
  pump instead of the menu, the toolbar, `isEntireFileLoaded`,
  `autosavesInPlace`, `LSMinimumSystemVersion` and the binary's minimum
  version 11 against 14, missing `CFBundleDevelopmentRegion` and
  `CFBundleSupportedPlatforms`.

AppKit's log shows it connecting to `com.apple.appkit.xpc.documentPopoverViewService`
and giving up about 0.6 s later; the hint in the error is redacted. The cause is
**not known**. What still differs from the control: our `NSDocumentController`
subclass, the declared document types, the other `NSDocument` overrides, and
the process being Rust. Next to try: remove the overrides in halves. The move underneath works: `moveToURL:` was called
directly and by the title-bar rename. The Where pop-up in the title popover was
not tried.

## S2: Cocoa Scripting

**Question.** Can Cocoa Scripting be driven from `define_class!` classes plus
an sdef?

**Built.** `spikes/macos/s2-scripting`: D5's shape, with a five-entry and a
100,000-entry document, probed with `osascript`.

| Checklist item | Verdict | Evidence |
|---|---|---|
| `name of front document` | pass | `photos.zip` |
| `count (entries of document 1 whose name ends with ".raw")` | pass | `3` |
| A verb that starts a job and returns its result | pass | `suspendExecution`, 0.4 s timer, `resumeExecutionWithResult:`; `photos.zip: 5 entries tested, 0 damaged` after about 520 ms |
| By name, id, index, range, `exists`, two-test `whose` | pass | also through JavaScript for Automation |
| Objects returned to the script | pass | `document id doc-1`, `entry id e-0 of document id doc-1` |
| Scalar (`NSInteger`) properties through KVC | pass | boxed as for a compiled class |
| Errors | pass | `scriptErrorNumber` and our message reach the script; bad index −1719, read-only −10006 |
| Off-main calls | none seen | |

### Facts to build on

- **A verb aimed at one of our objects needs a `responds-to` in that object's
  class**, or it fails with −1708 before any of our code runs (run 1). Apple's
  [Script Commands](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_script_cmds/SAppsScriptCmds.html)
  says the command falls back to `performDefaultImplementation` "if no
  receiver can perform the desired action"; for a direct parameter of our own
  class it did not. What each declaration does (run 3):

  | sdef | Result |
  |---|---|
  | direct parameter `document` or `specifier`, no `responds-to` | −1708 |
  | `<responds-to><cocoa method="handleX:"/>` | the document's method runs |
  | `<responds-to><cocoa method=""/>` | `performDefaultImplementation` runs, receiver evaluated |
  | direct parameter `any` | `performDefaultImplementation` runs, but gets a raw descriptor |
  | the document as a named parameter | `performDefaultImplementation` runs, argument evaluated |

  The empty method keeps D5.3's one command class for every verb. That it is
  accepted is observed, not documented.
- **Containers need `valueIn<Key>AtIndex:`.** With only `-entries`, a `whose`
  over 100,000 entries rebuilt the whole array for each match and did not
  finish in 120 s. With the indexed accessor, 1.7 s; with the array cached as
  well, 1.1 s. One entry by name: 1.5 s and 0.9 s. By id, with
  `valueIn<Key>WithUniqueID:`: about 0.1 s.
- The same filter as a verb of ours took about 0.1 s. The main thread is busy
  for the length of a `whose`, so a filtering verb is worth offering.
- AppleScript coerces: `suffix 5` arrives as text.
- A suspending verb sent from a script **inside our own process** returns an
  error to that script at once (23 ms); the job still ends normally.

### Automation consent on hosted runners

The first Apple event from `osascript` to our app **hangs**, behind a prompt
that names the runner's agent, not `osascript`:

![The consent prompt](assets/macos-spike-s2-consent-prompt.png)

Two remedies work; both were used only on the throwaway runner.

1. **Press Allow through System Events**, whose own consent the image already
   has: process `UserNotificationCenter`, button "Allow" (runs 1 and 4). It
   changes nothing by hand. Use this one.
2. **Insert rows into both TCC databases before the first event**: copies of
   the image's own Finder rows with our bundle id as the target (run 3; no
   prompt appeared). It needs System Integrity Protection off, which it is on
   this image (`csrutil status`: disabled).

The second is how the image itself is provisioned
([configure-tccdb-macos.sh](https://raw.githubusercontent.com/actions/runner-images/main/images/macos/scripts/build/configure-tccdb-macos.sh))
and what others do in jobs
([TestCafe issue 6789](https://github.com/DevExpress/testcafe/issues/6789)).
`docs/research/macos.md` §5.3 quotes Apple on macOS 27 closing the local
database to apps, so it may stop working. Events a process sends to itself
need no consent (seen in every S2 run).

## S3: App Intents without Xcode's build system

**Question.** Does Shortcuts list and run an action from a Swift static library
that `swiftc` built and Cargo linked into a Rust executable?

**Built.** `spikes/macos/s3-intents` and `scripts/build-s3.sh`: `swiftc` with
constant-value extraction, `libtool`, `cargo build`, and
`appintentsmetadataprocessor` run by hand with the arguments Xcode uses.

| Step | Verdict | Evidence |
|---|---|---|
| Processor accepts a build made outside Xcode | pass | writes `extract.actionsdata` with both actions and the App Shortcut |
| The system indexes it | pass | `linkd`: "✓ Completed indexing transaction for org.diogenes.spike.s3"; both ids in Shortcuts' `Tools` table |
| **Shortcuts lists the actions** | **pass**, by screenshot | below |
| **A run reaches Rust** | **not on the runner; needs a person** | refused for the signature, below |
| Metadata made before the executable exists is as good | pass for listing | `extract.actionsdata` identical, `version.json` differs in key order; run 3 bundled that early copy and Shortcuts listed it |

![Both Rust-app actions and the control in Shortcuts' library](assets/macos-spike-s3-library.png)

![Running the action](assets/macos-spike-s3-run-refused.png)

**Why the run fails.** Our process does receive the request, and the AppIntents
framework inside it calls back to `linkd`, which hangs up:

```
linkd: Not a platform binary, checking teamId...
linkd: Unable to get teamId from org.diogenes.spike.s3 PID [9513]
linkd: Rejecting invalid client due to requiresValidatedBundle
```

The control, an ordinary Swift app built and ad-hoc signed by Xcode
(`spikes/macos/s3-control`), is listed the same way and rejected with the same
three lines. So the cause is the missing team identifier and not how the Rust
app is built. That a build signed with a team identifier runs is the
**expected** result; it has not been seen. The runner has no signing identity,
and none was made up to get past the check.

The `shortcuts` command line gives a check without the window:
`shortcuts list --show-identifiers`, then
`shortcuts run <id> --output-path out.txt`.

## For the owner: what to check on your own Mac

About ten minutes. You need full Xcode, `rustup`, and a signing identity. A
free Apple ID is enough: Xcode › Settings › Accounts › Manage Certificates ›
+ › Apple Development. Nothing below touches privacy settings.

1. `security find-identity -v -p codesigning` lists an "Apple Development: …"
   line.
2. Build and sign:

   ```sh
   cd spikes/macos
   S3_SIGN_IDENTITY="Apple Development" scripts/build.sh s3
   codesign -dv build/DiogenesSpikeS3.app 2>&1 | grep TeamIdentifier
   ```

   The last line must show a ten-character identifier, not "not set". A warning
   that the *control* app did not build can be ignored.
3. `open build/DiogenesSpikeS3.app`. Its window should say `Built`.
4. In Shortcuts: File › New Shortcut, Edit › Search Actions, type "Diogenes".
   Two actions should be listed: "Ping Diogenes Spike" and "Count Archive
   Entries (Diogenes Spike)".
5. Double-click Ping and press Run. **Pass:** it returns "pong from Rust, pid …".
   **Fail:** "couldn't communicate with the app"; then keep the output of
   `log show --last 2m --info --debug --predicate 'process == "linkd"' | grep -i -A1 -B3 reject`.
6. Quit the spike app and run the shortcut again. The system should launch it.
7. New shortcut with Count Archive Entries, choose any zip. It should return
   "Rust was handed "/…", size … bytes". Note whether that path is your file or
   a copy: the runner could not show this.
8. The Move To panel, which failed for us on the runner:
   `scripts/build.sh s1 && open -a "$PWD/build/S1Document.app" some.zip`, then
   File › Move To…. Then click the title and try the Where pop-up. Note which
   of the two work.

Afterwards, delete the test shortcuts and `build/`.

## Gaps in the published bindings

Both follow Apple's headers, which call these nonnull. Both ended the process.

| Where | What happens | What we do |
|---|---|---|
| `NSWindowRestoration`'s `restoreWindowWithIdentifier:…` takes `&NSUserInterfaceItemIdentifier` | AppKit passes nil for a window without an identifier; first use crashed on every relaunch | declare the override with `Option<&…>` |
| `NSAppleScript::executeAndReturnError` returns `Retained<…>` | nil whenever the script fails; the binding panics | `msg_send!` with `Option<Retained<…>>` |

Nothing else was missing. `define_class!` also checked every override's
signature at registration, in debug builds.

## Corrections to earlier documents

- `macos.md` §1.3, Open Recent ("only populates the submenu if the menu
  carries the private name"): not so on macOS 26.
- `macos.md` §8.8 item 11 (the same doubt): settled.
- `macos.md` §3.2 ("no example of Cocoa Scripting implemented from Rust"):
  `spikes/macos/s2-scripting` is one.
- Decision 0006, "Only changes that go through a file coordinator result in
  notifications" (Apple, on `NSFilePresenter`): `NSDocument` also reported an
  uncoordinated `mv`, rename-over and append. It did not report `rm`.
- Decision 0006 D2.2 gives `isEntireFileLoaded` false for the eject warning.
  None was seen when Finder ejected the disk image.

## Not checked

- macOS 27, Intel, a sandboxed app, a build signed with a team identifier.
- Moving a file while a job runs on it (0006 Deferred 6).
- A real download by a browser; the quarantine attribute was set by hand.
- Whether the action's file parameter hands over the original or a copy.

## The owner's check on a real Mac (2026-12-25)

Reported by the project owner after following "For the owner" above on their
own Mac, with the S3 spike signed by an Apple Development identity. Their
macOS version and hardware were not stated; ask before relying on a detail
that could vary with either. Steps 1–7 only; step 8 (Move To…) is still to
come.

| Step | Asked | What the owner saw |
|---|---|---|
| 5 | Does running "Ping Diogenes Spike" return? | **Yes.** (Implied by the next row: the action answered "pong".) |
| 6 | After quitting the spike app, does running the shortcut launch it? | The shortcut **did pong**, but the app **did not visibly launch**. |
| 7 | Does "Count Archive Entries" work, and is the path the user's file or a copy? | **It worked, and it is not a copy**: the path handed to Rust was exactly the file's own path, prefixed with `/.nofollow/`. |

What this settles:

- **S3 passes in full.** An App Intents action declared in generated Swift,
  compiled outside Xcode's build system into a static library and linked into
  a Rust binary, is listed by Shortcuts *and runs*, once the app carries a
  team identifier. The remaining doubt after the runner results was only the
  signature, and that is what it was. Decision 0006's Shortcuts design stands
  with no fallback.
- **The system launches the app to run an action without showing it.** The
  spike's intent does not ask to be opened when run, and the owner saw no
  window or Dock activity, yet the Rust code answered. So an intent must not
  assume there is a window, a foreground app or a user watching: this is the
  `Unattended` case of decision 0013, as ruled, and anything an intent starts
  must be able to finish (or report) with no UI. What becomes of the launched
  process afterwards (does it stay running; does it appear in the Dock later)
  was not observed.
- **A file parameter is the original, in place**, not a copy in a temporary
  directory. An intent that modifies the archive modifies the user's file.

What it raises:

- **The `/.nofollow/` prefix.** This is a path form macOS 26 gives to
  security-scoped URLs. Apple's guidance in the developer forums is to treat a
  `.nofollow` path as already canonical and use it as it is; the same threads
  record a Foundation bug in which a trailing slash turns `/.nofollow/` into
  `/.nofollow`, so that a bookmark for the root volume resolved to an empty
  directory after the 26.1 update.
  ([thread 798402](https://developer.apple.com/forums/thread/798402?answerId=866204022),
  [thread 806617](https://developer.apple.com/forums/thread/806617),
  [thread 799829](https://developer.apple.com/forums/thread/799829))
  Confidence: the forum threads were found by search on 2026-12-25 and read in
  summary, not in full; that Shortcuts in particular hands over such a path is
  the owner's observation, and no Apple document was found that says so.
  Consequences for the design, none of them yet ruled:
  - The path must be used **as given**: not normalised, not stripped of the
    prefix, not re-joined in a way that could add or drop a trailing slash.
    Stripping it would also discard the no-symlink guarantee it expresses.
  - **The same file now has two spellings.** Opened from Finder it is
    `/Users/…/a.zip`; handed over by Shortcuts it is `/.nofollow/Users/…/a.zip`.
    Decision 0013's "already open" check, and anything else that asks whether
    two `DocumentLocation`s are the same file, cannot compare path text on
    macOS. It has to compare file identity (the file's resource identifier, or
    device and inode), which is also the only thing that is right for
    hard links and for case-insensitive volumes.
  - What is shown to a person (window title, recent documents, messages) must
    not show the prefix.
  - Whether the worker process of decision 0008 can open a `/.nofollow/` path
    handed to it by the app, and whether the access the path represents
    survives being passed to another process, is not known.

### The owner's machine, and the Move To… panel (2026-12-25, later the same day)

The owner's check above was made on **macOS 27.3.1, on a 13-inch MacBook Air
(M4, 2025; model identifier Mac16,12)**. So the Shortcuts results, the hidden
launch and the `/.nofollow/` prefix are observations of **macOS 27**, one
major version newer than the hosted runner's macOS 26.7.3.

Step 8, File › Move To… in the S1 document spike, on the same machine:

> `Cannot display the move panel`: `The operation couldn't be completed.
> (com.apple.ViewBridge.error error 14.)`

- This is the same failure the runner showed on macOS 26, now on macOS 27 and
  on the owner's own hardware with an interactive session, so it is not an
  artefact of the hosted runner.
- The error is from ViewBridge, the system service that hosts panels drawn by
  another process. The panel is therefore failing to be *presented*; the
  spike's document code is not what reports the error. Why AppKit's remote
  panel refuses our shell while an ad-hoc signed Swift app shows it (see "The
  Move To panel" above: nine differences were undone without effect) is still
  unexplained.
- Not reported: whether the Where pop-up in the title-bar popover works on
  this machine (the other half of step 8).
- Consequence, unchanged from the spike results: Move To… is not planned on
  macOS until this is understood (the macOS idiom rules already leave it
  out), and Rename and the title-bar popover are what the document shell
  offers for moving a file.
