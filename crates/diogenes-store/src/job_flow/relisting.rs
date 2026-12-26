//! Listing an archive again after a worker has died of it (0007 D4.6). Only a listing: it
//! writes nothing, so to do it twice costs nothing but time.

use diogenes_archive_model::{ArchiveReadingChoice, BackendCandidate};

use crate::job::JobId;
use crate::{Effect, JobWork, JobWorkKind, StoreDiagnostic, StoreState};

impl StoreState {
    /// Starts another listing in place of `dead`, to be done without `candidate`
    /// ([`StoreView::deadly_backends`](crate::StoreView::deadly_backends)).
    ///
    /// `None`: nobody wants one, because the document has closed or the application has already
    /// started another; or a worker has died of this candidate before, so that it was not left out
    /// and the next would die as well. So there are at most as many as there are candidates.
    ///
    /// Nor is a listing repeated that was to open a certain reading of a disputed archive, or
    /// the preferred one. Whoever agreed to that agreed to a reading of the backend that found
    /// the dispute, and the next one may show another set of files without a word. The dead one
    /// is not remembered either: a later job on the archive must ask it again and stop at its
    /// dispute, and not go around it (0031 item 2.2).
    pub(crate) fn list_again_without(&mut self, dead: JobId, candidate: BackendCandidate, effects: &mut Vec<Effect>) -> Option<JobId> {
        let record = self.jobs.get(&dead)?;
        let lists = record.lists.filter(|lists| lists.reading == ArchiveReadingChoice::Undisputed)?;
        let document = self.documents.get(&lists.document).filter(|document| document.archive.listing == Some(dead))?;
        let mut deadly = document.archive.deadly.clone();
        if deadly.contains(&candidate) {
            return None;
        }
        deadly.push(candidate.clone());

        let work = JobWork {
            operation: record.view.operation,
            document: Some(lists.document),
            // It may have moved since.
            archive: document.location.clone(),
            kind: JobWorkKind::List { reading: lists.reading },
            prompts: record.prompts,
        };
        let (attendance, begun_in) = (record.attendance, record.begun_in);
        let job = self.start_job(work, attendance, begun_in, effects);
        if let Some(document) = self.documents.get_mut(&lists.document) {
            document.archive.deadly = deadly;
        }
        self.diagnostics.write(StoreDiagnostic::ListedAgainWithout { job, after: dead, candidate });
        Some(job)
    }
}
