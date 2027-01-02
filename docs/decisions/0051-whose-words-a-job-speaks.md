# Decision 0051: The fact is the platform's and the act is the operation's

## Status

Decided 2026-12-27; litigated (motion 39; briefs `39-for.md`, `39-against.md`). The brief against's option (e) wins, with changes of the judge's: the words about room, the button's icon on KDE, the row in doubt, the quit question, and how the check is made. Built on 2026-12-27 with roadmap M3.W.
Amends `0036` section 4 (its words, amendments 26 to 28 and 38 with them), `0027` item 5.8, and one sentence each of KDE's password question and of the row in doubt.

| Point of the motion | Ruling |
|---|---|
| 1. Whose sentences? | the platform's rules', whole, naming no operation, and the archiver shows the same ones. The button that goes on is the operation's |
| 2. What is declared? | `AsJob::doubts`, required: `Never`, or `MayAsk { go_on }`. `verb` stays optional |
| 3. What is composed? | no sentence. Nobody makes a small letter |
| 4. Once, or for each operation? | the question once; `go_on` in each `<P>JobPlan` |
| 5. "{activity} “{archive}” Has Failed" | stays. `activity` gets a line of documentation |
| 6. Password, icon, row in doubt | section 5 |
| 7. When? | now: before M5.C, and before M8 builds the two other realisers |

## Decision

### 1. What an operation declares

```rust
// diogenes-ui-model/src/operation.rs
OperationRuns::AsJob {
    /// What the app is doing meanwhile: "Extracting". It is shown alone, or before the name of a document in
    /// quotation marks, and never inside a sentence. So it takes that name as its object: "Extracting", not "Extracting Files".
    activity: PhraseKey,
    serves: OperationJobServes,
    /// Whether its job may find a reason not to go on. No default: only whoever declares it knows.
    doubts: OperationJobDoubts,
}

pub enum OperationJobDoubts {
    /// Its job makes nothing that could be too much, and never asks `JobPromptQuestion::GoAhead`.
    Never,
    /// It may ask.
    MayAsk {
        /// The whole label of the button that goes on all the same: "Extract Anyway". Nothing is put together from it.
        go_on: PhraseKey,
    },
}
```

- `well_formed` resolves `go_on` as it does `activity`.
- **The archiver:** `open` and `open-anyway` are `Never`. `extract` has "Extract Anyway" / "Extract anyway", access key `e`. `open-entry` has "Open Anyway" / "Open anyway" under a key of its own, `open-entry-anyway`: the existing `open-anyway` names another command, and its note to the translator says so.
- **The gallery:** "Lend Anyway". The herbarium, the store's test definitions and the sketch say what is true of theirs; at least one of the herbarium's is `MayAsk`.

**If a job asks and its operation did not declare it** (`Never`, `InUpdate`, or none), the store does not raise the question. In `job_asks` it writes `StoreDiagnostic::JobDoubtNotDeclared { job, operation }`, whose text says to declare `MayAsk`, and answers `JobPromptAnswer::Dismissed`, as it does for an unattended job. The job then ends with its typed error, which says the numbers and what can be done.

### 2. The words

The same in the four rule tables, in each platform's capitals and with its rule for a last full stop.

| Doubt | Heading | Text | The same, of one |
|---|---|---|---|
| too few bytes | "Not Enough Space" | "This takes {needed}, and “{destination}” has {free} free." | – |
| too few files | "Too Many Files for the Disk" | "This makes {needed} files and folders, and “{destination}” has room for {free} more." | "This makes one file or folder, and “{destination}” has room for {free} more." |
| many folders | "Make {folders} Folders?" (as today) | "{entries} items from “{archive}” make {folders} folders that it does not list. Removing so many can take a long time." | "One item from “{archive}” makes {folders} folders that it does not list. Removing so many can take a long time." |
| no end in sight | as today | as today | as today |

macOS and Windows: "Not enough space", "Too many files for the disk".

**What "this" is** stands above the text, as a paragraph of its own: the plan's `about`, "{activity} “{archive}”", which is what the job is called in its row. For example, on GNOME:

> **Not Enough Space**
> Extracting “photos.zip”
>
> This takes 1.6 GB, and “Backup” has 900 MB free
>
> [Cancel] [Extract Anyway]

It is there for all four texts, and always, not only where the dialog has no window behind it. It is in the same control as the text, followed by an empty line: `AdwAlertDialog::body`, the text of KDE's message box, `informativeText`, the prompt frame's body. No new widget.
Joining two finished paragraphs composes no sentence, and the realiser may do it. GNOME goes on setting the dialog's title too.

### 3. The plans

```rust
// each of the four; GNOME as the example
pub struct GnomeJobPlan { /* as it is */
    /// The button that goes on, if its job may ask. With its access key.
    pub go_on: Option<PlanLabel>,
}
pub struct GnomeGoAheadPlan { /* as it is */
    /// "{activity} “{archive}”", a paragraph above whichever text is said.
    pub about: PlanLabel,
}
```

- In the shared dialog the answer that goes on keeps its place, appearance and key. Its label is exactly `{go_on}`, and the realiser puts there, **whole, with its access key**, the `go_on` of the plan of the job's `operation`. It finds that as it finds `activity`.
- Which button Return presses, what Escape does and "Cancel" stay as `0036` has them.
- The resolver settles a clash of `go_on`'s access key with that of "Cancel", as for any two buttons of a dialog.
- The outline under `plans/` prints each operation's `go_on` beside its `activity`.

### 4. The question before quitting (macOS and Windows)

It is not to say "is still {activity} “{archive}”" with a small letter that nobody declared (`0002` D8.1).

| | One job | Several |
|---|---|---|
| Heading | "{app} still has an operation in progress." (Windows without the full stop) | as today |
| Text | `about` as in section 2, then as today: "What is not finished is lost if it quits now." | as today, without `about` |

`MacosQuitQuestionPlan` and `WindowsQuitQuestionPlan` gain `about: PlanLabel`, and their documentation loses the small letter. KDE's question is right as it is.
On Windows the `activity` in an `about` is shown without its ellipsis.

### 5. The three small ones

- **KDE's password for a whole document:** "“{archive}” is password protected. Please enter the password."
- **The icon of the button that goes on**, which only KDE shows: `arrow-right`, from the rule. It is what KDE gives its own "Continue", and it is true of every operation. Operations get no icon.
- **A row in doubt:** "This item is described in two different ways.", in all four rule tables. No declaration. The notice above the list already says it of the document in the app's own word (`ContentsInDoubtPart`).

### 6. What is checked

- **C12**, in each idiom crate. The texts about room need `{destination}`, `{needed}` and `{free}`, and no longer `{archive}`. The texts about folders are as today. `about` needs `{activity}` and `{archive}`. No heading or text of the question contains `{activity}`. The label of the answer that goes on is `{go_on}`. Each offered operation that is `MayAsk` has a `go_on` that says something, and no other has one.
- **A test in each idiom crate, over the herbarium's plan:** no label or message that is the *platform's* contains "archive" or "extract", in any capitals, once every `{…}` is taken out. This is what would have noticed.
  It replaces the brief against's check for the app's own `verb` and `activity`, which cannot see the fault in an app whose verb is another, such as the herbarium.
- The placeholders keep their names. Only authors of rules see `{archive}`.

### 7. If an app wants other words

- **On one platform:** the rule is data. `resolve_<p>` takes the `<P>IdiomRules`, and `job_questions` is public, so an app can pass a changed table. No arm is added to `<P>OverrideChange` yet (Deferred 1).
- **For one operation everywhere:** not possible, on purpose, until a case comes (Deferred 2).

### 8. Who builds it

One package, before M5.C and before M8.Mac-d and M8.Win-e. It touches the model, the store, the four plan modules and idiom crates, the realisers of GNOME and KDE, the archiver's definition, the gallery and the checked-in plans. The roadmap gives it its letter.
Done when: the tests of section 6 pass; the store has a test for a doubt that was not declared; on GNOME and KDE each of the four doubts was looked at, with a window and without; and the gallery's picture says "Lend Anyway" and nothing of extracting.

## Why

**Three things are said, and three parties know them.** That 1.6 GB do not fit into 900 MB is found by the engine and is the same fact whoever asked for it. Which job it is, the store knows, and every platform has words for that already. Only "Extract Anyway" depends on the operation.
The proposition gives the author all three because the third differs. `VISION.md`'s division is intent in the middle and idiom at the edge; a sentence about a disk is not the application's intent.

**The words that strangers get are the words that our users read.** Under (d2) the archiver's extraction would never show the library's own sentences, and they would be seen in a gallery on one platform and wherever an author forgot. The fault in this motion lived in a place just like that: the herbarium's plans had it for days.

**Omission must be loud, and cheap to repair.** The brief for makes the author choose too, which was its best improvement on the strawman. But `ThePlatforms` is the easy answer and gives "Continue Anyway", where all four guidelines prefer a specific verb. Here the only easy answer is one good label.

**Corrections stay possible.** These texts have been corrected twice in a day, both times over what the numbers mean (`0036` amendments 27 and 38). Whoever copies nine texts into a definition takes that burden on, and the library can no longer mend it. A fifth doubt costs one text in each rule table and nothing in any app.

**Does the archiver lose by it?** Something, and less than the proposition fears. The heading no longer names the act; the line below and the button do. In return it states the problem, which is what Apple asks of an alert's title and Microsoft of a confirmation of an unintended consequence. The dialog is a line or two taller.
The old words were a judge's in `0036`, with no second app in view, and not the owner's.

**The earlier rulings.** `0002` D7.1 stands: no author writes a prompt, only the name of an act. `0042` stands: nothing needs the bare verb, so it stays optional, and `Never` puts no unread text into the catalogue. `0030` refused a phrase for *each* operation where a derived heading would do. Here only those that can be asked about declare one, and nothing can derive it without composing.

**Why the composed endings stay.** "{activity} “{archive}” Has Failed" is composed as well, and will translate badly. But it is true of every operation, needs no small letter, and `0030` ruled it so that one cause has one name. Nothing in this motion shows it to be false.

## What was checked

2026-12-27.

| Claim | Found |
|---|---|
| Microsoft on confirmations | as both briefs say. Unintended consequences: "state the unintended consequence", with the exception for a question that implies it; "consider using the term anyway"; from a long-running task the title must "always use the command or feature to clearly identify the context". Written for Windows 7, and it says so ([Confirmations](https://learn.microsoft.com/windows/win32/uxguide/mess-confirm)) |
| Apple on alerts | "Write a title that clearly and succinctly describes the situation"; "Prefer verbs and verb phrases that relate directly to the alert text" ([Alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)) |
| KDE's box takes the button from the caller | yes; the default is `KStandardGuiItem::cont()` ([kmessagebox.h](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kmessagebox.h#L362)), "C&ontinue" with `arrow-right` ([kstandardguiitem.cpp](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kstandardguiitem.cpp#L283)) |
| KIO's full disk names no operation | yes: "There is not enough space on the disk to write %1." ([job_error.cpp](https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/core/job_error.cpp#L220)) |
| Files | mixed, as the brief against says: the heading names copying, the text under it does not ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-operations.c), 2905–2920). Its label for going on was not found in three more of its files |
| GNOME's guidelines | a confirmation is there, among other things, "to clarify which action will be taken" ([dialogs](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/patterns/feedback/dialogs.rst)). This speaks for the old heading; `about` and the button answer it |
| No word puzzles | KDE's guide has "This contact is now %1." as its bad example ([ki18n](https://invent.kde.org/frameworks/ki18n/-/blob/master/docs/programmers-guide.md)) |

**In the code** (read): the words in the four `standard.rs` are as the motion lists them. Each realiser knows the job's operation, and KDE's `in_words` finds `activity` by it. `JobPromptQuestion::GoAhead` is asked in the extract pipeline only. `Dismissed` to it ends the job with the refusal. `job_asks` already answers so for an unattended job. C12 demands `{archive}` in every text today. `job_questions` is public in all four rule structs.

**By experiment:** three `AdwAlertDialog`s in a small C program, run under `tools/headless-run --desktop gnome` and looked at: this ruling's text about bytes, a text about folders of the same build, and the brief for's neutral one. A line for the job above the text reads as intended.
With these short words the dialog was narrower and put its two buttons one above the other, as the archiver's does today; the longer neutral text had them side by side.

**Not checked:** the types were not compiled. Nothing was run on KDE, macOS or Windows. No one who speaks another language has read the sentences.

## What the losing side got right

- **The archiver's sentences read better than any neutral one.** "Extracting from “photos.zip” takes 1.6 GB" says in one line what now takes two. If the new dialog reads as cold or broken up, this is the first thing to go back to, and `ItsOwn(GoAheadDeclaration)` in `39-for.md` is worked out and was compiled.
- Two lines and a "This" have to be read together. A screen reader that reads only the heading and the button says "Not Enough Space, Extract Anyway", and not of what.
- An app may know something about its own operation that no rule can say. Here it cannot say it.
- No author should be able to forget, so the declaration is required. That is taken over, as are the test over the herbarium's words, KDE's icon and the finding about the small letter.
- "“{archive}” … folders that it does not list" still supposes a document with an index. The brief for's "in addition to its {entries} items" does not.

## Consequences for other areas

- **M5.C** must have the job of an opened entry carry `open-entry` as its operation, or it is asked "Extract Anyway".
- **M5.A, M5.D:** each new operation that is a job answers `doubts`. If adding to an archive is to ask about room, it is `MayAsk`, and the texts already fit.
- **`0036`:** the table of section 4 is read with the words above. The errors that a script gets ("Extracting this takes…") stay, under `0012`.
- **`0012` Deferred 1:** if `ManyUnlistedFolders` moves to an archive's half of the events, its rule and four texts move with it. Nothing else here changes.
- **M8:** both realisers fill `{go_on}` and put `about` above the text. Neither makes a small letter.
- **Any new rule text** passes the herbarium test, so a platform's rules cannot say "archive" again.

## Deferred / open

1. **An override arm for these words.** *Settled by* the first app that wants another sentence on one platform. It is then `Authored`, with a fragment that is the go-ahead node. *Until then:* a changed rule table.
2. **Whole sentences of an operation's own.** *Settled by* a real operation whose question is false or misleading in these words. An optional field can be added then without breaking a definition. *Until then:* none.
3. **The composed endings and headings of refusals.** *Settled by* the ruling on translation (`0002` Deferred 3). *Until then:* as they are.
4. **`about` in a language where a gerund before a name does not work.** *Settled by* the first translation. KDE's form, a label beside a value, is the likely remedy.

## Revisit if

- Somebody who sees the dialog cannot say which job is asking, or what "This" is.
- On macOS or Windows, once seen, the line above the text looks out of place in a system alert or the prompt frame.
- A fifth `JobDoubt` has no text that is true of every operation.
- Two operations of one app need different *sentences*, and not only different buttons.
- `JobDoubtNotDeclared` turns up in a log of a shipped app: then `Never` is being guessed.

## Amendments

### 2026-12-27: by M3.W, which built it

All of it is built: on GNOME and KDE to the screen, on macOS and Windows in the plans. 1 to 5 fill gaps; none departs from a ruling.

1. **Section 3, whose access key gives way.** That of `go_on`, on GNOME: "Cancel" is the same in every such question. On Windows "Cancel" has Esc and no letter, as in every prompt of ours, and on KDE it is KDE's own button, so in those two plans there is nothing to clash with. macOS has no access keys.
   *2026-12-27, corrected by the short second reading (M3.AB):* on KDE there is something to clash with. `KStandardGuiItem::cancel()` is "&Cancel" ([kstandardguiitem.cpp 6.33.0](https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/v6.33.0/src/kstandardguiitem.cpp#L157)), so its letter is C, and a wish for C passed the resolver by. `go_on` gives way on KDE too now, and the conformance check names a plan in which it does not. No label of ours had that letter. Whether KDE sorts two equal letters out by itself was not found out.
2. **Section 6, the test over the herbarium's words,** reads the words out of what `Debug` prints of the whole plan, so that a field that is added cannot be forgotten (`crates/diogenes-plan/tests/platform_words/`). The question before quitting is in no plan of KDE's or of Windows', since nothing there ends the process by the standard rules; its words are taken from the rule.
3. **Section 1, the gallery's `activity`** was "Lending Shells", which takes no name as its object: "Lending Shells “north shore.csv”". It is "Lending" now.
4. **Section 1, the herbarium:** adding and exporting may ask, opening and discarding never do. In the sketch whatever makes files may ask; deleting, renaming and testing never do.
5. **Section 2 on KDE.** An archive's name now stands in the text of a message box, which Qt reads as markup if it looks like that. The toolkit shows any such text as it is; a test holds it to that with a name of this kind (`crates/diogenes-realise-kde/tests/jobs.rs`).

### 2026-12-27: by 0057, as built by M3.Z

6. **Section 1:** `AsJob` has `act: PhraseKey` beside `activity`, required as that is: the same act as a bare verb, "Extract", with the document's name as its object.
7. **Point 5 of the table and "Why the composed endings stay":** composed and the platform's, as ruled. On GNOME they say first how the job ended: "Failed to {act} “{archive}”", "Finished {activity} “{archive}”", "Cancelled {activity} “{archive}”".
8. **Amendment 4, the herbarium and the sketch.** "Adding “flora.herb”" said of the herbarium what is done to its specimens. It is "Updating", with "Update"; in the sketch so are adding, deleting and renaming.

### 2026-12-27: by the short second reading at the end of M3

9. **Amendment 1 holds for GNOME, macOS and Windows, and was mistaken on KDE** (the line under it); mended and built. 2 to 8 hold. (Reader D.)

### 2026-12-27: by 0065 (built on 2027-01-02: roadmap M3.AL)

10. **Section 6, last bullet:** superseded by 0065. In this record `{archive}` is `{worked_on}`, `{entry}` is `{item}` and `{entries}` is `{item_count}`. No word that a person sees changed. The old text stands as history.
