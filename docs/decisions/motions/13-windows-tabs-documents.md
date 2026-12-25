# Motion 13 — What a window is to its user: documents, windows and tabs

## Question
A Diogenes definition can declare a document kind, and the store can hold
several open documents. Nothing says how documents relate to windows, and
four things now depend on an answer:

- **The owner requires it.** `0019` D7, in their words: "It feels slightly
  surprising that Ark *doesn't* allow tabs, so Dolphin/Gwenview/Okular feels
  like the stronger convention here, where tabs and windows can easily be made
  into each other." And D2: KDE's Close closes "the open tab if the window has
  tabs, or the open window if it doesn't". `0019` records that the vocabulary
  "has no way for a definition to say that its documents may share a window;
  that is now a required addition".
- **Realisers already improvise.** `0020` (Deferred) leaves "which window a
  new document takes, or replaces" to this motion. Meanwhile GNOME reuses an
  empty window, otherwise opens a new one, and a window showing a failed open
  stays. The KDE realiser does its own version of the same.
- **The idiom rules found it missing.** `docs/research/vocabulary-findings-m1.md`
  findings **2** (what a window is to its user; what Close closes; what Quit
  ends; "New Window" and "New Tab"; whether windows join in tabs) and **3**
  (whether several documents may be opened at once: a file dialog that takes
  several, a window each). Each platform's rule packages guessed.
- **Later work leans on it.** Jobs name their document (`0003`, `0017`);
  automation exposes documents and, on some platforms, windows (`0006`:
  AppleScript; D-Bus on the Linux desktops; COM on Windows); macOS gets window
  tabs from AppKit whether asked or not (`0006`, NSDocument as file-identity
  shell); `0010` Deferred 5 (the last window closing while jobs run) is a
  neighbour of this question and stays its own.

What is fixed and may not be reargued: one `!Send` store on the UI thread
with state bounded by the definition and not by document size (`0003`); idiom
is resolved ahead of time into plans whose nodes carry their reasons, and
realisers hold no rules (`0001`); `open_document` resolves whether a document
is new or already open (`0013` C10, as amended by `0020`: reopening re-reads);
on KDE there are tabs, tab and window convert into each other, and Close
closes the tab first (`0019` D2, D7).

## Proposition (a strawman, written to be attacked)
**The definition says only how its documents relate to each other; each
platform's rules decide what a window holds; the store never hears of a
window.**

1. *Vocabulary.* `AppDefinition` gains one declaration, provisionally
   `DocumentCompanyDeclaration`, with two facts: whether several documents may
   be open at once (`Single` or `Several`), and whether documents are
   independent of each other (`Independent`: each is complete alone, which is
   what makes sharing a window a matter of taste; the alternative,
   `Related`, is not needed by the archiver and is left out until an app
   needs it). A file parameter that takes many under `Several` means "one
   document each".
2. *Plan.* Each platform plan gains a node, provisionally
   `<Platform>WindowHousingPlan`, resolved by rule from that declaration:
   - KDE: documents are tabs in a window; a tab can be detached into a window
     and a window dropped into another as a tab; the tab bar hides with one
     tab; Close closes the tab, then the window (Dolphin, Okular, Gwenview as
     checked, not as remembered).
   - macOS: one window per document, with AppKit's automatic window tabbing
     left on, so the system's own "Merge All Windows" and "Move Tab to New
     Window" do the converting.
   - GNOME: one window per document, no tabs (File Roller, Image Viewer,
     Document Viewer).
   - Windows: one window per document, no tabs.
   The node also states, per platform, the rule for **which window a new
   document takes**: the origin of the request (`RequestOrigin`: a window's
   own Open, the file manager, a script, a drop) decides between "here",
   "a new tab", and "a new window"; an empty window or one showing a failed
   open is taken over first.
3. *Commands.* Close, Quit, "New Window", "New Tab", "Detach Tab" and their
   kin are not declared by the application. They are catalog actions that a
   platform's rules add when its housing has the thing they act on, exactly as
   KDE's Close is added now.
4. *State.* The relation of window to document lives in the realiser, as
   presentation state. The store keeps documents; `StoreView` is asked for a
   document's view by document id; intents and transitions keep naming their
   document and never a window. Automation that must expose windows (AppleScript's
   `windows`, KDE's `/MainWindow_N`) is answered by the realiser.

## Alternatives the opposition may champion
- **The store owns windows.** Window and tab identity is small state, bounded
  by what the user has open; putting it in the store makes "which window does
  this document take", "what does Close close", "is this the last window" and
  "focus the tab that already shows this file" pure, testable in `cargo test`
  with no toolkit, and identical in meaning across four realisers. The
  proposition makes four realisers each re-implement the placement rule in
  toolkit code, which is where `0001` says rules must not live.
- **The definition says more.** A definition could state the housing it
  wants as a typed preference (`PreferTabs`, `PreferWindows`) that a platform
  honours where it has the means, in the way prominence is a hint: the owner's
  own argument for KDE tabs was about *this app* (an archive browser is like a
  file manager), not about KDE apps in general, and a rule keyed only on
  "independent documents" would give tabs to an app that should not have them.
- **The definition says less.** Nothing is added to the vocabulary: several
  independent documents is what a document kind already means, and housing is
  entirely each platform's rule plus the app crate's typed overrides (`0001`).
- **Tabs elsewhere.** Windows 11's first-party apps moved to tabs (File
  Explorer, Notepad, Terminal); GNOME's Files and Text Editor have tabs
  (`AdwTabView`, with tab overview on narrow windows) while File Roller has
  none. An archive browser may be closer to a file manager than to a viewer
  on every platform. The advocates should argue each platform from its
  first-party apps as checked today, and say what the realiser would cost
  (`0005`'s Win32 frame with WinUI islands has no stock tab strip in the
  title bar without more work; `0010`'s libadwaita has one).
- **A window is an app of its own** (Ark's, Dolphin's and Okular's Quit ends
  one window, as finding 2 records): whether Quit is per window on KDE.

## The judge must decide
1. The vocabulary: what, if anything, a definition declares; exact Rust types
   and names, and which well-formedness checks follow.
2. The plan nouns per platform, their rule names, and for each of the four
   platforms whether documents share a window, by what means, and on what
   cited evidence. KDE's answer is given by the owner; its details are not.
3. Where the window-to-document relation lives (store or realiser), with the
   signatures that follow: what intents and transitions carry, what
   `StoreView` answers, and how the answer is tested without a toolkit.
4. Which window or tab a newly opened document takes, as a rule stated once:
   by `RequestOrigin`, for one file and for several, for an empty window, for
   a window showing a failed open, and for a document that is already open.
5. Which commands exist because of housing (Close, Quit, New Window, New Tab,
   detach, merge), who declares them, and what each does on each platform.
6. What the last tab or window closing means for the application's life,
   only as far as it must be said to leave `0010` Deferred 5 answerable.
7. What changes in M1's code now, and which roadmap packages carry the rest.
