# Motion 30 — What gives way when a window on GNOME is narrow?

(Referred by `0041` "Referred to litigation" row 1; it touches `ColumnStanding` (`0002` D9), `0010` D4 and the
rule `gnome.column.width-by-value`. Due before M3.D, which completes GNOME's tables.)

## Question
*Half of a small screen is about 460 pixels. There the name of a file in an archive is one letter
and three dots. What should be left out, or made smaller, and who says so?*

The plan has "Name" expand, "Size" fixed at 150 and "Modified" at 250, and a width of 890 for the window
(`plans/gnome/outline.txt`). At 460 the two keep their 400, and the name has 60: "$… t"
(`docs/milestones/m2/gnome-narrow.png`). `GnomePlanCondition::WindowNarrowerThan` exists and only the
header bar uses it. The definition says of a column that it is `Identifying`, `ShownByDefault` or
`AvailableOnRequest`, and nothing about which goes first.

GNOME: "Apps that are appropriate for a phone form factor should scale down to 360×294px"; the
smallest display that all apps should support is 1024×600; breakpoints "can be used to
switch between different UI layouts depending on the available space"
([adaptive](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/guidelines/adaptive.rst)).

**A correction to `0041`.** It says that "Files drops columns". It does not. Files 51.1 was
run for this motion on 2026-12-26 under `tools/headless-run --desktop gnome`, in its list view, at 1000, 460
and 360 pixels: "Size" and "Modified" are there in all three, 64 and 106 pixels wide, and the name has
the rest. At 360 it reads "Quar… rd.txt", with the ellipsis in the middle, so that the ending shows
(`docs/milestones/m2/files-460.png`, `files-360.png`). In its source at 50.5 a column is shown or hidden by the
user's settings and by nothing else (`apply_columns_settings` in
[nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/nautilus-list-view.c)). So our columns are
wide by our own choice: 400 pixels where Files needs 170.

Fixed and not to be reargued: a `GtkColumnView` (`0010` D4); a realiser decides nothing about
idiom (`0001` D4); a person can resize the columns.

## Proposition (a strawman, written to be attacked)
**A column says from which width on it is shown.**

```rust
pub struct GnomeColumnPlan { /* … */
    /// `GnomePlanCondition::Always`, or from this window width on.
    pub shown: GnomePlanCondition,
}
```

1. "Modified" is shown from 600sp on and "Size" from 450. The name always is.
2. Which goes first follows from the order in the definition: the last goes first.
3. Whoever hides or shows a column by hand (M3.G) has the last word at every width.

## What a ruling must decide
1. Whether anything is hidden at all, or whether the fault is only the widths: columns as wide as
   their content, as Files has them.
2. If hidden: by which number, whose, and in what order.
3. The least width of the name, and where its ellipsis is.
4. What a sort by a hidden column shows, and how a person reaches what is hidden.
5. The least size of the whole window, and whether 360 is a goal for an archive manager.
6. Whether KDE, macOS and Windows get the same, or their rows stay.

## Things the advocates should weigh
- Our "Modified" shows a date and a time in full; Files writes "Today, 13:08". The width follows from the format, and so may the remedy.
- The widest cell of a hundred thousand is not known without looking at them all. Files' columns
  follow the cells that are on the screen, or a width of their own: this was **not** found out.
- A width that follows the content moves while one scrolls. Did Files' do so? Not tried: the folder had four rows.
- `sp` grows with the user's text size, so a condition in it helps whoever has large text, at any window width.
- What M3 adds (a location bar, a detail pane, a search) wants room as well. Which of these goes first is the same question.
- A two-line row in place of columns is what GNOME's phone apps do; it gives up the headers by which one sorts.
