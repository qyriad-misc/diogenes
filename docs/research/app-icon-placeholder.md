# The placeholder icon

As of **2026-12-25**. Seen with GTK 4.24.1, libadwaita 1.10.0, Qt 6.12.1, KDE Frameworks
6.33.0, KWin 6.6.6 and librsvg 2.63.4, all from the Nix dev shell in the headless session.
The owner asked for a placeholder (0019 D8). The files and how to render them:
`assets/icons/README.md`.

## The idea

A jar with its lid lifted, and a crab looking out and holding on to the rim. The jar is the
philosopher's *pithos* and the crab's borrowed shell (`name.md`), and a container with
something in it is what the app is about.

Three sketches were drawn and looked at in 256, 64, 32 and 16 px
(`assets/app-icon-sketches.png`, in this order):

1. **An upright jar, the crab at its mouth.** Chosen: at 16 px the outline is still a jar and
   the two blue claws are still apart from it. The sketch's eyes stood above the rim and
   disappeared on a light background, so a lid was added: now the white eyes have the dark
   of the jar behind them on any background.
2. **A carton with a shell's spiral on it and one claw.** Rejected: at 16 px a brown square
   with a smudge, and a box is what every archive manager has.
3. **A jar on its side, seen into the mouth.** Rejected: at 16 px a ring; what was in it
   could not be told, and it did not read as a jar at any size.

In the result (`../milestones/m1/app-icon-sizes.png`), 32 px still has pupils and pincers. At
16 px there are a lid, two light spots in a dark gap, two blue lumps and an orange belly
with a band; the pincers are gone, and that it is a crab must be known.

## What each platform asks for, and what was done

**GNOME** ([app icons](https://developer.gnome.org/hig/guidelines/app-icons.html),
[template](https://gitlab.gnome.org/Teams/Design/HIG-app-icons/blob/master/template.svg),
[palette](https://developer.gnome.org/hig/reference/palette.html)). A 128 px canvas that is
not to be filled, a 2 px grid, a common baseline, the palette's colours, flat colour on
straight surfaces, a front profile at the bottom usually not above 4 px, no shadow outside
the silhouette, and a symbolic icon with the same metaphor where possible. Done: the
template's upright shape (its guide is 87 × 111 px, from about 8.5 to 119.5; the jar
is 88 × 112), which the claws overstep by 8 px on each side; the palette's
oranges and blues; 4 px profiles. The template's guides were read from its source, not
overlaid. The symbolic icon keeps lid, eyes and jar and leaves the claws out.

**KDE** ([colourful icons](https://develop.kde.org/hig/icons/colorful/),
[application icons](https://develop.kde.org/hig/icons/colorful/application/)). Contrary to
what is often said, Breeze's app icons are *not* flat: "Don't make your icon flat". 48 px with
4 px margins, into which small details may extend sideways; fills lighter above than below; a
1 px hard shadow; 45° shadows of the foreground on its base; at most two or three layers;
a silhouette and colours of its own. Done, but for the 45° shadows: they have to end at the
edge of what they fall on, which wants a clip, and are lost on a drawing this small.

**The freedesktop specification** ([Icon Theme 0.13](https://specifications.freedesktop.org/icon-theme/latest/),
"Installing Application Icons") has third parties install into `hicolor`, which every theme
falls back to: "minimally" a 48 × 48 PNG, optionally an SVG in `scalable/apps`, which "means
most desktops will have one icon that works for all sizes". Only the SVG is
installed: the app needs GTK 4 or KF6, and both draw SVG. `symbolic/apps` is **not** in that
specification; the `hicolor` theme's own `index.theme` lists it (read in the dev shell).
The specification also wants a neutral look there, since any theme may surround it. GNOME's and
KDE's builds are separate products, so each installs its own drawing; **on a system with
both installed into one prefix, the two files have the same name** and one would win.

**macOS** ([app icons](https://developer.apple.com/design/human-interface-guidelines/app-icons)).
Square, unmasked layers, which the system rounds: "Providing layers with pre-defined masking
negatively impacts specular highlight effects and makes edges look jagged". An opaque,
full-bleed background, defined edges, few and simple shapes, layers in Icon Composer's format
or a flat bitmap that the system tries to take apart. So the variant has **no rounded
rectangle drawn in it**. Background and foreground are separate groups, `background` and
`foreground`, with `eyes`, `jar` and `claws` inside.

**Windows** ([app icon design](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-design)).
A 48 px grid, a metaphor of one or two things, straight-on perspective, few shapes, subtle
gradients at 120°, and at least half of the icon at 3:1 against both the light and the dark
theme. The belly and the claws are darkened for that: against `#f3f3f3` and `#202020` (taken as
the two themes' backgrounds) they have 3.1 to 4.8 (computed from the gradients' ends). Lid and rim do not reach it on light.

## Where it appears

| Place | Seen? | |
|---|---|---|
| GNOME, About | **yes** | `../milestones/m1/gnome-about-before-icon.png`, `gnome-about-with-icon.png` |
| GNOME, "No Archive Open" | no | the plan asks for `package-x-generic-symbolic`, not for the app's icon |
| GNOME, overview and dash | not tried | needs GNOME Shell, and the `.desktop` file |
| KDE, title bars | **not as staged** | `../milestones/m1/kde-icon-as-staged.png` has Wayland's W |
| KDE, inside About | no | see below |
| KDE, "No archive open" | no | the plan asks for `package-x-generic`, as above |

**GNOME needs nothing more in the app.** The About dialog is given the app's id, and
`GtkApplication` makes the id the default window icon by itself if the theme has it
(`gtk_application_set_window_icon` in
[gtkapplication.c, 4.24.1](https://raw.githubusercontent.com/GNOME/gtk/4.24.1/gtk/gtkapplication.c)).
As no place in the app shows the symbolic icon, it was looked at in a throwaway window with an
`AdwStatusPage` and images of 16 and 32 px: GTK recolours it, in light and dark.

**KDE's title bar needs the `.desktop` file**, which is roadmap package M4.H's. KWin takes an
icon the window sends; else `Icon=` of the desktop file named by the window's app id; else
`wayland` (`XdgToplevelWindow::updateIcon` in
[xdgshellwindow.cpp, 6.6.6](https://raw.githubusercontent.com/KDE/kwin/v6.6.6/src/xdgshellwindow.cpp)).
The app does give its desktop file name, correctly. Tried, by experiment, with a hand-written
`me.qyriad.Diogenes.desktop` (`Icon=me.qyriad.Diogenes`) in the session's `XDG_DATA_HOME`,
which KWin and the app share:

| In `XDG_DATA_HOME` | Title bar |
|---|---|
| the icon, no desktop file | Wayland's W |
| both, put there after KWin had started | empty |
| both, there before KWin started | **the icon**: `../milestones/m1/kde-icon-with-desktop-file.png` |

So **M4.H's file will not be enough in the headless session**: `tools/headless-run` gives the
nested KWin an `XDG_DATA_DIRS` of its own, without the staged `share/`. Whoever stages the
desktop file has to let KWin see that directory from its start.

**KDE's About shows an icon only if the app sets one.** It takes the program logo of
`KAboutData`, else `qApp->windowIcon()`
([kabstractaboutdialog_p.cpp](https://raw.githubusercontent.com/KDE/kxmlgui/master/src/kabstractaboutdialog_p.cpp)).
The app sets neither, and even with the desktop file the dialog's body stays without. What is
missing is `QApplication::setWindowIcon(QIcon::fromTheme(<desktop file name>))` in
`crates/diogenes-kde-toolkit/src/application.rs`, where the about data is set. Where compositor
and Qt both have the `xdg-toplevel-icon` protocol that may also bring the title bar its
icon without a desktop file; not tried.

## What is a compromise, and what a designer should redo

- One drawing serves four platforms. It is on each one's grid by scaling, not redrawn for it.
- 16 px is the large drawing made small. A hand-fitted 16 and 22 px version would
  keep the eyes sharp; Windows wants several sizes in its `.ico` in any case.
- The claws are the weakest shape: at a glance they can be taken for ears or mittens.
- The symbolic icon has no claws, and can be read as a pot, or a face.
- The macOS one has no dark, clear or tinted appearance and no layers' materials, and is not an
  Icon Composer file; the Windows one has no `.ico` or theme variants.
- Whether to use the app's own symbolic icon on GNOME's empty page is the plan's to decide.
- Nobody has judged how it looks beside other apps' icons in a launcher.
