# Motion 36 — May what a person finds before they have set anything differ from platform to platform?

(Raised by the second reading of M3's amendments, `0047`, from `0045` amendment 10 and `0003` amendment 64. Ruled by nobody.
Due before M3.D writes the GNOME schema, which carries the default. The *values* touch the owner's words in `0019` D12, so whatever is ruled about them goes to the owner.)

## Question
*Somebody opens an archive for the first time. Do folders stand first, and in what order are the names: as in their file manager, or the same on all four platforms?*

There are two parts, and one may be answered without the other:

1. **The vocabulary.** May a setting's default be another on another platform?
2. **The two values in hand.** `group-folders-first`, and which order `NameOrder::Portable` is.

What the code does on 2026-12-26 (read):

- `SettingDeclaration::default` is one `ParamConstant` for all platforms (`crates/diogenes-ui-model/src/settings.rs`). The store reads it where a person has set nothing and nothing lies beneath (`SettingState`, `crates/diogenes-store/src/setting/state.rs`). No plan has a say in it. GNOME's schema will repeat it.
- `group-folders-first` is off everywhere (`apps/archiver/definition/src/settings.rs`).
- Every platform has our portable order of names. `EntryPresentation::collation` lets whoever puts a program together supply another, and none does.

What was ruled, and by whom:

- The owner, on the portable order, "digit runs by value, case-insensitive, no folders-first": "Perfect, but also allow a user preference to override the sort order or to group folders first" (`0019` D12).
- `0003` Deferred 1: "Name order should be each platform's own", and a portable one "until then". Its amendment 64 found that the two Linux file managers differ from each other in more pairs of names than ours does from either, and kept ours for both.
- `VISION.md`: "KDE and GNOME are **two separate platforms** here, not "Linux"."

What others do:

| | Folders first | Source |
|---|---|---|
| Dolphin | on by default | `SortFoldersFirst`, [dolphin_directoryviewpropertysettings.kcfg](https://raw.githubusercontent.com/KDE/dolphin/master/src/settings/dolphin_directoryviewpropertysettings.kcfg) |
| Ark | always, and nobody can change it | `lessThan`, [archivesortfiltermodel.cpp](https://raw.githubusercontent.com/KDE/ark/master/part/archivesortfiltermodel.cpp) |
| Files | on by default: it reads GTK's key `sort-directories-first` | [nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-list-view.c), [the schema, 4.22.0](https://gitlab.gnome.org/GNOME/gtk/-/raw/4.22.0/gtk/org.gtk.gtk4.Settings.FileChooser.gschema.xml) |
| File Explorer | always: folders stand before the files, or after them all when the order is turned round, whichever column sorts; there is no setting, by its users' accounts and by a third party that patches it. Microsoft's own page was not found | [Tech Community](https://techcommunity.microsoft.com/discussions/windows11/sorting-folders-and-files-but-not-separating-folders-from-files/4232853), [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/3841621/file-folder-sort-order), [Windhawk](https://windhawk.net/mods/mix-files-and-folders-sorting) |
| Finder | an option since macOS 10.12, "Keep folders on top … In windows when sorting by name", **off** by default by two accounts of it; Apple's page names the option and not its default | [Apple](https://support.apple.com/guide/mac-help/mchlp1745/mac), [OSXDaily](https://osxdaily.com/2018/02/26/keep-folders-on-top-sorting-name-mac-finder/), [The Mac Observer](https://www.macobserver.com/tips/quick-tip/macos-sierra-finder-folders-on-top/) |

The Linux sources were read and not run. Order of names, from `docs/research/order-of-names.md`: of 3003 pairs of awkward names Files orders 382 otherwise than ours, and Dolphin 105. GLib gives a key for Files' order, at 1.0 µs a name where ours takes 0.13. Qt gives none for Dolphin's. macOS and Windows were not looked at.

Fixed and not to be reargued: that both can be set (`0019` D12); that a setting is of all documents, and by which column a list is sorted is one document's (`0045` section 6); ids are for keeps (`0045` point 5).

## Proposition (a strawman, written to be attacked)
**The default is the platform's where platforms differ, and the definition says so.**

```rust
pub struct SettingDeclaration { /* … */ pub default: ParamConstant, /// Where the platform's own apps have it otherwise.
    pub default_elsewhere: &'static [(PlatformSet, ParamConstant)] }
```

1. Folders stand first on KDE, GNOME and Windows, and not on macOS.
2. On GNOME `NameOrder::Portable` is GLib's key. The others keep ours until somebody shows a key that agrees with their file manager.

## The two positions

**For.** Whoever uses Dolphin, Ark or Files every day sees folders first, and would take ours for a stranger in the first second. That is the test in `VISION.md`: a long-time user cannot tell. A setting is no answer to it, since nobody looks for a setting to make an app ordinary.
That two *other* platforms differ from each other is no reason to follow neither. The cost is one field that `offered_on` already has the shape of, and a default that is wrong on one platform can be put right there alone.

**Against.** The owner was asked about exactly this order and called it perfect. One default is one thing to test, to document and to explain to somebody who has two machines. The idiom is meant to live in rules and overrides, each with its reason (`0001` D5); a second value in the definition has none, and the next field will want
the same. If it is to differ, a rule of the platform's resolver should say so, and then the store must read the plan or be told, which it does not today. For names: an order that depends on the locale changes with the machine, no test on another host can hold it, and it costs a second for each million names. Before anybody has complained that is much for `~tilde` standing elsewhere.

## What a ruling must decide
1. Whether a default may differ by platform at all.
2. If so, who says it: the definition, a rule of the platform with its `Because`, or the program that is put together; and how the store and GNOME's schema come by the same value.
3. What `group-folders-first` is on each of the four, for the owner to confirm.
4. Whether GNOME has Files' order of names, and what the setting for the order of names (`0045` amendment 13) then calls its two choices.
5. What becomes of somebody who has set nothing when a default changes between versions.

## Meanwhile
One default for all, off; our own order everywhere. Nothing has been released, so changing either costs nobody anything yet.
