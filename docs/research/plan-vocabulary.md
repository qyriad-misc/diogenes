# The plan vocabulary: nouns chosen for M1, and whether `databake` can write them

As of 2026-12-25. Written by roadmap package M0.3a. The types are
`crates/diogenes-plan`; the toy they were tried on is
`crates/diogenes-ui-model/tests/toy/`, and what it becomes on each platform,
by hand, is `crates/diogenes-plan/tests/toy_plans/`.

Reviewed the same day; what that changed is 0018 item 6, and is worked in below.

Nothing here has been realised by a toolkit. That a plan *can say* a window is
shown by those files compiling and leaving nothing of the toy out; that what
they say is right is for each platform's rules (M1.B–D) and realiser.

## What M1's window needs, and the noun for it

"The window can be built from the plan without a hint or a decision" was
checked by walking through each of these and asking what a realiser would
still have to choose.

| M1 needs | GNOME | KDE | macOS | Windows |
|---|---|---|---|---|
| Open, About, Quit | `GnomeActionPlan`, named by `GnomeActionName` | `KdeActionPlan`, with *who makes the `QAction`* (`KdeActionMaker`) | `MacosActionPlan` | `WindowsActionPlan` around 0005's `WindowsPlacedAction` |
| where they are | `GnomeHeaderBarPlan`, `GnomeMenuPlan`, `GnomeShortcutsDialogPlan` | `KdeMenuPlan`, `KdeToolBarPlan`, each entry with *whose `.rc` places it* (`KdeRcFile`) | `MacosMenuBarPlan`, `MacosToolbarPlan` | `WindowsCommandBandPlan`, `WindowsClassicMenu` |
| what the toolkit does for one | `GnomeActionEffect` | `KdeActionEffect` | `MacosActionEffect` | `WindowsActionEffect` |
| what nobody declared | `GnomeCatalogActionPlan` | `KdeCatalogActionPlan` | `MacosCatalogItemPlan` | none yet |
| the window | `GnomeWindowPlan` | `KdeWindowPlan`, `KdeXmlGuiPlan` | `MacosWindowPlan` | `WindowsScenePlan` around 0005's `WindowsFramePlan` |
| three columns | `GnomeColumnViewPlan` | `KdeTreeViewPlan` | `MacosTablePlan` | `WindowsCollectionBandPlan` |
| the placeholder | `GnomeStatusPagePlan` | `KdeWelcomePagePlan` | `MacosPlaceholderPlan` | `WindowsPlaceholderPlan` |
| Open asks for a file | `GnomeFileDialogPlan` | `KdeFileDialogPlan` | `MacosGatheringPanel::OpenPanel` | `WindowsFileDialogPlan` |

These are there because a walk found a decision that would otherwise have fallen
to a realiser (5 to 7 by the review):

1. **The effect of an action.** `Close`, `Quit`, `Find` and `OpenRecent` have
   an effect only their *role* tells, and a role is a hint a realiser may not
   name (0001 D4.4).
2. **Whether a collection has a hierarchy to show.** `CollectionShape` is a
   hint too. Each list says how much it shows (`…CollectionExtent`).
3. **Which files a file dialog lists.** `ParamType::ExistingFiles` does not say
   what kind of file. "Open" wants documents and "Add" wants anything, and
   nothing in the declaration tells them apart but the role.
4. **Who makes a KDE action, and who places it.** About is made by
   `KXmlGuiWindow` from `KHelpMenu`, and Open is placed by `ui_standards.rc`.
   A plan that said only "Open: File menu" would have had it placed twice.
5. **The `GAction` name of a command nobody declared.** A `GMenu` can refer to
   one in no other way.
6. **What a file filter is called.** GTK and Win32 show a name and have none.
7. **Which window an empty start shows** (`<P>EmptyStartPlan`).

## What else is there already

Rulings ask every plan to say, for every action, operation, part and question:
how input is gathered, what precedes something destructive, what a part became
(or `NotRealisedHere`), where a job shows with and without a window, how a
question is put, what a script calls each verb (0002 D10.4, C7–C12; 0005 A5;
0004 "Consequences"). Those nodes exist on all four, as small as the toy
allows.

## What was left out, and who adds it

| Left out | Because | Package |
|---|---|---|
| settings pages, the GSettings schema, KConfig keys | M1 has no settings | M3.D–F |
| how a running job's own questions look (conflict, password) | M1's job asks nothing. A plan will have one field for each kind (0018 item 4) | M2.I–K |
| objects, properties and signals of the D-Bus and COM interfaces | their shape waits for a ruling. macOS has its classes, because 0006 rules them | M4.C |
| shell verbs, App Actions, Services | artifacts of M4 | M4.C |
| dropping files in; the drag on platforms other than GNOME | only 0010 has ruled a drag | M5.E |
| conditions beyond a window's width and KDE's hidden menu bar | nothing needed one. macOS has only `Always` | whoever needs one |

## `databake`: adequate, with one condition

0001 Deferred 4 asks whether `databake` can write the real vocabulary. **Yes.**
All four toy plans, built with every collection `Cow::Owned`, are written by
`databake` 0.2.1 and `prettyplease` 0.2.37, compiled back as a `static`, and
are equal to the value they came from.
*Run:* `cargo test -p diogenes-idiom-gnome` (and `-kde`, `-macos`, `-windows`):
`tests/bake_plan.rs` compares the text with `tests/baked/toy_plan.rs`, and
`tests/baked_plan.rs` compiles that file and compares the value. The shapes
that occur are nested structs, all three kinds of enum variant, tuple structs,
`Option`, `Cow` of slices and strings, a type that contains itself through a
`Cow` (menus), `char`, integers, `bool` and `[u8; 4]`.

1. **The condition: `diogenes-ui-model` must derive `Bake` too.** A plan holds
   ids; ids are that crate's; the trait is `databake`'s; so `diogenes-plan` can
   implement neither for the other. Without it: 194 errors, all about foreign
   types. 0001's experiment had id and plan in one crate and could not see
   this. Done behind a feature of the same name.
2. **What includes a baked file needs `extern crate alloc;`** and dependencies
   on `diogenes-plan` and `diogenes-ui-model` under those names.
3. **A field must be public**, so an `Observable<bool>` handle cannot be in a
   plan. Plans carry the erased `ObservableId`, as 0001 D2.3 has it anyway.
4. **The generator may not include what it generates**, or a change to a plan
   type stops it from compiling before it can write the new file. Hence two
   test crates here, and `xtask` not depending on `archiver-plans` (0001 D7).
5. **It is long.** The toy's 15 actions and 2 scenes make about 1500 to 2300
   lines per platform, much of it full paths and `Cow::Borrowed`. It has one
   field per line, so it should diff well. If the length gets in the way of review, a
   `use` at the head and a printer that shortens paths is a change to the
   writer alone.

## Platform facts met on the way

- **`setupGUI` ignores its file name unless `Create` is among the options.**
  `if (options & Create) { createGUI(xmlfile); }` is the only use of the
  argument. Ark passes `ToolBar | Keys | Save`, which 0004 "Consequences" cites
  as the standard rule, and can: it is a `KParts::MainWindow` and calls
  `createGUI(part)` itself. Our window is not and does not (0004 D1.2), so with
  those three it would have **no menu bar and no toolbar**. Read in
  <https://invent.kde.org/frameworks/kxmlgui/-/raw/master/src/kxmlguiwindow.cpp>
  (lines 329–366), 2026-12-25. Then run on KF 6.33: exactly so. Ruled in
  0018 item 2.
- **`KXmlGuiWindow::createGUI` adds the whole Help menu itself**, `help_about_app`
  included, from `KHelpMenu` (same file, lines 384–420). A realiser that also
  made one with `KStandardAction::create` would have two under one name (what
  the collection then does was not looked up). Run on KF 6.33: one About is left.
- **The Help menu depends on the bug address** in `KAboutData`, which is KDE's
  until set: `help_donate` is made only while it is, `help_report_bug` while there
  is any (`khelpmenu.cpp` 139–146, tag v6.33.0; run both ways).
- **`org.kde.KMainWindow.actions` leaves out an action that is on no widget**
  (`kmainwindowiface.cpp` 30–44, same tag), so a shortcut-only action would look
  absent. The objects under `…/actions/` are fewer still: the actions `KHelpMenu`
  makes are its children and not the collection's, and were not there when run.
- **An action named by a kebab-case wire id has no object under `…/actions/`**:
  a D-Bus path allows no `-`. Run on KF 6.33: `own-thing` had none, `own_other`
  had. Both are in `org.kde.KMainWindow.actions`, and
  `activateAction("own-thing")` triggered it. Drive our actions that way.
- **A user's copy of the `.rc` keeps our comments.** KXmlGui rewrites it from the
  newer shipped file, so a digest found there says nothing about what is installed.
- **`ui_standards.rc` places standard actions on `mainToolBar` too**
  (`file_open`, `edit_find`), not only in menus: version 24, same repository,
  `src/ui_standards.rc`. An app whose Open should not be there names it otherwise, as Ark's
  `ark_file_open`.
- **WinUI does not document how an unset `DynamicOverflowOrder` ranks against a
  number**, only that equal ones move together
  (<https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.appbarseparator.dynamicoverfloworder>).
  A rule had better number all primary commands or none.

## The build script, tried

2026-12-25, in a clone. In each platform's `plan.rs` in turn one number was changed, and
`cargo check -p archiver-plans` was run for the host (x86_64 Linux) and with `--target
x86_64-pc-windows-msvc` and `--target aarch64-apple-darwin`: twelve builds, twelve
failures, each naming the platform, the field and both values. A changed *rule* with the
old plan failed the same way. As checked in, all three built. `cargo xtask plan --write`
twice in a row changed nothing. `--check` caught a changed value and an added comment in a
`plan.rs`, a changed body and a changed version in the `.rc`, a changed outline, and an
`.rc` that was gone. `plans/tests/stale.rs` repeats the first of these without Cargo.
