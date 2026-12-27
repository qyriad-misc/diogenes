//! That one command at a time lays out a target, and that what has been laid out stays while it is looked at.
//!
//! There is one directory for each target. Two agents who verify in one tree would each replace the app that the other starts, and what
//! the first then sees is of the second's sources.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};

use diogenes_buildkit::BuildFileError;

/// The system's own lock on `target/stage/<target>.lock`, which goes with the process however that ends. The file stays, and means nothing by itself.
#[derive(Debug)]
pub struct StageLock {
    #[expect(dead_code, reason = "to be held")]
    file: File,
}

impl StageLock {
    /// Waits, and says for whom, if somebody else has it.
    pub fn take(stage_directory: &Path) -> Result<Self, BuildFileError> {
        let path = path_of(stage_directory);
        let failed = |doing: &'static str| {
            let path = path.clone();
            move |error: std::io::Error| BuildFileError { doing, path, problem: error.to_string() }
        };
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(failed("make the folder of"))?;
        }
        let mut file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path).map_err(failed("open"))?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let mut whose = String::new();
                // Windows lets nobody read what is locked. Then it is not said whose it is.
                let _ = file.read_to_string(&mut whose);
                println!("waiting: {} is in use by {}. This goes on when that has ended", stage_directory.display(), if whose.is_empty() { "another process" } else { whose.trim() });
                file.lock().map_err(failed("lock"))?;
            }
            Err(TryLockError::Error(error)) => return Err(failed("lock")(error)),
        }
        // For whoever waits next. That it cannot be written keeps nobody from working.
        let command: Vec<_> = std::env::args().skip(1).collect();
        let _ = file.set_len(0).and_then(|()| file.rewind()).and_then(|()| writeln!(file, "process {}, `cargo xtask {}`", std::process::id(), command.join(" ")));
        Ok(Self { file })
    }
}

/// Beside the directory, which is replaced as a whole.
fn path_of(stage_directory: &Path) -> PathBuf {
    let mut name = stage_directory.as_os_str().to_owned();
    name.push(".lock");
    name.into()
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{RecvTimeoutError, channel};
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_second_waits_until_the_first_has_done_with_it() {
        let folder = std::env::temp_dir().join(format!("diogenes-stage-lock-{}", std::process::id()));
        let stage = folder.join("some-target");
        let first = StageLock::take(&stage).unwrap();
        let (says, said) = channel();
        let waits = std::thread::spawn({
            let stage = stage.clone();
            move || says.send(StageLock::take(&stage).map(drop).is_ok()).unwrap()
        });
        assert_eq!(said.recv_timeout(Duration::from_millis(300)), Err(RecvTimeoutError::Timeout), "the first still has it");
        // Another target is another's business.
        drop(StageLock::take(&folder.join("another-target")).unwrap());
        drop(first);
        assert_eq!(said.recv_timeout(Duration::from_secs(20)), Ok(true));
        waits.join().unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
