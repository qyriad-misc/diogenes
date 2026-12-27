//! Which parts of a document are in view, and the facts they show (0025 items 5.2 and 5.3).

use std::collections::BTreeMap;
use std::sync::Arc;

use diogenes_archive_model::{ArchiveOwnHeaders, ArchiveSessionFacts, JobArchiveFingerprint};
use diogenes_ui_model::{DetailDescribes, DetailPart, FactId, PartId};

use super::{FactBasis, FactRequest, FactSubject, subject_of};
use crate::{DocumentLocation, DocumentPublication, EntryTable, PublishedListing, SelectionRef, SelectionSummary, StoredCellValue};

/// Of one document. Bounded by the parts that the definition declares.
#[derive(Debug, Default)]
pub(crate) struct WatchedParts(BTreeMap<PartId, WatchedPart>);

#[derive(Debug)]
struct WatchedPart {
    declared: DetailPart,
    /// What was asked last. An answer to anything else is dropped.
    asked: Option<Asked>,
    /// What was answered last, about whatever it was.
    values: Option<Vec<(FactId, StoredCellValue)>>,
}

#[derive(Debug)]
struct Asked {
    revision: u64,
    about: AskedAbout,
}

/// All that an answer could follow from. A document is published for more reasons than there are to work the
/// same facts out again: a selection of thousands of rows is not added up once more because some headers were
/// compared, nor an archive's sizes because the arrow keys are held down.
#[derive(Debug)]
enum AskedAbout {
    Document {
        entries: Arc<EntryTable>,
        archive_file: Option<JobArchiveFingerprint>,
        session: Option<Arc<ArchiveSessionFacts>>,
        own_headers: Option<ArchiveOwnHeaders>,
        listing: Option<PublishedListing>,
        location: DocumentLocation,
    },
    Selection { entries: Arc<EntryTable>, selection: SelectionRef },
}

impl AskedAbout {
    fn new(publication: &DocumentPublication, subject: &FactSubject) -> Self {
        let DocumentPublication { entries, archive_file, session, own_headers, listing, location, selection, .. } = publication;
        match subject {
            FactSubject::Document => Self::Document {
                entries: Arc::clone(entries),
                archive_file: archive_file.clone(),
                session: session.clone(),
                own_headers: own_headers.clone(),
                listing: *listing,
                location: location.clone(),
            },
            FactSubject::Entry(_) | FactSubject::Entries { .. } => Self::Selection { entries: Arc::clone(entries), selection: selection.clone() },
        }
    }

    /// By whose they are and not by what is in them, so that it costs nothing.
    fn is_the_same(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Document { entries, archive_file, session, own_headers, listing, location },
                Self::Document { entries: other_entries, archive_file: other_file, session: other_session, own_headers: other_headers, listing: other_listing, location: other_location },
            ) => {
                let same_session = match (session, other_session) {
                    (Some(one), Some(other)) => Arc::ptr_eq(one, other),
                    (one, other) => one.is_none() && other.is_none(),
                };
                let same_archive = archive_file == other_file && same_session && own_headers == other_headers;
                Arc::ptr_eq(entries, other_entries) && same_archive && listing == other_listing && location == other_location
            }
            (Self::Selection { entries, selection }, Self::Selection { entries: other_entries, selection: other }) => {
                let same_rows = selection.snapshot.generation() == other.snapshot.generation() && Arc::ptr_eq(&selection.by_parent, &other.by_parent);
                Arc::ptr_eq(entries, other_entries) && same_rows
            }
            (Self::Document { .. }, Self::Selection { .. }) | (Self::Selection { .. }, Self::Document { .. }) => false,
        }
    }
}

impl WatchedParts {
    pub fn watch(&mut self, declared: DetailPart) {
        self.0.entry(declared.id).or_insert(WatchedPart { declared, asked: None, values: None });
    }

    /// `false`: nobody did.
    pub fn unwatch(&mut self, part: PartId) -> bool {
        self.0.remove(&part).is_some()
    }

    pub fn facts(&self, part: PartId) -> Option<&[(FactId, StoredCellValue)]> {
        self.0.get(&part)?.values.as_deref()
    }

    /// What is to be worked out now that this has been published, and the parts that show nothing from now on.
    pub fn published(&mut self, publication: &Arc<DocumentPublication>, summary: SelectionSummary) -> (Vec<FactRequest>, Vec<PartId>) {
        let (mut requests, mut emptied) = (Vec::new(), Vec::new());
        for (part, watched) in &mut self.0 {
            let subject = match watched.declared.describes_now(summary.rows > 0) {
                DetailDescribes::Nothing => None,
                DetailDescribes::TheDocument => Some(FactSubject::Document),
                DetailDescribes::TheSelection => subject_of(publication, summary),
            };
            let Some(subject) = subject else {
                watched.asked = None;
                if watched.values.take().is_some() {
                    emptied.push(*part);
                }
                continue;
            };
            let about = AskedAbout::new(publication, &subject);
            if watched.asked.as_ref().is_some_and(|asked| asked.about.is_the_same(&about)) {
                continue;
            }
            watched.asked = Some(Asked { revision: publication.revision, about });
            let basis = FactBasis { publication: Arc::clone(publication), subject };
            requests.push(FactRequest { part: *part, sheet: watched.declared.facts, basis });
        }
        (requests, emptied)
    }

    /// Takes an answer. `false`: it is no news, or something else has been asked since.
    pub fn answered(&mut self, part: PartId, revision: u64, values: Vec<(FactId, StoredCellValue)>) -> bool {
        let Some(watched) = self.0.get_mut(&part) else { return false };
        if watched.asked.as_ref().is_none_or(|asked| asked.revision != revision) || watched.values.as_ref() == Some(&values) {
            return false;
        }
        watched.values = Some(values);
        true
    }

    /// The part's sheet, for as long as it is watched.
    pub fn declared(&self, part: PartId) -> Option<&DetailPart> {
        self.0.get(&part).map(|watched| &watched.declared)
    }
}
