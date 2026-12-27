//! One run of the staged app in a throwaway desktop session of `tools/headless-run`,
//! and what is captured of it.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::failure::CommandFailure;
use crate::stage::{StagedProduct, repository_root};

/// How long the wrapper has for everything it does before it says that the session can be
/// used: compositor, bus, a window within its own 30 seconds, settling, three captures.
const SESSION_DEADLINE: Duration = Duration::from_secs(120);

/// How long the wrapper has to end everything it started.
const STOPPING_DEADLINE: Duration = Duration::from_secs(15);

/// What to start, and where to leave what is seen.
#[derive(Debug)]
pub struct SessionRequest<'a> {
    pub staged: &'a StagedProduct,
    /// `gnome` or `kde`, as `tools/headless-run` says it.
    pub desktop: &'static str,
    /// `empty`, `archive` or `job-…`: also the name of the directory of captures.
    pub scenario: &'static str,
    pub arguments: Vec<PathBuf>,
    /// The directory for this scenario's captures.
    pub captures: PathBuf,
    pub settle_seconds: u32,
    /// The program its jobs run in, if that is to be another than the staged one.
    pub worker: Option<PathBuf>,
    /// What to start in place of the staged program.
    pub instead: Option<ProgramInstead>,
}

/// The same app, put together otherwise.
#[derive(Debug)]
pub struct ProgramInstead {
    pub program: PathBuf,
    /// A variable that tells it how, if it needs to be told.
    pub environment: Option<(&'static str, &'static str)>,
}

impl SessionRequest<'_> {
    /// How a person starts the same by hand.
    fn command_line(&self) -> String {
        let arguments: String = self.arguments.iter().map(|argument| format!(" {}", argument.display())).collect();
        let worker = self.worker.iter().map(|worker| format!("DIOGENES_JOB_WORKER={} ", worker.display())).collect::<String>();
        let environment = self.instead.iter().filter_map(|instead| instead.environment).map(|(name, value)| format!("{name}={value} ")).collect::<String>();
        format!("{environment}{worker}XDG_DATA_DIRS={}:$XDG_DATA_DIRS {}{arguments}", self.staged.root.join("share").display(), self.program().display())
    }

    fn program(&self) -> PathBuf {
        self.instead.as_ref().map_or_else(|| self.staged.program(), |instead| instead.program.clone())
    }
}

/// The app, running and looked at.
#[derive(Debug)]
pub struct AppSession {
    wrapper: Child,
    /// The session's own state, for as long as it lasts.
    directory: PathBuf,
    captures: PathBuf,
}

/// The names of the captures, the same for each scenario and platform.
pub const SCREENSHOT: &str = "window.png";
pub const ACCESSIBILITY_DUMP: &str = "accessibility.txt";
pub const DBUS_DUMP: &str = "dbus.txt";
pub const SESSION_LOG: &str = "session.log";

/// What the name of a run has to begin with. Never set in a run that is to say whether all is well.
static ONLY: OnceLock<String> = OnceLock::new();

pub fn start_only(beginning: &str) {
    let _ = ONLY.set(beginning.to_owned());
}

impl AppSession {
    /// Starts the app and waits until its window has been captured.
    pub fn start(request: &SessionRequest) -> Result<Self, CommandFailure> {
        let captures = request.captures.clone();
        let doing = format!("running the staged app in a headless {} session ({})", request.desktop, request.scenario);
        let could_not = |problem: String, remedy: String| CommandFailure::CouldNotRun { doing: doing.clone(), problem, remedy };
        if let Some(only) = ONLY.get().filter(|only| !request.scenario.starts_with(only.as_str())) {
            return Err(CommandFailure::CheckFailed { check: "verify", findings: format!("only what begins with “{only}” was asked for") });
        }
        let not_writable = |error: std::io::Error| could_not(format!("{}: {error}", captures.display()), "see that it can be written, and that the disk is not full".to_owned());

        fs::create_dir_all(&captures).map_err(not_writable)?;
        // A capture that fails leaves no file, and then one of another day must not stand in for it.
        for name in [SCREENSHOT, ACCESSIBILITY_DUMP, DBUS_DUMP] {
            match fs::remove_file(captures.join(name)) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(not_writable(error)),
                _ => {}
            }
        }
        let log_path = captures.join(SESSION_LOG);
        let mut log = File::create(&log_path).map_err(not_writable)?;

        let directory = super::files_of_the_runs().join(format!("diogenes-verify-{}-{}", std::process::id(), request.scenario));
        fs::create_dir_all(&directory).map_err(not_writable)?;
        let wrapper_path = headless_run();
        let mut command = Command::new(&wrapper_path);
        command
            // Not in the repository: an app that finds something of its own there by a relative
            // path would find it nowhere else.
            .current_dir(&directory)
            .args(["--desktop", request.desktop, "--keep-running", "--settle-seconds", &request.settle_seconds.to_string()])
            .arg("--session-dir")
            .arg(&directory)
            .arg("--screenshot")
            .arg(captures.join(SCREENSHOT))
            .arg("--a11y-dump")
            .arg(captures.join(ACCESSIBILITY_DUMP))
            .arg("--dbus-dump")
            .arg(captures.join(DBUS_DUMP))
            .arg("--")
            .arg(request.program())
            .args(&request.arguments)
            // What is installed is found through the prefix, as on a real system (0004 D1.3).
            .env("XDG_DATA_DIRS", with_staged_data(request.staged))
            .envs(request.instead.as_ref().and_then(|instead| instead.environment))
            // What else is started there, and the app, keep theirs in the same place.
            .env("TMPDIR", super::files_of_the_runs())
            // `cargo run` adds its own library directories. The staged app has to start without.
            .env_remove("LD_LIBRARY_PATH")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(log.try_clone().map_err(not_writable)?);
        match &request.worker {
            Some(worker) => command.env("DIOGENES_JOB_WORKER", worker),
            // What is verified is what was staged.
            None => command.env_remove("DIOGENES_JOB_WORKER"),
        };

        let mut wrapper = command.spawn().map_err(|error| {
            could_not(format!("{} did not start: {error}", wrapper_path.display()), "it is a bash script; see that bash is on PATH and the file is executable".to_owned())
        })?;

        // What it prints goes to the log like the rest; one line of it says that the
        // window is there and the captures are made.
        let printed = wrapper.stdout.take().expect("it was asked for");
        let (said, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(printed).lines().map_while(Result::ok) {
                let _ = writeln!(log, "{line}");
                // Nobody listens once the session is ready; the log still wants the rest.
                let _ = said.send(line);
            }
        });

        // From here on, dropping it ends the session.
        let mut session = Self { wrapper, directory, captures: captures.clone() };
        let deadline = Instant::now() + SESSION_DEADLINE;
        loop {
            match lines.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(line) if line.starts_with("headless-run: session ") => {
                    // It waits for the app from here on, so one that has already ended is
                    // reported at once.
                    std::thread::sleep(Duration::from_millis(300));
                    return match session.app_has_ended() {
                        None => Ok(session),
                        Some(ended) => Err(could_not(
                            format!("the app ended by itself while it was being captured: {ended}\n{}", tail_of(&log_path)),
                            format!("what was captured before is in {}; start it alone: {}", captures.display(), request.command_line()),
                        )),
                    };
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {
                    return Err(could_not(
                        format!("there was no window to look at after {} seconds\n{}", SESSION_DEADLINE.as_secs(), tail_of(&log_path)),
                        format!("read {}, and the compositor's and the bus's own logs in {}/logs", log_path.display(), session.directory.display()),
                    ));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    let ended = session.wrapper.wait().map_or_else(|error| error.to_string(), |status| status.to_string());
                    return Err(could_not(
                        format!("the session ended before there was anything to look at ({ended})\n{}", tail_of(&log_path)),
                        format!(
                            "if the app exited, start it alone: {}\n    \
                             if the session itself did not come up: tools/headless-run --desktop {} -- true",
                            request.command_line(),
                            request.desktop
                        ),
                    ));
                }
            }
        }
    }

    /// What the wrapper said of it, if the app is not running any more.
    pub fn app_has_ended(&self) -> Option<String> {
        let log = fs::read_to_string(self.capture(SESSION_LOG)).ok()?;
        log.lines().find_map(|line| line.strip_prefix("headless-run: the command exited with ").map(|status| status.trim_end_matches("; ending the session").to_owned()))
    }

    /// Waits for the app to end, and for the session to end with it. `None` if it goes on
    /// running for longer than `patience`.
    pub fn wait_for_end(&mut self, patience: Duration) -> Option<String> {
        let deadline = Instant::now() + patience;
        let ended = loop {
            if let Some(ended) = self.app_has_ended() {
                break ended;
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        let deadline = Instant::now() + STOPPING_DEADLINE;
        while matches!(self.wrapper.try_wait(), Ok(None)) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        Some(ended)
    }

    /// What the app and its toolkit have printed: the log without the wrapper's own lines, and
    /// without what its shell says of a process that a signal ended. How the *app* ended is
    /// known from its status; the nested KWin aborts now and then when sway is gone before it.
    pub fn printed_by_the_app(&self) -> Result<Vec<String>, String> {
        let log = self.read_capture(SESSION_LOG)?;
        let of_the_shell = format!("{}: line ", headless_run().display());
        let is_the_app_s = |line: &&str| !line.trim().is_empty() && !line.starts_with("headless-run: ") && !line.starts_with(&of_the_shell);
        Ok(log.lines().filter(is_the_app_s).map(str::to_owned).collect())
    }

    /// A capture's file.
    pub fn capture(&self, name: &str) -> PathBuf {
        self.captures.join(name)
    }

    pub fn read_capture(&self, name: &str) -> Result<String, String> {
        let path = self.capture(name);
        fs::read_to_string(&path).map_err(|error| format!("{}: {error}; {SESSION_LOG} beside it says why it was not made", path.display()))
    }

    /// Runs a command inside the session, and gives what it printed.
    pub fn ask(&self, command: &[&str]) -> Result<String, String> {
        self.attach(&[], command)
    }

    /// Runs a command inside the session until that ends, and does not wait for it.
    pub fn ask_for_its_lifetime(&self, command: &[&str]) -> Result<(), String> {
        let mut attach = Command::new(headless_run());
        attach.arg("--attach").arg(&self.directory).arg("--").args(command).stdin(Stdio::null()).stdout(Stdio::null());
        // The wrapper ends whatever runs in its session, and this with it.
        attach.spawn().map(drop).map_err(|error| format!("tools/headless-run did not start: {error}"))
    }

    /// Captures the whole screen, and the accessibility tree of everything in the session: the
    /// desktop portal, which is a process of its own, shows windows for the app.
    pub fn capture_everything(&self, screenshot: &str, accessibility: &str) -> Result<(), String> {
        let (screenshot, accessibility) = (self.capture(screenshot), self.capture(accessibility));
        self.attach(&["--settle-seconds", "2", "--capture", "screen", "--screenshot", &screenshot.to_string_lossy()], &[])?;
        let dump = repository_root().join("tools/headless/a11y-dump.py");
        self.ask(&["python3", &dump.to_string_lossy(), "--session-services", &accessibility.to_string_lossy()]).map(drop)
    }

    /// Captures the whole screen and the accessibility tree again, under other names.
    pub fn capture_again(&self, screenshot: &str, accessibility: &str) -> Result<(), String> {
        let (screenshot, accessibility) = (self.capture(screenshot), self.capture(accessibility));
        self.attach(
            &["--settle-seconds", "1", "--capture", "screen", "--screenshot", &screenshot.to_string_lossy(), "--a11y-dump", &accessibility.to_string_lossy()],
            &[],
        )
        .map(drop)
    }

    /// The accessibility tree once more, with every row of a list that has no more than some hundred cells.
    pub fn dump_with_all_rows(&self, accessibility: &str) -> Result<(), String> {
        let (accessibility, dump) = (self.capture(accessibility), repository_root().join("tools/headless/a11y-dump.py"));
        self.ask(&["python3", &dump.to_string_lossy(), "--max-children", "400", &accessibility.to_string_lossy()]).map(drop)
    }

    /// Presses the control of that role and name.
    pub fn press(&self, role: &str, name: &str) -> Result<(), String> {
        self.ask(&["python3", "-c", include_str!("press.py"), role, name]).map(drop)
    }

    /// The same in the window of this title, where another has one of that name too.
    pub fn press_in(&self, window: &str, role: &str, name: &str) -> Result<(), String> {
        self.ask(&["python3", "-c", include_str!("press.py"), role, name, window]).map(drop)
    }

    /// Presses keys, as `tools/headless/keyboard.py` has them, in whatever has the keyboard.
    pub fn press_keys(&self, steps: &[&str]) -> Result<(), String> {
        let keyboard = repository_root().join("tools/headless/keyboard.py");
        self.ask(&[&["python3", &*keyboard.to_string_lossy()], steps].concat()).map(drop)
    }

    fn attach(&self, options: &[&str], command: &[&str]) -> Result<String, String> {
        let mut attach = Command::new(headless_run());
        attach.arg("--attach").arg(&self.directory).args(options);
        if !command.is_empty() {
            attach.arg("--").args(command);
        }
        let output = attach.stdin(Stdio::null()).output().map_err(|error| format!("tools/headless-run did not start: {error}"))?;
        if output.status.success() {
            return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
        }
        let what = command.first().copied().unwrap_or("the capture");
        Err(format!("{what} ended with {}: {}", output.status, String::from_utf8_lossy(&output.stderr).trim()))
    }

    /// Ends the session, and keeps its logs with the captures.
    pub fn stop(mut self) {
        self.end();
    }

    /// The session ends, and what the app has remembered in it stays for the next one that is started in this process for the same
    /// scenario.
    pub fn stop_and_keep(mut self) {
        self.end_session();
        self.directory = PathBuf::new();
    }

    /// Where the app has its settings (`XDG_CONFIG_HOME`).
    pub fn settings(&self) -> PathBuf {
        self.directory.join("config")
    }

    /// Where the app keeps what is about its own work (`XDG_STATE_HOME`).
    pub fn state(&self) -> PathBuf {
        self.directory.join("state")
    }

    fn end(&mut self) {
        self.end_session();
        // The logs of compositor and bus are worth more than the directory's tidiness.
        let kept = self.captures.join("session-logs");
        let _ = fs::remove_dir_all(&kept);
        if let Err(error) = copy_files(&self.directory.join("logs"), &kept) {
            eprintln!("the session's logs stay in {}: {error}", self.directory.display());
            return;
        }
        let _ = fs::remove_dir_all(&self.directory);
    }

    fn end_session(&mut self) {
        if matches!(self.wrapper.try_wait(), Ok(None)) {
            // `--stop` waits until the wrapper is gone, and a process of ours is not gone
            // until we have waited for it: so both at once.
            let stop = Command::new(headless_run()).arg("--stop").arg(&self.directory).stdin(Stdio::null()).stdout(Stdio::null()).spawn();
            let deadline = Instant::now() + STOPPING_DEADLINE;
            while matches!(self.wrapper.try_wait(), Ok(None)) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(50));
            }
            // The wrapper is what cleans the session up, so it is only killed when it will not.
            if matches!(self.wrapper.try_wait(), Ok(None)) {
                eprintln!("the session in {} did not stop when asked; ending its wrapper", self.directory.display());
                let _ = self.wrapper.kill();
            }
            if let Ok(mut stop) = stop {
                let _ = stop.wait();
            }
        }
        let _ = self.wrapper.wait();
    }
}

impl Drop for AppSession {
    fn drop(&mut self) {
        if !self.directory.as_os_str().is_empty() && self.directory.exists() {
            self.end();
        }
    }
}

fn headless_run() -> PathBuf {
    repository_root().join("tools/headless-run")
}

fn with_staged_data(staged: &StagedProduct) -> std::ffi::OsString {
    let mut directories = staged.root.join("share").into_os_string();
    if let Some(rest) = std::env::var_os("XDG_DATA_DIRS") {
        directories.push(":");
        directories.push(rest);
    }
    directories
}

fn copy_files(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// The last lines of a log, set off, for a message that has to stand alone.
fn tail_of(path: &Path) -> String {
    const LINES: usize = 15;
    match fs::read_to_string(path) {
        Ok(text) => {
            let lines: Vec<&str> = text.lines().collect();
            let from = lines.len().saturating_sub(LINES);
            // A panic says why in two lines, and then says where in a hundred.
            let panic = lines[..from].iter().position(|line| line.contains(" panicked at ")).map(|at| lines[at..(at + 2).min(from)].join("\n") + "\n…\n");
            format!("the end of {}:\n{}", path.display(), crate::stage::indented(&(panic.unwrap_or_default() + &lines[from..].join("\n"))))
        }
        Err(error) => format!("and {} cannot be read: {error}", path.display()),
    }
}
