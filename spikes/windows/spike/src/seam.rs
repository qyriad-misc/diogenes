//! Spike W1, "the seam": one frame, a command island on top, the list-view in
//! the middle, a status island at the bottom, and everything decision 0005
//! D6.4 says must work across the boundary between Win32 and XAML:
//!
//! - Tab and Shift+Tab move through all three bands and wrap, with no trap;
//! - one `HACCEL` on the frame fires once wherever focus is, and stands aside
//!   for text-editing chords while a XAML text box has focus;
//! - Alt and access keys, with focus in the list and in an island;
//! - a live switch of the system app theme reaches both halves;
//! - a DPI change re-lays-out both halves.
//!
//! Flags select the alternatives the ruling left open:
//! `--accel-order=first` runs `TranslateAccelerator` before
//! `ContentPreTranslateMessage` (the ruling's loop does it after);
//! `--alt=forward` moves focus into the command island when Alt goes down
//! while the list has focus.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::Controls::{NM_KILLFOCUS, NM_SETFOCUS, NMHDR};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, GetKeyState, SetFocus, VK_A, VK_DELETE, VK_E, VK_F5, VK_F10, VK_MENU, VK_SHIFT, VK_TAB};
use windows::Win32::UI::WindowsAndMessaging::{
    ACCEL, CreateAcceleratorTableW, DestroyWindow, DispatchMessageW, FCONTROL, FVIRTKEY, GetMessageW, HACCEL, MSG, MoveWindow, PostQuitMessage, SW_SHOW,
    SWP_NOACTIVATE, SWP_NOZORDER, SetTimer, SetWindowPos, ShowWindow, TranslateAcceleratorW, TranslateMessage, WM_COMMAND, WM_DESTROY, WM_DPICHANGED,
    WM_KEYDOWN, WM_NOTIFY, WM_PAINT, WM_SETFOCUS, WM_SETTINGCHANGE, WM_SIZE, WM_SYSCOMMAND, WM_SYSKEYDOWN, WM_TIMER, WS_OVERLAPPEDWINDOW, SC_KEYMENU,
};
use windows_core::Interface;

use crate::frame::{self, FrameBackdrop, FrameOptions};
use crate::island::{Island, IslandBackdrop};
use crate::listview::{ListTheme, VirtualList};
use crate::runtime::{PriLookup, RuntimeLayout, WinuiRuntime};
use crate::winui::{
    Button, DesktopWindowXamlSource, DesktopWindowXamlSourceGotFocusEventArgs, DesktopWindowXamlSourceTakeFocusRequestedEventArgs, ElementTheme, FrameworkElement,
    IButtonBase, IContentControl, IControl, IDesktopWindowXamlSource, IDesktopWindowXamlSourceTakeFocusRequestedEventArgs, IFrameworkElement, IPasswordBox,
    IRoutedEventArgs, IStackPanel, ITextBox, IUIElement, IXamlSourceFocusNavigationRequest, Orientation, RoutedEventArgs, StackPanel, Symbol, TextBox, Thickness,
    UIElement, VerticalAlignment, XamlSourceFocusNavigationReason,
};
use crate::{arg_value, msgloop, say, ui_thread, xaml};

const ID_EXTRACT: u16 = 1;
const ID_REFRESH: u16 = 2;
const ID_SELECT_ALL: u16 = 3;
const ID_DELETE: u16 = 4;
const TIMER_THEME_REPORT: usize = 2;

/// The three bands, top to bottom: the Tab order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Band {
    Commands,
    List,
    Status,
}

struct SeamState {
    hwnd: Cell<HWND>,
    commands: RefCell<Option<Island>>,
    status: RefCell<Option<Island>>,
    list: RefCell<Option<Rc<VirtualList>>>,
    ready: Cell<bool>,
    extended_over: Cell<i32>,
    alt_forward: Cell<bool>,
}

impl std::fmt::Debug for SeamState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SeamState").field("hwnd", &self.hwnd.get()).finish_non_exhaustive()
    }
}

impl SeamState {
    fn list_hwnd(&self) -> HWND {
        self.list.borrow().as_ref().map(|list| list.hwnd).unwrap_or_default()
    }

    fn layout(&self) {
        let hwnd = self.hwnd.get();
        let (width, height) = frame::client_size(hwnd);
        let dpi = frame::dpi(hwnd);
        let band_height = |island: &RefCell<Option<Island>>| island.borrow().as_ref().and_then(|island| island.desired_height(width, dpi).ok()).unwrap_or(0).max(1);
        let (top, bottom) = (band_height(&self.commands), band_height(&self.status));
        if let Some(island) = &*self.commands.borrow() {
            island.move_and_resize(0, 0, width, top);
        }
        if let Some(island) = &*self.status.borrow() {
            island.move_and_resize(0, height - bottom, width, bottom);
        }
        _ = unsafe { MoveWindow(self.list_hwnd(), 0, top, width, (height - top - bottom).max(0), true) };
        if self.extended_over.replace(top) != top {
            frame::extend_backdrop_over_top(hwnd, top);
        }
    }

    /// Which band has keyboard focus, as Win32 and the islands report it.
    fn focused_band(&self) -> Option<Band> {
        if unsafe { GetFocus() } == self.list_hwnd() {
            return Some(Band::List);
        }
        if self.commands.borrow().as_ref().is_some_and(Island::has_focus) {
            return Some(Band::Commands);
        }
        if self.status.borrow().as_ref().is_some_and(Island::has_focus) {
            return Some(Band::Status);
        }
        None
    }

    /// Whether the focused XAML element edits text (decision 0005 D5's
    /// `yields_to_text_input` is about exactly this).
    fn text_input_has_focus(&self) -> bool {
        for island in [&self.commands, &self.status] {
            let island = island.borrow();
            let Some(island) = island.as_ref().filter(|island| island.has_focus()) else {
                continue;
            };
            let Ok(root) = island.content().cast::<IUIElement>().and_then(|element| element.XamlRoot()) else {
                continue;
            };
            if let Ok(focused) = crate::winui::FocusManager::GetFocusedElementWithRoot(&root) {
                return focused.cast::<ITextBox>().is_ok() || focused.cast::<IPasswordBox>().is_ok();
            }
        }
        false
    }

    /// Moves keyboard focus into `band`, entering an island at its first tab
    /// stop when travelling forward and at its last when travelling backward.
    fn focus_band(&self, band: Band, forward: bool) {
        let reason = if forward { XamlSourceFocusNavigationReason::First } else { XamlSourceFocusNavigationReason::Last };
        let moved = match band {
            Band::List => unsafe { SetFocus(Some(self.list_hwnd())) }.map(|_| true).map_err(|error| error.to_string()),
            Band::Commands => self.commands.borrow().as_ref().map_or(Ok(false), |island| island.navigate_focus(reason).map_err(|error| error.to_string())),
            Band::Status => self.status.borrow().as_ref().map_or(Ok(false), |island| island.navigate_focus(reason).map_err(|error| error.to_string())),
        };
        say!("SEAM focus -> {band:?} ({}) -> {moved:?}", if forward { "forward" } else { "backward" });
    }

    fn next_band(band: Band, forward: bool) -> Band {
        match (band, forward) {
            (Band::Commands, true) | (Band::Status, false) => Band::List,
            (Band::List, true) | (Band::Commands, false) => Band::Status,
            (Band::Status, true) | (Band::List, false) => Band::Commands,
        }
    }

    fn report_themes(&self, why: &str) {
        let system_dark = frame::system_apps_are_dark();
        let theme = |island: &RefCell<Option<Island>>| island.borrow().as_ref().map_or("?", |island| xaml::theme_name(island.content()));
        say!("THEME {why}: system apps dark = {system_dark}; commands island ActualTheme = {}; status island ActualTheme = {}", theme(&self.commands), theme(&self.status));
    }
}

/// The island's side of the seam: leaving by Tab, and reporting what has focus.
fn wire_island(state: &Rc<SeamState>, island: &Island, band: Band) -> windows_core::Result<()> {
    let api: &IDesktopWindowXamlSource = &island.source;
    let take_state = Rc::downgrade(state);
    xaml::keep(api.TakeFocusRequested(ui_thread::handler::<DesktopWindowXamlSource, DesktopWindowXamlSourceTakeFocusRequestedEventArgs, _>(move |_, args| {
        let Some(state) = take_state.upgrade() else { return };
        let reason = args.ok().and_then(|args| args.cast::<IDesktopWindowXamlSourceTakeFocusRequestedEventArgs>()).and_then(|args| args.Request()).and_then(|request| request.cast::<IXamlSourceFocusNavigationRequest>()).and_then(|request| request.Reason());
        // Reason First: focus ran off the island's end going forward. Last: off its start, going backward.
        let forward = !matches!(reason, Ok(XamlSourceFocusNavigationReason::Last));
        say!("SEAM TakeFocusRequested from {band:?}: reason {:?}", reason.map(|reason| reason.0));
        state.focus_band(SeamState::next_band(band, forward), forward);
    })))?;
    xaml::keep(api.GotFocus(ui_thread::handler::<DesktopWindowXamlSource, DesktopWindowXamlSourceGotFocusEventArgs, _>(move |_, _| {
        say!("FOCUS island {band:?} (DesktopWindowXamlSource.GotFocus)");
    })))?;
    // GotFocus bubbles: one handler on the root names every element that takes focus.
    xaml::keep(island.content().cast::<IUIElement>()?.GotFocus(ui_thread::handler::<windows_core::IInspectable, RoutedEventArgs, _>(move |_, args| {
        let source = args.ok().and_then(|args| args.cast::<IRoutedEventArgs>()).and_then(|args| args.OriginalSource());
        say!("FOCUS xaml {band:?}: {}", source.map(|source| xaml::describe(&source)).unwrap_or_else(|_| "?".to_owned()));
    })))?;
    xaml::keep(island.content().cast::<IFrameworkElement>()?.ActualThemeChanged(ui_thread::handler::<FrameworkElement, windows_core::IInspectable, _>(move |sender, _| {
        say!("THEME xaml {band:?}: ActualThemeChanged -> {}", sender.ok().map_or("?", |sender| xaml::theme_name(sender)));
    })))?;
    Ok(())
}

fn horizontal_panel() -> windows_core::Result<StackPanel> {
    let panel = StackPanel::new()?;
    panel.cast::<IStackPanel>()?.SetOrientation(Orientation::Horizontal)?;
    panel.cast::<IStackPanel>()?.SetSpacing(8.0)?;
    Ok(panel)
}

fn build_commands() -> windows_core::Result<UIElement> {
    let panel = horizontal_panel()?;
    let extract = xaml::app_bar_button("Extract", Symbol::OpenFile, "extract", Some("E"), || say!("CLICK extract"))?;
    let add = xaml::app_bar_button("Add", Symbol::Add, "add", Some("A"), || say!("CLICK add"))?;
    let delete = xaml::app_bar_button("Delete", Symbol::Delete, "delete", Some("D"), || say!("CLICK delete"))?;
    xaml::add_child(&panel, &xaml::command_bar(&[extract, add, delete])?)?;
    let filter = TextBox::new()?;
    filter.cast::<ITextBox>()?.SetPlaceholderText("Filter")?;
    filter.cast::<IFrameworkElement>()?.SetWidth(180.0)?;
    filter.cast::<IFrameworkElement>()?.SetVerticalAlignment(VerticalAlignment::Center)?;
    filter.cast::<IUIElement>()?.SetAccessKey("F")?;
    xaml::set_automation_id(&filter, "filter")?;
    xaml::add_child(&panel, &filter)?;
    xaml::set_automation_id(&panel, "commands-root")?;
    panel.cast()
}

fn build_status() -> windows_core::Result<UIElement> {
    let panel = horizontal_panel()?;
    panel.cast::<IStackPanel>()?.SetPadding(Thickness { left: 12.0, top: 4.0, right: 12.0, bottom: 4.0 })?;
    let text = xaml::text_block("1,000,000 items")?;
    text.cast::<IFrameworkElement>()?.SetVerticalAlignment(VerticalAlignment::Center)?;
    xaml::set_automation_id(&text, "status-text")?;
    xaml::add_child(&panel, &text)?;
    let details = Button::new()?;
    details.cast::<IContentControl>()?.SetContent(&windows_core::IInspectable::from(xaml::text_block("Details")?))?;
    details.cast::<IControl>()?.SetPadding(Thickness { left: 8.0, top: 2.0, right: 8.0, bottom: 2.0 })?;
    xaml::set_automation_id(&details, "details")?;
    xaml::keep(details.cast::<IButtonBase>()?.Click(ui_thread::routed(|| say!("CLICK details"))))?;
    xaml::add_child(&panel, &details)?;
    xaml::set_automation_id(&panel, "status-root")?;
    panel.cast()
}

pub fn run() -> i32 {
    crate::crash::install();
    say!("w1-seam: main reached {:.0} ms after process creation", msgloop::ms_since_process_creation());
    let accelerators_first = arg_value("accel-order").as_deref() == Some("first");
    let alt_forward = arg_value("alt").as_deref() == Some("forward");
    say!("w1-seam: accelerators {} ContentPreTranslateMessage; Alt from the list is {}", if accelerators_first { "BEFORE" } else { "AFTER" }, if alt_forward { "forwarded into the command island" } else { "left alone" });
    _ = unsafe { OleInitialize(None) };
    let runtime = match WinuiRuntime::start(RuntimeLayout::BesideExe, PriLookup::Default) {
        Ok(runtime) => runtime,
        Err(problem) => {
            say!("FATAL {problem}");
            return 3;
        }
    };

    let state = Rc::new(SeamState {
        hwnd: Cell::new(HWND::default()),
        commands: RefCell::new(None),
        status: RefCell::new(None),
        list: RefCell::new(None),
        ready: Cell::new(false),
        extended_over: Cell::new(-1),
        alt_forward: Cell::new(alt_forward),
    });
    let proc_state = state.clone();
    let hwnd = frame::create_frame(
        FrameOptions {
            title: "Diogenes spike W1 (w1-seam)",
            owner: None,
            style: WS_OVERLAPPEDWINDOW,
            ex_style: Default::default(),
            size: Some((900, 600)),
            position: Some((40, 40)),
            backdrop: FrameBackdrop::Mica,
        },
        Rc::new(move |hwnd, message, wparam: WPARAM, lparam: LPARAM| -> Option<LRESULT> {
            let state = &proc_state;
            match message {
                WM_SIZE | crate::island::WM_APP_ISLAND_CONTENT_CHANGED => {
                    state.layout();
                    Some(LRESULT(0))
                }
                // With no menu bar, Alt alone (SC_KEYMENU, lParam 0) would put
                // the frame into the system's menu mode. When Alt is being
                // forwarded to the command island, that must not happen.
                WM_SYSCOMMAND if state.alt_forward.get() && wparam.0 & 0xFFF0 == SC_KEYMENU as usize && lparam.0 == 0 => {
                    say!("SEAM swallowed SC_KEYMENU (Alt alone) on the frame");
                    Some(LRESULT(0))
                }
                WM_NOTIFY => {
                    let header = unsafe { &*(lparam.0 as *const NMHDR) };
                    if header.hwndFrom == state.list_hwnd() && header.code == NM_SETFOCUS {
                        say!("FOCUS list (NM_SETFOCUS)");
                    } else if header.hwndFrom == state.list_hwnd() && header.code == NM_KILLFOCUS {
                        say!("FOCUS list lost (NM_KILLFOCUS)");
                    }
                    state.list.borrow().as_ref().and_then(|list| list.on_notify(lparam))
                }
                WM_SETFOCUS => {
                    _ = unsafe { SetFocus(Some(state.list_hwnd())) };
                    Some(LRESULT(0))
                }
                WM_COMMAND => {
                    let name = match (wparam.0 & 0xFFFF) as u16 {
                        ID_EXTRACT => "extract",
                        ID_REFRESH => "refresh",
                        ID_SELECT_ALL => "select-all",
                        ID_DELETE => "delete",
                        _ => return None,
                    };
                    say!("ACCEL {name} (focus in {:?})", state.focused_band());
                    Some(LRESULT(0))
                }
                WM_PAINT => {
                    if !state.ready.replace(true) {
                        say!("READY cold-start: {:.0} ms since process creation", msgloop::ms_since_process_creation());
                        state.report_themes("at start");
                    }
                    None
                }
                WM_SETTINGCHANGE => {
                    let what = if lparam.0 != 0 { unsafe { windows::core::PCWSTR(lparam.0 as *const u16).to_string() }.unwrap_or_default() } else { String::new() };
                    if what == "ImmersiveColorSet" {
                        let dark = frame::system_apps_are_dark();
                        say!("THEME WM_SETTINGCHANGE(ImmersiveColorSet): system apps dark = {dark}");
                        frame::apply_frame_theme(hwnd, dark);
                        if let Some(list) = &*state.list.borrow() {
                            list.apply_theme(if dark { ListTheme::DarkClass("DarkMode_Explorer") } else { ListTheme::Light });
                        }
                        // Give XAML a moment to follow by itself before reporting what it did.
                        unsafe { SetTimer(Some(hwnd), TIMER_THEME_REPORT, 700, None) };
                    }
                    None
                }
                WM_TIMER if wparam.0 == TIMER_THEME_REPORT => {
                    _ = unsafe { windows::Win32::UI::WindowsAndMessaging::KillTimer(Some(hwnd), TIMER_THEME_REPORT) };
                    state.report_themes("700 ms after the change, XAML left to itself");
                    let wanted = if frame::system_apps_are_dark() { ElementTheme::Dark } else { ElementTheme::Light };
                    for island in [&state.commands, &state.status] {
                        if let Some(island) = &*island.borrow() {
                            let followed = island.content().cast::<IFrameworkElement>().and_then(|element| element.ActualTheme()) == Ok(wanted);
                            if !followed {
                                let forced = island.content().cast::<IFrameworkElement>().and_then(|element| element.SetRequestedTheme(wanted));
                                say!("THEME island did not follow; RequestedTheme set by hand -> {forced:?}");
                            }
                        }
                    }
                    state.report_themes("after any forcing");
                    Some(LRESULT(0))
                }
                WM_DPICHANGED => {
                    let suggested = unsafe { &*(lparam.0 as *const RECT) };
                    say!("DPI WM_DPICHANGED: new dpi {}, suggested rect {}x{} at ({},{})", wparam.0 & 0xFFFF, suggested.right - suggested.left, suggested.bottom - suggested.top, suggested.left, suggested.top);
                    _ = unsafe { SetWindowPos(hwnd, None, suggested.left, suggested.top, suggested.right - suggested.left, suggested.bottom - suggested.top, SWP_NOZORDER | SWP_NOACTIVATE) };
                    state.extended_over.set(-1);
                    state.layout();
                    Some(LRESULT(0))
                }
                WM_DESTROY => {
                    for island in [&state.commands, &state.status] {
                        // Taken out first: Close re-enters this procedure with WM_SETFOCUS.
                        let island = island.borrow_mut().take();
                        if let Some(island) = island {
                            island.close();
                        }
                    }
                    unsafe { PostQuitMessage(0) };
                    Some(LRESULT(0))
                }
                _ => None,
            }
        }),
    );
    let hwnd = match hwnd {
        Ok(hwnd) => hwnd,
        Err(error) => {
            say!("FATAL could not create the frame: {error:?}");
            return 4;
        }
    };
    state.hwnd.set(hwnd);

    let built = (|| -> windows_core::Result<()> {
        let commands = Island::new(hwnd, &build_commands()?, IslandBackdrop::ShowParent)?;
        wire_island(&state, &commands, Band::Commands)?;
        *state.commands.borrow_mut() = Some(commands);
        // The status band is not on the frame's Mica; give it the island's own.
        let status = Island::new(hwnd, &build_status()?, IslandBackdrop::OwnMica)?;
        wire_island(&state, &status, Band::Status)?;
        *state.status.borrow_mut() = Some(status);
        Ok(())
    })();
    if let Err(error) = built {
        say!("FATAL island creation failed: {error:?}");
        return 5;
    }
    match VirtualList::create(hwnd, 100, 1_000_000, frame::dpi(hwnd)) {
        Ok(list) => *state.list.borrow_mut() = Some(list),
        Err(error) => {
            say!("FATAL list-view creation failed: {error:?}");
            return 6;
        }
    }
    state.layout();
    _ = unsafe { ShowWindow(hwnd, SW_SHOW) };

    // Decision 0005 D6.4: every accelerator lives in one HACCEL built from the plan.
    let accelerators = [
        ACCEL { fVirt: FVIRTKEY | FCONTROL, key: VK_E.0, cmd: ID_EXTRACT },
        ACCEL { fVirt: FVIRTKEY, key: VK_F5.0, cmd: ID_REFRESH },
        ACCEL { fVirt: FVIRTKEY | FCONTROL, key: VK_A.0, cmd: ID_SELECT_ALL },
        ACCEL { fVirt: FVIRTKEY, key: VK_DELETE.0, cmd: ID_DELETE },
    ];
    let table: HACCEL = unsafe { CreateAcceleratorTableW(&accelerators) }.unwrap_or_default();
    // Ctrl+A and Delete also mean something to a text box: `yields_to_text_input`.
    let yields = |message: &MSG| message.message == WM_KEYDOWN && (message.wParam.0 == VK_A.0 as usize || message.wParam.0 == VK_DELETE.0 as usize);
    let translate_accelerator = |message: &MSG| -> bool {
        if yields(message) && state.text_input_has_focus() {
            say!("ACCEL abstains for vk {:#04x}: a XAML text input has focus", message.wParam.0);
            return false;
        }
        unsafe { TranslateAcceleratorW(hwnd, table, message) != 0 }
    };

    // The loop of decision 0005 D2, with the two orders selectable and the
    // Win32 half of Tab navigation: the list never sees Tab.
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        let in_list = message.hwnd == state.list_hwnd();
        if in_list && message.message == WM_KEYDOWN && message.wParam.0 == VK_TAB.0 as usize {
            let forward = unsafe { GetKeyState(VK_SHIFT.0 as i32) } >= 0;
            state.focus_band(SeamState::next_band(Band::List, forward), forward);
            continue;
        }
        // F10 arrives as WM_SYSKEYDOWN, not WM_KEYDOWN (run 51762847987 found out).
        if in_list && message.message == WM_SYSKEYDOWN && message.wParam.0 == VK_F10.0 as usize {
            // The ruling's stated fallback: F10 moves focus into the command island.
            state.focus_band(Band::Commands, true);
            continue;
        }
        if alt_forward && in_list && message.message == WM_SYSKEYDOWN && message.wParam.0 == VK_MENU.0 as usize {
            say!("SEAM Alt went down in the list; moving focus into the command island first");
            state.focus_band(Band::Commands, true);
        }
        if accelerators_first && translate_accelerator(&message) {
            continue;
        }
        if runtime.pretranslate(&message) {
            continue;
        }
        if !accelerators_first && translate_accelerator(&message) {
            continue;
        }
        unsafe {
            _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    runtime.shut_down();
    say!("EXIT {}", message.wParam.0);
    _ = unsafe { DestroyWindow(hwnd) };
    message.wParam.0 as i32
}
