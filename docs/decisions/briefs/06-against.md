# Motion 06 — brief AGAINST the proposition

*As of 2026-12-24. No rulings exist yet in `docs/decisions/`; motions 02, 03
and 08 are cited as pending, not as binding. Evidence tags follow
`docs/research/macos.md`: **[V]** fetched and read today, **[S]** seen through
a search summary only, **[R]** recalled, not re-read. Nothing here was run on
a Mac.*

**Summary.** The proposition makes `NSDocument` the owner of an open archive
on macOS and drops Shortcuts whenever the build host lacks Swift; the first
gives AppKit's edit-then-save lifecycle authority over a thing that is
browsed and operated on by jobs, and the second lets the build host decide
what the shipped app can do. I champion **core-owned sessions shown in plain document
windows** (`NSWindowController` + `NSWindow.representedURL` +
`NSDocumentController` used only as the recents service, which Apple's own
documentation endorses for non-`NSDocument` apps), with **App Intents as a
separate, cacheable extension product** made of generated declarations plus
one small generic Swift runtime, so the main executable contains no Swift at
all. Most of what the proposition says "comes from the framework" comes from
`NSWindow`, not `NSDocument`, and survives; what is lost is one title-bar
popover and a save model that the shared core, serving three other platforms,
does not have.

## 1. What the proposition gets right

- **Zero nibs, AppKit through `objc2`.** Not contested.
- **Imitating system behaviour is how apps stop being Mac-assed.** Agreed,
  which is why the alternative below imitates nothing: every behaviour it
  keeps is the system's own, reached through a different public door.
- **`NSDocument` from Rust is feasible.** Splat ships one; I read its
  `src/document.rs` today [V]. That file is also my best evidence (§4.2).
- **AppleScript in Rust with a generated sdef; App Intents need Swift, and
  that Swift should be generated from the central automation model.** Agreed.
  A Mac-assed archiver in 2026 has App Intents: BetterZip 6 ships six [V]
  (https://macitbetter.com/library/betterzip/docs/shortcuts-app-intents/).
  I do **not** argue for "no Swift at all".
- **There is a Mac-assed archiver that treats archives as documents.**
  BetterZip's normal mode: "archives are treated like documents in other
  apps… nothing will happen to the file on disk until you save" [S]
  (https://macitbetter.com/library/betterzip/docs/direct-mode/). See §4.1 for
  what BetterZip then had to add.

## 2. Where the proposition's "from the framework" list actually lives

| Proposition says NSDocument gives | Public API that provides it | Kept without NSDocument? |
|---|---|---|
| Proxy icon; ⌘-click path menu | `NSWindow.representedURL`: "the window shows an icon in its title bar… the window's title offers a pop-up menu showing the path components" [V] https://developer.apple.com/documentation/appkit/nswindow/representedurl | yes |
| Edited dot | `NSWindow.isDocumentEdited` [V] https://developer.apple.com/documentation/appkit/nswindow/isdocumentedited | yes |
| Open Recent (menu, Dock) | `NSDocumentController.noteNewRecentDocumentURL(_:)`: "Applications not based on `NSDocument` must also implement the `application(_:openFile:)` method in the application delegate to handle requests from the Open Recent menu command." [V] https://developer.apple.com/documentation/appkit/nsdocumentcontroller/notenewrecentdocumenturl(_:) . And: "the `NSDocumentController` management of the Open Recent menu is useful in apps that don't use subclasses of `NSDocument`." [V] https://developer.apple.com/documentation/appkit/nsdocumentcontroller | yes |
| Window tabs | `NSWindow.tabbingMode`, default `automatic` [V] https://developer.apple.com/documentation/appkit/nswindow/tabbingmode-swift.property | yes |
| Restoration | `NSWindowRestoration`, a protocol any class may adopt [V] https://developer.apple.com/documentation/appkit/nswindowrestoration | yes; one class method |
| Document-scoped scripting | sdef `<cocoa class>` + KVC on any class (research §3.1) | yes; the generated sdef names our class instead of including the Standard Suite's `document` |
| Title-bar rename / tags / move popover; File › Rename, Move To, Duplicate, Revert To | `NSDocument` only; reports tie it to autosaving documents, and say non-document apps cannot get it by public API [S] https://developer.apple.com/forums/thread/705090 , https://lists.apple.com/archives/cocoa-dev/2012/Sep/msg00014.html (low to medium) | **no**; recorded limitation |

The "Open Recent without a nib" scar (research §1.3) applies to both sides.

## 3. The alternative, concretely

The core owns the lifecycle of an open archive on all four platforms. The
macOS realiser *shows* it. This is motion 08's own principle ("platform job
facilities… are *views* of the engine's jobs") applied to documents.

```rust
// crate: diogenes-core (no platform dependencies)

/// Where an open archive lives. Not every session has a file a user can
/// point at, so "has a URL" is a case, not an assumption.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreArchiveLocation {
    File(PathBuf),
    /// `inner.zip` opened from inside `outer.7z` ("open in place").
    Nested { outer: SessionId, entry: EntryId },
    /// Being created; nothing on disk under a final name yet.
    Unplaced { suggested_name: String },
}

/// What "open this" means is a decision (setting, modifier, caller), not a
/// fact about the file. Archive Utility's answer is `ExtractBeside`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreOpenDisposition { Browse, ExtractBeside, ExtractSmart, Ask }

/// The small pushed state a window needs for its chrome (motion 03's
/// "small state"). The same struct feeds all four realisers.
#[derive(Debug, Clone)]
pub struct CoreSessionChrome {
    pub title: String,
    pub location: CoreArchiveLocation,
    pub phase: CoreSessionPhase,        // Listing { job } | Ready | Failed { diagnostic }
    pub uncommitted_edits: usize,       // 0 today; non-zero only if deferred commit is ever added
}
```

```rust
// crate: diogenes-mac (objc2; no Swift, no Objective-C, no NSDocument subclass)

define_class!(
    #[unsafe(super(NSWindowController))]
    #[thread_kind = MainThreadOnly]            // true here: AppKit never calls this off-main
    #[name = "DGMacArchiveWindowController"]   // pinned: restoration and the sdef look it up by name
    #[ivars = MacArchiveWindowIvars]
    pub struct MacArchiveWindowController;

    unsafe impl NSWindowDelegate for MacArchiveWindowController {
        // windowShouldClose: -> false, and send CoreSessionIntent::RequestClose
    }
    unsafe impl NSWindowRestoration for MacArchiveWindowController {
        // restoreWindowWithIdentifier:state:completionHandler: -> CoreAppIntent::Reopen
    }
);

impl MacArchiveWindowController {
    fn apply_chrome(&self, window: &NSWindow, chrome: &CoreSessionChrome) {
        match &chrome.location {
            CoreArchiveLocation::File(path) => window.setRepresentedURL(Some(&file_url(path))),
            // No icon that lies about a path under /var/folders.
            CoreArchiveLocation::Nested { .. } | CoreArchiveLocation::Unplaced { .. } =>
                window.setRepresentedURL(None),
        }
        window.setTitle(&NSString::from_str(&chrome.title));
        window.setDocumentEdited(chrome.uncommitted_edits > 0);
    }
}

/// The whole recents integration. Only real files are noted.
#[derive(Debug)]
pub struct MacRecentArchives;
impl MacRecentArchives {
    pub fn note(location: &CoreArchiveLocation, mtm: MainThreadMarker) {
        if let CoreArchiveLocation::File(path) = location {
            NSDocumentController::sharedDocumentController(mtm)
                .noteNewRecentDocumentURL(&file_url(path));
        }
    }
}
// App delegate: application:openFile: and application:openURLs: both become
// CoreAppIntent::Open { urls, origin }; the core picks a CoreOpenDisposition.
```

Lifecycle mapping the judge asked for: there is none to design. Core event →
one AppKit call. `Info.plist` still declares `CFBundleDocumentTypes` (Finder
double-click, Open With, icons) but with no `NSDocumentClass`.

## 4. Where the proposition goes wrong

### 4.1 macOS: add one file to a 40 GB zip on a slow external disk

If the `NSDocument` is real (edits bump the change count, Save commits), the
commit is `write(to:ofType:for:originalContentsURL:)`, whose destination
"might be a hidden temporary directory" [V]
(https://developer.apple.com/documentation/appkit/nsdocument). The Rust zip
backend's cheap append is unreachable through that path: the contract is
"write the whole document somewhere else". (Overriding `save(to:…)` to write
in place is possible and discards the safe-save machinery the class exists
for.) Even with asynchronous writing, "the main thread
remains blocked until an object on the writing thread invokes the
`unblockUserInteraction` method" [V]
(https://developer.apple.com/library/archive/documentation/DataManagement/Conceptual/DocBasedAppProgrammingGuideForOSX/StandardBehaviors/StandardBehaviors.html),
and I know of no `NSDocument` API for save progress, pause or a mid-save
conflict prompt [R], all of which motion 08's question demands. With
`autosavesInPlace` the commit also fires when AppKit chooses, and
`preservesVersions` defaults to the same value [V]
(https://developer.apple.com/documentation/appkit/nsdocument/preservesversions),
so Versions is asked to preserve prior states of a 40 GB file (storage cost
unmeasured).

BetterZip, the document-style Mac archiver, ships **Direct Mode** to escape
exactly this: operations apply immediately, "especially useful for large
archives", and "Unlike normal mode the Direct Mode does not have undo
capabilities" [V] (direct-mode page above). So the proposition ends in one of
two places: two commit pipelines on macOS (NSDocument save *and* the job
engine), or an `NSDocument` that is never dirty and never saves, a husk.

In the alternative, `CoreSessionIntent::AddFiles` starts a job, as it does on
KDE, GNOME and Windows; the realiser attaches `NSProgress` and the Dock tile.

### 4.2 macOS: open an encrypted-header 7z on an SMB share that stalls

`NSDocument` reads inside `init(contentsOf:ofType:)`, before a window exists.
On the main thread that is a beachball, against VISION's "a slow disk must
never freeze a window". The framework's answer is
`canConcurrentlyReadDocuments(ofType:)`, after which the initialiser
"executes on a background thread" [V]
(https://developer.apple.com/documentation/appkit/nsdocument/canconcurrentlyreaddocuments(oftype:)).
But `objc2-app-kit` types `NSDocument` as main-thread-only (research §2.2),
so a subclass can only be `MainThreadOnly`, and `MainThreadOnly::mtm()` hands out a main-thread token "purely in the
type-system" [V] (https://docs.rs/objc2/0.6.5/objc2/trait.MainThreadOnly.html).
Splat's working code shows the price [V]
(https://github.com/sventmueller/splat/blob/HEAD/src/document.rs):

> `// objc2 allows a subclass of NSDocument no other thread kind. The methods AppKit also calls on other threads take`
> `` // `this: *const Self`, and reach only `Shared` there. ``

Its `readFromData:`, `updateChangeCount:`, `presentedItemDidChange` and
`canAsynchronouslyWrite…` all take raw-pointer receivers, partitioned by hand
and by comment. Apple confirms the surface is not main-thread-only:
`autosavesInPlace` is invoked "not always on the main thread" [V]
(https://developer.apple.com/documentation/appkit/nsdocument/autosavesinplace).
Every `&self` method added to that class later is a soundness review, on a
platform this project cannot run in its sandbox.

And the read still cannot ask for the password (no window to hang a sheet
on), show listing progress, or be cancelled. The escape is to make `read` a
no-op and list in a job after the window appears, which bypasses
`NSDocument`'s reading model as §4.1 bypassed its writing model.

In the alternative the window appears at once in `Listing { job }`, the
password is the core's prompt realised as a sheet on that window, and closing
the window cancels the job.

### 4.3 macOS: double-click `inner.zip` inside `outer.7z`; or "open" means "extract"

An `NSDocument` has a `fileURL` or is "Untitled". The nested archive's URL is
a temporary extraction, and "`NSDocument` automatically calls
[`noteNewRecentDocumentURL`] when appropriate" [V], so a `/var/folders/…`
path enters Open Recent and the Dock menu and dangles after quit; the proxy
icon advertises the same path; document restoration would try to reopen it
[R]. Each is fixed
by an override ("you have to identify them by URL" [V]). In the alternative
these are the `Nested` arm of one `match`. Likewise, a user who wants Finder's
behaviour (Archive Utility "opens, works, quits", research §1.4) gets a job
and no window from `CoreOpenDisposition::ExtractBeside`; the document
architecture's pipeline is URL ⇒ document ⇒ window [R], and intercepting it
in the app delegate already puts the decision outside `NSDocument`.

### 4.4 macOS vs GNOME and KDE: close the window while an add job runs

Under `NSDocument`, "the document is asked before the window delegate to
approve the closing" [V] (NSDocument overview). On GNOME (`close-request`)
and KDE (`closeEvent`) [R] the core decides. So the one lifecycle question with
data-loss stakes has two implementations, and the macOS one can only be
exercised on a Mac (research §7.3: verification off-Mac is "No"). In the
alternative `windowShouldClose:` forwards the same `RequestClose` intent the
other realisers send; the decision is one core function, tested on Linux.
This is also motion 03's "one owner of application state": `NSDocument` would
be a second owner of location, display name, edited state, undo manager and
close approval.

### 4.5 "Then use NSDocument as a viewer-style husk" (research §8.1 option C)

That concedes the argument about ownership and keeps the cost: `NSError **`
overrides by hand on `objc2` 0.6.5, by-name class lookup with lazy
registration, designated initialisers, and the thread-kind hazard above
(research §2.2), all to obtain one popover that may not even appear with
autosave off (§2, last row). The `CoreSessionChrome` boundary means such a
husk could be added later *inside* `diogenes-mac` without the core noticing.
Start without it.

## 5. The Swift budget

The proposition's rule, "no hand-written Swift exists in the repository",
measures the wrong thing, and its consequence, "if the Swift toolchain is
unavailable… the app builds without Shortcuts", makes the product depend on
the build host. It does not say where the Swift links; the natural reading,
and what Perry does (research §4.2), is into the main executable.

1. **The main executable contains no Swift.** Intents live in an App Intents
   extension (`AppIntentsExtension`, macOS 13+ [V]
   https://developer.apple.com/documentation/appintents/appintentsextension).
   `swiftc` drives the link of a Swift product and `rustc` the link of a Rust
   one; the research's reported failure of the metadata processor without
   linker dependency info (§4.2 [S]) and the Swift runtime on a rustc-driven
   link line (§4.2) are both risks of mixing them (my inference).
2. **The extension hosts the headless core; no IPC.** Five of BetterZip's six
   actions are files in, files out (compress, extract, test, list, info) [V].
   Those need the archive and job engines, not a window:

   ```
   Diogenes.app/Contents/
     MacOS/diogenes                         Rust only
     Frameworks/libdiogenes_headless.dylib  Rust only: C ABI over diogenes-automation
     <extensions dir>/DiogenesIntents.appex Swift; links the dylib; Metadata.appintents
   ```
   ```rust
   // crate: diogenes-headless-ffi (cdylib). The only symbols Swift ever sees.
   #[unsafe(no_mangle)]
   pub extern "C" fn dg_automation_perform(
       verb: *const c_char,         // stable id from the central automation model
       arguments_json: *const c_char,
       progress: Option<extern "C" fn(context: *mut c_void, fraction: f64)>,
       context: *mut c_void,
   ) -> *mut DgAutomationOutcome;   // freed by dg_automation_outcome_free
   ```
   An extension loading a dylib from its host app's `Frameworks` is ordinary
   practice [R]; the exact extensions directory is unverified. macOS app
   extensions are reported to require the App Sandbox [S]
   (https://developer.apple.com/forums/thread/784800), so archive parsers
   driven by automation run sandboxed, which is where untrusted input belongs.
3. **Generated declarations plus one generic hand-written runtime.**
   A template in a Rust string literal *is* hand-written Swift, hidden from
   every Swift tool until a Mac builds it. Put the marshalling (IntentFile ↔
   path, error mapping, progress) in a checked-in `DGIntentsRuntime.swift`
   that names no archive concept: VISION's "shim that exposes a toolkit to
   Rust". The generator emits only declarations:

   ```swift
   // GENERATED from diogenes-automation. Do not edit.
   struct ExtractArchiveIntent: AppIntent {
       static let title: LocalizedStringResource = "Extract Archive"
       @Parameter(title: "Archives") var archives: [IntentFile]
       func perform() async throws -> some IntentResult & ReturnsValue<[IntentFile]> {
           try await DGIntentsRuntime.perform(verb: "extract", files: archives)
       }
   }
   ```
   The checkable invariant: no checked-in Swift mentions an app noun.
4. **Host independence by caching, not by silent degradation.** The `.appex`
   depends only on generated Swift, the runtime file and the C header, so
   `cargo xtask` keys a cached, Mac-built extension on their hash and a Linux
   host assembles a complete bundle (signing off-Mac: research §2.5). On a
   miss the build says which hash is missing; `--require-intents` makes that
   an error.

## 6. Conceded, deferred, falsifiable

**Lost:** the title-bar rename/tags/move popover and its File-menu items;
`NSDocument`'s automatic file-presenter tracking (we adopt `NSFilePresenter`
on the window controller, or re-resolve on the next operation);
sandbox-aware restoration for free; the Standard Suite's `document` class.
**Cannot do from an extension:** intents that foreground the app
(`openAppWhenRun` "generates an error if the app intent runs in an app
extension" [V]
https://developer.apple.com/documentation/appintents/appintent/openappwhenrun);
"Open in Diogenes" is left to AppleScript and Finder until needed.
**Deferred:** App Intents until Cocoa Scripting from Rust is spiked (research
risk 2), since both sit on `diogenes-automation`; Finder Sync and Quick Look
extensions; deferred-commit editing with undo.

**What would change my mind.** (1) If a one-day spike on a Mac shows an
extension built outside Xcode will not register, link the same generated
Swift into the app behind the same C ABI, i.e. the proposition's shape as a
fallback, with no core change. (2) If the owner wants BetterZip-style
deferred commit as *the* macOS idiom, `NSDocument` becomes a reasonable host,
but only after the core models uncommitted edits for all four platforms; the
`uncommitted_edits` field marks where that would land.
