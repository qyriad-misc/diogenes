//! W5: package identity. An unregistered run, registration of the identity
//! package with a self-signed certificate, a registered run, and a look at
//! File Explorer's Windows 11 context menu for the package's verb.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

use crate::harness::{Options, Session, Spike, all_top_level_windows, class_name, describe_window, foreground, window_title};
use crate::input;
use crate::uia::{self, WalkLimits};

const VERB_TITLE: &str = "Diogenes spike verb";

pub fn run(session: &Session, options: &Options) -> Result<(), String> {
    let dir = session.stage("w5", &options.msvc, &["w5-identity.exe", "diogenes_spike_shell.dll"], Some((&options.runtime, "")))?;
    let identity_dir = std::env::current_dir().map_err(|error| error.to_string())?.join("identity");

    // 1. The <msix> element is in the manifest and nothing is registered.
    session.note("--- unregistered: the manifest names an identity package that does not exist ---");
    powershell(session, "w5-before", &["-Command", "Get-AppxPackage -Name 'Diogenes.Spike' | Format-List Name, PackageFullName; 'packages named Diogenes.Spike: ' + @(Get-AppxPackage -Name 'Diogenes.Spike').Count"]);
    hello(session, "w5-unregistered", &dir);

    // 2. Register.
    session.note("--- registering the identity package ---");
    let work = session.out.join("identity-work");
    let registered = powershell(
        session,
        "w5-register",
        &["-ExecutionPolicy", "Bypass", "-File", &identity_dir.join("register.ps1").to_string_lossy(), "-ExternalLocation", &dir.to_string_lossy(), "-WorkDir", &work.to_string_lossy()],
    );
    // The signed package is small and is evidence; the unpacked content is not.
    _ = std::fs::remove_dir_all(work.join("content"));
    if !registered {
        session.note("w5: REGISTRATION FAILED; see w5-register.txt. The registered run and the verb check are skipped.");
        return Ok(());
    }

    // 3. The same exe, now with identity. WinUI is still self-contained.
    session.note("--- registered ---");
    hello(session, "w5-registered", &dir);

    // 4. The verb in File Explorer's Windows 11 context menu.
    session.note("--- File Explorer context menu ---");
    explorer_verb(session);

    // 5. Clean up, and show the exe runs unregistered again.
    session.note("--- unregistering ---");
    powershell(session, "w5-unregister", &["-ExecutionPolicy", "Bypass", "-File", &identity_dir.join("unregister.ps1").to_string_lossy()]);
    hello(session, "w5-unregistered-again", &dir);
    Ok(())
}

/// Runs Windows PowerShell with `args`, output to `<tag>.txt`. True on exit code 0.
fn powershell(session: &Session, tag: &str, args: &[&str]) -> bool {
    // Windows PowerShell 5.1, with PSModulePath removed: the workflow step that
    // runs the driver is PowerShell 7, whose module path, inherited, makes 5.1
    // load the wrong modules and lose the `Cert:` drive (run 51765708087).
    let output = Command::new("powershell.exe").env_remove("PSModulePath").arg("-NoProfile").args(args).output();
    match output {
        Ok(output) => {
            let text = format!("{}\n--- stderr ---\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            _ = std::fs::write(session.out.join(format!("{tag}.txt")), &text);
            session.note(&format!("powershell [{tag}]: {}", output.status));
            for line in text.lines().filter(|line| !line.trim().is_empty()).take(30) {
                session.note(&format!("  [{tag}] {line}"));
            }
            output.status.success()
        }
        Err(error) => {
            session.note(&format!("powershell [{tag}]: could not start: {error}"));
            false
        }
    }
}

fn hello(session: &Session, tag: &str, dir: &Path) {
    let Ok(mut spike) = Spike::launch(session, tag, dir, "w5-identity.exe", &["--no-dialog"]) else {
        session.note(&format!("{tag}: COULD NOT START"));
        return;
    };
    let ready = spike.wait_log("READY", Duration::from_secs(45));
    spike.echo(session, "IDENTITY");
    let hwnd = spike.window("DiogenesFrame", Duration::from_secs(2));
    if !ready {
        session.note(&format!("{tag}: NOT READY (exited: {:?})", spike.exited()));
        spike.echo(session, "FATAL ");
        spike.echo(session, "CRASH");
        session.note(&format!("{tag}: last log line: {}", spike.log_text().lines().last().unwrap_or("(empty log)")));
        session.shot(&format!("{tag}-not-ready"));
        spike.close(session, hwnd);
        return;
    }
    spike.echo(session, "READY");
    if let Some(hwnd) = hwnd {
        foreground(session, hwnd);
        sleep(Duration::from_millis(500));
        session.shot(tag);
        let extract = session.uia.element_from_window(hwnd).ok().and_then(|root| session.uia.find_by_automation_id(&root, "extract", WalkLimits::default()));
        match extract {
            Some(extract) => {
                let invoked = uia::invoke(&extract);
                let logged = spike.wait_log("CLICK extract", Duration::from_secs(5));
                session.note(&format!("{tag}: the island's button, through UIA Invoke -> {invoked:?}; handler ran: {logged}"));
            }
            None => session.note(&format!("{tag}: UIA DID NOT FIND id=extract")),
        }
    }
    spike.close(session, hwnd);
}

fn wait_for_window(mut matches: impl FnMut(HWND) -> bool, timeout: Duration) -> Option<HWND> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(hwnd) = all_top_level_windows().into_iter().find(|hwnd| matches(*hwnd)) {
            return Some(hwnd);
        }
        if Instant::now() >= deadline {
            return None;
        }
        sleep(Duration::from_millis(100));
    }
}

fn explorer_verb(session: &Session) {
    let folder = session.out.join("w5-files");
    _ = std::fs::create_dir_all(&folder);
    let file = folder.join("sample-archive.zip");
    _ = std::fs::write(&file, b"PK\x05\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0");
    let verb_log = PathBuf::from(std::env::var_os("TEMP").unwrap_or_default()).join("diogenes-spike-verb.log");
    _ = std::fs::remove_file(&verb_log);

    if let Err(error) = Command::new("explorer.exe").arg(&folder).spawn() {
        session.note(&format!("w5: could not start explorer.exe: {error}"));
        return;
    }
    let Some(explorer) = wait_for_window(|hwnd| class_name(hwnd) == "CabinetWClass" && window_title(hwnd).contains("w5-files"), Duration::from_secs(20)) else {
        session.note("w5: no File Explorer window for the test folder appeared within 20 s");
        session.shot("w5-no-explorer");
        return;
    };
    sleep(Duration::from_millis(2500));
    session.note(&format!("w5: explorer window {}; foreground {}", describe_window(explorer), foreground(session, explorer)));
    let limits = WalkLimits { max_depth: 30, max_children: 40 };
    // Explorer hides known extensions by default, so the item may be named
    // without ".zip". Its items view also builds its UIA tree lazily: the first
    // walk after the window opens finds no items (runs 51766937730 and
    // 51767372855), so look more than once.
    let deadline = Instant::now() + Duration::from_secs(8);
    let item = loop {
        let found = session
            .uia
            .element_from_window(explorer)
            .ok()
            .and_then(|root| session.uia.find_by_name(&root, "sample-archive", limits).or_else(|| session.uia.find_by_name(&root, "sample-archive.zip", limits)));
        if found.is_some() || Instant::now() >= deadline {
            break found;
        }
        sleep(Duration::from_millis(700));
    };
    let Some((x, y)) = item.as_ref().and_then(uia::centre) else {
        session.note("w5: UIA did not find the file's item in the Explorer window");
        session.shot("w5-explorer-no-item");
        session.uia_dump(explorer, "w5-explorer", WalkLimits { max_depth: 12, max_children: 20 });
        _ = unsafe { PostMessageW(Some(explorer), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        return;
    };
    let before: Vec<HWND> = all_top_level_windows();
    input::right_click(x, y);
    sleep(Duration::from_millis(2500));
    session.shot("w5-context-menu");

    // The Windows 11 menu is a XAML popup in its own top-level window.
    let popups: Vec<HWND> = all_top_level_windows().into_iter().filter(|hwnd| !before.contains(hwnd)).collect();
    let mut found = None;
    for (index, popup) in popups.iter().enumerate() {
        session.note(&format!("w5: new top-level window after the right-click: {}", describe_window(*popup)));
        session.uia_dump(*popup, &format!("w5-context-menu-{index}"), WalkLimits { max_depth: 20, max_children: 60 });
        if let Ok(root) = session.uia.element_from_window(*popup) {
            if let Some(element) = session.uia.find_by_name(&root, VERB_TITLE, WalkLimits { max_depth: 20, max_children: 60 }) {
                found = Some(element);
            }
        }
    }
    match &found {
        Some(element) => {
            session.note(&format!("w5: the verb IS in the Windows 11 context menu: {}", uia::describe(element)));
            if let Some((x, y)) = uia::centre(element) {
                input::click(x, y);
                sleep(Duration::from_millis(2500));
            }
        }
        None => {
            session.note(&format!("w5: no element named {VERB_TITLE:?} in the context menu ({} new window(s) inspected)", popups.len()));
            input::key(VK_ESCAPE);
        }
    }
    match std::fs::read_to_string(&verb_log) {
        Ok(text) => {
            session.note("w5: the shell extension's own log (it was loaded and called):");
            for line in text.lines().take(20) {
                session.note(&format!("  [verb] {line}"));
            }
        }
        Err(_) => session.note("w5: the shell extension wrote no log: it was never loaded"),
    }
    session.shot("w5-after-verb");
    _ = unsafe { PostMessageW(Some(explorer), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    sleep(Duration::from_millis(500));
}
