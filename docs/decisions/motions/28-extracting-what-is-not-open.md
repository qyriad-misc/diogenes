# Motion 28 — How does somebody outside ask to have an archive extracted that is not open?

(Referred by `0040` "Referred to litigation" row 1; it touches `0002` D2, `0013` C10.4 and
Deferred 3, and `0029` items 1 and 5. Due before roadmap package M4.B, which gives verbs to
scripts; M5.B needs it.)

## Question
*In a file manager, a script or a shell there are files, and no window of ours. What is the verb
by which they say "extract these", and what does it look like on four platforms?*

What the code does on 2026-12-26 (read; none of it was run for this motion):

- `extract` has the target `OperationTarget::Document(ARCHIVE)`
  (`apps/archiver/definition/src/actions.rs`). Without a document the store refuses it, `NotNow`:
  "This is done to something that is open, and nothing was named. Open it first."
  (`expect_operation` in `crates/diogenes-store/src/invocation.rs`).
- `open` takes files, answers for each (`OperationAnswers::ForEach`), and has no parameter that
  says what opening means: the archiver passes `None` to `open_document`, so the policy decides.
- The policy that is shipped shows a file manager's file. `ArchiverApplication` does carry out
  `OpenDisposition::ExtractBeside`, for whoever sets another policy; `ExtractSmart` and `Ask` it
  refuses (`opened` in `apps/archiver/core/src/application.rs`).
- A path on our command line arrives as `Intent::OpenRequested` with
  `RequestOrigin::FileManager` on both desktops (`shell.rs` of each realiser). So the app's most
  wanted verb outside its window can be reached today by nobody.

What is ruled:

- `0013` C10.4: "when the open operation gains a `disposition` parameter, it is a `Choice` whose
  `Fixed` default is a choice `"automatic"`, which the app maps to `asked: None`. The parameter is
  not declared before an extracting disposition works (M2.H at the earliest)." It works since M2.H.
- `0013`, below its table of origins: a file manager's verb "that means “extract” is not an open at all: it is the
  extract operation or an action". With `extract` as it is declared, it cannot be, for a file that is not open.
- `0029` item 1: "`extract` is `AsOne`: one archive, one job"; its "Consequences" for M5.B:
  "“Extract here” on several archives is `ForEach`, one job each." Both cannot hold of one
  declaration, since `answers` is a constant of the operation.

What Ark does: options of its command line, not a second verb. `--batch` ("Use the batch
interface instead of the usual dialog"), `--autodestination` ("The destination argument will be set
to the path of the first file supplied"), `--autosubfolder`, `--dialog`
([main.cpp, 26.12](https://invent.kde.org/utilities/ark/-/blob/v26.12.0/app/main.cpp)). It has no
name for it that a script could look up.

Fixed and not to be reargued: opening shows, unless the request says otherwise (`0013`); each file
is answered (`0029`); who hears a refusal (`0030`); what "smart" means is M5.B's.

## Proposition (a strawman, written to be attacked)
**A second operation that takes files. Two verbs extract, because two things are given.**

```rust
Self::ExtractArchives => OperationDeclaration {
    target: OperationTarget::Application,
    // the archives (`ExistingFiles { many: true }`), and where to (`Computed`: beside each)
    params: const { &[ /* PARAM_ARCHIVE, PARAM_DESTINATION */ ] },
    runs: OperationRuns::AsJob { activity: PHRASE_EXTRACTING, serves: OperationJobServes::ThePerson },
    answers: OperationAnswers::ForEach { param: PARAM_ARCHIVE },
    ..OperationDeclaration::new(self.id())       // "extract-archives"
}
```

1. It opens no window and makes no document. If an archive happens to be open, it is extracted as
   it is shown there, as `ExtractBeside` is now.
2. `open` never gains a `disposition`. `0013` C10.4 is withdrawn.
3. Explorer's, Dolphin's and Files' verbs, Shortcuts and the command line use this one. `extract`
   stays the verb for an archive that is open.
4. `OpenDispositionPolicy::from_file_manager = ExtractBeside` calls the same function.

## What a ruling must decide
1. A parameter of `open`, a second operation, or one operation whose target may be either.
2. The verb's wire id and its words, which scripts keep for good.
3. Whether it takes entries (0035's `items` and `matching`), and what they mean over several archives.
4. What a destination means for several archives: one folder for all, or one beside each.
5. How it is told apart from `extract` in a scripting dictionary, for somebody who sees both.
6. What becomes of `0013` C10.4, and of the dispositions that extract.

## Things the advocates should weigh
- By the parameter, "open" can mean that nothing is opened. By two operations, "extract" has two
  entries, and a script's author takes the wrong one first.
- An operation with either target has to be spelt by every surface: in AppleScript a direct
  parameter that is a document or a file, on D-Bus two methods or a variant, in COM an optional
  argument. How each does it was **not looked up** for this motion.
- Shortcuts: `extract` is `in_shortcuts: false` today, with the comment "It works on an archive that
  is open, and a shortcut has a file". This verb is the one that would be there.
- The next verbs have the same shape: `test`, and "compress" from a file manager, which has no
  archive at all. What is ruled here will be copied.
- "Beside" is refused where only the file was granted (`beside`). A second place to extract to
  must come from the caller.
