# GNOME: what "GNOME-assed" means, Rust bindings, automation, archive facilities, cross-compiling

**As of 2026-12-24.** Checked against: GNOME 51.x (51.0 released 2026-09-16),
libadwaita 1.10.0, GTK 4.24.x stable (4.25.x is the development series),
GLib 2.90, gtk4-rs 0.11.5, libadwaita-rs 0.9.2, File Roller 44.8,
gnome-autoar 0.5.2, GVfs 1.62.0, Nautilus 51.x / `main` (52.alpha).

**How this was researched.** Almost everything below was read from primary
sources fetched today: raw files from `gitlab.gnome.org` (NEWS files, C
sources, the HIG's reStructuredText, D-Bus XML), the crates.io API, distro
package APIs (Arch, Debian, Fedora mdapi/Bodhi, Launchpad, nixpkgs raw files,
Homebrew, MSYS2, Flathub). **No GTK code was run.** Nothing here is "verified
by experiment"; where a claim needs an experiment to be trusted, it says so.
This sandbox (Ubuntu 24.04.5) has no GTK 4 or Mutter installed, but does have
`nix`, `cargo`, `dbus-run-session` and `Xvfb`.

**Confidence scale.** *High*: read in the primary source today.
*Medium*: inferred from primary source, or one good secondary source.
*Low*: secondary sources only, or my own inference. *Unknown*: said so.

> **The brief's premise is one release stale.** The task asked about
> "GNOME 49/50 and libadwaita 1.8/1.9". Current stable is **GNOME 51 /
> libadwaita 1.10 / GTK 4.24**. GNOME 52 is due March 2027 and Nautilus `main`
> already requires `libadwaita >= 1.11.alpha` and `gtk4 >= 4.24.0`.
> Sources: <https://discourse.gnome.org/t/gnome-51-released/38820>,
> <https://gitlab.gnome.org/GNOME/libadwaita/-/raw/main/NEWS>,
> <https://gitlab.gnome.org/GNOME/gtk/-/raw/main/NEWS>,
> <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/meson.build>. (High)

---

## 0. Version ground truth

### Upstream timeline

| GNOME | Date | GTK | libadwaita | GLib | What landed that we care about |
|---|---|---|---|---|---|
| 47 | 2024-09 | 4.16 | 1.6 | 2.82 | `AdwBottomSheet`, `AdwSpinner`; `AdwAboutWindow`/`AdwMessageDialog`/`AdwPreferencesWindow` deprecated |
| 48 | 2025-03 | 4.18 | 1.7 | 2.84 | `AdwToggleGroup`, `AdwWrapBox`; **`GtkShortcutsWindow` deprecated**; X11 + Broadway GDK backends deprecated; AccessKit backend merged |
| 49 | 2025-09 | 4.20 | 1.8 | 2.86 | **`AdwShortcutsDialog`**, `AdwShortcutLabel`; CSS media queries; X11 session off by default |
| 50 | 2026-03 | 4.22 | 1.9 | 2.88 | **`AdwSidebar`**, `AdwViewSwitcherSidebar`; native `GtkSvg`; reduced-motion; X11 session removed |
| **51** | **2026-09-16** | **4.24** | **1.10** | 2.90 | `AdwCssClassBinding`; `GtkEnumList`; frame-clock rework; list-view allocation fixes; `GtkSvgWidget` |
| 52 | 2027-03 (planned) | 4.26 | 1.11 | 2.92 | session save/restore (deferred twice, now targeted at 4.26) |

Sources: libadwaita NEWS (per-version "Add Adw…" lines), GTK NEWS (overview
blocks for 4.17.3 "Deprecations: GtkShortcutsWindow", 4.17.5 "Deprecations: The
x11 backend, The Broadway backend", 4.23.3 "Session save/restore functionality
has been deferred to 4.26"), gtk4-rs `gnome_NN` feature map in
<https://raw.githubusercontent.com/gtk-rs/gtk4-rs/main/gtk4/Cargo.toml>,
<https://release.gnome.org/51/developers/>, <https://release.gnome.org/50/developers/>.
X11 removal: <https://blogs.gnome.org/alatiera/2025/06/> and press coverage of
GNOME 50. (High for the table; Medium for the 52 row, which is a plan.)

Consequence worth stating once: **GNOME is Wayland-only since 50.** Anything
that depended on X11 semantics (XDS drag-save, global coordinates, `xdotool`)
is gone on this platform, not merely discouraged.

### What distros ship (queried 2026-12-24)

| Distro | GTK 4 | libadwaita | gnome-autoar | File Roller | blueprint-compiler | rustc |
|---|---|---|---|---|---|---|
| Ubuntu 24.04 LTS (noble) | 4.14.5 | 1.5.0 | 0.4.4 | 44.3 | 0.12.0 | 1.75 |
| Debian 13 (trixie) | 4.18.6 | 1.7.6 | 0.4.5 | 44.5 | 0.16.0 | 1.85 (backports: 1.99) |
| Fedora 43 (appears EOL: gone from mdapi) | 4.20.4 | 1.8.8 | — | 44.6 | — | — |
| Ubuntu 26.04 LTS (resolute) | 4.22.4 | 1.9.1 | 0.4.5 | 44.6 | 0.19.0 | — |
| Fedora 44 | 4.22.5 | 1.9.4 | 0.4.5 | 44.8 | 0.20.4 | 1.100.1 |
| Fedora 45 | 4.24.1 | 1.10.0 | 0.4.5 | 44.8 | 0.22.2 | 1.100.1 |
| Ubuntu 26.10 (stonking) | 4.24.1 | 1.10.0 | 0.4.5 | 44.7 | 0.20.4 | — |
| Debian forky/sid | 4.24.1 | 1.10.0 | 0.5.2 | 44.8 | 0.22.2 | 1.99.1 |
| Arch (extra) | 4.24.2 | 1.10.0 | 0.5.2 | 44.8 | 0.22.2 | 1.100.1 |
| nixpkgs `nixos-unstable` (and `nixos-26.11`) | 4.24.1 | 1.10.0 | 0.5.2 | 44.7 | 0.22.2 | — |
| Homebrew (macOS) | 4.24.2 | 1.10.0 | | | | |
| MSYS2 (mingw-w64) | | 1.10.0-2 | | | | |
| Flathub `org.gnome.Platform//51` | 4.24 | 1.10 | | | | |

Sources: `https://archlinux.org/packages/search/json/?name=…`,
`https://sources.debian.org/api/src/…/`, `https://mdapi.fedoraproject.org/{f44,f45,rawhide}/pkg/…`,
`https://bodhi.fedoraproject.org/updates/?packages=…&releases=F43`,
`https://api.launchpad.net/1.0/ubuntu/+archive/primary?ws.op=getPublishedSources&source_name=…`,
`https://raw.githubusercontent.com/NixOS/nixpkgs/nixos-unstable/pkgs/by-name/…/package.nix`,
`https://formulae.brew.sh/api/formula/{gtk4,libadwaita}.json`,
`https://packages.msys2.org/api/search?query=libadwaita`. (High. "—" = not queried
or the endpoint did not answer; blank = not applicable.)

Flathub runtime adoption today (`https://flathub.org/api/v2/runtimes`):
`org.gnome.Platform` **49: 95 apps, 50: 416 apps, 51: 59 apps**. Three months
after release most GNOME apps on Flathub are still on the *previous* runtime.

> **Correction, 2026-12-25.** The figure for 51 is wrong, and so is the sentence
> after it. The same endpoint gives **51: 598 apps, 50: 417 apps** for x86_64, so
> runtime 51 is already the most used (decision 0010, "What was checked"). (High)

Flathub requires the latest runtime only "at that time of submission"
(<https://docs.flathub.org/docs/for-app-authors/requirements>). (High)

---

## 1. What concretely makes an app GNOME-assed

### 1.1 The checklist GNOME itself reviews against

The formal criteria are in
<https://gitlab.gnome.org/Teams/Releng/AppOrganization/-/blob/main/AppCriteria.md>
(last changed 2026-12-22). The parts that bind us (High, quoted from the file):

- **Technology basis:** "Uses GTK 4 + Libadwaita"; "Uses the GNOME runtime on Flathub".
- **Design:** "Follows the Human Interface Guidelines"; dark mode works, "No white
  surfaces".
- **Accessibility:** "Can navigate to all elements via keyboard and use them";
  "Uses standard keyboard shortcuts"; high-contrast and large-text modes work;
  "Works with Orca"; "Image buttons have a tooltip".
- **Metadata:** valid AppStream metainfo, app name and icon per HIG, `.doap` file,
  hardware-support and content-rating info.
- **Circle specifically:** on Flathub for **x86_64 and aarch64**; no GNOME branding;
  app ID must *not* be `org.gnome.*`; i18n connected to a translation platform.
- **Core specifically:** "Follows the GNOME release schedule and versioning
  scheme", translated on l10n.gnome.org, dependencies approved by the Release Team.
- Recommended: "Build system is Meson, Automake, or CMake"; "Builds Flatpak in
  Builder out of the box".

The review procedure
(<https://gitlab.gnome.org/Teams/Circle/-/blob/main/review_procedure.md>) names
three criteria as wide in scope and "at the sole discretion of the reviewer":
*basic features work*, *easy to get started on first run*, *follows the HIG*.

**Two policy facts that affect this project directly** (High; both are recent
and both surprised me):

1. **Circle is closed to new submissions**, and the Circle criteria list as
   *out of scope* any app whose "development appears to rely primarily on LLMs".
   Sources: Circle README ("Submissions are currently closed"), AppCriteria.md
   "Out of Scope" (added 2026-12-09),
   <https://blogs.gnome.org/sophieh/2026/05/29/updates-from-the-circle-committee/>.
2. **Flathub's Generative AI policy**: "Submitters must disclose any AI-generated
   code, documentation, packaging, or other material"; "Flathub manifests must
   not contain AI-generated or AI-assisted content"; "AI tools or agents must not
   open or automate Flathub submission pull requests."
   Source: <https://docs.flathub.org/docs/for-app-authors/requirements>.

So "Circle-quality" is a *bar to measure against*, not a programme this project
can join as built; and a Flathub manifest and submission would have to be
written and filed by the owner by hand, with the AI provenance of the rest
disclosed. Self-hosted Flatpak bundles/remotes are unaffected by Flathub policy.

### 1.2 Structure of a current GNOME app (what Nautilus, Loupe, Papers do today)

| Concern | The idiom in GNOME 51 | Since | Source | Conf. |
|---|---|---|---|---|
| Application object | `AdwApplication` (auto-loads `style.css`, and since 1.8 auto-installs `app.shortcuts` if `shortcuts-dialog.ui` is in resources) | 1.0 / 1.8 | libadwaita NEWS 1.8.alpha "Automatically set up app.shortcuts action if shortcuts-dialog.ui is present" | High |
| Window | `AdwApplicationWindow`, content = `AdwToolbarView` with `AdwHeaderBar` as top bar | 1.4 | <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/adaptive-layouts.html> | High |
| Menus | **No menubar.** One *primary menu* (`open-menu-symbolic`, tooltip "Main Menu") at the header bar's end; optional *secondary menus*; context menus | — | HIG `patterns/controls/menus.rst` | High |
| Primary-menu tail | "Preferences", "Keyboard Shortcuts", "Help", "About *App*", in a group at the end. **No Close/Quit items.** | — | same | High |
| Header bar | few controls; icon buttons with tooltips; avoid text-only, suggested/destructive and linked buttons in a primary window's header; update contents with view/mode | — | HIG `patterns/containers/header-bars.rst` | High |
| Adaptive layout | `AdwBreakpoint` on the window; `AdwNavigationSplitView` / `AdwOverlaySplitView`; since 1.9 `AdwSidebar`. Must work at 1024×600 desktop minimum; phone target is 360×294 | 1.4 / 1.9 | HIG `guidelines/adaptive.rst`; libadwaita NEWS | High |
| Destructive actions | "undo is typically a better option than a confirmation dialog": `AdwToastOverlay` + `AdwToast` with an Undo button; confirm only when undo is impossible | — | HIG `patterns/feedback/dialogs.rst`, `toasts.rst` | High |
| Dialogs | `AdwDialog` family (presented inside the window; become bottom sheets when narrow): `AdwAlertDialog`, `AdwPreferencesDialog`, `AdwAboutDialog`. The `*Window` predecessors are deprecated since 1.6 | 1.5 | libadwaita NEWS 1.5.beta, 1.6.alpha; <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/migrating-to-adaptive-dialogs.html> | High |
| Dialog buttons | cancel first, affirmative last; affirmative labelled with a specific verb; Return = affirmative unless destructive; Esc = cancel | — | HIG dialogs | High |
| Shortcuts help | **`AdwShortcutsDialog`** (1.8) replaces `GtkShortcutsWindow` (deprecated in GTK 4.18). Nautilus ships `shortcuts-dialog.blp` with `Adw.ShortcutsDialog { Adw.ShortcutsSection { Adw.ShortcutsItem {…}}}` | 1.8 | GTK NEWS 4.17.3; libadwaita NEWS 1.8.alpha; <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/resources/ui/shortcuts-dialog.blp> | High |
| Empty states | `AdwStatusPage`: illustration style for the app's initial empty view, symbolic style for empty folders/search results; may carry a suggested-action button | — | HIG `patterns/feedback/placeholders.rst` | High |
| Persistent state messages | `AdwBanner` ("Working offline", read-only document). Not for events | 1.3 | HIG `patterns/feedback/banners.rst` | High |
| Actions | `GAction`s in `app.` and `win.` groups, accelerators via `gtk_application_set_accels_for_action`; menus are `GMenuModel`s that *name* actions | — | <https://developer.gnome.org/documentation/tutorials/actions.html> | High |
| Standard accelerators | Ctrl+W close window, Ctrl+Q quit, F10 menu, Ctrl+? shortcuts, Ctrl+, preferences, F1 help, Ctrl+N/O/S, Alt+Return properties, Ctrl+Z / Shift+Ctrl+Z | — | HIG `reference/keyboard.rst` | High |
| Settings | GSettings schema whose id is the app ID; in Flatpak no direct dconf access is needed on current runtimes | — | <https://docs.flatpak.org/en/latest/sandbox-permissions.html> | High |
| Icons | full-colour app icon drawn in a 128×128 area, plus a **symbolic** variant; nightly variant recommended; UI icons symbolic. "Reusing existing icons for app identities is strongly discouraged" | — | HIG `guidelines/app-icons.rst` | High |
| Symbolic icon format | GTK 4.22+ renders SVG natively (`GtkSvg`, no librsvg); symbolic PNGs phased out and `gtk4-encode-symbolic` dropped in 4.23: ship symbolic SVGs | 4.22 | GTK NEWS 4.21.5, 4.23.0 | High |
| File dialogs | `GtkFileDialog` (async, portal-backed when sandboxed); `GtkFileLauncher` for "open with default app" / "open containing folder" | 4.10 | <https://docs.gtk.org/gtk4/class.FileDialog.html>, <https://docs.gtk.org/gtk4/class.FileLauncher.html> | High |
| Notifications | `GNotification` via `g_application_send_notification`; default action should raise the relevant window; up to three buttons; "Don't rely solely on notifications" | — | HIG `patterns/feedback/notifications.rst` | High |
| Windows | Primary windows independent of each other; viewer/editor apps commonly allow several; all resizable; Ctrl+W closes | — | HIG `patterns/containers/windows.rst` | High |
| i18n | gettext; Meson `i18n` module; `po/POTFILES.in`, `LINGUAS` | — | <https://gtk-rs.org/gtk4-rs/stable/latest/book/> (i18n chapter) | High |

Notes that are easy to get wrong:

- **The HIG lags libadwaita.** The HIG text still says "About Windows" and
  "Preferences Windows" and its API references still link `AdwAboutWindow` /
  `AdwPreferencesWindow`, both deprecated since libadwaita 1.6. The HIG repo's
  last activity is 2026-08-18. Where HIG prose and current core apps disagree,
  core apps (Nautilus, Loupe) are the better oracle. (High that the lag exists;
  the "follow core apps" advice is my judgement.)
- **Selection mode has a threshold.** HIG: use it "only … when there are a range
  of actions that can be taken on selected items (at least three)"; when active
  the header bar shows a cancel button and a count, and an action bar at the
  bottom shows the actions. Source: HIG `patterns/containers/selection-mode.rst`. (High)
- **Pointer rules that constrain a file list:** "Pointer hover should not be
  relied upon for revealing actions"; "Actions which are physically challenging
  to accomplish, such as double-clicking or chording … should be avoided";
  secondary click shows a context menu and must have a keyboard equivalent;
  middle button not recommended. Source: HIG `guidelines/pointer-touch.rst`.
  Nautilus nevertheless defaults to double-click-to-open with a click-policy
  setting (`nautilus-list-base.c`, `single_click_mode`). (High)

### 1.3 Long-running jobs

HIG `patterns/feedback/progress-bars.rst` (High, quoted):

- Progress bars for tasks "over 30 seconds"; spinners for shorter.
- The bar should show time remaining, with text such as "13 of 19 images
  rotated" or "About 3 minutes left".
- "Where possible, progress bars should be displayed inline, and should have a
  close visual relationship with the content items or controls which represent
  the ongoing task."
- "**progress windows are not recommended**, since the consequence of closing the
  window can be unclear".
- A thin progress bar "attached to the bottom of the header bar" exists for
  background tasks.
- Several simultaneous subtasks: generally one combined bar.

What Nautilus does: a "Show File Operations" `GtkMenuButton` whose popover holds
a list of operations (`nautilus-progress-indicator.blp`), plus a `GNotification`
titled "File Operations" with a "Show Details" button when the window is not
there to show it (`nautilus-progress-persistence-handler.c`).
Sources: <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/resources/ui/nautilus-progress-indicator.blp>,
<https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-progress-persistence-handler.c>. (High)

What File Roller does: its D-Bus methods take a `use_progress_dialog` flag,
i.e. it still uses a separate progress dialog, which the HIG now advises
against. (High, see §3.4.)

There is **no tray, and no dock progress in upstream GNOME Shell**. The
`com.canonical.Unity.LauncherEntry` progress/badge API is implemented by the
Dash-to-Dock / Ubuntu Dock *extensions*
(<https://sources.debian.org/src/gnome-shell-extension-dashtodock/65-1/launcherAPI.js>,
<https://bugs.launchpad.net/bugs/1713712>); I found no evidence stock GNOME
Shell implements it. (Medium: absence of evidence; the upstream request I
found, GNOME bug 781368, dates from 2017.)

### 1.4 Large lists: `GtkColumnView` at 100k+ rows

What the toolkit promises (High, quoted from
<https://gitlab.gnome.org/GNOME/gtk/-/raw/main/docs/reference/gtk/section-list-widget.md>):

- Lists "generally scale to millions of items".
- Views "only create a limited amount of listitems and recycle them".
- "`GListStore` is backed by a balanced tree … works reasonably well for dataset
  sizes in the 1,000,000 range".
- "If these models don't fit your use case or scalability requirements, you
  should make a custom `GListModel` implementation. It is a small interface and
  not very hard to implement."

And from `gtksortlistmodel.c`'s class docs (High): "`GtkSortListModel` is a
generic model and because of that it cannot take advantage of any external
knowledge when sorting. **If you run into performance issues with
`GtkSortListModel`, it is strongly recommended that you write your own sorting
list model.**" It offers `:incremental` sorting "so that sorting long lists
doesn't block the UI".

What actually costs (the reality behind the promise):

| Cost | Evidence | Conf. |
|---|---|---|
| Every item is a **GObject**. 100k rows through `GListStore` means 100k live GObjects. A custom model can create the item object lazily in `get_item()` | Interface definition; `ListModelImpl::item(&self, position) -> Option<glib::Object>` | High |
| A list view instantiates up to **200 rows of widgets** regardless of how many fit on screen (`#define GTK_LIST_VIEW_MAX_LIST_ITEMS 200` in `gtklistbase.c`), so a column view builds 200 × columns cells up front | <https://gitlab.gnome.org/GNOME/gtk/-/raw/main/gtk/gtklistbase.c>; maintainer comment in <https://discourse.gnome.org/t/gtk4-columnview-performance-problem/33271> | High |
| Column cells were re-created excessively on model changes (≈600 cells per reset in the report). Issue open from 2024-03 until **closed 2026-11-10**, i.e. fixed only in the 4.25 development series | <https://gitlab.gnome.org/GNOME/gtk/-/issues/6557> | High (state); Medium (which release carries the fix) |
| Bulk add/remove on a `GListStore` under a column view stalls the UI (issue open since 2022) | <https://gitlab.gnome.org/GNOME/gtk/-/issues/4951> | Medium (report, not re-measured) |
| Tooltips on cells "severely impact scrolling performance" (open) | <https://gitlab.gnome.org/GNOME/gtk/-/issues/5954> | Medium |
| GTK 4.23.2: "A number of GtkList/Grid/ColumnView size allocation issues have been addressed"; 4.25.0/4.25.1: "Performance improvements in list views, accessibility, actions…", flatten-model and listbase fixes | GTK NEWS | High |

What Nautilus does (High; `nautilus-view-model.c` header comment, verbatim structure):

```
selection_model : GtkMultiSelection
 +-- sort_model : GtkSortListModel (also GtkSectionModel)
      +-- tree_model : GtkTreeListModel<GtkTreeListRow<NautilusViewItem>>
           +-- root_filter_model : GtkFilterListModel
           |    +-- GListStore<NautilusViewItem>
           +-- (0..n) GtkFilterListModel per expanded subdirectory
                +-- GListStore<NautilusViewItem>
```

displayed by a `GtkColumnView` (`nautilus-list-view.c`). So the reference
GNOME file list uses the *stock* wrapping models, not a custom model. Nautilus
NEWS has a performance line in nearly every release since the GTK 4 port
("Performance enhancements for search and sorting", "Rework and speedup adding
of files to view", "Optimize view performance when selecting or removing many
items"), and the 42.alpha notes (the GTK 4 port) list "poor performance for
large directories in grid view" as a known regression. Source:
<https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/NEWS>. (High)

**I do not have a measured number for 100k rows × N columns on GTK 4.24.**
`gtk4-demo` ships list demos with "between 100k and millions of items"
(maintainer, <https://discourse.gnome.org/t/gtk4-efficient-listview/31450>),
which is the cheapest first experiment. (Unknown until measured.)

File Roller is *not* a model to copy here: 44.8 still uses the deprecated
`GtkTreeView` (84 references in `fr-window.c`, zero to `GtkColumnView`/`GtkListView`).
Source: <https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c>. (High)

### 1.5 Drag-and-drop out of an archive: is promise-style DnD possible?

Short answer: **the API allows a lazy provider; the dominant drop target defeats
it; there is no Wayland protocol for "tell me where you dropped it".**

> **Correction, 2026-12-25.** The dominant drop target does *not* defeat it.
> Verified by experiment (decision 0010, "What was checked"; GTK 4.24.1,
> Nautilus 51.1, under **sway**, not Mutter, and not in Flatpak): with extraction
> held until `GdkDrag::drop-performed`, a drop onto Files landed after a 20 s job,
> and a hover over Files that did not end in a drop extracted nothing. Files does
> request the data on hover (item 2 stands), but it accepts the drop before the
> data exists and waits for it. A copy was not requested before the paste, and
> landed after a 40 s job. What remains true is item 4: the source never learns
> the destination, so the files are written twice. (High for sway; Unknown for
> Mutter, for Flatpak and for destinations other than Files)

1. *The API.* A `GdkContentProvider` subclass may implement
   `write_mime_type_async` and produce bytes only when a destination asks
   (<https://docs.gtk.org/gdk4/vfunc.ContentProvider.write_mime_type_async.html>).
   On Wayland GTK calls it from `data_source_send`, i.e. whenever the
   *destination* calls `wl_data_offer.receive`
   (<https://gitlab.gnome.org/GNOME/gtk/-/raw/main/gdk/wayland/gdkdrag-wayland.c>).
   gtk4-rs exposes this as `ContentProviderImpl::write_mime_type_future`
   (<https://raw.githubusercontent.com/gtk-rs/gtk4-rs/main/gdk4/src/subclass/content_provider.rs>). (High)
2. *When the destination asks is the destination's choice.* `GtkDropTarget` has
   a `preload` property (default FALSE "to avoid downloading huge amounts of
   data by accident"). **Nautilus sets `gtk_drop_target_set_preload (drop_target, TRUE)`**
   on its view cells and view (`nautilus-list-base.c` lines 891 and 1390 on
   `main`). So dragging over a Nautilus window *requests the data on hover*. A
   provider that extracts inside `write_mime_type_async` would start extracting
   the moment the pointer crosses a Files window, before any drop.
   Sources: <https://gitlab.gnome.org/GNOME/gtk/-/raw/main/gtk/gtkdroptarget.c>,
   <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-list-base.c>. (High)
3. *Files across sandboxes go through the FileTransfer portal.* GTK serialises
   `GdkFileList` to `application/vnd.portal.filetransfer` by calling
   `StartTransfer` + `AddFiles` with **file descriptors**, so the files must
   exist before the key can be handed over
   (<https://gitlab.gnome.org/GNOME/gtk/-/raw/main/gdk/filetransferportal.c>,
   <https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileTransfer.html>). (High)
4. *There is no successor to XDS.* The X11 XdndDirectSave protocol let the
   target tell the source a destination path. On Wayland that channel does not
   exist: <https://gitlab.freedesktop.org/wayland/wayland-protocols/-/issues/89>
   ("wayland-protocols needs replacement for XDS", opened 2022, still open,
   last touched 2025-01). (High)
5. *File Roller's state proves the point.* Drag-out extraction has been broken
   on Wayland since 2018 (<https://gitlab.gnome.org/GNOME/file-roller/-/issues/4>,
   still open); the GTK 4 port (44) dropped it on X11 too
   (<https://gitlab.gnome.org/GNOME/file-roller/-/issues/241>); the drag-source
   setup in `fr-window.c` is commented out; a draft MR notes "files must be
   prepared before the drop"
   (<https://gitlab.gnome.org/GNOME/file-roller/-/merge_requests/111>). (High)

What remains possible (Medium; none of it tested):

- Extract the dragged entries to a private temp directory *at drag-begin or on
  first data request*, then offer a `GdkFileList` of those paths. Works with
  every target and the portal, costs an eager extraction (fine for a few small
  files; needs a size threshold and visible progress for big ones).
- Make "Extract to…" the first-class path for large selections and treat DnD as
  the convenience path for small ones.
- Unknown: whether a drag can be kept alive while a slow
  `write_mime_type_async` completes without the compositor or target timing
  out. Needs an experiment against Nautilus 51.

  > **Answered, 2026-12-25:** yes under sway, with jobs of 20 s (drag) and 40 s
  > (paste). Mutter's source shows no timeout in its data-device, data-source or
  > data-offer code, but no run was made there (decision 0010, "What was checked").

Two traps found by the same work (decision 0010 D5.2, D5.6). Advertising the GType
`GdkFileList` also offers `text/plain;charset=utf-8`, which Mutter's clipboard
manager reads as soon as the clipboard changes (read in source), so copying would
extract at once: advertise MIME types only. And GDK can emit `cancel` *after*
`dnd-finished`.

### 1.6 Flatpak-first: what the sandbox does to an archive manager

- Flathub: "Static permissions must be kept to an absolute minimum"; where a
  portal exists "using the portal becomes mandatory instead of static
  permissions," with case-by-case exceptions.
  (<https://docs.flathub.org/docs/for-app-authors/requirements>) (High)
- With portal-only access, a file chosen in `GtkFileDialog` is exposed to the
  app through the Documents portal; the app gets *that file*, not its
  directory. `OpenFile` has a `directory` option (FileChooser v3+) and
  `SaveFiles` asks for a folder to write named files into.
  (<https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html>,
  interface version 4) (High for the options; Medium for "not its directory",
  which the page does not state outright and I assert from the Documents portal
  design.)
- Consequences for *our* features (Medium, reasoning from the above):
  - **Smart extract / "extract here"** needs write access to the archive's
    *parent directory*. Portal-only, that means asking for a folder every time.
  - **Compress in place** has the same problem in reverse.
  - **Multi-volume archives** (`.z01`, `.r00`, `.7z.001`) need the siblings.
  - **Opening an entry "in place"** means extracting to a location another app
    can read: use `GtkFileLauncher` (portal OpenURI, which 4.21+ can grant
    *writable* access: GTK NEWS 4.21.0 "GtkFileLauncher can provide writable
    access to files when used in a flatpak").
- What existing apps do (High, from Flathub's API on 2026-12-24):
  - **File Roller**: `--filesystem=home`, `--own-name=org.gnome.ArchiveManager1`,
    runtime 50 (<https://flathub.org/api/v2/summary/org.gnome.FileRoller>).
  - **Akizip** (`top.akizip.akizip`, a third-party GTK 4 + libadwaita 7-Zip
    front-end in Python, v0.4.4 2026-10-30, ~3.2k installs/month, *not* Circle):
    **no filesystem permission at all**, portal-only
    (<https://flathub.org/api/v2/summary/top.akizip.akizip>,
    <https://github.com/AkiZip/AkiZip>).
- A Flatpak cannot install a Nautilus extension (extensions are shared objects
  under the host's `${libdir}/nautilus/extensions-4`,
  <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/libnautilus-extension/meson.build>). (Medium: path is High, "cannot" is inference.)
- GVfs in the sandbox needs `--talk-name=org.gtk.vfs.*` and
  `--filesystem=xdg-run/gvfsd` (Flatpak sandbox-permissions page). (High)
- D-Bus: a sandboxed app may own `$FLATPAK_ID` and its sub-names by default;
  any other name needs `--own-name` (same page). (High)

### 1.7 What is the GNOME-idiomatic "smart extract"?

It is **what Files does**, and Files delegates the policy to gnome-autoar.

- Nautilus lists the archive MIME types in *its own* desktop file. If Nautilus
  is the default handler for the type, **activating an archive extracts it**;
  otherwise it opens in the default app. (`get_activation_action`:
  `nautilus_file_is_archive (file) && nautilus_mime_file_defaults_to_nautilus (file)`
  → `ACTIVATION_ACTION_EXTRACT`.)
  Sources: <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-mime-actions.c>,
  <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/data/org.gnome.Nautilus.desktop.in.in>. (High)
- Context menu items are exactly **"Extract"** (`view.extract-here`),
  **"Extract to…"** (`view.extract-to`) and **"Compress…"** (`view.compress`).
  Source: <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/resources/menu/nautilus-files-view-context-menus.ui>. (High)
- The extraction rule (gnome-autoar `AutoarExtractor` docs, quoted): "By default,
  it will only create one file or directory in the output directory. … If the
  archive contains only one file with the same name as the source archive
  without the extension, the file will be extracted to the output directory.
  Otherwise the files will be extracted in a directory having the same name as
  the source archive, except the extension." Name conflicts are surfaced through
  the `decide-destination` signal for the caller to resolve.
  Source: <https://gitlab.gnome.org/GNOME/gnome-autoar/-/raw/main/gnome-autoar/autoar-extractor.c>. (High)
- "Compress…" offers exactly four choices: **ZIP (.zip), Encrypted ZIP (.zip),
  TAR (.tar.xz), 7Z (.7z)**, remembers the last one in GSettings
  (`org.gnome.nautilus.compression default-compression-format`), and asks for a
  passphrase twice for the encrypted case.
  Sources: <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-compress-dialog.c>,
  <https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/data/org.gnome.nautilus.gschema.xml>. (High)
- File Roller's equivalent is `--extract-here`: "Extract an archive in its
  parent folder creating a subfolder if the archive contains more than one top
  level object (that is avoiding the tar-bombing)."
  Source: <https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/README_COMMANDLINE>. (High)

The division of labour in GNOME is explicit: a Files developer says Files
offers plain compress and extract and "is not an archive manager, nor it is
trying to be one"
(<https://discourse.gnome.org/t/expanding-nautilus-functionality-as-an-archive-manager/21784/4>). (Medium: one developer's forum post.)
A GNOME archive manager therefore lives in the space Files leaves: *browsing*,
*partial* extraction, *modifying*, formats/options beyond the four.

### 1.8 File Roller today

- Version **44.8** (2026-11-15). Still numbered 44: it has not followed the
  GNOME version scheme since the GTK 4 port in 44.alpha (2024-02-18, "Ported to
  GTK4"). (High; NEWS)
- Build requirements: `gtk4 >= 4.8.1`, `libadwaita-1 >= 1.2`. Uses libadwaita
  sparingly (11 `adw_` calls in `fr-window.c`: an `AdwStatusPage` "No Archive
  Opened", `AdwButtonContent`, `AdwClamp`) and still `GtkTreeView`. (High)
- Backends: libarchive in-process plus ~20 command-line wrappers
  (`fr-command-7z.c`, `-rar`, `-zip`, `-tar`, `-unarchiver`, …). (High; `src/` tree)
- So File Roller is "GTK 4, lightly Adwaita", *not* a showcase of current HIG.
  It is the functional reference and the automation precedent (§3.4), not the
  visual one. (My judgement.)

I found **no archive manager in GNOME Circle**. Flathub searches for
archive/zip/extract/compress return File Roller, Akizip, and Qt/KDE apps (Ark,
PeaZip, CoreArchiver). (Medium: search-based; the Circle app list itself was
not enumerated.)

---

## 2. Rust bindings

### 2.1 Crates (crates.io API, 2026-12-24)

| Crate | Latest | Released | MSRV | Notes |
|---|---|---|---|---|
| `gtk4` | **0.11.5** | 2026-09-20 | 1.92 | features `v4_2`…`v4_24`, `gnome_42`…`gnome_50`, `blueprint`, `xml_validation`, `unsafe-assume-initialized`. `main` is 0.12.0-alpha and adds `v4_26`, `gnome_51` |
| `libadwaita` | **0.9.2** | 2026-07-07 | (unset) | features `v1_1`…`v1_10`, `gtk_v4_*`; depends on `gtk4 ^0.11`, `glib ^0.22`. `main` adds `v1_11`. (0.9.0 was yanked.) |
| `glib`, `gio` | 0.22.11 | 2026-11-14 | 1.92 | features up to `v2_92` |
| `gtk4-macros` | 0.11.5 | 2026-09-20 | | `CompositeTemplate`, `template_callbacks` |
| `glib-build-tools` | 0.22.8 | 2026-06-29 | | `compile_resources` for build.rs |
| `relm4` | 0.11.0 | 2026-04-08 | 1.93 | Elm-style framework over gtk4-rs. **Not used here** (it is a framework that owns app structure); listed so nobody mistakes it for a binding |
| `zbus` | 6.8.0 | 2026-12-19 | 1.89 | pure-Rust D-Bus |
| `ashpd` | 0.14.3 | 2026-11-21 | 1.89 | XDG portals over zbus (includes file-transfer, open-uri) |
| `search-provider` | 0.13.0 | 2026-02-21 | | wrapper for `org.gnome.Shell.SearchProvider2` |
| `atspi` | 0.30.0 | 2026-05-06 | | pure-Rust AT-SPI client (for tests/inspection) |
| `gettext-rs` | 0.9.0 | 2026-11-29 | | |
| `system-deps` | 10.0.0 | 2026-12-04 | | how every `-sys` crate finds C libs (pkg-config) |

Feature gating is by *API level*, and features are additive: enabling `v4_24`
makes the binary require GTK ≥ 4.24 at build and run time. The `gnome_NN`
features bundle the versions in that GNOME SDK
(`gnome_50 = ["v4_22", "gio/v2_88", "gnome_49"]`). (High; Cargo.toml above)

What a current Rust **core** app pins (Loupe, GNOME's image viewer, `main`):
`libadwaita 0.9.0` with `v1_8`, `gtk4 0.11.0` with `v4_24` and `xml_validation`,
`gio 0.22` with `v2_74`, `ashpd 0.13`, `async-channel 2`, `gettext-rs 0.8`.
Source: <https://gitlab.gnome.org/GNOME/loupe/-/raw/main/Cargo.toml>. (High)
Rust with gtk4-rs is therefore a first-class way to write a GNOME core app, not
an outsider's route.

MSRV 1.92 is newer than Debian 13's rustc (1.85) and Ubuntu 24.04's (1.75), so
building from distro packages there needs rustup or backports. (High)

### 2.2 UI definition: templates, Blueprint, or code

- **Composite templates**: `#[derive(CompositeTemplate)]` + `#[template(resource = "…")]`
  / `file` / `string`, with `#[template_child]` fields. The `.ui` XML is bound at
  compile time; `xml_validation` checks child names. Book chapter "Composite
  Templates". (High)
- **Blueprint**: `gtk4`'s `blueprint` feature "Adds blueprint usage support in
  `#[template(string = "")]`" (gtk4-macros README) and needs `blueprint-compiler`
  at build time. Blueprint now lives at `GNOME/blueprint-compiler` (0.22.2), and
  **Nautilus has moved every UI file to `.blp`** (34 files under
  `src/resources/ui/`). It has become the mainstream GNOME authoring format.
  Sources: <https://raw.githubusercontent.com/gtk-rs/gtk4-rs/main/gtk4-macros/README.md>,
  <https://gitlab.gnome.org/GNOME/nautilus/-/tree/main/src/resources/ui>,
  <https://gnome.pages.gitlab.gnome.org/blueprint-compiler/>. (High)
- **Code-built UI**: every widget has a builder (`gtk::Button::builder()…build()`);
  nothing in GTK requires templates. `gtk::Builder::from_string` loads XML at
  *runtime*. (High)
- For menus specifically, `gio::Menu` is a data model built in code or XML and
  it references actions by *name*. That is already a "semantic action tree →
  presentation" split inside the platform. (High)

Relevance to this project (my reading, not a decision): a centrally defined UI
can reach GTK three ways: build widgets in Rust at runtime; generate
`.ui`/`.blp` at build time and bind with templates; or generate `.ui` and load
with `GtkBuilder` at runtime. All three are things real GNOME apps do.

### 2.3 Subclassing ergonomics

- Pattern: `mod imp { #[derive(Default)] pub struct Foo {…}  #[glib::object_subclass] impl ObjectSubclass for Foo {…}  impl ObjectImpl for Foo {}  impl WidgetImpl for Foo {} … }`
  plus `glib::wrapper! { pub struct Foo(ObjectSubclass<imp::Foo>) @extends …, @implements …; }`.
  Book chapter "Subclassing". (High)
- Properties: `#[derive(glib::Properties)]` with `#[property(get, set)]` on
  fields and `#[glib::derived_properties] impl ObjectImpl`. Book chapter
  "Properties". (High)
- Cost, honestly: two types per class, an `imp` module, explicit parent-chain
  trait impls (`ObjectImpl`, `WidgetImpl`, `ApplicationImpl`, …), interior
  mutability (`RefCell`/`Cell`) for all state, and weak-reference discipline in
  closures (`glib::clone!`). It is boilerplate-heavy but regular, which suits
  generated or macro-assisted code. (Medium: characterisation is mine.)
- The house rule "every type implements `Debug`" needs care: `glib::wrapper!`
  types get `Debug`; `imp` structs need a derive or manual impl. (Medium;
  not checked against 0.22's macro output.)

### 2.4 A custom `GListModel` over a Rust `Vec`

The trait (High; <https://raw.githubusercontent.com/gtk-rs/gtk-rs-core/main/gio/src/subclass/list_model.rs>):

```rust
pub trait ListModelImpl: ObjectImpl + ObjectSubclass<Type: IsA<ListModel>> {
    fn item_type(&self) -> glib::Type;
    fn n_items(&self) -> u32;
    fn item(&self, position: u32) -> Option<glib::Object>;
}
```

Also implementable from Rust: `SectionModelImpl::section(&self, position) -> (u32, u32)`
and `SelectionModelImpl` (`is_selected`, `selection_in_range`, `select_range`,
`set_selection`, …) in `gtk4/src/subclass/`. (High)

So a `Vec<Entry>`-backed model is ~30 lines: return a small GObject wrapper
from `item()` (created on demand; the view only asks for ~200 at a time), and
call `items_changed(position, removed, added)` after mutating the `Vec`. Sorting
and filtering can then be done on the `Vec` in Rust (off the main thread, with
domain knowledge such as "directories first") and announced with one
`items_changed(0, n, n)`, which is exactly what the `GtkSortListModel` docs
recommend when the generic sorter is too slow. Positions are `u32`: 4 billion
row ceiling. (High for the API; Medium for the performance expectation, which
is unmeasured.)

Trade-off to record: a hand-rolled sort/selection model must also reproduce
what the stock models give for free (stable selection across re-sorts,
`GtkSectionModel` sections, column-header sorter wiring via
`gtk_column_view_get_sorter`). Nautilus chose the stock models. (High that
Nautilus did; the cost assessment is mine.)

### 2.5 Threading and async

From the gtk4-rs book, "The Main Event Loop" (High;
<https://raw.githubusercontent.com/gtk-rs/gtk4-rs/main/book/src/main_event_loop.md>):

- GTK objects are main-thread only (not `Send`).
- `gio::spawn_blocking(move || …)` runs a closure on a thread pool and returns a
  future for its result.
- `glib::spawn_future_local(async move { … })` runs an async block on the main
  loop; `glib::spawn_future` does so from another thread for `Send` futures.
- Channels: the book uses the **`async-channel`** crate (`send_blocking` from
  the worker, `recv().await` on the main loop). The old
  `glib::MainContext::channel` is no longer the documented path.
- Tokio-dependent crates need a separate runtime in a static; do not
  `block_on` on the main thread.

For an archive job this gives a clean shape: the backend runs under
`spawn_blocking` (or its own thread), pushes progress through a *bounded*
`async-channel` (back-pressure so a fast extractor cannot flood the UI), and a
`spawn_future_local` task applies updates. `gio::Cancellable` is the platform's
cancellation token. (Medium: design reading, not tested.)

### 2.6 Minimum version to target: the actual trade

| Floor | Gains | Loses |
|---|---|---|
| GTK 4.14 / Adw 1.5 (Ubuntu 24.04) | runs on the oldest supported LTS natively | no `AdwShortcutsDialog`, `AdwSidebar`, `AdwToggleGroup`, `AdwSpinner`, bottom sheets; old list-view bugs |
| GTK 4.18 / Adw 1.7 (Debian 13) | `AdwToggleGroup`, `AdwWrapBox`, `AdwSpinner`, AccessKit-era a11y fixes | must fall back to deprecated `GtkShortcutsWindow`; no `AdwSidebar` |
| GTK 4.20 / Adw 1.8 (GNOME 49) | **`AdwShortcutsDialog`**, CSS media queries | no stable distro left on it (Fedora 43 appears EOL) |
| GTK 4.22 / Adw 1.9 (Ubuntu 26.04 LTS, Fedora 44) | `AdwSidebar`, native SVG icons, reduced motion | excludes Debian 13 and Ubuntu 24.04 native packages |
| GTK 4.24 / Adw 1.10 (GNOME 51: Fedora 45, Ubuntu 26.10, Arch, nixpkgs) | frame-clock and list-view allocation fixes; what core apps build against | only rolling/latest distros natively |

With Flatpak the floor is whatever runtime we choose, independent of the host;
the floor only bites for native packages (which, for the owner's NixOS machines,
means nixpkgs: currently 4.24.1 / 1.10.0). (High for versions; the framing is mine.)

---

## 3. Automation and inspection

### 3.1 What a `GApplication` exports for free

All verified in source (High):
<https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gapplicationimpl-dbus.c>,
<https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gactiongroupexporter.c>,
<https://gitlab.gnome.org/GNOME/gtk/-/raw/main/gtk/gtkapplication-dbus.c>.

A registered `GApplication` with ID `org.example.App` owns that bus name on the
session bus and exports at `/org/example/App`:

| Interface | Members |
|---|---|
| `org.freedesktop.Application` | `Activate(a{sv} platform-data)`, `Open(as uris, a{sv})`, `ActivateAction(s action-name, av parameter, a{sv})` |
| `org.gtk.Application` | `Activate(a{sv})`, `Open(as uris, s hint, a{sv})`, `CommandLine(o path, aay arguments, a{sv}) → i exit-status`, property `Busy` (b) |
| `org.gtk.Actions` (the **`app.`** group) | `List() → as`, `Describe(s) → (bgav)`, `DescribeAll() → a{s(bgav)}`, `Activate(s, av, a{sv})`, `SetState(s, v, a{sv})`, signal `Changed(as removals, a{sb} enable_changes, a{sv} state_changes, a{s(bgav)} additions)` |

`GtkApplication` additionally exports, for every `GtkApplicationWindow`:

| Path | Interface | Content |
|---|---|---|
| `/org/example/App/window/<id>` | `org.gtk.Actions` | that window's **`win.`** group |
| `/org/example/App/menus/menubar` (if a menubar model is set) | `org.gtk.Menus` | the `GMenuModel` |

`(bgav)` = enabled, parameter type signature, current state (0 or 1 element).
So every action's name, enabledness, parameter type and state is remotely
introspectable and observable, and every action is remotely invocable, **with
no code written for it**. GLib calls the `org.gtk.Actions` wire format "a
private implementation detail" and points clients at `GDBusActionGroup`; the
format is nevertheless documented at
<https://wiki.gnome.org/Projects/GLib/GApplication/DBusAPI> and has been stable
in practice. (High for the interface; Medium for "stable in practice".)

Limits (High unless noted):

- Only *actions* are exposed. There is no object model: no "list the entries of
  the archive in window 3". Queries need a custom interface (§3.3).
- Action parameters and state are single `GVariant`s; results are not returned
  (actions are fire-and-forget; state changes are the only feedback).
- Window IDs are small integers assigned at runtime; a script must discover them
  (introspect the `/window` subtree).
- Under Flatpak the same names are owned inside the sandbox policy; other
  *sandboxed* apps cannot talk to us without `--talk-name`. (Medium)

### 3.2 D-Bus activation, `gapplication`, `gdbus`

- A desktop file with `DBusActivatable=true` plus a
  `org.example.App.service` file (`Name=`, `Exec=… --gapplication-service`)
  makes launchers start the app by calling `org.freedesktop.Application`
  instead of exec'ing it. Spec:
  <https://specifications.freedesktop.org/desktop-entry-spec/latest/dbus.html>;
  GNOME guidance: <https://developer.gnome.org/documentation/guidelines/maintainer/integrating.html>.
  Nautilus sets `DBusActivatable=true`; **File Roller does not** (its desktop
  file has `Exec=file-roller %U` and no `DBusActivatable`), though it installs
  service files for both `org.gnome.FileRoller` and `org.gnome.ArchiveManager1`
  running `file-roller --service`. (High; desktop and service files read today)
- `gapplication` (ships with GLib) subcommands, from
  <https://gitlab.gnome.org/GNOME/glib/-/raw/main/gio/gapplication-tool.c> (High):
  `list-apps` ("List the installed D-Bus activatable applications"),
  `launch APPID [FILE…]`, `action APPID ACTION [PARAMETER]` (parameter "in
  GVariant format"), `list-actions APPID` ("static actions … from .desktop
  file"), `help`, `version`. It talks to `org.freedesktop.Application`, so it
  reaches **`app.` actions only** and only for D-Bus-activatable apps.
- Window actions and live introspection need `gdbus`/`busctl`, e.g.
  `gdbus call --session --dest org.example.App --object-path /org/example/App/window/1 --method org.gtk.Actions.Activate extract-selection '[]' '{}'`
  and `…org.gtk.Actions.DescribeAll`. (High for the method signatures; the exact
  command line is untested.)
- Desktop `Actions=` entries (`[Desktop Action new-window]`) are the "static
  actions" `gapplication list-actions` shows and what GNOME Shell offers in the
  app's context menu; for a D-Bus-activatable app they are delivered via
  `ActivateAction`. (High)

### 3.3 Exporting our own interface

- **On GApplication's connection** (same bus name, same object path tree):
  override `ApplicationImpl::dbus_register(&self, connection, object_path)` /
  `dbus_unregister` and call `DBusConnection::register_object`, which in
  gtk-rs-core 0.22 is a builder (`RegistrationBuilder`) with `method_call`,
  `typed_method_call::<T: DBusMethodCall>`, `property`, `set_property` closures.
  Sources: <https://raw.githubusercontent.com/gtk-rs/gtk-rs-core/main/gio/src/subclass/application.rs>,
  <https://raw.githubusercontent.com/gtk-rs/gtk-rs-core/main/gio/src/dbus_connection.rs>. (High)
- **With zbus**: ergonomic `#[interface]` macros, but zbus opens its *own*
  connection with a different unique name. Objects served there are not
  reachable at the name GApplication owns unless that connection requests a
  *second* well-known name (e.g. `org.example.App.Automation`, which Flatpak
  permits as a sub-name). (Medium: follows from how D-Bus names bind to
  connections; not tested with current zbus.)
- This is the same choice File Roller made: it calls `g_bus_own_name` for
  `org.gnome.ArchiveManager1` separately from its application ID
  (`fr-application.c`), and its Flatpak carries `--own-name=org.gnome.ArchiveManager1`. (High)

### 3.4 File Roller's `org.gnome.ArchiveManager1`

Bus name `org.gnome.ArchiveManager1`, object `/org/gnome/ArchiveManager1`,
D-Bus-activated by `file-roller --service` (in service mode it holds the
application for `SERVICE_TIMEOUT` = 10 seconds and then releases it, so it
exits when idle; `fr-application.c`). Verbatim from
<https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/data/org.gnome.ArchiveManager1.xml> (High):

| Member | Signature | Meaning |
|---|---|---|
| `GetSupportedTypes(s action) → aa{ss} types` | action ∈ `create`, `create_single_file`, `extract`; each dict has `mime-type`, `default-extension`, `description` | capability query |
| `AddToArchive(s archive, as files, b use_progress_dialog)` | URIs | add/update; creates the archive if missing |
| `Compress(as files, s destination, b use_progress_dialog)` | URIs; destination optional | *interactive*: "The user is asked to enter an archive name, archive type and other options" |
| `Extract(s archive, s destination, b use_progress_dialog)` | URIs | extract to a location |
| `ExtractHere(s archive, b use_progress_dialog)` | URI | extract in the archive's folder (smart sub-folder rule, §1.7) |
| signal `Progress(d fraction, s details)` | "number from 0.0 to 100.0" | progress |

Observations (High):

- It is a **verb interface, not an object model**: no listing, no per-entry
  extraction, no completion/error signal, no job handle, no cancel. A caller
  learns of completion only by `Progress` reaching 100 or the method returning.
- "Fraction" is documented as 0–100, i.e. a percentage. A trap for clients.
- It is a de-facto GNOME-wide name ("ArchiveManager1" is generic, not
  "FileRoller"). An app that *also* implements it could be a drop-in provider,
  and an app that *calls* it gets File Roller's command-line backends (rar, ace,
  …) for free. But only one process can own the name at a time.

File Roller's own Nautilus extension does not use D-Bus at all: it spawns
`file-roller --extract-here --notify …` / `--default-dir=… --extract`
(<https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/nautilus/nautilus-fileroller.c>),
and only for "mime-types which aren't supported by nautilus itself". (High)

### 3.5 GNOME Shell search provider

Interface `org.gnome.Shell.SearchProvider2`: `GetInitialResultSet(as terms) → as`,
`GetSubsearchResultSet(as previous_results, as terms) → as`,
`GetResultMetas(as identifiers) → aa{sv}`,
`ActivateResult(s identifier, as terms, u timestamp)`,
`LaunchSearch(as terms, u timestamp)`. Registered by a key file in
`$(datadir)/gnome-shell/search-providers/` with `DesktopId`, `BusName`,
`ObjectPath`, `Version=2`; the app should be D-Bus activatable. Users toggle
providers in Settings. Source:
<https://developer.gnome.org/documentation/tutorials/search-provider.html>. (High)
The `search-provider` crate (0.13.0) wraps it. Whether an archive manager has
anything worth surfacing there (recent archives?) is a product question, not a
platform one.

### 3.6 Integration points with Files (Nautilus)

| Mechanism | What it gives | Limits | Conf. |
|---|---|---|---|
| Desktop file `MimeType=` | "Open With <App>"; becoming the *default* handler turns double-click from "extract" into "open in our app" (§1.7) | changing the default changes a behaviour GNOME users rely on | High |
| `libnautilus-extension-4` (`NautilusMenuProvider`) | context-menu items | C shared object in host libdir; no GTK widgets since 43 ("Remove GTK-dependent API from libnautilus-extension"); not shippable from Flatpak | High / Medium |
| nautilus-python 4.1.0 | same, in Python | API broke between Nautilus 48 and 49 (`gi.require_version('Nautilus', '4.1')`; <https://bugzilla.redhat.com/show_bug.cgi?id=2414234>) | Medium |
| `org.freedesktop.FileManager1` (`ShowItems`) / `GtkFileLauncher.open_containing_folder` | "Show in Files" after extracting | — | High (Nautilus ships the service file) |
| Scripts in `~/.local/share/nautilus/scripts` | user-installed menu entries | user-managed, not an app integration | Low (not re-verified today) |

### 3.7 Accessibility and its use as a test surface

- On Linux GTK 4 speaks **AT-SPI** by default. The **AccessKit** backend merged
  in 4.18 and is the backend on Windows and macOS; on Linux it is opt-in via
  `GTK_A11Y=accesskit`. `GTK_A11Y` accepts `atspi`, `accesskit`, `test`, `none`,
  `help`; "The `test` accessibility backend is recommended for test suites and
  remote continuous integration pipelines."
  Source: <https://gitlab.gnome.org/GNOME/gtk/-/raw/main/docs/reference/gtk/running.md>. (High)
- **State of AccessKit in GTK (Feb 2026 hackfest):** maintainers are "somewhat
  worried about the state of AccessKit … there has been no movement in the GTK
  implementation"; "GTK still defaults to the AT-SPI backend on Linux".
  Source: <https://blogs.gnome.org/gtk/2026/02/06/gtk-hackfest-2026-edition/>. (High)
- **Newton** (Wayland-native accessibility built on AccessKit) remained an
  unmerged prototype as of its last write-ups (<https://blogs.gnome.org/a11y/>,
  2024). I found nothing newer. (Unknown for late 2026.)
- Recent a11y work relevant to a file list: 4.21 "Accessibility for dropdowns,
  list widgets, switches and entries has been improved"; sortable
  `GtkColumnView` headers exposed no AT-SPI action until fixed
  (<https://gitlab.gnome.org/GNOME/gtk/-/issues/8354>, in the 4.24.0/4.25.0 fix
  lists); 4.25.1 "a11y: index accessible widget children"; 4.24 AccessKit
  backend "Expose GActions as custom actions". (High; GTK NEWS)
- Using only stock widgets means we inherit all of this; the project rule "must
  not be broken by how we use it" reduces to: give icon-only buttons tooltips
  and accessible labels, keep everything keyboard-reachable, and do not build
  custom-drawn rows.

### 3.8 Headless testing tools

| Tool | Version / date | What it does | Catches | Conf. |
|---|---|---|---|---|
| `mutter --headless --wayland --no-x11 --virtual-monitor WxH[@R]` | Mutter 51 | real GNOME compositor, no display. Options verified in <https://gitlab.gnome.org/GNOME/mutter/-/raw/main/src/core/meta-context-main.c>: `--headless`, `--virtual-monitor`, `--wayland-display`, `--devkit`, hidden `--unsafe-mode`, `--debug-control` | needs a D-Bus session; input via Mutter's RemoteDesktop D-Bus API | High (options) |
| **dogtail 2.1.2** (2026-10-26) with `dogtail.hermetic.HermeticSession` | PyPI | "boots a private D-Bus, a private a11y bus and a bare `mutter` with a virtual monitor … a CI container with no graphics session is enough"; GTK 3 and GTK 4 both tested | **Wayland clients do not know their position**, so coordinate clicks only work on a fullscreen window (`CoordinatesUnavailable` otherwise); prefer `do_action_named()`; one session per process; "screenshots: no, use `dump_tree(node)`"; GTK 4 puts a same-named label inside each button, so pin `role_name`; disable window shadows via CSS for coordinate work | High (<https://gitlab.com/dogtail/dogtail/-/raw/master/HERMETIC.md>) |
| dogtail on a real session | same | needs `gnome-ponytail-daemon` (ScreenCast + RemoteDesktop + Shell Introspect) | a logged-in GNOME session | High |
| `waydriver` + `waydriver-compositor-mutter` 0.3.10 (2026-07-03) | crates.io | Rust: "Headless GUI testing for Wayland applications via AT-SPI accessibility APIs and PipeWire screen capture", Mutter headless backend | young (≈3k downloads); not evaluated | Low |
| `atspi` 0.30.0 | crates.io | write our own tree dump / action invoker in Rust | — | Medium |
| GTK's own: `gtk_test_init`, `gtk_test_widget_wait_for_draw`, `gtk_test_accessible_assert_*`, `GTK_A11Y=test` | GTK 4 | in-process widget and a11y-state assertions without any bus | not an end-to-end test | High (docs.gtk.org) |
| In-process screenshot: `GtkWidgetPaintable` → `GskRenderer::render_texture` → `GdkTexture::save_to_png` | GTK 4 | the app renders its own window to a PNG; works under any compositor including headless | shows the client area as GTK draws it, not compositor effects | Medium (APIs exist; pipeline untested) |
| `weston --backend=headless` / sway + `grim` | — | generic Wayland compositor for screenshots | not GNOME's compositor; no GNOME portals/settings unless provided | Low (not checked today) |
| `gnome-shell --headless` | — | full shell; needs mocks for accountsservice, UPower, etc.; `org.gnome.Shell.Screenshot` is restricted to allow-listed callers since GNOME 41 | heavy | Low (<https://bugzilla.mozilla.org/show_bug.cgi?id=1835707>) |
| Mutter Devkit (`--devkit`) | GNOME 50+ | nested dev compositor with HiDPI/fractional scaling and multiple virtual displays, for eyeballing | interactive, not CI | Medium (<https://release.gnome.org/50/developers/>) |
| Broadway (`gtk4-broadwayd`) | deprecated since GTK 4.18 | GTK in a browser | on the removal path for GTK 5; do not build on it | High |
| D-Bus itself (`gdbus`, `busctl`) under `dbus-run-session` | — | drive every `GAction`, read every action state (§3.1) | no pixels, no widget tree | High |

A plausible "verify by running" recipe for this project (untested; each step is
individually sourced above): `dbus-run-session` → at-spi bus → headless Mutter →
launch the app with `GDK_BACKEND=wayland GTK_A11Y=atspi` → (a) dump the AT-SPI
tree, (b) call `org.gtk.Actions.DescribeAll` on the app and window paths,
(c) have the app write a PNG of itself. dogtail's `HermeticSession` packages the
first four steps. In this sandbox the GNOME stack would have to come from Nix.

---

## 4. GNOME archive facilities as backends

### 4.1 gnome-autoar

- **0.5.2** (2026-09-02); 0.5.0 (2026-08-27) "Add zstd to supported formats",
  "Remove gnome-autoar-gtk", moved docs to gi-docgen. Before that the last
  release was 0.4.5 (2024-08-30). Fedora 44/45 and Ubuntu up to 26.10 still
  ship 0.4.5. `main` is 0.6.0-dev.
  Source: <https://gitlab.gnome.org/GNOME/gnome-autoar/-/raw/main/NEWS>. (High)
- API (High; headers under <https://gitlab.gnome.org/GNOME/gnome-autoar/-/tree/main/gnome-autoar>):
  - `AutoarExtractor`: `new(source_file, output_file)`, `start(cancellable)`,
    `start_async`, `set_output_is_dest`, `set_delete_after_extraction`,
    `set_notify_interval`, `set_passphrase`; getters for total/completed size
    and file counts. Signals: `scanned`, `decide-destination`, `progress`,
    `conflict`, `request-passphrase`, `cancelled`, `completed`, `error`.
    One-shot: "An AutoarExtractor object can only be used once".
  - `AutoarCompressor`: `new(source_files, output_file, format, filter, create_top_level_directory)`,
    `start`, `start_async`, `set_passphrase`, `set_multithreaded`,
    `set_output_is_dest`, progress getters.
  - `AutoarFormat`: ZIP, TAR (pax restricted), CPIO (odc), 7ZIP, AR_BSD,
    AR_SVR4, CPIO_NEWC, GNUTAR, ISO9660, PAX, USTAR, XAR.
  - `AutoarFilter`: NONE, COMPRESS, GZIP, BZIP2, XZ, LZMA, LZIP, LZOP, GRZIP,
    LRZIP, ZSTD.
  - `autoar_check_mime_type_supported()` over a fixed list of 24 MIME types
    (zip, 7z, tar and its gz/bz2/xz/lzma/lzip/zstd/Z variants, cpio, lha, xar,
    `application/vnd.rar`, bare gzip/bzip2/xz/lzma/lzip/zstd).
- **What it cannot do** (High, from the header surface): no "list entries", no
  "extract these entries only", no "add to/delete from existing archive", no
  random access. It is whole-archive extract and whole-set compress. It is the
  right backend for *"Extract Here" that behaves exactly like Files*, and for
  nothing that an archive *browser* needs.
- Security history worth knowing if we mirror its policy: CVE-2020-36241
  (extraction outside destination), CVE-2021-28650 (symlinks in parents). (High; NEWS)
- **Rust bindings: none on crates.io** (searched "autoar", "gnome-autoar"
  today; no relevant hits). The library is GObject-introspected (`gnome.generate_gir`
  in its Meson build; namespace `GnomeAutoar`, version `0.1`; library name
  `gnome-autoar-0`), so bindings can be generated with
  `gir` the way `libadwaita-rs` is, or a ~15-function `extern "C"` block can be
  written by hand. (High that none exist; Medium on effort.)

### 4.2 libarchive directly

- libarchive is what gnome-autoar, GVfs's archive backend and File Roller's
  in-process backend all wrap. Distro versions today: 3.7.4 (Debian 13),
  3.8.10–3.8.12 (nixpkgs, Arch).
- Read formats in `archive.h` on master: 7zip, ar, cab, cpio, gnutar, iso9660,
  lha, mtree, rar, rar5, raw, tar, warc, xar, zip (streamable and seekable).
  Write formats: 7zip, ar, cpio variants, gnutar, iso9660, mtree, pax, raw,
  shar, ustar, v7tar, warc, xar, zip. **No RAR writing.**
  Source: <https://raw.githubusercontent.com/libarchive/libarchive/master/libarchive/archive.h>. (High)
- Runtime capability probes in the same header: `archive_version_number()`,
  `archive_version_details()`, and per-dependency `archive_zlib_version()`,
  `archive_liblzma_version()`, `archive_bzlib_version()`,
  `archive_liblz4_version()`, `archive_libzstd_version()` (NULL when not linked);
  `archive_read_format_capabilities()`, `archive_read_has_encrypted_entries()`,
  `archive_read_add_passphrase()`. (High)
- Structural limits that matter to a browser UI (Medium; general libarchive
  design, not re-read today): it is a *streaming* API. Listing a solid
  `.tar.xz` means decompressing all of it; extracting one late entry means
  reading everything before it; in-place modification is not offered (rewrite
  the archive). ZIP has a seekable reader.
- Rust crates:

  | Crate | Latest | Released | State |
  |---|---|---|---|
  | `compress-tools` | 0.16.2 | 2026-12-07 | maintained; high-level (list, uncompress file/dir, async variants) over system libarchive |
  | `libarchive2` / `libarchive2-sys` | 0.2.1 / 0.2.0 | 2025-11-18 / 2025-10-16 | bindings "for libarchive v3.8.1"; ~28k downloads |
  | `libarchive` | 0.1.1 | 2016-03-22 | abandoned |
  | `libarchive3-sys` | 0.1.2 | 2016-06-29 | abandoned |

  (High; crates.io API.) A hand-written `dlopen` binding to the dozen functions
  we need is also a real option, since probing wants `dlopen` anyway.

### 4.3 GVfs `archive://`

- Backend: `gvfsd-archive`, mount type `archive`, `Scheme=archive`,
  `AutoMount=false`; mount spec keys `host` (the escaped URI of the archive
  file) and `file`. It implements only `mount`, `unmount`, `open_for_read`,
  `read`, `close_read`, `enumerate`, `query_info`, `query_fs_info`:
  **read-only**, via `archive_read_support_format_all`.
  Sources: <https://gitlab.gnome.org/GNOME/gvfs/-/raw/master/daemon/archive.mount.in>,
  <https://gitlab.gnome.org/GNOME/gvfs/-/raw/master/daemon/gvfsbackendarchive.c>. (High)
- **It is deprecated and off by default.** GVfs 1.61.1 (the GNOME 51 cycle):
  "build: Mark AFP and archive backends as deprecated"; `meson_options.txt` now
  reads `option('archive', type: 'boolean', value: false, …, deprecated: true)`.
  Fedora rawhide's spec has `Obsoletes: gvfs-archive < 1.61.1-1`; Arch's
  PKGBUILD and nixpkgs' expression pass no `-Darchive=true`, so with 1.62.0 they
  no longer build it.
  Sources: <https://gitlab.gnome.org/GNOME/gvfs/-/raw/master/NEWS>,
  <https://gitlab.gnome.org/GNOME/gvfs/-/raw/master/meson_options.txt>,
  <https://src.fedoraproject.org/rpms/gvfs/raw/rawhide/f/gvfs.spec>,
  <https://gitlab.archlinux.org/archlinux/packaging/packages/gvfs/-/raw/main/PKGBUILD>. (High for upstream and Fedora; Medium for Arch/Nix, inferred from the default.)
- Long-standing gaps: no write support (<https://gitlab.gnome.org/GNOME/gvfs/-/issues/103>),
  no seeking (<https://gitlab.gnome.org/GNOME/gvfs/-/issues/213>, open since 2013). (High)
- So on GNOME 51-era systems a runtime probe will usually find `archive://`
  **absent**, and on older LTS systems present. It is a textbook case for
  "backends are discovered, not assumed", and a poor one to depend on.

### 4.4 File Roller as a backend

Calling `org.gnome.ArchiveManager1` (§3.4) delegates a whole operation to
File Roller, including its UI (progress dialog, password prompts, the
interactive `Compress`). It brings formats only its command-line wrappers reach
(rar via `unrar`/`unar`, ace, arj, lha, …). It cannot serve a browsing UI: no
listing API. `GetSupportedTypes` is the capability probe. (High)

### 4.5 How to probe each at runtime

| Facility | Presence probe | "Working" probe | Notes | Conf. |
|---|---|---|---|---|
| libarchive | `dlopen("libarchive.so.13")` | `archive_version_number()`; `archive_*_version()` non-NULL per codec; then actually open a tiny in-memory archive | soname 13 has been stable across 3.x; in Flatpak it is whatever the runtime ships | Medium (soname from memory, not re-checked) |
| gnome-autoar | `dlopen("libgnome-autoar-0.so.0")` | `autoar_check_mime_type_supported(mime)` | 0.4.x vs 0.5.x differ (zstd) | Medium (soname inferred from the pkg-config name `gnome-autoar-0`) |
| GVfs archive | `g_vfs_get_supported_uri_schemes()` contains `"archive"` | attempt `g_file_mount_enclosing_volume` on an `archive://` URI | needs gvfsd running; in Flatpak needs `--talk-name=org.gtk.vfs.*` | Medium |
| File Roller service | `org.freedesktop.DBus.ListActivatableNames` / `NameHasOwner("org.gnome.ArchiveManager1")` | call `GetSupportedTypes("extract")` (this will D-Bus-activate it) | in Flatpak needs `--talk-name=org.gnome.ArchiveManager1` | High |
| Nautilus-as-extractor | default app for the MIME type is `org.gnome.Nautilus.desktop` | — | this is how to predict what double-click will do, not a callable backend | High |

A probe that only checks presence will lie: a libarchive built without liblzma
loads fine and fails on `.tar.xz`. Each backend needs a per-format capability
answer, and a failed fallback must be recorded (project rule), not swallowed.

---

## 5. Cross-compiling a gtk4-rs / libadwaita app

No experiments were run for this section. Treat every "works" as "is reported
or designed to work" unless marked High.

### 5.1 Where the difficulty is

- The Rust code cross-compiles like any Rust code. The difficulty is that every
  `*-sys` crate resolves its C library through `system-deps` → **pkg-config**,
  and the final link needs a **target sysroot** holding GTK 4, libadwaita and
  their transitive closure (GLib, Pango, Cairo, HarfBuzz, graphene, Wayland,
  xkbcommon, fontconfig, …: dozens of shared libraries). (High for the
  mechanism; <https://crates.io/crates/system-deps>)
- pkg-config must be told it is cross-compiling: `PKG_CONFIG_ALLOW_CROSS=1`,
  `PKG_CONFIG_SYSROOT_DIR`, `PKG_CONFIG_LIBDIR` (or the per-target variants
  `PKG_CONFIG_SYSROOT_DIR_aarch64_unknown_linux_gnu`). Without it the build
  stops with "pkg-config has not been configured to support cross-compilation".
  (Medium: <https://discourse.gnome.org/t/cross-compile-linux-windows-gtk-rs/27318>,
  <https://gitlab.freedesktop.org/gstreamer/gstreamer-rs/issues/130>)
- Build-time *host* tools are separate and easy: `glib-compile-resources`,
  `glib-compile-schemas`, `msgfmt`, `blueprint-compiler` (Python). They run on
  the build machine and produce architecture-independent output. (High)
- GObject-introspection is **not** needed to build a gtk4-rs app (bindings are
  pre-generated), which removes the classic GNOME cross-compilation blocker.
  It *would* be needed to generate gnome-autoar bindings, once, on any machine.
  (High)

### 5.2 Approaches, with frank cost

| Approach | From Linux to other Linux arch | From macOS / Windows to Linux | Pain |
|---|---|---|---|
| **Debian/Ubuntu multiarch sysroot** in a container: `dpkg --add-architecture arm64`, install `libgtk-4-dev:arm64 libadwaita-1-dev:arm64`, `gcc-aarch64-linux-gnu`, set the pkg-config variables | the well-trodden C route; pins you to that distro's GTK/libadwaita versions (table in §0) | run the same container in Docker Desktop / Lima / WSL2 | moderate; hours to set up, then stable |
| **Flatpak SDK** (`org.gnome.Sdk//51` + `org.freedesktop.Sdk.Extension.rust-stable`), `flatpak-builder --arch=aarch64` under qemu-user-static | works by *emulating* the target; slow (Christian Hergert calls qemu "a worst-case fallback", <https://blogs.gnome.org/chergert/?p=12802>) | via a Linux VM | low effort, high build time; Flathub itself builds x86_64 and aarch64 natively, so for Flathub delivery cross-compiling is unnecessary |
| **Nix `pkgsCross`** | nixpkgs' `gtk4` has explicit cross support (`mesonEmulatorHook`, `stdenv.hostPlatform.emulatorAvailable buildPackages`; <https://raw.githubusercontent.com/NixOS/nixpkgs/master/pkgs/by-name/gt/gtk4/package.nix>). Whether the whole closure down to libadwaita currently builds for a given target is **unknown** (not checked on Hydra) | the NixOS wiki describes macOS→Linux cross as "somewhat broken" (<https://wiki.nixos.org/wiki/Cross_compiling>); the practical route on a Mac is nix-darwin's Linux builder VM, i.e. a native Linux build | potentially the cleanest given the owner's Nix fluency; real risk of one broken package in the closure costing days |
| **`cross`** (cross-rs) | crates.io release is 0.2.5 from **2023-02-04**; images are generic and contain no GTK, so you write a custom image with the multiarch packages anyway | same, needs Docker | it becomes "approach 1 with extra indirection" |
| **`cargo-zigbuild`** 0.25.1 (2026-12-19) | zig as cross linker with selectable glibc version; still needs the target's GTK `.so`/`.pc` sysroot | the one route to a *true* macOS/Windows-hosted cross link without a VM | sysroot assembly is on you; untested for a GTK-sized closure |
| **Native build on the target arch** (aarch64 CI runner, Apple-silicon Linux VM) | not cross at all | Apple-silicon Macs run aarch64 Linux VMs at native speed | lowest risk; what most GNOME projects actually do |

My honest summary: cross-compiling *the Rust* is easy; cross-compiling *against
GTK* is a sysroot-provisioning problem that every approach solves by borrowing
a distro's or SDK's prebuilt target libraries. From macOS or Windows hosts,
every practical route today goes through a Linux container or VM. "Easy
cross-compilation" for the GNOME frontend most plausibly means "one command
that runs the build in a pinned container/Nix environment", not a host-native
cross toolchain. (Medium; judgement from the sources above.)

### 5.3 GTK 4 + libadwaita natively on macOS and Windows (dev convenience only)

Not a shipping target for us (GTK-on-Mac and GTK-on-Windows are excluded by the
vision), but useful for eyeballing the GNOME frontend from another machine:

- macOS: `brew install gtk4 libadwaita` gives **GTK 4.24.2 and libadwaita
  1.10.0** today; the gtk4-rs book documents exactly this. libadwaita upstream
  does macOS-specific work (1.8 "Add support for native window controls in
  macOS", 1.10 "Improve key labels on macOS"). (High;
  <https://formulae.brew.sh/api/formula/gtk4.json>,
  <https://raw.githubusercontent.com/gtk-rs/gtk4-rs/main/book/src/installation_macos.md>)
- Windows: MSYS2 `mingw-w64-libadwaita` 1.10.0-2 (GNU toolchain) or `gvsbuild
  build gtk4 libadwaita librsvg` (MSVC); the book documents both. (High)
- What it will *not* show: portals, D-Bus activation, GNotification, the
  search provider, AT-SPI, Wayland DnD semantics, GNOME's fonts and settings.
  It shows layout and widget structure, nothing about being a GNOME citizen.
  (Medium; follows from those being Linux session services.)

---

## 6. Things I looked for and did not find, or could not verify

- A measured scroll/populate benchmark for `GtkColumnView` at 100k+ rows on
  GTK 4.24. (§1.4)
- Whether a slow `write_mime_type_async` survives a real drop onto Nautilus 51
  without a timeout. (§1.5)
- Whether stock GNOME Shell 51 implements any launcher-progress API. (§1.3)
- The current state of Newton / Wayland-native accessibility. (§3.7)
- Whether nixpkgs `pkgsCross.*.libadwaita` builds today. (§5.2)
- A dedicated libadwaita 1.10 or gtk4-rs 0.11 announcement post; I used NEWS
  files and Cargo manifests instead. The gtk-rs blog's newest release post is
  from 2024-07 (<https://gtk-rs.org/blog/>).
- File Roller MR and issue *discussions* (GitLab notes need authentication);
  only titles, descriptions and states were read.
- Exact sonames of libarchive and gnome-autoar on current distros. (§4.5)
- Whether `xgettext` in the distros' gettext extracts from Rust sources
  directly, or whether a keyword/`--language` workaround is still needed.

---

## 7. Options and open risks for the GNOME frontend

No winners picked here. Each option is stated with what speaks for and against
it, for the adversarial review to litigate.

### 7.1 How the central UI definition becomes GTK

| Option | For | Against |
|---|---|---|
| **A. Build widgets in Rust at runtime** from the central definition (builders, `gio::Menu`, `gio::SimpleAction`) | no generated artefacts; adaptation can depend on runtime facts (libadwaita version, window width, portal availability); one language | no `.ui`/`.blp` for a designer or GTK Inspector workflow; adaptive breakpoints and templates are more verbose in code; diverges from how GNOME apps are usually read |
| **B. Generate `.ui` XML or Blueprint at build time**, bind via composite templates | output looks like an ordinary GNOME app's source, reviewable against Nautilus/Loupe; `xml_validation` catches drift; Blueprint is now mainstream (Nautilus) | a generator is a second product to maintain; templates are static, so runtime adaptation must be expressed in GTK's own terms (breakpoints, property bindings); adds `blueprint-compiler` as a build dependency if Blueprint |
| **C. Generate `.ui` at build time, load with `GtkBuilder` at runtime** | static artefact *and* late binding; no proc-macro coupling | loses compile-time child checking; signal/closure wiring by name |
| **D. Hybrid**: actions, menus, shortcuts dialog and settings generated; window chrome hand-written per platform | plays to the platform (GAction/GMenu are already semantic); least generator work | "hand-written per platform" is the thing the experiment is trying to minimise; needs a clear rule for what is allowed to be hand-written |

Platform fact that bears on all four: **GAction + GMenuModel is already a
semantic action layer** with remote export, enabled-state, typed parameters and
state, and accelerators attached by action name. The central definition's
"actions" map onto it almost one-to-one; the non-trivial mapping is *placement*
(header-bar button vs primary menu vs secondary menu vs context menu vs action
bar in selection mode), which is HIG policy (§1.2).

### 7.2 List model for the archive view

| Option | For | Against |
|---|---|---|
| **Stock stack** (`GListStore` → `GtkFilterListModel` → `GtkTreeListModel` → `GtkSortListModel` → `GtkMultiSelection`), as Nautilus | proven in the reference app; selection, sections, sorting, tree expansion free; column-header sorting wired by GTK | one GObject per entry up front; generic sorter cannot use domain knowledge; GTK's own docs say to replace it if slow; Nautilus needed years of perf work |
| **Custom Rust `GListModel`** over a `Vec`, sorting/filtering in Rust | items created lazily; sort off-thread; shared with other frontends' models; explicitly endorsed by GTK docs | must re-implement selection stability, sections, tree flattening; more room for `items-changed` bugs (which GTK punishes with criticals) |
| **Custom store, stock wrappers** (custom `GListModel` at the bottom only) | lazy items with stock sort/selection | `GtkSortListModel` still pulls every item to sort, defeating laziness |
| Flat directory view vs expandable tree | flat matches Nautilus's default and avoids `GtkTreeListModel` | File Roller users expect a folder sidebar/tree; needs a navigation model instead |

Unknown that should be measured before deciding: populate and scroll cost of a
`GtkColumnView` with ~5 columns at 100k and 1M rows on GTK 4.24, both stacks.

### 7.3 Minimum platform version

See §2.6. The live tension: **`AdwShortcutsDialog` (1.8) and `AdwSidebar` (1.9)
are what current core apps use**, while Debian 13 has 1.7 and Ubuntu 24.04 has
1.5. Options: (a) target 1.10 and deliver via Flatpak/Nix only; (b) target 1.9
(Ubuntu 26.04 LTS) natively; (c) lower floor with feature-gated fallbacks to
deprecated widgets. (c) costs a second code path that is by definition *not*
the current idiom.

### 7.4 Sandbox posture

| Option | For | Against |
|---|---|---|
| Portal-only (Akizip's choice) | what Flathub asks for; least permission | "extract here", "compress in place", multi-volume and sibling access all need a folder prompt; DnD-out needs FileTransfer |
| `--filesystem=home` (File Roller's choice) or `host` | smart operations work as on other platforms | needs Flathub justification; `home` excludes removable media and `/tmp`; reviewers may push back |
| Not Flatpak at all (native/Nix only) | no sandbox constraints; no Flathub AI-policy question | fails the "Flatpak-first" expectation of a GNOME-assed app and the Circle/Core criteria |

Independent of the choice: Flathub's AI policy (§1.1) makes a Flathub listing a
human-authored-manifest, human-submitted, disclosed affair. That is the
owner's call and cannot be done by an agent.

### 7.5 Automation surface

| Option | For | Against |
|---|---|---|
| **Free surface only** (`org.freedesktop.Application`, `org.gtk.Actions` on app and windows) | zero code; every central action is automatically scriptable and observable; `gapplication action` works for `app.` actions | verbs only: no queries, no results, no job handles; `org.gtk.Actions` is nominally private |
| **Own interface on the GApplication connection** (`dbus_register` + `register_object`) | one bus name, one object tree; pure gio | gio's builder API is lower-level than zbus's macros |
| **Own interface via zbus on a second name** | best ergonomics; could be generated from the central definition | second connection and second well-known name; ordering/races between two connections |
| **Implement `org.gnome.ArchiveManager1`** | de-facto GNOME interface; existing callers work | name conflict with File Roller if both installed; inherits a weak contract (no completion/error, `fraction` 0–100) |
| **Call** `org.gnome.ArchiveManager1` as a backend | extra formats for free | hands the user to another app's UI mid-operation |

### 7.6 Platform archive backend(s)

| Candidate | Fit | Risk |
|---|---|---|
| libarchive (dlopen or `compress-tools`) | the only platform facility that can *list* and *selectively extract*; present on every GNOME system | streaming-only; solid archives make random access expensive; per-build codec differences |
| gnome-autoar | exactly reproduces Files' "Extract" and "Compress…" behaviour | whole-archive only; no Rust bindings; 0.4.5 vs 0.5.x in the wild |
| GVfs `archive://` | file-like read access through GIO | **deprecated upstream, disabled by default since 1.61.1, dropped by Fedora** |
| File Roller D-Bus | formats needing external tools | UI handoff; no listing |

### 7.7 Open risks (unordered)

1. **Drag-out is structurally compromised on GNOME** (§1.5): no XDS successor,
   Nautilus preloads on hover, File Roller itself has not solved it in eight
   years. Any design promising Finder-style promised-file drags here will not
   deliver.

   > **Correction, 2026-12-25.** Too strong: a drag that extracts after the drop
   > was seen to work with Files under sway (see the correction in §1.5, and
   > decision 0010 D5). The absence of an XDS successor stands.
2. **List performance is unmeasured** for our shape of data (§1.4), and the
   reference app's architecture is the one GTK's docs suggest replacing when
   slow.
3. **The platform moves every six months and deprecates aggressively**
   (`GtkShortcutsWindow`, `Adw*Window`, `AdwEnumListModel`, symbolic PNGs, X11
   and Broadway backends, GVfs archive, session APIs added then removed in one
   cycle). "GNOME-assed as of 51" has a shelf life; the abstraction's GNOME
   adapter needs a stated version policy.
4. **The HIG is behind the code** (§1.2), so "HIG-faithful" needs a tie-break
   rule (proposed above: current core apps win), and that rule needs a decision
   record.
5. **Accessibility backend uncertainty** (§3.7): AT-SPI is the default but
   lacks "proper feature negotiation"; AccessKit-in-GTK is stalled; Newton is
   unknown. Test tooling built on AT-SPI is the safe bet today and may need
   re-plumbing later (dogtail 2.x says it was refactored to "prepare for future
   accessibility backends").
6. **Headless verification on Wayland has sharp edges** (§3.8): no global
   coordinates, one AT-SPI session per process, no compositor screenshots
   without extra plumbing. Budget for an in-app "render myself to PNG" hook.
7. **Circle/Flathub policy** (§1.1) limits how far "would pass Circle review"
   can be more than a self-assessed bar for an LLM-built project.
8. **Becoming the default handler changes Files' behaviour** (§1.7): if our app
   takes `application/zip`, double-click in Files stops meaning "extract". A
   GNOME-assed app should probably *not* grab the default silently.
9. **MSRV 1.92** (§2.1) is ahead of stable Debian and Ubuntu LTS toolchains.
10. **Cross-compiling the GNOME frontend** (§5) is a sysroot problem with no
    host-native answer on macOS/Windows; scope "easy" accordingly.

---

## 8. A million rows in a `GtkColumnView`, measured in the product's adapter

As of **2026-12-25** (roadmap M1.L). GTK 4.24.1, libadwaita 1.10.0, `gtk4` 0.11.5,
release build, 4-vCPU sandbox without a GPU (`GSK_RENDERER=cairo`, sway, 60 Hz).
Verified by experiment:

```sh
nix develop -c cargo build --release -p diogenes-realise-gnome --example gnome_collection_at_scale
tools/headless-run --desktop gnome -- target/release/examples/gnome_collection_at_scale --rows 1000000 --measure
```

Three runs; the range is given. A synthetic snapshot of 10⁶ rows in one folder, four
visible columns, a 900×600 window. "Turn" is the time the store's turn takes with the adapter in
it, the UI thread blocked; "painted" is from the same start to the end of the next frame.
After each step every position of the list model was compared with the snapshot. It never
differed.

| Step | Turn | Painted | Row objects GTK asked for |
|---|---|---|---|
| First show | 40–42 ms | 96–99 ms | 205 |
| Append 4096 rows | 0.4–0.5 ms | 5–6 ms | 0 |
| Insert 100 above the first | 2.1–2.5 ms | 10–12 ms | 2 |
| Change the cells of 1000 rows | 8–9 ms | 21–23 ms | 0 |
| **Sort** (`Permuted`, two signals), nothing focused | 64–67 ms | 112–125 ms | 205 |
| Sort, a row in the middle focused | 72–74 ms | 119–123 ms | 410 |
| Sort, everything selected | 72–73 ms | 119–120 ms | 410 |
| Sort, every other row selected (5 × 10⁵ ranges), one focused | 76–77 ms | 121–125 ms | 410 |
| Rebuilt | 75–82 ms | 127–142 ms | 205 |
| Select all | 1.9–2.0 ms | 10–11 ms | 0 |
| **A splice that covers every row, one focused** | **633–641 ms** | 693–704 ms | **1 000 410** |

- **GTK asks for rows around the viewport only**: 205 for a window that shows 16, and at most
  206 row objects were alive at any time. The exception is the last line.
- **Memory** (resident): 49 MiB with an empty window, 187 MiB with the snapshot and its table,
  202 MiB shown. The view costs 15 MiB, and the same at 10⁵ rows (16 MiB).
- **A sort costs what 205 rows of widgets cost**, not what a million rows do: at 10⁵ rows
  a debug build took about as long. The time is GTK making the row widgets anew. Beside 0010's
  94 ms and 2.3 ms for reorder and select all: 77 ms and 2.0 ms here.
- **Scrolling**: layout, binding and drawing take 6 ms a frame (slowest of 600: 12 ms)
  three rows at a time, and 16–17 ms (slowest 22 ms) when every row in the window is
  new. Software rendering is in these numbers.
- **After a sort** the focused entry was in view, and had the focus if the list had it. With
  the focus on a button elsewhere it stayed there; the list scrolled to the entry and kept it as
  the place from which arrow keys go on.
- 0010 D4.5 says that `scroll_to` alone leaves the focus outside. In the test's window it did
  not: without the `grab_focus` that follows, a sort still ended with the focus in the list.
  What differs from 0010's run was not looked into. The call stays: without it, the focus was lost
  when the list became empty and was filled again.

### 8.1 A covering splice is not cheap

`Spliced` is replayed as one `items-changed(at, removed, added)` (0010 D4.4). If a row that GTK
keeps track of (the focused one, or the one the scroll position hangs on) is among the removed,
`gtk_list_item_manager_model_items_changed_cb` fetches **every added row** in search of it. That is
the search for which 0010 made `Permuted` two signals. The store states scattered inserts under
one parent as one covering splice (0003 D5), so a listing that streams into a list sorted
otherwise than the archive is can cause it at every cadence, up to four times a second. At
0.63 µs a row it passes a 60 Hz frame at about 26 000 rows inserted by one splice.

What helps focus helps here too: when the row found again is the same object, GTK keeps its
widget and the focus. With two signals that is lost, and restored by the adapter. So a limit on
`inserted`, above which a splice is replayed as `Permuted` is, would be the natural remedy.
**Done since, by 0020 item 4**: above 100 000
inserted rows, where the search begins to cost more than two signals do. The step in the table's last
line then took 77 ms, and GTK asked for 205 rows (one run, the same day).

### 8.2 What AT-SPI hears around a sort

Evidence for 0010 Deferred 3. The probe with 10⁶ rows; one row selected and focused by a
click; then a click on the Name header; both injected (`linux-dev-environment.md` §12). A
listener on the accessibility bus had registered for `children-changed`, `state-changed`,
`selection-changed`, `active-descendant-changed`, `property-change`, `announcement`, `row-reordered`
and `model-changed`. In 220 ms it heard about 1600 events:

| Event | Count |
|---|---|
| `children-changed:remove` / `:add` | 413 / 413 |
| `state-changed:defunct` | 208 |
| `state-changed:selected`, `:selectable` | 276 each |
| `property-change:accessible-name`, `:accessible-value` | 9, 2 |
| **`state-changed:focused` 1**, on the row of the same entry, about 110 ms after it was removed | 1 |
| `selection-changed`, on the list, just after | 1 |
| `focused` 0 on anything; `focused` 1 on anything else; `announcement`; `row-reordered` | 0 |

So a screen reader is told that the row it was on is gone, and then that a row of the same name has
the focus. It is not told that the focus was anywhere else in between, nor that the order changed or
to what. **What Orca makes of it is unknown**: it was not run. I expect it to read the row
again and not to say "sorted"; if so, an announcement of the new order (`gtk_accessible_announce`)
is what is missing. The header's own arrow is an icon without a name in the dump.

The tree itself is GTK's: a `tree table` holding the header row and a `list` with the
interface `Selection`; each `table row` is named after its entry and has
`focused`, `selected`, `selectable`; each `table cell` is named by its text
(`docs/milestones/m1/gnome-collection-sorted-a11y.txt`). Only the rows with a widget are in
it. GTK gives each its place among all (`POS_IN_SET`, `SET_SIZE`) and listens to
`notify::n-items` to correct the total, so a custom model needs that property
(`gtklistitemmanager.c`, 4.24.1).

A row reported `focused` only while the window was active, for which the headless seat needs a
keyboard.

### 8.3 How values read

| Value | Shown as | Followed |
|---|---|---|
| Size | `g_format_size`: "4.2 MB", powers of ten | Files 51.1 `nautilus-file.c`; File Roller 44.8 `fr-window.c` |
| Time | locale's date, time to the minute, 12 or 24 hours by `org.gnome.desktop.interface clock-format` | Files' "detailed" format, `nautilus-date-utilities.c` (skeleton `yMd, Hm`). Its default is relative ("3 days ago"); File Roller writes "%d %B %Y, %H:%M" |
| Kind | `g_content_type_get_description` | File Roller |
| Icon | `g_content_type_get_icon`, in colour, 16 px | both; Files' sizes begin at 16 |
| Text of columns other than the name | `dim-label`, `numeric`; the name is cut in its middle | Files `nautilus-label-cell.c`, `nautilus-name-cell.blp` |

**Kind and icon need the package shared-mime-info**, the database that `g_content_type_guess` reads.
Without one every name is `application/octet-stream` and every file has one icon; seen on the hosted
runner, whose dev shell had none (2026-12-25). In a Flatpak the runtime has it (freedesktop-sdk's
[`platform.bst`](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/raw/master/elements/platform.bst)
lists `components/shared-mime-info.bst`). A package for a distribution has to depend on it. It is the
system's, shared by all apps, so the staged tree does not carry a copy; the app says in the log when it is
missing.

In a Flatpak `clock-format` is the sandbox's own setting and not the desktop's; the settings portal
has that. Not handled, not tried.

### 8.4 What a `GtkLabel` does with a hostile name

As of 2026-12-25, GTK 4.24.1, by experiment: labels with each character between two letters,
photographed under `tools/headless-run --desktop gnome`.

| In the text | `single-line-mode` | Otherwise |
|---|---|---|
| NUL | the Rust binding panics before GTK sees it; in C the text would end there | the same |
| U+0001, CR, ESC, DEL, U+0085, U+009B | a box with the number in it (CR and U+0085: the same box) | the same; CR breaks the line |
| LF, U+2028, U+2029 | `⏎` | breaks the line |
| tab | a wide gap | the same |
| **U+202E** in `right-to-left-<202E>txt.exe` | **`right-to-left-exe.txt`** | the same |
| U+2067 (isolate), U+200F (mark), U+200B | nothing to see; Latin letters keep their order | the same |
| U+FFFD | `�`, plain to see | the same |
| the control pictures U+2400 ff. | there, but too small to read | the same |

Files 51.1 does nothing about any of it: the display name of GIO is bound to a label as it is
(`nautilus-file.c`, `nautilus_file_set_display_name`; `nautilus-name-cell.blp`), so it shows the
overridden name the wrong way round. **Read, not run**: Files refuses to start as root, and it was
not tried as another user. We follow it for the line break and depart from it for
the rest (decision 0020 item 6).

### 8.5 A sort from an untouched list goes to its end

As of 2026-12-26; GTK 4.24.1, libadwaita 1.10.0, sway. Verified by experiment: the staged app with a zip of 10⁵ entries, and two
clicks on "Size" with `tools/headless/pointer.py`; again with 10⁶.

After the first click the smallest are shown, from the top. After the second, for the largest first, the list is at its very
end and shows the smallest again ([capture](../milestones/m1/gnome-large-sorted-by-size.png)). Nothing had been selected and no key pressed.

The parts are each as ruled or as GTK has it. The window gives the list the focus when it appears; GTK then has the focus on the first row;
and after a sort the adapter goes to the row that had the focus (0010 D4.5). Together they follow a row that nobody
chose. With a row clicked first, following it is what D4.5 is for, and looked right.

The KDE adapter does not do this: a list at its top stays there (`KdeListPlace::top`,
`crates/diogenes-realise-kde/src/collection/adapter.rs`). That is its author's and in no decision.

**What Files does**, as of 2026-12-26. Verified by experiment: Files 51.1 from Nixpkgs, under `tools/headless-run --desktop gnome` as uid 1000 (`unshare -U
--map-user=1000`, since it refuses root), in list view, on a folder of 1500 files of which the first by name is the smallest. Nothing selected.

| Clicks on "Size" | Shown |
|---|---|
| none | `file-00000` (1 byte), `file-00001`, … |
| one, smallest first | `file-00000` (1 byte), 101 bytes, 201 bytes, … |
| **two, largest first** | the end of the list: … 201 bytes, 101 bytes, `file-00000` (1 byte) |
| one, after a click on `file-00002` in the third row | the part of the list around `file-00002`, which is still selected |

So it has the same defect. Read in 51.1: `nautilus-list-view.c` gives the column view's sorter to a `GtkSortListModel` and does nothing about the scroll position, in `on_sorter_changed` or elsewhere. What moves the
view is GTK 4.24.1: `gtk_list_item_manager_model_items_changed_cb` looks for the rows of its trackers among the added ones, and two of those trackers are the focus and the row that the scroll position
hangs on (`gtklistbase.c`, `anchor`). Files' maintainers have it as a bug and a regression, open:
[nautilus#2804](https://gitlab.gnome.org/GNOME/nautilus/-/issues/2804), reported against 43. We depart from it: 0010 amendment 7.

## 9. What an archive manager's jobs are like on GNOME

As of 2026-12-26. **Read, not run**, on the main branches: Files `7997534d38`, File Roller `b3b07cec1f`, Image Viewer (Loupe)
`7f7283c7f8`, libadwaita `baa4dd086c`, and the source of the guidelines `97028eac`. What Diogenes makes of it is in `plans/gnome/outline.txt`.

### 9.1 Offering to extract

| | Header bar | Context menu | Dialog for the folder |
|---|---|---|---|
| File Roller | one button, an icon *with* the word "Extract", for everything (`win.extract-all-by-default`, `fr-window.c`) | "Extract…", for the selection (`ui/menus.ui`) | titled "Extract", its button "Extract" (`dlg-extract.c`) |
| Files | none | "Extract" and "Extract to…" | titled "Select Extract Destination", its button "Select" (`nautilus-files-view.c`) |

Neither has two buttons for extracting in a header bar, and File Roller does not repeat extracting in its main menu. The guidelines want "a small
number of controls" there, and an affirmative button with "a specific imperative verb … clearer than a generic label"
([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)). So Diogenes has "Extract All" in the header bar, with its word, and in the main
menu, because the keyboard has to reach it (C3). "Extract Here" and "Extract To…" are in the context menu only, below "Open". File Roller's
context menus begin with "Open" too.

**A gap in the vocabulary.** The button of that dialog says "Extract All" or "Extract To", which are the names of the *actions*. "Extract", as in File
Roller, is the name of the *operation*, and an operation has no phrase for itself; it has one for its activity, "Extracting".
**Closed on 2026-12-26** (0042): an operation has a `verb`, and the button says "Extract". The title still says which command it was.

### 9.2 While there is no window

Files (`nautilus-progress-persistence-handler.c`) holds the application for each operation, and on `last-window-closed` sends **one** notification for all
of them: "File Operations", "2 file operations active", with the button "Show Details" and the same as its default action (`app.show-file-transfers`). It is not
updated for progress. At the end it is withdrawn and another says that all are completed, unless a window is active. All of that only if the
server has the capability `persistence`; otherwise nothing is said. The guidelines advise against a button that repeats the default action
([notifications](https://developer.gnome.org/hig/patterns/feedback/notifications.html)); 0027 item 4.2 asks for it, as Files has it.

Its row for an operation (`nautilus-progress-info-widget.blp`): what it does, a bar, a dimmed line of details, and a round button with a cross, "Cancel".
Its `cancel-operation-symbolic` is its own; Adwaita 51 has `process-stop-symbolic`.

Its Quit (`action_quit`, `nautilus-application.c`) closes each window and does not call `g_application_quit`.

### 9.3 What is asked meanwhile

| | Files | File Roller |
|---|---|---|
| A name is taken | a window of its own: Cancel, Skip, Replace (suggested; Rename in its place if a name is typed), size and time of both files, "Apply this action to all files and folders". Escape is Cancel, which ends the operation | five buttons: Cancel, Replace All, Replace Nothing, Skip, Replace |
| A password | `AdwAlertDialog` "Password Required", a `GtkPasswordEntry`, Cancel and Extract (suggested, default) | a dialog, with "Wrong password." the second time |
| A file failed | Cancel, Skip, Skip All, Retry | not looked at |

- libadwaita's own example of an alert dialog is "Replace File?", with Replace *destructive* and Cancel the default. Files has it suggested and
  focused. We follow the example: what is replaced is gone.
- `AdwAlertDialog:close-response` "doesn't have to correspond to any of the responses in the dialog" (`adw-alert-dialog.c`). So Escape can be told from every button.
- Files makes the buttons of its window for a taken name insensitive for two seconds when it comes up in an operation older than that, since somebody may be typing. Escape works
  meanwhile (read, not tried). Ours takes no answer for one second, always, and Escape neither.
- Since 2026-12-26 our dialog for a taken name has the shape of Files' (0028 item 5): Cancel, which Escape presses and which ends the job; Skip, with the focus; Replace; and an
  expander with a name. In Files that is "Select a new name for the destination", with a "Reset" and Return for "Rename"; the checkbox makes it insensitive, and it the checkbox
  ([layout](https://gitlab.gnome.org/GNOME/nautilus/-/blob/50.5/src/resources/ui/nautilus-file-conflict-dialog.blp)). Ours is "Keep Both", needs no name, and works with the checkbox.
  In the question about a failure Escape leaves the question for later, against Files.
- For want of space Files says "Not Enough Free Space to Extract" and gives up. Ours asks, with "Cancel" and "Extract Anyway" (0036 section 4). In the default width of the dialog the two stand below each other, the last on top (seen, libadwaita 1.10.0).

### 9.4 A new window

Loupe has `app.new-window`, "New Window", Ctrl+N, first in its main menu together with "Open…" (`application.rs`, `widgets/image_window.ui`). The guidelines
do not mention such an item.

### Seen

`cargo xtask verify gnome` on 2026-12-26 (GTK 4.24.1, libadwaita 1.10.0, sway): the menu reads New Window, Open…, Extract All…, Keyboard Shortcuts, About
Diogenes. `extract-all` over the bus shows GTK's folder dialog titled "Extract All", with "Extract All" as its blue button (screenshot). The rest has been seen since: §10 and `docs/milestones/m2/gnome.md`.

## 10. What GTK and libadwaita do with a job's surfaces

As of 2026-12-26: GTK 4.24.1, libadwaita 1.10.0, GLib 2.90.1, sway 1.12. Verified by experiment under `tools/headless-run --desktop gnome`, in the product; where source is
named, it was read too.

- **A popover opened before its window has been drawn hangs the app for good.** `gtk_menu_button_popup` in the turn that presented the window, or in its first frame clock tick: GTK waits in
  `gdk_wayland_surface_present_popup` for the compositor to configure the popup (`wl_display_dispatch_queue`, seen in a debugger), and sway does so only once the parent has a buffer. What works is an idle callback queued from the first tick,
  which runs after that frame is drawn. Not tried on Mutter.
- **An `AdwAlertDialog` can be put with no response for Escape.** `close-response` is "close" by default and need not exist; `response` is then emitted with it. Without a default response the focus was on the first response,
  in a window and as a window of its own, though a check button and two rows stand above it. The source reads as if they came first (`adw_alert_dialog_grab_focus`); why they do not was not found out, and a
  test holds what was seen.
- **Escape chooses `close-response` though that response is disabled**; with `can-close` off it does nothing. Run on 2026-12-26 (libadwaita 1.10.0), in tests and with a virtual keyboard.
- **`adw_dialog_set_focus` on a dialog that is shown gives an entry the focus and not the text in it**, so that typing goes nowhere; `gtk_widget_grab_focus` gives it to the text. Before the dialog is shown
  either works. And if the widget with the focus becomes insensitive the focus is nowhere: no access key works until Tab is pressed.
- **Three responses stand below each other unless `prefer-wide-layout` is on** (since 1.6), however short their words, once they are wider than about 300 pixels together. In a window of 550 pixels what
  was above them then had to scroll.
- **Closing a window that has a dialog closes the dialog**, and not the window (`adw-dialog-host.c`, `close_request_cb`, connected before any handler of ours). For a job's question it was what Escape is, until §17. And while a dialog is open the
  application's keys do nothing: Ctrl+W and Ctrl+Q were pressed. Destroying the window takes the dialog with it; a handler still connected might take that for a response, so ours is disconnected first.
- **An `AdwWindow` asks for 360×200** unless `width-request` and `height-request` are set, resizable or not. With a height request of 1 one that is not resizable is as tall as its content. `deletable` off takes the close button out of the header bar.
- **GTK complains of libadwaita's own alert dialogs**: "Widget reports min height of 21 for width of 372, but overall min height of 25", or "Trying to measure GtkLabel…". It does so of one with a heading, a body and three responses, made in ten lines of Python. Nothing
  is wrong to see. `xtask verify` passes over it.
- **`GNotification` without a server**: GLib prints "unable to send notifications through org.freedesktop.Notifications", once, and that is all. With one, it asks for no capability itself, and sends the body as it is although a server with `body-markup` would read markup
  in it (`gfdonotificationbackend.c`, read in 2.86.0). An archive called `<b>x</b>.zip` may be shown as **x**.zip by such a server; GNOME Shell is reached by another backend, which takes plain text. Read, not run.
- **`gtk_application_inhibit` goes through the desktop portal** outside a sandbox too: `org.freedesktop.portal.Inhibit` was called with flags 5 and the reason, and the request closed by `uninhibit`. It returns a number even if the portal's backend then fails.
- **In a Flatpak** the bus proxy says of a name that the app may not talk to that nobody has it, so "no notification server" and "may not ask" look alike. The realiser goes by `/.flatpak-info`, as GLib does. Not run.
- **No window is active in a headless session without a keyboard**, so an extraction that ends there is always notified of, with a window or without.

## 11. Telling somebody that what they asked for was not done

As of 2026-12-26, libadwaita 1.10.0, GTK 4.24.1. What Diogenes makes of it: `refusals` in `plans/gnome/outline.txt`.

- "Error dialogs … often include just a single button to close the dialog", "should be avoided where possible", and a toast "can be a good alternative" for "simple non-critical errors". "Alert dialogs with a single button can have both escape and return
  bound to the same button." "Dialogs should always have a parent window" ([dialogs](https://gitlab.gnome.org/Teams/Design/hig-www/-/raw/main/source/patterns/feedback/dialogs.rst)). No word is given for the button.
- **Files** has one function for it, `show_dialog`: an `AdwAlertDialog` with one response, "_OK", put on the active window if the caller names none
  ([nautilus-ui-utilities.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-ui-utilities.c), read). Ours says "Close" and goes on no window that the gesture was not made in (0030).
- **A dialog presented without a parent does not keep the app.** libadwaita makes a window for it (`present_as_window` in
  [adw-dialog.c](https://gitlab.gnome.org/GNOME/libadwaita/-/raw/1.10.0/src/adw-dialog.c)) which is not the application's. Each needs a hold of its own until `closed`. Verified by experiment: `xtask verify gnome`, `refused-by-itself`.
- An alert of three paragraphs of five lines each is 547 pixels high; libadwaita puts what does not fit in a scrolled window. Three is therefore about as many as can be shown.

## 12. Files in a narrow window

As of 2026-12-26, Files 51.1, GTK 4.24, sway 1.12. By experiment: `nautilus --new-window` on a folder with one folder and three files with long names, in the list view, under `tools/headless-run --desktop gnome` with `--size`
1000x600, 460x600 and 360x600 (as an ordinary user of a user namespace, `unshare -U --map-user=1000`, since Files refuses to run as root).

- **All three columns stay at every width.** "Size" is 64 pixels wide and "Modified" 106 in each ("Today, 13:08"). The name has the rest: 492, then 242 and 142.
- A long name is cut in its middle, so that its ending can be read: "Quar… rd.txt" at 360 (`docs/milestones/m2/files-460.png`, `files-360.png`).
- What goes at 682sp and below is the sidebar and the buttons for the view, by an `AdwBreakpoint` (read: `nautilus-window.blp`, 50.5).

Not found out: whether the widths follow the cells on the screen or are the columns' own, and what a folder of a year ago does to "Modified".

To falsify: the same, and count the headers.

## 13. What a menu may hang on

As of 2026-12-26, GTK 4.24.1. **A `GtkPopoverMenu` whose parent is a `GtkScrolledWindow` cannot be gone through with the arrow keys.** Seen: in the menu of the list Up and Down left the first item where it was and moved the focus in the list
behind it, so "Extract To…" was out of their reach. Access keys and the pointer worked, and `verify` had used only those.

Read: `gtk_popover_menu_move_focus` passes the key to the root (`gtk_widget_real_move_focus`), which goes down through whatever has the focus, and `gtk_scrolled_window_focus` asks its one child and not its other children, of which the popover is
one. On an `AdwBin` around the list it works, down and round again. Files hangs its menu on its whole view, which is an `AdwBin` too.

To falsify: hang it on `GnomeCollectionAdapter::widget` again, and run `cargo xtask verify gnome` (`job-by-keyboard`, "the arrow keys in the list's menu").

## 14. A list that is gone into, narrowed, and pushed down

As of 2026-12-27, GTK 4.24.1, libadwaita 1.10.0. By experiment in the realiser's tests and in the staged app under `tools/headless-run`; what is read is named.

- **What comes above a list can be made up for in the same frame, and only from inside the layout.** A widget around the `GtkScrolledWindow` gives it its new height, sets the adjustment by as much as the height lost, and gives it the same
  height again: GTK lays it out twice in one frame. `set_value` before the layout is cut off at the old end of the list, and moves by another amount besides, because `GtkListBase` keeps its anchor as a share of the page (read: `gtk_list_base_adjustment_value_changed_cb`). After the layout it is a frame late.
  Held in every frame by `rows_stay_under_the_pointer_when_something_comes_above_them`, at the top, in the middle and at the end. GTK warns unless the child is measured before each `allocate`.
- **A model that changes its number of rows without a signal ends the process**, later and elsewhere: in `gtk_list_item_manager_model_selection_changed_cb`, which goes through as many rows as it was told of. How it came about here: a filter hid the folder that was shown, and a splice says nothing of what goes with its folder.
- **A list keeps its anchor in view while rows come before it.** One that nobody has touched so goes down with the row that was first when it got the focus. `scroll_to(0, FOCUS)` after each such splice holds it.
- **One `AdwBreakpoint` holds at a time**, the last added of those that could (libadwaita's documentation of `AdwBreakpoint`). Two parts of a window that wait for different widths cannot each have their own.
- **There is no path bar in GTK or libadwaita.** Files' is its own: buttons in a `GtkScrolledWindow` without a scroll bar, scrolled to its end, with its own style sheet (read: `nautilus-pathbar.c`, 51.1). At 360 pixels Files shows the last folders and cuts the first (`docs/milestones/m2/files-360.png`).
- **A widget with the role `navigation`** is a "filler" on the accessibility bus, and a `GtkScrolledWindow` is a "scroll pane" whatever role it is given.

To falsify: take `hold` out of `window.rs` and run `cargo xtask verify gnome --only notice`; or run the named tests.

## 15. Settings: `GSettings`, and a dialog for them

As of 2026-12-27, GLib 2.90.1, dconf 51.0, GTK 4.24.1, libadwaita 1.10.0. By experiment in `crates/diogenes-realise-gnome/src/{setting_storage,settings}.rs` and in the staged app; what is read is named.

- **What GLib could not write stays in its memory** in the file backend (`gkeyfilesettingsbackend.c`, 2.90.1: the value is put into the `GKeyFile` first, and the checksum of what *should* be in the file is kept). Whoever reads again finds it, and the next write that succeeds writes it. `g_settings_set_value` with the
  old value, or `g_settings_reset`, takes it out again, though that fails too. dconf forgets by itself.
- **`g_settings_reset` returns nothing.** `g_settings_set_value` with the default says whether the storage can be written.
- **The file backend says "not writable" of everything when its folder is gone or cannot be written.** `g_settings_is_writable` says no more, so an app calls a read-only home "set by the administrator". ~~There is no way to tell.~~
  **That was wrong** (found by the second reading of M3, 2026-12-27; 0045 amendment 49). An app that knows which backend it has can tell. Read, and not run:
  - The file backend is "not writable" if its folder lacks `access::can-write` or `access::can-execute`, *or* if the key is in the system's file `locks` ([gkeyfilesettingsbackend.c](https://github.com/GNOME/glib/blob/2.90.1/gio/gkeyfilesettingsbackend.c), 2.90.1: `g_keyfile_settings_backend_keyfile_writable`, `…_get_writable`).
    The first can be asked of the folder by GIO, and what is left is a lock.
  - dconf does not look at the person's folder at all: it is "not writable" for a lock, or for a profile without a database of the person's, which is an administrator's doing too ([dconf-engine.c](https://github.com/GNOME/dconf/blob/main/engine/dconf-engine.c), `dconf_engine_is_writable_internal`;
    [dconf-engine-source-user.c](https://github.com/GNOME/dconf/blob/main/engine/dconf-engine-source-user.c); `main`, not 51.0).

  To falsify: with the file backend, take the write permission from its folder, and in another run put the key into `locks`; ask the folder's two attributes in each.
- **It has no lock** (no `GMutex` in `gkeyfilesettingsbackend.c`), and `g_settings_backend_get_default` gives one object to the whole process. An app that writes on a thread of its own, while GTK or the app reads any `GSettings` on another, races inside a `GKeyFile`. It is the one in use inside a Flatpak. Two objects for one
  file see each other's writes through the file, as two processes do. dconf's has locks. **Read in the source (2.90.1), and no crash was brought about,** though this section says "by experiment" above. Our settings' thread has had an object of its own since M3.G.
- **It ignores that its file is deleted**, on purpose. A folder in the place of the file is a file with nothing in it.
- **`g_application_run` calls `g_settings_sync` when the loop has ended.** With a `dconf-service` that does not answer (stopped with `SIGSTOP`), a process lives on without a window for D-Bus's 25 seconds, whatever its own patience is. Every GTK app does. Seen in a backtrace. While the app runs its window goes on; only our thread waits.
- **dconf, by hand,** with a `file-db` for an administrator: a default of theirs is what `g_settings_get_default_value` gives; a lock makes `g_settings_is_writable` false; a number where a yes-or-no belongs is not told of, and their default holds. **Not seen:** a lock that comes while the app runs. dconf tells of it over the system bus, which
  the headless session does not have; the file backend's own notice stood in for it.
- **`GtkListBox` does not step over an insensitive row**: Up and Down go to the next *visible* row and stop there. A row behind a locked one could be reached by its access key alone, not by Tab either. Our dialog steps over it.
- **An insensitive widget loses the focus and nobody gets it.** If that was the focus of an `AdwDialog`, Escape no longer closes it.
- **`AdwDialog` gives the focus back to the widget that had it**, by a weak pointer (`adw-dialog-host.c`, `last_focus`). If that was a row of a `GtkColumnView` that has been arranged anew meanwhile, it is gone, and GTK gives the focus to the first button of the window: Return then opened a file dialog.
- **Files has one preferences dialog**, and moves it to the window in which it is asked for again (`nautilus-preferences-dialog.c`, `main`).
- **At 360 pixels an `AdwComboRow` with a subtitle has no room for its value**: "Show Its Files" is "Sho…". Files puts the value into the subtitle (`use-subtitle: true` on three rows of [nautilus-preferences-dialog.blp](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-preferences-dialog.blp)), and has no explanation there. **On `main`, and not in 51.1:** nothing in the whole source of 51.1 has it (searched on 2026-12-27; to falsify: `grep -rI use.subtitle` in the unpacked `nautilus-51.1.tar.gz`).
- **A group's description without a title is read before anything says of what it is** (looked at, at 890 and at 360 pixels). In Files each group with a description has a title.
- **`use-subtitle` fills the subtitle only when another item is chosen** (libadwaita 1.10.0, `adw-combo-row.c`: `selection_item_changed` writes it, `adw_combo_row_set_use_subtitle` does not). A row that is told to after it has its model, or has shown another subtitle meanwhile, has none until somebody chooses. Set it yourself, by experiment in `crates/diogenes-realise-gnome/src/settings.rs`.
- **An `AdwBanner` has three lines** and cuts off the rest (seen at 360 pixels, 1.10.0). What matters comes first.
- **`Atspi.Action.get_action_name` fails for an insensitive label of GTK's**, which counts its actions and then has none.

To falsify: the tests in the two files; `cargo xtask verify gnome --only settings`.

## 16. A pane of facts beside a list

As of 2026-12-27, libadwaita 1.10.0, GTK 4.24.1. By experiment in `crates/diogenes-realise-gnome/src/facts.rs`; what is read is named.

- **An `AdwOverlaySplitView` shows its sidebar by itself when there is room again**, also one that somebody had put away, and hides it when there is not (`adw_overlay_split_view_set_collapsed`, 1.10.0). `pin-sidebar` turns off both. Whoever wants "goes with the room, comes back only if it was wanted" has to keep that wish.
- **While it is collapsed, Escape and a click beside the sidebar close it**, and the keyboard goes into it and back out by itself (`adw-overlay-split-view.c`).
- **Files' sidebar is each window's own,** and nothing is remembered of it (`action_toggle_sidebar` in `nautilus-window.c`, `main`; F9).
- **A `GAction` with a boolean state is a "check menu item"** on the accessibility bus, and a menu with one has all its words moved to the right.
- **The style class `property`** has the name small and the value large, as in Files' properties. `subtitle-selectable` makes the value reachable by Tab.

To falsify: `cargo xtask verify gnome --only facts`, and `in_a_narrow_window_a_pane_goes_and_comes_back_with_the_room`.

## 17. The end of a job: toasts, a popover that is used twice, and a window that closes

As of 2026-12-27, libadwaita 1.10.0, GTK 4.24.1. By experiment in `crates/diogenes-realise-gnome/src/job/`, in a file that has gone since (0049), and in the staged app under `tools/headless-run`; what is read is named.

- **A handler of ours for `close-request` comes too late when a dialog is open**: `AdwDialogHost` connects its own when the window is made, closes the dialog and stops the signal (`close_request_cb`). `g_signal_add_emission_hook` is called before all handlers. A dialog that is closed in the hook is no longer counted
  (`adw_dialog_force_close` takes it off the host's list at once, though it still fades), so the same request then reaches the window. No binding in `glib` 0.22: it takes some `unsafe`. Nothing of ours does it any more: section 18 has a way without.
- **A `GtkPopover` does not get the keyboard each time that it opens.** It asks whether one of its widgets is the "focus child" (`gtk_popover_show`), and that stays so if the widget was taken out while it had the focus, as the row is that somebody closes. And it chooses by position, which a row that has come while the popover was closed does not
  have: then the last row has the keyboard, and Return presses its "Close". Giving it to the first row in an idle callback after `map` mends both.
- **A popover that is made narrower than it wants to be does not become taller.** Its labels wrap into more lines, and the last are below its edge. What is in one has to fit the narrowest screen by itself.
- **`adw_dialog_set_focus` with a `GtkListView`** gives the focus to the list and to none of its rows, since there are none before it is laid out, and then no arrow key does anything. `grab_focus` a frame later leaves it as it is; `scroll_to(0, FOCUS)` gives it to the row.
- **A dialog over a window that cannot be resized is a window of its own**, modal over it (`adw_dialog_present`). It does not keep the app.
- **Toasts wait for each other**, five seconds each, in the order in which they came. The title of one is a single line, cut off at its end if there is no room.
- **After a popover closes, its button has the keyboard**; after a dialog that was opened from the popover closes, too.
- **`GtkFileLauncher`** on a folder starts whatever is set for `inode/directory`. Seen with a stand-in, that wrote down the folder it was given; with none, or a folder that is not there, it gives an error and shows nothing.

To falsify: `cargo xtask verify gnome --only job-`, `a_popover_has_the_keyboard_each_time_that_it_opens`, and `the_first_row_has_the_keyboard_when_the_report_opens`.

## 18. A window that is told to close while a dialog is over it

As of 2026-12-27, libadwaita 1.10.0, GTK 4.24.1, GLib 2.90.1, Files 51.1, sway 1.12; for motion 37. By experiment in sessions of `tools/headless-run`: our staged app, Files (as an ordinary user, section 12), and a sketch of 60 lines in Python with GTK's own introspection. What is read is named.

- **Under an `AdwDialog` a window cannot be closed from inside.** A click on its × does nothing, nor do Ctrl+W and Ctrl+Q. Seen in our app with a job's question open; without one the same click closes the window. What arrives is a request from the compositor (sway's `kill`; on GNOME, by source, Alt+F4 and the × in the overview), and `win.close` over the bus.
- **libadwaita gives that request to the dialog**, and has since `AdwDialog` came: `close_request_cb` of [adw-dialog-host.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-dialog-host.c) is the same in 1.5.0, 1.7.0, 1.10.0 and `main` (read). There is no property against it. With `can-close` false the dialog stays, says `close-attempt`, and the request
  is stopped all the same. The documentation of `AdwAlertDialog::response` names it: "by pressing Escape or with a system action".
- **A window's close can be told from Escape without an emission hook.** The dialog answers while the window's `close-request` is still being emitted, and `g_signal_get_invocation_hint(window)` gives that signal; for a dialog that closes of itself it gives nothing. So for `response` and for `close-attempt`. No safe binding in `glib` 0.22.
- **A modal window over another keeps that from closing.** GTK drops the compositor's request for a window of a group in which another has the grab ([gtkmain.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkmain.c), `GDK_DELETE`). `gtk_window_close` in the program goes through all the same. An `AdwAlertDialog` presented without a parent, whose root is then made
  transient for the window, does likewise if it is modal; if it is not, the window goes and the dialog stays.
- **Files has both.** Its question about a taken name is a modal `AdwWindow`: the request does nothing, window, question and copy stay. Its errors are an `AdwAlertDialog` in the window: the request closes the dialog, the copy is stopped, and the window stays; of three files, one of which could not be read, none was copied. Read: File Roller ignores the request while it is busy
  (`fr_window_close`).
- **GNOME Shell's overview closes a window's attached dialogs first, and then the window** ([windowPreview.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/windowPreview.js), `_deleteAll`, `main`; read). An `AdwDialog` is no window, so there it gets the window's one request.
- **On KDE a click on the × does nothing either** while a job's question is open: `QDialog::open()` blocks the window, and Qt refuses (`QGuiApplicationPrivate::processCloseEvent`; seen in our staged app under KWin). `file_close` over the bus closes the window, and the question stands by itself.

- **`can-close = false` tells a close from Escape without hint or hook** (0049; built in `crates/diogenes-realise-gnome/src/prompt/alert.rs`). Then libadwaita answers nothing by itself: a request to close the window is `close-attempt` alone, a button is `close-attempt` and right after it `response`, and Escape is whatever the app makes of the key. What is
  answered has to be followed by `adw_dialog_force_close`, which emits `response` once more, with `close-response`.
- **Escape has to be caught in the bubble phase**, on the dialog's child. In the capture phase it comes before the text of an entry, and so before an input method that is composing there. By experiment with a controller on the `GtkText` that takes the key: `escape_belongs_to_what_takes_it_in_an_entry` fails in the capture phase.
- **Files asks without its window**, too: its operations have the window by a weak pointer (`nautilus-file-operations.c`, 51.1, read), and one whose window has gone during a copy puts its question alone (run for 0049's brief for).
- **`gtk_widget_error_bell` reaches nobody under sway 1.12**: of its Wayland globals none is about a bell (`WAYLAND_DEBUG=1`, no line with "bell").

Not known: what Mutter and GNOME Shell do in practice, none of it was run; whether the bell is heard there; Alt+F4 on KDE (the headless session has nobody who listens for it).

To falsify: extract onto a name that is taken; then `tools/headless-run --attach … -- python3 tools/headless/pointer.py click:…` on the ×, `keyboard.py Ctrl+w`, and `swaymsg '[title="…"] kill'`. In Files: copy a folder's files over others of the same names; and with one of them at mode 000.

## 19. Told to quit from outside, and the end of the session

As of 2026-12-27; `main` branches of GNOME Shell, GTK, GLib, gnome-session and Files. For motion 41. **All read, nothing run.**

- **"Quit" in the dash and the overview is `app.quit`.** `shell_app_request_quit` activates that action on the bus if the app exports it without a parameter, and otherwise closes each window ([shell-app.c](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/src/shell-app.c#L1243);
  called from [appMenu.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/appMenu.js)). So a quit "over the bus" may be a person's, and nothing in it says so.
- **The list of background apps** in the quick settings activates `quit` too. If that call fails it runs `flatpak kill`; if it succeeds and the app stays, a spinner stops after a while and nothing else happens
  ([backgroundApps.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/status/backgroundApps.js)).
- **Files lets go of the application at an operation's `finished`**, whether somebody has seen the end or not (`release_application` in
  [nautilus-progress-persistence-handler.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-progress-persistence-handler.c)). Its Quit: section 9.2.
- **The Shell keeps an app's `GNotification`s itself** and saves them (`GtkNotificationDaemon._saveNotifications`,
  [notificationDaemon.js](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/js/ui/notificationDaemon.js)): they outlive the app. They are loaded again as already acknowledged, so without a banner.
- **At the end of a session GTK quits by itself.** When the portal's `session-state` is `Ending`, `gtkapplication-dbus.c` calls `g_application_quit`, which ignores every hold. At `Query End` the signal `query-end` is emitted, and an answer is due within a second
  ([gtkapplication-dbus.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkapplication-dbus.c#L136),
  [the portal's interface](https://github.com/flatpak/xdg-desktop-portal/blob/main/data/org.freedesktop.portal.Inhibit.xml)). gnome-session gives its clients one second to answer and ten to end ([gsm-manager.c](https://gitlab.gnome.org/GNOME/gnome-session/-/blob/main/gnome-session/gsm-manager.c)).
- **`gtk_application_inhibit`** is for "an operation that should not be interrupted", and "Applications should not expect that they will always be able to block the action" ([gtkapplication.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkapplication.c#L1067)).

To falsify: in a GNOME session, extract with the window closed, choose "Quit" in the dash while it runs and once more when it has failed, and look at the message list and at `busctl --user`.

## 20. What a search covers and shows, in Files and in Archive Manager

As of 2026-12-27; Files 51.2, Archive Manager 44.8, the guidelines as published. For motion 55. **All read, nothing run.**

- **The guidelines want a global search:** "return results from all views, as opposed to just returning results from the current view" ([search](https://developer.gnome.org/hig/patterns/nav/search.html)).
- **Files searches from the folder one is in**, compares the display *name* and not the path ([nautilus-search-engine-simple.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-search-engine-simple.c#L75)), and shows what it finds in one list with the folder under each name (`get_path_text` in [nautilus-name-cell.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-name-cell.c#L46)).
  With nothing found it says "No matches in “%s”" and offers "Search Everywhere" (`nautilus_files_view_update_status_overlay`); Ctrl+Shift+F is the same from the start.
- **Archive Manager searches the whole archive**, compares the name without regard to case, and never shows a folder (`file_data_respects_filter`, [fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c#L1187)). It adds the column of the path for as long.
- So in neither is there a folder that holds only what was found.

To falsify: a folder with `docs/a.txt` and `docs/deep/b.txt`, and a ZIP of it; type "b.txt" in each app, then "docs"; then go into `docs` and type the name of a file above it.

## 21. How Files and Archive Manager say that an operation failed

As of 2026-12-27; Files 51.2, Archive Manager 44.8, libadwaita 1.10.0. For motion 56. **All read, nothing run.**

- **Both put a dialog over the window.** Files: `extract_job_on_error` and the errors of copying go through `show_skip_dialog` to an `AdwAlertDialog` with the reason as its body, and with "Cancel" alone if there is one thing only ([nautilus-file-operations.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-file-operations.c#L7742)).
  Archive Manager: `_handle_archive_operation_error` ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/blob/44.8/src/fr-window.c#L2676)), "An error occurred while extracting files.", with details.
- **Files' dialog of a long operation does not take a press at once** (`delay_interactivity` in `run_dialog`): it may come while somebody types.
- **Files marks its button for operations** when one that was not quick has ended and the popover is closed (`add_operations_button_attention_style`, [nautilus-progress-indicator.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-progress-indicator.c#L196)).
- **A toast lasts five seconds** by default, and until it is dismissed with `timeout` 0; `ADW_TOAST_PRIORITY_HIGH` shows it at once, before others ([adw-toast.c](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/adw-toast.c)). Files uses the high priority for all of its own.

To falsify: in each app, open a folder or an archive, take away the right to write in the destination, extract, and look.

## 22. Run on 2026-12-27: what Files and Archive Manager do in a search, and with a sorted column that is hidden

As of 2026-12-27. Files **51.1** and Archive Manager **44.7** (`--version`), GTK 4.24.1, libadwaita 1.10.0, from the nixpkgs that `flake.lock` names. Sections 20 and 21 read the sources of 51.2 and 44.8; those were not in it and were not built. For motions 55 and 59.
**Everything in this section was seen running**, under `tools/headless-run --desktop gnome`, unless it says otherwise. No indexer was running (`localsearch`), so Files searched by itself. Captures are in `docs/research/captures/`.

**Files does not start as root:** "Running as root is not supported", exit status 95. The whole session, `headless-run` and every `--attach` with it, was run under `unshare --user --map-user=1000 --map-group=1000`, which is enough.

### A search

A folder `three` with `docs/a.txt`, `docs/deep/b.txt` and `other/c.txt`; the same as a ZIP for Archive Manager. Ctrl+F and the text.

| | Files | Archive Manager |
|---|---|---|
| "b.txt" from the top | one row, `b.txt`, and under the name in small letters "docs/deep/": the way *from the folder that is searched* (`files-search-from-the-parent.png`). No folder on the way | one row, `b.txt`, with one more column at the end, "Location": "/docs/deep". At the window's first width, 600, that column is out of view to the right |
| "b.txt" from inside `other` | "No Results Found", "No matches in “other”", and a blue button "Search Everywhere" (`files-search-finds-nothing-here.png`) | the same row as from the top: it searches the whole archive (`files-archive-manager-search.png`) |
| "docs" from the top | the folder `docs` alone, "containing 2 items"; not the files in it (`files-search-for-a-folder.png`). So names are compared, and a found folder is the whole one | an empty list and not a word: folders are not found, and paths are not compared |

- **"Search Everywhere"** goes to a search without a path bar. Here it found nothing either, since the folder was in none of the places it looks in: "No Results Found", "More locations can be added to search in the settings", and a button "Search Settings" (`files-search-everywhere-finds-nothing.png`).
- Files selects the first result by itself.
- While Archive Manager searches, its bar with the location is gone.

### The column that is sorted by is hidden

Files, list view (Ctrl+1), six files whose orders by name, size and date differ. A click on "Size" (smallest first), then the view menu, "Visible Columns…", "Size" switched off, Escape.

- **The order stays**, smallest first. The header has "Name" and "Modified", and **no arrow on either** (`files-sorted-column-hidden.png`).
- **The view menu has all six orders** (A-Z, Z-A, Last Modified, First Modified, Size, Type), whatever columns are there. "Type" is among them though its column is not shown by default.
- **After that click no order in the menu is chosen** (`files-sorted-column-hidden-menu.png`), because the menu's "Size" is largest first and has no item for the other way. That has nothing to do with the hiding: with the column shown and sorted smallest first, none is chosen either. So Files can be in a state where neither header nor menu says what the order is.
- **"Size" can be chosen in the menu while its column is hidden:** largest first, and then "Size" is marked (`files-sort-by-a-hidden-column.png`).
- Shown again, the column is in its old place, with its arrow, and the order is what it was (`files-sorted-column-back.png`).

Not tried: whether the order outlives the window, and the same with "Modified".

*To falsify:* the steps above.

## 23. Run on 2026-12-31: what Files says after an extraction that was cancelled

Files **51.1** (`--version`), `tools/headless-run --desktop gnome` in a user namespace as in section 22. For motion 67. A ZIP of 240,000 files of 200 bytes in 400 folders; "Extract" in the context menu, the button at the bottom of the sidebar, and the ✕ in its popover after some three seconds.

- **The row in the popover says "Cancelled"** in the place of its details, under the heading that it had, "Extracting “more.zip”", with the bar where it stood (`files-cancelled-extraction.png`). The sidebar's button has a ✕ in place of its pie. Both were still there about two seconds later.
- **96,288 files were left,** all whole, in the new folder `more`. Nothing says so. No toast came.
- **Ctrl+Z offers to take them away:** "Permanently Delete “more”?", with "Delete" (`files-undo-of-a-cancelled-extraction.png`). The undo of an extraction is set up whether or not it was cancelled.

*Read:* `on_canceled` in [nautilus-progress-info.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-progress-info.c#L381) (`set_details (info, _("Cancelled"))`); the end of `extract_task_thread_func` in [nautilus-file-operations.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-file-operations.c#L8127) for the undo. An extraction that *fails* deletes what it has made (`extract_job_on_error`); one that is cancelled does not.

**Archive Manager 44.8, read and not run:** a cancelled operation is `FR_ERROR_STOPPED`, for which `_handle_archive_operation_error` has "nothing" ([fr-window.c](https://github.com/GNOME/file-roller/blob/44.8/src/fr-window.c#L2723)). Its loop over the entries stops and deletes nothing ([fr-archive-libarchive.c](https://github.com/GNOME/file-roller/blob/44.8/src/fr-archive-libarchive.c#L816)). A try to run it with 44.7 failed: the window had gone, and whether that was our session or the app was not found out.

**The guidelines** say of cancelling only that a progress bar may have a button for it ([progress bars](https://developer.gnome.org/hig/patterns/feedback/progress-bars.html)). Toasts "can be used to show messages and actions in the context of using an app. Typically they are shown in response to a user action" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)).

*To falsify:* the steps above.

## 24. What the mends after the review of M3 found out about GTK

As of 2026-12-31; GTK 4.24.1, libadwaita 1.10.0, Files 51.1, Archive Manager 44.8. **Seen running** in our app under `tools/headless-run --desktop gnome` where it says so, else read.

### Letters typed into a list that opens a search

`GtkSearchBar` with a key capture widget gives its entry the first letter, and the keyboard. **The letters after it are lost until the next picture has been drawn** (seen). Over 100,000 entries that picture takes 150 to 250 ms.

- What is in the bar is in a `GtkRevealer`, which shows its child from the first step of its animation on (`gtk_revealer_set_position`), so it is neither realized nor mapped before.
- A key goes down from the window to whatever has the focus, and *stops as handled* at the first widget that is not realized (`handled_event |= !_gtk_widget_get_realized`, `gtk_propagate_event_internal` in [gtkmain.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkmain.c)). Seen, with a controller on each widget on the way: the revealer is the last that hears of it.
- To realize the entry is not enough. On the way up a widget that is not mapped is passed over (`gtk_widget_event` in [gtkwidget.c](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkwidget.c)), and the letters are lost all the same (seen: 6 of 24 starts).
- So it is GTK's, in every app, and in proportion to how long the next picture takes. That Files has it was not tried.
- `gtk_event_controller_key_forward` is deprecated since 4.24. An input context of one's own does without it (`take_letters_until_it_is_drawn` in `crates/diogenes-realise-gnome/src/search.rs`).

| Four letters into the first search of a window | before | after |
|---|---|---|
| 100,000 entries, 30 ms from letter to letter, release build | lost in 7 of 32 starts | in none of 20 |
| the same with 80 ms, release and debug build | in 2 of 14 | not measured |
| a small archive, all at once, release build | in 5 of 5 | in none of 8 |

What is no letter (Backspace, an arrow) is still lost in that quarter of a second.

*To falsify:* `python3 tools/headless/keyboard.py at-once:draftz` in a new window. `xtask verify gnome` does it.

### A dialog that has a window of its own

- **`adw_dialog_force_close` does not emit `closed` for it** (seen: an app that was told to quit ran on, with nothing on the screen). Whoever lets go of a hold in `closed` has to do it by himself.
- **It comes up behind a window that was presented just before it** and is drawn later (seen): an alert is small, and a window with a list is not. We present it after the second tick of that window's frame clock, or after a second.

### Files that have no path

- A `GFile` of a server that is not mounted as a folder has no path: `g_file_get_path` gives NULL. GApplication hands it to `open` like any other, and the portal's file chooser may answer with it. GTK's own dialog, which there is without a portal, offers nothing of the kind, so `verify` brings a file chooser that answers by itself (`xtask/src/verify/file-chooser.py`).
- Not tried: a share that GVfs has mounted, in a real session.

### Smaller things

- **Tab in a list:** `GtkColumnView` goes from row to row unless `tab-behavior` is `item`, and Files sets that for its list, its grid and its sidebar (`gtk_column_view_set_tab_behavior` in [nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-list-view.c)).
- **Escape in a search:** `GtkSearchBar` hears it in its entry alone. Files and Archive Manager end a search by it from anywhere in the window.
- **An item that opens a submenu is always sensitive, unless it has an action;** then it is as sensitive as that, and nothing else becomes of the action (`gtk_menu_tracker_item_new`, `gtk_menu_section_box_insert_func`; seen).

## 25. A job that failed, told while somebody types

As of 2026-12-31. GTK 4.24.1, libadwaita 1.10.0, headless. The two apps were read on 2026-12-27 and not run.

### What GNOME's own apps do when a long job fails

- **Disks** closes its dialog as the copying begins and shows the job in its window. A failure, whenever it comes, is an `AdwAlertDialog` over that window: `on_create_disk_image_job_completed` calls `gdu_utils_show_error` ([gdu-create-disk-image-dialog.c](https://gitlab.gnome.org/GNOME/gnome-disk-utility/-/blob/main/src/disks/gdu-create-disk-image-dialog.c), `gduutils.c`, at `18547fba`).
- **Pika Backup** has an `AdwAlertDialog` if its window has the focus and is visible, and else a notification: `Message::show_transient_for`, "Only display as dialog if focus and visible" (`src/error.rs`, at `0f48289e`, [repository](https://gitlab.gnome.org/World/pika-backup)).
- Files and Archive Manager are in section 21. Papers and Disk Usage Analyzer have toasts; Papers' has 20 s and "View Details", which opens an alert.
- The guidelines say of dialogs that they "should be avoided where possible" ([dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html)), and of toasts that they are "always transient" ([toasts](https://developer.gnome.org/hig/patterns/feedback/toasts.html)).

### Where the keyboard is when an alert comes in mid-word

- **An alert whose only response is disabled as it opens** has the focus on its text, a `GtkScrolledWindow`, and keeps it there when the response is enabled. Letters, Space and Return then do nothing, and Escape closes it. Seen with real keys in our app (`cargo xtask verify gnome`, `job-fails`), and before that in a sketch, with a default response and without one.
- **An alert whose response is enabled** has the focus on that button, so that a Space or Return meant for something else presses it.
- **When a dialog closes,** libadwaita does three things one after the other and in one call: it gives the focus back to the widget that had it, it changes `visible-dialog`, and it emits `closed` (`adw-dialog-host.c`, `adw-dialog.c`, 1.10.0). So in `closed` the focus is back already.
- **A `GtkText` that is given the focus so has all of its text selected,** and the next letter replaces it. To go on where somebody was, an app has to put the cursor back in `closed`; ours does (`go_on_typing` in `crates/diogenes-realise-gnome/src/search.rs`).
- **`can-close` holds for Escape and `adw_dialog_close`,** and not for `adw_dialog_force_close`, so a quit need not wait for the first second.

To falsify: show an `AdwAlertDialog` from a timer while typing into a `GtkSearchEntry`, with its response disabled for a second and without that, and type on.

**Not looked at:** what a screen reader says of an alert that comes in mid-word, and whether a real GNOME Shell shows an app's notification while another window of that app is active.

## 26. A search in one list with two headings

As of 2026-12-31. GTK 4.24.1, libadwaita 1.10.0, headless (sway, software rendering). The source was read and the behaviour seen in our app, unless it says otherwise.

### Sections of a list

- **A list model says where its parts begin, by `GtkSectionModel`,** and a `GtkColumnView` asks only while it has a `header-factory`. Without that a list in one piece has no heading; with it, it has one.
- **What a change has to cover.** Of `sections-changed` GTK says that it "must cover all positions that used to be a section start or that are now a section start" ([GtkSectionModel](https://docs.gtk.org/gtk4/method.SectionModel.sections_changed.html)). The same is true of `items-changed`: `gtk_list_item_manager_model_items_changed_cb` looks at the headings around the rows that it was told of and at no others.
  GTK recommends the larger range in `items-changed` over a second signal.
  Of the rows that stay only the one right after the splice can come to begin a part, or stop. Our model then says one row more. `whatever_is_typed_while_a_listing_arrives_gtk_has_the_parts_right` in `tests/found.rs` holds it.
- **`scroll_to` hides the heading of the row it goes to.** It puts the *row* at the edge, and the list is scrolled by the heading's height (`gtk_list_base_scroll_to_item`, `gtk_list_base_set_anchor`). The first heading has no other way to be seen than scrolling up by hand. How high it is nobody knows before the layout.
  Ours holds the adjustment at 0 until the list has been laid out, and then has it emit `value-changed`, from which GTK takes the row that stays where it is.
- **When the list becomes higher or lower,** GTK keeps the row at the same *part* of the height (`anchor_align_along`). Under a heading that is not 0, and a window 20 pixels lower pushes 6 pixels of the heading out (seen). With value 0 again *and* `value-changed` emitted it stays.
- **A `GtkColumnView` has another adjustment once it is in a `GtkScrolledWindow`.** Whoever listens to the one before hears nothing more.
- **A heading is as wide as the list and not as the window.** Where the columns do not fit, at 360 pixels, a long one is cut in its middle beyond the edge, and scrolled to with the columns.
- **To a screen reader a heading is a `row header`** between the rows, with its text for a name (seen in the AT-SPI dump).

To falsify: type "txt" in a folder of an archive that has one more elsewhere, `cargo xtask verify gnome`, `list-in-folders/from-everywhere.png`; and take `with_the_border` out of `collection/adapter.rs` and run `tests/found.rs`.

### What it costs

Release build, 4-vCPU sandbox without a GPU, the entries in folders of 1000, one of which one is in. Three runs of

```sh
nix develop -c cargo build --release -p diogenes-realise-gnome --example gnome_collection_at_scale
tools/headless-run --desktop gnome -- target/release/examples/gnome_collection_at_scale --rows 1000000 --search
```

"Waits" is from the letter to the turn that has the rows, while the interface goes on; "held" is that turn; "painted" is from its start.

| Typed | Rows | Waits | Held | Painted |
|---|---|---|---|---|
| "s", the first letter | 10⁶, 1000 of them near | 257–282 ms | 80–90 ms, once 120 | 163–206 ms |
| "so", "som", "some": the same rows | 10⁶ | 82–91 ms | 0.2–0.3 ms | 7–17 ms |
| "some file 00000", of 10,000 rows | 100, all near | 65–71 ms | 14–16 ms | 18–20 ms |
| "folder", after "e" | 1000, none near | 59–65 ms | 82–87 ms | 143–152 ms |
| "", out of the search | the folder's 1000 | 61 ms | 87 ms | 157 ms |

- **The same machine takes 83–95 ms for `Rebuilt`** in the commit before the search was built, and 91–100 ms with it (`--measure`, three runs each, by turns). Section 8 has 75–82 ms, of 2026-12-25. So a search holds the interface as long as a list that is rebuilt, and the second line in each cell, which is there and hidden without a search, costs little that can be told from the noise.
- At 10⁵ entries the first letter waits 25 ms and the others 5 to 11; the interface is held as long as at 10⁶.
- "folder" was held for 109–115 ms while GTK was told of it in one signal, 10⁶ rows less and 1000 others.

### What a screen reader is given

The motion's archive, in `docs`, "txt" typed; `tools/headless-run --a11y-dump`, abridged:

```
row header "In “docs”"
table row "a.txt" desc='docs/'
table row "b.txt" desc='docs/deep/'
row header "Elsewhere in “motion.zip”"
table row "c.txt" desc='other/'
table row "readme.txt" desc='motion.zip'
```

**Not looked at:** what Orca makes of that, by ear; and anything in a real GNOME Shell.

## 27. Run on 2027-01-01: a column view that is sorted by code keeps the arrow of the last title

As of 2027-01-01, GTK 4.24.1. **`gtk_column_view_sort_by_column` with another column leaves the arrow of the one before, so two titles have one.** Every menu that sorts a list meets it.

- *Read,* in [`gtk_column_view_sorter_set_column`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.24.1/gtk/gtkcolumnviewsorter.c#L367): it takes all columns out of the sorter and has the new one's title look again, and no other. A click goes through `gtk_column_view_sorter_add_column`, which says "notify the previous first column to stop drawing an arrow" and does it.
- **The way round is Files':** `sort_by_column (NULL, …)` first. That is `gtk_column_view_sorter_clear`, which tells the column that it takes out. It makes the view's sorter say `changed` once more, with no column, so whoever listens for clicks has to know that it was not one.
- GTK's issue about it, [4696](https://gitlab.gnome.org/GNOME/gtk/-/issues/4696), by Files' own developers, has been closed since October 2022; the documentation says now that the function "should be used to set up the initial sorting", and the arrow stays as it did.
- **The title of a column that is put away is still there, and hidden,** with its arrow. Whoever counts arrows in the tree of widgets has to leave out what is not visible. The accessibility tree has only the titles that are shown.
- **No title says to a screen reader that the list is sorted by it.** What draws the arrow is a `panel` without a name in the accessibility tree, on every title, sorted by or not. What does say it is the menu: its item is `checked`, without a name but with its keys.
- **One radio item is a `radio menu item` there, and another a `menu item`.** In "Sort" the two directions are the first, and the columns, whose items go when their action is disabled (`hidden-when`), the second. Both look alike, and both are `checked` where they are marked. Why was not looked for.

*To falsify:* `one_title_has_an_arrow_whoever_has_sorted` in `crates/diogenes-realise-gnome/tests/adapter.rs`, without the first of the two calls in `show_sort`; or in the app, F10, T, S on an archive, and look at the header.

## 28. Run on 2027-01-01: the first find, in Files and in GTK

As of 2027-01-01. Files **51.1**, GTK 4.24.1, from the nixpkgs that `flake.lock` names. For motion 72, by the judge, and again by M3.AQ. Files as in section 22: under `unshare`, by keys, and read from the accessibility tree.

### What Files does

| Keys | Seen in Files |
|---|---|
| `bina`, `binb`, `binc.txt`; `binc` selected, Ctrl+F, "b" | `bina` selected |
| Down, Down, to `binb`; Ctrl+F, "i" | `bina` again: **what somebody chose does not outlive another letter** |
| Ctrl+F, "bb", Ctrl+Alt+O | nothing, and the search stays. After Down the same keys go to the folder |
| `data` and `docs`; "d", and then "ocs" and Return at once | **it goes into `data`:** Return acts on what the letter before had found |
| "b", and then Shift+click on the third; "bin", and then Ctrl+click on the third | the first three; the first and the third |

So a selection of a person's holds within one query and not from one to the next. Ours is the same but for the two in the middle (0073).

### What GTK does

- **`scroll_to` with `SELECT` sets the row from which Shift+click extends, also if the model refuses the selection.** `gtk_list_base_select_item` asks the model and then sets its own tracker, whatever the answer. So a model that takes no edits for a moment gets the anchor and keeps its selection.
- **`scroll_to` with `FOCUS` scrolls in any case.** A `GtkScrollInfo` with `enable-vertical` off does not help: `gtk_list_base_compute_scroll_align` puts a row out of sight at the edge. The place for the arrow keys cannot be moved unseen.
- **`gtk_widget_get_focus_child` may be empty on the way to the widget that has the keyboard.** In the app, after Return in the search entry, `GtkWindow:focus` was a row of the `GtkColumnView`, and the view's `focus-child` was there right after `grab_focus` and NULL some 300 ms later. Why was not found, and a bare `GtkWindow` with the same parts does not do it. Whoever wants to know which row has the keyboard asks the window first.
- **A key whose action is disabled is dropped,** and an action that is enabled in the next turn of the main loop comes too late for a key that is typed at once.

*To falsify:* the steps in the first table. For GTK: `cargo test -p diogenes-realise-gnome --test found` in a headless session, and `verify gnome`, `list-in-folders`. For `focus-child` there is only the app: an archive whose listing is stopped and let go (SIGSTOP and SIGCONT to `diogenes-job`), a search, Return, and then the rest of the listing.

### What it costs

Nothing that is typed. Section 26's measurement in the commit before and with M3.AQ, by turns, four runs each, on 2027-01-01. "Waits", "held" and "painted" are as there; the machine was some 15 % slower than it was then.

| Typed, over 10⁶ entries | Waits, before | with it | Held, before | with it | Painted, before | with it |
|---|---|---|---|---|---|---|
| "s", the first letter | 291–305 ms | 291–310 ms | 91–99 ms | 93–107 ms | 183–200 ms | 187–196 ms |
| "so", "som", "some" | 103–115 ms | 86–103 ms | 0.3 ms | 0.3 ms | 6–17 ms | 4–17 ms |
| "some file 00000" | 78–88 ms | 69–77 ms | 15–17 ms | 15–17 ms | 19–22 ms | 20–22 ms |
| "e", with a million rows selected before | 121–125 ms | 113–127 ms | 0.4 ms | 2.2–3.5 ms | 4–5 ms | 10–15 ms |
| "", out of the search, after that | 61–69 ms | 23–25 ms | 91–110 ms | 95–118 ms | 166–198 ms | 171–208 ms |

The last two come after Ctrl+A. The next text now lets go of a million rows, and there is one to carry over on the way out where there were a million; that is the likely reason for the 40 ms, and was not looked into.

## 29. Run on 2027-01-01: a window stays active after a popover, without a keyboard

GTK 4.24.1 on sway, in a session without a keyboard. `gtk_window_is_active` was false until `GtkPopover` was opened over the window by its button's accessible action, and true from then on: also after it was closed by the same action, and while sway showed another workspace. A keyboard that came and went ended it.
Seen by what the app does, a toast and no notification; GTK's source was not read. It probably matters to nobody who has a keyboard. *For a run that wants no window in front:* let `tools/headless/keyboard.py` press Escape before the end (`job-is-cancelled-and-no-window-is-in-front` in `verify`).

## 30. Run on 2027-01-02: the keyboard goes to the header bar when a breakpoint is crossed

As of libadwaita 1.10.0 and GTK 4.24.1, `tools/headless-run --desktop gnome`. It began with "Home, then Return, straight after opening at 360 pixels, opened 'Extract All'", which two runs of M3.AF had seen. **It is neither the opening nor Home nor 360 pixels.** A window that is 360 wide from the start has the keyboard in its list, whenever the keys come: 12 of 12, from 0.3 to 3 seconds after the start. But a window that is made narrower or wider *over one of its breakpoints* loses it, every time: 16 of 16 in each of two archives, at 360, 400 and 600 pixels, from 890. Home does nothing on a button, and Return presses it.

**Where it goes, seen by `GtkWindow:focus-widget`:** from the row of the list to nothing, then to "Open", then to "Extract All", the second button of the header bar. And likewise on the way back.

**Why: a fault of libadwaita's.** When another breakpoint holds, `adw_breakpoint_bin_size_allocate` remembers the widget with the keyboard in `last_focus` and hides the content for one frame, to give the keyboard back in the next (`breakpoint_changed_tick_cb`). But between the two GTK sees that the widget with the keyboard is gone, and at the end of the same frame (`maybe_unset_focus_and_default` in `gtkwindow.c`) goes to its parents with `grab_focus`, and then into the window with `child_focus` (TAB_FORWARD). The bin answers each by noting it in `delayed_focus` **and by clearing `last_focus`**. In the next frame there is nothing to give back; what it noted is done, and the keyboard goes one step into the window for each.

**Without us:** a window of 60 lines in Python, `AdwApplicationWindow` with two buttons in its header bar, a third one or a `GtkEntry` as its content, and one `AdwBreakpoint` at 700sp. The keyboard goes from the third, or out of the entry, to the second button when the window goes from 800 to 500 pixels, stays there from 500 to 450, and goes there again from 450 to 800. So whoever types while a window is snapped to half of the screen types into a button. Not reported to anybody.

**What our app could do, and does not do yet:** when a condition of `GnomeWindowWidth` changes, the widget with the keyboard is still `gtk::Window::focus`. Taken down there, and given the keyboard again in the second frame after (`add_tick_callback`), it has it: tried in the same window in Python, with the button and with the entry, both ways. It is one place, `width.rs`, since nothing else of ours has a breakpoint. What to look at: a dialog that is open, a widget that the same change has hidden (a button of the header bar that is only there in a wide window), and the text that was marked in an entry, which `grab_focus` marks anew.

*To falsify:* open an archive at 890 pixels, make the window 600 wide or less from outside (`swaymsg '[title=".*"] resize set 600 600'`), press Return.
