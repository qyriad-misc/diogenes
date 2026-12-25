//! Spike W4: a prompt as decision 0005 D6.2 rules it. Not a `ContentDialog`
//! and not a `TaskDialog`: a second frame, owned by the document frame, whose
//! whole client area is one island composed from stock controls, with the
//! owner disabled while it is open.
//!
//! The questions: is it modal, does focus land in the `PasswordBox` when it
//! opens, do Enter and Esc work, and does typing reach the box.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::Controls::{LVN_ITEMCHANGED, NMHDR, NMLISTVIEW};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, IsWindowEnabled, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, GetForegroundWindow, GetWindowRect, MoveWindow, PostMessageW, PostQuitMessage, SW_SHOW, SetForegroundWindow, ShowWindow, WM_ACTIVATE,
    WM_APP, WM_CLOSE, WM_DESTROY, WM_NOTIFY, WM_PAINT, WM_SETFOCUS, WM_SIZE, WS_CAPTION, WS_EX_DLGMODALFRAME, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_SYSMENU,
};
use windows_core::Interface;

use crate::frame::{self, FrameBackdrop, FrameOptions};
use crate::island::{Island, IslandBackdrop};
use crate::listview::VirtualList;
use crate::runtime::{PriLookup, RuntimeLayout, WinuiRuntime};
use crate::winui::{
    Button, FocusState, HorizontalAlignment, IButtonBase, IContentControl, IFrameworkElement, IKeyRoutedEventArgs, IPasswordBox, IStackPanel, ITextBlock,
    IUIElement, KeyRoutedEventArgs, Orientation, PasswordBox, RoutedEventArgs, StackPanel, TextWrapping, Thickness, UIElement, XamlReader,
    XamlSourceFocusNavigationReason,
};
use crate::{arg_value, msgloop, say, ui_thread, xaml};

/// Posted by the driver to the document frame: open the prompt.
pub const WM_APP_OPEN_PROMPT: u32 = WM_APP + 3;
/// Posted by the prompt's XAML handlers to its own frame: `wParam` 1 accepts, 0 cancels.
const WM_APP_PROMPT_ANSWER: u32 = WM_APP + 4;

/// How focus is put into the prompt when it opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpenFocus {
    /// `DesktopWindowXamlSource.NavigateFocus(First)` after the island loads: the seam's own entry.
    Navigate,
    /// `PasswordBox.Focus(FocusState.Programmatic)` after the island loads.
    ElementFocus,
}

struct PromptState {
    owner: HWND,
    list: Rc<VirtualList>,
    prompt_hwnd: Cell<HWND>,
    island: RefCell<Option<Island>>,
    password: RefCell<Option<PasswordBox>>,
    open_focus: OpenFocus,
    ready: Cell<bool>,
}

impl std::fmt::Debug for PromptState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PromptState").field("owner", &self.owner).field("prompt", &self.prompt_hwnd.get()).finish_non_exhaustive()
    }
}

/// The prompt's content: title, body, password box, right-aligned Cancel and
/// OK. The OK button comes from `XamlReader::Load` so that it can name the
/// accent style as a `{StaticResource}`: the one thing here code cannot say
/// without boxing a resource key by hand, and a check that markup loaded at
/// run time resolves the application's merged Fluent resources.
fn build_prompt(frame: HWND) -> windows_core::Result<(UIElement, PasswordBox)> {
    let root = StackPanel::new()?;
    root.cast::<IStackPanel>()?.SetSpacing(12.0)?;
    root.cast::<IStackPanel>()?.SetPadding(Thickness { left: 24.0, top: 20.0, right: 24.0, bottom: 20.0 })?;
    xaml::set_automation_id(&root, "prompt-root")?;

    let title = xaml::text_block("Password required")?;
    title.cast::<ITextBlock>()?.SetFontSize(20.0)?;
    xaml::add_child(&root, &title)?;
    let body = xaml::text_block("“backup-2026.7z” is encrypted. Enter its password to list its contents.")?;
    body.cast::<ITextBlock>()?.SetTextWrapping(TextWrapping::Wrap)?;
    xaml::add_child(&root, &body)?;

    let password = PasswordBox::new()?;
    password.cast::<IPasswordBox>()?.SetPlaceholderText("Password")?;
    xaml::set_automation_id(&password, "password")?;
    let changed = password.clone();
    xaml::keep(password.cast::<IPasswordBox>()?.PasswordChanged(ui_thread::handler::<windows_core::IInspectable, RoutedEventArgs, _>(move |_, _| {
        let text = changed.cast::<IPasswordBox>().and_then(|password| password.Password()).unwrap_or_default();
        // The test string is not a secret; logging it is how the driver checks what arrived.
        say!("PASSWORD changed: len {} value {text:?}", text.chars().count());
    })))?;
    xaml::add_child(&root, &password)?;

    let buttons = StackPanel::new()?;
    buttons.cast::<IStackPanel>()?.SetOrientation(Orientation::Horizontal)?;
    buttons.cast::<IStackPanel>()?.SetSpacing(8.0)?;
    buttons.cast::<IFrameworkElement>()?.SetHorizontalAlignment(HorizontalAlignment::Right)?;
    let answer = move |accepted: bool| {
        _ = unsafe { PostMessageW(Some(frame), WM_APP_PROMPT_ANSWER, WPARAM(accepted as usize), LPARAM(0)) };
    };
    let cancel = Button::new()?;
    cancel.cast::<IContentControl>()?.SetContent(&windows_core::IInspectable::from(xaml::text_block("Cancel")?))?;
    cancel.cast::<IFrameworkElement>()?.SetMinWidth(96.0)?;
    xaml::set_automation_id(&cancel, "cancel")?;
    xaml::keep(cancel.cast::<IButtonBase>()?.Click(ui_thread::routed(move || answer(false))))?;
    let ok: Button = XamlReader::Load(
        r#"<Button xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" Content="OK" MinWidth="96" Style="{StaticResource AccentButtonStyle}"/>"#,
    )?
    .cast()?;
    say!("prompt: XamlReader::Load produced the accent OK button");
    xaml::set_automation_id(&ok, "ok")?;
    xaml::keep(ok.cast::<IButtonBase>()?.Click(ui_thread::routed(move || answer(true))))?;
    // Windows order: the affirmative button first, Cancel last.
    xaml::add_child(&buttons, &ok)?;
    xaml::add_child(&buttons, &cancel)?;
    xaml::add_child(&root, &buttons)?;

    // Enter accepts and Esc cancels wherever focus is inside the prompt.
    xaml::keep(root.cast::<IUIElement>()?.KeyDown(ui_thread::handler::<windows_core::IInspectable, KeyRoutedEventArgs, _>(move |_, args| {
        let Ok(args) = args.ok().and_then(|args| args.cast::<IKeyRoutedEventArgs>()) else { return };
        match args.Key().map(|key| key.0) {
            Ok(13) => {
                say!("prompt: Enter in XAML KeyDown");
                _ = args.SetHandled(true);
                answer(true);
            }
            Ok(27) => {
                say!("prompt: Escape in XAML KeyDown");
                _ = args.SetHandled(true);
                answer(false);
            }
            _ => {}
        }
    })))?;
    xaml::keep(root.cast::<IUIElement>()?.GotFocus(ui_thread::handler::<windows_core::IInspectable, RoutedEventArgs, _>(move |_, args| {
        let source = args.ok().and_then(|args| args.cast::<crate::winui::IRoutedEventArgs>()).and_then(|args| args.OriginalSource());
        say!("FOCUS xaml prompt: {}", source.map(|source| xaml::describe(&source)).unwrap_or_else(|_| "?".to_owned()));
    })))?;
    Ok((root.cast()?, password))
}

fn open_prompt(state: &Rc<PromptState>) {
    if !state.prompt_hwnd.get().is_invalid() {
        say!("prompt: already open");
        return;
    }
    let mut owner_rect = RECT::default();
    _ = unsafe { GetWindowRect(state.owner, &mut owner_rect) };
    let (width, height) = (frame::scaled(state.owner, 440), frame::scaled(state.owner, 250));
    let proc_state = state.clone();
    let prompt = frame::create_frame(
        FrameOptions {
            title: "Password required",
            owner: Some(state.owner),
            style: WS_POPUP | WS_CAPTION | WS_SYSMENU,
            ex_style: WS_EX_DLGMODALFRAME,
            size: Some((width, height)),
            position: Some(((owner_rect.left + owner_rect.right - width) / 2, (owner_rect.top + owner_rect.bottom - height) / 2)),
            backdrop: FrameBackdrop::Opaque,
        },
        Rc::new(move |hwnd, message, wparam: WPARAM, _lparam: LPARAM| -> Option<LRESULT> {
            let state = &proc_state;
            match message {
                WM_SIZE => {
                    if let Some(island) = &*state.island.borrow() {
                        let (width, height) = frame::client_size(hwnd);
                        island.move_and_resize(0, 0, width, height);
                    }
                    Some(LRESULT(0))
                }
                WM_ACTIVATE => {
                    say!("prompt: WM_ACTIVATE {}", wparam.0 & 0xFFFF);
                    None
                }
                WM_SETFOCUS => {
                    // The frame itself never keeps focus: hand it to the island.
                    if let Some(island) = &*state.island.borrow() {
                        let moved = island.navigate_focus(XamlSourceFocusNavigationReason::First);
                        say!("prompt: frame got WM_SETFOCUS; NavigateFocus(First) -> {moved:?}");
                    }
                    Some(LRESULT(0))
                }
                // The caption's close button and Alt+F4 mean Cancel.
                WM_CLOSE => {
                    _ = unsafe { PostMessageW(Some(hwnd), WM_APP_PROMPT_ANSWER, WPARAM(0), LPARAM(0)) };
                    Some(LRESULT(0))
                }
                WM_APP_PROMPT_ANSWER => {
                    let text = state.password.borrow().as_ref().and_then(|password| password.cast::<IPasswordBox>().ok()).and_then(|password| password.Password().ok()).unwrap_or_default();
                    say!("PROMPT {} with password {text:?}", if wparam.0 == 1 { "accepted" } else { "cancelled" });
                    // Order matters: enable the owner before the prompt goes
                    // away, or Windows activates some other application's window.
                    _ = unsafe { EnableWindow(state.owner, true) };
                    // Taken out first: closing an island that has focus re-enters
                    // this procedure (WM_SETFOCUS) while Close is still running,
                    // and a RefCell still borrowed then is a panic (run 51762847987).
                    let island = state.island.borrow_mut().take();
                    if let Some(island) = island {
                        island.close();
                    }
                    *state.password.borrow_mut() = None;
                    state.prompt_hwnd.set(HWND::default());
                    _ = unsafe { DestroyWindow(hwnd) };
                    _ = unsafe { SetForegroundWindow(state.owner) };
                    say!("PROMPT closed; owner enabled {}; foreground is owner {}; Win32 focus is the list {}", unsafe { IsWindowEnabled(state.owner) }.as_bool(), unsafe { GetForegroundWindow() } == state.owner, unsafe { GetFocus() } == state.list.hwnd);
                    Some(LRESULT(0))
                }
                _ => None,
            }
        }),
    );
    let prompt = match prompt {
        Ok(prompt) => prompt,
        Err(error) => {
            say!("FATAL could not create the prompt frame: {error:?}");
            return;
        }
    };
    state.prompt_hwnd.set(prompt);
    let built = (|| -> windows_core::Result<()> {
        let (content, password) = build_prompt(prompt)?;
        // Either way, only once the content has loaded: before that the island
        // takes Win32 focus when the frame is activated but no element has it,
        // and typing goes nowhere (run 51762847987).
        let target = password.clone();
        let open_focus = state.open_focus;
        let navigate_state = Rc::downgrade(state);
        xaml::keep(password.cast::<IFrameworkElement>()?.Loaded(ui_thread::routed(move || match open_focus {
            OpenFocus::ElementFocus => {
                let focused = target.cast::<IUIElement>().and_then(|element| element.Focus(FocusState::Programmatic));
                say!("prompt: PasswordBox Loaded; Focus(Programmatic) -> {focused:?}");
            }
            OpenFocus::Navigate => {
                let Some(state) = navigate_state.upgrade() else { return };
                let moved = state.island.borrow().as_ref().map(|island| island.navigate_focus(XamlSourceFocusNavigationReason::First));
                say!("prompt: PasswordBox Loaded; NavigateFocus(First) -> {moved:?}");
            }
        })))?;
        let island = Island::new(prompt, &content, IslandBackdrop::ShowParent)?;
        // The island is the whole window, so Tab off its last control has
        // nowhere in the frame to go: without this it stays put (a trap, run
        // 51764521212). Wrap to the other end instead, as a dialog does.
        let wrap_state = Rc::downgrade(state);
        let source: &crate::winui::IDesktopWindowXamlSource = &island.source;
        xaml::keep(source.TakeFocusRequested(ui_thread::handler::<crate::winui::DesktopWindowXamlSource, crate::winui::DesktopWindowXamlSourceTakeFocusRequestedEventArgs, _>(move |_, args| {
            let reason = args
                .ok()
                .and_then(|args| args.cast::<crate::winui::IDesktopWindowXamlSourceTakeFocusRequestedEventArgs>())
                .and_then(|args| args.Request())
                .and_then(|request| request.cast::<crate::winui::IXamlSourceFocusNavigationRequest>())
                .and_then(|request| request.Reason());
            // Leaving forward (First) re-enters at the first control; leaving backward (Last) at the last.
            let reenter = if matches!(reason, Ok(XamlSourceFocusNavigationReason::Last)) { XamlSourceFocusNavigationReason::Last } else { XamlSourceFocusNavigationReason::First };
            let Some(state) = wrap_state.upgrade() else { return };
            let moved = state.island.borrow().as_ref().map(|island| island.navigate_focus(reenter));
            say!("prompt: TakeFocusRequested (reason {:?}); wrapped with NavigateFocus -> {moved:?}", reason.map(|reason| reason.0));
        })))?;
        let (width, height) = frame::client_size(prompt);
        island.move_and_resize(0, 0, width, height);
        *state.island.borrow_mut() = Some(island);
        *state.password.borrow_mut() = Some(password);
        Ok(())
    })();
    if let Err(error) = built {
        say!("FATAL prompt island failed: {error:?}");
        return;
    }
    // Modal: the owner takes no input while the prompt is open.
    _ = unsafe { EnableWindow(state.owner, false) };
    _ = unsafe { ShowWindow(prompt, SW_SHOW) };
    _ = unsafe { SetForegroundWindow(prompt) };
    _ = unsafe { SetFocus(Some(prompt)) };
    say!("PROMPT open: {prompt:?}; owner enabled {}; foreground is prompt {}", unsafe { IsWindowEnabled(state.owner) }.as_bool(), unsafe { GetForegroundWindow() } == prompt);
}

pub fn run() -> i32 {
    crate::crash::install();
    say!("w4-prompt: main reached {:.0} ms after process creation", msgloop::ms_since_process_creation());
    let open_focus = match arg_value("open-focus").as_deref() {
        Some("element") => OpenFocus::ElementFocus,
        _ => OpenFocus::Navigate,
    };
    _ = unsafe { OleInitialize(None) };
    let runtime = match WinuiRuntime::start(RuntimeLayout::BesideExe, PriLookup::Default) {
        Ok(runtime) => runtime,
        Err(problem) => {
            say!("FATAL {problem}");
            return 3;
        }
    };

    let state: Rc<RefCell<Option<Rc<PromptState>>>> = Rc::new(RefCell::new(None));
    let proc_state = state.clone();
    let owner = frame::create_frame(
        FrameOptions {
            title: "Diogenes spike W4 (w4-prompt)",
            owner: None,
            style: WS_OVERLAPPEDWINDOW,
            ex_style: Default::default(),
            size: Some((900, 600)),
            position: Some((40, 40)),
            backdrop: FrameBackdrop::Opaque,
        },
        Rc::new(move |hwnd, message, _wparam: WPARAM, lparam: LPARAM| -> Option<LRESULT> {
            let state = proc_state.borrow().clone()?;
            match message {
                WM_SIZE => {
                    let (width, height) = frame::client_size(hwnd);
                    _ = unsafe { MoveWindow(state.list.hwnd, 0, 0, width, height, true) };
                    Some(LRESULT(0))
                }
                WM_NOTIFY => {
                    let header = unsafe { &*(lparam.0 as *const NMHDR) };
                    if header.hwndFrom == state.list.hwnd && header.code == LVN_ITEMCHANGED {
                        let info = unsafe { &*(lparam.0 as *const NMLISTVIEW) };
                        say!("OWNER list item {} changed (the owner took input)", info.iItem);
                    }
                    state.list.on_notify(lparam)
                }
                WM_SETFOCUS => {
                    _ = unsafe { SetFocus(Some(state.list.hwnd)) };
                    Some(LRESULT(0))
                }
                WM_PAINT => {
                    if !state.ready.replace(true) {
                        say!("READY cold-start: {:.0} ms since process creation", msgloop::ms_since_process_creation());
                    }
                    None
                }
                WM_APP_OPEN_PROMPT => {
                    open_prompt(&state);
                    Some(LRESULT(0))
                }
                WM_DESTROY => {
                    unsafe { PostQuitMessage(0) };
                    Some(LRESULT(0))
                }
                _ => None,
            }
        }),
    );
    let owner = match owner {
        Ok(owner) => owner,
        Err(error) => {
            say!("FATAL could not create the frame: {error:?}");
            return 4;
        }
    };
    let list = match VirtualList::create(owner, 100, 1_000_000, frame::dpi(owner)) {
        Ok(list) => list,
        Err(error) => {
            say!("FATAL list-view creation failed: {error:?}");
            return 6;
        }
    };
    *state.borrow_mut() = Some(Rc::new(PromptState {
        owner,
        list: list.clone(),
        prompt_hwnd: Cell::new(HWND::default()),
        island: RefCell::new(None),
        password: RefCell::new(None),
        open_focus,
        ready: Cell::new(false),
    }));
    let (width, height) = frame::client_size(owner);
    _ = unsafe { MoveWindow(list.hwnd, 0, 0, width, height, true) };
    _ = unsafe { ShowWindow(owner, SW_SHOW) };

    let code = msgloop::run(Some(&runtime), |_| false);
    runtime.shut_down();
    say!("EXIT {code}");
    code
}
