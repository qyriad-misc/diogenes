# Motion 36, against: the platform says its habit in its plan, and it does not redefine a word a person chooses by

**Summary.** A default may differ by platform; I do not defend one default for all four. The proposition writes the difference in the wrong place, a table of platforms in the definition with no reason beside it, and its second item makes the setting "2 before 10" also move names that have no digit in them.
I propose that the definition says *what the setting is about*, that a rule of each platform gives its default with a `Because`, that the plan carries it to the store and to the schema, and that a platform's order of names replaces both of a person's choices or neither.

## What I concede

- **Defaults may differ.** Folders first is what a person sees first, and Dolphin, Ark and Files all have it so. The test in `VISION.md` is that a long-time user cannot tell.
- **The four values of item 1** are what the evidence supports: on for KDE, GNOME and Windows, off for macOS. That contradicts words the owner used (`0019` D12), so they confirm it. Until then: off everywhere.
- That two Linux file managers disagree is no reason to follow neither (`0047`, on `0003` no. 64). KDE and GNOME are two platforms.
- GNOME should get Files' order of names, in a form that works. The proposition's does not.
- `offered_on` already puts `PlatformSet` in the definition, so a platform's name there is no taboo in itself. My objection is to *habits* there.

## Where the proposition goes wrong

### 1. GNOME: somebody asks for "10 before 2", and `#notes#` jumps to the top

`0047` item 10 gives people a choice with two values, "2 before 10" and "10 before 2". `NameOrder::Portable` stands for the first. The second, `DigitByDigit`, is documented in `order.rs` as "Otherwise as `PortableNaturalOrder`, **whatever the workers were given**", and `present.rs` builds it so.

Item 2 puts GLib's key under the first choice and says nothing of the second. So on GNOME the switch changes two things: how digits count, and the whole order of everything else.

I ran it with 43 names of the kind found in source archives and photo folders (`README.md`, `_config.yml`, `photo-edit.jpg`, `src-tauri`), **none with a digit**. The switch ought to move none of them.

| Of 43 names without a digit (903 pairs) | |
|---|---|
| pairs that turn round between GLib's key and ours, so when the switch is flipped | **114** |
| rows that stand elsewhere afterwards | **37** |

`~backup` goes from between `ab.txt` and `build` to the very end; `#notes#` from between `MyFiles.zip` and `package.json` to the top; `photo.jpg` from before `photo copy.jpg` to after `photo-edit.jpg`. The label promised something about 2 and 10. A person who dislikes the result has no way to find out what they did.

(Run: `/tmp/claude-0/s/696068242576/scratchpad/litigation/36a/flip.py`; GLib 2.80.0, glibc 2.39, `en_US.UTF-8`. That is older than the project's pin; the mechanism does not depend on it. Our order was reproduced for ASCII only.)

The name goes wrong with it. A variant called `Portable` that holds the one order that is *not* portable hides its intent, which `CLAUDE.md` calls the most important property of code.

### 2. Windows: the default changes, and the review shows nothing

`0001` D3.3 makes the diff of `plans/` "the review surface for 'what did this change do to each platform'". D3.2 wants every node that results from a decision to carry `because`. `0045` section 7 lists what a plan has for each row of settings: setting, control, words, `because`. Not the default.

So suppose somebody edits `default_elsewhere` and Windows is dropped from the set by accident. Folders and files are mixed for every Windows user. `plans/windows/` has no difference. Only GNOME has a generated file that would show such a change, its schema.

And Windows is where a reason is needed most. The motion's evidence for Explorer is users' accounts and a third-party patch, and it says "Microsoft's own page was not found". The idiom crates have a way to write that down: `windows.action.role-settings` and its neighbours carry a `cites`, and some of those say "no source found". A `(PlatformSet, ParamConstant)` has nowhere to put it. `xtask plan --explain windows group-folders-first` could not answer.

### 3. Every app would write it again

"The app is the vector; the abstraction is the experiment." With `default_elsewhere`, what the library has learned about four platforms sits in `apps/archiver/definition/src/settings.rs`. The next app with a list of files starts from nothing.

The words differ by platform along with the value, which shows that this is an idiom and not a constant:

| | What the platform calls it |
|---|---|
| Files | "Sort _Folders Before Files", a switch row ([nautilus-preferences-dialog.blp](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/resources/ui/nautilus-preferences-dialog.blp)) |
| Dolphin | "Folders First", in the Sort menu ([dolphinviewactionhandler.cpp](https://raw.githubusercontent.com/KDE/dolphin/master/src/views/dolphinviewactionhandler.cpp)) |
| Finder | "Keep folders on top", with "In windows when sorting by name" ([Apple](https://support.apple.com/guide/mac-help/mchlp1745/mac)) |
| ours | "Group Folders First" on all four (`wording.rs`) |

`default_elsewhere` settles one of these and leaves the other for a second mechanism. One rule can give both.

### 4. The same kind of question has been ruled

`0047` item 9, by a single judge without advocates: does case count in the filter? The ruling: "**Each plan says it** … with its `Because`", because it "is a habit of the platform", and the field "has no default in the plan", so that nobody can forget it. Whether folders stand first is the same kind of habit. The proposition would have one habit in the plan and its neighbour in the definition, with no principle to say where the third goes.

### 5. A smaller one: two answers can be written

`&[(PlatformSet, ParamConstant)]` admits GNOME in two rows with two values, and a row for a platform where the setting is not offered. Each needs a check. A resolver returns one value.

## The alternative

**1. The definition says what the setting is about.** A hint: "a fact only the author knows, in words no platform owns" (`diogenes-ui-hints`).

```rust
// diogenes-ui-hints. Closed: a new member does not compile until each of the four idiom crates answers it.
/// A setting that people know from their file manager, so that its platform has a habit for it.
pub enum StandardSettingRole {
    /// Folders stand before files in every list.
    FoldersBeforeFiles,
}

// diogenes-ui-model
pub struct SettingDeclaration {
    /* … */
    pub role: Option<StandardSettingRole>,
    /// What it is until the person sets it, where the platform has no habit for its role.
    pub default: ParamConstant,
}

// apps/archiver/definition/src/settings.rs: no platform is named
SettingDeclaration {
    label: PHRASE_GROUP_FOLDERS_FIRST,
    role: Some(StandardSettingRole::FoldersBeforeFiles),
    ..SettingDeclaration::new(GROUP_FOLDERS_FIRST.id())
}
```

**2. Each platform answers in its table**, beside its roles for actions:

```rust
// diogenes-idiom-gnome/src/standard.rs
setting_role(StandardSettingRole::FoldersBeforeFiles, "Sort Folders Before Files", ParamConstant::Flag(true), GnomeRule::new(
    "gnome.setting.folders-before-files",
    "Folders stand before files until somebody turns that off, as in Files.",
    "https://gitlab.gnome.org/GNOME/gtk/-/raw/4.22.0/gtk/org.gtk.gtk4.Settings.FileChooser.gschema.xml",
)),
// windows: Flag(true),  cites: "no page of Microsoft's found; users' accounts: https://learn.microsoft.com/…/3841621/…"
// macos:   Flag(false), cites: "Apple names the option and not its default; two accounts say off: …"
```

An app that knows better overrides it by name and with a reason (`0001` D5.2). Today `supersede.rs` answers `DeclaredRef::Setting` with `NothingToChange`; that arm gets its content here.

**3. The plan has one default for every setting offered there**, also for those that no page shows:

```rust
// diogenes-plan, in each of the four plans
pub setting_defaults: Cow<'static, [SettingDefaultPlan]>,

/// What a setting is until the person sets it.
pub struct SettingDefaultPlan { pub setting: SettingId, pub value: ParamConstant, pub because: Because }
```

Without a role the resolver copies the declared default, under a rule that says so. Conformance: exactly one for each setting of `SettingsDeclaration::offered_on(platform)`, and it fits the setting's type.

**4. The store is told; it does not learn about plans.** `diogenes-store` has no dependency on `diogenes-plan` and gets none.

```rust
// diogenes-store
/// One for every setting offered here. Made only by a check against the definition.
pub struct SettingDefaults(BTreeMap<SettingId, SettingValue>);
impl SettingDefaults {
    pub fn new(definition: &AppDefinition, platform: Platform, values: impl IntoIterator<Item = (SettingId, ParamConstant)>)
        -> Result<Self, SettingDefaultsProblem>;       // Missing(id), DoesNotFit(id), NotOffered(id)
    /// For a test that has no plan.
    pub fn as_declared(definition: &AppDefinition, platform: Platform) -> Self;
}

// apps/archiver/gnome/src/main.rs, which names GNOME_PLAN already
ArchiverComposition::new(Platform::Gnome, GNOME_PLAN.setting_defaults(), waker, jobs, settings)
```

`SettingState` keeps its default as a field. The code that changes is small: `declared.default` is read in two places in `setting/state.rs` and one in `application.rs`. `0045`'s order stays: the person's value, then what lies `beneath`, then this. `SettingsForm` and "back to the default" go through `without_the_persons_own` and need nothing.

**5. The schema comes from the same value.** `emit_gnome_gsettings_schema` already takes the plan and the definition. It writes `<default>` from the plan. Store and schema cannot disagree, because both read one checked-in table, and a stale one does not build (`0001` D3.5).

**6. The order of names: both choices or neither.**

```rust
pub enum NameOrder { #[default] NumbersByValue, DigitByDigit }        // the wire ids of `order-of-names`; no `Portable`

/// One way with letters and marks, and both ways with digits. Two names without a digit
/// stand the same way round in both.
pub struct NameCollations { pub numbers_by_value: Arc<dyn TextCollation>, pub digit_by_digit: Arc<dyn TextCollation> }
impl NameCollations { pub fn portable() -> Self; }
```

The plan says which pair, with its `Because`: `GnomeNameOrder::AsInFiles` or `Portable`. GLib has no function for the second half, but it can be made from a public one. Split at dots and digits as `g_utf8_collate_key_for_filename` does ([gunicollate.c](https://gitlab.gnome.org/GNOME/glib/-/raw/main/glib/gunicollate.c)), give each piece to `g_utf8_collate_key`, and let each digit stand for itself. I tried it (`36a/pair.py`): for the 43 names the two keys are **equal byte for byte**, `v1.10` comes before `v1.9`, and `part10` before `part2`. The property in the comment is a test that every pair must pass.

If M3.G does not build the pair, GNOME keeps ours for *both*. It must not ship half.

## The motion's five points

| | |
|---|---|
| 1. May a default differ? | yes |
| 2. Who says it? | the platform's rule, with its `Because`; the plan carries it. The store is given the values, and the schema is written from them |
| 3. `group-folders-first` | on for KDE, GNOME and Windows; off for macOS. **For the owner to confirm**; until then each rule says off |
| 4. Files' order on GNOME | yes, as a pair. The two choices keep their names and mean what they say. Also for the owner, who called ours perfect |
| 5. A default that changes later | whoever set something keeps it. Whoever did not follows the new one: that is what "not set" means. The same id, since the meaning is the same (`0045` point 5). The diff of `plans/` shows it, and the release notes say it |

## The same scenarios again

- **GNOME, "10 before 2".** Names with digits move. The 43 do not.
- **Windows, a default lost by accident.** The rule table is exhaustive over the role, so there is no set to fall out of. If somebody changes the value, `plans/windows/plan.rs` shows `Flag(true)` becoming `Flag(false)`, beside the reason it contradicts.
- **M3.D, E and F side by side.** `0047` item 10 worries that a change by one package to the shared definition changes the others' pages and GNOME's schema. Here the role is declared once, before them, and each then writes its answer in its own crate.

## What it costs, and what stays open

- **More parts than one field:** a hint, a row in four tables, a list in four plans, an argument to the composition. The settings plans are not written yet, so nothing is torn out.
- **An order that depends on the locale cannot be held by a test on another host.** True, and true of the proposition too. In a Swedish session `ärta.txt` comes after `zebra.txt`, and in an English one before it (ran). The property of the pair can be tested in any locale; agreement with Files is an experiment on GNOME.
- **A user of Files who has turned folders first off** still gets it on from us, under either design. Files reads GTK's own key for it ([nautilus-list-view.c](https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/src/nautilus-list-view.c)). Following that key would be more native still, but I would not promise it: our floor is Flatpak, and GNOME's settings portal passes on a fixed list of schemas in which `org.gtk.*` is not ([settings.c](https://gitlab.gnome.org/GNOME/xdg-desktop-portal-gnome/-/raw/main/src/settings.c), read). If it turns out to be reachable, a plan's rule can become a policy, as `KdeActivationGesture::SystemSetting` is. A constant in the definition cannot.
- **When GNOME's value turns on.** Until M3.G, GNOME shows every entry side by side under its whole path. Folders first would put all folders of an archive before all of its files there. Files itself turns the option off in search and in Recent, where its lists are flat ("Always treat directories as normal items in search and recent", same file). So the value should take effect with M3.G's folders and not before.
