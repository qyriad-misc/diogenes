# Brief against motion 28: one verb, whose subject is an archive, open or not

**Position.** `extract` should stay the only verb that extracts, and its target should say what it is done to: *an archive*, given as one that is open or as files.
Whether a file happens to be open is a fact about our app and not about what the caller wants, so a second verb puts our state into a dictionary that scripts keep for good, and its sketch cannot even say "beside each".
I champion a third `OperationTarget`, with the library walking the files, working out defaults for each and answering for each; `open` gains no `disposition`, as the proposition has it.

The code was read on 2026-12-26. The only thing I ran is a toy of the types below, outside the repository.

## The alternative

```rust
// diogenes-ui-model/src/operation.rs
pub enum OperationTarget {
    Application,
    /// A document of this kind that is open.
    Document(DocumentKindId),
    /// A document of this kind, open or not: whoever has only files names them, and nothing is opened.
    DocumentOrFiles(DocumentKindId),
}
```

```rust
// diogenes-store: replaces `document: Option<DocumentId>` in `Intent::OperationRequested`
pub enum OperationSubject { Application, Open(DocumentId), Files(Vec<PathBuf>) }

/// What one call of `perform` or `compute_param` is about. Replaces their `document` field.
pub enum OperationThing<'a> {
    Application,
    /// `open`: the document, if this location is open. The library looked; it opened nothing.
    Document { location: &'a DocumentLocation, open: Option<DocumentId> },
}
```

```rust
// apps/archiver/definition: one word changes
Self::Extract => OperationDeclaration {
    target: OperationTarget::DocumentOrFiles(ARCHIVE),        // was Document(ARCHIVE)
    params: /* entries, destination: as they are */,
    scripting: Scripted { apple_event: /* DgAr/Extr, as it is */, in_shortcuts: true },
    ..
}
```

What the library does with `Files`:

1. Refuse the call if the list is empty, a parameter is unknown or a text does not parse (`0029` item 5: the reason lies in the call).
2. For each file, in order: find whether it is open; ask `compute_param` for what was not given, **for this file**; call `perform` once. A refusal of either is that file's answer, and the others go on.
3. Answer with `OperationCompletion::ForEach`, also for a list of one.

For `Open(id)` it does what it does today, and answers `AsOne`. The form of the answer follows from the form of the subject, so `answers` needs no new value: well-formedness has `DocumentOrFiles` declare `AsOne`, meaning "one archive, one answer". That amends `0029` item 1, which knows a list only for a parameter; its reason, that a signature states the form once, is kept: on D-Bus and COM each form has a signature of its own, and the AppleScript command would have no result (see the end).

An action still acts on the document in front. `extract-all`, `extract-here` and `extract-to` do not change.

### What a caller sees

| Surface | Form |
|---|---|
| D-Bus | `Extract` on a document's object, about that document; `Extract` with a list of files on the application's. Two interfaces, each with its own fixed signature |
| COM | `document.Extract(…)` and `application.Extract(files, …)` |
| AppleScript | `extract document 1` and `extract {file "…", file "…"}`: one command, whose direct parameter has two types |
| Shortcuts | the file form only, since a shortcut has files |
| Command line | `extract FILE…`, since a shell has files |
| Explorer, Dolphin, Files | the file form, with the origin `FileManager` |

The exact signatures belong to the interface ruling.

This is how these surfaces already speak:

- **AppleScript.** An sdef element "may instead have one or more type elements… any of the types are allowed", with `list="yes"` for lists ([sdef(5)](https://keith.github.io/xcode-man-pages/sdef.5.html)).
  The standard `print` event has our very problem. Two shipping dictionaries declare its direct parameter as `<type type="file" list="yes"/>` and `<type type="specifier"/>`, "The file(s), document(s), or window(s) to be printed" ([OsiriX](https://raw.githubusercontent.com/pixmeo/osirix/develop/OsiriX.sdef), [Crypt](https://raw.githubusercontent.com/VoluntaryLabs/Crypt/master/Scripting.sdef)). There is no `print files` beside `print`.
- **Cocoa Scripting** sends a command to the object if the direct parameter is of an application class; otherwise "to the application object with the direct parameter's value as a normal parameter" (same page). Both cases reach one command class, which is what `0006` D5.3 has.
- **COM.** Where two objects are not wanted, `Folder.CopyHere` takes "a string that represents a file name, a FolderItem object, or a FolderItems object" in one `Variant` ([Microsoft](https://learn.microsoft.com/windows/win32/shell/folder-copyhere)). We do not need that, since a method belongs to an object.

## Why the second verb is wrong here

**It contradicts what an operation is.** `operation.rs` says: "“Extract Here” and “Extract To…” are two actions over `extract`, and a script sees one verb (0002 D2, D3.1)." The proposition gives the script two, for the same act.

**Its own item 1 removes the difference it is built on.** "Two verbs extract, because two things are given." But if the file given to `extract-archives` is open, "it is extracted as it is shown there".
So the second verb already takes open archives, by path. For everything that has a path, `extract` is then the same job under another name. What is left to it is an archive inside another one, and entries handed over from a listing: differences of *address*, not of verb. CLAUDE.md asks not to collapse channels that carry meaning; this one carries none that a caller cares about.

**It keeps three rulings apart that one declaration can satisfy.** `0013` says that a file manager's "extract" "is the extract operation or an action". `0029` item 1 says "one archive, one job", and its consequences say that "Extract here" on several is `ForEach`. The motion says that the last two "cannot hold of one declaration", since `answers` is a constant. They can, if the subject is not a parameter: each archive is one job, and a caller who names several files hears of each.

**It will be copied.** The motion says so. The repository's sketch of the whole app (`crates/diogenes-ui-model/tests/archive_manager_sketch.rs`) declares `test` and `add` on an open archive too. Both are wanted for a closed one: a script tests last night's backups, and Ark has `--add-to` "Add the specified files to 'filename'" ([main.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/main.cpp)). The precedent then yields `test-archives` and `add-to-archives`.
With mine, each is one word in its declaration. `compress` makes an archive and has none to name, so it stays on the application under either design.

## Where it goes wrong

### 1. Windows: a selection that spans folders

Search in Explorer for `*.zip`, select `C:\Downloads\photos.zip` and `D:\Scans\letters.zip`, choose "Extract here".

The proposition's `PARAM_DESTINATION` is "`Computed`: beside each". `Flow::operation_requested` calls `compute_param` **once for each parameter**, and the answer is one `ParamValue::Directory` (`crates/diogenes-store/src/invocation.rs`). One folder cannot be beside both.
Whatever the app returns, one archive's files land on the wrong drive, or it refuses both. Dolphin's search results give the same case on KDE.

This is what Ark does: with `--autodestination` it takes the folder of `urls.at(0)` for the whole batch (same file). The strawman copies the fault into a typed API.

It can be patched: `0042` has `ParamDefault::Absent`, and `perform` could then work out a folder for each. But the archiver's heuristic would then live in `compute_param` for one verb and in `perform` for the other, and M5.B, which is about to make it smart, would have to keep the two alike.

In mine `compute_param` is asked about one archive at a time. "Beside", and later "smart", is written once, and `0042`'s sentence stays true as it is: "The files go to the folder that the archive is in."

### 2. KDE and GNOME: one file out of an archive that nobody has open

A nightly script wants `reports/**/*.pdf` from `/srv/backup.zip`. `0035` ruled the patterns for exactly this caller, and the engine matches them itself, so no listing is needed.

The proposition's declaration has two parameters, `PARAM_ARCHIVE` and `PARAM_DESTINATION`. The script therefore calls `extract-archives` and gets everything, or it calls `open`, which puts a window or a tab on somebody's Plasma or GNOME desktop at three in the morning and lists the whole archive; then `extract`; then it closes what it opened, unless it was open before.

To mend this, `entries` has to be declared on the second verb as well. So must everything that M4.B is to add to `extract`: what to do about a taken name (`0040` item 9), `allow_many_folders` and `allow_full_disk` (`0036` section 4, "on the extracting operations"). Two verbs with the same parameters, kept alike by hand, are one verb.

In mine, `entries` is there already. By text (`items`, `matching`) it works for files. A selection or entries handed over belong to a listing, so with `Files` they are a `BadArgument` that says: "These entries are from an archive that is open. Name the archive, or describe the files."

### 3. macOS: the author takes the wrong one first

The dictionary would show `extract` and `extract archives` (`command_name` in the macOS idiom crate turns `-` into a space). Somebody with a Finder selection reads `extract` first and gives it a file. The best that they can be told is which verb to use instead; today's words are "Open it first", which is wrong advice. The motion concedes this: "a script's author takes the wrong one first."

In mine `extract` is right whichever they hold.

## The motion's six points

1. **Shape:** one operation whose target may be either.
2. **Wire id and words:** `extract`, "Extract", event `DgAr`/`Extr`. Nothing new for scripts to keep.
3. **Entries:** yes, by text. Each archive is a job of its own, so a pattern that finds nothing fails that archive's job (`0035` section 5) and no other.
4. **Destination:** given, it is that one folder for all, as the words say. A name taken by an earlier archive is left out and counted for a script, and nothing is replaced (`0040` item 9). Not given, it is worked out for each.
5. **Told apart in a dictionary:** there is nothing to tell apart.
6. **`0013` C10.4:** withdrawn. `OpenDispositionPolicy` stays, since a person may want a double-click to extract, and `ExtractBeside` calls the same function.

`extract` is `Benign` and has no `Required` parameter, so `0012` C7.5 lets a file manager's verb be bound to it directly.

## What the proposition gets right

- **`open` must not mean "nothing was opened".** I adopt this whole.
- **No window, no document, one answer for each file, and an open archive is extracted as it is shown.** All are in mine.
- **Shortcuts, shell and file managers get a verb that takes files.** They do here too.
- **It is cheaper today.** It needs no new vocabulary. Mine changes an enum that is matched in the store, in well-formedness and in the KDE and macOS idiom crates, and it changes the fields of `OperationCall`, `ComputedParamRequest` and the intent. That is one package before M4.B, while no endpoint exists. After M4.C it would be four endpoints and everybody's scripts.
- **A static signature is easier to read than a direct parameter with two types.** True for AppleScript alone. D-Bus and COM have two objects, and so two plain signatures.

## What I did not establish

- **Nobody has run a two-typed direct parameter through our command class.** I did not see Apple's own `CocoaStandard.sdef`, only dictionaries that restate the standard `print`. M8.Mac-e should try it first. If it fails, the macOS emitter spells the file form as a second command; that is a limitation recorded in one platform's plan, and not a second operation on all four.
- `0029` section 8 gives an AppleScript `ForEach` a list of *documents* as its result. An extraction has none, under either design. I would give this command no result, success being the absence of an error; M4.C's ruling should say.
- The toy compiled, and gave each of two files in different folders its own destination, one answer to an open document, and a refusal to an empty list. It says nothing about the cost in the real store.

## Revisit if

- An operation needs different *parameters* for a file and for an open document. Then they are two acts, and two verbs are honest.
- A `Destructive` operation wants `DocumentOrFiles`. A script is never asked, so that needs a ruling of its own.
