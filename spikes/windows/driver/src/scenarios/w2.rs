//! W2: the virtual list-view on real comctl32. The spike measures itself
//! (`--bench`); the driver adds what only an outside process can: real
//! keystrokes, the UI Automation view, and screenshots of each theme.

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_A, VK_CONTROL, VK_END, VK_HOME, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::harness::{Options, Session, Spike, foreground, set_apps_theme, window_rect};
use crate::input;
use crate::uia::{self, WalkLimits};

/// `spike::listbench::WM_APP_THEME`.
const WM_APP_THEME: u32 = WM_APP + 2;

pub fn run(session: &Session, options: &Options) -> Result<(), String> {
    // No runtime staged: decision 0005 D9 says the collection must run without it.
    let dir = session.stage("w2", &options.msvc, &["w2-list.exe"], None)?;
    let mut spike = Spike::launch(session, "w2-list", &dir, "w2-list.exe", &["--bench"])?;
    if !spike.wait_log("READY", Duration::from_secs(30)) {
        session.note("w2: NOT READY within 30s");
        spike.echo(session, "FATAL");
        spike.echo(session, "CRASH");
        session.shot("w2-not-ready");
        spike.close(session, None);
        return Ok(());
    }
    let Some(hwnd) = spike.window("DiogenesFrame", Duration::from_secs(5)) else {
        return Err("w2: READY but no frame window".to_owned());
    };
    let done = spike.wait_log("BENCH DONE", Duration::from_secs(400));
    spike.echo(session, "BENCH");
    spike.echo(session, "CRASH");
    session.note(&format!("w2: benchmark finished: {done}"));

    let front = foreground(session, hwnd);
    session.note(&format!("w2: foreground {front}"));
    session.shot("w2-light");
    // Few children per element: the list has a million of them.
    session.uia_dump(hwnd, "w2-list", WalkLimits { max_depth: 5, max_children: 7 });

    // Real input. Rows are 19 px at 96 dpi under a 24 px header; the list
    // fills the client area, whose origin is about (8, 31) inside the frame.
    let rect = window_rect(hwnd);
    let row = |index: i32| (rect.left + 120, rect.top + 31 + 24 + 19 * index + 9);
    let (x, y) = row(3);
    input::click(x, y);
    spike.wait_log("LVN_ITEMCHANGED iItem=3", Duration::from_secs(3));

    let before = spike.count("KEY vk=0x41");
    input::chord(&[VK_CONTROL, VK_A]);
    let select_all = spike.wait_count("KEY vk=0x41", before + 1, Duration::from_secs(60));
    session.note(&format!("w2: Ctrl+A handled: {select_all}"));
    sleep(Duration::from_millis(300));
    session.shot("w2-select-all");

    // A click clears to one row; Shift+End extends to the last: one range.
    input::click(x, y);
    sleep(Duration::from_millis(200));
    let before = spike.count("KEY vk=0x23");
    input::chord(&[VK_SHIFT, VK_END]);
    spike.wait_count("KEY vk=0x23", before + 1, Duration::from_secs(60));
    sleep(Duration::from_millis(300));
    input::key(VK_HOME);
    sleep(Duration::from_millis(300));

    // Type-to-select goes to LVN_ODFINDITEM.
    input::text("entry-00005");
    sleep(Duration::from_millis(500));
    session.shot("w2-type-to-select");

    // A header click: LVN_COLUMNCLICK and the documented sort arrow.
    input::click(rect.left + 8 + 330, rect.top + 31 + 12);
    spike.wait_log("LVN_COLUMNCLICK", Duration::from_secs(3));
    sleep(Duration::from_millis(300));
    session.shot("w2-sort-arrow");
    for marker in ["KEY vk", "LVN_ODFINDITEM", "LVN_COLUMNCLICK", "LVN_ODSTATECHANGED"] {
        spike.echo(session, marker);
    }
    let changed = spike.count("LVN_ITEMCHANGED");
    session.note(&format!("w2: {changed} LVN_ITEMCHANGED lines logged during the gestures; the first few:"));
    for line in spike.log_text().lines().filter(|line| line.contains("LVN_ITEMCHANGED")).take(12) {
        session.note(&format!("  [w2-list] {line}"));
    }

    // Themes, with a few rows selected so the selection colour shows.
    input::key(VK_HOME);
    let (x, y) = row(2);
    input::click(x, y);
    input::key_down(VK_SHIFT);
    let (x, y) = row(5);
    input::click(x, y);
    input::key_up(VK_SHIFT);
    // With the system's app mode set to dark, as it would be when an app goes
    // dark: some theme classes render dark only then.
    set_apps_theme(session, true);
    sleep(Duration::from_millis(800));
    for (index, name) in [(1usize, "DarkMode_Explorer"), (2, "DarkMode_ItemsView"), (3, "DarkMode_DarkTheme"), (4, "colours-only"), (0, "light-again"), (6, "classes-only"), (5, "undocumented-full")] {
        _ = unsafe { PostMessageW(Some(hwnd), WM_APP_THEME, WPARAM(index), LPARAM(0)) };
        sleep(Duration::from_millis(700));
        session.shot(&format!("w2-theme-{name}"));
    }
    set_apps_theme(session, false);
    spike.echo(session, "SetWindowTheme");
    spike.echo(session, "uxtheme");
    spike.echo(session, "subclassed");

    // What UI Automation says about the list itself, in one line.
    if let Ok(root) = session.uia.element_from_window(hwnd) {
        if let Some(list) = session.uia.find_by_automation_id(&root, "100", WalkLimits { max_depth: 2, max_children: 4 }) {
            session.note(&format!("w2: UIA list element: {}", uia::describe(&list)));
        }
    }
    spike.close(session, Some(hwnd));
    Ok(())
}
