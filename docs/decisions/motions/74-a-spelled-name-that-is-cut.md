# Motion 74 — On KDE, how does a spelled-out name stand in the side panel when there is no room for it?

(Raised by the builder of M3.AO on 2027-01-01: `0071` amendment 2, "What it costs, and it is not little". Facts read on 2027-01-01.)

## Question
*A file is called `over<U+202E>txt.exe`: a character without a width turns the rest of its name round, so that it reads like a text file. `0071` has the side panel say so, with a second row, "Name, spelled out: over⟨U+202E⟩txt.exe". In KDE's panel at its first width both rows read "over....exe". The one thing the second row is there to show is what was cut out of it. How should it stand?*

It has lasting shape: what a cut may take from a text that exists to show what cannot be seen, and whether one fact of a panel may be laid out differently from the others.

## What happens today

| | | How it is known |
|---|---|---|
| KDE's panel, first width, `over<U+202E>txt.exe` | "Name: over....exe", "Name, spelled out: over....exe". The label of the second row takes more than half of the panel | **seen** by the drafter: `docs/milestones/m3/kde-name-spelled-panel-202e-tip.png` |
| the same, pointer resting on the value | a tool tip, "over⟨U+202E⟩txt.exe", whole | the same picture |
| the same, panel dragged wider | whole | `kde-name-spelled-panel-202e-wide.png`, by the builder's account |
| `report.pdf␣`, `␣␣␣`, anything hidden at an end | seen, since the cut is in the middle | `kde-name-spelled-panel-report.png`, `-blanks.png`, by the builder's account |
| the hostile name, 21,845 × U+200F | "⟨U+2...845⟩"; the panel does not get wider | `kde-name-spelled-panel-hostile.png`, by the builder's account |
| GNOME's pane | the spelled form in lines, broken anywhere; nothing is cut | `gnome-name-spelled-pane-report.png`, seen by the drafter; `-pane-202e.png` |
| the keyboard | reaches no tool tip | not tried; Qt shows tool tips for the pointer |

## What has been ruled

- **`0071`** sections 3 and 4: the side pane shows the spelled form as a fact of its own, `name-spelled`; the list goes on showing the legible name. The owner's words (`0019` D20): "hover text or inspector windows show an escaped version".
- **`0071` amendment 2** (by the builder, filling a gap): in KDE's panel the spelled form "is treated as the name is: one line, cut in its middle, whole in its tool tip and in what is copied", because there is no place in it where a line could end, and to give it such places "we would have to put characters without a width between its letters, and whoever copies it would copy them." It names the cost and says: "Whether the panel should rather have this one value below its label, over the whole width, was not decided here."
- **The rule `kde.detail.values-in-lines-and-a-name-in-one`** (`0025` amendment 60, `0054` amendment 11): in KDE's panel values stand in lines and the *name* in one, cut in its middle.
- **KDE's guidelines**, as `0074` quotes them: nothing important in a tool tip alone.

## The options

**(a) As built.** The tool tip and a wider panel have it.
*Costs* nothing. *Against:* the row fails exactly for names whose hidden part is in the middle, which is where a direction override has to be to deceive; and a tool tip is the pointer's.

**(b) This one value stands below its label, over the whole width of the panel,** still one line, cut in its middle.
*Gives* about twice the room: `over⟨U+202E⟩txt.exe` fits. *Against:* a longer name is cut as before; one fact is laid out unlike its neighbours, which the plan has to say.

**(c) The cut spares what is spelled.** Where the spelled form does not fit, ordinary characters go first and the signs for what is hidden stay: "ov…⟨U+202E⟩…exe". The store, which knows which parts it spelled, says so; the realiser, which knows the width, cuts.
*Gives* the hidden character at any width at which the sign itself fits. *Against:* a new kind of cut that no KDE app has; the store's `spelled_text` has to give its parts and not one string; with many hidden characters it still has to choose (the hostile name is nothing but signs).

**(d) In lines, broken wherever the line is full,** as on GNOME, with the breaks put in by us from the font's measures, and what is copied taken from the fact and not from the label.
*Gives* everything, at the price of height. *Against:* `QLabel` breaks at words only, so the lines are ours to compute at every change of width; the hostile name would be hundreds of lines unless it is also capped; amendment 2's objection about copying holds unless copying is ours too.

**(e) Both rows in one:** no second row on KDE; the "Name" row itself shows the spelled form when something is hidden.
*Against:* `0071` section 3 rules two facts, and the legible name is what the list shows and what somebody looks for.

## Proposition (a strawman, written to be attacked)
**Options (b) and (c) together.** In KDE's panel the fact that is another form of the name stands below its label over the panel's whole width, in one line; and where it does not fit, what is cut is taken from the ordinary characters, so that every sign for something hidden is kept as long as the signs themselves fit. If they do not, the first and the last are kept and the number of those left out is said between them. The tool tip and what is copied are the whole spelled form, as now. The plan says both (where the value stands, and what its cut spares), each with a `Because`; the store gives the spelled form as parts.

## What a ruling must decide
1. Which option or mixture.
2. If the value stands elsewhere than its neighbours: how the plan says it (`KdeDetailPlan`, per fact or by `another_form_of`), and what the label is then.
3. If the cut spares the signs: the type by which the store gives the parts, who cuts, what is shown when the signs alone do not fit, and that the result cannot be taken for the name itself.
4. Whether anything changes for the "Name" row, for the tool tip's limit (`0071` amendment 3), or for GNOME, Windows and macOS. (GNOME shows it in lines today. Windows and macOS have the fact in their plans and no front end yet.)
5. Whether the keyboard gets to the whole form in KDE's panel at all, and how.
6. Which package builds it, and the amendment to `0071`.

## Things the advocates should weigh
- Look at what KDE's own panels do with a value that has no place to break: Dolphin's information panel and its "Properties" dialog, with a long name without blanks. Not looked at for this motion.
- Whether `QLabel` with `Qt::TextSelectableByMouse` copies what is shown or what was set, when the shown text was cut by us.
- `fit_for_a_tooltip` in the store already takes the middle out of a text that is too long; (c) is a relative of it, by width and not by count.
- The hostile name: whatever is ruled has to be linear in the length of the name, as `spelled_text` is (351 µs for 21,845 × U+200F).
- `0062` amendment 13 and `0054`: the panel has a width that somebody may have dragged, and is as wide as its widest label. A label "Name, spelled out:" made the other values narrower (M3.AO's report: dates now take two lines there).
- A screen reader is told the fact whole, whatever is drawn (`docs/milestones/m3/kde-name-spelled-orca.txt`).

## Meanwhile
As built: one line, cut in its middle; the tool tips have it whole.

## Not checked
Dolphin's and Ark's panels were not run. What `QLabel` copies was not tried. No real Plasma session. Whether a person notices a cut "over....exe" in the second row at all was asked of nobody.
