# Motion 10 — GNOME frontend technology

## Question
The consolidation of decisions 0001–0009 found that no ruling covers the GNOME
frontend (`ARCHITECTURE.md`, gap G1). What binds it today is scattered: 0001
D4.1 and D6.1, 0002 "Consequences", 0003 D6.2 and D9, 0008 §6, 0009 D9. See
`docs/research/gnome.md` and `docs/research/linux-dev-environment.md`.

## Proposition
- **GTK 4 and libadwaita through the `gtk4` and `libadwaita` crates**, with
  every widget **constructed in Rust from `GnomePlan`**: no `.ui` files, no
  Blueprint, no composite templates, no relm4. The plan is the only
  description of the interface, so a second, toolkit-format description would
  be a second source of truth.
- **Actions are `GAction`s** in the `app.` and `win.` groups, named by wire
  id, with menus as `GMenuModel` built from the plan; this is also the free
  D-Bus action surface. The *designed* automation interface (queries, results)
  is exported with `gio`'s D-Bus on the application's own connection, not a
  second connection through another D-Bus library.
- **The main collection is `GtkColumnView` over a custom `GListModel` and a
  custom `GtkSelectionModel`** implemented in Rust on the store's snapshots,
  as 0003 requires (no stock sort, filter or multi-selection models).
- **Settings are `GSettings`**, with the schema emitted from the plan.
- **Floor:** the versions in the GNOME 51 runtime (GTK 4.24, libadwaita 1.10);
  newer widgets are used unconditionally rather than feature-gated.
- **Drag-out of entries is not offered** on GNOME, because lazy drag-out
  cannot be done correctly there (research §"drag and drop"); "Extract To…"
  and copy/paste of extracted files are the idiom instead.
- **Sandbox posture:** the app is written to run correctly inside Flatpak
  with portals (file chooser, document portal), with host access as a
  declared permission; the worker process of 0008 is spawned inside the same
  sandbox.

## Alternatives the opposition may champion
- **Emit toolkit-format artifacts from the plan** (Blueprint or `.ui`,
  `GMenu` XML, shortcuts XML) and load them with `GtkBuilder` / composite
  templates: the toolkit's own inspector, translators and designers work with
  those files, and it is how GNOME apps are actually written.
- **A lower floor** (for example Debian stable or Ubuntu LTS versions) with
  feature gates, so the app runs outside Flatpak on real distributions.
- **Offer drag-out anyway** by extracting eagerly to a cache on drag start,
  as other archive managers do, accepting the cost.
- **`zbus` for the designed interface**, independent of the GLib main loop.
- **Stock GTK list models** (`GtkSortListModel`, `GtkMultiSelection`) with
  the store as their source, if research shows the custom models cost more
  than they buy — which would require reopening 0003, so the case must be
  strong.

## The judge must decide
How widgets come to exist; the action and automation surfaces; the collection
and selection implementation; settings; the version floor; the drag-and-drop
idiom; the sandbox posture; and the list of static artifacts the GNOME idiom
crate emits.
