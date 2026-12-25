# Windows spikes W0–W5: what is true on real Windows

As of 2026-12-25. Everything here is **verified by experiment** unless a line
says otherwise: the code under `spikes/windows/` was built and run on the
hosted runner `windows-latest` through `.github/workflows/spike-windows.yml`,
and the logs, UI Automation dumps and screenshots in each run's artifact were
read from the Linux sandbox. Run ids are given so that each claim can be
checked against its artifact (kept 14 days) or reproduced by dispatching the
workflow again.

Decision 0005 (`docs/decisions/0005-windows-frontend.md`, D11) ruled that six
spikes run before the Windows frontend is built. This file is their result.
`spikes/windows/README.md` says how to run them.

## What it was checked on

| | |
|---|---|
| Machine | GitHub-hosted `windows-latest`: image `windows-2025-vs2026`, Windows Server 2025 Datacenter 10.0.26100.34034, x64, 1024×768 at 96 dpi, an interactive desktop |
| Not a client SKU | Server 2025 has the Windows 11 shell and the same 26100 code base, but anything that differs on Windows 11 Home/Pro is **not covered** |
| Toolkit | Windows App SDK **2.6.4**, self-contained (205 files, 57.3 MiB staged from `Microsoft.WindowsAppSDK.Runtime` 2.6.4); no 2.x runtime is installed on the runner |
| Rust | 1.97.0 (the repository pin), targets `x86_64-pc-windows-msvc` (built on the runner) and `x86_64-pc-windows-gnullvm` (cross-built on `ubuntu-latest` with llvm-mingw 20261215) |
| Crates | `windows` / `windows-core` 0.101.0, `windows-bindgen` 0.104.0 |
| Input | Real input through `SendInput`; UI Automation through the COM client API from a separate driver process |
| Wine | 11.0 from the repository's pinned nixpkgs, in the sandbox. Used only to dry-run driver logic. **Nothing in this file rests on a Wine result** except the lines marked "Wine" |

Runs, all of workflow `spike-windows` in `qyriad-misc/diogenes`:

| # | Run id | Spikes | What it was for |
|---|---|---|---|
| 1 | 51665205418 | w0 | First contact: start-up works, then an access violation |
| 2 | 51760874159 | w0 | Crash located; island works without its own backdrop |
| 3 | 51761956154 | w0 w2 | W0 complete (both builds, three layouts); W2 measurements |
| 4 | 51762847987 | w1 w4 w2 | W1 and W4 first pass (found three mistakes of mine, below) |
| – | 51764442446 | – | Dispatched against a stale commit and cancelled before its Windows job started |
| 5 | 51764521212 | w1 w3 w4 w2 | W1 complete; W3 with a test target; W4 complete but for Tab wrap |
| 6 | 51765708087 | w3 w4 w5 w2 | W3 onto the real desktop; W4 Tab wrap; dark list without ordinals |
| 7 | 51766937730 | w5 | Identity registered and reported |
| 8 | 51767372855 | w5 | Context-menu check did not find Explorer's item (driver timing) |
| 9 | 51767779596 | w5 | The verb in File Explorer's Windows 11 context menu |

Nine Windows jobs of three to five minutes each, against a budget of about 25.

## Verdicts

| Spike | Verdict | In one line |
|---|---|---|
| **W0** hello | **pass** | A Win32 frame hosts WinUI through `DesktopWindowXamlSource` with no `Application::Start`; MSVC and Linux-cross-built gnullvm exes both launch; island content is in the UIA tree. **F1 is not needed.** |
| **W1** seam | **pass**, one recorded limitation | Tab both ways with no trap; accelerators fire once from every band; both halves follow theme and DPI live. Alt from the list needs forwarding, and a lone Alt tap there moves focus rather than showing KeyTips. |
| **W2** list | **partial** | Select-all 0.03 ms and UIA Grid + Table: pass. Re-applying 5 × 10⁵ one-row ranges takes 1.4–2.4 s: **fail**, so the ruling's stated fallback (idle slices) applies, with one addition: ascending order only. |
| **W3** drag out | **pass**, with a requirement | Contents are requested only on drop. The UI stays live with the shell as target **only if the stream object lives off the UI thread**. |
| **W4** prompt | **pass** except IME (not exercised) | Modal, focus in the box on open, typing, Enter, Esc. No IME exists on the runner. |
| **W5** identity | **pass** | Identity reported with a self-signed package; the verb is in the Windows 11 context menu and runs our Rust DLL; the unregistered run is unaffected. |

**The ruling's primary route stands.** No fallback (F1–F4) is triggered.
What the ruling and `docs/research/windows.md` have wrong or incomplete as
written is collected under "What this contradicts".

---

## W0: hello

**Question.** Does a Rust Win32 host get WinUI content on screen and into the
UI Automation tree through `DesktopWindowXamlSource`, without
`Application::Start`, the runtime self-contained, in an MSVC build and in a
gnullvm build cross-compiled on Linux?

**What was built.** `w0-hello`: frame `DiogenesFrame`, one island holding a
`CommandBar` with two `AppBarButton`s (AutomationIds `extract`, `add`), and a
`SysListView32` with `LVS_OWNERDATA` and 10⁶ synthetic rows. The driver
launches it, waits for its first paint, dumps UIA, invokes `extract` through
the Invoke pattern and clicks `add` with the mouse.

![W0: CommandBar island above the virtual list-view](assets/windows-spike-w0-island.png)

*Run 3. The command band is XAML in an island; the list is comctl32. The
caption and the band are the same colour to the pixel.*

**What happened (run 3, 51761956154).**

- Start-up order, each step logged: `OleInitialize` →
  `DispatcherQueueController::CreateOnCurrentThread` → `Application` subclass
  composed (implements `IApplicationOverrides` and `IXamlMetadataProvider`,
  forwarding to `XamlControlsXamlMetaDataProvider`) →
  `WindowsXamlManager::InitializeForCurrentThread` → `XamlControlsResources`
  merged → `ContentPreTranslateMessage` resolved by `GetProcAddress` from
  `Microsoft.UI.Windowing.Core.dll`. This is the order of Microsoft's
  maintained islands sample
  (<https://github.com/microsoft/WindowsAppSDK-Samples/tree/main/Samples/Islands>,
  commit a2ad205a) and of
  <https://learn.microsoft.com/windows/apps/desktop/modernize/host-controls-existing-desktop-apps>.
- **`OnLaunched` is called** by `WindowsXamlManager::InitializeForCurrentThread`
  even though `Application::Start` never runs.
- UIA tree: `window "DiogenesFrame…"` → `pane Microsoft.UI.Content.DesktopChildSiteBridge`
  → `pane InputSiteWindowClass (fw=XAML)` → `app bar id="commands"` →
  `app bar button "Extract" id="extract" accesskey="Alt, E" [Invoke]`. The
  list is a sibling: `list id="100" class="SysListView32"`.
- UIA Invoke on `extract` and a real mouse click on `add` both reached the
  Rust handlers. Exit code 0, with islands closed before
  `WindowsXamlManager.Close` and `DispatcherQueueController.ShutdownQueue`.
- Both binaries: the gnullvm exe cross-built on Linux behaved identically.

| Variant | Cold start (process creation → frame painted and island loaded) | Working set after 2 s |
|---|---|---|
| MSVC, islands | 202–305 ms | 56.7–58.4 MiB |
| gnullvm, islands | 238 ms | 56.9 MiB |
| MSVC, `--windows-chrome=classic` (no runtime loaded) | 92–103 ms | 15.5 MiB |

The list answered 112–146 `LVN_GETDISPINFO` cells for its first paint of 10⁶
rows. Timings are from one VM and vary run to run; treat them as orders of
magnitude.

**The same exe with no runtime beside it** exits with code 3 after logging
`WinUI could not start at step Locate: Microsoft.ui.xaml.dll is not in <dir>`;
with `--windows-chrome=classic` it runs. Nothing from the runtime is a
load-time import (`llvm-readobj --coff-imports` shows only system DLLs).

### Three things found on the way

1. **Setting `DesktopWindowXamlSource.SystemBackdrop` before `Content` is a
   null dereference inside `Microsoft.UI.Xaml.dll` 2.6.4** (run 2:
   `exception 0xc0000005 at Microsoft.UI.Xaml.dll+0x6774bb`, read of address 0,
   backtrace ending in `IDesktopWindowXamlSource::SetSystemBackdrop`). Set
   after `Content` it works. Reproduce: `w0-hello --island-backdrop=mica-before-content`.
2. **The DWM frame must not be extended over the whole client area.**
   `DwmExtendFrameIntoClientArea` with margins of −1 puts the list-view on
   glass, where GDI text has no alpha:

   ![The list-view on glass: its text all but disappears](assets/windows-spike-w0-list-on-glass.png)

   *Run 2. Same window, frame extended over the whole client area. The ghost
   header at the top is the next point.*
3. **An island with no backdrop of its own is see-through to its parent**, and
   with `WS_CLIPCHILDREN` on the frame the parent never paints there, so stale
   pixels show (the ghost header above). The arrangement that works: no
   `WS_CLIPCHILDREN` on the frame, `WS_CLIPSIBLINGS` on the list, a black
   class brush, `DWMSBT_MAINWINDOW`, and
   `DwmExtendFrameIntoClientArea(top = command band height)`, re-applied when
   the band's height changes. Then the frame's own backdrop shows through the
   island and the caption and band cannot differ.

### Runtime layout (decision 0005 D8 draws `winappsdk\…`)

| Layout | Result |
|---|---|
| Runtime files beside the exe | works |
| Runtime in `winappsdk\`, manifest `<file name="winappsdk\X.dll">`, `SetDllDirectoryW` | DLLs activate; then **fails** at `XamlControlsResources`: `Cannot locate resource from 'ms-appx:///Microsoft.UI.Xaml/Themes/themeresources.xaml'` (0x80004005) |
| The same, answering `Application.ResourceManagerRequested` with `ResourceManager::CreateInstance("<dir>\winappsdk\resources.pri")` | **works** |
| The same, with the four `.pri` files and the `Microsoft.UI.Xaml\` directory also beside the exe | **works** |

So reg-free WinRT activation follows the manifest into a subdirectory; XAML's
resource lookup does not, and has a documented hook. The subdirectory layout
is real, at the cost of one event handler.

### Cross-building for gnullvm from Linux

- Works, and the exe launches on real Windows.
- **`-C target-feature=+crt-static` is required.** Without it the exe imports
  llvm-mingw's `libunwind.dll`, which no Windows machine has (Wine:
  `Library libunwind.dll … not found`).
- **`/MANIFEST:EMBED` through lld needs `mt.exe`** and so fails on Linux
  (`ld.lld: error: unable to find mt.exe in PATH`). This is the route
  `windows-reactor-setup` emits for gnullvm. What works on every host, for
  both targets, with no SDK tool: write the manifest as an `RT_MANIFEST`
  resource in a hand-made `.res` file and pass the file to the linker
  (`spikes/windows/spike/build.rs`).
- `cargo check --target x86_64-pc-windows-msvc` needs no linker and no SDK,
  and caught every compile error before a runner was spent on it.

**Verdict: pass.** **Consequence:** the primary route (D1–D3) stands; F1 is
not triggered. D3's backdrop sentence and D8's layout need the amendments
below.

---

## W1: the seam

**Question.** Tab both ways; an accelerator with focus in each band; Alt and
KeyTips with focus in the list; a live light↔dark switch; a DPI change; Mica
continuity between caption and island.

**What was built.** `w1-seam`: a command island (three `AppBarButton`s with
access keys E, A, D and a `TextBox`), the list, and a status island (text and
a `Button`). One `HACCEL` on the frame: Ctrl+E, F5, Ctrl+A, Delete. The loop is
the ruling's, with `--accel-order=first` to swap `TranslateAccelerator` ahead
of `ContentPreTranslateMessage`, and `--alt=forward` to move focus into the
command island when Alt goes down in the list.

**What happened (run 5, 51764521212).**

*Tab.* Eight Tabs from the list: Details → Extract → Add → Delete → Filter →
list → Details → Extract. Eight Shift+Tabs retrace it. UIA's focused element
agreed at every step. The mechanics, as the ruling has them: the loop takes
Tab away from the list and calls `NavigateFocus(First | Last)`; an island that
runs out of tab stops raises `TakeFocusRequested` with reason 3 (`First`,
going forward) or 4 (`Last`, going backward), and the frame moves on to the
next band. **No trap.**

*Accelerators.* Ctrl+E and F5 fired **exactly once** with focus in the list,
on the status island's button, on a command button, and in the text box.
Ctrl+A and Delete fired from buttons and **abstained** in the text box (the
frame asks `FocusManager::GetFocusedElementWithRoot` whether the focused
element is an `ITextBox` or `IPasswordBox`). **Both loop orders gave the same
result**: `ContentPreTranslateMessage` does not swallow these chords, so the
ruling's order needs no change.

*Alt.*

| Starting focus | Input | Without forwarding | With `--alt=forward` |
|---|---|---|---|
| list | Alt tapped | the frame enters the system's menu mode (UIA focus: `menu bar "Application"`); no KeyTips | focus moves to the command island; **no KeyTips**; a following E does nothing |
| list | Alt+E chord | nothing | **`CLICK extract`** |
| list | F10 | focus moves into the command island (the ruling's fallback; F10 is `WM_SYSKEYDOWN`) | same |
| command island | Alt tapped | **KeyTips appear**; E then invokes Extract | same |
| command island | Alt+D chord | **`CLICK delete`** | same |

![KeyTips over the command band, focus in the island](assets/windows-spike-w1-keytips.png)

*Run 5. KeyTips E, A, D, F after Alt with focus in the island. They are XAML
popups and draw over the list-view.*

Forwarding means: on `WM_SYSKEYDOWN`/`VK_MENU` with focus in the list, call the
command island's `NavigateFocus` before the message goes on, and swallow
`WM_SYSCOMMAND`/`SC_KEYMENU` with `lParam == 0` on the frame (a frame with no
menu bar otherwise enters menu mode on Alt alone).

*Theme.* The driver set `AppsUseLightTheme` to 0 and broadcast
`WM_SETTINGCHANGE("ImmersiveColorSet")`. **Both islands raised
`ActualThemeChanged → Dark` by themselves**, before the frame had handled the
broadcast; nothing had to be forced. The frame set
`DWMWA_USE_IMMERSIVE_DARK_MODE` and re-themed the list. Back to light the same
way.

![W1 in dark: caption, command band and status band agree; the list's header and scroll bar do not](assets/windows-spike-w1-dark.png)

*Run 5, with only `DarkMode_Explorer` on the list. The white header and light
scroll bar are W2's subject.*

*Mica continuity.* Caption, command band (frame backdrop through a see-through
island) and status band (the island's own `MicaBackdrop`) are the same colour
to the pixel: (243, 243, 243) light, (32, 32, 32) dark. Those are Mica's
solid fallback colours and they do not vary across the window, so **the
runner is most likely not rendering real Mica** (confidence: medium; the
wallpaper tint that would prove it either way is absent). What is shown is
that the three surfaces use the same backdrop source and agree; how real Mica
looks across the seam is for tier 3.

*DPI.* `SystemParametersInfo(0x009F /* SPI_SETLOGICALDPIOVERRIDE */, 1)`
(undocumented; what the Settings scale drop-down uses) moved the display to
125 % live. The frame received `WM_DPICHANGED` (120 dpi), moved to the
suggested rectangle and laid out again; the islands rescaled by themselves and
the list's rows and fonts did too. Column widths are ours and were not
rescaled by the spike.

**Verdict: pass**, with the limitation the ruling anticipated in a sharper
form: Alt-chords reach the command island from the list if Alt is forwarded;
a lone Alt tap from the list cannot show KeyTips in one press. F10 works as
the documented way in.

**Consequence:** D6.4 stands. Add forwarding of Alt and the `SC_KEYMENU`
swallow to `frame/`. Deferred item 3 is settled.

---

## W2: the list on real comctl32

**Question.** Scroll; select-all time; re-applying 5 × 10⁵ fragmented ranges;
UIA control type and patterns; a dark screenshot. Pass: select-all and
re-apply each under 100 ms; Grid or Table pattern present.

**What was built.** `w2-list`: the list alone (no runtime staged: the
collection runs without it), measuring itself in-process; the driver adds real
keystrokes, UIA and a screenshot per theme.

**Measurements**, 10⁶ rows, runs 3 and 5 (two VMs; both shown):

| Operation | Run 3 | Run 5 |
|---|---|---|
| Select all, `LVM_SETITEMSTATE(-1)` | 0.029 ms + 18 ms repaint | 0.011 ms + 10 ms repaint |
| Ctrl+A as a real keystroke (`WM_KEYDOWN` handled) | 0.025 ms | 0.010 ms |
| Shift+End from row 3 (one range of 999,997 rows) | 11.3 ms | 6.6 ms |
| **Apply 5 × 10⁵ one-row ranges, ascending** | **2398 ms** (4.80 µs per call) | **1429 ms** (2.86 µs) |
| The same with `WM_SETREDRAW` off | 2339 ms | 1418 ms |
| The same, **descending** | gave up at 20 s after 300,000 calls (68 µs per call and rising) | gave up at 20 s after 400,000 |
| 5 × 10⁵ rows in five contiguous ranges, row by row | 2283 ms (4.57 µs) | 1368 ms (2.74 µs) |
| Read the selection back with `LVM_GETNEXTITEM` (5 × 10⁵ rows) | 781 ms | 462 ms |
| `LVM_GETSELECTEDCOUNT` | 3 µs | 1 µs |
| Clear all | 0.2–0.3 ms | 0.06–0.27 ms |
| `LVM_SETITEMCOUNT` to the same count, selection in place | 0.25 ms; selection kept | 0.13 ms; kept |
| Scroll one page and repaint | 16.7 ms mean | 8.6–9.0 ms mean |
| Jump to the last row | 0.35 ms | 0.19 ms |

Reading the numbers:

- **Select-all passes** by four orders of magnitude.
- **Re-apply fails** the 100 ms criterion by a factor of 15–25. The cost is
  per call, not per range (contiguous rows cost the same as fragmented ones),
  and each call sends an `LVN_ITEMCHANGED`. 100 ms buys about 21,000–35,000
  rows; a 10 ms slice about 2,000–3,500.
- **Descending order is quadratic.** The control keeps selection as sorted
  ranges; inserting at the front costs more with every insert.
- `WM_SETREDRAW` does not help.

**Notifications**, confirming what the ruling took from memory or the docs:
select-all arrives as **one** `LVN_ITEMCHANGED` with `iItem == -1`; a
shift-extended range as **one** `LVN_ODSTATECHANGED { iFrom, iTo }`; a click
as per-item `LVN_ITEMCHANGED`. Type-to-select sends `LVN_ODFINDITEM` per
keystroke with the accumulated string and flags `0x26`
(`LVFI_STRING | LVFI_SUBSTRING | LVFI_WRAP`, not `LVFI_PARTIAL`), and the
control moves to the row we return. `HDF_SORTUP` on a header item draws the
sort chevron.

**UI Automation** (run 3): the list is control type `List` (50008), framework
`Win32`, with patterns **Selection, Grid, Table, Scroll, MultipleView**. Items
are `list item` with Invoke, SelectionItem, ScrollItem; cells are `text` with
**GridItem, TableItem**; header items have Invoke. Column semantics are there.
A UIA client that asks for all children of a 10⁶-row list will not return; the
driver bounds its walk.

**Dark.** No single theme class gives a dark list, and what each does depends
on the system's app mode:

| On the list / on the header | System app mode | List background | Selection | Header | Scroll bar |
|---|---|---|---|---|---|
| `DarkMode_Explorer` / same | light | ours (colour messages) | dark blue | **light** | **light** |
| `DarkMode_Explorer` / same | dark | ours | dark blue | **light** | dark |
| `DarkMode_ItemsView` / same | dark | ours | grey | dark, **text dark** | **light** |
| `DarkMode_DarkTheme` / same | dark | ours | barely visible | dark, text dark | dark |
| none (documented colour messages only: F2) | dark | ours | system blue | light (see note) | **light** |
| **`DarkMode_Explorer` / `DarkMode_ItemsView` + header text by `NM_CUSTOMDRAW`** | dark | ours | dark blue | **dark, white text** | **dark** |
| the same plus uxtheme ordinals 133 and 135 | dark | ours | dark blue | dark, white text | dark |

![A fully dark list from two theme class names and custom-drawn header text](assets/windows-spike-w2-dark-classes-only.png)

*Run 6. `DarkMode_Explorer` on the list, `DarkMode_ItemsView` on the header,
header text coloured in `NM_CUSTOMDRAW` (which the header sends to the
list-view, so the list is subclassed), system app mode dark.*

![DarkMode_Explorer alone, system app mode light](assets/windows-spike-w2-dark-explorer-class-system-light.png)

*Run 3. The class the ruling names, by itself.*

Note on the F2 row: in that variant the driver had left the previous
variant's class on the header, so its header was not measured cleanly. "Light"
is what an untouched header showed in W1's dark screenshot above.

The uxtheme ordinals (`SetPreferredAppMode`, `AllowDarkModeForWindow`) added
nothing visible to the two-class recipe on build 26100 while the system was
dark. Not tested: a dark app on a light system (the ordinals may matter
there); high contrast.

**Verdict: partial.** Select-all and UIA pass; re-apply fails.

**Consequence:** take the fallback the ruling states for this failure
(apply the visible range at once, the rest in ≤ 10 ms idle slices), **always in
ascending row order**. D4's theme paragraph needs amending: two undocumented
class names, not one, plus header custom draw; `theme.rs` grows accordingly.
Deferred item 4 is settled: column semantics exist in UIA.

---

## W3: drag out

**Question.** `LVN_BEGINDRAG` → `SHDoDragDrop`, test target. Pass: contents
requested only on drop; the UI stays live.

**What was built.** `w3-drag`: on `LVN_BEGINDRAG`, a data object offering
`FileGroupDescriptorW` (`TYMED_HGLOBAL`) and `FileContents`
(`TYMED_ISTREAM`, one per `lindex`), implementing `IDataObjectAsyncCapability`,
with every other format delegated to a shell-made bag (`SHCreateDataObject`)
for the drag helper's own data. Each stream is fed by a thread standing in for
a job: 1.5 s before the first byte, then 3 MiB in 64 KiB chunks 30 ms apart.
The stream object can live on the UI thread (`--stream=ui`) or in the
multithreaded apartment, handed to the UI thread as a proxy (`--stream=mta`).
A 50 ms timer on the UI thread measures how long it goes unserved. Targets: a
second process whose `IDropTarget::Drop` reads everything synchronously, and
**the desktop**, File Explorer's own drop target. The mouse drag is real
input, with a 1.5 s hover over the target before release.

**What happened (run 6, 51765708087).**

*Contents only on drop:* in every case the first `GetData(FileContents)` and
the first producer start came after the mouse button was released. During the
hover the shell asked once for `FileGroupDescriptorW` (names and sizes) and
nothing else. The drag helper called `SetData` 5 times for our test target and
47–53 times for the desktop; all went to the bag.

*Onto the desktop:* Explorer called `GetAsyncMode` (true), then
`StartOperation`; `SHDoDragDrop` returned at once with `DROPEFFECT_COPY`;
Explorer read both streams afterwards and called `EndOperation(S_OK)`. Both
files appeared on the desktop, 3,145,728 bytes each.

![Two virtual files dropped on the desktop](assets/windows-spike-w3-desktop-drop.png)

*Run 6. `entry-0000002.dat` and `entry-0000003.dat` on the runner's desktop;
the dialog behind is the runner's own.*

*UI liveness* (worst gap between 50 ms UI ticks, from drag start to the last
byte):

| Target | Stream object on the UI thread | Stream object in the MTA |
|---|---|---|
| Desktop (Explorer, asynchronous) | **1576 ms**, twice: every `Read` arrives on the UI thread and the first waits out the producer's 1.5 s | **76 ms**: 0 of 98 `Read` calls on the UI thread |
| Test target reading inside `Drop` | 5935 ms | 5955 ms |

Two facts in that table:

- **With the shell as target, the stream's apartment decides.** A stream
  object created on the UI thread is called on the UI thread, and a `Read`
  that waits for a job freezes the window. Created in the MTA (and not agile,
  so that the UI thread holds a proxy rather than a direct pointer), its
  `Read`s run on COM's worker threads and the UI never notices.
  `GetData(FileContents)` itself still arrives on the UI thread and must
  return promptly: start the job, hand out the stream.
- **With a target that reads inside `Drop`, nothing the source does helps.**
  `SHDoDragDrop` does not return until `Drop` does, and the UI thread serves no
  timers meanwhile, wherever the stream lives. Inside the drag loop itself,
  before the drop, timers did run (44 ticks in about 2.7 s).

**Verdict: pass**, with a requirement the ruling does not state.

**Consequence:** D4's `WindowsArchiveDragObject` stands. Add: the stream
handed out for `CFSTR_FILECONTENTS` is created off the UI thread, in the MTA,
non-agile, and marshalled to the UI thread; `GetData` never waits on a job.
The copy-to-temp fallback is not needed. A synchronous third-party target
freezing our window for the duration of its `Drop` is a recorded limitation of
OLE drag and drop, not of this design.

---

## W4: the prompt frame

**Question.** Modality, focus on open, Enter/Esc, typing and IME in
`PasswordBox`.

**What was built.** `w4-prompt`: a document frame with the list, and on
request a second `DiogenesFrame` (`WS_POPUP | WS_CAPTION | WS_SYSMENU`, owned
by the first, owner disabled) whose client area is one island: title, body,
`PasswordBox`, OK (accent style) and Cancel.

![The prompt: an owned frame whose client area is one island](assets/windows-spike-w4-prompt.png)

*Run 4. The accent OK button is `XamlReader::Load` markup with
`Style="{StaticResource AccentButtonStyle}"`: run-time markup resolves the
application's merged Fluent resources.*

**What happened (runs 5 and 6).**

- **Modal.** With the prompt open the owner is disabled; a real click on the
  owner's list produced no notification and the prompt stayed in the
  foreground. After closing, `EnableWindow(owner, TRUE)` *before*
  `DestroyWindow(prompt)` left the owner in the foreground with Win32 focus
  back on the list, and it took input again.
- **Focus on open** works by either `PasswordBox.Focus(Programmatic)` or
  `NavigateFocus(First)`, **but only once the content has loaded**. Run 4 did
  it too early: the island's input window took Win32 focus when the frame was
  activated, no element had focus, and seven typed characters went nowhere.
- **Typing** with no click first reached the box: six characters as Unicode
  packets (`VK_PACKET`) and one as a real virtual key.
- **Enter and Esc**: a `KeyDown` handler on the island's root saw both, also
  with focus in the `PasswordBox`.
- **Tab** inside the prompt: OK → Cancel → (wrap) → Password. The wrap is ours:
  the island raises `TakeFocusRequested` at its last control and a
  whole-client island has no other band to hand focus to, so without an answer
  focus stays put (run 5). Answering with `NavigateFocus(First | Last)` wraps
  (run 6).
- UIA `Invoke` on `id="ok"` accepted the prompt.
- **IME: not exercised.** The runner has one input language (`en-US`,
  `0409:00000409`) and no IME; installing one costs more runner time than this
  spike justified. Text reaches the box by `WM_CHAR` from both injected paths.
  Whether composition windows position correctly in an island of an owned
  frame is **unknown**; it needs a machine with an IME (tier 3).

**Verdict: pass on modality, focus, Enter/Esc and typing; IME unknown.**

**Consequence:** D6.2 stands; F1 is not triggered by anything seen. Add to
`islands/prompt.rs`: focus is set on `Loaded`, never before; a whole-client
island answers `TakeFocusRequested` by wrapping. IME stays on the tier 3
checklist as an open item rather than a pass.

---

## W5: identity

**Question.** Package registered with a self-signed certificate; also a run
with the `<msix>` element present and nothing registered. Pass: identity
reported; verb in the Windows 11 menu; unregistered run unaffected.

**What was built.** `w5-identity` (W0's window, with
`<msix publisher="CN=Diogenes Spike" packageName="Diogenes.Spike" applicationId="DiogenesSpike">`
in its manifest and a `GetCurrentPackageFullName` probe);
`identity/AppxManifest.xml`, an identity package ("package with external
location") following
<https://learn.microsoft.com/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps>
and
<https://learn.microsoft.com/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer>;
`identity/register.ps1` (`makeappx pack /nv`, `New-SelfSignedCertificate`,
import into `LocalMachine\TrustedPeople`, `signtool sign`,
`Add-AppxPackage -ExternalLocation`); and `shellext/`, an `IExplorerCommand`
COM server as a Rust `cdylib` registered through `com:SurrogateServer`.

**What happened (run 7, 51766937730).**

- **Unregistered, `<msix>` present:** `GetCurrentPackageFullName` →
  `APPMODEL_ERROR_NO_PACKAGE`; the window, the island and its button work as
  in W0. **Unaffected.** The same again after unregistering.
- **Registration** succeeded: `SignatureKind: Developer`, `Status: Ok`,
  `PackageFullName: Diogenes.Spike_0.0.0.1_x64__2grb66ypsqj50`.
- **Registered:** the same exe reported
  `Packaged { full_name: "Diogenes.Spike_0.0.0.1_x64__2grb66ypsqj50" }`, **and
  WinUI still started from the self-contained runtime beside it**: island up,
  button invoked through UIA. Identity and the reg-free manifest coexist.

**The verb in the Windows 11 menu (run 9, 51767779596).** With the package
registered, the driver opened File Explorer on a folder holding
`sample-archive.zip`, right-clicked the file with real mouse input, and read
the menu that appeared: a XAML popup in its own top-level window (class
`Microsoft.UI.Content.PopupWindowSiteBridge`), containing
`menu item "Diogenes spike verb" class="AppBarButton" fw="XAML" [Invoke]`. The
driver clicked it, and the shell extension's own log shows the whole path:
`DllGetClassObject`, `CreateInstance`, `GetState`,
`Invoke ["…\\w5-files\\sample-archive.zip"]`.

![The package's verb in File Explorer's Windows 11 context menu](assets/windows-spike-w5-context-menu.png)

*Run 9. "Diogenes spike verb", above "Show more options": the Windows 11 menu,
not the legacy one.*

**Verdict: pass**, all three criteria.

**Consequence:** D8.2 stands as written, including the `<msix>` element in
every build: it costs an unregistered run nothing. `diogenes-shell.dll` as a
Rust `cdylib` behind `com:SurrogateServer` works. What stays true and is not a
spike result: a certificate users' machines trust is still the owner's call
(deferred item 7); the spike trusted its own certificate with administrator
rights on a throwaway machine.

---

## Bindings: how they were generated, so the product crate can repeat it

```sh
cd spikes/windows
cargo run -p spike-tools --bin stage-winappsdk -- --manifest-fragment manifest/winappsdk-2.6.4-activation.xml
cargo run -p spike-tools --bin gen-bindings
```

1. **Packages.** `stage-winappsdk` downloads, from NuGet's flat container
   (`https://api.nuget.org/v3-flatcontainer/<id>/2.6.4/<id>.2.6.4.nupkg`),
   `microsoft.windowsappsdk.foundation`, `.interactiveexperiences`, `.winui`
   and, when staging, `.runtime`, each pinned by SHA-256 in the tool's source.
   The metapackage `Microsoft.WindowsAppSDK` 2.6.4 depends on exactly these
   versions.
2. **Metadata.** Every `metadata/**/*.winmd` is extracted flat. For
   InteractiveExperiences, which ships its metadata per OS contract, the
   `10.0.18362.0` copy wins (it is also the one windows-rs checks in). 28 files.
3. **Manifest section.** Each component's `runtimes-framework/package.appxfragment`
   lists `ActivatableClass` ids per DLL; the tool turns them into
   `<file name="X.dll"><activatableClass …/></file>` elements: 942 classes in
   16 DLLs, committed as `manifest/winappsdk-2.6.4-activation.xml`.
4. **Runtime.** From `tools/MSIX/win10-x64/Microsoft.WindowsAppRuntime.2.msix`
   inside the runtime nupkg, the entries named in `manifest/runtime-files.txt`
   (windows-rs's list at commit 2fbd74a8): 205 files, 57.3 MiB.
5. **Bindings.** `windows_bindgen::builder()` with `.input(<winmd dir>)`,
   `.input_default()`, `.implements(["Microsoft.UI.Xaml.IApplicationOverrides",
   "Microsoft.UI.Xaml.Markup.IXamlMetadataProvider"])`,
   `.compose("Microsoft.UI.Xaml.Application")`, `.filter_file("winui-sys/winui.filter")`.
   Output: `winui-sys/src/bindings.rs`, 33,000 lines, committed.

What the generator forced, each verified by trying the alternative:

- **`compose` cannot be combined with `full`** ("`compose` cannot be combined
  with `--full` or `--sys`"). So the bindings are the default style: a class
  value has constructors and statics only, and instance members are called on
  the interface that declares them after a `cast` (the class derefs to its
  default interface only). Verbose, and the same as windows-reactor's.
- **`modules()` output does not compile** in 0.104 when events are selected:
  generated event methods name `TypedEventHandlerBox` and friends unqualified,
  and those types are private to another module (82 errors).
- **The flat layout needs exclusions** as soon as whole types are selected:
  `Microsoft.UI.Composition` and `Microsoft.UI.Dispatching` repeat names from
  `Windows.UI.Composition` and `Windows.System`, and both arrive as signature
  dependencies. `!Windows.UI.Composition` and `!Windows.System.DispatcherQueue`
  in the filter fix it.
- **Do not pass `dead_code()`** for a bindings *crate*: it makes every method
  `pub(crate)`. windows-reactor uses it because its bindings are a module.
- Generated event methods take `F: Fn(..) + Send + Sync + 'static`. XAML is
  single-threaded and handlers capture `Rc`s, so every handler goes through a
  wrapper that asserts the calling thread (`spike/src/ui_thread.rs`).
- Strings are `&str` in and `String` out; WinRT structs have snake-case fields
  (`RectInt32 { x, y, width, height }`).
- Extra support crates the output needs: `windows-collections`,
  `windows-future`, `windows-numerics`, `windows-reference`.

And about `windows-core` 0.101's `#[implement]`:

- Every implemented type must be `Send + Sync`, even with `Agile = false`. A
  UI-thread COM object therefore cannot hold a `Cell`, an `HWND` or a COM
  pointer directly; atomics, integers and a thread-asserting wrapper stand in.
- The macro expands to `::windows_core::` paths, so `windows-core` must be a
  direct dependency even in a crate that otherwise uses only `windows`.
- A panic inside a COM callback aborts the process with exit code 0xE06D7363.

## What this contradicts

In decision 0005:

1. **D3**, "each island's `SystemBackdrop` set to a `MicaBackdrop`": works only
   if set after `Content`; set before, the process dies. And it is not needed
   for the command band, where a see-through island over the frame's own
   backdrop is simpler and cannot mismatch.
2. **D3** names `DWMSBT_MAINWINDOW` without saying how far the frame extends.
   It must extend over the command band only. A frame with islands also cannot
   be `WS_CLIPCHILDREN`.
3. **D8** draws the runtime in `winappsdk\`. That needs `SetDllDirectoryW`,
   manifest file names with the subdirectory, and an answer to
   `Application.ResourceManagerRequested`; without the last, start-up fails.
4. **D4**, "Dark uses the `DarkMode_Explorer` theme class": that class alone
   leaves the header light. Two classes and header custom draw are needed, and
   the scroll bar is dark only while the system app mode is dark.
5. **D11, W2**: re-apply fails; the fallback is taken, and it must run in
   ascending order.
6. **D4, drag**: `IStream` for file contents must live off the UI thread.
7. **D6.4**: Alt needs forwarding from the list, with `SC_KEYMENU` swallowed;
   a lone Alt tap from the list still cannot show KeyTips.
8. **D6.2**: a whole-client island must answer `TakeFocusRequested` or Tab is
   trapped; focus on open must wait for `Loaded`.
9. **D10** calls the tier 2 runner `windows-2025-vs2026`. That is what
   `windows-latest` resolves to today; no change, noted for whoever pins it.

In `docs/research/windows.md`:

- §2.4, "A gnullvm-built WinUI app actually launching is [unknown]": **it
  launches**, given `+crt-static`.
- §6.2, manifest "pass `/MANIFEST:EMBED /MANIFESTINPUT:` to the linker
  (`-Wl,` prefixed for gnullvm)": fails when cross-building from Linux
  (`mt.exe`). Use a `.res`.
- §2.2 point 2 describes `OnLaunched` as the place reactor installs resources
  under `Application::Start`. Without `Start`, `OnLaunched` is still called,
  by `WindowsXamlManager::InitializeForCurrentThread`.
- §6.5, Wine: confirmed and made specific. Under Wine 11.0
  `DispatcherQueueController::CreateOnCurrentThread` never returns. Wine does
  accept the exe with the reg-free WinRT manifest embedded and runs the
  classic-chrome path (decision 0005's deferred item 2: settled, no separate
  manifest is needed for tier 1). Wine has no `SHCreateDataObject`
  (`E_NOTIMPL`) and no UIA tree walker.

Things the ruling listed as "from memory", now checked: modal loops dispatch
window messages (`WM_TIMER` ran inside `SHDoDragDrop`'s loop);
`HDF_SORTUP`/`HDF_SORTDOWN`; owner-data selection kept as ranges (consistent
with every timing above).

## Smaller facts worth keeping

- **XAML measures nothing before the content is loaded.** A band sized from
  `Measure` at creation was one pixel tall (run 4). Lay out again on the
  content's `Loaded` and `SizeChanged`.
- **Closing a `DesktopWindowXamlSource` that has focus re-enters the host's
  window procedure** (`WM_SETFOCUS`) before `Close` returns. Hold no `RefCell`
  borrow across it.
- A `CommandBar` puts its primary commands at the right edge unless its
  `HorizontalAlignment` is `Left`.
- `std::path::absolute`, not `canonicalize`, for paths handed to child
  processes: the latter yields `\\?\` paths.
- Windows PowerShell 5.1 started from PowerShell 7 inherits `PSModulePath` and
  loses the `Cert:` drive; start it with that variable removed.
- File Explorer hides known extensions: its UIA item for `sample-archive.zip`
  is named `sample-archive`.
- On the runner `SetForegroundWindow` from the driver succeeded every time; a
  click on the caption is the fallback and was never needed.

## Not done

- IME in the prompt (no IME on the runner).
- High contrast; a dark app on a light system.
- Real Mica (the runner appears to show its solid fallback).
- Windows 11 client SKUs and `windows-11-arm`.
- `ITaskbarList3`, jump lists, notifications, file pickers: not in D11's list.
- Leak diagnostics (`--cfg windows_cast_diagnostics`): the spikes leak event
  registrations on purpose.
