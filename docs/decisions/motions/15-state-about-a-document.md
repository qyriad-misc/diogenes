# Motion 15 — Small state about a document: observables, toggles and facts when several are open

(This is the "Motion A" that `0017` item 2 referred; it is due before roadmap
packages M2.H, which declares the first observables that depend on a document,
and M3.C, which declares the first facts.)

## Question
*When several documents are open, which of them is an observable, a toggle or
a fact about?*

Today there is one value for each observable key (`0003`, `0011`), and
`StoreView::only_document()` answers only while exactly one document is open
(`0017`, provisional). That was tolerable while one document was all a
session held. It is not now:

- `0021` makes the archiver's Open take several files, and puts several
  documents in one KDE window as tabs. Two windows, or two tabs, each show
  commands whose enabled state depends on *their* document: Extract is enabled
  by "something is selected", and a selection belongs to a document.
- `0021` rules that **the store has no window**. It warns: "Motion A …, whose
  is a toggle: 'the window's' is now an answer with a price", and "nothing may
  assume one document for a window on KDE: look observables, actions and title
  up through" the document.
- `0015` Deferred 3 is the first toggle in hand (a view option the user flips);
  `0017` item 6 holds every `DetailPart` and fact sheet scene until this is
  ruled, because the values of a `FactSheetDeclaration`'s facts have no source
  and their subject may be the document *or its selection* (`DetailSubject`).
- Scripts read these values (`0015` D3), so the answer is part of each
  platform's automation surface: AppleScript properties of a document, D-Bus
  properties on the Linux desktops, COM on Windows.

Fixed and not to be reargued: one `!Send` store, a pure `update` with a 2 ms
budget per input, state bounded by the definition and not by document size
(`0003`); `derive_observables` runs once per input (`0011`, `0017`); the
`StoreApplication` trait's four methods as the seam (`0011`), though this
motion may change their signatures; the store has no window (`0021`); plans
are resolved ahead of time and realisers hold no rules (`0001`).

## Proposition (a strawman, written to be attacked)
**Scope is declared.** Each `ObservableDeclaration` says what it is about:
`OfTheApp` or `OfADocument`.

- An app observable has one value. A document observable has one value per
  open document, stored with the document, and no value where there is none.
- `derive_observables` is handed the documents that the input touched and
  derives only theirs (plus the app's), so the cost per input stays bounded by
  the definition and not by how many documents are open.
- `ChangeSet` names `(document, key)` for document observables. A realiser
  shows, for each window or tab, the values of the document it houses; an
  action enabled by a document observable is disabled where there is no
  document, and well-formedness rejects a placement that can never have one.
- A toggle is an observable with a setter and has the same two scopes. A
  "window's" toggle does not exist in the vocabulary: what a user would call
  the window's is the document's on platforms with one document per window,
  and where documents share a window (KDE's tabs) the plan says whether the
  realiser shows the current tab's value or keeps one for the window and
  applies it to each document it houses.
- Facts are derived values of a declared subject, `OfADocument` or
  `OfASelection`. A fact's value is computed off the UI thread by a worker
  (it may need the archive), arrives as a message like a snapshot does, and is
  kept only while something shows it.
- Scripts read a document's observables and facts as properties of that
  document, and the app's as properties of the application.

## Alternatives the opposition may champion
- **Every value in a context, with no declaration.** Each observable is
  evaluated for each open document and once for none; the definition says
  nothing and cannot say it wrongly. Costs: derivation per document on every
  input, app-wide values stored many times, and nothing says whose a toggle is.
- **The document in front.** One value per key, about an `active_document`
  that realisers report with a new intent. It is how most toolkits' action
  state works (one menu bar, one focused window), it is the smallest change,
  and macOS's single menu bar is exactly this. It is wrong wherever two
  windows show toolbars at once, and a script reads whatever is in front.
- **Scope by type, not by declaration.** `Observable<T>` and
  `DocumentObservable<T>` are different Rust types with different key spaces,
  so that an action enabled by a document's observable cannot be placed in an
  app-wide context at all: the definition does not compile, where the
  proposition needs a well-formedness check to find it.
- **Three scopes: the app, a document, a view of a document.** A sort order,
  a filter, a current folder and a selection belong to *a view*; if a
  document can ever be shown twice (a detached copy, a split view, macOS's
  "New Window for document"), state stored with the document is in the wrong
  place and cannot be moved later without changing every signature again.
- **Facts are not observables at all** and belong to a different motion: they
  are requested, slow, and possibly large; folding them into one ruling with
  small synchronous state makes both worse.

## The judge must decide
1. The scopes that exist, and how a definition states them: exact Rust types
   and names in the vocabulary, and the well-formedness checks.
2. The store's side: where values live, what `derive_observables` receives and
   returns (the `StoreApplication` signature), how `ChangeSet` names a change,
   and the cost per input when N documents are open, held to `0003`'s budget
   by a test.
3. The realiser's side, given that the store has no window: how a window or a
   tab finds the values it shows, on one-document windows and on KDE's tabs,
   and what a context with no document shows.
4. Toggles: who owns one, where its value persists, and what `0015` Deferred
   3's case becomes.
5. Facts: declared how, derived by whom and on which thread, kept for how
   long, and what `DetailSubject`'s "selection" means at 10⁶ selected entries.
   Or a reasoned ruling that facts need their own motion, and what M3.C does
   until then.
6. What a script reads, per scope, and which later package (M4) carries it.
7. What changes in the code now, and which roadmap packages carry the rest.
