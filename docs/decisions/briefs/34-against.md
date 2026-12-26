# Motion 34, against: the store decides, the platform remembers

**Summary.** The proposition makes the platform's notice the only thing that changes a setting, but that notice does not say what it is taken to say: on KDE it does not come when nothing changed and does come when the write failed, and on GNOME's file backend it comes *before* the write.
I propose that a change made inside our app is one intent, decided in `update` and in force at once; keeping it is an effect with a numbered answer; and what somebody else wrote is a message of its own.
`KConfigDialog` stays, with its Apply and Defaults, as a form over an in-memory `KConfig`: I ran that, and it works.

## What I ran

Throwaway programs in `/tmp/claude-0/s/696068242576/scratchpad/litigation/34a/` (`k.cpp`, `g.c`), in the project's Nix shell: KF 6.33.0, Qt 6.12.1 (offscreen), GLib 2.90.1. A write was made to fail by setting the process's file size limit to zero.

| | KDE: `KConfigDialogManager` over a skeleton | GNOME: `GSettings` on the keyfile backend |
|---|---|---|
| Write the value it already has | `save()` returns true; **no** `configChanged`, no `settingsChanged` | `changed` is emitted |
| The write fails | **`settingsChanged` is emitted**; the item reads as the new value; the file has the old one | **`changed` first, reading as the new value**; then the call returns `FALSE`; later a second `changed`, and the value is gone |
| Another holder keeps the lock file for 5 s | **Apply blocks the UI thread for 6.3 and 6.4 s** (two runs) | not tried |
| 500 is stored, the maximum is 9 | the spin box shows **9** | not tried (the motion has it) |

The sources agree:

- [`updateSettings`](https://github.com/KDE/kconfigwidgets/blob/v6.33.0/src/kconfigdialogmanager.cpp) calls `save()`, ignores its `bool`, and emits. `save()` calls `syncNow()`, which writes on the calling thread ([kcoreconfigskeleton.cpp](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kcoreconfigskeleton.cpp)), and the lock is tried for up to **45 seconds** ([kconfigini.cpp, `lock`](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kconfigini.cpp)).
- `g_keyfile_settings_backend_write` calls `g_settings_backend_changed` *before* it writes the file, and writes it on the calling thread. That backend is preferred in a sandbox without dconf access ([gkeyfilesettingsbackend.c](https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gkeyfilesettingsbackend.c)), so it is a Flatpak's ordinary one.
- dconf emits nothing for a write that has no effect, and announces the others before the service has answered. If the service then fails, it announces again ([dconf-engine.c, `dconf_engine_change_fast`, `dconf_engine_change_completed`](https://gitlab.gnome.org/GNOME/dconf/-/blob/main/engine/dconf-engine.c)).

So "the storage says" is three different statements on three backends, none of which is "it is stored".

## Where the proposition goes wrong

**1. KDE: a script sets what is already set, and waits for ever.** A script sets "group folders first" to true, and it is true. By item 2, `update` "changes nothing" and the script "is answered when `SettingsRead` comes back with its value". Nothing is dirty, so there is no notice and no answer. dconf is silent too, by its source.
Comparing first mends this case and not the next: two scripts write different values close together, and Windows reports them as one change (`RegNotifyChangeKeyValue` "detects a single change"; one must call it again for the next: [Microsoft](https://learn.microsoft.com/windows/win32/api/winreg/nf-winreg-regnotifychangekeyvalue)). The first script's value never comes back.
A notice carries no name of who caused it. Recognising one's answer by its *resemblance* is not a protocol.

**2. GNOME, in a Flatpak with a full disk: a script is told "done", and it is not.** The new value comes back in `changed`, so the script is answered. Then the write fails and the value is withdrawn. The way out is to wait for the write's own result, and that is my design.

**3. KDE: Apply fails, and nobody says so.** `settingsChanged` comes, the realiser reads the skeleton, and the store has the new value as `SetByUser`. Unless a later write happens to succeed, it is gone on the next start. Item 1 gives this path no intent, no effect and no error, so there is nowhere for "your setting could not be saved" to come from. CLAUDE.md: "Never swallow an error into a fallback without recording that it happened."

**4. KDE: Apply freezes the window when the home directory is slow.** M3.B is done when "nothing blocks the UI thread", and VISION.md says that "a slow disk must never freeze a window". Binding the dialog to the real file breaks that inside KDE's code, where we have no place to stand.

**5. Every platform: two quick flips are one.** An action flips "group folders first" (item 3). Two invocations are in the inbox, from a script or a key held down. `run_turn` drains the inbox in one go (`0003` D4.3). The first reads `false` and asks for `true`. The copy is unchanged until a notice arrives *behind* the second, which also reads `false` and asks for `true`. Two flips should give what one began with; these give `true`.
In the same way a script that sets a setting and then invokes an operation that takes its default from it (`ParamDefault::FromSetting`), without waiting between, runs on the old value. `0003` D4.2 promises that after `dispatch` "a synchronous read straight after sees the new state". The proposition makes settings the one kind of state for which that is false.

**6. KDE: the dialog and the app disagree about the same file.** Item 4 says that what does not fit is the default. The dialog, bound by item 1, clamps: with 500 stored it shows 9 while the app uses 6. No control says so, and pressing OK changes nothing, since nothing was edited. Item 4's "on all four platforms alike" cannot hold beside item 1.

**7. Windows has nothing to bind to.** I know of no WinUI means of binding a `ToggleSwitch` to a registry key, and the motion names none. There a handler writes the registry, a wait wakes, and the key is read again. It is an intent path with a detour through the kernel, and it would be the only one of its kind among our controls.

## The alternative

```rust
// diogenes-store, src/setting/
pub enum SettingValue { Flag(bool), Choice(ChoiceId), Number(i64), Directory(Option<PathBuf>), Text(String) }

/// "Back to the default" is a change of its own, on every surface: it removes what is stored.
pub enum SettingTarget { Value(SettingValue), Default }
pub struct SettingChange { pub setting: SettingId, pub to: SettingTarget }

/// What a person, an action or a script did, inside this app. One Apply is one intent.
/// All of it is done or none: a refusal names the setting.
Intent::SettingsChangeRequested { changes: Vec<SettingChange>, by: SettingChanger }
pub enum SettingChanger { SettingsPage, Script }

/// Keep this. Whoever does it answers with the same number, once.
Effect::KeepSettings { write: SettingsWriteNumber, changes: Vec<SettingChange> }
Message::SettingsKept { write: SettingsWriteNumber, failed: Vec<(SettingId, SettingNotKept)> }

/// What the storage holds, read because somebody else may have changed it.
Message::SettingsObserved { stored: Vec<(SettingId, ObservedSetting)> }
pub struct ObservedSetting { pub stored: StoredSetting, pub locked: bool }
pub enum StoredSetting { Nothing, Value(SettingValue), DoesNotFit { stored: String } }

pub struct SettingState {
    pub value: SettingValue,             // what is in force, always one that fits
    last_seen: ObservedSetting,          // what the storage held when we last knew
    pub keeping: SettingKeeping,
}
pub enum SettingKeeping { Kept, Underway(SettingsWriteNumber), NotKept(SettingNotKept) }

/// What a realiser supplies. The library calls it from the effect executor.
pub trait SettingsStorage: Debug {
    /// Before the first input (0017 item 7).
    fn read_all(&self) -> Vec<(SettingId, ObservedSetting)>;
    /// Returns without waiting for a disk. Answers with `SettingsKept`.
    fn keep(&self, write: SettingsWriteNumber, changes: Vec<SettingChange>);
}

ActionEffect::TogglesSetting(Setting<bool>)       // diogenes-ui-model; becomes the same change in `update`
```

**The whole rule for two copies**, a pure function in `update`:

1. A change that is asked for is checked for type, bounds and lock. If it passes it is in force *now*, `Underway(n)`, and in the next turn's `ChangeSet`.
2. `SettingsKept(n)`: if `n` is that setting's latest write, it is `Kept` and `last_seen` is what was written; or it is `NotKept`, and **stays in force until we quit**.
3. `SettingsObserved`: a setting that is `Underway` is skipped. For any other, the observation is news only if it differs from `last_seen`; then it is adopted.

Answers and observations come in order from one place, the UI thread or one storage thread. Rule 3 disposes of our own echo, and of an unrelated notice that would undo a change that could not be kept. A write that dconf takes back differs from `last_seen`, so it is seen. All of it is tested with the `RecordingExecutor`, on Linux, once, for four platforms.

### Each platform

| | A page's change | Keeping | From outside |
|---|---|---|---|
| GNOME | the control's signal, as an intent; at once | `g_settings_set_value` or `reset`; the `bool` is the answer | `changed`, `writable-changed` |
| KDE | `settingsChanged` of the form (below); at Apply | a skeleton on the real file, on a storage thread; `save()`'s `bool` is the answer | `KConfigWatcher`; without `Notify`, a re-read when the app is activated. Nothing sooner is promised |
| macOS | the control's action; at once | `UserDefaults` "updates its in-memory version … right away, and writes the value to disk asynchronously" ([Apple](https://developer.apple.com/documentation/foundation/userdefaults)): `Kept` when it is set, since no failure is reported | key-value observing |
| Windows | `Toggled` and the like; at once | the registry; the `LSTATUS` is the answer | `RegNotifyChangeKeyValue`, armed again *before* reading |

**The KDE dialog.** `KConfig` with an empty name and `SimpleConfig` is "an in-memory KConfig object … that will not write out to file" ([kconfig.h](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kconfig.h)).

```rust
// diogenes-realise-kde: the dialog's skeleton holds an answer that has not been given yet
let form = new_config_skeleton(KdeConfigBacking::InMemory);      // the same items, named by the same ids
form.fill_from(&store);                                          // so it shows what is in force
dialog.on_settings_changed(move || {
    let changes = form.differences_from(&store);                 // Defaults, then Apply: `SettingTarget::Default`
    store.dispatch(Intent::SettingsChangeRequested { changes, by: SettingChanger::SettingsPage });
});
```

I ran the dialog's manager this way: filled, edited, applied twice, reset with Defaults, applied, filled again. `settingsChanged`, `hasChanged()` and the values were right each time. `0004` D5.6 holds to the letter: stored through a `KConfigSkeleton`, shown in a `KConfigDialog`. There are two skeletons and not one. What KDE did by itself and we now do is to grey a locked row, from `ObservedSetting::locked`: `updateWidgets` only ever disables, so it does not undo that.

KF 6.33 has `KConfig::syncLater()`, which writes on a thread of its own. I do not use it: it returns nothing, and its failure shows only as `isDirty()`.

## The motion's nine points

1. **Owner.** The store owns what is in force; the platform owns what is remembered. The same on all four.
2. **Outside changes** are `SettingsObserved`, with the promises in the table.
3. **When it holds.** At once, in `update`. Folders first and the order also start `Effect::Derive` for each open document *in that `update`*; the old rows stay until the new arrive (`0003` D7.2). A column click is its document's and writes nothing. A job keeps what it began with, since a `JobSpec` is a value.
4. **What does not fit** is the default, logged once with what was stored, and not overwritten until somebody changes that setting. KDE's storage reads the raw entry, not the clamped item. On GNOME the schema has `range` and `choices`, so `gsettings set` refuses nonsense; the price is that GLib hides an old misfit from us. **The record should say that `DoesNotFit` is not known there**, rather than promise it alike.
5. **Versions.** As the proposition: a new meaning is a new id.
6. **Actions** may flip a `Flag`, by an effect of its own. In the store it is the same change.
7. **Scripts** are refused at once by name, or answered at `SettingsKept`. If it was not kept, they are told that the value holds until the app quits, and why. This refines `0003` D8.2 ("at once for a state change"), as the proposition also does; for a setting, "done" should mean kept.
8. **Generated:** the GNOME schema alone, as proposed. A plan's row names the setting, its control and its words, never a binding. Windows: one `HKCU\Software` key, as proposed, *with a condition the proposition omits*: a virtualised package writes `HKCU` to "a private per-user, per-app location" ([Microsoft](https://learn.microsoft.com/windows/msix/desktop/desktop-to-uwp-behind-the-scenes)). The identity package must therefore declare `RuntimeBehavior="win32App"` and `unvirtualizedResources`, as Microsoft's [external-location guide](https://learn.microsoft.com/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps) shows, or "with and without identity" are two places.
9. **Back to the default** is `SettingTarget::Default`, everywhere.

Where the GNOME schema is missing, `read_all` reports every setting as locked, with that reason, and `update` refuses the change (`0010` D6.1).

## The same seven cases

| | Proposition | Here |
|---|---|---|
| A script sets what is set | waits (KDE, dconf) | answered: nothing to keep |
| Full disk, GNOME Flatpak | "done", then undone | in force, `NotKept`, the script is told |
| Apply fails, KDE | silent | in force, `NotKept`; the page can say so |
| Slow home, KDE | the window freezes, up to 45 s | the storage thread waits |
| Two flips in one inbox | one is lost | the second reads the first |
| 500 stored, maximum 9 | dialog 9, app 6 | both 6, logged |
| Windows page | a write, a wait, a read | an intent, like every control |

## What the proposition gets right, and what mine costs

- **An outside change must win.** `gsettings set` while we run is the person's wish. A store that wrote its copy over it would be wrong, and rule 3 exists for that.
- **A failed write is worse here in one way:** somebody has seen it succeed. I would rather honour what was asked until we quit, and say that it will not last, than flip a switch back under a person's finger. But it must be *said*. Which surface says it is each plan's, and is unruled.
- **More of our code.** A page loses `g_settings_bind` and Cocoa bindings. On GNOME that is a signal handler and a `set_active` for each kind of control, which every other control here already has.
- **A storage thread on KDE.** I did not build it. Building it needs a `KConfig` and a skeleton made and used on that thread alone, and the watcher left on the UI thread.
- **GNOME in a Flatpak still writes its small file on the calling thread**, in both designs. Whether `GSettings` should move to a thread there was not tried.
- **Not run:** macOS and Windows, dconf, and anything through our own store. Failures 1 to 3 and 6 rest on the runs and sources above; 5 follows from the motion's item 2 and `0003` D4.

`GSettings`, `KConfig`, `UserDefaults` and the registry are good at remembering and at telling us what others did. None of them can say which request an echo belongs to, and the proposition asks all four to.
