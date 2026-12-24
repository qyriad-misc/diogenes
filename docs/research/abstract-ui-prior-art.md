# Prior art for a semantic UI abstraction

**As of 2026-12-24.** Research only; no design is chosen here. This file feeds
the litigation of the abstraction's shape (see `VISION.md`: "the abstraction is
semantic, not visual").

**Scope.** Systems that take one platform-neutral description of an
application's interface (actions, documents, collections, selections, jobs,
settings) and *adapt* it to each platform's idioms using that platform's own
toolkit; plus Rust prior art for "shared core, native shell"; plus what the
four HIGs require such a description to be able to express.

**Versions checked** (documentation as served on 2026-12-24): Apple HIG and
SwiftUI/AppKit/UIKit reference (macOS 26-era; HIG change logs dated up to June
2026); Qt 6.12 documentation; KDE Frameworks 6 (`kxmlgui`, `kconfig` master) and
the KDE HIG (source last committed 2026-12-14); GTK 4.25.2 docs, GTK 3 docs,
GNOME HIG (libadwaita era); Windows App SDK docs (monikers up to 2.0) and the
older Win32 "UX Guide"; crates.io metadata for every Rust crate named.

**How claims are marked.**

- **[verified]** — I fetched the primary source today and the statement is a
  quote or close paraphrase. Where a quote was extracted from a page by an
  automated summariser rather than read raw, it says "(via summary)".
- **[secondary]** — from a secondary source fetched today (news coverage,
  someone's roundup, a search-result abstract).
- **[memory]** — from my own prior knowledge, not re-fetched today. A URL is
  given where the claim can be checked, but treat it as unverified.
- **[unknown]** — I looked and could not establish it.

Method notes that matter for falsifying this file: Apple pages were read from
their JSON endpoints
(`https://developer.apple.com/tutorials/data/documentation/<path>.json` and
`.../data/design/human-interface-guidelines/<page>.json`), which is the same
content the public pages render. Microsoft and GNOME pages were fetched as HTML
and stripped to text. KDE HIG pages were read as Markdown source from
`invent.kde.org/documentation/develop-kde-org` (`content/hig/*.md`). Source
files (Qt, GTK, KDE, muda) were read from `raw.githubusercontent.com` mirrors.
The GitHub REST API was not available in this session, so repository *layouts*
(Transmission, HandBrake, VLC, Ghostty) are from documentation and secondary
sources, not from listing the trees.

---

## 0. The short version

1. **The academic field that tried exactly this (model-based UI development)
   did not fail for lack of vocabulary; it failed on control and
   predictability.** The standard critique (Myers, Hudson & Pausch 2000) is
   that generated interfaces were unpredictable, had a low ceiling, were worse
   than hand-built ones, and required learning a new language. Every one of
   those is a live risk for this project.
2. **Industry never adopted full "task model → generated UI", but it adopted a
   narrow slice of it everywhere: the command.** All four target platforms have
   a native object that means "a thing the user can do, independent of where it
   is shown" (AppKit target-action + validation, WinUI `ICommand` /
   `XamlUICommand`, `GAction` + `GMenuModel`, `QAction` + KXMLGUI). That slice
   has a 30-year good track record.
3. **SwiftUI is the closest mainstream prior art** for semantic placement
   (`ToolbarItemPlacement.primaryAction`, `.confirmationAction`,
   `CommandGroupPlacement.appSettings`, `Settings`, `DocumentGroup`) — and it is
   also the best-documented cautionary tale: in mid-2026 experienced Mac
   developers are still writing that SwiftUI "only makes it easy to develop bad
   apps" on the Mac, for reasons that are about *behavioural depth*, not
   placement.
4. **Nothing found does the whole thing.** Qt, wxWidgets, GTK, Eto and Toga
   each relocate a *handful* of well-known items (About/Preferences/Quit) per
   platform; Rust's muda offers a predefined-item catalog with per-platform
   holes and leaves the structure to `#[cfg]`. KXMLGUI, Eclipse, VS Code and the Windows Ribbon separate
   commands from placement declaratively but target one platform. No system
   found maps one semantic app description onto AppKit + WinUI + libadwaita +
   KDE Frameworks idioms. The Rust ecosystem has widget-level native wrappers
   (`winio`, `libui`) and logic-sharing cores (Crux), and nothing in between.
5. **Every shipping "genuinely native on several desktops" app found writes
   each UI separately by hand** over a shared core (Transmission, HandBrake,
   VLC, Ghostty). The costs they report are (a) a second or third language and
   (b) bugs at the core/toolkit boundary — Ghostty's author has written the GUI
   "from scratch" five times.
6. **The HIGs disagree on almost every axis, including ones that look like
   string formatting**: whether the settings command has an ellipsis, whether
   menu items are title-case, whether Cancel is left or right of OK, whether a
   context menu hides or disables unavailable items, whether Quit exists as a
   menu item at all. Section 5 is the list.

---

## 1. Academic model-based UI development (MBUID)

### 1.1 What the literature defines

**CAMELEON Reference Framework (CRF).** Calvary, Coutaz, Thevenin, Limbourg,
Bouillon & Vanderdonckt, "A Unifying Reference Framework for multi-target user
interfaces", *Interacting with Computers* 15 (2003) 289–308,
DOI 10.1016/S0953-5438(03)00010-9
(<https://research.dial.uclouvain.be/handle/2078.5/49592>). It "structures the
development life cycle into four levels of abstraction: task and concepts,
abstract user interface, concrete user interface and final user interface"
[secondary: abstract as indexed]. The W3C note that standardised the
vocabulary (<https://www.w3.org/TR/mbui-intro/>, Working Group Note,
2014-01-07) defines them as follows [verified, via summary]:

| Level | W3C definition | What it would be in this project |
|---|---|---|
| Task & Domain | "hierarchies of tasks that need to be performed on/with domain objects" | "Extract the selection", "an archive contains entries" |
| Abstract UI (AUI) | expressed in Abstract Interaction Units, "independent of any implementation technology or modality" | the central definition |
| Concrete UI (CUI) | Concrete Interaction Units, "modality-dependent, but implementation technology independent" | "a graphical toolbar button" — *no obvious counterpart here; see 1.4* |
| Final UI (FUI) | "implementation technology dependent source code" | the `NSToolbarItem`, the `AdwHeaderBar` child |

The same note defines **context of use** as three models — *user*, *platform*
("an integrated collection of software and/or hardware technologies"),
*environment* — and names the transformations: **concretization** (down a
level; the 2003 paper calls it *reification* [memory]), **abstraction** (up),
**translation** (same level, different context of use) [verified, via summary].

**Abstract Interaction Objects / Units.** The idea that a control has a
toolkit-independent identity ("a thing that picks one of N") originates with
Vanderdonckt & Bodart, "Encapsulating knowledge for intelligent automatic
interaction objects selection", InterCHI '93 [memory; cited by the W3C note].
The W3C Abstract UI note (<https://www.w3.org/TR/abstract-ui/>, 2014-04-08)
gives the modern metamodel [verified, via summary]: an AIU is "the basic unit
for expressing any piece of interaction"; elementary facets are
`DataInputOutputSupport`, `DataSelectionSupport` (zero/one/many from a list),
`TriggerSupport` ("allows to trigger an event", with a boolean
`requiresConfirmation`); AIUs carry `frequency` ("frequency of usage per time
unit"), `role` (grouping, navigation, confirmation, …) and a `repetitionFactor`.
It has **no explicit importance/priority attribute**; `frequency` and
`isRelevant` are the closest things.

**Plasticity.** Thevenin & Coutaz, "Plasticity of User Interfaces: Framework
and Research Agenda", INTERACT '99 (<https://iihm.imag.fr/publication/TC99a>).
A plastic interface is one that can "adapt to changes of the context of use
while preserving a predefined set of usability properties" [secondary: wording
from the 2003 paper's abstract]. The useful part of the idea is the second
half: adaptation is judged against *named properties that must survive*, not
against visual similarity.

**ConcurTaskTrees (CTT).** Paternò, Mancini & Meniconi, INTERACT '97; a
hierarchical task notation with temporal operators (enabling, choice,
concurrency, disabling, …) between sibling tasks
(<https://www.w3.org/TR/task-models/> is the W3C note based on it;
<https://en.wikipedia.org/wiki/ConcurTaskTrees>) [memory for operator list].

**TERESA → MARIA.** Mori, Paternò & Santoro's TERESA (IEEE TSE 2004) generated
multi-device UIs from CTT models through "multiple logical descriptions";
MARIA (Paternò, Santoro & Spano, ACM TOCHI 16(4), 2009; W3C submission
<https://www.w3.org/wiki/images/3/36/MARIA.pdf>) is its successor: "universal,
declarative, multiple abstraction-level" [secondary]. MARIA's abstract
interactor taxonomy — *interaction* {selection (single/multiple choice), edit,
control (activator, navigator), interactive description} and *only-output*
{description, alarm, feedback, object} — is from [memory]; I could not get the
list out of a primary source today.

**UsiXML.** Limbourg, Vanderdonckt et al. (EHCI-DSVIS 2004); an XML language
with one sub-language per CRF level and graph-transformation rules between
them ("multi-path development") [memory;
<https://www.academia.edu/272540/Addressing_the_Mapping_Problem_In_User_Interface_Design_With_UsiXML>].

**UIML.** Abrams, Phanouriou et al., 1999; OASIS standard (UIML 4.0, 2009).
Separates *structure*, *style*, *content*, *behavior*, plus a *peers* section
that maps abstract class names to toolkit widgets [memory; summarised in
Meixner et al. 2011, below]. UIML's "peers" vocabulary is per-toolkit, which
in practice made UIML documents toolkit-specific — an early instance of the
abstraction leaking.

### 1.2 Why it did not take over industry

The canonical statement is Myers, Hudson & Pausch, "Past, Present and Future
of User Interface Software Tools", ACM TOCHI 7(1), 2000
(<https://www.cs.cmu.edu/~amulet/papers/futureofhci.pdf>; I read the 1999-09-16
draft with `pdftotext`). Quoted directly [verified]:

> "Automatic and model based techniques have suffered from the problems of
> unpredictability. In fact, because heuristics are often involved, the
> connection between specification and final result can be quite difficult to
> understand and control. Programmers must also learn a new language for
> specifying the models, which raises the threshold of use. In addition, model
> based systems have a low ceiling. Because automatically generating interfaces
> is a very difficult task, automatic and model based systems have each placed
> significant limitations on the kinds of interfaces they can produce. A
> related problem is that the generated user interfaces were generally not as
> good as those that could be created with conventional programming
> techniques."

and, on the earlier UIMS generation that tried to separate "what" from "how":

> "However, this separation has not worked out well in practice. For every
> user interface, it is important to control the low-level pragmatics of how
> the interactions look and feel, which these UIMSs tried to isolate from the
> designer."

The same paper names the evaluation themes that later literature reuses:
**threshold** (how hard to start) and **ceiling** (how much can be done),
**path of least resistance**, **predictability** ("Tools which use automatic
techniques that are sometimes unpredictable have been poorly received by
programmers"), and **moving targets** (by the time a UI task is understood well
enough to tool, it has changed) [verified].

It also explains *why the motivation evaporated*: "an important motivation for
model-based techniques was to provide independence of the input-output
specification from the details of the specific user interface characteristics,
but with the standardization of the user interface elements, this separation
became less important" [verified]. That is: when everything was a WIMP desktop
with the same widget set, there was nothing to adapt *to*. This project's
premise is that the four desktops have diverged enough again for the
motivation to return. Myers et al. predicted this ("a new requirement for
device independence is emerging").

The field's own later accounting agrees. Vanderdonckt, "Model-Driven
Engineering of User Interfaces: Promises, Successes, Failures, and Challenges",
ROCHI 2008
(<https://rochi.utcluj.ro/rrioc/articole/RoCHI-2008/RoCHI-2008-Vanderdonckt.pdf>)
lists "the main shortcomings commonly cited" [verified]:

1. **High threshold** — "the designers need to learn a new language in order
   to express the UI specifications."
2. **Low ceiling** — "strict limitations on the kind of UIs they can produce
   and the generated UIs are generally not as good as those that could be
   created with conventional techniques."
3. **Wide walls** (lack of) — "do not support a wide range of possible
   explorations."
4. **Unpredictability** — "it is difficult to understand and control how the
   specifications are connected with the final UI."
5. **Lack of propagation of modifications** — "changes made to one model or to
   the final UI are generally not propagated to the other levels."
6. **System dependent and private models.**

Meixner, Paternò & Vanderdonckt, "Past, Present, and Future of Model-Based
User Interface Development", *i-com* 10(3), 2011
(<https://research.dial.uclouvain.be/handle/2078.5/250448>) reproduce the full
list of 20 challenges (C10 High threshold, C11 Low ceiling, C13
Unpredictability, C14 Lack of propagation of modifications, C4 "Risk of model
proliferation", …) and state that tools "are often limited in terms of adoption
in real-world industrial software development" [verified]. The W3C note itself
concedes that although "most tools follow the Cameleon framework, none of them,
so far, implements the MBUID standard" [verified, via summary].

**The mapping problem.** Puerta & Eisenstein, "Towards a general computational
framework for model-based interface development systems", IUI '99
(DOI 10.1145/291080.291108) name the difficulty of linking abstract models
(tasks, domain) to concrete ones (presentation, dialog) "the mapping problem"
and call the "abstraction mismatch" the cause of these systems' limited
usefulness [secondary: abstract]. In this project's terms: the hard part is
not defining `Action` or `Collection`; it is the *rules* that say what an
`Action` with these properties becomes in this context on this platform, and
keeping those rules understandable.

**Lowest common denominator.** Not a phrase I found in the primary MBUID
papers today; it is the industry phrasing of "low ceiling". Apple uses it as
the stated reason SwiftUI is *not* write-once: WWDC 2019 session 240 "SwiftUI
On All Devices" frames the goal as "learn once, apply anywhere", arguing that
keeping to the common denominator across devices means missing what makes each
one distinctive [secondary: transcript index at
<https://nonstrict.eu/wwdcindex/wwdc2019/240>; session
<https://developer.apple.com/videos/play/wwdc2019/240/>].

### 1.3 Counter-evidence: when generation worked

Two results show the critique is about *how* generation was done, not a proof
that it cannot work:

- **Personal Universal Controller** (Nichols, Myers et al., CMU). Appliance
  functions described abstractly; UIs generated for PDAs/phones. Nichols, Chau
  & Myers, "Demonstrating the viability of automatically generated user
  interfaces", CHI 2007, pp. 1283–1292
  (<https://bibtex.github.io/CHI-2007-NicholsCM.html>): users of generated
  interfaces for two all-in-one printers "were twice as fast and four times
  more successful at completing tasks than users of the manufacturer's original
  interfaces" [secondary: abstract]. The mechanism that made the output good
  was **Smart Templates** (introduced in the UIST 2002 PUC paper,
  DOI 10.1145/571985.572008; expanded at IUI 2004, DOI 10.1145/964442.964507):
  the abstract
  spec *names a known convention* (media transport controls, a date, a phone
  dial pad) and the renderer supplies the platform's conventional realisation
  instead of composing generic widgets [secondary:
  <https://www.cs.cmu.edu/~pebbles/v5/puc/specification.html>]. That is a
  standard-catalog idea, the same one as `KStandardAction` or
  `StandardUICommand`.
- **SUPPLE** (Gajos & Weld, IUI 2004; *Artificial Intelligence* 174, 2010;
  <https://www.eecs.harvard.edu/~kgajos/research/supple/>) treats rendering as
  "an optimization problem": given "a declarative description of an interface,
  device characteristics, available widgets, and a user- and device-specific
  cost function", search for the cheapest legal rendering [secondary:
  abstracts]. It works, but it is the purest form of the thing Myers et al.
  warn about: the output is whatever the solver found.

Frank reading: generation succeeded where (a) the domain was narrow, (b) the
baseline was bad (appliance front panels), and (c) conventions were supplied
as named templates rather than inferred. Condition (b) does not hold here —
the baseline is a hand-built first-party app.

### 1.4 What to take, and what is baggage

Worth adopting (as vocabulary, not machinery):

- **Context of use** as an explicit input to adaptation, with *platform* only
  one component. Window width (libadwaita breakpoints, KDE's
  desktop/narrow table), input modality (pointer vs. touch), and user settings
  (KDE single/double-click) are all "context" that the same platform adapter
  must respond to at run time.
- **Plasticity's test**: adaptation is correct if named properties are
  preserved. Candidate properties from section 5: "every command reachable by
  keyboard", "every toolbar command also reachable elsewhere", "destructive
  action is never the default".
- **Abstract interaction unit facets** — trigger / select-one / select-many /
  edit-value / output — as the neutral vocabulary for *controls inside
  settings and dialogs*, where widget choice really is mechanical.
- **Smart templates / standard catalog**: let the central definition say "this
  is *the* Preferences command" or "this is a destructive confirmation" and
  have each platform supply its convention whole.
- The words **threshold, ceiling, walls, predictability** as review criteria
  for our own API.

Baggage:

- **The four-level pipeline as a pipeline.** The CUI level
  ("modality-dependent but toolkit-independent") exists to share work between
  several toolkits of the same modality. With exactly four hand-written
  adapters there is nothing for it to share; it would be a second abstract
  layer with the first one's problems.
- **Task models with temporal operators** (CTT). They are for deriving dialog
  structure of form-filling/wizard UIs. A direct-manipulation document app has
  almost no enforced task order (Myers et al. make the same point about
  dialog-management tools: direct manipulation made them "a problem that no
  longer mattered").
- **XML UIDLs and graph-transformation rule engines.** These are where the
  "new language" threshold and the "can't see why it did that" unpredictability
  came from.
- **Fully automatic widget selection by heuristic or optimiser** as the
  default path.

---

## 2. Industrial systems that adapt one description to platform idioms

### 2.1 First: each target platform already has a native "command" object

Any adapter we write has to *drive* these, so they are prior art and
constraint at once.

| Platform | Command object | Enablement | Placement mechanism | Sources |
|---|---|---|---|---|
| AppKit | Target–action: a selector sent to a target, or to `nil` = first responder, resolved along the responder chain. No command object as such. | `NSUserInterfaceValidations.validateUserInterfaceItem(_:)`: "allow the target of a user interface element such as a menu item or a toolbar item to decide whether or not the user interface element should be enabled" [verified] | `NSMenu` tree; `NSToolbar` with user customisation and `NSToolbarItem.visibilityPriority` ("pushes lower-priority items to the overflow menu first") [verified] | <https://developer.apple.com/documentation/appkit/nsuserinterfacevalidations>, <https://developer.apple.com/documentation/appkit/nstoolbaritem/visibilitypriority-swift.property> |
| WinUI 3 | `ICommand` (Execute / CanExecute); `XamlUICommand` adds Label, IconSource, KeyboardAccelerators, AccessKey, Description; `StandardUICommand` is a catalog of 16 predefined kinds | `CanExecute` + `CanExecuteChanged` [memory] | Same command object bound to `AppBarButton`, `MenuFlyoutItem`, `MenuBarItem`, `SwipeItem`; `CommandBar.PrimaryCommands` / `SecondaryCommands` with dynamic overflow | <https://learn.microsoft.com/en-us/windows/apps/design/controls/commanding> [verified] |
| GTK / GNOME | `GAction` (name, optional parameter type, optional state, enabled) in `app.` / `win.` groups | `enabled` property; menu items can declare `hidden-when` = `action-disabled` \| `action-missing` \| `macos-menubar` | `GMenuModel` (sections, submenus, items naming detailed actions); `gtk_application_set_accels_for_action` | <https://docs.gtk.org/gtk4/class.Application.html> [verified]; `hidden-when` values verified in GTK source `gtk/gtkmenutrackeritem.c` (<https://raw.githubusercontent.com/GNOME/gtk/main/gtk/gtkmenutrackeritem.c>) |
| Qt / KDE | `QAction` (text, icon, shortcut, checkable, `menuRole`, `priority`); KDE adds `KActionCollection` (named registry) and `KStandardAction(s)` (catalog of ~65) | `QAction::setEnabled`; KXMLGUI `<State>` / `<enable>` groups | `*ui.rc` XML naming actions into `<Menu>` / `<ToolBar>`, merged with the global `ui_standards.rc`; user-editable toolbars and shortcuts | <https://doc.qt.io/qt-6/qaction.html> [verified], <https://develop.kde.org/docs/getting-started/kxmlgui/using_actions/> [verified] |

`StandardUICommandKind` in full [verified,
<https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.input.standarduicommandkind>]:
None, Cut, Copy, Paste, SelectAll, Delete, Share, Save, Open, Close, Pause,
Play, Stop, Forward, Backward, Undo, Redo. Note what is absent: Preferences,
Quit, About, Find, New — Windows has no platform-standard form for those.

The observation worth carrying forward: **"an action, with a label, an
enablement predicate, an optional shortcut, shown in several places" is the
one abstraction all four platforms already agree on.** They disagree on
everything about *where* it is shown.

### 2.2 SwiftUI — the closest mainstream prior art, in detail

SwiftUI is one declarative description rendered by AppKit-backed controls on
macOS and UIKit-backed controls on iOS/iPadOS, with semantics-first APIs in
exactly the places this project cares about.

**Semantic toolbar placements.** `ToolbarItemPlacement`
(<https://developer.apple.com/documentation/swiftui/toolbaritemplacement>)
[verified]:

> "There are two types of placements: Semantic placements, such as `principal`
> and `navigation`, denote the intent of the item being added. SwiftUI
> determines the appropriate placement for the item based on this intent and
> its surrounding context, like the current platform. Positional placements,
> such as `navigationBarLeading`, denote a precise placement for the item,
> usually for a particular platform."

The semantic set, with Apple's own per-platform mapping [verified, each from
the symbol's own page under the URL above]:

| Placement | Meaning (Apple's words) | macOS | iOS / iPadOS |
|---|---|---|---|
| `automatic` | "A placement the system positions automatically" | "current toolbar section in order of leading to trailing" | trailing of navigation bar (iPadOS: centre if customisable) |
| `primaryAction` | "a more frequently used action for the current context" | "the leading edge of the toolbar" | "the trailing edge of the navigation bar" |
| `secondaryAction` | "frequently used … but is not a requirement for the current context to function" | not stated on the symbol page | not stated on the symbol page |
| `principal` | "key units of functionality that receive prominent placement" (e.g. a browser's location field) | centre of toolbar | centre of navigation bar |
| `navigation` | "allow the user to move between contexts" | leading edge, "ahead of the inline title" | leading edge of navigation bar |
| `status` | "informational in nature, and don't represent an action" | centre of toolbar | centre of bottom toolbar |
| `confirmationAction` | "receive user confirmation of a particular action" in a modal | "trailing edge in the trailing-most position of the sheet", accent-coloured | same place as `primaryAction` |
| `cancellationAction` | "dismiss the modal interface without taking any action" | "trailing edge of the sheet but … before any `confirmationAction` items" | leading edge of navigation bar |
| `destructiveAction` | "the opposite of a confirmation action", e.g. "Don't Save" | "leading edge of the sheet", special appearance | trailing edge of navigation bar |

Plus overflow as a system behaviour: "If not all items fit in the available
space, an overflow menu may be created and remaining items placed in that
menu" [verified]. `ToolbarRole` (`.editor`, `.browser`) declares what *kind*
of toolbar it is ("primarily displays controls geared towards editing
document-like content") [verified,
<https://developer.apple.com/documentation/swiftui/toolbarrole>].
`ControlGroup` is "semantically-related controls in a visually-appropriate
manner for the context", with a label used "when the group is moved to the
toolbar's overflow menu" [verified,
<https://developer.apple.com/documentation/swiftui/controlgroup>].

What to notice:

- The three modal placements (`confirmationAction`, `cancellationAction`,
  `destructiveAction`) are *exactly* a dialog-button-role enum, and the
  platform — not the app — decides order. Qt's `QDialogButtonBox::ButtonRole`
  is the same idea (2.3).
- Positional placements exist alongside as an **escape hatch**, explicitly
  labelled platform-specific.
- The semantic vocabulary is tiny (nine values) and each value has a
  one-sentence definition a developer can apply without knowing the mapping.
- Apple's own two documents currently disagree about where the macOS primary
  action goes: the SwiftUI reference says "the leading edge of the toolbar";
  the HIG toolbar page (revised 2025-06-09) says "Only specify one primary
  action, and put it on the trailing side of the toolbar" [both verified;
  <https://developer.apple.com/design/human-interface-guidelines/toolbars>].
  Whichever is stale, it shows why the *app* should not hard-code the answer.

**Menu-bar commands by semantic slot.** `Commands` are "a group of related
commands that can be exposed to the user via the main menu on macOS and key
commands on iOS" [verified]. `CommandGroup(replacing:|before:|after:)` targets
a `CommandGroupPlacement`
(<https://developer.apple.com/documentation/swiftui/commandgroupplacement>):
"The names of these placements aren't visible in the user interface" [verified].
The slots: `appInfo`, `appSettings`, `appTermination`, `appVisibility`,
`systemServices`; `newItem`, `saveItem`, `importExport`, `printItem`;
`undoRedo`, `pasteboard`, `textEditing`, `textFormatting`; `sidebar`,
`toolbar`; `windowArrangement`, `windowList`, `windowSize`,
`singleWindowList`; `help`. "In macOS, SwiftUI realizes command groups as
collections of menu items in a menu bar menu. In iOS, iPadOS, and tvOS,
SwiftUI creates key commands for each of a group's commands that has a
keyboard shortcut" [verified,
<https://developer.apple.com/documentation/swiftui/commandgroup>]. So the same
declaration is a menu item on one platform and *only a key binding* on
another — a real case of "whether it is a visible control at all differs".

**Scene types as app-shape semantics.** `Settings` is "a scene that presents
an interface for viewing and modifying an app's settings", macOS-only, to be
wrapped in `#if os(macOS)` [verified,
<https://developer.apple.com/documentation/swiftui/settings>]: the framework
adds the Settings… menu item, shortcut and window. `DocumentGroup` is "a scene
that enables support for opening, creating, and saving documents": "In macOS
this includes document-based menu support, including the ability to open
multiple documents. On iOS this includes a document browser" [verified,
<https://developer.apple.com/documentation/swiftui/documentgroup>].

**Context-adaptive controls.** `Picker`: "The exact appearance of the picker
depends on the context" (a row with chevron in an iOS `List`; a pop-up button
on macOS [memory for the macOS half]). `Form`: "forms appear as grouped lists on iOS, and as aligned
vertical stacks on macOS". `LabeledContent` "automatically adapts to its
container, like a form or toolbar" [all verified, same site]. `ButtonRole`
(`.destructive`, `.cancel`) is a role, not a colour: "A destructive button
signals by its appearance…" [verified].

**Where SwiftUI falls short on the Mac (as of mid-2026).** This matters
because SwiftUI has every advantage: one vendor, source access to both
toolkits, seven years of work.

- John Gruber, "SwiftUI Only Makes It Easy to Develop Bad Apps", 2026-06-07
  (<https://daringfireball.net/2026/06/swiftui_only_makes_it_easy_to_develop_bad_apps>)
  [verified, via summary], quoting Paulo Andrade's "Using SwiftUI to Build a
  Mac-Assed App in 2026" (<https://pfandrade.me/blog/mac-assed-swiftui-app/>):
  SwiftUI is "productive, modern, and often delightful, right up until you try
  to make a really good Mac app", after which "you're fighting the framework
  for things the Mac solved 20 years ago". Gruber's own example is broken
  undo granularity in text editing in a first-party SwiftUI app.
- Michael Tsai's roundup
  (<https://mjtsai.com/blog/2026/05/08/building-shopie-for-mac-with-swiftui/>)
  [verified, via summary] collects the specifics: context-menu target focus
  rings on unselected rows (Reminders "only gets this right because it's using
  `List`, which inherits the behavior from `NSTableView`"); no visibility into
  drag sessions; the menu bar cannot be tailored "without nuking it and
  starting from scratch"; "none of the newer frameworks have the
  sophistication of `NSTableView`".
- 1Password abandoned a SwiftUI Mac front end for Electron in 2021; per their
  own post, "Despite the fact that SwiftUI allowed us to share more code than
  ever between iOS and macOS, we still found ourselves building separate
  implementations of certain components" [secondary:
  <https://blog.1password.com/1password-8-the-story-so-far> as quoted at
  <https://mjtsai.com/blog/2021/08/11/1password-8-for-mac-early-access/>].

Frank assessment. The *placement* vocabulary is the part of SwiftUI nobody
complains about. The complaints are (1) the semantic layer re-implemented
behaviour instead of delegating to the mature control (text undo, table
selection), and (2) the abstraction had no trapdoor at the point the developer
needed one (menu bar structure, drag sessions). Both are design pressures for
us; neither argues against semantic placement.

### 2.3 Toolkits that relocate well-known items per platform

These are widget toolkits with a *small* semantic layer bolted on, almost
always for the macOS application menu. They show the minimum viable form of
role-based adaptation and its limits.

**Qt: `QAction::MenuRole`.** "This indicates what role the action serves in
the application menu on macOS" [verified,
<https://doc.qt.io/qt-6/qaction.html>]. Values: `NoRole`,
`TextHeuristicRole`, `ApplicationSpecificRole`, `AboutQtRole`, `AboutRole`,
`PreferencesRole`, `QuitRole`. The default is the heuristic one; from
<https://doc.qt.io/qt-6/qmenubar.html> [verified, via summary]: Qt merges
entries to match the macOS layout and "If an entry is moved its slots will
still fire as if it was in the original place". The heuristic matches on the
*English title text*:

| Title matches | Goes to |
|---|---|
| `about.*` | Application menu → About |
| `config`, `options`, `setup`, `settings` or `preferences` | Application menu → Preferences |
| `quit` or `exit` | Application menu → Quit |

Lessons: (a) explicit roles are the good part; (b) **heuristics on label text
are the bad part** — they are locale-dependent and surprising, and Qt had to
add `NoRole` as an opt-out; (c) the role enum stops at three items, so
everything else in a Qt menu bar on macOS is wherever the Windows-shaped menu
put it.

**Qt: `QAction::Priority`** (`LowPriority` / `NormalPriority` /
`HighPriority`): "can be set to indicate how the action should be prioritized
in the user interface" [verified]. A relative-importance hint on the action
itself; in practice Qt styles use it only to drop text labels from
low-priority toolbar buttons [memory].

**Qt: `QDialogButtonBox`.** Buttons are added with a `ButtonRole`
(`AcceptRole`, `RejectRole`, `DestructiveRole`, `ActionRole`, `HelpRole`,
`YesRole`, `NoRole`, `ApplyRole`, `ResetRole`) and "The button layout is
specified by the current style" [verified, via summary,
<https://doc.qt.io/qt-6/qdialogbuttonbox.html>]. The per-platform order is a
literal table in
`qtbase/src/gui/kernel/qplatformdialoghelper.cpp`
(<https://raw.githubusercontent.com/qt/qtbase/dev/src/gui/kernel/qplatformdialoghelper.cpp>)
[verified, read today]. Horizontal layouts:

| Layout | Order (left → right; `‖` = stretch) |
|---|---|
| `WinLayout` | Reset ‖ Yes, Accept, Alternate, Destructive, No, Action, Reject, Apply, Help |
| `MacLayout` | Help, Reset, Apply, Action ‖ Destructive, Alternate, Reject, Accept, No, Yes |
| `KdeLayout` | Help, Reset ‖ Yes, No, Action, Accept, Alternate, Apply, Destructive, Reject |
| `GnomeLayout` | Help, Reset ‖ Action, Apply, Destructive, Alternate, Reject, Accept, No, Yes |

This is the single cleanest existing example of "same intent, four different
correct outputs", and it has shipped for ~20 years. It works because the role
set is closed and the mapping is a table, not a heuristic.

**Qt: `QKeySequence::StandardKey`** — a catalog of standard shortcuts whose
bindings differ per platform (table in section 5.3)
[verified, <https://doc.qt.io/qt-6/qkeysequence.html>]. Note "on Apple
platforms, the Ctrl value corresponds to the Command keys" — Qt chose to make
`Ctrl` *mean* "primary modifier", which is convenient and also a classic
source of confusion.

**wxWidgets: stock IDs.** Menu items with `wxID_ABOUT`, `wxID_EXIT`,
`wxID_PREFERENCES` are removed from where the program put them and placed in
the macOS application menu; the IDs to treat this way are held in static
variables (`wxApp::s_macAboutMenuItemId`, `s_macPreferencesMenuItemId`, …)
because "wxWidgets does not have a specific API for the About menu item or the
Help menu" [secondary: <https://www.wxwidgets.org/docs/faq/osx>,
<https://docs.wxwidgets.org/stable/classwx_menu.html>]. A 2026 wx-users thread
notes wx still labels the item "Preferences..." while macOS now says
"Settings…" [secondary] — a relocated item whose *label* was not part of the
adaptation.

**GTK: three mechanisms, two retired.**
(1) GTK 3 `GtkApplication` auto-loaded different menu resources by desktop:
"If the resources 'gtk/menus-appmenu.ui' or 'gtk/menus-traditional.ui' are
present … these files will be used in preference, depending on the value of
`gtk_application_prefers_app_menu()`", which "Determines if the desktop
environment in which the application is running would prefer an application
menu be shown" [verified, <https://docs.gtk.org/gtk3/class.Application.html>].
That is run-time selection between two *hand-authored* variants keyed on the
desktop.
(2) GNOME then retired the app menu itself (GNOME 3.32, 2018–19): "Application
menus have been a source of usability issues since they were introduced … We
are therefore aiming to end their use" [secondary:
<https://wiki.gnome.org/Initiatives/GnomeGoals/AppMenuRetirement>]. GTK 4's
`GtkApplication` documents only `menubar` [verified]. **A platform idiom was
introduced (GNOME 3.x, c. 2011–12 [memory]), promoted as the standard, and
retired within about eight years** — the "moving target" problem in the wild.
(3) What survives in GTK 4 is menu-model metadata for macOS: a `hidden-when`
attribute with value `macos-menubar`, and a `gtk-macos-special` attribute with
values `hide-this`, `hide-others`, `show-all`, `services-submenu` that binds a
`GMenu` item to the NSApp behaviour [verified in source:
<https://raw.githubusercontent.com/GNOME/gtk/main/gtk/gtkapplication-quartz-menu.c>].

**Eto.Forms (.NET; WPF/WinForms, Cocoa, GTK back ends).** `MenuBar` has
`ApplicationItems`, `QuitItem`, `AboutItem`, `HelpItems` and
`IncludeSystemItems`; the docs recommend using `QuitItem` and `AboutItem` so
those entries land in the expected place per platform [secondary: search
summary of <https://pages.picoe.ca/docs/api/html/T_Eto_Forms_MenuBar.htm>].
Eto also has a `Command` class shared between menu and toolbar items [memory].
A 2016 list thread reports the fixed parent menus ("File", "Help") causing
localisation trouble [secondary] — again, relocation logic entangled with
English labels.

**Toga (BeeWare, Python; Cocoa, WinForms, GTK, and by 2026 a Qt back end).**
The nearest thing found to a *general* placement-free command model in a
native-widget toolkit. "A command encapsulates a piece of functionality that
the user can invoke - no matter how they invoke it"; commands carry `group`,
`section`, `order`; standard commands exist whose "label, shortcut, grouping
and ordering … is platform dependent" (e.g. "on Windows, the command will be
labeled 'Exit', and won't have a keyboard shortcut"); groups include `APP`,
`FILE`, `EDIT`, `VIEW`, `COMMANDS`, `WINDOW`, `HELP` and `SETTINGS`
("Preferences commands (used only for Qt backend by default)") [verified, via
summary, <https://toga.beeware.org/en/stable/reference/api/application/command/>].
Limits: placement is "which menu, which section, what order" plus an explicit
toolbar list; there is no notion of importance or of
header-bar-vs-menu adaptation, and Toga apps are not generally regarded as
platform-exemplary [my judgement, unmeasured].

**SWT / Eclipse.** SWT (native widgets per platform by design) exposes
`Display.getSystemMenu()` and item IDs `SWT.ID_ABOUT`, `SWT.ID_PREFERENCES`,
`SWT.ID_QUIT`, `SWT.ID_HIDE`… for the macOS application menu [memory;
<https://help.eclipse.org/latest/topic/org.eclipse.platform.doc.isv/reference/api/org/eclipse/swt/SWT.html>].
Eclipse's command framework is covered in 2.4.

**Mozilla XUL.** Menus were authored once in XUL; on macOS the widget layer
(`nsMenuBarX`) "hides these items and uses them to build the Application menu"
(wording from Bugzilla 324180), keyed on well-known element IDs such as
`menu_preferences` [secondary: <https://bugzilla.mozilla.org/show_bug.cgi?id=324180>,
<https://bugzilla.mozilla.org/show_bug.cgi?id=1292527>]. XUL *overlays* let
one document inject elements into another by ID — the ancestor of
contribution-point systems [memory]. Platform-specific menu differences were
otherwise handled with preprocessor `#ifdef XP_MACOSX` in the XUL [memory].

**Mac Catalyst / UIKit `UIMenuBuilder`.** A UIKit app running on the Mac gets
a default menu bar and edits it by *identifier*: `insertSibling(_:beforeMenu:
.close)`, `replaceChildren(ofMenu:)`, `remove(menu:)`; `UICommand` is "a menu
element that performs its action in a selector available in the responder
chain" [verified, <https://developer.apple.com/documentation/uikit/uimenubuilder>,
<https://developer.apple.com/documentation/uikit/uicommand>]. Pattern:
*platform supplies the standard skeleton; app patches it by semantic anchor*
(same as `CommandGroup(replacing:)` and KDE's `ui_standards.rc`).

**Others, briefly.**
Flutter has `PlatformMenuBar` with `PlatformProvidedMenuItem` types (about,
quit, services, hide…) that only do anything on macOS [memory;
<https://api.flutter.dev/flutter/widgets/PlatformMenuBar-class.html>].
Avalonia has `NativeMenu`, exported to the macOS global menu and to
`com.canonical.dbusmenu` on Linux [memory;
<https://docs.avaloniaui.net/docs/reference/controls/nativemenu>].
Lazarus LCL has `TAction`/`TActionList` and per-widgetset back ends, but the
macOS application-menu items are created by the programmer adding an
Apple-menu item by hand [memory;
<https://wiki.freepascal.org/Mac_Preferences_and_About_Menu>] — i.e. widget
abstraction with no semantic layer.

### 2.4 Command registries with declarative, separate placement

These target one platform each, but they are the mature designs for "actions
are defined here; where they appear is defined there".

**KDE KXMLGUI + KStandardAction.** Actions are created in code and registered
by name in a `KActionCollection`; a `*ui.rc` XML file says where each named
action appears [verified,
<https://develop.kde.org/docs/getting-started/kxmlgui/using_actions/>]:

```xml
<Menu name="file"><Action name="clear" /></Menu>
<ToolBar name="mainToolBar"><text>Main Toolbar</text><Action name="clear" /></ToolBar>
```

The app's file is merged into the global `ui_standards.rc` "to make sure that
standard elements all end up in the KDE standard places"; `<MergeLocal/>`
"defines points where other entries can be merged in"; `<State>`/`<enable>`
handles enabling sets of actions by condition; user-level copies of the file
override the app's, "used to save user settings such as customized toolbars or
shortcuts" [verified, via summary,
<https://techbase.kde.org/Development/Architecture/KDE4/XMLGUI_Technology>;
`ui_standards.rc` read at
<https://raw.githubusercontent.com/KDE/kxmlgui/master/src/ui_standards.rc>].
`KStandardAction::quit()` "creates an action with the correct icon, text and
shortcut and even adds it to the File menu" [verified]. The catalog
(`KStandardActions::StandardAction`, read at
<https://raw.githubusercontent.com/KDE/kconfig/master/src/gui/kstandardactions.h>):
New, Open, OpenRecent, Save, SaveAs, Revert, Close, Print, PrintPreview, Mail,
Quit, Undo, Redo, Cut, Copy, Paste, SelectAll, Deselect, Find, FindNext,
FindPrev, Replace, zoom/fit variants, navigation variants, AddBookmark,
EditBookmarks, Spelling, ShowMenubar, ShowToolbar, ShowStatusbar, KeyBindings,
Preferences, ConfigureToolbars, HelpContents, WhatsThis, ReportBug, AboutApp,
AboutKDE, ConfigureNotifications, FullScreen, Clear,
SwitchApplicationLanguage, DeleteFile, RenameFile, MoveToTrash, Donate.

Why this is the most relevant single precedent: (1) the standard skeleton with
named merge points is a *platform-owned placement policy that apps contribute
into*; (2) because placement is data, **the user can change it** (Configure
Toolbars…, Configure Keyboard Shortcuts…), and on KDE that is not optional — it
is a standard action in every app; (3) it is the mechanism our KDE adapter will
most likely have to emit anyway. Its weakness as a general model: the XML *is*
a concrete menu-bar/toolbar layout. It says nothing that would let a different
platform decide differently.

**Eclipse commands / handlers / menu contributions.** A *command* is an
abstract ID; *handlers* implement it and are activated by context
(`activeWhen`/`enabledWhen`); `org.eclipse.ui.menus` contributions place it
with a `locationURI` such as `menu:org.eclipse.ui.main.menu?after=additions`,
`toolbar:org.eclipse.ui.main.toolbar`, `popup:org.eclipse.ui.popup.any`;
"visibility is controlled by the `visibleWhen` core expression"; key bindings
are a third, separate extension (`org.eclipse.ui.bindings`) [secondary: search
summary of
<https://help.eclipse.org/latest/topic/org.eclipse.platform.doc.isv/reference/extension-points/org_eclipse_ui_menus.html>
and <https://github.com/eclipse-platform/eclipse.platform.ui/blob/master/docs/Menu_Contributions.md>].
Bindings can be scoped per platform and per scheme [memory]. Known failure
mode: the indirection (command → handler → expression → contribution) is hard
to debug; "why is my menu item not showing" is a perennial Eclipse forum
question [memory] — unpredictability again, this time from declarative
predicates.

**VS Code contribution points.** `contributes.commands` (id, title, category,
icon, `enablement`), `contributes.menus` (a map from ~40 named *locations* —
`commandPalette`, `editor/title`, `editor/context`, `explorer/context`,
`view/title`, `view/item/context`, `touchBar`, … — to items with a `when`
clause, a `group` and an order `group@n`), `contributes.keybindings` (`key`,
`when`, per-platform override `mac`) [verified, via summary,
<https://code.visualstudio.com/api/references/contribution-points>]. Two
distinctions worth stealing: "`when` clauses apply to menus and `enablement`
clauses to commands" (visibility is a property of a *placement*, enablement of
the *command*); and the special group `navigation`, which "always sorts to the
top" [verified] and which, in title-bar locations such as `editor/title`,
is what makes an item render inline as a button instead of inside the "…"
overflow [memory] — i.e. one bit of importance decides button-vs-menu. Every command
is in the Command Palette unless hidden: a universal fallback surface.

**Windows Ribbon framework.** The primary source says it outright [verified,
<https://learn.microsoft.com/en-us/windows/win32/windowsribbon/windowsribbon-introduction>]:

> "An application that uses the Ribbon framework exposes Commands without
> being encumbered with the details of how that Command is represented in the
> UI. This is sometimes referred to as an intent-based UI model."

Commands and Views are separate sections of the markup; the same Command can
appear in the Ribbon view and the ContextPopup view; the framework "is able to
automatically adjust the UI as required in response to Command execution
state". Layout adapts to width through declared *size definitions* and a
*scaling policy* stating the order in which groups collapse (Large → Medium →
Small → Popup) [memory;
<https://learn.microsoft.com/en-us/windows/win32/windowsribbon/windowsribbon-templates>].
Relevance: adaptive collapse driven by an **author-declared policy**, not a
solver. Irrelevance: the Ribbon is not the Windows 11 idiom; it is a 2009
artefact.

**Android action bar.** Menu XML with `showAsAction="ifRoom|withText|never|
always|collapseActionView"`; items not shown go to the overflow menu;
`orderInCategory` orders; `<group>`ed items are never separated: "if you
declare `android:showAsAction="ifRoom"` for each item, they both appear in the
action bar or both appear in the action overflow" [verified,
<https://developer.android.com/develop/ui/views/components/menus>; attribute
values from <https://developer.android.com/guide/topics/resources/menu-resource>
(memory)]. This is the minimal priority-based adaptive placement:
{always, if-room, never} + order + atomic groups. WinUI `CommandBar` (primary
commands "in order of their importance", dynamic overflow) and `NSToolbarItem.
visibilityPriority` are the same mechanism.

**Blender operators.** An operator is a registered class with `bl_idname`,
`bl_label`, typed properties, an optional `poll()` classmethod ("used to check
if the operator can run"), `invoke()` (initialise from context/event, maybe
show UI), `execute()` (do it; also what scripts call), optional `modal()`;
`bl_options` such as `REGISTER`, `UNDO` ("'UNDO' is mandatory when Blender
data is modified") [secondary: search summary of
<https://docs.blender.org/api/current/bpy.types.Operator.html>]. Menus, panels,
keymaps, search and Python scripts all reference operators by ID. What is
distinctive: the **invoke/execute split** — "gather parameters interactively"
is separate from "perform with these parameters", so the same operator is a
button, a shortcut, a search hit *and a scripting verb with typed arguments*.
That is the property this project's vision asks for ("in all of them it is
also a scriptable verb").

**Emacs.** Commands are functions marked `interactive`, whose spec says how
to gather arguments when invoked interactively versus called from Lisp;
keymaps, the menu bar and tool bar are all keymap data binding events to
commands, with `:enable` and `:visible` predicate forms on menu items; `M-x`
reaches every command [memory;
<https://www.gnu.org/software/emacs/manual/html_node/elisp/Extended-Menu-Items.html>].
Same three ideas as Blender, forty years earlier: registry, interactive-spec
separate from body, universal invocation surface.

### 2.5 Widget-mapping frameworks (semantic only by accident)

**Xamarin.Forms → .NET MAUI.** One control tree; a per-platform *handler*
(formerly *renderer*) "maps the cross-platform control's API to the native
view's API" via property mappers — e.g. a MAUI `Button` to a `UIButton`
[secondary: <https://learn.microsoft.com/dotnet/maui/user-interface/handlers>].
Desktop menus are `MenuBarItem`s (Mac Catalyst and Windows) [memory]. This is
widget-level mapping; "semantic" only in that `Picker` or `Switch` look
different per platform. On macOS MAUI goes through Mac Catalyst, i.e. UIKit,
so it cannot be Mac-assed by construction [memory].

**React Native.** Platform divergence is handled *by the app author*:
`Platform.OS` / `Platform.select`, and `.ios.js` / `.android.js` file
extensions chosen by the bundler [memory;
<https://reactnative.dev/docs/platform-specific-code>]. This is the honest
null hypothesis for any abstraction: when the framework cannot adapt, give the
author a clean way to fork — at build time, per file.

### 2.6 Reusable ideas, extracted

| Idea | Seen in | Track record |
|---|---|---|
| **Command registry**: actions have stable IDs, defined once, referenced by every surface | KActionCollection, Eclipse, VS Code, Blender, Emacs, GAction, Ribbon, Toga | Excellent; universal |
| **Enablement predicate on the command; visibility predicate on the placement** | VS Code (`enablement` vs `when`), Eclipse, AppKit validation, GAction `enabled` + `hidden-when`, Blender `poll` | Excellent; the split matters because platforms differ on hide-vs-disable (section 5) |
| **Standard-action catalog** supplying label, icon, shortcut, placement per platform | KStandardAction (~65), `StandardUICommand` (16), `QKeySequence::StandardKey`, wx stock IDs, Toga standard commands, AppKit's first-responder selectors, PUC smart templates | Excellent where the catalog is used; note the catalogs do not agree on membership |
| **Closed role enum → per-platform table** | `QDialogButtonBox::ButtonRole`, SwiftUI `confirmationAction`/`cancellationAction`/`destructiveAction`, `QAction::MenuRole`, SwiftUI `ButtonRole` | Excellent; predictable because it is a table |
| **Semantic placement slots** with one-sentence definitions | SwiftUI `ToolbarItemPlacement`, `CommandGroupPlacement`; VS Code menu locations | Good; the vocabulary must stay small |
| **Priority / if-room overflow**, with atomic groups | Android `showAsAction`, WinUI `CommandBar`, `NSToolbarItem.visibilityPriority`, SwiftUI overflow, Ribbon scaling policy, `QAction::Priority` | Good; all four targets have a native overflow of some kind |
| **Platform-owned skeleton with named merge points**; app contributes or replaces by anchor | KDE `ui_standards.rc`, SwiftUI `CommandGroup(replacing:)`, `UIMenuBuilder`, Eclipse `?after=additions`, XUL overlays | Good |
| **Placement as data → user customisation** | KXMLGUI, NSToolbar, SwiftUI `toolbar(id:)` | Good, and *required* on KDE and expected on macOS |
| **Invoke vs. execute split** (interactive parameter gathering separate from the operation) | Blender, Emacs `interactive`, Ribbon | Good; the bridge to scripting |
| **Universal fallback surface** where every command is reachable | macOS menu bar, VS Code palette, Emacs `M-x`, KDE menubar/KCommandBar | Good; makes adaptive hiding safe |
| **Explicit positional escape hatch** beside the semantic API | SwiftUI positional placements, Qt `NoRole` | Necessary; its absence is what people complain about |
| **Label-text heuristics** to infer roles | Qt `TextHeuristicRole`, Eto fixed menu names | Bad; locale-dependent, surprising |
| **Run-time selection between hand-authored variants** | GTK 3 `menus-appmenu.ui` vs `menus-traditional.ui`; RN `.ios.js` | Works, but it is forking, not adapting |


---

## 3. Apps that are native on several desktops from shared code

How real projects split it, what they share, and what it cost.

| App | Shared core | Front ends | Is the UI *described* once? | Notes / cost | Confidence |
|---|---|---|---|---|---|
| **Transmission** | `libtransmission` (C++), also drives the daemon and web UI | "A native macOS GUI application", "GTK+ and Qt GUI applications for Linux, BSD, etc.", "A Qt-based Windows-compatible GUI application" (README, <https://raw.githubusercontent.com/transmission/transmission/main/README.md>) | No. Three hand-written GUIs (Cocoa/Obj-C, gtkmm, Qt) | The direct precedent for mac-/GNOME-/KDE-assed from one repo. Note what it does *not* have: a Windows-native UI (Windows gets the Qt client), and feature parity — a downstream fork picks the GTK client over Qt "because it has more features" (<https://github.com/stefantalpalaru/transmission-og>) | README verified; rest secondary |
| **HandBrake** | `libhb` (C), built as `hb.dll` on Windows | macOS (Obj-C/Swift, `macosx/`), Linux (GTK, `gtk/`), Windows (C#/WPF, `win/CS`, startup project `HandBrakeWPF`) (<https://handbrake.fr/docs/en/latest/developer/build-windows.html>) | No. Three hand-written GUIs in three languages | Shared *presets* and job model live in the core; every window is written three times | Windows part verified; macOS/Linux directory names secondary |
| **VLC** | `libvlc` / `libvlccore` (C) | Qt interface on Windows and Linux; a separate Cocoa interface on macOS (<https://code.videolan.org/videolan/vlc/-/tree/master/modules/gui>) | No | Two GUIs; Windows and Linux share one that is native to neither GNOME nor Windows | memory |
| **Ghostty** | `libghostty` (Zig), "a cross-platform, C-ABI compatible library" | macOS: Swift, AppKit + SwiftUI. Linux: Zig against the GTK4 C API (+ libadwaita) (<https://ghostty.org/docs/about>) | No — but see below | The best-documented recent example; details below | verified (via summary) |
| **Telegram** | Protocol/TDLib-style cores, not one shared UI core | macOS: a separate native Swift app. Windows/Linux (and also macOS): Telegram Desktop, Qt with a fully custom-drawn style (<https://github.com/overtake/TelegramSwift>, <https://github.com/telegramdesktop/tdesktop>) | No | Two unrelated client codebases; the Qt one is deliberately not native-looking anywhere | memory |
| **LibreOffice** | Everything; UI through VCL | VCL "plugins": `gtk3`/`gtk4`, `qt5`/`qt6`/`kf5`/`kf6`, `win`, `osx` | **Partly yes** — see below | The one large project that moved from "draw lookalikes" to "one `.ui` description, native widgets where the plugin can" | secondary |
| **1Password 8** | Rust core | Electron on Windows, Linux *and macOS* (<https://blog.1password.com/1password-8-the-story-so-far>) | Yes, as a web UI | The anti-example: the Rust-core half is this project's plan; the other half gave up on native after a SwiftUI attempt (2.2) | secondary |
| **qBittorrent** | libtorrent | Qt everywhere | Yes, as Qt widgets | Not native in the VISION sense on macOS/GNOME/Windows; listed only because it is often cited | memory |
| **Lagrange** (Gemini browser) | C | Custom-drawn UI over SDL on every platform (<https://github.com/skyjake/lagrange>) | Yes, custom | Not native widgets at all; excluded by VISION | memory |

### 3.1 Ghostty, closely

Sources: <https://ghostty.org/docs/about>;
Mitchell Hashimoto, "Talk: Introducing Ghostty and Some Useful Zig Patterns"
(<https://mitchellh.com/writing/ghostty-and-useful-zig-patterns>);
"Ghostty 1.0 is Coming" (<https://mitchellh.com/writing/ghostty-is-coming>);
"We Rewrote the Ghostty GTK Application", 2025-08-14
(<https://mitchellh.com/writing/ghostty-gtk-rewrite>). All [verified, via
summary] unless noted.

- **What "native" means there**: the app should "look, feel, and behave like
  you expect an application to behave in your desktop environment"; native UI
  components for "tabs, splits, and error messages"; "we don't draw custom
  widgets". The bar is that it "feels and acts like a purpose-built native
  app"; counter-examples given are a terminal that spawns a process per window
  and one with non-native tabs.
- **The split**: the core exposes an *application runtime* interface
  ("apprt"). The core owns terminal state, IO and rendering; the apprt owns
  windows, tabs, splits and all user interaction — "the core doesn't care"
  how surfaces are presented. "Everything in this diagram is 100% Zig except
  for 'apprt' on macOS, which is partially Swift."
- **How intent crosses the boundary**: the core asks the runtime to perform
  *actions* — a tagged union (`apprt.Action`: `new_tab`, `new_split:
  SplitDirection`, `close_tab`, …) mirrored as a C enum for the Swift side,
  dispatched through one `performAction(target, action, value)` call
  [secondary: source snapshots of `src/apprt/action.zig` on a third-party
  mirror; not read from the canonical repo]. So Ghostty *does* have a central
  command vocabulary (its keybinding actions); what it does not have is a
  central description of menus, toolbars, settings UI or dialogs. Each
  front end authors those by hand.
- **Why Swift on macOS**: "modern macOS development effectively requires
  Swift"; new frameworks are Swift-only and "the writing is on the wall for
  ObjC". This is a direct challenge to VISION's "as little Swift … as
  possible" and should be litigated with evidence from the binding research,
  not waved off.
- **What it cost**:
  - Two "multi-thousand line" GUI applications in two languages, beside a
    "very large" shared core. (A third-party figure of ">90% shared" exists —
    <https://www.woza.ink/blog/ghostty-terminal> — but is not Hashimoto's and
    I could not verify it.)
  - The GTK front end was rewritten because the first approach *avoided the
    toolkit's object model*. Not using GObject meant giving up "signals,
    properties, and actions" and produced a recurring bug class: "the Zig
    memory or the GTK memory has been freed, but not both". The rewrite wraps
    even the config in a reference-counted GObject.
  - "All other memory issues revolved around C API boundaries"; "you
    absolutely need tooling like Valgrind to safely call across C APIs". The
    pure-Zig core had one leak and one undefined access.
  - By the author's count this was the **fifth** time writing Ghostty's GUI
    from scratch.
  - Platform features are not symmetric and nobody pretends they are: "Quick
    Look, force touch, the macOS secure input API, built-in window state
    recovery" are "native APIs provided by macOS that don't have equivalents in
    Linux desktop environments".
  - No native Windows front end exists as of this writing [secondary].

Lesson for us: the boundary bugs and the "embrace the toolkit's object model
or suffer" finding apply with full force to a Rust core driving GObject, Qt's
QObject, Objective-C and WinRT object models. The GTK lesson generalises: an
adapter that treats the toolkit as a dumb widget factory, rather than
participating in its ownership/notification model, is the failure mode.

### 3.2 LibreOffice VCL: the cautionary and the instructive halves

VCL is LibreOffice's own toolkit with per-platform "plugins". Historically the
plugins used the platform toolkit only to *paint* VCL's own widgets so they
looked native ("native widget framework"): the Qt/KDE plugin "just uses the
QStyle interface to draw the LO UI to look like native widgets", which "has
limits for various UI designs rendered by native Qt style engines not exposed
via that interface" [secondary: search-result excerpts of
maintainer comments in LibreOffice Bugzilla reports on the qt/kf plugins —
ids surfaced were 130857, 145734, 149610, 159700, 160565 under
<https://bugs.documentfoundation.org/> — the tracker's bot wall blocked
direct fetching today, so which bug holds which sentence is not pinned]. That is the
custom-drawn-lookalike approach VISION rules out, and its failure is
documented by its own maintainers.

The instructive half is **"welding"** (Caolán McNamara, 2018–2020;
<https://conference.libreoffice.org/assets/Conference/Almeria/Caolan-2019-NativeGtk.pdf>,
<https://www.libreoffice.org/assets/libocon2020/Slides/LibreOfficeCon-2020-NativeGtkWidgets.pdf>):
dialogs are described once in GtkBuilder `.ui` files and accessed through an
abstract `weld::` interface; the gtk3 plugin has GtkBuilder instantiate *real*
GTK widgets from the file, while on Windows VCL's own builder parses the same
file into VCL widgets; the GTK port migrated "from using Gtk 'foreign drawing'
APIs to theme LibreOffice's traditional VCL widgets … to instead using true
Gtk widgets" [secondary: talk abstract and bug comments]. Native Qt widgets
through the same interface are arriving slowly ("quite a lot of work"; a first
native Qt message dialog in 24.8) [secondary].

Lesson: one description + per-platform realisation behind a narrow interface
is achievable at very large scale — but the description here is still a
*widget tree in one platform's format* (GTK's), so the other platforms get
GTK-shaped dialogs. It is evidence for the mechanism and against letting any
one platform's layout vocabulary be the central definition.

### 3.3 "Share the logic, write the UI natively" — the mobile experience

- **Dropbox**, Eyal Guthmann, "The (not so) hidden cost of sharing code
  between iOS and Android", 2019-08-14
  (<https://dropbox.tech/mobile/the-not-so-hidden-cost-of-sharing-code-between-ios-and-android>)
  [verified, via summary]. They shared a C++ core through their own binding
  generator, Djinni, and stopped. Four overheads: (1) *custom frameworks and
  libraries* — "The easiest overhead to predict with C++ is the need to build
  frameworks and libraries"; (2) *custom development environment* — "By
  moving away from the platforms' defaults we gave away some of these
  benefits"; (3) *differences between platforms* — "the platforms themselves
  have some differences that affect implementation"; (4) *training, hiring,
  retaining* — "mobile developers simply did not want to work on a C++
  project". Conclusion: "the associated overhead made the cost of this
  approach outweigh the benefits."
- **Slack**, Tracy Stampfli, "Client Consistency at Slack: Beyond Libslack",
  2019-10
  (<https://slack.engineering/client-consistency-at-slack-beyond-libslack/>)
  [secondary: search summary]. Same outcome: the shared C++ library arrived
  after the apps were mature and "had to fit into two different established
  architectures"; "Most mobile engineers at Slack were not familiar enough
  with C++"; desktop never adopted it; "the overhead of developing the library
  outweighed the benefits".
- **Kotlin Multiplatform** is the pattern's current mainstream form. The
  official docs present "share all of your business logic while keeping the UI
  native" as one point on a range, and list the trade-off that platform teams
  "need to align on releases and changes to shared logic"
  (<https://kotlinlang.org/docs/multiplatform/use-cases-examples.html>)
  [secondary: search summary]. I found no independent measurement of how much
  code logic-only sharing saves; the published numbers are vendor case studies
  [unknown].

Reading these honestly for our case: overheads (1) and (2) are *the
experiment itself* here (building the abstraction library is the point), and
(4) does not apply to a project whose owner wants Rust. Overhead (3) — the
platforms really differ — is the part no architecture removes; it only decides
*where* the difference is written down. And both Dropbox and Slack shared only
logic; neither attempted a shared UI description, so they are evidence about
cores, not about semantic UI.

---

## 4. Rust ecosystem, December 2026

Version and last-update data are from the crates.io API today (e.g.
<https://crates.io/api/v1/crates/muda>) [verified].

### 4.1 Shared core, native shells

**Crux** (Red Badger; `crux_core` 0.20.0, updated 2026-08-07;
<https://github.com/redbadger/crux>, book at <https://redbadger.github.io/crux/>)
[verified, via summary]. The architecture:

- The app is split "into two distinct parts": a **Core** in Rust holding
  behaviour and state, and a **Shell** in the platform language (Swift,
  Kotlin, TypeScript). "The user interface layer is built natively"; a stated
  goal is to "Use the native UI tool kits".
- Elm-shaped: the shell sends **events**; the core's update function changes
  the **model** and returns **effects**; the shell asks for a **view model**
  and renders it.
- "The one restriction is that the Core is side–effect free." Effects (HTTP,
  key-value storage, time, "render") are *described as data* by the core and
  performed by the shell, which returns results. This is what makes the core
  testable without a UI and portable to WebAssembly.
- The boundary is "a native FFI … with message passing semantics" with
  generated foreign types, so "breaking Core changes cause Shell build
  failures". The iOS chapter describes the Swift side as a "thin Swift type
  that carries events and effect responses across the FFI boundary", a `Core`
  that "switches exhaustively over effect requests", and SwiftUI views that
  observe the view model; "everything platform-specific lives here" (in the
  shell) (<https://redbadger.github.io/crux/part-2/shell/ios.html>).
- Pre-1.0 and still churning: 0.19 (2026-06) removed the CLI and rustdoc-based
  codegen; type generation moved to `facet`; `crux_platform` deprecated in 0.20
  (<https://github.com/redbadger/crux/releases>) [secondary].

Weaknesses, relative to this project's goals (my assessment unless cited):

1. **The view model is app-defined data with no UI semantics.** Crux gives no
   vocabulary for "this is an action / a collection / a destructive
   confirmation". Menus, toolbars, shortcuts, enablement, dialogs and layout
   are all written by hand in each shell, in the platform's language. That is
   precisely the code VISION wants not to write four times in four languages.
2. **Shells are in platform languages by design.** There is no supported
   pattern for a Rust shell driving AppKit/GTK/Qt/WinUI directly; desktop
   support in the docs is via Tauri (a webview) — "Tauri uses a native webview
   to render the UI" (<https://redbadger.github.io/crux/part-3/platforms/tauri.html>)
   [secondary]. No GTK, WinUI or AppKit shell example was found [unknown
   whether one exists].
3. **Serialised message passing for everything.** Fine for a weather app;
   questionable for a 100,000-row virtualised list where the toolkit pulls
   rows on demand. Nothing in Crux addresses pull-based collection access
   [my inference; not tested].
4. **Typegen churn** is the visible maintenance cost of crossing languages.

What is worth taking: *effects as data* (the core never touches the platform,
so long-running jobs, file dialogs and "reveal in file manager" become
requests an adapter fulfils idiomatically); the exhaustive-match property (a
new core capability fails to compile in every shell until handled); the
testing story.

**UniFFI** (Mozilla; 0.33.0, 2026-11-25; <https://github.com/mozilla/uniffi-rs>):
"a multi-language bindings generator for rust" [verified]. Generates
Swift/Kotlin/Python bindings for a Rust library. It is the tool for the
*opposite* direction from ours (platform language calls Rust); relevant only
if we concede a Swift or C# shell.

### 4.2 Native-widget wrappers (one API, platform widgets)

| Crate | What it is | Back ends | Semantic or widget-level? | State |
|---|---|---|---|---|
| **winio** (<https://github.com/compio-rs/winio>) | "single-threaded asynchronous GUI runtime" whose "GUI part is powered by native backends"; Elm-like `Component` trait | Win32, **WinUI 3**, Qt 5/6, GTK 4, AppKit, UIKit, Android [verified: README] | **Widget-level.** One `Window`/`Button`/… API; the app computes layout itself in `render()`. "you have to select only one backend" per build off-Apple. No actions, menus-by-role, or platform idiom rules found | 0.13.0-beta.4, updated 2026-11-20; ~29k downloads total. Ships its own WinUI 3 and Qt binding crates (`winio-winui3`, `winio-ui-qt`) — worth reading for the binding research regardless |
| **libui** (<https://github.com/libui-rs/libui>) | Rust wrapper over C `libui-ng` | Win32, Cocoa, GTK 3 [verified: README] | Widget-level, deliberately small common subset | 0.5.0, 2026-09-04; ~10k downloads. The older `iui` binding last released 2018 |
| **wxdragon** (<https://github.com/AllenDang/wxDragon>) | Rust bindings for wxWidgets | whatever wx supports | Widget-level + wx's stock-ID relocation (2.3) | 0.9.25, 2026-11-17 |
| **cacao** (<https://github.com/ryanmcgrath/cacao>) | "safe Rust bindings for AppKit on macOS (beta quality, fairly usable)" [verified: README] | AppKit, UIKit | Single-platform wrapper | 0.4.0-beta2, last published 2023-08-01 — effectively dormant |
| **native-windows-gui** | Win32 common controls | Win32 | Single-platform wrapper | 1.0.13, last published 2022-09-05 — dormant |
| **winsafe** (<https://github.com/rodrigocfd/winsafe>) | "Windows API and GUI in safe, idiomatic Rust" | Win32 | Single-platform wrapper | 0.0.29, 2026-09-01; active |
| **relm4** (<https://github.com/Relm4/Relm4>) | Elm-style app framework "based on gtk4-rs" | GTK 4 / libadwaita | Single-platform; relevant as the idiomatic Rust-on-GNOME pattern | 0.11.0, 2026-04-08 |
| **cxx-qt** (<https://github.com/KDAB/cxx-qt/>) | "Safe interop between Rust and Qt" | Qt | Binding layer, not an abstraction | 0.10.0, 2026-08-24 |

No Rust crate was found that maps one *declarative, semantic* description to
AppKit + WinUI + GTK/libadwaita + Qt/KDE [unknown whether an unpublished one
exists; searches for combinations of "native widgets", "AppKit", "WinUI",
"GTK", "Qt" and "Rust" surfaced only `winio`].

C/C++/other-language relatives of the same widget-level idea, for
completeness [all memory]: **Yue** (C++; Win32/Cocoa/GTK;
<https://github.com/yue/yue>), **Boden** (C++; native mobile widgets; inactive
since ~2020; <https://github.com/AuthenticMotion/boden>), **IUP** (C;
<https://www.tecgraf.puc-rio.br/iup/>), **DWT** (D port of SWT), **SWT**
itself, **Toga** (2.3), **Eto** (2.3). They all share a lowest-common-widget
subset and all stop at the About/Preferences/Quit level of semantic
adaptation, if they get that far.

### 4.3 Narrow cross-platform *native-facility* crates (the Tauri family)

These are the closest thing in Rust to "semantic intent → platform facility",
each for one facility.

**muda** (tauri-apps; 0.22.3, 2026-12-17; <https://github.com/tauri-apps/muda>)
— "Menu Utilities for Desktop Applications" [verified: README, `docs.rs`, and
`src/items/predefined.rs` read today]. How it models the divergence:

- One `Menu`/`Submenu`/`MenuItem`/`CheckMenuItem`/`IconMenuItem` tree. The
  *attachment* is per-platform API: `init_for_hwnd`, `init_for_gtk_window`,
  `init_for_nsapp`, (`init_for_uiapp`) — the README example is four `#[cfg]`
  lines. Context menus likewise: `show_context_menu_for_hwnd` /
  `_for_gtk_window` / `_for_nsview`.
- macOS's application menu is not modelled as a concept: the app builds a
  submenu itself (typically under `#[cfg(target_os = "macos")]`) and it becomes
  the app menu by being first [memory for "by being first"; the `docs.rs`
  summary today did not state it].
- `PredefinedMenuItem` is the standard catalog: `separator`, `copy`, `cut`,
  `paste`, `select_all`, `undo`, `redo`, `minimize`, `maximize`, `fullscreen`,
  `hide`, `hide_others`, `show_all`, `close_window`, `quit`, `about`,
  `services`, `bring_all_to_front`, … each with a "Platform-specific" doc
  note. Many are simply **"Windows / GTK 3 / GTK 4: Unsupported"**
  (`hide_others`, `show_all`, `services`, `zoom_in`, `bring_all_to_front`, …).
- Accelerators are explicit key combos; a `CmdOrCtrl`-style modifier exists in
  the accelerator parser [memory].

So muda is a **union of platform features with documented holes**, and the
app author supplies the per-platform structure with `cfg`. It abstracts the
*mechanism* (native `NSMenu`/`HMENU`/`GtkMenu`), not the *policy* (which menus
should exist on this platform). It also has no notion of an action shared
between a menu item and anything else, and its Linux back end is a GTK menu
bar — not a GNOME primary menu, not a KDE KXMLGUI menu.

**rfd** (0.18.0, 2026-11-07; <https://github.com/PolyMeilex/rfd>): native
file/message dialogs; "Windows, macOS, Linux & BSDs (GTK or XDG Desktop
Portal)" [verified: README]. A good small example of the right shape: the
caller states intent (pick files with these filters); the crate picks the
platform facility, including a run-time choice on Linux.

**tao** (0.38.0), **tray-icon** (0.29.0), **wry** (0.58.2): windowing, tray
icons, webview — Tauri's substrate (<https://github.com/tauri-apps>). tao
gives a raw window to draw or embed into; not a native-controls story.

**accesskit** (0.25.2; <https://github.com/AccessKit/accesskit>): "UI
accessibility infrastructure across platforms" — lets *custom-drawn* toolkits
publish an accessibility tree to UIA / AX / AT-SPI. Not needed when real
platform widgets are used (they bring their own), but its node/role schema is
a worked example of a cross-platform *semantic* tree, and its existence is a
reminder of what the non-native toolkits below have to rebuild.

**ashpd** (0.14.3; <https://github.com/bilelmoussaoui/ashpd>): XDG desktop
portal bindings over zbus. **zbus** (6.8.0) and **ksni** (0.4.0,
StatusNotifierItem) are the D-Bus pieces. Directly usable by a Linux adapter.

### 4.4 Rust GUI toolkits that are *not* native widgets (for the record)

All of these draw their own controls; under VISION ("no custom-drawn lookalike
widgets") they are out of scope as renderers, however good they are.
[descriptions verified from crates.io; "not native" is memory plus each
project's own description]

- **Slint** 1.19.1 — own renderer and `.slint` DSL; its "native" style borrows
  platform *looks* (via Qt's QStyle on desktop), not platform widgets.
- **Xilem / Masonry** 0.5.0 (Linebender) — reactive layer over its own widget
  toolkit and Vello renderer. Druid (0.8.3, 2023) is its discontinued
  predecessor.
- **gpui** 0.3.0 — "Zed's GPU-accelerated UI framework". Zed is fast and not
  native.
- **floem** 0.2.0 (2024) — Lapce's toolkit; own rendering.
- **Dioxus native / blitz** (0.8.0-alpha / 0.3.0-beta) — "Native renderer for
  Dioxus based on blitz", i.e. an HTML/CSS engine, not platform widgets.
- **Makepad** 1.0.0 (2025-05) and the **Robius** app-dev initiative built on
  it — own shader-based renderer.
- **Ribir** 0.4.0-alpha — own renderer.
- **Tauri** 3.0.0-alpha — system webview plus the native-facility crates of
  4.3.
- **nativeshell** 0.1.16 (2023-01) — Flutter embedder; dormant.
- **fltk-rs** 1.5.24 — FLTK's own widgets.

What these projects are good evidence *for*: declarative Rust UI authoring
styles (Xilem's view tree, Dioxus's RSX, Slint's DSL, Relm4's macros) that a
central definition could resemble. What they are evidence *against*: none.
They simply answer a different question.


---

## 5. What the four HIGs require the model to be able to express

This is the list of axes along which "the same intent" must come out
different. Sources are the current guideline documents; where a guideline is
silent and I filled in from the toolkit's behaviour or from memory, the cell
says so. Reference keys (`[A-…]` Apple, `[W-…]` Windows, `[G-…]` GNOME,
`[K-…]` KDE, `[Q-…]` Qt) resolve at the end of the section. Everything not
marked otherwise is [verified] against those pages today.

A caution about the Windows column: Microsoft's current "Windows app design"
docs are thinner on rules than the other three, and the older Win32 "UX Guide"
(Windows 7 era) is still the only place many conventions are written down. I
cite both and say which. Where they conflict (dialog button order, below) the
conflict is itself a finding.

### 5.1 Where commands live, and how importance is expressed

| Axis | macOS | Windows 11 | GNOME | KDE Plasma |
|---|---|---|---|---|
| **Complete inventory of commands** | The **menu bar**, always. "Make every toolbar item available as a command in the menu bar"; "an app's menu bar menus list all the app's commands, including those in various context menus"; fixed top-level order *App, File, Edit, Format, View, (app-specific), Window, Help* `[A-menubar]` `[A-toolbars]` `[A-context]` | No required complete surface. Command bar first; "a MenuBar can also be used when the functionality in your app is too complex for a command bar" `[W-cmd]`. Win32-era: standard *File, Edit, View, Tools, Help* for document programs, and "Hide the menu bar by default if your toolbar design makes having a menu bar redundant" `[W7-menus]` | **No menu bar.** Header-bar buttons + a **primary menu** (☰, "Main Menu") at the end of the header bar for app-level items + optional **secondary menus** for the current view/item `[G-menus]` `[G-header]` | Depends on app size: none for small apps; a **hamburger menu** on the toolbar for "a curated set of globally-scoped actions" only "if its contents can be kept to about 15 items or fewer"; otherwise "a real menubar … shows all possible actions in the app". `KHamburgerMenu` gives "both a menu bar and a hamburger menu" `[K-layout]`. The standard Help menu also carries `open_kcommand_bar`, a searchable palette of every action `[K-actions]` |
| **Primary / frequent actions** | Toolbar. "prioritize the commands that people are most likely to want"; three zones (leading: navigation + title; centre: common controls, user-customisable, collapses to overflow; trailing: "important items that need to remain available", search, the one `.prominent` primary action) `[A-toolbars]` | `CommandBar.PrimaryCommands`, "in order of their importance so that the most important commands are always visible"; they "dynamically move between the command bar and the overflow menu at breakpoints" `[W-cmdbar]`. Or directly on the canvas "If a command is constantly needed" `[W-cmd]` | "Buttons for the main user actions, such as new, add, open and back … placed at the start of the header bar"; "only … a small number of controls" `[G-header]`. One `suggested-action` or `destructive-action` styled button per view at most `[G-buttons]` | Toolbar "displaying actions contextually relevant to what's shown in the content view"; "Determine which functionality is most important to your app and keep it visible by default; don't hide it behind menus, controls that appear on hover, keyboard shortcuts, or gestures" `[K-layout]` `[K-simple]` |
| **Overflow when narrow** | System-managed overflow menu for centre items; "Don't add an overflow menu manually" `[A-toolbars]` | "See more" […] button; dynamic overflow built in `[W-cmdbar]` | Header bar contents change with view/mode; adaptive layouts collapse sidebars etc. `[G-header]` (no automatic header-bar overflow that I found — [unknown]) | Desktop→narrow table: menubar → "Hamburger menu button on the toolbar"; toolbar moves below content; status bar omitted `[K-layout]` |
| **User customisation of command placement** | Expected for rich apps: "consider letting people customize the toolbar"; View > Customize Toolbar is a standard item `[A-toolbars]` `[A-menubar]` | Not a platform convention in WinUI [unknown; none found] | None | Standard and universal: `ConfigureToolbars` and `KeyBindings` are standard actions ("Configure Tool&bars…", "Configure Keyboard S&hortcuts…") `[K-actions]`; "Either assign a keyboard shortcut to every action … or at least make shortcuts assignable by the user" `[K-power]` |
| **Unavailable commands in menus** | Menu bar: **disable, never hide** ("Always show the same set of menu items"). Context menu: **hide** ("Hide unavailable menu items, don't dim them", except Cut/Copy/Paste) `[A-menubar]` `[A-context]` | Menu bar: disable; context menus: "remove rather than disable context menu items that don't apply" `[W7-menus]` | Not stated on the menus page [unknown]; `GMenu` supports both via `hidden-when` (2.1) | Hamburger and menubar: "contextually irrelevant items disabled rather than being hidden" `[K-layout]` |
| **Context menus** | Small, relevant, ≤ one submenu level, ~3 groups; **no keyboard shortcuts shown**; everything in them must also be in the main interface `[A-context]` | "Always provide a context menu"; prefer `CommandBarFlyout`, with common commands (Copy, Cut, Paste, Delete, Share) as a horizontal row of primary commands `[W-commanding]` `[W-menus]`. Win32: "Context menus don't show shortcut keys" but do show access keys `[W7-menus]` | Opened by secondary click, Menu key or Shift+F10 `[G-keyboard]`; tabs must have one `[G-tabs]`. In collection views, secondary click *selects* (entering selection mode) `[G-selection]` | "Remember that these are *accelerators*; never rely exclusively on keyboard shortcuts or context menus to access functionality" `[K-power]` |
| **Icons in menus** | Now encouraged for common actions, "all menu items in a group, or none" (guidance added 2025-07, updated 2026-06) `[A-menus]` | Optional [memory] | Not addressed on the menus page [unknown] | Normal; icon size for menu items is specified (`IconSizes.small`) `[K-layout]` |
| **Multi-selection idiom in collections** | Standard extended selection (click, Shift/Cmd-click) [memory; not stated in the pages read] | `ListView.SelectionMode`: Single (default), Multiple (check boxes), Extended (Ctrl/Shift) `[W-listview]`; Win32 advises check-box lists when "multiple selection is essential … especially if your target users aren't advanced" `[W7-listview]` | **Selection mode**: check box on hover; when active "the header bar should show a cancel button and the heading should indicate the number of selected items" and "An action bar should show available actions for the selection, at the bottom"; only worthwhile with ≥ 3 actions `[G-selection]` | Not prescribed in the HIG pages read [unknown]; Dolphin offers both extended selection and a selection mode [memory] |

### 5.2 Settings

| Axis | macOS | Windows 11 | GNOME | KDE Plasma |
|---|---|---|---|---|
| **Command name and position** | "Settings…" (with ellipsis) in the App menu, after About; document-level options go in File `[A-menubar]` `[A-settings]` | A settings *page*; entry point "the last item in the list of navigational choices and … pinned to the bottom" of a NavigationView, or "one of the last items in the 'More' overflow menu" `[W-settings]`. Label has **no ellipsis**: "About, Advanced, Help, Options, Properties, and Settings … don't need ellipses" `[W7-menus]` | "Preferences" in the standard group at the end of the primary menu, with Keyboard Shortcuts, Help, About *App* `[G-menus]`. **No ellipsis**: "Do not add an ellipsis to labels such as Properties or Preferences" `[G-writing]` | "Configure *App*…" (**with** ellipsis; string `&Configure %1…`) `[K-actions]`, in the standard **Settings** menu — `ui_standards.rc` fixes the menubar order as *File, Edit, View, Go, Bookmarks, Tools, Settings, Help* `[K-actions]` |
| **Shortcut** | ⌘, `[A-keyboards]` | none standard `[Q-keys]` | Ctrl+, `[G-shortcuts]` | Ctrl+Shift+, `[Q-keys]` |
| **Container** | Separate window; toolbar of panes; non-customisable; title = current pane; "Dim a settings window's minimize and maximize buttons"; restore last pane `[A-settings]` | In-window page that "should open full-screen and fill the whole window", sections with headers, `SettingsCard`/`SettingsExpander` `[W-settings]` | Secondary window/dialog modal to the primary window (`AdwPreferencesWindow` is listed as a secondary window) `[G-windows]` | Configuration *pages* built with `Kirigami.FormLayout` `[K-power]` (QtWidgets: `KConfigDialog` with a page list [memory]) |
| **When changes apply** | Immediately, by convention [memory; not stated on the page read] | "When a user changes a setting, the app should immediately reflect the change" `[W-settings]` | Immediately, by convention [memory] | **Both models exist**: "Use a Switch for 'instant apply' controls … Use a CheckBox for everything else"; "CheckBoxes only take effect when the user clicks 'OK' or 'Apply'"; "Apply newly-saved settings immediately; don't require re-launching" `[K-input]` `[K-power]` |

### 5.3 Keyboard

Primary modifier: **Command** on macOS ("Prefer the Command key as the main
modifier"; "Avoid using the Control key as a modifier") `[A-keyboards]`;
**Ctrl** elsewhere ("Try to use Ctrl in combination with a letter"; "Do not
use Alt for shortcut keys, as this may conflict with access keys"; Super is
reserved) `[G-keyboard]`; KDE: "Don't use the Meta key for app-specific
shortcuts", and "never just a function key" `[K-power]` `[K-layout]`.

Standard bindings. Rows are from Qt's `QKeySequence::StandardKey` table
`[Q-keys]` (read raw today, not via a summariser), which is the one source
that tabulates all four side by side;
cross-checked against `[A-keyboards]`, `[W7-menus]` and `[G-shortcuts]` where
those state a value (✓ = agrees). On the macOS column Qt writes "Ctrl" for the
Command key; shown here as ⌘.

| Action | macOS | Windows | GNOME | KDE |
|---|---|---|---|---|
| Open | ⌘O ✓ | Ctrl+O ✓ | Ctrl+O ✓ | Ctrl+O |
| Close window/tab | ⌘W ✓ | Ctrl+F4, Ctrl+W | Ctrl+W ✓ | Ctrl+W |
| Quit | ⌘Q ✓ | — (menu item is "Exit", Alt+F4, "shortcut usually not given" `[W7-menus]`) | Ctrl+Q ✓ (but no Quit *menu item*: "Primary menus shouldn't include menu items for Close or Quit" `[G-menus]`) | Ctrl+Q |
| Preferences | ⌘, ✓ | — | — in Qt's table; Ctrl+, per `[G-shortcuts]` (**Qt and the GNOME HIG disagree**) | Ctrl+Shift+, |
| Select All | ⌘A | Ctrl+A ✓ | Ctrl+A ✓ | Ctrl+A |
| Find | ⌘F ✓ | Ctrl+F ✓ | Ctrl+F ✓ | Ctrl+F |
| Find Next | ⌘G ✓ | F3, Ctrl+G | Ctrl+G ✓ (Qt adds F3) | F3 |
| Undo / Redo | ⌘Z / ⇧⌘Z ✓ | Ctrl+Z / **Ctrl+Y** ✓ | Ctrl+Z / Shift+Ctrl+Z ✓ | Ctrl+Z / Ctrl+Shift+Z |
| New | ⌘N ✓ | Ctrl+N ✓ | Ctrl+N ✓ | Ctrl+N |
| Help | ⌘? ✓ | F1 | F1 ✓ | F1 |
| Full screen | ⌃⌘F | F11, Alt+Enter | Ctrl+F11 (Qt) | F11, Ctrl+Shift+F |
| Delete | Forward Delete, ⌃D | Del | Del, Ctrl+D | Del, Ctrl+D (and "Move to Trash" is a distinct standard action `[K-actions]`) |
| Open main menu | — | F10 / Alt | F10 `[G-keyboard]` | — |
| Context menu key | — | Shift+F10 / Menu key [memory] | Menu / Shift+F10 `[G-keyboard]` | — |

**Mnemonics / access keys.**

| | macOS | Windows | GNOME | KDE |
|---|---|---|---|---|
| Exist? | **No.** The concept does not appear in the HIG; keyboard-only operation is via Full Keyboard Access `[A-keyboards]` | Yes. "Windows indicates access keys by underlining"; hidden until Alt is pressed; unique within a menu level; commit buttons have fixed keys (Y/N) `[W7-keyboard]` `[W7-menus]` `[W7-dialog]`. WinUI: `AccessKey` property + KeyTips `[W-access]` | Yes. "As far as possible, all labelled components should have an access key"; "Provide an access key for every menu item"; shown while Alt is held `[G-keyboard]` `[G-menus]` | Yes (Qt). Standard-action strings carry them: "Open &Recent", "&Quit" `[K-actions]`. The current KDE HIG text does not discuss them (it uses "accelerators" to mean expert shortcuts) `[K-power]` |
| Marker in label strings | none | `&` in Win32 resources [memory]; a separate property in XAML | `_` (GTK `use-underline`) [memory; <https://docs.gtk.org/gtk4/class.Label.html>] | `&` |
| Localised? | n/a | "you should also consider localizing the access keys" `[W-access]` | "access keys have to be translated together with the strings" `[G-keyboard]` | translated with the string; KDE can also auto-assign [memory; <https://api.kde.org/kacceleratormanager.html>] |

Implication: a central label cannot be a bare string. It needs at least
*text*, an optional *mnemonic position per locale*, and the adapter must be
able to drop the mnemonic entirely.

### 5.4 Text conventions

| Axis | macOS | Windows | GNOME | KDE |
|---|---|---|---|---|
| **Capitalisation of commands** (menu items, buttons) | Title-style: "To be consistent with platform experiences, use title-style capitalization" `[A-menus]` | **Sentence-style**: "Use sentence-style capitalization" for menus `[W7-menus]`; current guidance is only "Capitalize the start of every string" `[W-writing]`. Standard items are literally "Save as...", "Select all", "Print preview" `[W7-menus]` | "Header capitalization" for headings, button labels, menu items, tooltips; sentence capitalization for check-box/radio/field labels and body text `[G-writing]` | "sentence case when the text is clearly a sentence. Otherwise, use title case" `[K-text]` |
| **Ellipsis rule** | "when the action requires more information before it can complete" `[A-menus]`; a push button gets one "when [it] opens another window, view, or app" `[A-buttons]`; and the standard item is "Settings…" `[A-menubar]` | "a command that needs additional information (including a confirmation)"; **not** merely because a window opens: About, Options, Properties, Settings get none; submenu parents never `[W7-menus]` | "if further input or confirmation is required … Save As…, Find…, **Delete…**"; not Properties/Preferences `[G-writing]` | "if it always requires additional user input before it completes"; must be U+2026; a button that opens a pop-up menu shows a down-arrow instead `[K-text]`; and yet "Configure %1…" `[K-actions]` |
| **Trailing period** | button titles take "no ending punctuation" `[A-alerts]` | periods end full sentences in tooltips, errors, dialogs; none on buttons/labels `[W-writing]` | "Text generally shouldn't end with a period", even full sentences in headings/descriptions `[G-writing]` | not stated in the part read |
| **Verb form** | verb or verb phrase `[A-menus]` | specific verbs over OK/Yes/No `[W7-dialog]` | "imperative verbs … Save or Update" `[G-buttons]` | action verb, imperative; dialog title echoes the invoking label ("Save… → Save File") `[K-text]` |
| **Toggle items** | either a changing label (Show Map ↔ Hide Map) or a checkmark `[A-menus]`; View menu items *must* flip ("Show Toolbar" / "Hide Toolbar") `[A-menubar]` | check marks; "Menu bar" check-mark option `[W7-menus]` | changing label only for obvious opposites (Play/Pause); "do not use this technique for settings — use check boxes or radio buttons" `[G-menus]` | not stated; KStandardAction show/hide actions are checkable ("Show Menubar") [memory] |

Implication: the same command needs, at minimum, a canonical phrase from
which title-case and sentence-case renderings can be produced *per locale*
(English-only transformation is not enough — and for most locales the
platform conventions on capitalisation differ again), plus a semantic flag for
"needs more input before acting" vs. "opens a window" vs. "will ask for
confirmation", because the three ellipsis rules key on different ones of
those.

### 5.5 Dialogs, confirmation, undo

| Axis | macOS | Windows | GNOME | KDE |
|---|---|---|---|---|
| **Button order** (LTR) | Default/most-likely on the **trailing** side; Cancel leading of it; a destructive alternative at the far leading edge `[A-alerts]` + SwiftUI placements (2.2). Qt: `… ‖ Destructive, Reject, Accept` `[Q-dbb]` | Win32: right-aligned, in the order **OK/[Do it]/Yes → [Don't do it]/No → Cancel → Apply → Help** `[W7-dialog]`. WinUI `ContentDialog`: "The 'do it' action button(s) should appear as the leftmost buttons. The safe, nondestructive action should appear as the rightmost" `[W-dialogs]`. Both put the affirmative **before** Cancel | "Always ensure that the cancel button appears first, before the affirmative button" `[G-dialogs]`. Qt: `… Reject, Accept` | Not stated in the current KDE HIG pages [unknown]. Qt's `KdeLayout`: `Help, Reset ‖ Yes, No, Action, Accept, Alternate, Apply, Destructive, Reject` — affirmative before Cancel, like Windows `[Q-dbb]` |
| **Default button** | Trailing button; responds to Return. "Don't assign the primary role to a button that performs a destructive action" `[A-buttons]`; to force reading, give *no* default `[A-alerts]` | One button may be `DefaultButton`; every dialog needs a "safe, nondestructive" close action, which Esc triggers `[W-dialogs]` | Return activates the affirmative button — "should not be done if its action is irreversible, destructive"; Esc cancels `[G-dialogs]` | not stated |
| **Destructive styling** | Destructive style only for an action "people didn't deliberately choose" — after an explicit Empty Trash, the confirm button is *not* styled destructive `[A-alerts]` | not addressed in the pages read | `destructive-action` style; at most one suggested/destructive button per view `[G-buttons]` | "use standard iconography for destructive actions" `[K-simple]` |
| **Confirm or undo?** | "Avoid displaying alerts for common, undoable actions, even when they're destructive"; alert for "an uncommon destructive action that they can't undo" `[A-alerts]` | "For actions that can't be undone and have major consequences, we recommend using a confirmation dialog … For actions that can be undone, offering a simple undo command is usually enough" `[W-cmd]`; "Don't confirm commit buttons" except potentially catastrophic ones `[W7-dialog]` | "undo is typically a better option than a confirmation dialog"; offer it "typically using a toast"; confirm only when undo is impossible `[G-dialogs]` `[G-toasts]` | "Offer an undo for every action that removes content not trivial to re-add"; deferred deletion; "Move files to the trash, don't delete them immediately"; undo UI "dismissable and non-modal" (passive notification or `InlineMessage`) `[K-simple]` |
| **Where undo is offered** | Edit ▸ Undo *Action Name* at the top of the Edit menu, ⌘Z; label names the action ("Undo Typing") `[A-undo]` `[A-menubar]` | an undo command (no prescribed surface) `[W-cmd]` | a toast with an Undo button, bottom-centre of the window `[G-toasts]` | passive notification / inline message with an undo action `[K-simple]` |
| **When to use a dialog at all** | alerts sparingly; never at launch `[A-alerts]` | "Dialogs can be disruptive and should only be used in certain situations" `[W-cmd]` | "Never pop up a dialog window unexpectedly"; always modal to a parent; error dialogs "should be avoided where possible … toasts can be a good alternative" `[G-dialogs]` | "Only interrupt the user with a dialog window for one of two reasons" (blocking input/confirmation; progress that must finish first); "Never use a dialog to create more dialogs" `[K-input]` |

Note the deepest disagreement here is not button order (a table lookup) but
**what a "delete" turns into**: on macOS an Edit-menu-undoable operation with
no alert; on GNOME an immediate action plus a transient toast; on KDE
move-to-trash or a deferred delete with an inline undo; on Windows a confirm
dialog *or* an undo command depending on reversibility. A central definition
that says "ask for confirmation" has already chosen the wrong idiom for two
platforms. It would have to say "this is destructive; it is / is not
reversible; here is how to reverse it".

### 5.6 Long-running work

| Axis | macOS | Windows | GNOME | KDE |
|---|---|---|---|---|
| **Thresholds** | none numeric; "When possible, use a determinate progress indicator" `[A-progress]` | feedback needed from ~2 s; ≤ ~5 s use an activity indicator/busy pointer, longer a progress bar `[W7-progress]` | spinner for short tasks; progress bar "as a rule of thumb, tasks that take over 30 seconds" `[G-progress]` | "Display a progress indicator for tasks that take longer than a second" `[K-simple]` |
| **In-window form** | bar or spinner; switch indeterminate→determinate when possible; Cancel, and Pause when cancelling loses work `[A-progress]` | `ProgressBar` (non-blocking) vs `ProgressRing` (indeterminate ring "blocks user interaction") `[W-progress]`; modeless progress preferred; "Use Cancel if [it] returns the environment to its previous state …; otherwise, use Stop" `[W7-dialog]` | Bar shows *time remaining*, text like "About 3 minutes left"; one combined bar for simultaneous subtasks; a thin bar "attached to the bottom of the header bar" for background work; "progress windows are not recommended" `[G-progress]` | `BusyIndicator` if indeterminate, `Kirigami.LoadingPlaceholder` otherwise; a dialog only for work that "must complete before the app can continue" `[K-simple]` `[K-input]` |
| **Outside the window** | Dock-tile progress and Finder-style progress on the file being written (`NSProgress`) [memory; <https://developer.apple.com/documentation/foundation/progress>] | Taskbar-button progress (`ITaskbarList3::SetProgressValue`) [memory; <https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itaskbarlist3-setprogressvalue>] | System notification when the result matters while the app is unfocused `[G-toasts]` (notifications are "probably a better choice" then) | "Task Manager progress bars and system notifications can show job progress"; show percentage on the Task Manager entry "for jobs and tasks the user has explicitly initiated"; do **not** live in the System Tray `[K-status]`. Plasma's notification-area job tracker via `KJob`/`KUiServerV2JobTracker` [memory] |

Implication: a *job* is a first-class object (title, determinate fraction or
not, estimated time remaining, cancellable?, pausable?, is-cancel-lossless?,
user-initiated?) that each adapter surfaces in two or three places, not a
progress-bar widget.

### 5.7 Empty states

| macOS | Windows | GNOME | KDE |
|---|---|---|---|
| No dedicated HIG page found among those read [unknown]. API exists: SwiftUI `ContentUnavailableView` [memory; <https://developer.apple.com/documentation/swiftui/contentunavailableview>] | Nothing found in the pages read [unknown] | **Placeholder pages** (`AdwStatusPage`): image + heading ("Empty Folder") + optional description + optional action button ("one place where the suggested button style can be appropriate"); illustrated style only for the app's initial empty view, symbolic elsewhere `[G-placeholders]` | `Kirigami.PlaceholderMessage`: "an icon, explanation text, and ideally a … `helpfulAction` button"; for a content app, "a placeholder message to open a file … [or] a list or grid of recently-accessed content" `[K-simple]` |

### 5.8 Windows, documents, tabs, lifecycle

| Axis | macOS | Windows | GNOME | KDE |
|---|---|---|---|---|
| **App vs. window lifetime** | App outlives its windows and the menu bar persists with none open [memory]; Quit is distinct from Close (⌘Q vs ⌘W; "Quit and Keep Windows" on Option) `[A-menubar]` | App is its window(s); "Exit" closes [memory] | Windows are primary; "closing one primary window should not result in other primary windows being closed"; no Quit item in menus `[G-windows]` `[G-menus]` | "Don't keep running in the background as a System Tray icon when closed"; users "generally expect apps to quit when their windows are closed" `[K-simple]` `[K-status]` |
| **Document model** | Rich and specific: File ▸ New / Open… / Open Recent / Close / Save / Duplicate / Rename… / Move To… / Export As… / Revert To; autosave ("Automatically save changes periodically"); "Prefer Duplicate to … Save As" `[A-menubar]`; `NSDocument` implements it `[A-nsdoc]` | File ▸ New / Open... / Close / Save / Save as... / Print... / Exit `[W7-menus]` | Standard shortcuts for New/Open/Save/Save As; no prescribed menu `[G-shortcuts]` | `KStandardAction` New/Open/OpenRecent/Save/SaveAs/Revert/Close/Quit merged into `ui_standards.rc`'s File menu `[K-actions]`; show recent files (`KRecentDocument`) rather than restoring state in viewer-type apps `[K-simple]` |
| **Single vs. multiple main windows** | Multiple document windows normal; system window tabbing (Window ▸ Merge All Windows, Move Tab to New Window) `[A-menubar]`; main vs. key window distinction `[A-windows]` | Either; document tabs via `TabView` with tear-out ("Drag and drop tabs between windows") `[W-tabview]` | "Apps can be restricted to a single primary window, or … multiple primary windows … (common in viewer and editor apps)" `[G-windows]` | not prescribed |
| **Tabs** | Systemwide window tabs; Close Tab replaces Close in File `[A-menubar]` | `TabView` "document tabs"; for static tabs prefer NavigationView `[W-tabview]` | For "a mutable set of content items"; tab bar may hide with one tab; each tab has a context menu ending in Close; Ctrl+T / Ctrl+W `[G-tabs]` | "Mutable" tabs: above content, re-orderable, close buttons, hidden when only one; standard shortcuts from `KStandardShortcut` `[K-content]` |
| **Secondary windows** | Panels, sheets attached to a window `[A-windows]` | In-window `ContentDialog`; separate windows less common [memory] | "Secondary windows should always belong on a primary window"; typically modal; "Avoid stacking secondary windows" `[G-windows]` | Kirigami dialogs/sheets; pages for content that fills the window `[K-content]` |
| **State restoration** | Window state restoration is a system feature [memory] | not addressed | "Apps which restore a particular view … should also restore their previous window size" `[G-windows]` | "Always remember the window size and position (on X11)" `[K-simple]` |
| **Standard window commands** | "Provide a Window menu even if your app has only one window. Include the Minimize and Zoom menu items"; View menu required if any of toolbar/sidebar/full screen exist `[A-menubar]` | none in menus | Ctrl+W closes; modal windows close on Esc `[G-windows]` | "Don't put standard app and window management actions like 'Quit' and 'Minimize' in a hamburger menu" `[K-layout]` |

### 5.9 Lists and tables

| Axis | macOS | Windows | GNOME | KDE |
|---|---|---|---|---|
| **Sorting** | "let people click a column heading to sort …; if people click the heading of a column that's already sorted, re-sort the data in the opposite direction"; resizable columns; consider alternating row colours `[A-lists]` | Sort by column, reorder and resize columns, show "the most useful columns by default and allow users to add or remove columns" `[W7-listview]` | Column view: header shows an arrow; first click "natural order" (down arrow), second click reverse (up arrow); "By default, use a list order that will be most useful" `[G-columns]` | Use a table only for "3 or more pieces of data per list item"; if "sorting or reversing the order of any column does not make sense, instead use a list view" `[K-content]` |
| **Activation (open)** | double-click [memory] | double-click, or single `ItemClick` when `IsItemClickEnabled` `[W-listview]` | single click activates in most lists [memory] | **A user setting** (single- vs double-click to open), which apps must honour [memory; the HIG has only a "TODO: Picture of the single/double click setting" marker `[K-content]`] |
| **Selection feedback** | navigation lists keep the row highlighted; option lists highlight briefly `[A-lists]` | selection modes above (5.1) | selection mode (5.1) | "Use bold text for the selected or actively-used list or grid item" `[K-content]` |

### 5.10 Reference keys

Apple HIG (<https://developer.apple.com/design/human-interface-guidelines/…>):
`[A-menubar]` the-menu-bar · `[A-menus]` menus · `[A-context]` context-menus ·
`[A-toolbars]` toolbars · `[A-buttons]` buttons · `[A-alerts]` alerts ·
`[A-settings]` settings · `[A-keyboards]` keyboards · `[A-undo]` undo-and-redo
· `[A-progress]` progress-indicators · `[A-windows]` windows · `[A-lists]`
lists-and-tables — each at
`https://developer.apple.com/design/human-interface-guidelines/<name>`.
`[A-nsdoc]` <https://developer.apple.com/documentation/appkit/nsdocument>.

Windows, current: `[W-cmd]`
<https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics>
· `[W-commanding]`
<https://learn.microsoft.com/en-us/windows/apps/design/controls/commanding> ·
`[W-cmdbar]`
<https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar> ·
`[W-menus]`
<https://learn.microsoft.com/en-us/windows/apps/design/controls/menus-and-context-menus>
· `[W-dialogs]`
<https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/dialogs>
· `[W-settings]`
<https://learn.microsoft.com/en-us/windows/apps/design/app-settings/guidelines-for-app-settings>
· `[W-access]`
<https://learn.microsoft.com/en-us/windows/apps/design/input/access-keys> ·
`[W-writing]`
<https://learn.microsoft.com/en-us/windows/apps/design/style/writing-style> ·
`[W-progress]`
<https://learn.microsoft.com/en-us/windows/apps/design/controls/progress-controls>
· `[W-listview]`
<https://learn.microsoft.com/en-us/windows/apps/design/controls/listview-and-gridview>
· `[W-tabview]`
<https://learn.microsoft.com/en-us/windows/apps/design/controls/tab-view>.

Windows, Win32 UX Guide (Windows 7 era, still published): `[W7-menus]`
<https://learn.microsoft.com/en-us/windows/win32/uxguide/cmd-menus> ·
`[W7-dialog]`
<https://learn.microsoft.com/en-us/windows/win32/uxguide/win-dialog-box> ·
`[W7-keyboard]`
<https://learn.microsoft.com/en-us/windows/win32/uxguide/inter-keyboard> ·
`[W7-progress]`
<https://learn.microsoft.com/en-us/windows/win32/uxguide/progress-bars> ·
`[W7-listview]`
<https://learn.microsoft.com/en-us/windows/win32/uxguide/ctrl-list-views>.

GNOME HIG (<https://developer.gnome.org/hig/>): `[G-menus]`
patterns/controls/menus.html · `[G-header]`
patterns/containers/header-bars.html · `[G-buttons]`
patterns/controls/buttons.html · `[G-dialogs]` patterns/feedback/dialogs.html
· `[G-toasts]` patterns/feedback/toasts.html · `[G-placeholders]`
patterns/feedback/placeholders.html · `[G-progress]`
patterns/feedback/progress-bars.html · `[G-windows]`
patterns/containers/windows.html · `[G-selection]`
patterns/containers/selection-mode.html · `[G-columns]`
patterns/containers/list-column-views.html · `[G-tabs]`
patterns/nav/tabs.html · `[G-keyboard]` guidelines/keyboard.html ·
`[G-writing]` guidelines/writing-style.html · `[G-shortcuts]`
reference/keyboard.html.

KDE HIG (<https://develop.kde.org/hig/>; Markdown source under
<https://invent.kde.org/documentation/develop-kde-org/-/tree/master/content/hig>):
`[K-layout]` layout_and_nav · `[K-simple]` simple_by_default · `[K-power]`
powerful_when_needed · `[K-input]` getting_input · `[K-status]` status_changes
· `[K-text]` text_and_labels · `[K-content]` displaying_content.
`[K-actions]` KDE Frameworks source: standard-action table
<https://raw.githubusercontent.com/KDE/kconfig/master/src/gui/kstandardactions_p.h>
and <https://raw.githubusercontent.com/KDE/kxmlgui/master/src/ui_standards.rc>.

Qt: `[Q-keys]` <https://doc.qt.io/qt-6/qkeysequence.html> (Standard Shortcuts
table) · `[Q-dbb]`
<https://raw.githubusercontent.com/qt/qtbase/dev/src/gui/kernel/qplatformdialoghelper.cpp>.


---

## 6. Design pressures for our abstraction

No design is chosen here. These are the forces any proposal should be argued
against.

### (a) Ideas with a good track record — steal these

1. **A command registry as the spine.** Stable IDs; one definition carrying
   label, description, icon intent, default shortcut intent, enablement, and
   typed parameters; referenced by every surface including automation. All
   four platforms have a native object to map it onto (2.1), and every
   long-lived extensible app converged on it (2.4).
2. **Separate "can this run now?" from "should this be shown here?"**
   Enablement belongs to the command; visibility belongs to a placement. The
   platforms differ on hide-vs-disable *per surface* (5.1), so the adapter
   needs both facts, not a merged one.
3. **A standard-action catalog** whose members carry platform-supplied label,
   mnemonic, icon, shortcut and position. Precedents: `KStandardAction`,
   `StandardUICommand`, `QKeySequence::StandardKey`, AppKit's first-responder
   actions, PUC smart templates. Note the catalogs differ in membership
   (Windows has no standard Preferences/Quit/About), so "standard" must be
   allowed to mean "absent here".
4. **Closed role enums resolved by per-platform tables**, wherever the space
   of intents is genuinely closed: dialog button roles (`QDialogButtonBox`,
   SwiftUI modal placements), app-menu roles (`QAction::MenuRole`), button
   roles (primary/cancel/destructive). Tables are predictable and reviewable;
   this is the one adaptation mechanism with decades of quiet success.
5. **A small semantic placement vocabulary with one-sentence definitions**
   (SwiftUI's nine toolbar placements; ~20 command-group slots). Small enough
   that an app author can pick correctly without knowing any platform's
   mapping.
6. **Relative importance / priority with atomic groups**, feeding each
   platform's own overflow machinery (`NSToolbarItem.visibilityPriority`,
   `CommandBar` dynamic overflow, Android `ifRoom`, KDE's "≤ ~15 items →
   hamburger" rule, GNOME's "small number of controls" in the header bar).
7. **Platform-owned skeleton, app contributes by anchor.** The platform
   adapter owns the standard menu/toolbar structure (`ui_standards.rc`,
   SwiftUI default command groups, `UIMenuBuilder`); the app's definition adds
   to, replaces or removes named groups.
8. **Placement as data**, so that the user can customise it where the
   platform expects that (KDE: mandatory; macOS: expected for rich apps) and
   so the adapter can *explain* it.
9. **Invoke/execute split** (Blender, Emacs): the operation with typed
   arguments is one thing; interactively gathering those arguments is another.
   This is what lets the same definition be a button, a shortcut, a palette
   entry, an AppleScript verb, a D-Bus method and a COM method.
10. **A universal fallback surface** on every platform where every command is
    reachable (macOS menu bar by HIG mandate; KDE menubar/KCommandBar; a
    palette elsewhere), which makes adaptive demotion safe.
11. **Effects as data** (Crux, Elm): the core requests "run this job", "ask
    for a destination folder", "offer undo for this"; the adapter fulfils it in
    the platform's idiom. Section 5.5/5.6 show that "delete" and "long job"
    are *not* widget choices but idiom choices, and only an effect-level
    description leaves room for that.
12. **An explicit, labelled escape hatch** beside every semantic API
    (SwiftUI's positional placements). Its absence — not the semantic layer —
    is what developers actually complain about in SwiftUI (2.2). This is also
    CLAUDE.md's "a good default is a default, not a ceiling".
13. **Context of use as an explicit run-time input** (window width, input
    modality, user settings such as KDE's click policy), not only compile-time
    platform.
14. **Participate in the toolkit's object model** rather than treating it as a
    widget factory (Ghostty's GTK rewrite; SwiftUI's `List` being right only
    where it inherits `NSTableView`). Delegate behaviour to the mature native
    control wherever one exists.

### (b) Failure modes to design against

1. **Unpredictability.** "The connection between specification and final
   result can be quite difficult to understand and control" (Myers et al.).
   Design against it by preferring tables to heuristics, by making every
   adaptation decision inspectable ("why is Extract in the overflow on
   GNOME?"), and by making every rule overridable.
2. **Low ceiling / lowest common denominator.** Any feature expressible only
   if all four platforms have it will produce four mediocre apps. The model
   has to admit platform-only facilities (macOS Services, Quick Look, document
   versions; KDE toolbar editing; GNOME selection mode; Windows jump lists) as
   first-class optional facets, the way muda documents "Unsupported" per
   platform — but with *policy*, not just holes.
3. **High threshold / a new language.** XML UIDLs and transformation rule
   languages were a main reason MBUID stayed academic. Whatever the central
   definition is written in, a newcomer should be able to read it as ordinary
   Rust (or ordinary data) and predict the result.
4. **The mapping problem moved, not solved.** If the semantic vocabulary is
   too abstract, the adapters become four ad-hoc rule engines nobody can
   reason about; if too concrete, it is a widget toolkit and the platforms
   converge on the least common idiom. LibreOffice's welding shows the second
   failure even when it works: the description is GTK-shaped.
5. **Re-implementing behaviour the platform already has.** The SwiftUI
   complaints (text undo, table selection, drag sessions, context-menu focus
   rings) are all cases of a semantic layer replacing rather than delegating.
6. **Heuristics on labels.** Qt's `TextHeuristicRole` and Eto's fixed menu
   names: locale-dependent and surprising. Roles must be stated, not inferred
   from text.
7. **Strings treated as strings.** Capitalisation style, ellipsis rule,
   mnemonic marker and even the *noun* ("Settings…" / "Settings" /
   "Preferences" / "Configure App…"; "Quit" / "Exit" / nothing) differ (5.2,
   5.4). A label model that is one translatable string per command cannot be
   correct on four platforms.
8. **Moving targets.** GNOME introduced and retired the app menu within a
   decade; Apple's SwiftUI reference and HIG currently disagree on where the
   macOS primary action sits; Windows guidance has two generations in force
   that disagree on dialog button order semantics. Idiom rules must be
   *versioned data owned by the adapter*, cheap to change, with their source
   cited — not constants scattered through code.
9. **Model proliferation and lost round-trips** (Vanderdonckt's C4, C14). Every
   extra layer between definition and widget is a place where a fix made at
   one level fails to propagate.
10. **Boundary bugs.** Ghostty: essentially all memory bugs were at the
    core/toolkit C boundary, and fighting the toolkit's ownership model forced
    a rewrite. Four toolkits, four object models (ObjC retain/release, WinRT
    COM refcounts, GObject refcounts + floating refs, QObject parent
    ownership).
11. **Hidden cost centres from the logic-sharing post-mortems** (Dropbox,
    Slack): custom frameworks, custom tooling, and platform differences that
    leak into the shared layer anyway. For this project the first two are
    accepted costs; the third is the thing to keep honest about.
12. **Parity drift between front ends** (Transmission's GTK vs Qt clients).
    If adapters can silently not implement a facet, they will. Crux's
    exhaustive-match property (a new core capability fails to compile in every
    shell until handled) is the known countermeasure.
13. **Serialising everything across the boundary.** A message-passing view
    model is at odds with pull-based virtualised lists of 100,000 rows that
    each toolkit wants to drive itself.

### (c) Open questions to litigate

1. **How far past commands does the semantic layer go?** Commands,
   standard-action catalog and role enums are safe. Collections, selections,
   documents, jobs and settings each have far less prior art as *adaptable*
   semantic objects (SwiftUI `DocumentGroup`/`Settings` are the only
   precedents found, and both are thin). Which of these get a semantic model
   in v1, and which stay as per-platform code behind an effect?
2. **Importance: ordinal, categorical, or both?** SwiftUI uses categories
   (primary/secondary/…); Android/WinUI/AppKit use order + if-room; KDE's and
   GNOME's rules are thresholds on counts. What does the central definition
   state so that all four adapters can derive their answer — and is "relative
   importance" stable across contexts (e.g. empty archive vs. selection
   present)?
3. **Build-time generation or run-time adaptation — per platform?** KDE wants
   an `*ui.rc` file on disk that users can override; GNOME wants `GMenu` +
   Blueprint/GtkBuilder; AppKit could use either nibs or code; WinUI wants
   XAML or code. Run-time context (width, user toolbar edits) exists on all
   four. Is the answer the same for all platforms, and for all surfaces?
4. **Who owns layout of content areas?** Prior art for semantic *placement of
   commands* is strong; for *layout of a main window* it is essentially absent
   (MBUID's weakest results; winio/libui punt to manual or lowest-common
   layout). Is the main window described semantically ("a collection view with
   a path bar and an optional preview"), or written per platform?
5. **How are labels modelled?** Options visible in the prior art: per-platform
   strings chosen by the app; a canonical phrase plus casing/ellipsis rules
   applied by the adapter; catalog-supplied strings for standard actions plus
   app-supplied for the rest. What carries mnemonics, and how does this
   interact with translation tooling (gettext/Fluent, `.strings`, `.resw`,
   `.po`, Qt `.ts`)?
6. **What exactly is "destructive" and "reversible" in the model**, given
   5.5: undo stack entry (macOS), toast with undo (GNOME), trash/deferred
   deletion (KDE), confirm-or-undo (Windows)? Is undo a core capability or an
   adapter-provided facility?
7. **How do platform-only capabilities enter?** Optional facets on a shared
   object; separate per-platform extension definitions; or an untyped
   escape hatch to the adapter? How do we keep the "four peers" promise while
   allowing a platform to have something the others lack?
8. **Is the escape hatch per-item, per-surface, or per-window?** SwiftUI's is
   per-item (positional placement) and is still criticised as insufficient for
   the menu bar. At what granularity can an app say "on this platform, do
   exactly this"?
9. **How is an adaptation decision made inspectable?** A debug surface that
   answers "which rule put this action here?" is the direct answer to the
   predictability critique; nothing in the prior art has one. Is it a
   requirement?
10. **What is the conformance test for "plastic"?** Which properties must hold
    on every platform (every command keyboard-reachable; every toolbar command
    available elsewhere; destructive never default; nothing blocks the UI
    thread), and are they checked mechanically against the definition?
11. **Does the Swift question survive contact with evidence?** Ghostty's
    author concluded "modern macOS development effectively requires Swift".
    VISION wants minimal Swift. This needs the binding-strategy research
    (objc2 coverage of the AppKit surface we need; App Intents/Shortcuts being
    Swift-only) before the abstraction's macOS adapter shape can be argued.
12. **How do collections cross the boundary?** Pull-based data sources per
    toolkit (`NSTableViewDataSource`, `GListModel`, `QAbstractItemModel`,
    `ItemsRepeater`/`IItemsSource`) versus a pushed view model. This decides
    whether the Crux-style serialised boundary is viable at all for the main
    view.
13. **Should `winio` be read as prior art or as a dependency candidate for
    the binding layer only?** It already carries Rust bindings to WinUI 3, Qt,
    GTK 4 and AppKit behind one widget API. Its *abstraction* is the wrong
    level for us; its *bindings and event-loop integration* may not be.

---

## 7. Unknowns, gaps, and things to re-verify

- **Not read in full / relied on summaries.** MARIA's interactor taxonomy;
  the Thevenin & Coutaz 1999 text itself; the Puerta & Eisenstein paper body;
  Eclipse, Blender and Eto documentation (search summaries only); the
  1Password and Slack posts (secondary quotes).
- **Blocked today.** GitHub REST API (repo trees for Transmission, HandBrake,
  VLC, Ghostty not listed); LibreOffice Bugzilla (bot wall); the *i-com* PDF on
  the publisher site (read from the UCLouvain mirror instead).
- **Ghostty specifics from a non-canonical mirror.** `apprt.Action` /
  `performAction` details came from a third-party git mirror's snapshots.
  Whether Ghostty now ships AppleScript or other automation support on macOS
  was not established.
- **Windows 11 conventions are under-documented.** No current Microsoft source
  found for: empty states; a standard Settings shortcut; whether menus should
  carry icons; toolbar customisation. First-party app behaviour (File
  Explorer, Notepad, Terminal, Photos) needs to be observed directly and
  written up in its own research file. WinUI `ContentDialog` and the Win32 UX
  Guide describe button order in different vocabularies (leftmost "do it" vs.
  right-aligned OK…Cancel); they agree on affirmative-before-cancel, but a
  first-party Windows 11 dialog should be inspected to confirm alignment.
- **KDE HIG silences.** The rewritten KDE HIG (2024–26) does not state dialog
  button order, mnemonic rules, or multi-selection idiom; I fell back on Qt's
  `KdeLayout` table and KDE Frameworks source. Plasma's single/double-click
  default and how apps read it were not verified today.
- **GNOME HIG silences.** Hide-vs-disable for menu items; whether header bars
  have any automatic overflow; instant-apply for preferences (believed
  universal, not found stated).
- **macOS details from memory.** App-outlives-windows; Dock-tile and
  Finder progress via `NSProgress`; immediate-apply settings; standard list
  activation. All are well known but were not found on the HIG pages read.
- **Apple's primary-action placement conflict** (SwiftUI reference: leading
  edge; HIG: trailing side). Which reflects macOS 26 behaviour should be
  settled by running a SwiftUI app with a `.primaryAction` item and looking.
- **No measurement** exists (that I found) of how much code a semantic UI
  layer saves versus hand-writing N front ends. Transmission, HandBrake and
  Ghostty are the comparison class, and none publishes per-front-end effort.
- **Crates.io figures** are as returned by the API on 2026-12-24; I did not
  audit the health of any crate beyond version and last-publish date.
