//! The platform's virtual list-view (decision 0005 D4): `SysListView32`,
//! `LVS_REPORT | LVS_OWNERDATA`, comctl32 v6, answering every
//! `LVN_GETDISPINFO` from data we own. The rows here are synthetic.

use std::cell::Cell;
use std::rc::Rc;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Controls::{
    CDDS_ITEMPREPAINT, CDDS_PREPAINT, CDRF_NEWFONT, CDRF_NOTIFYITEMDRAW, NM_CUSTOMDRAW, NMCUSTOMDRAW,
    ICC_LISTVIEW_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx, LVCF_FMT, LVCF_TEXT, LVCF_WIDTH, LVCFMT_LEFT, LVCFMT_RIGHT, LVCOLUMNW, LVIF_TEXT,
    LVM_GETHEADER, LVM_INSERTCOLUMNW, LVM_SETBKCOLOR, LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMCOUNT, LVM_SETTEXTBKCOLOR, LVM_SETTEXTCOLOR,
    LVN_GETDISPINFOW, LVN_ODCACHEHINT, LVN_ODFINDITEMW, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_EX_HEADERDRAGDROP, LVS_EX_LABELTIP, LVS_OWNERDATA,
    LVS_REPORT, LVS_SHAREIMAGELISTS, LVS_SHOWSELALWAYS, LVSICF_NOINVALIDATEALL, LVSICF_NOSCROLL, NMHDR, NMLVDISPINFOW, SetWindowTheme, WC_LISTVIEWW,
};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SetTextColor};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, HMENU, SendMessageW, WINDOW_EX_STYLE, WINDOW_STYLE, WS_CHILD, WS_CLIPSIBLINGS, WS_TABSTOP, WS_VISIBLE};
use windows::core::PCWSTR;

use crate::{say, wide};

/// How the list is themed. Only `Light` and the colour messages of `Dark*` are
/// documented; the theme class names are what the ruling's F2 is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListTheme {
    /// `SetWindowTheme(hwnd, "Explorer", NULL)`.
    Light,
    /// An undocumented dark theme class (`DarkMode_Explorer`, ...) plus the documented colour messages.
    DarkClass(&'static str),
    /// Documented colour messages only; the control's default theme (fallback F2).
    DarkColoursOnly,
    /// Theme classes only, no uxtheme ordinals: `DarkMode_Explorer` on the
    /// list, `DarkMode_ItemsView` on the header, and the header's text colour
    /// by custom draw. Follows from what runs 51761956154 and 51764521212 showed
    /// each class do alone, with the system app mode dark.
    DarkClassesOnly,
    /// Everything the community recipe for a dark list-view uses, all of it
    /// undocumented: uxtheme ordinals 135 (`SetPreferredAppMode`) and 133
    /// (`AllowDarkModeForWindow`), `DarkMode_Explorer` on the list,
    /// `ItemsView` on the header, and the header's text colour by custom draw.
    DarkUndocumentedFull,
}

#[derive(Debug)]
pub struct VirtualList {
    pub hwnd: HWND,
    rows: Cell<usize>,
    /// How many `LVN_GETDISPINFO` cells have been answered since the last `take_dispinfo_count`.
    dispinfo: Cell<u64>,
}

pub const COLUMNS: [(&str, i32, bool); 4] = [("Name", 280, false), ("Size", 110, true), ("Packed", 110, true), ("Modified", 150, false)];

impl VirtualList {
    pub fn create(parent: HWND, control_id: u16, rows: usize, dpi: u32) -> windows::core::Result<Rc<Self>> {
        let classes = INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_LISTVIEW_CLASSES };
        let initialised = unsafe { InitCommonControlsEx(&classes) };
        say!("list: InitCommonControlsEx(ICC_LISTVIEW_CLASSES) -> {initialised:?}");

        // Decision 0005 D4's starting styles.
        let style = WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_CLIPSIBLINGS | WINDOW_STYLE(LVS_REPORT | LVS_OWNERDATA | LVS_SHOWSELALWAYS | LVS_SHAREIMAGELISTS);
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                WC_LISTVIEWW,
                PCWSTR::null(),
                style,
                0,
                0,
                100,
                100,
                Some(parent),
                Some(HMENU(control_id as usize as *mut _)),
                None,
                None,
            )
        }?;
        let list = Rc::new(Self { hwnd, rows: Cell::new(0), dispinfo: Cell::new(0) });
        let extended = LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER | LVS_EX_HEADERDRAGDROP | LVS_EX_LABELTIP;
        list.send(LVM_SETEXTENDEDLISTVIEWSTYLE, extended as usize, extended as isize);

        for (index, (title, width_at_96, right)) in COLUMNS.iter().enumerate() {
            let mut title = wide(title);
            let column = LVCOLUMNW {
                mask: LVCF_FMT | LVCF_TEXT | LVCF_WIDTH,
                fmt: if *right { LVCFMT_RIGHT } else { LVCFMT_LEFT },
                cx: width_at_96 * dpi as i32 / 96,
                pszText: windows::core::PWSTR(title.as_mut_ptr()),
                ..Default::default()
            };
            list.send(LVM_INSERTCOLUMNW, index, (&raw const column) as isize);
        }
        list.set_row_count(rows);
        list.apply_theme(ListTheme::Light);
        Ok(list)
    }

    pub fn send(&self, message: u32, wparam: usize, lparam: isize) -> isize {
        unsafe { SendMessageW(self.hwnd, message, Some(WPARAM(wparam)), Some(LPARAM(lparam))) }.0
    }

    pub fn rows(&self) -> usize {
        self.rows.get()
    }

    /// `LVM_SETITEMCOUNT` with the flags the ruling's choreography names.
    pub fn set_row_count(&self, rows: usize) {
        self.rows.set(rows);
        self.send(LVM_SETITEMCOUNT, rows, (LVSICF_NOINVALIDATEALL | LVSICF_NOSCROLL) as isize);
    }

    pub fn take_dispinfo_count(&self) -> u64 {
        self.dispinfo.replace(0)
    }

    pub fn header(&self) -> HWND {
        HWND(self.send(LVM_GETHEADER, 0, 0) as *mut _)
    }

    pub fn apply_theme(&self, theme: ListTheme) {
        let (class, colours) = match theme {
            ListTheme::Light => (Some("Explorer"), None),
            ListTheme::DarkClass(class) => (Some(class), Some((0x0020_2020, 0x00FF_FFFF))),
            ListTheme::DarkColoursOnly => (None, Some((0x0020_2020, 0x00FF_FFFF))),
            ListTheme::DarkClassesOnly => {
                unsafe {
                    let result = SetWindowTheme(self.header(), windows::core::w!("DarkMode_ItemsView"), PCWSTR::null());
                    say!("header: SetWindowTheme(\"DarkMode_ItemsView\") -> {result:?}");
                    let subclassed = SetWindowSubclass(self.hwnd, Some(header_text_subclass), 1, 0);
                    say!("list: subclassed for header custom draw -> {subclassed:?}");
                }
                (Some("DarkMode_Explorer"), Some((0x0020_2020, 0x00FF_FFFF)))
            }
            ListTheme::DarkUndocumentedFull => {
                self.allow_dark_mode();
                (Some("DarkMode_Explorer"), Some((0x0020_2020, 0x00FF_FFFF)))
            }
        };
        let class_wide = class.map(wide);
        let class_ptr = class_wide.as_ref().map_or(PCWSTR::null(), |wide| PCWSTR(wide.as_ptr()));
        let result = unsafe { SetWindowTheme(self.hwnd, class_ptr, PCWSTR::null()) };
        say!("list: SetWindowTheme({class:?}) -> {result:?}");
        // Back to light means back to the system colours, asked for explicitly:
        // CLR_DEFAULT is not a documented argument to LVM_SETBKCOLOR.
        let (background, text) = colours.unwrap_or_else(|| unsafe { (GetSysColor(COLOR_WINDOW), GetSysColor(COLOR_WINDOWTEXT)) });
        self.send(LVM_SETBKCOLOR, 0, COLORREF(background).0 as isize);
        self.send(LVM_SETTEXTBKCOLOR, 0, COLORREF(background).0 as isize);
        self.send(LVM_SETTEXTCOLOR, 0, COLORREF(text).0 as isize);
    }

    /// The undocumented half of Win32 dark mode. uxtheme.dll exports these by
    /// ordinal only; the signatures are the ones every open-source dark-mode
    /// shim uses (e.g. ysc3839/win32-darkmode), not anything Microsoft documents.
    fn allow_dark_mode(&self) {
        type SetPreferredAppMode = unsafe extern "system" fn(i32) -> i32;
        type AllowDarkModeForWindow = unsafe extern "system" fn(HWND, i32) -> i32;
        type FlushMenuThemes = unsafe extern "system" fn();
        let Ok(uxtheme) = (unsafe { LoadLibraryW(windows::core::w!("uxtheme.dll")) }) else {
            say!("list: uxtheme.dll could not be loaded");
            return;
        };
        let by_ordinal = |ordinal: usize| unsafe { GetProcAddress(uxtheme, windows::core::PCSTR(ordinal as *const u8)) };
        let (Some(set_mode), Some(allow), Some(flush)) = (by_ordinal(135), by_ordinal(133), by_ordinal(136)) else {
            say!("list: uxtheme ordinals 133/135/136 are not all present");
            return;
        };
        unsafe {
            const ALLOW_DARK: i32 = 1;
            let previous = std::mem::transmute::<_, SetPreferredAppMode>(set_mode)(ALLOW_DARK);
            std::mem::transmute::<_, FlushMenuThemes>(flush)();
            let allow: AllowDarkModeForWindow = std::mem::transmute(allow);
            let list = allow(self.hwnd, 1);
            let header = allow(self.header(), 1);
            say!("list: uxtheme #135 SetPreferredAppMode(AllowDark) -> {previous}; #133 AllowDarkModeForWindow(list) -> {list}, (header) -> {header}");
            let result = SetWindowTheme(self.header(), windows::core::w!("ItemsView"), PCWSTR::null());
            say!("header: SetWindowTheme(\"ItemsView\") -> {result:?}");
            // The header's NM_CUSTOMDRAW goes to its parent, the list-view, so the list is subclassed to answer it.
            let subclassed = SetWindowSubclass(self.hwnd, Some(header_text_subclass), 1, 0);
            say!("list: subclassed for header custom draw -> {subclassed:?}");
        }
    }

    /// Answers the notifications a virtual list sends its parent. `None`: not one of ours.
    pub fn on_notify(&self, lparam: LPARAM) -> Option<LRESULT> {
        let header = unsafe { &*(lparam.0 as *const NMHDR) };
        if header.hwndFrom != self.hwnd {
            return None;
        }
        match header.code {
            LVN_GETDISPINFOW => {
                let info = unsafe { &mut *(lparam.0 as *mut NMLVDISPINFOW) };
                if info.item.mask.contains(LVIF_TEXT) && !info.item.pszText.is_null() && info.item.cchTextMax > 0 {
                    self.dispinfo.set(self.dispinfo.get() + 1);
                    let text = synthetic_cell(info.item.iItem as usize, info.item.iSubItem as usize);
                    let capacity = info.item.cchTextMax as usize - 1;
                    let mut written = 0;
                    for unit in text.encode_utf16().take(capacity) {
                        unsafe { info.item.pszText.0.add(written).write(unit) };
                        written += 1;
                    }
                    unsafe { info.item.pszText.0.add(written).write(0) };
                }
                Some(LRESULT(0))
            }
            LVN_ODCACHEHINT => Some(LRESULT(0)),
            LVN_ODFINDITEMW => Some(LRESULT(-1)),
            _ => None,
        }
    }
}

/// White header text: the one thing no theme class gave us.
unsafe extern "system" fn header_text_subclass(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, _data: usize) -> LRESULT {
    if message == windows::Win32::UI::WindowsAndMessaging::WM_NOTIFY {
        let header = unsafe { &*(lparam.0 as *const NMHDR) };
        if header.code == NM_CUSTOMDRAW {
            let draw = unsafe { &*(lparam.0 as *const NMCUSTOMDRAW) };
            if draw.dwDrawStage == CDDS_PREPAINT {
                return LRESULT(CDRF_NOTIFYITEMDRAW as isize);
            }
            if draw.dwDrawStage == CDDS_ITEMPREPAINT {
                unsafe { SetTextColor(draw.hdc, COLORREF(0x00FF_FFFF)) };
                return LRESULT(CDRF_NEWFONT as isize);
            }
        }
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

/// Deterministic fake archive entries: cheap to compute, wide enough to look real.
pub fn synthetic_cell(row: usize, column: usize) -> String {
    match column {
        0 => format!("entry-{row:07}.dat"),
        1 => format!("{} KB", 1 + (row * 7919) % 100_000),
        2 => format!("{} KB", 1 + (row * 104_729) % 40_000),
        _ => format!("2026-{:02}-{:02} {:02}:{:02}", 1 + row % 12, 1 + row % 28, row % 24, row % 60),
    }
}
