//! W4: the prompt frame. Modality, focus on open, Enter and Esc, typing.

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{IsWindowEnabled, VK_2, VK_ESCAPE, VK_RETURN, VK_TAB};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, PostMessageW, WM_APP};

use crate::harness::{Options, Session, Spike, describe_window, foreground, window_rect, window_title};
use crate::input;
use crate::uia::{self, WalkLimits};

/// `spike::prompt::WM_APP_OPEN_PROMPT`.
const WM_APP_OPEN_PROMPT: u32 = WM_APP + 3;

pub fn run(session: &Session, options: &Options) -> Result<(), String> {
    let dir = session.stage("w4", &options.msvc, &["w4-prompt.exe"], Some((&options.runtime, "")))?;
    pass(session, &dir, "w4-prompt", &[])?;
    // The other way to put focus in the box when the prompt opens.
    pass(session, &dir, "w4-element-focus", &["--open-focus=element"])?;
    Ok(())
}

fn uia_focus(session: &Session) -> String {
    match session.uia.focused() {
        Some(element) => {
            let line = uia::describe(&element);
            line.split(" rect=").next().unwrap_or(&line).to_owned()
        }
        None => "(UIA reports no focused element)".to_owned(),
    }
}

/// Opens the prompt and returns its window.
fn open(session: &Session, spike: &mut Spike, owner: HWND, tag: &str) -> Option<HWND> {
    let before = spike.count("PROMPT open");
    _ = unsafe { PostMessageW(Some(owner), WM_APP_OPEN_PROMPT, WPARAM(0), LPARAM(0)) };
    if !spike.wait_count("PROMPT open", before + 1, Duration::from_secs(10)) {
        session.note(&format!("{tag}: the prompt DID NOT OPEN"));
        spike.echo(session, "FATAL");
        spike.echo(session, "CRASH");
        return None;
    }
    sleep(Duration::from_millis(900));
    let prompt = spike.windows().into_iter().find(|hwnd| window_title(*hwnd) == "Password required");
    session.note(&format!(
        "{tag}: prompt open: {}; foreground: {}; owner enabled: {}; UIA focus: {}",
        prompt.map(describe_window).unwrap_or_else(|| "(window not found)".to_owned()),
        describe_window(unsafe { GetForegroundWindow() }),
        unsafe { IsWindowEnabled(owner) }.as_bool(),
        uia_focus(session)
    ));
    prompt
}

fn pass(session: &Session, dir: &std::path::Path, tag: &str, args: &[&str]) -> Result<(), String> {
    let mut spike = Spike::launch(session, tag, dir, "w4-prompt.exe", args)?;
    if !spike.wait_log("READY", Duration::from_secs(45)) {
        session.note(&format!("{tag}: NOT READY (exited: {:?})", spike.exited()));
        spike.echo(session, "FATAL");
        spike.echo(session, "CRASH");
        spike.close(session, None);
        return Ok(());
    }
    let owner = spike.window("DiogenesFrame", Duration::from_secs(5)).ok_or("w4: READY but no frame window")?;
    session.note(&format!("{tag}: foreground {}", foreground(session, owner)));
    let owner_rect = window_rect(owner);
    // A list row near the top-left of the owner: outside the centred prompt.
    let owner_row = (owner_rect.left + 120, owner_rect.top + 31 + 24 + 19 * 2 + 9);

    // 1. Open; is focus in the password box without any click? Type; is the owner dead? Enter.
    session.note(&format!("{tag}: --- open, type, Enter ---"));
    if let Some(prompt) = open(session, &mut spike, owner, tag) {
        session.shot(&format!("{tag}-open"));
        session.uia_dump(prompt, &format!("{tag}-prompt"), WalkLimits::default());
        let mark = spike.mark();
        // Unicode packets for most of it, one real virtual key at the end, so
        // both input paths (WM_CHAR from VK_PACKET, WM_KEYDOWN + TranslateMessage) are used.
        input::text("hunter");
        input::key(VK_2);
        let typed = spike.wait_log("value \"hunter2\"", Duration::from_secs(5));
        session.note(&format!("{tag}: typed \"hunter2\" with no click first; the PasswordBox received it: {typed}"));
        spike.echo_since(session, mark, &["PASSWORD", "FOCUS"]);
        session.shot(&format!("{tag}-typed"));

        let mark = spike.mark();
        input::click(owner_row.0, owner_row.1);
        sleep(Duration::from_millis(500));
        let owner_took_input = spike.echo_since(session, mark, &["OWNER"]);
        session.note(&format!(
            "{tag}: clicked the owner's list at {owner_row:?} while the prompt was open: {owner_took_input} owner input line(s) (0 expected); foreground: {}",
            describe_window(unsafe { GetForegroundWindow() })
        ));
        // The click on the disabled owner may have moved focus out of the box; say so, then go back in.
        session.note(&format!("{tag}: UIA focus after that click: {}", uia_focus(session)));
        let mark = spike.mark();
        input::key(VK_RETURN);
        let accepted = spike.wait_log("PROMPT accepted", Duration::from_secs(5));
        session.note(&format!("{tag}: Enter accepted the prompt: {accepted}"));
        spike.echo_since(session, mark, &["PROMPT", "prompt:"]);
        if !accepted {
            // Enter did not get there (focus was lost?): click into the prompt and try again.
            let rect = window_rect(prompt);
            input::click((rect.left + rect.right) / 2, rect.top + 14);
            sleep(Duration::from_millis(300));
            input::key(VK_RETURN);
            let accepted = spike.wait_log("PROMPT accepted", Duration::from_secs(5));
            session.note(&format!("{tag}: after clicking the prompt's caption, Enter accepted: {accepted}; UIA focus: {}", uia_focus(session)));
            spike.echo_since(session, mark, &["PROMPT", "prompt:"]);
        }
        sleep(Duration::from_millis(500));
        let mark = spike.mark();
        input::click(owner_row.0, owner_row.1);
        sleep(Duration::from_millis(500));
        let alive = spike.echo_since(session, mark, &["OWNER"]);
        session.note(&format!("{tag}: after the prompt closed, the owner takes input again: {} ({alive} line(s))", alive > 0));
    }

    // 2. Open, type, Esc.
    session.note(&format!("{tag}: --- open, type, Esc ---"));
    if open(session, &mut spike, owner, tag).is_some() {
        let mark = spike.mark();
        input::text("x");
        sleep(Duration::from_millis(300));
        input::key(VK_ESCAPE);
        let cancelled = spike.wait_log("PROMPT cancelled", Duration::from_secs(5));
        session.note(&format!("{tag}: Esc cancelled the prompt: {cancelled}"));
        spike.echo_since(session, mark, &["PROMPT", "PASSWORD", "prompt:"]);
        if !cancelled {
            session.shot(&format!("{tag}-esc-did-nothing"));
        }
    }

    // 3. Open, Tab through it (the island is the whole client area: where does
    //    Tab go from the last control?), then OK through UI Automation.
    session.note(&format!("{tag}: --- open, Tab x5, then Invoke OK ---"));
    if spike.count("PROMPT open") == spike.count("PROMPT closed") {
        if let Some(prompt) = open(session, &mut spike, owner, tag) {
            for step in 1..=5 {
                input::key(VK_TAB);
                sleep(Duration::from_millis(250));
                session.note(&format!("{tag}: Tab #{step}; UIA focus: {}", uia_focus(session)));
            }
            let before = spike.count("PROMPT accepted");
            let ok = session.uia.element_from_window(prompt).ok().and_then(|root| session.uia.find_by_automation_id(&root, "ok", WalkLimits::default()));
            match ok {
                Some(ok) => {
                    let invoked = uia::invoke(&ok);
                    let accepted = spike.wait_count("PROMPT accepted", before + 1, Duration::from_secs(5));
                    session.note(&format!("{tag}: UIA Invoke on id=ok -> {invoked:?}; accepted: {accepted}"));
                }
                None => session.note(&format!("{tag}: UIA DID NOT FIND id=ok in the prompt")),
            }
        }
    } else {
        session.note(&format!("{tag}: a prompt is still open from the previous step; skipping"));
    }
    sleep(Duration::from_millis(400));
    session.shot(&format!("{tag}-after"));
    spike.echo(session, "CRASH");
    spike.close(session, Some(owner));
    Ok(())
}
