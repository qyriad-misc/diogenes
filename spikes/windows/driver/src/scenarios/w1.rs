//! W1, the seam: real keystrokes across the Win32 / island boundary.

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_A, VK_CONTROL, VK_D, VK_DELETE, VK_E, VK_ESCAPE, VK_F5, VK_F10, VK_MENU, VK_SHIFT, VK_TAB, VIRTUAL_KEY};

use crate::harness::{Options, Session, Spike, foreground, nudge_display_scale, set_apps_theme, window_rect};
use crate::input;
use crate::uia::{self, WalkLimits};

/// Which parts of the scenario a pass runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    /// Everything: Tab, accelerators, Alt, theme, DPI.
    Full,
    /// Accelerators only (to compare the two loop orders).
    Accelerators,
    /// Alt and access keys only (to try forwarding Alt from the list).
    Alt,
}

pub fn run(session: &Session, options: &Options) -> Result<(), String> {
    let dir = session.stage("w1", &options.msvc, &["w1-seam.exe"], Some((&options.runtime, "")))?;
    pass(session, &dir, "w1-seam", &[], Pass::Full)?;
    pass(session, &dir, "w1-accel-first", &["--accel-order=first"], Pass::Accelerators)?;
    pass(session, &dir, "w1-alt-forward", &["--alt=forward"], Pass::Alt)?;
    Ok(())
}

struct Seam<'a> {
    session: &'a Session,
    spike: Spike,
    hwnd: HWND,
    tag: &'a str,
}

impl Seam<'_> {
    fn pause(&self) {
        sleep(Duration::from_millis(220));
    }

    /// What UI Automation says has keyboard focus, in a few words.
    fn uia_focus(&self) -> String {
        match self.session.uia.focused() {
            Some(element) => {
                let line = uia::describe(&element);
                line.split(" rect=").next().unwrap_or(&line).to_owned()
            }
            None => "(UIA reports no focused element)".to_owned(),
        }
    }

    /// Clicks the middle of the list: focus goes to the Win32 band.
    fn click_list(&self) {
        let rect = window_rect(self.hwnd);
        input::click((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2);
        self.pause();
    }

    /// Sends a chord and reports the spike's log lines it caused.
    fn press(&mut self, what: &str, keys: &[VIRTUAL_KEY], markers: &[&str]) -> usize {
        let mark = self.spike.mark();
        input::chord(keys);
        self.pause();
        self.session.note(&format!("{}: {what}; UIA focus now: {}", self.tag, self.uia_focus()));
        self.spike.echo_since(self.session, mark, markers)
    }
}

fn pass(session: &Session, dir: &std::path::Path, tag: &str, args: &[&str], which: Pass) -> Result<(), String> {
    let mut spike = Spike::launch(session, tag, dir, "w1-seam.exe", args)?;
    if !spike.wait_log("READY", Duration::from_secs(45)) {
        session.note(&format!("{tag}: NOT READY (exited: {:?})", spike.exited()));
        spike.echo(session, "FATAL");
        spike.echo(session, "CRASH");
        session.shot(&format!("{tag}-not-ready"));
        spike.close(session, None);
        return Ok(());
    }
    let hwnd = spike.window("DiogenesFrame", Duration::from_secs(5)).ok_or("w1: READY but no frame window")?;
    sleep(Duration::from_millis(800));
    session.note(&format!("{tag}: foreground {}", foreground(session, hwnd)));
    let mut seam = Seam { session, spike, hwnd, tag };
    const FOCUS: &[&str] = &["FOCUS", "SEAM"];
    const ACCEL: &[&str] = &["ACCEL", "CLICK"];

    if which == Pass::Full {
        session.shot(tag);
        session.uia_dump(hwnd, tag, WalkLimits { max_depth: 12, max_children: 8 });

        session.note(&format!("{tag}: --- Tab forward, eight times, starting in the list ---"));
        seam.click_list();
        for step in 1..=8 {
            seam.press(&format!("Tab #{step}"), &[VK_TAB], FOCUS);
        }
        session.shot(&format!("{tag}-after-tab"));
        session.note(&format!("{tag}: --- Shift+Tab, eight times ---"));
        for step in 1..=8 {
            seam.press(&format!("Shift+Tab #{step}"), &[VK_SHIFT, VK_TAB], FOCUS);
        }
    }

    if which == Pass::Full || which == Pass::Accelerators {
        session.note(&format!("{tag}: --- accelerators; each line below should show exactly one ACCEL ---"));
        seam.click_list();
        let n = seam.press("Ctrl+E with focus in the list", &[VK_CONTROL, VK_E], ACCEL);
        session.note(&format!("{tag}: => {n} line(s)"));
        seam.press("F5 with focus in the list", &[VK_F5], ACCEL);
        seam.press("Tab (into the status island)", &[VK_TAB], FOCUS);
        let n = seam.press("Ctrl+E with focus in the status island", &[VK_CONTROL, VK_E], ACCEL);
        session.note(&format!("{tag}: => {n} line(s)"));
        seam.press("F5 with focus in the status island", &[VK_F5], ACCEL);
        seam.press("Tab (wraps into the command island)", &[VK_TAB], FOCUS);
        let n = seam.press("Ctrl+E with focus on a command button", &[VK_CONTROL, VK_E], ACCEL);
        session.note(&format!("{tag}: => {n} line(s)"));
        seam.press("Ctrl+A with focus on a command button (not a text input: should fire)", &[VK_CONTROL, VK_A], ACCEL);
        seam.press("Delete with focus on a command button (should fire)", &[VK_DELETE], ACCEL);

        // Into the text box: click it, type, then the text-editing chords.
        let filter = session.uia.element_from_window(hwnd).ok().and_then(|root| session.uia.find_by_automation_id(&root, "filter", WalkLimits::default())).and_then(|element| uia::centre(&element));
        match filter {
            Some((x, y)) => {
                input::click(x, y);
                seam.pause();
                input::text("abc");
                seam.pause();
                session.note(&format!("{tag}: typed \"abc\" into the filter box; UIA focus now: {}", seam.uia_focus()));
                seam.press("Ctrl+A in the text box (should abstain; the box selects its text)", &[VK_CONTROL, VK_A], ACCEL);
                seam.press("Delete in the text box (should abstain; the box deletes)", &[VK_DELETE], ACCEL);
                let n = seam.press("Ctrl+E in the text box (should fire once)", &[VK_CONTROL, VK_E], ACCEL);
                session.note(&format!("{tag}: => {n} line(s)"));
                session.shot(&format!("{tag}-text-box"));
            }
            None => session.note(&format!("{tag}: UIA found no id=filter with a non-empty rectangle")),
        }
    }

    if which == Pass::Full || which == Pass::Alt {
        session.note(&format!("{tag}: --- Alt and access keys ---"));
        seam.click_list();
        seam.press("Alt tapped with focus in the list", &[VK_MENU], &["FOCUS", "SEAM", "CLICK"]);
        sleep(Duration::from_millis(500));
        session.shot(&format!("{tag}-alt-from-list"));
        seam.press("E (the Extract access key) after that Alt", &[VK_E], &["FOCUS", "SEAM", "CLICK"]);
        seam.press("Esc", &[VK_ESCAPE], FOCUS);
        seam.press("Esc", &[VK_ESCAPE], FOCUS);

        seam.click_list();
        let n = seam.press("Alt+E as a chord with focus in the list", &[VK_MENU, VK_E], &["CLICK"]);
        session.note(&format!("{tag}: => {n} CLICK line(s)"));
        seam.press("Esc", &[VK_ESCAPE], FOCUS);

        seam.click_list();
        seam.press("F10 with focus in the list (the ruling's fallback)", &[VK_F10], FOCUS);
        seam.press("Esc", &[VK_ESCAPE], FOCUS);

        // Now with focus genuinely inside the command island (Shift+Tab from
        // the list lands on its last control, the filter box).
        seam.click_list();
        seam.press("Shift+Tab (into the command island)", &[VK_SHIFT, VK_TAB], FOCUS);
        seam.press("Alt tapped with focus in the command island", &[VK_MENU], &["FOCUS", "SEAM", "CLICK"]);
        sleep(Duration::from_millis(500));
        session.shot(&format!("{tag}-alt-from-island"));
        let n = seam.press("E after Alt, focus in the command island", &[VK_E], &["CLICK"]);
        session.note(&format!("{tag}: => {n} CLICK line(s)"));
        seam.press("Esc", &[VK_ESCAPE], FOCUS);
        let n = seam.press("Alt+D as a chord with focus in the command island", &[VK_MENU, VK_D], &["CLICK"]);
        session.note(&format!("{tag}: => {n} CLICK line(s)"));
        seam.press("Esc", &[VK_ESCAPE], FOCUS);
    }

    if which == Pass::Full {
        session.note(&format!("{tag}: --- live theme switch ---"));
        seam.click_list();
        let mark = seam.spike.mark();
        set_apps_theme(session, true);
        sleep(Duration::from_millis(2500));
        session.shot(&format!("{tag}-dark"));
        seam.spike.echo_since(session, mark, &["THEME", "DWMWA", "SetWindowTheme"]);
        let mark = seam.spike.mark();
        set_apps_theme(session, false);
        sleep(Duration::from_millis(2500));
        session.shot(&format!("{tag}-light-again"));
        seam.spike.echo_since(session, mark, &["THEME"]);

        session.note(&format!("{tag}: --- DPI change ---"));
        let mark = seam.spike.mark();
        nudge_display_scale(session, 1);
        sleep(Duration::from_millis(3000));
        session.note(&format!("{tag}: window dpi now {}", unsafe { GetDpiForWindow(hwnd) }));
        session.shot(&format!("{tag}-dpi-up"));
        seam.spike.echo_since(session, mark, &["DPI", "DwmExtend"]);
        nudge_display_scale(session, -1);
        sleep(Duration::from_millis(3000));
        session.note(&format!("{tag}: window dpi back to {}", unsafe { GetDpiForWindow(hwnd) }));
        session.shot(&format!("{tag}-dpi-back"));
    }

    let Seam { mut spike, .. } = seam;
    spike.close(session, Some(hwnd));
    spike.echo(session, "CRASH");
    Ok(())
}
