# Motion 69 — What becomes of a width that somebody dragged, on macOS and Windows?

Due before: M8.Win-c and M8.Mac-b

**Finding: mend, no litigation.** For Windows the rulings' own texts decide it. For macOS they decide what has to be true, and `0056` has already named the way for when AppKit cannot do it. The words of the amendments are below. The proposition is there in case somebody disagrees.

(Found while `0067` was put into the roadmap. Written on 2026-12-31. The code and the vendors' documentation were read; nothing was run, and there is no realiser on either platform yet.)

## Question
*Somebody drags "Size" to 200. Next month they choose a larger text, or move the window to another screen, or start the app again. Is "Size" still 200? And "Modified", which they never touched: is it as wide as a date needs now, or as wide as it was on the day of the drag?*

## What the code does today (read)
- `MacosColumnPlan::width` is "Its width in points until the user changes it", `WindowsColumnPlan::width` "`LVCOLUMN.cx` until the user changes it, in effective pixels" (`crates/diogenes-plan/src/macos.rs:723`, `windows.rs:611`). `0067`'s types are not built.
- `PlannedWidthMemory::Kept` on both (`crates/diogenes-idiom-macos/src/standard.rs:291`, and Windows' likewise by `0056`).
- `KeptColumn { id, is_there, width: Option<u32> }` is built, and is used by GNOME and KDE. **A column without a width can be written already.**

## What has been ruled
- **`0067` section 2:** both types say "How wide a column is until the user changes it". Bytes, dates, shares and flags are `WidestOfFormat`. For M8.Win-c: "Measure again when the text size, the DPI, the font or the locale changes."
- **`0056` section 4:** widths are kept on both. On Windows in effective pixels; on macOS "AppKit writes it". "If a run shows that this cannot be told apart, macOS writes `KeptColumns` itself, under the same name, and the plan does not change": this is said of the sort.
- **`0056`, "Why":** "KDE's, macOS' and Windows' plans are in pixels to begin with, so there nothing is lost by it."
- **`0062` section 4, KDE:** "A drag makes that column the person's. Only its width is written"; "nor its unit: a drag is a distance on this screen. A larger font does not change it"; "A double click on an edge gives that column back to the plan". Its "Why": "A drag of one column is about that column."
- `0062`, "Consequences": of `0056`'s reason "nothing is left for KDE; section 4 has the new one".
- The owner has said nothing of it.

**What follows**

| Asked | Decided by |
|---|---|
| Is a dragged column measured again? | **No.** The width that is measured is "until the user changes it" |
| Are widths still kept, though the plan is no longer in pixels? | **Yes.** `0067` did not change `Kept`. KDE has the same case, a measured plan and kept widths, and `0062` gave the reason: a drag is a distance on this screen |
| Is a column that nobody dragged measured again? | **Yes**, by the same half sentence |
| Which widths are written? | The dragged ones. Any other would come back as a number, and "until the user changes it" would be false of a column that nobody changed |
| A larger text, another DPI | the dragged width stays in its unit: effective pixels grow with the DPI and not with the text |

Only the last sentence of the first quotation from `0056` and "AppKit writes it" stand against that.

## What the platforms do
`docs/research/macos-idiom-rules.md` and `windows-idiom-rules.md`, 2026-12-31.
- **Windows** tells a person's drag (`HDN_ENDTRACK`, "the user has finished dragging a divider") from any other change (`HDN_ITEMCHANGED`), and has a double click on the divider.
- **AppKit** with `autosaveTableColumns` "saves the table column width, the table column order, any applied sort descriptors, and the table column hidden state", and at the next start sets the widths to match. It does not say whose a width was, and setting `width` posts the same notification as a drag. **So once AppKit has saved, a date's column has the number of that day,** in whatever text size and locale the app has by then. That is the hole, and it is there from the first drag of *any* column, or from the first save.
- `NSTableHeaderView.resizedColumn` has the column that a person is resizing, and -1 otherwise. So the app can know what AppKit does not write down.
- Finder and Explorer: not verified, and nothing here rests on them.

## The options for macOS
**(a) `KeptColumns`, written by the realiser**, under `remembered_as`; `autosaveTableColumns` stays off.
*Cost:* order, hidden columns and dragged widths are written by some lines of the realiser, with the type that three platforms use. *Gives:* what is true on the other platforms. AppKit no longer restores a sort that nobody wants, so `0056` Deferred 2 has no object.
*Against:* it leaves the platform's own memory, which the brief for `0056` had won.

**(b) AppKit's memory, and beside it a list of what was dragged.** After AppKit has restored, the realiser measures the columns that are not in the list.
*Against:* two records of one thing, which can disagree; and it needs the realiser to notice each drag, which is all that (a) needs.

**(c) AppKit's memory as it is.**
*Against:* `0067`'s type is then untrue on macOS after the first start.

(b) is what "AppKit writes it" would need, and is more than (a). The way of (a) was named in `0056` for the case that AppKit cannot tell two things apart. This is such a case, and Apple's text shows it without a run.

## The words of the amendments
- **`0056`, to section 4, macOS and Windows:** "As on KDE (0062 section 4): a drag makes *that* column the person's and no other, only its width is written, and a double click on the divider gives it back to the plan. A person's width is a distance on this screen: a larger text, another font or another locale does not change it, and it is not measured again. On Windows its unit is the effective pixel, so it follows the DPI."
- **`0056`, the row of macOS in the table of keys, and "macOS and the sort":** "The realiser writes `KeptColumns` under the name in `remembered_as`, and `autosaveTableColumns` stays off. AppKit saves every width and does not say which a person chose (<https://developer.apple.com/documentation/appkit/nstableview/autosavetablecolumns>), so a column that is measured would come back as a number. Deferred 2 has no object any more. The old text stands as history."
- **`0056`, "Why", "No widths on GNOME":** "Of 'KDE's, macOS' and Windows' plans are in pixels to begin with' nothing is left since 0062 and 0067. Widths are kept there because a drag is a distance on this screen (0062)."
- **`0067`, to section 2:** "Until the user changes it: a column that somebody dragged is not measured again, at no change of text size, DPI, font or locale. Every other is (0056, amended)."
- **`docs/roadmap.md`,** M8.Win-c and M8.Mac-b: "Not said by 0067" goes. For Win-c: a drag is `HDN_ENDTRACK`. For Mac-b: a drag is what `resizedColumn` says, looked at on the runner; the line for 0056 Deferred 2 goes. For both a test: "Size" dragged, the text made larger, started again: "Size" is as dragged, "Modified" fits its date, and only `size=` is written.
- The comments of `column_memory` in `crates/diogenes-plan/src/macos.rs` and the citation in `diogenes-idiom-macos/src/standard.rs:296` follow.

## Proposition (a strawman, written to be attacked)
**On macOS and Windows, as on KDE, a column is measured until somebody drags it, and from then on it alone has their width, in the unit of the screen, until they give it back.** Only such widths are written. AppKit's own memory cannot say which these are, so macOS writes `KeptColumns` as the others do.

## What a ruling must decide
Only if this is litigated: (a) to (c) for macOS; whether a dragged width shall follow the *text size* on Windows, where that is a setting of its own; and whether widths are kept there at all, now that the plan has no pixels: GNOME keeps none for that reason.

## Things the advocates should weigh
- **The strongest point against the finding is GNOME.** `0056` keeps no widths there "because they are measured from the font (0043)", and by `0067` that is so on macOS and Windows too. What stands against it: KDE has been such a case since `0062`, and nobody took its memory away; and the platform's own memory of widths is what a person on macOS has in other apps.
- macOS widens the outline column when a folder opens (`autoresizesOutlineColumn`). `0062` writes "the dragged width, and never the grown one". Whether AppKit lets us tell them apart is M8.Mac-b's to look at, as its row says already.

## Meanwhile
Nothing is built on either platform, so nothing is wrong for anybody.

## Not checked
Everything on a real machine: whether AppKit writes all widths at the first drag or sooner; whether `resizedColumn` is still set in the last notification; whether `HDN_ENDTRACK` reaches the list's parent; whether a key resizes a column.
