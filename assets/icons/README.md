# The app's icon: placeholders

**Everything here is a placeholder**, drafted on 2026-12-25 because the app had no icon at
all (`docs/decisions/0019-owner-directions-2026-12-25.md`, D8). The real icon is the owner's
to make or commission. Why it looks as it does, and what whoever redraws it should know, is
in `docs/research/app-icon-placeholder.md`.

A crab looks out from under the lid of the storage jar it lives in, and holds on to the rim.

| File | What it is | How it differs from `master.svg` |
|---|---|---|
| `master.svg` | the shared drawing, 128 px grid, flat | |
| `gnome/app.svg` | GNOME, full colour | a darker front profile, 4 px, under lid, rim and jar |
| `gnome/app-symbolic.svg` | GNOME, one colour, 16 px grid | a drawing of its own; shares the idea only |
| `kde/app.svg` | KDE, 48 px grid with Breeze's 4 px margins | Breeze's colours, lit from above, a hard shadow below |
| `macos/app.svg` | macOS, 1024 px, square and full-bleed | a sand background; the system rounds the corners |
| `windows/app.svg` | Windows, 48 px grid | darker colours, gradients at a slant |

The SVGs are the sources: plain shapes and linear gradients, no scripts, rasters, fonts,
filters, masks or clips, so that librsvg, QtSvg and GTK draw the same. They do not include
each other, so a change to the drawing is made in `master.svg` and by hand in the four others.
Licence: EUPL-1.2, as the project; each file says so in its `<metadata>`.

## What is installed

`cargo xtask stage` installs the two Linux ones, from the table in
`xtask/src/stage/product.rs`, named by the app's id. The symbolic icon is installed on KDE
too. The macOS and Windows ones are not used by anything yet, and are not in the formats
those platforms want.

## To render one

`rsvg-convert` comes with the Nix dev shell but is not on its `PATH`:

```sh
nix develop -c sh -c '"${DIOGENES_GDK_PIXBUF_MODULE_FILE%/lib/*}/bin/rsvg-convert" \
    --width 16 --height 16 assets/icons/gnome/app.svg --output /tmp/icon-16.png'
```

Look at 16, 32, 64 and 256 px, on a light and on a dark background, before keeping a change.
