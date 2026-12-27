# macOS: a Mac-assed AppKit app, mostly in Rust

**As of 2026-12-24.** Researched from a Linux sandbox: nothing here was run on a
Mac. Every "verified" below means "the cited page was fetched and read today",
not "observed on macOS". Anything that needs an experiment on a Mac says so.

Versions this was checked against:

| Thing | Version on 2026-12-24 | Source |
|---|---|---|
| macOS (current) | 27 "Golden Gate", released 2026-09-14; 27.3 released 2026-12-14. Apple's developer feed shows 27.2.1 (26B131) on 2026-11-09 | https://www.macworld.com/article/672681/list-of-all-macos-versions-including-the-latest-macos.html , https://developer.apple.com/news/releases/release-20261109d/ |
| macOS (previous) | 26 "Tahoe", 26.7.4 (2026-12-14). Introduced Liquid Glass. Last release that runs on Intel | same Macworld page |
| Xcode / SDK | Xcode 27.2 (objc2 `main` regenerated against it on 2026-12-10) | https://github.com/madsmtm/objc2/commits/main/ |
| `objc2` | 0.6.5, 2026-10-05 (MSRV 1.71) | https://crates.io/crates/objc2 |
| `objc2-app-kit`, `objc2-foundation`, other framework crates | 0.3.2, 2025-10-04 | https://crates.io/crates/objc2-app-kit |
| `block2` | 0.6.2, 2025-10-04 | https://crates.io/crates/block2 |
| `dispatch2` | 0.3.1, 2026-02-26 | https://crates.io/crates/dispatch2 |
| `apple-codesign` (`rcodesign`) | 0.29.0, 2024-11-29 | https://crates.io/crates/apple-codesign |
| `cargo-bundle` | 0.12.0, 2026-09-20 | https://crates.io/crates/cargo-bundle |
| `cargo-packager` | 0.11.8, 2025-11-27 | https://crates.io/crates/cargo-packager |
| `cargo-zigbuild` | 0.25.1, 2026-12-19 | https://crates.io/crates/cargo-zigbuild |
| `cacao` | 0.3.2 stable; newest 0.4.0-beta2, 2023-08-01 | https://crates.io/crates/cacao |
| `muda` / `tao` / `winit` | 0.22.3 (2026-12-17) / 0.38.0 (2026-11-24) / 0.30.13 stable, 0.31.0-beta.5 (2026-12-08) | crates.io |

Crate versions and dates were read from the crates.io API today.

**Evidence tags used below**

- **[V]** the cited source was fetched and read today.
- **[S]** seen today only through a search engine's summary of the cited source; the page itself was not opened (several `developer.apple.com/forums` threads returned HTTP 429).
- **[R]** recalled from prior knowledge. A URL is given so it can be falsified, but it was not re-read today. Treat as a hypothesis.

Confidence is stated per claim as high / medium / low.

---

## 1. What makes an app Mac-assed

### 1.1 Where the term comes from

- Brent Simmons, 2020-03-19, borrowing the phrase from Collin Donnell: a Mac-assed Mac app is unapologetically "platform-specific" and does not try to impress with custom, non-Mac-like UI (which he notes is often less accessible). NetNewsWire is one, "a point of pride"; Slack is "most definitely not". Electron apps are not the only ones that miss. [V] https://inessential.com/2020/03/19/proxyman
- John Gruber, 2020-03-20: "I love this term." He prefers it to "native", which he calls "ambiguous": Slack is arguably native and still not Mac-assed. [V] https://daringfireball.net/linked/2020/03/20/mac-assed-mac-apps
- Gruber on Sketch, 2020-11: no checklist. He lists customisation ("Customization that allows you, the user, to shape the tool into something personal"), familiarity ("the je ne sais quoi of doing things, large and small, the Macintosh way"), craft, and being "easy to get started with and intuitive to explore". Sketch's own framing: native apps "are designed to fit with the rest of the operating system", and "if you use Apple's built-in apps you immediately get a "feel" for how things should work". Panic called Nova "an extremely Mac-app Mac app". [V] https://daringfireball.net/2020/11/sketch_mac_app_mac_apps

**Reading for this project (my inference, high confidence in the reading, not a quote):** nobody who uses the term defines it by a feature list. It is defined by the absence of surprise for someone who knows the platform. The checklist below is therefore necessary, not sufficient: it is the set of places such a user pokes.

### 1.2 The platform's current design language

- Liquid Glass arrived in macOS 26 and is refined, not replaced, in 27. [V] Macworld page above.
- AppKit adoption is mostly automatic for standard controls: `NSToolbar` puts items on glass and groups adjacent buttons; `NSSplitViewItem` sidebars and inspectors get glass; windows with toolbars get a larger corner radius; custom glass uses `NSGlassEffectView` / `NSGlassEffectContainerView`; Apple says to limit glass to the most important controls. [S] WWDC25 session 310, https://developer.apple.com/videos/play/wwdc2025/310/ (medium: read via search summary)
- macOS 27 changes that apply automatically to apps that adopted Liquid Glass in 26: sidebars extend to the window edges with semibold selection; bordered toolbar items over the sidebar adopt glass; the automatic scroll-edge effect becomes hard-edged under free-floating title text; a new interactive "bounce" glass effect; `NSViewCornerConfiguration` for concentric corners. [V] WWDC26 session 289, https://developer.apple.com/videos/play/wwdc2026/289/
- **The new look is gated on the SDK the main executable was linked against.** A developer-forum thread on PyObjC and a CPython issue both report that Liquid Glass only activates when the binary's recorded SDK version is 26 or later. [S] https://developer.apple.com/forums/thread/801433 , https://github.com/python/cpython/issues/139404 (medium)
  - This bites Rust specifically: rustc's own tracking issue says that when rustc drives `ld` directly it writes the *deployment target* into the `sdk` field of `LC_BUILD_VERSION`, where Clang writes the real SDK version. The issue is still open. [V] https://github.com/rust-lang/rust/issues/129432 (high that the issue says this; **unknown** what current stable rustc does in each linker mode)
  - Falsify with `vtool -show-build <binary>` on the built app. If `sdk` is below 26.0, AppKit will give the app the pre-Tahoe look and all "applications linked on macOS 27 SDK" behaviours in §1.3 will be off. This must be checked on the first build, in every link mode we use (native, `rust-lld`, zig).
- Menu item icons, a real scar across two releases. macOS 26 added images to standard menu items. macOS 27 walks it back: "menu bar and context menus present a reduced set of menu item images, similar to the behavior prior to macOS 26.0. By default, `NSMenu` hides all menu item symbol images". For apps linked on the 27 SDK non-symbol images are hidden too. `NSMenuItem.preferredImageVisibility` overrides; the system still supplies images for certain common items. [V] https://developer.apple.com/documentation/macos-release-notes/macos-27-release-notes
  - The HIG text fetched today still says "Represent menu item actions with familiar icons." [V] https://developer.apple.com/design/human-interface-guidelines/the-menu-bar . The release note tells developers to "Review the updated Human Interface Guidelines". The two are in tension as fetched; **I don't know** which items Apple's own 27 apps show images for. Needs looking at a Mac.
- Other macOS 27 AppKit additions relevant to us: `NSToolbarItemGroup.role` and `NSSegmentedControl.role` (including a `tabs` role that VoiceOver reads as tabs); "Reset to Defaults" in the table column-visibility menu; gesture recognisers are now the stated primary input path and Apple discourages overriding `mouseDown`. [V] release notes above; https://mjtsai.com/blog/2026/06/18/appkit-in-macos-27/

### 1.3 Checklist for a document-style utility

"Rust" column: can it be done from Rust with `objc2` and no Objective-C/Swift source? "yes" means the API is plain Objective-C and present in `objc2-app-kit` 0.3.2 unless noted. None of these were built today.

| Area | What a Mac user expects | API | Rust | Evidence / confidence |
|---|---|---|---|---|
| Menu bar | Menus in the order App, File, Edit, Format, View, app-specific, Window, Help. Always show the same items and disable rather than hide. Standard key equivalents. Every toolbar item also exists as a menu command | `NSMenu`, `NSMenuItem`, `NSApplication.mainMenu`, `servicesMenu`, `windowsMenu`, `helpMenu` | yes | [V] HIG menu bar and toolbars pages, https://developer.apple.com/design/human-interface-guidelines/the-menu-bar , https://developer.apple.com/design/human-interface-guidelines/toolbars . High |
| System-added menu items | Edit gains Emoji & Symbols automatically; Help gets a search field; Window gets tab and tiling items | Registering the right menus with `NSApp` | yes | [V] HIG says the system "automatically adds the Emoji & Symbols menu item" and that Help Book format gives the search field. Which registration call triggers each addition without a nib is [R], medium |
| Open Recent | Submenu of names, most recent first, Clear Menu | `NSDocumentController` | **scar** | [R] Without a nib the system only populates the submenu if the menu carries the private name `NSRecentDocumentsMenu` (set through a private `_setMenuName:`), or we populate it ourselves from `recentDocumentURLs`. Low to medium: recalled folklore, needs an experiment |
| Document architecture | Title-bar proxy icon, rename/move/tag from the title bar, Open Recent, Revert To / Browse All Versions, autosave in place, duplicate | `NSDocument`, `NSDocumentController`, `NSWindowController`; `CFBundleDocumentTypes` with `NSDocumentClass` | yes, with caveats in §2.3 | [V] API exists: https://developer.apple.com/documentation/appkit/nsdocument . Whether autosave/versions are *apt* for archives is a design question (§8) |
| Window tabs | File › New Tab, Window menu merges and cycles tabs | `NSWindow.tabbingMode`, `tabbingIdentifier` | yes | [V] https://developer.apple.com/documentation/appkit/nswindow/tabbingmode-swift.property |
| State restoration | Windows come back where they were | `NSWindowRestoration`, `isRestorable`, `encodeRestorableState(with:)`; `setFrameAutosaveName` for non-document windows only | yes; `restorationClass` is looked up as a class, see §2.3 | [V] WWDC26 289 |
| Toolbar | Unified style, user-customisable, item groups, search field at the trailing edge, tracking separator aligned with the sidebar split, at most about three groups | `NSToolbar`, `NSToolbarItemGroup`, `NSSearchToolbarItem`, `NSTrackingSeparatorToolbarItem` | yes | [V] HIG toolbars: leading / centre / trailing areas, "aim for a maximum of three" groups, customisation recommended for long-session apps; overflow menu is system-managed |
| Sidebar | Glass, collapsible with the standard control, icons follow the accent colour | `NSSplitViewController`, `NSSplitViewItem(sidebarWithViewController:)` | yes | [V] https://developer.apple.com/design/human-interface-guidelines/sidebars |
| Large lists | 100k+ rows scroll like Finder; sort by column header; type-select; reorder, resize and hide columns; widths persist | View-based `NSTableView` / `NSOutlineView` with cell reuse (`makeView(withIdentifier:owner:)`), `sortDescriptors`, `autosaveName` / `autosaveTableColumns`, type-select delegate methods | yes; data source and delegate via `define_class!` | [V] classes exist. View-based tables only instantiate visible rows: [R], high. Performance at 100k rows with fixed row heights from Rust is **unmeasured** |
| Quick Look | Space bar previews the selection; arrow keys move through it | `QLPreviewPanel` plus the `QLPreviewPanelController` responder methods and a data source | yes (`objc2-quick-look-ui` 0.3.2) | [V] https://developer.apple.com/documentation/quicklookui/qlpreviewpanel . Preview items are file URLs, so an archive entry must be extracted to a temporary location first: [R], high |
| Drag out | Drag entries to Finder before they are extracted | `NSFilePromiseProvider` and its delegate; `tableView(_:pasteboardWriterForRow:)` | yes | [V] https://developer.apple.com/documentation/appkit/nsfilepromiseprovider |
| Drag in | Drop files or promised files onto the window | `NSFilePromiseReceiver`, dragging destination | yes | [V] macOS 27 now throws if `receivePromisedFilesAtDestination:` is called outside the three drag callbacks (release notes) |
| Services | App appears in the Services menu and in Finder's contextual Quick Actions/Services for matching files | `NSServices` in Info.plist plus `NSApp.servicesProvider` | yes | [V] key and property exist: https://developer.apple.com/documentation/bundleresources/information-property-list/nsservices . That Finder surfaces file services there: [R], medium |
| Finder integration | Double-click and Open With work; document icons; optional toolbar/contextual items | `CFBundleDocumentTypes`, `UTImportedTypeDeclarations`; Finder Sync or Action extensions are separate `.appex` bundles | types: yes. Extensions: **unknown** | Bindings exist (`objc2-finder-sync` 0.3.2). I found no example of an `.appex` whose principal class is defined from Rust, and forum titles report Finder Sync extensions not loading on macOS 26.1 on ARM. [S] https://developer.apple.com/forums/thread/806607 . Low |
| Sheets, alerts, panels | Document-modal sheets for per-document questions; standard open/save panels; no custom chrome | `NSAlert.beginSheetModal`, `NSOpenPanel`, `NSSavePanel` | yes | [R], high. macOS 27: `NSWindow.preventsApplicationTerminationWhenModal` defaults to true ([V] WWDC26 289) |
| Progress | Progress in the window, on the file's icon in Finder, and on the Dock icon | `NSProgress` with `fileURL`, kind `.file`, a file-operation kind, then `publish()`; `NSDockTile` | yes | [V] https://developer.apple.com/documentation/foundation/progress/publish() . Can be published once only. Reported not to show for URLs inside a sandbox container ([S] https://developer.apple.com/forums/thread/707882). A Dock *progress bar* is not a system API; apps draw it into `NSDockTile.contentView`: [R], medium |
| Settings | App menu › Settings…, Command-comma; toolbar of panes that is not customisable; title follows the pane; reopens on the last pane; minimise and zoom dimmed | Plain `NSWindow` plus `NSToolbar` | yes | [V] https://developer.apple.com/design/human-interface-guidelines/settings |
| Undo | Edit › Undo names the action | `NSUndoManager`, `NSDocument.undoManager` | yes | [R], high |
| Sandbox | Access outside the container through user selection; persisted with security-scoped bookmarks | App Sandbox entitlements, `startAccessingSecurityScopedResource()` | yes; entitlements are a signing input | [V] https://developer.apple.com/documentation/security/app-sandbox |
| Help | Help menu search across menu items | Free once `NSApp.helpMenu` is set | yes | [V] HIG; registration detail [R] |
| About | Standard About panel from Info.plist and a Credits file | `orderFrontStandardAboutPanel(options:)` | yes | [V] method exists |
| Notifications | "Extraction finished" when not frontmost | `UserNotifications` | yes (`objc2-user-notifications` 0.3.2); needs a signed bundle with an identifier: [R] | [V] framework |
| Share | Share selected entries | `NSSharingServicePicker` | yes | [V] class exists |
| Accessibility | VoiceOver and Full Keyboard Access work everywhere | Comes with standard controls; see §5 | yes | §5 |
| Handoff, Spotlight indexing | Not applicable to an archive browser | | | skipped |

### 1.4 What the existing archivers do ("smart extract" on macOS)

- Finder / Archive Utility, per Apple: "The unzipped item appears in the same folder as the .zip file." Compressing one item gives `<name>.zip`; compressing several gives `Archive.zip`. [V] https://support.apple.com/guide/mac-help/zip-and-unzip-files-and-folders-on-mac-mchlp2528/mac (high)
- Archive Utility lives in `/System/Library/CoreServices/Applications`, is normally invisible (opens, works, quits), and its settings are: *Save expanded files* (same directory as archive, or a chosen folder), *After expanding* (leave alone / move to Trash / delete / move to…), *Reveal expanded item(s) in Finder*, *Keep expanding if possible* (nested `.tar` in `.gz`); creation formats are compressed archive (`.cpgz`), regular archive (`.cpio`) and zip. [V] https://www.intego.com/mac-security-blog/understanding-compressed-files-and-apples-archive-utility/ (high for the settings; the article is third-party)
- The wrapper-folder rule (one top-level item is extracted as itself; several are wrapped in a folder named after the archive) and Finder-style uniquing (`name 2`, `name 3`) are **[R], medium**. I could not find an Apple page that states either. Verify by experiment: unzip a one-item and a multi-item zip twice in Finder.
- The Unarchiver has a three-way setting for creating an enclosing folder (never / only if there is more than one top-level item / always). **[R], low to medium**: I could not get the exact wording from a primary source today.
- Keka: **I don't know** its current rule. A user issue says it defaults to the archive's directory. [S] https://www.github.com/aonez/Keka/issues/1336
- BetterZip documents extraction presets: destination chosen in the standard panel with an accessory view, *Extract flat*, *Exclude empty folders*, *Move archive to* (Trash or a folder), *Show extracted files in Finder*, *Run when done* (shell script, Shortcut, AppleScript, Automator), plus separate pages for conflict resolution and Mac-specific files. [V] https://macitbetter.com/library/betterzip/docs/extract-options/
- The same "wrap only when there is more than one top-level entry" rule is what Ark exposes and what Nautilus was asked to do, so the rule itself is cross-platform; the Mac-specific parts are the destination (next to the archive), the uniquing style, reveal-in-Finder, and what happens to the archive afterwards. [S] https://bugs.kde.org/show_bug.cgi?id=465255 , https://bugzilla.gnome.org/show_bug.cgi?id=771418

---

## 2. AppKit from Rust

### 2.1 State of the bindings

- The published line is `objc2` 0.6.x with framework crates at 0.3.2. The 0.3.2 framework crates contain macOS 26 API (`NSGlassEffectView` resolves on docs.rs) and do **not** contain macOS 27 API (`NSRefreshController` is a 404; `NSMenuItem` has no `preferredImageVisibility`). So published bindings are a macOS 26 SDK snapshot. [V] https://docs.rs/objc2-app-kit/0.3.2/objc2_app_kit/struct.NSGlassEffectView.html (high)
- `main` is actively maintained and has been regenerated against Xcode 27.2 (commit dated 2026-12-10), but nothing newer than 0.3.2 has been published for framework crates in over fourteen months. [V] https://github.com/madsmtm/objc2/commits/main/
- `main` carries unreleased **breaking** changes to `objc2` itself: new `define_class!` ivar syntax (fields declared in the struct, accessed without `.ivars()`), `method_id` merged into `method`, `ClassType::NAME` becomes `&CStr`, `rc::Weak` becomes externally pinned, and `define_class!` methods may return `Result<T, Retained<NSError>>`. [V] https://raw.githubusercontent.com/madsmtm/objc2/main/crates/objc2/CHANGELOG.md (high). **Unknown** when this ships.
- `objc2` 0.6.5 exists to fix "miscompilation when calling methods that return autoreleased objects" (issue 861). Anything below 0.6.5 should be treated as unsound. [V] same changelog
- macOS 27 API from Rust today therefore means one of: a git dependency on `main` (and its breaking syntax), raw `msg_send!` for the handful of new selectors, or waiting.
- No `objc2` crate exists for AppIntents, AppleArchive or Compression (crates.io returns no such crate for `objc2-app-intents`, `objc2-apple-archive`, `objc2-compression`). [V] crates.io API today

### 2.2 What `define_class!` gives us (0.6.5 docs)

All [V] from https://docs.rs/objc2/0.6.5/objc2/macro.define_class.html unless noted.

- Declares a real Objective-C class with a required superclass, optional `#[thread_kind = MainThreadOnly]`, optional `#[name = "..."]`, ivars, inherent methods with explicit selectors, and protocol impl blocks. Delegates and data sources are protocol impls on such a class.
- Method signatures are not checked against the superclass or protocol at compile time: "there are no safe-guards here" beyond debug-build assertions.
- No generic classes. No `&mut self`; state lives in `Cell` / `RefCell`.
- "`&mut Retained<_>` and other such out parameters are not yet supported, and may generate a panic at runtime." Every `NSError **` override (most of `NSDocument`'s read/write surface) has to be written against the raw pointer by hand on 0.6.5. `main` adds `Result` returns for this.
- To use inherited initialisers "you must override the subclass' designated initializers, and initialize your ivars properly in there."
- **Classes are registered lazily**: "The class is guaranteed to have been created and registered with the Objective-C runtime after the `ClassType::class` function has been called." Everything that finds a class *by name* will fail unless we force registration at startup: `NSDocumentClass` in Info.plist, sdef `<cocoa class="…">`, `NSPrincipalClass`, window `restorationClass`, extension principal classes. Consequence: an explicit, generated "register all classes" step at launch, and stable `#[name]`s. (The lazy registration is [V]; that each listed consumer does a by-name lookup is [R], high.)
- If `#[name]` is omitted the runtime name is derived from module path and crate version, so it changes between releases. Names that appear in Info.plist or the sdef must be pinned.
- `MainThreadMarker` is the proof-of-main-thread token; most AppKit types are `MainThreadOnly`. [V] changelog entries for 0.6.0
- `NSDocument` in `objc2-app-kit` is marked main-thread-only (its class methods take a `MainThreadMarker`). AppKit itself reads documents on background threads when `canConcurrentlyReadDocuments(ofType:)` returns true. Whether those two facts can be reconciled soundly in Rust is **unknown**; it matters for "open a huge archive without freezing". [V] signatures at https://docs.rs/objc2-app-kit/0.3.2/objc2_app_kit/struct.NSDocument.html ; the AppKit behaviour at https://developer.apple.com/documentation/appkit/nsdocument/canconcurrentlyreaddocuments(oftype:)
- Memory management is `Retained<T>` (strong), `Weak<T>`, and autorelease pools; no manual retain/release. [R], high. https://docs.rs/objc2/latest/objc2/rc/index.html

### 2.3 Who builds real things this way

- The Tauri stack: `tao` 0.38.0, `muda` 0.22.3, `wry` 0.58.2 all depend on `objc2` 0.6 and `objc2-app-kit` 0.3. `rfd` 0.18.0 and `arboard` 3.7.0 too. [V] crates.io dependency API today
- `winit` 0.30.13 (current stable) is still on `objc2` 0.5.2 / `objc2-app-kit` 0.2.2; `accesskit_macos` 0.27.3 is on 0.5.1. Mixing those into one binary means two generations of the bindings. [V] same
- `objc2-app-kit` has 930 reverse dependencies on crates.io. [V]
- Firefox vendors `objc2` (`third_party/rust/objc2` appears on searchfox). [S] https://searchfox.org/comm-central/source/third_party/rust/objc2-foundation/src/generated/NSScriptCommandDescription.rs
- **Splat**, a Markdown editor: "Rust on AppKit, no Electron", "a regular macOS document app" with Auto Save and Versions, Revert To › Browse All Versions, File › New Tab, View › Customize Toolbar…, Hardened Runtime and App Sandbox, signed and notarised, built with a Makefile and `cargo xtask dmg`. 98 stars, updated 2026-12-18. This is the closest existence proof for "document-based AppKit app in Rust". [V] README only, https://github.com/sventmueller/splat (medium: I did not read its source to confirm there is no Objective-C/Swift, nor how it implements `NSDocument`)
- **ferrokit**: a declarative Mac-only GUI framework over `objc2` with real `NSTableView` / `NSOutlineView`, a `cargo ferrokit` tool covering bundle, sign, notarise and App Store packaging, and Shortcuts actions via Swift compiled from `build.rs` (`ferrokit-build`, `@_cdecl`). Alpha, one author, 14 stars. It is a generic toolkit, so it is evidence of feasibility, not a dependency candidate under VISION.md. [V] https://github.com/lhassa8/ferrokit , [S] https://docs.rs/ferrokit-build
- `objc2`'s own `examples/doc-viewer` is an unfinished outline-and-split-view app with the main menu built in code and no nib. It is not `NSDocument`-based despite the name. [V] https://raw.githubusercontent.com/madsmtm/objc2/main/examples/doc-viewer/src/main.rs
- `cacao`: no release since 0.4.0-beta2 on 2023-08-01. Treat as dormant. [V] crates.io
- I found **no** public example of an `NSDocument` subclass written with `define_class!` that I could read. [V] that the search came up empty; absence is weak evidence.

### 2.4 Zero nib, zero Objective-C, zero Swift?

- For AppKit itself: yes in principle. The menu bar, windows, toolbars and tables are all constructible in code; `objc2`'s examples and the Tauri stack do it. (high)
- A nib is in fact undesirable here: compiling `.xib` needs `ibtool`, which is Xcode-only, and a nib would be a second UI definition beside the central one.
- What code alone cannot replace is the bundle: `Info.plist` (document types, UTIs, `NSServices`, scripting keys, `LSMinimumSystemVersion`, `CFBundleIconName`), the icon, the sdef, entitlements, and a signature. These are data, and can be generated.
- Where Swift is unavoidable: App Intents only (§4).

### 2.5 Bundling, signing, notarising, icons

- `cargo-bundle` 0.12.0: generates `.app` and `.dmg`; platform sub-table with `frameworks`, `minimum_system_version`, `url_schemes`, `info_plist_exts` (files appended to Info.plist); converts icons to ICNS; signs **in-process with the `apple-codesign` library** ("The same implementation works on Linux, Windows, and macOS; no `codesign` or other signing executable is spawned"); does not notarise; universal binaries are macOS-only (uses `lipo`); self-described "Very early alpha". No document-type keys. [V] https://github.com/burtonageo/cargo-bundle
- `cargo-packager` 0.11.8: `infoPlistPath`, `entitlements`, `signingIdentity`, `frameworks`, `minimumSystemVersion`, `fileAssociations` (maps to `CFBundleTypeName` / `CFBundleTypeRole`), `embeddedApps`, DMG layout. The page does not say whether it can produce or sign a `.app` on Linux. [V] https://docs.crabnebula.dev/packager/configuration/ (unknown: Linux host)
- `tauri-bundler` 2.11.1 exists but is tied to Tauri's config model. Not evaluated.
- Hand-rolled: a `.app` is a directory tree. Splat uses a Makefile plus `cargo xtask`. (high)
- Signing and notarisation without Apple tools: `apple-codesign` / `rcodesign` signs Mach-O, bundles, DMG and pkg, and notarises and staples, "from non-Apple operating systems (like Linux, Windows, and BSDs)", using an App Store Connect API key. [V] https://docs.rs/crate/apple-codesign/0.29.0/source/docs/apple_codesign.rst , https://gregoryszorc.com/docs/apple-codesign/main/apple_codesign_rcodesign_notarizing.html . **Risk:** last crates.io release is 0.29.0 from 2024-11-29, more than two years old; I could not determine whether the repository is still maintained or whether it tracks any signing-format changes in macOS 26/27. (medium)
- Gatekeeper refuses Developer ID code that is not notarised (rules quoted in the owner's earlier research, 2026-09-09); locally built, unquarantined code simply runs. Distribution therefore needs a paid Apple Developer account whichever tools sign it. (high for the rule; source is the owner's own memory note and https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)
- Icons:
  - macOS 26+ wants an Icon Composer `.icon` compiled into `Assets.car`, referenced by `CFBundleIconName`, with a legacy `.icns` under `CFBundleIconFile` for older systems. [V] https://www.hendrik-erz.de/post/supporting-liquid-glass-icons-in-apps-without-xcode (2025-09-19), https://developer.apple.com/documentation/xcode/creating-your-app-icon-using-icon-composer
  - Community reports say an app with only an `.icns` is drawn shrunken inside a grey rounded square on macOS 26, and that dark/clear/tinted variants are read only from the asset catalog. [S] https://github.com/solo-ist/prose/issues/812 (medium)
  - `actool` is the only compiler for `Assets.car`, and it "requires XCode to work". After `Assets.car` exists "you can ditch the Mac". Projects commit the compiled file. `actool` can exit 0 on failure. [V] Hendrik Erz; [S] the exit-code remark
  - Off-Mac: I found only readers of `Assets.car` (carfile-go, acextract, carparser), no writer. [S] https://blog.timac.org/2018/1018-reverse-engineering-the-car-file-format/ (medium: absence of evidence)
  - `.icns` can be written anywhere (`icns` crate 0.5.0, 2026-09-14). [V] crates.io

---

## 3. AppleScript and Cocoa Scripting

### 3.1 The mechanism

- An app becomes scriptable by shipping an `.sdef` (XML) in its resources and setting `NSAppleScriptEnabled` and `OSAScriptingDefinition` in Info.plist. [V] keys exist: https://developer.apple.com/documentation/bundleresources/information-property-list/nsapplescriptenabled , https://developer.apple.com/documentation/bundleresources/information-property-list/osascriptingdefinition
- The sdef maps terminology to implementation with `<cocoa class="…">` (an Objective-C class name, for both `class` and `command` elements), `<cocoa key="…">` (the KVC key for a property or element) and `<cocoa method="…">` (for `responds-to`). Defaults: property name camel-cased, element type pluralised, command class `NSScriptCommand`. [V] https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_creating_sdef/SAppsCreateSdef.html
- The Standard Suite is pulled in by XInclude of `/System/Library/ScriptingDefinitions/CocoaStandard.sdef`. [V] same page (it describes the mechanism; I did not see the literal markup)
- Custom verbs: subclass `NSScriptCommand` and override `performDefaultImplementation`, naming the class in the sdef. `NSScriptCommand` and its standard subclasses already handle close, count, create, delete, exists, move, open, print for most apps. [S] https://developer.apple.com/library/mac/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_script_cmds/SAppsScriptCmds.html (high)
- Scriptable objects must be KVC-compliant for every key the sdef names and must return an `objectSpecifier` so results can be referred to later. [R], high. https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier , https://developer.apple.com/documentation/foundation/nsscriptclassdescription

### 3.2 From Rust

- Everything in §3.1 is Objective-C runtime behaviour, so `define_class!` classes can supply it: KVC finds accessors by selector, and a `define_class!` method with the right selector is such an accessor. The binding types exist (`NSScriptCommand`, `NSScriptObjectSpecifier`, `NSScriptClassDescription` are in `objc2-foundation`). (medium: reasoning from mechanism, not from a working example)
- Constraints that follow from §2.2: scripting classes must be registered before the first Apple event arrives, and their `#[name]`s must match the sdef exactly.
- **I found no example of Cocoa Scripting implemented from Rust**, nor from any non-Objective-C, non-Swift language. Apple's Ruby/Python material covers Scripting Bridge, which is the *client* side. [V] that two targeted searches found nothing. This is unproven ground and should be spiked early.
- Unknowns worth an experiment: whether Cocoa Scripting's KVC lookups use anything `define_class!` does not provide (declared `@property` metadata, for instance; I believe not, [R] medium); how `NSScriptCommand` argument coercion behaves with Rust-defined classes; error reporting through `scriptErrorNumber`.

### 3.3 Generating the sdef

- It is XML with a DTD and needs no compile step; it ships as-is. So it can be generated from the central definition on any host. (high)
- Constraints the generator must honour: four-character codes for classes, properties and enumerators and eight-character codes for commands (suite half plus command half); reuse Apple's codes for standard things ("use `'capp'` for an application object"); "Apple reserves all values that consist entirely of lower-case letters and spaces", so ours need at least one upper-case letter; "always use a given code with the same term, and vice versa". Codes are effectively a stable wire format, so they belong in the central definition, not derived by hashing. [V] SAppsCreateSdef page above
- Terminology has house style (lower-case multi-word terms, standard verbs before custom ones). [R] Technical Note TN2106, https://developer.apple.com/library/archive/technotes/tn2002/tn2106.html

### 3.4 Testing and clients

- `osascript -e 'tell application "…" to …'` and `osascript -l JavaScript` (JXA) drive it from a shell; `sdef /path/To.app` prints the dictionary the system sees. [R], high
- Scripting Bridge and `OSAKit` have bindings (`objc2-scripting-bridge`, `objc2-osa-kit` 0.3.2) if a Rust test client is wanted. [V] crates.io
- TCC: see §5.3. The pre-granted Automation rows on GitHub's runners do not cover our app as a target.

---

## 4. Shortcuts and App Intents

### 4.1 Can App Intents be done without Swift?

**No.** (high)

- Apple's documentation offers the AppIntents framework in Swift only; AppKit, Intents, Foundation and the rest offer Objective-C and Swift. [V] the documentation JSON for `appintents` lists the single language variant `swift`: https://developer.apple.com/documentation/appintents
- An intent is discovered from a `Metadata.appintents` directory in the bundle, written at build time by Apple's closed `appintentsmetadataprocessor` from the Swift compiler's constant-value output. Without it the app runs and Shortcuts lists nothing. [V] https://github.com/xtool-org/xtool/pull/397 ; [S] several community PRs found by search agree

### 4.2 The minimum Swift, and can it be generated?

- The pipeline, as implemented by a non-Xcode toolchain that merged it on 2026-12-22 (Perry, a TypeScript-to-native compiler): render Swift source from the tool definitions; compile it with `swiftc` into its own module "recording const values for the App Intents protocols"; add the object and Swift library paths to the link line; run `appintentsmetadataprocessor` before signing to write `Metadata.appintents` into `Contents/Resources`. It resolves the SDK and compiler through `xcrun` and states "Xcode is required". They verified bundle contents and signature, and on the iOS simulator that the system noticed the shortcuts; they did **not** check by hand that macOS Shortcuts lists the action. [V] https://github.com/PerryTS/perry/pull/17522
- So yes: the Swift can be **generated** from a central definition. Each intent is a small struct whose `perform()` calls a C-ABI function exported by Rust. The Swift carries no app logic. (medium: demonstrated by Perry and ferrokit for their definitions; not for ours)
- Two shapes for where that Swift lives:
  - linked into the main executable (what Perry does), which makes the Rust binary depend on the Swift runtime and a Swift-aware link line;
  - an App Intents extension (`AppIntentsExtension`, a separate `.appex`), which keeps the main binary free of Swift but needs a channel back to the app. [V] the type exists: https://developer.apple.com/documentation/appintents/appintentsextension . **Unknown:** how much of what we want (opening windows, acting on the frontmost document) an extension can do.
- Details reported by people doing this outside Xcode: compile with constant-value extraction (`-emit-const-values` plus a protocol list); the processor needs linker dependency info or it skips with "No AppIntents.framework dependency found"; without const values it "succeeds and produces nothing". [S] community PRs via search (medium)

### 4.3 Without Xcode.app? From Linux?

- Reports disagree on whether Command Line Tools alone suffice; the more specific ones say full Xcode is needed for `appintentsmetadataprocessor`. [S] (low to medium). Check on a Mac: `xcrun --find appintentsmetadataprocessor` with only CLT installed.
- The processor "only runs on macOS". [V] xtool PR 397
- From Linux: xtool has an **open draft** PR (opened 2026-10-24, comments to 2026-12-22) that writes `Metadata.appintents` itself from the compiler's `.swiftconstvalues` JSON, which "is JSON and available on Linux too". Scope: intents without parameters, plus one follow-up branch adding non-optional `Int` and `String` parameters; anything else (entities, non-literal titles) is refused. Verified on an iPhone; "Not tested on macOS". The author states the code was machine-written and not reviewed line by line. Tests ran on Linux with Swift 6.4.1 and a Darwin SDK 27.1, which shows that cross-compiling Swift for Darwin from Linux is at least workable. [V] same PR
- Frank summary: App Intents from Linux is a research project with one unmerged, partial, iOS-tested reimplementation of an undocumented format. On a Mac with Xcode it is routine.

### 4.4 Reaching Shortcuts without App Intents

- Shortcuts on Mac has built-in actions to run AppleScript, JavaScript for Automation and shell scripts, with input and output. A scriptable app (§3) or a bundled CLI is therefore usable from Shortcuts with no Swift, but the user writes script text; the app contributes no actions of its own to the action list. [S] https://developer.apple.com/wwdc21/10232 , https://www.imore.com/apps/shortcuts-for-mac (medium)
- Services and URL schemes are reachable from Shortcuts in the same indirect way. [R], medium
- Legacy SiriKit custom intents (`.intentdefinition`): the Intents framework is Objective-C-compatible and its documentation metadata does not mark `INIntent` deprecated today. [V] https://developer.apple.com/documentation/intents/inintent . But Apple engineers recommend App Intents instead of custom SiriKit intents; a forum post and a press article describe SiriKit as deprecated as of the 27 releases, which I could **not** confirm from Apple's own pages; and compiling an intent definition is an Xcode build step. [S] https://developer.apple.com/forums/thread/815624 , https://www.macobserver.com/news/apple-just-killed-sirikit-and-developers-should-be-concerned/ (returned 403). Low confidence in every direction; looks like a dead end, but that is a judgement.
- Spotlight on macOS 26+ can run "Shortcuts actions, including your app's actions". Those are App Intents. Without App Intents the app has no presence there. [S] WWDC25 session 260, https://developer.apple.com/videos/play/wwdc2025/260/ (medium)

---

## 5. Inspection and automated testing

### 5.1 Accessibility

- Standard AppKit controls implement `NSAccessibility` themselves; that is one of the main arguments for driving the real toolkit. [R], high. https://developer.apple.com/documentation/appkit/nsaccessibility
- View-based table cells built from `NSTableCellView` with its `textField` / `imageView` set are exposed as cells with those children. What we must add ourselves: labels for image-only controls and toolbar items, sensible row descriptions when a cell is a custom view, and roles for any custom-drawn view. [R], medium. Verify with Accessibility Inspector and VoiceOver on a 100k-row table (also check that AX queries do not force every row into existence).
- macOS 27 gives a semantic hook we should use rather than fake: `NSSegmentedControl.role = tabs` is "read by VoiceOver as "tabs"". [V] release notes
- Custom mouse handling is where apps break AX and Sidecar touch; Apple's current guidance is gesture recognisers and the table's own selection, menu and drag APIs instead of `mouseDown` overrides. [V] WWDC26 289

### 5.2 Driving the app from tests

- `AXUIElement` (ApplicationServices, C API; `objc2-application-services` 0.3.2 exists) lets a test process read the accessibility tree and press things. It needs the Accessibility TCC grant for the *responsible* process. [V] crate exists; grant behaviour [R], high
- XCUITest can target an arbitrary app via `XCUIApplication(bundleIdentifier:)`, but the tests themselves must live in a UI-test bundle built by Xcode from a project; replies on Apple's forums say "you'll need a buildable project". So XCUITest means a small Swift test project beside the Rust code. [S] https://developer.apple.com/forums/thread/67037 , https://developer.apple.com/documentation/xcuiautomation/xcuiapplication/init(bundleidentifier:) (medium)
- AppleScript and JXA through `osascript` exercise the scripting surface directly, which is also the cheapest end-to-end check that the central definition produced a working dictionary.

### 5.3 GitHub-hosted macOS runners

- Images: `macos-26` (arm64, macOS 26.7.3, Xcode 26.6 default, Rust 1.100.1 preinstalled), `macos-15`, and an `xcode-27` label that runs on macOS 27 (arm64 only). There is no `macos-27` label. [V] https://github.com/actions/runner-images (README and macos-26-arm64 image readme); [S] https://github.blog/changelog/2026-09-10-xcode-27-runner-image-now-runs-on-macos-27
- GUI apps can be launched; the images are built for headed UI tests (the TCC script's own comment talks about "headed UI tests"). [V] below
- TCC is pre-seeded at image build time by `configure-tccdb-macos.sh`. Read today, it grants:
  - `kTCCServiceAccessibility` to `/bin/bash`, `/usr/bin/osascript`, the runner agent (`/opt/hca/hosted-compute-agent`), the provisioner, Terminal;
  - `kTCCServiceScreenCapture` to `/bin/bash`, `/usr/bin/osascript`, the agent, the provisioner, Terminal, plus a `ScreenCaptureApprovals.plist` entry so macOS 15+ does not raise the "bypass the system private window picker" alert;
  - `kTCCServicePostEvent` to bash and the runner scripts;
  - `kTCCServiceAppleEvents` (Automation) only for specific *targets*: System Events, Finder, Safari, Terminal.
  [V] https://raw.githubusercontent.com/actions/runner-images/main/images/macos/scripts/build/configure-tccdb-macos.sh (high)
- What that implies (inference, medium): `screencapture`, AX reads, and System Events UI scripting from a job step should work without prompts. `osascript -e 'tell application "Diogenes" …'` targets an app that has no Automation row, so it may raise a consent prompt nobody can click. Ways around it to test, in order of how little they depend on the image: send the Apple events from inside the app's own process (events to self need no consent, [R] medium); drive it through System Events; insert a TCC row in the job.
- Inserting rows needs SIP off. A 2024 CodeQL change says SIP is disabled on `macos-latest` ARM runners; older reports say it was enabled. [S] https://redirect.github.com/github/codeql-action/pull/2261 . **Unknown** for today's images; run `csrutil status` in a job. And macOS 27 lists under TCC deprecations: "Apps can no longer access the local TCC database directly." [V] release notes. So the edit-the-database trick may not survive on the `xcode-27` image.
- The cloud sandbox this research ran in is Linux; it cannot run macOS at all. Running the app means a hosted macOS runner or the owner's Mac.

---

## 6. macOS archive facilities

### 6.1 What exists

| Facility | What it is | Usable as a backend? | Evidence |
|---|---|---|---|
| System libarchive | `/usr/lib/libarchive.2.dylib`, also behind `/usr/bin/tar` (bsdtar) | The SDK ships a linker stub but **no headers**; an App Store submission was flagged for using `archive_entry_set_mtime` as non-public API. Treat as private: fine to probe and use outside the App Store at our own risk, not something to depend on | [S] https://developer.apple.com/forums/thread/706711 (medium; thread not opened, 429) |
| Apple Archive | Framework for `.aar` (and encrypted `.aea`): "multithreaded lossless compression of directories, files, and data", macOS 11+. Has a C API (`AAArchiveStream…`) as well as Swift | Yes, for Apple Archive only. It "is not able to" produce zip. No `objc2` crate; would need hand-written or bindgen FFI | [V] https://developer.apple.com/documentation/applearchive ; [S] https://developer.apple.com/forums/thread/750070 |
| `aa` tool | CLI over Apple Archive: archive, append, extract, list (text or JSON), convert, verify; lzfse (default), lzma, lz4, zlib, raw | Subprocess fallback for `.aar` | [V] https://keith.github.io/xcode-man-pages/aa.1.html |
| Compression framework | `libcompression`: raw codecs (LZFSE, LZ4, LZMA, zlib, …), no container formats | Only as a codec under our own container code | [V] https://developer.apple.com/documentation/compression ; codec list [R] |
| `ditto` | Copies and archives with Mac metadata. `ditto -c -k --sequesterRsrc --keepParent src out.zip` is the documented way to produce what Finder's Compress produces; `-x -k` extracts and understands `__MACOSX` | Subprocess backend that is *more correct than us by definition* for Finder-compatible zip; no listing or random access | [S] https://developer.apple.com/forums/thread/690457 (high) |
| `NSFileCoordinator` with `.forUploading` | Coordinated read of a directory hands back a temporary zip of it | A system-blessed "zip this folder" with no control over options | [V] option exists: https://developer.apple.com/documentation/foundation/nsfilecoordinator/readingoptions/foruploading ; the zip behaviour is [R], high |
| `NSFileWrapper` | In-memory tree of files, directories and symlinks; the natural type for document packages and for file promises | Not an archive API; useful as glue | [V] https://developer.apple.com/documentation/foundation/filewrapper |
| Archive Utility | The GUI helper behind Finder | Not an API. Can be launched on a file with `open -a`; no progress or result channel | §1.4 |

### 6.2 Semantics a Mac-assed archiver must honour

- **Resource forks, extended attributes, Finder info.** Zip has no place for them, so Mac tools store an AppleDouble companion per file, either beside it as `._name` or sequestered in a parallel tree under `__MACOSX/`. Extraction must merge these back (and never show `__MACOSX` to the user as content); creation must be able to write them, and must be able to *not* write them when the archive is for other platforms. [S] https://developer.apple.com/forums/thread/690457 , https://en.wikipedia.org/wiki/AppleSingle_and_AppleDouble_formats (high). `copyfile(3)` has pack/unpack modes for AppleDouble: [R], medium.
- **Quarantine.** Gatekeeper only examines files carrying `com.apple.quarantine`. If the archive is quarantined, everything extracted from it must be too. Apple's stated position to researchers: "It's up to the developer to implement quarantining." BetterZip, Archiver, iZip, WinRAR and 7z Utility failed this in 2024. [V] https://unit42.paloaltonetworks.com/gatekeeper-bypass-macos/ . Archive Utility itself has had quarantine-loss CVEs (CVE-2022-22616, CVE-2021-1810 for paths over 1024 bytes), and three more are listed for 2026. [S] https://www.jamf.com/blog/jamf-threat-labs-macos-archive-utility-vulnerability/ , https://www.sentinelone.com/vulnerability-database/cve-2026-28900/
  - How to set it: the public route is the URL resource key `quarantinePropertiesKey` (Chromium does this). A DTS engineer says the xattr's internal format is unsupported. Clearing through the API has been reported to silently fail, so read back after writing. [V] key exists: https://developer.apple.com/documentation/foundation/urlresourcekey/quarantinepropertieskey ; [S] https://developer.apple.com/forums/thread/851710 , https://chromium.googlesource.com/chromium/src/+/4b7f2d40ed547f844c3b42b712f035e90357e1e5/content/common/quarantine/quarantine_mac.mm
  - `LSFileQuarantineEnabled` makes files the app creates quarantined by default; sandboxed apps get this behaviour anyway. Whether that alone is the right propagation (it would quarantine files from archives the user made themselves) is a design question. [V] key exists; behaviour [S] https://eclecticlight.co/2025/12/08/who-decides-to-quarantine-files/
  - This applies to **every** backend, including the pure-Rust one, and to symlink and long-path edge cases. It is a security property and needs tests.
- **`.DS_Store`.** Finder litter; exclude on create by default, offer to keep. [R], high
- **Filename normalisation.** APFS preserves the bytes it is given and compares normalisation-insensitively; older Mac tools wrote decomposed (NFD) names into zips while other platforms expect composed (NFC). Listing, matching and "does this already exist" must compare normalisation-insensitively, and creation should have a stated policy. [R], medium. Not verified today.
- **Bundles and packages.** A `.app` or document package is a directory the user sees as one item; the list should present it that way where the platform would, and extraction must preserve symlinks, permissions and executable bits inside it or the bundle's signature breaks. [R], high
- **Symlinks and aliases.** Symlinks are archive entries; Finder aliases are files with bookmark data in xattrs/resource forks and survive only if AppleDouble data is preserved. Extraction must refuse symlink traversal out of the destination. [R], medium
- **Finder tags and comments** are extended attributes (`com.apple.metadata:_kMDItemUserTags`), so they ride on the same AppleDouble mechanism. [R], medium

### 6.3 Probing at runtime

- Frameworks and dylibs: `dlopen` by path and `dlsym` the entry points (system libraries live in the dyld shared cache, so test by loading, not by checking that a file exists). [R], high
- CLI tools: check `/usr/bin/ditto`, `/usr/bin/aa`, `/usr/bin/tar` and parse `--version`; these are part of the base system. [R], medium
- OS version gates through `NSProcessInfo.operatingSystemVersion` or `objc2`'s `available!()` macro. [V] macro exists (0.6.0 changelog)
- Record which backend handled an operation and why another was rejected; CLAUDE.md requires that fallbacks are never silent.

---

## 7. Cross-compiling to macOS from Linux or Windows

### 7.1 What linking needs

- From `objc2`'s own cross-compiling guide: a Rust target (`rustup target add aarch64-apple-darwin`), a linker that speaks Mach-O (`rust-lld` is "a fairly good alternative" to Apple's `ld64`, whose new implementation is not open source), and the SDK's `.tbd` stubs via `SDKROOT`; C headers and a C cross-compiler only if C code is built.
  ```console
  $ rustup target add aarch64-apple-darwin
  $ export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=rust-lld
  $ export SDKROOT=$(pwd)/MacOSX.sdk
  $ cargo build --target aarch64-apple-darwin
  ```
  [V] https://docs.rs/crate/objc2/0.6.5/source/src/topics/cross_compiling.md (high that this is the documented recipe; not run today)
- `cargo-zigbuild`: zig cannot link Darwin frameworks by itself when cross-compiling; the documented workaround is "Set the `SDKROOT` environment variable to a macOS SDK path". It has a `universal2-apple-darwin` target. So zig does not remove the need for Apple's SDK for an AppKit app. [V] https://github.com/rust-cross/cargo-zigbuild (README caveats)
- osxcross: full Clang-based toolchain with `ld64`, `lipo`, `otool`; arm64 and x86_64; recommends "Apple's proprietary SDK … extracted from Xcode or the Xcode Command Line Tools". [V] https://github.com/tpoechtrager/osxcross
- Check the `sdk` field of the result (§1.2). A cross-linked binary that records the wrong SDK version silently gets old AppKit behaviour.

### 7.2 The SDK: obtaining it and the licence

- The macOS SDK alone is in the Command Line Tools package. nixpkgs fetches `CLTools_macOSNMOS_SDK.pkg` straight from `swcdn.apple.com` (with web.archive.org mirrors) and unpacks it with `pbzx` and `cpio`; entries exist for SDK 14.4, 15.5, 26.5 and 27.0. [V] https://raw.githubusercontent.com/NixOS/nixpkgs/master/pkgs/by-name/ap/apple-sdk/metadata/versions.json , https://raw.githubusercontent.com/NixOS/nixpkgs/master/pkgs/by-name/ap/apple-sdk/common/fetch-sdk.nix
- `xmac` does the same outside Nix: reads Apple's public software-update catalog, downloads the roughly 55 MiB SDK sub-package with no Apple ID, pairs it with clang and `ld64.lld`. Its README: the SDK is under Apple's agreement and "you may not redistribute the SDK itself"; it recommends fetching in CI. It also notes `ld64.lld` already writes the ad-hoc signature arm64 executables need. 16 stars, 9 commits. [V] https://github.com/Jarred-Sumner/xmac
- Licence: `objc2`'s guide tells readers to review the Xcode SLA, "especially the sections regarding required use on Apple-branded computers", and calls redistribution of SDKs "a grey area". I did not read the SLA text today. Whether using a fetched SDK on non-Apple hardware is permitted is a legal question this file cannot answer. [V] same objc2 page
- nixpkgs: `apple-sdk` has `meta.platforms = lib.platforms.darwin`, and the manual says "Cross-compilation from Linux is not currently supported but may be supported in the future." The fetch itself is a fixed-output derivation using only `pbzx` and `cpio`, so the SDK tree can be obtained on Linux by reusing that expression even though nixpkgs' Darwin stdenv will not cross from Linux. [V] https://raw.githubusercontent.com/NixOS/nixpkgs/master/doc/stdenv/platform-notes.chapter.md , package.nix in the same directory as above (high for the quotes; the "reuse the fetcher" part is my inference, untested)

### 7.3 What can and cannot be produced off a Mac

| Artefact | Off-Mac? | Notes |
|---|---|---|
| Rust executable for `aarch64-apple-darwin` | Yes, given an SDK | §7.1 |
| Universal binary | Yes | `llvm-lipo`, osxcross `lipo`, or zigbuild's universal2. Whether we need one: macOS 27 is "the first major macOS release to require Apple silicon"; 26 is the last on Intel; Rust demoted `x86_64-apple-darwin` to Tier 2 in 1.90.0; Apple says Intel apps stop running in macOS 28. [V] Macworld; [S] https://blog.rust-lang.org/2025/08/19/demoting-x86-64-apple-darwin-to-tier-2-with-host-tools ; [V] release notes |
| `.app` directory, `Info.plist`, sdef, entitlements | Yes | Plain files |
| `.icns` | Yes | `icns` crate |
| `Assets.car` with a Liquid Glass icon | **No** | `actool`, Xcode only. Build once on a Mac and commit or cache the output (§2.5) |
| Signature (ad-hoc or Developer ID) | Yes | `rcodesign`; staleness risk in §2.5 |
| Notarisation and stapling | Yes | `rcodesign notary-submit` with an API key |
| `.dmg` | Probably | `rcodesign` signs DMGs; creating one off-Mac was not researched |
| App Intents (`Metadata.appintents` plus Swift object code) | **Not reliably** | §4.3 |
| Compiled nib | No | `ibtool`; we do not want nibs anyway |
| SiriKit intent definition | No | Xcode build step |
| Running, screenshotting, AX-dumping, VoiceOver, any verification | **No** | Needs macOS. Hosted runner or the owner's Mac |

---

## 8. Options and open risks for the macOS frontend

No winners are picked here. Each option lists what the evidence above says for and against it.

### 8.1 Document architecture

**A. `NSDocument` subclass defined in Rust.**
- For: the proxy icon, title-bar rename/move, Open Recent, tabs, restoration, "Revert To" and the document-modal sheet conventions are all behaviour users expect "without knowing they expect it", and `NSDocument` is where AppKit keeps them. Splat reports shipping this shape from Rust.
- Against: no readable example of `NSDocument` via `define_class!`; `NSError **` overrides are manual on 0.6.5; designated-initialiser and lazy-registration rules apply; `objc2` types `NSDocument` as main-thread-only while AppKit's concurrent reading is not. An archive is also an odd document: autosave-in-place and Versions are doubtful for a multi-gigabyte zip, and Apple's own Archive Utility is not document-based at all.

**B. No `NSDocument`; windows and recents managed by us.**
- For: full control of threading and of what "save" means; no fight with autosave; less unproven binding surface.
- Against: every freebie in A becomes something to reimplement and to keep matching the system as it changes (the macOS 26 to 27 menu-image reversal shows how fast that moves). This is the usual route by which apps stop being Mac-assed.

**C. `NSDocument` used as a viewer-style document** (autosave off, edits applied as explicit operations).
- For: keeps title bar, recents, tabs and restoration; sidesteps Versions.
- Against: still pays A's binding cost; "document that never has unsaved changes" has its own conventions to get right (what Duplicate, Revert and the edited dot mean).

### 8.2 Binding layer

- **Published `objc2` 0.6.5 + 0.3.2.** For: on crates.io, widely depended on. Against: macOS 26 SDK snapshot, so 27-only API needs raw `msg_send!`; out-parameter overrides are manual.
- **Git dependency on `main`.** For: Xcode 27.2 API, `Result`-returning overrides, nicer ivars. Against: unreleased, breaking syntax, no version to pin but a commit.
- **A small generic Objective-C shim for the awkward parts.** For: `NSDocument` and scripting classes written in the language AppKit expects; VISION.md allows a generic shim. Against: it is exactly the platform-language code the experiment tries to avoid, needs a C compiler and SDK headers when cross-compiling, and "generic" has to be defended each time.

### 8.3 Scripting surface

- **Cocoa Scripting with a generated sdef and KVC classes defined in Rust.** For: scripters get the standard object model, the Standard Suite and correct `whose` clauses for free; the sdef is pure data from the central definition. Against: no prior art from Rust at all; correctness depends on KVC and object-specifier details that only show up at run time.
- **Generated sdef for terminology, Apple events handled by hand** (`NSAppleEventManager`). For: no KVC, no class-name lookups. Against: we would reimplement object-specifier resolution, which is the hard part Cocoa Scripting exists to do.
- **Objective-C shim for scripting classes only.** Same trade as §8.2.

### 8.4 Shortcuts

- **No App Intents; rely on AppleScript, a CLI and Services being callable from Shortcuts.** For: zero Swift, fully cross-buildable. Against: the app contributes no actions to Shortcuts or Spotlight; a long-time Mac user in 2026 would notice.
- **Generated Swift, linked into the app.** For: real actions; the Swift is a build product of the central definition and contains no logic; Perry and ferrokit show the pipeline. Against: needs a Mac with Xcode at build time; puts the Swift runtime in the main binary; discoverability on macOS was not confirmed by the projects I read.
- **Generated Swift in an App Intents extension.** For: main binary stays Rust-only. Against: needs IPC back to the app; extension capabilities for a document app are unknown to me.
- **Commit the Mac-built artefacts** (`Metadata.appintents`, the Swift object, `Assets.car`) so non-Mac hosts can still assemble a complete bundle. For: keeps "cross-compile from anywhere" true for everything except regenerating those artefacts. Against: checked-in binaries that must be regenerated whenever the central definition's actions change, with a staleness check to write.
- **Legacy SiriKit custom intents.** For: Objective-C-compatible. Against: Apple steers away from it, deprecation status is unclear, still needs Xcode.

### 8.5 Bundling

- **Own `xtask`.** For: we need generated Info.plist, sdef, entitlements, icon handling and optional App Intents metadata, which no bundler models; Splat does this. Against: we own signing-order and bundle-layout bugs.
- **`cargo-bundle`.** For: in-process `apple-codesign` signing on any host. Against: "very early alpha", no document types, no notarisation.
- **`cargo-packager`.** For: document associations, entitlements, DMG. Against: off-Mac behaviour unverified.

### 8.6 Deployment target and architectures

- macOS 26+ only and arm64 only would match the current design language and Apple's direction, and remove universal builds. Supporting older systems means the same binary must look right before Liquid Glass and must carry an `.icns`. Not decided here; note that the SDK-version gate (§1.2) applies either way.

### 8.7 Distribution and sandbox

- Developer ID outside the App Store: may probe private facilities (system libarchive), may run unsandboxed. App Store: sandbox mandatory, private API use gets rejected, Finder progress has a reported sandbox limitation. The archive-backend probing story differs between the two.

### 8.8 Open risks, in rough order of how much they could change the design

1. **SDK version recorded by rustc.** If the binary's `sdk` field is wrong, the app silently looks and behaves pre-Tahoe. One `vtool` invocation settles it; nobody has run it yet.
2. **Cocoa Scripting from Rust is unproven.** No prior art found.
3. **`NSDocument` from Rust is thinly proven.** One README says it works; I have not seen code.
4. **Lazy class registration** will produce failures that look like "AppKit ignored my class". Needs a deliberate registration step.
5. **`objc2` release cadence.** macOS 27 API is on `main` only; a breaking 0.7 is pending with no date.
6. **App Intents needs Swift, Xcode and a Mac**, and discovery on macOS was not confirmed even by projects that ship the pipeline.
7. **Liquid Glass icon needs `actool`.** No off-Mac path.
8. **`apple-codesign` is two years without a release.** If it stops matching what macOS accepts, off-Mac signing goes with it.
9. **Quarantine propagation** is a security obligation on every backend, with a track record of others (including Apple) getting it wrong.
10. **Testing on hosted runners:** Automation consent for our own app is not pre-granted, SIP state is unknown, and macOS 27 restricts direct TCC database access.
11. **Open Recent without a nib** may depend on a private menu name. Recalled, not verified.
12. **Finder Sync / Action extensions from Rust:** no evidence either way.
13. **Menu-item images on macOS 27:** the release notes and the HIG text I fetched disagree; needs eyes on Apple's own apps.
14. **SDK licence** for use on non-Apple hosts: unresolved, and not resolvable by research.
15. **Performance of a 100k-row view-based table driven through `objc2`** is unmeasured.

### 8.9 Things I looked for and did not find

- An Apple statement of the Archive Utility wrapper-folder and uniquing rule.
- The Unarchiver's and Keka's exact smart-extract settings from a primary source.
- Any writer for `Assets.car` outside Xcode.
- Confirmation from Apple that SiriKit custom intents are deprecated in the 27 SDKs.
- Whether Command Line Tools alone include `appintentsmetadataprocessor`.
- The Xcode SLA wording on non-Apple hardware (not read).
- Whether `cargo-packager` signs or bundles on a Linux host.

## 9. What an archive manager's jobs are like on the Mac

As of 2026-12-26. **Read, not run:** nobody has looked at a Mac for this. Apple's pages were read as served that day (the text is at
`https://developer.apple.com/tutorials/data/<path>.json`). What Diogenes makes of it is in `plans/macos/outline.txt`.

### 9.1 Asking for a folder

- "In a macOS open panel, you can customize the title of the Open button to reflect the task", for example "Insert"
  ([file management](https://developer.apple.com/design/human-interface-guidelines/file-management)). AppKit: "short words or phrases …
  The button is not resized to accommodate long prompts"
  ([`prompt`](https://developer.apple.com/documentation/appkit/nssavepanel/prompt)).
- BetterZip has "Extract All…" and "Extract Selected…" in its File menu, and its panel's button says "Extract Here", not "Choose" or "Open"
  ([its manual](https://macitbetter.com/library/betterzip/docs/extract)).
- A sheet is for "attaching a file or choosing a location to save it"
  ([sheets](https://developer.apple.com/design/human-interface-guidelines/sheets)). It is about one archive, so it is on that window.
- "You could also provide a way to add new subdirectories" (file management): `canCreateDirectories`. That an open panel has it off by default is from memory.
- Archive Utility asks nothing: where it expands to is a setting (§1.4). So there is no first-party panel for this to copy.

So the button is "Extract", the operation's verb (since 2026-12-26, 0042 section 5). That loses "all" and "selected", and a sheet shows no title. So the panel's
[`message`](https://developer.apple.com/documentation/appkit/nssavepanel/message), "the message text displayed in the panel", is the action's name: "Extract All", "Extract To". **Nobody has seen how that looks on a sheet**, nor
whether a name serves where Apple may expect a sentence (0042 Deferred 3).

### 9.2 ⌘E, and one symbol for three actions

- ⌘E is "Use the selection for a find operation" in Apple's table of standard shortcuts
  ([keyboards](https://developer.apple.com/design/human-interface-guidelines/keyboards#Standard-keyboard-shortcuts)), and "Eject" in Finder
  (<https://support.apple.com/en-us/102650>). "In general, don't repurpose standard keyboard shortcuts for custom actions." The exception, for a shortcut
  whose "action doesn't make sense in your experience", does not hold: there is a search field to come (M3).
- ⇧⌘E or ⌥⌘E instead? "Avoid creating a new shortcut by adding a modifier to an existing shortcut for an unrelated command", same page. BetterZip lists no
  shortcut for extracting all ([its list](https://macitbetter.com/library/betterzip/docs/keyboard-shortcuts/)). So Extract All has none. A person can give it one:
  System Settings, Keyboard, Keyboard Shortcuts, App Shortcuts, by the menu command's title
  ([Mac User Guide](https://support.apple.com/guide/mac-help/create-keyboard-shortcuts-for-apps-mchlp2271/mac)).
- Toolbars: "Don't make people guess or experiment to figure out what a toolbar item does. Prefer simple, recognizable symbols for items instead of text"
  ([toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars)). Three equal symbols are a guess. An `NSMenuToolbarItem` could hold
  the other two under an arrow, but "if you need to list only one or two items, consider using alternative components"
  ([pull-down buttons](https://developer.apple.com/design/human-interface-guidelines/pull-down-buttons)). So there is one button. That the system's default display mode
  shows no labels in the unified style is **from memory**; if it does show them, `macos.toolbar.one-symbol-once` loses its reason.

### 9.3 What is asked meanwhile

Since 0036 there is a fourth alert, whether to go ahead, and it *has* a "Cancel", which Escape presses: that button does cancel what the alert is about. What is said below of the three others stands.

| | Finder, copying | Diogenes |
|---|---|---|
| A name is taken | "Keep Both", "Stop", "Replace"; with several items "Skip" in place of "Keep Both", or while Option is held; "Apply to All" | Skip, Keep Both, Replace (marked); "Apply to All" |
| Escape | not found; "Stop", from memory | leaves the question for later: it stays open, the job goes on, and "Answer…" in its row brings it back (0028) |

Finder's words are from reports of its users, not from Apple
([1](https://discussions.apple.com/thread/255040709), [2](https://discussions.apple.com/thread/4500304), [3](https://discussions.apple.com/thread/6337486), as a search
engine quoted them; the third is gone). Not seen.

- "Up to three buttons"; "always use 'Cancel' to title a button that cancels the alert's action"; Escape or ⌘. are ways "to cancel an onscreen alert"
  ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)). None of the three alerts of a job has a "Cancel", because none of their buttons
  cancels the action. Escape presses "Keep Locked", and in the other two nothing: the plan says `SetsAside`, for which the realiser has to catch the key and end the sheet. **Whether that can be done
  is not known** (0028 Deferred 1); if not, the key does nothing there.
- `NSAlert` offers a sheet or an app-modal dialog and nothing else
  ([`NSAlert`](https://developer.apple.com/documentation/appkit/nsalert)). **A question without a window that does not stop the rest of the app** (0027 item 4.5) is
  therefore something it does not offer. Not tried. The plan has a window of ours with standard controls, in front and without the keyboard (`MacosJobQuestionsPlan::without_window`, 0039).
- Quitting: "if there's a destructive action, include a Cancel button"; "if you want to encourage people to read an alert …, avoid making any button the default
  button" (alerts). `NSTerminateLater` runs the loop in the modal-panel mode
  ([Apple](https://developer.apple.com/documentation/appkit/nsapplication/terminatereply/terminatelater)).

### 9.4 Where a job shows, and its end

- "When it's feasible, let people halt processing … include a Cancel button"
  ([progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators)). The same page wants an alert before a cancelling that loses
  progress. The plan has none: 0027 rules that every surface leads to Cancel, and says nothing of a question.
- "Your app's notifications don't appear when your app is in the front"
  ([notifications](https://developer.apple.com/design/human-interface-guidelines/notifications)).
- "Hide unavailable menu items, don't dim them", of context menus
  ([context menus](https://developer.apple.com/design/human-interface-guidelines/context-menus)): "Open" heads the menu of an entry and is not seen before M5.
- **From memory, to be looked at:** the symbol `xmark.circle.fill` for the round button beside a bar, as Finder has it, and that Mail calls its window for running
  tasks "Activity", which is where that title is from.

### 9.5 Telling somebody that what they asked for was not done

As of 2026-12-26. Read, not run. What Diogenes makes of it: `refusals` in `plans/macos/outline.txt`.

- "Use an alert — not a notification — to display an error message" ([notifications](https://developer.apple.com/design/human-interface-guidelines/notifications)). "In informational alerts only, you can use 'OK' for acceptance"; "if the title is a
  sentence fragment, use title-style capitalization, and don't add ending punctuation"; "avoid showing an alert when your app starts" ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)). The last is why a window that is put back at login tells
  nobody anything (0030 item 3); an alert after "Extract" in Finder may be the first thing that a freshly started app shows all the same.
- An `NSAlert` without a window would stop the app's other windows (§9.3), so what is told without one is a window of ours with standard controls (0039), which has the keyboard.
- While a sheet is up, Quit ends "without consulting the application delegate" unless `preventsApplicationTerminationWhenModal` is `false`
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/preventsapplicationterminationwhenmodal)). The plan says that it is.
- **From memory, to be looked at:** that the only button of an `NSAlert` has Return and not Escape. A button has one `keyEquivalent`, so the realiser has to see to the second.

## 10. Signing on a hosted runner: what the organisation's secret holds

As of 2026-12-27. Verified by experiment: workflow `signing-probe` ([run 52122370052](https://github.com/qyriad-misc/diogenes/actions/runs/52122370052)), which reads the organisation secret `APPLE_DEVELOPER_ID_APPLICATION_PEM` on `ubuntu-latest` with OpenSSL and prints yes and no only.

| Asked | Answer |
|---|---|
| Is an organisation secret visible to this (public) repository? | yes |
| Certificates in it | 1 |
| Marked by Apple as Developer ID Application (extension `1.2.840.113635.100.6.1.13`, the field Developer ID requirements test: [TN3127](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements)) | yes |
| In date | yes, until 7 September 2031 |
| Private keys in it, encrypted or not | **0** |

- **So it cannot sign yet.** A certificate is the public half. `codesign` needs the identity: the certificate together with its private key, which lives in the keychain of the Mac that made the signing request. The probe's second job (import into a keychain of its own on `macos-latest`, sign a program that does nothing with hardened runtime and Apple's timestamp, verify) did not run for that reason, so whether the chain to Apple's root is on the runner is **not known**.
- **What would make it sign:** the identity exported from Keychain Access as PKCS #12, kept as two secrets (the file in Base64, and its passphrase), as GitHub's own guide has it ([Sign Xcode applications](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications)). The probe reads PEM today and would need the few lines that decode a `.p12` instead.
- **Signing is not notarizing.** Software distributed with Developer ID has had to be notarized since macOS 10.15 for Gatekeeper to run it when downloaded ([Apple](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)); `notarytool` wants an App Store Connect API key or an Apple ID with an app-specific password ([TN3147](https://developer.apple.com/documentation/technotes/tn3147-migrating-to-the-latest-notarization-tool)). No such secret exists here.
- **The log is public and the certificate names a person.** The subject of a Developer ID certificate is the holder's legal name. GitHub masks a secret's own text, not what a tool derives from it, so no workflow may print `codesign -dv`, `security find-identity` or `openssl x509 -subject` output. The probe's header says so. A signed and published program carries that name in its signature in any case; that is the owner's to decide before M9.H.
- **To falsify:** run `signing-probe` again (Actions, "Run workflow") after the secret changes.
