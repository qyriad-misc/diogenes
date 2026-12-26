# Decision 0042: What a definition can say by itself: "everything" is a constant, what is worked out is described, what may be missing says so, and an operation has a verb where a dialog needs one

## Status

Decided 2026-12-26; litigated (motion 29; briefs `29-for.md`, `29-against.md`). A synthesis, nearer to the brief against.
Settles `0040` "Referred" 2 and the first half of `0015` Deferred 2. Amends `0002` D2 and `0041` item 7. Not built.

| Question of the motion | Ruling |
|---|---|
| 1. Constants, and who refuses | `Everything` only. "Beside the document" stays `Computed`; the library shares the mechanism, the app words the refusal |
| 2. Worth it if M5.B takes one back | not for that one, so it is not made |
| 3. The verb | on the operation, `Option`; its lack is a compile error where a named action asks for something |
| 4. Absence and dependence | absence is declared: `Absent { means }`. Dependence is not |
| 5. What is said of `Computed` | its own sentence, `described`, which is required |

## Decision

### 1. The types

```rust
// diogenes-ui-model/src/operation.rs
pub enum ParamDefault {
    /// There is no sensible default; it has to be given.
    Required,
    /// Always this.
    Fixed(ParamConstant),
    /// Whatever the user has set.
    FromSetting(SettingId),
    /// Worked out by the app from the circumstances, in `StoreApplication::compute_param`.
    Computed {
        /// What whoever leaves it out will get: "The files go to the folder that the archive is in."
        described: MessageKey,
    },
    /// Nothing, and that is a complete answer: `perform` is given `ParamValue::NotGiven`.
    Absent {
        /// What it means to leave it out: "Encrypted files are left out."
        means: MessageKey,
    },
}

pub enum ParamConstant {
    /* Flag, Choice, Number, Text, NoDirectoryChosen: as they are */
    /// For `Entries`: all of them, whatever the document turns out to hold.
    Everything,
}

pub struct OperationDeclaration {
    /* as it is */
    /// The bare verb, "Extract": for the button that finishes what an action began by asking.
    /// `new` leaves it `None`.
    pub verb: Option<PhraseKey>,
}
```

```rust
// diogenes-store/src/prompt.rs
pub enum ParamValue {
    /* as it is, but: */
    Secret(ParamSecret),          // was Option<ParamSecret>
    /// Nothing was given. Only for a parameter whose default is `Absent`.
    NotGiven,
}

// diogenes-store/src/open.rs
impl DocumentLocation {
    /// The folder that its file is in, if files can be put there. For a document that is open and,
    /// with `None`, for a file that is not. Asks the disk nothing.
    pub fn folder_beside(&self, reach: Option<DocumentReach>) -> Result<&Path, NoFolderBeside>;
}
/// Why there is none. It has no `Display`: the sentence is the app's, which can say "archive".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoFolderBeside { InsideAnotherDocument, OnlyTheFileWasGranted, PathHasNoFolder }
```

`PathHasNoFolder` is also the answer for a bare file name, whose `parent()` is the empty path.

### 2. The sentences

`described` and `means` are messages (`0015` D2): whole sentences, which are true and make sense with nothing before them. No platform puts "By default" in front, so no sentence is glued together. They have no arguments.
They say what happens and not how it is found out, and they need not list the refusals.
**Whoever changes what `compute_param` answers changes the sentence in the same commit.** M5.B's is, for instance: "The files go to the folder that the archive is in, or to a new folder there if they would otherwise lie about loose."

### 3. What is checked when the definition compiles

| New problem | When |
|---|---|
| `VerbMissing { action, operation }` | an action that is `Named` binds a parameter `Ask`, and the operation's `verb` is `None` |
| `EverythingByDefaultDestroys { param }` | `Fixed(Everything)` is the *default* of a parameter of a `Destructive` operation. A script that forgot a parameter would delete all, and is never asked. An action may still *bind* `Everything` there, since a person is asked |
| `AbsentDoesNotFit { param }` | `Absent` on a `Flag` (that is `false`) or on `Entries` (`0035` section 6: none given is everything) |
| `AskedMayBeAbsent { action, param }` | an action asks for an `Absent` parameter that is neither `Secret` nor `Text`: no form can say "none" for the others yet (Deferred 2) |
| `DescriptionHasArguments { param }` | a `{…}` in a `described` or a `means` |

`Everything` fits `Entries` and nothing else; `constant_fits` learns it, for defaults and for bindings. A setting refuses it. `verb`, `described` and `means` must resolve.

### 4. What the store does

1. `Everything` becomes `ParamValue::Entries(JobWorkEntries::All)` in `constant`.
2. `perform_action` calls `amounts_to` for a **bound constant and a declared default** too. Today it does so only for what is computed, selected or gathered, so a consequence question about everything would speak of none.
3. A value is accepted if it `fits` the type, or if it is `NotGiven` and the default is `Absent`. To give `NotGiven` is the same as to leave the parameter out.
4. `declared_default` answers `NotGiven` for `Absent`; the app is not called. What `compute_param` returns can never be `NotGiven`.
5. `OperationArguments::secret` keeps its signature and is `None` for `NotGiven`. The other typed getters refuse it. New: `is_given(param) -> bool`.
6. A realiser answers `NotGiven` for an empty field if the parameter's default is `Absent`. An empty password that is meant can be given by a script only.

### 5. Where the verb is used

> Where a resolver takes **the action's own phrase** for the button that finishes a gathering, it takes `operation.verb` instead.

| Stays as it is | Because |
|---|---|
| the button for an action with a standard role; KDE's own button for its own actions and for save dialogs; a rule's fixed word ("Save", "Choose") | those are the platform's words |
| the dialog's **title**: the action's name ("Extract All", KDE's "Extract Selection") | it tells the two dialogs apart, now that both buttons say "Extract" |
| the button of a **consequence** question: the action's name | nothing is gathered there, and it should name exactly what will be done |

This holds for every named action that asks, and not only for one "whose name ends in a preposition" (`0041` item 7): a planner does not inspect English.

- **macOS.** A sheet shows no title, and the plan's own documentation says that the prompt is all that explains it. `MacosGatheringPanel::OpenPanel` gains `message: Option<PlanLabel>` (`NSSavePanel.message`): the action's name without the ellipsis, for a panel that chooses a folder for a named action. Nobody has seen it.
- **KDE.** `supersede.rs` renames a dialog's button if its text equals the action's old label. It must rename the title only, or an override of an action called "Extract" would take the verb away.

### 6. Rules that read a default

1. **Windows, `initial_folder`.** The arm becomes `ParamDefault::Computed { .. }`, and its result does not change: `Imposed` for a folder or save dialog. No other default is imposed.
2. **KDE, `kde.action.selection-else-everything`.** `does_the_same_to_the_selection` takes "bound to its default" for "everything", without looking at the default. It has to ask whether the other action's value **is** `Everything`: bound `Fixed(Everything)`, or bound to a default that is `Fixed(Everything)`. This goes in the same change as section 7, or `plan --write` fails (seen).

### 7. The archiver

```rust
Self::Extract => OperationDeclaration {
    verb: Some(PHRASE_EXTRACT),                                       // new: "Extract", access key e
    /* entries     */ default: ParamDefault::Fixed(ParamConstant::Everything),
    /* destination */ default: ParamDefault::Computed { described: MESSAGE_EXTRACTS_BESIDE_THE_ARCHIVE },
    ..
}
// extract-all says what its name says:
ParamBindingEntry { param: PARAM_ENTRIES, binding: ParamBinding::Fixed(ParamConstant::Everything) }
```

`compute_param` loses its arm for `entries`. `beside` becomes a call of `folder_beside` and a `match` that gives each `NoFolderBeside` the sentence it has today, for both of its callers. `open`, `open-entry` and `open-anyway` have no verb.

### 8. What a plan and a script's description say

- **At once:** `plan --explain <platform> <parameter>` prints the default: the constant, the setting, or the sentence.
- **From M4.C:** each scripted method in a plan's automation section lists its parameters, each with whether it can be left out and what is said of that. `Computed` and `Absent`: the app's sentence, as written. `Fixed` and `FromSetting`: a whole sentence from a table in that platform's rules, one row for each kind, overridable like any other.
- **Where it goes:** macOS, the `description` of the `parameter`. COM, the method's `helpstring`, since MIDL has none for a parameter. D-Bus, the documentation of the method, since the arguments that can be left out are keys of its options (`0035` section 6). The sentence about `entries` is said once, and not for each of the forms that `0035` makes of it.
- A dialog shows none of this. It shows the value.

### 9. Dependence

A parameter does not declare that it depends on another. A *default* that depends on one is `Computed`, and `described` says so. `0015`'s interim rule stands for the rest: a combination that is not supported is refused, and the refusal names both parameters.

### 10. Who builds it

One small package **before M3.C**: sections 1 to 7, with the test definitions, in one change, since `Computed` gaining a field touches the model, the store, the Windows crate and the archiver together. It should not run beside M3.A or M3.R, which write in the store.
The roadmap names it. Done when: each problem of section 3 has a test; a destructive action that binds `Everything` asks with the right count; the KDE outline differs in the two buttons and nothing else; the dialogs have been seen on GNOME and KDE. Section 8's second point is M4.C's.

## Why

**`Everything` depends on nothing.** The app answers it without looking. Both briefs want it, and two parts of the code show the cost of not having it: the definition apologises in a comment, and KDE's rule guesses it.

**"Beside the document" is a computation, and calling it a constant would not have made it one.** It has three ways to fail, and it is not a fact about documents that are open: `opened` calls the same function for a file that has no document, where a constant about "the document" has nothing to refer to.
So the function would stay in the app, with a second one in the library that has other words. M5.B then removes the constant, for good. What an app should not have to write twice is the mechanism with its three cases, and `folder_beside` is that. The brief for concedes that the function is the part that lasts.

**The sentence is worth most where the constant cannot go.** Smart extract is the default that nobody can guess. CLAUDE.md wants heuristics that a caller can override and whose reasoning is written down; a caller cannot override what nobody told them of. Both briefs arrive at the same field, one as `told` and one as `described`.

**Absence is not worked out.** `0002` D2.1 defines `Computed` as a heuristic. An app that is asked to compute "no password" computes nothing, and the store already carries a special case for that one type. The brief for would say it in prose; but the store must accept the missing value for some parameters and not for others, and a form must know that a field may stay empty. Both branch on it, which is that brief's own test for when prose is not enough.

**The verb is optional and cannot be forgotten.** The motion's fear holds only if nobody checks, and here the compiler does. A required verb would put text into the catalogue that no plan reads and that a translator still has to translate.
The one other use that was claimed for it fails: Apple wants an App Intent's title to be a verb **and a noun**.

## What was checked

2026-12-26.

**By experiment**, in a scratch copy of the repository, since deleted. The model was changed as in section 1, but for `Absent`, `NotGiven` and `folder_beside`, and the plans were resolved again:

| Tried | Seen |
|---|---|
| `extract` without a verb | does not compile: "action `extract-all` has a name of its own and asks for something, and operation `extract` has no `verb`…" |
| `Everything` as a default of `extract`, made destructive | does not compile, and names the parameter |
| `entries` is `Fixed(Everything)`, `extract-all` binds `Default` | all four plans are unchanged |
| `extract-all` binds `Fixed(Everything)`, KDE's rule as it is | `plan --write` **fails**: the override of `kde.action.selection-else-everything` "changed nothing". With the rule of section 6.2 KDE's outline is as before. Neither brief saw this, and the brief for recommends the binding |
| on Windows a default that is not `Computed` reaches the arm for `initial_folder` | both dialogs go from `Imposed` to `Suggested`: the brief against is right |
| the verb in the resolvers of GNOME, Windows and macOS | titles unchanged; the buttons say "Extract". KDE's was not tried |

No app was run, and no store test.

**In the code** (read): `perform_action` counts nothing for constants and declared defaults; `beside` has two callers; `ParamValue::Secret(None)` is documented as the way round a missing "none".

**In sources** (fetched):

- Ark 26.12: the button and the title of its dialog are "Extract" ([extractiondialog.cpp](https://invent.kde.org/utilities/ark/-/raw/v26.12.0/kerfuffle/extractiondialog.cpp)). File Roller: title "Extract", button `_GTK_LABEL_EXTRACT` ([dlg-extract.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/dlg-extract.c)).
- `SetFolder`: "always selected when the dialog is opened, regardless of previous user action" ([reference](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifiledialog-setfolder)); `SetDefaultFolder`: "if there is not a recently used folder value available" ([reference](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifiledialog-setdefaultfolder)).
- `prompt`: "short words or phrases… The button is not resized to accommodate long prompts" ([reference](https://developer.apple.com/documentation/appkit/nssavepanel/prompt)). `message`: "The message text displayed in the panel", empty by default ([reference](https://developer.apple.com/documentation/appkit/nssavepanel/message)).
- `AppIntent.title`: "Specify title strings using a verb followed by a noun in title case… “Open Album”" ([reference](https://developer.apple.com/documentation/appintents/appintent/title)).
- `description` is an attribute of sdef elements, a command's parameters among them ([sdef(5)](https://keith.github.io/xcode-man-pages/sdef.5.html)). `helpstring` goes on methods and properties, and parameters are not in its list ([MIDL](https://learn.microsoft.com/windows/win32/midl/helpstring)).
- D-Bus, which neither brief looked up: `org.gtk.GDBus.DocString` can stand on an interface, a method, a signal, a property and an `<arg>`, and `gdbus-codegen` also reads comments with `@arg:` ([gdbus-codegen](https://gitlab.gnome.org/GNOME/glib/-/raw/main/docs/reference/gio/gdbus-codegen.rst)). It is GLib's; what KDE's tools make of it was not looked up.

**Misstatements.**

- The motion: "No idiom crate reads `Computed`." The Windows crate does. Both briefs corrected it.
- The motion: KDE's button reads "Extract To". It reads "Extract Selection". Both briefs corrected it.
- The brief for: a bare verb can fill an App Intent's title. Apple asks for more than that.

## What the losing side got right

- **A sentence beside code can become untrue, and a constant cannot.** This is the price of the ruling. If `described` is ever found to be wrong, look here first.
- **A rule can branch on a constant and not on prose.** With the folder `Computed`, Windows still infers "belongs to this document" from "is worked out". That is right for `extract`. It may be wrong for `compress`, which is done to the application (Deferred 1).
- **Every app with documents would forget the single granted file.** Hence `folder_beside`, whose type makes an app answer for that case.
- **An optional field is a weaker statement of intent than a required one.** That `open-entry` has a verb is true, and the definition now does not say it.
- **`BesideTheDocument` is one variant, one check and four phrases.** Were M5.B dropped, the case for it would be better than it is today.
- It alone saw that macOS loses "all" and "selected" with the bare verb, and proposed `message`.

## Consequences for other areas

- **`0002` D2:** `Computed` has a field, `ParamDefault` has `Absent`, `OperationDeclaration` has `verb`. "Files, folders, items and secrets cannot" be a constant, in `ParamConstant`'s documentation, gains its exception: "all items" can.
- **`0041` item 7:** done before M3.C and not in M3.A; for every named action that asks.
- **`0013` C10.4** (`disposition` with a choice "automatic") is not changed here. Motion 28 may use `Absent` instead. It may not count on a constant for "beside": a default for files that are not open is `Computed`, through `folder_beside(None)`.
- **M4.B, M5.D:** a password is `Absent`; `entries` of `delete` is `Required`; an operation gets a verb when a named action first asks for it.
- **M4.C:** section 8, and a table of sentences in each platform's rules.
- **M5.B:** changes `compute_param` and one sentence, and no type.
- **M8.Mac-f:** an App Intent's title is not `verb`. Where it comes from is for that package.
- **`docs/research/windows.md` §7.1** says that `SetOkButtonLabel` gets "Extract all" or "Extract to". Whoever builds this amends it.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **1. Whether a folder that is worked out for an operation on the *application* is imposed on Windows** | M5.E, with the real form for a new archive: is the folder that of the chosen sources (impose), or a guess (suggest)? | imposed, as today; no declared operation does it |
| **2. How a form says "none"** for a number, a choice or a folder; and how the levels that a format has are declared | the form for "New Archive" (`0002` Deferred 6), M5.D and M5.E | `AskedMayBeAbsent` refuses it; a combination that is not supported is refused by name |
| **3. How `message` looks on a sheet**, and whether a name serves as one where Apple may expect a sentence | a screenshot on a hosted runner, M8.Mac-d | the action's name |

## Revisit if

- A `described` is found to say something that `compute_param` does not do. Then what is described needs a test of its own, or a type.
- A second fact is wanted that a *rule* must branch on and that `Computed` hides. One is a guess in one crate; two are a missing word.
- A second app with documents writes the same three sentences for `NoFolderBeside`. Then the library words them, with the declared noun of the kind.
- Something other than a gathering dialog needs the bare verb. Then it is required.
- M5.B is dropped, and beside the archive is the destination for good.

## Amendments

Nothing above this heading was changed. "Not built" in the status is no longer so, but for section 8's second point, which is M4.C's.

### 2026-12-26: what was built (M3.T), and what the text had left open

All of these fill gaps. None changes what was ruled.

1. **Section 4, a question's `initial`.** A parameter that is `Absent` by default is asked for and has no entry there: an empty field has nothing to begin with.
2. **Section 4.6, who turns an empty field into `NotGiven`.** `ParamValue::of_field(param, typed)` in the store, so that the rule is written once and tested on any host, and `AppDefinition::param_of(action, param)`, which finds the declaration that it
   needs: an id alone does not say whose parameter it is. KDE's password dialog uses both. It is the only field that any realiser has today; M3.H's and M8's forms are to do the same.
3. **Section 4.3, `NotGiven` for a parameter that may not be absent** is refused as `BadArgument`, also where the definition has another default. Whoever wants the default leaves the parameter out.
4. **Section 4.5.** What a typed getter says of `NotGiven`: "The parameter `name` of `rename` was left out, and text is needed here." An app that did not expect it so refuses the call, and does not panic.
5. **Section 3, `VerbMissing` and `AskedMayBeAbsent`** look at what is asked for on some platform where the action exists. A parameter that is offered on none of those is not asked for. An operation that nothing gathers for may have a verb: that is true of
   it, and nothing reads it.
6. **Section 3, an empty sentence.** No new problem: a message without text is `MessageBreach::NotWritten`, and a key that is not stated is an `UnresolvedReference`, for `described` and `means` as for any other.
7. **A setting that is `Everything` by default** does not compile, by `ConstantDoesNotFit`. A store that is given a definition which nobody has checked panics when it reads that default, and says so. There is no value that would stand for it.
8. **Section 5 on KDE.** `KdeOverrideChange::RelabelDialog` gives the title alone. The archiver's "Extract Selection" is such a one, so 0019 D16 is still told, in the title.
9. **Section 6.2** compares every *other* parameter as before, by where it is bound: an action that binds a constant and one that leaves the same constant to the default count as different. No declared action does that.
10. **Section 8, `plan --explain`** says it for each operation that has a parameter of that id and is offered there: "of `extract`: everything".
11. **The definition that the store's tests use:** the entries and the destination of `extract` are `Computed`, and its password is `Absent`.
12. **"What was checked", KDE, which the judge had not tried:** both buttons change and nothing else does. The four outlines differ in the two dialogs alone. On macOS every open panel says `message`, which is `none` for "Open".
