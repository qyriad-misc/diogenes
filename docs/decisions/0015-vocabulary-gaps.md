# Decision 0015: Gaps in the vocabulary — messages beside phrases, settings through automation, counts and ratios, and what "not offered" means for whatever refers to it

## Status

Decided 2026-12-25. **Ruled by a single neutral judge, without advocates**: the five items
are gaps found while implementing ruling 0002 (work package M0.2a), each too small for
motion, briefs and judgement. The same person reviewed the implementation and applied the
rulings to it, so nobody has yet argued against them. A later reader who disagrees with
one should find it cheap to reopen.

0001, 0002, 0003, 0006, 0011 and 0013 bind. What needs a real design decision was not
decided; it is under "Deferred / open".

## Decision

Types are in `diogenes-ui-model` and carry the conventions of 0002 "Decision".

### D1. A const-evaluation failure does name the offending id

0002 D10.5 says "a const panic cannot compose a message". It cannot *format* one. It can
print a string that a `const fn` has assembled, and `assert_well_formed` does: the compile
error is the same text as `DefinitionProblem`'s `Display`, ids and numbers included.

`AppDefinition::problems()` stays, for a different reason than the one recorded: a compile
error stops at the first problem, and an author with five should learn of five.

### D2. A phrase is what something is called; a message is what the user is told

```rust
pub struct MessageKey(pub &'static str);          // a wire-id family of its own
pub struct MessageDeclaration {
    pub key: MessageKey,
    pub text: &'static str,                        // whole sentences, the last one closed
    pub note: &'static str,                        // for translators
    pub offered_on: PlatformSet,
}
// AppDefinition gains   pub messages: &'static [MessageDeclaration],
```

1. These become messages: `QuestionDeclaration::body`, `PlaceholderPart::explanation`,
   `SettingDeclaration::explanation` (each `Option<MessageKey>`) and
   `NoticePart::message` (`MessageKey`). Every other `PhraseKey` stays one.
2. **A message is written as running text**: sentence capitalisation, all its punctuation,
   ending in `.`, `!` or `?` (well-formedness). It has one casing, because no platform sets
   a sentence in title case, and no access key, because nothing is invoked by it.
3. **A plan may leave out the final full stop, and may never add one.** GNOME's rule leaves
   it out of a message of one sentence; macOS, Windows and KDE keep it. Whether a text is
   one sentence is a heuristic (no `.`, `!` or `?` followed by a space before the last); its
   failure is a full stop shown where GNOME would have none. The plan states the outcome per
   use, so it can be read and overridden, and a realiser never inspects the text.
4. **A question's heading stays a `PhraseKey`**, because platforms do differ in its casing.
   It may be a question ("Replace File?") or a matter ("Unknown Species"). If a question,
   it ends in its question mark in *both* casings. D8.1's "no trailing punctuation"
   otherwise stands, and a phrase that ends in a question mark may be used only as a
   question's `heading` (both well-formedness).
5. An argument in a message is a value, never a sentence: `"{archive} is locked."`, not
   `"… {reason}"`. Words that arrive at run time (`JobFailure`) are shown beside a message,
   not inside one.
6. A *status message* that reports an event has no place in the vocabulary, and this ruling
   gives it none: Deferred 1.

### D3. Automation reaches settings, and a setting need not have a page

```rust
pub enum AutomationPropertySource { Observable(ObservableId), Column(ColumnId), Fact { .. }, Setting(SettingId) }
impl AutomationPropertySource { pub const fn is_settable(self) -> bool; }   // true for Setting only

pub struct SettingsDeclaration {
    pub pages: &'static [SettingsPageDeclaration],
    pub without_page: &'static [SettingDeclaration],
}
```

1. 0002's "Consequences" (0007) wins over the list in its D2.4. Properties are drawn from
   observables, columns, facts **and settings**.
2. Only the class that represents the application may read one (well-formedness): a setting
   is the user's, not a document's.
3. **A property that reads a setting can be set by a script; no other can.** It is derived,
   not declared. A value the setting's type does not admit is refused with an error naming
   the setting and what it takes; it is not clamped.
4. `without_page` holds settings that are stored and reachable by scripts and the command
   line and that no page shows. 0002 Deferred 8 requires that for the backend order, and
   the schema had no way to write it. It is not for what would merely crowd a page.
5. What carries a script's write into the store is part of the ruling on settings values
   that the roadmap wants before M3.B. That ruling must cover this writer as well as the
   settings page.

### D4. `CellValueType` gains `Count`, `Ratio` and `Flag`

```rust
pub enum CellValueType { Text, ByteCount, Timestamp, Kind, Count, Ratio, Flag }
pub struct ObservableDeclaration { /* … */ pub value: CellValueType }        // ObservableValueType is gone
```

1. **`Count`**: how many, a whole number ≥ 0. Grouped digits, trailing. The label says of
   what. It is not "12 items": counting a *collection's* items in words is made from
   `CollectionDeclaration::item`, by the platform.
2. **`Ratio`**: one quantity as a part of another, shown as a percentage. May exceed the
   whole. Which is divided by which is the label's to make plain, because archivers differ.
   `CellValue` carries it as the two integers, `Ratio { part: u64, whole: u64 }`: equality
   and order are then exact (cross-multiplied in `u128`), and nothing central rounds.
   A `whole` of 0 is `Absent`.
3. **`Flag`**: yes or no, in the platform's words or its mark. It was not asked for; it is
   here because a quarter of the reference app's facts are yes-or-no, and the alternative
   is the core writing "yes".
4. With `Flag` a cell type, the implementation's `ObservableValueType { Flag, Cell(..) }`
   said one thing two ways, and is removed. An `Observable<bool>` is declared `Flag`.
5. Not added: a checksum, a permission mask, a compression method. They are `Text`; no
   platform presents them in a way of its own. A member must name something platforms
   present differently, and is not a formatting instruction.
6. Collated-text sorting needs `Text` or `Kind`; `summable` needs `ByteCount` or `Count`
   (both well-formedness).

### D5. A reference in a field must hold wherever the field exists; an entry in a list lapses

The question was an action offered where its operation is not. The rule is for every
reference:

1. What is declared inside another thing exists at most where that does. A parameter need
   not repeat its operation's `offered_on`.
2. **An entry in a list of references** (relevance lists, bindings, `reads`, `invokes`, an
   automation class's `elements`) **lapses** on a platform where its thing is not offered.
3. **A reference in a field does not lapse**, optional or not: an action's operation, group,
   `enabled`; a placeholder's way out; a parameter's setting; a constant's choice;
   `if_dismissed`; any phrase or message. If the thing is not offered somewhere the field
   exists, the definition is ill-formed: `DefinitionProblem::NotOfferedWhereNeeded { to,
   from, missing_on: PlatformSet }`.
4. Three parts count as fields their scene needs: a browser's collection part, its location
   part when the collection is hierarchical, and a fact sheet scene's detail part. So does a
   collection's identifying column.

So an action over an operation withheld from Windows must be withheld from Windows by its
author, once, on the action; the lists it is in need no edit.

## Why

**D2.** Punctuation is two different things. An ellipsis, a mnemonic and a label's colon
are what a *platform* adds to a name, and D8.1 rightly keeps them out. A question mark and
the stop between two sentences are what the *text* says. The platforms agree on that
division where one looks:

| | Heading of an alert | Body | Final full stop of a lone sentence |
|---|---|---|---|
| macOS | a sentence: sentence style, "appropriate ending punctuation"; a fragment: title style, none | "complete sentences, sentence-style capitalization, and appropriate punctuation" | yes |
| Windows | sentence style; no period if a statement; "if the instruction is a question, include a final question mark" | full sentences end in periods | yes |
| GNOME | header capitalisation, "Replace File?" | sentence capitalisation | "text generally shouldn't end with a period" |
| KDE | window title in title case; the question itself is a sentence in the body (Ark) | sentence case, punctuated | yes |

Nobody drops a question mark ("Unlike periods, question marks are used for all types of
text", Windows). Everyone who varies the heading varies its *casing*, which a phrase
already has. Only the lone full stop varies, and that is removable by rule in any language
that has one, while adding the right one is not (Spanish opens its questions; Chinese has
another stop). Hence written in full, and subtracted.

*Alternatives.* Exempting certain fields from D8.1 would leave a sentence with a
`title_style` nobody should write; the toy had to, and wrote "{count} Specimens Match No
Known Species". One table with a `kind` field would find a sentence in a label's place
when the definition is checked; two key types find it when it is typed. A third kind for
headings would be exact, and would add a table to say one bit that the text already shows.

**D3.** D2.4's list was written for things that report. The three nouns 0007 asked for are
things the user sets, and a script is one of the user's hands. Settable-by-source keeps the
object model honest: everything else that changes does so through an operation, where its
consequence is declared.

**D4.** 0003 D5.5 forbids the core to preformat. Without a type an app has only `Text`, so
the missing member does not stop it from formatting; it forces it to, for all four
platforms at once and in English.

**D5.** Silently narrowing the action would hide a decision its author did not make, and
leaving it to conformance (C6–C12 are per plan) would report it four crates later. Lists
and fields differ because of what is left behind: a list with one entry fewer is still a
list, and a placeholder that says it has a way out and has none is a broken promise. An
author who wants "a way out, except on Windows" declares two placeholders and says so.

## What was checked

All on 2026-12-25.

- **Apple HIG, Alerts** (`https://developer.apple.com/tutorials/data/design/human-interface-guidelines/alerts.json`):
  "If the title is a complete sentence, use sentence-style capitalization and appropriate
  ending punctuation. If the title is a sentence fragment, use title-style capitalization,
  and don't add ending punctuation"; the informative-text sentence quoted above.
- **Windows**: Writing style (`https://learn.microsoft.com/windows/apps/design/style/writing-style`),
  "Use periods to end full sentences in tooltips, error messages, and dialogs"; the Win32
  guide's dialog boxes (`https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box`)
  and User Interface Text (`https://learn.microsoft.com/windows/win32/uxguide/text-ui`),
  both quoted above. The latter two are Windows 7 era; the current pages contradict neither.
- **GNOME HIG**, from source (`https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/`):
  `guidelines/writing-style.rst` (header and sentence capitalisation; the period rule; "Only
  use periods when it is necessary to break up a paragraph into multiple sentences"),
  `patterns/feedback/banners.rst` (a banner takes the *informal heading style*, a regular
  sentence in sentence capitalisation). Its placeholder page's own example, "Use the **+**
  button to add items.", has the full stop its writing guide asks to leave out. libadwaita's
  `AdwAlertDialog` documentation (`src/adw-alert-dialog.c`): "Replace File?", "A file named
  “%s” already exists. Do you want to replace it?".
- **KDE HIG**, `text_and_labels` source on `invent.kde.org`: sentence case when "the text ends with a period or
  colon" or "is clearly a sentence", else title case. **Ark** (`part/part.cpp`): title "File
  Exists", text "The archive … already exists. Do you wish to overwrite it?".
- **Ark's facts** (`kerfuffle/propertiesdialog.{ui,cpp}`): sixteen rows, of which four are
  yes-or-no (opened read-only, password-protected, has comment, multi-volume), one is two
  counts and one a ratio. `part/archivemodel.cpp` builds its ratio column with
  `QString::number(ratio) + " %"`, which is the preformatting D4 avoids.
- **Percentages have a platform formatter** on Windows (`Windows.Globalization.NumberFormatting.PercentFormatter`,
  which has grouping and a locale). The other three platforms' were not looked up.
- **Run**: `crates/diogenes-ui-model/tests/`: the toy, every rule broken once, and
  `archive_manager_sketch.rs`, which writes M1's definition and the archive manager of
  `VISION.md`. The rule of D2.2 found its first mistake there, a message ending in
  `{reason}`; D2.5 is what followed. The limit of the compile-time check was measured again
  with the new rules: 500 phrases and 200 actions pass, 600 and 200 trip
  `long_running_const_eval`.
- **Not verified**: any of this in a realised window on any platform.

## Consequences for other areas

- **0002.** D2.4, D8.1, D8 and D10.5 are amended by D3, D2, D2 and D1. D5's and D7's
  listings change in the four fields D2.1 names. The well-formedness list of D10.5 grows;
  besides D2–D5 the review added, as reported mistakes no ruling had asked for: a
  parameter bound twice by one action; a parameter supplied by a drag, a drop, the
  selection or a setting with a kind of value it does not take; a fact sheet scene that
  describes a selection; a script name, class code or Apple event used twice.
- **Plans (M0.3a).** A plan needs a node for a shown message: its `MessageKey` and whether
  its final full stop is shown. Labels and messages render through different functions; an
  ellipsis or access key on a message cannot be expressed. A question's heading is a
  label with a casing and never an ellipsis. `resolve_<p>` may take the reference rule of
  D5 as given: on the platform it resolves for, a field's thing exists, and a list's
  entries must be filtered.
- **The store (M0.3b).** `CellValue` has `Count(u64)`, `Ratio { part, whole }` and
  `Flag(bool)`. `PhraseArguments` serves messages as well as phrases. A fact or observable
  of any `CellValueType` has a value of the matching `CellValue`.
- **0007.** Backend order, rules and name encoding are settings, read and set through
  properties of the application class. Order and enablement are `without_page` until 0002
  Deferred 8 is settled.
- **`xtask plan --explain`** accepts message keys, as it does ids of any family.

## Deferred / open

Strains met in writing the full archive manager. None is decided here. The first two are
**candidates for a litigated motion**; the rest can wait for the package that meets them.

1. **What happened has no words.** "The archive is intact" after a test, "42 files were
   extracted, 3 were left out" after a job, and why an operation was refused (0011
   Deferred 1) are all events. A `NoticePart` is a lasting condition and says so; a
   question with one answer is not a question; an `AsJob` operation declares what it is
   called *while* it runs and nothing about its end. Platforms differ greatly here (a toast,
   a notification, an inline message, an alert, silence because the result is visible),
   which is the sort of thing this vocabulary exists for. Until ruled: `test` cannot report
   success to a person in a declared way, and nobody should add a question to do it.
2. **A parameter cannot be absent, nor depend on another.** `ParamDefault` has no "none": a
   password that is not needed, "all entries" when none are named, and a folder setting
   nobody has set (`NoDirectoryChosen`) all go through `Computed`, which then means "the app
   knows what is missing" (0013 C10.4 met the same wall with `disposition`). Separately, the
   levels a format offers and whether it can be encrypted depend on the chosen format, and
   deleting the originals makes compressing destructive, but parameters are independent and
   a consequence belongs to the whole operation. Together these shape the form for "New
   Archive" (0002 Deferred 6). Until ruled: `Computed`, with the absence written down in the
   app; compressing in place is an operation of its own; an unsupported combination is a
   refusal that names both parameters.
3. **A toggle does not say what it shows.** "Show Details" toggles an observable, and
   `DetailPart` has no `shown_when`, so no planner can connect the two. Whether that is a
   field, or the toggle is plan content because platforms supply their own (GNOME reserves
   F9 for a utility pane), should be decided with the first realised detail part. Until
   then: planners offer the platform's own toggle, and an app does not declare one.
4. **Drags and drops have no availability.** Dropping onto a read-only archive should be
   refused under the pointer, and only an `ActionDeclaration` can say `enabled`. Until then:
   the operation refuses.
5. **The clipboard.** `Cut`, `Copy` and `Paste` are roles without an effect an app can
   write: no `ParamBinding` takes the clipboard's files, and copying entries promises files
   that do not exist yet, as a drag does. Until then: not declared.
6. **"Open With"** is a list the platform makes, like `OpenRecent`, and is not a role.
7. **Activation is one action for unlike things**: a folder is entered, an archive opened
   here, anything else opened with its application. The app can tell them apart; a context
   menu that wants a different word for each cannot.

## Revisit if

- A message is wanted in two wordings, a long and a short, for two platforms: it is then
  not what the user is told that is shared.
- GNOME's rule on the final full stop needs an override more than once or twice: the count
  of sentences should be declared and not guessed.
- An eighth `CellValueType` is proposed whose reason is how it should look.
- Authors narrow `offered_on` along a chain of three or more things to withhold one
  feature: a derived set (an action exists where its operation does) is then less work and
  no less clear.
- `without_page` holds more than the backends' settings.

## Amendments

### 2026-12-25: by 0025

1. **Deferred 3** is settled: whether a pane is shown is never an observable, a setting or a fact (0025 item 4.4). Its interim rule is the rule.
2. `AutomationPropertySource` is unchanged. An observable is read by a class of its own scope, which is checked (0025 item 1).

### 2026-12-26: by 0042

3. **Deferred 2**, its first half, is settled: absence is declared, by `ParamDefault::Absent { means }`, and reaches the app as `ParamValue::NotGiven`. That one parameter depends on another is not declared, and the interim rule stands for it.

### 2026-12-27: by 0055, as built by M3.X

4. **D4.2, "nothing central rounds",** is about the *value*: two integers, compared exactly, and the same for a script. What a share *reads as* is decided in one place, `ShareReading::of` in `diogenes-store`, and no realiser rounds. It never reads as 0 % or 100 % unless it is exactly that.

### 2026-12-27: by 0060 (not built: roadmap M8.Both-f)

5. **D2.5** stands, and holds inside a failure too: the system's words stand beside ours as a sentence of their own. Its example `JobFailure` is no finished string any more but a list of `ToldText`, with the values still typed. The old text stands as history.
