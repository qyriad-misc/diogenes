# Brief 05 — FOR the proposition (Windows frontend: WinUI, driven from Rust)

**Summary.** "A current first-party Windows 11 app" is a statement about WinUI idioms (command bar
with overflow, `CommandBarFlyout` context menus, Mica, content in the title bar, `ContentDialog`,
theme and accent that follow the system), and those idioms exist as stock, still-developed
controls in exactly one toolkit; since May 2026 Microsoft itself ships a Rust library that drives
that toolkit with no XAML compiler and no C#, and tests it on GitHub-hosted runners. Sharpened to
**WinUI through our own `windows-bindgen` bindings, shipped self-contained and unpackaged, with a
sparse identity package as an additive layer, Win32 COM for everything that is shell rather than
UI**, the proposition is the route that can pass VISION's test for Windows without standing on
a maintenance-only platform or an undocumented theming hook. Its costs are real (57 MiB of
runtime beside the exe, a WinRT object layer we own, a details header composed by hand, no
verification inside the Linux sandbox) and each buys something the alternatives cannot offer.

State of the record on 2026-12-24: no rulings exist, so nothing binds or conflicts.
`docs/research/windows.md` is cited as **[R §n]**; what I re-checked today, and how, is under
"Evidence". Names borrowed from Motions 01–03 (`ActionDecl`, realiser, snapshot) are placeholders.

## 1. What I changed in the proposition, and why

1. **"Unpackaged" becomes "self-contained and unpackaged by default; identity is additive."**
   The Windows App Runtime files sit beside the exe, so the app is a folder that runs wherever
   it is copied [M4]. A sparse package ("packaging with external location"), registered by the
   installer when a trusted signature exists, unlocks only the identity-gated surfaces: App
   Actions ("Apps must have package identity in order to register an app action" [M6]) and the
   modern Explorer context menu [R §4.3]. Why: framework-dependent deployment makes the user
   install a runtime first; full MSIX makes a trusted signature a precondition for installing
   at all. A good default is a default, not a ceiling.
2. **Our own generated bindings crate, output and type filter committed; *not*
   `windows-reactor` as renderer.** Reactor's public API has no access keys, a single-index
   list selection callback and no route to the underlying WinUI objects [R §2.3]. Its `native/`
   layer is our reference implementation and our canary.
3. **"No XAML compiler" does not mean "no XAML strings".** `DataTemplate` and `ControlTemplate`
   cannot be built from code on stable WinUI [R §2.2], so `XamlReader::Load` is allowed in one
   module, for templates and styles only.
4. **Windows 11 is the floor** (my recommendation; the owner's call). VISION says "modern
   Windows"; Windows 10 Home and Pro left support on 2025-10-14 [M11].
5. **The realiser is split into a pure *plan* and a toolkit-touching *apply*** (§5): my answer
   to the owner's input on verification.
6. **Four spikes with kill criteria and a fallback ladder** (§7), because the motion asks for
   them and several facts are still unknown.

## 2. The principle

VISION defines native as "the platform's own toolkit, driven directly" and forbids custom-drawn
lookalikes. The realiser's job is to choose among a platform's idioms, and it can only choose
among controls that exist. So the question is which toolkit *owns the idioms*.

- Microsoft's developer FAQ: "If you're building a new Windows-only app, we recommend using
  WinUI", and "Microsoft has also built many WinUI apps, such as Windows 11 File Explorer and the
  Photos app" [M1].
- Common controls have no `CommandBarFlyout`, `InfoBar`, `ContentDialog` or `TitleBar` (their
  toolbar, rebar and menu are an older idiom set) and no documented dark mode: Microsoft's page
  on Win32 theming says frameworks such as WinUI "automatically detect a system's theme", then
  documents only detection and the dark *title bar*, and states that it "does not cover
  specifics of how to repaint and render your app UI using a Dark mode color set" [M2]. A Win32
  realiser would map intent onto the idioms of 7-Zip, or custom-draw its way out, which VISION
  forbids. The experiment would measure the wrong platform.
- System XAML (`Windows.UI.Xaml`) has the idioms, and with WinUI 2 styles looks much the same
  to a user [R §1.1]. But Microsoft now only maintains it ("continue to receive bug,
  reliability, and security fixes" [M1]), its island documentation lists defects that land on
  this app (§4, example C) [M3], and the `windows` crate publishes no bindings for it [R §2.1].

"Mostly Rust" holds without an asterisk: no C#, no C++, no compiled XAML.

## 3. What it implies, concretely

```
crates/
  diogenes-winui-sys/            generated bindings; nothing hand-written
    winmd/                       Microsoft.UI.Xaml.winmd … from the pinned WinAppSDK NuGet packages
    winui.filter                 the types we use: a reviewable diff each time the realiser
                                 reaches for a new control
    src/bindings.rs              windows-bindgen output, committed (bindgen runs on any host)
  diogenes-realise-winui/
    src/plan/                    PURE. definition + state → WinuiPlan. Builds and tests on Linux.
    src/apply/                   plan → live Microsoft.UI.Xaml objects. Windows only.
      app_shim.rs                Application subclass, IXamlMetadataProvider → XamlControlsXamlMetaDataProvider
      markup.rs                  the only caller of XamlReader::Load; each string says why
      collection.rs              WinuiCollectionSource
    src/shell/                   Win32 COM: taskbar.rs, jump_list.rs, drag_out.rs, pickers.rs
    src/runtime.rs               finds the staged runtime; fails with a precise message
  diogenes-automation-com/       IDispatch local server generated from the automation model
  diogenes-shellext-windows/     cdylib loaded by Explorer: IExplorerCommand. No UI toolkit.
xtask stage-winappsdk            nupkg → inner msix → listed files + reg-free WinRT manifest
```

```rust
/// Where one action surfaces on Windows. The *output* of an idiom rule; never written in the
/// central definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WinuiPlacement {
    CommandBarPrimary { label: WinuiLabelPosition },
    CommandBarSecondary,              // the "…" overflow
    ContextFlyoutPrimary,             // icon row of a CommandBarFlyout
    ContextFlyoutSecondary,
    AcceleratorOnly,
}

/// Why a placement was chosen, kept beside the choice so `--explain-plan` can print it.
#[derive(Debug, Clone)]
pub struct WinuiPlacedAction {
    pub action:     ActionId,
    pub placements: Vec<WinuiPlacement>,
    pub access_key: Option<WinuiAccessKey>,      // KeyTip shown on Alt
    pub rule:       &'static WinuiIdiomRuleDoc,  // the rule's name, reasoning and source URL
}

/// The heuristic is a default. An app that knows better supplies its own rules.
pub trait WinuiIdiomRules: std::fmt::Debug {
    fn place(&self, action: &ActionDecl, scene: &SceneDecl) -> WinuiPlacedAction;
    fn wants_menu_bar(&self, app: &AppDecl) -> bool;    // default: false, as Explorer and Photos
}

/// Everything the apply stage will build, as data. `Debug` output is the golden-test format.
#[derive(Debug, Clone)]
pub struct WinuiPlan { pub windows: Vec<WinuiWindowPlan>, /* … */ }

/// The items source handed to ListView. bindgen's `.implements([...])` emits the `_Impl` traits.
/// IObservableVector<IInspectable> + IVector + IIterable: random-access rows, no eager walk.
/// ISelectionInfo:  the control *asks us* about selection, in ranges.
/// IItemsRangeInfo: the control tells us which rows it holds, so we know what to keep warm.
#[derive(Debug)]
pub struct WinuiCollectionSource {
    snapshot:  RefCell<Arc<CollectionSnapshot>>,
    selection: RefCell<SelectionRanges>,
    changed:   WinuiVectorChangedHandlers,
}

/// What can stop the app before any XAML exists. Shown with MessageBoxW, logged first.
#[derive(Debug)]
pub enum WinuiRuntimeProblem {
    RuntimeFileMissing { looked_in: PathBuf, first_missing: &'static str },
    ClassNotActivatable { class: &'static str, hresult: HRESULT },
}
```

## 4. Worked examples

### A. "Extract the selection"

The definition states: selection-scoped, primary importance, opens a further prompt (choose a
destination), starts a job, is a scripting verb.

- **Windows.** `place` returns `CommandBarPrimary` and `ContextFlyoutSecondary`. Apply creates an
  `AppBarButton` in the `CommandBar` with an `AccessKey` and a `KeyboardAccelerator`, and an
  entry in the list's `CommandBarFlyout`, which Microsoft calls "the recommended control for
  creating context menus" [R §1.2]. No menu bar exists unless the app overrides
  `wants_menu_bar`. The destination prompt is the system folder picker
  (`Microsoft.Windows.Storage.Pickers`). The job appears in the window, on the taskbar button
  (`ITaskbarList3` on the HWND from `IWindowNative`) and as an app notification on completion.
  The same declaration yields `Extract` on the `IDispatch` document object
  (`(New-Object -ComObject Diogenes.Application).Open($p).Extract($dest)`), and, when the
  identity package is registered, an App Action and an `IExplorerCommand` verb in Explorer's
  top-level context menu.
- **macOS.** An `NSToolbarItem` and a menu-bar item with a key equivalent, both validated
  through the responder chain; `NSOpenPanel` as a sheet; a command in the `.sdef`.
- **KDE.** A `QAction` in the `KActionCollection`, placed in toolbar and menu bar by KXMLGUI and
  rebindable by the user; a `KJob` that Plasma's job tracker shows; a D-Bus method.
- **GNOME.** A `GAction`; a header-bar button, the rest in the primary menu; `GtkFileDialog`;
  the action group on D-Bus.

Four sets of controls from one declaration, each of them stock. With common controls the first
bullet becomes "a toolbar button and a menu item": the idiom of 7-Zip, not of Explorer or Photos.

### B. A 100,000-entry archive, sorted by size, with a shift-click range

- **Windows.** A `ListView` in extended selection mode whose `ItemsSource` is a
  `WinuiCollectionSource`. This is the documented random-access route: "A ListView that uses
  random access data virtualization to view a collection of a million items can load items
  100,000-100,050", through `IObservableVector<T>` and optionally `IItemsRangeInfo` and
  `ISelectionInfo` [M7]. Cells are filled imperatively in `ContainerContentChanging`. The row
  template is one `DataTemplate` string generated from the declared columns (`markup.rs`). With
  `ISelectionInfo` the control asks the source to select *ranges*, so a shift-click across
  40,000 rows should be one `SelectRange` and not 40,000 item events (spike 1 checks this).
  Sorting swaps the snapshot, raises a reset and restores selection by identity.
  The column header row (sort glyph, resize grips) is composed by us from stock controls: there
  is no stable first-party grid, in any language [R §1.2].
- **macOS.** View-based `NSTableView`; the data source answers by row; selection is an
  `NSIndexSet`; columns carry sort descriptor prototypes.
- **KDE.** `QTreeView` over a `QAbstractItemModel` whose `data()` forwards to Rust;
  `QHeaderView` sorts and resizes; `QItemSelectionModel` holds ranges.
- **GNOME.** `GtkColumnView` over a `GListModel` wrapped in `GtkMultiSelection`; column sorters;
  list-item factories bind rows.

All four are "pull by position, selection as ranges": the Windows adapter has the same shape as
the other three.

### C. "Enter the password for this archive"

Windows: a `ContentDialog` holding a `PasswordBox`. macOS: an `NSAlert` sheet with a secure
field as accessory view. KDE: `KPasswordDialog`. GNOME: an `AdwAlertDialog` with a password
entry row. This small case sorts the Windows candidates: the system-XAML island documentation
says islands "do not support hosting a ContentDialog that contains a control that accepts text
input" [M3], and `TaskDialog` has no text field, so Win32 means a dialog template of our own in
the pre-Fluent look.

## 5. Verification without a Windows machine

The owner's input asks that routes be weighed by how well hosted CI can verify them.

- **This route has the strongest precedent of any.** windows-rs runs live WinUI windows driven
  through UI Automation on a GitHub-hosted runner (`runs-on: windows-2025-vs2026`), on every pull
  request, with leak diagnostics that "fail any fixture that leaks COM objects or delegates"
  [R1]. That is a Rust WinUI program verified with no human present, in the repository our
  bindings generator comes from. One caveat: that x64 image is Windows Server 2025; the hosted
  Windows 11 image is Arm64 (`windows-11-arm`) [G1]. The live job should run on both, and the
  first run tells us whether the Arm64 one can.
- **Microsoft ships a driver.** `winapp ui` "Works with any Windows app — WPF, WinForms, Win32,
  Electron, and WinUI 3", takes screenshots, and documents a GitHub Actions recipe [M8].
- **Plan/apply moves most of the verification to Linux.** Idiom rules are pure: a sandbox
  `cargo test` checks "Extract is a primary command with access key E" against a golden
  `WinuiPlan`, and `cargo check --target x86_64-pc-windows-gnullvm` type-checks apply, since
  bindgen runs on any host [R §6.3]. Windows CI then has two things left to show: that apply
  builds what the plan says (assert the UI Automation tree; each `AutomationId` derives from
  the `ActionId`, so the expected tree is *generated from the central definition*), and that
  it looks right (screenshots in light, dark and high contrast, uploaded as artifacts).

```yaml
jobs:
  windows-live:
    runs-on: windows-2025-vs2026          # same image Microsoft uses for its WinUI tests [R1]
    steps:
      - run: cargo xtask stage-winappsdk && cargo build -p diogenes-windows
      - run: cargo test -p diogenes-realise-winui --test live   # launches, asserts the UIA tree
        env: { RUSTFLAGS: "--cfg windows_cast_diagnostics" }    # leaked COM objects fail the run
      - run: cargo xtask windows-screenshots --themes light,dark,high-contrast
      - uses: actions/upload-artifact@v4
        with: { path: target/verify/windows/ }
```

**"Win32 can be launched under Wine in the sandbox."** True, and it verifies Wine. In Wine's
current source `AllowDarkModeForWindow` and `SetPreferredAppMode` are `FIXME … stub` and
`DwmSetWindowAttribute` is a stub that returns `S_OK` [W1]: the parts of a "modernised" Win32
app that are fragile on real Windows (undocumented dark mode, Mica) are the parts Wine cannot
show. Both routes need real Windows for the claim that matters, and there the same tools
verify both.

## 6. Costs, and why they are worth paying

1. **Size.** Measured today: the 118 entries a self-contained deployment stages from
   `Microsoft.WindowsAppSDK.Runtime` 2.6.4 (x64) are **57.3 MiB on disk, 22.4 MiB deflated**
   [E1]; most of the download. It buys a toolkit version we choose: no Windows update can change
   the WinUI we tested, which the Win32 dark-mode route cannot say of `uxtheme`.
2. **A WinRT object layer we own**: delegates, reference cycles, UI-thread lifetimes. The
   equivalent layer in reactor is about 17.7k hand-written lines for a much wider control set
   [R1]. The mitigation is mechanical (leak diagnostics in CI) and the reference is maintained.
3. **Hand-composed pieces**: the details header and settings cards (`SettingsCard` is a C#
   Community Toolkit control [R §1.2]). Compositions of stock controls with theme resources,
   not custom drawing.
4. **Heavier than Win32** in start-up time and memory. Unmeasured; spike 0 measures it.
5. **Every visual check is a CI round trip**, and the no-compiler route is off the paved road
   ("an unsupported scenario" in the C++ precedent [R §2.2]). Plan/apply bounds the first;
   pinning the runtime, and Microsoft's dependence on the same technique, bound the second.
6. **Identity needs a trusted signature**: the identity package "must be signed with a
   certificate that is trusted on the target computer" [M5]. Without one, App Actions and the
   modern context menu do not ship; the app itself is unaffected. Hence identity is the
   additive layer, not the foundation.

The alternative to paying these is a frontend that fails the one sentence VISION gives for
Windows (Win32), or one that stands on a platform Microsoft now only maintains (system XAML).

## 7. Objections, spikes, and the fallback ladder

**"`SysListView32` is the proven huge list; WinUI lists are unproven at this size."** The
documentation describes the million-row case [M7], but nobody has measured *our* case
[R, open question 1]; spike 1 does, with a fallback that costs one component. Note also: Explorer
itself left the list-view control in Windows 7 ("Items View replaces the list-view control for
presenting items in the default view of Windows Explorer" [M10]) for a component that, to my
knowledge, is not offered to applications. Neither route gets "Explorer's list"; the choice is
between the current public list control and the previous one.

**"Use a Win32 frame with WinUI islands from the start."** Microsoft's guidance for islands is
incremental modernisation of an existing UI, and it advises a full WinUI window "when
maintaining two UI frameworks would add more complexity than it removes"; the host must wire
message pre-translation and focus entry and exit by hand, and owns the island's bounds across
the seam [M9]. That is a cost to accept when a spike forces it, not a starting position.

**"Dragging entries out to Explorer needs OLE."** Probably yes: delayed rendering uses
`CFSTR_FILEDESCRIPTOR`/`CFSTR_FILECONTENTS` on an `IDataObject` [R §1.2]. That code is identical
under every option and is what the motion's "classic COM for shell integration" clause is for.
The unknown is only whether an OLE drag can be started cleanly from a WinUI pointer gesture
(WinUI's UI thread is an STA [R1], which OLE requires).

| Spike (hosted runner, before any feature work) | Pass | If it fails |
|---|---|---|
| 0. Hello window: built natively *and* cross-built with gnullvm on Linux, launched, UIA tree and screenshot uploaded; cold start and working set recorded | both binaries launch | gnullvm fails → cross-compile with `cargo-xwin`/MSVC, or build on the runner; record it |
| 1. 1,000,000-row `ListView` on a Rust source: scripted scroll and a shift-click across 500k rows | row fetches bounded by viewport; one `SelectRange`; no multi-second stall | rung 1 below |
| 2. OLE drag-out started from a WinUI list row, dropped on a test `IDropTarget` | contents requested only on drop | copy-to-temp drag as recorded limitation; revisit rung 1 |
| 3. Sparse package registered with a self-signed certificate | process reports package identity | identity features recorded as "packaged builds only" |

Fallback ladder, each rung keeping everything above it:

1. **One component retreats.** If spike 1 fails, the collection scene alone becomes a virtual
   `SysListView32` in a Win32 frame, with the command bar, flyouts, dialogs and settings as WinUI
   islands (`Microsoft.UI.Xaml.Hosting.DesktopWindowXamlSource`; "XAML Islands … are no longer
   experimental" since Windows App SDK 1.4 [M9]). Same bindings, same plan, same apply for
   everything but the list.
2. **Stay pinned.** If a Windows App SDK release breaks the no-compiler route, self-contained
   deployment makes "remain on the last good runtime" a legitimate shipped state.
3. **A generic shim.** Only if pure-Rust WinUI proves unworkable in a way reactor has somehow
   not hit: a small C++/WinRT DLL that exposes WinUI and contains no app logic. Not C#, which
   would add a second runtime.

## 8. What I ask the judge to rule

Toolkit: WinUI (Windows App SDK), full WinUI window. Bindings: our own `windows-bindgen` crate,
committed; reactor as reference only. Deployment: self-contained and unpackaged by default,
runtime staged by a host-agnostic xtask; sparse identity package additive; Windows 11 floor.
Shell and automation: Win32 COM. Fallback: the ladder above. Verification: plan tests in the
sandbox; UIA-tree assertions, leak diagnostics and screenshots on a hosted Windows runner; the
four spikes first, with their results written into `docs/research/windows.md`.

## Evidence

Checked today (2026-12-24) unless marked otherwise.

- **[E1]** Verified by experiment in the Linux sandbox
  (`/tmp/claude-0/s/696068242576/scratchpad/litigation/m05for/dl`): downloaded
  `https://www.nuget.org/api/v2/package/Microsoft.WindowsAppSDK.Runtime/2.6.4` (171.9 MB),
  opened `tools/MSIX/win10-x64/Microsoft.WindowsAppRuntime.2.msix` inside it, and summed the
  entries named in windows-rs `crates/libs/reactor-setup/assets/runtime.txt` (118 entries, none
  missing): 57.3 MiB uncompressed, 22.4 MiB as deflated in the msix; largest file
  `microsoft.ui.xaml.dll`, 14.5 MiB. Done with Python's `zipfile` on Linux, which also shows the
  staging step needs nothing from Windows. Not launched; start-up cost remains unknown.
- **[R1]** microsoft/windows-rs at `aea547d1c70b8ec1859c9935e77631279894f65e`, read locally:
  `.github/workflows/reactor.yml` (runner label; "Cast diagnostics also fail any fixture that
  leaks COM objects or delegates"); `crates/tests/libs/reactor/readme.md` ("Live UI tests run on
  x64 and require an interactive desktop"; "CI enables animation effects on its disposable
  runners"); `crates/libs/reactor/src/native/` is 17,746 lines excluding the generated
  `bindings.rs`; `native/app/mod.rs` ("WinUI requires an STA thread").
  <https://github.com/microsoft/windows-rs>
- **[G1]** <https://github.com/actions/runner-images> README: "Windows Server 2025 | x64 |
  `windows-latest`, `windows-2025`, or `windows-2025-vs2026`"; "Windows 11 Arm64 with Visual
  Studio 2026 | arm64 | `windows-11-arm`". Whether Mica and the other Windows 11 visuals render
  identically on the Server image is unknown to me.
- **[W1]** Wine `master`: `dlls/uxtheme/system.c` (`AllowDarkModeForWindow`,
  `SetPreferredAppMode`: `FIXME("…stub")`), `dlls/dwmapi/dwmapi_main.c`
  (`DwmSetWindowAttribute`: stub). <https://github.com/wine-mirror/wine>
- **[M1]** <https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/get-started/windows-developer-faq.md>
- **[M2]** <https://learn.microsoft.com/windows/apps/desktop/modernize/apply-windows-themes>
- **[M3]** <https://learn.microsoft.com/windows/uwp/xaml-islands/xaml-islands> (also: content
  "doesn't respond to Windows theme changes from dark to light or vice versa at run time";
  WinUI 2 controls in an app "not packaged using MSIX" only with a prerelease package or the
  Dynamic Dependencies API)
- **[M4]** <https://learn.microsoft.com/windows/apps/package-and-deploy/self-contained-deploy/deploy-self-contained-apps>
  ("You can xcopy-deploy the resulting files, or include them in a custom installer.")
- **[M5]** <https://learn.microsoft.com/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps>
- **[M6]** <https://learn.microsoft.com/windows/ai/app-actions/>
- **[M7]** <https://learn.microsoft.com/windows/apps/develop/performance/listview-and-gridview-data-optimization>
- **[M8]** <https://learn.microsoft.com/windows/apps/dev-tools/winapp-cli/ui-automation> (the
  page also notes that input-injecting verbs need an unlocked interactive desktop, and advises
  "Prefer the UIA-pattern verbs in CI")
- **[M9]** <https://learn.microsoft.com/windows/apps/desktop/modernize/host-controls-existing-desktop-apps>;
  <https://learn.microsoft.com/windows/apps/windows-app-sdk/release-notes-archive/stable-channel-1.4>
- **[M10]** <https://learn.microsoft.com/windows/win32/winauto/uiauto-howto-query-a-virtualized-item-in-itemsview>
  (a Windows 7-era page; that today's Explorer list is still not `SysListView32` is my
  understanding, not re-verified)
- **[M11]** <https://learn.microsoft.com/lifecycle/products/windows-10-home-and-pro>

Not verified by me and taken from `docs/research/windows.md` as tagged there: which parts of
File Explorer are WinUI (medium); `TableView` limits; reactor's public API gaps; Wine not
running WinUI 3. Statements about AppKit, KDE Frameworks and GTK/libadwaita in §4 are from
general knowledge of those toolkits' public APIs and were not re-checked today; the macOS,
KDE and GNOME motions own those claims. That `TaskDialog` offers no text input is from
knowledge of the API, not re-fetched.
