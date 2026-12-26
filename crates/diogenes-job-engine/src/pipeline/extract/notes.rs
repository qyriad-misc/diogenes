//! Saying what happened to single entries, to a limit.

use std::sync::{Mutex, PoisonError};

use diogenes_archive_model::{ArchiveReported, EntryPath, EntryStoredName};
use diogenes_job_proto::JobDiagnostic;

use crate::pipeline::stage::JobStage;

/// Diagnostics about single entries that a job sends (0008 "Revisit if": traffic does
/// not follow the number of entries). More than anybody reads, and with
/// [`MOST_TEXT`] well below a frame, in which the outcome repeats them. No ruling
/// fixes either.
const MOST_NOTES: u64 = 1000;
/// Bytes of names in them.
const MOST_TEXT: usize = 4 * 1024 * 1024;

/// Sends the first and counts the rest.
#[derive(Debug, Default)]
pub(crate) struct ExtractionNotes {
    sent: Mutex<ExtractionNotesSent>,
}

#[derive(Debug, Default)]
struct ExtractionNotesSent {
    notes: u64,
    text: usize,
    unsent: u64,
}

impl ExtractionNotes {
    /// `about`: the entry's name, of which the diagnostic holds one or two copies.
    pub(crate) fn note(&self, about: &EntryPath, diagnostic: impl FnOnce() -> JobDiagnostic, stage: &JobStage) {
        let text = 3 * size_of_name(about);
        {
            let mut sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
            if sent.notes >= MOST_NOTES || sent.text + text > MOST_TEXT {
                sent.unsent += 1;
                return;
            }
            sent.notes += 1;
            sent.text += text;
        }
        stage.cx.note(diagnostic());
    }

    /// After the last one.
    pub(crate) fn finish(&self, stage: &JobStage) {
        let unsent = std::mem::take(&mut self.sent.lock().unwrap_or_else(PoisonError::into_inner).unsent);
        if unsent > 0 {
            stage.cx.note(JobDiagnostic::MoreEntriesNotNamed { count: unsent });
        }
    }
}

fn size_of_name(path: &EntryPath) -> usize {
    let size_of_stored = |stored: &EntryStoredName| match stored {
        EntryStoredName::Utf8SameAsDecoded => 0,
        EntryStoredName::Bytes(bytes) => bytes.len(),
        EntryStoredName::Wide(units) => 3 * units.len(),
    };
    let stored = match &path.stored {
        ArchiveReported::Reported(stored) => size_of_stored(stored),
        ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => 0,
    };
    // What has no text has a size too.
    path.decoded.len() + stored + path.alternates.iter().map(|alternate| size_of_stored(&alternate.stored) + 32).sum::<usize>() + 64
}
