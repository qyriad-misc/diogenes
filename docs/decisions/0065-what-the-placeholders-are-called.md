# Decision 0065: What a job works on is `{worked_on}`, an open document is `{document}`, and each text says which arguments it takes

## Status

Decided 2026-12-27; litigated (motion 62; briefs `briefs/62-for.md`, `briefs/62-against.md`). A synthesis, nearer to the brief against: its names, and its check by *slot*. From the brief for: the word "arguments", the sentence for authors and translators, statements of rules and the plan's Rust names in the same package, and that the store's names are right and not a debt.
Amends `0051` section 6, last bullet. Applies `0060` section 4 item 2 to one label. Built on 2027-01-02 (M3.AL): "Amendments", 2 to 11.

| The motion asks | Ruling |
|---|---|
| 1. (a) to (d) | rename now, without an alias: one package after M3.AK and before M8.Both-f |
| 2. The name | `{worked_on}`. `{document}` keeps its meaning |
| 3. `{entry}`, `{entries}` | `{item}`, `{item_count}` |
| 4. Rust names | those of the plans and realisers go now (section 4). Those of the store stay |
| 5. Statements of rules | say "document"; `0051`'s test reads them too (section 5) |
| 6. One list? | a list, and for each text which of them it takes (sections 2 and 3) |
| 7. Amendments | section 7 |

## Decision

### 1. The names

> **An argument is named for where its value comes from. Two values that can differ have two names, also on a platform where they happen to be equal.**

| Now | Becomes | Is |
|---|---|---|
| `{archive}`, of a job, and in the heading of a refusal | **`{worked_on}`** | the name of what an operation works on, or was to. It need not be open, and may have been closed since. Filled from the job or the refusal, never from a window |
| `{archive}`, GNOME's `fact_sheet_subtitle` | **`{document}`** | what the open document is called where its window says it. As on the three others, and in `0061`'s "Elsewhere in “{document}”" |
| `{archive}`, in the `line` of the four **refusals** plans | **`{name}`** | `0060` section 4 item 2: it may be a setting |
| `{archive}`, in the `line` of KDE's **`job_endings`** | `{worked_on}` | it is about a job. Not the same `line` |
| `{entry}` | **`{item}`** | the name of the one item that a question is about |
| `{entries}` | **`{item_count}`** | a number. Not the app's noun for its items |

Everything else keeps its name, `{folders}` included. No word that a person sees changes.
`0059`'s labels are "Could Not {act} {worked_on}", "Unfinished Files from {worked_on}", "Details for {worked_on}". If M3.AH has built them with `{archive}`, they go with the rest.

### 2. The types, in `crates/diogenes-plan/src/argument.rs`

```rust
/// A value that exists only at run time. A platform's words have its name in braces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanArgument {
    /// The name of what an operation works on, or was to. It need not be open, and may have been
    /// closed since: fill it from the job or the refusal, never from a window.
    WorkedOn,
    /// What an open document is called where its window says it.
    Document,
    /// The name of the one item that a question is about.
    Item,
    /// How many items: a number as the platform writes it, not the app's word for them.
    ItemCount,
    /// … and one for each other name in the four rule tables (28 with `Because`, which 0060 takes out)
}

impl PlanArgument {
    pub const ALL: &'static [Self];
    /// Without braces: "worked_on".
    pub const fn name(self) -> &'static str;
    pub fn named(name: &str) -> Option<Self>;
    /// For authors of rules, and the note to a translator: part of speech and meaning.
    pub const fn filled_with(self) -> &'static str;
    /// Whether it is an amount. `verify` lets nothing else stand in its place.
    pub const fn is_an_amount(self) -> bool;
}

/// One place for words in a plan, and what whoever shows them puts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanTextSlot {
    /// "the title of a job that failed"
    pub what: &'static str,
    /// The text is wrong without these.
    pub needs: &'static [PlanArgument],
    /// The realiser has these as well, and the words may use them.
    pub may_have: &'static [PlanArgument],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanArgumentProblem { Unknown(String), NotFilledHere(PlanArgument), Missing(PlanArgument) }

impl PlanTextSlot {
    /// Nothing is put into it.
    pub const WORDS_ONLY: Self;
    pub fn problems_of(&self, text: &str) -> Vec<PlanArgumentProblem>;
}

/// The labels, or the messages, of a plan, each with its slot.
#[derive(Debug)]
pub struct PlanSaid<'a, T> { /* Vec<(&'a T, &'static PlanTextSlot)> */ }
impl<'a, T> PlanSaid<'a, T> {
    /// As `WORDS_ONLY`: a text whose slot was forgotten fails as soon as it has an argument.
    pub fn push(&mut self, said: &'a T);
    pub fn extend(&mut self, said: impl IntoIterator<Item = &'a T>);
    pub fn with(&mut self, slot: &'static PlanTextSlot, said: impl IntoIterator<Item = &'a T>);
}
```

- **Slots that mean the same on several platforms** (a job's title, a doubt about folders, a lack of room, "how many more") are constants in `argument.rs`. One that only one platform has is in that idiom crate's `undeclared.rs`.
- Rule texts and baked plans stay plain strings. Slots are not in a plan.

### 3. Who uses them

1. **Conformance, new check C21**, in each idiom crate: *every text of the platform's own takes the arguments of its slot, all that it needs and no other.* It goes over the walk that `undeclared.rs` has already, which now collects `PlanSaid`. The message names the slot, the text, and what is wrong:
   *"the title of a job that failed says “Failed to {act} “{document}””: nobody fills `{document}` there; it may have `{worked_on}`, `{act}`, `{activity}`"*, and *"… `{jbo}` is no argument: a person would see the braces"*.
2. **The lists of string literals go** from C12, C16 and the platform's own checks (KDE's `clauses_of` too) where they say only "this text needs that argument". What says more stays: `{activity}` not in a question, one item without its number, how an ending begins, one cause with one name. A test that expected `C12`, `C16` or `GNOME` for a missing argument alone expects `C21`.
3. **`fill` in both realisers takes `PlanArgument`** and no longer `&str`. A name in braces that is none of them stays as it is, as now.
4. **One test in each realiser** for each function that fills: every slot that it serves, with a text of all its `needs` and `may_have`, has no `{` left over. This holds the realiser to the slot; C21 holds the words to it. (Where the value has no name to show, an archive inside another, today's behaviour stays.)
5. **`verify`**: `NUMBERS` in `xtask/src/verify/against_plan.rs` becomes `is_an_amount`. Renaming `{entries}` without that would make its check *weaker without a word*, since an unknown name may stand for anything. The eight `replace("{archive}", …)` there, and those of the other two, use `name()`.
6. **The app's own words are not checked**, declared phrases and messages alike. Nobody fills an argument in one today (Deferred 1).

### 4. Rust names

| Now | Becomes |
|---|---|
| `GnomeDragOutPolicy::{ExtractAfterDrop, ExtractOnFirstRequest}` | `MakeAfterDrop`, `MakeOnFirstRequest` |
| `GnomeCopyOutPolicy::ExtractOnPaste` | `MakeOnPaste` |
| `"DiogenesMacosArchiveWindowController"` (and `MacosArchiveWindowController`, not written yet) | `DiogenesMacosDocumentWindowController`, `MacosDocumentWindowController` |
| `KdeJobPasswordPlan::prompt_for_archive`, the rule's `for_archive` | `prompt_for_the_whole`, `for_the_whole` |
| `KdeTitleOfAnArchive` (`0059`) | `KdeTitleOfWorkedOn` |
| KDE's `about_an_archive(line, archive, message)` | `about_a_thing(line, (PlanArgument, &str), message)`: it fills the `line` of a job, `WorkedOn`, and that of a refusal, `Name` |
| KDE's resolver, `worked_on()`, which gives the *noun* of a kind | `noun_for_worked_on()` |

**Stay:** `KdeNameTakenSource::InTheArchive` (it says "every kind of document of the app is an archive"), and in the store `JobWork::archive` and `StoreJobState::archive`. By `0052` the store is that of an app whose collection is an archive's listing, so there the word is true. Each of the two fields gets: "In a plan's words this is `{worked_on}`." If `0052` Deferred 2 splits the store, that ruling names them.
The example `{archive}` in the documentation of `PhraseDeclaration` and `render_label` becomes `{document}`.

### 5. Statements of rules

A *statement* says "document" where it means the document of any app, because `--explain` prints it for any app: "because its document was not read to its end", "folders … that its document does not list", "about which the document says two things". What a rule *cites*, a source or what File Roller and Ark do, stays as it is.
`0051`'s test over the herbarium also reads the `statement` of each rule in the four tables, for "archive" and "extract". One that is about another app by name is listed in the test with its reason.

### 6. The package

**M3.AL Arguments by their names** (M). After M3.AF to AK, because each of them writes in the same files. Before M8.Both-f, Both-g, Mac-a and Win-a. Two commits, so that the second can be read:

1. sections 1, 4 and 5, with the plans under `plans/` and the baked test plans written anew by their own commands, both realisers and `verify`;
2. sections 2 and 3.

**The rename is not one substitution.** `{archive}` becomes three names, and `{entries}` is also a Rust capture in a `format!` (`idiom-gnome/src/conformance.rs:581`).

**Done when**
- no rule table, plan, realiser or `verify` has `{archive}`, `{entry}` or `{entries}` as an argument;
- in each idiom crate a test breaks a plan three ways, and C21 names each: a misspelt name, a real name in the wrong place *beside* the right one, a needed one left out;
- `cargo xtask plan --check` passes, and `git diff` of `plans/` shows names in braces, the class, the policies and the statements, and nothing else;
- `verify` passes on GNOME and KDE, archiver and gallery, with no change in what is on the screen.

### 7. Amendments, one dated line each, appended

- **`0051`** section 6, last bullet: "Superseded by 0065. In this record `{archive}` is `{worked_on}`, `{entry}` is `{item}` and `{entries}` is `{item_count}`. No word that a person sees changed."
- **`0057`, `0058`, `0059`**: "`{archive}` in this record is `{worked_on}` since 0065." `0059` also: "`KdeTitleOfAnArchive` is `KdeTitleOfWorkedOn`."
- **`0030`**: "Since 0065 `{archive}` in this record is `{worked_on}` in a heading and `{name}` in `line`."
- **`0060`** section 4 item 2: "Built by M3.AL. It amends 0051 section 6, which 0065 supersedes."
- **`0006`**: the class's new name. **`0010`** D5: the policies' new names. **`0002`** D10.4 gains C21.
- **`0052`**: none; it is upheld. Older records that have a name once in passing (`0015`, `0033`, `0036`, `0039`) get none.

## Why

**Why rename at all.** `0051` said "Only authors of rules see `{archive}`". That is so, and authors of rules are whom the library is for: `0051` section 7 sends an app that wants other words to a copy of the table. In the gallery the name tells them something false. It could not have stood anyway: `0060` renames it in one label, and `0061` puts `{document}` into GNOME's plan beside `{archive}`.

**Why now.** Two realisers fill these names, and four will. There is no catalogue. An alias would serve nobody, since rules, plans, realisers and `verify` change in one commit.

**Why not `{document}`.** The brief for has the model on its side: `DocumentOrFiles` is "open or not", and the location's type is `DocumentLocation`. But the plans use `{document}` for something narrower, "what the document's own window is called", and the values part company:

- `StoreJobState` keeps `document` ("may have been closed since. `None`: it never had one") beside `archive`, which is there "for a sentence that has to name it when there is no document any more". `StoreView::location` gives nothing for a document that is closed. Whoever reads `Document` in a job's sentence and takes it from the window is right until the first job without one.
- On macOS an open document is called by `NSDocument.displayName`, which leaves out a hidden extension. A job has a path.
- By `0066` one call can have both an open document and another path by which it was named.

One name with "open or not" beside it is a definition for two sources, and each realiser would have to remember which it is in. `CLAUDE.md`: "Do not collapse channels that carry meaning."

**Why `{item_count}`.** `{item}` is a name. Beside it, `{items}` reads as several names, as KDE's `{jobs}` is. "{items} items" also stutters. `{folders}` has the same weakness and stays: neither side asked for it, and C21 catches `{folder}` in its place.

**Why slots and not only a list.** A list catches `{jbo}`. It passes a real name where nobody fills it, and with `{worked_on}`, `{document}` and `{name}` close together that is the likelier slip. The knowledge exists already, as string literals in four conformance files, but only for the texts that somebody thought of, and only as "needs". The cost turned out small, because a text without a slot is words only: just the texts with arguments are touched.

## What was checked

**In the code at `b5f0b58`** (read): the documentation quoted above; that both realisers fill a job's name from `job.archive` and a fact sheet's from `view.location(document)`; that `about_an_archive` serves both `line`s; that `against_plan.rs` has `entries` in `NUMBERS` and treats an unlisted name as "may be anything". `{archive}`: 414 times in 54 files, as the motion says.

**In a clone** (run: the tests of `diogenes-plan` and the four idiom crates; realisers and `verify` were not built):

- The rename changes 36 files and about 356 lines. The compiler found the Rust capture. Existing checks found GNOME's fact sheet left behind, and KDE's `job_endings.line` renamed by mistake to `{name}`.
- With both put right, what still failed besides the baked plans was tests with an old name written out.
- **Slots for GNOME's whole plan**, as a sketch: 147 texts, of which 44 have arguments, in 24 slots. The herbarium's plan has no problem. Then:

| Changed to | Today's checks | Slots |
|---|---|---|
| toast "{activity} “{worked_on}” in {document}" | silent | `NotFilledHere(Document)` |
| waiting line "{jbo}: waiting" | silent | `Unknown("jbo")`, `Missing(Job)` |
| the heading for anything else, "Not Done: {name}" | silent | `NotFilledHere(Name)` |
| refusal's heading "Failed to {act} “{name}”" | C16, twice | the same fault, `NotFilledHere(Name)`, `Missing(WorkedOn)` |

- Seven tests of GNOME's then failed. They expect one property for one fault, and now the new check speaks beside the old one. Hence section 3 item 2.

The patch is `/tmp/claude-0/s/696068242576/scratchpad/litigation/62judge-slots.patch`; it is a sketch, and its slots have no proper words.

**Sources**
- `displayName` "takes into account whether the document's filename extension should be hidden": [Apple](https://developer.apple.com/documentation/appkit/nsdocument/displayname).
- For a path that is not open there is [`FileManager.displayName(atPath:)`](https://developer.apple.com/documentation/foundation/filemanager/displayname(atpath:)), which may leave out the extension too, and gives back the path itself if nothing is there.
- "it's important to document the part of speech and meaning of each placeholder": [Microsoft](https://learn.microsoft.com/globalization/internationalization/externalize-resources#provide-context-for-localizable-resources).

**Where the briefs were wrong**
- *Against:* "`{items}` already means something else" on GNOME. `format!("Search {items}")` is a Rust capture. No rule and no plan has it; the plan has "Search Shells". The case for `{item_count}` rests on the other reasons.
- *Against:* a job on macOS "cannot supply" the name without its extension. `FileManager` can, while the file is there. The two sources stay two.
- *Against:* that a refusal's `line` with the wrong name would pass. `0060` has C16 demand `{name}` there. What passes is a wrong name *beside* the right one, or in a text for which nothing is demanded.
- *For:* that `0044` "settles it the other way". `0044` also says "no document is made", and `OperationTarget::Document` is "An *open* document of this kind".
- *For:* that three substitutions do it. `{archive}` has three successors.
- *Both* missed `NUMBERS`, the second `line` on KDE, and the plan's `prompt_for_archive`.

## What the losing side got right

- **`{document}` is a noun and the friendlier word**, the model's own for "a thing of a declared kind", and what `0051` amendment 6 calls the object of an `act`. If authors stumble over `{worked_on}`, this is the first thing to reopen.
- **Today both realisers fill both values from the same function**, so that on GNOME and KDE the difference is one of source and not of text. The case for two names rests mostly on two realisers that are not written.
- **The store's names are true where they stand.** That answers "what if the split never comes": nothing is left half done.
- **Statements belong in the same package**, and not "can follow": they are what `--explain` says to the same reader.
- **A list with its sentences is worth having for itself**; `filled_with` is kept for that.

## Consequences for other areas

- **M3.AF to AK** use the names that are there. Exception: `0061`'s "Elsewhere in “{document}”" is right as it is.
- **M8.Both-g** finds `{name}` in the refusals' `line` already. Its "Not settled" in `docs/roadmap.md` goes. Its new messages get slots; `{because}` leaves the enum with the last text that has it.
- **M8.Mac and M8.Win** write `fill` with `PlanArgument` from the first line, with the test of section 3 item 4. `Document` is `displayName` on macOS; `WorkedOn` comes from the job's location.
- **Any new plan text with an argument** needs a slot, or C21 fails.
- **`0060`'s `told!`** is another thing: its values have names of their own, checked by the compiler. They are no `PlanArgument`s.
- **The translation design (`0002` Deferred 3)** gets `filled_with`, and the slot's `what`, as the note for a translator.

## Deferred / open

1. **Arguments in the app's own words.** `PhraseDeclaration`'s documentation promises them and nothing fills one. *Settled by* the first app that declares one (the sketch in `diogenes-ui-model/tests` has "{archive} can be read but not changed."). *Until then:* unchecked, and it would show its braces.
2. **Whether a job's sentence on macOS hides the extension as the window does.** *Settled by* M8.Mac-d, by a look at a file whose extension is hidden, open and not open. *Until then:* the file's whole name, as on the others.
3. **What a job's texts say of something that has no name to show** (inside another archive): GNOME leaves the braces, KDE an empty name, `0059` has a nameless title. *Settled by* the first job that can be started on one. *Until then:* as built.
4. **What the store's two fields are called after a split.** *Settled by* `0052` Deferred 2.

## Revisit if

- On all four platforms, once built, `{worked_on}` and `{document}` are filled by the same function from the same source: then they are one, and it is `{document}`.
- An author of a rule asks what `{worked_on}` is, or uses `{document}` for it repeatedly and C21 has to say so.
- Slots are filled in by copying whatever makes C21 quiet, and a person still sees braces: then the slot belongs in the plan's type, so that a realiser cannot fill one text with another's arguments.
- A second kind of text is given arguments (Deferred 1) and the enum does not fit it.

## Amendments

Nothing above this heading was changed.

### 2026-12-31: by 0068 (whose name a job says is built by M4.L on 2027-01-01; what the placeholder is called is M3.AL's, and not built)

1. **Section 1, the row of `{worked_on}`,** says whose name it is where a document is open by one path and was named by another: "It is the name of the path that the request named, and the document's own if it named none (0066, `named`; 0068). So is `{name}` in the `line` of a refusal that is about a file. `{document}` is the document's own. The two may differ in one window."

### 2027-01-02: built by M3.AL

Amendments 2 to 5 fill a gap in the text above. 6 and 7 depart from it. 8 to 11 say what came of it.

2. **This fills a gap. Section 2, "one for each other name":** there are 32, with those of the packages that came after this record: `{more_files}`, `{files}` and `{total}` of a folder that a search shows in part (0061, 0074), `{parts}` and `{number}` of a name that is spelled out (0071), and `{seconds}`. A name that two kinds of text have and that is filled alike is one argument: `{total}` is of a job's bytes and of a folder's files, and `{count}` of whatever its sentence counts. `{because}` is still there, in GNOME's banner over settings that cannot be changed.
3. **This fills a gap. Section 2, `is_an_amount`:** `{item_count}`, `{count}`, `{done}`, `{total}`, `{files}`, `{more_files}`, `{folders}`, `{needed}`, `{free}`, `{size}`, `{percent}` and `{seconds}` are amounts. `{number}` is none: it is the code of a character, "U+202E". Nor is `{modified}`, a date. `verify` lets an amount begin with a digit alone, as before, and `{more_files}` with its sign: a plus, before or after which the locale may put a mark of direction (U+061C, U+200E, U+200F: `docs/research/kde-idiom-rules.md`), and then a digit of any script. Until now `{more_files}` was in no list, so that anything would have passed for it.
4. **This fills a gap. Section 2, `may_have`:** it is what the realiser has at hand where the text is shown. So it is also there where the words may not use it for a reason that another check gives: `{activity}` in the question whether to go ahead, `{count}` in a sentence about one item, `{go_on}` on its button. Without that, one fault would be told twice, and the second time with a reason that is not true ("nobody fills it there"). What a realiser does not have is not in the slot, whatever a check says of it: in the title of a KDE box about a job that has ended nobody fills `{activity}` or `{act}`, and C21 says so in place of two checks of KDE's.
5. **This fills a gap. Section 3 item 1, what is no slot's fault:** a text without a word is for the check that nothing is without words, and a text that the plan leaves out (`None`) for C12, which asks for those of the questions that a job puts. C21 passes over both. A brace that is never closed is an unknown argument.
6. **This departs from section 2, the place of the slots.** "One that only one platform has is in that idiom crate's `undeclared.rs`" cannot be held together with section 3 item 4: the test in a realiser needs the slot, and a realiser may depend on no idiom crate (0001 D4.4, `realiser-decides-nothing`). So all of them are constants of `PlanTextSlot` in `crates/diogenes-plan/src/argument/slots.rs`, and the name of one that only one platform has begins with that platform's. Which text has which slot is said in `undeclared.rs`, as ruled.
7. **This departs from section 3 items 3 and 6, and from Deferred 1, which are wrong: both realisers do fill arguments in the app's own words.** A question that an app declares comes with `PhraseArguments`, and the gallery has one on the screen ("One shell leaves this cabinet for {partner}"). There the names are the app's. So each realiser has two functions: `fill`, which takes `PlanArgument`, for a plan's words, and `fill_by_name` for a declared question's. The archiver fills those of its facts itself, in its core. That such words are not checked stays so. And where an app's override puts a declared phrase in the place of a platform's text, nobody asks any more whether it has what the slot needs: C12 and C16 did, since they read both alike. No app of ours has such a phrase. Its slot is known in the walk, so a check could be written when one has.
8. **The three checks of KDE's from 0061 amendment 26 and 0074 section 2.** That the sentence about a folder shown in part has `{files}` and `{total}`, and that of one file too, is C21's since now (`FOLDER_SHOWN_IN_PART`), on macOS as well. That the cell says it by `{more_files}` *or* by the other two stays KDE's own: a slot cannot say "one of". The cell's slot needs nothing and may have the three, so that the two do not speak of the same fault.
9. **Section 3 item 2.** These went to C21 whole: the lists in C12 and C16, the checks of a spelled-out name on all four, of GNOME's subtitle and headings, of KDE's titles and `line`, and "only the second is to say how many" as far as it was about the second. What stays beside it: no `{activity}` in a question; the sentence of one without its number; "some" and "perhaps some" told apart; how the title of an ending begins; one cause with one name; the button that says `{go_on}` and nothing else; that a question has a heading and a text at all.
10. **The walk left out a text.** C21 goes over what `undeclared.rs` collects, and a text that is not collected is checked by nothing. A test in each idiom crate now compares the walk with what `Debug` prints of the plan. It found one at once: the `description` of a KDE action ("Close this window").
11. **Section 6, "the statements" in the diff of `plans/`:** there are none. A plan names its rule, and `--explain` prints what the rule states. Nor are the three policies in any plan of an app yet, for none has a drag or a clipboard. The diff, 92 lines for 92, has names in braces, the class, and two names of Rust: `prompt_for_the_whole` and `KdeTitleOfWorkedOn`.
