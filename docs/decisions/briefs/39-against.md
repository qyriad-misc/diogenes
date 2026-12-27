# Brief against motion 39's proposition (d2)

**Summary.** The proposition moves the wrong thing: a go-ahead question states a fact that the *engine* found and offers an act that the *operation* performs, and only the act belongs to the application.
I champion **(e), "the fact is the platform's, the act is the operation's"**: each platform keeps one set of whole sentences that name no operation, the archiver's own dialogs use them, the job's name stands in a slot of its own, and an operation that can be asked about must declare one whole label, "Extract Anyway".
That costs one declaration instead of nine, composes no sentence, leaves no unseen fallback, and turns "the author said nothing" into a compile error where (d2) turns it into a pale dialog that nobody notices.

## What the proposition gets right

- The fault is real, and an override cannot reach it. It should be mended before M8 builds two realisers on these nodes.
- Nothing should compose a sentence from a verb. KDE's, Microsoft's and Apple's guides, quoted in the motion, agree. That rules out (b), and (d1)'s "{verb} Without Enough Space?".
- Neutral whole sentences can be true of every job. I take that further than (d2) does: if they are good enough for the library, they are good enough for its only real application.
- The row in doubt should be a declared message, as proposed. That is a statement about a document's contents, not about a job.

## The error: a sentence about a disk is not the operation's

Take apart what the person reads today:

| Part | Who knows it | Differs by operation? | Differs by platform? |
|---|---|---|---|
| "takes 1.6 GB, and “Backup” has 900 MB free" | the engine: `JobDoubt`, `JobRoomLacking::of` | no | may |
| which job is asking | the store; the plans already have a name for a job, "{activity} “{archive}”" | yes, and already declared | yes, already in the rules |
| "Extract Anyway" | the operation | **yes** | in capitals only |

(d2) hands the author all three rows because the third one varies.

First-party practice divides it as I do:

- **Microsoft** describes this very anatomy for confirmations of an unintended consequence. The main instruction should "state the unintended consequence"; the *title* identifies "the command or feature", "always" if the confirmation comes from a long-running task; the button may add "anyway"
  ([Confirmations](https://learn.microsoft.com/windows/win32/uxguide/mess-confirm), read 2026-12-27; written for Windows 7, and it says so). There is an exception: a question may be the instruction if it "clearly implies" the consequence.
- **Apple**: "Write a title that clearly and succinctly describes the situation", and prefer button verbs "that relate directly to the alert text" ([Alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)).
- **KDE**: KIO's full-disk text, "There is not enough space on the disk to write %1.", names no operation ([job_error.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/job_error.cpp#L220)), while `warningContinueCancel` takes the *button* from the caller and wants it to be the verb
  ([kmessagebox.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h#L357)).
- **GNOME** is mixed. Files' secondary text for a full disk is verbless ("There is not enough space on the destination. …"), but its heading ("Failed to Copy Files to “%s”") and its details line name copying ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c), 2905–2914).

## The alternative

### The words

Every platform's rules say this, in its own capitals. The archiver shows exactly this:

| Doubt | Heading | Text |
|---|---|---|
| bytes | "Not Enough Space in “{destination}”" | "This takes {needed}, and {free} is free." |
| files | "Too Many Files for “{destination}”" | "This makes {needed} files and folders, and there is room for {free} more." (and a form for one) |
| many folders | "Make {folders} Folders?" (as today) | "{entries} items from “{archive}” make {folders} folders that it does not list. Removing so many can take a long time." (and a form for one) |
| so far | as today | **as today, letter for letter**: these two texts never said "extracting" |

The motion says that "folders that it does not list" has no neutral form that explains itself. It has one: strike the word "Extracting" and make "items" the subject. It stays true of a selection, which is what `0036` amendment 27 corrected.

What "this" is, is said by `about`, a line above the text: "Extracting “photos.zip”". It is a *label standing alone*, and it is what the job is called in its row already. So of three running jobs one knows which is asking.
Today GNOME's realiser puts that name into the dialog's title, which by its own comment shows only where the dialog is a window of its own (`realise-gnome/src/prompt/job.rs`, `present`).

### The types

(Sketches; not compiled.)

```rust
// diogenes-ui-model/src/operation.rs
AsJob {
    activity: PhraseKey,
    serves: OperationJobServes,
    /// Whether the job may find a reason not to go on (`JobPromptQuestion::GoAhead`).
    /// No default: only whoever declares it knows.
    doubts: OperationJobDoubts,
}

pub enum OperationJobDoubts {
    /// It writes nothing that could be too much. If its job asks all the same, the store answers
    /// `Dismissed`, which ends the job with the typed error (0036 section 4), and records a
    /// `StoreDiagnostic`: a mistake of the declaration, never a dialog without words.
    Never,
    /// The whole label of the button that goes on: "Extract Anyway". Not a verb: nothing is
    /// put together from it.
    MayAsk { go_on: PhraseKey },
}

// diogenes-plan, each platform: beside `activity`, which is by operation already
pub struct GnomeJobPlan { /* … */ pub go_on: Option<PlanLabel> }

// the question itself stays ONE node
pub struct GnomeGoAheadPlan {
    /// "{activity} “{archive}”", in a place of its own and never inside a sentence.
    pub about: PlanLabel,
    pub many_folders: GnomeGoAheadWords,
    pub so_far: GnomeGoAheadWords,
    pub lacks_bytes: GnomeGoAheadWords,
    pub lacks_files: GnomeGoAheadWords,
    /* focus, left, because: as today */
}

// apps/archiver/definition
Open | OpenAnyway => doubts: OperationJobDoubts::Never,
OpenEntry         => doubts: MayAsk { go_on: PHRASE_OPEN_IN_SPITE },     // "Open Anyway"
Extract           => doubts: MayAsk { go_on: PHRASE_EXTRACT_ANYWAY },    // "Extract Anyway"
```

`serves` set the precedent: a required fact on `AsJob`, with "No default: only whoever declares it knows" as its documentation.

`verb` stays optional, so `0042`'s "Revisit if" is not triggered, and its objection to text "that no plan reads" does not arise: `Never` declares no text.

`xtask plan --check` gains one mechanical property: **no platform-owned label or message in `job_questions` contains a declared `verb` or `activity` phrase of the definition being planned.** It compares strings and does not inspect English. It fails on today's archiver plan, where "Extract" stands in a `PlanLabel::platform`.
That answers the motion's "Nobody noticed. What would have?"

## Where (d2) fails and (e) does not

**1. Opening an entry on a full disk (M5.C; seen first on GNOME and KDE).** `open-entry` is an operation of its own, with "Opening" as its activity (`apps/archiver/definition/src/actions.rs`), and it "has to be taken out of the archive first".
Under (d2) M5.C's author, whose mind is on temporary folders, forgets the optional sentences. It compiles. The person is asked "Continue Without Enough Space?" with "Continue Anyway", while Extract in the same window speaks in full.
The plan records that the default was taken, but a `Because` is seen only by someone who looks, and the herbarium's plans show that nobody did.
If the author remembers, the choice is between writing nine more declarations and pointing at Extract's, which say "Extracting". Under (e) the operation does not compile until it says `Never` or "Open Anyway", and the rest is already right.

**2. The next correction (all four platforms).** `0036`'s texts were ruled on 2026-12-26. They have been corrected twice since: amendment 27, because they were false of a selection, and amendment 38, because they said "Extracting 1 items".
Both came from what the *numbers* mean, which only the engine's side knows. In `so_far`, `folders` is not a count but "the last number that was allowed" (amendment 22); bytes win if both are lacking (25); a needed count of 1 wants another form (38).
(d2) makes every application author responsible for these subtleties, once for each operation. The next such correction then has to be made in every definition that copied the sentences, and the library cannot make it for them. Under (e) it is made in the rules, for every application.

**3. A fifth doubt.** Suppose the engine learns to ask before writing a file that the disk's format cannot hold: a Windows user extracting to a FAT32 stick. (My example; nothing has ruled it.)
(d2) offers two outcomes: a compile error in every app, for a situation that its author never heard of, which is (c); or silence, in which case the archiver speaks in its own voice for four situations and in the library's for the fifth. Under (e) it is one text in each of four rule tables, and **no application changes**, since "Extract Anyway" already answers it.

**4. A platform that wants another sentence.** `VISION.md`: "Each platform's adapter owns the *idiom*." Under (d2) the archiver's sentences come from the definition on all four platforms, so if macOS should want the situation as its title and Windows a question, the archiver needs per-platform overrides.
The rule that a platform's author would edit is the one that the archiver never shows. (e) leaves the sentence where the platform can change it.

## The fallback nobody sees

Under (d2) the neutral sentences are displayed only for operations that declared nothing. The archiver declares, by the proposition's own terms. The only other application is the KDE gallery; there is no gallery on GNOME, macOS or Windows.
So on three platforms the library's own words would be exercised by no shipped application. `CLAUDE.md` asks that frontend work be looked at when it runs, and here there would be nothing to look at.
Under (e) the words that the library gives to strangers are those that the archiver's users read every time. They cannot rot unseen, and they cannot be quietly bad.

## Objections

**"The archiver's dialog changes, and (d2)'s does not."** True, and it means amending `0036` section 4's words. The heading loses "Extract", which the button and the line above the text both still say.
What the person gains is a heading that states the problem and names the disk, as Microsoft's and Apple's pages ask. Today's heading asks what the button then answers, and leaves the disk to the body. What the project gains is one set of sentences instead of two layers.

**"`0002` D7.1 allows no author-written prompt for confirming."** (d2) has to argue its way past that, for whole prompts. (e) does not: the author writes no prompt, only the name of the act. It is the reasoning of `0042` section 5, by which a consequence question's button "should name exactly what will be done".

**"`0030` refused a phrase for each operation."** It did, on the ground of cost. Here the phrase is one, only for operations that can be asked about, and it buys what no derivation gives without composing. (d2) pays that cost up to nine times over.

**"An app may really need its own sentence."** Then the need will come with a case. An optional field can be added later without breaking any definition; nine keys that authors have filled in are hard to take away. Until then an override in the app's idiom crate should be able to name this node. That is a gap to close whichever option wins.

**"`about` is composed too."** It is a label of two parts and not a sentence: no article, no case after "from", no small letter. An activity that cannot take an object ("Lending Shells “north shore.csv”") still reads poorly there; KDE's form, words beside a value, is the remedy if it matters. I do not claim that this is solved for every language.

## What the ruling should say

1. The sentences are the platform's, whole, and name no operation. The button's label is the operation's.
2. `AsJob::doubts` is required and has no default. `verb` stays optional.
3. Neither resolver nor realiser composes a sentence. A job's name may stand alone as a label.
4. The question is **one** node; only `go_on` is by operation, beside `activity`.
5. `activity`'s documentation says: it is shown alone or before a name in quotation marks, never inside a sentence. So the quit question on macOS and Windows ("{app} is still {activity} “{archive}”") becomes a whole sentence, "{app} is still working.", with the job's name on its own line, *before* M8. That removes the small letter that neither realiser has built.
   "{activity} “{archive}” Has Failed" and its like are the same fault in a milder form. They may stand while all is English, and go when `0002` Deferred 3 is settled.
6. KDE's password text drops its noun: "“{archive}” is password protected." The button has no icon of its own: the box has a warning's. The row in doubt is a declared message.
7. Now, and before M5.C. If "that it does not list" moves to an archive's half of the events (`0012` Deferred 1), its rule moves with `ManyUnlistedFolders`, and nothing in (e) changes.

**If (e) is refused**, (c) is better than (d2): it costs the same nine declarations, and at least an omission does not compile.

## Not checked

Nothing was built or run. The macOS and Windows words have been seen on neither system. What label Files puts on its button for copying anyway I did not find either.
