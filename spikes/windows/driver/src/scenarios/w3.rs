//! W3: drag virtual files out of the list with real mouse input, onto a test
//! target in another process and onto the desktop (the shell's own target).

use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::VK_SHIFT;

use windows::Win32::UI::WindowsAndMessaging::{SW_MINIMIZE, ShowWindow};

use crate::harness::{Options, Session, Spike, all_top_level_windows, class_name, foreground, window_rect};
use crate::input;

pub fn run(session: &Session, options: &Options) -> Result<(), String> {
    // No runtime staged: drag and drop is Win32 and OLE only.
    let dir = session.stage("w3", &options.msvc, &["w3-drag.exe"], None)?;
    to_test_target(session, &dir, "ui")?;
    to_test_target(session, &dir, "mta")?;
    // The runner's own console window covers most of the desktop; out of the way.
    for hwnd in all_top_level_windows() {
        if class_name(hwnd) == "CASCADIA_HOSTING_WINDOW_CLASS" {
            session.note(&format!("w3: minimising {}", crate::harness::describe_window(hwnd)));
            _ = unsafe { ShowWindow(hwnd, SW_MINIMIZE) };
        }
    }
    sleep(Duration::from_millis(800));
    to_desktop(session, &dir, "ui")?;
    to_desktop(session, &dir, "mta")?;
    Ok(())
}

/// Starts the source, selects rows 2 and 3, and returns the screen point of row 2.
fn source_with_selection(session: &Session, dir: &std::path::Path, tag: &str, stream: &str) -> Result<Option<(Spike, (i32, i32))>, String> {
    let argument = format!("--stream={stream}");
    let mut source = Spike::launch(session, tag, dir, "w3-drag.exe", &[&argument])?;
    if !source.wait_log("READY", Duration::from_secs(30)) {
        session.note(&format!("{tag}: source NOT READY"));
        source.echo(session, "FATAL");
        source.echo(session, "CRASH");
        return Ok(None);
    }
    let hwnd = source.window("DiogenesFrame", Duration::from_secs(5)).ok_or("w3: source has no frame window")?;
    session.note(&format!("{tag}: source foreground {}", foreground(session, hwnd)));
    let rect = window_rect(hwnd);
    let row = |index: i32| (rect.left + 8 + 100, rect.top + 31 + 24 + 19 * index + 9);
    let (x, y) = row(2);
    input::click(x, y);
    input::key_down(VK_SHIFT);
    let (x3, y3) = row(3);
    input::click(x3, y3);
    input::key_up(VK_SHIFT);
    sleep(Duration::from_millis(200));
    Ok(Some((source, (x, y))))
}

fn echo_source(session: &Session, source: &Spike) {
    for marker in ["LVN_BEGINDRAG", "DRAG", "DATAOBJ GetData", "DATAOBJ GetAsync", "DATAOBJ Start", "DATAOBJ End", "STREAM", "PRODUCER", "TICK", "TRANSFER", "CRASH"] {
        source.echo(session, marker);
    }
    session.note(&format!("  [{}] {} DATAOBJ SetData calls (the drag helper's own formats)", source.tag, source.count("DATAOBJ SetData")));
}

fn to_test_target(session: &Session, dir: &std::path::Path, stream: &str) -> Result<(), String> {
    session.note(&format!("--- drop on the test target, stream object living on: {stream} ---"));
    let target_tag = format!("w3-target-{stream}");
    let mut target = Spike::launch(session, &target_tag, dir, "w3-drag.exe", &["--target"])?;
    if !target.wait_log("READY target", Duration::from_secs(30)) {
        session.note("w3: target NOT READY");
        target.echo(session, "FATAL");
        return Ok(());
    }
    let target_hwnd = target.window("DiogenesFrame", Duration::from_secs(5)).ok_or("w3: target has no frame window")?;
    let source_tag = format!("w3-source-{stream}");
    let Some((mut source, from)) = source_with_selection(session, dir, &source_tag, stream)? else {
        return Ok(());
    };
    let rect = window_rect(target_hwnd);
    let to = ((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2);
    session.note(&format!("w3: dragging from {from:?} to {to:?}, holding 1.5 s over the target before releasing"));
    // Hold over the target: a source that produced contents before the drop
    // would show its producer starting during this pause.
    input::drag(from, to, 30, Duration::from_millis(1500));
    session.note("w3: mouse button released");
    let dropped = target.wait_log("TARGET DROP COMPLETE", Duration::from_secs(40));
    let transferred = source.wait_log("TRANSFER ALL DONE", Duration::from_secs(10));
    session.note(&format!("w3 [{stream}]: target finished reading: {dropped}; source saw every stream read to the end: {transferred}"));
    session.shot(&format!("w3-{stream}-after-drop"));
    echo_source(session, &source);
    target.echo(session, "TARGET");
    target.echo(session, "CRASH");
    let source_hwnd = source.window("DiogenesFrame", Duration::from_secs(1));
    source.close(session, source_hwnd);
    target.close(session, Some(target_hwnd));
    Ok(())
}

/// The real thing: Explorer's desktop as the drop target.
fn to_desktop(session: &Session, dir: &std::path::Path, stream: &str) -> Result<(), String> {
    session.note(&format!("--- drop on the desktop (the shell's own drop target), stream object living on: {stream} ---"));
    let desktop = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Desktop");
    let expected: Vec<PathBuf> = ["entry-0000002.dat", "entry-0000003.dat"].iter().map(|name| desktop.join(name)).collect();
    for file in &expected {
        _ = std::fs::remove_file(file);
    }
    let tag = format!("w3-source-desktop-{stream}");
    let Some((mut source, from)) = source_with_selection(session, dir, &tag, stream)? else {
        return Ok(());
    };
    // Bare wallpaper on the runner's 1024x768 desktop, right of the source window.
    let to = (800, 420);
    session.shot(&format!("w3-desktop-{stream}-before"));
    input::drag(from, to, 30, Duration::from_millis(1500));
    session.note(&format!("w3: dropped at {to:?} on the desktop"));
    let transferred = source.wait_log("TRANSFER ALL DONE", Duration::from_secs(45));
    sleep(Duration::from_millis(1500));
    session.shot(&format!("w3-desktop-{stream}-after"));
    echo_source(session, &source);
    for file in &expected {
        match std::fs::metadata(file) {
            Ok(metadata) => session.note(&format!("w3 [desktop]: {} exists, {} bytes (3145728 expected)", file.display(), metadata.len())),
            Err(error) => session.note(&format!("w3 [desktop]: {} is NOT there: {error}", file.display())),
        }
        _ = std::fs::remove_file(file);
    }
    session.note(&format!("w3 [desktop, {stream}]: source saw every stream read to the end: {transferred}"));
    let hwnd = source.window("DiogenesFrame", Duration::from_secs(1));
    source.close(session, hwnd);
    Ok(())
}
