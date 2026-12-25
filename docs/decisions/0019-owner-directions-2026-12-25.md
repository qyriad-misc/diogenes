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
