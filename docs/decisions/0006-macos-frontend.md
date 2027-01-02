# Decision 0006: macOS frontend — the core owns the archive session, `NSDocument` is its file-identity shell, and Swift is one generic runtime plus generated declarations

## Status

Decided 2026-12-24; litigated.
Motion: `motions/06-macos-frontend.md`. Briefs: `briefs/06-for.md`, `briefs/06-against.md`.
Outcome: **synthesis**.

- Document architecture: the *for* side wins the framework question (`NSDocument`, yes).
  The *against* side wins the ownership question (the core owns the lifecycle; the AppKit
  object decides nothing) and most of the type shape that follows from it.
- Swift: the *for* side wins the venue (in the app's process, not an extension) and the
  tiering (absent is allowed, and loud). The *against* side wins the composition (one
  checked-in generic runtime plus generated declarations, in place of "no hand-written
  Swift") and the rule that a release may not depend on what the build host happened to
  have.

Both briefs were written when no rulings existed. Decisions 0003 (store) and 0008 (jobs) now
bind this one. They conflict with neither side's main line, they settle two of the disputed
points before argument (see "Why"), and this record asks 0003 for one added `Message`
variant and three intents (D1.3). Nothing here was run on a Mac; every AppKit behaviour below that is not
quoted from Apple's documentation is listed under S1–S3 with what to do until it is.

Crate and file names are provisional on motion 09. Type names, Objective-C class names and
the dependency rules are not.

## Decision

### D1. Who owns an open archive

1. An open archive is a document in the `Store` (0003 D1), keyed by `DocumentId`, and its
   contents change only through jobs (0008 §1.4). **No AppKit object owns contents, edited
   state, undo, or the answer to "may this close".** This is the same sentence 0008 §6 says
   about job facilities: platform document facilities are *views* of the store's documents.

2. Where a document lives is a case, not an assumption:

   ```rust
   // the abstraction crate; no platform dependencies
   /// Where an open document lives. Not every document has a file a user can point at.
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub enum DocumentLocation {
       File(PathBuf),
       /// An archive opened from inside another open archive. The bytes sit in a temporary
       /// extraction that the user must never be shown as a place.
       Nested { outer: DocumentId, entry: EntryId },
   }

   /// When an edit reaches the file. `WriteThrough` is what 0008 implements (every mutation
   /// is a job that replaces the archive). It is the only variant in v1; a staged policy is
   /// added by the decision that implements it (see Deferred 1), not reserved in advance.
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum DocumentCommitPolicy { WriteThrough }

   /// What "open this" means is a decision (setting, origin, caller), not a fact about the file.
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum OpenDisposition { Browse, ExtractBeside, ExtractSmart, Ask }

   /// Facts a platform reports about the file behind a document. Hints, never authority:
   /// the store verifies by job (0008's `JobArchiveFingerprint`) before believing any of them.
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub enum DocumentFileEvent {
       MovedTo(PathBuf),
       ContentsMayHaveChanged,
       Vanished,
   }
   ```

   Motion 02 may add `DocumentLocation` variants (a not-yet-placed new archive, for one).
   The macOS rule below is written against "`File` or not `File`", so it does not change.

3. Required of the store's vocabulary (motion 02 names them finally; the shape is fixed
   here): `Intent::OpenRequested { location, origin: OpenOrigin }`,
   `Intent::CloseRequested { document }`, `Intent::QuitRequested`, and
   `Message::DocumentFile { document: DocumentId, event: DocumentFileEvent }`. The last is
   an addition to 0003 D3's `Message` enum: it is posted with `StoreInbox::post` because
   AppKit delivers file-presenter callbacks off the main thread (D3.2).
   `OpenOrigin` is `FileManager | OpenPanel | Recents | Restoration | Automation | DragAndDrop`.
   The store chooses the `OpenDisposition`; no realiser does.

### D2. `NSDocument`: yes, as a shell, for documents that have a file

AppKit through `objc2`, zero nibs (uncontested). Then:

1. **A document whose location is `File` is represented by one `MacosDocument`**, an
   `NSDocument` subclass defined in Rust. **A document whose location is not `File` has no
   `NSDocument`**: it is shown by the same window controller with `document == nil`,
   `representedURL == nil`, `isRestorable == false`, and is never noted as a recent item.
   If such a document later gains a `File` location, the realiser opens a `MacosDocument`
   for it through D4.1 with `display: false` and hands it the existing window controller
   with `addWindowController:`.

2. `MacosDocument` declares, as constants:

   | Override | Value | Why |
   |---|---|---|
   | `+autosavesInPlace` | `true` | What the window shows is what is on disk and there is no Save: the truthful declaration under `WriteThrough`. Brings the title-bar rename/move affordances (S1 confirms). |
   | `+preservesVersions` | `false` | Documented as supported; Versions of a 40 GB archive is not wanted. |
   | `+canConcurrentlyReadDocumentsOfType:` | `false` | Reading does no I/O, so there is nothing to make concurrent. |
   | `-isEntireFileLoaded` | `false` | True of us, and what `NSDocument` uses "to prevent volume ejection or warn the user when a partially loaded file disappears". |
   | `hasUndoManager` (set in `init`) | `false` | No undo under `WriteThrough`. |
   | `-writableTypesForSaveOperation:` | empty | Save As, Export and Duplicate would make AppKit call our write path on its own schedule. Not offered in v1. |

3. **The shell is never dirty and never does I/O.** It never calls `updateChangeCount:`.
   `readFromURL:ofType:error:` returns `true` after binding the object to the store's
   `DocumentId` for that path; listing is a `List` job the store already started. No
   override may read archive bytes, `stat`, or wait (0003 D7.5, 0008 §1.4). An AppKit
   command that would need bytes on AppKit's schedule (Duplicate, Save As, Revert) is
   disabled through `validateUserInterfaceItem:` and is absent from the generated menus.
   Rename and Move To stay: AppKit performs them as a coordinated file-system move and
   reports the result, which arrives as `MovedTo`.

4. After each committing job ends, the realiser sets `fileModificationDate` from the
   modification time carried in the job's commit report (data from `JobEnd`; no `stat`), so
   AppKit does not take our own write for somebody else's.

### D3. Thread rule for `MacosDocument` (structural, not by comment)

`objc2-app-kit` types `NSDocument` as `MainThreadOnly`, so the subclass must be too, while
AppKit calls parts of it on other threads. Therefore:

1. **Every instance-method override in `MacosDocument`'s `define_class!` block takes
   `this: *const Self`. A `&self` receiver is forbidden there** (a test greps the block).
   Each override starts by asking `MacosDocument::on_main(this) -> Option<&Self>`
   (`MainThreadMarker::new()` then deref). Class-method overrides return constants and touch
   nothing.

2. Ivars are two parts with different types:

   ```rust
   #[derive(Debug)]
   struct MacosDocumentIvars { shared: Arc<MacosDocumentShared>, main: MacosDocumentMain }

   /// All that an override may touch off the main thread. `Send + Sync` by its field types.
   #[derive(Debug)]
   struct MacosDocumentShared { inbox: StoreInbox, document: OnceLock<DocumentId> }

   /// Reachable only through `on_main`. Holds the `StoreHandle` and window state.
   #[derive(Debug)]
   struct MacosDocumentMain { /* StoreHandle, Weak<MacosArchiveWindowController>, … */ }
   ```

   `presentedItemDidMoveToURL:`, `presentedItemDidChange` and
   `accommodatePresentedItemDeletionWithCompletionHandler:` call `super` and then
   `shared.inbox.post(Message::DocumentFile { .. })`. They never reach `main`.

3. An override that finds itself off the main thread and has no off-main path writes a
   diagnostic naming the selector and returns the conservative value. S1 logs the thread of
   every override once, and that table goes into `docs/research/macos.md`.

### D4. Lifecycle mapping

`MacosDocumentController` is an `NSDocumentController` subclass defined in Rust and
installed before `NSApplication` is created.

| Event | What AppKit does | What our code does |
|---|---|---|
| **1. Open a file** (Finder, Dock, open panel, Open Recent, Resume, AppleScript `open`, a drop, or the store itself) | calls `openDocumentWithContentsOfURL:display:completionHandler:` (or `reopenDocumentForURL:…` on Resume) | **The one funnel.** Both overrides: if the store has no document for the path, `dispatch(Intent::OpenRequested { .. })` and read back synchronously (0003 D4.2). If there is still none (the disposition was an extract, or the store refused), complete with `NSUserCancelledError` and stop: a job is running and no window is wanted. Otherwise call `super`, which instantiates `MacosDocument`. A document the *store* created with a `File` location reaches AppKit by the `ChangeSink` calling this same method. |
| **2. Window appears** | `makeWindowControllers` | creates `MacosArchiveWindowController`, which realises the document scene from store state. It shows `Listing` immediately; rows arrive as transitions (0003 D5). Password and conflict prompts are sheets on this window. |
| **3. Recents** | `NSDocument` notes the URL itself | nothing. The File menu carries an Open Recent item; S1 confirms AppKit fills it without a nib. If it does not, fill it from `recentDocumentURLs` (public). Never the private menu name. |
| **4. Renamed or moved** (Finder, title bar, Move To) | follows the file, retitles | post `MovedTo`; the store updates the document's location; later jobs use it. |
| **5. Changed or deleted by something else** | file-presenter callbacks, when it hears | post `ContentsMayHaveChanged` / `Vanished`. The store verifies with a job and re-lists or shows the failure. The shell never reverts by reading. |
| **6. Close requested** (close button, ⌘W, AppleScript `close`) | asks the document (never dirty: yes at once), then the window delegate | `windowShouldClose:` returns `false` and dispatches `Intent::CloseRequested`. The store decides (running jobs raise a prompt). When the document leaves the store, the `ChangeSink` calls `-[MacosDocument close]` (or `-[NSWindow close]` for a document-less window). One decision, in `update`, tested on Linux. |
| **7. Quit** | `applicationShouldTerminate:` | dispatch `Intent::QuitRequested`, return `NSTerminateLater`; reply with `replyToApplicationShouldTerminate:` when the store has decided. With jobs running, the store's prompt is realised as an app-modal `NSAlert`; confirming it aborts and cleans (0008 `AbortAndClean`). Sudden and automatic termination are not enabled. |
| **8. Relaunch** | restores document windows through the document controller | funnel 1 with `OpenOrigin::Restoration`. Document-less windows are not restored. |

`Info.plist` (generated): `CFBundleDocumentTypes` with `NSDocumentClass =
DiogenesMacosDocument`; `CFBundleTypeRole` is `Editor` for formats a backend can modify and
`Viewer` for the rest (motion 07 supplies the fact).

**Class names and registration.** Pinned runtime names: `DiogenesMacosDocument`,
`DiogenesMacosDocumentController`, `DiogenesMacosArchiveWindowController`,
`DiogenesMacosScriptDocument`, `DiogenesMacosScriptEntry`, `DiogenesMacosScriptCommand`.
The Rust declarations are `MacosDocument` and so on (the `Macos` prefix of 0003 D9). The
generator that writes `Info.plist` and the sdef also writes the list of names and
`register_all_classes()`, called first in `main`. It then looks each name up in the
Objective-C runtime and aborts with the missing name and the file that cites it, because
`define_class!` registers lazily and AppKit looks these classes up by name.

### D5. AppleScript

1. Implemented in Rust on Cocoa Scripting, with a generated sdef. Four-character codes are
   stated in the central automation model, never hashed.
2. **The scripting `document` is our class, not `NSDocument`.** The sdef declares
   `document` with the standard terminology and codes and `<cocoa class="DiogenesMacosScriptDocument">`;
   the application's `documents` element is served by the app delegate
   (`application:delegateHandlesKey:`) from the store, so a `Nested` document is scriptable
   like any other and the object model is the same one D-Bus and COM expose. Scripting
   objects are thin references (`DocumentId`, `EntryId`) that read through `StoreHandle`;
   they hold no state. This also keeps the two unproven surfaces (D2 and D5) independent:
   either spike can fail without taking the other with it.
3. One `NSScriptCommand` subclass, `MacosScriptCommand`, serves every verb and dispatches on
   the command description. Apple events arrive on the main thread, so it calls the
   `StoreHandle` directly; a verb that starts a job uses `suspendExecution` and
   `resumeExecutionWithResult:` (0003 D8.3) and `JobPromptRoute::Unattended` (0008).
4. If S2 shows that Cocoa Scripting cannot be driven soundly from `define_class!` classes,
   the fallbacks are, in order: answer KVC dynamically (`valueForKey:` in Rust); a small
   generic Objective-C shim, recorded with its reason. Never hand-resolved object
   specifiers, and never dropping the dictionary.

### D6. The Swift budget

1. **Policy.** No SwiftUI. No Objective-C in v1 (D5.4 is the one pre-declared exception).
   Swift exists for App Intents only, in exactly two forms:
   - **one checked-in, generic runtime**, `crates/diogenes-macos/swift/DiogenesIntentsRuntime.swift`,
     with its C header `swift/include/diogenes_intents.h` and module map. It marshals
     `IntentFile` to path bytes, maps status to thrown errors, and bridges the C callback to
     `async`. It names no concept of any app and compiles alone against the header;
   - **generated declarations**, emitted from the central automation model into the build
     directory and never committed. Each is one `AppIntent` struct whose `perform()` is a
     single call into the runtime, plus the `AppShortcutsProvider`.

   `cargo xtask check-platform-sources` holds an allow-list of every non-Rust source file in
   the repository, each with its written justification, and fails on anything else. That
   list is where "a cost to be justified each time" is paid.

2. **Venue: in the app's process.** `swiftc` compiles runtime plus declarations into one
   static library that is linked into the main executable. Not an App Intents extension.

3. **The only symbols Swift may call:**

   ```rust
   // crates/diogenes-macos/src/intents_abi.rs
   #[repr(C)] #[derive(Debug, Clone, Copy)]
   pub struct DiogenesIntentBytes { pub ptr: *const u8, pub len: usize }

   #[repr(u32)] #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum DiogenesIntentValueKind { Absent, Boolean, Integer, Text, FilePath, List }

   /// Text is UTF-8. FilePath is the file-system representation, bytes, never a lossy string.
   #[repr(C)] #[derive(Debug, Clone, Copy)]
   pub struct DiogenesIntentValue {
       pub kind: DiogenesIntentValueKind,
       pub boolean: bool, pub integer: i64, pub bytes: DiogenesIntentBytes,
       pub items: *const DiogenesIntentValue, pub item_count: usize,
   }
   #[repr(C)] #[derive(Debug, Clone, Copy)]
   pub struct DiogenesIntentArgument { pub name: DiogenesIntentBytes, pub value: DiogenesIntentValue }

   #[repr(u32)] #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum DiogenesIntentStatus { Completed, Failed, Cancelled, UnknownVerb, BadArguments }

   pub type DiogenesIntentCompleted = unsafe extern "C" fn(
       context: *mut c_void, status: DiogenesIntentStatus,
       result: *const DiogenesIntentValue, message: DiogenesIntentBytes);

   /// Callable from any thread. Returns without blocking. Calls `completed` exactly once,
   /// from any thread; pointers passed to it are valid only for that call.
   #[unsafe(no_mangle)]
   pub unsafe extern "C" fn diogenes_intents_invoke(
       verb: DiogenesIntentBytes,                       // the verb's stable string id from the model
       arguments: *const DiogenesIntentArgument, argument_count: usize,
       context: *mut c_void, completed: DiogenesIntentCompleted);

   #[unsafe(no_mangle)] pub extern "C" fn diogenes_intents_abi_version() -> u32;
   ```

   Verbs are named by string, not by number: a stale Swift artefact then fails with
   `UnknownVerb` and a message instead of calling the wrong verb. The function routes to
   `StoreInbox::request` (0003 D8.2); jobs it starts are `Unattended`. The `StoreInbox`
   must exist before `NSApplication` runs, because the system may launch the app only to
   perform an intent. AppleScript commands, intents, and later D-Bus and COM all end in the
   same store request.

4. **Tiers.** The Shortcuts capability is built when the host is macOS with Xcode
   (`swiftc` and `appintentsmetadataprocessor` found through `xcrun`); `Metadata.appintents`
   goes into `Contents/Resources`. On any other host the app builds without it and says so
   in three places: the build output (naming the missing tool), a compiled-in
   `ShortcutsSupport::NotBuilt { reason }` written to the diagnostic log at launch, and the
   same value readable through the automation surface.
   `cargo xtask bundle --require shortcuts` turns absence into an error, and release builds
   always pass it. A cross-built development bundle may lack Shortcuts; a release may not.

5. **Cacheable by construction.** The Swift artefacts are a pure function of (runtime
   source, generated declarations, C header, Swift version, SDK version). `xtask` writes
   the hash of those inputs beside the outputs. Nothing fetches or commits a cache yet
   (Deferred 4).

### D7. Order of work on macOS

- **M0.** `MacosArchiveWindowController` realising the document scene with no `NSDocument`
  (needed for `Nested` regardless).
- **S1, S2** on a hosted macOS runner or the owner's Mac, before anything further is built
  on `NSDocument` or Cocoa Scripting. **S3** (Shortcuts) after S2, since both sit on the
  automation model. Each writes its findings to `docs/research/macos.md`.

## Why

**The briefs agree on more than they dispute.** Both put the listing in a job, both keep
I/O out of AppKit's read and write callbacks, both generate the sdef and the intents from
the central model, both end every external caller in one Rust entry point, neither wants
"no Swift". And 0003 and 0008 have since made the *against* brief's central principle
binding law: one store owns document state, and every mutation is a job that replaces the
archive. The *for* brief had already drawn that conclusion ("a shell around a core session
that owns no bytes"). So the *against* brief's two best cases, §4.1 (the 40 GB save) and
§4.2 (the stalled read), are objections to an `NSDocument` that nobody is now proposing.

**What is left is narrower: given a core-owned session, is the macOS object for a
file-backed one an `NSDocument`?** Yes, for three reasons.

1. *VISION asks the adapter to own the idiom, and on the Mac the idiom for "a window about
   a file" is this class.* The *against* table is right that the proxy icon, recents, tabs
   and restoration have other public doors. It then lists what has none: the title-bar
   rename and move, File › Rename and Move To, following a file that moves, the eject
   warning, and Resume reopening files in a sandbox without bookmarks of our own. Those are
   "behaviours users expect without knowing they expect it", and CLAUDE.md's rule is that a
   hard native route gets a shim or a recorded limitation *when it is blocked*, not when it
   is merely unproven. It is not blocked: Splat ships an `NSDocument` subclass in Rust on
   the published `objc2` line with Rename, Move To, Duplicate and Open Recent.

2. *The costs the against side priced are real but bounded, and D2–D3 bound them.* A shell
   that is never dirty has no save pipeline to duplicate. A shell that reads nothing has no
   concurrent-read soundness question. The remaining hazard, AppKit calling a
   main-thread-typed object off the main thread, is handled the way Splat handles it but as
   a rule on the receiver type instead of a comment.

3. *The choice is cheap to reverse, in both directions, and the ruling keeps it so.* The
   core sees `Intent`s and `DocumentFileEvent`s, never an `NSDocument`. Scripting does not
   touch it (D5.2). The window controller works without it (D2.1, M0). If S1 fails, the
   *against* brief's design drops into `document.rs` and nothing outside the macOS crate
   notices. Starting from the fuller platform behaviour and retreating on evidence is the
   right way round for a project whose measure is "feels like an app Apple or Panic would
   ship".

**Why the against side's shape is nevertheless what the core gets.** Location as an enum,
open disposition as a decision, close approval as one core function, and no second owner
are what make the shell honest. The *for* brief's `DocumentFileEvent` mixed file facts with
user intents (`Opened`, `CloseRequested`); those are intents and go through `dispatch`. Its
sketch also typed `presentedItemDidMoveToURL:` with a `&self` receiver, which is exactly
the unsoundness the *against* brief warned of (see corrections). And routing the scripting
`document` through `NSDocument`, as the *for* brief wanted, would have left `Nested`
documents out of the object model and tied two unproven surfaces together.

**Why intents run in the app.** The reference Mac archiver ships six actions, and one of
them, "Open Archive in BetterZip", brings the app forward; Apple documents that the
foregrounding switch "generates an error if the app intent runs in an app extension". An
extension would also be a second process with its own store and job host, against the
grain of 0003 D8, would have to be sandboxed while the app's own sandbox story is deferred
(0008 Deferred 1), and has no existence proof outside Xcode, where the in-process static
library has two (Perry, ferrokit-build). The *against* brief conceded the in-process shape
as its own fallback. "The main executable contains no Swift" is not something VISION asks:
its concern is where app logic and UI definition are *written*.

**Why a checked-in runtime and not "no hand-written Swift".** The *against* brief is right
that a Swift template inside a Rust string is hand-written Swift that no Swift tool sees
until a Mac builds it, and the *for* brief's own sample calls a `DiogenesBridge` that would
have had to come from such a template. A generic file that exposes a toolkit facility to
Rust is precisely the shim VISION permits. The invariant worth enforcing is not "zero Swift
files" but "no Swift names an app concept, and every non-Rust file is on a list with its
reason".

**Why absent-and-loud, plus `--require`.** The metadata processor runs only on macOS with
Xcode; that is a fact about Apple's tools, and refusing to build elsewhere would end
cross-compilation for one feature. The *against* objection, that the build host should not
decide what ships, is met where it matters: a release cannot be made without the
capability. The cache that would let Linux assemble a complete bundle is sound in
principle and is deferred only because nobody has yet shown that Shortcuts lists an action
from a build made outside Xcode at all.

## What was checked

All on 2026-12-24, from Linux. Apple reference pages were read through their documentation
JSON (`https://developer.apple.com/tutorials/data/documentation/<path>.json`).

- **Splat** cloned at `e1bb65ea93af4822b04f180f3bb70fdd2b527309` (2026-12-18),
  <https://github.com/sventmueller/splat>. Confirmed for both briefs: `src/document.rs`
  defines `MdDocument` with `#[unsafe(super(NSDocument))]`, `#[thread_kind = MainThreadOnly]`,
  `#[name = "MDDocument"]` on `objc2 = "0.6.5"`, `objc2-app-kit = "0.3.2"`; the comment the
  *against* brief quotes is there verbatim; `readFromData:ofType:error:`,
  `updateChangeCount:`, `presentedItemDidChange`, `canAsynchronouslyWrite…` and
  `dataOfType:error:` take `this: *const Self`; `src/main.rs` calls `MdDocument::class()`
  before installing the controller, with the comment the *for* brief quotes; `src/menu.rs:68`
  says AppKit adds the Open Recent submenu itself (a code comment, not an observation of
  mine); no `.swift`, `.m`, `.mm`, `.h`, `.xib` or `.nib` in the tree. Also found: its
  `presentedItemDidChange` is commented "on the queue of the file presenter, but keeps
  showing the old text", and it re-checks one second later because "a change within about
  half a second after Splat's own save comes without a report of its own".
- **`NSDocument` thread kind**: `type ThreadKind = dyn MainThreadOnly`; `autosavesInPlace`
  and `preservesVersions` take a `MainThreadMarker`.
  <https://docs.rs/objc2-app-kit/0.3.2/objc2_app_kit/struct.NSDocument.html>
- **`autosavesInPlace`**: "AppKit invokes this method at a variety of times, and not always
  on the main thread." <https://developer.apple.com/documentation/appkit/nsdocument/autosavesinplace>
- **`preservesVersions`**: default is `[self autosavesInPlace]`; "You can override it and
  return false to declare that NSDocument should not preserve old document versions";
  doing so "disables version browsing and `revertToSaved(_:)`".
  <https://developer.apple.com/documentation/appkit/nsdocument/preservesversions>
- **`isEntireFileLoaded`**, **`fileModificationDate`**, **`representedURL`**,
  **`noteNewRecentDocumentURL(_:)`**, and the `NSDocumentController` overview ("useful in
  apps that don't use subclasses of NSDocument"): all as the briefs quote them.
- **Close order**: "When a window is closing, the document is asked before the window
  delegate to approve the closing." `canClose(withDelegate:…)`: "If the document is not
  dirty, this method immediately calls the shouldCloseSelector callback … with true."
  <https://developer.apple.com/documentation/appkit/nsdocument>,
  <https://developer.apple.com/documentation/appkit/nsdocument/canclose(withdelegate:shouldclose:contextinfo:)>
- **Open funnel**: `openDocument(withContentsOf:display:completionHandler:)` is documented
  as overridable, registers the document as a file presenter, and says an override should
  consider `reopenDocument(for:withContentsOf:display:completionHandler:)` too.
  <https://developer.apple.com/documentation/appkit/nsdocumentcontroller/opendocument(withcontentsof:display:completionhandler:)>
- **File presenters**: messages are delivered "on the operation queue in the
  `presentedItemOperationQueue` property"; "Only changes that go through a file coordinator
  result in notifications." <https://developer.apple.com/documentation/foundation/nsfilepresenter>.
  The second sentence and Splat's comment above disagree about uncoordinated changes; S1
  settles it, and D1.2 makes the events hints so that either answer is safe.
- **Safe-save destination** "might be a hidden temporary directory"; asynchronous saving
  blocks the main thread "until … `unblockUserInteraction`"; restoration "reopens the
  document and locates its window": as quoted by the briefs.
  <https://developer.apple.com/library/archive/documentation/DataManagement/Conceptual/DocBasedAppProgrammingGuideForOSX/StandardBehaviors/StandardBehaviors.html>.
  The same page says `NSDocument` "checks for documents that are in folders where the user
  typically does not edit documents, such as the ~/Downloads folder" and may open them
  locked: archives live in Downloads, so this is in S1.
- **Sandbox**: "choosing items from the Open Recent menu, automatically expand your
  sandbox"; "when macOS resumes an app after a reboot, the sandbox is automatically
  expanded to include any items that are automatically opened". The page names neither
  `NSDocument` nor any other mechanism.
  <https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html>
- **BetterZip**: "document-based archive editor"; Normal Mode leaves the file untouched
  until Save; Direct Mode rewrites immediately and has no undo
  (<https://www.macitbetter.com/library/betterzip/docs/>,
  <https://macitbetter.com/library/betterzip/docs/direct-mode/>). Six Shortcuts actions:
  Compress Files, Extract Archive, Test Archive, List Archive Contents, Get Archive Info,
  and Open Archive in BetterZip, which "brings BetterZip to the foreground"
  (<https://macitbetter.com/library/betterzip/docs/shortcuts-app-intents/>).
- **App Intents**: Swift is the only language variant; `openAppWhenRun` is deprecated for
  `supportedModes` (macOS 26) and "generates an error if the app intent runs in an app
  extension"; `AppIntentsExtension` exists (macOS 13+); `AppIntentsPackage` (macOS 14+)
  describes intents outside the app bundle.
  <https://developer.apple.com/documentation/appintents/appintent/openappwhenrun>,
  <https://developer.apple.com/documentation/appintents/appintent/supportedmodes>,
  <https://developer.apple.com/documentation/appintents/appintentspackage>
- **ferrokit-build 0.17.3**: Swift is "compiled by swiftc into one static library, which is
  linked into the package's binaries"; for the App Intents metadata "Xcode must be
  installed; the Command Line Tools don't have it". It does not say Shortcuts was seen to
  list an action. <https://docs.rs/ferrokit-build>
- **Perry pull request 17522**: merged 2026-12-22; object linked into the executable;
  `appintentsmetadataprocessor` writes `Metadata.appintents` into `Contents/Resources`;
  "Xcode is required"; "macOS Shortcuts listing the action was not checked by hand."
  <https://github.com/PerryTS/perry/pull/17522>
- **Extensions and the sandbox**: seen only through search summaries of Apple forum threads
  (<https://developer.apple.com/forums/thread/784800>,
  <https://developer.apple.com/forums/thread/738407>): macOS app extensions must enable
  App Sandbox. Not confirmed from an Apple reference page; the forums returned HTTP 429.

**Corrections to the briefs.**

- *For*, §3: the sketch declares `presentedItemDidMoveToURL:` as `fn moved(&self, …)` on a
  `MainThreadOnly` class. Apple delivers presenter messages on the presenter's operation
  queue, and Splat receives `presentedItemDidChange` off the main thread through a raw
  pointer. The brief's claim that dropping concurrent reading "sidesteps the one soundness
  question" is therefore wrong: there are several, and the sketch walks into one. D3
  exists because of this.
- *For*, §3: overriding `writeToURL:…` so that "writing is cloning" would copy an archive
  on AppKit's schedule, outside the job engine. That contradicts 0008 §1.4 and 0003 D7.5
  (both ruled after the brief was written). D2.2 disables the path instead.
- *Against*, §4.1: "the Rust zip backend's cheap append is unreachable" through
  `NSDocument`'s write path. Under 0008 there is no cheap append to reach: Add is "always
  `WholeArchive`", a staged copy and a replace-rename. The premise is moot.
- *Against*, §1: the sentence about archives "treated like documents in other apps" is
  attributed (as a search summary) to the Direct Mode page. That page does not contain it.
  The substance is on BetterZip's main documentation page, so nothing turns on it.
- *Against*, summary: "what is lost is one title-bar popover". Its own §6 lists more
  (automatic file-presenter tracking, sandbox-aware restoration, the Rename and Move To
  commands). The summary understates the brief.
- No misquotation of a source was found in either brief.

**Not verified:** anything on macOS. In particular that a never-dirty, autosaving
`NSDocument` shows the rename and move affordances; that AppKit stays quiet when a worker
process replaces the file by rename; that a cancelled open is not presented as an error;
and that Shortcuts lists an action from a build made without Xcode's build system.

## What the losing side got right

Each side lost something; these are the points to revisit first.

*Against*, on `NSDocument`:

- **Every override on that class is a soundness review on a platform the builders cannot
  run.** D3 makes it a rule, not a guarantee. If the any-thread list keeps growing, the
  shell is costing more than it gives.
- **`NSDocument` is a large implicit state machine** (file coordination, locking in
  Downloads, autosave elsewhere, Resume). "Never dirty" is our intention; whether AppKit
  honours it everywhere is unobserved. The plain-window design has no exposure to any of
  it and is fully testable on Linux up to one AppKit call per core event.
- **A session is not always a file, and "open" is not always "show a window".** Adopted
  outright (`DocumentLocation`, `OpenDisposition`, the funnel in D4.1).
- **"Start without it; add the husk later inside the macOS crate."** The reversal is as
  cheap as the brief says. This ruling takes the other order only because the fuller
  behaviour is the experiment's point.

*Against*, on Swift:

- **Two linkers on one link line.** `rustc` driving a link that contains Swift objects is
  where the reported metadata-processor failures come from. An extension, or a Swift-linked
  dynamic library, would let each toolchain drive its own link.
- **Sandboxed automation is where untrusted archives belong.** True, and 0008 Deferred 6
  says the same of the worker.
- **A cached Mac-built artefact makes cross-compilation whole.** Deferred, with the inputs
  already hashed.

*For*, where it lost:

- **The Standard Suite's `document` for free.** D5.2 declines it. If our own `document`
  class turns out to miss behaviour scripters expect from the standard one (S2), backing
  it with `NSDocument` for `File` documents is the first thing to try.
- **A named `Staged` policy so the default is not a ceiling.** Declined as a reserved
  variant, kept as Deferred 1. When it lands, `NSDocument`'s change count, close sheets and
  review-unsaved-at-quit are the reason the shell will have been worth having.
- **Generated-only Swift keeps the repository honest by absence.** A checked-in runtime can
  grow. The allow-list and the "compiles alone" check are the guard; watch them.

## Consequences for other areas

- **Decision 0003 (store).** Add `Message::DocumentFile` and the three intents of D1.3.
  `update` treats a `DocumentFileEvent` as a hint and verifies by job. The store exposes a
  synchronous "document for this location" read for D4.1, and the `StoreInbox` exists
  before the platform run loop starts.
- **Decision 0008 (jobs).** No change. A committing job's `JobEnd` must carry the new
  archive's modification time (it is part of `JobArchiveFingerprint`) so D2.4 needs no
  `stat`. What the core does when a `MovedTo` arrives while a mutating job is running on
  that document is a core rule for all four platforms; see Deferred 6.
- **Motion 01 / 02 (definition, vocabulary).** `DocumentLocation`, `DocumentCommitPolicy`,
  `OpenDisposition` and `DocumentFileEvent` are abstraction-crate types. The document scene
  declares content types (which yield `CFBundleDocumentTypes`) and a commit policy. The
  automation model states Apple event codes and a stable **string** id per verb, marks
  which verbs are offered to Shortcuts, and covers documents of every location. Rename,
  Move To and the title-bar affordances are macOS-realiser additions, not central actions.
- **Motions 04 / 05 and the GNOME realiser.** No document object is required of them. They
  send the same intents and may report `DocumentFileEvent`s from their own watchers. A
  capability that exists only in some build or packaging contexts, generated from the model
  and reported when absent (D6.4), is the pattern for Windows App Actions too.
- **Motion 07 (backends).** Supplies, per format, whether it can be modified (for
  `CFBundleTypeRole`).
- **Motion 09 (build and layout).** The generator emits `Info.plist`, the sdef, the class
  list and the intent declarations. Swift is compiled from the macOS binary's build into a
  static library; `xtask` runs the metadata processor before signing, implements
  `--require shortcuts`, `check-platform-sources`, and writes the input hash. The Swift
  runtime and its header live in the macOS realiser crate. No nib, no Xcode project.
- **Research.** This record was not permitted to write elsewhere. The facts under "What was
  checked" that are not yet in `docs/research/macos.md` (presenter queue, the Downloads
  lock, close order, the open funnel, BetterZip's six actions) belong there, dated.

## Deferred / open

Each with what settles it and what to do until then.

1. **Staged commit, undo, Versions.** Needs the core to model uncommitted edits for all
   four platforms. Until then `WriteThrough` only; the shell is never dirty.
2. **S1: the shell on a real Mac.** A build whose `MacosDocument` is opened from Finder and
   from `open`; then, with a screenshot or accessibility dump for each: Open Recent filled
   without a nib; window restored after relaunch; file renamed in Finder (title follows,
   `MovedTo` logged); title-bar rename and move present; file replaced by a worker's
   rename (no alert, document still bound); file opened from `~/Downloads` and a read-only
   file (no "Locked" trouble); an extract-disposition open (no error shown); whether
   `windowShouldClose:` is consulted for a document window; a cross-volume Move To on a
   large file (does the main thread block?); the thread of every override;
   `vtool -show-build` reporting an SDK of 26 or later. **Until then:** build M0 and the
   shell as ruled; treat nothing in D2–D4 that is not quoted from Apple as verified.
   **If it fails** on any of: UI we cannot suppress when our own jobs replace the file;
   recents or restoration needing private API; AppKit demanding I/O in an override on its
   own schedule; then replace `document.rs` with the *against* brief's §3 design
   (`representedURL`, `noteNewRecentDocumentURL(_:)`, `NSWindowRestoration`, and a separate
   non-main-thread `NSFilePresenter` object posting the same `DocumentFileEvent`s), record
   the lost affordances as limitations, and amend this record. If only the close order
   differs, override `shouldCloseWindowController:delegate:shouldCloseSelector:contextInfo:`
   to do what D4.6 does.
3. **S2: Cocoa Scripting from Rust.** `osascript` reads `name of front document`, counts
   `entries of document 1 whose name ends with ".raw"`, and runs one custom verb that
   starts a job and returns its result. Run the events from inside the app's own process
   or through a pre-granted host on the runner (research §5.3). Until then: generate the
   sdef, build nothing else on scripting. Fallbacks in D5.4.
4. **S3: Shortcuts.** On a Mac with Xcode: the action appears in Shortcuts' action library
   and a run returns files, checked by eye on the owner's Mac or by screenshot on a runner.
   Then, separately: does the same binary still list its actions when the Swift static
   library and `Metadata.appintents` were built earlier and merely linked and copied? If
   yes, motion 09 may add an artefact cache keyed on D6.5's hash, and a Linux host can
   assemble a complete bundle. Until then: two tiers as in D6.4.
5. **An App Intents extension**, intent entities and queries, progress reporting from an
   intent, and a Swift-linked dynamic library in place of the static one. Revisit after S3
   if the mixed link line is the thing that fails.
6. **A file moved while a mutating job runs on it.** The job commits to the path in its
   spec. Candidate on macOS: hold `performAsynchronousFileAccess(_:)` for the job's
   duration so AppKit's own rename waits. Settled with S1 plus a core rule. Until then:
   Rename and Move To are disabled through `validateUserInterfaceItem:` while the document
   has a mutating job, and the store re-verifies location before starting the next one.
7. **Duplicate, Save As, Export** as jobs. Not in v1.
8. **App Sandbox, Finder Sync, Quick Look and Action extensions.** Not decided here; the
   sandbox question is 0008 Deferred 1.

## Revisit if

- S1 fails on a listed criterion, or the any-thread override list in D3 passes about a
  dozen selectors: take the plain-window design.
- A macOS release changes `NSDocument` behaviour under the shell twice: the "re-matched at
  every release" cost the *for* side attributed to imitation is then being paid by the
  shell instead.
- The shell acquires state the store does not have, or any override does I/O: that is the
  second owner this ruling forbids.
- `DiogenesIntentsRuntime.swift` needs an app noun, passes about 300 lines, or a second
  hand-written Swift file is proposed: re-argue the Swift policy.
- Shortcuts cannot be made to list actions from an in-process static library built outside
  Xcode after one honest attempt: try the Swift-linked dynamic library, then the extension,
  before recording App Intents as a limitation.
- The owner wants BetterZip-style deferred commit as the macOS idiom: Deferred 1 becomes a
  motion, and `NSDocument` stops being a shell.
- A release is ever cut without `--require shortcuts`.

## Amendments

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed; any "Spike results" section belongs to the
spike effort and is left alone. Each item says what changed and names the ruling and
section that changed it. Items under "Provisional" are **not rulings**: they are what
`ARCHITECTURE.md` adopts so that work is not blocked, under the same identifier there.

### By later rulings

1. **D6.1 and D6.3, the realiser crate is respelled.** `crates/diogenes-macos/` named the
   realiser; it is `crates/diogenes-realise-macos/` (0009 D4.1). The paths become
   `crates/diogenes-realise-macos/swift/DiogenesIntentsRuntime.swift`,
   `crates/diogenes-realise-macos/swift/include/diogenes_intents.h` and
   `crates/diogenes-realise-macos/src/intents_abi.rs` (0009 "Consequences", 0006). The
   composition root is `archiver-macos` in `apps/archiver/macos/`, installed as
   `Diogenes.app/Contents/MacOS/diogenes` (0009 D4.2).
2. **D6.2, where Swift is compiled.** In `apps/archiver/macos/build.rs`, through
   `diogenes_buildkit::swift::compile_static_library`; the realiser crate publishes the
   location of the runtime and header through `links = "diogenes_intents_runtime"`
   metadata (0009 D3).
3. **D6.4, the flag.** `cargo xtask bundle --require shortcuts` is
   `cargo xtask package macos-aarch64 --require shortcuts`; the old spelling is an alias.
   `ShortcutsSupport::NotBuilt` is one case of a general mechanism: the capability
   `BuildCapability::Shortcuts` resolving to a hole, printed by the build, compiled in,
   and readable at run time (0009 D6, D8).
4. **D4, "the generator that writes `Info.plist` and the sdef [and] the list of names".**
   It is `cargo xtask plan`. Those three are emitted from `MacosPlan` by pure functions in
   `diogenes-idiom-macos` and checked in under `plans/macos/` (0001 D6.1, "Consequences",
   0006).
5. **D6.1, the generated intent declarations.** Still never committed, as ruled here. What
   0001 adds: their emitter is a pure function in `diogenes-idiom-macos` whose input is
   the checked-in `MACOS_PLAN`; the macOS build takes `archiver-plans` and the emitter as
   build-dependencies and nothing is re-resolved. What is reviewed is the plan's intents
   section (0001 D6.1).
6. **"Consequences", Motion 01 / 02: "Rename, Move To and the title-bar affordances are
   macOS-realiser additions".** Refined: a realiser adds nothing on its own judgement, so
   these are catalog nodes that `resolve_macos` puts in `MacosPlan` with a
   `Because::Rule`, plan items with no action behind them. They remain non-central and
   AppKit-implemented (0001 D4.6, "Consequences", 0006 (b); 0002 D3.4).
7. **D5.1 and D6.3, verbs.** A verb's stable string id is its `OperationId`. Apple event
   codes are stated in `OperationScripting::Scripted { apple_event, in_shortcuts }` and
   in `AutomationDeclaration`; `in_shortcuts` marks the verbs offered as App Intents
   (0002 D2, "Consequences", 0006). What `MacosScriptCommand` and
   `diogenes_intents_invoke` send for a verb is `Intent::OperationRequested`
   (0002 D7.5). Toolbar item identifiers are wire ids and must stay stable across
   releases (0001 "Consequences", 0006).
8. **D1.3, "motion 02 names them finally".** 0002 renamed nothing: the three intents and
   `Message::DocumentFile` stand as written here and are recorded in 0003's amendments.
   "The document scene declares content types and a commit policy" is met through
   `BrowserSceneDeclaration::document` → `DocumentKindDeclaration` (0002 "Consequences",
   0006).
9. **D4, `CFBundleTypeRole`.** A format is `Editor` iff some *floor* backend declares
   `rewrite_carrying_over` for it, decided at generation time (0007 D2, use 3). In a
   sandboxed build jobs run `InProcess`, so `libarchive` refuses with
   `NeedsWorkerIsolation`; App Store builds exclude it by `Distribution`
   (0007 "Consequences", 0006).
10. **Committed binaries.** `Assets.car` is committed, with the hash of its inputs beside
    it (0009 D12.1). Deferred 4's cache of Mac-built Swift artefacts, if it comes, enters
    as a `Fetched` input (0009 "Consequences", 0006).

### Notes (not rulings)

- **D7's "M0"** is this record's own label for building the window controller without
  `NSDocument`. It is not milestone M0 of `docs/roadmap.md`.
- **S1–S3.** `docs/research/hosted-runners.md` confirms by experiment that `macos-latest`
  is macOS 26.7 on arm64 with Xcode 26.6, an Aqua session, and working `screencapture`.

### Provisional, pending a ruling

- **G4.** "The abstraction crate" (D1.2) is two crates. `DocumentCommitPolicy` is placed
  in `diogenes-ui-model`, because 0002 D1 uses it in const data. `DocumentLocation`,
  `OpenDisposition`, `OpenOrigin` and `DocumentFileEvent` are placed in `diogenes-store`,
  because they name `EntryId`, `DocumentId` and `PathBuf`.
- **C7.** D1.3's `OpenOrigin::Automation` and 0002 D7.5's `Intent::OperationRequested`
  can both carry an automation "open".

### Owed to research

The presenter queue, the Downloads lock, the close order, the open funnel and BetterZip's
six actions have not yet been written into `docs/research/macos.md`.

### 2026-12-25: by 0011 and 0012

Appended after 0011 (the store-application seam) and 0012 (the consolidation conflicts)
were decided. Numbering continues the list under "By later rulings". Where an item settles
an entry under "Provisional" above, that entry is history.

11. **D1.3, `OpenOrigin`** is `RequestOrigin`; variants unchanged. It rides on
    `OperationRequested` too (0012 C7, "Consequences"). `Automation` on `OpenRequested` is
    AppleScript's standard `open`; a designed verb is `OperationRequested` (0012 C7.1). This
    settles **C7** and respells the type in **G4**.
12. **D1.3, "the store chooses the `OpenDisposition`".** One library function admits every
    open and is the only caller of that policy (0012 C7.4). The policy itself is not ruled;
    until it is, `Browse` (0011 Deferred 4).
13. **D5, D6, a verb that awaits a job.** `MacosScriptCommand` dispatches
    `OperationRequested` through `StoreHandle`; its deferred reply waits on
    `OperationOutcome::AwaitsJob` (0011 "Consequences", 0006).
14. **Job facilities.** `NSProgress.cancellationHandler` may run on any queue, so it uses
    `StoreInbox::request` with `Intent::JobControlRequested` and drops the `PendingOutcome`
    (0012 C8).

### 2026-12-25: by 0013

Appended after 0013 (the seam reconciliation) was decided. Numbering continues.

15. **D1.3, "the store chooses the `OpenDisposition`".** By 0013's table: what the request
    asked for; else `Browse` if it is already open; else, from a file manager, an adjustable
    default that is `Browse`; else `Browse`. This replaces item 12's "not ruled".
16. **D4 row 1.** `OpenPanel` is for AppKit's own panel. Our own open action reaches the
    store as an invoked action (0013 C10.1).

### 2026-12-25: by 0015

Appended after 0015 (gaps in the vocabulary) was decided. Numbering continues.

17. **D5.1, the central automation model.** A property that reads a setting is settable, so
    the sdef gives it `access="rw"`; every other property is read-only (0015 D3.3). Two
    classes, two properties of one class, or two verbs with one code or name are a
    compile-time error of the definition.

## Spike results (2026-12-25)

S1–S3 were run on macOS 26.7.3 (hosted runner). Evidence, run ids and the steps left for
the owner: `docs/research/macos-spikes.md`. Nothing above this heading was changed.

**Verdicts.**

- **S1 passes; the `NSDocument` shell stands.** None of Deferred 2's failure conditions
  occurred: nothing appeared when a job replaced the file, recents and restoration need no
  private API, and no override was asked for I/O except by Command-S. Five selectors run off
  the main thread, all on the file-presenting queue. The plain-window fallback is not taken.
  One failure is unexplained after five runs: AppKit cannot show its Move To panel for
  the shell, though it does for an ad-hoc signed Swift app.
- **S2 passes; none of D5.4's fallbacks is needed.**
- **S3 is half settled.** Shortcuts lists both actions from the in-process static library, so
  D6.2's venue stands. Running one was refused, because `linkd` rejects an app whose
  signature has no team identifier; an Xcode-built control was refused in the same way. The
  run remains for the owner's Mac.

**What they change.** These are findings for the implementer, not a new ruling.

1. **D4 row 3.** Our menus must *not* carry an Open Recent item. AppKit adds and fills one
   beside `openDocument:`; supplying our own yields two.
2. **D4 row 3, "nothing".** After a committing job, call `noteNewRecentDocumentURL:`.
   Replacing the file by `rename(2)` (0008) removes it from Open Recent until the document
   is closed.
3. **D2.4.** The modification time must keep the file system's full precision through the
   job's commit report. Rounded to microseconds, AppKit treated our write as another
   application's.
4. **D2.2, D2.3.** An empty `writableTypesForSaveOperation:` disables nothing. Save and
   Duplicate are off only if `validateUserInterfaceItem:` says so and the menus omit them.
5. **D4 row 5.** A file removed with `rm` is not reported at all. `Vanished` cannot come from
   the shell in that case; the store learns it when a job next opens the file.
6. **D4 row 6.** The order is as assumed and a "no" from `windowShouldClose:` holds. `close`
   re-enters itself, so the realiser's handling must be idempotent.
7. **D4 row 8.** The restoration class method receives a nil identifier despite its header.
8. **Deferred 2 and 6, Move To.** A cross-volume move blocks the main thread for its whole
   length (700 MB: 3.9 s and 7.0 s). This breaks 0003's rule that the main thread never
   waits on a disk. Same-volume moves are renames and are fine. Whether to intercept
   `moveToURL:completionHandler:` and run a cross-volume move as a job needs a decision;
   until then leave Move To… out of the menus (its panel fails anyway).
9. **D5.1, D5.3.** The generated sdef must give each scripted class a `responds-to` for every
   verb aimed at it. With an empty `method`, `performDefaultImplementation` runs and one
   command class still serves every verb.
10. **D5.2.** Element containers implement `valueIn<Key>AtIndex:` and
    `valueIn<Key>WithUniqueID:`. Without the first, a `whose` over 100,000 entries did not
    finish in two minutes; with it, under two seconds.
11. **D6.4.** "Built" is not "usable": an ad-hoc signed bundle lists its actions and cannot
    run them. `package --require shortcuts` should also require a team identifier in the
    signature, and `ShortcutsSupport` should be able to say so.
12. **D6.5, Deferred 4.** Metadata made before the link was listed when merely copied in. The
    cache is sound as far as listing goes; carrying it between machines was not tried.

## Owner's check (2026-12-25)

Appended after the spike results above; nothing above was changed. The
evidence and its limits are in `docs/research/macos-spikes.md`, "The owner's
check on a real Mac".

- **S3 is settled: it passes.** Signed with an Apple Development identity on
  the owner's Mac, both actions run from Shortcuts. D6's design (one generic
  Swift runtime, generated declarations, a static library, one C entry point)
  stands and no fallback is taken. Release builds still need a team identity,
  which is now known to be a requirement of running, not only of distribution.
- **Run with the app quit, the action still answered and no app appeared.**
  An intent runs in a process the system starts without UI. This is the
  `Unattended` origin of decision 0013 and confirms that ruling's premise.
- **A file parameter arrives as the user's own file, as a `/.nofollow/`-prefixed
  path.** Two things follow that no ruling yet covers, and both need one
  before the macOS realiser's open path is written (roadmap M8): the path
  must be passed through untouched, and "is this archive already open?" must
  be decided by file identity, not by comparing path text.
- Still owed by the owner's check: the Move To… panel (spike result 8).

## Amendments by 0021 (2026-12-25)

Appended after 0021 (documents may share a window) was decided. Nothing above was changed.

- **D4 row 1.** `OpenRequested` carries several locations and the document it was asked for beside.
  macOS sends one location for each call AppKit makes, and names the key window's document for the
  open panel and Open Recent; nothing on macOS reads it (0021 item 3).
- **D4 row 6.** `CloseRequested` carries several documents. macOS sends one: a tab there is an
  `NSWindow` (0021 items 3, 5).
- The plan's window has a housing node, which says whether AppKit may join windows into tabs:
  `NSWindow.tabbingMode` (0021 item 2).

### 2026-12-26: by 0027

Appended after 0027 (jobs that outlive their windows) was decided. Nothing above was changed. Numbering continues the first list.

13. **D4 row 6**, "(running jobs raise a prompt)", is struck: closing never asks because of a job. It cancels a job that serves only
    the document; any other goes on (0027 items 1, 2).
14. **D4 row 7.** `QuitRequested` says whether anybody is there, and the reply to AppKit follows
    `StorePlatformRequest::QuitDecided`, which comes when each job has ended. While it waits, the store's waker must run in the modal-panel mode
    too. macOS is the one platform whose Quit asks (0027 item 5).

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

The list by 0027 above used 13 and 14 a second time. This one goes on after 17, the highest number in the record.

18. **D3, D4 and D7, the window controller's class** is `DiogenesMacosDocumentWindowController`, and in Rust `MacosDocumentWindowController`, in place of `…ArchiveWindowController`. The old text stands as history.

### 2026-12-27: by 0066 (the store's side built by M4.L on 2027-01-01; what macOS does with it is M8.Mac-c's, and not built)

19. **D4 row 1,** "read back synchronously": the answer may not be there yet. The override keeps the completion handler and calls it on `StorePlatformRequest::OpenServed`: `Created`, go on to `super`; `AlreadyOpen`, complete with that `NSDocument`; `NotOpen`, `NSUserCancelledError` as before (0066 section 6). The old text stands as history.
20. **"Owner's check", "by file identity, not by comparing path text"** reads "by the place the system resolves it to". Its finding stands: the text that a caller gives does not decide, and the path is passed through untouched. The old text stands as history.
