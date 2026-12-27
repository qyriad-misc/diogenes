# Decision 0018: Gaps in the plan types — a digest of the file and not of the plan, `Create` for our window, and job questions as fields of a plan

## Status

Decided 2026-12-25; ruled by a single neutral judge **without advocates**. The items are gaps
found while implementing rulings 0001 and 0004 (roadmap M0.3a): a sentence that contradicts
the toolkit's source, a function that needs an argument its ruling did not give it, a
reference the dependency rules forbid. Those rulings were litigated, and nothing here reopens
what they decided. The judge also reviewed the crates; item 6 records what that review
changed. Applied to the crates in the same series of commits.

| Item | What M0.3a had | Ruling |
|---|---|---|
| 1. Who derives `Bake` | `diogenes-ui-model` too, behind a feature | confirmed |
| 2. `setupGUI`'s options | 0004: `ToolBar \| Keys \| Save` | `ToolBar \| Keys \| Save \| Create` |
| 3. The `.rc` emitter | a third parameter, `version` | confirmed, for that emitter alone |
| 4. A job's own questions | a plan cannot name them | it does not name them: one field for each |
| 5. The digest | FNV-1a over the plan's `Debug` | the artifact's own text |

## Decision

### 1. `diogenes-ui-model` derives `Bake`

0001 D7's row for `diogenes-ui-model` reads: "`diogenes-ui-hints`; `databake` behind a
feature". The feature is called `databake`, is off by default, is turned on by
`diogenes-plan/databake`, and is enabled only by `xtask` and by tests.

### 2. The options are `ToolBar | Keys | Save | Create`

For every window that is a `KXmlGuiWindow` and shows menus. `StatusBar` is added by the rule
that first puts something in a status bar. M1.C's rule cites this item, not Ark: Ark leaves
`Create` out because it is a `KParts::MainWindow` and calls `createGUI(part)`, and 0004 D1.2
rules that we have no part.

### 3. One emitter has a third parameter

```rust
// diogenes-idiom-kde
pub fn emit_kde_xmlgui_rc(plan: &KdePlan, definition: &AppDefinition, version: u32) -> PlanSealedArtifact;
```

Every other emitter has the two of 0001 D6.1. `xtask plan` uses the third so:

- `--check` emits with the version of the checked-in file and compares the whole text;
- `--write` does the same. If they are equal it writes nothing; if not, it emits again with
  that version plus one. With no file, the version is 1.

So nothing ever edits the text of an `.rc`, and "the body, version excluded" (0001 D6.4) is
compared by making the versions equal.

### 4. A plan has one field for each question a job can put

1. `diogenes-plan` gains **no** edge to `diogenes-job-model`, and no enum of question kinds.
2. Each plan gains one struct for the questions of running jobs, with one required field per
   variant of `JobPromptQuestion`: a name that is taken, a password, an entry that failed. The
   type of each field is that platform's own noun. On KDE the first may be a
   `KIO::RenameDialog` and the second a `KPasswordDialog` (0004 D1.5), which can hardly be told
   the same things as an `AdwAlertDialog`.
3. The realiser, which has the job vocabulary through `store::job`, matches `JobPromptQuestion`
   exhaustively and takes the field. A plan cannot leave a kind out, and a new kind stops four
   realisers from compiling until each plan has a field for it.
4. Where a button must say what it answers, the plan has its own small enum of answers, as
   `KdeMessageBoxAnswer` already has for the store's.

The structs are added by M2.I–K, who know what goes in them. Until then the rule is in the
documentation of `diogenes-plan`.

### 5. A digest covers the text of one artifact

```rust
// diogenes-plan
pub struct PlanDigest(pub Cow<'static, str>);                       // 16 hexadecimal digits
pub struct PlanSealedArtifact { pub text: String, pub digest: PlanDigest }
impl PlanDigest {
    pub const BLANK: &'static str;                                  // sixteen zeros
    pub const XML_COMMENT: &'static str;                            // "<!-- plan-digest: 0000000000000000 -->"
    pub fn seal(text: &str) -> PlanSealedArtifact;                  // panics unless BLANK occurs once
    pub fn found_in_xml(text: &str) -> Option<Self>;
}
```

1. It is FNV-1a, 64 bits, over the UTF-8 text of the artifact with the digest blank and
   everything else final, the `version` included.
2. Only an artifact that a **realiser loads and compares** carries one: the KXMLGUI `.rc` in a
   comment, the GSettings schema in its key `plan-digest` (0010 D6.2). Their emitters return a
   `PlanSealedArtifact`; the others return a `String`.
3. There is **no digest of a plan**. `plan.rs` holds the plan, and beside it one constant per
   sealed artifact: `KDE_XMLGUI_RC_DIGEST`, `GNOME_GSETTINGS_SCHEMA_DIGEST`. The binary hands
   it to its realiser as a parameter, which 0001 D4.1 allows. A binary never computes one.
4. A reason is not in any artifact, so correcting a citation changes `plan.rs` and nothing
   else: no digest, no `.rc` version.
5. The realiser compares the `.rc` that was **installed**, not the one KXmlGui chose: the
   user's own copy keeps the comment of the file it was made from.

### 6. What the review changed

- **Missing nouns**, added: a GNOME catalog action's group and name; what a file filter is
  called on GNOME and Windows; which window shows when the app is started with nothing to open
  (`<P>EmptyStartPlan`), which on macOS may be no window or an open panel; why a Windows
  placeholder's button is accented.
- **What a node's documentation says of every one of its kind is part of the plan.** A tree
  view's selection mode is not a field, because it never varies, and not the realiser's choice.
- **The nearest `because` around a node speaks for it.** Not every struct has its own.
- **Wording**: an access key is no longer marked inside the name of an argument; there is a
  function for a value that contains the marker; a label or message that is not declared is an
  `IdiomDiagnostic`, on which `plan --check` fails. It is still *shown* as `⟨its-key⟩`: if it
  gets that far, a visible key is better than an empty button.

Confirmed as they are: `<P>ActionEffect`, by 0017 item 4; the override changes, which are 0001
D5.2's list; macOS's condition with one member, since AppKit answers for itself what the others
condition; labels in the platform's own words.

## Why

**The digest.** 0001 D4.5 asks one question: is the file on disk the one this binary was made
with? Two answers were possible that leave the compiler out. One is to give every plan type a
second derive (`serde`, with an encoding we fix) and digest the plan without its reasons. It
keeps one digest per platform, costs some two hundred types a derive, and still raises a false
alarm: moving a header-bar button would tell a user that the settings schema is stale. The other
is to digest the file. It is the question itself, needs no derive, and decides "what does it
cover" without a list. What is lost is a name for "this whole plan", which nothing used:
staleness is decided with `==` (0001 D3.5).

**Fields, not kinds.** An edge from plan to job-model would let the compiler tie the two
together directly, and that is the best argument for it. But the only thing a plan would do with
the enum is use it as a key in a list, and a list can lack an entry. Fields give the guarantee
the edge was wanted for, and 0001 D7 stays closed. The cost is that a new kind is noticed in the
realisers and not in the plans.

**A third parameter, not an editing function.** The alternative kept D6.1's signature by emitting
`version="0"` and replacing it afterwards. Then the pure function's result is never the file, and
something has to parse XML that we wrote ourselves.

## What was checked

All on 2026-12-25 in the Linux sandbox; Nix dev shell, KF 6.33.0, Qt 6.12.1.

- **`setupGUI`, read**, tag `v6.33.0` of
  <https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlguiwindow.cpp>: lines 348–350,
  `if (options & Create) { createGUI(xmlfile); }`, are the only use of `xmlfile` in `setupGUI`
  (329–365). `createGUI` (367 ff.) makes the Help menu, loads `ui_standards.rc` (432) and ours
  (435). `kxmlguiwindow.h` 316–321: "when using KParts::MainWindow, remove this flag from the
  setupGUI() call, since you'll be using createGUI(part) instead".
- **`setupGUI`, run.** A C++ program of 60 lines: a `KXmlGuiWindow` with Open, Quit and one
  action of its own, and an `.rc` that places the last. Under `QT_QPA_PLATFORM=offscreen` it
  printed its menus; under `tools/headless-run --desktop kde` it was photographed.

  | | `ToolBar \| Keys \| Save` (11) | with `Create` (27) |
  |---|---|---|
  | `xmlFile()` | empty | `probeui.rc` |
  | menu bar | **none** | File (Open, ours, Quit), Settings, Help |
  | toolbars | **none** | `mainToolBar`: Open, separator, ours |
  | collection | no `help_…` action, so no About | seven more, `help_about_app` among them |

  The first screenshot shows a title bar and an empty view; the second a menu bar and a toolbar.
- **The Help menu.** `help_donate` is made only if the bug address is `submit@bugs.kde.org`, and
  `help_report_bug` only if there is one (`khelpmenu.cpp` 139–146). `KAboutData` starts with
  KDE's: the probe had both, and with an address of its own only the second. Making
  `KStandardAction::AboutApp` as well left one About in the menu.
- **`org.kde.KMainWindow.actions`** lists an action only if a widget has it
  (`kmainwindowiface.cpp` 30–44). Called over D-Bus on the running probe, it returned all 13.
- **A kebab-case name has no object** under `…/MainWindow_1/actions/`, since a D-Bus path allows
  no `-`: `own-thing` was missing there and `own_other` was not. `activateAction("own-thing")` on
  `org.kde.KMainWindow` triggered it.
- **The comment does not hide the version.** With `<!-- plan-digest: … -->` before `<gui>`, a
  shipped version 7 won over a user's version 6. The user's file was rewritten and has our
  comment (hence item 5.5).
- **`Debug`**: "Derived `Debug` formats are not stable, and so may change with future Rust
  versions" (<https://doc.rust-lang.org/std/fmt/trait.Debug.html#stability>).
- **Item 1.** With `diogenes-ui-model/databake` removed from the feature, `cargo check -p
  diogenes-plan --features databake` fails with E0599 on ui-model's ids (`ActionId` has no
  `bake`), and neither crate could implement the trait for the other.
- **The dependency rule.** Adding `diogenes-ui-hints` as a dev-dependency of `diogenes-plan`
  makes `cargo xtask layout --check` fail, naming the edge.
- **Read, not run:** Files' list view (`nautilus-list-view.c`: resizable columns, no separators)
  and pill button (`nautilus-files-view.c`); Ark's `ArchiveView`; `AdwWindow`'s default minimum
  of 360×200 px (`adw-window.c`, 1.10.0); Qt's `application/octet-stream` for "All files".

**Not verified:** any plan executed against a toolkit; anything on macOS or Windows.

## Consequences for other areas

- **M1.A.** Declares its issue tracker, or KDE offers to report our bugs to KDE.
- **M1.B.** `app.shortcuts` is a catalog action with a name. A resolver reports undeclared
  wording and says which window an empty start shows.
- **M1.C.** Item 2. `help_donate` is not in the plan of an app with an issue tracker of its own.
  `file_open` is on `mainToolBar` too, placed by `ui_standards.rc`. The emitter seals.
- **M1.D.** Chooses `MacosEmptyStart`, with a citation; if it is `MenuBarOnly`, the placeholder is
  `NotRealisedHere`. A Windows `Status` band has no words yet for "3 items selected".
- **M1.E.** Item 3's two procedures; the digest constants of item 5; no `<P>_PLAN_DIGEST`.
- **M1.K.** Exports `actions` and `catalog_actions`, and no more.
- **M1.N.** Tells `KAboutData` the issue tracker before a window exists. Makes nothing for
  `HelpMenu`. Compares the installed `.rc` (item 5.5).
- **M1.P, M1.Q and every later run on KDE.** Actions are listed and activated through
  `org.kde.KMainWindow`, not through objects under `…/actions/`: those of our own actions do not
  exist.
- **M2.I–K.** Item 4. **M3.D.** The schema's emitter seals.

## Deferred / open

1. **What an empty start shows on macOS.** No ruling says. Settled by M1.D from the research, or
   by a short ruling if it finds none; until then the toy plan's window is not a precedent.
2. **Whose facts a detail part shows.** `DetailSubject` is a hint, and no plan states what it
   comes to. Waits for the motion of 0017 item 4.6, before M3.C.

## Revisit if

- A realiser has to compare something that is in the plan and in no file: then a digest of the
  plan is wanted after all, over an encoding of ours.
- A third artifact is loaded by a realiser and is not XML: `found_in_xml` is then one of two.
- The plans' answer enums for jobs repeat job-model's in full on all four platforms: the edge
  would be cheaper than the copies.

## Amendments

### 2026-12-26: by M2.J, on KDE

1. **Item 4, what "Cancel" answers.** `KIO::RenameDialog` and `KIO::SkipDialog` have "Cancel" beside "Skip", and in KDE it stops the whole job. 0008 §3 and 0002 D7.3 say what a
   question that is *dismissed* means, which is to skip, and not what a button named Cancel does. The plan says it for each dialog (`KdeJobQuestionCancel`): in those two it
   stops the job, with what is done staying done, and in the password dialog, which has no Skip, it is `Dismissed`. **Escape goes with it**, because those dialogs return the same for
   both. So on KDE Escape in those two does more than 0002 D7.3 allows a dismissal to do. The other way round, a button "Cancel" would skip one file and ask about
   the next. It is one field of one rule each.
2. **Item 4, "Keep both" is not offered on KDE.** KDE's dialog asks for a name, and `JobConflictChoice` cannot carry one. Settled by whoever gives it a
   variant for that; until then `RenameDialog_NoRename`.
3. **Beside the questions**, `KdePlan` says what is said when a job has ended (`job_endings`). 0013 C11 forbids showing a job that left something out as a plain success, and no ruling
   says how else.

### 2026-12-26: by M2.I, on GNOME

Appended by the package that wrote GNOME's questions. Each fills a gap.

4. **Item 4, Escape.** On GNOME it is `JobPromptAnswer::Dismissed`, as 0002 D7.3 has it: a job's dialog has no response that Escape chooses, and libadwaita lets
   `close-response` name none. So none of the three has a button "Cancel", since the guidelines want Escape to press one that is there. This departs from Files, where Escape in the same
   dialog ends the whole operation.
5. **Item 4, stopping the job from its question.** The guidelines allow three buttons. After a failure they are "Stop", "Skip" and "Try Again". For a name that is taken they are "Skip", "Keep Both"
   and "Replace", so there one has to skip and then cancel in the list of jobs. "Apply to everything" makes that two steps and not one for each file.
6. **Item 4, a password's reach is not asked.** It is `AllOfThisKind`: the engine finds out by trying which entries it opens.

### 2026-12-26: by M2.K, on macOS and Windows

Appended by the package that wrote the questions of those two. Each fills a gap.

7. **Item 4, Escape** presses a button on both: "Skip", or "Keep Locked" for a password. It is not `Dismissed` as on GNOME (amendment 4), because an `NSAlert` cannot be left without one of its
   buttons, and closing a prompt frame presses its cancelling one (0005 D6.2). What it costs is the same, one file. The one difference: with "Apply to All" checked it is for all, which whoever
   pressed it could see.
8. **Item 4, the buttons** are GNOME's (amendment 5), three at most on both by the guidelines, and Finder's "Stop" for a name that is taken is not among them. On Windows the button that ends the job
   after a failure is "Stop" and not "Cancel", as Microsoft has it, because Escape would then have to press it.
9. **Item 4, Enter** does nothing in two of macOS' three, where the guidelines want no default if people should read. On Windows it is the safe choice, "Skip". For a password it is "Unlock" on both.

### 2026-12-26: by M2.M

Appended by the package that built KDE's job surface and dialogs. Each fills a gap.

10. **Item 4, KDE, what is the source** of a name that is taken: the entry's place in the archive (`ark:<archive>/<entry>`) and its size, never what is staged. No time is shown, although 0032 item 27
    makes the entry's own known: given one time KDE claims that the source is more recent, and given both it adds "Overwrite older files", for which a job has no answer.
11. **Item 4, KDE, what failed.** KDE's dialog names nothing, so its text begins with the entry's name.
12. **A folder dialog says what it will do.** `KdeFileDialogPlan::accept_label`, by the rule `kde.gather.destination-named-after-action`. KDE's word would be "Open".

### 2026-12-26: by 0028

Appended after 0028 (answers to a job's question) was decided.

13. **Amendments 4 and 7, and 5 as to a taken name,** are superseded, and 2 is settled: what Escape does is 0028 items 1 and 4, GNOME's dialog for a taken name is its item 5, and a name can be typed (item 6).
14. **Amendment 1 stands, but for "with what is done staying done".** That is so where each file goes to its place by itself. A job that makes one new folder keeps nothing when it is stopped (0028 item 7).

### 2026-12-26: by 0041

15. **Amendment 10 changes.** The source is `zip:<archive>/<entry>`, by the scheme that KDE itself has for archives of the type, as in Ark; and `archive:` where there is none, or where the contents are in doubt. With `zip:` KDE finds the date by itself and
    shows it on both sides, without the claims that amendment 10 feared: those come of times that are *given* (0041 item 1).

### 2026-12-27: by 0064 (not built: roadmap M3.AM)

16. **Item 6, what a node's documentation says of all of its kind,** stands, but not for a number that an app might want otherwise: that is a field (0064, "Consequences"). The old text stands as history.
