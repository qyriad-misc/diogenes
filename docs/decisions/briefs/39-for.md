# Brief for motion 39: the platform's rules say what is true of any job, and an operation may say it better, in whole sentences

**Summary.** The four idiom crates should stop saying "extract": what they say when a job asks whether to go ahead becomes whole sentences that are true of every job, and an operation may declare its own, which the archiver does, so that its dialogs do not change by a letter.
This is the only option in which nobody is told something false, nobody must write nine texts for a question that few will see, and no sentence is assembled from a verb, which KDE, Microsoft and Apple all advise against.
It should be done now, while two realisers read these nodes and not four, and before M5.C and M5.D bring operations that are not extractions.

## The proposition, sharpened

I defend option (d2). Six things differ from the strawman.

| Strawman | Now | Why |
|---|---|---|
| neutral sentences name neither the operation "nor what it works on" | they name the **document**, as a value | "This takes…" leaves open which of three jobs is meant. Microsoft: a confirmation from a long task should "always use the command or feature to clearly identify the context" ([confirmations](https://learn.microsoft.com/windows/win32/uxguide/mess-confirm)). C12 already demands the name in all of these texts, so the strawman's own would fail `plan --check`. A name is a value, which `0015` D2.5 allows |
| an operation "may" declare | every `AsJob` **has to say which**: `ThePlatforms`, or `ItsOwn(…)` | one word for whoever does not care, and nobody gets the pale words by oversight. `serves` is stated in the same place, also without a default |
| "for each situation" | by situation, and what is left out stays neutral | a fifth `JobDoubt` then breaks no app |
| the plan has "the question for each operation" | the **words** for each operation; the form stays once | which button Return presses does not depend on the operation |
| "Nothing composes a sentence from a verb" | nothing does so **for this question** | seven other lines on each of three platforms do ("{activity} “{archive}” Has Failed"). See "What stays" |
| the row in doubt "becomes a declared message" | a third message of `ContentsInDoubtPart` | that part already has two, documented as "in the app's word for a document". The row's sentence is their sibling, left behind in a rule |

## What it looks like

The shape of these types was compiled in a scratch file, with stand-ins for the existing ones. Nothing was built in the repository.

```rust
// diogenes-ui-model/src/operation.rs
OperationRuns::AsJob {
    activity: PhraseKey,
    serves: OperationJobServes,
    /// Whose words ask whether to go ahead. No default: say `ThePlatforms`, and it is asked in words that fit any job.
    asks_in: OperationGoAheadWords,
}

pub enum OperationGoAheadWords { ThePlatforms, ItsOwn(GoAheadDeclaration) }

pub struct GoAheadDeclaration {
    pub goes_on: PhraseKey,                        // "Extract Anyway": required, as the button is under every text
    pub icon: Option<SemanticIcon>,                // beside it, where a platform shows one
    pub lacks_room: Option<LacksRoomWords>,        // None: the platform's
    pub many_folders: Option<ManyFoldersWords>,    // None: the platform's
}
pub struct LacksRoomWords   { pub heading: PhraseKey, pub bytes: MessageKey, pub files: CountedMessage }
pub struct ManyFoldersWords { pub all: CountedMessage, pub so_far: CountedMessage }
/// Two whole messages, as `NounPhrase` is two phrases.
pub struct CountedMessage   { pub one: MessageKey, pub many: MessageKey }

// diogenes-ui-model/src/scene.rs
pub struct ContentsInDoubtPart { /* as it is */ pub about_an_item: MessageKey }

// diogenes-plan/src/gnome.rs; the other three alike
pub struct GnomeJobPlan { /* as it is */ pub go_ahead: GnomeJobGoAheadWords }
pub struct GnomeJobGoAheadWords {
    pub goes_on: PlanLabel,
    pub many_folders: GnomeGoAheadWords, pub so_far: GnomeGoAheadWords,
    pub lacks_bytes: GnomeGoAheadWords,  pub lacks_files: GnomeGoAheadWords,
    pub because: Because,       // of the rule `gnome.job.asks-in-the-apps-words`, or `…-in-words-for-any-job`
}
// GnomeJobQuestionsPlan::go_ahead keeps the responses, `left`, focus and Escape.
```

The archiver's entry, with the texts of today:

```rust
asks_in: OperationGoAheadWords::ItsOwn(GoAheadDeclaration {
    icon: Some(SemanticIcon::Extract),
    lacks_room: Some(LacksRoomWords { heading: PHRASE_EXTRACT_WITHOUT_ROOM, bytes: MESSAGE_EXTRACTING_TAKES, files: … }),
    many_folders: Some(…),
    ..GoAheadDeclaration::new(PHRASE_EXTRACT_ANYWAY)
}),
```

The neutral words, in each of the four rule tables, in that platform's capitals:

| | |
|---|---|
| Too few bytes | "Continue Without Enough Space?" "The task for “{document}” takes {needed}, and “{destination}” has {free} free." |
| Too few files | the same heading. "The task for “{document}” makes {needed} files and folders, and “{destination}” has room for {free} more." |
| Many folders | "Make {folders} Folders?", as today. "The task for “{document}” makes {folders} folders in addition to its {entries} items. Removing so many can take a long time." |
| No end in sight | "Make More Than {folders} Folders?", as today. "The first {entries} items of the task for “{document}” alone make more than {folders} folders in addition. …" |
| The button | "Continue Anyway" |

- "Task" is the word that all four plans already use for any job: "Waiting for other tasks".
- "In addition" replaces "that it does not list". It needs no idea of an archive with an index, and it is what is counted: folders that no entry stands for.
- Each text that counts by 1 has its second form, as C12 asks.

**Resolver.** It chooses between two finished texts. Casing is chosen from the two that a phrase has; GNOME's missing full stop comes from the rule of `0015` D2.3. **No small letter is made and no English is inspected.**
**Realiser.** It looks the words up by the job's `operation`, as KDE's `in_words` already does for `activity`.

**Checks.**
- *When the definition compiles:* every key resolves. A phrase that ends in a question mark may be this heading too, which amends `0015` D2.4 by one use.
- *C12, for each operation:* the numbers and the names are in every text. New: no text has a `{…}` that the situation does not supply, since authors now see the placeholders. So `{archive}` is renamed `{document}`.
- *`plan --report`:* lists the operations that are asked about in the platform's words.
- *What would have noticed the herbarium's "Extract Anyway":* a test over `everything_said` that no `Platform` text of the toy's plan contains "archive" or "extract". After the renaming that is exact.

## Worked through

### 1. "Extract All" of 1.6 GB onto a disk with 900 MB free

| | Heading | Text | Buttons |
|---|---|---|---|
| **GNOME**, `AdwAlertDialog` | Extract Without Enough Space? | Extracting from “photos.zip” takes 1.6 GB, and “Backup” has 900 MB free | Cancel, Extract Anyway |
| **KDE**, warning box | Extract Without Enough Space? | the same with its full stop | Cancel (default), Extract Anyway with `archive-extract` |
| **macOS**, `NSAlert` | Extract without enough space? | as KDE | Cancel (Escape), Extract Anyway |
| **Windows**, prompt frame | Extract without enough space? | as KDE | Cancel (default), Extract anyway |

That is today's dialog, and it can be proved: render each label and message before and after, and compare the strings. What changes is where the words are: four copies become one, with a note for the translator. The plan says that they are the app's.

### 2. "Open" on a file inside the archive, with too little room for it (M5.C)

`0034` Deferred 1 says that this is an `Extract` to the engine. To the person it is not.

| | If nothing is changed (inferred, as in the motion) | `ThePlatforms` | `ItsOwn`, when M5.C wants it |
|---|---|---|---|
| **GNOME, KDE** | Extract Without Enough Space? / Extract Anyway | Continue Without Enough Space? / Continue Anyway | Open Without Enough Space? / Open Anyway |
| **macOS** | Extract without enough space? / Extract Anyway | Continue without enough space? / Continue Anyway | Open without enough space? / Open Anyway |
| **Windows** | Extract without enough space? / Extract anyway | Continue without enough space? / Continue anyway | Open without enough space? / Open anyway |

The first column would be wrong in the app that we ship. The second is right without anybody having thought of it. That is the case for a neutral floor, and it needs no gallery. The third costs a button, a heading and three messages, since `LacksRoomWords` is whole or absent.
One condition: the job's record must name `open-entry` as its operation. Words by operation make that matter; M5.C has to do it for `activity` in any case.

### 3. The gallery

It says `ThePlatforms`, and KDE shows "Continue Without Enough Space?", "The task for “north shore.csv” takes 34.3 MiB, and “…” has 17.2 MiB free." and "Continue Anyway". True, whole, and it says which. "Lend Anyway" costs its author one declaration.

## Why this, from principle

**The floor belongs to the platform and the subject to the app.** That is `VISION.md`'s division: the definition states intent, the adapter owns the idiom. The seven texts are letter for letter the same in four crates, so no idiom is in them. What does differ, capitals, the full stop, the default button and Escape, stays in the rules.

**The platforms' own code works this way.**
- KDE's `warningContinueCancel` has `KStandardGuiItem::cont()` as its default and takes a better button from the caller ([kmessagebox.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h)). That default is "Continue" with the icon `arrow-right` ([kstandardguiitem.cpp](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kstandardguiitem.cpp#L283)), which is what KDE should show beside "Continue Anyway".
- KIO's full disk is one sentence for any operation ([job_error.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/job_error.cpp#L220)).
- "Anyway" is Microsoft's word for a button where "the confirmation gives a reason not to continue" (confirmations, above).

**Whole sentences can be translated.** KDE's guide gives "This contact is now %1", with "online" or "offline" put in, as its *bad* example ([ki18n](https://invent.kde.org/frameworks/ki18n/-/blob/master/docs/programmers-guide.md)). Microsoft: "Don't compose strings from substrings at run time" ([user interface text](https://learn.microsoft.com/windows/win32/uxguide/text-ui)). `0002` Deferred 3 leaves translation open. That is a reason not to build in now what makes it hard.

## The rulings that it has to answer

**`0002` D7.1, "no author-written prompt for gathering parameters and none for confirming".** Its reason is that both can be *derived* from what is declared: parameters give the fields, `OperationConsequence` the confirmation. This question is D7's third kind, and it cannot be derived. Its numbers are found while the job runs, and the motion's table finds no declared source for "from" or for "does not list". Where nothing can be derived, D7 already has author's words: a `Declared` question has a heading and a body of the app's.
And nobody writes a *prompt* here. When it is asked, which buttons there are and what Escape does stay out of the author's reach.

**`0030` section 5** refused a *required* phrase for each operation, since its purpose, that a careless author cannot bring back the silence, "is met by a heading that is always there". I propose that same structure: words that are always there, and better ones for whoever wants them. The record also keeps that "a heading made for the case reads better … and will translate better", and its Deferred 1 already foresees a `not_done: PhraseKey` on the operation.

**`0042` section 5** makes `verb` required once "something other than a gathering dialog needs the bare verb". Nothing here does, so **`verb` stays optional**. Under (b) and (d1) that ruling would have to be reopened.

**`0036` section 4** is amended in where its words live, and in no word that the archiver shows.

## The other points

- **What stays.** The composed endings and the headings of refusals: `0030` ruled that one cause has one name, and this motion does not show them to be false. `activity` gets a line of documentation: "It may be followed by the name of a document: “Extracting”, not “Extracting Files”."
- **The small letter.** I recommend one change that the proposition does not depend on. The macOS and Windows quit question, "{app} is still {activity} “{archive}”", needs a casing that nobody declared, against `0002` D8.1. KDE's own rule for the same question has "{app} is still at work: {jobs}." Taking that form amends the words of `0027` before either realiser is built.
- **The password on KDE** loses its noun: "“{document}” is password protected. Please enter the password."
- **The button's icon** is the operation's, `GoAheadDeclaration::icon`. Only KDE shows it.
- **A row in doubt** without a declared part keeps a neutral sentence: "There are two different descriptions of this item."
- **`failure.rs`** stays with `0012`. The archiver's texts and "Extracting this takes…" agree today and go on doing so.
- **When: now.** M5.D then only fills in a field.

## What it costs

1. **Two sources for one dialog.** Whoever reads a rule no longer sees what the archiver says. The outline must print the resolved words and whose they are.
2. **Nine declarations for the archiver**: seven messages, a heading and a button. They replace four copies.
3. **An app that says `ThePlatforms` gets a paler button.** All four guidelines prefer a specific verb. But it chose that, `--report` lists it, and one declaration repairs the button.
4. **"Continue Anyway" and "Cancel" begin alike.** The access key has to be "o", as in KDE's own "C&ontinue".
5. **A migration**: four plan modules, four idiom crates, two realisers and the checked-in plans. After M8 it would be four realisers.
6. **One platform cannot yet have another *sentence* for one app.** No arm of `<P>OverrideChange` reaches these words. Today no platform wants one; the first that does gets an arm on the operation, with its citation.

## The strongest objections

**"There is one application; wait for a second."** Example 2 is in the first one: M5.C is on the roadmap. Waiting saves nothing either: any later answer has the same migration with two more realisers in it.

**"Then the verb alone (d1) is enough."** It makes the heading and the button and leaves the text neutral, so the archiver loses "Extracting from “photos.zip”", or the rule keeps it. And "{verb} Without Enough Space?" is a sentence with a hole. For one phrase fewer it brings back what three platforms' guides warn of.

**"Composing (b) scales; authors forget."** Here nobody can forget, since the compiler asks. (b) scales by making sentences that nobody has read: the gallery's own phrase would give "Lending Shells from “north shore.csv” takes…". It also needs a declared preposition, which has a meaning in English alone.

**"Require whole sentences (c); a pale default invites laziness."** (c) turns every new `JobDoubt` into a compile error in every app, and makes an author write nine texts about situations that an engine thought of. `CLAUDE.md`: "A good default is a default, not a ceiling."

**"A gallery is no evidence."** It is evidence of what the library says when nobody has an archive, which is what it was built to find. And the herbarium's baked plans had said "Extract Anyway" all along, without anybody noticing.

## Not checked

Nothing was built or run in the repository. The neutral sentences have been seen on no platform, and no native speaker of another language has read them. That Files calls its button for going on "… Anyway" I could not confirm: `RESPONSE_COPY_FORCE` is there ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c)), and its label is in a file that I did not find.
