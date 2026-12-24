# Brief 06 — FOR the proposition (macOS frontend: NSDocument and the Swift budget)

**Summary.** An archive window is a window *about a file*, and on the Mac the behaviours
that follow from that (recents, move tracking, restoration, eject protection, the scripting
`document`) live in `NSDocument`; the proposition is right to take them from the framework,
and I sharpen it so that `NSDocument` is a **shell around a core session that owns no bytes**,
which removes the autosave/Versions fight the opposition will point at. On Shortcuts, App
Intents exist in Swift only, so the honest minimum is Swift that is a **build product of the
central automation model**, declaration-only, feature-gated and loud when absent, with
AppleScript implemented in Rust beside it and both ending in one Rust entry point. The costs
are real (Cocoa Scripting from Rust has no prior art; Shortcuts builds need a Mac with Xcode)
and each is a bounded binding cost, where the alternatives pay an unbounded imitation cost or
give up a requirement VISION.md names.

State of the record on 2026-12-24: no rulings exist, so nothing binds or conflicts. I lean
on the propositions of motions 01 (build-time generator), 02 (scenes, automation model), 08
(jobs write to a temporary name and rename) and 09 (Swift compiled from `build.rs`); if
those fall, the mechanism below changes, not the shape. Nothing here was run on a Mac.
**[R]** marks a recollection to be falsified; everything else cited was fetched today, with
two exceptions noted under Sources.

## 1. What I changed in the proposition, and why

1. **`NSDocument` is a session shell; the commit policy is a declared choice.** The motion
   leaves the lifecycle mapping open. Answer: the document owns identity, location and
   windows; the shared core's session owns contents. Under the default policy,
   `WriteThrough`, every mutation is a job that atomically replaces the file, so the document
   is never "edited". That is BetterZip's Direct Mode [B1] and, as I recall them **[R]**, Ark
   and 7-Zip. The other real choice,
   `Staged` (BetterZip's Normal Mode: "nothing touches the file on disk until you choose
   Save" [B1]), is named in the type and deferred.
2. **No concurrent document reading.** `readFromURL:` does no I/O; listing is a core job.
   The other three platforms need exactly that, and it sidesteps the one soundness question
   in the research (objc2 types `NSDocument` main-thread-only; AppKit's concurrent reading is
   not).
3. **Names by construction.** The generator that writes `Info.plist` and the `.sdef` also
   writes the list of pinned class names and a `register_all_classes()` called first thing
   in `main`, because `define_class!` registers lazily and AppKit finds these classes by
   name.
4. **One Rust entry point for every external caller**, and a *generic* C ABI in the
   realiser. Generated Swift may call nothing else.
5. **The fallback is stated in advance.** If the spike shows Cocoa Scripting cannot be
   driven soundly from `define_class!`, the fallback is a small generic Objective-C shim
   (which VISION.md permits), with the reason recorded. It is not dropping `NSDocument`, and
   it is never a SwiftUI shell.

## 2. The principle

VISION.md: the toolkit is "the source of every behaviour users expect without knowing they
expect it". The opposition's best line is that an archive is browsed, not edited-and-saved.
That describes *saving*, and saving is the part of `NSDocument` that is opt-in:

- `preservesVersions`: "You can override it and return `false` to declare that `NSDocument`
  should not preserve old document versions" [A2]. Supported, documented.
- The change count moves only if we move it, directly or by registering undo with the
  document's undo manager [A7]. A document that is never dirty has nothing to autosave and
  raises no unsaved-changes sheet.

What is left is what `NSDocument` does for *file identity*, none of which is about saving:

| Behaviour | Where AppKit keeps it | Evidence |
|---|---|---|
| Open Recent, kept current | "`NSDocument` automatically calls this method when appropriate" | [A5] |
| Sandbox access to recents and resumed files | "choosing items from the Open Recent menu, automatically expand your sandbox"; same for Resume | [A9] |
| Windows come back after relaunch | "The restoration class reopens the document and locates its window" | [A10] |
| File renamed or moved while open | `NSDocument` is the file presenter: `presentedItemDidMove(to:)` | [A1] |
| Volume ejected under a half-read file | `isEntireFileLoaded` false: `NSDocument` "may use this value to do things like prevent volume ejection or warn the user when a partially loaded file disappears" | [A3] |
| Scripting's `document` | `objectSpecifier`, `handleClose(_:)`, `lastComponentOfFileName` ("the name of the document seen by the user in AppleScript"), `NSApplication.orderedDocuments` | [A1][A4] |
| Rename, Move To, Lock, Duplicate | `rename(_:)`, `move(_:)`, `lock(_:)`, `duplicate(_:)` | [A1] |

Honesty about the alternative: two things the motion credits to `NSDocument` are documented
as reachable without it. A proxy icon needs only `NSWindow.representedURL` [A6], and recents need
`noteNewRecentDocumentURL(_:)` plus `application(_:openFile:)` [A5]. The sandbox text [A9]
speaks of the Open Recent menu and Resume, not of `NSDocument` by name, so that row may
also survive a hand-rolled route; I do not know. The plain-window route is therefore
possible. It is each remaining row written by us and re-matched to the system
at every release, which the research file calls "the usual route by which apps stop being
Mac-assed" (§8.1).

**Is the document model apt for this category?** Archive Utility is no counter-example:
the research describes it as "normally invisible (opens, works, quits)" (§1.4), an
expander and not a manager. The Mac app in our category describes itself:
"BetterZip is a document-based archive editor: each open archive is a document you browse,
edit, and save like a Pages or Numbers file" [B1].

**Is it feasible from Rust?** The research listed this as thinly proven (risk 3). I cloned
Splat today (commit `e1bb65e`, 2026-12-18) and read it [S1]:

- `src/document.rs` declares `MDDocument` with `define_class!`, `#[unsafe(super(NSDocument))]`,
  on `objc2` 0.6.5 and `objc2-app-kit` 0.3.2 (the published line), overriding
  `autosavesInPlace`, `makeWindowControllers`, `canConcurrentlyReadDocumentsOfType:`,
  `readFromData:ofType:error:` with the error as a raw `*mut *mut NSError`, and more; plus an
  `NSDocumentController` subclass.
- `src/main.rs` calls `MdDocument::class()` before installing the controller, commented
  "NSDocumentController looks the class up by its Info.plist name, which only works once it
  is registered": change 3, in production.
- `src/menu.rs` builds File in code and notes "NSDocumentController adds the localized
  "Open Recent" submenu after this item itself": a code comment, not my observation, but it
  speaks to research risk 11.
- `find` shows no `.swift`, `.m`, `.mm`, `.h`, `.xib` or `.nib` in the tree; its development notes
  say "There is no Swift, no Objective-C, no Xcode project and no Interface Builder file."

Splat has no scripting dictionary; Cocoa Scripting from Rust remains unproven.

## 3. The design, in types

Crate names are illustrative (motion 09 decides them).

```rust
// crates/diogenes-ui: the abstraction. No platform dependencies.

/// When an edit to a document reaches the file it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitPolicy {
    /// Every mutation is a job that atomically replaces the file. No unsaved state exists.
    WriteThrough,
    /// Mutations accumulate; the platform's save idiom commits them. Deferred, named so the
    /// default is a default and not a ceiling.
    Staged,
}

#[derive(Debug)]
pub struct DocumentSceneSpec {
    pub content_types: &'static [ContentTypeSpec],   // yields CFBundleDocumentTypes, MIME, ProgIDs
    pub commit: CommitPolicy,
    pub browser: CollectionSpec,
}

/// Facts a platform reports about the file a document scene stands for. Realisers that have
/// no framework to tell them (GNOME, KDE, Windows) report what their own watcher sees.
#[derive(Debug)]
pub enum DocumentFileEvent {
    Opened(FileLocation),
    MovedTo(FileLocation),
    ChangedByOthers,
    Vanished,
    CloseRequested,
}

/// One automation verb: the source of the sdef command, the intent, the D-Bus method, the DISPID.
#[derive(Debug)]
pub struct VerbSpec {
    pub id: VerbId,
    pub scope: VerbScope,                 // Application | Document | Entries
    pub params: &'static [ParamSpec],
    pub result: ValueType,
    pub apple_event: AppleEventCode,      // stated, never hashed: codes are a wire format (research §3.3)
    pub shortcut: Option<ShortcutSpec>,   // None = not offered to Shortcuts
}

/// Every external caller ends here: NSScriptCommand, App Intent, D-Bus, IDispatch::Invoke, CLI.
pub trait AutomationHost: std::fmt::Debug {
    fn invoke(&self, call: AutomationCall, reply: AutomationReply);
}
```

```rust
// crates/diogenes-macos/src/document.rs: app-independent realiser.
define_class!(
    /// AppKit's shell around one core session. Owns identity, location and windows. Owns no bytes.
    #[unsafe(super(NSDocument))]
    #[thread_kind = MainThreadOnly]
    #[name = "DiogenesMacDocument"]       // pinned: Info.plist NSDocumentClass and the sdef name it
    #[ivars = MacDocumentIvars]
    pub struct MacDocument;

    impl MacDocument {
        // Class methods AppKit may call off the main thread [A8]: constants, touching no state.
        #[unsafe(method(autosavesInPlace))]   fn autosaves_in_place() -> bool { true }
        #[unsafe(method(preservesVersions))]  fn preserves_versions() -> bool { false }
        #[unsafe(method(canConcurrentlyReadDocumentsOfType:))]
        fn reads_concurrently(_ty: &NSString) -> bool { false }

        #[unsafe(method(isEntireFileLoaded))] fn is_entire_file_loaded(&self) -> bool { false }

        /// No I/O here. Records the location; the store starts the open-and-list job.
        #[unsafe(method(readFromURL:ofType:error:))]
        fn read(&self, url: &NSURL, _ty: &NSString, _error: *mut *mut NSError) -> bool { /* … */ true }

        #[unsafe(method(makeWindowControllers))]
        fn make_window_controllers(&self) { /* realise DocumentSceneSpec */ }

        #[unsafe(method(presentedItemDidMoveToURL:))]
        fn moved(&self, url: &NSURL) { /* super, then DocumentFileEvent::MovedTo */ }

        /// Duplicate / Save As: the committed file *is* the document, so writing is cloning it.
        #[unsafe(method(writeToURL:ofType:forSaveOperation:originalContentsURL:error:))]
        fn write(&self, /* … */) -> bool { /* … */ true }
    }
);
```

`autosavesInPlace` true is the truthful declaration under `WriteThrough`: what the window
shows is what is on disk and there is no Save. I believe it also enables the title-bar
rename/tags/location popover **[R]**; the spike checks that. After each commit job the realiser sets `fileModificationDate`, which is what
AppKit uses "to warn the user when the on-disk representation of an open document has been
modified by something other than the current app" [A11], so our own write is not mistaken
for someone else's.

```rust
// crates/diogenes-macos/src/intents_abi.rs: the only symbols generated Swift may call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn diogenes_intent_invoke(
    verb: u32,                                   // VerbId, emitted into the Swift by the same generator
    args: *const DioValue, arg_count: usize,     // #[repr(C)] tagged values: file, string, bool, enum
    context: *mut c_void,
    done: unsafe extern "C" fn(context: *mut c_void, status: DioStatus, result: *const DioValue),
);
```

```swift
// GENERATED from diogenes-app's automation model by `cargo xtask`. Never committed. Shape
// illustrative: not compiled today.
struct ExtractArchiveIntent: AppIntent {
    static let title: LocalizedStringResource = "Extract Archive"
    @Parameter(title: "Archive") var archive: IntentFile
    func perform() async throws -> some IntentResult & ReturnsValue<IntentFile> {
        try await DiogenesBridge.invoke(verb: 7, [.file(archive)])   // continuation over the C callback
    }
}
```

```
crates/diogenes-macos/src/   document.rs  scripting.rs  intents_abi.rs  registration.rs
crates/diogenes-gen/src/     info_plist.rs  sdef.rs  app_intents_swift.rs  class_names.rs
bin/diogenes-macos/build.rs  compiles the generated Swift iff feature "shortcuts"
target/…/gen/macos/          Info.plist  Diogenes.sdef  DiogenesIntents.swift  Metadata.appintents
```

The intents link into the main executable, not an extension: an intent must reach live
sessions and may need to bring a window forward. Apple's page for the older foregrounding
switch says setting it "generates an error if the app intent runs in an app extension" [I6],
and a forum reply (seen only through a search summary) says intents that need the app
belong in the app target [I4]. The Swift runtime is "delivered as a core component of
macOS" [I5], so nothing is bundled.

## 4. Worked examples

### 4.1 Open a 120 000-entry zip on an external drive, rename it in the file manager, relaunch

- **macOS.** LaunchServices hands the URL to `NSDocumentController`, which finds
  `DiogenesMacDocument` by name. `readFromURL:` returns at once; the window appears with its
  proxy icon and fills as the listing job streams in. Open Recent gains the item with no
  code of ours [A5]. The user renames the file in Finder: `presentedItemDidMove(to:)`
  arrives, `NSDocument` follows the file (retitling to be confirmed in the spike), the
  realiser emits `MovedTo`, and the core's next commit targets the new path. Ejecting the drive is the `isEntireFileLoaded` case. After
  relaunch the restoration machinery reopens the document [A10], sandboxed or not [A9].
  Ours: forwarding events.
- **KDE.** A main window per archive. Recents through `KStandardAction::openRecent`, whose
  documentation asks the app to "call loadEntries on startup, saveEntries on shutdown,
  addURL when…" [K1]. No framework object reports a move; the realiser emits what the core's
  watcher sees.
- **GNOME.** An application window per archive, opened through `GApplication`
  (`org.freedesktop.Application.Open` on the bus [F1]). The file is registered with
  `GtkRecentManager` [G1]; whether the app shows a recents list of its own is the GNOME
  realiser's idiom rule.
- **Windows.** A window per archive; `SHAddToRecentDocs` and a jump list
  (`docs/research/windows.md`, the "Jump lists" bullet).

One `DocumentSceneSpec`, one event vocabulary. The peers each use what their platform
provides, and only one platform provides a document object.

### 4.2 "Extract the `.raw` entries of this archive", driven from outside

One `VerbSpec { id: Extract, scope: Entries, … }`:

- **macOS, AppleScript.** The generated sdef includes the Standard Suite and our suite.
  `tell application "Diogenes" to extract (every entry of front document whose name ends
  with ".raw") to POSIX file "/Volumes/Scratch/"`. Cocoa Scripting resolves `front document`
  through `NSDocument` (**[R]**: I could not read `CocoaStandard.sdef` from Linux to confirm
  the binding) and the `whose` clause through KVC on a Rust-defined entry class; a
  Rust-defined `NSScriptCommand` subclass calls `AutomationHost::invoke`, suspends
  (`suspendExecution`), and resumes with the result when the job ends [A12].
- **macOS, Shortcuts.** "Extract Archive" appears in the action list. The same verb takes
  the Shortcuts idiom, file in and files out, and needs no open window. Built without the
  Swift toolchain, the action is absent; Shortcuts' built-in Run AppleScript action still
  reaches the verb (research §4.4); the build log and the app's diagnostics both say
  "Shortcuts actions: not built (no Swift toolchain at build time)".
- **KDE and GNOME.** A D-Bus method on the document's object, its introspection XML generated
  from the same `VerbSpec`; parameterless actions also through
  `org.freedesktop.Application.ActivateAction` [F1].
- **Windows.** `IDispatch::Invoke` on the automation object, DISPID table generated from the
  model; when packaged, an App Actions definition for the same verb, which is likewise a
  generated static artifact behind a gate (package identity) (`windows.md` §4).

That last parallel matters: a capability that exists only in some build or packaging
contexts, generated from the model and reported when missing, is a pattern two platforms
need. The Swift gate is an instance of it, not a macOS special case.

## 5. Costs, and why they are worth paying

1. **Cocoa Scripting from Rust has no prior art** (research §3.2). It must be spiked before
   anything is built on it. Worth it: the alternative is hand-resolving object specifiers.
2. **`define_class!` checks no signatures** and `NSError **` is manual on 0.6.5 [O1]. Splat
   pays this in one file for a full editing document; ours has no save path to speak of.
3. **Shortcuts needs a Mac with Xcode.** ferrokit-build: "Xcode must be installed; the
   Command Line Tools don't have it" [I3]. Two build tiers follow, and release builds come
   from a macOS runner.
4. **The pipeline is undocumented.** Perry merged the same pipeline on 2026-12-22 and its
   pull request says that whether macOS Shortcuts lists the action was not checked by hand
   [I2]. Our acceptance test has to be exactly that check.
5. **A never-dirty document has conventions to choose** (what Duplicate means, no Revert).

Each is paid once, in a bounded place. Imitation is paid at every macOS release.

## 6. Objections

- **"Plain windows are simpler and more honest."** Simpler on day one; then every row of
  the table in §2 is ours. And when `Staged` arrives, so are the edited state, the close
  sheets and review-unsaved-at-quit, where `NSDocument` makes that future a change-count
  call.
- **"No Swift at all."** VISION.md names Shortcuts in the requirements, and without App
  Intents the app contributes no actions to Shortcuts or Spotlight (research §4.4). The
  rule VISION.md states is against "app logic or UI definition written in the platform
  language". Generated, declaration-only Swift is neither. It is the shape the owner asked
  of the UI, applied to automation: "defined centrally and adapted to each platform
  (adaptation at build-time and/or adaptation at runtime are both acceptable)".
- **"Hand-written Swift package."** A second definition of the automation surface, free to
  drift from the sdef, the D-Bus XML and the DISPIDs.
- **"SwiftUI shell where AppKit-from-Rust is worst."** That is UI definition in the platform
  language. The worst parts have an existence proof [S1].
- **"This breaks cross-compilation."** Off a Mac, everything builds except Shortcuts and
  the Liquid Glass icon (research §7.3), and the build says so.

## 7. What I ask the judge to rule

1. **`NSDocument`: yes**, as a session shell under `WriteThrough`; no concurrent reading; no
   Versions.
2. **Swift policy:** generated only, in-process, behind a feature, calling one generic C
   ABI; AppleScript in Rust; no hand-written Swift or Objective-C, with the generic
   Objective-C shim as the pre-declared fallback if the scripting spike fails.
3. **First macOS milestone is two spikes on a real Mac or hosted runner:** `MacDocument`
   opens with recents, restoration and the `vtool` SDK check (research §1.2); `osascript`
   reads `name of front document` and runs one custom verb against Rust-defined classes.
4. **Deferred, recorded:** `Staged` and undo; Versions; App Intents entities, queries and
   progress reporting; an App Intents extension; Finder Sync, Quick Look and Action
   extensions; committing Mac-built artefacts; App Intents from Linux (one open draft,
   research §4.3).

## Sources

All fetched 2026-12-24. Apple pages were read through their documentation JSON
(`https://developer.apple.com/tutorials/data/documentation/<path>.json`).

- [A1] `NSDocument` (member list read: `presentedItemDidMove(to:)`, `objectSpecifier`, `handleClose(_:)`, `lastComponentOfFileName`, `rename(_:)`, `move(_:)`, `lock(_:)`, `duplicate(_:)`, `restoreWindow(withIdentifier:state:completionHandler:)`): <https://developer.apple.com/documentation/appkit/nsdocument>
- [A2] <https://developer.apple.com/documentation/appkit/nsdocument/preservesversions>
- [A3] <https://developer.apple.com/documentation/appkit/nsdocument/isentirefileloaded>
- [A4] <https://developer.apple.com/documentation/appkit/nsapplication/ordereddocuments>
- [A5] <https://developer.apple.com/documentation/appkit/nsdocumentcontroller/notenewrecentdocumenturl(_:)>
- [A6] <https://developer.apple.com/documentation/appkit/nswindow/representedurl>
- [A7] <https://developer.apple.com/documentation/appkit/nsdocument/updatechangecount(_:)>
- [A8] `autosavesInPlace`: "AppKit invokes this method at a variety of times, and not always on the main thread": <https://developer.apple.com/documentation/appkit/nsdocument/autosavesinplace>
- [A9] Enabling App Sandbox: <https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html>
- [A10] Document-Based App Programming Guide, standard behaviours: <https://developer.apple.com/library/archive/documentation/DataManagement/Conceptual/DocBasedAppProgrammingGuideForOSX/StandardBehaviors/StandardBehaviors.html>
- [A11] <https://developer.apple.com/documentation/appkit/nsdocument/filemodificationdate>
- [A12] <https://developer.apple.com/documentation/foundation/nsscriptcommand/suspendexecution()>
- [B1] BetterZip, "How BetterZip Works": <https://www.macitbetter.com/library/betterzip/docs/>
- [S1] Splat, shallow clone at `e1bb65ea93af4822b04f180f3bb70fdd2b527309`; files `src/document.rs`, `src/main.rs`, `src/menu.rs`, `xtask/src/bundle.rs`, `docs/development.md`: <https://github.com/sventmueller/splat>
- [O1] `define_class!` 0.6.5 ("out parameters are not yet supported"; "there are no safe-guards here"): <https://docs.rs/objc2/0.6.5/objc2/macro.define_class.html>
- [I1] AppIntents, Swift the only language variant; `IntentFile` macOS 13+: <https://developer.apple.com/documentation/appintents>, <https://developer.apple.com/documentation/appintents/intentfile>
- [I2] Perry pull request 17522, read through a fetch-and-summarise tool, so its wording is paraphrased here: <https://github.com/PerryTS/perry/pull/17522>
- [I3] ferrokit-build 0.17.3: <https://docs.rs/ferrokit-build>
- [I4] Apple developer forums, thread 751672, read through a search summary only (the forum returned HTTP 429): <https://developer.apple.com/forums/thread/751672>
- [I5] <https://www.swift.org/blog/abi-stability-and-apple/>
- [I6] `openAppWhenRun` (deprecated in favour of `supportedModes`, macOS 26+): <https://developer.apple.com/documentation/appintents/appintent/openappwhenrun>
- [K1] <https://api.kde.org/krecentfilesaction.html>
- [G1] <https://docs.gtk.org/gtk4/class.RecentManager.html>
- [F1] Desktop Entry Specification, D-Bus activation: <https://specifications.freedesktop.org/desktop-entry-spec/latest/dbus.html>
