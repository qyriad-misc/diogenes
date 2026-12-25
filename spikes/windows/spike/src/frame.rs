//! The top-level window decision 0005 D1 says we own: class `DiogenesFrame`,
//! our window procedure, the system caption, and the DWM attributes of D3.

use std::rc::Rc;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, COLOR_WINDOW, GetStockObject, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, GWLP_USERDATA, GetClientRect, GetWindowLongPtrW, IDC_ARROW,
    LoadCursorW, RegisterClassExW, SetWindowLongPtrW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_NCCREATE, WM_NCDESTROY, WNDCLASSEXW,
};
use windows::core::{PCWSTR, w};

use crate::wide;

/// What a frame does with a message. `None` means "not mine": `DefWindowProcW` runs.
pub type FrameProc = dyn Fn(HWND, u32, WPARAM, LPARAM) -> Option<LRESULT>;

pub const FRAME_CLASS: PCWSTR = w!("DiogenesFrame");

/// How the client area is filled where no band covers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameBackdrop {
    /// `COLOR_WINDOW`. Nothing from DWM.
    Opaque,
    /// `DWMSBT_MAINWINDOW` and a black (zero-alpha) class brush: Mica shows
    /// where the frame is extended (`extend_backdrop_over_top`) and no child paints.
    Mica,
}

#[derive(Debug, Clone, Copy)]
pub struct FrameOptions<'a> {
    pub title: &'a str,
    pub owner: Option<HWND>,
    pub style: WINDOW_STYLE,
    pub ex_style: WINDOW_EX_STYLE,
    /// Outer size in pixels, or `None` for the system default.
    pub size: Option<(i32, i32)>,
    pub position: Option<(i32, i32)>,
    pub backdrop: FrameBackdrop,
}

fn module() -> HINSTANCE {
    // The exe's own module handle cannot fail to exist.
    unsafe { GetModuleHandleW(None) }.expect("GetModuleHandleW(NULL)").into()
}

fn register_class(class: PCWSTR, background: HBRUSH) {
    let class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(frame_wndproc),
        hInstance: module(),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default(),
        hbrBackground: background,
        lpszClassName: class,
        ..Default::default()
    };
    // Registering twice fails with ERROR_CLASS_ALREADY_EXISTS, which is fine.
    unsafe { RegisterClassExW(&class) };
}

/// Creates (hidden) a frame whose messages go to `proc`.
pub fn create_frame(options: FrameOptions<'_>, proc: Rc<FrameProc>) -> windows::core::Result<HWND> {
    // Two classes because the class brush differs; both are "the frame".
    let class = match options.backdrop {
        FrameBackdrop::Opaque => {
            register_class(FRAME_CLASS, HBRUSH((COLOR_WINDOW.0 + 1) as usize as *mut _));
            FRAME_CLASS
        }
        FrameBackdrop::Mica => {
            let class = w!("DiogenesFrameMica");
            register_class(class, HBRUSH(unsafe { GetStockObject(BLACK_BRUSH) }.0));
            class
        }
    };
    let title = wide(options.title);
    let (width, height) = options.size.unwrap_or((CW_USEDEFAULT, CW_USEDEFAULT));
    let (x, y) = options.position.unwrap_or((CW_USEDEFAULT, CW_USEDEFAULT));
    // The procedure travels through lpCreateParams and is adopted at WM_NCCREATE.
    let proc = Box::into_raw(Box::new(proc));
    let hwnd = unsafe {
        CreateWindowExW(
            options.ex_style,
            class,
            PCWSTR(title.as_ptr()),
            options.style,
            x,
            y,
            width,
            height,
            options.owner,
            None,
            Some(module()),
            Some(proc.cast()),
        )
    };
    let hwnd = match hwnd {
        Ok(hwnd) => hwnd,
        Err(error) => {
            // WM_NCCREATE never adopted the box if creation failed before it.
            drop(unsafe { Box::from_raw(proc) });
            return Err(error);
        }
    };
    apply_frame_theme(hwnd, system_apps_are_dark());
    if options.backdrop == FrameBackdrop::Mica {
        let backdrop = DWMSBT_MAINWINDOW;
        let result = unsafe { DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, (&raw const backdrop).cast(), size_of_val(&backdrop) as u32) };
        crate::say!("frame: DWMWA_SYSTEMBACKDROP_TYPE=DWMSBT_MAINWINDOW -> {result:?}");
    }
    Ok(hwnd)
}

/// Lets the system backdrop show through the top `height` pixels of the
/// client area: the command band. Only that band. Extending the frame over
/// the whole client area (margins of -1) also puts the list-view on glass,
/// where GDI text has no alpha and all but disappears (verified by
/// experiment, run 51760874159).
pub fn extend_backdrop_over_top(hwnd: HWND, height: i32) {
    let margins = MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: height, cyBottomHeight: 0 };
    let result = unsafe { DwmExtendFrameIntoClientArea(hwnd, &margins) };
    crate::say!("frame: DwmExtendFrameIntoClientArea(top = {height}) -> {result:?}");
}

/// `DWMWA_USE_IMMERSIVE_DARK_MODE`: the documented part of Win32 dark mode (the caption).
pub fn apply_frame_theme(hwnd: HWND, dark: bool) {
    let value = windows::core::BOOL::from(dark);
    let result = unsafe { DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, (&raw const value).cast(), size_of_val(&value) as u32) };
    crate::say!("frame: DWMWA_USE_IMMERSIVE_DARK_MODE={dark} -> {result:?}");
}

/// The "choose your mode" app setting: `AppsUseLightTheme == 0`.
/// <https://learn.microsoft.com/windows/apps/desktop/modernize/apply-windows-themes>
pub fn system_apps_are_dark() -> bool {
    let mut value = 1u32;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&raw mut size),
        )
    };
    status.is_ok() && value == 0
}

pub fn client_size(hwnd: HWND) -> (i32, i32) {
    let mut rect = RECT::default();
    _ = unsafe { GetClientRect(hwnd, &mut rect) };
    (rect.right - rect.left, rect.bottom - rect.top)
}

pub fn dpi(hwnd: HWND) -> u32 {
    unsafe { GetDpiForWindow(hwnd) }
}

/// Scales a 96-dpi length to the window's current DPI.
pub fn scaled(hwnd: HWND, length_at_96: i32) -> i32 {
    (length_at_96 as i64 * dpi(hwnd) as i64 / 96) as i32
}

unsafe extern "system" fn frame_wndproc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == WM_NCCREATE {
        let create = lparam.0 as *const CREATESTRUCTW;
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*create).lpCreateParams as isize) };
    }
    let proc = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut Rc<FrameProc>;
    if proc.is_null() {
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    }
    // Clone so the procedure stays alive if it destroys its own window.
    let handler = unsafe { (*proc).clone() };
    let result = handler(hwnd, message, wparam, lparam);
    if message == WM_NCDESTROY {
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
        drop(unsafe { Box::from_raw(proc) });
    }
    result.unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, message, wparam, lparam) })
}
