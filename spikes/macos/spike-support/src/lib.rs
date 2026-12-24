//! What the three spike apps share: a log that says which thread each line
//! was written on, a table of "which override ran on which thread", and a
//! main-thread pump that takes commands from a file and notices when the main
//! thread stops turning.
//!
//! The spikes run on a hosted runner nobody is sitting at. Everything they
//! learn has to come back as text in an artifact, and everything they are
//! told to do has to arrive without depending on the permission (Automation,
//! Accessibility) whose availability is itself one of the questions. Hence a
//! log file and a command file, both in `$DIOGENES_SPIKE_DIR`.

#![cfg(target_os = "macos")]

use std::collections::BTreeMap;
use std::ffi::{CStr, c_char, c_void};
use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};

unsafe extern "C" {
    /// libdispatch. A null argument is `DISPATCH_CURRENT_QUEUE_LABEL`.
    fn dispatch_queue_get_label(queue: *const c_void) -> *const c_char;
}

/// The directory the driving script and the app agree on.
pub fn spike_dir() -> PathBuf {
    std::env::var_os("DIOGENES_SPIKE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/diogenes-spike"))
}

/// Where a line was written from, in the terms decision 0006 D3 cares about:
/// the main thread, or not, and if not then which dispatch queue.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpikeThread {
    Main,
    OffMain { queue: String },
}

impl SpikeThread {
    pub fn current() -> Self {
        if MainThreadMarker::new().is_some() {
            return SpikeThread::Main;
        }
        // SAFETY: the label of the current queue is a valid C string for at
        // least as long as the queue is running this code.
        let label = unsafe { dispatch_queue_get_label(std::ptr::null()) };
        let queue = if label.is_null() {
            String::from("<no queue label>")
        } else {
            unsafe { CStr::from_ptr(label) }.to_string_lossy().into_owned()
        };
        SpikeThread::OffMain { queue }
    }
}

impl std::fmt::Display for SpikeThread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SpikeThread::Main => f.write_str("main"),
            SpikeThread::OffMain { queue } => write!(f, "OFF-MAIN[{queue}]"),
        }
    }
}

/// Appends one line to `$DIOGENES_SPIKE_DIR/app.log` and to stderr.
///
/// The file is opened in append mode for every line so that the driving
/// script can interleave its own step markers with `echo >>`.
pub fn log(text: impl AsRef<str>) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let line = format!(
        "{}.{:03} [{}] {}\n",
        now.as_secs(),
        now.subsec_millis(),
        SpikeThread::current(),
        text.as_ref(),
    );
    eprint!("{line}");
    let dir = spike_dir();
    let _ = std::fs::create_dir_all(&dir);
    match OpenOptions::new().create(true).append(true).open(dir.join("app.log")) {
        Ok(mut file) => {
            let _ = file.write_all(line.as_bytes());
        }
        Err(error) => eprintln!("spike-support: cannot append to app.log in {dir:?}: {error}"),
    }
}

/// How often one selector was entered, and from where.
#[derive(Debug, Default, Clone)]
struct OverrideTally {
    on_main: u64,
    off_main: BTreeMap<String, u64>,
}

static OVERRIDE_TALLIES: Mutex<BTreeMap<String, OverrideTally>> = Mutex::new(BTreeMap::new());

/// Counts one entry into `owner`'s override of `selector` on this thread,
/// without logging it. For selectors AppKit calls so often that a line per
/// call would bury the rest of the log.
pub fn count_override(owner: &str, selector: &str) {
    let thread = SpikeThread::current();
    let mut tallies = OVERRIDE_TALLIES.lock().unwrap_or_else(|poison| poison.into_inner());
    let tally = tallies.entry(format!("{owner} {selector}")).or_default();
    match thread {
        SpikeThread::Main => tally.on_main += 1,
        SpikeThread::OffMain { queue } => *tally.off_main.entry(queue).or_default() += 1,
    }
}

/// Called first thing in every override of an AppKit class: logs the call
/// with its thread and counts it for [`dump_override_table`].
///
/// `owner` is the Objective-C class the override sits on, `selector` the
/// selector as AppKit spells it.
pub fn note_override(owner: &str, selector: &str, detail: impl AsRef<str>) {
    count_override(owner, selector);
    let detail = detail.as_ref();
    if detail.is_empty() {
        log(format!("override {owner} {selector}"));
    } else {
        log(format!("override {owner} {selector} :: {detail}"));
    }
}

/// Writes the thread table decision 0006 D3.3 asks for.
pub fn dump_override_table() {
    let tallies = OVERRIDE_TALLIES.lock().unwrap_or_else(|poison| poison.into_inner()).clone();
    log("override-table begin (selector | calls on main | calls off main by queue)");
    for (selector, tally) in &tallies {
        let off_main = if tally.off_main.is_empty() {
            String::from("-")
        } else {
            tally.off_main.iter().map(|(queue, count)| format!("{count}x {queue}")).collect::<Vec<_>>().join(", ")
        };
        log(format!("override-table | {selector} | {} | {off_main}", tally.on_main));
    }
    log("override-table end");
}

/// A main-thread heartbeat that doubles as the command channel.
///
/// Every tick it (a) compares the time since the previous tick with the
/// interval, and logs a stall if the main thread was away for longer than
/// the threshold; (b) looks for `$DIOGENES_SPIKE_DIR/command`, and if it is
/// there removes it and hands each of its lines to `on_command`.
///
/// The timer is in the common run loop modes, so it also ticks while a sheet
/// or a menu is tracking. A stall therefore means the main thread was really
/// blocked, not merely in another mode.
pub fn install_main_pump(_mtm: MainThreadMarker, on_command: impl Fn(&str) + 'static) {
    const INTERVAL: Duration = Duration::from_millis(25);
    const STALL_THRESHOLD: Duration = Duration::from_millis(200);

    let command_path = spike_dir().join("command");
    let last_tick = std::cell::Cell::new(Instant::now());
    let block = RcBlock::new(move |_timer: std::ptr::NonNull<NSTimer>| {
        let now = Instant::now();
        let away = now.duration_since(last_tick.get());
        last_tick.set(now);
        if away > STALL_THRESHOLD {
            log(format!("MAIN-THREAD-STALL {} ms between heartbeats (expected {} ms)", away.as_millis(), INTERVAL.as_millis()));
        }
        if let Ok(text) = std::fs::read_to_string(&command_path) {
            let _ = std::fs::remove_file(&command_path);
            for command in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
                log(format!("command begin: {command}"));
                on_command(command);
                log(format!("command returned: {command}"));
            }
            // The handler may have taken long on purpose; that is not a stall.
            last_tick.set(Instant::now());
        }
    });
    // SAFETY: the block is retained by the timer, and the timer by the run loop.
    let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(INTERVAL.as_secs_f64(), true, &block) };
    unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
    log(format!("main pump installed; commands are read from {}", command_path_for_display()));
}

fn command_path_for_display() -> String {
    spike_dir().join("command").display().to_string()
}
