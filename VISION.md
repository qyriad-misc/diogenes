# Vision

> **Diogenes**: a genus of hermit crab — a crab that lives in whatever shell
> the local shore provides — sharing its name with the philosopher who lived
> in a storage jar and who answered a checklist definition of "man" with a
> plucked chicken. *Behold: a native GUI toolkit.*
> (What is and is not documented about the name: `docs/research/name.md`.)
>
> This file is the *why*. Read it before doing anything in this repository.
> Decisions that follow from it live in `docs/decisions/`; the evidence they
> rest on lives in `docs/research/`.

## The experiment

There is a concept called the **Mac-assed Mac app**: an app that is not merely
*running* on the Mac, nor merely *looking* like a Mac app, but one that behaves
the way the platform's own best apps behave, in every corner a long-time user
of that platform would poke at. Sketch, Nova, and IINA are examples. Other
platforms do not name the idea so explicitly, but apps like that exist there
too, usually first-party.

This project is an attempt to build a **$platform-assed app for every major
desktop platform, from one codebase**:

| Platform       | What "assed" means there (to be sharpened in `docs/research/`) |
|----------------|-----------------------------------------------------------------|
| macOS          | AppKit. Feels like an app Apple or Panic would ship.            |
| modern Windows | Feels like a current first-party Windows 11 app.                |
| KDE Plasma     | Feels like Dolphin, Kate, Ark: a KDE Frameworks citizen.        |
| GNOME          | Feels like a GNOME Circle / core app: libadwaita, HIG.          |

KDE and GNOME are **two separate platforms** here, not "Linux".

### The owner's requirements, in their words

These are quoted from the original brief. Do not paraphrase them into
something weaker.

> What I want, is a $platform-assed app, for each major desktop platform:
> macOS, modern Windows, KDE, and Gnome (yes both Linux platforms separately),
> as *one* codebase, with as much shared code as possible. For the icing on the
> cake, ideally primarily using a language none of these platforms are native
> to (like Rust, though it doesn't *specifically* have to be Rust). But that
> means e.g. using AppKit (or SwiftUI, but AppKit is acceptable for this as iOS
> is not a goal) with as little Swift and Objective C code as possible.

> Beyond the UI, it should support each platform's automation and inspection
> APIs where applicable (AppleScript, Shortcuts, D-Bus, uhhh is COM applicable
> here? etc).

> Unless you think there's a really compelling reason to otherwise, this should
> avoid generic multi-platform UI frameworks. Rather it should have its *own*
> abstraction library, because — I imagine — not only do you need to, say,
> render a button on each platform, but whether some action becomes a *button*
> at all versus some other control might be different for different platform
> conventions based on context. Ideally instead of e.g. the macOS UI being
> *defined* in Swift source, the abstract UI as a whole is defined centrally
> and adapted to each platform (adaptation at build-time and/or adaptation at
> runtime are both acceptable).

> What should this app actually *do*? It's not important, really, it's just a
> vector for this experiment. For the experiment to be meaningful it should
> have *some* real complexity, UI design considerations, and platform
> considerations, but it shouldn't be trying to do something that's hard to get
> right even for one platform. To that end, we're thinking an archive manager,
> like 7-zip, KDE Ark, etc. Normal CRUD stuff, with mostly straightforward
> operations but also a few places for "smart" ones — smart extract, compress
> "in-place", attempts to open archive's file "in-place" (or what appears to be
> so from the user's perspective), and also requires performance
> considerations for each platform on both the UI side (rendering and scrolling
> through very large lists of files) and the backend side (extracting very
> large files from archives versus extracting many many small files, and same
> for adding, both without making the application unresponsive if the disk or
> system is slow).

> Since the functionality isn't actually the focus supporting just ZIP is fine,
> but if you want the extra challenge then add as many archive formats as you
> want~ For another bonus points challenge: include codebase-native-language
> backends for each library, but also dynamically try to use that platform's
> archive abstractions (e.g., KIO), and intelligently select (or mix) the
> backend based on what's actually available and working.

> If you're *really* up for a challenge, you can try to make it easy to
> cross-compile from and to each of these platforms 😉

## What this implies

**The app is the vector; the abstraction is the experiment.** The interesting
artifact is the library that lets one central definition of an application
become four different, each-correct applications. The archive manager exists
to put real pressure on that library.

**The abstraction is semantic, not visual.** A generic toolkit asks "how do I
draw a button on each platform?" This project asks "the user can *extract the
selection*; what does each platform do with that fact?" On one platform that
is a toolbar button, on another a menu item with a standard shortcut, on
another a header-bar suffix that collapses into a menu when narrow, and in
all of them it is also a scriptable verb. The central definition states
*intent* (actions, documents, collections, selections, long-running jobs,
settings, their relationships and relative importance). Each platform's
adapter owns the *idiom*.

**Native means the platform's own toolkit, driven directly.** No Electron, no
Flutter, no Qt-on-Mac, no GTK-on-Windows, no custom-drawn lookalike widgets.
The platform toolkit is the renderer, the accessibility provider, the
text-input stack, and the source of every behaviour users expect without
knowing they expect it.

**Mostly Rust.** Code in a platform's own language (Swift, Objective-C, C++,
C#, XAML, QML) is a cost to be justified each time and kept generic: a shim
that exposes a toolkit to Rust is acceptable; app logic or UI definition
written in the platform language is what the experiment is trying to avoid.

**Automation and inspection are part of the surface, not an add-on.** The
same central definition that yields menus and buttons should yield the
scripting dictionary, the D-Bus interface, the COM object model, the
Shortcuts actions. Accessibility (AX, UI Automation, AT-SPI) comes with
using the real toolkit and must not be broken by how we use it.

**Performance is a platform consideration, not only an algorithmic one.**
A hundred-thousand-entry archive must scroll the way that platform's file
manager scrolls. A slow disk must never freeze a window. Each platform has
its own right answer for virtualised lists, for progress reporting, and for
where a long job shows up outside the window.

**Backends are discovered, not assumed.** Native-Rust archive backends are
the floor; platform archive facilities are probed at runtime and used where
they are present, working, and better.

**The four platforms are peers.** Windows correctness is a requirement, not
best-effort. No platform is "the real one" that the others approximate.

## How to tell whether it worked

A long-time user of each platform should be unable to tell, from using the
app, that it shares a codebase with three others — and a developer reading
the codebase should find most of it shared.
