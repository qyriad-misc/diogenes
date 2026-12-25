# Decision 0005: Windows frontend — a Win32 frame we own, WinUI islands for every command surface, the platform's virtual list-view for the collection

## Status

Decided 2026-12-24; litigated.
Motion: `motions/05-windows-frontend.md`. Briefs: `briefs/05-for.md`, `briefs/05-against.md`.
Outcome: **synthesis**.

- Both sides agree, and it is ruled: WinUI (Windows App SDK) is the toolkit for command
  surfaces; it is driven from Rust through our own committed `windows-bindgen` bindings with
  no XAML compiler, no C#, no C++; the runtime ships self-contained beside the exe; package
  identity is an additive, signed, manifest-only package; Windows 11 is the floor; automation
  and shell integration are Win32 COM.
- The *against* side wins the two structural points in dispute: **who owns the top-level
  window and message loop** (we do, in Win32; WinUI is hosted as islands) and **what renders
  the entry list** (comctl32's virtual list-view, behind a one-trait seam).
- The *for* side wins the placement vocabulary, the staging xtask, the hosted-runner recipe
  with leak diagnostics, spikes with kill criteria, and a start-up failure that is precise
  and fatal by default rather than a silent change of UI. Its split into a pure **plan** and
  a toolkit-touching **apply** is honoured in the form decision 0001 has since given it.

Decisions 0001 (definition form), 0003 (store), 0006 (macOS), 0007 (backends) and 0008 (jobs)
bind this one.

- **0001 landed while this was being judged**, after both briefs were filed. It rules that
  idiom rules run ahead of time in `diogenes-idiom-windows`, that the result is the
  checked-in `WINDOWS_PLAN`, and that a realiser "cannot make an idiom decision". Both
  briefs put rules inside the realiser (the *for* brief's `WinuiIdiomRules` trait; the
  *against* brief's classic chrome "derived from the same semantic action groups" at run
  time). Neither is available any more; D5 conforms.
- **0003** delegated the Windows row of its D9 table and its Deferred 5 to this motion. This
  record **replaces that row and moves Windows to the other branch of 0003 D6.2**. That is
  an explicit amendment, listed under "Consequences", not a quiet route around.

Nothing here was run on Windows. Crate and file names are provisional on motion 09; type
names and dependency rules are not.

## Decision

### D1. The shape

```
┌ HWND "DiogenesFrame": ours. WndProc, GetMessage loop, system caption, DWM Mica + dark frame ┐
│ ┌ band: WindowsIsland(Commands)  DesktopWindowXamlSource ───────────────────────────────┐ │
│ │ CommandBar · location/breadcrumb · InfoBar stack            (WinUI, Mica backdrop)    │ │
│ └───────────────────────────────────────────────────────────────────────────────────────┘ │
│ ┌ band: Collection   SysListView32, LVS_REPORT | LVS_OWNERDATA, comctl32 v6 ─────────────┐ │
│ │ Name ▲            Size        Packed       Modified                                    │ │
│ └───────────────────────────────────────────────────────────────────────────────────────┘ │
│ ┌ band: WindowsIsland(Status), present only if the plan has status content ─────────────┐ │
│ └───────────────────────────────────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────────────────────────────────┘
  context menu: CommandBarFlyout from WindowsFlyoutHost · prompts, Settings, About: further
  DiogenesFrame windows whose whole client area is one island
```

1. **Every top-level window is a Win32 window we create.** The process contains no
   `Microsoft.UI.Xaml.Window` and never calls `Application::Start`. This removes the
   unverified question of WinUI windows and islands coexisting, and makes OLE drag and drop,
   `ITaskbarList3` (0008 §6), `WM_*` and accelerators arrive at a window procedure that is ours.
2. **Every command surface is stock WinUI in an island**: `CommandBar` with overflow,
   `CommandBarFlyout` context menus, `InfoBar`, `TeachingTip`, the settings page, prompt
   content. No menu bar unless an idiom rule asks for one (D5).
3. **The main collection is the platform's list-view control**, not a composition of ours.
4. A second way to draw commands, `WindowsChrome::Classic` (an `HMENU` menu bar that the
   same plan spells out), exists for the sandbox and for diagnosis. It is never chosen
   silently (D3).

### D2. Start-up and the loop

Order, on the one UI thread; each step that can fail maps to a `WindowsRuntimeStep`:

1. `OleInitialize` (STA; OLE drag and drop needs it).
2. Read `WindowsChromePolicy`. If `Classic`, skip to 6 and never touch the runtime.
3. `runtime::locate()`: the staged Windows App Runtime directory beside the exe exists and
   holds the files in the staged list.
4. `DispatcherQueueController::CreateOnCurrentThread`; construct `WindowsXamlApp` (our
   `Application` subclass: `IXamlMetadataProvider` forwarding to
   `XamlControlsXamlMetaDataProvider`, `XamlControlsResources` merged);
   `WindowsXamlManager::InitializeForCurrentThread`. Keep the controller and the manager
   alive until every island is closed (Microsoft's stated clean-up order).
5. Resolve `ContentPreTranslateMessage` from `Microsoft.UI.Windowing.Core.dll` with
   `LoadLibraryExW`/`GetProcAddress`. **Nothing from the Windows App Runtime may be a
   load-time import**: the same exe must start with the runtime directory absent.
6. Create the wake window, then frames.

```rust
while GetMessageW(&mut msg, None, 0, 0).as_bool() {
    if let Some(pretranslate) = islands_pretranslate {            // step 5; required by the islands doc
        if pretranslate(&msg).as_bool() { continue }
    }
    if frames.translate_accelerator(&msg) { continue }            // HACCEL from the WindowsPlan; abstains per D6.4
    TranslateMessage(&msg); DispatchMessageW(&msg);
}
```

0003's `UiThreadWaker` is `PostMessageW(wake_hwnd, WM_APP_STORE_WAKE, 0, 0)` to one
message-only window whose procedure calls `StoreHandle::run_turn`. It must be a *window*
message, not `PostThreadMessageW`: menu tracking, window sizing and `SHDoDragDrop` run their
own loops, which dispatch window messages and drop thread messages, and the store must keep
turning during a drag (the drag's data comes from a job).

### D3. Frame, chrome, and what happens when WinUI cannot start

```rust
// crates/diogenes-realise-windows (0001 D7's name). Every type derives Debug.

/// A top-level window of class "DiogenesFrame". The only kind of top-level window we have.
#[derive(Debug)]
pub struct WindowsFrame {
    hwnd: HWND,
    role: WindowsFrameRole,
    bands: Vec<WindowsBand>,          // top to bottom; laid out on WM_SIZE and WM_DPICHANGED
    taskbar: Option<ITaskbarList3>,   // set when the registered "TaskbarButtonCreated" message arrives
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsFrameRole { Document(DocumentId), Settings, Prompt { owner: HWND, prompt: PromptId } }

/// One horizontal rectangle of the client area.
#[derive(Debug)]
pub enum WindowsBand {
    Island(WindowsIsland),                           // height from the content's Measure
    Collection(Box<dyn WindowsCollectionSurface>),   // takes what is left
}

/// A `Microsoft.UI.Xaml.Hosting.DesktopWindowXamlSource` and its half of the seam:
/// `SiteBridge.MoveAndResize` on layout, `NavigateFocus` in, `TakeFocusRequested` out.
#[derive(Debug)]
pub struct WindowsIsland { source: DesktopWindowXamlSource, role: WindowsIslandRole }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsIslandRole { Commands, Status, WholeClient }

/// Who draws commands. Chosen once per process.
#[derive(Debug)]
pub enum WindowsChrome { Islands(WindowsIslandChrome), Classic(WindowsClassicChrome) }

/// `--windows-chrome=` / `DIOGENES_WINDOWS_CHROME`. Default: `Islands`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsChromePolicy {
    /// WinUI or nothing: a start-up failure is shown and the process exits non-zero.
    Islands,
    /// HMENU chrome; the runtime is never loaded. For Wine, Server Core, and diagnosis.
    Classic,
    /// Try islands; on failure use classic and say so in the log, the title and About.
    Auto,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsChromeReason { RuntimeInitialised, ForcedByCaller, RuntimeUnavailable(WindowsRuntimeProblem) }

/// What can stop WinUI before any XAML exists. Logged, then shown with `MessageBoxW`:
/// what failed, where we looked, and "reinstall, or run with --windows-chrome=classic".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsRuntimeProblem {
    RuntimeFileMissing    { looked_in: PathBuf, first_missing: &'static str },
    ClassNotActivatable   { class: &'static str, hresult: HRESULT },
    InitialisationFailed  { step: WindowsRuntimeStep, hresult: HRESULT },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsRuntimeStep { Locate, DispatcherQueue, XamlApplication, XamlManager, PreTranslate, IslandCreate }
```

The default is `Islands`, fatal on failure, because a shipped build that quietly turns into
a different-looking application hides a broken install, and because classic chrome is not
what VISION asks of Windows. `Auto` exists for a caller who would rather have a working
window than a correct one.

Frame attributes, all documented: system-drawn caption; `DWMWA_USE_IMMERSIVE_DARK_MODE`
following the system app theme; `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_MAINWINDOW`; each island's
`SystemBackdrop` set to a `MicaBackdrop`. No custom title bar in v1 (Deferred 6).

### D4. The collection

```rust
/// The frame's view of whatever shows a collection: an HWND in a rectangle, fed by 0003.
pub trait WindowsCollectionSurface: Debug {
    fn hwnd(&self) -> HWND;
    fn apply(&mut self, transition: &CollectionTransition, selection: &CollectionSelection);
    fn set_selection_from_store(&mut self, selection: &CollectionSelection);
    fn on_notify(&mut self, notification: &NMHDR, store: &StoreHandle) -> Option<LRESULT>;
    fn apply_theme(&mut self, theme: WindowsTheme);
}

/// 0003 D9's adapter for Windows, over the comctl32 v6 list-view. Owns `shown` (0003 D5.2)
/// and answers every `LVN_GETDISPINFO` from it; the control keeps no rows.
#[derive(Debug)]
pub struct WindowsCollectionAdapter {
    hwnd: HWND,
    shown: Arc<CollectionSnapshot>,
    columns: Vec<ColumnId>,
    applying_store_selection: bool,   // our own LVM_SETITEMSTATE calls are not user edits
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsTheme { Light, Dark, HighContrast }
```

Starting styles: `WS_CHILD | WS_VISIBLE | WS_TABSTOP | LVS_REPORT | LVS_OWNERDATA |
LVS_SHOWSELALWAYS | LVS_SHAREIMAGELISTS` (plus `LVS_EDITLABELS` when the definition has a
rename action); extended `LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER | LVS_EX_HEADERDRAGDROP
| LVS_EX_LABELTIP`. Icons come from the system image list. Changing this set needs a dated
entry in `docs/research/windows.md`.

Choreography. **This table replaces the "Windows `ListView` source" column of 0003 D9.**

| 0003 | `WindowsCollectionAdapter` |
|---|---|
| `CellsChanged` | `LVM_REDRAWITEMS` per span |
| `Spliced` | swap `shown`; `LVM_SETITEMCOUNT(n, LVSICF_NOINVALIDATEALL \| LVSICF_NOSCROLL)`; re-apply the transition's projected selection and focus, unless every changed row lies after both the last selected row and the focus row; redraw from `at` |
| `Permuted`, `Rebuilt` | swap `shown`; the same `LVM_SETITEMCOUNT`; re-apply projected selection and focus; invalidate; `LVM_ENSUREVISIBLE` the focus row if it was in view |
| a user gesture (0003 D6.1) | `LVN_ITEMCHANGED` (one row; `iItem == -1` means every row) and `LVN_ODSTATECHANGED { iFrom, iTo }` (a range) become `Intent::SelectionEdited { generation: shown.generation(), edit }`, unless `applying_store_selection` |
| `selections_set_by_store` | with `applying_store_selection` set: clear with `LVM_SETITEMSTATE(-1, …)`, then set each row of each range (the control has no range message; cost is spike W2) |
| type-to-select | `LVN_ODFINDITEM` answered from `shown` |
| sort | `LVN_COLUMNCLICK` → `Intent::SortRequested`; the arrow is `HDF_SORTUP`/`HDF_SORTDOWN` on the header item |

Selection is therefore **toolkit-owned, mirrored into the store** (0003 D6.2's second
branch, as for Qt and AppKit). Windows presents folder-at-a-time; there is no hierarchical
or grouped presentation in this control (group view is unavailable with `LVS_OWNERDATA`).

Drag out: `LVN_BEGINDRAG` → `SHDoDragDrop` with

```rust
/// Offers the selection as virtual files. Nothing is extracted until a target asks.
/// CFSTR_FILEDESCRIPTORW + CFSTR_FILECONTENTS as IStream; streams are fed by an 0008 job.
#[implement(IDataObject, IDataObjectAsyncCapability)]
#[derive(Debug)]
pub struct WindowsArchiveDragObject { selection: SelectionRef, document: DocumentId, /* JobHost */ }
```

Drop in: `RegisterDragDrop` on the list-view with a `WindowsArchiveDropTarget` that turns
shell items into an add intent.

Theme: light uses `SetWindowTheme(hwnd, "Explorer", NULL)`. Dark uses the
`DarkMode_Explorer` theme class, which is **undocumented**; `src/theme.rs` is the only file
allowed to name it, and it is recorded as a limitation with its fallback (F2). High contrast
uses the control's default theme and system colours.

### D5. The plan this realiser executes

Under 0001 the rules live in `diogenes-idiom-windows` (`resolve_windows`, rule tables with
citations, `WindowsOverride`s in `archiver-idiom/src/windows.rs`), the plan types live in
`diogenes-plan::windows`, and `plans/windows/plan.rs` is checked in. This record says what
`WindowsPlan` must be able to *say* for D1–D6 to be executed without the realiser deciding
anything. The definitions belong to `diogenes-plan` and follow 0001 D3.2's shape rules.

```rust
// diogenes-plan::windows: the nouns this ruling requires.

/// Where one action surfaces on Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsPlacement {
    CommandBarPrimary { label: WindowsLabelPosition, dynamic_overflow_order: Option<u16> },
    CommandBarSecondary,          // the "…" overflow
    ContextFlyoutPrimary,         // icon row of a CommandBarFlyout
    ContextFlyoutSecondary,
    AcceleratorOnly,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsPlacedAction {
    pub action:      ActionId,
    pub placements:  Cow<'static, [WindowsPlacement]>,
    pub access_key:  Option<WindowsAccessKey>,
    pub accelerator: Option<WindowsAccelerator>,
    pub because:     Because,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsAccelerator {
    pub chord: WindowsKeyChord,
    /// The chord also means something to a text field (Ctrl+A, Delete, F2, Enter …), so the
    /// frame's accelerator table stands aside while a text input has focus. A rule decides
    /// this; the realiser does not classify keys.
    pub yields_to_text_input: bool,
}

/// One frame: its bands in order (commands, collection with its columns, status), and the
/// complete menu bar that classic chrome shows instead of the island bands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsFramePlan {
    pub bands:            Cow<'static, [WindowsBandPlan]>,
    pub classic_menu_bar: Cow<'static, [WindowsClassicMenu]>,
    pub because:          Because,
}
```

1. **Both chromes are plan content.** The resolver writes the island surfaces *and*
   `classic_menu_bar`. `WindowsChromePolicy` (D3) selects which the realiser executes; it is
   a process option, not an input to any rule. A WinUI `MenuBar` band appears only if a rule
   row or an override puts one in the plan; the standard table does not (Explorer and Photos
   have none).
2. `islands/apply.rs` builds WinUI objects from the plan; `classic/apply.rs` builds the
   `HMENU` from `classic_menu_bar`. Every element's `AutomationId` is the action's wire id,
   so the expected UI Automation tree is a function of `WINDOWS_PLAN`.
3. Entry point, per 0001 D4.1 with this motion's additions:

   ```rust
   // diogenes-realise-windows
   pub fn realise_windows(
       plan: &'static WindowsPlan,
       definition: &'static AppDefinition,
       store: StoreHandle,
       options: WindowsRealiseOptions,   // chrome policy; hand-written collection surfaces
   ) -> Result<WindowsRealisedApp, WindowsRuntimeProblem>;
   ```
4. **Where the collection adapter lives.** 0003 D9 says the realiser supplies it; 0001 D5.4
   calls collection adapters the first "hand-written regions", handed to the realiser by
   the binary crate. Read together: the stock `WindowsCollectionAdapter` is app-independent
   and lives in `diogenes-realise-windows`; `WindowsCollectionSurface` is the slot through
   which a binary crate may hand in a different one.
5. Conformance properties asked of `xtask plan --check` for Windows (0001 D3.6): every
   action offered on Windows appears in `classic_menu_bar`; every accelerator that is a
   standard editing chord has `yields_to_text_input`; no two placed actions share a chord
   or, within one surface, an access key.

### D6. The other surfaces

1. **Context menu.** The list-view's `WM_CONTEXTMENU` (mouse, Shift+F10, the Menu key; for
   the keyboard, positioned at the focused row) shows a `CommandBarFlyout` from
   `WindowsFlyoutHost`: a 2×2 px layered tool window with its own `DesktopWindowXamlSource`
   and `SetShouldConstrainPopupsToWorkArea(false)`, the construction windows-rs uses in
   `transient_menu.rs`.
2. **Prompts** (0003: store state answered by an intent) are a `WindowsFrame` with role
   `Prompt`: owned by the document frame, owner disabled while it is open, the whole client
   area one island composed from stock controls (text, `PasswordBox`, right-aligned buttons
   with the accent default; Enter and Esc wired). Not `ContentDialog`: its overlay cannot
   cover a sibling HWND. Not `TaskDialog`: it has no text input, and one prompt path is
   better than two looks.
3. **Settings and About**: a `WindowsFrame` with one `WholeClient` island.
4. **Keyboard across the seam.** Accelerators live in one `HACCEL` built from the plan, so
   they work wherever focus is; WinUI items show the chord as text only and register no
   `KeyboardAccelerator`. `translate_accelerator` abstains for accelerators the plan marks
   `yields_to_text_input` when focus is the list-view's label edit control or a WinUI
   text-input control. Tab
   order: frame → `NavigateFocus` into an island → `TakeFocusRequested` back out.
5. **File pickers**: `IFileOpenDialog`/`IFileSaveDialog` with the frame as owner.
6. **Taskbar, jump list, notifications**: `ITaskbarList3` on the frame HWND,
   `ICustomDestinationList`, `AppNotificationManager`; views of jobs, per 0008 §6.

### D7. Bindings and the non-Rust rule

- `diogenes-winui-sys`: `windows-bindgen` output from the pinned Windows App SDK `.winmd`
  files, with a checked-in type filter; output committed. `windows-reactor` is **not** a
  dependency; its `native/` layer is the reference to read and the canary.
- No C#, no C++, no compiled XAML. `XamlReader::Load` is allowed in one module,
  `islands/markup.rs`, for templates and styles only; each string says why code could not
  build it.
- No custom control types (no subclassing with a default style). Compose stock controls.

### D8. Deployment, identity, floor

```
Diogenes/                     runs as copied; nothing here needs installing
  diogenes.exe                embedded manifest: comctl32 v6, PerMonitorV2, longPathAware, UTF-8
                              code page, reg-free WinRT activatableClass list, <msix> identity link
  diogenes-job.exe            (0008)
  diogenes-shell.dll          IExplorerCommand; no UI toolkit, no runtime
  winappsdk/…                 Windows App Runtime, staged by `cargo xtask stage-winappsdk`
  identity/Diogenes.msix      manifest-only identity package; present only in signed builds
```

1. **Self-contained.** Runtime pinned at Windows App SDK **2.6.4** to begin with (the
   version the measured file list and windows-rs's CI cover). A bump is a reviewed change
   that re-runs tier 2.
2. **Identity is additive.** An installer registers `identity/Diogenes.msix` with
   `-ExternalLocation` when a trusted signature exists. The process probes at start:

   ```rust
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub enum WindowsIdentity { Packaged { full_name: String }, Absent { why: WindowsIdentityAbsence } }
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub enum WindowsIdentityAbsence { NotRegistered, ProbeFailed { hresult: HRESULT } }
   ```

   With identity: App Actions and the `IExplorerCommand` verbs in Windows 11's context menu,
   both generated from the central definition. Without: static registry verbs that invoke
   the CLI (they appear under "Show more options"), and About and the log say which
   features are off and why. This is 0006's pattern for a capability that depends on packaging.
3. **Floor: Windows 11 22H2 (build 22621).** `DWMWA_SYSTEMBACKDROP_TYPE` needs it. The owner
   may move it; nothing else here depends on the exact build.
4. Targets: `x86_64-` and `aarch64-pc-windows-gnullvm`, cross-built from Linux (subject to W0).

### D9. Layout

```
crates/
  diogenes-plan/src/windows.rs   (0001) WindowsPlan and D5's nouns
  diogenes-idiom-windows/        (0001) rule tables, resolve_windows, and the emitters for
                                 plans/windows/: identity manifest extensions, App Actions
                                 definition, registry verbs, automation DISPID table
  diogenes-winui-sys/            generated; nothing hand-written (winmd/, winui.filter, src/bindings.rs)
  diogenes-realise-windows/      executes WINDOWS_PLAN. No idiom, no ui-hints (0001 D4.4)
    src/frame/                   WindowsFrame, bands, DWM attributes, loop, waker, accelerators
    src/collection/              WindowsCollectionSurface, WindowsCollectionAdapter, drag object, drop target
    src/islands/                 runtime.rs, app_shim.rs, island.rs, apply.rs, markup.rs, flyout_host.rs, prompt.rs
    src/classic/                 apply.rs. May not import diogenes-winui-sys.
    src/shell/                   taskbar.rs, jump_list.rs, pickers.rs, identity.rs
    src/theme.rs                 the only file that names an undocumented theme class
  diogenes-automation-com/       IDispatch local server; DISPIDs from the plan's artifact
  diogenes-shellext-windows/     cdylib: IExplorerCommand
xtask stage-winappsdk            nupkg → inner msix → listed files + reg-free WinRT manifest; any host
xtask windows-identity           packs, and given a certificate signs, the identity package from plans/windows/
xtask verify-windows             tier 2's driver: launch, dump the UI Automation tree, compare with WINDOWS_PLAN
```

`frame/`, `collection/`, `classic/` and `shell/` must run with no Windows App Runtime present.

### D10. Verification

| Tier | Where | What it shows | Required for |
|---|---|---|---|
| 1 | Linux sandbox, every change | `cargo xtask plan --check` (0001: the Windows plan is current and conformant; its diff is the review of every idiom change); `cargo check --target x86_64-pc-windows-gnullvm` for all Windows crates; the cross-built exe under Wine + Xvfb with `--windows-chrome=classic` and the runtime directory absent: screenshot, plus the store driven through the automation server (through an in-process `--self-test` script until the COM server is shown to register under Wine) | every Windows change |
| 2 | hosted runner `windows-2025-vs2026` (x64); `windows-11-arm` as a non-blocking job until it has passed once | the real app with islands, through `cargo xtask verify-windows`: UI Automation tree asserted against `WINDOWS_PLAN` (0001's "UI Automation dump against the plan", made scriptable); screenshots in light, dark and high contrast; 10⁶-row scale test; the drag object read back by a test `IDropTarget`; `RUSTFLAGS=--cfg windows_cast_diagnostics` so leaked COM objects fail the run | anything touching `islands/`, `theme.rs`, DWM attributes, identity, the manifest, or list-view styles |
| 3 | the owner's Windows 11 machine | release checklist: drop onto Explorer, Narrator, touchpad, the registered identity package | releases |

Tier 1 verifies **our** logic against Wine's reimplementation of comctl32. It is evidence
about the adapter and the frame, never about how Windows looks or performs. A commit says
which tiers ran; "tier 2 not run" is said in those words.

### D11. Spikes, fallbacks, graduation

Before feature work, on the hosted runner, results written to `docs/research/windows.md`:

| Spike | Pass | If it fails |
|---|---|---|
| **W0** hello: frame + one island (`CommandBar`, one button) + list-view with 10⁶ synthetic rows; gnullvm cross-build and native MSVC build; launch, UIA dump, screenshots; cold start and working set recorded | both binaries launch; island content appears in the UIA tree | gnullvm only: build with `cargo-xwin` or on the runner, and record it. Islands cannot be initialised without `Application::Start`: **F1** |
| **W1** the seam: Tab both ways; an accelerator with focus in each band; Alt and KeyTips with focus in the list; live light↔dark switch; DPI change; Mica continuity between caption and island | no focus trap; accelerators fire once; both halves follow the theme | fix in `frame/`; Alt/KeyTips unreachable from the list → F10 moves focus into the command island, recorded as a limitation; a focus trap that cannot be fixed → **F1** |
| **W2** list on real comctl32: scroll; select-all time; re-applying 5 × 10⁵ fragmented ranges; UIA control type and patterns; dark screenshot | select-all and re-apply each under 100 ms; Grid or Table pattern present | re-apply too slow: apply the visible range at once and the rest in ≤ 10 ms idle slices (safe: edits are deltas and the store holds the fact). No column semantics in UIA: record it, and weigh it at graduation |
| **W3** drag out: `LVN_BEGINDRAG` → `SHDoDragDrop`, test target | contents requested only on drop; UI stays live | copy-to-temp drag as a recorded limitation |
| **W4** prompt frame: modality, focus on open, Enter/Esc, typing and IME in `PasswordBox` | all four | text input broken in an island of an owned frame → **F1** |
| **W5** identity: package registered with a self-signed certificate; also a run with the `<msix>` element present and nothing registered | identity reported; verb in the Windows 11 menu; unregistered run unaffected | identity features recorded as "signed builds only"; if the unregistered run is affected, the `<msix>` element moves to signed builds only |

Fallbacks:

- **F1. Islands from a Rust Win32 host do not work.** Adopt the *for* brief's design: one
  `Microsoft.UI.Xaml.Window`, `ListView` with a Rust `IObservableVector` + `ISelectionInfo`
  source (returning a *copy* from `GetSelectedRanges`; see "What was checked"), a
  hand-composed header, OLE drag started from a pointer handler. `WindowsPlan`, the bindings
  crate, identity, staging and the tiers survive unchanged; amend this record and 0003's row.
- **F2. The dark list-view theme stops working.** Documented colours (`LVM_SETBKCOLOR`,
  `LVM_SETTEXTCOLOR`, `LVM_SETTEXTBKCOLOR`); light scroll bars recorded as a limitation.
- **F3. A Windows App SDK release breaks the no-compiler route.** Stay on the pinned runtime.
- **F4. Pure-Rust WinUI is unworkable in a way windows-rs has not hit.** A small generic
  C++/WinRT shim with no app logic. Not C#.

**Graduation.** The collection moves into an island when a *stable* Windows App SDK ships a
table control with multi-row selection and it passes W2 and W3's harness plus column resize,
reorder and sort. With the frame ours, that is a second `WindowsCollectionSurface`, not a
rewrite.

## Why

**What was never in dispute.** Both briefs want WinUI for commands, generated bindings, no
compiled XAML, a self-contained runtime, additive identity and Windows 11. The *against*
brief put it exactly: the disagreement is "who owns the frame, what renders the list".

**The list.** VISION defines native as the platform's own toolkit being "the source of
every behaviour users expect without knowing they expect it" and forbids lookalike widgets.
For an archive manager that sentence is mostly about one control: a sortable, multi-select,
draggable, many-column list of 10⁵ files. Stable WinUI has no such control. Microsoft's own
page says so, and its experimental `TableView` selects one row at a time. Under the
proposition we would compose the header, column resize and reorder, auto-fit, marquee,
drag source and table accessibility from primitives, in the one place we cannot run. That
is our code being the source of behaviour. Built from WinUI parts instead of pixels, it is
still a control the toolkit does not have. Windows does have this control, documented, with
selection kept as ranges, type-to-select, header resize, column reorder and in-place edit
built in, and documented messages for every row of 0003's choreography.

The proposition's list also stood on thinner ice than either brief found. Its core is
`ListView` + `ISelectionInfo` in Extended mode. That exact configuration crashed on a
ctrl-click followed by a click from September 2024 until the issue was closed against a fix
commit on 2026-11-27 (microsoft-ui-xaml #10025), with no released version named. A path that could stay broken
for two years is a path few applications walk.

**The frame.** Hosting WinUI inside a Win32 window is documented and supported; hosting a
Win32 control inside a WinUI window is an open community proposal with no Microsoft answer.
The *for* brief's own first fallback is "a Win32 frame, WinUI islands, virtual
`SysListView32`": this ruling's design. A fallback that replaces the top-level window, the
loop and every surface's host is not cheap to take late. Owning the frame costs seam work
now and makes the list a local decision in both directions, which is what "a good default is
not a ceiling" asks.

**The reference class.** Microsoft's FAQ names File Explorer first among WinUI apps, and
Explorer is a Win32 shell process hosting WinUI content (`docs/research/windows.md` §1.1,
medium confidence: which parts are WinUI comes from press). "A current first-party Windows 11
app", for a program that browses a container of files, describes a hybrid.

**Buildability.** CLAUDE.md says a frontend change is not done until the app has been
launched and looked at. Under the proposition no Windows code runs before a CI round trip.
Here the frame, the list and the 0003 adapter (the densest logic in the realiser, and the
part 0003 called unverified) launch in the sandbox on every edit; the *against* advocate
did it today with 10⁶ rows. The *for* brief is right that Wine verifies Wine, which is why
tier 2 is mandatory for everything visual and tier 1 is never cited as evidence about Windows.

**Why classic chrome is opt-in.** It exists because it makes tier 1 possible. It is cheap
because the central definition must already yield a complete menu structure for macOS. But
a default that falls back to it would let a broken install pass as a working app with the
wrong face; hence `Islands` and a precise fatal error.

**Why both chromes are in the plan.** 0001 forbids a realiser to make an idiom decision,
and "which menu does Extract go in" is one. So the resolver writes the menu bar, with a
`Because` on it, and the classic applier executes it like any other surface. The same
reasoning moves "this chord belongs to text fields" out of the realiser and into
`WindowsAccelerator`. The *for* brief's instinct (rules as a pure function whose output is
inspectable data) is what 0001 ruled for all four platforms.

## What was checked

Read or run today (2026-12-24). Nothing was run on Windows.

- **Stable WinUI has no data grid; `TableView` is experimental and single-select.**
  "Users can select only one row at a time"; no column reorder.
  <https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/table-view>
- **`ListView` + `ISelectionInfo` + Extended selection crashed for two years.** #10025,
  opened 2024-09-27 against Windows App SDK 1.6, closed completed 2026-11-27 by a fix commit;
  cause as reported: the control deselects while iterating the list `GetSelectedRanges`
  returned; workaround: return a copy. No shipping version stated. **Neither brief cites it.**
  <https://github.com/microsoft/microsoft-ui-xaml/issues/10025>
- **Islands are documented for Win32 hosts**, with the costs this ruling accepts: the host
  "owns the top-level window and message loop"; `ContentPreTranslateMessage` "is required";
  `NavigateFocus`/`TakeFocusRequested`; clean-up order; and the advice to go all-WinUI
  "when maintaining two UI frameworks would add more complexity than it removes".
  <https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/host-controls-existing-desktop-apps>
- **Microsoft's Rust code drives an island from a Win32 window.** windows-rs at `aea547d1`,
  `crates/libs/reactor/src/native/transient_menu.rs`: `HOST_SIZE = 2`, a `WS_POPUP` layered
  host, `DesktopWindowXamlSource::new()`, `Initialize(WindowId)`,
  `SetShouldConstrainPopupsToWorkArea(false)`. Fetched and read. It runs beside a WinUI
  `Window` application, so it does not prove islands *without* `Application::Start`: W0.
- **windows-rs tests live WinUI on a hosted runner with leak checks.** `reactor.yml`:
  `runs-on: windows-2025-vs2026`; `RUSTFLAGS: "-D warnings --cfg windows_cast_diagnostics"`;
  "Cast diagnostics also fail any fixture that leaks COM objects or delegates." Fetched.
- **Hosted images:** Windows Server 2025 x64 (`windows-latest`, `windows-2025`,
  `windows-2025-vs2026`), Server 2022 x64, Windows 11 Arm64 (`windows-11-arm`). There is no
  x64 Windows 11 client image. <https://github.com/actions/runner-images>
- **The virtual list-view.** "Except for the item selection and focus information, the owner
  of the control must manage all item information"; `LVN_ODFINDITEM` on "quick key access";
  header resize by dragging; group view "not available on controls that have the
  LVS_OWNERDATA style". A shift-click range arrives as one `LVN_ODSTATECHANGED`.
  `LVS_EX_HEADERDRAGDROP` "Enables drag-and-drop reordering of columns"; `LVS_EX_DOUBLEBUFFER`
  "also enables alpha-blended marquee selection".
  <https://learn.microsoft.com/en-us/windows/win32/controls/list-view-controls-overview>,
  <https://learn.microsoft.com/en-us/windows/win32/controls/lvn-itemchanged>,
  <https://learn.microsoft.com/en-us/windows/win32/controls/extended-list-view-styles>
- **Win32 dark mode is documented only for the title bar.** No Learn page documents
  `DarkMode_Explorer`; community sources report the theme data changing between builds.
  <https://learn.microsoft.com/windows/apps/desktop/modernize/apply-windows-themes>
- **Mica on our frame and in islands is documented.** `DWMSBT_MAINWINDOW`, "Minimum
  supported client: Windows 11 Build 22621"; `DesktopWindowXamlSource.SystemBackdrop`.
  <https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type>,
  <https://learn.microsoft.com/windows/apps/develop/ui/system-backdrops>
- **Self-contained with external location is supported**: "No Framework package dependency
  or Bootstrapper initialization is necessary for the app-local Framework binaries."
  <https://learn.microsoft.com/windows/apps/package-and-deploy/deploy-overview>
- **Identity.** The Windows 11 menu takes `IExplorerCommand` "with app identity … packaged
  desktop apps and … unpackaged Win32 apps that use a sparse package"; the identity package
  "must be signed with a certificate that is trusted on the target computer"; the exe
  manifest's `msix` element links the two. The current sample registers the command DLL as
  a `com:SurrogateServer`; follow the page, whichever process ends up loading it.
  <https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer>,
  <https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps>
- **WinUI drag sources.** A Microsoft staff answer: "There is only Data.SetStorageItems
  method in drag and drop currently"; the only OLE route shown in that thread is
  `SHDoDragDrop` from a Win32 child window. Nobody there reports an OLE drag started from
  WinUI content. <https://learn.microsoft.com/en-us/answers/questions/2115719/drag-and-drop-in-win-ui>
- **Runtime versions on NuGet**: 2.6.4, 2.6.5, 2.7.0, 2.7.2 exist; the staged file list in
  windows-rs (`reactor-setup/assets/runtime.txt`) has 118 entries, as the *for* brief says.
- **The advocates' experiments.** *Against*: inspected `m05/vlist/vlist.log` and
  `shot2.png` in the scratch directory: 10⁶ rows, 136 `LVN_GETDISPINFO` calls at first
  paint, rows 999,967–999,999 on screen, select-all 57 s under Wine (reported candidly by the
  brief; not evidence about Windows). Not re-run: Wine is not on this session's path.
  *For*: the 171.9 MB runtime nupkg is in `m05for/dl`; the 57.3 MiB figure was not re-summed.

Misstatements and overstatements:

- *Against*, §3: "A WinUI window cannot properly host a foreign child HWND", citing #10050.
  The quoted words are the proposal author's; in the same thread another participant
  reports Win32 controls working when hosted in a WinUI window; Microsoft has not replied.
  The supportable claim is narrower: that direction is undocumented, the other is documented.
  <https://github.com/microsoft/microsoft-ui-xaml/issues/10050>
- *Against*, §4A: "storage items are real files, so the selection must be extracted to a
  temp directory". Not established. The research file lists delayed rendering through a
  `DataPackage` as unknown, and nothing read today settles it. (The ruling does not need it.)
- *Against*, §5: #10869 is listed among island bugs we would inherit. It was filed against
  `Microsoft.UI.Xaml` 2.5.0 (system XAML, Windows Terminal). Whether it affects Windows App
  SDK islands is not shown. The brief said it read titles only.
- *Against*: "the Explorer architecture" is an analogy. Explorer's own item view is not
  `SysListView32` (the *for* brief's point, a Windows 7-era page); our list will resemble
  Registry Editor's more than Explorer's.
- *For*, §4B and §7: presents `ISelectionInfo` as the documented route without #10025.
  An omission, not a false statement, but the outcome turns on it.
- No misstatement was found in the quotations from Microsoft Learn that were re-read (the
  pages cited above). GitHub issue pages were read through a summarising fetch, not the API.

From memory, not verified today: that thread messages are dropped by modal loops;
`HDF_SORTUP`/`HDF_SORTDOWN`; that Task Manager and Explorer's navigation pane still use
common controls beside XAML; real comctl32 keeping owner-data selection as ranges.

## What the losing side got right

The proposition lost the frame and the list. Its strongest points are the first things to
revisit if this goes badly.

- **Two UI stacks in one window is a permanent cost.** Microsoft's own advice is to go
  all-WinUI when two frameworks add more complexity than they remove. Focus, accelerators,
  access keys, theme and DPI at the seam are ours forever. In a full WinUI window `AccessKey`
  KeyTips and `KeyboardAccelerator` just work; here D6.4 has to make them work.
- **The dark list is the only thing in the design that rests on undocumented behaviour**,
  and a pinned WinUI runtime cannot be changed by a Windows update while `uxtheme` can.
- **`ISelectionInfo` fits 0003 better**: the store answers selection questions and a sort
  re-applies nothing. This ruling re-applies ranges row by row and has to measure that.
- **One look.** WinUI scroll bars, selection visuals and touch scrolling stop at the list's
  edge. A user may notice the seam before any behaviour.
- **`ContentDialog`** is the current in-window prompt idiom and we cannot use it over the list.
- **Wine verifies Wine.** Tier 1 can pass while Windows is wrong, and classic chrome is a
  second applier that can rot or tempt someone to ship it.
- **The proven Rust precedent is the full-window route.** windows-rs tests a WinUI `Window`
  application at scale; its island is a 2×2 px menu host.

From the *against* brief, two things were not adopted: classic chrome as the automatic
answer to a runtime that will not start (here it is `Auto`, opt-in), and WinUI windows for
settings and prompts (here they are frames with a whole-client island, to keep one kind of
top-level window).

Superseded by 0001 rather than judged here: the *for* brief's `WinuiIdiomRules` trait (rules
an application replaces at run time, with `--explain-plan`). Its purpose survives as rule
tables passed to `resolve_windows`, typed overrides, and `cargo xtask plan --explain`.

## Consequences for other areas

- **Decision 0003 (store): amended as it invited.** (a) D9's "Windows `ListView` source"
  column is replaced by D4's table. (b) Windows moves from D6.2's first branch (model owns
  selection) to its second (toolkit owns it; mirror, and apply `selections_set_by_store`).
  (c) Deferred 5 is superseded: there is no WinUI collection source in v1, and Windows stays
  folder-at-a-time. (d) "On Windows, wanting `ISelectionInfo` means `ListView`" stands, and
  matters only under F1 or graduation. (e) One addition asked of the core: a prefix search on
  `CollectionSnapshot` (parent, start row, wrap → row) for `LVN_ODFINDITEM`; GNOME's and
  KDE's type-ahead want the same.
- **Decision 0008 (jobs).** No change. `ITaskbarList3` attaches to a frame we own, after the
  "TaskbarButtonCreated" message. Drag-out streams are job output and must be producible
  while `SHDoDragDrop`'s loop runs: the waker is a window message for that reason.
- **Decision 0006 (macOS).** Its "generated from the model, reported when absent" pattern is
  `WindowsIdentity::Absent`.
- **Decision 0007 (backends).** Landed while this was being written; no conflict. What it
  requires every frontend to show (the backend in use and why, the passed-over list,
  delegate terms, name-decoding guesses, a backends page) needs no control this design
  lacks: `InfoBar` in the command island, prompt frames and the settings frame. Which goes
  where is for `diogenes-idiom-windows` to decide.
- **Decision 0001 (definition form).** No change to its rules; this record fills in its
  Windows half. `diogenes-plan::windows` gains D5's nouns, including a `classic_menu_bar`
  per frame and `WindowsAccelerator::yields_to_text_input`. `diogenes-idiom-windows` gains
  the rule rows that produce them, D5.5's conformance properties, and emitters for the
  identity manifest's extensions, the App Actions definition, the registry verbs and the
  automation DISPID table (0001 D6). `realise_windows` takes `WindowsRealiseOptions` and
  can fail with a `WindowsRuntimeProblem`. D5.4 records how 0001 D5.4 and 0003 D9 are read
  together for the collection adapter; if that reading is wrong, the adapter moves to the
  binary crate and nothing else here changes.
- **Motion 02 (vocabulary).** Action groups must be complete enough for a rule to build a
  whole menu bar (macOS needs it; classic chrome reuses it). Actions give the rules what
  they need to choose an accelerator and an access key. Prompts are data (title, body,
  typed inputs, buttons), never an embedded view. Columns declare value type and alignment;
  the first carries an icon. No platform may be *required* to offer a grouped or tree
  presentation of the main collection: this control has neither.
- **Motion 04 and the GNOME realiser.** Nothing asked.
- **Motion 09 (build and layout).** Crates as in D9. `xtask stage-winappsdk` and
  `xtask windows-identity` run on any host. One more cdylib. The exe manifest is generated
  (reg-free WinRT entries come from the staged package). No load-time import from the
  Windows App Runtime. Tier 1 needs Wine and Xvfb in the dev shell; tier 2 is a GitHub
  Actions job on `windows-2025-vs2026`.
- **Automation.** The `IDispatch` server is registered per user in `HKCU` when unpackaged
  and by `windows.comServer` in the identity package when packaged; it must work in classic
  chrome, because tier 1 drives the app through it.
- **Research.** This record was not permitted to write elsewhere. #10025, the runner image
  table, the islands page's requirements, the surrogate-server registration and the
  owner-data list-view facts above belong in `docs/research/windows.md`, dated.

## Deferred / open

Each with what settles it and what to do until then.

1. **W0–W5** (D11). Until each has run: build as ruled; treat nothing about islands, real
   comctl32 timing, dark appearance or identity as verified.
2. **Does the same exe start under Wine with the reg-free WinRT manifest embedded?** Settled
   in the sandbox on the first build. If Wine rejects the manifest, tier 1 runs a build
   whose manifest omits the `activatableClass` entries, and that difference is recorded.
3. **Alt and KeyTips with focus in the list** (part of W1). Until then: accelerators work
   everywhere; access keys work once focus is in an island.
4. **What UI Automation reports for the list** (part of W2). Until then: tier 2 asserts rows
   and selection, not column semantics.
5. **Hierarchical presentation on Windows.** Would need a second surface. Not in v1.
6. **Content in the title bar** (`AppWindowTitleBar` on our HWND, tabs). Settled by a tier 2
   experiment after W1. Until then: the system caption with Mica.
7. **Signing certificate and minimum build.** The owner's call. Until then: unsigned builds
   report `Absent { NotRegistered }`; floor 22621.
8. **`windows-11-arm`.** Settled by its first green tier 2 run; non-blocking until then.

## Revisit if

- W0, W1 or W4 fails in a way `frame/` cannot fix: take **F1** and amend this record.
- A stable Windows App SDK ships a table control with multi-row selection: run the
  graduation harness.
- A Windows update changes the dark list-view theme twice, or F2 has to ship: the
  undocumented dependency has stopped paying for itself; weigh graduation or F1.
- Seam defects (focus, accelerators, theme mismatch) are still being filed after the first
  release: the *for* brief's "two stacks" cost was underpriced here.
- Re-applying selection after a sort cannot be made imperceptible at 5 × 10⁵ rows on real
  comctl32: the model-owned selection the proposition offered is worth its risk.
- Classic chrome is found in a release artifact's default path, or a tier 1 pass is cited as
  evidence about Windows: the verification split has failed at its purpose.
- Microsoft documents hosting an HWND in a WinUI window, or documents Win32 dark mode: each
  removes one reason for a choice made here.

## Amendments

Appended 2026-12-24 by the consolidation pass, the first reading of 0001–0009 together.
Nothing above this heading was changed; any "Spike results" section belongs to the
spike effort and is left alone. Each item says what changed and names the ruling and
section that changed it. Items under "Provisional" are **not rulings**: they are what
`ARCHITECTURE.md` adopts so that work is not blocked, under the same identifier there.

### By later rulings

1. **Names.** The crates of D9 are final as written (0009 D4, "Consequences", 0005). The
   composition root, which this record did not name, is `archiver-windows` in
   `apps/archiver/windows/`; its Cargo bin target is `archiver-windows` and `xtask stage`
   installs it as `diogenes.exe` (0009 D4.1–D4.2). D8's `Diogenes/` directory is the
   staged tree `target/stage/<target>/Diogenes/` (0009 D7.1).
2. **D8 and "Consequences", Motion 09: the exe manifest.** "The exe manifest is generated
   (reg-free WinRT entries come from the staged package)" is narrowed: the reg-free WinRT
   activatable-class list is **checked-in data** written by `xtask stage-winappsdk
   --write`, because a build script may neither fetch nor read a staged directory. The
   manifest and resources are embedded by `apps/archiver/windows/build.rs` as linker
   arguments. The staged runtime files are a `Fetched` input of the Windows targets
   (0009 D2, D3, "Consequences", 0005).
3. **D9, `xtask verify-windows`** is the tier-2 driver of `cargo xtask verify windows-*`;
   the old spelling stays as an alias. `stage-winappsdk` and `windows-identity` are
   unchanged (0009 D8).
4. **D8.4 and D11 (W0), the triple.** The shipped triple is `*-pc-windows-gnullvm` on
   every host, including a Windows host (llvm-mingw's Windows-hosted toolchain), subject
   to W0. A `*-pc-windows-msvc` build is a development and comparison build and is stamped
   as such (0009 D10, "Consequences", 0005). Which gnullvm toolchain the Linux row uses
   (fetched llvm-mingw or the nixpkgs one) is to be compared as part of W0
   (0009 Deferred 3). Wine and Xvfb for tier 1 go into the dev shell (0009 D11.1).
5. **D5, what `WindowsPlan` must additionally be able to say** (0002 "Consequences",
   0005): a gathering node per asking action; a consequence node per destructive action;
   a node per scene part, realised or `NotRealisedHere` with its `Because`; job surfaces
   including the case where no scene of the document is open. D5.5's three properties
   stand beside 0002's C6–C12.
6. **D1 and D4, folder-at-a-time.** A hierarchical collection must declare a
   `LocationPart` (0002 D5.3); the "location/breadcrumb" of D1's command island is its
   realisation, and going elsewhere is `Intent::LocationRequested` (0002 D5.6).
7. **"Consequences", 0007: the backends page.** 0002's vocabulary cannot yet express it
   (0002 Deferred 8): backend order and enablement are stored settings reachable through
   automation and the CLI, and no page shows them on any platform until that is decided.
8. **Whether a `.tlb` is committed** for the automation server is 0009 D12.1 and
   0009 Deferred 6.
9. **The amendments this record made to 0003** (the Windows column of D9; the branch of
   D6.2; Deferred 5; the prefix search) are recorded in 0003's amendments.

### Notes from later evidence (not rulings)

- **D10, tier 2.** `docs/research/hosted-runners.md` confirms by experiment that
  `windows-latest` is the `windows-2025-vs2026` image (Windows Server 2025, 10.0.26100,
  an interactive session that can be screenshotted, no Windows App Runtime 2.x
  installed). It is not a Windows 11 client, as this record already says.

### Provisional, pending a ruling

- **C8.** D6.6's taskbar progress is a view of job state read from the store, and its
  cancel affordance dispatches an intent; the realiser holds no `JobHandle`.
- **D4, `WindowsArchiveDragObject`.** "Streams are fed by an 0008 job" is read with
  0008's rule that no payload crosses the job boundary: the job is an `Extract` to a
  temporary destination (0008 §1.4) and the stream reads the extracted file. W3 decides
  whether that meets "contents requested only on drop".

### Owed to research

#10025, the islands page's requirements, the surrogate-server registration and the
owner-data list-view facts have not yet been written into `docs/research/windows.md`.

### 2026-12-25: by 0011 and 0012

Appended after 0011 (the store-application seam) and 0012 (the consolidation conflicts)
were decided. Numbering continues the list under "By later rulings". Where an item settles
an entry under "Provisional" above, that entry is history.

10. **D6.6, taskbar progress** is a view of `StoreJobState`; its controls dispatch
    `Intent::JobControlRequested` (0012 C8). This settles **C8**.
11. **D8.2, file-manager verbs delivered through the command line** state
    `RequestOrigin::FileManager`, so the person at Explorer can be asked. One that must
    gather or confirm is bound to an action, not to an operation (0012 C7.2, C7.5, "Why").
12. **Pickers and `Gather::initial`.** The initial value is data. Whether a computed
    directory is applied with `SetFolder` or `SetDefaultFolder` is `WindowsPlan`'s decision;
    Microsoft advises against the first (0011 "Consequences", 0005, "What was checked").

## Spike results (2026-12-25)

Appended by the spike effort; nothing above this heading was changed. D11's six spikes ran
on the hosted runner `windows-latest` (image `windows-2025-vs2026`, Windows Server 2025
build 26100.34034, x64), Windows App SDK 2.6.4 self-contained, Rust 1.97.0, in nine jobs of
workflow `spike-windows` (run ids 51665205418 to 51767779596). Code: `spikes/windows/`.
Evidence, numbers, screenshots and how each claim can be re-checked:
`docs/research/windows-spikes.md`. This section only says what the results do to the ruling.

**The primary route stands. No fallback (F1–F4) is triggered.** A Win32 frame we own hosts
WinUI islands through `DesktopWindowXamlSource` without `Application::Start`, from Rust,
with no XAML compiler, C# or C++.

| Spike | Verdict | What decided it |
|---|---|---|
| W0 | pass | MSVC exe and Linux-cross-built gnullvm exe both launch; `CommandBar` island on screen, in the UIA tree by `AutomationId`, invoked through UIA and by mouse; 10⁶-row list beside it; about 200–300 ms cold start, 57 MiB working set |
| W1 | pass, one limitation | Tab and Shift+Tab cross three bands and wrap with no trap; one `HACCEL` fires exactly once from every band, in either loop order, and stands aside for a XAML text box; islands follow a live theme switch by themselves; a real `WM_DPICHANGED` re-lays-out both halves |
| W2 | partial | Select-all 0.01–0.03 ms; UIA reports Selection, Grid, Table, Scroll. Re-applying 5 × 10⁵ one-row ranges takes 1.4–2.4 s: fails the 100 ms criterion |
| W3 | pass, with a requirement | Contents requested only after the drop; files land on the desktop through Explorer's own target; source UI gap 76 ms with the stream in the MTA, 1576 ms with it on the UI thread |
| W4 | pass; IME not exercised | Modal, focus in the `PasswordBox` on open, typing with no click, Enter, Esc, Tab wrap. The runner has no IME |
| W5 | pass | Self-signed identity package registers; the exe reports its package and WinUI still starts self-contained; the verb is in File Explorer's Windows 11 menu and runs our Rust `IExplorerCommand` DLL; with nothing registered the `<msix>` element changes nothing |

### What the results change

Each item names the part of this record it amends. They are findings, not new rulings; a
later consolidation may restate them.

1. **D3, backdrop.** "each island's `SystemBackdrop` set to a `MicaBackdrop`" is replaced.
   The command island has no backdrop of its own: it is see-through, the frame has
   `DWMSBT_MAINWINDOW` and a zero-alpha class brush, and
   `DwmExtendFrameIntoClientArea` extends the frame over **the command band only**,
   re-applied when the band's height changes. Extending over the whole client area puts
   the GDI list-view on glass and its text fades out. A band that is not adjacent to the
   caption (status) uses the island's own `MicaBackdrop`, set **after** `Content`: set
   before, Microsoft.UI.Xaml 2.6.4 dereferences null. The frame is not `WS_CLIPCHILDREN`
   (it must paint under see-through islands); the list is `WS_CLIPSIBLINGS`.
2. **D2, start-up.** Confirmed as written, with two facts: `OnLaunched` is called by
   `WindowsXamlManager::InitializeForCurrentThread`; and the loop order
   (`ContentPreTranslateMessage`, then the frame's accelerators) is right and needs no change.
3. **D8, layout.** The `winappsdk\` subdirectory works only with all three of: manifest
   `<file>` names carrying the subdirectory, `SetDllDirectoryW` before anything is
   activated, and an answer to `Application.ResourceManagerRequested` that hands XAML a
   `ResourceManager` over `winappsdk\resources.pri`. Without the last, start-up fails at
   `XamlControlsResources`. `WindowsRuntimeStep` gains nothing; `runtime::locate()` does
   this work.
4. **D8.4 and W0, gnullvm.** The cross-built exe launches on Windows. It must be built with
   `-C target-feature=+crt-static` (otherwise it imports llvm-mingw's `libunwind.dll`), and
   its manifest must be linked as a `.res` resource: `/MANIFEST:EMBED` through lld needs
   `mt.exe` and fails on Linux. The `cargo-xwin` alternative is not needed.
5. **D4, selection choreography.** The row "`selections_set_by_store`" takes the fallback
   D11 names for W2: apply the visible range at once and the rest in ≤ 10 ms idle slices
   (about 2,000–3,500 rows per slice measured). Addition: **always in ascending row
   order**; descending insertion is quadratic in the control (did not finish 5 × 10⁵ rows
   in 20 s). `WM_SETREDRAW` does not help. Reading a selection back with
   `LVM_GETNEXTITEM` costs about 1–1.5 µs per selected row.
6. **D4, theme, and F2.** `DarkMode_Explorer` alone leaves the header light. The dark list
   is: `DarkMode_Explorer` on the list, `DarkMode_ItemsView` on the header, the header's
   text colour by `NM_CUSTOMDRAW` (sent to the list-view, which is therefore subclassed),
   the documented colour messages for the body, and the system app mode dark (the scroll
   bar is dark only then). Two undocumented names, not one; no uxtheme ordinals were
   needed on build 26100. F2 (documented colours only) leaves a light header and scroll bar.
7. **D4, drag out.** The `IStream` handed out for `CFSTR_FILECONTENTS` must be created
   off the UI thread (in the MTA, non-agile, marshalled to the UI thread as a proxy), and
   `GetData` must not wait on a job. Then Explorer's asynchronous read never touches the UI
   thread. A target that reads inside `Drop` freezes the source for the length of its
   `Drop` whatever we do: a limitation of OLE drag and drop, recorded.
8. **D6.4, Alt.** With focus in the list, Alt reaches the command island only if the frame
   forwards it (`NavigateFocus` on `WM_SYSKEYDOWN`/`VK_MENU`) and swallows
   `SC_KEYMENU` with `lParam == 0`. Then Alt-chords work from the list. A lone Alt tap
   from the list moves focus into the command island but does not show KeyTips; a second
   tap does. F10 (which is `WM_SYSKEYDOWN`) works as the fallback this record named.
   Recorded limitation; deferred item 3 is settled.
9. **D6.2, prompts.** Focus is set on the content's `Loaded`, not before (earlier, typing
   goes nowhere). A whole-client island answers `TakeFocusRequested` by re-entering at the
   other end, or Tab is trapped at the last control. Enable the owner before destroying
   the prompt. `XamlReader::Load` resolves `{StaticResource}` against the application's
   merged resources.
10. **D3, bands.** XAML measures nothing before content is loaded; a band is laid out
    again on its content's `Loaded` and `SizeChanged`. Closing a
    `DesktopWindowXamlSource` that has focus re-enters the frame's window procedure before
    `Close` returns.
11. **D7, bindings.** windows-bindgen 0.104 refuses `compose` with its `full` style, its
    `modules` layout does not compile once events are selected, and the flat layout needs
    `Windows.UI.Composition` and `Windows.System.DispatcherQueue` excluded. The product
    crate's bindings are therefore flat and minimal: instance members are called on
    interfaces after a cast. `#[implement]` demands `Send + Sync` of every COM object.
12. **Deferred 2** (Wine and the manifest): settled. Wine 11 accepts the exe with the
    reg-free WinRT section embedded and runs classic chrome; tier 1 needs no separate
    manifest. Under Wine the runtime's dispatcher queue creation never returns, so tier 1
    stays classic-only, as ruled.
13. **Deferred 4** (UIA for the list): settled. Column semantics are present (Grid, Table,
    GridItem, TableItem).

### Still open after the spikes

- IME composition in an island of an owned frame (W4): no IME on the runner. Tier 3.
- Real Mica across the seam: the runner shows what appear to be Mica's solid fallback
  colours. Caption, command band and status band agree to the pixel in light and dark;
  how the real material looks is for tier 3.
- High contrast; a dark app on a light system; Windows 11 client SKUs; `windows-11-arm`.
- The signing certificate (deferred item 7) is unchanged: the spike trusted its own.
