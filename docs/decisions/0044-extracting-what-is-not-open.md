# Decision 0044: There is one `extract`. It is done to an archive, and the archive may be one that is open or a file; of files, each is answered for by itself

## Status

Decided 2026-12-26; litigated (motion 28; briefs `28-for.md`, `28-against.md`). The brief against is adopted, with smaller types and
with what happens when a file manager's verb has to ask, which neither brief worked out. Settles `0040` "Referred" 1. Withdraws `0013` C10.4.
Amends `0002` D2 (`OperationTarget`), `0011` D3 (`OperationCall`, `ComputedParamRequest`), `0012` C7 (`Intent::OperationRequested`) and
`0029` item 1. Not built.

| Point of the motion | Ruling |
|---|---|
| 1. Which shape | one operation whose target may be either |
| 2. Wire id and words | `extract`, "Extract", `DgAr`/`Extr`: as they are. Nothing new for scripts to keep |
| 3. Entries | everything, or `items` and `matching`; each archive is judged by itself. Entries out of a listing: refused |
| 4. Destination of several | given: that one folder for all. Not given: worked out for each archive |
| 5. Told apart from `extract` | there is nothing to tell apart |
| 6. C10.4 and the dispositions | C10.4 is withdrawn: `open` never extracts because a caller said so. The dispositions stay the policy's |

## Decision

### 1. The types

```rust
// diogenes-ui-model/src/operation.rs
pub enum OperationTarget {
    /// The app: it makes sense with no document open.
    Application,
    /// An open document of this kind.
    Document(DocumentKindId),
    /// A document of this kind, open or not. Whoever has only files names them, and nothing is
    /// opened for it. Of files, each is answered for by itself; of an open document, the call is.
    DocumentOrFiles(DocumentKindId),
}

// diogenes-store/src/open.rs: what a request names. Replaces `document` in `Intent::OperationRequested`.
pub enum OperationSubject { Application, Document(DocumentId), Files(Vec<PathBuf>) }

// diogenes-store/src/application.rs: the one thing that one call of the app is about.
// Replaces `document` in `OperationCall` and in `ComputedParamRequest`, as the field `about`.
pub enum OperationThing<'a> {
    Application,
    Document(DocumentId),
    /// A file that is not open. If the file that was named is open, this is `Document`: the library looked.
    File(&'a Path),
}
impl OperationThing<'_> { pub const fn document(self) -> Option<DocumentId>; }

pub enum OperationRefusalReason { /* as it is */
    /// What it was to be done to is missing, or is nothing that it can be done to.
    BadSubject,
}
```

`OperationThing` follows the *target*: for an operation on the application it is always `Application`. In which window it was asked for is
the store's to know (`made_in`), as now. `BadSubject` is heard by whoever hears `BadArgument` (`0030`).

Well-formedness, two new problems:

| Problem | When | Why |
|---|---|---|
| `AnswersForEachOfFiles { operation }` | `DocumentOrFiles` with `answers: ForEach { .. }` | an answer for each file *and* each value has no form. It declares `AsOne`: one thing, one answer |
| `DestroysInFiles { operation }` | `DocumentOrFiles` on a `Destructive` operation | not ruled: a script is never asked, and a person could not be told how much is lost in an archive that nobody has listed |

### 2. The archiver

```rust
Self::Extract => OperationDeclaration {
    target: OperationTarget::DocumentOrFiles(ARCHIVE),      // was Document(ARCHIVE)
    /* entries and destination: as 0042 section 7 has them */
    scripting: Scripted { apple_event: /* DgAr/Extr */, in_shortcuts: true },     // was false: "a shortcut has a file"
    ..
}
```

`perform` and `compute_param` turn `about` into a `DocumentLocation` and a reach (`None` for a file) with one small function, and are otherwise
what they are. A file that is open is extracted as it is shown there. No window opens, no document is made, and none is brought forward.

### 3. What the store does with `Files`

1. **The call is refused**, before anything is done, if what is wrong lies in the call: the operation is not `DocumentOrFiles`; the list is empty; a parameter is
   unknown, mistyped, or `Required` and missing; the entries are `JobWorkEntries::Selected`. The last says: "These are from an archive that is open. Name that archive, or describe the files."
2. The declared defaults are filled in once.
3. **For each file, in the order given:** a relative path is that item's `BadSubject`, saying to give the whole path. Then `document_at`; then `compute_param`
   for each parameter that is still missing, *about this file*; then `perform`, once. A refusal by any of them is this item's, and the others go on (`0029` item 5).
4. The answer is `OperationCompletion::ForEach`, also for a list of one. The item's `document` is `AlreadyOpen` or `NotOpen`; the library fills it in.
   `Completed`, `AwaitsJob` and `Refused` become the item's step; a `ForEach` from the app is `AnswerLost`, with the diagnostic there is.
5. One file named twice is two items and two jobs. They are not made one.

So `perform` is called once for each *thing*, and no longer "at most once" in one `update`; the trait's documentation has to say so.

With `Document(id)`, all is as today. With nothing named, the refusal is `BadSubject` for `DocumentOrFiles`: "This is done to something that is open, or to files, and neither was named."
It does not say "Open it first", which would be wrong advice.

### 4. A file manager's verb that has to ask

"Extract To…" on files is an action (`0012` C7.5), and `ActionContext::locations` already carries the files. For an action that performs a `DocumentOrFiles` operation:

1. If `locations` is not empty, they are the subject, and `document` only says in which window it was.
2. They satisfy `ActionAvailability::InADocument`, which means "there is something to do it to". An observable of a document is false without one, so an action enabled by it is not offered on files.
   (So `extract-all` works on files and `extract-here`, which is about a selection, does not.)
3. It asks once. A computed default for what is asked is that of the *first* file, as a place to begin; the answer holds for all.
4. What is computed and not asked for is worked out for each file when it is performed, by section 3.
5. For every other operation `locations` stay unused, with today's diagnostic.

A verb that need not ask ("Extract" beside each) is bound to `OperationRequested` with `Files` and the origin `FileManager`: `extract` is `Benign` and has no `Required` parameter.

### 5. What each surface has

The meanings are fixed here; signatures are the interface ruling's.

| Surface | An open archive | Files |
|---|---|---|
| D-Bus, GNOME and KDE | `Extract` on the document's object, `AsOne` | `Extract` on the application's object, with a list of files. Answered as `0029` section 8 has it |
| COM | `document.Extract(…)` | `application.Extract(files, …)`, which returns the list object |
| AppleScript | `extract document 1` | `extract {file "…", file "…"}`. One command, whose direct parameter has two types: `file` with `list="yes"`, and the document's class, which `responds-to` it |
| Shortcuts | none | the file form alone |
| Command line | none | `extract FILE…`. The command line makes each path absolute before it sends it |
| Explorer, Dolphin, Finder | none | the file form, origin `FileManager` |

**AppleScript has no result in either form.** `0029` section 8's list of documents is what `open` made; an extraction makes none. Success is that there is no error.

**If the two-typed direct parameter fails** when M8.Mac-e tries it, the macOS dictionary spells the file form as a command of its own, `extract archives`, event `DgAr`/`ExAr`, which is reserved for this.
Both reach the one operation `extract`. It is then a limitation of one platform's plan, with its reason, and no other platform hears of it.

### 6. `open`, and the dispositions

- `open` gets no parameter that says what opening means. `open_document` keeps `asked`, for the app's own use.
- `OpenDispositionPolicy::from_file_manager` stays: what a double-click means is a person's preference.
- `ExtractBeside` starts the same job as `extract` with the folder beside. `ExtractSmart`, from M5.B on, is **`extract` of that file with nothing said**, by the same function. So there is one place that says what the default is.

### 7. What the next verbs do

> An operation on a document is `DocumentOrFiles` if it is `Benign` and needs nothing that only a listing, or a window, can give.

`test` and `add`: yes, when they are declared. `open-entry` and `open-anyway`: no. `delete` and `rename`: not before `DestroysInFiles` is ruled on, `rename` because it is a sibling of `delete` and takes one entry of one archive.
`compress` makes an archive and has none to name: it stays on the application. No `test-archives` is ever added.

### 8. Who builds it

One package, before **M4.B** and after `0042`'s (both edit these declarations). It writes in the store, so not beside M3.A or M3.R. Sections 1 to 4, the archiver, and the macOS plan, which gains an App Intent.
Done when tests show: two archives in two folders, one of them open, each extracted beside itself, and no new document; a relative path and a missing file are their own items' failures; a pattern that is in one archive and
not in the other fails one item; every refusal of section 3.1; "Extract To" with two files asks once; both new problems do not compile.

## Why

**Whether a file is open is a fact about our app, and not about what the caller wants.** The proposition grants this itself: if the archive "happens to be open, it is extracted as it is shown there". A second verb that takes
open archives too, by path, differs from the first in the address and not in the deed. A script would keep, for good, a distinction that means nothing to it.

**The case for two rested on `answers` being static, and it stays static.** The motion says that `0029`'s "one archive, one job" and "`ForEach` on several" cannot hold of one declaration. They can, once the archive is what the operation is *done to*
and not one of its parameters. Each form is fixed wherever it has a signature: on D-Bus and COM it is a different object's method, and in AppleScript neither form has a result.

**"Beside each" needs a default for each archive.** `compute_param` is asked once for a call and answers one value, so the strawman could not work, as both advocates saw. The proposing brief mended it with `Absent` and had `perform`
work out the folder. But `0042` rules that `Absent` is for "a complete answer", that "absence is not worked out", and, of this very motion, that such a default "is `Computed`". That mend would also put M5.B's heuristic in two places. Here it stays in one.

**Two verbs with the same parameters are one verb.** The proposing brief had to give the second verb `entries`, and says that M4.B's conflicts and limits, and later a password, have to be declared on both.

**It is the precedent.** `test` and `add` have the same shape. One word in a declaration is a better thing to copy than a twin and a field that links the twins.

**On the two surfaces where people type, it is plainly better.** `extract a.zip` works. With two verbs it is an error, however good its message.

**It costs one package now.** No endpoint exists. After M4.C it would cost four, and everybody's scripts.

## What was checked

2026-12-26.

**By experiment**, in two scratch copies of the repository, since deleted:

| Tried | Seen |
|---|---|
| Sections 1 to 3 in the real model, store and archiver (about 140 changed lines in the store), and the tests adapted to the new fields by a script | the store's and the archiver's tests pass, but for the two notes below |
| The real session and engine, from a script: `/a/a.zip`, which is open; `/b/b.zip`; `c.zip`; `/b/gone.zip` | done, done, refused, failed. The files are on disk beside each archive; there was one document before and after |
| The same two into one folder | the first done; the second "incomplete": "2 items were left out", since both have the same names |
| An empty list; files for `open-anyway` | refused, `BadSubject` |
| The plans, resolved again | GNOME, KDE and Windows unchanged. macOS gains `ExtractIntent`, titled "Extract All" |
| **The proposing brief's operation, `in_shortcuts: true`** | `plan --write` **fails** on macOS: "it is offered in Shortcuts and no action performs it, so nothing says what to call it there". That brief says that it regenerated no plan |

Notes. (a) `an_archive_with_a_false_statement_opens_at_once_and_is_in_doubt` failed once; it also fails without the change, 2 times of 40. It is an intermittent test of the shared tree, and somebody should look at it.
(b) That `about` follows the target was tried last. One store test fails with it, because its toy declares `extract` on the application and expects a document. The toy is to declare what it means.

*Not* tried: section 4, the two new problems, items and patterns (`0035` is not built), and any endpoint or desktop.

**In the code** (read): `OperationTarget` is matched in the store, in well-formedness and in the KDE and macOS idiom crates, as the brief against says, and in no realiser. `ParamBinding` has no way to bind a parameter to
`ActionContext::locations`, so with two verbs "Extract To…" on files would have needed one.

**In sources** (fetched):

- sdef: "Using more than one type element indicates that any of the types are allowed"; the message goes to the object "if the direct parameter is an application class. Otherwise… to the application object with the direct
  parameter's value as a normal parameter" ([sdef(5)](https://keith.github.io/xcode-man-pages/sdef.5.html)).
- The standard `print` has exactly our two types, `file` with `list="yes"` and `specifier`, and its classes `responds-to` it, in two shipped dictionaries
  ([OsiriX](https://raw.githubusercontent.com/pixmeo/osirix/develop/OsiriX.sdef), [Crypt](https://raw.githubusercontent.com/VoluntaryLabs/Crypt/master/Scripting.sdef)). Apple's own file was not seen.
- `Folder.CopyHere` takes a file name, an item or items in one argument ([Microsoft](https://learn.microsoft.com/windows/win32/shell/folder-copyhere)).
- Ark takes the folder of `urls.at(0)` for the whole batch ([main.cpp](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/main.cpp)), and its Dolphin plugin that of the first file
  ([source](https://invent.kde.org/utilities/ark/-/raw/v26.12.0/app/extractfileitemaction.cpp)). Files: "We assume all files has a common parent" ([source](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-files-view.c)).
- File Roller's `Extract` and `ExtractHere` take an archive's address ([XML](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/data/org.gnome.ArchiveManager1.xml)). BetterZip's command line has `extract [OPTIONS] FILE...`
  ([docs](https://macitbetter.com/library/betterzip/docs/command-line-helper/)): a plain `extract`, given files. The proposing brief cites both; they support a verb that takes files, and neither has a second one for what is open.

**Misstatements.**

- The brief for: one operation cannot serve both `TheDocument` and `ThePerson`, so `open` cannot extract. The store reads that from the operation the job is *shown* as, and an extracting open names `extract` (`0013` C12.3). `open` is ruled out for the other reasons.
- The brief for: an either-target must be handled by "four emitters and four endpoints". Two idiom crates match on it today. The endpoints need a file form under either design.
- The brief against: both AppleScript cases reach one command class. Only if the document's class has `responds-to` with an empty method (`docs/research/macos-spikes.md`, S2), which it does not say.

## What the losing side got right

- **`open` must not mean "nothing was opened".** Adopted whole.
- **Two operations need no new vocabulary**, and give every verb a plain signature. If the walk in the store turns out badly, that design works, with `Computed` asked for each value of the `ForEach` parameter and an action that names it for Shortcuts.
- **The thing given is a file, and a program must type it.** On D-Bus and COM the two forms *are* two methods, on two objects. What is one is the word.
- **A direct parameter with two types is the weak point.** S2 found a verb on our own object failing before any of our code ran. Nobody has tried the two together.
- **A refusal should name the way that works.** Its `if_not_open` is not needed, but the rule is, and section 3's words follow it.
- **Smart extract of an unlisted file cannot be decided in `compute_param`**, which may read nothing. See M5.B below.

## Consequences for other areas

- **`0013`:** C10.4 is void. Its sentence that a file manager's "extract" "is the extract operation or an action" is now true of a file that is not open.
- **`0029` item 1:** `extract` stays `AsOne`. A second way to a `ForEach` answer exists: `Files`. `OperationItemOutcomes` is still made by `for_each` alone; the store builds the items of `Files` itself.
- **M4.A:** `0029` Deferred 4 is settled for `extract` by section 3.3. The same for `open` is still M4.A's.
- **M4.B:** what it adds to `extract` (names that are taken, limits) holds for both forms. The operation's description says "an archive that is open, or files".
- **The interface ruling:** the application's object has an `Extract` that takes a list. A call for files has several jobs behind its handle.
- **M4.C:** reads the target to know which forms to write. Which verb goes in which file manager, and what it is called there, is the plan's. On GNOME a Flatpak probably cannot add one (`docs/research/gnome.md`), and the plan says so.
- **M5.B:** changes `compute_param` and its sentence, once. For a file nobody listed, whether loose files need a folder can only be found by the *job*. So the default is a place and a rule that the job applies, and not a finished path. A script that names a folder must be able to say which it wants.
- **M8.Mac-e:** tries the two-typed direct parameter before anything else of the dictionary is fixed. **M8.Mac-f:** "Extract All" is a poor title for the action; Apple wants a verb and a noun (`0042`).
- **`crates/diogenes-ui-model/tests/archive_manager_sketch.rs`:** `extract`, `test` and `add` become `DocumentOrFiles`.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **1. A `Destructive` operation on files** | the first that is wanted, "delete these from ten archives" | does not compile |
| **2. Whether AppleScript takes the two-typed parameter through our one command class** | M8.Mac-e, with `osascript` on a hosted runner: one document, one file, a list of files | the plan has the one command. The fallback of section 5 is ready |
| **3. What "beside" means in Shortcuts**, where a file that an earlier step made may lie in a temporary folder (supposed, not looked up) | M8.Mac-f | the plan lists the action; nothing runs it before that package |
| **4. Refusing the whole call for one item that can be foreseen to fail** | `0029` Deferred 1, M5.B | item by item |

## Revisit if

- An operation needs a *parameter* for files that it does not have for an open document, or the reverse. Then they are two deeds, and two verbs are honest.
- Deferred 2 fails *and* another surface needs its own second name as well. Then the split is real, and it belongs in the definition.
- Script authors are surprised that a file they named was extracted as an open window shows it, for instance by the reading that "Open Anyway" chose.
- An app is found whose `perform` cannot be called several times in one `update`, or a call for thousands of files breaks the store's budget (`0040` "Deferred").

## Amendments

Nothing above this heading was changed. "Not built" in the status is no longer so for sections 1 to 4 and 6, but for one clause of section 8 (item 8).

### 2026-12-27: as built (M4.J)

**Item 1 changes what was ruled**, and somebody else should confirm it. The others fill gaps, alone and without advocates.

1. **Section 4.2, "An observable of a document is false without one, so an action enabled by it is not offered on files".** ~~Five hours after this was ruled `extract-all` became enabled by such an observable~~ (ruled four hours *before*: amendment 12), `archive-can-be-extracted` (0040 item 8), so
   that sentence and the one after it, "`extract-all` works on files", cannot both hold. What is built keeps the second. An action can be used on files unless it **binds a parameter to the selection**; an observable of the *app's* is asked as ever, and one of
   a *document's* is not asked. It says something of a document that somebody has looked at. Of files nobody has, and what is wrong with one of them is that one's own answer (section 3.3), as it is for a script, whom no observable holds up. In a window nothing changes.
   The other ways: `extract-all` back to `InADocument`, which undoes 0040 item 8; or a second action for files, which would stand in all four plans.
2. **Section 4, who says so.** `StoreView::is_available_for_files(action)`, for whoever puts an action into a file manager. `is_available` stays what it was.
3. **Section 4.1, a window that has closed** since the action was invoked in it: the question is asked over none. A question about a document that is gone would never be put, and never be answered.
4. **Section 4.3, "the first file":** the first whose path is whole. From another only a folder that is nowhere could be made. If there is none, the field begins empty, and each file is refused afterwards.
5. **Section 1, names.** The intent's field is `subject`; `OperationSubject::document()` answers as `OperationThing::document()` does. In the tests of an app a call is recorded with a `RecordedOperationThing`.
6. **Section 3.3, a path that is whole and written another way** (`/two/../one/a.zip`, or through a link). It is not the location of what is open, and the store asks the disk nothing: it is a file that is not open, passed on as it was written. The same
   files come of it, but for an archive that somebody opened by "Open Anyway", which is refused again.
7. **Section 3.1, whom `BadSubject` reaches.** With nothing named it was `NotNow`, with words for a person. A person now reads the plan's `mistake`, which is what it is: no action of ours can be used without a document. For an operation on a `Document` it stays `NotNow`.
8. **Section 8, "a pattern that is in one archive and not in the other fails one item".** Not shown, since there are no patterns before M4.I (0035). Nothing in the store is in their way: only `JobWorkEntries::Selected` is refused for files, and whatever else M4.I
   adds goes to each archive's own job. M4.I has the test. What is shown is that the job of one file fails and that of the next does not.
9. **Section 3.5, a file named twice, seen on a disk.** The two jobs may run at once, in one folder. Without anybody to ask, what the one has made the other leaves alone and counts as left out. Everything is there once.
10. **"Revisit if", the budget.** A hundred files cost one `update` 0.14 ms of its 2 ms (in the profile of the tests, on the machine this was built on), and each costs the same however many there are, which a test holds. The budget is enough for some ~~1900~~ 1400 (amendment 13). A call for more is one long turn, and still
   answered: it holds up a frame, and nothing is lost.
11. **Deferred, a fifth: a file that a sandbox grants by itself.** Whether the folder around a file may be used is said of what is open (`Message::DocumentReach`). Of a file that is not open nobody says it, so on such a file "beside" is not refused with "Choose where to extract to";
   the job fails, in the disk's words. *Settled by* the first package that hands files to a sandboxed app, M4.C or the Flatpak's.

### 2026-12-27: by the second reading of M3

12. **Amendment 1 is confirmed.** The rule of section 4.2 and its example cannot both hold, and the ruling was mistaken on a fact. That `extract-all` is enabled by an observable of the document was *ruled* on 2026-12-26 at 11:22 (0040 item 8, `8c1792c`), four hours before this record (15:25, `0106321`), and *built* five hours after it (20:37, `054ccb8`).
    The judge took the code of that hour for what was ruled. "Five hours after this was ruled" is true of the building and hides the ruling; the commit message of `dcf40d1` has the same. The example says what the section wants, and what is built gives both halves of it by the cause that the section itself names, "which is about a selection".
    What it costs: an author can no longer say "not on files" with an observable, and nothing tells them. No action is concerned today. The documentation of `ActionAvailability::When` wants a sentence on it, which it does not have yet.
13. **Amendment 10, the number.** 0.14 ms for a hundred files is 1.4 µs for each, and so 2 ms are enough for some 1400. "Some 1900" would need 0.105 ms, and nothing says where it is from. What the test holds is that each costs the same, and not the number.

### 2026-12-27: by 0066 (built on 2027-01-01: M4.L)

14. **Section 1, `OperationThing::Document`** has a second field, `named`: the path by which this request named it, if that is not the document's own. What is put beside it, or named after it, goes by that one (0066 sections 2 and 5). The old text stands as history.
15. **Section 3.3, "Then `document_at`",** is `document_for`, which compares the places that the system resolves. The store asks for them by an `Effect` before the operation is performed, and waits 1 s at most. The old text stands as history.
16. **Amendment 6 is void.** A path that leads to what is open is that document, also through a link. So "Open Anyway" holds for it, and the item is `AlreadyOpen`. The old text stands as history.
