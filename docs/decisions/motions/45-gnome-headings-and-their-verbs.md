# Motion 45 — On GNOME, does a heading say that something "Has Failed"?

(Raised by the agent of M3.D, in `docs/research/gnome-idiom-rules.md`; put again by the second reading of M3, reader C, proposal 2. Touched in passing by `0051`, which left the words standing without having this before it.)

## Question
*An extraction fails. GNOME's alert is headed "Extracting “a.zip” Has Failed". GNOME's guidelines have headings without auxiliary verbs, or else whole sentences in small letters. Ours is half of each. Does GNOME's rule table change, to what, and does that bind anybody else?*

**How much shape it has:** little in code (four labels of one rule table, a fifth that has the same fault, a conformance check that holds two of them together, and the tests that quote them). It comes to a judge because two decisions have ruled the words: `0030` made them, and `0051` point 5 says "stays". An agent may not mend that away. If the directing session thinks that it is one platform's spelling and nothing more, a single judge without advocates, as in `0047`, would do.

## What the code does today
Read at `603a9e2`.

`crates/diogenes-idiom-gnome/src/standard.rs`:

| Field | Words | Shown as |
|---|---|---|
| `ended.completed` | "{activity} “{archive}” Has Finished" | a notification's title |
| `ended.cancelled` | "{activity} “{archive}” Was Cancelled" | the row's title; a notification's |
| `ended.failed` | "{activity} “{archive}” Has Failed" | the same |
| `refusals.one` | "{activity} “{archive}” Has Failed" | an alert's heading |
| `refusals.same_operation` | "{activity} Has Failed" | the same |
| `refusals.other` | "This Was Not Done" | the same |
| `toast.completed` | "{activity} “{archive}” has finished" | a toast: a sentence, as the guidelines want |

- **Our own table is of two minds.** Beside these it has "Settings Not Saved" and "Unfinished Files Left Behind", which leave the auxiliary out.
- **C16** (`conformance.rs`) fails if `refusals.one` differs from `ended.failed`: "one cause would have two names". They can change only together.
- One text serves notification, row and alert (`GnomeJobWords::ended`, `job/words.rs`). To write them differently needs another field.
- macOS has the same words in the same capitals, Windows the same in small letters ("has failed"). KDE composes none.

## What has been ruled
- **`0030` section 4:** the heading of a refusal is "the words of `GnomeJobEndingWords::failed`: “{activity} “{archive}” Has Failed”", so that a cause has one name. Of the losing side it keeps: "a heading made for the case reads better than one put together … and will translate better." Deferred 1: an operation's own `not_done` phrase, when one without an `activity` first refuses.
- **`0051` point 5:** "stays". Its reason: "It is composed as well, and will translate badly. But it is true of every operation, needs no small letter, and `0030` ruled it so that one cause has one name. **Nothing in this motion shows it to be false.**" Deferred 3: "the composed endings and headings of refusals. *Settled by* the ruling on translation."
  *So it ruled that they are composed and by whom, and was not asked about GNOME's grammar.* Whether that leaves this open is for the judge. Motion 39 quoted the guidelines on verbs, but not this rule.
- **`0033` no. 19:** the toast has a text of its own for just this reason: `completed` "is written as a heading …, and “Toast titles should use the informal heading style”, a sentence". No. 18: GNOME drops the full stop of a lone sentence.
- **`0036` no. 43** (by `0051`): "Not Enough Space", "Too Many Files for the Disk": the newest headings are in the guidelines' form.
- **`0002` D8.1:** a phrase has a title style and a sentence style, both written out; "nothing computes one from the other".
- **`0019` D1:** a convention may be broken "individually and visibly" where the use makes it confusing, "never a silent" one. The rule `gnome.job.says-what-and-of-what` cites `0027` and says nothing of a departure.
- **The owner** has said nothing on these words that was found.

## What GNOME does
In full, with files: `docs/research/gnome-headings-of-endings.md`, new with this motion. Read, not run.

**The guidelines** ([writing style](https://developer.gnome.org/hig/guidelines/writing-style.html)):
> Headings follow a standard form and do not form complete sentences. In this form, auxillary verbs (such as “have” and “is”) and articles … are omitted. For example, a heading would typically be written as “Three Documents Updated”, as opposed to “Three Documents Have Been Updated”.

> In some cases, a heading can be given a more informal style by expressing it as a regular sentence. In this case: Write the heading as a sentence, including auxillary verbs and articles. Use sentence capitalization.

- **For a notification only the first is open:** its title is "written in header capitalization" ([notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html)).
- **Against reading it too strictly:** the same page's example of header capitals is "Document Cannot Be Found". "Typically" and "in some cases" are its own words.

**The apps** (ten that were read):
- Endings as headings leave it out: "Software Updates Failed", "System Upgrade Complete" (Software, in notifications), "Security Checks Failed", "Operation Cancelled" (Settings).
- For what could not be done most say so with a verb: "Failed to Save Image" (Loupe), "Unable to Open Document" (Papers), "Could Not Display “%s”" (Files).
- **Files, extracting:** "Extracting “%s”", then "Extracted “%s”", "Error extracting “%s”", or "Cancelled" on a line below. In a dialog: "There was an error while extracting “%s”."
- The nearest to our build of sentence is in Web: "Installing the web application ‘%s’ (%s) **failed**: %s". No "has".
- "… Has Failed", "… Was Cancelled" or "… Has Finished" in capitals was found in none. **The mixture as such was found twice:** "File Has Changed on Disk" (Text Editor), which is the guidelines' informal example in the wrong capitals, and "System Has Reached End of Life" (Software).

**Other platforms.** The rule is GNOME's page and speaks for no other. Whether Apple's or Microsoft's guides have one of the kind was not looked for.

## The options

### (a) Without the auxiliary, on GNOME alone
"Extracting “a.zip” Failed", "… Cancelled", "… Finished"; "Extracting Failed"; and for `other` "Not Done".
- **Types.** None. Six strings, C16 as it is, the baked test plans, `plans/gnome/`, and tests that quote the words (`refusal.rs`, `against_plan.rs`, `resolve_toy.rs`).
- **Gives.** The guidelines' form, everywhere the text shows, and the form of our own newer headings. Shorter, in a row that has 360 pixels. Nothing new is composed, so `0051`'s reason holds.
- **Strongest objection.** English reads the gerund and the participle into each other: "Extracting “a.zip” Cancelled" stumbles where "Three Documents Updated" does not, because our subject is an act and not a thing. "Has" is what tells the subject from the verb. A guideline that makes a heading harder to read has missed its purpose ("easy to understand and quick to read", the same page).

### (b) Informal sentences
"Extracting “a.zip” has failed", as the toast.
- **Types.** None for alert and row. The notification needs a second text (or keeps today's), as its title has to have capitals. And `activity` is planned in title style alone (`resolve.rs`, `self.heading(activity)`): an app whose phrase has two words gets "Lending Shells “x” has failed", as its toast does today.
- **Gives.** The best English of the three, and the same words as Windows'. The guidelines allow it.
- **Strongest objection.** "In some cases" is not "for everything that ends". Our alerts would mix it with "Not Enough Space" and "Make 380,000 Folders?" in one app. And one cause would have two spellings, which `0030` was at pains to avoid.

### (c) As built
- **Gives.** Ruled twice, read by everybody without trouble, one form on GNOME and macOS. Text Editor, a core app, writes a heading in just this mixture.
- **Strongest objection.** A long-time user of GNOME finds it nowhere for an ending. `VISION.md` asks whether they could tell. And if it is to stay, the rule has to say that it departs, which it does not.

### (d) What could not be done, by the verb
"Could Not Extract “a.zip”", as Files' "Could Not Display “%s”"; "Extracted “a.zip”" when it is done.
- **Types.** `verb` on every operation that is a job (`0042` "Revisit if": when "something other than a gathering dialog needs the bare verb … it is required"), and a participle for the end, which no declaration has. "Cancelled" needs a third form.
- **Gives.** What the apps really say. It is about the thing and not about the act.
- **Strongest objection.** `0051` has just decided that no sentence is composed from a verb, and this composes three. It belongs with the ruling on translation, not here.

## Proposition (a strawman, written to be attacked)

**On GNOME a heading leaves out the auxiliary verb: "Extracting “a.zip” Failed", "Extracting “a.zip” Cancelled", "Extracting “a.zip” Finished", "Extracting Failed", "Not Done" (a). It is what the guidelines ask of every heading and the only form that they allow a notification's title, what Software and Settings write when something has ended, and what our own newer headings do.
The toast stays a sentence. The rule cites the page.
Only GNOME's rule table changes: macOS, Windows and KDE keep their words. `0030`'s principle, one name for one cause, stands, and `0051` point 5 stands in what it decided, that these endings are composed and by the platform; its example is no longer the spelling on GNOME.**

## What a ruling must decide
1. (a), (b), (c) or (d).
2. Whether `0051` point 5 already answers this. If it does, the motion ends there, with a sentence in the rule that GNOME's guideline is departed from and why.
3. Whether notification, row and alert have one text, or the notification its own.
4. What `refusals.other` says. "This Was Not Done" has the same fault, and (a) leaves of it two words.
5. That it binds GNOME's table alone; and what is written into `0030` section 4 and `0051` point 5, which quote the words for all.
6. Whether a conformance check is worth having ("no heading in title capitals has “Has”, “Was”, “Have” or “Is”"), or whether that would be inspecting English, which `0042` section 5 does not want of a planner.

## Things the advocates should weigh
- **Who reads it.** The heading comes when something went wrong. Whether it is understood at first sight weighs more than its form. Read aloud, by a screen reader or by a person: "Extracting a dot zip failed". Does one hear a stop?
- **Translation.** All three forms are "{activity} “{archive}” …" and are as bad for it. Nothing here should make the later ruling harder.
- **macOS** has the same capitals and words. If somebody finds a rule of Apple's, it is another question.
- **Cost of changing later.** None before a release; after it, a string change that translators redo.

## Meanwhile
(c), as built.

## Not checked
Nothing was run and nobody was asked how the forms read. Ten catalogues are not all of GNOME: Calendar, Contacts, Music and others were searched too and had no heading for an ending; Console and Disk Usage Analyzer could not be fetched. Whether each string in the table is shown as a heading was looked at only for Software's notifications and Files', and is otherwise taken from its capitals.
