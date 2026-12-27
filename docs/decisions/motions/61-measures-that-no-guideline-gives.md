# Motion 61 — Are measures that no guideline gives the plan's?

Due before: M8.Mac-a and M8.Win-a, at the latest: whoever begins a realiser writes the first number on the first day

(Raised by the review at the end of M3, `docs/research/m3-rules-and-seams-read.md`, findings R2 and R3; the reviewer read and ran nothing. Ruled by nobody. Facts read on 2026-12-27.)

## Question
*A job's words on GNOME wrap at 30 characters. Yesterday it was 34, and a button was cut off on a narrow screen. No guideline says 30, no plan has it, and `--explain` cannot. Is that a rule that a realiser holds, or how it carries one out?*

It needs lasting shape: "realisers hold no rules" is the title of decision `0001`, and for a number nobody has said where a rule ends.

## What the code does today
**Plans have numbers already** (read): a window's first size, a dialog's width, the lines of a refusal, `unanswerable_for_ms`, the width of a panel at first, breakpoints, columns. Some have a source beside them (KDE's `least_width: 540` is Dolphin's), many have none.

**So have the realisers** (read; the ones that a person can see the effect of, without tests):

| What it decides | Where | Whence, by its comment |
|---|---|---|
| **How much is shown before it is cut, wrapped or scrolled** | | |
| where a job's words wrap: 30 characters | GNOME `job/row.rs:24` | ours, by a measurement (`6c1922d`; a test holds it to 274 pixels) |
| the jobs scroll beyond 480 px | GNOME `job/row.rs:26` | ours |
| the search entry's greatest width, 500 px | GNOME `search.rs:87` | "Files', more or less: the plan does not say" |
| the path names 32 folders, a name keeps 7 characters | GNOME `location.rs:15,17` | ours; Files' constant |
| the columns dialog is 400 px wide | GNOME `column_commands.rs:144` | none |
| a list keeps 80 px of height | KDE `page.rs:36` | "about what Qt has" |
| **When something shows** | | |
| a job's row comes after 500 ms | KDE `job/row.rs:13` | KDE's trackers |
| our question comes 200 ms after KDE's window | KDE `job/mod.rs:46` | ours: a way round a race |
| **What room is between things, and how large a picture is** | | |
| 12 and 6 px | GNOME `job/row.rs:19-20`, `job/report.rs:105`, `prompt/job.rs:270`, `collection/cell.rs:312`, `facts.rs:108`, `column_commands.rs:124`, `window.rs:528` | "the steps GNOME's own spacing goes in"; Files' once |
| 2 px, 12 px, a picture of 128 px | KDE `search.rs:19`, `settings/dialog.rs:26`, `page.rs:33` | Ark, Dolphin, Ark |
| **A step** | | |
| a number setting goes by 1 | GNOME `settings.rs:237` | none |

The reviewer counts 11 rules in GNOME's realiser, 7 in KDE's and 1 in the toolkit; not all are numbers (motion 60 has the words). How long something waits for a silent bus (`PATIENCE_MS`), or how many rows are spliced at once, a person does not see as such; the reviewer calls that mechanism, and nobody has objected.

**What it cost.** By `6c1922d`: at 34 characters the rows "wanted 304 pixels for their words, and … 274 are left there", so "most of “Open Folder” was cut off". That was found by looking, and is now a test in the realiser.

## What has been ruled
- **`0001` D4.4**: "A realiser cannot make an idiom decision". `0001` D3.2: every node that is the result of a decision carries `because`.
- **`0018` item 6**: what a node's documentation says of every one of its kind is part of the plan, and not the realiser's choice.
- **`0041`, "What was checked"**: "They decide little. What they do decide …: how wide a row's text runs, how much room is between rows, that lists over 480 pixels scroll (GNOME)." It was noticed, and left.
- **`0043`** took pixels *out* of GNOME's plan: "no number of pixels is right in every font, text size and locale". What stands there is a kind (`WidestOfFormat`, `Characters(16)`) that the realiser measures.
- **`0055`**: what no platform differs in is in no plan.
- **`0019` D1**, the owner's words on conventions, from which was drawn: where a platform has no good answer a rule may take one from elsewhere, and "The rule's citation says that this is what it did". The owner has said nothing of numbers.

## What the platforms do
In `docs/research/measures-in-guidelines.md`, with links. In short:

- **"No guideline gives it" is true of one platform more than of another.** Windows gives 8, 12 and 16 epx for the room between things ([Microsoft](https://learn.microsoft.com/windows/apps/design/basics/content-basics)). KDE gives names (`smallSpacing`, `largeSpacing`, `gridUnit`) and not numbers, for Kirigami ([KDE](https://develop.kde.org/hig/layout_and_nav/)). GNOME gives the smallest screen, 360×294, and nothing between two controls. On the four pages of Apple's that were searched every distance was tvOS' or visionOS'.
- **The first-party app always has a number.** Files' popover of running operations scrolls beyond 270 px, where ours does beyond 480; its words have 40 characters on one line, ours wrap at 30. **Nobody wrote down that we differ**, since there was no place that asked for a source.

## The options
**(a) Every number whose effect a person can see is a field, with a `Because`.** Some fifteen on GNOME, eight on KDE.
*Gives* one test without judgement, and `--explain` for all. *For M8:* the plans of macOS and Windows need those fields before the realisers are begun, for screens that nobody has seen; they will be guesses with reasons. *Against:* a plan full of 12s hides the ten numbers that matter; `0043` found that some should not be numbers at all.

**(b) A named table of measures in each realiser**, `measures.rs`: one constant each, with whence it comes, and the plan's documentation says that it is there. `xtask layout --check` refuses a literal in a call that lays out (`set_margin_*`, `content_width`, `setContentsMargins`, …) outside it.
*Gives* one place to look and to change after a look at the screen. *For M8:* each new realiser begins with an empty table and fills it as it goes. *Against:* it is a rule table in a realiser, by another name; no override reaches it.

**(c) Divided by what the number does.** *How much of something a person gets to see, and when* (cut, wrapped, scrolled, how many, after how long) is the plan's, with a `Because`. *Room between things, and sizes of pictures*, is in the table of (b).
*Gives* what `0001` is for where it matters, and leaves the 12s alone. *For M8:* the plans need about five fields each, which can be copied from the platform's own app; Windows' table begins with Microsoft's three numbers. *Against:* the line needs judgement: the search line's width is both.

**(d) As now, with a written test for what is a rule**, in `ARCHITECTURE.md`: "if the platform's own app has another number and a person would notice, it is a rule".
*Gives* no work. *Against:* that is the reviewer's test already, and by it there are nineteen rules in the realisers.

## Proposition (a strawman, written to be attacked)
**Option (c).** A number that decides how much of something a person sees, or when they see it, is an idiom decision: it is a field of the plan, in the unit that fits (characters, lines, a share of the window, milliseconds; pixels last), with a `Because` that names the first-party app or says "no source found; by looking, at 360 pixels". Room between things and sizes of pictures stay in the realiser, in one file of named constants with their sources, and `xtask layout --check` refuses such a literal anywhere else. The realisers of macOS and Windows begin with that file, and with the fields filled in their plans.

## What a ruling must decide
1. (a) to (d), and the test in one sentence that the next author can apply alone.
2. For each row of the table above, on which side it is. The search entry, the 80 pixels and the step of 1 are the hard ones.
3. In which unit a field may be. Is a number of pixels allowed that `0043` forbade for columns?
4. **What a `Because` says for a number that we found by looking**, so that it can be told from one with a source.
5. Where the test goes that holds such a number (274 pixels are left for the words): with the plan it cannot run, for it needs GTK.
6. Whether the ones that differ from Files are now changed to Files' (270, 40), or keep a reason.
7. What is checked by a machine, and what it cannot see.
8. What M8's two plans must have before Mac-a and Win-a begin.

## Things the advocates should weigh
- `6c1922d` changed one number in one file, with a test, in minutes. In a plan it is a rule table, a baked plan, a digest and the same test elsewhere. Is that friction good?
- An app that wants its jobs' words wider cannot say so today.
- Text sizes: 34 characters are not the same width in two fonts. Is any fixed number right, or is "what is left on the narrowest screen" the rule, and 30 what it comes to?
- A number in a plan that no check compares with the screen can be false for years; motion 57 has KDE's column widths.

## Meanwhile
As built. A mend may change such a number in the realiser, with a comment that says how it was found.

## Not checked
Nothing was run. The two realisers were searched for constants and for calls that lay out; a literal in another form was not found if there is one. macOS' own apps have no source to read, and no Apple template was measured.

*2026-12-27:* **read `0062` first.** It rules one part of this for KDE: the columns' widths and the panel's are in its plan as `Contents`, `WidestOfFormat` and `Characters`, and none in pixels. It also has a delay that no guideline gives, 150 ms until scrolling has come to rest, and gives it no place in the plan.
`0058` has another, the first second in which GNOME's alert takes no answer, and there it is a field of the plan. What motion 57 is cited for here is decided.
