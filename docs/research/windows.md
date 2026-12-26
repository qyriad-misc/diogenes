# Windows: a "Windows-assed" frontend in Rust, automation, and platform archive facilities

**As of 2026-12-24.** Researched from a Linux sandbox; **nothing in this file was
run on Windows.** Everything is either a cited source or an inspection of
source code / registry metadata, and is labelled as such.

Versions this was checked against:

| Thing | Version | Date | Source |
|---|---|---|---|
| Windows App SDK (stable) | 2.7.2 | 2026-12-08 | <https://learn.microsoft.com/windows/apps/windows-app-sdk/release-channels> |
| Windows App SDK (experimental) | 2.7.1-experimental | 2026-12-01 | same page |
| `windows`, `windows-core`, `windows-implement`, `windows-sys` | 0.101.0 | 2026-11-30 | crates.io API |
| `windows-bindgen` | 0.104.0 | 2026-12-12 | crates.io API |
| `windows-reactor`, `windows-reactor-setup` | 0.101.0 (targets WinAppSDK runtime 2.6.4) | 2026-11-30 | crates.io API; repo |
| microsoft/windows-rs `master` | commit `aea547d1c70b8ec1859c9935e77631279894f65e` | 2026-12-24 | shallow clone, inspected locally |
| Rust targets | `*-pc-windows-gnullvm` Tier 2 with host tools | — | <https://doc.rust-lang.org/rustc/platform-support/windows-gnullvm.html> |

Confidence tags: **[high]** primary source read today; **[medium]** primary
source partially read, or good secondary sources, or strong prior knowledge
with a URL not re-fetched today; **[low]** secondary/press only or inference;
**[unknown]** could not determine.

"Verified by inspection" means: I read the file in the windows-rs clone at the
commit above, or ran `curl https://crates.io/api/v1/crates/<name>` today.

---

## 0. The five things to know before reading the rest

1. **Microsoft now ships a Rust WinUI 3 library itself.** `windows-reactor`
   ("Declarative UI library backed by WinUI 3") lives in microsoft/windows-rs,
   landed in PR #4479 on 2026-05-28 by Kenny Kerr, and is at 0.101.0. It is a
   working, CI-tested existence proof of a pure-Rust WinUI 3 app with **no
   XAML compiler, no C++/C# shim, no MSBuild**. [high]
2. **Its internals are the recipe for doing the same thing ourselves.** It
   generates bindings from the WinAppSDK `.winmd` files with `windows-bindgen`
   (`.compose("Microsoft.UI.Xaml.Application")`, `.implements([...])`),
   subclasses `Application`, implements `IXamlMetadataProvider` by delegating
   to `XamlControlsXamlMetaDataProvider`, merges `XamlControlsResources`, and
   bootstraps the runtime with the OS dynamic-dependency API. [high]
3. **Reactor's public API is closed and, today, too thin for a file-manager
   list**: no access keys, no virtualised `ListView` source (only
   `ItemsRepeater`), `ListView` selection callback carries a single
   `Option<usize>`, no raw-WinUI escape hatch beyond a window handle. [high]
4. **There is still no stable first-party WinUI DataGrid.** An experimental
   `TableView` exists since 2.5.4-experimental but is single-row-selection
   only. The "settings page look" (`SettingsCard`/`SettingsExpander`) is a C#
   Community Toolkit control, not part of WinUI. [high]
5. **WinUI 3 cannot be tested without real Windows** (Wine does not run it),
   but GitHub-hosted Windows runners have an interactive desktop, and
   Microsoft runs its own WinUI + UI Automation tests for reactor there. [high/medium]

---

## 1. What first-party-feeling Windows 11 apps actually use, and the idioms

### 1.1 UI stacks in late 2026

| App | UI stack | Evidence | Confidence |
|---|---|---|---|
| File Explorer | Win32 shell process hosting WinUI 3 / Windows App SDK content (command bar, tabs, address bar, Home, Gallery). | Microsoft's developer FAQ: "Microsoft has also built many WinUI apps, such as Windows 11 File Explorer and the Photos app" <https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/get-started/windows-developer-faq.md>; 2023 reporting on the WASDK Explorer <https://pureinfotech.com/enable-new-file-explorer-wasdk-xaml-windows-11/> | medium (which *parts* are WinUI 3 is from press, not docs) |
| Photos | WinUI 3 / Windows App SDK | same FAQ; new Photos announcement <https://blogs.windows.com/windowsexperience/2026/10/15/meet-the-new-photos-app-on-windows-11/> (URL as reported by Windows Latest; not fetched) | medium |
| Windows Terminal | **Still WinUI 2 on system XAML (UWP XAML Islands)**, C++/WinRT. `dep/nuget/packages.config` on `main` pins `Microsoft.UI.Xaml` 2.8.4 and has no `Microsoft.WindowsAppSDK`. | verified by fetching <https://raw.githubusercontent.com/microsoft/terminal/main/dep/nuget/packages.config> today | high |
| Notepad | I could not find a primary source for its current stack. Press says Microsoft used "File Explorer and Notepad as their primary benchmarks for WinUI 3 performance work" in May 2026. | <https://www.windowslatest.com/2026/05/15/microsoft-commits-to-native-ui-for-windows-11-as-users-push-back-against-web-app-slop/> | low |
| PowerToys | WinUI 3 + Windows Community Toolkit (C#) for Settings and newer modules. | `Directory.Packages.props` on `main` lists `CommunityToolkit.WinUI.Controls.SettingsControls` 8.3.x and WinUI 3 packages (fetched today) | high |
| Files (community) | C# WinUI 3, `Microsoft.WindowsAppSDK` 2.7.0, Community Toolkit `SettingsControls`, archives via `SevenZipSharp` 1.0.3. | <https://raw.githubusercontent.com/files-community/Files/main/Directory.Packages.props> fetched today | high |
| NanaZip | 7-Zip's Win32 file manager modernised with **system XAML Islands** ("XAML-based GUI"; repo topics `xaml-islands`, `xaml-winrt`), MSIX-only for the "Modern" flavour; a pure-Win32 "Classic" flavour is "Work In Progress". Dark mode for all components, Mica on the main window. Latest: 7.0, version 2612.1 (7.0.1935.0). | <https://github.com/M2Team/NanaZip>, <https://raw.githubusercontent.com/M2Team/NanaZip/main/Documents/ReleaseNotes.md> | medium (README says XAML; exactly how much of the main window is XAML vs Win32 list-view I did not verify) |
| 7-Zip | Plain Win32 common controls. | prior knowledge | medium |

Direction of travel: at Build 2026 and after, Microsoft is publicly pushing
"native, not web wrappers" and says "Windows runs on WinUI"
(<https://windowslatest.com/2026/12/14/microsoft-says-windows-runs-on-winui-and-shows-off-apples-native-apps-but-its-own-outlook-teams-and-weather-apps-are-still-web-based>,
<https://windowscentral.com/software-apps/microsoft-drives-developers-toward-native-windows-apps-at-build-2026>).
The FAQ now calls WinUI 3 just "WinUI" and WinUI 2 "WinUI for UWP", and says
"UWP and WinUI for UWP are still supported and continue to receive bug,
reliability, and security fixes" — i.e. maintenance only. [medium: press +
FAQ]

**Consequence for "assed-ness":** in 2026 "a current first-party Windows 11
app" means *WinUI 3 visuals and behaviours* (Mica, custom title bar, rounded
flyouts with acrylic, WinUI scrollbars, accent-coloured selection pills).
WinUI 2 on system XAML (Terminal, NanaZip) looks ~identical to users. Plain
common controls (7-Zip) do not.

### 1.2 The idioms, one by one

All URLs in this subsection are Microsoft Learn pages that appeared in today's
searches unless marked *(from memory)*.

- **Title bar.** Extend content into the title bar and use the `TitleBar`
  control (WinAppSDK ≥ 1.7); Mica must show through the title bar; keep app
  identity in the title bar only; caption buttons stay system-drawn
  (`AppWindowTitleBar`). Tabbed apps put `TabView` in the title bar.
  <https://learn.microsoft.com/windows/apps/develop/ui/controls/title-bar>,
  <https://learn.microsoft.com/windows/apps/develop/title-bar>,
  <https://learn.microsoft.com/windows/apps/develop/ui/windows-app-sdk-app-structure> [high]
- **Mica / backdrop.** "We recommend it as the background for long-lived
  windows in Windows 11"; base layer Mica, content layer
  `LayerFillColorDefaultBrush`. <https://learn.microsoft.com/windows/apps/design/style/mica> [high]
- **CommandBar vs MenuBar vs context flyouts.** `CommandBar` (primary +
  overflow secondary commands) is the modern toolbar; `MenuBar` is "a quick
  and simple way to show a set of multiple top-level menus" for apps that
  "might need more organization or grouping"; context menus should be
  `CommandBarFlyout` ("the recommended control for creating context menus"),
  with Cut/Copy/Paste/Delete/Share as a horizontal primary row — this is the
  Explorer context-menu look.
  <https://learn.microsoft.com/windows/apps/develop/ui/controls/menus-and-context-menus>,
  <https://learn.microsoft.com/windows/apps/develop/ui/controls/command-bar-flyout>,
  <https://learn.microsoft.com/windows/apps/develop/ui/controls/collection-commanding> [high]
  Observation, not a doc rule: Explorer and Photos have **no menu bar**
  (command bar + "…" overflow); Notepad and Terminal-style document apps keep
  one. An archive manager is closer to Explorer. [low — judgment]
- **NavigationView.** Left `NavigationView` is the top-level shell for
  multi-page apps, with the built-in Settings item at the bottom.
  <https://learn.microsoft.com/windows/apps/develop/ui/controls/navigationview> [high]
  A single-document archive window probably does not want one; Settings can be
  a separate page/window.
- **Lists at 100k+ rows.** `ListView`/`GridView` do UI virtualisation by
  default; for huge sets implement a data source (`IObservableVector` +
  optionally `IItemsRangeInfo`, `ISelectionInfo`) for random-access data
  virtualisation, and fill containers imperatively in
  `ContainerContentChanging`.
  <https://learn.microsoft.com/windows/apps/develop/performance/listview-and-gridview-data-optimization>,
  <https://learn.microsoft.com/windows/apps/develop/performance/optimize-gridview-and-listview> [high]
  `ItemsView` (newer; `ItemsRepeater`-based, pluggable layouts) is the other
  stable option: <https://learn.microsoft.com/windows/apps/develop/ui/controls/itemsview>.
- **DataGrid state.** "Stable Windows App SDK releases don't currently include
  a first-party WinUI 3 data grid." "Don't use the older UWP Community Toolkit
  DataGrid in a WinUI 3 app."
  <https://learn.microsoft.com/windows/apps/get-started/line-of-business/display-tabular-data> [high]
  Experimental `Microsoft.UI.Xaml.Controls.Tabular.TableView` since
  2.5.4-experimental: sorting, filtering, grouping, column resize, frozen
  leading columns, row virtualisation — but "Users can select only one row at
  a time", no column reorder, headers not sortable from the keyboard.
  <https://learn.microsoft.com/windows/apps/develop/ui/controls/table-view> [high]
  The community `WinUI.TableView` (<https://github.com/w-ahmad/WinUI.TableView>)
  is C#, so not usable from Rust without hosting .NET. [medium]
  **So a details view with resizable sortable column headers and
  multi-select — the core of an archive manager — has to be composed by hand
  on stable WinUI** (header row + `ListView`/`ItemsRepeater`), in any language.
- **Dialogs.** `ContentDialog` for in-window modal questions; real file
  open/save uses the system picker. WinAppSDK ≥ 1.8 has
  `Microsoft.Windows.Storage.Pickers` (takes a `WindowId`, returns paths, no
  HWND-initialisation dance); "desktop apps that require elevation" must use
  the older route. Underneath it is still the `IFileOpenDialog` common item
  dialog.
  <https://learn.microsoft.com/windows/apps/develop/files/using-file-folder-pickers>,
  <https://learn.microsoft.com/windows/apps/develop/ui/controls/dialogs-and-flyouts/> [high]
  windows-rs also ships a `windows-pickers` crate (0.101.0, created
  2026-09-08). [high: crates.io]
- **Settings page.** Full-window scrollable page, max width ~1000–1100 px,
  section headers in BodyStrong, `SettingsCard`/`SettingsExpander` rows,
  changes apply immediately, "About" expander at the bottom.
  <https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings> [high]
  Those two controls are **Windows Community Toolkit (C#)**, not WinUI:
  <https://learn.microsoft.com/dotnet/communitytoolkit/windows/settingscontrols/settingscard>.
  From Rust they must be re-composed from `Expander`/`Grid`/`Border` with the
  same theme resources. [high that they're toolkit; medium on effort]
- **Drag and drop.** `CanDrag`/`AllowDrop`/`DragOver`/`Drop`,
  `DataPackage` with `StorageItems`.
  <https://learn.microsoft.com/en-us/windows/apps/develop/data/drag-and-drop> [high]
  **Open risk for an archive manager:** dragging entries *out* of an archive
  to Explorer needs delayed rendering (extract on drop). Classic Win32 does
  this with `IDataObject` + `CFSTR_FILEDESCRIPTOR`/`CFSTR_FILECONTENTS`. A
  Microsoft Q&A thread reports WinUI's model "only exposes IStorageItem" and
  suggests `SHDoDragDrop` as the alternative
  (<https://learn.microsoft.com/en-us/answers/questions/2115719/drag-and-drop-in-win-ui>).
  Whether WinUI's `DataPackage.SetDataProvider` is enough, or we must start an
  OLE drag ourselves from a WinUI pointer event, is **[unknown] — needs an
  experiment on Windows.**
- **Jump lists.** `ICustomDestinationList` + an explicit AppUserModelID for
  unpackaged apps; recent archives via `SHAddToRecentDocs`. Win32 COM, works
  with any window.
  <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nn-shobjidl_core-icustomdestinationlist> *(from memory)* [medium]
- **Taskbar progress.** `ITaskbarList3::SetProgressValue/SetProgressState` on
  the top-level HWND. WinUI has no wrapper; you need the HWND (reactor exposes
  `WindowHandle::as_raw`; raw WinUI exposes `IWindowNative`).
  <https://learn.microsoft.com/windows/win32/api/shobjidl_core/nn-shobjidl_core-itaskbarlist3> *(from memory)* [medium]
- **Toast notifications.** WinAppSDK `AppNotificationManager` works for
  packaged and unpackaged apps.
  <https://learn.microsoft.com/windows/apps/windows-app-sdk/notifications/app-notifications/> [medium]
- **Dark mode / accent colour.** WinUI follows the system theme and accent
  automatically through `XamlControlsResources` theme dictionaries; nothing to
  do if you only use theme brushes. Win32 has only the documented dark *title
  bar* opt-in; dark common controls rely on undocumented uxtheme behaviour
  (see §3). <https://learn.microsoft.com/windows/apps/desktop/modernize/apply-windows-themes> [high]
- **Access keys / accelerators.** WinUI: `AccessKey` property shows KeyTips on
  Alt; `KeyboardAccelerator` for shortcuts; menu items display the accelerator
  text. "access-key underline styling is not automatic."
  <https://learn.microsoft.com/en-us/windows/apps/develop/input/access-keys> [high]

---

## 2. WinUI 3 (Windows App SDK) from Rust

### 2.1 What exists

| Crate | Version / last release | What it is | Verdict |
|---|---|---|---|
| `windows-reactor` | 0.101.0, 2026-11-30 (0.100.0 2026-09-03; name reserved 2026-04-27) | Microsoft's own MVU-style declarative library over WinUI 3. "Reactor is a preview; public APIs may change." ~74k lines of Rust. | Maintained by the windows-rs team. [high] |
| `windows-reactor-setup` | 0.101.0, 2026-11-30 | build.rs helper that stages a private Windows App Runtime next to the exe and embeds the reg-free-WinRT manifest. | [high] |
| `windows-bindgen` | 0.104.0, 2026-12-12 | Generates Rust bindings from any `.winmd`, including WinAppSDK's. Has `.implements()`, `.compose()`. Pure Rust; runs on any host. | The supported route to raw WinUI bindings. [high] |
| `windows` | 0.101.0, 2026-11-30 | Win32 + OS WinRT only. **No `Microsoft.*` (WinAppSDK) and no `Windows.UI.Xaml` features** (features list has `UI_Composition`, `UI_Notifications`, `UI_Shell`, `UI_StartScreen`, `UI_ViewManagement`… but no `UI_Xaml`). | verified by inspection of `crates/libs/windows/Cargo.toml` [high] |
| `windows-app` | 0.0.0, 2021-07-09 | Abandoned placeholder (microsoft/windows-app-rs). | Dead. [high] |
| `windows-xaml`, `winui` | 0.0.0, 2022 | Placeholders, no repo. | Dead. [high] |
| `winio-winui3` | 0.7.0-alpha.8, 2026-10-30 | "WinUI3 bindings (subset) for Rust", bindgen-generated, from compio-rs (fork of Alovchin91/winui3-rs, "Experimental, unofficial"). Has its own `bootstrap/dynamic_dependency.rs`. Depends on a custom `winio-windows-subset` instead of `windows`. | Maintained as a dependency of `winio` (a *cross-platform* GUI runtime, which the vision rules out), 15.8k downloads. A second independent existence proof. [high: crates.io + crate source] |
| `winrt-xaml` | 1.0.0, 2025-12-31, 69 downloads | System XAML Islands wrapper; **requires a C++ helper DLL built with CMake**. | Not credible. [medium] |
| `windows-ui` | (in repo) | "Experimental declarative UI library that draws its own controls with Canvas." | Custom-drawn → excluded by VISION. [high] |

Sources: crates.io API queried today; <https://github.com/microsoft/windows-rs>
README; <https://docs.rs/windows-reactor>; <https://github.com/compio-rs/winui3-rs>.
PR history via GitHub search API: #4479 "Windows Reactor" (kennykerr,
2026-05-28), #4487 "Add `windows-reactor-setup` helper crate" (riverar, merged
2026-06-02).

Not to be confused with **Microsoft.UI.Reactor**, a separate *C#* MVU
framework announced 2026-10-21
(<https://devblogs.microsoft.com/ifdef-windows/microsoft-ui-reactor-a-c-first-way-to-build-winui-apps>). [medium]

### 2.2 How a pure-Rust, no-XAML-compiler WinUI 3 app works (from reactor's source)

All "verified by inspection" at the commit in the header. [high]

1. **Bindings.** `crates/tools/reactor/src/main.rs` calls
   `windows_bindgen::builder().input(<dir of WinAppSDK winmd>).input_default()
   .implements(["Microsoft.UI.Xaml.Controls.IKeyIndexMapping",
   "Microsoft.UI.Xaml.IApplicationOverrides", "Microsoft.UI.Xaml.IElementFactory",
   "Microsoft.UI.Xaml.Markup.IXamlMetadataProvider"])
   .compose("Microsoft.UI.Xaml.Application").filter_file(...)`. The winmd
   files (`Microsoft.UI.Xaml.winmd`, `Microsoft.UI.winmd`,
   `Microsoft.Windows.Storage.Pickers.winmd`, …) are checked in under
   `crates/tools/reactor-metadata/winmd/`; they come from the WinAppSDK NuGet
   packages. Output is one committed `bindings.rs` (32k lines for a 477-line
   filter).
2. **Application subclass.** `native/app_shim.rs`: a Rust struct composed onto
   `Application` implementing `IApplicationOverrides::OnLaunched` and
   `IXamlMetadataProvider` (all three methods forward to a lazily created
   `XamlControlsXamlMetaDataProvider`).
3. **Fluent styles.** `XamlControlsResources::new()` appended to
   `Application.Resources().MergedDictionaries()`.
4. **Templates and styles without a XAML compiler.** `XamlReader::Load(<string>)`
   at run time (used in `native/winui/relations.rs` and `style.rs`). This is
   the standard workaround: `DataTemplate`/`ControlTemplate` cannot be built
   from code on stable WinUI. The C++ precedent says the same and warns
   "creating WinUI 3 apps without XAML is an unsupported scenario"
   (<https://github.com/sotanakamura/winui3-without-xaml>). [medium on "unsupported"; Microsoft now does it in its own repo]
5. **Virtualised lists.** `ItemsRepeater` with a Rust `IElementFactory`
   (creates/recycles row elements in code — no `DataTemplate` needed) and a
   Rust object implementing `IObservableVector<IInspectable>` + `IVector` +
   `IVectorView` + `IIterable` + `IKeyIndexMapping` as the items source
   (`native/winui/virtualization.rs`).
6. **Bootstrap (framework-dependent).** `native/bootstrap.rs` calls the **OS**
   dynamic-dependency API directly — `TryCreatePackageDependency` /
   `AddPackageDependency` from `api-ms-win-appmodel-runtime-l1-1-5.dll` — for
   family `Microsoft.WindowsAppRuntime.2_8wekyb3d8bbwe`, min version 2.6.4. No
   `Microsoft.WindowsAppRuntime.Bootstrap.dll`, no `MddBootstrapInitialize2`.
   If the runtime is missing it shows a MessageBox linking to the download
   page. Those OS functions are **Windows 11 only** ("Minimum supported
   client: Windows 11 (introduced in 10.0.22000.0)",
   <https://learn.microsoft.com/en-us/windows/win32/api/appmodel/nf-appmodel-trycreatepackagedependency>).
   Windows 10 would need the SDK's bootstrapper DLL instead
   (<https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/use-windows-app-sdk-run-time>). [high]
7. **Self-contained.** `windows-reactor-setup` downloads the
   `Microsoft.WindowsAppSDK.Runtime` 2.6.4 nupkg from nuget.org, extracts
   `MSIX/win-<arch>/Microsoft.WindowsAppRuntime.2.msix`, copies the files
   listed in `assets/runtime.txt` next to the exe, and embeds
   `assets/app.manifest` (reg-free WinRT `activatableClass` entries assembled
   from the SDK's `package.appxfragment` files) via `/MANIFEST:EMBED
   /MANIFESTINPUT:` linker args. "Copying only the `.exe` is not a
   self-contained deployment." Microsoft's doc for the mode:
   <https://learn.microsoft.com/windows/apps/package-and-deploy/self-contained-deploy/deploy-self-contained-apps> *(from memory)*. [high for the code]
   Size of the staged runtime: **[unknown]** — not measured.
8. **Threading.** Everything on the UI thread's `DispatcherQueue`; background
   work marshals back with `TryEnqueue`. Reactor's readme: "Updates and
   rendering run on the UI thread; keep `update` and `view` quick."

### 2.3 Blockers and workarounds

| Blocker | Workaround | Confidence |
|---|---|---|
| No XAML compiler → no `x:Bind`, no compiled templates, no generated `IXamlMetadataProvider` | Delegate metadata to `XamlControlsXamlMetaDataProvider`; build trees in code; `XamlReader::Load` for the few templates/styles needed; `IElementFactory` for item rows. | high (reactor does exactly this) |
| Custom control *types* (subclassing `Control` with a default style) need the app's metadata provider to describe them | Avoid custom control types; compose stock controls. If unavoidable, extend the metadata provider by hand. | medium (inference; not tested) |
| `{ThemeResource}` bindings from code | Use `XamlReader::Load` snippets, or the experimental `FrameworkElement.SetThemeResourceBinding` (2.5.4-experimental). | high that it's experimental: <https://learn.microsoft.com/windows/apps/windows-app-sdk/release-notes/windows-app-sdk-2-0> |
| `DataTemplate` from code | Experimental "DataTemplate delegate construction" (2.5.4-experimental). Not in stable 2.7.x as far as release notes show (2.7.2 "has no WinUI changes from 2.7.0"). | medium |
| Community Toolkit controls (SettingsCard, Segmented, sizers, WinUI.TableView) are C# | Re-compose in Rust; or accept a recorded gap. | high |
| Runtime dependency | Framework-dependent (user installs Windows App Runtime 2.x; Win11-only if using OS dyn-dep API) or self-contained (ship DLLs + manifest). | high |
| Reactor is closed | `public-api.txt` (4,812 lines) has no accessor for underlying WinUI objects except `WindowHandle::as_raw()` and a few typed `ElementRef` integration points (swap chain, composition visual, WebView2). 0 occurrences of `access_key`; `ListView::on_selection_changed` payload is `Option<usize>`; only `ItemsRepeater` has `virtual_source`; no `ItemsView`, no `TableView`. Drop targets exist (`on_drag_enter/over/leave`, `DroppedData`); drag *sources* limited to `can_drag_items` on list controls. | high (verified by inspection of `crates/libs/reactor/public-api.txt`) |

### 2.4 MSVC vs GNU targets

- windows-rs links system DLLs with `raw-dylib` via `windows-link`
  (`windows_core::link!`), so **no MSVC import libraries are needed** for
  bindings. [high: seen in generated bindings]
- `windows-reactor-setup` explicitly handles `("msvc", _)` and
  `("gnu", "llvm")` target env/ABI and panics on anything else; its readme
  says "Use a supported Windows target with the MSVC linker or supported LLVM
  GNU linker." So **MSVC and gnullvm are intended to work; `*-windows-gnu`
  (GCC/binutils) is not** for the self-contained path. [high for the code]
- windows-rs CI (`.github/workflows/cross.yml`) cross-builds a test crate from
  ubuntu for `x86_64-pc-windows-gnu`, `{x86_64,aarch64,i686}-pc-windows-gnullvm`
  using llvm-mingw. Reactor's live UI tests run only on a Windows host with
  the default (MSVC) target (`reactor.yml`, `runs-on: windows-2025-vs2026`).
  **A gnullvm-built WinUI app actually launching is [unknown] — not shown by
  CI, not tested by me.**
- docs.rs lists only `x86_64-pc-windows-msvc` for these crates; that is a
  docs.rs build setting, not a support statement. [high]

---

## 3. Alternatives and their "assed-ness"

| Approach | In the OS? | Looks current? | Rust binding quality | Non-Rust code needed | Main risks |
|---|---|---|---|---|---|
| **WinUI 3 (WinAppSDK)** | No — framework package or self-contained DLLs | Yes; it *is* the current look | Good and improving: Microsoft-maintained bindgen + reactor as living precedent | None | Runtime distribution; no stable grid; "no-XAML" path relies on `XamlReader::Load`; WinUI perf/RAM complaints (Microsoft "admits native apps use too much RAM", <https://windowslatest.com/2026/07/27/microsoft-admits-windows-11-native-apps-hog-ram-promises-a-winui-performance-boost-before-start-menu-rewrite>) [low] |
| **System XAML (Windows.UI.Xaml) via XAML Islands** (`DesktopWindowXamlSource`), optionally + WinUI 2 styles | Yes, since Windows 10 1903 | Stock system XAML controls on Win11 are Fluent-ish; the *WinUI 2* styles that make Terminal look current are a separate NuGet framework package (`Microsoft.UI.Xaml` 2.8) | No published crate (the `windows` crate dropped it), but `Windows.UI.Xaml.Hosting.DesktopWindowXamlSource`, `WindowsXamlManager` and `Windows.UI.Xaml.Controls` **are present in the `Windows.winmd` bundled with `windows-default`/`windows-bindgen`** (verified by inspection), so bindings can be generated | None in principle | Maintenance-only platform. Documented island limitations: content "doesn't respond to Windows theme changes from dark to light or vice versa at run time"; `ContentDialog` with text input broken; WinUI 2 controls in an *unpackaged* app need "a prerelease version … or … the Dynamic Dependencies API" (<https://learn.microsoft.com/en-us/windows/uwp/xaml-islands/xaml-islands>). Requires `maxversiontested` in the exe manifest *(from memory)*. I found **no evidence of anyone shipping a Rust app this way** besides `winrt-xaml` (69 downloads, C++ helper). [high for docs; medium for "nobody"] |
| **Pure Win32 common controls v6** | Yes | No. Looks like 7-Zip. Dark mode for common controls is **not a documented API**: it uses `SetWindowTheme(hwnd, "DarkMode_Explorer")`, undocumented uxtheme ordinals (`AllowDarkModeForWindow` #133, `SetPreferredAppMode`), and per-control fix-ups (<https://learn.microsoft.com/windows/apps/desktop/modernize/apply-windows-themes> documents only detection + dark title bar; community write-ups: <https://github.com/ysc3839/win32-darkmode> *(from memory)*, <https://www.zabkat.com/blog/darkmode-listview.htm>) | Excellent (`windows` crate; `winsafe` 0.0.29, 2026-09-01) | None | Fails "current first-party Windows 11 app" on looks; but: virtual `SysListView32` (`LVS_OWNERDATA`) is the most battle-tested million-row list on the platform, header control gives resizable/sortable columns for free, OLE drag-and-drop is first-class, UIA comes via MSAA bridges, and it runs under Wine. [medium/high] |
| **Win32 window + WinUI 3 islands** (`DesktopWindowXamlSource` in `Microsoft.UI.Xaml.Hosting`, stable since WinAppSDK 1.4) | No (same runtime as WinUI 3) | Yes for the islands | Same bindgen route | None | Lets a Win32 list-view coexist with WinUI chrome — the Explorer architecture. Mixed focus/keyboard/theming seams; mixing looks is exactly what users notice. [medium — from knowledge, not re-verified] |
| **Windows.UI.Composition / Microsoft.UI.Composition** | Yes (system) / No (lifted) | It is a visual layer, **not a control toolkit** — no buttons, text input, accessibility | `windows` crate `UI_Composition`; `windows-composition` 0.101.0 | None | Using it for UI = custom-drawn widgets = excluded by VISION. Fine for Mica-style backdrops on a Win32 window. [high] |

Frank assessment (not a decision): **WinUI 3 driven directly gives the most
Windows-assed result, and since mid-2026 it no longer requires any non-Rust
code** — that was the historical blocker and Microsoft has removed it in its
own repo. The costs moved from "bindings don't exist" to (a) shipping a
runtime, (b) hand-building the details list, (c) testing only on real Windows.
System XAML is the only "modern look that ships in the OS" option, but it is
the platform Microsoft is leaving, and I found no Rust precedent. Win32 is the
lowest-risk engineering path and the weakest on the vision's own success
criterion.

---

## 4. Automation and inspection

### 4.1 Is COM Automation the AppleScript analogue?

Yes, with caveats. [medium — judgment grounded in docs]

- The classic Windows analogue of an AppleScript dictionary is an **OLE
  Automation object model**: a registered ProgID whose object implements
  `IDispatch`, driven late-bound from PowerShell (`New-Object -ComObject
  Diogenes.Application`), Python (`win32com.client.Dispatch`), VBA, JScript.
  Office, Explorer (`Shell.Application`) and 7-Zip-adjacent tools use this.
- VBScript is on the way out: Feature on Demand since 24H2, planned to be
  **disabled by default with the 2027 feature update**, then removed
  (<https://techcommunity.microsoft.com/blog/windows-itpro-blog/vbscript-deprecation-frequently-asked-questions/4581478>).
  PowerShell is the script host that matters. [high]
- To attach to a *running* instance (AppleScript's `tell application`),
  register the live object in the Running Object Table
  (`RegisterActiveObject` — present in `windows::Win32::System::Ole`). Client
  side `GetActiveObject` is easy from Windows PowerShell 5.1; .NET 5+/
  PowerShell 7 dropped `Marshal.GetActiveObject`, so pwsh users need a
  P/Invoke shim or the server should make `New-Object -ComObject` return the
  running instance (class factory registered `REGCLS_MULTIPLEUSE`). [medium — from knowledge]

### 4.2 Implementing an out-of-proc `IDispatch` server in Rust

Verified by inspection of `windows` 0.101.0 source: [high]

- `IDispatch_Impl` exists (`Win32::System::Com`), so
  `#[implement(IDispatch)]` on a Rust struct works; you write
  `GetIDsOfNames`/`Invoke` by hand (name → DISPID table, `VARIANT` in/out).
  windows-rs has **no** higher-level IDispatch helper (`grep IDispatch` in
  `windows-core`, `windows-implement`, `windows-interface` → nothing).
- Server plumbing is all there: `IClassFactory_Impl` (tested in
  `crates/tests/libs/implement/tests/class_factory.rs`),
  `CoRegisterClassObject`, `CoResumeClassObjects`, `CoAddRefServerProcess`,
  `GetRunningObjectTable`, `RegisterActiveObject`.
- Type libraries are **optional** for late-bound clients. `IDispatch` itself
  is marshalled across processes by the system's oleaut32 proxy/stub, so a
  local server exposing only `IDispatch` needs no `.tlb` and no MIDL. [medium — from knowledge]
- If a type library is wanted (tab-completion in VBA, early binding,
  `Get-Member` richness): `CreateTypeLib2`/`ICreateTypeLib2` can build one
  programmatically, `LoadTypeLibEx`, `RegisterTypeLibForUser`,
  `CreateStdDispatch`, `DispInvoke`, `DispGetIDsOfNames` are all bound. MIDL
  is Windows-only; Wine's `widl` can compile IDL → TLB on Linux/macOS *(from
  memory, [low])*. Given "one central definition", generating the tlb (or the
  DISPID table) from our own action model is the natural fit.
- Helper crates: none maintained for the *server* side. `intercom` 0.4.0
  (2022-07-02), `com` 0.6.0 (2021-10-25, "currently, we only support
  production of in-process COM components"), `win-idispatch` 0.3.0
  (2022-05-22, client only). [high: crates.io]
- Registration: unpackaged → `HKCU\Software\Classes\CLSID\{…}\LocalServer32`
  + ProgID; packaged/sparse → `com:Extension` `windows.comServer` in the
  manifest (no registry writes). [medium — from knowledge]

### 4.3 What else is "native automation surface" in 2026

| Surface | What it is | Identity needed? | Source / confidence |
|---|---|---|---|
| **UI Automation** | Free for stock WinUI/XAML and common controls. Our job is not to break it: set `AutomationProperties.Name`/`AutomationId`; virtualised rows are exposed by the framework. Reactor exposes `automation_id/name/help_text/...` builders and `AutomationNotification`. | No | reactor `public-api.txt`; [high] |
| **App Actions on Windows** | "individual units of behavior that a Windows app can implement and register so that they can be accessed from other apps and experiences". Declared in a JSON action-definition file referenced from the package manifest; implemented by URI activation or a COM server implementing `IActionProvider`; inputs/outputs are typed *entities* (Document, Photo, Text…). "Apps must have package identity in order to register an app action." | **Yes** | <https://learn.microsoft.com/en-us/windows/ai/app-actions/> (updated 2026-12-04) [high]. This is the closest Windows thing to Shortcuts/App Intents. "Extract this archive", "compress these files" are textbook actions. |
| **Agent connectors / MCP on Windows** | An on-device registry (`odr.exe`) of MCP servers that agents can discover; connectors packaged as MSIX or MCPB; Windows ships File Explorer and Settings connectors. Described as preview in the sources I found. | MSIX/external-location for contained execution | <https://learn.microsoft.com/windows/ai/mcp/overview> [medium]. Relationship to App Actions: **[unknown]** — not found. |
| **Explorer context menu** | Windows 11's *modern* menu only shows verbs registered **with app identity**: implement `IExplorerCommand`, register via `desktop4:FileExplorerContextMenus` in a full MSIX **or a sparse package ("packaged with external location")**. Registry-registered `IContextMenu` verbs land under "Show more options". The handler is an in-proc DLL loaded by Explorer (architecture must match). `IExplorerCommand_Impl` exists in the `windows` crate. | **Yes** for the top-level menu | <https://learn.microsoft.com/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer>, <https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps> [high]; one unresolved report of sparse-package verbs only appearing in the legacy menu [low] |
| **App execution alias** | `diogenes.exe` on PATH without touching PATH: `uap5:AppExecutionAlias` (packaged). Unpackaged equivalent: `App Paths` registry key. | Yes for alias | <https://learn.microsoft.com/windows/apps/desktop/modernize/desktop-to-uwp-extensions> *(from memory)* [medium] |
| **Protocol / file-type activation** | `diogenes:` URI scheme and file associations. WinAppSDK AppLifecycle "rich activation" supports unpackaged registration. | No | <https://learn.microsoft.com/windows/apps/windows-app-sdk/applifecycle/applifecycle-rich-activation> [medium] |
| **A real CLI** | Windows admins expect `app.exe /?`-style or PowerShell-friendly CLI; a thin PowerShell module (cmdlets wrapping the COM object or CLI, with object output) is the PowerShell-native idiom. | No | judgment [low] |
| **Shell property / preview / thumbnail handlers** | In-proc COM (`IPropertyStore`, `IPreviewHandler`, `IThumbnailProvider`; all have `_Impl` traits in the `windows` crate) so Explorer shows columns/preview for archive types. Preview handlers run in `prevhost.exe`. | Registry or package manifest | <https://learn.microsoft.com/windows/win32/shell/preview-handlers> *(from memory)* [medium]. Note Explorer already treats zip/7z/tar/rar as folders (§5), so the value is low for common formats. |
| **`winapp ui`** | Microsoft's WinApp CLI "inspects and interacts with running apps through UI Automation, and captures screenshots and recordings" — a first-party driver for our verification loop. | No | <https://learn.microsoft.com/windows/apps/dev-tools/winapp-cli/> [high] |

**Package identity is the recurring gate** (App Actions, modern context menu,
execution alias). A **sparse package** grants identity to an exe that stays
where it is; `winapp create-debug-identity` / `winapp run` do this for
development and the docs name Rust explicitly
(<https://learn.microsoft.com/windows/apps/dev-tools/winapp-cli/guides/rust>). [high]

---

## 5. Windows platform archive facilities

| Facility | What / formats | Since | Public API? | Runtime probe | Confidence |
|---|---|---|---|---|---|
| **Explorer's libarchive support** | Open/extract: `.tar`, `.tar.gz`, `.tar.bz2`, `.tar.zst`, `.tar.xz`, `.tgz`, `.tbz2`, `.tzst`, `.txz`, `.rar`, `.7z` (Insider build 23493, June 2023; shipped with the 23H2-era update KB5031455). Create: ZIP, 7z, TAR via "Compress to" + an "Additional options" wizard (methods reported: Store, Deflate, BZip2, LZMA1, LZMA2, PPMd), in 24H2. Microsoft support: "Windows 11, version 24H2 supports ZIP, RAR. 7z and TAR archive formats" and "does not support operations on encrypted archive files". Split archives not recognised. | 23H2 (read), 24H2 (write) | **None documented.** A Microsoft Q&A answer: Explorer "integrates these capabilities directly into the shell process"; no policy or registry control. Only reachable as a Shell namespace (below). | Shell-namespace bind on a sample archive | formats/versions [medium] (support page + press: <https://support.microsoft.com/en-us/windows/zip-and-unzip-files-8d28fa72-f2f9-712f-67df-f80cf89fd4e5>, <https://www.neowin.net/news/windows-11-insider-beta-channel-build-226212191-kb5029352-adds-archive-file-formats/>, <https://pureinfotech.com/windows-11-create-7-zip-tar-archive-files/>, <https://learn.microsoft.com/answers/a/12786689>); "no public API" [medium — absence of evidence] |
| **Shell namespace over archives** (zip folders, and presumably the libarchive formats) | Treat the archive as a folder: `SHCreateItemFromParsingName(path)` → `IShellItem::BindToHandler(BHID_EnumItems / BHID_Stream / BHID_SFObject)`; copy in/out with `IFileOperation`; or the scripting form `Shell.Application.NameSpace(zip).CopyHere(...)`. Gives Explorer's own progress/conflict UI for free. | zip: XP; others: 23H2+ | Yes (generic Shell APIs; no archive-specific contract) | Try the bind; failure = no handler | zip [medium — from knowledge]; **whether 7z/tar/rar expose the same `IShellFolder`/`IStream` behaviour to third-party callers is [unknown] — needs an experiment on Windows.** Known zipfldr weaknesses (no Unicode-name guarantees on old builds, no encryption, slow on many small files) are folklore [low]. |
| **`tar.exe`** | "based on libarchive's `bsdtar`"; Microsoft's page says it handles "`.tar`, `.tar.gz`, `.zip`, and `.7z`" and `-a` picks the format from the extension. Lives in `%SystemRoot%\System32`. Microsoft's own `windows-reactor-setup` shells out to it to unpack nupkg/msix (zip) files. | Windows 10 1803 | CLI only | Check the file exists; run `tar --version` — bsdtar prints its libarchive version and the linked codec libraries (zlib, liblzma, bz2lib, libzstd), which is exactly the capability list to parse | <https://learn.microsoft.com/windows/tar/> [high]; exact libarchive version per Windows build **[unknown]** (I recall 3.5–3.7 on Win11; do not rely on it) |
| **Compression API** (`cabinet.dll`, `compressapi.h`) | Raw buffer codecs: MSZIP, XPRESS, XPRESS_HUFF, LZMS. Not an archive format; no zip/deflate64/LZMA. Useful only for CAB-adjacent work. Bound in `windows` (`Win32_Storage_Compression`). | Windows 8 | Yes | `CreateCompressor(COMPRESS_ALGORITHM_*)` succeeds | <https://learn.microsoft.com/windows/win32/cmpapi/-compression-portal> [high] |
| **Cabinet FDI/FCI** (`cabinet.dll`) | Read/write `.cab`. Bound in `windows` (`Win32_Storage_Cabinets`). | forever | Yes | `FDICreate` | [medium — from knowledge] |
| **`System.IO.Compression` / `Compress-Archive`** | .NET, zip (+gzip/brotli/zlib streams). Not a native OS facility; using it means hosting .NET or shelling to PowerShell. | — | .NET | — | [high] |
| **WIM / DISM APIs** (`wimgapi.dll`) | `.wim` images. Niche. | — | Yes | — | [low] |

Probing design note: each of these fails differently (missing file, missing
namespace handler, HRESULT, non-zero exit), and CLAUDE.md requires recording
*why* a backend was rejected. `tar --version` output and a shell-bind HRESULT
are both cheap, side-effect-free probes.

Honest summary: on Windows the platform facilities are **weaker than a native
Rust backend** for everything except (a) "do it the way Explorer would, with
Explorer's UI" via `IFileOperation`, and (b) RAR *reading* (licensing makes
RAR awkward for a Rust backend; libarchive-in-Windows reads it). `tar.exe` is
the only one that is both documented and broad.

---

## 6. Cross-compiling to Windows, and testing without a Windows machine

### 6.1 Toolchains

| Route | What you need on Linux/macOS | Licence | Notes | Confidence |
|---|---|---|---|---|
| **`*-pc-windows-gnullvm` + llvm-mingw** | `rustup target add`, llvm-mingw (clang, lld, UCRT headers/libs, `llvm-rc`/`llvm-windres`) | All open source; **no Microsoft SDK download** | Tier 2 with host tools. This is what windows-rs CI uses from ubuntu-24.04. Produces PE binaries linked against UCRT. | <https://doc.rust-lang.org/rustc/platform-support/windows-gnullvm.html>, windows-rs `cross.yml` [high] |
| **`*-pc-windows-msvc` + `cargo-xwin`** (0.25.0, 2026-12-13; `xwin` 0.10.0, 2026-08-12) | clang/`clang-cl`, `lld-link`, `llvm-tools`; downloads and repacks the MSVC CRT + Windows SDK | "By using this software you are consented to accept the license at <https://go.microsoft.com/fwlink/?LinkId=2086102>" (Visual Studio Build Tools terms). Microsoft relaxed those terms in 2022 so Build Tools may be used to build open-source C/C++ dependencies without a VS licence *(from memory: <https://devblogs.microsoft.com/cppblog/updates-to-visual-studio-build-tools-license-for-c-and-cpp-open-source-projects/>)*; whether a given use is covered is a legal reading, not a technical fact. | Generates a CMake toolchain file; `cargo xwin test` runs under Wine. macOS supported via Homebrew LLVM. | <https://github.com/rust-cross/cargo-xwin> [high]; licence interpretation [low] |
| `x86_64-pc-windows-gnu` (GCC mingw-w64) | distro mingw | open | Works for Win32; `windows-reactor-setup` rejects it. | [high] |

Because windows-rs uses `raw-dylib`, **neither route needs Windows SDK import
libraries for API bindings**; the SDK is only needed for the C runtime and for
any C/C++ dependencies. [high]

### 6.2 Resources and manifests

- `embed-resource` 3.0.12 (2026-10-06): compiles `.rc` with whatever the
  target needs; credits "cross-compilation to Windows MSVC via LLVM-RC";
  3.x requires choosing `.manifest_optional()` / `.manifest_required()`.
  <https://github.com/nabijaczleweli/rust-embed-resource> [medium — README lacks the per-target matrix]
- `winresource` 0.1.34 (2026-10-12): icons + version info. [high: crates.io]
- `windows-resource`: 0.0.0 placeholder (2025-08-07). [high]
- Manifest without an `.rc`: pass `/MANIFEST:EMBED /MANIFESTINPUT:<file>` to
  the linker (`-Wl,` prefixed for gnullvm) — what `windows-reactor-setup`
  does. [high]
- The app manifest matters: Common Controls v6 dependency, `longPathAware`,
  UTF-8 active code page, per-monitor-v2 DPI, `supportedOS`, and — for
  self-contained WinUI — the reg-free WinRT `activatableClass` list. [medium — from knowledge]

### 6.3 Windows App SDK specifics when cross-compiling

- Bindings: `windows-bindgen` is pure Rust and reads `.winmd` on any host;
  the WinAppSDK winmds come out of the NuGet packages (zip files). Commit the
  generated file (bindgen's readme recommends this for libraries). [high]
- Framework-dependent: no SDK libs to link if using the OS dynamic-dependency
  API (Win11). The classic bootstrapper needs
  `Microsoft.WindowsAppRuntime.Bootstrap.dll` shipped beside the exe (callable
  via raw-dylib; no .lib needed). [medium]
- Self-contained: **`windows-reactor-setup` cannot be used from a non-Windows
  host as written** — it locates `curl.exe`/`tar.exe` via `%SystemRoot%\System32`
  and errors "SystemRoot is not set" otherwise (verified by inspection of
  `crates/libs/reactor-setup/src/lib.rs`, `system_tool`). The job itself
  (download nupkg → unzip → unzip inner msix → copy listed files → embed
  manifest) is host-agnostic and small to reimplement. [high]

### 6.4 Packaging off-Windows

| Task | Off-Windows option | Confidence |
|---|---|---|
| Build an MSIX | Microsoft's open-source MSIX SDK `makemsix` (build with `--pack`); `openappx` 0.7.0 (PyPI, 2026-10-15): "Build, sign, bundle and install Windows Appx/MSIX packages from Linux"; `msix` crate 0.4.0 (2022-12-21, stale). <https://learn.microsoft.com/en-us/windows/msix/msix-sdk/sdk-guidance>, <https://pypi.org/project/openappx/> | medium (none tried) |
| Sign | `osslsigncode`; `jsign` (supports MSIX and cloud key stores) *(from memory)* | low |
| `resources.pri` (MakePri) | Windows-only tool as far as I know; avoid qualified asset names, or generate on a Windows runner | low |
| Sparse-package manifest | It is just XML + a signed (nearly empty) MSIX; registration (`Add-AppxPackage -ExternalLocation`) happens on the user's machine | medium |
| WinApp CLI (`winapp pack/run/ui`) | **Windows-only** as far as I can find (winget / npm installs; all docs assume Windows). Status is stated inconsistently: Learn pages still carry a public-preview warning and v0.3 shipped 2026-04-22, while the Build 2026 blog says "WinApp CLI, now generally available" (<https://blogs.windows.com/windowsdeveloper/2026/06/02/build-2026-furthering-windows-as-the-trusted-platform-for-development/>) | medium |
| MSI | WiX is Windows/.NET; `cargo-wix` 0.3.9 (2025-03-13) | medium |

**Cannot be done off-Windows:** running or UI-testing a WinUI app; anything
needing a registered package (App Actions, modern context menu) to be
exercised; Store validation (WACK). [medium]

### 6.5 Testing without a Windows machine

- **Wine does not run WinUI 3.** WineHQ bug 56916 (Wine 9.12): "DevExpress
  WinUI FeatureDemo crashes on start due to missing Microsoft.ui.xaml.dll";
  Wine 11.0 (2026-01-13) headline features are NTSYNC and WoW64; Wine-Staging
  11.6 (April 2026) was still landing a "big patch series" toward
  DirectComposition, which "will still require a dwm.exe desktop window
  manager implementation". WinUI 3 sits on lifted composition/input stacks
  that Wine lacks.
  <https://list.winehq.org/archives/list/wine-bugs@list.winehq.org/thread/VUTAC6TZEOFG6JJA3PFLSM46LOU2GTKP>,
  <https://phoronix.com/news/wine-staging-11.6> [medium — no source says
  "works", several say "doesn't"; I did not try]. System XAML islands under
  Wine: **[unknown]**, assume no. Win32 common-controls apps do run (NanaZip's
  README mentions informal Wine 9.x testing).
- **GitHub-hosted Windows runners have an interactive desktop session.**
  Microsoft's WinApp CLI docs for UI tests: "the tests require a graphical
  session; use a Windows runner with `runs-on: windows-latest`"
  (<https://learn.microsoft.com/windows/apps/dev-tools/winapp-cli/ui-automation>,
  quoted via search snippet). Stronger evidence: windows-rs runs **live WinUI
  3 + UI Automation tests** in `reactor.yml` on `windows-2025-vs2026`; the
  test readme says "Live UI tests run on x64 and require an interactive
  desktop" and "CI enables animation effects on its disposable runners"
  (verified by inspection of `.github/workflows/reactor.yml` and
  `crates/tests/libs/reactor/readme.md`). Screenshots: `winapp ui` "captures
  screenshots and recordings"; or plain GDI/`Windows.Graphics.Capture`. [high]
- Self-hosted runners installed as a Windows *service* run in session 0 with
  no desktop — a known trap. [low — forum sources]
- Rust-side UIA driving: `uiautomation` 0.26.0 (2026-12-12) wraps the UIA
  client API; windows-rs has a `uiautomation` sample. [high: crates.io]

---

## Options for the Windows frontend

No winner picked here; a separate adversarial review decides. Things common to
every option: Win32 COM calls for `ITaskbarList3`, jump lists, `IFileOperation`,
OLE drag-out; an `IDispatch` local server for scripting; a sparse package for
identity-gated features; real-Windows CI for verification.

### Option A — WinUI 3, driven directly through our own `windows-bindgen` bindings

Generate (and commit) bindings for the subset of `Microsoft.UI.Xaml` we use;
our adapter builds and mutates the WinUI control tree imperatively. Reactor's
`native/` layer is the reference implementation to read, not a dependency.

- **For:** Most Windows-assed result. Zero non-Rust code. Full access to every
  WinUI API (AccessKey, `ListView` + `ISelectionInfo`/`IItemsRangeInfo`,
  `ItemsView`, `CommandBarFlyout`, `TitleBar`, experimental `TableView` later).
  Our abstraction owns the idiom mapping, which is the experiment. Bindgen runs
  on any host, so cross-compiling is unaffected. Same technique Microsoft uses
  in-tree, so breakage in bindgen would break them too.
- **Against:** We own a non-trivial unsafe-ish WinRT layer (delegates,
  reference cycles, `XamlReader::Load` strings for templates/styles, COM object
  lifetime on the UI thread — reactor has leak diagnostics for a reason).
  Details list with column headers must be hand-built. Settings cards
  re-composed by hand. Runtime distribution to solve (framework-dependent ⇒
  user installs runtime, and the simple OS bootstrap is Win11-only;
  self-contained ⇒ ship tens of DLLs, size unmeasured, staging step to write).
- **Risks:** "No-XAML" is officially off the paved road; a WinUI update could
  change what `XamlControlsXamlMetaDataProvider` covers. Untestable in this
  sandbox or under Wine. gnullvm + WinUI is unproven.

### Option B — WinUI 3 through `windows-reactor` as the renderer

Our platform adapter lowers the central definition into reactor `View` trees
and messages; reactor reconciles against WinUI.

- **For:** Least code to first window. Microsoft-maintained, CI-tested with
  UIA, handles bootstrap/self-contained/threading/leaks. Declarative
  reconciliation may map naturally from a declarative central definition.
  Arguably not a "generic multi-platform toolkit": it is Windows-only and
  renders stock WinUI controls.
- **Against:** Preview ("public APIs may change"), seven months old. Closed
  API with no escape hatch to the underlying WinUI objects: today that means no
  access keys, no multi-select reporting from `ListView`, no virtualised
  `ListView`, limited drag source support — each a first-party-feel
  requirement for a file-list app. Two reconcilers stacked (ours → reactor →
  WinUI). The *idiom decisions* would be partly reactor's.
  `windows-reactor-setup` does not run on non-Windows hosts.
- **Risks:** Blocked on upstream for every missing WinUI feature, or we fork
  74k lines. API churn. If the experiment's point is "our own abstraction
  library", a judge may see B as outsourcing the Windows adapter.

### Option C — Win32 common controls v6 (optionally with Mica/dark title bar via DWM)

The 7-Zip / NanaZip-Classic architecture: `SysListView32` in virtual mode,
header control, ReBar/toolbar or menu bar, TaskDialog, common item dialogs.

- **For:** Everything ships in the OS; smallest binary; fastest startup and
  lowest memory; the best-proven huge-list control on the platform; first-class
  OLE drag-and-drop (delayed-render drag-out is a solved problem here);
  excellent, stable Rust bindings; cross-compiles trivially on every route;
  **runs under Wine**, so the sandbox can launch and screenshot it.
- **Against:** Does not look or feel like a current first-party Windows 11 app:
  no Fluent controls, no rounded acrylic flyouts, no WinUI command bar; dark
  mode only through undocumented uxtheme behaviour with per-control fix-ups.
  A long-time Windows user would place it next to 7-Zip, not next to Explorer
  or Photos — which fails VISION's stated test for this platform.
- **Risks:** Undocumented dark-mode hooks can change with any Windows update.
  Pressure to custom-draw to close the visual gap, which VISION forbids.

### Option D — System XAML (`Windows.UI.Xaml`) islands in a Win32 window, via bindgen

The Windows Terminal / NanaZip-Modern architecture, minus C++: Win32 top-level
window, `DesktopWindowXamlSource`, system XAML controls, optionally WinUI 2.8
styles.

- **For:** The XAML engine ships in Windows 10 1903+ — no runtime to
  distribute for stock controls. Same no-XAML-compiler techniques as A apply
  (`IXamlMetadataProvider`, `XamlReader::Load`). Can mix a Win32 virtual
  list-view with XAML chrome. Terminal proves the look still passes as current.
- **Against:** Maintenance-only platform ("bug, reliability, and security
  fixes"). To look like Terminal you need the WinUI 2 `Microsoft.UI.Xaml`
  framework package, which for unpackaged apps is conditional/awkward, so the
  "ships in the OS" advantage largely evaporates. Documented island defects
  (no live light/dark switch, ContentDialog text input). No published Rust
  bindings and no credible Rust precedent — we would be first.
- **Risks:** Building on what Microsoft is migrating away from; least
  community knowledge of the four; behaviour under bindgen-generated
  `Windows.UI.Xaml` bindings is entirely unverified.

### Open questions a decision should not paper over

1. Does a WinUI 3 `ListView`/`ItemsRepeater` fed by a Rust
   `IObservableVector` scroll 100k–1M rows "like Explorer"? (Reactor's
   `virtual` and `stress` samples are the place to measure.) **[unknown]**
2. Can WinUI 3 start a delayed-render drag of virtual files to Explorer, or
   must we drop to OLE `DoDragDrop`? **[unknown]**
3. Self-contained runtime size and cold-start time for a Rust WinUI app.
   **[unknown]** (press reports 3.34 MB for a framework-dependent Rust reactor
   gallery vs 128 MB for C# — <https://www.ithome.com/0/960/337.htm>, [low])
4. Does a gnullvm-built WinUI app launch? **[unknown]**
5. Do Explorer's libarchive formats behave as ordinary Shell folders for
   third-party callers? **[unknown]**
6. Minimum OS: Windows 11 only (simplest bootstrap, matches "modern Windows")
   or Windows 10 too? Affects A/B bootstrap and D's value. **Owner's call.**

## 7. What an archive manager's jobs are like on Windows

As of 2026-12-26. **Read, not run:** nobody has looked at Windows for this. Two kinds of page are cited, and they are not equals: the current ones under
`/windows/apps/`, and the "Windows User Experience Guidelines" under `/windows/win32/uxguide/`, which say of themselves that they were "created for Windows 7 and
ha[ve] not been updated". What Diogenes makes of it is in `plans/windows/outline.txt`.

### 7.1 Extract all, and asking for a folder

- **File Explorer's own**, Windows 11: "right-click … the folder, select **Extract All...**, and then follow the instructions"
  ([Microsoft Support](https://support.microsoft.com/en-us/windows/zip-and-unzip-files-8d28fa72-f2f9-712f-67df-f80cf89fd4e5)). The instructions are a wizard,
  "Extract Compressed (Zipped) Folders": a path that begins as the place of the archive, "Browse", a checkbox "Show extracted files when complete", and "Extract"
  ([How-To Geek](https://www.howtogeek.com/749206/how-to-zip-and-unzip-files-on-windows-11/), a third party). It does "not support operations on encrypted archive
  files" (Microsoft Support). That its button on the command bar has a label is from memory.
- No API opens that wizard for another app; none was found. "For new programs, use the Open Files dialog in the 'pick folders' mode", by `FOS_PICKFOLDERS`
  ([common dialogs](https://learn.microsoft.com/windows/win32/uxguide/win-common-dlg)).
- "Start commit button labels with a verb"; "use specific commit button labels that make sense on their own"
  ([dialog boxes](https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box)). The dialog's own word is "Select Folder" (from memory). So
  `SetOkButtonLabel` gets "Extract", the operation's verb, and the title says which files ("Extract all", "Extract to"; since 2026-12-26, 0042 section 5).
- **Which API.** 0005 D6.5 ruled `IFileOpenDialog`. Since 1.8 the Windows App SDK has `Microsoft.Windows.Storage.Pickers.FolderPicker`, which could do the same:
  `CommitButtonText`, a `SuggestedFolder` that the last choice does not override, which is what the plan calls `Imposed`
  ([reference](https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.windows.storage.pickers.folderpicker.suggestedfolder?view=windows-app-sdk-2.0)), and
  use in an elevated process, by the [release notes](https://learn.microsoft.com/windows/apps/windows-app-sdk/release-notes/windows-app-sdk-1-8) and against
  [another page](https://learn.microsoft.com/windows/uwp/files/quickstart-using-file-and-folder-pickers), which says it "cannot be used" there. What speaks for the older one is that
  classic chrome needs it: under Wine the Windows App Runtime does not start (0005 "Spike results", 12). Not tried, either of them.
- `SetFolder` "is not a good or expected user experience" unless there is "a very specific reason"
  ([common item dialog](https://learn.microsoft.com/windows/win32/shell/common-file-dialog)). Here it is that the folder is the archive's, as Explorer's wizard has it.

### 7.2 Ctrl+E, and one glyph for three actions

- Ctrl+E is "Select the search box" in File Explorer, together with Ctrl+F
  ([all of Windows' shortcuts](https://support.microsoft.com/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec)), and "Begin editing mode" in the
  table of common accelerators ([keyboard accelerators](https://learn.microsoft.com/windows/apps/develop/input/keyboard-accelerators)). Ctrl+Shift+E expands Explorer's folder tree.
  "Don't assign different meanings to well-known shortcut keys" ([keyboard](https://learn.microsoft.com/windows/win32/uxguide/inter-keyboard)).
- That page recommends keys that clash with nothing: Ctrl+G, J, K, L, M, Q, R, T, Ctrl and a digit, F7, F8, F9, F12, and more. None of them says "extract", and no
  first-party app has one for it that was found, so Extract all has none. It has its access key: **Alt, E**. Explorer's wizard has no shortcut either, from memory.
- The rows of the table of taken keys were checked against the three pages on this day, and each now cites the one that has it. **Ctrl+L was in none** and says so.
- A command bar's labels: "consider moving labels to the right of app bar button icons to improve legibility"
  ([command bar](https://learn.microsoft.com/windows/apps/develop/ui/controls/command-bar)). "Extract to" was a bare glyph beside "Extract here" with the same one. A split button
  is possible there (`SplitButtonCommandBarStyle`, same page), as KDE's toolbar has it, and needs a noun in the plan. Words need none.

### 7.3 The progress window

All from [dialog boxes](https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box) but where it says otherwise.

- "Implement modeless progress dialogs so that they continue to run even if the owner window is closed." Its title: "a gerund phrase …, ending with an ellipsis", and on the taskbar
  "concisely placing the distinguishing information first. Examples: '66% Complete'".
- "The Close button on the title bar should have the same effect as the Cancel or Close button."
- **One for all jobs.** Explorer since Windows 8: "review and control all the Explorer copy jobs currently executing in one combined UI … saving you from having to navigate through
  multiple floating dialogs"
  ([Building Windows 8](https://learn.microsoft.com/archive/blogs/b8/improving-our-file-management-basics-copy-move-rename-and-delete), 2011). So Close cancels all of them. That
  Explorer's does was not found written, and is from memory.
- "Label the button Cancel if canceling returns the environment to its previous state …; otherwise, label the button Stop." An extraction that is cancelled may leave files that were
  already in place, so by that rule ours would be "Stop". The plan has "Cancel", which is 0027's word and Explorer's as remembered.
- "Close the progress dialog automatically on successful completion. Otherwise … display the feedback in the progress dialog, and change the Cancel button to Close." And "**Don't use a
  notification for completion feedback.** Use either a progress dialog or an action success notification, but not both." So the notification comes only when the window has gone
  without a word. The current page on [notifications](https://learn.microsoft.com/windows/apps/develop/notifications/app-notifications/app-notifications-ux-guidance) allows a
  progress bar in one, so that "the user doesn't have to check back in your app"; with a window that shows it already, that would be a third bar beside the taskbar's.
- "Program initiated dialog boxes shouldn't take input focus": `SW_SHOWNOACTIVATE`, for that window and for a question without an owner.

### 7.4 What is asked meanwhile

Since 0036 there is a fourth question, whether to go ahead, and it has a "Cancel", which Enter and Escape both press: by the same page, for at that moment stopping costs nothing. What is said below is of the three others.

- Explorer's first dialog offers all at once ("Replace all" or "Skip all"), and the second each pair of files with a checkbox. Usability tests took the words "newer" and "larger" out
  again; "the newer and larger metadata values are **bold**" instead
  ([Building Windows 8](https://learn.microsoft.com/archive/blogs/b8/designing-the-windows-8-file-name-collision-experience), 2011). The plan has the bold values, and one dialog with a
  checkbox, since a job asks as it goes and does not know all collisions beforehand.
- "Risky action confirmations: don't proceed (or the safe choice)" is the default ([confirmations](https://learn.microsoft.com/windows/win32/uxguide/mess-confirm)): Enter skips.
- "If users just need to cancel the dialog but not the task, use a button with a specific, negative response …, and don't have a Cancel button": "Skip", "Keep locked". "Label the button that
  cancels the entire task with Cancel": ours says "Stop", because Escape would have to press a "Cancel", and stopping can cost all that the job has done. Escape presses "Keep locked", and in the
  other two nothing: the question is left for later, and "Answer…" in the job's row brings it back (0028). What Explorer's Escape does was not found.

### 7.5 Exit

No page says what Exit does while a job runs, and no first-party app was found that shows it. 0027 item 5 reasons from the first line of 7.3.

### 7.6 Telling somebody that what they asked for was not done

As of 2026-12-26. Read, not run. What Diogenes makes of it: `refusals` in `plans/windows/outline.txt`.

- "Provide a Close button. Don't use OK for error messages, because this wording implies that problems are OK", but where the wording is fixed, as in `MessageBox`
  ([error messages](https://learn.microsoft.com/windows/win32/uxguide/mess-error), "Commit buttons"). The main instruction has sentence capitals and no full stop; the text below it whole sentences, three at most.
- The same page would rather have "problem" and "can't" than "failure" and "failed to". Ours says "has failed", because that is what is said of a job that failed, and one cause should not have two names (0030 section 5). If the
  words are changed, change both.
- "Notifications are for asynchronous information only" ([notifications](https://learn.microsoft.com/windows/win32/uxguide/mess-notif)): what a person has just done is answered in a dialog.
