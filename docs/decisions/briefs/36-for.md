# Brief for motion 36: the definition says that a default follows a convention, and each platform's resolver says what the convention is there

**Summary.** What a person finds before they have set anything should be what their platform's own apps show, because nobody searches the settings to make an app ordinary; so a default may differ, and folders should stand first on KDE, GNOME and Windows and not on macOS.
The strawman puts this in the wrong place: the definition should name the *convention*, and a rule in each platform's resolver, with its `Because`, should give the value, which the plan then carries to the store and to GNOME's schema alike.
On GNOME names should stand as in Files and File Roller, by GLib's key. The mechanism can be ruled here; the values change something that the owner confirmed, so they go to the owner.

## The proposition, sharpened

| Strawman | Now | Why |
|---|---|---|
| `default_elsewhere: &[(PlatformSet, ParamConstant)]` in the definition | `default_follows: Option<DefaultConvention>` in the definition; the values in the four resolvers | The strawman contradicts `0001` D1.3, which binds: "The definition names a platform in exactly one place: `offered_on`". It also gives no reason for a value |
| the store reads the declaration | the store is *told* the defaults, taken from the plan | the brief against is right that something must carry them; it is plain data and needs no plan type in the store |
| `NameOrder::Portable` "is GLib's key" on GNOME | the plan says `GnomeNameOrder::AsFiles`; the realiser supplies both keys, with digits by value and without | else the setting `order-of-names` would also move punctuation about |
| values ruled | values recommended, for the owner to confirm | `0019` D12 |

```rust
// diogenes-ui-hints/src/setting.rs
/// Something that apps of one platform have in common and those of another have otherwise,
/// so that a default can be "as people here are used to".
pub enum DefaultConvention { FoldersStandFirst }          // closed; a new one needs four answers

// diogenes-ui-model/src/settings.rs
pub struct SettingDeclaration {
    /* as now */
    /// What it is until the user sets it, unless `default_follows` finds an answer.
    pub default: ParamConstant,
    /// The habit it stands for. `None`, the usual case: the default is the app's own opinion.
    pub default_follows: Option<DefaultConvention>,
}

// diogenes-plan/src/setting_default.rs: one type, in all four plans
pub struct PlannedSettingDefault { pub setting: SettingId, pub value: ParamConstant, pub because: Because }
//   GnomePlan { .., pub setting_defaults: Cow<'static, [PlannedSettingDefault]>, pub names: GnomeNameOrderPlan }

// diogenes-idiom-kde/src/standard.rs: an exhaustive match, so a convention without an answer does not compile
DefaultConvention::FoldersStandFirst => KdeConventionRow { value: Some(ParamConstant::Flag(true)), rule: KdeRule::new(
    "kde.setting.folders-stand-first",
    "Folders stand before files, as in Dolphin, where it is the default, and in Ark, which has no choice.",
    "https://raw.githubusercontent.com/KDE/dolphin/master/src/settings/dolphin_directoryviewpropertysettings.kcfg") },

// diogenes-store
impl StoreState { pub fn with_setting_defaults(self, defaults: &[(SettingId, ParamConstant)]) -> Self; }
```

A row may say `value: None`: this platform has no such habit, and the declared default holds. An app that disagrees with a rule overrides it in `archiver-idiom`, with a reason, as it does any other rule (`0001` D5).
A conformance check holds that each setting that follows a convention, and is offered, has one node, whose value fits its type.

In the store this is small. `SettingState` holds its default beside `declared`. Three places read `declared.default` today: two in `setting/state.rs`, and `StoreView::setting` for a setting that is not offered here, which keeps the declared one.
Everything else goes through `without_the_persons_own()` and needs no change: "back to the default", the default of a row in KDE's form, and an administrator's value beneath the person's.
`ArchiverComposition::new` takes the defaults as an argument and not as a field with a fallback, so that no `main.rs` can forget them.

`emit_gnome_gsettings_schema(&GnomePlan, &AppDefinition)` already takes the plan. So the schema and the store read **the same node**, and the schema carries that plan's digest. They cannot disagree. One consequence for `0010` D6.1: with its schema missing, the app runs on the *plan's* defaults, and no longer on "the definition's".

## Why a default may differ

**It is idiom, and idiom is what this project adapts.** `VISION.md`: "The central definition states *intent* … Each platform's adapter owns the *idiom*." That folders can be grouped is intent, and it stays shared: one id, one label, one meaning. What a person expects who never thought about it is a fact about the platform. We already give four answers for keys, button order and what Close does. A first look at a list is no different, except that everybody sees it.

**The test is what a long-time user can tell.** I read the archive managers as well as the file managers, since they are the nearest thing:

| | Folders | Names |
|---|---|---|
| Ark | grouped, with no setting asked; first when ascending ([`lessThan`](https://raw.githubusercontent.com/KDE/ark/master/part/archivesortfiltermodel.cpp)) | `QCollator`, numbers by value |
| Dolphin | first by default ([kcfg](https://raw.githubusercontent.com/KDE/dolphin/master/src/settings/dolphin_directoryviewpropertysettings.kcfg)) | `QCollator` (`order-of-names.md`) |
| File Roller | grouped, with no setting asked; first when ascending, last when descending ([`name_column_sort_func`, fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c)) | **`g_utf8_collate_key_for_filename`** ([fr-file-data.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-file-data.c)) |
| Files | first, by GTK's key, whose default is `true`; not in search or Recent ([nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-list-view.c), [schema](https://gitlab.gnome.org/GNOME/gtk/-/raw/4.22.0/gtk/org.gtk.gtk4.Settings.FileChooser.gschema.xml)) | the same function ([nautilus-file.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-file.c)) |
| File Explorer | grouped always, by third parties' accounts: "always lists all folders before (or after, when sorting descending) all files" ([Windhawk](https://windhawk.net/mods/mix-files-and-folders-sorting)) | not looked at |
| Finder | an option ([Apple](https://support.apple.com/guide/mac-help/mchlp1745/mac)); off by default, by [OSXDaily](https://osxdaily.com/2018/02/26/keep-folders-on-top-sorting-name-mac-finder/) | not looked at |

File Roller is new to this litigation. Both GNOME apps in which somebody meets such a list group folders, and both use the same key for names. Both KDE apps group folders too. With one default for all, "off" is wrong on three platforms and "on" is wrong on the fourth. No single value passes the test.

**The other way to differ is worse.** `archiver-core` already has one `match platform` for presentation, `arrangement_on` in `composition.rs`, which is temporary and says so. That is what happens to a difference that has no place in the plan: it is in no diff, no `--explain` and no list of overrides.

## Worked example 1: a first open, then a change of mind

Somebody opens `site.zip`, which holds `build.rs`, `docs/`, `README.md` and `src/`. Nothing is stored.

| | The plan's node | They see |
|---|---|---|
| KDE | `true`, `kde.setting.folders-stand-first`, citing Dolphin and Ark | docs, src, build.rs, README.md: as in Ark |
| GNOME | `true`, citing Files and File Roller; the schema has `<default>true</default>` | the same, once a window shows folders. Until M3.G it lists whole paths (`arrangement_on`) |
| Windows | `true`; the citation says that no page of Microsoft's was found | the same |
| macOS | `false`, citing Apple for the option and OSXDaily for the default | build.rs, docs, README.md, src: as in Finder |

Then they turn it off, or on macOS on. That is a stored value on each platform and holds from then on. Then they want the default again:

- **KDE:** "Defaults" in the dialog ticks the box, since the form's default is `without_the_persons_own()`. Apply sends `SettingTarget::Default`, and the entry leaves the `rc` file.
- **GNOME:** `reset`; `g_settings_get_default_value` answers `true`, from the schema.
- **Windows, macOS:** the value is removed, and the store falls back to what it was told: `true`, and `false`.
- **Everywhere**, an administrator's value beneath still goes before ours (`0045` section 2). No rule of `0045` changes.

## Worked example 2: names on GNOME

Run by me on 17 names of my own: GLib 2.90.1 with glibc 2.44 and `en_US.UTF-8`, and our `PortableNaturalOrder` from the tree. Sources in `/tmp/claude-0/s/696068242576/scratchpad/litigation/for36/` (`k.c`, `ours/`).

| | |
|---|---|
| Files, File Roller | .gitignore, apple, **_build**, build.rs, Cargo.toml, docs, LICENSE, **~notes**, **photo.jpg, photo2.jpg, photo10.jpg, photo 2.jpg, photo (2).jpg, photo-2.jpg**, README.md, src, Zebra |
| ours | .gitignore, **_build**, apple, build.rs, Cargo.toml, docs, LICENSE, **photo (2).jpg, photo 2.jpg, photo-2.jpg, photo.jpg, photo2.jpg, photo10.jpg**, README.md, src, Zebra, **~notes** |

So this is not only about `~tilde`. `photo (2).jpg` is what a browser calls a second download, and ours puts it before `photo.jpg`. In Files the original comes first.

Note what does *not* change: digit runs go by value (2 before 10), and case does not separate letters. Two of the three things the owner called "Perfect" hold in GLib's order too. The third, "no folders-first", is question 1 below.

| | The order | Because |
|---|---|---|
| GNOME | GLib's key | both of its apps use that function, and it *is* a key |
| KDE | ours | `QCollatorSortKey` does not show its bytes. Ours differs from Dolphin's in 105 of 3003 awkward pairs, and from Files' in 382 |
| macOS, Windows | ours | nobody has compared. Windows documents sort keys, and a flag for digits as numbers ([LCMapStringEx](https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-lcmapstringex)); that this is Explorer's order is not shown |

`0003` amendment 64 kept ours on both Linux desktops because they differ from each other. `0047` item 4 has already said that this does not follow: they are two platforms.

**The setting keeps its words.** `order-of-names` offers "2 before 10" and "10 before 2", which stay true on GNOME. For the second the realiser gives `g_utf8_collate_key`, GLib's plain key, which put `photo10.jpg` before `photo2.jpg` in the same run.
It is no perfect twin: names that begin with a dot move among the letters as well. `0045` amendment 13 says that "everything else is the same in both", and on GNOME that would hold for letters and not for dots. Its documentation must say so.

## The five points to rule

1. **Yes**, where the setting stands for a platform's habit. `when-a-file-manager-opens` stands for none that anybody has shown, and keeps one default.
2. **A rule of the resolver, with `Because`**, asked for by a word in the definition. The store is told; the schema is emitted from the same node.
3. **On, on, on, off**: KDE, GNOME, Windows, macOS. Put to the owner as: "You confirmed 'no folders-first' for our own order. Dolphin, Ark, Files and Explorer have them first, and Finder does not. Shall we follow each?" If the answer is no, `default_follows` becomes `None` in one line.
4. **Yes, GNOME has Files' order.** Also for the owner, as a second question, with the two lists above.
5. **Who has set nothing gets the new default.** `SettingTarget::Default` *removes* the person's value, so "nothing stored" means "as you think best". A changed default is no new meaning, and so no new id (`0045` point 5). It belongs in the release notes. One limit: in KDE's form a row put back to its default is stored as nothing, so there an agreement with the default is not remembered as a choice.

## What it costs

- **A field, an enum, a node in four plans, a check, and an argument to the store**, for one setting today. The strawman is shorter. I would pay, because the short form has to break D1.3 and leaves a value without a reason.
- **Two defaults to document.** The manual says "on, except on macOS". Someone with a Mac and a Plasma machine sees two behaviours, and sees the same two in Finder and Dolphin.
- **GLib's key takes 1.1 µs a name here, ours 0.13** (`order-of-names.md`): about a tenth of a second for 100,000 names, and one second more for a million. It is spent on the derivation worker, not on the UI thread.
- **The order depends on the session's language**, and on `setlocale` having run before the first key is made. No test on another host can hold it. The test for GNOME runs in the pinned environment with `en_US.UTF-8`; the shared tests go on with the portable order.
- **The evidence for Windows and for Finder's default is third-party.** The citation in each rule says so, and one look at a real machine settles both.
- **Descending order stays different.** Explorer and File Roller turn the groups round, and ours keeps folders first in both directions (`0045` amendment 9). This motion does not touch that.

## The strongest objections

**"The owner was asked about exactly this and called it perfect."** Their word binds until they change it, which is why the values go to them. But the question put to them was about *the portable order*, one for all, and the platforms' own habits are not in what is recorded of it. In the same sentence they asked that people be able to group folders first. `0019` D16 shows what they said when a platform's habit was laid before them: "Let's match Ark here, then", as "a rule of the KDE resolver alone". That is the form proposed here.

**"One default is one thing to test."** The store's rule is tested once, with a default that it is given. What differs is a value in a plan, and plans are checked in and compared for all four on any host.

**"The next field will want the same."** Then it has to name a convention, and four resolvers have to answer with a citation, or the code does not compile. That is a higher threshold than a second value in a declaration. A default that is only our opinion cannot use it.

**"There is a setting for it."** A setting serves those who disagree with their platform. Whoever agrees should not have to say so.

**"Nobody has complained."** Nobody has used it. M3.D is about to write the default into a schema, and changing it costs nothing until the first release.

## Not verified

No file manager was run, by me or in the research; all is read from source or from others' accounts. The Mac Observer page that the motion cites refused me (403). I did not build the types above. I compared 17 names; the counts of pairs are from `order-of-names.md`.
