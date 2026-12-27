# Motion 62, brief against the proposition

**Summary.** The proposition is right that `{archive}` is wrong, and right to act before M8. But it gives the value the name of a *different* value: the plans already define `{document}` as what an open document's window is called, and define `{archive}` as what a job worked on, which need not be open, need not still be open, and on macOS need not be spelt the same. Rename now, in one commit, but to **`{worked_on}`**, keep `{document}` for the window's document, call the number `{item_count}`, and hold each text to the arguments of **its own slot**, because one list of legal names cannot see a legal name in the wrong place.

*Checked 2026-12-27 at `b5f0b58`. The code was read, not run, except the sketch below, which was compiled. "Would" marks what follows from reading: the macOS and Windows realisers do not exist yet.*

## What the proposition gets right

- `{archive}` tells the author of a rule something untrue in the gallery. `0051` section 6 was a passing remark; it should be amended.
- **Now.** Two realisers instead of four, no catalogue, no outside user, no alias. I do not argue for waiting or for (d).
- The store's fields can wait for its split. `JobWork::archive` is already documented as "What it works on".
- A checked list of placeholders is needed. I ask for a stronger one.

## 1. These are two values, and the plans say so

The motion says that "one value has two names already". That is true of one label, GNOME's fact sheet (`idiom-gnome/src/standard.rs:252`). It is not true of the rest. The documentation of the plan types:

| Where | Says |
|---|---|
| `diogenes-plan/src/gnome.rs:1522` | "`{archive}` is what the job worked on, **since the dialog may be over another window than that archive's**" |
| `macos.rs:1266`, `windows.rs:1295` | the same: "since the window [frame] may have rows of several jobs" |
| `macos.rs:490` | "`{document}` in it is **what the document's own window is called**" |
| `windows.rs:418` | "`{document}` in it is what the caption of the document's own frame begins with" |

The store keeps them apart too: `StoreJobState` has `document: Option<DocumentId>` ("may have been closed since. `None`: it never had one") beside `archive: DocumentLocation` ("What it works on, as it was called when the job began"). `0044` and `0027` are the rulings behind that.

So the proposition does not remove a second name for one value. It puts one name on two values. `CLAUDE.md`: "Do not collapse channels that carry meaning."

The motion concedes that `{document}` "is not quite true either". A rename whose only purpose is truth should not touch over fifty files to arrive at the next untrue word.

## 2. Where it goes wrong

**A. Windows, M8.Win-e/f: an archive that is not open.** `0044` lets "Extract" be done to files from the file manager, and no document is made. The job ends, and the rule says "{activity} “{document}” has finished". Whoever writes the Windows realiser meets the same word in "{document} Properties", where it is properly filled from `view.location(id)`. Doing the same here means `state.document`, which is `None`. `fill` leaves an unfilled name standing, so the person reads "Extracting “{document}” has finished". The same happens when the window was closed during the job (`0027`): the id is there, and `StoreView::location` returns `None` for it.
It passes every test that has the archive open. The name invites the mistake; `{worked_on}` points at the field documented in those words.

**B. macOS, M8.Mac: an open archive whose extension is hidden.** `{document}` is there "what the document's own window is called", which is `NSDocument.displayName`: "the name of the document as displayed in the title bars", which "also takes into account whether the document's filename extension should be hidden" ([Apple](https://developer.apple.com/documentation/appkit/nsdocument/displayname)). So "{document} Info" is "photos Info".
A job has no `NSDocument` to ask; it has a location. With one placeholder for both, its table entry must be either "what the window is called", which a job on an unopened file cannot supply, or "the name of the file", which makes the Info window disagree with the window it is about. With two names, each has one true definition. (Whether a job's sentence should *also* hide the extension is a fair question for M8.Mac-d. It can only be asked while the two have names.)

**C. GNOME, today: `{items}` already means something else.** The proposition cites `CollectionDeclaration::item`. That is a `NounPhrase`, "What a user calls one item, and several". `idiom-gnome/src/resolve/window.rs:305` fills `format!("Search {items}")` with that noun: "Search Shells" in the gallery. The proposed rule text is "{items} items from “{document}” make {folders} folders", where `{items}` is a **number**. The two stand in the same crate. An author who copies the table (`0051` section 7) and knows the first will improve the second to "{items} from “…” make 380 folders", and a person reads "2 from “north shore.csv” make 380 folders". Every name in it is legal, so the one list passes it.

## 3. One list of names does not catch the faults that occur

The proposition's table is "what may stand in braces, with what each is filled with". That catches `{archve}`. It does not catch a real name in a slot where nobody fills it, and that fault is imminent. `0060` section 4 makes the refusal's `line` take `{name}`, since a refusal may be about a setting, while the heading `one` beside it keeps the other name. If one of four tables keeps "“{document}”: {message}", both names are on the list, conformance's global check is satisfied, and an administrator-locked setting is reported as "“{document}”: This setting is managed by your organization."

Today's conformance half-knows this. `c16_…` and the go-ahead check carry, per text, the arguments it *needs* (`idiom-gnome/src/conformance.rs:464,468,685`), written out in each of four crates, with nothing on what a text *may not* have. The knowledge belongs to the slot, and should be written once.

## The alternative

### Names

| Now | Becomes | Is |
|---|---|---|
| `{archive}`, of a job or of what a refusal's heading is about | **`{worked_on}`** | the name of what an operation works on, or was to; open or not |
| `{archive}`, GNOME's fact sheet (`:252`) | `{document}` | the open document, as on the three others |
| `{archive}`, in a refusal's `line` | `{name}` | as `0060` ruled; the same commit can do it |
| `{document}` | stays | what the open document's window is called |
| `{entry}` | `{item}` | the one item a question is about; the job model calls it `JobItemLabel` |
| `{entries}` | **`{item_count}`** | how many: a number, not the app's noun |

"Failed to {act} “{worked_on}”" can be read by an author without a table. It fits the archiver, the gallery and an operation on a file nobody opened. `{subject}` was considered and rejected: `OperationSubject` is what a *request* names, and may be many files.

One neighbour: KDE's resolver has a private function `worked_on` (`resolve.rs:510`), which yields the *word* for the thing's kind, for a label. It concerns the same thing, but becomes `word_for_what_is_worked_on`, so that the name has one meaning.

### Types, in `diogenes-plan/src/argument.rs`

```rust
/// What may stand in braces in a rule's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanArgument {
    /// The name of what an operation works on, or was to. It need not be open, and may
    /// have been closed since: fill it from the job or the refusal, never from a window.
    WorkedOn,
    /// What the window of an open document calls it.
    Document,
    Item,
    /// A number, in the platform's format. Not the app's word for its items.
    ItemCount,
    Name, Act, Activity, Message, /* … the rest of the motion's table */
}
impl PlanArgument {
    pub const ALL: &'static [Self];
    pub const fn in_braces(self) -> &'static str;   // "worked_on"
    pub fn named(name: &str) -> Option<Self>;
}

/// One text of a plan, and what whoever shows it has to put in.
#[derive(Debug, Clone, Copy)]
pub struct PlanTextSlot {
    pub what: &'static str,
    /// The text is wrong without these.
    pub needs: &'static [PlanArgument],
    /// The realiser has these as well; a platform's words may use them.
    pub may_have: &'static [PlanArgument],
}

pub const JOB_FAILED: PlanTextSlot = PlanTextSlot {
    what: "the title of a job that failed",
    needs: &[PlanArgument::WorkedOn],
    may_have: &[PlanArgument::Act, PlanArgument::Activity],
};

#[derive(Debug, PartialEq, Eq)]
pub enum PlanArgumentProblem { Unknown(String), NotFilledHere(PlanArgument), Missing(PlanArgument) }
impl PlanTextSlot {
    pub fn problems_of(&self, text: &str) -> Vec<PlanArgumentProblem>;
}
```

I compiled a cut-down version and gave `JOB_FAILED` three texts:

```
Failed to {act} “{worked_on}”: []
Failed to {act} “{document}”:  [NotFilledHere(Document), Missing(WorkedOn)]
Failed to {act} “{archve}”:    [Unknown("archve"), Missing(WorkedOn)]
```

The second line is the one a list of names cannot produce.

**Who uses it.** Conformance in the four idiom crates replaces its string literals with the slots; checks that are truly one platform's (GNOME's "begins differently") stay. The realisers' `fill` takes `PlanArgument` in place of `&str`, so a renamed or misspelt argument in Rust does not compile. The rule texts remain plain strings: they are what an author reads and copies, and the plan's baked form does not change.

**What it does not do.** It does not prove that a realiser supplies everything in `may_have`. One test per realiser, filling each slot it shows and looking for a leftover `{`, does. Nor does it supply a name where there is none (an archive inside another): that needs a nameless text, as `0059` has for KDE's titles.

### The motion's other points

- **Rust names in the store:** they wait, as proposed.
- **Rust names in the plan:** the proposition forgets that `ExtractAfterDrop`, `ExtractOnFirstRequest` and `ExtractOnPaste` are not the store's but `diogenes-plan`'s. No split of the store will ever reach them. They become `MakeAfterDrop`, `MakeOnFirstRequest`, `MakeOnPaste` now: nine occurrences in four files. `DiogenesMacosArchiveWindowController` becomes `DiogenesMacosDocumentWindowController`; it is used for `DocumentWindows`, and nothing looks it up by name.
- **Statements of rules** should not say "archive" either, since `--explain` prints them for any app. That is an edit of prose and can follow; it needs no list.
- **Amendment**, under `0051` section 6, and one line each under `0030`, `0052`, `0057` and `0059`: "`{archive}` in this record is `{worked_on}` since …, and `{name}` in a refusal's `line` (`0060`); the words are unchanged." `0059` is missing from the proposition's list, though it asks to be "renamed with them". With `{document}` the note would send a reader to a word that means something else in the same plans.

## Against my own side

- **It costs more.** The files of the rename are the same, since every one of them is touched anyway. The slots are extra: a new module and an edit of four conformance files. If the judge wants the rename alone at once, the *names* should be ruled as above and the slots follow before M8.Mac-d and M8.Win-e, which first fill most of these texts.
- **`{worked_on}` is no noun**, and `{document}` is friendlier. But Microsoft asks that "the part of speech and meaning of each placeholder" be documented ([externalize resources](https://learn.microsoft.com/globalization/internationalization/externalize-resources#provide-context-for-localizable-resources)). The meaning of `{document}` could not be documented in one true sentence. That of `{worked_on}` can, and its doc comment is that sentence.
- **Today's two realisers fill `{archive}` from the job**, and would go on doing so under the proposition. Scenarios A and B are about the two that are not written, which is the reason the motion gives for ruling now.
- `{folders}` is also a number without `_count`. It has no declared noun to be confused with, so I leave it.

## What to rule

1. Rename now, before M8, in one commit, without an alias.
2. `{worked_on}`, `{document}`, `{item}`, `{item_count}`, and `{name}` where `0060` says so.
3. Arguments are typed, and each text is held to its slot, not to a list of all names.
4. The plan's own `Extract…` policies and the Objective-C class go with it; the store's fields wait.
