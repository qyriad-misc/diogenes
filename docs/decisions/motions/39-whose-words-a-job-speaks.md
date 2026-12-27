# Motion 39 — Whose words are a job's questions and endings: the platform's rules', or the app's?

(Raised by M3.I, whose gallery is the first application without archives: `docs/milestones/m3/kde.md`, "The gallery"; `0004` amendment 42, `0012` amendments 19 and 20. Ruled by nobody.
Due before M5.A gives the archiver a second kind of long job, and before M8 builds two realisers on plans that already have these words.)

## Question
*A cabinet lends out shells, and the disk is short. The person reads "Extract Without Enough Space?", "Extracting from “north shore.csv” takes 34.3 MiB…", and can press "Extract Anyway" (`docs/milestones/m3/kde-gallery-job-asks-room.png`). Nothing in that app extracts.
Who should have said it, and what does an application have to declare for that?*

It matters for three reasons.

- `VISION.md`: "The app is the vector; the abstraction is the experiment." Four idiom crates that say "extract" are part of an archiver and not of a library.
- An app cannot help itself. No arm of `<P>OverrideChange` reaches these words: `Relabel` on an operation changes what it is called while it runs, and no subject stands for a job's question. So this is not a default that can be overridden, which `CLAUDE.md` asks of every rule.
- The archiver will meet it too. The plan has **one** node for the question whether to go ahead, not one for each operation. Opening one entry "is an `Extract`" (`0034` Deferred 1), so when M5.C builds it, whoever pressed "Open" on a full disk may be asked "Extract Without Enough Space?" (inferred, not seen).

## What the code does on 2026-12-27 (read)

### The words an archiver means
"The definition could": what is declared today that says it, or nearly. Files are `crates/diogenes-idiom-<platform>/src/standard.rs` unless another is named. The node is `job_questions.go_ahead` where it begins with `go_ahead`.

| Node | The words | GNOME | KDE | macOS | Windows | The definition could |
|---|---|---|---|---|---|---|
| `go_ahead`, many folders | "Extracting {entries} items from “{archive}” makes {folders} folders that it does not list. Removing so many can take a long time." | 597 | 527 | 509 | 540 | the gerund, by `activity`; not "from", nor "does not list" |
| the same, of one | "Extracting one item from “{archive}” makes …" | 604 | 528 | 517 | 552 | the same |
| `go_ahead.so_far` | "The first {entries} items of “{archive}” alone make more than {folders} folders that it does not list. …" | 608 | 532 | 521 | 556 | nothing |
| the same, of one | "The first item of “{archive}” alone makes more than …" | 609 | 533 | 522 | 557 | nothing |
| `go_ahead.lacks_bytes`, heading | "Extract Without Enough Space?"; macOS and Windows "Extract without enough space?" | 612 | 536 | 525 | 560 | `verb`, which is optional |
| the same, text | "Extracting from “{archive}” takes {needed}, and “{destination}” has {free} free." | 613 | 537 | 526 | 561 | `activity`; not "from" |
| `go_ahead.lacks_files`, heading | as for bytes | 617 | 541 | 530 | 565 | `verb` |
| the same, text | "Extracting from “{archive}” makes {needed} files and folders, and “{destination}” has room for {free} more." | 618 | 542 | 531 | 566 | `activity`; not "from" |
| the same, of one | "Extracting from “{archive}” makes one file or folder, …" | 619 | 543 | 532 | 567 | the same |
| `go_ahead`, the button that goes on | "Extract Anyway"; Windows "Extract anyway" | 601 | 545 | 512 | 542 | `verb` |
| its icon | `archive-extract` | – | 546 | – | – | nothing: an *action* has an icon, an operation has none |
| `job_questions.password`, for a whole document | "The archive “{archive}” is password protected. Please enter the password." | – | 503 | – | – | `DocumentKindDeclaration::noun` |
| `row_in_doubt` (a list, not a job) | "This archive says two different things about this item." | 662 | 328 | 340 | 377 | a message of its own |
| what a taken name's source is, where KDE has no worker for the type | `archive:/…` | – | `diogenes-realise-kde/src/prompt/job.rs` 23, used in 130 | – | – | – |
| what goes to stderr | begins with `diogenes:` | – | `diogenes-realise-kde/src/wording.rs` 84, `collection/adapter.rs` 152 | – | – | `AppDefinition::component` |

**Rows: 11 on GNOME, 15 on KDE, 11 on macOS, 11 on Windows.** Of these the go-ahead question has 10, 11, 10 and 10.
The seven texts of that question, and the sentence of a row in doubt, are **the same, letter for letter, in all four crates**. Only the headings and the button differ, and only in capitals. (GNOME's plan leaves out the full stop of a lone sentence, by its rule.)

### Words that name no archive
- **The four classes of an ending** ("One item was left out.", "{count} items have another name here.", …), the report, the leftovers ("Unfinished Files Left Behind"), and what a queued job waits for. They speak of items, files and folders. The gallery showed those of KDE and nothing jarred. "Unfinished file" supposes a job that makes files.
- **A taken name, a failed item, a password for one item.** "Replace “{name}”?", "Problem With “{entry}”", "“{entry}” in “{archive}” is password protected." The placeholders are called `{archive}` and `{entry}`, which only an author of rules sees.
- **"Make {folders} Folders?"**, "Making folders: {done} of {total}".
- **Refusals and settings.** Neutral.

### Words that are already put together from the app's
`{activity}` is the operation's declared phrase ("Extracting", "Lending Shells"), put into the platform's sentence **at run time**:

| Platform | Lines | Example |
|---|---|---|
| GNOME, seven | 445, 455, 464, 465, 489, 627, 628 | "{activity} “{archive}” Has Failed" |
| macOS, seven | 375, 386, 395, 396, 547, 565, 566 | "{app} is still {activity} “{archive}”." |
| Windows, seven | 419, 429, 438, 439, 574, 590, 591 | "{app} is still {activity} “{archive}”" |
| KDE, none in the rules | the realiser: `prompt/mod.rs` 269 | "{activity} “…”", set after a colon |

Two things follow. The gallery's phrase is "Lending Shells", so GNOME would say "Lending Shells “north shore.csv” Has Failed": nothing tells an author that the phrase must take an object (inferred; there is no GNOME gallery).
And the sixth example needs a small letter in the middle of a sentence. The plan's documentation leaves that to the realiser (`diogenes-plan/src/macos.rs` 1427, `windows.rs` 1428), while `0002` D8.1 says of the two casings that "nothing computes one from the other". Neither realiser is built.

In whole nouns it is done at plan time: KDE's label of what a job works on is the document's noun ("Archive", "Cabinet"), and "Source" where there is no one noun (`resolve.rs`, `worked_on`); "{Noun} is empty" on GNOME and KDE.

### Words below the plans
What a *failed* job says is no platform's and no app's. `crates/diogenes-job-proto/src/failure.rs` has about thirty texts that name an archive, an entry or extracting, "Extracting this takes 1.6 GB, and “Backup” has 900 MB free. Nothing was extracted." among them, which is the question's answer where nobody can be asked.
`diogenes-job-engine/src/pipeline/extract/trouble.rs` has a dozen and more for single entries. The gallery fails with `JobEnd::NotStarted` because `JobError` is archive-typed (`0012` calls it "a small dodge").

## What has been ruled
- **`0002` D7**: "three kinds" of question, "one of them declared". D7.1: "There is **no author-written prompt** for gathering parameters and none for confirming"; both are derived from the operation. A job's question is the third kind, taken from `0008` "verbatim", and nothing says whose words it has.
  Whoever wants (c) or (d2) below has to say why it may have an author's words where a confirmation may not. D8.1: both casings are written out, nothing computes one. Deferred 3: how the platform's own wording is translated where the toolkit has no catalogue is open, and until then all is English.
- **`0036` section 4** ruled the go-ahead question *and its words*, "Extract Anyway" included, for the archiver; amendment 27 changed the texts since they were false of a selection. Its judge had no second app in view. A ruling that moves the words amends it.
- **`0042` section 5**: an operation has a `verb`, and only the button that finishes a gathering uses it. "A planner does not inspect English." **Revisit if: "Something other than a gathering dialog needs the bare verb. Then it is required."**
- **`0044`**: extracting is one verb, `extract`, whether the archive is open or not. So the words belong to an operation and not to an action.
- **`0030` section 5**: the heading of a refusal is put together from `activity`. A required phrase for each operation ("Extraction Not Performed") was refused, as it costs a declaration; the ruling keeps, as the losing side's point, that such a heading "reads better … and will translate better".
- **`0024` item 3**: a sentence names no backend and no offset. (It has no rule on how sentences are put together. `0015` D2.5 has: an argument in a message is a value and never a sentence.)
- **`0033` section 5** rules an ending's sentences by class: "Four sentences are what a row can hold and four plans can translate".
- **`0039`** has the go-ahead question in a window of its own on macOS, with the same words. **`0041` item 1** ruled `archive:` for a source that KDE has no worker for: "an English word and nobody's name". `0043` and `0047` rule nothing on this.
- **`0012` amendment 20**: whether a job is to be more than `List` or `Extract`, and a row more than an `EntryRecord`, is for another litigation.

## What the platforms do for an operation that is not theirs
All looked up on 2026-12-27; more in the four `docs/research/*-idiom-rules.md`.

| | The button that goes on | Who writes the sentence |
|---|---|---|
| **KDE** | `warningContinueCancel` has "Continue" by default, and its documentation wants the caller's verb: for "You are about to Print" the button "should then be labeled “Print”" ([kmessagebox.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h#L337)). The HIG: begin "with an action verb", "Bad: Yes. Good: Apply" ([text and labels](https://develop.kde.org/hig/text_and_labels/)) | a job gives a title and two labelled fields, `description("Copying", ("Source", …), ("Destination", …))`: words beside values and no sentence ([KIO, job.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/job.cpp#L118)). The full disk is one sentence for every operation: "There is not enough space on the disk to write %1." ([job_error.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/job_error.cpp#L220)) |
| **GNOME** | "a specific imperative verb, for example: Save or Print. This is clearer than a generic label like OK or Done"; said of action dialogs ([dialogs](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/patterns/feedback/dialogs.rst)) | Files writes a whole sentence for each operation and each number: "Copying “%s” to “%s”", "Moving …", "Duplicating …". Its dialog for a full disk is headed "Failed to Copy Files to “%s”", and below, without a verb, "There is not enough space on the destination." ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c), 2909–2913) |
| **macOS** | "Prefer verbs and verb phrases that relate directly to the alert text"; "a specific button title like “Erase,” “Convert,” “Clear,” or “Delete” helps people understand" ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)) | not looked at on a machine |
| **Windows** | "specific responses to the main instruction" ([dialogs](https://learn.microsoft.com/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs)). Where there is a reason not to go on, **the verb and "anyway"**: "Uninstall anyway" ([confirmations](https://learn.microsoft.com/windows/win32/uxguide/mess-confirm), written for Windows 7) | not looked at on a machine |

**On putting sentences together** all but GNOME's page speak plainly:

- KDE: "keep sentences together and clearly structured (or “no word puzzles”), even at the cost of some repetition"; even *one word* passed into a sentence as an argument is its example of what is bad ([ki18n's guide](https://invent.kde.org/frameworks/ki18n/-/blob/master/docs/programmers-guide.md), "No word puzzles").
- Microsoft: "Don't compose strings from substrings at run time. Instead, use complete sentences" ([user interface text](https://learn.microsoft.com/windows/win32/uxguide/text-ui)); "The {0} could not be synchronized." fails in German, whose article follows the noun ([make your app localizable](https://learn.microsoft.com/windows/apps/design/globalizing/prepare-your-app-for-localization)). It offers a way out: a label and a value, "Items in the shopping cart: {0}" ([concatenation](https://learn.microsoft.com/globalization/internationalization/concatenation)).
- Apple: "Don't overload keys or compose phrases from multiple keys" ([Internationalizing Your Code](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPInternational/InternationalizingYourCode/InternationalizingYourCode.html), an archived page).
- GNOME warns of sentences that run "from one control to another" ([writing style](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/guidelines/writing-style.rst)), and what its Files does is above.

## The options
In (b), (c) and (d) as soon as two operations of one app differ, the plan needs the question **for each operation**: a node beside `activity` in `<P>JobPlan`, or a table by operation in `job_questions`. That is the same change to four plan types whichever is chosen. The question's *form* (which button Return presses, what Escape does, the icon of a warning, one dialog with two texts) stays the platform's in all of them.

### (a) As built: the platform's rules own the sentences, and they are an archiver's
- **At its strongest.** There is one application. Until `JobWorkKind` has a third member, every real job that asks this *is* an extraction, so the words are true wherever they can be read; the gallery reads them only because it has to lend by `Extract`. To generalise from an invented app is to guess what a real one needs. `0012` Deferred 1 waits for a second domain in the same way. The sentences were litigated, corrected once for being false, and read well.
- **The person sees** what is ruled today. Another app's sees the picture above.
- **It costs** nothing now, except an honest line: that these rules are for an archiver. Then the four crates are not a library yet, and `0004` D7's "app-independent" is not met for this question.
- **"Realisers hold no rules"**: untouched. **Plans**: whole sentences, to be reviewed as they are.
- **M8**: two realisers are built on nodes that may change; the words themselves come from the plan and would change without them.
- **Translation**: seven texts, two headings and a button, *four times*, in tables for which no catalogue is decided (`0002` Deferred 3).

### (b) The operation declares its words, and each platform composes
`verb` (already there, then required for a job), a gerund (`activity`, already there), the noun of what it works on (already there), perhaps an icon, and **a link for "from"**, which nothing gives: one extracts *from* an archive, adds *to* it, tests *it*. Then "{verb} Without Enough Space?", "{gerund} {link} “{document}” takes {needed}…", "{verb} Anyway".

- **At its strongest.** It is what the definition is for: intent in the middle, idiom at the edge, and `0002` D7.1 derives a confirmation from the operation in just this way. Three of the four words exist, seven sentences on each of three platforms are composed so already, and "{verb} anyway" is Microsoft's own pattern. A new situation needs no new words from any app, and no author can forget one. A platform that wants another build of sentence has it in one row.
- **The person sees** in English the same as today for the archiver, and "Lend Without Enough Space?", "Lending from “north shore.csv” takes 34.3 MiB…" in the gallery. An awkward phrase makes an awkward sentence, and nobody wrote that sentence. Whether the author ever saw it depends on the next point.
- **It costs** one or two fields on `OperationDeclaration`, a rule for the small letter (a third spelling, or no gerund in the middle of a sentence), and words for "that it does not list", which no verb or noun yields.
- **"Realisers hold no rules"** holds if the resolver composes. If the realiser does, as with `{activity}` today, casing goes there too. **Plans**: resolved, they show whole sentences, and the review sees "Lending Shells from". Left as `{activity} from “{archive}”` they show a puzzle.
- **M8**: composing in the resolver would also relieve both realisers of the small letter in the quit question.
- **Translation**: the hardest of all. By three platforms' own guides it is what not to do: the verb's form, the article, the case after "from" and the order all depend on what is put in. Each language would need its own table of rules, or its own sentences after all.

### (c) The definition declares whole sentences for each situation, and the idiom crate chooses the form
For an operation that can be asked about: a heading and a text for too little room in bytes and in files, a text for many folders and for "so far", each with one for a single item, and the words of the button. By the table above that is **seven texts, one heading and a button** for each such operation, if "Make {folders} Folders?" stays the platform's.

- **At its strongest.** The sentences are already the same on all four platforms, letter for letter, so the platform has added nothing to them but capitals and a full stop, and for both the vocabulary has the means: a phrase has two casings, a message loses its last full stop by the plan's rule (`0015` D2.3). Four copies become one. The author sees what is said, can say that an *archive* does not *list* a folder, and `0002` D8.3 has a catalogue for it with a note to the translator on each.
- **The person sees** what is seen today, and in the gallery a sentence about shells.
- **It costs** nine declarations for each operation, for a question that few people ever see. The author has to know situations that the *engine* thought of (`JobDoubt`): a new one is a compile error in each app, or a hole. No platform can say it in its own way without an override, and the authors now have to know what a GNOME heading is. `0030` refused a phrase for each operation, partly on the ground of cost, and `0002` D7.1 refused an author's prompt for confirming.
- **"Realisers hold no rules"** is untouched: they show a declared message as they do others. **Plans**: shorter, with keys where sentences stood; the outline prints the words. Reviewing a rule no longer shows its words.
- **M8**: the least. Both realisers render `PlanMessage` and `PlanLabel` in any case.
- **Translation**: the easiest for whoever translates, whole sentences with notes; the number of them grows with operations times situations. One catalogue and not four. A language with more than two plurals is as unsolved as today (`NounPhrase` says so).

### (d) Neutral words in the rules, and an operation may have its own
The rules keep sentences that are true of any job: "Continue Without Enough Space?", "This takes {needed}, and “{destination}” has {free} free.", "Continue Anyway". An operation that wants better declares it: only the verb (d1), or the whole set of (c) (d2).

- **At its strongest.** Nobody has to declare anything, nothing false is ever said, and the archiver gives up nothing: it declares the words it has. It is `CLAUDE.md`'s "convenience additive". KDE itself does so, with "Continue" as the default of the very box we use, and both KIO and Files say that the disk is full without naming the operation. Naming neither the operation nor its object, the default sentence is whole and can be translated once.
- **The person sees** in the archiver what is seen today. In an app that declared nothing, a question that is true and pale: which of three running jobs is "this"? The heading or the title would have to say it (Microsoft: a confirmation from a long task should "always use the command or feature to clearly identify the context").
- **It costs** a second way for one thing, and the careless author's app has a generic button, where the guides of all four platforms prefer a verb. "Folders that it does not list" has no neutral form that explains itself; perhaps "folders that were not announced". With d1, the verb is put into the heading and the button alone, "{verb} Without Enough Space?" and "{verb} Anyway": less of a puzzle than (b) and still one.
- **Where an app says it** is part of the choice. An override in the app's idiom crate is one for each of four platforms with a citation for each (`0001` D5), for words that do not differ by platform; that speaks for the definition.
- **"Realisers hold no rules"** is untouched. **Plans** show which of the two was taken, with its `Because`.
- **M8**: as (c).
- **Translation**: the defaults four times, like (a), but few and whole; an app's own as in (c).

### Of note for all
- **Between (c) and (d2)** the difference is only what happens to an author who says nothing: it does not compile, or it is pale.
- **What a job works on has a noun already.** The password's "The archive “…”" can lose the noun altogether, as GNOME, macOS and Windows show ("“{locked}” is password-protected."). That repair needs no option.
- **The endings that are composed today** ("{activity} “{archive}” Has Failed") are (b). Whoever rejects (b) for the question should say whether they stay.

## Where this touches the store
`JobWorkKind` and `EntryRecord` are `0012`'s matter and not this motion's. They meet in two places. As long as an app can only `List` or `Extract`, (a) is false in the gallery alone, which weakens the hurry. And the *situations* in (c) come from `JobDoubt`, whose `ManyUnlistedFolders` only an archive can have: if the event stream is split (`0012` Deferred 1), that member goes to the archive's half, and its four texts go with it to whoever owns that half.
A ruling should hold either way: words by operation do not depend on how a job's work is typed.

## Leaks that are not a matter of words

| | What it is | Proposal |
|---|---|---|
| `archive:/…` | a URL scheme that KDE's dialog needs, ruled in `0041` item 1. New is that a document need not be an archive: a `.csv` has no inside | leave it; a line in the next record on gaps, that a document of a kind which is no archive has another source. It hangs on what a row is (`0012` amendment 20) |
| `diogenes:` on stderr; the GLib log domain `"diogenes"` in GNOME's realiser (some thirty calls) | whose program speaks, to whoever reads a log. Nobody has to choose a word: `component` is declared | leave it, as a mistake to be mended with no ruling. A library's log domain may well be the library's; a prefix on stderr is not |
| `SemanticIcon` | a closed list by `0002` D9, whose eight members "no ruling fixes", as `diogenes-ui-hints/src/icon.rs` says. A new member is a compile error in four tables, as it should be | leave the list to `0002`: it grows when an app needs it. **Rule here on the icon of the button** that goes on, since it stands beside the verb: from the action, from the operation, or none |
| `failure.rs`, `trouble.rs` | words of typed errors that only an archive engine has | leave them to `0012` Deferred 1 and 2. If the ruling is (c) or (d2), say whether the refusal without a person ("Extracting this takes…") is to agree with the question |
| the row in doubt | a sentence about an archive's contents, in a rule | **rule here**: no other app can have such a row before `0012` is settled, so it is the plainest case for a declared message |

## Proposition (a strawman, written to be attacked)
Added by the directing session on 2026-12-27, since a litigation needs one side to stand on; the options above were written without one.

**Option (d2), now.** Each platform's rules keep whole sentences that are true of any job and name neither the operation nor what it works on. An operation may declare its own whole sentences for each situation in the definition, with both casings and a note to the translator, and the archiver declares the ones it has today, so that its dialogs do not change by a letter. Nothing composes a sentence from a verb, in the resolver or in a realiser. The plan has the question for each operation, and says which of the two was taken, with its `Because`. The sentence of a row in doubt becomes a declared message. It is done before M8 builds two realisers on these nodes.

The advocate for may sharpen it, and must answer `0002` D7.1 and `0030`. The advocate against champions one of (a), (b), (c), (d1), or a better one, and says when.

## What a ruling must decide
1. Whose the sentences of the go-ahead question are: (a), (b), (c), (d1), (d2), or a mixture that says which part is whose.
2. What an operation then has to declare, whether it is required, and what the compiler or `xtask plan --check` says if it is missing. In particular whether `verb` is now required, as `0042` foresaw.
3. If anything is composed: by the resolver or by the realiser, and who makes the small letter.
4. Whether the plan has the question once or for each operation.
5. Whether "{activity} “{archive}” Has Failed" and its like stay as they are, and what an author must be told of `activity`.
6. The password for a whole document on KDE, the icon of the button, and the row in doubt.
7. When: now, with M5.D (which declares the next operations), or when a second app is wanted. If later, what stands in the four crates meanwhile, and which event ends the wait.

## Things the advocates should weigh
- The sentence that suits the archiver best is the one that is there. Any answer that makes *its* dialog worse has to say what is gained for whom.
- Is a gallery evidence? It was built to find just this, and nobody will use it.
- What does a fifth situation cost under each option? `JobDoubt` is a day old.
- Capitals: Title and sentence case are the only difference between the platforms today. If one platform later wants another *sentence*, which option lets it?
- The toy definition in the idiom crates' own tests is a herbarium, and its baked plans say "Extract Anyway" too (`crates/diogenes-idiom-*/tests/baked/toy_plan.rs`). Nobody noticed. What would have?

## Meanwhile
As built. The archiver's words are right for the archiver, the gallery's picture shows the fault, and no other app exists.

## Not checked
Nothing was built or run for this motion. The macOS and Windows words have been seen on neither system, and no first-party app was looked at there for what it asks about a full disk. Which label Files puts on its button for going on was not found.
Whether adding to an archive will ask about room is not ruled (`0036` speaks of extracting), so the claim about M5 rests on opening an entry alone. GNU gettext's manual could not be reached.
