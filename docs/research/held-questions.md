# Platform facts behind the held motions

**As of 2026-12-27.** Motions 47 to 52 (`docs/decisions/motions/`) are litigated later. This file says what their facts rest on and how to see whether they still hold; the tables with the links are in the motions.
**Nothing here was run.** Sources were read as published that day: KDE Frameworks 6.33.0, Plasma 6.8.0, Dolphin, Ark and baloo-widgets 26.12.0, Files (nautilus) 50.5, libadwaita 1.9.2, Qt 6.11, and `main` or `master` where that is said.
Confidence: high for what a source says, medium for what follows from it on a screen, low for accounts by users.

## A copy that makes no progress (motion 47)
- **`KJob` announces a speed of 0 by itself**, five seconds after the last `emitSpeed` (`kjob.cpp`, `speedTimeout`). `KWidgetJobTracker` and `KStatusBarJobTracker` write "Stalled" for 0. In the second the word is behind the bar in the mode `ProgressOnly`, until somebody clicks on it (`eventFilter`).
  A paused job has no speed either, so the word cannot tell the two apart.
- **Plasma** shows no word: `JobDetails.qml` leaves the line out unless `speed > 0`.
- **Files** makes its line only when progress is reported, so it stands still (`nautilus-file-operations.c`, `report_copy_progress`).
- Apple's page on progress indicators and Microsoft's older one on progress bars both ask for words when something stalls. GNOME's and KDE's pages do not mention it.
- **Unknown:** Finder's and Explorer's words.

*To falsify:* extract an archive to a FUSE mount whose writes never return, under each desktop, and look after ten seconds.

## What lists call their columns (motion 48)
- Dolphin and Files say "Modified" and "Type". Ark says "Date", and has no column for the type; its sizes are "Original Size" and "Compressed Size".
- **Finder has two words for one thing:** "Date Modified" as an order and, by all accounts, over the column, and "Modified" in Get Info. "Kind" is in both.
- Explorer: "Date modified" and "Type", by accounts alone. No page of Microsoft's was found that lists the titles.

*To falsify:* one look at a list view and at an info panel on each hosted runner.
