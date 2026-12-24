# Motion 05 — brief AGAINST the proposition

*As of 2026-12-24. Rulings 0003 and 0008 exist and are treated as binding; §6 names the one
table in 0003 this motion has to touch. Confidence tags as in `docs/research/windows.md`.
What was run, and what was not, is in §8.*

**Summary.** The proposition lets WinUI own the top-level window, the message loop and the
entry list, and calls the result "unpackaged": that stakes the archive manager's central
surface on a details list WinUI does not ship, on a drag source whose only data form is real
files, on a selection contract ruling 0003 could not verify, and on shell integration that
Windows 11 hides without package identity — none of which can be launched in the sandbox.
I champion the **Explorer architecture**: a Win32 frame and message loop that we own, **WinUI 3
islands** for the command surfaces (same bindgen bindings, same no-XAML technique), the
platform's own **virtual list-view** for the collection behind a one-trait seam, and
**identity from a package with external location** over a self-contained runtime.
It keeps every WinUI capability the proposition has, adds the ones it lacks, and is the only
route whose core (frame, list, adapter) an agent can launch and look at today.

## 1. What the proposition gets right

- WinUI is the current Fluent look; command bar, flyouts, settings and dialogs should be WinUI.
- Pure Rust is now real: Microsoft's `windows-reactor` proves bindgen-generated WinAppSDK
  bindings, an `Application` subclass, a delegating `IXamlMetadataProvider` and
  `XamlReader::Load` for the few templates (research §2.2). I keep all of it.
- Building the tree in code is what a run-time realiser does. Kept.
- Classic COM for the automation model; hosted Windows runners for verification. Kept.

The disagreement is narrower than "WinUI or not": **who owns the frame, what renders the
list, and whether the process has identity.**

## 2. The alternative, concretely

```
┌ HWND "DiogenesFrame" — ours: WndProc, GetMessage loop, DWM Mica + dark caption ┐
│ ┌ island: DesktopWindowXamlSource ─────────────────────────────────────────┐ │
│ │ CommandBar · breadcrumb · InfoBar          (WinUI 3, SystemBackdrop=Mica) │ │
│ └───────────────────────────────────────────────────────────────────────────┘ │
│ ┌ SysListView32  LVS_REPORT | LVS_OWNERDATA   "Explorer" visual style ───────┐ │
│ │ Name ▲        Size      Packed     Modified                                │ │
│ └───────────────────────────────────────────────────────────────────────────┘ │
└ context menu: CommandBarFlyout from a tiny host island; Settings/About/prompts: ┘
  ordinary WinUI windows owned by the frame
```

```rust
// crate: the Windows realiser (name is Motion 09's). Every type derives Debug.

/// The top-level window. Ours, so WM_* , OLE drag and drop, ITaskbarList3 and the
/// "TaskbarButtonCreated" message arrive without subclassing someone else's HWND.
#[derive(Debug)]
pub struct WindowsFrame {
    hwnd: HWND,
    chrome: WindowsChrome,
    chrome_reason: WindowsChromeReason,           // why this chrome; shown in diagnostics
    collection: Box<dyn WindowsCollectionSurface>,
    identity: WindowsIdentity,
}

/// Who draws the command surfaces. A real choice, overridable, with its reason recorded.
#[derive(Debug)]
pub enum WindowsChrome {
    /// WinUI 3 islands: CommandBar, CommandBarFlyout, InfoBar, TeachingTip.
    Islands(WindowsIslandChrome),
    /// An HMENU menu bar derived from the same semantic action groups. Used when the WinUI
    /// runtime cannot be initialised (Wine, a damaged install) or when the caller asks.
    Classic(WindowsClassicChrome),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsChromeReason {
    RuntimeInitialised,
    RuntimeUnavailable { step: WindowsRuntimeStep, hresult: i32 },  // never swallowed
    ForcedByCaller,                                // DIOGENES_WINDOWS_CHROME=islands|classic
}

/// One rectangle of the frame, filled by something with an HWND, fed by ruling 0003's contract.
pub trait WindowsCollectionSurface: Debug {
    fn hwnd(&self) -> HWND;
    fn apply(&mut self, transition: &CollectionTransition, selection: &CollectionSelection);
    fn on_notify(&mut self, notification: &NMHDR, store: &StoreHandle) -> Option<LRESULT>;
}

/// 0003's `WindowsCollectionAdapter` over the comctl32 virtual list-view.
/// Holds `shown`; answers LVN_GETDISPINFO from it; the control keeps no rows.
#[derive(Debug)]
pub struct WindowsListViewSurface { hwnd: HWND, shown: Arc<CollectionSnapshot>, columns: Vec<ColumnId> }

/// What LVN_BEGINDRAG gives SHDoDragDrop. Nothing is extracted until a target asks.
#[implement(IDataObject, IDataObjectAsyncCapability)]
#[derive(Debug)]
pub struct WindowsArchiveDragObject { selection: SelectionRef, document: DocumentId /* + JobHost (0008) */ }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsIdentity { Packaged { full_name: String }, Absent { why: WindowsIdentityAbsence } }
```

The loop is ours, with the one call the islands documentation requires:

```rust
while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
    if islands && ContentPreTranslateMessage(&msg) != 0 { continue }  // Microsoft.UI.Windowing.Core.dll
    if frame.translate_accelerator(&msg) { continue }                 // HACCEL from the action registry
    TranslateMessage(&msg); DispatchMessageW(&msg);
}
// 0003's UiThreadWaker = PostMessageW(frame, WM_APP_WAKE, 0, 0): never inline, coalesced by a flag.
```

0003's choreography, restated for this control (all messages documented, [1][2][3]):

| 0003 change | `WindowsListViewSurface` |
|---|---|
| `CellsChanged` | `LVM_REDRAWITEMS` per span |
| `Spliced` | swap `shown`; `LVM_SETITEMCOUNT(n, LVSICF_NOINVALIDATEALL \| LVSICF_NOSCROLL)`; redraw from `at` |
| `Permuted`, `Rebuilt` | swap `shown`; same `LVM_SETITEMCOUNT`; re-apply the store's projected ranges; invalidate |
| selection (D6.2, "toolkit owns it") | `LVN_ITEMCHANGED` / `LVN_ODSTATECHANGED{iFrom,iTo}` → `SelectionEdit::{Add,Remove}` |

**Deployment.** One directory that runs as-is, plus identity when registered:

```
Diogenes/
  diogenes.exe          embedded manifest: comctl32 v6, PerMonitorV2, longPathAware, UTF-8,
                        reg-free WinRT activatableClass list, <msix …> identity link
  diogenes-job.exe      (0008)
  diogenes-shell.dll    IExplorerCommand; in-proc in Explorer, so no WinUI, no runtime
  Microsoft.*.dll …     Windows App Runtime staged self-contained by `cargo xtask` (host-agnostic)
  identity/Diogenes.msix   manifest-only, signed; registered `-ExternalLocation` by the installer
```

Self-contained is explicitly supported for apps packaged with external location: "No Framework
package dependency or Bootstrapper initialization is necessary for the app-local Framework
binaries" [4]. Without registration the app still runs; `WindowsIdentity::Absent` says which
features are off and why.

## 3. The argument from principle

VISION: native means "the platform's own toolkit, driven directly … the source of every
behaviour users expect without knowing they expect it", and it forbids "custom-drawn
lookalike widgets". For an archive manager the surface that matters is a multi-column,
multi-select, sortable, draggable list of 10⁵ files.

**WinUI has no such control.** "Stable Windows App SDK releases don't currently include a
first-party WinUI 3 data grid"; the experimental `TableView` selects "only one row at a time"
(research §1.2). The proposition must therefore *compose* one: header row, column resize,
reorder, sort glyphs, rubber-band selection, drag source, table accessibility. The best
community WinUI file manager shows the bill: Files ships its own `DataGridHeader` and
`GridSplitter` controls for the header, and 464 lines of `RectangleSelection*.cs` (pointer
tracking, a per-item bounds cache, a scroll timer) to imitate the marquee [5]. None of that
C# is usable from Rust, so we write all of it. A details list assembled from `Border`s and
pointer handlers is a lookalike of a control the toolkit lacks; that it is assembled from
WinUI primitives rather than pixels does not change who is now the "source of every
behaviour".

**Windows does have that control.** The virtual list-view "enables the control to handle
millions of items" [1] (hard limit 100,000,000 [2]), with header resize, column click,
in-place label edit and selection built in [1], and it is the control Microsoft's UI
Automation specification uses as its example of the DataGrid type, with Table, Grid,
Selection and Sort patterns [6] (what stock `SysListView32` reports on Windows 11 is for CI
to confirm, §7). WinUI's `ListViewAutomationPeer` reports control type `List` and the
Selection, ItemContainer and DropTarget patterns [7]: column semantics for Narrator, and for
our CI assertions, would be ours to write as custom peers.

**The reference class is a hybrid.** File Explorer is a Win32 shell process hosting WinUI
content (research §1.1, [medium]); the research's own judgment is that "an archive manager is
closer to Explorer" [low]. Islands are a documented, supported model in which "your existing
… Win32 process owns the top-level window and message loop" [8]; Microsoft's Rust code
already drives a `DesktopWindowXamlSource` from a 2×2 px host window to show WinUI menu
flyouts [9]. "Current first-party Windows 11 app" does not mean "`Microsoft.UI.Xaml.Window`
all the way down".

**Do not lock an unverified choice into the frame.** A WinUI window cannot properly host a
foreign child HWND: an open proposal for an `HwndHost` says that today "it's not possible to
get input working properly (keyboard, mouse, pointer)" [10]. If `Microsoft.UI.Xaml.Window`
owns the frame, the list *must* be XAML forever. If we own the frame, the list is a
`WindowsCollectionSurface`: the list-view today, an island hosting `TableView` the day
stable WinUI ships multi-select — a local swap, with written criteria (§7). A good default
should not be a ceiling.

## 4. Failure scenarios

**A. Dragging a 6 GB file and a folder out of an archive onto the Desktop (Windows 11).**
*Proposition:* a WinUI drag source fills a `DataPackage`. Microsoft's Q&A staff (an
"External Staff" account): "There is only Data.SetStorageItems method in drag and drop
currently" [11]; storage items are real files, so the selection must be extracted to a temp
directory before or during the gesture (6 GB written twice, the UI waiting on a drag), and
the research lists any other route as "[unknown] — needs an experiment on Windows". The
workaround a community answer offers in that thread is a *Win32 child window* calling
`SHDoDragDrop`.
*Alternative:* `LVN_BEGINDRAG` → `SHDoDragDrop(WindowsArchiveDragObject)`. The Shell's own
guidance: "Offer file-like data with CFSTR_FILECONTENTS/CFSTR_FILEDESCRIPTOR … You should
normally present the data as an IStream"; this is how "CAB folders" do it, and
`IDataObjectAsyncCapability` lets the drop target extract "on a background thread" [12].
The stream is fed by an 0008 job. Nothing is written twice.

**B. Right-clicking `backup.7z` in Explorer (Windows 11).** *Proposition:* "unpackaged" plus
"classic COM for … shell integration" is a registry `IContextMenu`. Windows 11 puts it under
**Show more options**; the modern menu is extended "by implementing IExplorerCommand and
registering the command with app identity", which "applies to packaged desktop apps and to
unpackaged Win32 apps that use a sparse package" [13]. App Actions likewise: "Apps must have
package identity" (research §4.3). For an archive manager this menu *is* the app for many
users; it is a listed difference between NanaZip (MSIX: "Support the context menu in
Windows 10/11 File Explorer") and NanaZip Classic ("Don't have the context menu support") [17].
*Alternative:* identity is in the layout from day one, probed at run time, and its absence is
a reported state rather than an architectural afterthought. (Cost: the identity package "must
be signed with a certificate that is trusted on the target computer" [14].)

**C. Rubber-band select thirty rows, double-click a column divider, drag "Size" before
"Name", with Narrator on (Windows 11).** *Proposition:* four hand-written behaviours plus
custom automation peers, each verifiable only on a hosted runner, each a place to be subtly
un-Windows. *Alternative:* `LVS_EX_HEADERDRAGDROP` and the control's defaults (from memory;
see §8); our code is the `LVN_GETDISPINFO` handler.

**D. An agent changes the collection adapter (Linux sandbox).** CLAUDE.md: a frontend change
"is not done until the app has been launched on that platform (headless is fine) and looked
at". *Proposition:* impossible before CI; Wine does not run WinUI 3 (research §6.5), and 0003
already records "WinUI 3 `ISelectionInfo`/`IItemsRangeInfo` from a Rust-implemented source"
as unverified. *Alternative:* `DIOGENES_WINDOWS_CHROME=classic` under Wine + Xvfb exercises
frame, list, adapter choreography, selection mirroring and the automation server on every
edit (§8 demonstrates the list half; the rest is the same kind of code), and hosted CI then
covers the islands. NanaZip plans the same split for the same reason: a XAML "Modern" flavour
and a "Classic" one "suitable for Server Core, Windows PE, Windows RE, and Wine" [17].

## 5. What my alternative costs, plainly

1. **Two UI stacks in one window.** Tab order across the boundary (`NavigateFocus`,
   `TakeFocusRequested`), accelerators, DPI and theme changes are ours [8]. Open island bugs
   are ours too: TextBlocks unread by screen readers (#10869), a cross-process UIA crash
   (#11139), dialog keyboard navigation (#13361/#13362) [15]. Microsoft's own advice is to go
   all-WinUI "when maintaining two UI frameworks would add more complexity than it removes"
   [8]. My answer: the second stack here is one window class and one control.
2. **Islands are opaque.** The host's Mica does not show through; the workaround is a
   per-island `SystemBackdrop`, with a reported theme-switch artefact (#11134) [15].
3. **Dark mode for the list body and scrollbars is undocumented** (`DarkMode_Explorer` theme
   names; research §3). Documented fallbacks exist for colours (`LVM_SETBKCOLOR`/`TEXTCOLOR`,
   custom draw [1]) but not for scrollbars. The only public Microsoft statement I found is
   about third-party tabs in Explorer's Properties dialog ("improving platform support to
   make dark mode easier for developers to adopt across their tabs") and names no API [16].
   This is the weakest point of my case and belongs in `docs/research/` as a recorded
   limitation.
4. **A visual seam.** The list will look like Explorer's list, not like Photos. I argue the
   vision ranks behaviour over pixels ("not merely *looking* like"), and that the seam is
   one trait wide.

## 6. Relation to rulings

- **0003** binds and is honoured: store on the UI thread, `WindowsCollectionAdapter`,
  positional answers from `shown`, a waker that never runs inline. Its D9 table has a column
  headed "Windows `ListView` source" and says "On Windows, wanting `ISelectionInfo` means
  `ListView`"; it also says "Motion 05 owns it". **Conflict to resolve:** adopting this brief
  replaces that column with the table in §2 and moves Windows from D6.2's first branch
  (model owns selection) to its second (toolkit owns it; mirror and re-apply), like Qt and
  AppKit. Folder-at-a-time presentation is unchanged.
- **0008** is untouched: `ITaskbarList3` attaches to an HWND we own; drag-out streams are
  fed by jobs.

## 7. What I ask the judge to decide

- **Toolkit:** Win32-owned frame; WinUI 3 islands (own bindgen bindings) for command
  surfaces; WinUI windows for Settings/About/prompts; comctl32 virtual list-view as the
  first `WindowsCollectionSurface`.
- **Deployment:** self-contained runtime; identity by signed package with external
  location; runs without identity and says so. Windows 11 only.
- **Fallback:** islands unusable → `WindowsChrome::Classic` (already built for the sandbox);
  list-view dark mode broken by an update → documented colours and a recorded limitation.
- **Graduation rule:** move the collection into an island when a *stable* WinUI table has
  multi-select and passes the same harness (10⁶-row scroll, range selection, drag-out via
  an OLE data object, Grid/Table UIA patterns).
- **Verification:** (1) sandbox, every change: cross-build, Wine + Xvfb, classic chrome,
  screenshot and automation-driven assertions; (2) hosted `windows-2025` runner: full app,
  UIA tree dump, screenshots, scale test, paste of the drag object into a temp folder;
  (3) the owner's dual boot: release checklist only.
- **Experiments before code hardens:** select-all and re-applying 5 × 10⁵ fragmented ranges
  on real comctl32; what UIA control type and patterns stock `SysListView32` reports on
  Windows 11 [medium, from the spec example only]; focus traversal island ↔ list; modal WinUI
  window owned by a Win32 frame; whether the DWM caption Mica and the island Mica match.

## 8. Sources, and what was run

**Run today (Linux sandbox, nothing on Windows).** A 160-line, crate-free Rust program
(`SysListView32`, `LVS_REPORT | LVS_OWNERDATA`, 1,000,000 rows, four columns, "Explorer" theme)
built with `rustc 1.97 --target x86_64-pc-windows-gnu` (raw-dylib imports, Nixpkgs mingw-w64
linker) and launched under Wine 11.0 in Xvfb. Observed: window and header drawn; first paint
made 136 `LVN_GETDISPINFO` calls; `LVM_ENSUREVISIBLE(999,999)` returned in 4–6 ms and the screenshot shows
rows 999,967–999,999. **Also observed:** select-all of 10⁶ rows took 57 s under Wine. I did
not determine whether that is Wine's comctl32 or inherent, so it is evidence about neither
Windows nor my case; it is why Wine is a smoke test and §7 lists the measurement. Files:
`/tmp/claude-0/s/696068242576/scratchpad/litigation/m05/vlist/` (`main.rs`, `vlist.log`,
`shot2.png`). The islands half of the design was **not** run anywhere.

**Read today.**

1. List-view overview (virtual style, colours, columns, label editing): <https://learn.microsoft.com/en-us/windows/win32/controls/list-view-controls-overview>
2. `LVM_SETITEMCOUNT` (flags; 100,000,000 limit): <https://learn.microsoft.com/en-us/windows/win32/controls/lvm-setitemcount>
3. `LVN_ODSTATECHANGED`: <https://learn.microsoft.com/en-us/windows/win32/controls/lvn-odstatechanged>
4. Windows App SDK deployment overview (updated 2026-11-20): <https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/deploy-overview>
5. Files: <https://raw.githubusercontent.com/files-community/Files/main/src/Files.App/UserControls/Selection/RectangleSelection_ListViewBase.cs> (342 lines), `RectangleSelection.cs` (122), and `Views/Layouts/DetailsLayoutPage.xaml` (`uc:DataGridHeader`, `GridSplitter`).
6. UIA DataGrid control type: "A list-view control in Windows Vista Explorer is an example": <https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-supportdatagridcontroltype>
7. `ListViewAutomationPeer`: <https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.peers.listviewautomationpeer>
8. Host WinUI controls with XAML Islands (updated 2026-09-02): <https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/host-controls-existing-desktop-apps>
9. windows-rs at `aea547d1`, `crates/libs/reactor/src/native/transient_menu.rs` (a 2×2 px host window, `DesktopWindowXamlSource`, `SetShouldConstrainPopupsToWorkArea(false)`); the island types are in the checked-in `Microsoft.UI.Xaml.winmd`. Inspected locally.
10. <https://github.com/microsoft/microsoft-ui-xaml/issues/10050> (open, Backlog; a proposal for a multi-island window and an `HwndHost` control).
11. <https://learn.microsoft.com/en-us/answers/questions/2115719/drag-and-drop-in-win-ui> — the thread is about shortcuts and hidden files, not virtual files; the quoted limitation is the same one.
12. Shell data transfer scenarios (updated 2026-04-15): <https://learn.microsoft.com/en-us/windows/win32/shell/datascenarios>
13. File Explorer context menu for packaged and sparse-packaged apps (updated 2026-07-17): <https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer>
14. Packaging with external location (updated 2026-10-03): <https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps>
15. <https://github.com/microsoft/microsoft-ui-xaml/issues/11134> (read in full); #10869, #11139, #13361, #13362 (titles and labels only, open as of today).
16. <https://www.windowslatest.com/2026/03/30/microsoft-confirms-windows-11-dark-mode-upgrade-with-plans-for-third-party-apps-and-registry-editor> (press, quoting Marcus Ash) [low].
17. NanaZip README, "Differences between NanaZip and NanaZip Classic": <https://raw.githubusercontent.com/M2Team/NanaZip/main/ReadMe.md>

**Not verified:** what Explorer's own item view is built on (no primary source found); Mica
on a Win32 frame via `DWMWA_SYSTEMBACKDROP_TYPE` (from memory); that WinUI windows and islands
coexist cleanly under one `Application` from Rust; anything about real comctl32 timing.
Marquee selection, divider double-click auto-fit and `LVS_EX_HEADERDRAGDROP` column reorder
in the list-view (scenario C) are from memory of the control's reference pages, which I did
not re-read today; the experiment sets that style but nothing in it drags a column.
An older report of slow bulk selection in WinUI `ListView` (#5629, WinUI 0.8, 2021) exists; I
do not rely on it.
