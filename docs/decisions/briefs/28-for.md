# Brief 28, for: a second operation, `extract-archives`, that takes files

**Position.** There should be a second operation, on the application, which takes archive files, opens nothing, and answers for each: `extract-archives`. The two verbs differ in what they are given, how they answer and what their default can know, and `0029` already requires the difference in the answer, so one declaration cannot hold both without a union type on every surface. I keep the strawman's core, repair its destination (which cannot work as written), let it take patterns, and make each verb name the other, so that a script's author who takes the wrong one is told the right one.

## What I changed, and why

| Strawman | Here | Why |
|---|---|---|
| Destination is `Computed`: beside each | `Absent { means }` (`0042`), worked out for each archive | `compute_param` returns **one** `ParamValue` for a call. Two archives in two folders have two answers, so "beside each" cannot be written that way |
| No entries | `entries`, everything by default; `items` and `matching` allowed, references refused | "the `*.raw` of these ten archives" is a fair request, and a pattern means the same in each. Without it a script must put up ten windows |
| Nothing links the verbs | `if_not_open` on `extract` | the strongest objection, answered below |
| `ExtractBeside` "calls the same function" | kept. The dispositions that extract stay the policy's; `open` never takes one from a caller | what a double-click means is a preference. What a script says is a verb |

## The declaration

```rust
// apps/archiver/definition/src/actions.rs
Self::ExtractArchives => OperationDeclaration {               // wire id "extract-archives"
    target: OperationTarget::Application,
    params: const { &[
        ParamDeclaration { label: PHRASE_ARCHIVES, value: ParamType::ExistingFiles { many: true },
                           ..ParamDeclaration::new(PARAM_ARCHIVE) },                    // Required
        ParamDeclaration { label: PHRASE_FILES, value: ParamType::Entries { of: ENTRIES },
                           default: ParamDefault::Fixed(ParamConstant::Everything),
                           ..ParamDeclaration::new(PARAM_ENTRIES) },
        ParamDeclaration { label: PHRASE_DESTINATION, value: ParamType::DestinationDirectory,
                           // "Each archive's files go to the folder that this archive is in."
                           default: ParamDefault::Absent { means: MESSAGE_EACH_BESIDE_ITS_ARCHIVE },
                           ..ParamDeclaration::new(PARAM_DESTINATION) },
        // and M4.B's: names that are taken (0040 item 9), the limits (0036 section 4)
    ] },
    consequence: OperationConsequence::Benign,
    runs: OperationRuns::AsJob { activity: PHRASE_EXTRACTING, serves: OperationJobServes::ThePerson },
    answers: OperationAnswers::ForEach { param: PARAM_ARCHIVE },
    verb: Some(PHRASE_EXTRACT),
    scripting: OperationScripting::Scripted {
        apple_event: AppleEventCode { class: FourCharCode(*b"DgAr"), event: FourCharCode(*b"ExAr") },
        in_shortcuts: true,
    },
    ..OperationDeclaration::new(self.id())
}
```

```rust
// diogenes-ui-model/src/operation.rs
pub struct OperationDeclaration {
    /* as it is */
    /// Only with `OperationTarget::Document`: the operation that does this to files that are not
    /// open. The refusal for want of a document names it, and both descriptions name each other.
    pub if_not_open: Option<OperationId>,
}
```

Well-formedness: `if_not_open` names an operation on `Application` that takes `ExistingFiles` and exists wherever this one does. The archiver sets it on `extract`. The refusal then reads: "This is done to an archive that is open, and none was named. For files, use `extract-archives`."

`perform` is one closure:

```rust
ArchiverOperation::ExtractArchives => call.for_each(PARAM_ARCHIVE, |archive| extract_file(archive, &call, scope)),
```

`extract_file` looks up whether the file is open. If it is, the job has that document and extracts what is shown there; if not, it has none. It takes the given folder, or `folder_beside`, and calls today's `extract`.

**Destination, several archives.** Given: that one folder for all. Absent: beside each. When M5.B makes a folder for an archive whose files would lie loose, it does so *within* that place, for each. A relative path is refused, as in `extract`.

**Entries, several archives.** Each archive is judged by itself: a pattern that finds nothing fails that item (`0035` section 5) and no other. A reference to an entry belongs to an open document, so it is `BadArgument`, with "Name the document and use `extract`."

## The case

**1. The rulings already describe two declarations.** `0029` item 1 says `extract` is `AsOne`, "one archive, one job". Its consequence for M5.B says that "Extract here" on several is `ForEach`. `answers` is static "because a D-Bus signature, a type library and an sdef state the form of an answer once". One operation with either target must break one of these, or have a static form that depends on an argument. Two operations need neither changed.

**2. `open` must not mean "nothing is opened".** With a `disposition`, `open(["a.zip"], disposition: "extract-beside")` shows nothing and writes files. That fails in four places:
- `open`'s jobs are declared to serve `TheDocument`, and an extraction serves `ThePerson` (`0027`). One operation cannot declare both.
- A destination, entries and conflicts would become parameters of `open` that mean something for one value of another. `0042` item 9 leaves such dependence undeclared, and refuses it at run time.
- `0002` calls the operation *the* verb. CLAUDE.md asks that code say what it is for, and that channels that carry meaning are not collapsed.
- `0013` itself says that a file manager's verb meaning "extract" "is not an open at all". C10.4 was written as "*when* the open operation gains" the parameter, not as a promise that it would.

**3. An either-target is possible, and costs more than a verb.** To be fair to it: "Using more than one type element indicates that any of the types are allowed" ([sdef(5)](https://keith.github.io/xcode-man-pages/sdef.5.html)), so AppleScript can spell it. But:
- the vocabulary needs a third `OperationTarget`, handled by the store, four emitters and four endpoints;
- our spike found that a direct parameter which is one of our objects needs a `responds-to` in its class or fails with −1708 (`docs/research/macos-spikes.md`, S2). A file is no object of ours, so one verb would have two routes in;
- on an object model the question dissolves. `Extract` is a method of the archive object, and `ExtractArchives` one of the application. Nobody holding a document sees a file verb, nor the reverse.

**4. The platforms' own archivers give files to an extracting verb.**
- File Roller's D-Bus interface has `Extract(archive, destination, …)` and `ExtractHere(archive, …)`, both taking a URI and needing nothing open ([XML](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/data/org.gnome.ArchiveManager1.xml)).
- BetterZip's command line lists `extract [OPTIONS] FILE...` with `--destination DIR` and names "open operations" apart from it ([docs](https://macitbetter.com/library/betterzip/docs/command-line-helper/)). Its Automator action "needs one or more archives as input" ([docs](https://macitbetter.com/library/betterzip/docs/automation/)).
- The Unarchiver: `unarchive the_file to Original` ([sample](https://www.macstories.net/?p=31938)).
- Ark's options are the nearest thing to the disposition: a mode of the program's one entry. The motion notes the result: no name that a script could look up.

These are not the argument, but they show that the thing given is the file.

**5. It is small, and it runs.** In a scratch copy I declared the operation (without `destination`, and with `entries` still `Computed`, since `0042` is not built), and gave `perform` one arm. The definition compiled, with its well-formedness checks, and the 19 existing tests of `perform.rs` passed once their exhaustive match knew the operation. With `/x/a.zip` open and `/y/b.zip` not, one call gave:

| Archive | `document` | Destination | From a script / a file manager | Answer |
|---|---|---|---|---|
| `/x/a.zip` | the open one | `/x` | `Unattended` / `Interactive` | done |
| `/y/b.zip` | none, and none was made | `/y` | `Unattended` / `Interactive` | done |

The host was simulated: this shows the jobs that are started, not files on a disk. No plan was regenerated.

## Worked example 1: "Extract" on three archives in a file manager

`a.zip` and `b.zip` are good; `c.zip` is damaged. The verb supplies the one `Required` parameter and the operation is `Benign`, so by `0012` C7.5 it may be bound directly to `OperationRequested`, with `RequestOrigin::FileManager`: a person is there, and questions reach them. All four end in the same call. No document is made, two archives are extracted, and the third item ends `failed`.

| | How the files arrive |
|---|---|
| **Windows** | `IExplorerCommand::Invoke` is handed an `IShellItemArray` ([reference](https://learn.microsoft.com/windows/win32/api/shobjidl_core/nf-shobjidl_core-iexplorercommand-invoke)): files, and never a document. Spike W5 has run a Rust one from the Windows 11 menu |
| **KDE** | a service menu's `Exec=… %U`, which passes several files at once ([KDE](https://develop.kde.org/docs/apps/dolphin/service-menus/)); no C++ in Dolphin's process |
| **macOS** | a service (`NSServices` with [`servicesProvider`](https://developer.apple.com/documentation/appkit/nsapplication/servicesprovider)). That Finder shows it for files is only medium-sure in our research; the Shortcuts action below is the other way in |
| **GNOME** | Files has "Extract" of its own, and a Flatpak probably cannot add to its menu (`docs/research/gnome.md` 1.6). So the plan places no such verb, with its reason, and the operation is reached over D-Bus and from a shell |

Dolphin's Ark plugin and Files both take the folder of the *first* file for the whole selection ([Ark](https://invent.kde.org/utilities/ark/-/raw/v26.12.0/app/extractfileitemaction.cpp); Files comments "We assume all files has a common parent", [source](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-files-view.c)). In one folder the result is the same. For a script whose files lie in several, "beside each" is the only reading that does not put files beside an archive they did not come from.

## Worked example 2: a script takes the photographs out of two backups

Everything matching `**/*.raw`, into one folder. (Signatures are the interface ruling's; these are sketches.)

- **GNOME and KDE, D-Bus**, on the application's object: `ExtractArchives(as archives, a{sv} options)`, with `destination` and `matching` in the options, returning `b all_done, aa{sv} items` (`0029` section 8). `Extract` is on the document's object.
- **Windows, COM**: `app.ExtractArchives(files, dest, , patterns)` returns the list object. `doc.Extract` is another object's method.
- **macOS, AppleScript**: `extract archives {file1, file2} to folder3 matching {"**/*.raw"}`. If one falls short, it is a script error after everything was tried.
- **macOS, Shortcuts**: an action whose parameter is an array of `IntentFile`; Apple lists both `Array` and `IntentFile` among the supported types ([parameters](https://developer.apple.com/documentation/appintents/adding-parameters-to-an-app-intent)). `extract` is kept out of Shortcuts today because "a shortcut has a file". This has one.
- **Command line**: `extract-archives --destination … a.zip b.zip`; G6 rules the spelling.

If the second backup holds no `.raw`, its item says "Nothing in the archive matches…", and the first is extracted.

## The questions

1. A second operation.
2. `extract-archives`. The noun is what tells it apart, and it says what to give. A synonym (`unpack`, `expand`) would look like a different *deed*.
3. Yes, as data: `items` and `matching`, judged for each archive. No references.
4. Given: one folder for all. Left out: beside each.
5. By the object it stands on, by the noun, by both descriptions, and by the refusal.
6. C10.4 is withdrawn. `ExtractBeside`, `ExtractSmart` and `Ask` stay as values of the open *policy* only.

## What it costs

- **Two entries that extract, for good.** Shared parameters (conflicts, limits, a password later) must be declared twice. One `const` per `ParamDeclaration`, used in both lists, keeps them equal, and the code below `extract_file` is one function.
- **The command line is where it is weakest.** Somebody will type `extract a.zip`. They get an error that names the right verb: one wasted call, not a wrong result.
- **`if_not_open` is a new field.** It is worth it as data: the store words the refusal from it and the emitters both descriptions, so none can fall out of step with the other.
- **`0042`'s `AskedMayBeAbsent` must make an exception for a folder.** An "Extract To…" in a file manager is an action that asks for `destination`, which is `Absent` by default here, and that check refuses it today "yet". A folder chooser always answers with a folder or is cancelled, so it never has to say "none".
- **AppleScript has no form for `items` here.** `0035` gives it entry specifiers, which an archive that is not open has not got. On this verb the emitter must offer names as text, or leave `items` out and say so.

## Objections

**"Two verbs; a script's author takes the wrong one first."** The wrong one fails at once, before anything is done, and names the other. Under `disposition`, the author who looks for "extract" also finds a verb that refuses their file, and the one that works is called `open`. That mistake is not corrected by any message.

**"One verb whose target may be either is what a person would say."** A person says "extract" and *points*. The pointing is the target, and a program must type it. Our actions already keep one word for people: the button and the menu item both say "Extract" (`verb`). Only the programs' names differ, where the types differ.

**"The next verbs will double too."** Only those that make sense on both. `compress` is done to files and has no document twin. `test` may have one, and then the pair is `test` and `test-archives` with `if_not_open`: a pattern that a reader learns once, and that the compiler checks. It is better copied than an `open` that gains a disposition for each new deed.

**"Smart extract needs to know what is inside."** So it does, and this is the design that leaves room. `update` may read no file (`0003`), so for an archive nobody listed no `Computed` default could be smart. `Absent` hands "nobody said" on to where it can be found out. How, is M5.B's.

## What was not checked

No AppleScript, COM, D-Bus or Shortcuts endpoint was run for this. Whether AppleScript's parser is content with `extract` and `extract archives` in one dictionary is **not known**; it belongs in M8.Mac-e's spike, before the sdef term is frozen. If it is not, that term alone changes and the wire id stays.
