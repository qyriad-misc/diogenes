# Brief 61 — against the proposition

**Position.** Option (c) sorts numbers by what they affect, but the fault that raised this motion came of writing down a number that is really a *result*, and moving "30 characters" into the plan with a `Because` keeps that fault: at GNOME's own "Large" text size the same button is cut off again, which I ran.
I champion **(e): sort a measure by what determines it.** If other facts determine it, the plan states the *relation* and nobody writes the number; if the toolkit has it, the realiser asks; if nothing determines it, it is a choice and stands in the plan, room between things included, as one small node of named steps; and a realiser keeps a number only to get round a fault of its toolkit, and says which.

## What the proposition gets right

- The status quo is wrong. Our 480 against Files' 270 went unrecorded because no place asked for a reason.
- Units before pixels, and an honest "no source found; by looking".
- A plan with fifteen separate 12s would be unreadable. (e) has one node.
- A machine should refuse layout literals. (e) keeps that check and makes it simpler.

## 1. The motion's own number is wrong as a number, in either crate

`WRAP_AT = 30` is not a taste. It is what is left of a 360-pixel screen after the popover, two margins of 12, a gap of 12 and a round button, divided by the width of a character *in one font at one text size*. The screen does not grow with the text; the characters do.

**Verified by experiment**, 2026-12-27: GTK 4.24.1, libadwaita 1.10.0, `tools/headless-run --desktop gnome --size 360x640`, Python. A sketch of the row in `job/row.rs` (same spacings, wrap, scroller, leftover path), not our app. Scripts: `/tmp/claude-0/s/696068242576/scratchpad/litigation/61a/{m,p,q}.py`. Text size was set by `gtk-xft-dpi`.

What the words of the row's test want, in pixels, where 274 are left (Adwaita Sans 11):

| Text size | at 30 characters | at 34 |
|---|---|---|
| 100 % | 269 | 306 |
| **125 %** | **359** | 408 |
| 150 % | 420 | 476 |

And the popover, opened in a window of 360:

| Wrap | Text size | Height shown | Height needed | "Open Folder" ends at |
|---|---|---|---|---|
| 34 (before `6c1922d`) | 100 % | 177 | 195 | 183: **cut** |
| 30 (today) | 100 % | 213 | 213 | 201: whole |
| **30 (today)** | **125 %** | **204** | **249** | **237: all but a pixel or so below the edge** |
| relation (below) | 100 % | 195 | 195 | 183: whole |
| relation | 125 % | 249 | 249 | 237: whole |

(The rows scroll, so whoever thinks of scrolling reaches it. Nothing says that there is anything to scroll to.) 125 % is no exotic value. It is what "Large" means in GNOME's Settings: `DPI_FACTOR_LARGE 1.25` ([cc-ua-macros.h](https://gitlab.gnome.org/GNOME/gnome-control-center/-/blob/main/panels/universal-access/cc-ua-macros.h)).

Under the proposition the plan would say `wrap_at: Characters(30)`, "no source found; by looking, at 360 pixels". `--explain` would repeat it, the digest would guard it, and it would be false for everybody with large text. **A `Because` makes a wrong number citable. It does not make it right.**

`0043` met this already: "no number of pixels is right in every font, text size and locale". It did not cure it by moving pixels into a better place. It replaced them by a relation (`WidestOfFormat`) that the realiser measures, and kept `Characters(n)` for "values without a widest one". The motion itself asks whether "what is left on the narrowest screen" is the rule, and 30 what it comes to. It is.

## 2. The line is drawn where it cannot be applied

**It separates numbers that are one calculation.** The 274 in the test is made of the 12s. Under (c) the 30 is in the plan and the 12s are in `measures.rs`. Whoever changes `ROW_SPACING` changes how much a person sees, in a crate that cannot see the plan's reason, and the reason is then untrue. (With margins of 18 my sketch happened not to be cut at 100 %, so I claim a stale reason here, not a second visible fault.)

**It puts the sourced numbers where no source is asked for by `--explain`, and the unsourced ones in the plan.** Room between things is the *one* family for which a platform does publish numbers: Microsoft gives 8 epx between buttons, 12 between areas of content, 16 from a surface's edge to its text, and says that spacing "semantically groups an experience" ([Content layout and spacing](https://learn.microsoft.com/windows/apps/design/basics/content-basics)). KDE gives named units by relation: small between related things, large between groups ([Layout and navigation](https://develop.kde.org/hig/layout_and_nav/)). Those are idiom in the full sense of `0001` D4.4. Under (c) they are a rule table in a realiser: outside the plan's diff, without a `because` (D3.2), out of an override's reach (D5).

**"When they see it" catches mechanism.** `AFTER_KDE_HAS`, 200 ms, waits until KDE's window has taken the keyboard. It decides when a person sees our question, so by (c)'s test it becomes a KDE idiom with a `Because`. It is a workaround for a race. A plan must not call it a convention.

## 3. The alternative

**The test, in one sentence:** *Ask what would make the number wrong. If a change of font, text size, screen or neighbouring measure would, write the relation in the plan and no number; if the toolkit knows it, ask the toolkit; if only a change of mind would, it is a choice and the plan has it, with its ground.*

What is left over is a number that serves the code and not the person. It stays beside the code and names the toolkit's fault or the limit it guards.

```rust
// diogenes-plan/src/gnome.rs: relations, in the manner of GnomeColumnWidth (0043)

/// How wide the content of the jobs popover and window wants to be.
pub enum GnomeJobRowsWidth {
    /// What the narrowest supported screen leaves once the surface's own frame is taken off. The words wrap within
    /// that, whatever the font and the text size. The realiser finds it out; it is written nowhere.
    FitsNarrowestScreen,
}

/// The room between things, once for the whole app. A node says which step it means, never how much.
pub struct GnomeSpacingPlan { pub related: u32, pub groups: u32, pub because: Because }      // 6, 12
// WindowsSpacingPlan { between_controls: 8, between_areas: 12, edge_to_text: 16, because }: Microsoft's own terms
```

```rust
// diogenes-plan/src/measure.rs, shared: for choices only
pub struct PlanMeasure<T> { pub value: T, pub ground: PlanMeasureGround, pub because: Because }

pub enum PlanMeasureGround {
    /// A guideline or the platform's own app has this very number. `Because::cites` is the place.
    Theirs,
    /// Theirs is another, and we differ on purpose.
    Differs { theirs: &'static str, why: &'static str },
    /// Nobody gives it. What was looked at, so that it can be looked at again.
    Seen { at: &'static str },
}
```

`PlanMeasureGround` answers point 4 with a type. A search for `Seen` lists every number that rests on our eyes; in (c) that is prose inside `cites`.

**The narrowest screen is a fact of the plan too.** The guidelines give it, 360×294 ([adaptive](https://developer.gnome.org/hig/guidelines/adaptive.html)). Today it is a literal in `JOBS_WINDOW`, a comment in `row.rs` and a 274 in a test. One field, `narrowest_screen`, serves all three.

**The realiser** carries out `FitsNarrowestScreen` with an `AdwClamp` around the rows, in `px`, as wide as the narrowest screen less the popover's frame. No wrap constant is needed. The table's "relation" rows had the clamp around the words; the version around the whole row, which does not depend on the 12s at all, was run too: whole at 100 % and 125 % with room of 12, and at 100 % and 150 % with 18. In my sketch the clamp's width was still a constant (344); the realiser has to subtract the frame it measures. That is the unproven part.

### The rows of the motion's table

| Today | Determined by | Where it goes |
|---|---|---|
| wrap at 30 | screen, frame, font | plan: `FitsNarrowestScreen`; no number |
| scroll beyond 480 | nothing | plan, a choice, `Differs { theirs: "270 px", … }`. The reason exists and nobody wrote it down: our rows wrap a path and have a button, and at 150 % one such row alone is 314 high in the sketch, so at 270 its button would be cut. That 480 is more than the 294 of the smallest screen is to be looked at |
| search entry 500 | nothing | plan, a choice, in `sp`; `Seen`. "As Files, more or less" was not confirmed by the research file |
| 7 characters of a folder | Files' constant | plan, `Theirs` |
| 32 folders | our cost in widgets; the rest stay reachable | realiser, as a limit, with its comment |
| columns dialog 400 | nothing | plan, a choice, as the other dialogs' widths are |
| list keeps 80 px | Qt, and the font | plan: "the header and two rows"; the realiser asks the header and the row |
| 500 ms before a row | KDE's trackers ([line 79](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kwidgetjobtracker.cpp#L79)) | plan, `Theirs`, beside GNOME's `unanswerable_for_ms` (`0058`) |
| 200 ms after KDE's window | a race | realiser, named as that |
| 12, 6; KDE's 2, 12 | the platform's habit | plan: one spacing node each |
| picture of 128 | KDE's named size | plan: the name `SizeEnormous` |
| step of 1 | the setting | neither: 1 is the next whole number. If a setting ever wants 10, its declaration says so, for all platforms (`0055`) |

**Pixels:** allowed for a choice that is about the screen; never for anything that holds text. That is `0043`'s ground, applied and not relaxed.

**Files' 40 characters should not be copied.** Files' words are *one line cut in the middle*, at least 300 px wide ([blueprint, 50.5](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-progress-info-widget.blp)). Ours wrap, because a path left behind has to be read whole. A number taken without its circumstances is what `0043` found in File Roller's column widths: "taken over without its reason".

### What a machine checks

1. `xtask layout --check` refuses a numeric literal, or a constant, in a call that lays out, **anywhere in a realiser**. There is no file in which it is allowed. An exception carries `// toolkit: <fault or limit>` on the line, and the check lists them. (c) needs a permitted table, and the check cannot see that a "how much" number was put into it.
2. `xtask verify` opens the jobs popover at the plan's narrowest screen at 100 % **and at 125 %**, and compares each button's bounds with its scroller's. The reading of M3 lists "text that is cut off" among what no check sees; this sees it. It is where the test goes (point 5): it holds the *relation*, needs no 274, and `row.rs` keeps a quick GTK test of the same.

What it cannot see: whether 270 is pleasant.

## 4. Where the proposition fails and this does not

**GNOME, large text.** Somebody with "Large" text on a narrow screen opens the archiver after a crash. The row says that an earlier run left files behind, and "Open Folder" is below the popover's edge. Under (c) the plan states 30 with a reason, the test at 100 % passes, and nothing reports it. Under (e) the words wrap in what there is and the button is whole (run, above).

**Windows, text at up to 225 %.** WinUI scales text up to 225 %, and Microsoft's guidance is: "Don't specify absolute sizes for your controls", let `Auto` and `*` do it, and wrap ([Text scaling](https://learn.microsoft.com/windows/apps/develop/input/text-scaling)). Win-a, told to begin "with the fields filled in" by about five numbers, would write a count of characters or a width for an extraction's words. That contradicts the guideline on the first day. A relation is what `*` *is*. Meanwhile the 8, 12 and 16 that Microsoft does give would sit in the realiser, where a reviewer of `plans/windows` never sees that somebody made one 10.

**macOS, before anything is seen.** The proposition wants the fields filled before Mac-a. But "macOS' own apps have no source to read, and no Apple template was measured". Neither of the two reasons it allows would be available: no source to name, and nothing looked at. A relation ("the words of a job wrap in what the popover leaves") can be stated today and be true. A choice can wait until there is a window.

## 5. What M8 needs before Mac-a and Win-a

The relations; `narrowest_screen` or the platform's equivalent; Windows' spacing node with Microsoft's three numbers. For macOS a spacing node only with a source, or `Seen` once there is a window. **No choice is filled in ahead of a screen.** It is added by whoever first looks, with its ground.

## 6. The price, honestly

- Changing a choice costs a rule row, a baked plan and a digest instead of one line. That is deliberate friction for perhaps six numbers on GNOME, and the number that raised the motion is not among them: it stops being tuned.
- A relation costs realiser code, and "the popover's frame" has to be measured. `0043` paid that price for columns.
- "What determines it" also needs judgement. But it can be *tested*: change the text size and look. "Does this decide how much a person sees?" cannot be, since every measure does. The motion concedes this of the search entry.
- Spacing becomes overridable for a whole app and not for one row. If a row needs its own, that is a further step with a name.

## Not checked

That a popover's frame can be measured before it is shown; our own app at 125 %; a real GNOME Shell; whether settings' `text-scaling-factor` differs in effect from `gtk-xft-dpi`; fonts other than Adwaita Sans; anything on Windows or macOS. That Files itself overruns at 360 was not run.
