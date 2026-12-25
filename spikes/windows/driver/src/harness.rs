//! What every scenario shares: the output directory, launching a spike with
//! its log captured, waiting for log markers, finding its window, closing it.

use std::cell::Cell;
use std::fs::{self, File};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetProcessDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, HWND_BROADCAST, SMTO_ABORTIFHUNG, SPIF_UPDATEINIFILE, SYSTEM_PARAMETERS_INFO_ACTION, SendMessageTimeoutW, SystemParametersInfoW,
    WM_SETTINGCHANGE, GetForegroundWindow, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SW_RESTORE,
    SetForegroundWindow, ShowWindow, WM_CLOSE,
};
use windows::core::BOOL;

use crate::uia::{Uia, WalkLimits};
use crate::{capture, input, scenarios};

#[derive(Debug)]
pub struct Options {
    pub scenario: String,
    /// Spike executables built for `x86_64-pc-windows-msvc`.
    pub msvc: PathBuf,
    /// Spike executables cross-built for `x86_64-pc-windows-gnullvm`, if any.
    pub gnullvm: Option<PathBuf>,
    /// The staged Windows App Runtime files.
    pub runtime: PathBuf,
    pub out: PathBuf,
}

pub fn main() -> ExitCode {
    let options = match parse_options() {
        Ok(options) => options,
        Err(error) => {
            eprintln!("spike-driver: {error}");
            return ExitCode::from(2);
        }
    };
    // Real pixels for screenshots, window rectangles and SendInput coordinates.
    _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let session = match Session::new(&options.out) {
        Ok(session) => session,
        Err(error) => {
            eprintln!("spike-driver: {error}");
            return ExitCode::from(2);
        }
    };
    let (width, height) = capture::screen_size();
    session.note(&format!("driver: scenario {}; screen {width}x{height}; system dpi {}", options.scenario, unsafe { GetDpiForSystem() }));
    session.note(&format!("driver: foreground window at start: {}", describe_window(unsafe { GetForegroundWindow() })));

    let result = match options.scenario.as_str() {
        "w0" => scenarios::w0::run(&session, &options),
        "w1" => scenarios::w1::run(&session, &options),
        "w2" => scenarios::w2::run(&session, &options),
        "w3" => scenarios::w3::run(&session, &options),
        "w4" => scenarios::w4::run(&session, &options),
        "w5" => scenarios::w5::run(&session, &options),
        other => Err(format!("unknown scenario {other:?}")),
    };
    match result {
        Ok(()) => {
            session.note("driver: scenario finished");
            ExitCode::SUCCESS
        }
        Err(error) => {
            session.note(&format!("driver: SCENARIO ABORTED: {error}"));
            session.shot("aborted");
            ExitCode::FAILURE
        }
    }
}

fn parse_options() -> Result<Options, String> {
    let mut args = std::env::args().skip(1);
    let scenario = args.next().ok_or("usage: spike-driver <scenario> --msvc DIR [--gnullvm DIR] --runtime DIR --out DIR")?;
    let (mut msvc, mut gnullvm, mut runtime, mut out) = (None, None, None, None);
    while let Some(flag) = args.next() {
        let value = PathBuf::from(args.next().ok_or_else(|| format!("{flag} needs a value"))?);
        match flag.as_str() {
            "--msvc" => msvc = Some(value),
            "--gnullvm" => gnullvm = Some(value),
            "--runtime" => runtime = Some(value),
            "--out" => out = Some(value),
            other => return Err(format!("unknown argument {other:?}")),
        }
    }
    Ok(Options {
        scenario,
        msvc: absolute(msvc.ok_or("--msvc is required")?)?,
        gnullvm: gnullvm.filter(|dir| dir.join("w0-hello.exe").is_file()).map(absolute).transpose()?,
        runtime: absolute(runtime.ok_or("--runtime is required")?)?,
        out: out.ok_or("--out is required")?,
    })
}

fn absolute(path: PathBuf) -> Result<PathBuf, String> {
    std::path::absolute(&path).map_err(|error| format!("resolve {}: {error}", path.display()))
}

/// One driver run: where evidence goes.
pub struct Session {
    pub out: PathBuf,
    notes: File,
    pub uia: Uia,
    started: Instant,
    shots: Cell<u32>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session").field("out", &self.out).finish_non_exhaustive()
    }
}

impl Session {
    fn new(out: &Path) -> Result<Self, String> {
        fs::create_dir_all(out).map_err(|error| format!("create {}: {error}", out.display()))?;
        // `absolute`, not `canonicalize`: the latter yields a verbatim `\\?\` path on
        // Windows, which then becomes a child's current directory and its
        // `SPIKE_LOG`, and not every API a spike calls accepts those.
        let out = std::path::absolute(out).map_err(|error| format!("resolve {}: {error}", out.display()))?;
        let notes = File::create(out.join("driver.log")).map_err(|error| format!("create driver.log: {error}"))?;
        Ok(Self { out, notes, uia: Uia::new()?, started: Instant::now(), shots: Cell::new(0) })
    }

    /// A line in `driver.log` and on stdout.
    pub fn note(&self, text: &str) {
        let line = format!("[{:>8.2}s] {text}\n", self.started.elapsed().as_secs_f64());
        print!("{line}");
        _ = std::io::stdout().flush();
        _ = (&self.notes).write_all(line.as_bytes());
    }

    /// Full-screen screenshot named `NN-<name>.png`, numbered in the order taken.
    pub fn shot(&self, name: &str) {
        let number = self.shots.get() + 1;
        self.shots.set(number);
        let file = format!("{number:02}-{name}.png");
        match capture::screenshot(&self.out.join(&file)) {
            Ok(()) => self.note(&format!("screenshot: {file}")),
            Err(error) => self.note(&format!("screenshot {file} FAILED: {error}")),
        }
    }

    /// Writes the UI Automation control view under `hwnd` to `<name>.uia.txt`.
    pub fn uia_dump(&self, hwnd: HWND, name: &str, limits: WalkLimits) {
        let file = format!("{name}.uia.txt");
        let text = match self.uia.element_from_window(hwnd) {
            Ok(root) => self.uia.dump(&root, limits),
            Err(error) => format!("UIA DUMP FAILED: {error}\n"),
        };
        let lines = text.lines().count();
        match fs::write(self.out.join(&file), text) {
            Ok(()) => self.note(&format!("uia: {file} ({lines} elements)")),
            Err(error) => self.note(&format!("uia: writing {file} FAILED: {error}")),
        }
    }

    /// Builds `<out>/stage/<name>` holding the given exes and, optionally, the
    /// runtime in the exe directory (`Some("")`) or in a subdirectory of it.
    pub fn stage(&self, name: &str, exe_dir: &Path, exes: &[&str], runtime: Option<(&Path, &str)>) -> Result<PathBuf, String> {
        // Beside, not inside, the evidence directory: staged trees are large and are not evidence.
        let dir = self.out.parent().unwrap_or(&self.out).join("_stage").join(name);
        fs::create_dir_all(&dir).map_err(|error| format!("create {}: {error}", dir.display()))?;
        for exe in exes {
            link_or_copy(&exe_dir.join(exe), &dir.join(exe))?;
            // MSVC builds have their debug info in `<name with underscores>.pdb`;
            // the spikes' crash handler symbolises its backtrace from it.
            let pdb = exe.replace('-', "_").replace(".exe", ".pdb");
            if exe_dir.join(&pdb).is_file() {
                link_or_copy(&exe_dir.join(&pdb), &dir.join(&pdb))?;
            }
        }
        if let Some((runtime, sub)) = runtime {
            let files = copy_tree(runtime, &dir.join(sub))?;
            self.note(&format!("stage {name}: {} exe(s), runtime ({files} files) in {:?}", exes.len(), if sub.is_empty() { "." } else { sub }));
        } else {
            self.note(&format!("stage {name}: {} exe(s), NO runtime", exes.len()));
        }
        Ok(dir)
    }
}

pub fn link_or_copy(from: &Path, to: &Path) -> Result<(), String> {
    _ = fs::remove_file(to);
    if fs::hard_link(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to).map(drop).map_err(|error| format!("copy {} to {}: {error}", from.display(), to.display()))
}

pub fn copy_tree(from: &Path, to: &Path) -> Result<usize, String> {
    fs::create_dir_all(to).map_err(|error| format!("create {}: {error}", to.display()))?;
    let mut files = 0;
    for entry in fs::read_dir(from).map_err(|error| format!("read {}: {error}", from.display()))? {
        let entry = entry.map_err(|error| format!("read {}: {error}", from.display()))?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            files += copy_tree(&entry.path(), &target)?;
        } else {
            link_or_copy(&entry.path(), &target)?;
            files += 1;
        }
    }
    Ok(files)
}

/// A running spike process and the log it writes.
#[derive(Debug)]
pub struct Spike {
    pub tag: String,
    child: Child,
    pub log: PathBuf,
    launched: Instant,
}

impl Spike {
    /// Starts `dir\exe args`, with `SPIKE_LOG` pointing at `<out>/<tag>.log`
    /// and stdout/stderr in `<out>/<tag>.stdout.txt` / `.stderr.txt`.
    pub fn launch(session: &Session, tag: &str, dir: &Path, exe: &str, args: &[&str]) -> Result<Self, String> {
        let log = session.out.join(format!("{tag}.log"));
        _ = fs::remove_file(&log);
        let stdout = File::create(session.out.join(format!("{tag}.stdout.txt"))).map_err(|error| format!("create stdout file: {error}"))?;
        let stderr = File::create(session.out.join(format!("{tag}.stderr.txt"))).map_err(|error| format!("create stderr file: {error}"))?;
        let child = Command::new(dir.join(exe))
            .args(args)
            .current_dir(dir)
            .env("SPIKE_LOG", &log)
            .env("RUST_BACKTRACE", "1")
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(stderr)
            // The spikes are console programs so that panics reach stderr; this
            // keeps a console window from appearing in the screenshots.
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map_err(|error| format!("could not start {}: {error}", dir.join(exe).display()))?;
        session.note(&format!("launch [{tag}]: {exe} {} (pid {})", args.join(" "), child.id()));
        Ok(Self { tag: tag.to_owned(), child, log, launched: Instant::now() })
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn log_text(&self) -> String {
        fs::read(&self.log).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default()
    }

    /// How many log lines contain `marker`.
    pub fn count(&self, marker: &str) -> usize {
        self.log_text().lines().filter(|line| line.contains(marker)).count()
    }

    /// Waits until the log has at least `at_least` lines containing `marker`,
    /// or the process exits, or the timeout passes.
    pub fn wait_count(&mut self, marker: &str, at_least: usize, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        loop {
            if self.count(marker) >= at_least {
                return true;
            }
            if Instant::now() >= deadline || self.exited().is_some() {
                return self.count(marker) >= at_least;
            }
            sleep(Duration::from_millis(50));
        }
    }

    pub fn wait_log(&mut self, marker: &str, timeout: Duration) -> bool {
        self.wait_count(marker, 1, timeout)
    }

    pub fn exited(&mut self) -> Option<i32> {
        self.child.try_wait().ok().flatten().map(|status| status.code().unwrap_or(-1))
    }

    /// The process's first visible top-level window whose class starts with `class_prefix`.
    pub fn window(&self, class_prefix: &str, timeout: Duration) -> Option<HWND> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(hwnd) = top_level_windows(self.pid()).into_iter().find(|hwnd| class_name(*hwnd).starts_with(class_prefix)) {
                return Some(hwnd);
            }
            if Instant::now() >= deadline {
                return None;
            }
            sleep(Duration::from_millis(50));
        }
    }

    /// Every visible top-level window of the process, for when there are several.
    pub fn windows(&self) -> Vec<HWND> {
        top_level_windows(self.pid())
    }

    pub fn wait_exit(&mut self, timeout: Duration) -> Option<i32> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(code) = self.exited() {
                return Some(code);
            }
            if Instant::now() >= deadline {
                return None;
            }
            sleep(Duration::from_millis(50));
        }
    }

    /// Asks the window to close as a user would (`WM_CLOSE`) and reports the
    /// exit code; kills the process if it does not exit.
    pub fn close(&mut self, session: &Session, hwnd: Option<HWND>) -> Option<i32> {
        if let Some(hwnd) = hwnd {
            _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        let code = self.wait_exit(Duration::from_secs(10));
        match code {
            Some(code) => session.note(&format!("exit [{}]: code {code} after {:.1}s", self.tag, self.launched.elapsed().as_secs_f64())),
            None => {
                session.note(&format!("exit [{}]: DID NOT EXIT within 10s of WM_CLOSE; killing", self.tag));
                _ = self.child.kill();
                _ = self.child.wait();
            }
        }
        code
    }

    /// How many lines the log has now; pair with `echo_since`.
    pub fn mark(&self) -> usize {
        self.log_text().lines().count()
    }

    /// Copies the log lines written after `mark` that contain any of `markers`
    /// into the driver log, and returns how many there were.
    pub fn echo_since(&self, session: &Session, mark: usize, markers: &[&str]) -> usize {
        let text = self.log_text();
        let lines: Vec<&str> = text.lines().skip(mark).filter(|line| markers.iter().any(|marker| line.contains(marker))).collect();
        for line in &lines {
            session.note(&format!("  [{}] {line}", self.tag));
        }
        lines.len()
    }

    /// Copies the lines containing `marker` into the driver log.
    pub fn echo(&self, session: &Session, marker: &str) {
        for line in self.log_text().lines().filter(|line| line.contains(marker)) {
            session.note(&format!("  [{}] {line}", self.tag));
        }
    }
}

impl Drop for Spike {
    fn drop(&mut self) {
        if self.exited().is_none() {
            _ = self.child.kill();
            _ = self.child.wait();
        }
    }
}

/// Every visible top-level window on the desktop, whoever owns it.
pub fn all_top_level_windows() -> Vec<HWND> {
    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let found = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
        if unsafe { IsWindowVisible(hwnd) }.as_bool() {
            found.push(hwnd);
        }
        true.into()
    }
    let mut found: Vec<HWND> = Vec::new();
    _ = unsafe { EnumWindows(Some(visit), LPARAM(&raw mut found as isize)) };
    found
}

fn top_level_windows(pid: u32) -> Vec<HWND> {
    struct Search {
        pid: u32,
        found: Vec<HWND>,
    }
    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = unsafe { &mut *(lparam.0 as *mut Search) };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid == search.pid && unsafe { IsWindowVisible(hwnd) }.as_bool() {
            search.found.push(hwnd);
        }
        true.into()
    }
    let mut search = Search { pid, found: Vec::new() };
    _ = unsafe { EnumWindows(Some(visit), LPARAM(&raw mut search as isize)) };
    search.found
}

pub fn class_name(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let length = unsafe { GetClassNameW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

pub fn window_title(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let length = unsafe { GetWindowTextW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

pub fn describe_window(hwnd: HWND) -> String {
    if hwnd.is_invalid() {
        return "(none)".to_owned();
    }
    format!("{hwnd:?} class {:?} title {:?}", class_name(hwnd), window_title(hwnd))
}

pub fn window_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    _ = unsafe { GetWindowRect(hwnd, &mut rect) };
    rect
}

/// Sets the "choose your app mode" setting and announces it the way Settings does.
pub fn set_apps_theme(session: &Session, dark: bool) {
    let status = Command::new("reg.exe")
        .args(["add", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "/v", "AppsUseLightTheme", "/t", "REG_DWORD", "/d", if dark { "0" } else { "1" }, "/f"])
        .stdout(Stdio::null())
        .status();
    let what: Vec<u16> = "ImmersiveColorSet\0".encode_utf16().collect();
    let mut result = 0usize;
    let sent = unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(what.as_ptr() as isize), SMTO_ABORTIFHUNG, 3000, Some(&mut result)) };
    session.note(&format!("theme: AppsUseLightTheme := {} (reg.exe {status:?}); WM_SETTINGCHANGE broadcast -> {}", if dark { 0 } else { 1 }, sent.0));
}

/// Moves the display scale by `steps` notches (100% -> 125% -> 150% ...), live.
/// `SPI_SETLOGICALDPIOVERRIDE` (0x009F) is undocumented; it is what the
/// Settings app's scale drop-down uses, and windows get a real WM_DPICHANGED.
pub fn nudge_display_scale(session: &Session, steps: i32) {
    let before = unsafe { GetDpiForSystem() };
    let result = unsafe { SystemParametersInfoW(SYSTEM_PARAMETERS_INFO_ACTION(0x009F), steps as u32, None, SPIF_UPDATEINIFILE) };
    session.note(&format!("dpi: SPI_SETLOGICALDPIOVERRIDE({steps}) -> {result:?}; system dpi was {before}"));
}

/// Makes `hwnd` the foreground window, as a user clicking its caption would.
/// Returns whether it ended up in the foreground.
pub fn foreground(session: &Session, hwnd: HWND) -> bool {
    unsafe {
        _ = ShowWindow(hwnd, SW_RESTORE);
        _ = SetForegroundWindow(hwnd);
    }
    sleep(Duration::from_millis(150));
    if unsafe { GetForegroundWindow() } != hwnd {
        // Foreground-lock refused us; a real click on the caption is always allowed.
        let rect = window_rect(hwnd);
        input::click(rect.left + 200, rect.top + 14);
        sleep(Duration::from_millis(250));
    }
    let now = unsafe { GetForegroundWindow() };
    if now != hwnd {
        session.note(&format!("foreground: wanted {hwnd:?}, but the foreground window is {}", describe_window(now)));
    }
    now == hwnd
}
