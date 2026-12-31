# Decision 0048: A default may be the platform's own; the definition says which habit it stands for, and each platform's rules say what the habit is

## Status

Decided 2026-12-27; litigated (motion 36; briefs `36-for.md`, `36-against.md`). A synthesis. Both briefs dropped the strawman's `default_elsewhere` and arrived at the same mechanism by themselves. The types and the pair of name orders are
the brief against's. From the brief for: a platform that has no habit, a composition that cannot forget the defaults, and that File Roller agrees with Files.
The judge's own: how the owner's word is waited for, paths, a missing locale, and flat lists. Not built.

**The mechanism is decided. The two values wait for the owner's yes** (section 6), since they change what `0019` D12 confirmed.

| Point of the motion | Ruling |
|---|---|
| 1. May a default differ? | yes, where the setting stands for a habit that the platform's own apps have. A default that is only our opinion is one for all |
| 2. Who says it? | the definition names the habit, a rule of each platform gives the value with its `Because`, the plan carries it. The store is told; GNOME's schema is written from the same node |
| 3. `group-folders-first` | on for KDE, GNOME and Windows, off for macOS. **Off everywhere until the owner agrees** |
| 4. Names on GNOME | as in Files, for *both* choices of the setting or for neither. The choices are `NumbersByValue` and `DigitByDigit`. **Ours until the owner agrees** |
| 5. A default that changes later | whoever has set nothing gets the new one. Same id |

## Decision

### 1. The definition names the habit, and no platform

```rust
// diogenes-ui-hints/src/setting.rs     (joins the list of 0002 D9)
/// A setting that people know from the apps of their platform, so that the platform has a habit for it.
/// Closed: a new member does not compile until each of the four idiom crates answers it.
pub enum StandardSettingRole {
    /// Folders stand before files in every list.
    FoldersBeforeFiles,
}

// diogenes-ui-model/src/settings.rs
pub struct SettingDeclaration {
    /* as now */
    /// The habit that it stands for. `None`, the usual case: its default is the app's own opinion.
    pub role: Option<StandardSettingRole>,
    /// What it is until the person sets it, where it has no role or the platform has no habit for that.
    pub default: ParamConstant,
}
```

Well-formedness: a role is on one setting at most, and `FoldersBeforeFiles` is on a `Flag`.
`when-a-file-manager-opens` and `order-of-names` have no role.

### 2. Each platform's rules answer

One row for each role, in `standard.rs` of each idiom crate, found by an exhaustive match, as the roles of actions are:

```rust
pub struct GnomeSettingRoleRule {
    pub role: StandardSettingRole,
    /// `None`: nothing was found that people here are used to, and `rule` says where it was looked for. The declared default holds.
    pub default: Option<ParamConstant>,
    pub rule: GnomeRule,
}
```

| Rule | Value | What it cites, and has to say |
|---|---|---|
| `kde.setting.folders-before-files` | `Flag(true)` | Dolphin's kcfg; Ark, which has no choice |
| `gnome.setting.folders-before-files` | `Flag(true)` | GTK's key `sort-directories-first`, which Files reads; File Roller, which has no choice |
| `windows.setting.folders-before-files` | `Flag(true)` | Windhawk and the thread on Tech Community; **"no page of Microsoft's found"** |
| `macos.setting.folders-before-files` | `Flag(false)` | Apple for the option, OSXDaily for the default; **"Apple does not say what the default is"** |

These are facts about the platforms. They are written now and do not wait for the owner.

An app that knows better overrides a row in `archiver-idiom`: `<P>OverrideChange::SettingDefault(ParamConstant)`, with the subject `DeclaredRef::Setting`. That arm answers `NothingToChange` in each `supersede.rs` today.

### 3. The plan carries it

```rust
// diogenes-plan: one type, in all four plans
/// What a setting is until the person sets it.
pub struct SettingDefaultPlan { pub setting: SettingId, pub value: ParamConstant, pub because: Because }

pub struct GnomePlan { /* … */ pub setting_defaults: Cow<'static, [SettingDefaultPlan]> }      // and Kde, Macos, Windows
```

- One for **every** setting offered there, also for those that no page shows, in the order declared. Without a role, or with a row that says `None`, it is the declared default, by the rule `<p>.setting.default-as-declared` or by the row's own.
- **Conformance C17:** exactly one for each setting of `SettingsDeclaration::offered_on(platform)`, no others, and each value fits its setting's type.
- `emit_gnome_gsettings_schema` writes `<default>` from this node and never from the declaration.
- `xtask plan --explain <platform> group-folders-first` prints the value and the reason.

### 4. The store is told

`diogenes-store` gets no dependency on `diogenes-plan`.

```rust
// diogenes-store/src/setting/
/// What each setting offered here is until the person sets it. Checked against the definition when it is made.
pub struct SettingDefaults(BTreeMap<SettingId, SettingValue>);
pub enum SettingDefaultsProblem { Missing(SettingId), NotOffered(SettingId), DoesNotFit(SettingId) }
impl SettingDefaults {
    pub fn new(definition: &AppDefinition, platform: Platform, values: impl IntoIterator<Item = (SettingId, ParamConstant)>) -> Result<Self, SettingDefaultsProblem>;
    /// The declared ones: for a test, or a program that has no plan.
    pub fn as_declared(definition: &AppDefinition, platform: Platform) -> Self;
}
impl StoreState { pub fn with_setting_defaults(self, defaults: SettingDefaults) -> Self; }     // `StoreState::new` alone: as declared

// archiver-core: an argument, so that no `main.rs` can forget it
ArchiverComposition::new(platform, defaults: SettingDefaults, waker, jobs, settings)
```

- `SettingState` keeps its default as a field. `SettingState::new` and `without_the_persons_own` read that in place of `declared.default`. `StoreView::setting` goes on reading the declaration for a setting that is *not* offered here.
- The order of `0045` section 2 stands: the person's value, what lies `beneath`, then this. Its other rules need no change: "back to the default" and the rows of KDE's form go through `without_the_persons_own`.
- A `main.rs` for which `new` fails panics with the problem, the setting and "run `cargo xtask plan`". Plan and definition are compiled into one program, so C17 finds it first.
- GNOME without its schema runs on the **plan's** defaults (amends `0010` D6.1 and `0001` no. 24, which say "the definition's").

### 5. The order of names comes in pairs

```rust
// diogenes-store/src/collection/order.rs
/// What a person chooses between. The variants are the wire ids of `order-of-names`.
pub enum NameOrder { #[default] NumbersByValue, DigitByDigit }        // `Portable` goes

/// One way with letters and marks, and two ways with digits.
/// **Two names without a digit stand the same way round in both**: the setting promises something about digits and nothing else.
pub struct NameCollations { pub numbers_by_value: Arc<dyn TextCollation>, pub digit_by_digit: Arc<dyn TextCollation> }
impl NameCollations { pub fn portable() -> Self; }

pub struct EntryPresentation { /* … */ pub collations: NameCollations }        // in the place of `collation`

// diogenes-plan/src/gnome.rs
pub struct GnomeNameOrderPlan { pub order: GnomeNameOrder, pub because: Because }      // GnomePlan::name_order
pub enum GnomeNameOrder { AsInFiles, Portable }

// diogenes-realise-gnome
pub fn gnome_name_collations(plan: &GnomePlan) -> NameCollations;      // archiver-gnome's main.rs puts it into `presentation`
```

`AsInFiles` is made of GLib's functions, by these rules:

1. **`numbers_by_value`** is `g_utf8_collate_key_for_filename`.
2. **`digit_by_digit`** splits where that function does, at `.` and at the digits 0–9. Each piece between goes through `g_utf8_collate_key`. A dot becomes `01 01 01 01`, and each digit `01 01 01 02` and the digit.
   It is **not** `g_utf8_collate_key` over the whole name: that moves names that have no digit.
3. **Paths.** Both make a key for each part between `/` and put one byte `00` between the keys. Otherwise what is in `a/` does not stay together. A name can hold a `/` in a folder view too (`0036` section 6).
4. **No locale.** If `LC_COLLATE` is `C` or `POSIX` when the first key is made, both are the portable ones, and the log says so once. That is how it is after `setlocale` failed, such as in a sandbox that lacks the person's language. GLib would then put `IMG_2` before `docs`.
   `C.UTF-8` is somebody's choice, and has what Files has with it. No key is made before GTK has been initialised, which is what calls `setlocale`.

KDE, macOS and Windows have the portable pair and no node in their plans. The first that gets a second order gets its own `<P>NameOrder`.

*Tests.* For any pair: the documented property, over names without digits, portable and GLib's alike. On GNOME, in the pinned environment with `en_US.UTF-8`: the lists under "What was checked". Shared tests go on with the portable pair.

### 6. What the owner is asked, and until then

> 1. You called our order "Perfect", with "no folders-first". Dolphin, Ark, GNOME's Files and File Roller, and File Explorer all put folders first before anybody has set anything; Finder does not. Shall the setting *start* as each platform has it: on for KDE, GNOME and Windows, off on macOS?
> 2. On GNOME, shall names stand as in Files? Numbers still go by value and case still does not count. What moves is punctuation: `photo.jpg` comes before `photo (2).jpg` and not after it, and `~notes` stands among the letters and not at the end. The other three keep our order.

The recommendation is yes to both.

| | Until then | On yes |
|---|---|---|
| 1 | `group-folders-first` is declared with `role: None`, so all four plans say `Flag(false)`, `default-as-declared` | one line: `role: Some(StandardSettingRole::FoldersBeforeFiles)`. If yes for some platforms only: that line, and an override for the others |
| 2 | the rule `gnome.collection.order-of-names` says `Portable` and cites `0019` D12 | that row says `AsInFiles` and cites Files and File Roller |

Nobody waits for the answer: everything in sections 1 to 5 is built either way.

### 7. A flat list has no folders first

In `EntryArrangement::SideBySide` the store does not apply `folders_first`, whoever set it. There every row has its whole path, and folders first would tear each folder from what is in it. Files does the same in search and in Recent.
So GNOME's default can be on before M3.G takes `arrangement_on` away.

### 8. When a default changes between versions

Whoever has set something keeps it. Whoever has not gets the new default: "nothing stored" means "as you think best", and `SettingTarget::Default` *removes* the value. The meaning is the same, so the id is (`0045` point 5). The diff of `plans/` shows the change, and the release notes name it.
On KDE a row put back to its default is stored as nothing (`0045` section 5), so there an agreement with the old default is not remembered. That is accepted.

## Why

**A first look is idiom.** Everybody sees the default, few find the setting, and nobody looks for a setting to make an app ordinary. No one value passes the test of `VISION.md`: "off" is a stranger on three platforms, "on" on the fourth.

**In the rules and not in the definition,** because `0001` D1.3 lets the definition name a platform in one place, `offered_on`, and because a value without a reason cannot be reviewed. For Windows and macOS the evidence is weak, and a pair of a `PlatformSet` and a constant has no place to say so.
A default lost by accident would show in no plan. And the next app with a list of files would have to find it all out again: the abstraction is the experiment. `0047` item 9 had ruled the same for case in the filter.

**A role and not a "convention",** because it is the pattern of `StandardActionRole`, which every idiom crate has already, and because more than a value may hang on it later (Deferred 3).

**The pair,** because a control must do what it says. With GLib's order under one choice and ours under the other, "10 before 2" would also move `#notes#`. The brief for saw this in its own twin, for names with a dot, and offered to document it. The better twin costs a few lines.

**The owner first,** because they spoke about this order by name. What they were not shown is that the platforms differ. `0019` D16 is how they decided when they were shown such a thing: "Let's match Ark here, then", for KDE alone.

## What was checked

By me, 2026-12-26 (UTC). Sources: `/tmp/claude-0/s/696068242576/scratchpad/litigation/judge36/` (`x/pair.c`, `src/`).

**Run,** GLib 2.90.1 with glibc 2.44, on 3000 made-up names without a digit (letters, accents, punctuation, Hangul, Chinese), in `en_US`, `sv_SE` and `C.UTF-8`:

| Claim | What I saw |
|---|---|
| The pair agrees where there are no digits (against, tried on 43 names with GLib 2.80) | confirmed: **0 of 3000 keys differ**, in every locale |
| `g_utf8_collate_key` as the second choice (for) | turns round 15,684 of 244,650 pairs without a digit in `en_US`. Not usable |
| GLib's order under one choice, ours under the other (the strawman) | I ran the brief against's script again: 114 of 903 pairs, 37 of 43 rows. As it said |
| By value | .gitignore, 2, 7, 007, 10, docs, IMG_2, IMG_0002, IMG_0010, ~notes, part.txt, part2.txt, part10.txt, photo.jpg, photo2.jpg, photo10.jpg, photo (2).jpg, v1.9, v1.10 |
| By digit | .gitignore, 007, 10, 2, 7, docs, IMG_0002, IMG_0010, IMG_2, ~notes, part.txt, part10.txt, part2.txt, photo.jpg, photo10.jpg, photo2.jpg, photo (2).jpg, v1.10, v1.9 |
| GLib's key over whole paths (neither brief) | `a/b-c`, `a/b/c`, `a b/x`, `a-b/x`, `ab/x`, `a/z`: the folder `a` is torn apart. With rule 3 it is whole |
| A locale that is not installed (neither brief) | `setlocale` gives nothing, and capitals come before small letters |
| Cost | 0.9 to 1.1 µs a name in a language's locale, for either of the pair |

**Read** at the source:

- Dolphin's `SortFoldersFirst` is `true` ([kcfg](https://raw.githubusercontent.com/KDE/dolphin/master/src/settings/dolphin_directoryviewpropertysettings.kcfg)); Ark's `lessThan` puts folders first and asks nobody ([source](https://raw.githubusercontent.com/KDE/ark/master/part/archivesortfiltermodel.cpp)).
- GTK's `sort-directories-first` is `true` ([schema 4.22.0](https://gitlab.gnome.org/GNOME/gtk/-/raw/4.22.0/gtk/org.gtk.gtk4.Settings.FileChooser.gschema.xml)). Files reads it, except in search and Recent ([nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-list-view.c), `update_sort_directories_first`), and makes names' keys with `g_utf8_collate_key_for_filename` ([nautilus-file.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-file.c)).
- File Roller groups folders without asking, and uses the same function for names ([fr-window.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-window.c), [fr-file-data.c](https://gitlab.gnome.org/GNOME/file-roller/-/raw/master/src/fr-file-data.c)). The brief for found it, and it is the nearest app to ours.
- GLib's splitting ([gunicollate.c](https://gitlab.gnome.org/GNOME/glib/-/raw/main/glib/gunicollate.c)) is as the brief against says.
- Explorer: "always lists all folders before (or after, when sorting descending) all files, regardless of which column is sorted by … hardcoded shell behavior" ([Windhawk](https://windhawk.net/mods/mix-files-and-folders-sorting)). A search found users' accounts that agree and no page of Microsoft's.
- Finder: Apple has the option, "When sorting by name, you can keep folders … at the top" ([Apple](https://support.apple.com/guide/mac-help/mchlp1745/mac)), and names no default. OSXDaily says that files and folders are mixed "by default" ([article](https://osxdaily.com/2018/02/26/keep-folders-on-top-sorting-name-mac-finder/)). Nothing newer was found.
- In our code: where `declared.default` is read, `supersede.rs`, `push_key`, `NameOrder` and its use in `present.rs`, `arrangement_on`. Both briefs describe them rightly.

**A misstatement.** The brief for says that the schema "carries that plan's digest". It carries the digest of its own text (`0001` no. 27, `0018` item 5). Nothing hangs on it: the default is in that text.

**Not verified:** no file manager was run. The types above were not compiled. What GTK's `setlocale` does in our Flatpak was reasoned, not seen.

## What the losing side got right

The strawman and its case against, in the order in which I would come back to them:

- **One default is one thing to explain.** Somebody with a Mac and a Plasma machine sees two behaviours, and the manual has to say "on, except on macOS". If people are puzzled by *us* and not by their platforms, one default was better.
- **One field is much less than a hint, four rows, four plan nodes, a check and an argument,** for one setting today. If no second role turns up by the end of M6, the machinery was bought for one flag.
- **An order that depends on the locale cannot be held by a test on another host,** and two people who report the same bug may see two orders.
- **It costs a second for each million names,** where ours costs an eighth of that. It is off the UI thread, but somebody waits for it.
- From the brief for: **its answer to "10 before 2" was one call of a public function.** Ours copies how GLib splits a name. If GLib changes that, the pair comes apart, and the test of the property is what notices.

## Consequences for other areas

- **`0002`:** D9 gains `StandardSettingRole`; D10.4 gains C17. **`0001`** no. 24 and **`0010`** D6.1: the plan's defaults. **`0003`** Deferred 1 and no. 64: settled for GNOME, open for the others.
- **`0045`:** section 2, "the declared default" is the plan's. Section 6 and amendments 9 and 13: `NameOrder::Portable` is `NumbersByValue`; a composition root replaces the pair and never one half.
- **M3.P** (or, if it is closed, a small package before D, E and F, since these share the files): sections 1, 4 and 7, `NameOrder` and `NameCollations` of section 5. Until a plan has its node, a `main.rs` passes `SettingDefaults::as_declared`.
- **M3.D, E, F:** sections 2 and 3, each for its platforms, with the override; each program that has a `main.rs` which runs then passes its plan's defaults. **M3.D** also `GnomeNameOrderPlan`, and the schema from the plan.
- **M3.G:** `gnome_name_collations`, with its tests. It ships both halves or neither.
- **M8:** a look at Explorer and at a fresh Finder account; the citations of the two rows change with it.
- **`docs/research/order-of-names.md`:** the pair, paths, the missing locale, File Roller.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **1. The two values** | the owner's answer to section 6 | folders not first; our order |
| **2. Finder's and Explorer's order of names** | on the hosted runners: the 78 names of `order-of-names.md`, by `localizedStandardCompare` and `StrCmpLogicalW`, against the keys each system can give | the portable pair |
| **3. Whether a role gives the setting its words too** (Files: "Sort Folders Before Files"; Dolphin: "Folders First") | M3.D to F, when the pages are looked at. The row is the place for it; what the refusal of `0045` rule 4 calls the setting must follow | the declared label on all four |
| **4. Following the person's own choice in their file manager** (GTK's key, Dolphin's `rc`) in the place of a constant | whether the key can be read from inside our Flatpak; the brief against read that the settings portal passes on no `org.gtk.*`. It would be a policy in the plan, as `KdeActivationGesture::SystemSetting` is | a constant |

## Revisit if

- The owner says no to the first question. Then the role has no user, and sections 1 to 3 shrink to the declared default in each plan.
- A look at a real Mac or at Windows shows another default than its row says.
- Somebody asks for a role for which three of four rows would say `None`: then it is no platform habit, and the hint is being used as `default_elsewhere`.
- The property of the pair fails with a new GLib, or people on GNOME report lists in an order that Files does not have.
- Sorting a large archive by name is noticeably slow on GNOME and not on KDE.

## Amendments

### 2026-12-27: sections 1, 4 and 7 and the pair of section 5, as built by M3.P

Each fills a gap.

1. **Section 1.** The two problems of a definition are `SettingRoleTaken` and `SettingRoleDoesNotFit`. A second setting with the role is one also where the two are offered on different platforms.
2. **Section 4, `SettingDefaults`.** Of two values for one setting the later holds: that there is exactly one is for C17 to find, in the plan. `SettingDefaultsProblem` has a `Display` for whoever builds the app, to which a `main.rs` adds "run `cargo xtask plan`". `with_setting_defaults` panics if a setting that is offered is missing, which is so only of defaults that were made for another platform.
3. **Section 4, `ArchiverComposition`** keeps them in a field, `defaults`, that can be set afterwards as every other. The two examples of each desktop pass what is declared, ~~as the programs do~~. (Not since M3.D: amendment 20.)
4. **Section 5, the test for any pair** is `diogenes_store::testing::assert_name_collations_are_a_pair`: 3000 made-up names without a digit 0–9 stand the same way round in both, and in five pairs with one, 2 is before 10 in the one and after it in the other. M3.G calls it with GLib's.
5. **Section 5, "10 before 2" and "2 before 10".** `order-of-names` is declared with those words (0047 item 10).
6. **Section 7.** `CollectionSnapshot::arrangement` goes on saying what was asked for, also where it does nothing. So a list that has caught up with a change can be known by it.

### 2026-12-27: sections 2, 3 and 5, as built by M3.D

For GNOME, and what the four platforms share. Items 7 to 11 fill gaps.

7. **Section 3, C17 is one function**, `diogenes_plan::setting_default_faults`, which the four conformance checks call. It names no noun of a platform, as `SettingDefaultPlan` names none. "Exactly one" is two faults, `Missing` and `SaidTwice`; that there are no others is `NotOffered`.
8. **Section 3, "in the order declared"** is held by a test of each resolver and is no part of C17: an override may not change it, and nothing reads it.
9. **Section 2, `None`.** The setting then has the declared value and that row's reason, so `--explain` says where it was looked for.
10. **Section 5, whose rule it is.** `GnomePlan::name_order` is about every list and no declared thing, so what `gnome.collection.order-of-names` says can be replaced in the table and not by an override in `archiver-idiom`.
11. **Section 3, the schema** has a key for every setting offered, by its wire id; a folder and a text are both `s`. What a text of the author's may contain is escaped twice, for `GVariant` and for XML. `glib-compile-schemas --strict` takes one with every type (`xtask/tests/gnome_settings_schema.rs`), and `cargo xtask stage gnome` installs it, compiled.
    The app does not read it before M3.G. Its digest is `GNOME_GSETTINGS_SCHEMA_DIGEST` in `archiver-plans`, and the key's name `PlanDigest::GSETTINGS_KEY`.
12. **Section 6, on yes, for GNOME.** To the first question, one line in `apps/archiver/definition/src/settings.rs`: `role: Some(StandardSettingRole::FoldersBeforeFiles)` on `GROUP_FOLDERS_FIRST`. To the second, one row in `crates/diogenes-idiom-gnome/src/standard.rs`: `name_order`, which becomes `GnomeNameOrder::AsInFiles`;
    its citation is in a comment above it. Then `cargo xtask plan --write`.

### 2026-12-27: section 2 on KDE, as built by M3.E

Fills a gap; nothing ruled is changed.

13. **On yes, for KDE:** the one line in the definition that item 12 names, and nothing else (`xtask/tests/nothing_held_back.rs` holds it). Dolphin keeps folders first in either direction of the sort, as we do (0045 no. 9). **Ark does not:** folders-first is part of its comparison, so with the order turned round they are last. The rule cites Ark for what is seen first.

### 2026-12-27: sections 2, 3 and 6 on macOS and Windows, as built by M3.F

Nothing ruled is changed. Neither vendor documents a default, and both citations say so.

14. **macOS: off.** Apple's page for the Finder names the option, "Keep folders on top", and no default. That it is off is by users' accounts (`macos.setting.folders-before-files`).
15. **Windows: on.** Microsoft documents neither a default nor a setting. Besides the users' accounts there is a Microsoft developer's of 2008, which puts folders before files and calls such things an implementation detail
    (`windows.setting.folders-before-files`). **One difference stays:** by the account that the rule cites, Explorer has folders *last* where the order is turned round. Ours are first in either direction, as Dolphin's (item 13; 0045 no. 9).
16. **On yes, for both:** the one line in the definition that item 12 names. It gives on for Windows and off for macOS, and no rule changes (`xtask/tests/nothing_held_back.rs` holds it). Until then both plans say off, as declared.
17. **The order of names:** both keep the portable pair. What a comparison with Finder and Explorer would take is in `docs/research/order-of-names.md`, "Macs and Windows".

### 2026-12-27: section 5, by M3.G

18. **`gnome_name_collations` is built**, and is what the plan says, so the portable pair until the owner has answered. GLib's pair is held by the property and by both lists of "What was checked" in `en_US.UTF-8`, and by the property in `C.UTF-8`; `C`, `POSIX` and a locale that is not installed give the portable pair. **`sv_SE` was not run:** the dev shell has one locale of a real place.
19. **Section 5, a name with a NUL in it** has U+FFFD there for the key. GLib would stop at it, and two names that differ behind it would be one.

### 2026-12-27: by the second reading of M3

Items 18 and 19 were called 13 and 14 until then, which M3.E and M3.F had taken. A "13" or "14" that is cited anywhere means M3.E's and M3.F's.

20. **Amendment 3, the examples.** The programs have passed their plan's defaults since M3.D and M3.E, and the four examples (`apps/archiver/{gnome,kde}/examples/`) still pass what is declared. The two are the same today. If the owner says yes to the first question of section 6, the examples would show another default than the plan that `verify` holds them to. To be mended before that. (Done: amendment 21.)

### 2026-12-27: the word mends that went with M3.Z

21. **Amendment 20 is mended.** The four examples begin with the defaults of the plan, and GNOME's two with its order of names, as the programs do. A test beside each program holds its examples to that.

### 2026-12-31: by 0069 (not built: roadmap M8.Win-i)

22. **Section 1, `StandardSettingRole::FoldersBeforeFiles`:** the role says that folders are grouped. Where they stand in a list that is turned round is not the setting's but the platform's habit, in the plan as `folders_when_reversed` (0069 section 2). The role's documentation says so when M8.Win-i is built.
23. **Amendment 15, "One difference stays",** is closed: Windows' plan says `GoLast`, with words of its own for the setting ("Keep folders together"), in the same commit (0069 section 4), unless the look at Explorer finds otherwise (section 5).
24. **Deferred 3** is answered for this one row on one platform. The rest of it stands.

### 2026-12-31: the owner's answer to section 6

25. **Question 1: yes** (0019 D17), so "until the owner agrees" and Deferred 1 are history for folders first. `group-folders-first` has its role, and starts on for KDE, GNOME and Windows and off for macOS. It is the one line of items 12, 13 and 16; besides that the four rules cite D17.
    **On macOS the owner asks for more:** the setting should start as Finder's own preference has it, if an app of ours can read that. Nobody has looked on a Mac yet, so nothing is built for it, and `SETTING_ROLES` in `crates/diogenes-idiom-macos/src/standard.rs` says what is to be found out before M8's settings are.
    `verify` and `xtask/tests/nothing_held_back.rs` held the old default and hold this one. Where folders stand when an order is turned round is as it was, on top, and is ruled by 0069.
26. **Question 2: yes** (0019 D18), so "Ours until the owner agrees" and what was left of Deferred 1 are history. `gnome.collection.order-of-names` says `AsInFiles` and cites D18, Files and File Roller; the other three platforms keep our order.
    What GLib's order is depends on the language of the session, and in `C.UTF-8` every capital comes before the small letters. No desktop is set up so, so `tools/headless-run` has GNOME's sessions in `en_US.UTF-8` too, as KDE's are. `verify` has a pair in which the two orders differ: "readme (2).txt" stands behind "readme.txt" as in Files, and would stand before it in ours.
