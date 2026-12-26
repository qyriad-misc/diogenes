# Motion 31 — Must macOS' alert for a taken name have "Cancel" or "Stop"?

(Referred by `0041` "Referred to litigation" row 2; it touches `0028` items 1, 4 and Deferred 2, and
`0039` item 4. Due before M8.Mac-d.)

## Question
*An extraction on macOS finds a name taken, and asks "Do you want to replace it?". One button
deletes a file. Which button says "no, and stop this"?*

The plan has "Replace" (marked destructive), "Keep Both" and "Skip", a checkbox "Apply to All", and no
button with Escape (`crates/diogenes-idiom-macos/src/standard.rs`, `name_taken`). Escape leaves the question open and the job goes on
(`0028` item 1). To stop, one leaves the question and cancels in the job's row, in the progress window
or in the document's. There is no macOS frontend: nobody has seen this alert.

Apple, read for this motion ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)):

- "If there's a destructive action, include a Cancel button to give people a clear, safe way to avoid the action."
- "Always use the title “Cancel” for a button that cancels an alert's action."
- "In all platforms, alerts display a title, optional informative text, and up to three buttons."

Finder's own is reported by its users as "Keep Both", "Stop", "Replace", with "Skip" in place of
"Keep Both" for several items ([thread](https://discussions.apple.com/thread/255040709); cited by `0028`,
not checked again, and Finder was not run). What Finder's Escape does is **not known**.

`0028` ruled "leaves the question" for macOS because "Nobody could establish what Finder and Explorer
do", and says in its Deferred 2: "If either stops, and shows a button that says so, give that
platform's “name taken” dialog the same by changing its plan." Apple's first sentence above was not
before it.

Fixed and not to be reargued: the rule of `0028` item 1 (Escape presses the button called "Cancel"
if there is one, and else leaves the question); stopping is `JobControl::Cancel` and no answer
(item 2); a cancelled `StagedRoot` job keeps nothing (item 7); the forms of `0039`.

## Proposition (a strawman, written to be attacked)
**"Cancel" takes the place of "Skip".**

1. The buttons are "Replace", "Keep Both", "Cancel". "Cancel" stops the job and has Escape.
2. "Skip" is what the checkbox makes of it: with "Apply to All" checked, "Cancel" reads "Skip All".
3. "Entry failed" stays as it is: nothing there is destructive.

## What a ruling must decide
1. Whether Apple's sentence means the job or the replacement: "Skip" avoids the destructive action
   and is safe, under another name.
2. Three buttons or four, and which one goes. A pop-up, a second step or the Option key are ways to have more.
3. The word: "Cancel", by the guideline, or "Stop", by Finder.
4. What Escape does then, by `0028` item 1, and whether that loses finished work.
5. Whether to wait for row 8 of `0039`'s spike, which looks at Finder, and what holds until then.

## Things the advocates should weigh
- A button whose meaning changes with a checkbox (item 2 above) is a trap. GNOME's "Replace" becomes "Keep Both" with the expander, but there the harmless one appears.
- Without "Skip" nobody can leave out one file of forty.
- On GNOME the same question has "Cancel", because Files has it, and Escape stops the job. A stop is
  cheap where a name is taken, says `0028`: it "nearly always means a merge into an existing folder, which is `PerFile`".
- The row's Cancel is always there under `0039` item 2.2, in reach and not covered, when the question has a window of its own. Over a document it is a sheet, and the row is behind it.
- `NSAlert` gives its first button Return by itself, and here that is "Replace" (`0041`, "What later packages will meet"). A default button that is safe would settle that, too.
