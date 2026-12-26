# Brief against motion 29: two constants and one phrase

**Position.** "Everything" is a constant and may be one; "beside the document" is a computation with three ways to fail, and making it a constant regresses the Windows plan, duplicates code that must stay in the app, and is withdrawn one milestone later.
The gap is that a definition cannot *describe* a computed default or declare an *absent* one, so `Computed` should carry the sentence that says what it does, and absence should be a default of its own.
The bare verb belongs on the operation, but should be demanded by well-formedness exactly where a dialog needs it, and each platform's rules, not the definition, should decide which buttons use it.

Everything said of the code was read on 2026-12-26 and not run. Nothing was built for this brief.

## The alternative: described defaults

```rust
// diogenes-ui-model/src/operation.rs
pub enum ParamDefault {
    Required,
    Fixed(ParamConstant),
    FromSetting(SettingId),
    /// Worked out by the app from the circumstances, in `compute_param`.
    Computed {
        /// The rule, for somebody who cannot see the code: "The folder that the archive is in."
        described: MessageKey,
    },
    /// Nothing, and that is a complete answer. The operation is told `ParamValue::NotGiven`.
    Absent {
        /// What leaving it out means: "Without it, encrypted files are left out."
        means: MessageKey,
    },
}

pub enum ParamConstant {
    /* … as today … */
    /// For `Entries`: all of them, whatever the document turns out to hold.
    /// Refused as the default of an operation that is `Destructive`.
    Everything,
}

pub struct OperationDeclaration {
    /* … */
    /// The bare verb: "Extract". For a button that finishes what an action began by asking.
    pub verb: Option<PhraseKey>,
}

// diogenes-ui-model/src/problem.rs: two of the new problems
/// `extract-to` asks for `destination`, has a name of its own, and its operation has no verb:
/// state `verb` on `extract`.
VerbMissing { action: ActionId, operation: OperationId },
/// Leaving `entries` out of `delete` would delete everything: make it `Required`.
EverythingByDefaultDestroys { operation: OperationId, param: ParamId },
```

```rust
// diogenes-store/src/open.rs: the mechanism every app with documents would repeat
impl DocumentLocation {
    /// For an open document and for one that is not, which has no `DocumentId`.
    pub fn folder_beside(&self, reach: Option<DocumentReach>) -> Result<&Path, NoFolderBeside>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoFolderBeside { InsideAnotherDocument, OnlyTheFileWasGranted, PathHasNoParent }
```

In the archiver, `entries` becomes `Fixed(Everything)`, `destination` stays `Computed` with one sentence, and `beside` shrinks to a `match` that gives `NoFolderBeside` the app's words.

**What a reader gets.** The plan carries the default beside each parameter, so `plan --explain` and the outline show it, and each platform puts the text where its scripting description goes.
In a scripting definition a `parameter` has both `optional` and `description` ([`sdef(5)`](https://keith.github.io/xcode-man-pages/sdef.5.html)), so absence and its meaning have a place on macOS.
0035 section 6 already puts D-Bus arguments in an options dictionary and makes COM's optional, so a missing argument can be told there too.

## The case

### 1. The motion's premise about `Computed` is wrong, and the error has a cost on Windows

The motion says "No idiom crate reads `Computed`". One does. `crates/diogenes-idiom-windows/src/resolve/asking.rs`, lines 150 to 156:

```rust
// What the app works out belongs to this document, as "beside the archive" does.
// Otherwise the dialog knows best where the user was last.   (comment shortened)
initial_folder: match (mode, param.default) {
    (WindowsFileDialogMode::PickFolder | WindowsFileDialogMode::Save, ParamDefault::Computed) => WindowsInitialFolder::Imposed,
    _ => WindowsInitialFolder::Suggested,
},
```

`Imposed` is `SetFolder`, "always selected when the dialog is opened, regardless of previous user action" ([Microsoft](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifiledialog-setfolder)).
`Suggested` is `SetDefaultFolder`, used only "if there is not a recently used folder value available" ([Microsoft](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifiledialog-setdefaultfolder)).

> **Failure 1, Windows, "Extract all".** Somebody extracts `D:\work\a.zip` to `E:\out`, then opens `C:\Users\me\Downloads\b.zip` and chooses "Extract all".
> Today's plan says that the dialog starts in `Downloads`, which is what `windows.md` §7.1 wants, "as Explorer's wizard has it".
> Under the proposition the default is `Fixed(BesideTheDocument)`. The wildcard arm takes it, and the dialog may start in `E:\out`.

It compiles, because of the wildcard. The outline would show the change, so a careful reviewer could catch it, and one more arm repairs it.
But the arm shows what the category is for: *worked out from this document* is a fact a planner needs, and `Computed` states it.
The proposition gives one such value the same shape as `Number(6)`, and M5.B then changes it back. Under the alternative the arm becomes `Computed { .. }` and its result does not change.

### 2. "Beside" cannot leave the app, because the app has a second caller

The proposition says `compute_param` "goes from the archiver". `beside` does not go with it. `opened` in `apps/archiver/core/src/application.rs` calls it for `OpenDisposition::ExtractBeside`, where `document` may be `None`: the archive is not open.
A constant that means "the folder of *the document's* file" has nothing to resolve against there.

> **Failure 2, Explorer and Dolphin, a file manager's "Extract Here" (M5.B).** An archive that is not open is extracted by the app's `beside`. The same archive in a window, by our own "Extract Here", would go by the library's constant.
> Two implementations answer one question, and refuse in two wordings. When M5.B makes the destination smart it has to change both, or the same command name puts files in two places.

Motion 28's strawman makes it plainer. Its `extract-archives` has the target `Application`, takes many files, and has the destination "`Computed`: beside each". `BesideTheDocument` cannot state that default either: there is no document.
I do not assume that strawman wins. But every candidate there has to deal with files that are not open.

`folder_beside` meets the motion's fair point that each app should get this right once. It shares the *mechanism*, takes a location and not a document, and leaves the sentence to the app.

### 3. It describes the easy default and goes silent on the hard one

The proposition's description exists for constants only. Its item 3 leaves everything else `Computed`, and the ruling's question 5 (what is said of a `Computed` default?) gets no answer.

> **Failure 3, macOS, the scripting dictionary across M4.B and M5.B.** M4.B publishes `extract` with "by default the folder that the archive is in".
> M5.B makes the destination smart: a folder of its own for loose files, none where there is one already. The constant goes, its phrase goes with it, and the dictionary says nothing, at the moment when the default stops being guessable.

CLAUDE.md wants heuristics "overridable by a caller who knows better, and the reasoning behind them written down". A caller cannot know better than a rule that nobody states. With the alternative M5.B edits one sentence in the definition, in the change that edits the function, and the difference shows in four outlines.

This also answers question 2. A constant and its tables in four idiom crates, for one of its two values, are not worth having for one milestone. A field that the milestone *uses* is.

### 4. Absence is not a computation

0015 Deferred 2 records what the lack costs: a password that is not needed goes "through `Computed`, which then means 'the app knows what is missing'". The proposition's item 3 confirms that for good, just before M5.D declares the parameters that need it.

The store has patched this for one type: `ParamValue::Secret(Option<ParamSecret>)`, where `None` "says that there is none: a `Computed` default for a password that is not needed". So a password works today, by a detour through app code that computes nothing. No other type has such a value.

> **Failure 4, any platform, a script that omits `password` or a folder.** An author reads the dictionary for `extract` and finds an optional password with no word on what omitting it does, since `Computed` stays mute: is one looked up, asked for, or are encrypted files left out?
> For a folder that nobody has chosen, the app cannot even answer `compute_param`: `ParamValue::Directory(PathBuf)` has no "none", so it must refuse, or invent a path.

`Absent { means }` says both. `OperationCall::arguments` promises "a value for every parameter", and `ParamValue::NotGiven` keeps that promise for every type; `Secret` loses its `Option`.
The store accepts it only for a parameter whose default is `Absent`. If motion 28 keeps a `disposition`, this can also replace the invented choice "automatic" of 0013 C10.4.

**Dependence stays out.** "Which levels exist depends on the format" is a relation, and a declared relation is the small language that the motion rightly fears. 0015's interim rule stands: an unsupported combination is refused, and both parameters are named.
A *default* that depends on another parameter is `Computed`, whose request already carries the arguments known so far, and `described` says so. M5.D's form for a new archive is the evidence to wait for.

### 5. The verb: right place, wrong force

0041 item 7 ruled that a phrase is needed "for what an operation does", and Ark's dialog does say "Extract" on its button ([extractiondialog.cpp, 26.12](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/extractiondialog.cpp)). So the phrase goes on the operation. I differ on two points.

**Not required everywhere.** `open-entry` and `open-anyway` ask for nothing. A required verb there is text that no plan reads, and that a translator must still translate.
The motion's objection to an optional one, that it "is forgotten by the author whose button then reads 'Extract To'", holds only if nobody checks.
This repository checks at compile time: `assert_well_formed` and `problems()` (0002 D10.5) already walk actions, bindings and operations. The rule is: *an action with the naming `Named`, which binds a parameter `Ask`, performs an operation that has a verb.*

**Not "on all four platforms".** Which words finish a dialog is idiom, and the plans already differ on purpose:

| Dialog | What the plan or rule says today | Under "a plan names a dialog's button by `verb`" |
|---|---|---|
| KDE, Open | `accept_label: none`: KDE's own words | our string replaces KDE's |
| macOS, a new file | the rule's own prompt, "Save" | the operation's verb |
| KDE, "Extract Selection" (`extract-to`; the motion still has "Extract To") | the action's label | "Extract", rightly |

> **Failure 5, KDE, "Open Archive".** `destination_label` in `crates/diogenes-idiom-kde/src/resolve/asking.rs` gives a label to folder dialogs of our own actions alone, since "the words of KDE's own action are for KDE to choose, and so its dialogs keep KDE's".
> Read as written, the proposition's item 2 takes that away from the most used dialog of the app.

In the alternative the change is narrow: where a resolver falls back on *the action's own phrase* for an accepting button, it uses `verb`. Standard roles, KDE's own labels and a rule's fixed prompt stay. The dialog's **title** keeps the action's name, which is what tells "Extract All" from "Extract To" once both buttons say "Extract".

## What the proposition gets right

- **`Everything`.** It depends on nothing that is unknown at compile time: `compute_param` returns `JobWorkEntries::All` without looking. The comment "No constant can say so" is a defect of the vocabulary, and I adopt the constant.
- **A constant cannot drift from its description; a sentence beside code can.** That is the real price of `described`. It is reduced by using constants where they are true, and by M5.B's table tests standing beside the rule. It is not removed.
- **No combinators.** I add none.
- **The verb is the operation's**, and not a third form of each action's phrase, which would write "Extract" once for "Extract To" and again for "Extract All".

## What the alternative costs

1. `Computed` gains a field, so its uses change: the archiver's definition, the test definitions, the Windows arm, the store and well-formedness.
2. `ParamValue::NotGiven` is a new variant for code that matches values, and `Secret(None)` is rewritten to it.
3. Both sides owe one repair for `Everything`. `perform_action` in `crates/diogenes-store/src/invocation.rs` counts what is affected for a *computed* default (`amounts_to`) and not for a declared one, so a consequence question would report zero entries. `EverythingByDefaultDestroys` prevents the default; the count should be mended too, for `Fixed` bindings.
4. The proposition owes a second one. For an asked parameter that function drops an error from a declared default, since it can only mean "required". If `BesideTheDocument` is resolved with the other constants, then under a Flatpak's single-file grant the reason for having no initial folder is lost, where today `NoInitialValue` is written.

## What I ask the judge to rule

1. `Everything` is a `ParamConstant`, refused as a default of a destructive operation. `BesideTheDocument` is not; `DocumentLocation::folder_beside` is the shared part, and the app words the refusal.
2. `Computed` carries `described: MessageKey`, required. M5.B changes the sentence and the function, and no type.
3. `verb: Option<PhraseKey>` on the operation, with `VerbMissing`, in M3.C. Each platform's rules say where it is used.
4. `Absent { means }` is declared before M5.D. Dependence between parameters is not declared until the form for a new archive shows what it needs.
5. A plan and a script's description show `described` or `means` as written, and for a constant or a setting the platform's words.
