# Brief for motion 62: a rule names what it is about, and the names are one list

**Position.** `{archive}` becomes `{document}`, and `{entry}` and `{entries}` become `{item}` and `{items}`, in one commit, without an alias, after M3's last packages and before M8 writes two more realisers.
The names that may stand in braces become one type, `PlanArgument`, which says of each what it is filled with; conformance refuses a plan with any other.
What is an archive's stays called that: the store, by `0052`, is an archive app's, so its fields are not wrong and there is no second half to wait for.

## What I changed in the proposition

| Strawman | Here | Why |
|---|---|---|
| "one table in `diogenes-plan`" | an enum, `PlanArgument`, with `name()` and `filled_with()` | a realiser can then fill only what exists, and a translator's note comes from the same place as the check |
| "placeholders" | **arguments** | `diogenes-plan` calls them that already (`wording.rs`: "Arguments (`{archive}`) are left as they stand"), and a `PlaceholderPart` is an empty page |
| the Rust names wait for the split of the store | the line is **who reads them**. Names in *plans* go now: three variants with `Extract…`, one Objective-C class. The store's stay, not as a debt | answers "if the split never comes" |
| silent about statements of rules | they say "document" too, and `0051`'s test reads them | question 5 |
| silent about `{name}` | `line` of a refusal takes `{name}`, as `0060` section 4 ruled | it may name a setting |
| "before M8" | after M3.AF to AK, before M8.Both-g and M8.Mac-a | those packages write in the same files |

## What is new since `0051`

`0051` section 6 has two sentences on this: "The placeholders keep their names. Only authors of rules see `{archive}`." It gives no reason beyond the second. Rulings of the same day have since overtaken the first:

- **`0060` section 4** renames `{archive}` to `{name}` in the `line` of all four plans, since what is named may be a setting.
- **`0061` section 6** writes a new GNOME text, "Elsewhere in “{document}”". Once built, GNOME's *own* plan has two names for the name of one document: `{document}` there, `{archive}` under "Properties". Today that split runs only between platforms (GNOME 252 against macOS 215, Windows 243 and KDE's `resolve/window.rs:646`).

So the names do not stay as they are whatever is ruled here. The choice is between renaming by accident, label by label, and renaming once by a rule.

The second sentence is true, and is the reason *for*. Authors of rules are whom this library is written for: `0051` section 7 tells an app that wants other words to pass a changed rule table. That author reads "Failed to {act} “{archive}”" in an app about shells. `CLAUDE.md` asks for names "that say why"; this one says something false.

## The names

**`{document}`: the name of the document that a job, a question or a window is about, open or not.** The motion doubts this because of `0044`. But `0044` settles it the other way. Its target for an operation on a file that nobody has opened is `DocumentOrFiles`, documented as "A document of this kind, **open or not**" (`crates/diogenes-ui-model/src/operation.rs:86`). The value comes from a type called `DocumentLocation`. A document in the model is a thing of a declared kind (`DocumentKindDeclaration`); being open is what `DocumentId` adds. (`0044` also says "no document is made" of such a call. It speaks there of the store's open documents.)

`{works_on}` would be true of a job, but not of "{…} Info" or "Elsewhere in “{…}”". `{about}` is taken by `0051`.

**`{item}`, `{items}`.** The sentences say it already: "{entries} **items** from …". So does the model: `CollectionDeclaration::item`, "What a user calls one item". "Entry" is what an archive's directory has.

**The others stay.** None supposes an archive.

## The design

```rust
// crates/diogenes-plan/src/argument.rs
/// A value that exists only at run time. The platform's words have its name in braces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanArgument {
    /// The name of the document that a job, a question or a window is about, open or not.
    Document,          // {document}
    /// The name of the one item that a question is about.
    Item,              // {item}
    /// How many items.
    Items,             // {items}
    /// The name of a thing that need not be a document: a file in the way, a setting.
    Name,              // {name}
    /// The operation's `activity`, as declared: "Extracting".
    Activity,          // {activity}
    // … Act, GoOn, Folders, Done, Total, and so on: 27 today
}

impl PlanArgument {
    pub const ALL: &'static [Self];
    pub const fn name(self) -> &'static str;
    /// For authors of rules, and for the note to a translator.
    pub const fn filled_with(self) -> &'static str;
}

impl PlanLabel   { pub fn unknown_arguments(&self) -> Vec<String>; }  // the platform's words only:
impl PlanMessage { pub fn unknown_arguments(&self) -> Vec<String>; }  // the app's are the app's
```

- **Conformance**, in each idiom crate: every label and message that `undeclared.rs` walks is asked for `unknown_arguments`. The failure says: "the words have `{docment}`, which is no `PlanArgument`: a person would see the braces".
- **`fill`** in each realiser takes `PlanArgument` and no longer `&str`. `"archvie" => …` does not compile.
- **`GnomeDragOutPolicy::{MakeAfterDrop, MakeOnFirstRequest}`, `GnomeCopyOutPolicy::MakeOnPaste`.** Any app's items can be dragged out; what happens then is that files are made.
- **`DiogenesMacosDocumentWindowController`**, beside `DiogenesMacosDocument` and `DiogenesMacosDocumentController`. The plan says of the class that `Nobody` looks it up by name, and no such class has been written. After M8.Mac-a that is no longer so.
- **`about_an_archive`** (KDE) becomes `about_a_thing`: after `0060` it puts a setting's name there too.
- **Statements of rules.** About four in each table say "archive" where they mean the document ("because its archive was not read to its end"). `--explain` prints them for any app. What a rule *cites* is left alone: "File Roller's is the archive's name" is about File Roller.
- **Stay:** `JobWork::archive`, `StoreJobState::archive`. `ARCHITECTURE.md` calls the store "The library's, for an app whose collection is the listing of an archive (0052)". In that crate the word is true. If `0052` Deferred 2 ever makes it untrue, that ruling renames them with the types around them. Each gets a line that says so.

## Worked examples

**1. `photos.zip` is extracted without being opened, and its worker dies.** No window, no `DocumentId`; `JobWork::archive` is `File("/home/u/photos.zip")`.

| | In the plan | A person reads |
|---|---|---|
| GNOME | "Failed to {act} “{document}”" | Failed to Extract “photos.zip” |
| KDE (`0059`, not built) | "Could Not {act} {document}" | Could Not Extract photos.zip — Diogenes |
| macOS (plan only) | "{activity} “{document}” Has Failed" | Extracting “photos.zip” Has Failed |
| Windows (plan only) | "{activity} “{document}” has failed" | Extracting “photos.zip” has failed |

The words are those of today. The macOS realiser's author, who has never seen the archiver's history, reads `Document` with "open or not" beside it, and so knows not to look for an open window's title.

**2. 500 items from `many.zip` make 150,000 folders.** All four say "{items} items from “{document}” make {folders} folders that it does not list. Removing so many can take a long time." GNOME and KDE put that into their dialog, macOS into an alert's informative text, Windows into a prompt frame. In the gallery the same row reads "2 items from “north shore.csv” …", and its source is now as true as its output.

**3. Somebody copies GNOME's table and mistypes.** The notification's waiting line becomes "{jbo}: waiting for an answer". Today no check speaks, and a person gets the braces in a notification. With the list, conformance names it. (Run, below.)

## What it costs, measured

I made the change in a clone of `b5f0b58`, for the plan crate, the four idiom crates and `plans/`.

- **36 files and about 355 lines, by three substitutions.** One of them hit a Rust variable, `{entries}` in a `format!` of GNOME's conformance; the compiler said so. One baked test plan was laid out anew and had to be rewritten with its own command.
- All tests of the five crates pass after that. No text already used `{item}` or `{items}`, so nothing collides.
- **`PlanArgument` and its check** were added on top: some 100 lines. The four plans that the idiom crates' tests resolve for the herbarium pass. The archiver's own, under `plans/`, were renamed as text and not resolved anew. With `{jbo}` in GNOME's plan the check reports it, and no other check reports anything new.
- **Not done:** the two realisers (nine files name these arguments), `xtask/src/verify`, the enum variants, the class, the statements. Nothing was launched. The patch, `/tmp/claude-0/s/696068242576/scratchpad/litigation/62for-prototype.patch`, is a sketch.

The motion's 414 is a count of the text `{archive}`, which includes ordinary Rust captures such as those in `crates/diogenes-store/tests/derivation.rs`.

**Real costs.** Every open branch in the four `standard.rs` conflicts, which is why this waits for AF to AK. Six records get a dated line, and a reader of `0051` still meets the old name first. For as long as the store is an archive's, one line in each realiser reads `Document => name_of(&job.archive)`.

**Why now.** Two realisers fill these names today, and four will after M8. There is no catalogue of translations yet. Microsoft asks that a format string's comment "document the part of speech and meaning of each placeholder" ([externalize resources](https://learn.microsoft.com/globalization/internationalization/externalize-resources#provide-context-for-localizable-resources)); `filled_with` is that text, and `cargo xtask told` (`0060` section 5) could print it. In gettext the English text is the key, and an entry whose text was altered is marked fuzzy for a translator to look at again ([manual](https://www.gnu.org/software/gettext/manual/html_node/Fuzzy-Entries.html)). A rename costs least before there is anything to mark.

## Objections

**"Nobody who uses the app sees it."** Right, and so this must never be done at the cost of something they do see: hence after M3. But the abstraction is the experiment (`VISION.md`), and its readers are rule authors. A framework that says `{archive}` for "document" tells each of them that it was made for one app.

**"Documentation would do (option d)."** It would have to stand wherever the name does. It would explain that a word does not mean what it says, and also why GNOME has two of them.

**"Then rename the store as well, or leave both."** That treats two words as one. In a rule about any app, "archive" is false. In a store that `0052` declares to be an archive app's, it is true.

**"The list is a second thing to keep up."** It replaces what is scattered through field documentation, string matches in two realisers and string literals in four conformance files. A new argument costs one variant with its sentence.

**"The list does not catch everything."** It does not. `{document}` in a text whose realiser has no document to give passes conformance and shows its braces. C12, C16 and their neighbours, which demand arguments by name, stay for the texts where that matters most. The list catches misspellings and leftovers of a rename, in every text.

**"An alias would be gentler."** To whom? Rules, plans, realisers and `verify` are in one repository and change in one commit.

## What to rule

1. Rename now, as one package between M3's last and M8's first; no alias.
2. `{document}`, `{item}`, `{items}`; `{name}` in `line`, as `0060` has it. The labels of `0059` are written with `{archive}` if M3.AH comes first, and go with the rest.
3. `PlanArgument` in `diogenes-plan`, held by conformance in all four crates and used by `fill`.
4. In plans, the three `Extract…` variants and the class. In the store, nothing.
5. Statements of rules say "document"; `0051`'s test reads them as well.
6. **Amendments,** one dated line each. `0051` section 6, last bullet: "Superseded by 62: `{archive}` is `{document}`, `{entry}` and `{entries}` are `{item}` and `{items}`. No word that a person sees changed." `0030`, `0057` and `0059`: "`{archive}` in this record is `{document}` since 62, and `{name}` in a refusal's `line` (`0060`)." `0006`: the class's new name. `0010`: the policies' new names. `0052` needs none, because it is upheld.

**Done when** no plan and no rule table contains `{archive}`, `{entry}` or `{entries}`; a test in each idiom crate breaks a plan with a misspelt argument; `verify` passes on GNOME and KDE with no change in the words; and the gallery's picture is the same as before.

## Not checked

The clone's realisers were not built. `cargo xtask plan --check` was not run. gettext's page on `msgmerge` could not be fetched, so the claim rests on the one cited. I did not read the brief against.
