# Decision 0064: A measure that something else determines is written as that relation; one that is only a choice stands in the plan with its own reason; a realiser has neither

## Status

Decided 2026-12-27; litigated (motion 61; briefs `briefs/61-for.md`, `briefs/61-against.md`). A synthesis, nearer to the brief against. From the brief for: a reason of its own for each number, reasons in the words we already have, where the check lives, and when each of M8's packages owes what.
Extends `0043` section 1 from columns to every measure. Not built; the part that the brief against had left unproven was tried in a sketch (below).

| The motion asks | Ruling |
|---|---|
| 1. (a) to (d) | none of them. The question in section 1 |
| 2. Each row of the table | section 3 |
| 3. Units | section 2. Pixels only for what is about the screen or a surface, never for how wide text runs |
| 4. What a `Because` says for a number found by looking | section 4 |
| 5. Where the test goes | the realiser, for the *relation* and at several text sizes; `verify` looks at the button (section 6) |
| 6. Files' 270 and 40 | neither. 480 stays and says why. 40 is for one line that is cut, and ours wrap. The columns dialog goes to Files' 360 |
| 7. What a machine checks | section 5 |
| 8. Before Mac-a and Win-a | section 7 |

## Decision

### 1. The question that the next author asks

> **What would make this number wrong?**
>
> 1. **Another font, text size, screen or neighbouring measure:** then it is a result. The plan states the relation, the realiser works it out, and nobody writes the number.
> 2. **The toolkit has it under a name:** the plan's documentation gives the name, and the realiser asks the toolkit.
> 3. **Only that somebody would rather have another:** it is a choice. It stands in the plan with a reason of its own. Room between things is among these.
> 4. **Only that the program would misbehave** (a race, a cost, a silent bus): it is mechanism. It stays in the realiser, marked as such.

The first that fits is taken. A realiser has no table of measures.

### 2. The types

```rust
// diogenes-plan/src/measure.rs, shared, re-exported at the root
/// A number that somebody chose, with its own reason: the `because` of the node around it is about something else.
/// The field's name ends in the unit.
pub struct PlanMeasure { pub value: u32, pub because: Because }
```

| Ending | For |
|---|---|
| `_characters`, `_lines`, `_rows` | how much of a text or list there is |
| `_sp` (GNOME) | the width of something with text in it that is not measured by characters; it grows with the text |
| `_ms` | when |
| `_px` (GNOME, KDE), `_pt` (macOS), `_epx` (Windows) | the size of a window, dialog or popover, and the room between things. **Never how wide text runs** |

```rust
// diogenes-plan/src/gnome.rs
pub struct GnomePlan {
    // …
    /// The smallest screen that everything has to fit.
    pub narrowest_screen: GnomeScreenSize,       // 360 × 294
    /// The room between things, once for the whole app.
    pub spacing: GnomeSpacingPlan,
}
pub struct GnomeScreenSize { pub width_px: u32, pub height_px: u32, pub because: Because }

pub struct GnomeSpacingPlan {
    /// Between things that belong together: the lines of one row, a field and what it is about.
    pub related_px: u32,                         // 6
    /// Between things that stand by themselves, and between content and the edge of what it is in.
    pub groups_px: u32,                          // 12
    pub because: Because,
}

// new field `list` of GnomeJobPresentationPlan
/// The rows of jobs and leftovers, in the popover and in the window for them.
pub struct GnomeJobListPlan {
    pub width: GnomeJobListWidth,
    /// Higher than this, the rows scroll. On a lower screen GTK makes the popover lower by itself.
    pub scrolls_beyond_px: PlanMeasure,          // 480
    pub because: Because,
}
pub enum GnomeJobListWidth {
    /// What `narrowest_screen` leaves when the surface's own frame is taken off. The words wrap in that, whatever the font and the text size.
    FitsNarrowestScreen,
}
```

- `GnomeJobListWidth` has one variant on purpose. An app that wants another width adds one, which every realiser must then match (`0001` D4.3).
- `GnomeJobsWindowPlan::width` goes. That window is as wide as `narrowest_screen`, which is what its comment says today.
- Nodes do not repeat which step of `spacing` they use. The two definitions above decide it, and the realiser applies them.

```rust
// diogenes-plan/src/kde.rs
pub struct KdeSpacingPlan {                      // field `spacing` of KdePlan
    pub around_the_search_line_px: PlanMeasure,  // 2, Ark's part.cpp
    pub between_groups_of_settings_px: PlanMeasure, // 12, Dolphin's VERTICAL_SPACER_HEIGHT
}
// KdePlan:         pub job_row_after_ms: PlanMeasure      // 500, kwidgetjobtracker.cpp; `WindowJobTracker` refers to it
// KdeTreeViewPlan: pub keeps_at_least_rows: PlanMeasure   // 2, and the header
```

Every value goes through the idiom crates' rule tables, so an app can replace it. Each `PlanMeasure` has a rule, and so an id for `--explain`.
Numbers that are in a plan already become a `PlanMeasure` when somebody next touches them, and not in one sweep.

### 3. The motion's table

| Today | Kind | Ruling |
|---|---|---|
| words wrap at 30 characters | result | `FitsNarrowestScreen`. `WRAP_AT` and the 274 go |
| jobs scroll beyond 480 | choice | `scrolls_beyond_px: 480`; "Differs from Files 50.5: 270. Our rows wrap a path and have a button, and one of them alone needs 314 at 150 % text" |
| search entry, 500 | choice | `SearchBar { entry_at_most_sp: 500, … }`. It **is** in sp today: that is `AdwClamp`'s default unit. No source found |
| 7 characters of a folder's name | choice | `PathBar { least_characters: 7, … }`, citing Files' constant |
| 32 folders | mechanism | stays: each is widgets, and the others are reached through the first |
| columns dialog, 400 | choice | `GnomeColumnChooserPlan::width_px: 360`, Files' own (`nautilus-column-chooser.blp`). Looked at with the longest titles we have, at 100 % and 125 %. If a title or a button is cut there, 400 stays and the reason says so |
| KDE's list keeps 80 px | result | `keeps_at_least_rows: 2`. The realiser adds the header's height and two rows', as Qt gives them |
| KDE's row after 500 ms | choice | `job_row_after_ms: 500` |
| 200 ms after KDE's window; `0062`'s 150 ms | mechanism | stay, marked |
| 12 and 6 on GNOME; 2 and 12 on KDE | choice | the spacing nodes |
| picture of 128 | the toolkit's | `KdeWelcomePagePlan`'s documentation says `KIconLoader::SizeEnormous`; the realiser uses that name from the binding |
| a setting goes by 1 | neither | the next whole number. If a setting ever wants 10, its declaration says so (`0055`) |

**How GNOME's realiser carries out `FitsNarrowestScreen`.** In the popover only: an `AdwClamp` around `rows_box`, inside the scroller, with `unit` **`Px`** (its default would grow with the text), `maximum_size` and `tightening_threshold` both `narrowest_screen.width_px` less the frame. The labels get no `max_width_chars`.
The frame is the natural width of the child's *parent* less the child's own, asked after `set_popover`. **The popover itself must not be asked:** it measures 0 until it is shown.
The window for jobs needs no clamp: it is given its width, and cannot be resized.

### 4. The reason

It stands in the rule's `cites`, in one of three forms. Beside `NO_SOURCE` each idiom crate gets a constant `SEEN`, and `is_seen()`.

| Ground | `cites` |
|---|---|
| theirs | the URL or file, with the version |
| theirs is another, and we differ on purpose | `Differs from <app> <version>: <their number>. <why>` with the link |
| nobody gives it | `no source found; by looking: <what was looked at, at which size and text size, with which version>` (`SEEN`; it begins with `NO_SOURCE`, so `is_sourced()` is false and the pinned count of such rules changes in the diff) |

Whoever writes a choice looks first at what the platform's own app has. If it is another number, the second form is owed.

### 5. The check

`cargo xtask plan --check`, in a new `xtask/src/plan/measures.rs` beside `purity.rs`, reads the realisers' source with `syn`, without tests. (Not `layout --check`: its rules are facts about crates.)

- For each toolkit there is a list of calls that lay out: `spacing`, `margin_*`, `*width_chars`, `*content_width`, `*content_height`, `maximum_size`, `size_request`, …; for KDE our own wrappers, such as `set_margins`, `set_least_height`, `lay_out_as_row`, `new_spacer`, `new_picture`. In their arguments it refuses a number other than 0 and −1, and a constant of the crate. The same holds for a number in `Duration::from_*`, wherever it stands.
- **What is mechanism is marked** on that line or the one above: `// mechanism: <what goes wrong without it>`. `plan --check` prints how many marks there are in each realiser, and `plan --report` lists them. There is no file in which numbers are allowed.
- The message is the question of section 1, in short, with this record's number.
- A realiser crate without a list fails the check.

**It cannot see** a number that goes through a variable, a count such as the 32, whether a mark is honest, or whether a citation is true.

### 6. The tests

1. **In GNOME's realiser**, in place of the test with 274: with the three texts it has now, at text sizes 1.0, 1.25, 1.5 and 2.0, the popover's content asks for no more than `narrowest_screen.width_px`.
2. **`xtask verify gnome`** opens the jobs popover with a leftover on a screen of 360×640 at 100 % and at 125 %, and says if a button does not lie wholly inside its scroller. If AT-SPI's extents turn out not to be good enough for that, the picture is looked at by hand and the milestone file says so.

### 7. macOS and Windows

| Before | What is owed |
|---|---|
| **Win-a** | `WindowsSpacingPlan { buttons_epx: 8, areas_epx: 12, control_to_label_epx: 12, edge_to_text_epx: 16, because }`, citing Microsoft; the list of calls for the check, begun |
| **Mac-a** | no numbers for spacing. AppKit has the system's spacing (`constraint(equalToSystemSpacingAfter:multiplier:)`, macOS 11), and `MacosPlan`'s documentation says that it is what is used. The list of calls, begun |
| **Mac-d, Win-f** | that a job's words wrap in what their window leaves, as documentation of the row; and `job_shows_after_ms: PlanMeasure`. Windows' begins at 2000 with Microsoft's old guide, which says of itself that it is for Windows 7. macOS' is chosen on the runner |

**A choice that nobody can source is not filled in ahead of a screen.** Whoever first looks adds it, as `SEEN`. Relations can be stated now, since they are true unseen.

## Why

**The number that raised the motion was wrong as a number.** 30 characters fit 360 pixels at one text size. At "Large", GNOME's own setting, they want 359 pixels where 274 are left, and the button is cut off again: both briefs measured it independently, and so did I. In the plan, with a good reason, it would be as wrong. Only the relation says what was meant, and "intent over correctness" is the owner's first preference. `0043` ruled the same for columns; this is that ruling carried on.

**"How much does a person see, or when" is the wrong line.** Every measure has a part in that. The 30 was *made of* the 12s, and the proposition puts the one in the plan and the other out of its sight. It also makes 200 ms for a race into an idiom. "What would make it wrong" can be tried: change the text size and look.

**Room between things is idiom.** It is where Microsoft publishes numbers and KDE names, and `0001` D4.4 gives idiom to the plan. A table in a realiser would be outside the plan's diff, `--explain` and every override. The objection was a plan full of 12s, and it is met by one small node.

**Then the check has no exception to look after.** With a permitted file, a number of the wrong sort goes into that file and nobody notices. A mark has to say what goes wrong, on the line itself.

**Why no enum of grounds**, as the brief against proposed: where a number comes from is a fact about the *rule*, the rules have a field and a convention for it, and their tests count it. A second channel for the same would have to agree with the first.

**Why the friction is right.** A choice now costs a rule and a regenerated plan. That is about five numbers and one node on GNOME. The one that kept being tuned is no longer a number.

## What was checked

**By experiment**, 2026-12-27, GTK 4.24.1, libadwaita 1.10.0, `tools/headless-run --desktop gnome` (sway), a sketch in Python of the row in `job/row.rs` with a leftover on a long path. **Not our app.** Script: `litigation/61judge/e.py` in the session's scratch directory. Text size by `gtk-xft-dpi`.

| Screen 360×640 | Text | Shown | Needed | "Open Folder" ends at |
|---|---|---|---|---|
| 30 characters | 100 % | 213 | 213 | 201, whole |
| | **125 %** | 204 | 249 | **237, cut** |
| | 150 % | 260 | 314 | **302, cut** |
| the relation, as in section 3 | 100 % | 195 | 195 | 183, whole |
| | 125 % | 249 | 249 | 237, whole |
| | 150 % | 314 | 314 | 302, whole |
| | 200 % | 480 | 508 | 496, below the edge: it scrolls at the limit |

- **The frame can be measured before the popover is shown**, which the brief against had left open: 16, by the child's parent. `GtkPopover` itself answered 0, and my first run, which asked it, clamped at 720 and cut the button at every size. GTK's source has the child in an inner widget ([gtkpopover.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkpopover.c), `gtk_popover_set_child`).
- **480 does no harm on 360×294.** Six rows: the popover was 226 high and scrolled, with a limit of 480 and of 270 alike. On 1280×800 at 150 %, 270 cut the button of a single row, and 480 did not.
- **The window for jobs** stays 360 wide at 100, 125 and 150 %, with everything whole, with and without a clamp.

**Read**

| Claim | Found |
|---|---|
| "Large" is 1.25 | yes, `DPI_FACTOR_LARGE` ([cc-ua-macros.h](https://gitlab.gnome.org/GNOME/gnome-control-center/-/blob/main/panels/universal-access/cc-ua-macros.h)) |
| the smallest screen | 360×294 for apps that suit a phone ([adaptive.rst](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/guidelines/adaptive.rst)) |
| Files' popover | 270; 40 characters, `ellipsize: middle`, one line ([indicator](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-progress-indicator.blp), [row](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-progress-info-widget.blp)) |
| Files' columns dialog | `content-width: 360`, `content-height: 480` ([blueprint](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-column-chooser.blp)) |
| Files shows an operation | if elapsed and remaining time together are over 2 s ([nautilus-progress-indicator.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-progress-indicator.c)) |
| KDE's 500 ms | yes ([kwidgetjobtracker.cpp](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kwidgetjobtracker.cpp#L79)) |
| Microsoft's spacing | 8, 12 and 16 epx, as in section 7 ([Content layout and spacing](https://learn.microsoft.com/windows/apps/design/basics/content-basics)) |
| Windows and large text | up to 225 %; "Don't specify absolute sizes for your controls" ([Text scaling](https://learn.microsoft.com/windows/apps/develop/input/text-scaling)) |
| Windows and delays | "two seconds or longer" needs feedback; no bar for about five seconds or less; written for Windows 7 ([Progress Bars](https://learn.microsoft.com/windows/win32/uxguide/progress-bars)) |
| `AdwClamp:unit` is sp by default | yes ([documentation](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/property.Clamp.unit.html), [adw-clamp.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-clamp.c)) |
| AppKit's system spacing | macOS 11 ([NSLayoutXAxisAnchor](https://developer.apple.com/documentation/appkit/nslayoutxaxisanchor/constraint(equaltosystemspacingafter:multiplier:))) |

**Misstatements**

- **Motion, and both tables:** the search entry's 500 is in sp, not in pixels.
- **For:** "480 cannot fit there" is true of the number and not of the popover, which GTK makes lower and which scrolls.
- **Against:** that nothing determines the columns dialog's width leaves out Files' 360, which the brief for found. "The one family for which a platform does publish numbers" is too much: GNOME publishes the smallest screen, and it matters most here.

**Not checked:** our app at 125 %; Mutter; whether GNOME's `text-scaling-factor` does the same as `gtk-xft-dpi`; other fonts; 360 in our columns dialog; two rows on KDE; the check, which nobody has written; anything on macOS or Windows.

## What the losing side got right

- **A number needs its own place for a reason.** The job row's `because` cites a Files source that says 40, while ours wrapped at 30, and nothing showed it. `PlanMeasure` is that argument.
- **The line can mostly be seen in the call.** Its search of the realiser is what the check is made of. If marks begin to be put on everything, its two lists (calls that limit, calls that space) are the finer instrument.
- **"When" is idiom, with sources that differ**: KDE 500 ms, Files 2 s, Microsoft 2 s.
- **A limit in characters for reading.** On a wide screen its "characters, and never more than fits" would let the words run on where there is room. Ours stay at 344 pixels, and at 200 % that is some fifteen characters to a line. This is the real price of one relation.
- **Changing a spacing was one line and is now a rule and a plan.** If that keeps people from mending what they see, its `measures.rs` is the thing to go back to, for spacing alone.

## Consequences for other areas

- **One package on GNOME and KDE** (new, in M3's closing or directly after it) builds sections 2 to 6: `diogenes-plan`, the four idiom crates (`SEEN`), `plans/`, both realisers, `xtask/src/plan/measures.rs`, `verify`. It goes **after M3.AI**, which writes in the same KDE plan. The popover's clamp may be built ahead of it, since it mends a fault that people with large text have today.
- **`0001` D4.4 and D3.2** hold for numbers as for everything else. What `0041` "What was checked" let pass, how wide a row's text runs and so on, is no longer let pass.
- **`0018` item 6:** what holds for every node of a kind may still be documentation. A *number* that an app might want otherwise is a field.
- **`0043`, `0062`:** unchanged. `0062`'s 150 ms gets its mark.
- **M8.Win-a, Mac-a, Mac-d, Win-f** owe section 7.
- **`docs/research/measures-in-guidelines.md`** should be given Files' columns dialog, the unit of the search entry and AppKit's system spacing; `docs/research/gnome.md`, that a hidden `GtkPopover` measures 0 and its child's parent does not.

## Deferred / open

1. **Whether GNOME's row of a job should wait, as Files' does.** Ours comes at once. *Settled by* looking at an extraction of about 800 ms: does the button flash up and go? Until then: at once, and the documentation of `JobsButton` says so and that Files differs. If it waits, `job_shows_after_ms` is the field.
2. **What Windows and macOS do today** before a job shows. *Settled by* timing Explorer and Finder on the hosted runners, in Win-f and Mac-d. Until then: 2000 on Windows; macOS has no number.
3. **Wider rows on a wide screen with large text.** *Settled by* looking at the real app at 150 % and 200 % on 1280×800. Until then: one width everywhere.
4. **Whether `verify` can set the text size and read extents in a popover.** *Settled by* trying it in the package above. Until then: section 6, item 2, by hand.

## Revisit if

- The frame's width cannot be had from the child's parent in a later GTK, or a theme makes it depend on the text size.
- More than about ten marks of `// mechanism:` stand in one realiser, or a review finds one that hides a choice.
- `GnomeSpacingPlan` needs a fourth step, or one row needs its own: then the steps were the wrong abstraction.
- Somebody asks for wider rows, or an app on this library does not suit a phone and wants its popover wider: then a variant of `GnomeJobListWidth`.
- GNOME's guidelines begin to give spacing, or another smallest screen.

## Amendments

Nothing above this heading was changed.

### 2026-12-31: by 0067 (not built: roadmap M3.AM)

1. **Section 2, the row of `_px`, `_pt` and `_epx`,** "Never how wide text runs", gets: "`EstimatedPt` and `EstimatedEpx` of a column are the one exception. They go with M8.Mac-b and M8.Win-c. No other is added."
2. **Section 2, `GnomePlan::narrowest_screen`:** "The smallest screen that everything has to fit" gives way to: "The smallest screen we measure by. What says that it fits it (`FitsNarrowestScreen`, the window for jobs) does so whole. The list of a document is usable there and may scroll sideways (0043). Of the rest nothing is promised." The old text stands as history.
3. **Section 3, what its table left out,** is classified by the table in [motion 65](motions/65-where-measures-meet-columns.md), point 5, with the answers of 0067 section 5. M3.AM goes through every number in both realisers, and no list of them is appended to a record: `plan --report` prints the marks.
4. **Section 5, its last item,** "A realiser crate without a list fails the check", gives way to: "A realiser crate that has an item of code and no list fails. One without an item is printed as having nothing to look at yet." And `property("spacing", …)`, with every other name in the list, counts as that call. 0 and −1 stay the only numbers allowed. The old text stands as history.
5. **"Consequences", "`0043`, `0062`: unchanged",** is no longer true: 0043 has amendment 19, and 0062 has 1 to 5. That `0062`'s 150 ms gets its mark stands.
