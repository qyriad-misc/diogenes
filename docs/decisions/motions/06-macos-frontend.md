# Motion 06 — macOS frontend: document architecture and the Swift budget

## Question
See `docs/research/macos.md`. Two linked questions: (a) is the macOS app built
on the NSDocument architecture, and (b) how is Shortcuts (App Intents)
supported given the "as little Swift and Objective-C as possible" rule?

## Proposition
(a) **AppKit via objc2, zero nibs, NSDocument-based**: each open archive is an
NSDocument subclass declared in Rust, so the proxy icon, title-bar menu, Open
Recent, window tabs, restoration and document-scoped scripting come from the
framework rather than being imitated. The central definition's notion of a
"document scene" maps onto NSDocument on macOS and onto plain windows
elsewhere.

(b) **AppleScript is implemented fully in Rust** (generated `.sdef`, scripting
classes declared with objc2). **App Intents are generated Swift**: the build
emits a small Swift source file from the central automation model whose
intents call a C ABI exported by the Rust code; no hand-written Swift exists
in the repository. If the Swift toolchain is unavailable (cross-compiling),
the app builds without Shortcuts support and says so.

## Alternatives the opposition may champion
- **Not NSDocument**: an archive is browsed, not edited-and-saved; NSDocument's
  save/autosave/versions model fights an archive manager, and a plain
  NSWindowController per archive plus NSDocumentController-free recents is
  simpler and more honest.
- **No Swift at all**: reach Shortcuts only through AppleScript/Services/URL
  schemes and record App Intents as a documented limitation.
- **A hand-written Swift package** for App Intents (and possibly Quick Look /
  Finder extensions), accepted as the cost of doing business.
- **SwiftUI shell** for the parts where AppKit-from-Rust is worst.

## The judge must decide
NSDocument or not (and if so, how its lifecycle maps to the shared core); the
Swift policy; and what is deferred.
