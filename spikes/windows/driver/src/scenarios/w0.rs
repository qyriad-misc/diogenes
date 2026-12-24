//! W0, "hello": does a frame with one island and the virtual list-view start,
//! show, and expose the island's content to UI Automation, in each build and
//! each runtime layout?

use std::thread::sleep;
use std::time::Duration;

use crate::harness::{Options, Session, Spike, foreground};
use crate::input;
use crate::uia::{self, WalkLimits};

pub fn run(session: &Session, options: &Options) -> Result<(), String> {
    let exes = ["w0-hello.exe", "w0-hello-subdir.exe"];

    // 1. MSVC build, runtime beside the exe (windows-reactor-setup's layout).
    let beside = session.stage("msvc", &options.msvc, &exes, Some((&options.runtime, "")))?;
    hello(session, "w0-msvc", &beside, "w0-hello.exe", &[])?;

    // 2. MSVC build, runtime in winappsdk\ (decision 0005 D8's drawing).
    let subdir = session.stage("msvc-subdir", &options.msvc, &exes, Some((&options.runtime, "winappsdk")))?;
    hello(session, "w0-msvc-subdir", &subdir, "w0-hello-subdir.exe", &[])?;

    // 3. The exe cross-built on Linux for gnullvm, runtime beside it.
    match &options.gnullvm {
        Some(gnullvm) => {
            let dir = session.stage("gnullvm", gnullvm, &exes, Some((&options.runtime, "")))?;
            hello(session, "w0-gnullvm", &dir, "w0-hello.exe", &[])?;
        }
        None => session.note("w0-gnullvm: SKIPPED, no --gnullvm directory was given"),
    }

    // 4. No runtime at all: the same exe must start, say precisely what is
    //    missing, and exit non-zero (D2 step 5, D3).
    let bare = session.stage("bare", &options.msvc, &exes, None)?;
    let mut absent = Spike::launch(session, "w0-absent", &bare, "w0-hello.exe", &["--no-dialog"])?;
    let code = absent.wait_exit(Duration::from_secs(20));
    session.note(&format!("w0-absent: exit code {code:?} (3 expected)"));
    absent.echo(session, "FATAL");
    if code.is_none() {
        session.shot("w0-absent-still-running");
    }
    drop(absent);

    // 5. No runtime, classic chrome: the frame and the list must not need it.
    hello(session, "w0-classic", &bare, "w0-hello.exe", &["--windows-chrome=classic"])?;
    Ok(())
}

fn hello(session: &Session, tag: &str, dir: &std::path::Path, exe: &str, args: &[&str]) -> Result<(), String> {
    let mut spike = Spike::launch(session, tag, dir, exe, args)?;
    let ready = spike.wait_log("READY", Duration::from_secs(45));
    let hwnd = spike.window("DiogenesFrame", Duration::from_secs(2));
    if !ready {
        session.note(&format!("{tag}: NOT READY within 45s (exited: {:?}); window: {hwnd:?}", spike.exited()));
        spike.echo(session, "FATAL");
        session.shot(&format!("{tag}-not-ready"));
        if let Some(hwnd) = hwnd {
            session.uia_dump(hwnd, &format!("{tag}-not-ready"), WalkLimits::default());
        }
        spike.close(session, hwnd);
        return Ok(());
    }
    spike.echo(session, "READY");
    let Some(hwnd) = hwnd else {
        session.note(&format!("{tag}: READY but no visible DiogenesFrame window was found"));
        session.shot(&format!("{tag}-no-window"));
        spike.close(session, None);
        return Ok(());
    };
    spike.wait_log("MEMORY", Duration::from_secs(6));
    spike.echo(session, "MEMORY");
    spike.echo(session, "LVN_GETDISPINFO");
    spike.echo(session, "OnLaunched");

    let front = foreground(session, hwnd);
    session.note(&format!("{tag}: foreground {front}"));
    sleep(Duration::from_millis(500));
    session.shot(tag);
    session.uia_dump(hwnd, tag, WalkLimits::default());

    if !args.iter().any(|arg| arg.contains("classic")) {
        let root = session.uia.element_from_window(hwnd)?;
        // Through UI Automation's Invoke pattern ...
        match session.uia.find_by_automation_id(&root, "extract", WalkLimits::default()) {
            Some(extract) => {
                let invoked = uia::invoke(&extract);
                let logged = spike.wait_log("CLICK extract", Duration::from_secs(5));
                session.note(&format!("{tag}: UIA found id=extract; Invoke -> {invoked:?}; spike logged the click: {logged}"));
            }
            None => session.note(&format!("{tag}: UIA DID NOT FIND an element with AutomationId \"extract\"")),
        }
        // ... and through the mouse.
        match session.uia.find_by_automation_id(&root, "add", WalkLimits::default()).and_then(|add| uia::centre(&add)) {
            Some((x, y)) => {
                let sent = input::click(x, y);
                let logged = spike.wait_log("CLICK add", Duration::from_secs(5));
                session.note(&format!("{tag}: mouse click at ({x},{y}) on id=add: {sent} input events accepted; spike logged the click: {logged}"));
            }
            None => session.note(&format!("{tag}: UIA DID NOT FIND an element with AutomationId \"add\"")),
        }
        session.shot(&format!("{tag}-after-clicks"));
    }
    let code = spike.close(session, Some(hwnd));
    if code != Some(0) {
        session.note(&format!("{tag}: UNEXPECTED exit code {code:?}"));
    }
    spike.echo(session, "runtime: ");
    Ok(())
}
