//! The spikes' only output channel: timestamped lines on stdout and, when
//! `SPIKE_LOG` names a file, in that file too. The driver waits for marker
//! lines in the file, so every line is flushed as it is written.

use std::fs::File;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Debug)]
struct SpikeLog {
    started: Instant,
    file: Option<Mutex<File>>,
}

static LOG: OnceLock<SpikeLog> = OnceLock::new();

fn log() -> &'static SpikeLog {
    LOG.get_or_init(|| SpikeLog {
        started: Instant::now(),
        file: std::env::var_os("SPIKE_LOG").and_then(|path| match File::create(&path) {
            Ok(file) => Some(Mutex::new(file)),
            Err(error) => {
                eprintln!("spike: cannot create SPIKE_LOG {path:?}: {error}; logging to stdout only");
                None
            }
        }),
    })
}

/// Milliseconds since the first log call, which every spike makes first thing in `main`.
pub fn elapsed_ms() -> f64 {
    log().started.elapsed().as_secs_f64() * 1000.0
}

pub fn write_line(text: std::fmt::Arguments<'_>) {
    let log = log();
    let line = format!("[{:>10.3}] {text}\n", log.started.elapsed().as_secs_f64() * 1000.0);
    let stdout = std::io::stdout();
    let mut stdout = stdout.lock();
    _ = stdout.write_all(line.as_bytes());
    _ = stdout.flush();
    if let Some(file) = &log.file {
        let mut file = file.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        _ = file.write_all(line.as_bytes());
        _ = file.flush();
    }
}

/// `say!("format {}", args)`: one timestamped log line.
#[macro_export]
macro_rules! say {
    ($($arg:tt)*) => { $crate::log::write_line(format_args!($($arg)*)) };
}
