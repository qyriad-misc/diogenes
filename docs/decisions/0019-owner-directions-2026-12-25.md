# Decision 0019: The owner's directions of 2026-12-25

## Status

Decided 2026-12-25 by the project owner, in conversation. Not litigated: these
are the owner's own calls, on questions put to them or raised by them. Their
words are quoted so that later readers argue with what was said and not with
a paraphrase.

## Decision

### D1. When a platform's conventions give no good answer

Asked whether the KDE menu bar should follow Ark's shape (Archive, File,
Settings, Help) or KDE's standard one (File, Edit, …), given that the
standard shape put "open this entry" under Edit beside a second "Open":

> I keep going back and forth on it. It's okay to break individual conventions
> like "Close under File" verbatim if the specific use case makes it confusing
> or poorly applicable, and especially if you can follow the *spirit* of the
> convention in some way. It sounds like KDE's conventions don't account for
> this specific ambiguity, and when the platform doesn't have a good answer
> it's okay to take inspiration from other platforms' (so Windows' and macOS'
> File+Edit menus, in this case). Especially for KDE's menu bar in particular,
> which to me at least seems clearly inspired by macOS' and (less modern)
> Windows' menu bars.

What this fixes, for every platform's idiom rules:

1. A platform convention may be broken **individually and visibly** where the
   use case makes it confusing or poorly applicable, the more so when its
   spirit can still be kept. Such a departure is a rule or an override with a
   stated reason (0001 D5), never a silent one.
2. Where a platform has **no good answer**, a rule may take its answer from
   another platform's convention, preferring the platforms that convention
   descends from. The rule's citation says that this is what it did.
3. For the KDE menu bar specifically: **the standard File and Edit shape
   stays.** Ark's Archive/File shape is not adopted. The ambiguity that
   prompted the question (two things called "Open", one of them under Edit) is
   to be resolved within that shape, by rule and wording, when the entry
   actions gain behaviour (roadmap M5); how is not decided here.

The owner did say they go back and forth on this. Item 3 is therefore the
current answer, not a settled taste; revisit it on their word.

### D2. KDE has a Close action

> Either way, KDE *should* have a "Close" action, I think, which as a KDE user
> I would expect to close the open tab if the window has tabs, or the open
> window if it doesn't, like Dolphin, Gwenview, and Okular (those from memory,
> since we're on macOS right now).

So the KDE plan carries Close as KDE's standard action (File menu, the
standard shortcut), closing the current tab where a window has tabs and
otherwise the window. This reverses the KDE idiom package's choice to follow
Ark and plan no Close. The comparison with Dolphin, Gwenview and Okular was
from the owner's memory; the rule's citation must rest on those applications
as checked, not on this sentence.

Whether Diogenes's windows have tabs at all is not decided here.

### D3. The application id

> For the app ID, use `me.qyriad` instead of `io.github.qyriad`, as that's a
> domain we own and use.

The id is `me.qyriad.Diogenes`. Applied to the definition and the plans on
2026-12-25.

### D4. The licence

> For the license, use EUPL (SPDX `EUPL-1.2`) unless you think there's a good
> reason not to.

EUPL-1.2. No reason against it was found: the project's dependencies and the
toolkits it links are under licences (MIT, Apache-2.0, LGPL) that an
EUPL-licensed work can use, and vendored third-party code keeps its own
licence. Applied on 2026-12-25 (root `LICENSE`, workspace metadata, the
definition).

One fact the owner should have in view, which is not a reason against this
licence in particular: a copyleft licence is enforced through copyright, and
how far code written largely by an AI system is protected by copyright is
unsettled. The US Copyright Office's January 2025 report concludes that
generative-AI output is protected only where a human author has determined
sufficient expressive elements, and that prompts alone do not suffice
([Copyright Office announcement](https://www.copyright.gov/newsnet/2025/1060.html);
read in summary on 2026-12-25; the report does not address software
specifically as far as that summary shows; other jurisdictions were not
checked).

### D5. Continuous integration

> For CI, go ahead and try fixes for the workflow file. The `diogenes` repo is
> your oyster

Agents may change `.github/workflows/` as the work needs.

### D6. Earlier directions, recorded here so they are in one place

- Subagents run on Opus, not the session's own model (2026-12-25).
- Each commit names the model that wrote it, with a line for the session's
  model as well (2026-12-25); the rule is in `CLAUDE.md`.
- "For KDE, we think of Ark and Dolphin, primarily" (2026-12-24), recorded in
  motion 04. D1.3 above qualifies what that means for the menu bar.

## Consequences for other areas

- `diogenes-idiom-kde`: add the Close rule (D2); record D1.3 as the reason the
  File/Edit shape stands; the "no Close, like Ark" rule and its vocabulary
  finding are superseded.
- 0004: its "Consequences" forbade the `.rc` from placing what
  `ui_standards.rc` places; D1.3 means that constraint does not need to be
  lifted.
- All idiom crates: D1.1 and D1.2 are now a stated basis a rule may cite.
- The vocabulary (0002) still cannot say whether an application's windows are
  separate or tabbed; three platforms' rule authors reported needing it. D2
  makes that more pressing but does not answer it.

## Revisit if

The owner changes their mind on D1.3, which they said they might.

## Further directions, later on 2026-12-25

Appended the same day; nothing above was changed. These answer a list of open
questions put to the owner. As above, their words are quoted.

### D7. Tabs

Asked whether Diogenes should have tabs on KDE, like Dolphin, or one window
per archive, like Ark:

> I think so, yeah. It feels slightly surprising that Ark *doesn't* allow
> tabs, so Dolphin/Gwenview/Okular feels like the stronger convention here,
> where tabs and windows can easily be made into each other.

On KDE, open archives can be tabs in a window, and a tab and a window can be
turned into each other. Together with D2 this fixes what Close does there.
What the other three platforms do is for their idiom rules (macOS has native
window tabs through the document architecture, decision 0006). The vocabulary
still has no way for a definition to say that its documents may share a
window; that is now a required addition, not an optional one, and how it is
expressed is a design question to be litigated.

### D8. The icon

> Go ahead and draft a placeholder, thank you

A placeholder icon is to be drafted. It is a placeholder: the real icon is
the owner's to make or commission.

### D9. Credits

> "Qyriad", for now — we'll throw in a special thanks to you ourselves later

The developer name in About dialogs and package metadata is "Qyriad". No
other credit is to be added by agents.

### D10. Help

> Oh gods, I hadn't even considered this, but there are also some per-platform
> built-in help conventions, at least CHM on Windows and KDE has Help Center…
> I guess that can be a stretch goal, and help menus can point to… some kind
> of manual.

For now every platform's Help points at one manual. Using each platform's own
help system is a stretch goal. So the vocabulary needs to be able to say
where the manual is (three platforms' rule authors reported that it cannot),
and the manual has to exist before a Help item can lead anywhere.

### D11. Signing

> We don't have a a Windows certificate, I guess we'll look into that. We do
> have an Apple Developer certificate. Claude Code lets me add "secrets" to
> your cloud environment, but they're specifically for *network* secrets,
> injected by a proxy. I don't know if there's a good way to let you easily
> use it.

The owner holds an Apple Developer identity and no Windows certificate. How a
build is signed without an agent ever holding the identity is an open
operational question; nothing is decided here.

### D12. Confirmed

- A worker process per job by default (0008): "Yep that works".
- The Windows list control (0005) "can still be considered provisional".
- The portable sort order (0003 as implemented: digit runs by value,
  case-insensitive, no folders-first): "Perfect, but also allow a user
  preference to override the sort order or to group folders first". So the
  settings (roadmap M3) gain two things the store must honour: the sort
  order, and whether folders are grouped first.

### Asked by the owner, not yet answered

- "How much do we lose for earlier Windows versions?" (the floor of 0005 D8.3)
- "how much do we lose to support both 6.11 and 6.12?" (the KDE floor of 0004)

The answers given in conversation are recorded in
`docs/research/platform-floors.md`.

## The two floors, answered (2026-12-25, later still)

Appended; nothing above was changed. The owner read
`docs/research/platform-floors.md` and decided:

### D13. Windows

> We agree with your recommendation on Windows: declare 22H2, don't
> intentionally add non-starters for older.

The declared floor stays Windows 11 22H2 (build 22621), as 0005 D8.3 has it.
The app must not contain a check whose purpose is to refuse to start on an
older Windows; where a feature needs a newer build, that feature degrades,
and nothing else does. Older versions are unsupported and untested, not
blocked.

### D14. KDE

> Try compiling against Qt 6.11 and if it works or needs only trivial changes
> then that can be the floor. Otherwise, Flathub will move to 6.12 eventually

The KDE floor becomes Qt 6.11 if the vendored interface and the toolkit crate
build and pass their tests against it untouched or with trivial changes;
otherwise it stays Qt 6.12 and the Flatpak target waits for the runtime to
catch up. The experiment's result decides, and is to be recorded in
`docs/research/platform-floors.md` and as an amendment to 0004.

## Quit on KDE (2026-12-25, after decision 0021)

Appended; nothing above was changed. Decision 0021 item 5 ruled that Quit ends
the whole app on every platform, KDE included. The owner asked whether KDE has
guidelines on several instances as against several windows of one; it has none
(`docs/research/kde.md`, "Instances, windows and what Quit ends"). Their model,
in their words:

> I imagine on macOS the app well and truly only has one instance, and that on
> Gnome and probably Windows opening the app again at least *conceptually*
> opens a new instance, regardless of the underlying process architecture, and
> different windows feel more or less independent.

### D15. On KDE, Quit closes the current window

> I guess for now we'll say quit on KDE should close just the current window

On KDE, Quit (Ctrl+Q) closes the window it was invoked in, with all of that
window's tabs, as Dolphin's and Okular's do. Other windows, and the process
while it has any, stay. This overrules 0021 item 5 for KDE alone: its row
"Quit, Exit" and its note 2 ("Quit on KDE ends the app") no longer hold there.
The other three platforms are as ruled.

"For now" is the owner's: this is the current answer and not a settled taste.

What follows from it, to be built with the rule:

- KDE's Quit and the window's own close button now do the same thing to a
  window. So what 0021 rules for the close button holds for Quit too: one
  `CloseRequested` for all the window's documents, after
  `before_closing_several` where there are two tabs or more (from M2.N), and
  from M2.G one question for the whole close.
- Quit on the last window ends the windows, and with them the app, unless
  something is ruled to keep it alive for its jobs (0010 Deferred 5 and its
  KDE counterpart).
- Nothing on KDE now means "end every window". Whether a script or a session
  manager needs that is for M4 and for session handling to say; the store's
  `QuitRequested` remains for the platforms that use it.

## Ctrl+E on KDE (2026-12-26, after decision 0041)

Appended; nothing above was changed. The definition gives "Extract All" the
shortcut intent primary+E. The macOS and Windows plans drop it, because the
key means something else there ("Use Selection for Find", and Finder's Eject;
File Explorer's search box). GNOME and KDE keep it. The review of what M2
shows (0041) ran Ark 26.12 beside our app and reported that in Ark Ctrl+E
extracts the selection if there is one, where ours always extracts everything,
and left the choice to the owner. Asked "On KDE, should Ctrl+E extract the
selection when there is one, as Ark does?", and after asking what the key
does on macOS and Windows, the owner answered:

> Let's match Ark here, then

### D16. On KDE, Ctrl+E does what Ark's does

On KDE, Ctrl+E extracts the selection where there is one, and everything
where there is none, as Ark's does. It is a rule of the KDE resolver alone:
the definition's intent and the other three plans do not change.

What Ark's Ctrl+E does in full (which of its commands it is bound to, what it
asks, what "the selection" is while a listing has not ended) is read from
Ark's source by whoever builds this, cited in `docs/research/kde.md`, and
followed where our vocabulary can say it. Where it cannot, the difference is
recorded and not papered over.

Told that the plan would have to say what the menus show beside a key that
means two commands, the owner added:

> If nothing selected makes Ctrl+E extract all, then that probably means that
> the "extract selection" menu bar item should turn into "extract all" when
> nothing is selected

So the key belongs to **one** item, whose label and command follow the
selection: it says that it extracts the selection while there is one, and that
it extracts everything while there is none, and Ctrl+E stands beside it either
way. The "probably" is the owner's: if Ark's source shows a reason against it,
that is to be reported to them and not decided for them.

One thing this leaves to whoever builds it, to be answered by what Ark does
and reported: where "extract everything" is reached while something is
selected, so that no command is lost when the item says "selection".

Ark's source was then read (Ark 26.12, `part.cpp`; the building package cites
the lines in `docs/research/kde.md`): Ctrl+E is "Extract", which always opens
Ark's dialog and offers "selected files only" if something is selected;
Ctrl+Shift+E is a separate "Extract All", which clears the selection first.
Ark has two fixed commands and changes no label. Shown that, and asked to
choose between Ark's two fixed items and the one item whose label follows the
selection, the owner answered:

> Let's go with the two items; we agree with your lean

So, on KDE: **"Extract…" on Ctrl+E**, which takes the selection where there is
one and everything where there is none, and **"Extract All…" on
Ctrl+Shift+E**, as in Ark. The one changing item is withdrawn. What Ark tells
inside its dialog, that only the selection is being extracted, we have no
dialog for yet: until there is one, the folder dialog says it (its title or
its button), so that nobody learns it from what landed on disk.

#### Amendment to D16, 2026-12-26: what was built (M2.X)

Everything under this heading is appended; the words above are as they were.
What Ark does, with its lines, is in `docs/research/kde.md`, "Ctrl+E in Ark".

1. **A rule of the KDE resolver**, `kde.action.selection-else-everything`:
   where one action does something to everything, a second does the same to
   what is selected, and the author gave the first some keys and the second
   none, the second has these keys and does the first while nothing is
   selected; the first has them with Shift. The plan says it
   (`KdeWithoutASelectionPlan`), and a conformance check holds it to naming a
   command that needs no selection. A caller can switch the rule off. The
   definition and the other three plans are unchanged.
2. **The names are Ark's, with "…"**, which the guidelines want of a command
   that always asks: "Extract…" and "Extract All…". "Extract" is an override
   of the archiver's for KDE, because the definition's phrase for that action,
   "Extract To", is every platform's.
3. **The folder dialog says which it is**, in its title and on its button:
   "Extract Selection", or "Extract All". The first is an override too.
4. **"Selected" means a selected row**, as in Ark, whether or not anything can
   be done to it yet. While an archive is being read, the key does nothing if
   rows are selected, and extracts everything if none is, as "Extract All…"
   can then. In Ark it does nothing until the archive has been read.
5. **Where it departs from Ark**, beside 4: Ark's dialog lets a person change
   from "Selected files only" to "All files", and ours does not, since a
   folder dialog has no place for it. Ark's "Extract All" clears the
   selection; ours leaves it and does not look at it, because its parameter is
   "everything". The toolbar is as it was, with "Extract All" and "Extract
   Here", where Ark has one "Extract".
6. **The one item that changes its name** was built, and taken out again with
   the owner's answer. It had cost a label in the plan, an exception from two
   conformance checks (C2 and C3) and a place in the menus of its own.
7. **Later on that day, by 0042 section 5:** in item 3 the button of both
   dialogs says "Extract", as Ark's does. The title says which it is, as before.

## Six answers (2026-12-31)

Six questions had gathered: two from decision `0048` section 6, one from
`0061`, two from the review at the end of M3, and one about writing to other
projects. They were put to the owner in one list, as short as they are quoted
here, and the owner answered by number.

### D17. Folders first, where the platform has them first

Asked: "Folders first by default on KDE, GNOME and Windows, and off on macOS?"
(`0048` section 6, question 1, where the full question stands.)

> For Finder, can you initialize from the Finder `defaults` preference for it?
> No strong opinion though — those sound fine

So `group-folders-first` gets its role, `StandardSettingRole::FoldersBeforeFiles`,
and starts on for KDE, GNOME and Windows, as `0048` rules.

For macOS the owner asks for more than "off": the setting should start as
**Finder's own preference** has it, if that can be done. Finder keeps
"Keep folders on top: In windows when sorting by name" as the Boolean
`_FXSortFoldersFirst` in the domain `com.apple.finder` (since macOS 10.12;
the key is from community sources, not from Apple's documentation:
<https://gist.github.com/mixn/782901488fe15ac4394168cec4a571db>,
<https://osxdaily.com/2018/02/26/keep-folders-on-top-sorting-name-mac-finder/>;
the setting itself is Apple's:
<https://support.apple.com/guide/mac-help/mchlp2803/mac>).
Not known, and to be found out on a Mac before M8's settings are built:
whether an app in the App Sandbox may read that domain (the entitlement
`com.apple.security.temporary-exception.shared-preference.read-only` exists
for it, and reports of it working for another app's domain are old and mixed),
and whether Finder's setting means the same as ours (Finder applies it only
while sorting by name). "No strong opinion" is the owner's: if it cannot be
read, or only by an entitlement that App Review would refuse, macOS starts off,
as `0048` has it, and that is reported and not decided again.

This is a new kind of default, one that is read from the system when the
setting has never been set. `0048` section 2 has a rule give a value; here a
rule would give a place to read. Whoever builds macOS' settings says in the
plan which it is, with its `Because`; if that needs more than a field, it is a
motion.

Motion 50 (where folders go when an order is turned round) was held for this
answer and can now be litigated.

### D18. On GNOME, names stand as in Files

Asked: "On GNOME, names sorted as in Files?" (`0048` section 6, question 2.)

> Sure

So the rule `gnome.collection.order-of-names` says `AsInFiles`, for both
choices of the setting, as `0048` rules. The other three platforms keep the
portable order.

### D19. A cancelled job says what it left behind

Asked: "Should a cancelled job say what it left behind?" The reviewer of GNOME
had cancelled an extraction, found 169 folders that it had already made, and
nothing that said so (`docs/research/m3-gnome-looked-at.md`).

> Sure

What it says, where, and whether "left behind" counts what was finished before
the cancel or only what is unfinished, is not answered by this and has no
ruling: `0033` tells of unfinished files, and `0058` of a cancelled job "that
left something behind" in that sense. It is a motion.

### D20. A name that is only blanks is made visible

Asked: "Should a name that is only blanks be made visible?"

> Definitely in some way. Possibly display as-is in the main contents list, but
> hover text or inspector windows show an escaped version, or something

So it is to be visible; how is the owner's sketch and not their ruling ("or
something"): the list shows the name as it is, and the places that tell more
of one thing (a tool tip, the side pane or panel, Properties, the inspector on
macOS) show a form in which the blanks can be seen. Which characters this
covers beside the space (other blank and invisible ones, a trailing space, a
line break), what the escaped form is on each platform, and what a screen
reader hears, is a motion.

### D21. Reports to other projects are drafted for the owner first

Asked: "May I report the KIO name-taken dialog fault to KDE, and file the
libqt6c `QString&` issue upstream?"

> Can you draft the reports to me?

Nothing is sent to another project by an agent. A report is drafted in
`docs/upstream/`, with what was run and where it can be read in that project's
source, and the owner reads it and decides whether, where and under whose name
it goes.

### Asked and not answered

"On KDE, should extracting a folder that a search shows on the way extract the
whole folder, as Ark does?" (`0061`, Deferred 1.) The owner asked what was
meant. Until it has been explained and answered, `0061` stands: the folder
stands for what is shown of it.

### How many agents at once

Told that the evening of 2026-12-27 had used a whole allowance with up to nine
agents at a time, and asked whether fewer should run in parallel:

> And yeah, don't stop any agents now, but in general try to keep a few fewer
> running in parallel for extended periods of time.

## One more answer (2026-12-31, later)

### D22. On KDE a folder in a search is the whole folder, as in Ark

The question left under "Asked and not answered" was explained with an archive
of `docs/a.txt` and `docs/deep/b.txt` and a search for "b.txt": the tree shows
`docs`, `deep` and `b.txt`; with the row `docs` selected, Ark 26.12.0 extracts
`docs/a.txt` too (run: `docs/research/kde-idiom-rules.md`, "What Ark extracts of
a folder that a search shows"), and ours would have extracted `docs/deep/b.txt`
alone. Asked "On KDE, should extracting a folder shown by a search take the
whole folder, as Ark does?", with the answers "Whole folder like Ark" and "Only
what is shown" to choose from, the owner chose:

> Whole folder like Ark

What follows is in `0061` under "Amendments" and in `0003` amendment 76. In
short: on KDE a folder row stands for the folder and everything in it, in a
search as without one; the row still says "1 of 2 files" (`0061` section 7),
which now tells that more will come out than is shown. Nothing was asked or
answered about macOS, which stays as `0061` left it until M8 has looked at
Finder (`0061` Deferred 2).

## What was left open in D19 and D20 (2026-12-31, after decisions 0070 and 0071)

Appended; nothing above was changed. Both were motions, and are decided. Neither
is built (roadmap M3.AN and M3.AO). (2027-01-01: M3.AO is.)

### To D19: decision 0070

"Left behind" is read as both, what was finished and what is unfinished, and in
the types the two stay apart. A job that was cancelled, or failed, says how many
finished things it left in place, if it left any or if nobody can know. It is
said in the quiet place, it never interrupts, and it stays until somebody closes
it or its window. What is unfinished is told as `0033`, `0058` and `0059` have it.

### To D20: decision 0071

As in the owner's sketch: the list shows the name as it is, and the side pane or
panel, the tool tip and what a screen reader hears spell out what is hidden in
it, `report.pdf␣`. Which characters count, and when, is in `0071` section 2.
"Properties" in D20 gets nothing: ours is about the archive and has no name on
it. Whether the owner wants a sign in the list too, for a name with nothing to
see, is asked again when they can be shown screenshots (`0071` Deferred 1).
