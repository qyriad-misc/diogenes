//! Synthetic input through `SendInput`: the same path real hardware takes
//! after the driver, so focus, accelerators and drag loops see ordinary input.

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT, MOUSE_EVENT_FLAGS, SendInput,
    VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN};

/// Pause after each injected event so the target's message loop keeps up.
const SETTLE: Duration = Duration::from_millis(40);

fn send(inputs: &[INPUT]) -> u32 {
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
    sleep(SETTLE);
    sent
}

fn key_event(key: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: key, dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() }, ..Default::default() } },
    }
}

/// Presses the keys in order and releases them in reverse: `chord(&[VK_CONTROL, VK_E])`.
/// Returns how many events the system accepted (0 means input injection is blocked).
pub fn chord(keys: &[VIRTUAL_KEY]) -> u32 {
    let mut sent = 0;
    for key in keys {
        sent += send(&[key_event(*key, false)]);
    }
    for key in keys.iter().rev() {
        sent += send(&[key_event(*key, true)]);
    }
    sent
}

pub fn key(key: VIRTUAL_KEY) -> u32 {
    chord(&[key])
}

pub fn key_down(key: VIRTUAL_KEY) -> u32 {
    send(&[key_event(key, false)])
}

pub fn key_up(key: VIRTUAL_KEY) -> u32 {
    send(&[key_event(key, true)])
}

/// Types text as Unicode packets (`VK_PACKET`), independent of keyboard layout.
pub fn text(text: &str) {
    for unit in text.encode_utf16() {
        for up in [false, true] {
            let flags = if up { KEYEVENTF_UNICODE | KEYEVENTF_KEYUP } else { KEYEVENTF_UNICODE };
            send(&[INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wScan: unit, dwFlags: flags, ..Default::default() } } }]);
        }
    }
}

fn mouse_event(flags: MOUSE_EVENT_FLAGS, position: Option<(i32, i32)>) -> INPUT {
    let (mut dx, mut dy, mut flags) = (0, 0, flags);
    if let Some((x, y)) = position {
        // Absolute coordinates are 0..=65535 across the virtual desktop.
        let (left, top, width, height) =
            unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN)) };
        dx = ((x - left) as i64 * 65535 / (width.max(2) - 1) as i64) as i32;
        dy = ((y - top) as i64 * 65535 / (height.max(2) - 1) as i64) as i32;
        flags |= MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK;
    }
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, dwFlags: flags, ..Default::default() } } }
}

pub fn mouse_move(x: i32, y: i32) -> u32 {
    send(&[mouse_event(Default::default(), Some((x, y)))])
}

pub fn left_down() -> u32 {
    send(&[mouse_event(MOUSEEVENTF_LEFTDOWN, None)])
}

pub fn left_up() -> u32 {
    send(&[mouse_event(MOUSEEVENTF_LEFTUP, None)])
}

pub fn click(x: i32, y: i32) -> u32 {
    mouse_move(x, y) + left_down() + left_up()
}

pub fn right_click(x: i32, y: i32) -> u32 {
    mouse_move(x, y) + send(&[mouse_event(MOUSEEVENTF_RIGHTDOWN, None)]) + send(&[mouse_event(MOUSEEVENTF_RIGHTUP, None)])
}

/// A drag the way a hand does it: press, move in small steps, release.
pub fn drag(from: (i32, i32), to: (i32, i32), steps: i32, hold_before_release: Duration) {
    mouse_move(from.0, from.1);
    left_down();
    for step in 1..=steps {
        let x = from.0 + (to.0 - from.0) * step / steps;
        let y = from.1 + (to.1 - from.1) * step / steps;
        mouse_move(x, y);
    }
    sleep(hold_before_release);
    left_up();
}
