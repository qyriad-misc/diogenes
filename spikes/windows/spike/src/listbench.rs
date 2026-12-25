//! Spike W2: the virtual list-view on real comctl32, at a million rows.
//!
//! Decision 0005 keeps selection in the control and re-applies the store's
//! selection row by row after a sort ("the control has no range message; cost
//! is spike W2"). This measures that cost, and the others the ruling names:
//! select-all, scrolling, what a keystroke costs, and how the list looks under
//! the undocumented dark theme classes. No part of it touches WinUI.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::UpdateWindow;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::Controls::{
    HDF_SORTDOWN, HDF_SORTUP, HDI_FORMAT, HDITEMW, HDM_GETITEMW, HDM_SETITEMW, LVFI_PARTIAL, LVFI_STRING, LVIS_FOCUSED, LVIS_SELECTED, LVITEMW,
    LVM_ENSUREVISIBLE, LVM_GETCOUNTPERPAGE, LVM_GETNEXTITEM, LVM_GETSELECTEDCOUNT, LVM_GETTOPINDEX, LVM_SCROLL, LVM_SETITEMSTATE, LVN_COLUMNCLICK,
    LVN_ITEMCHANGED, LVN_ODFINDITEMW, LVN_ODSTATECHANGED, LVNI_SELECTED, NMHDR, NMLISTVIEW, NMLVFINDITEMW, NMLVODSTATECHANGE, SetWindowTheme,
};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, MoveWindow, PostMessageW, PostQuitMessage, SW_SHOW, SendMessageW, ShowWindow, WM_APP, WM_DESTROY, WM_KEYDOWN, WM_NOTIFY, WM_PAINT,
    WM_SETFOCUS, WM_SETREDRAW, WM_SIZE, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
};
use windows::core::PCWSTR;

use crate::frame::{self, FrameBackdrop, FrameOptions};
use crate::listview::{ListTheme, VirtualList};
use crate::{arg_flag, arg_value, msgloop, say, wide};

/// Posted to the frame to start the measurements once the window has painted.
pub const WM_APP_BENCH: u32 = WM_APP + 1;
/// Posted by the driver: `wParam` selects the list theme (see `theme_for`).
pub const WM_APP_THEME: u32 = WM_APP + 2;

/// A measurement gives up after this long and reports how far it got: the
/// point is the number, not waiting for an O(n²) loop to finish.
const BUDGET: Duration = Duration::from_secs(20);

#[derive(Debug)]
struct BenchState {
    list: Rc<VirtualList>,
    item_changed: Cell<u64>,
    od_state_changed: Cell<u64>,
    /// While a measurement runs, notifications are counted, not logged.
    quiet: Cell<bool>,
    painted: Cell<bool>,
    sort_ascending: Cell<bool>,
}

fn theme_for(index: usize) -> Option<(ListTheme, &'static str)> {
    Some(match index {
        0 => (ListTheme::Light, "light"),
        1 => (ListTheme::DarkClass("DarkMode_Explorer"), "DarkMode_Explorer"),
        2 => (ListTheme::DarkClass("DarkMode_ItemsView"), "DarkMode_ItemsView"),
        3 => (ListTheme::DarkClass("DarkMode_DarkTheme"), "DarkMode_DarkTheme"),
        4 => (ListTheme::DarkColoursOnly, "colours-only"),
        5 => (ListTheme::DarkUndocumentedFull, "undocumented-full"),
        6 => (ListTheme::DarkClassesOnly, "classes-only"),
        _ => return None,
    })
}

impl BenchState {
    fn set_selected(&self, row: i32, selected: bool) {
        let item = LVITEMW { stateMask: LVIS_SELECTED, state: if selected { LVIS_SELECTED } else { Default::default() }, ..Default::default() };
        self.list.send(LVM_SETITEMSTATE, row as usize, (&raw const item) as isize);
    }

    fn selected_count(&self) -> isize {
        self.list.send(LVM_GETSELECTEDCOUNT, 0, 0)
    }

    fn take_notifications(&self) -> (u64, u64) {
        (self.item_changed.replace(0), self.od_state_changed.replace(0))
    }

    /// Times `work`, then logs it with the notifications it caused and the selection it left.
    fn measure(&self, name: &str, work: impl FnOnce() -> String) {
        self.take_notifications();
        let started = Instant::now();
        let detail = work();
        let elapsed = started.elapsed();
        let (item_changed, od_state_changed) = self.take_notifications();
        let paint_started = Instant::now();
        _ = unsafe { UpdateWindow(self.list.hwnd) };
        say!(
            "BENCH {name}: {:.3} ms{detail}; then repaint {:.3} ms; notifications: {item_changed} LVN_ITEMCHANGED, {od_state_changed} LVN_ODSTATECHANGED; selected now {}",
            elapsed.as_secs_f64() * 1000.0,
            paint_started.elapsed().as_secs_f64() * 1000.0,
            self.selected_count()
        );
    }

    /// Selects every row yielded, one `LVM_SETITEMSTATE` each, within the budget.
    fn select_rows(&self, rows: impl Iterator<Item = usize>) -> String {
        let started = Instant::now();
        let mut done = 0u64;
        for row in rows {
            self.set_selected(row as i32, true);
            done += 1;
            if done % 5000 == 0 && started.elapsed() > BUDGET {
                return format!(" (GAVE UP after {done} calls, {:.1} µs per call)", started.elapsed().as_secs_f64() * 1e6 / done as f64);
            }
        }
        format!(" ({done} calls, {:.2} µs per call)", started.elapsed().as_secs_f64() * 1e6 / done.max(1) as f64)
    }

    fn run_bench(&self) {
        self.quiet.set(true);
        let rows = self.list.rows();
        say!("BENCH start: {rows} rows");

        self.measure("select all (LVM_SETITEMSTATE -1)", || {
            self.set_selected(-1, true);
            String::new()
        });
        self.measure("clear all (LVM_SETITEMSTATE -1)", || {
            self.set_selected(-1, false);
            String::new()
        });

        // The ruling's worst case: 5 × 10⁵ ranges of one row each.
        self.measure("apply 500000 fragmented ranges (every even row, ascending)", || self.select_rows((0..rows).step_by(2)));
        self.measure("LVM_GETSELECTEDCOUNT with that selection", || {
            self.selected_count();
            String::new()
        });
        self.measure("read the selection back (LVM_GETNEXTITEM, LVNI_SELECTED)", || {
            let started = Instant::now();
            let (mut row, mut found) = (-1isize, 0u64);
            loop {
                row = self.list.send(LVM_GETNEXTITEM, row as usize, LVNI_SELECTED as isize);
                if row < 0 {
                    break;
                }
                found += 1;
                if found % 5000 == 0 && started.elapsed() > BUDGET {
                    return format!(" (GAVE UP after {found} rows)");
                }
            }
            format!(" ({found} rows)")
        });
        self.measure("scroll 200 pages with that selection", || self.scroll_pages(200));
        self.measure("LVM_SETITEMCOUNT to the same count", || {
            self.list.set_row_count(rows);
            String::new()
        });
        self.measure("clear all (fragmented selection)", || {
            self.set_selected(-1, false);
            String::new()
        });

        self.measure("apply 500000 fragmented ranges with WM_SETREDRAW off", || {
            unsafe { SendMessageW(self.list.hwnd, WM_SETREDRAW, Some(WPARAM(0)), None) };
            let detail = self.select_rows((0..rows).step_by(2));
            unsafe { SendMessageW(self.list.hwnd, WM_SETREDRAW, Some(WPARAM(1)), None) };
            detail
        });
        self.measure("clear all", || {
            self.set_selected(-1, false);
            String::new()
        });
        self.measure("apply 500000 fragmented ranges, descending", || self.select_rows((0..rows).step_by(2).rev()));
        self.measure("clear all", || {
            self.set_selected(-1, false);
            String::new()
        });

        // Same number of calls, five ranges: separates per-call cost from fragmentation.
        self.measure("apply 5 contiguous ranges of 100000 rows, row by row", || self.select_rows((0..5).flat_map(|block| block * 200_000..block * 200_000 + 100_000)));
        self.measure("clear all", || {
            self.set_selected(-1, false);
            String::new()
        });

        self.list.send(LVM_ENSUREVISIBLE, 0, 0);
        self.measure("scroll 200 pages, nothing selected", || self.scroll_pages(200));
        self.measure("jump to the last row (LVM_ENSUREVISIBLE)", || {
            self.list.send(LVM_ENSUREVISIBLE, rows - 1, 0);
            format!(" (top index now {})", self.list.send(LVM_GETTOPINDEX, 0, 0))
        });
        self.list.send(LVM_ENSUREVISIBLE, 0, 0);
        self.set_sort_arrow(0, true);
        self.quiet.set(false);
        say!("BENCH DONE");
    }

    fn scroll_pages(&self, pages: usize) -> String {
        let per_page = self.list.send(LVM_GETCOUNTPERPAGE, 0, 0).max(1);
        // Report view scrolls by whole rows; dy is in pixels, so any row height at or under 64 px moves a full page.
        self.list.take_dispinfo_count();
        let (mut worst, started) = (Duration::ZERO, Instant::now());
        for _ in 0..pages {
            let frame = Instant::now();
            self.list.send(LVM_SCROLL, 0, per_page * 19);
            _ = unsafe { UpdateWindow(self.list.hwnd) };
            worst = worst.max(frame.elapsed());
        }
        format!(
            " ({per_page} rows per page; mean {:.3} ms, worst {:.3} ms per scrolled-and-painted page; {} cells fetched; top index now {})",
            started.elapsed().as_secs_f64() * 1000.0 / pages as f64,
            worst.as_secs_f64() * 1000.0,
            self.list.take_dispinfo_count(),
            self.list.send(LVM_GETTOPINDEX, 0, 0)
        )
    }

    /// `HDF_SORTUP` / `HDF_SORTDOWN` on a header item: the documented sort arrow.
    fn set_sort_arrow(&self, column: usize, ascending: bool) {
        let header = self.list.header();
        for index in 0..crate::listview::COLUMNS.len() {
            let mut item = HDITEMW { mask: HDI_FORMAT, ..Default::default() };
            unsafe { SendMessageW(header, HDM_GETITEMW, Some(WPARAM(index)), Some(LPARAM((&raw mut item) as isize))) };
            item.fmt.0 &= !(HDF_SORTUP.0 | HDF_SORTDOWN.0);
            if index == column {
                item.fmt.0 |= if ascending { HDF_SORTUP.0 } else { HDF_SORTDOWN.0 };
            }
            unsafe { SendMessageW(header, HDM_SETITEMW, Some(WPARAM(index)), Some(LPARAM((&raw const item) as isize))) };
        }
    }

    fn on_notify(&self, hwnd: HWND, lparam: LPARAM) -> Option<LRESULT> {
        let header = unsafe { &*(lparam.0 as *const NMHDR) };
        if header.hwndFrom != self.list.hwnd {
            return None;
        }
        match header.code {
            LVN_ITEMCHANGED => {
                self.item_changed.set(self.item_changed.get() + 1);
                if !self.quiet.get() {
                    let info = unsafe { &*(lparam.0 as *const NMLISTVIEW) };
                    say!("LVN_ITEMCHANGED iItem={} new={:#x} old={:#x}; selected now {}", info.iItem, info.uNewState, info.uOldState, self.selected_count());
                }
                Some(LRESULT(0))
            }
            LVN_ODSTATECHANGED => {
                self.od_state_changed.set(self.od_state_changed.get() + 1);
                if !self.quiet.get() {
                    let info = unsafe { &*(lparam.0 as *const NMLVODSTATECHANGE) };
                    say!("LVN_ODSTATECHANGED iFrom={} iTo={} new={:#x} old={:#x}; selected now {}", info.iFrom, info.iTo, info.uNewState.0, info.uOldState.0, self.selected_count());
                }
                Some(LRESULT(0))
            }
            LVN_ODFINDITEMW => {
                let info = unsafe { &*(lparam.0 as *const NMLVFINDITEMW) };
                let typed = if info.lvfi.flags.contains(LVFI_STRING) || info.lvfi.flags.contains(LVFI_PARTIAL) { unsafe { info.lvfi.psz.to_string() }.unwrap_or_default() } else { String::new() };
                let row = find_by_prefix(&typed, self.list.rows());
                say!("LVN_ODFINDITEM flags={:#x} iStart={} text={typed:?} -> row {row}", info.lvfi.flags.0, info.iStart);
                Some(LRESULT(row))
            }
            LVN_COLUMNCLICK => {
                let info = unsafe { &*(lparam.0 as *const NMLISTVIEW) };
                let ascending = !self.sort_ascending.get();
                self.sort_ascending.set(ascending);
                self.set_sort_arrow(info.iSubItem as usize, ascending);
                say!("LVN_COLUMNCLICK column {} -> arrow {}", info.iSubItem, if ascending { "up" } else { "down" });
                Some(LRESULT(0))
            }
            _ => {
                _ = hwnd;
                self.list.on_notify(lparam)
            }
        }
    }
}

/// Synthetic rows are `entry-NNNNNNN.dat`: the first row whose name starts
/// with `typed` is computable, which is what a real store's prefix search does.
fn find_by_prefix(typed: &str, rows: usize) -> isize {
    let typed = typed.to_ascii_lowercase();
    let Some(digits) = typed.strip_prefix("entry-") else {
        return if "entry-".starts_with(&typed) && !typed.is_empty() { 0 } else { -1 };
    };
    let digits: String = digits.chars().take_while(char::is_ascii_digit).take(7).collect();
    let row = digits.parse::<usize>().unwrap_or(0) * 10usize.pow(7 - digits.len() as u32);
    if row < rows { row as isize } else { -1 }
}

pub fn run() -> i32 {
    crate::crash::install();
    say!("w2-list: main reached {:.0} ms after process creation", msgloop::ms_since_process_creation());
    let rows: usize = arg_value("rows").and_then(|rows| rows.parse().ok()).unwrap_or(1_000_000);
    let bench = arg_flag("bench");
    _ = unsafe { OleInitialize(None) };

    let state: Rc<Cell<Option<Rc<BenchState>>>> = Rc::new(Cell::new(None));
    let with_state = |cell: &Cell<Option<Rc<BenchState>>>| {
        let value = cell.take();
        cell.set(value.clone());
        value
    };
    let proc_state = state.clone();
    let hwnd = frame::create_frame(
        FrameOptions {
            title: "Diogenes spike W2 (w2-list)",
            owner: None,
            style: WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            ex_style: Default::default(),
            size: Some((900, 600)),
            position: Some((40, 40)),
            backdrop: FrameBackdrop::Opaque,
        },
        Rc::new(move |hwnd, message, wparam: WPARAM, lparam: LPARAM| -> Option<LRESULT> {
            let state = with_state(&proc_state)?;
            match message {
                WM_SIZE => {
                    let (width, height) = frame::client_size(hwnd);
                    _ = unsafe { MoveWindow(state.list.hwnd, 0, 0, width, height, true) };
                    Some(LRESULT(0))
                }
                WM_NOTIFY => state.on_notify(hwnd, lparam),
                WM_SETFOCUS => {
                    _ = unsafe { SetFocus(Some(state.list.hwnd)) };
                    Some(LRESULT(0))
                }
                WM_PAINT => {
                    if !state.painted.replace(true) {
                        say!("READY cold-start: {:.0} ms since process creation", msgloop::ms_since_process_creation());
                        if bench {
                            _ = unsafe { PostMessageW(Some(hwnd), WM_APP_BENCH, WPARAM(0), LPARAM(0)) };
                        }
                    }
                    None
                }
                WM_APP_BENCH => {
                    state.run_bench();
                    Some(LRESULT(0))
                }
                WM_APP_THEME => {
                    if let Some((theme, name)) = theme_for(wparam.0) {
                        frame::apply_frame_theme(hwnd, theme != ListTheme::Light);
                        state.list.apply_theme(theme);
                        // The header is its own window; give it the same class and see what it does.
                        if let ListTheme::DarkClass(class) = theme {
                            let class = wide(class);
                            let result = unsafe { SetWindowTheme(state.list.header(), PCWSTR(class.as_ptr()), PCWSTR::null()) };
                            say!("header: SetWindowTheme -> {result:?}");
                        }
                        say!("THEME {name} applied");
                    }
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
    let hwnd = match hwnd {
        Ok(hwnd) => hwnd,
        Err(error) => {
            say!("FATAL could not create the frame: {error:?}");
            return 4;
        }
    };
    let list = match VirtualList::create(hwnd, 100, rows, frame::dpi(hwnd)) {
        Ok(list) => list,
        Err(error) => {
            say!("FATAL list-view creation failed: {error:?}");
            return 6;
        }
    };
    let list_hwnd = list.hwnd;
    state.set(Some(Rc::new(BenchState {
        list,
        item_changed: Cell::new(0),
        od_state_changed: Cell::new(0),
        quiet: Cell::new(false),
        painted: Cell::new(false),
        sort_ascending: Cell::new(false),
    })));
    let (width, height) = frame::client_size(hwnd);
    _ = unsafe { MoveWindow(list_hwnd, 0, 0, width, height, true) };
    _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
    // Focus state on row 0, as a file manager's list has when it opens.
    let focus = LVITEMW { stateMask: LVIS_FOCUSED, state: LVIS_FOCUSED, ..Default::default() };
    unsafe { SendMessageW(list_hwnd, LVM_SETITEMSTATE, Some(WPARAM(0)), Some(LPARAM((&raw const focus) as isize))) };

    let code = msgloop::run_observed(None, |_| false, |message, took| {
        // What one keystroke in the list cost, start to finish (Ctrl+A is the interesting one).
        if message.message == WM_KEYDOWN && message.hwnd == list_hwnd {
            say!("KEY vk={:#04x} handled in {:.3} ms", message.wParam.0, took.as_secs_f64() * 1000.0);
        }
    });
    say!("EXIT {code}");
    _ = unsafe { DestroyWindow(hwnd) };
    code
}
