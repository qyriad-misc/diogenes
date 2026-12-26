# Motion 34 — Who holds the value of a setting, and how does a change get to everybody?

(Owed since `0010` D6.3, `0015` D3.5, `0017` item 7 and `0025` item 4.2; the row "How settings values move" in the
roadmap's "Provisional choices". Due before roadmap package M3.B, which waits for "the settings ruling". M3.D to M3.H, M4.A
and M4.B build on it.)

## Question
*A person ticks "Group folders first" in our dialog. Or types it into `gsettings`, `defaults` or `regedit`; or a script
sets it; or an administrator has forbidden it. Who holds the answer, who is told, and when?*

What the code does on 2026-12-26 (read):

- The vocabulary is there: `SettingType` is `Flag`, `Choice`, `Number { min, max }` (`i64`), `Directory` or `Text`; every setting
  has a default, and a folder's can only be `NoDirectoryChosen` (`crates/diogenes-ui-model/src/settings.rs`).
- **The archiver declares no setting**: `SettingsDeclaration { pages: &[], without_page: &[] }`.
- The store holds none. There is no `setting/` module, no intent and no message about one. `ParamDefault::FromSetting` gives the
  *declared* default (`declared_default` in `crates/diogenes-store/src/invocation.rs`).
- **No plan type can say a settings surface.** Each platform has an effect that opens one (`PresentPreferencesDialog`,
  `ShowConfigDialog`, `ShowSettingsWindow`, `ShowSettings`), nothing says what is in it, and no plan uses the effect.
- `emit_gnome_gsettings_schema` is `unimplemented!` (M3.D). No file under `plans/` is about settings.
- `ActionEffect::Toggles` flips an observable that the store keeps until the process ends.

Settings that rulings have promised already: the sort order, and whether folders are grouped first (`0019` D12, the owner); what a
file manager's open does (`0013`, below its table of origins); the order and enablement of backends, as `Text` without a page
(`0002` Deferred 8); perhaps where outside opens go on KDE (`0021` Deferred 4).

What the platforms do (their source or documentation; "ran" where it was run):

| | GNOME, `GSettings` | KDE, `KConfig` | macOS, `UserDefaults` | Windows |
|---|---|---|---|---|
| Must exist first | a compiled schema, or the process aborts (`0010` D6.1) | nothing | nothing; defaults are registered at each launch [4] | nothing |
| Changed from outside | `changed`, once the key was read with a handler connected [1] | `KConfigWatcher`, only if the writer passed `Notify` [2] | key-value observing. `didChangeNotification` is not sent for another process's change [4] | registry: `RegNotifyChangeKeyValue`, one change for each call [5] |
| Locked by an administrator | `is_writable`, `writable-changed`; a write returns `false` [1] | `isImmutable`; `KConfigDialog` greys the control [3] | `objectIsForced(forKey:)`: "disable any app-specific UI" [4] | by convention `Software\Policies`, which wins and is not to be copied into the user's settings [6] |
| A stored value that does not fit | **the default, without a word**, and the file keeps what it had (ran, GLib 2.80: a number out of range, a choice that is gone, a wrong type) | a number is **clamped**; an unknown choice becomes the default, unless it is a number, which is taken for a position; none of it is said [3] | it is any property-list value; whoever reads it checks | whoever reads it checks |

[1] [gsettings.c](https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gsettings.c).
[2] [kconfigwatcher.h, 6.33](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kconfigwatcher.h).
[3] `ItemInt` and `ItemEnum::readConfig` in [kcoreconfigskeleton.cpp](https://github.com/KDE/kconfig/blob/v6.33.0/src/core/kcoreconfigskeleton.cpp),
`updateWidgets` in [kconfigdialogmanager.cpp](https://github.com/KDE/kconfigwidgets/blob/v6.33.0/src/kconfigdialogmanager.cpp).
[4] [didChangeNotification](https://developer.apple.com/documentation/foundation/userdefaults/didchangenotification),
[objectIsForced](https://developer.apple.com/documentation/foundation/userdefaults/objectisforced(forkey:)),
[register](https://developer.apple.com/documentation/foundation/userdefaults/register(defaults:)).
[5] [RegNotifyChangeKeyValue](https://learn.microsoft.com/windows/win32/api/winreg/nf-winreg-regnotifychangekeyvalue).
[6] [Make a WinUI LOB app policy-aware](https://learn.microsoft.com/windows/apps/get-started/line-of-business/policy-aware-settings).

- **On KDE the dialog writes by itself.** `KConfigDialogManager::updateSettings` takes the controls' values, calls `save()` on the
  skeleton and emits `settingsChanged` [3]. An intent cannot come *before* that write unless we stop using the dialog as it is made.
- **On Windows no place has been ruled.** `0005` D8.2 makes identity additive: one program, with a package or without. "Unpackaged
  apps do not have access to the system-managed app data stores"
  ([app data](https://learn.microsoft.com/windows/apps/develop/data/store-and-retrieve-app-data)), so settings kept in
  `ApplicationData.Current` would be out of reach when the package is not registered. The Windows App SDK has
  [`GetForUnpackaged`](https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.windows.storage.applicationdata.getforunpackaged),
  a key of the registry; whether it says when something changed was not found.

Fixed and not to be reargued: one `!Send` store on the UI thread, and `update` does no I/O (`0003` D1); `GSettings` on GNOME, with the
app running on defaults and refusing writes where the schema is absent (`0010` D6); `KConfigSkeleton` and `KConfigDialog` on KDE, a
choice stored by its wire id (`0004` D5.6, `0038` item 6); no `.kcfg` anywhere (`0004` D1.2); a script's value that does not fit is refused by name and "not clamped"
(`0015` D3.3); stored values are in the store "before the first input is handled" (`0017` item 7); whether a pane is shown is no setting (`0025` item 4.4).

## Proposition (a strawman, written to be attacked)
**The platform's storage owns the value. The store keeps a copy that is only ever changed by what the storage says, and everybody who writes, writes there.**

```rust
// diogenes-store, src/setting/
pub enum SettingValue { Flag(bool), Choice(ChoiceId), Number(i64), Directory(Option<PathBuf>), Text(String) }
pub struct SettingState { pub value: SettingValue, pub standing: SettingStanding }
pub enum SettingStanding { Default, SetByUser, Locked, Unusable { stored: String } }   // the last: the default is used

// what a realiser supplies, once, on the UI thread
pub trait SettingStorage: Debug {
    fn read_all(&self) -> Vec<(SettingId, StoredSetting)>;                              // before the first input
    fn write(&self, setting: SettingId, value: Option<SettingValue>) -> Result<(), SettingNotWritten>;   // None: back to the default
}
Message::SettingsRead { values: Vec<(SettingId, StoredSetting)> }      // at a change, whoever made it
Intent::SettingRequested { setting: SettingId, value: Option<SettingValue>, origin: RequestOrigin }
ActionEffect::TogglesSetting(Setting<bool>)                            // diogenes-ui-model
```

1. A settings page binds its controls to the platform's storage by the platform's means (`g_settings_bind`, `KConfigDialog`,
   Cocoa bindings). It sends no intent. The storage's own notice becomes `SettingsRead`, and the turn after that has the value.
2. A script and an action go through the store. `update` checks the value, emits a write, and changes nothing. A script is answered when `SettingsRead`
   comes back with its value; a value that does not fit is `BadArgument`, a locked setting `NotNow`, naming the setting and that an administrator has set it.
3. An action may flip a `Flag` setting. It is a declared effect of its own, checked where it stands in a menu.
4. The store judges what was stored, on all four platforms alike: what does not fit is the default, `Unusable`, in the log once. It is not written over.
5. Setting ids and the ids of choices are for keeps. A setting whose type or meaning changes gets a new id. There is no migration code.
6. From the definition come the schema on GNOME (`.gschema.xml`, checked in, with its digest) and nothing on the other three: there the realiser reads the plan's rows.
7. On Windows: one key under `HKCU\Software`, with and without identity, and `Software\Policies` read over it.

## What a ruling must decide
1. Who owns the value: the platform's storage, or the store with the platform as its disk. And whether that may differ by platform, given `KConfigDialog`.
2. Who is told of a change from outside, by which message, and what is promised where a platform says nothing (KDE without `Notify`).
3. When a change holds: the turn; what of settings that need rows derived again, whose result comes in a later turn; and whether a job that is running keeps what it began with.
4. What becomes of a stored value that is missing, does not fit or names a choice that is gone, and who says so to whom.
5. What happens between versions, when a type, a bound or a choice changes. `GSettings` cannot be asked for a value of the old type under the new schema.
6. Whether an action may flip a setting, as a third thing beside `Toggles` and a page, and whether it is told apart from a page's write.
7. How a script's write arrives, when it is answered, and what it hears if the value is refused, locked, or could not be written.
8. What is generated ahead of time (`0001` D6.1) and what a plan says of a row; and where Windows keeps settings.
9. Whether "back to the default" is a write of its own, on every surface.

## Things the advocates should weigh
- **The other way round:** the page sends an intent like everything else, the store decides and an effect writes. One path, one order, one place to refuse. It
  gives up `KConfigDialog`'s Apply and Defaults, or keeps it as a form whose answer is an intent; and it still needs the notice from outside.
- Two copies can differ. With storage as owner the gap is a turn; with the store as owner it is a write that failed and that somebody has already seen succeed.
- A schema with a `range` or `choices` hides from us what was stored: `GSettings` answers with the default and says nothing, so `Unusable` cannot be known. A schema without
  them lets `gsettings set` write nonsense that nobody refuses. (`g_settings_get_user_value` hides it too, by its source.) The schema language has aliases, for choices that were renamed.
- `ItemInt` clamps where `0015` D3.3 refuses. Then one stored value reads as two things, by platform.
- "Nothing blocks the UI thread" (M3.B): `KConfig` writes a file in a home directory that may be on a share. What each platform's write waits for was **not looked up**.
- "The settings page takes effect at once" is each plan's (`0002` D6.2): on GNOME it does, on KDE there is Apply. A test that says "in the next turn" has to say after what.
- **Sort order and folders first** meet `Intent::SortRequested`, which is one document's. Does a setting change open documents, or only what new ones begin with? A column click in one window:
  does it write the setting?
