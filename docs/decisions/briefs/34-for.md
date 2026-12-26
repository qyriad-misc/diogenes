# Brief for motion 34: the platform's storage owns the value of a setting

**Summary.** The platform's storage should own every setting on all four platforms, and the store should keep a copy that changes only when the storage has been read, because every one of the four can be changed, or locked, by somebody who never asks us.
The strawman has the right owner and five faults in its details: a script could wait for ever, two quick flips could lose one, a lock would hide a bad value, a refusal would need a parameter that a setting does not have, and KDE's dialog would freeze the window.
I mend all five below; the last I reproduced (3.2 s) and removed (0 ms) by running it.

## 1. The proposition, sharpened

| Strawman | Now | Why |
|---|---|---|
| A script is answered "when `SettingsRead` comes back with its value" | Each write has an id, and is answered by reading back | A write of the value that is already there need not be announced: dconf emits nothing if the change "has no effect" ([dconf-engine.c](https://gitlab.gnome.org/GNOME/dconf/-/blob/main/engine/dconf-engine.c), `dconf_engine_change_fast`). The script would wait for ever |
| `update` works out the new value of a flip | The write says `Flip`; the storage's side reads and writes | Two clicks in one turn would both read the old value |
| `SettingStanding { Default, SetByUser, Locked, Unusable }` | Two independent facts: can it be changed, and was something unusable stored | An administrator can lock in a value that does not fit. `SetByUser` cannot be known: KConfig removes the entry when the default is chosen (`ItemEnum::writeConfig`), GSettings keeps it (ran) |
| Refusals are `BadArgument` and `NotNow` | `SettingRefusal`, which names a setting | `BadArgument` holds a `ParamId`, and `OperationRefusal` an `OperationId`. A setting has neither |
| `KConfigDialog` as it comes | with a one-line override of `usrSave` | section 3 |
| "the store judges … on all four platforms alike" | alike in what is *used*; GNOME cannot say that it happened | `GSettings` hides it. I would rather say so than promise it |

```rust
// diogenes-store, src/setting/
pub enum SettingValue { Flag(bool), Choice(ChoiceId), Number(i64), Directory(Option<PathBuf>), Text(String) }

pub struct SettingState {
    pub value: SettingValue,                    // always fits the declaration
    pub unusable: Option<String>,               // what is stored, if it does not fit; `value` is then the default
    pub changeable: SettingChangeable,
}
pub enum SettingChangeable { Yes, LockedByAdministrator, NoStorage { because: String } }   // the last: 0010 D6.1

pub enum SettingChange { To(SettingValue), Flip, BackToDefault }

/// A realiser's side. UI thread only.
pub trait SettingStorage: Debug {
    fn read_all(&self) -> Vec<(SettingId, StoredSetting)>;     // raw; the store judges it
    fn write(&self, setting: SettingId, change: &SettingChange) -> Result<(), SettingNotWritten>;
}

// in
Message::SettingsRead { values: Vec<(SettingId, StoredSetting)> }                      // whoever changed it
Message::SettingWriteEnded { write: SettingWriteId, result: Result<(), SettingNotWritten> }  // after the SettingsRead it caused
Intent::SettingChangeRequested { setting: SettingId, change: SettingChange, origin: RequestOrigin }
// out: carried out by the realiser, as CarryOut is today
StorePlatformRequest::WriteSetting { write: SettingWriteId, setting: SettingId, change: SettingChange }

pub struct SettingRefusal { pub setting: SettingId, pub reason: SettingRefusalReason, pub message: String }
pub enum SettingRefusalReason { Undeclared, DoesNotFit, Locked, NoStorage, NotWritten }

ActionEffect::TogglesSetting(Setting<bool>)                                            // diogenes-ui-model
```

`WriteSetting` is a `StorePlatformRequest` and not an `Effect`, because the app supplies the effects' executor and the storage is the toolkit's.

**The rules.**

1. **Owner.** The storage, on all four. Only the page's *means* differ: `g_settings_bind`, `KConfigDialog`, Cocoa bindings, our own handlers on Windows.
2. **Every writer writes there**: page, action, script, `gsettings`, administrator. Every notice becomes `SettingsRead`. A notice is *posted*, never dispatched: GSettings emits `changed` inside the setter (ran).
3. **When it holds.** From the turn that has `SettingsRead`. Rows that must be sorted again come in a later turn, by the epochs of `0003`. A running job, and a dialog that is already open, keep what they began with: parameters are bound at the invocation.
4. **A value that does not fit** is replaced by the default, logged once by name, and not written over by us. `ARCHITECTURE.md` should say that GNOME cannot report it.
5. **Between versions**, ids are for keeps. A new meaning, or a narrower range, is a new id. A choice that is renamed gets an alias in the schema and in our table.
6. **An answer means "in effect", not "on disk"**, because that is what the platforms offer. dconf's writer returns "as if the value is already in the database"; `UserDefaults` "writes the value to disk asynchronously" ([Apple](https://developer.apple.com/documentation/foundation/userdefaults)).
7. **Whenever a settings surface opens, everything is read again.** This catches the writers of whom a platform says nothing.

## 2. Why the storage, and not the store

**The store cannot make the promise that ownership is.** An owner's value is the value until the owner changes it. An administrator's lock, `gsettings set` and `defaults write` change it without asking.
If the store were the owner, it would need all of the machinery above (notice, read, judge, lock) *and* a rule for who wins. With the storage as owner that rule has one line: the storage does.

**The platforms' own writes can be taken back.** dconf reports a write at once and, "if the write fails, we emit a change signal. From the view of the program it looks like the value was successfully changed but then quickly changed back again by some external agent" (dconf-engine.c, the comment at its head).
A store that follows the storage handles that with no code at all. One that believes itself shows a tick that is false.

**It keeps what `0004` D5.6 already chose.** `KConfigDialog` writes by itself. "Everything is an intent" either gives up Apply, Defaults, and the greying of locked controls, or runs the dialog as a form and rebuilds them.
A Plasma user knows those buttons. This is the project's thesis in small: the definition says what can be set, the platform owns how setting is done.

**One path still exists.** It is `SettingsRead`. No reader has to know who wrote.

## 3. What I ran

**KDE's dialog blocks the window** (KF 6.33.0, `k/k.cpp` in my scratch directory `litigation/34/`). `KConfigDialogManager::updateSettings` calls `save()`, which calls `KConfig::syncNow()` on the UI thread. That waits for a lock file for up to 45 s
([kconfigini.cpp](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kconfigini.cpp), `tryLockTimeout`). I held the lock for 3 s from elsewhere:

| | `updateSettings` returned after | The file afterwards |
|---|---|---|
| the skeleton as it is | **3223 ms** | written |
| the skeleton with the override | **0 ms** | written, by KConfig's writer thread |

```cpp
bool usrSave() override { config()->syncLater(); return false; }   // `false` stops save() before syncNow()
```

`syncLater` is new in KF 6.33, which is our floor (`0004` amendment 23). `updateSettings` ignores what `save()` returns and emits `settingsChanged` either way ([kconfigdialogmanager.cpp](https://github.com/KDE/kconfigwidgets/blob/v6.33.0/src/kconfigdialogmanager.cpp)).
It is a trick: it says "not saved" to mean "being saved". A comment must say so and a test must hold the lock. The generated binding has to offer the virtual `usrSave`; I did not check that it does.
Without the trick, the roadmap's "nothing blocks the UI thread" is false on KDE under *any* design that lets the dialog save.

**The raw text survives KDE's clamping.** With `level=99` stored and 9 the most, the skeleton's item read 9; `KConfigGroup::readEntry("level", QString())` read `99`. For a choice that is gone the item read the first and the group read `gone`. Saving another setting left both alone.
So the KDE realiser reads the *group*, and all judging happens in the store. "One stored value reads as two things, by platform" is gone.

**GNOME refuses at the door** (GLib 2.80). With `range` and `choices` in the schema, `gsettings set` answered "The provided value is outside of the valid range", exit 1. Without them it stored 99.
So the schema keeps them. The price is that a value left over from an older version becomes the default and nobody can be told. Refusing a mistake while the person is typing it is worth more than reporting it later, and rule 5 makes the leftover rare.

## 4. Worked example: "Group folders first"

A `Flag`, on a page and as a checkable action: `ActionEffect::TogglesSetting(GROUP_FOLDERS_FIRST)`. Two archives are open.

1. The action is invoked. `update` checks that the setting is changeable, asks for `WriteSetting { Flip }`, and **changes nothing**.
2. The realiser writes, reads back, and posts `SettingsRead`, then `SettingWriteEnded`.
3. In that turn the tick moves in every window, and each document asks for a derivation. The rows come as a `Permuted`.

| | From the page | From outside, while it runs |
|---|---|---|
| GNOME | `g_settings_bind` to an `AdwSwitchRow`; at once | `gsettings set …`: `changed`, the switch and the rows follow |
| KDE | a check box; at Apply, all changes in one `SettingsRead` | `kwriteconfig6 --notify`: `KConfigWatcher`. Without `--notify`: when the settings next open |
| macOS | a check box bound to the shared defaults controller; at once | `defaults write …`: key-value observing, which "reports all updates to setting values, regardless of which process made the change" ([Apple](https://developer.apple.com/documentation/foundation/userdefaults/didchangenotification)) |
| Windows | a toggle switch whose handler writes the registry; at once | `regedit`: `RegNotifyChangeKeyValue`, armed again after each notice |

**Which documents?** All that are open. The owner's words (`0019` D12) are about "the portable sort order (… digit runs by value, case-insensitive, no folders-first)", which a preference may override. I read that as *how names compare*. `Intent::SortRequested` is *which column*, for one document.
They do not compete, so a click on a column's header writes no setting.

**Why a separate effect** and not `Toggles`: one lasts as long as the process (`0025` item 4.1), the other is the user's for good and can be locked. A definition should say which it means. A locked one is shown ticked or not, and disabled.

## 5. Worked example: a script, and an administrator

`when-a-file-manager-opens` is the `Choice` that `0013` promised, with a choice for each `OpenDisposition`. A script sets it to `extract-smart`.

- **It fits.** Written, read back, answered. If it was `extract-smart` already, it is answered all the same.
- **`extract-clever`.** `DoesNotFit`, before anything is written: *"`when-a-file-manager-opens` cannot be `extract-clever`. It takes `browse`, `extract-beside`, `extract-smart` or `ask`."* Not clamped (`0015` D3.3).
- **An administrator has set it.** `Locked`: *"… is set by this computer's administrator and cannot be changed here."*

| | How we know | What the page does |
|---|---|---|
| GNOME | `g_settings_is_writable` is false | `g_settings_bind` makes the row insensitive |
| KDE | the entry is immutable (`[$i]`) | `updateWidgets` disables the control and its label |
| macOS | `objectIsForced(forKey:)` | we disable it, as Apple asks |
| Windows | a value under `Software\Policies`, machine first, then user | we disable it and say that the organisation manages it, as [Microsoft](https://learn.microsoft.com/windows/apps/get-started/line-of-business/policy-aware-settings) asks |

- **GNOME without its schema** is `NoStorage`, and the message names the file. Calling that "locked" would blame an administrator for a broken install.

The next double click in the file manager uses the new value, because `declared_default` and the open policy read `StoreState`. At a cold start `read_all` has run before the first input (`0017` item 7).

## 6. What is generated, and where Windows keeps it

- **Ahead of time:** only `.gschema.xml`, because only `GSettings` must have something before it runs. Our ids are kebab-case already, which is what `glib-compile-schemas` demands of keys.
- **In every plan:** the settings surface, its pages and rows. For each: control, label, key, when it takes effect, `because`.
- **"Back to the default"** removes the stored value (`g_settings_reset`, `revertToDefault`, `removeObject(forKey:)`, deleting the registry value), so a later version's better default reaches that person.
  A script can always ask for it. A page offers it only where the platform's pages do, such as KDE's "Defaults".
- **Windows:** `HKCU\Software\<vendor>\Diogenes`, policy read over it, never copied into it. `ApplicationData.Current` needs identity, and `0005` D8.2 has one program with and without.
  Microsoft redirects HKCU writes for *virtualized* packages, and its pages differ on which those are. Ours is packaged with external location, `win32App` ([types of app](https://learn.microsoft.com/windows/msix/desktop/desktop-to-uwp-behind-the-scenes)).
  I read that as not redirected. **Not run**: M8 should write a value with identity and read it without.

## 7. Objections

**"There are two write paths, so an order can be lost."** There are several writers whatever we do. The order that counts is the storage's, and there is one storage.

**"An action's effect is delayed."** By a turn, without a frame that shows something false. The alternative shows the tick first and may have to take it back.

**"A page's change does not pass `update`, so the store cannot refuse it."** It has nothing to refuse. The control offers only what the declaration admits, and the platform greys what is locked. A rule *between* two settings would need more; `SettingDeclaration` cannot state one, and no setting so far wants one.

**"KDE hears nothing without `Notify`."** True, and under the other design too. Our own items get `setWriteFlags(Notify)`. For the rest, rule 7.

## 8. Costs

1. **On GNOME an unusable value is silent.** An exception to CLAUDE.md's "never swallow an error", made by the platform and recorded.
2. **A failed write on KDE is late.** KConfig logs a warning and stays dirty; no signal says so. After `syncLater`, a script has been told "in effect" and the next start may differ. The realiser can look at `isDirty()` when it quits, and log it.
3. **Open edits in KDE's dialog.** If the value changes outside while edits are unapplied, `updateWidgets` would discard them. We call it only while `hasChanged()` is false, so Apply then wins.
4. **KDE's dialog would show a clamped 9 where the store uses the default 5.** After `load()` the realiser sets such an item to the store's value. Apply then replaces the bad value with what the person saw. By reading; not run.
5. **Four small storages** instead of one effect. Each is a read, a write and a notice, and the store-as-owner design needs the same three.
6. **A test must say after what.** "In the next turn" becomes "in the turn that has `SettingsRead`". A fake `SettingStorage` with a switch for *equal writes are silent* and one for *the write is taken back* covers what dconf does.

**Not verified:** anything on macOS or Windows beyond their documentation; dconf itself (read, while GSettings was run on the keyfile backend).
