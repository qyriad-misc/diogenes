# Brief FOR motion 29: two constants, a verb, and a sentence for what is worked out

**Summary.** "Everything" and "the folder that the document is in" are facts about `extract`, so the definition should state them as constants, and the library should carry them out and refuse them in one place.
Every operation should have its bare verb, required and checked by the compiler, because an operation is *the* verb and is today the one declared thing a person meets that has no name.
What remains `Computed` should have to say, in one declared sentence, what the app works out; that is my one addition of substance to the strawman, and it closes the gap which the constants alone leave open.

## What I changed in the strawman, and why

| Strawman | Here | Why |
|---|---|---|
| `Computed` stays mute | `Computed { told: MessageKey }`, required | M5.B makes the destination `Computed` again, and absent and dependent parameters stay so. Without this, they stay unsaid |
| The library "works both out" | the folder is also a function that an app can call | smart extract starts from that folder. The function outlives M5.B, whatever becomes of the default |
| "A plan names a dialog's button by `verb`" | where a *named* action gathers. A standard role keeps the platform's word | "Open" is the platform's own word on each of them |
| The refusal is "in the library's words" | with the declared noun of the document's kind | then it can say "archive" (below) |
| nothing about two paths in the store | both are named and mended | a naive implementation would lose a diagnostic and a count |

**Unchanged:** two constants and no more; nothing that combines; absence and dependence stay `Computed`.

## Two corrections to the motion's account

- *"No idiom crate reads `Computed`."* One does. `crates/diogenes-idiom-windows/src/resolve/asking.rs` turns `Computed` into `WindowsInitialFolder::Imposed` for a folder or save dialog, and explains: "What the app works out belongs to this document, as 'beside the archive' does."
  So a rule already needs this fact and **guesses it from the word that means "we cannot say"**.
- *The button's words.* On KDE the second dialog says "Extract Selection" and not "Extract To" (`plans/kde/outline.txt`, line 114). macOS has the gap as well: its `prompt` is "Extract All" or "Extract To" (`plans/macos/outline.txt`, lines 98 and 99).

## The design

```rust
// diogenes-ui-model/src/operation.rs
pub struct OperationDeclaration {
    /* … */
    /// What it does, in one verb: "Extract". For whatever offers the operation and not one
    /// of its actions. `new` leaves it `UNSTATED`, which does not compile in a definition.
    pub verb: PhraseKey,
}

pub enum ParamConstant {
    /* Flag, Choice, Number, Text, NoDirectoryChosen */
    /// For `Entries`: all that the collection has.
    Everything,
    /// For a `DestinationDirectory` of an operation on a document: the folder its file is in.
    /// Not every document has one that can be used; the library then refuses, and says why.
    BesideTheDocument,
}

pub enum ParamDefault {
    Required,
    Fixed(ParamConstant),
    FromSetting(SettingId),
    /// Worked out by the app. `told` says to whoever leaves it out what they will get.
    Computed { told: MessageKey },
}

// diogenes-store
impl StoreView<'_> {
    /// What `BesideTheDocument` comes to. Also for an app whose own rule starts there.
    pub fn folder_beside(&self, document: DocumentId) -> Result<PathBuf, NoFolderBeside>;
}
/// `Display` is the sentence for a person, with the kind's noun and what to do instead.
pub enum NoFolderBeside { InsideAnother { .. }, OnlyTheFileWasGranted { .. }, NoParent { .. } }
```

The archiver's `extract` then reads as what it is:

```rust
verb: PHRASE_EXTRACT,                                                     // "Extract"
/* entries     */ default: ParamDefault::Fixed(ParamConstant::Everything),
/* destination */ default: ParamDefault::Fixed(ParamConstant::BesideTheDocument),
// from M5.B:     default: ParamDefault::Computed { told: MESSAGE_SMART_DESTINATION },
// "The folder that the archive is in, or a new folder there if the files would otherwise lie about loose."
```

(A sketch, not compiled. The message's words are M5.B's to choose.)

**Checked when the definition compiles**, by extending `constant_fits`: `Everything` fits `Entries` only; `BesideTheDocument` fits `DestinationDirectory` only, and only where the target is `Document(_)`. A setting accepts neither: `Directory` settings already admit nothing but `NoDirectoryChosen`.

**Who refuses.** The library, for `BesideTheDocument`, through `NoComputedValue { param }`, whose documentation widens to "no default could be worked out". `Everything` always has a value.
The three cases are those that `beside` in `apps/archiver/core/src/application.rs` has now. None of them is about archives: a document in another, a single granted file (`0010` D7.3), a path without a parent.
Keeping "archive" costs nothing: `DocumentKindDeclaration::noun` is already declared, and the operation's target names the kind.

**Two paths in `invocation.rs` must change with it:**

1. When a person is asked for a parameter, `perform_action` drops an error from `declared_default` ("It has no default, which is the usual reason to ask"). That is right for `Required`. For a folder that cannot be used it would swallow what is recorded as `NoInitialValue` today. The two must be told apart.
2. `amounts_to` is added for computed and gathered values and not for declared ones. With `Everything`, a destructive operation would ask about nothing. It has to be counted there too.

Both are a few lines, once, in the library.

## Worked example 1: "Extract To…" on some selected files

The action is unchanged: selection bound, destination `Ask`. The button is `operation.verb`; the title stays the action's.

| | Today | Then | What the platform's own do |
|---|---|---|---|
| **GNOME** | title "Extract To", button "Extract To" | button "Extract" | File Roller: title and button "Extract" ([dlg-extract.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/dlg-extract.c)) |
| **KDE** | title and button "Extract Selection" | button "Extract" | Ark: `okButton()->setText(i18n("Extract"))`, title "Extract" ([extractiondialog.cpp, 26.12](https://invent.kde.org/utilities/ark/-/raw/v26.12.0/kerfuffle/extractiondialog.cpp)) |
| **Windows** | title and button "Extract to" | button "Extract" | Explorer's wizard ends in "Extract" (third-party source, `windows.md` §7.1). Microsoft: labels "that make sense on their own", which begin "with a verb" ([dialog boxes](https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box)) |
| **macOS** | `prompt` "Extract To" | `prompt` "Extract" | Apple: "short words or phrases … The button is not resized to accommodate long prompts" ([`prompt`](https://developer.apple.com/documentation/appkit/nssavepanel/prompt)). No first-party panel to copy (`macos.md` §9.1) |

macOS needs one thing more. A sheet shows no title, so the plan's documentation calls the prompt "all that says what it is wanted for". With a bare verb, "all" or "selected" would be lost there.
AppKit has a place for that: `message`, "the message text displayed in the panel" ([reference](https://developer.apple.com/documentation/appkit/nssavepanel/message)). `MacosGatheringPanel::OpenPanel` gains that field, filled from the action's phrase. This is a plan field on one platform and touches no definition.

`0041` item 7 has ruled that an action "whose name ends in a preposition" uses the verb. I apply it to *every* named action that gathers. A rule that looks for a preposition would inspect English text, and the button of "Extract All" should not differ from that of "Extract To" in the same dialog.

**The folder it opens on.** On Windows the rule stops guessing: `Imposed` for `Fixed(BesideTheDocument)`, or for a `Computed` of an operation on a document; otherwise `Suggested`.
That matters at M5.D. The sketch of the full archive manager declares `destination-file` of `compress` as `Computed`, on the *application*, in a save dialog. Today's rule would impose a folder there, although no document is concerned.
Microsoft says of `SetFolder` that without "a very specific reason" it "is not a good or expected user experience" ([common item dialog](https://learn.microsoft.com/windows/win32/shell/common-file-dialog)). It is a small wrong answer, and it comes from a definition that could not speak.

## Worked example 2: a script says `extract` and nothing else

It gets everything, beside the archive, as today. What changes is that it can *know*.

- **macOS.** A command's parameter in an sdef has `optional` and `description` ([sdef(5)](https://keith.github.io/xcode-man-pages/sdef.5.html)). The description of `entries` ends "By default everything." That of `destination`: "By default the folder that the archive is in."
- **Windows.** MIDL's `helpstring` goes on methods, not parameters ([reference](https://learn.microsoft.com/windows/win32/midl/helpstring)), so the sentences are joined in the method's.
- **GNOME and KDE.** The same sentences go into whatever documents the method in the introspection XML (M4.C); the form was not looked up.

The phrases for the two constants are rows in each platform's rules, overridable like any other. After M5.B the destination's sentence is the app's message, through the same code. A generator never has to write "worked out by the app", and that is my answer to item 5: **a plan and a dictionary print `told`.**

Under a Flatpak with a single granted file the script is refused: "Only “photos.zip” itself was shared with this app, and not the folder it is in." This is today's sentence, now for every app with documents.

The verb has a use here too. An App Intent must have a `title`, "a short, localized, human-readable string that conveys the app intent's action" ([`AppIntent.title`](https://developer.apple.com/documentation/appintents/appintent/title)). It belongs to an operation and to none of its actions, and today there is no phrase to fill it.

## The five points to rule on

1. **Constants:** these two. The library carries them out and refuses.
2. **Worth it, although M5.B takes one back?** Yes.
   - `Everything` stays for good, and `ParamConstant` is not only for defaults: `ParamBinding::Fixed` takes one too, so "Extract All" can *say* everything where now it says "whatever the default is".
   - For the folder, the lasting part is `folder_beside`, since M5.B's rule begins there and has the same three refusals. The constant itself is one variant, one check and one phrase per platform.
   - The two parts are separable. If the judge finds one milestone too short for the variant, the function, `Everything`, `verb` and `told` stand without it.
3. **The verb:** on every operation, required.
4. **Absence and dependence:** not structure, but said. The password's `told` is "No password." That of a level which depends on the format says so. A reader finds it in the definition, where `0015` Deferred 2 left it to be "written down in the app". Structure for dependence belongs with the form for "New Archive" (`0002` Deferred 6), which nobody has designed.
5. **`Computed`:** its `told`.

## What it costs

- **A verb for operations whose button nobody sees.** The archiver has four operations, so four lines and two new phrases ("Extract", "Open"). ("About" is not among them: it *presents*, and has no operation.) `delete`, `test` and `add` each have a natural verb.
- **A `told` for every `Computed`.** Between now and M5.B the archiver has none. The toy and the store's test definitions need a message each.
- **`told` can become untrue** when the app's rule changes, as any documentation can. A table test of M5.B's pure function can sit beside it; the type cannot check it.
- **Two moves of one line,** now and at M5.B. Behaviour, scripts and actions do not change with the first.
- **`compute_param` in the archiver answers nothing until M5.B.** The trait keeps it.

## Objections

**"`Computed` with a description does everything; drop the constants."** It is the strongest alternative, and I have taken its good half. Prose informs a person and not a rule. Windows needs to *branch* on the fact; the store needs to *count* everything; every app with documents would write the three refusals again, and forget the granted file.
And `Computed` for a plain fact misstates the intent. `0002` D2.1 defines it as a heuristic. "Everything" is not one, and the code has to apologise for it: "Everything. No constant can say so."

**"Constants grow into a language."** The line is sharp: a constant names one value, has no operand, and works without knowledge of any app. "The folder, or the setting, or ask" fails that at the first "or" and is `Computed`. The declaration cannot nest, so growth takes a new variant, which breaks every exhaustive match and brings somebody to a ruling.

**"`BesideTheDocument` is not a constant, since its value varies."** Nor is `Everything`, or `FromSetting`. What is constant is the meaning. The documentation of `ParamConstant` says that files and items cannot be one "since none is known when the app is compiled"; that is true of a *path*, and stays true. It needs one sentence more.

**"Make the verb optional, or put it on the action."** An optional verb is forgotten by just the author whose button then reads "Extract To". On the action it is written three times for `extract` and can differ three ways, and a script or an App Intent still has none, because neither knows an action. `activity` ("Extracting") is already the operation's; the verb belongs beside it.

**"A button should repeat its command."** The dialog's title still does, and on macOS the message will. The button says what pressing it does, as in Ark and File Roller.

## What was checked

2026-12-26. Read: the motion's code, the four `asking.rs`, `invocation.rs`, `well_formed.rs`, the four outlines, the sketch of the full archive manager. The pages cited were fetched that day, except Explorer's wizard, which is cited from `windows.md`.
**Not run:** any app, and none of the code above. **Not looked up:** how D-Bus introspection carries documentation, and how a panel's `message` looks on a current macOS.
