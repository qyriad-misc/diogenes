//! Spike W0, "hello": one frame, one island holding a `CommandBar` with a
//! button, and the virtual list-view with a million synthetic rows.
//!
//! The question (decision 0005 D11): does a Rust Win32 host get WinUI content
//! on screen and into the UI Automation tree through `DesktopWindowXamlSource`
//! **without** `Application::Start`, with the runtime staged beside the exe?

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateMenu, CreatePopupMenu, DestroyWindow, KillTimer, MB_ICONERROR, MB_OK, MF_POPUP, MF_STRING, MessageBoxW, MoveWindow, PostQuitMessage, SW_SHOW,
    SetMenu, SetTimer, ShowWindow, WM_COMMAND, WM_DESTROY, WM_NOTIFY, WM_PAINT, WM_SETFOCUS, WM_SIZE, WM_TIMER, WS_OVERLAPPEDWINDOW,
};
use windows::core::{PCWSTR, w};
use windows_core::Interface;

use crate::frame::{self, FrameBackdrop, FrameOptions};
use crate::island::{Island, IslandBackdrop};
use crate::listview::VirtualList;
use crate::msgloop;
use crate::runtime::{PriLookup, RuntimeLayout, WinuiRuntime};
use crate::winui::{IFrameworkElement, Symbol, UIElement};
use crate::{arg_flag, arg_value, say, ui_thread, wide, xaml};

/// Who draws commands (decision 0005 D3). `Classic` never touches the runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelloChrome {
    Islands,
    Classic,
}

#[derive(Debug, Clone, Copy)]
pub struct HelloOptions {
    pub layout: RuntimeLayout,
    pub title: &'static str,
}

const LIST_ID: u16 = 100;
const TIMER_MEMORY: usize = 1;
const CLASSIC_EXTRACT: usize = 40001;

#[derive(Debug, Default)]
struct HelloState {
    island: RefCell<Option<Island>>,
    list: RefCell<Option<Rc<VirtualList>>>,
    painted: Cell<bool>,
    island_loaded: Cell<bool>,
    ready_logged: Cell<bool>,
    /// Whether the frame has the system backdrop, and how far down it is extended.
    frame_mica: Cell<bool>,
    extended_over: Cell<i32>,
}

impl HelloState {
    fn layout(&self, hwnd: HWND) {
        let (width, height) = frame::client_size(hwnd);
        let mut top = 0;
        if let Some(island) = &*self.island.borrow() {
            let band = island.desired_height(width, frame::dpi(hwnd)).unwrap_or(frame::scaled(hwnd, 48)).max(1);
            island.move_and_resize(0, 0, width, band);
            top = band;
            if self.frame_mica.get() && self.extended_over.replace(band) != band {
                frame::extend_backdrop_over_top(hwnd, band);
            }
        }
        if let Some(list) = &*self.list.borrow() {
            _ = unsafe { MoveWindow(list.hwnd, 0, top, width, (height - top).max(0), true) };
        }
    }

    /// "Ready" is the first moment a user could see the whole window: our
    /// frame has painted and (with islands) the XAML content has loaded.
    fn maybe_ready(&self, hwnd: HWND, chrome: HelloChrome) {
        if self.ready_logged.get() || !self.painted.get() || (chrome == HelloChrome::Islands && !self.island_loaded.get()) {
            return;
        }
        self.ready_logged.set(true);
        say!("READY cold-start: {:.0} ms since process creation", msgloop::ms_since_process_creation());
        unsafe { SetTimer(Some(hwnd), TIMER_MEMORY, 2000, None) };
    }
}

pub fn run(options: HelloOptions) -> i32 {
    crate::crash::install();
    say!("{}: main reached {:.0} ms after process creation", options.title, msgloop::ms_since_process_creation());
    let chrome = match arg_value("windows-chrome").as_deref() {
        None | Some("islands") => HelloChrome::Islands,
        Some("classic") => HelloChrome::Classic,
        Some(other) => {
            say!("unknown --windows-chrome={other}; expected islands or classic");
            return 2;
        }
    };
    let rows: usize = arg_value("rows").and_then(|rows| rows.parse().ok()).unwrap_or(1_000_000);

    // Decision 0005 D2 step 1: STA through OLE, because drag and drop needs OLE.
    let ole = unsafe { OleInitialize(None) };
    say!("OleInitialize -> {ole:?}");

    let runtime = match chrome {
        HelloChrome::Classic => {
            say!("chrome: classic (HMENU); the Windows App Runtime is not loaded");
            None
        }
        HelloChrome::Islands => match WinuiRuntime::start(options.layout, if arg_value("pri").as_deref() == Some("custom") { PriLookup::PointedAtRuntimeDir } else { PriLookup::Default }) {
            Ok(runtime) => Some(runtime),
            Err(problem) => {
                say!("FATAL {problem}");
                say!("FATAL-DEBUG {problem:?}");
                if !arg_flag("no-dialog") {
                    let text = wide(&format!("{problem}\n\nReinstall, or run with --windows-chrome=classic."));
                    unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), w!("Diogenes spike"), MB_OK | MB_ICONERROR) };
                }
                return 3;
            }
        },
    };

    let state = Rc::new(HelloState::default());
    let frame_mica = chrome == HelloChrome::Islands && arg_value("frame-backdrop").as_deref() != Some("opaque");
    state.frame_mica.set(frame_mica);
    let proc_state = state.clone();
    let hwnd = frame::create_frame(
        FrameOptions {
            title: options.title,
            owner: None,
            // Not WS_CLIPCHILDREN: an island with no backdrop of its own is
            // see-through, so the frame has to paint what is under it.
            style: WS_OVERLAPPEDWINDOW,
            ex_style: Default::default(),
            size: Some((900, 600)),
            position: Some((40, 40)),
            backdrop: if frame_mica { FrameBackdrop::Mica } else { FrameBackdrop::Opaque },
        },
        Rc::new(move |hwnd, message, wparam: WPARAM, lparam: LPARAM| -> Option<LRESULT> {
            let state = &proc_state;
            match message {
                WM_SIZE => {
                    state.layout(hwnd);
                    Some(LRESULT(0))
                }
                crate::island::WM_APP_ISLAND_CONTENT_CHANGED => {
                    state.layout(hwnd);
                    Some(LRESULT(0))
                }
                WM_NOTIFY => state.list.borrow().as_ref().and_then(|list| list.on_notify(lparam)),
                WM_SETFOCUS => {
                    // The frame itself never keeps focus; the collection is the default band.
                    if let Some(list) = &*state.list.borrow() {
                        _ = unsafe { SetFocus(Some(list.hwnd)) };
                    }
                    Some(LRESULT(0))
                }
                WM_PAINT => {
                    state.painted.set(true);
                    state.maybe_ready(hwnd, chrome);
                    None
                }
                WM_TIMER if wparam.0 == TIMER_MEMORY => {
                    _ = unsafe { KillTimer(Some(hwnd), TIMER_MEMORY) };
                    if let Some(memory) = msgloop::memory_use() {
                        say!(
                            "MEMORY working-set {:.1} MiB, peak {:.1} MiB, private {:.1} MiB",
                            msgloop::mib(memory.working_set),
                            msgloop::mib(memory.peak_working_set),
                            msgloop::mib(memory.private_bytes)
                        );
                    }
                    if let Some(list) = &*state.list.borrow() {
                        say!("list: {} LVN_GETDISPINFO cells answered so far for {} rows", list.take_dispinfo_count(), list.rows());
                    }
                    Some(LRESULT(0))
                }
                WM_COMMAND if wparam.0 & 0xFFFF == CLASSIC_EXTRACT => {
                    say!("CLICK extract (classic menu)");
                    Some(LRESULT(0))
                }
                WM_DESTROY => {
                    // Islands close before the XAML manager does.
                    // Taken out first: closing an island that has focus sends
                    // WM_SETFOCUS to this frame while Close is still running.
                    let island = state.island.borrow_mut().take();
                    if let Some(island) = island {
                        island.close();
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
    say!("frame: created {hwnd:?}, dpi {}", frame::dpi(hwnd));

    match chrome {
        HelloChrome::Islands => {
            let island_mica = match arg_value("island-backdrop").as_deref() {
                None | Some("none") => IslandBackdrop::ShowParent,
                Some("mica") => IslandBackdrop::OwnMica,
                Some("mica-before-content") => IslandBackdrop::OwnMicaBeforeContent,
                Some(other) => {
                    say!("unknown --island-backdrop={other}");
                    return 2;
                }
            };
            let island = (|| -> windows_core::Result<Island> {
                if arg_value("island-content").as_deref() == Some("text") {
                    // The least XAML there is, to tell "islands do not work" from "this control does not".
                    let text = xaml::text_block("Hello from a WinUI island")?;
                    xaml::set_automation_id(&text, "hello-text")?;
                    state.island_loaded.set(true);
                    return Island::new(hwnd, &text.cast::<UIElement>()?, island_mica);
                }
                say!("island: building AppBarButtons");
                let extract = xaml::app_bar_button("Extract", Symbol::OpenFile, "extract", Some("E"), || say!("CLICK extract"))?;
                let add = xaml::app_bar_button("Add", Symbol::Add, "add", Some("A"), || say!("CLICK add"))?;
                say!("island: building CommandBar");
                let bar = xaml::command_bar(&[extract, add])?;
                say!("island: CommandBar built");
                let loaded_state = state.clone();
                xaml::keep(bar.cast::<IFrameworkElement>()?.Loaded(ui_thread::routed(move || {
                    say!("island: CommandBar Loaded");
                    loaded_state.island_loaded.set(true);
                    loaded_state.layout(hwnd);
                    loaded_state.maybe_ready(hwnd, HelloChrome::Islands);
                })))?;
                Island::new(hwnd, &bar.cast::<UIElement>()?, island_mica)
            })();
            match island {
                Ok(island) => *state.island.borrow_mut() = Some(island),
                Err(error) => {
                    say!("FATAL island creation failed: {error:?}");
                    return 5;
                }
            }
        }
        HelloChrome::Classic => unsafe {
            // Stand-in for the plan's classic_menu_bar: enough to show the path exists.
            let (bar, file) = (CreateMenu().unwrap(), CreatePopupMenu().unwrap());
            _ = AppendMenuW(file, MF_STRING, CLASSIC_EXTRACT, w!("&Extract\tCtrl+E"));
            _ = AppendMenuW(bar, MF_POPUP, file.0 as usize, w!("&File"));
            _ = SetMenu(hwnd, Some(bar));
        },
    }

    match VirtualList::create(hwnd, LIST_ID, rows, frame::dpi(hwnd)) {
        Ok(list) => *state.list.borrow_mut() = Some(list),
        Err(error) => {
            say!("FATAL list-view creation failed: {error:?}");
            return 6;
        }
    }
    state.layout(hwnd);
    _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
    say!("frame: shown; OnLaunched ran: {}", WinuiRuntime::on_launched_ran());

    let code = msgloop::run(runtime.as_ref(), |_| false);
    if let Some(runtime) = runtime {
        runtime.shut_down();
    }
    say!("EXIT {code}");
    _ = unsafe { DestroyWindow(hwnd) };
    code
}
