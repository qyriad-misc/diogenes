# Decision 0045: The store decides what a setting is, the platform's storage remembers it, and a change by somebody else wins

## Status

Decided 2026-12-27; litigated (motion 34; briefs `34-for.md`, `34-against.md`). A synthesis, on the frame of the brief against. From the brief for:
the lock and the missing schema told apart, reading again when a settings surface opens, and the refusal that names its setting.
Three things are the judge's: a storage thread on GNOME too, reading back as the proof of a write, and what lies *beneath* a person's value.
Settles what `0010` D6.3, `0015` D3.5, `0017` item 7 and `0025` item 4.2 left open. Amends `0003` D8.2 and one half of `0004` D5.6 (section 4). Not built.

| Point of the motion | Ruling |
|---|---|
| 1. Who owns the value | the store owns what is in force, the platform owns what is remembered. The same on all four |
| 2. A change from outside | `Message::SettingsObserved`. It wins. Where a platform says nothing, we read again when a settings surface opens, and on KDE also when the app is activated |
| 3. When a change holds | at once, in the `update` that takes it. Rows follow in a later turn. A job keeps what it began with |
| 4. A stored value that does not fit | what lies beneath it is used; logged once; not written over by us. On GNOME nobody can know, and the record says so |
| 5. Between versions | ids are for keeps; a new meaning, type or narrower bound is a new id. No migration code |
| 6. An action may flip a setting | yes: `ActionEffect::TogglesSetting`. In the store it is the same change as a page's |
| 7. A script | refused at once by name, or answered when the storage has answered |
| 8. What is generated | the GNOME schema alone. Windows: `HKCU\Software\me.qyriad.Diogenes\Settings`, policy read over it |
| 9. Back to the default | a change of its own: `SettingTarget::Default` |

## Decision

### 1. The types

```rust
// diogenes-store/src/setting/
pub enum SettingValue { Flag(bool), Choice(ChoiceId), Number(i64), Directory(Option<PathBuf>), Text(String) }

pub enum SettingTarget { Value(SettingValue), Default }        // `Default` removes what the person stored
pub struct SettingChange { pub setting: SettingId, pub to: SettingTarget }

/// What the storage holds of one setting, judged against its declaration by shared code.
pub struct ObservedSetting {
    /// The person's own value.
    pub stored: StoredSetting,
    /// What would be read without it: an administrator's value, forced or as a default. `Nothing`: the declared default.
    pub beneath: StoredSetting,
    pub changeable: SettingChangeable,
}
pub enum StoredSetting { Nothing, Value(SettingValue), DoesNotFit { stored: String } }
pub enum SettingChangeable { Yes, LockedByAdministrator, NoStorage { because: String } }   // the last: 0010 D6.1

pub struct SettingState { in_force: SettingValue, seen: ObservedSetting, keeping: SettingKeeping }   // read through methods
pub enum SettingKeeping {
    Kept,
    Underway { write: SettingsWriteNumber, to: SettingTarget },
    /// In force until the process ends, and gone after that.
    NotKept { to: SettingTarget, because: String },
}

// in
Intent::SettingsChangeRequested { changes: Vec<SettingChange>, by: SettingChanger }        // one Apply is one intent
pub enum SettingChanger { SettingsPage, Script }
Message::SettingsKept { write: SettingsWriteNumber, outcomes: Vec<(SettingId, Result<ObservedSetting, SettingNotKept>)> }
Message::SettingsObserved { observed: Vec<(SettingId, ObservedSetting)> }
pub enum SettingNotKept { LockedMeanwhile(ObservedSetting), Failed { because: String } }

// out: not an `Effect`, whose executor is the app's. The running store hands it over right after the `update`.
pub struct SettingsWrite { pub write: SettingsWriteNumber, pub changes: Vec<SettingChange> }

/// What a realiser supplies when it makes the store. Called on the UI thread; no method but the first and the last may wait.
pub trait SettingStorage: Debug {
    /// Once, before the first input (0017 item 7).
    fn start(&mut self, declared: &'static AppDefinition, inbox: StoreInbox) -> Vec<(SettingId, ObservedSetting)>;
    fn keep(&self, write: SettingsWrite);          // answered by one `SettingsKept`, always
    fn read_again(&self);                          // answered by a `SettingsObserved`
    /// After the loop has ended: waits for what is underway, 10 s at the most. Returns what was not answered or not kept.
    fn finish(self: Box<Self>) -> Vec<SettingNotSaved>;
}

// diogenes-store/src/application.rs
impl StoreView<'_> { pub fn setting<T>(&self, key: Setting<T>) -> T; pub fn setting_state(&self, id: SettingId) -> Option<&SettingState>; }
StoreTurn { .. pub settings_changed: Vec<SettingId> }              // the value, the lock or `keeping`

OperationRefusalReason::Setting { setting: SettingId, because: SettingRefusalReason }      // `operation` is empty, as for a closing
pub enum SettingRefusalReason { Undeclared, DoesNotFit, LockedByAdministrator, NoStorage, NotKept }

// diogenes-ui-model/src/action.rs
ActionEffect::TogglesSetting(Setting<bool>)
```

### 2. The rule, a pure function in `update`

*What an observation comes to:* `stored`, if it fits and the setting is not locked; else `beneath`, if that fits; else the declared default.

1. **A change is asked for.** Every one in the list is checked first: declared and offered here, fits, not locked, has a storage, the app is not quitting (`NotNow`). One refusal refuses all, and names its
   setting. If they pass, each is in force *now*, `Underway`, in `settings_changed`, and one `SettingsWrite` goes out.
   - A synchronous read after `dispatch` sees it (`0003` D4.2). Two flips in one inbox give what one began with.
   - `Default` is in force as what `seen` comes to without `stored`.
   - Every setting that is `NotKept` goes along in the next write, whatever that is about.
   - If the setting is `Kept` and `seen` holds that target already, nothing is written and it is done.
2. **`SettingsKept`.** `Ok`: `seen` becomes what was read back. If the write is that setting's latest, it is `Kept` and what was read back is in force. `Failed`, if it is the latest: `NotKept`, and
   it **stays in force until the process ends**. `LockedMeanwhile`: the administrator's value is adopted.
3. **`SettingsObserved`.** `seen` is always replaced. If the new one differs from the old one *and* the setting is not `Underway`, what it comes to is adopted, over a `NotKept` too.
   Else it is no news. So our own echo does nothing, and an unrelated notice cannot undo a value that could not be kept.
4. **`NotKept` is said.** A script gets the refusal `NotKept`. A person gets a `StoreRefusalReport` (`0030`), once for a write, over the settings surface if one is open: *"“Group folders first” is on until you close this app. It
   could not be saved: the disk is full."* `NotKept` is the second exception, after `AnswerLost`, to "nothing was done"; its documentation says so. All of it goes in the log.
5. **`DoesNotFit`** goes in the log once for each stored text, with the setting, the text and what it takes. It is not overwritten until somebody changes that setting.

### 3. What every storage promises

1. **`keep` never waits for a disk.** Writes and reads happen in one place, in order: the storage thread. On macOS that place may be the main thread, because `UserDefaults` writes later by itself.
2. **What was written is read back, and only that is an answer.** `Ok` means: the call succeeded, the storage was waited for, and it then holds the target, or something that is neither the target nor what it held before (somebody else was quicker). `Failed` is everything else.
   A `true` from the platform is not enough: `g_settings_set` returned `TRUE` for a write that dconf then failed.
3. **A notice that arrives inside our own write is dropped.** The reading back covers it. Every other notice makes the storage read and post `SettingsObserved`; the notice's own content is not used.
4. **After `Failed`, the storage posts nothing about that setting of its own accord.** What it still remembers of the failed write is discarded first.
5. **The storage hands over raw text or a raw value, and shared code judges it** (`setting/judge.rs`): bounds, choices, flags. Nothing is clamped.
6. A folder whose name is not Unicode is refused as `DoesNotFit`, saying so. Three of the four storages hold text only.

### 4. Each platform

| | Where, and how a write is known to be kept | From outside | `beneath`, and the lock |
|---|---|---|---|
| GNOME | a thread with its own `GMainContext`, on which `gio::Settings` is made. `set_value` or `reset`, then `g_settings_sync`, then `user_value` | `changed`, `writable-changed` | `default_value`, or `value` if not writable; `is_writable` |
| KDE | a thread with a Qt event loop and its own `KConfig`. `KConfigGroup::writeEntry` or `revertToDefault`, with `Notify`; then `syncNow`; then `markAsClean`, `reparseConfiguration` and the entry as text | `KConfigWatcher` on that thread | `setReadDefaults(true)`, or the entry if immutable; `isEntryImmutable` |
| macOS | `set(_:forKey:)` or `removeObject`, then read. A disk that fails is never reported, and `Kept` cannot know it | key-value observing, not `didChangeNotification` | the value, if forced; `objectIsForced(forKey:)` |
| Windows | a thread that waits for its queue and the keys' events. The `LSTATUS`, then read | `RegNotifyChangeKeyValue` on the settings key and both policy keys, armed again *before* reading | the policy value: `Software\Policies\me.qyriad.Diogenes` in `HKLM`, then `HKCU`; locked if there is one |

- **GNOME without its schema:** every setting is `NoStorage`, with the sentence of `0010` D6.1. Not "locked": that would blame an administrator for a broken installation.
- **Windows values:** a flag is a `REG_DWORD`, a number a `REG_QWORD` (a `REG_DWORD` is accepted), the rest `REG_SZ`. Policy is never copied into the person's key. The identity package must declare `RuntimeBehavior="win32App"`,
  `TrustLevel="mediumIL"` and `unvirtualizedResources`, or an installation with identity keeps its settings in another place than one without.
- **KDE, an amendment to `0004` D5.6**, which this motion forces. It says that settings are stored "through a `KConfigSkeleton`". The *storage* uses `KConfigGroup` instead. A skeleton does not write an item that equals what it loaded, and it loads a
  clamped value: with 99 stored and 9 the most, a person who chooses 9 is told that it was saved, and the file still says 99 (ran). The other half stands: the dialog is a `KConfigDialog` over a `KConfigSkeleton`, and the file is the component's `rc`, with
  a choice by its wire id.

### 5. The pages

A page sends an intent, as every other control does. No `g_settings_bind`, no Cocoa bindings. On GNOME, macOS and Windows each control sends a list of one, at once. Controls follow `settings_changed`; one whose setting is not
changeable is disabled and, where the idiom has a place for it, says why.

**The KDE dialog is a form.** Its skeleton is over `KConfig(QString(), SimpleConfig)`, which is in memory and writes no file. It keeps Apply, Defaults, OK and Cancel.

1. It is made anew each time it opens, after `read_again()`. Each item's default is what the setting would be without the person's value. **For a setting that cannot be changed, the item's default is what is in force**: else "Defaults"
   moves a greyed control too (ran), and the Apply after it would be refused as a whole.
2. We grey what is not changeable. `updateWidgets` only ever disables, so it does not undo that.
3. On `settingsChanged`, the changes are the rows that differ from **what the form was last filled with**, not from the store: a row that somebody changed outside meanwhile is not ours to put back. A changed row that holds its default becomes `SettingTarget::Default`.
4. If a setting changes while the dialog is open, it is filled again if `hasChanged()` is false. If there are open edits, they stay, and Apply wins for the rows that were edited.

### 6. What a change does

- **Parameters.** `declared_default` reads `StoreView::setting` for `FromSetting`. A question that is open, a pending invocation and a running job keep what they were given.
- **How a file manager's open is taken.** The archiver reads `when-a-file-manager-opens` (`Choice`) for `OpenDispositionPolicy::from_file_manager`.
- **How rows are arranged.** `StoreApplication` gains a pure method, which the library calls when a document opens and after a setting changed:

  ```rust
  fn arrangement(&self, document: DocumentId, collection: CollectionId, view: StoreView<'_>) -> CollectionArrangement;
  pub struct CollectionArrangement { pub folders_first: bool, pub names: NameOrder }   // NameOrder: M3.A's, `Portable` first
  ```

  Where the answer differs, that `update` asks for a derivation, and the old rows stay until it comes (`0003` D7.2). It applies to **every open document**: it says how rows compare. `SortRequested` says by which column, is one document's, and writes no setting.
- **An action** with `TogglesSetting` flips what is in force, shows it as its tick, and is disabled while the setting is not changeable. Well-formedness: the setting is declared, is a `Flag`, and is offered wherever the action is.
  `Toggles` stays for what lasts as long as the process.
- **A script** is answered at `SettingsKept`, or at once if there is nothing to write. An endpoint that is delivered on the UI thread uses its platform's deferred reply (`0003` D8.3). It needs a way to say "back to the default", which a property cannot.

### 7. What is generated, and what a plan says

- **`.gschema.xml`**, checked in with its digest: keys are the setting ids; `b`, `x` with `<range>`, `s` with `<choices>`, and `s` for folders and text. The bounds stay in, so `gsettings set` refuses nonsense where it is typed. The price is that
  GLib then hides an old misfit from us, and a setting whose value was dropped looks like one never set.
- **Nothing** for the other three.
- **A plan** says for each surface whether a change is taken `AtOnce` or `OnApply`, and lists its pages, groups and rows; for each row the setting, the control, the words and `because`. It never names a binding.

### 8. The end of the process

`QuitDecided` does not wait for settings. When the loop has ended, and the windows are gone, the realiser calls `finish()` and logs what it returns, by setting and value. All ways out go through it.

## Why

**A notice is no answer.** The strawman waited for one, and the brief for repaired that with numbered writes that are read back. With that repair the two designs have the same parts. What is left is when a change holds, who writes from a page, and what a failure looks like.

**At once, because settings would else be the one kind of state that `dispatch` does not change.** A script that sets a value and then calls an operation whose default comes from it would run on the old one. The brief for moved the flip into the storage to save two clicks;
the general case stayed.

**From a page as from anywhere**, because then there is one place to refuse and one that hears of a failure, and it can be tested on Linux for all four. The dialog that a Plasma user knows is kept whole: it is the *form* that is native, and who
writes the file cannot be seen. On Windows there is nothing to bind to anyway.

**The storage still wins over us**, as the brief for insists. An administrator and `gsettings set` do not ask. What the store owns is its own answer until it hears of another.

**A value that was not saved stays**, because the person asked for it and it works. Flipping a switch back under their finger tells them that it does not. But it has to be said, and to say it one has to know. The `usrSave` trick returns at once and then
nobody hears of the failure; the brief for counts that among its costs.

**A thread on GNOME too.** The brief against left the small file of a Flatpak on the UI thread. The reason for a thread is the same there as on KDE, and it buys more: only a thread that may wait can call `g_settings_sync`, and only after that is dconf's answer true.

**`beneath`**, because neither brief could say what is in force after "back to the default". It is not the declared default if an administrator has set another without locking it.

## What was checked

By me on 2026-12-26 (UTC), in the project's Nix shell: KF 6.33.0, Qt 6 offscreen, GLib 2.90.1, dconf 51.0. Sources: `/tmp/claude-0/s/696068242576/scratchpad/litigation/judge34/` (`run.sh`, `k/k.cpp`, `g/g.c`, `g/d.c`).

| Claim | What I saw |
|---|---|
| KDE: a `KConfig` and its watcher work on a `std::thread` with a `QEventLoop` | yes. While another held the lock for 3 s, the longest gap between ticks of the UI thread was 9 ms; the write was done at 3.07 s |
| … and hear another program | `kwriteconfig6 --notify` in 25 ms |
| KDE says "changed" after a write that failed (against) | true. `sync` returned `false`, the notice came, and the object in memory said the new value until `markAsClean` and `reparseConfiguration`; then the file's |
| A skeleton does not repair a clamped value | 99 and `gone` stored; 9 and the first choice set; `save()` returned `true`; the file was as before. The cause is `mReference != mLoadedValue` in [kcoreconfigskeleton.cpp](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kcoreconfigskeleton.cpp) |
| "Defaults" in the in-memory form | moves a control that we had disabled; Apply then takes it. Section 5, rule 1 is my remedy, not run |
| GNOME: `GSettings` on a thread with its own context, file backend | works; signals arrive there. The rename that ends a write was held for 3 s: it was on that thread, `set` returned after 3 s, and the longest gap on the UI thread was 7 ms. (The file must exist already; a first write renames nothing) |
| … its write fails (against) | true: `changed` with the new value, then `FALSE`, then `changed` with the old one. Read straight after the `FALSE`, it still says the new value |
| dconf, which neither brief ran | a write that is in effect already: no notice (both briefs, by its source). A write that fails: `changed`, **`g_settings_set` returned `TRUE`**, and after `g_settings_sync` the person's value was gone. So the against brief's "the `bool` is the answer" is wrong on dconf |

Read:

- `updateSettings` ignores what `save()` returns; the lock is tried for 45 s ([kconfigdialogmanager.cpp](https://github.com/KDE/kconfigwidgets/blob/v6.33.0/src/kconfigdialogmanager.cpp), [kconfigini.cpp](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kconfigini.cpp)). `KConfigWatcher` calls
  `reparseConfiguration()` on its own thread at each notice ([kconfigwatcher.cpp](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kconfigwatcher.cpp)), so left on the UI thread it would read the file there.
- `g_settings_get_default_value` is "the value that would be read if `reset` were to be called" and heeds an administrator's default ([gsettings.c](https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gsettings.c)). `KConfig::setReadDefaults`: "all readEntry calls return the system-wide (default) values" (`kconfig.h`, 6.33).
- Apple: another process's change posts no `didChangeNotification`; key-value observing reports it; managed keys "can't" be changed ([didChangeNotification](https://developer.apple.com/documentation/foundation/userdefaults/didchangenotification), [objectIsForced](https://developer.apple.com/documentation/foundation/userdefaults/objectisforced(forkey:))).
- Microsoft: an app packaged with external location is the `win32App` type, and writes to `HKCU` are redirected for *virtualized* apps only ([types of app](https://learn.microsoft.com/windows/msix/desktop/desktop-to-uwp-behind-the-scenes)); the
  [template](https://learn.microsoft.com/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps) for such a package has all three declarations of section 4. Both briefs read this rightly; the one against says what to declare. One notice is one change ([RegNotifyChangeKeyValue](https://learn.microsoft.com/windows/win32/api/winreg/nf-winreg-regnotifychangekeyvalue)).
- The vendored KConfig units hold `KConfigGroup` only. Upstream's binding has `libkconfig`, `libkcoreconfigskeleton` and `libkconfigwatcher` in the same directory.

**Not verified:** anything on macOS or Windows beyond documentation; the storage thread through our Rust binding; `beneath` with an administrator's file on any platform.

## What the losing side got right

The brief for, in the order in which I would come back to it:

- **"The platforms' own writes can be taken back", and a store that follows the storage handles that with no code.** Here it takes `NotKept`, `seen` and a rule for each. If that rule turns out to have holes, following the storage is the way back.
- **A tick that is false for a moment is false.** We show a change before it is kept, and correct it by a sentence and not by the tick.
- **The platform's means carry behaviour we do not think of.** `g_settings_bind` greys a row and follows a lock by itself; `KConfigDialog` on the real file greys a control and its label. We write that by hand now.
- **`syncLater` with `usrSave`** is one line, and removes the freeze without a thread. It is the fallback if a second Qt thread proves unsound in our binding; its price is that failures are silent.
- **"Locked" and "no storage" are two things, and "cannot fit" is a third.** Adopted.

## Consequences for other areas

- **`0003` D8.2:** a change of a setting is answered when the storage has answered, not "at once for a state change". `StoreHandle` is made with a `SettingStorage`.
- **`0004` D5.6:** the storage is a `KConfigGroup`; see section 4. **`0038` item 6:** `new_config_skeleton` takes where it lies, and the dialog's lies in memory. The `KConfig` and `KConfigWatcher` units are to be vendored. The toolkit's functions ask for a `KdeUiThread`; what the storage needs gets a token of its own thread, and a waker for it.
- **`0030`:** `RefusalHearer::of` learns `Setting { .. }`: the person, or the caller.
- **M3.B** builds sections 1, 2, 5 (its shared part) and 6 with a `RecordingSettingStorage`, whose tests decide: a write that fails; a notice before, during and after a write; a lock that arrives meanwhile; two flips in one inbox; the same value again. Then it declares `group-folders-first` and `when-a-file-manager-opens`.
- **M3.D, E, F** give each plan a settings surface as in section 7.
- **M3.G and M3.H** each write their `SettingStorage`, and run the failures of the table above against it, with a held lock and with a file that cannot grow. "Nothing blocks the UI thread" is measured there.
- **M4.A and the interface ruling** need a verb for "back to the default". `C14` is untouched.
- **M8:** the Windows manifest's three declarations; a value written with identity and read without.
- **`ARCHITECTURE.md`** says that a misfit cannot be known on GNOME, nor a failed write on macOS: two exceptions to "never swallow an error", made by the platforms.
- **Research:** `gnome.md` and `kde.md` get the table above.

## Deferred / open

| Point | Settled by | Meanwhile |
|---|---|---|
| **1. Whether KConfig on a second thread is sound through the generated binding** | M3.H's first commit: the run of `k.cpp` cases 1 to 3, in Rust, under AddressSanitizer | build it so. If it fails: `syncLater` on the UI thread, with `isDirty()` looked at in `finish()` |
| **2. Which orders of names a person can choose**, besides folders first | M3.A, with each platform's collation | `Portable` alone, and no setting for it |
| **3. A choice that is renamed** | the first one. The schema language has `<aliases>`; the other three need the same table in `judge.rs` | it is not renamed |
| **4. A rule between two settings** | the first pair that needs one; `SettingsChangeRequested` already sees all changes of one Apply together | cannot be declared |

## Revisit if

- A setting is found in force that no storage holds and nobody was told, or a change from outside is found lost. Then the rule for two copies is not as simple as it looks, and the brief for has the simpler one.
- People change something on a page, are told that it was not kept, and do not understand what that means.
- A platform's settings page cannot be made to behave as its own do without binding to the storage, in a way that somebody can point at.
- Two processes of ours run at once and disagree for longer than a notice takes.

## Amendments

Nothing above this heading was changed.

### 2026-12-26: as built by M3.B

Sections 1, 2, 5 (what is shared of it), 6 and 8, in `crates/diogenes-store/src/setting/`, with the archiver's two settings. What started it are the owner's words on the order of names (0019 D12): "Perfect, but also allow a user
preference to override the sort order or to group folders first". Folders first is there. The sort order waits for M3.A (Deferred 2). Items 1 to 11 fill gaps; item 12 is a question.

1. **Rule 2, a storage that breaks its promises.** Section 3 has it answer once and in order. If one does not, nothing old may come back: for each setting an answer counts only if its write is later than the last one heard. With the rule as
   written, an older answer that came last put an old value into `seen`, and asking for that value again was then "nothing to write". A setting that an answer leaves out has failed, or whoever waits would wait for ever. An answer to a write that never was,
   and one that is given twice, do nothing and are logged.
2. **Rule 2, `Failed` after the notice of a lock.** The notice comes while the write is underway, and so is adopted by nobody; the write then fails without knowing why. As written the person's value stayed in force over an administrator's until the process
   ended. It is now as `LockedMeanwhile`.
3. **Rule 4, who is told of what.** Of a setting that only went along with the write: the log alone, since they have been told. Of a write that the same person has overtaken: the log alone, since the later one decides. A caller hears of
   their own write in any case, also if something else holds by now. `LockedMeanwhile` is told as the refusal `LockedByAdministrator`, to a person too: their switch goes back, and nothing else would say why.
4. **Rule 5, "once for each stored text",** is: whenever a text is found where another, or none, was found before. To remember every text that ever was would let somebody outside fill the store.
5. **What fits, where nothing said so.** A yes-or-no as text is one of the four words KConfig knows for each, in any case, and nothing else is a yes; as a number it is 0 or 1. A folder has to be a whole path, because any other is another folder
   with each place that the app is started from. No text and no folder has a NUL in it. What a storage hands over without having had it judged is judged once more.
6. **Section 1, names.** `StoreHandle::read_settings_again` and `finish_settings` are how a realiser reaches the storage; `finish_settings` can be called without harm by every way out. `StoreState::with_settings` is for a test without a running store. A storage finds what
   it has to hold with `SettingsDeclaration::offered_on(platform)`. A setting that the storage says nothing about at the start is `NoStorage`. One that is declared and not offered here reads as declared.
7. **Section 5, the form.** `SettingsForm` holds rules 1 and 3 without a toolkit: what each row was filled with, its default, and what Apply asks for. When to fill it again (rule 4) is the dialog's, which knows whether it has open edits.
8. **Section 6, how a file manager's open is taken.** The policy is consulted by the library, inside a scope that has no way to the application. So the archiver says with data which setting it is and what each choice means
   (`OpenDispositionSetting`), and `StoreApplication` gains no second method. A policy that a composition root states wins over the setting, as a caller who knows better.
9. **Section 6, folders first,** holds in either direction of the sort. `NameOrder::Portable` is the collation that the derivation workers were given, which is the portable one unless a composition root says otherwise.
10. **The archiver's settings** are on one page, `general`. `group-folders-first` is off, the order that the owner has confirmed. `when-a-file-manager-opens` has the two choices that the app can do, `show` and `extract-here`;
    "ask" and "the best place" come with who writes them (M5.B). A choice that is added is no new meaning, so the id stays.
11. **Until M3.G and M3.H** each desktop has a `NoSettingStorage`: defaults, every change refused, one line in the log. `xtask verify` knows that line; it goes with the later of the two packages.
12. **Open, for M3.D: the heading over `NotKept`.** 0030 section 4 has GNOME's alert say "This Was Not Done" over whatever names no archive. Over a setting that is in force and was not saved, that is false. The plan needs a heading for it before
    M3.G shows a page; nothing can bring it about before that. KDE says "Error" and is not affected.

### 2026-12-26: by M3.A, on "Deferred" 2

13. **A person can choose between two orders of names:** `NameOrder::Portable`, numbers by their value (`2` before `10`), which stays the default; and `NameOrder::DigitByDigit` (`10` before `2`), for names with digits in them that are no numbers. That is what people disagree about, and what Dolphin asks them. Everything else is the same in both.
    - **Not "as the file manager has it".** The two Linux file managers differ from each other more than ours does from either, and Qt gives nobody its key (`docs/research/order-of-names.md`), so the choice would mean something on one desktop of two. A composition root can still replace `Portable` by its platform's own.
    - **Not "case counts".** Dolphin has it as a third. Nobody has asked for it, and it can be added without a new meaning for the two.
    - The store has both. **The setting is not declared yet:** a `Choice`, on the page of `group-folders-first`, read in `ArchiverApplication::arrangement`. It belongs to whoever next changes the archiver's definition and its plans (M3.D is the first).

### 2026-12-26: by 0047, the second reading of these

14. **Amendment 2** is for `LockedByAdministrator` alone. A write that fails after the storage has said that it can store nothing is `NotKept`, and nobody is told of an administrator. Not built: M3.P (0047).
15. **Amendment 11:** M3.G and M3.H each take their own platform's line out of what `xtask verify` excuses, and not the later of them both.
16. **Amendment 12** is so of macOS and Windows too, and KDE *is* affected, where one Apply changes several settings. The words are in 0030 amendment 20.
17. **Amendment 13:** the setting is declared by M3.P, before D, E and F: `order-of-names`, with `numbers-by-value` ("2 before 10") and `digit-by-digit` ("10 before 2"). Whether a default may be a platform's own is motion 36.

### 2026-12-27: by M3.P, as built

18. **Amendments 14 and 17 are built.** `order-of-names` is on the page `general`, between the other two. `NameOrder::Portable` is `NumbersByValue`, and a composition root replaces the pair (`EntryPresentation::collations`) and never one half (0048 section 5).
19. **Section 2, "the declared default"** is what the store was told with `StoreState::with_setting_defaults`; without that, the declared one (0048 section 4).
20. **Section 6, folders first:** nowhere that entries lie side by side (0048 section 7). To change it there moves no row, and the change is claimed as `CellsChanged` with no span.

### 2026-12-27: section 7 on GNOME, in the plan (M3.D)

Items 21 to 25 fill gaps.

21. **The dialog is planned where an action presents it.** ~~GNOME holds Preferences back until M3.G, so `plans/gnome/` says `settings: none`~~ (until M3.G: amendment 50), though the settings are there and have their defaults. `xtask/tests/nothing_held_back.rs` shows the dialog and its three rows.
22. **"Where the idiom has a place for it, says why".** An administrator's setting says so in its row's subtitle. That nothing can be stored is said once, in the `AdwBanner` that a page can have since libadwaita 1.7, and not in every row.
23. **A choice is an `AdwComboRow`,** also of two. Files has a pair of toggles for two short ones; ours are not short in every language.
24. **Titles are in header capitals,** switches and lists alike, as in Files' own dialog. The guidelines want sentence capitals for a combo box, which would have "Group Folders First" above "Order of names". Rows of a dialog that *asks* follow the guidelines as before.
25. **A search button** is there from ten settings on. Ten is our own number.

### 2026-12-27: section 7 on KDE, in the plan (M3.E)

All fill gaps, and answer for KDE what items 21 to 25 answer for GNOME. Where the two differ, the sources are in `docs/research/kde-idiom-rules.md`.

26. **The dialog is planned where an action presents it,** as on GNOME (item 21 above). It takes changes `OnApply`, has KDE's four buttons and no "Help" (there is no handbook: 0019 D10), and is not modal, as Dolphin's; Ark's is. A page alone has no list of pages beside it, as in Ark.
27. **A choice of three or fewer is radio buttons**, and one of more a combo box: the guidelines say so with that number, and both apps do it. A yes or no is a check box and no switch, because it holds only with "Apply".
28. **Labels are written like a sentence**, as the guidelines want of all that stands in front of a control or beside a check box. GNOME's are in header capitals (item 24).
29. **"Says why":** under the control, in the place of its explanation. The guidelines put nothing that matters into a tool tip alone. It says "this system" where GNOME's says "this computer", also by the guidelines. That nothing can be stored is one `KMessageWidget` at the top of the page.
30. **Closing the dialog with open edits asks nothing**, as `KConfigDialog` does not. Dolphin's own dialog asks whether to save.

### 2026-12-27: section 7 on macOS and Windows, in the plans (M3.F)

These fill gaps. Nothing here has been seen on either system.

31. **Both take a change at once,** as GNOME. The dialog that has to be confirmed is KDE's alone.
32. **macOS** has a window of its own with a pane for each page, by the guidelines. Of one pane its title is "Diogenes Settings". A yes or no is a checkbox; a choice of up to five is radio buttons, of more a pop-up button. Labels are written like a sentence.
33. **Windows** has a frame with one column of cards. A yes or no is a toggle switch, and every choice a drop-down list: Microsoft allows radio buttons for up to five, but a card has room for one line.
34. **"Says why":** macOS "This setting has been configured by a profile.", Windows "This setting is managed by your organization.", in the row. ~~The words are ours.~~ (Windows' are: amendment 52.)
35. **About, on Windows.** Microsoft's page wants it at the bottom of the settings page. 0005 D6.3 gives it a frame of its own, and that is what is planned. **For whoever confirms these.**

### 2026-12-27: as built on KDE (M3.H)

36. **Deferred 1 is settled: KConfig on a second thread ~~is sound~~ through the generated binding.** (What was found: amendment 53.) The thread has a `QEventLoop`, a `KSharedConfig` and its `KConfigWatcher`; it is woken by `postEvent`. The cases of the judge's `k.cpp` are in the realiser's `tests/settings.rs` and in `verify kde`. Under valgrind, in place of AddressSanitizer, two of them make no error.
    **One condition:** the process must not end while that thread is still in KConfig, or it crashes among the static objects. So everything ends by `finish_settings`. If another program holds the lock for more than its 10 seconds, that is not kept (not seen; read).
37. **Section 4, where:** group `[General]` of `<component>rc`, one for all settings, so that one that goes to another page is still found. `KConfig` has the kiosk marks and the files of the system beneath by itself.
38. **Section 3, rule 2, "why":** `KConfig::sync` says only that it failed. The storage then tries to write a file beside it, and says what the system says to that: no room, read only, not allowed, no such folder.
39. **Section 5, the form:** a row that cannot be changed any more says nothing to "Apply". Otherwise a lock that came while somebody was editing would have the whole refused, for a control that is grey by then.
40. **Access keys** in the dialog are KDE's to give (`KAcceleratorManager`), none twice: in a form of our own nobody else does it. The plan has a least width for it, Dolphin's 540.
41. **A row of the form is wide enough for its line.** What explains a setting is one line and does not break, as in Dolphin's pages; a longer one makes the dialog wider. A long translation would want another answer, which is for whoever brings the first.

### 2026-12-27: sections 3 to 5 on GNOME, as built by M3.G

Items 42 to 47 fill gaps. **Item 48 is a question.**

42. **Section 3, item 4, "discarded first".** GLib's file backend keeps in memory what it could not write. So what was there before is set again, and what comes of that is not asked.
43. **Section 4, `reset`** does not say that it failed. So the default is written first, which can fail, and then the value is removed.
44. **Section 4, `beneath`** is always a value on GNOME, never `Nothing`: a distribution can change a default of the schema (`.gschema.override`), and then the schema's word and the plan's differ.
45. **Rule 4, "over the settings surface".** The alert is on the dialog, also when that is by itself without a window. If the dialog has been closed by then, the alert is by itself, since a page's change was made in no document (0030 item 4).
46. **Why it was not saved** GLib does not say. `GnomeRefusalsPlan::setting_not_written` has the words, with the two likeliest reasons. The banner without a schema now also covers one of another version, and says to install the app again; the log says which file, and where it was looked for.
47. **There is one dialog for the application,** as in Files: asked for in another window, it goes there. A row that is locked is passed over by the arrow keys, and if every row is, the dialog's close button has the keyboard.
48. **Not told apart: a lock, and a settings folder that cannot be written.** ~~GLib has one answer for both~~, so on GNOME the second says "The administrator of this computer has set this". **Wrong: amendment 49.** The words could blame nobody ("This cannot be changed on this computer"), and then would not help whoever *has* an administrator.

### 2026-12-27: by the second reading of M3

49. **Amendment 48 is wrong: the two can be told apart.** `g_settings_is_writable` alone has one answer, but it depends on where GNOME keeps the settings, and our storage knows which it is (`for_another_thread` in `setting_storage.rs`).
    - **dconf, the ordinary desktop.** It does not look at the person's folder. It says "not writable" for a lock, or for a profile without a database of the person's, and both are an administrator's doing (`dconf_engine_is_writable_internal` in [dconf-engine.c](https://github.com/GNOME/dconf/blob/main/engine/dconf-engine.c);
      the person's source is always `writable = TRUE` in [dconf-engine-source-user.c](https://github.com/GNOME/dconf/blob/main/engine/dconf-engine-source-user.c)). There the sentence is not false.
    - **The file backend, as inside a Flatpak.** It says so if its folder cannot be written or entered, *or* if the key is in the file `locks` of the system's settings ([gkeyfilesettingsbackend.c](https://github.com/GNOME/glib/blob/2.90.1/gio/gkeyfilesettingsbackend.c),
      `g_keyfile_settings_backend_get_writable`, `…_keyfile_writable`). The first can be asked of the folder itself, by `access::can-write` and `access::can-execute`.

    It also runs against what was ruled: section 4 forbids "locked" where that "would blame an administrator for a broken installation". So a key that is not writable while that folder cannot be written is to be `SettingChangeable::NoStorage`, with the folder in `because`, and amendment 48's question about the words falls away.
    **The code is not mended yet** (`GnomeStoredSettings::read`). (Reader A. Read and not run: dconf at `main`, GLib at 2.90.1.)
50. **Amendment 21, "`settings: none`",** was so until M3.G. GNOME's dialog is in the plan since (`plans/gnome/outline.txt`).
51. **Amendment 29, "nothing can be stored", on KDE:** the plan's advice, "Make sure that the folder for configuration files can be written to", is wrong whenever it is read. `KdeSettingStorage` answers `NoStorage` in two cases alone, before KDE was started and where its thread did not start. A folder that cannot be written makes a *write* fail, and that is told by itself. The words are to be changed. Not done yet.
52. **Amendment 34, "The words are ours",** is right for Windows. For macOS the rule's own comment says "Apple's own words" and cites a thread of Apple's forum (`crates/diogenes-idiom-macos/src/standard.rs`), so the two contradict each other. The thread could not be read by script, and nobody knows which is true. To be looked at on a Mac (`docs/research/macos-idiom-rules.md`, no. 10 of what is to be looked at).
53. **Amendment 36, "is sound",** says more than was shown. Deferred 1 asked for the cases under AddressSanitizer; two of them were run under valgrind, and **nothing was found under valgrind**. Neither tool looks for races between two threads, which is the question; helgrind or ThreadSanitizer would, with much noise from a Qt that was not built for it.
    What is built stays, and so does the way back that Deferred 1 names (`syncLater` on the UI thread) if a fault is found. The condition about the end of the process is real: a crash was seen (`docs/research/kde-binding.md`, trap 24).
54. **Amendment 46, the banner,** is also shown where the system did not let the storage's thread start, or where that failed. "A part of this app is missing or out of date. Install the app again" is false there. `NoStorage` has a `because`, which the banner does not use. To be mended together with item 49. Not done yet.

### 2026-12-27: the word mends that went with M3.Z

They carry out amendments 51 and 52.

55. **Amendment 51, KDE:** `no_storage` is "Settings cannot be changed, because what stores them could not be started. Quit the app and open it again." That is true of both causes.
56. **Amendment 38, why a setting was not saved, on KDE:** the clauses are in the plan (`KdeRefusalsPlan::setting_not_written`, rule `kde.refusal.why-a-setting-was-not-saved`), as GNOME's one is. The realiser finds out which holds and has no words of its own; `KdeSettingStorage::new` takes the plan. C16 holds each to naming the folder or the file that it is about.
57. **Amendment 54, GNOME's banner:** "Settings cannot be changed, because the app cannot store them. Quit the app and open it again. If that does not help, install it again." That was true of every cause and did not say which. M3.AA replaced it on the same day by a clause for each cause (amendment 60).
58. **Amendment 52, macOS:** the comment at the rule no longer calls the sentence Apple's own words, and says that nobody has looked.

### 2026-12-27: GNOME's storage and its page, as built (M3.AA)

59 to 61 carry out amendments 49 and 54. 62 changes how a row looks, and fills a gap. (55 to 58 are the word mends of the same day.)

59. **Amendment 49 is built.** Where the settings are in a file, a key that is not writable has its folder looked at, by `access::can-write` and `access::can-execute`, as GLib does it. If that is closed or not there, the setting is `NoStorage` and `because` names the folder. In dconf "not writable" is a lock, as before. If there is a lock and a closed folder, the folder is said; the lock shows once that is mended.
    Seen under test with a folder that goes, with a file in its place, and with a file `locks` of an administrator's, for which GLib's object has the property `defaults-dir`. Inside a Flatpak nobody has run it.
60. **Amendment 54, the banner,** says the reason that the store has: "Settings cannot be changed: {because}." The clauses are the plan's (`GnomeNoStorageWords`), one for each cause: an app that is incomplete, a part that did not start, a folder that is closed. So one text for every cause, which M3.Z's builder had put there meanwhile, is not needed on GNOME.
61. **What `NoStorage` says on GNOME is for a person alone.** Which schema was looked for, in which folders, and what the system said is a line in the log.
62. **Section 5, a choice.** An `AdwComboRow` has its value for a subtitle (`use-subtitle`), as in Files; at its end three letters of "Show Its Files" were left at 360 pixels. A setting with an explanation is then in a group of its own, and the explanation is that group's description. "Set by the administrator" stands there too.
    A combo box among other rows gives its subtitle up for that sentence, and has its value at its end while it is locked: at 360 that can be cut, as before.
    *2026-12-27, by the short second reading (M3.AB):* what 62 says of its reasons and of its look is mended. **"As in Files" is true of Files' `main` alone**: three rows of [its dialog](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/resources/ui/nautilus-preferences-dialog.blp) have `use-subtitle`, and nothing in the source of 51.1,
    the version that these records cite elsewhere, has it. And for a row that is alone in its group it moves the sentence of amendment 22 from the row's subtitle to over the row, which it does not say.
    **The group of an explanation has a title:** its own, or that of its one setting. Without one the exception ("An archive that is already open is shown in any case") was read before anything said of what. Looked at with and without, at 890 and at 360 pixels: with it the setting's name stands there twice, a line or two apart, and that reads better than a sentence about nothing.
    In Files each group with a description has a title. A screen reader has a name for the group by it. An app that wants other words gives the setting a group of its own, with a title.
    **A locked combo box among other rows keeps its value** in its subtitle and has the administrator's sentence in a second line, so nothing of it is cut at 360 any more.

### 2026-12-27: by the short second reading at the end of M3

63. **Amendment 62 is confirmed.** It fills a gap: nothing that was ruled says where the value of a choice stands, and a value cut to "Sho…" is no value. What it says of Files and of the look, and what it moves without saying so, is mended in the lines under it, and built. 55 to 61 hold. (Reader D.)

### 2026-12-27: by 0060 (not built: roadmap M8.Both-g)

64. **The four settings plans lose `locked` and `no_storage`.** The page reads `setting_locked` and `settings_not_stored` of the platform's refusals plan, so that the page and the alert say the same; `because` becomes a `ToldText`, a whole sentence (0060 section 4). The old text stands as history.

### 2026-12-31: by 0069 (not built: roadmap M8.Win-i)

65. **Amendment 9, "folders first, holds in either direction of the sort",** holds on GNOME, KDE and macOS. On Windows folders go below the files when the order is turned round, if a look at Explorer finds that it does so, or if no look can be had (0069 sections 1 and 5). Until M8.Win-i is built the code is as amendment 9 says. The old text stands as history.

