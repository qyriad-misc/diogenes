//! Which document a file is, and the requests that cannot be served before that is known (0066).
//!
//! A document is known by its place, which the system knows and the store does not: it asks for it by
//! [`Effect::FindPlaces`]. What is to be done with files, or with an open document that a job is to be held to,
//! waits here for the answer, and is then served as if it had been asked for in that moment. One request waits
//! for no other.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use diogenes_ui_model::{OperationAnswers, OperationDeclaration, OperationRuns, OperationTarget, ParamDeclaration};

use crate::answering::{Audience, IntentOutcome};
use crate::application::OpenAsked;
use crate::job_flow::refused_while_quitting;
use crate::state::Flow;
use crate::{
    DocumentId, DocumentLocation, DocumentPlace, DocumentPlaceKnown, Effect, OpenedDocument, OperationArguments, OperationOrigin, OperationSubject, PlaceNotFound,
    PlaceSearchId, RequestOrigin, StoreDiagnostic, StorePlatformRequest, StoreState,
};

/// Which document is where: what an open asks of every file it names. Going through the
/// documents instead would make a gesture that opens hundreds cost the square of their number
/// (0026 item 1).
#[derive(Debug, Default)]
pub(crate) struct OpenLocations {
    /// By the path as it was given. Oldest first. Mostly one; several if a link that is open leads
    /// elsewhere now, or a file was moved over another that is open.
    given: HashMap<DocumentLocation, Vec<DocumentId>>,
    /// Those of them whose place is known. Oldest first.
    placed: HashMap<DocumentPlace, Vec<DocumentId>>,
    /// How many are files.
    files: usize,
}

impl OpenLocations {
    /// By the path as it was given, and by nothing else.
    pub fn at(&self, location: &DocumentLocation) -> Option<DocumentId> {
        self.given.get(location)?.first().copied()
    }

    /// The rule (0066 section 1): one place is one document. Where the system did not say for either of the
    /// two, equal paths are.
    fn document_for(&self, given: &DocumentLocation, place: Option<&DocumentPlace>, has_place: impl Fn(DocumentId) -> bool) -> Option<DocumentId> {
        let there = self.given.get(given).into_iter().flatten().copied();
        let Some(place) = place else { return there.min() };
        // A path that is equal, of a document that is known to be elsewhere, is a link that was moved.
        there.filter(|document| !has_place(*document)).chain(self.placed.get(place).into_iter().flatten().copied()).min()
    }

    pub fn is_any_file_open(&self) -> bool {
        self.files > 0
    }

    pub fn add(&mut self, location: DocumentLocation, document: DocumentId) {
        self.files += usize::from(matches!(location, DocumentLocation::File(_)));
        put(&mut self.given, location, document);
    }

    pub fn remove(&mut self, location: &DocumentLocation, document: DocumentId) {
        if take(&mut self.given, location, document) {
            self.files -= usize::from(matches!(location, DocumentLocation::File(_)));
        }
    }
}

fn put<K: std::hash::Hash + Eq>(documents: &mut HashMap<K, Vec<DocumentId>>, key: K, document: DocumentId) {
    let there = documents.entry(key).or_default();
    there.insert(there.partition_point(|other| *other < document), document);
}

/// `false`: it was not there.
fn take<K: std::hash::Hash + Eq>(documents: &mut HashMap<K, Vec<DocumentId>>, key: &K, document: DocumentId) -> bool {
    let Some(there) = documents.get_mut(key) else { return false };
    let many = there.len();
    there.retain(|other| *other != document);
    let was_there = there.len() < many;
    if there.is_empty() {
        documents.remove(key);
    }
    was_there
}

type PlaceFound = Result<DocumentPlace, PlaceNotFound>;

/// What is being asked for, and who waits for it.
#[derive(Debug, Default)]
pub(crate) struct PlaceSearches {
    /// What has not been answered yet, and will be.
    underway: BTreeMap<PlaceSearchId, PlaceSearch>,
    /// The open documents among them.
    documents: BTreeSet<DocumentId>,
    /// In the order in which they were asked.
    waiting: BTreeMap<u64, WaitingRequest>,
    /// What the request that is being served has found out.
    of_this_request: HashMap<PathBuf, PlaceFound>,
    last_search: u64,
    last_request: u64,
}

#[derive(Debug)]
struct PlaceSearch {
    files: Vec<PathBuf>,
    whose: PlaceSearchedFor,
}

#[derive(Debug, Clone, Copy)]
enum PlaceSearchedFor {
    Document(DocumentId),
    Request(u64),
}

/// What is to be done when the places are known.
#[derive(Debug)]
pub(crate) enum WaitingWork {
    Open { locations: Vec<DocumentLocation>, origin: RequestOrigin },
    /// To each of the files by itself.
    ForEachFile {
        declared: &'static OperationDeclaration,
        files: Vec<PathBuf>,
        arguments: OperationArguments,
        for_each_file: Vec<&'static ParamDeclaration>,
        origin: OperationOrigin,
    },
    /// To an open document, or to the app.
    AsOne { declared: &'static OperationDeclaration, subject: OperationSubject, arguments: OperationArguments, origin: OperationOrigin },
}

impl WaitingWork {
    /// Whose places have to be known: whole paths, each once.
    fn files(&self) -> Vec<PathBuf> {
        let mut seen = BTreeSet::new();
        let mut files: Vec<PathBuf> = match self {
            Self::Open { locations, .. } => {
                let files = locations.iter().filter_map(|location| if let DocumentLocation::File(path) = location { Some(path.clone()) } else { None });
                files.collect()
            }
            Self::ForEachFile { files, .. } => files.clone(),
            Self::AsOne { declared, arguments, .. } => match declared.answers {
                // What such an operation answers for each file is which document that is.
                OperationAnswers::ForEach { param } => arguments.files(param).map(<[PathBuf]>::to_vec).unwrap_or_default(),
                OperationAnswers::AsOne => Vec::new(),
            },
        };
        files.retain(|file| file.is_absolute() && seen.insert(file.clone()));
        files
    }
}

#[derive(Debug)]
struct WaitingRequest {
    work: WaitingWork,
    asked: OpenAsked,
    audience: Audience,
    /// Of its own files. `None`: it has none, or they are in.
    search: Option<PlaceSearchId>,
    found: HashMap<PathBuf, PlaceFound>,
    also_needs: OpenPlacesNeeded,
}

/// Which of the open documents have to have been answered for.
#[derive(Debug, Clone, Copy)]
enum OpenPlacesNeeded {
    /// Its files are compared with each.
    OfEach,
    /// The job is held to it, and to no other.
    Of(DocumentId),
}

impl PlaceSearches {
    pub fn is_any_request_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    fn begin(&mut self, files: Vec<PathBuf>, whose: PlaceSearchedFor) -> PlaceSearchId {
        self.last_search += 1;
        let search = PlaceSearchId(self.last_search);
        self.underway.insert(search, PlaceSearch { files, whose });
        search
    }

    /// The first that waits for nothing any more.
    fn take_one_that_can_be_served(&mut self) -> Option<WaitingRequest> {
        let is_ready = |request: &WaitingRequest| {
            request.search.is_none()
                && match request.also_needs {
                    OpenPlacesNeeded::OfEach => self.documents.is_empty(),
                    OpenPlacesNeeded::Of(document) => !self.documents.contains(&document),
                }
        };
        let number = *self.waiting.iter().find(|(_, request)| is_ready(request))?.0;
        self.waiting.remove(&number)
    }
}

impl StoreState {
    /// Which open document `location` is, as far as the request that is being served knows where it is.
    pub(crate) fn document_for(&self, location: &DocumentLocation) -> Option<DocumentId> {
        let place = match location {
            DocumentLocation::File(path) => self.places.of_this_request.get(path).and_then(|place| place.as_ref().ok()),
            DocumentLocation::Nested { .. } => None,
        };
        let has_place = |document| matches!(self.view().place(document), Some(DocumentPlaceKnown::Found(_)));
        self.locations.document_for(location, place, has_place)
    }

    /// Of one that was opened just now, or has moved: its place is what the request found out, or is asked for.
    pub(crate) fn place_document(&mut self, document: DocumentId, effects: &mut Vec<Effect>) {
        let Some(DocumentLocation::File(file)) = self.documents.get(&document).map(|state| state.location.clone()) else { return };
        match self.places.of_this_request.get(&file).cloned() {
            Some(found) => self.document_is_at(document, found),
            None => {
                let search = self.places.begin(vec![file.clone()], PlaceSearchedFor::Document(document));
                self.places.documents.insert(document);
                effects.push(Effect::FindPlaces { search, files: vec![file], patience: self.place_patience });
                self.document_is(document, DocumentPlaceKnown::BeingAskedFor);
            }
        }
    }

    fn document_is_at(&mut self, document: DocumentId, found: PlaceFound) {
        if let Ok(place) = &found {
            put(&mut self.locations.placed, place.clone(), document);
        }
        self.document_is(document, found.map_or_else(DocumentPlaceKnown::NotFound, DocumentPlaceKnown::Found));
    }

    fn document_is(&mut self, document: DocumentId, place: DocumentPlaceKnown) {
        if let Some(state) = self.documents.get_mut(&document) {
            state.place = Some(place);
        }
    }

    /// It has closed, or is somewhere else now. Whatever is still said of where it was is not heard.
    pub(crate) fn forget_place(&mut self, document: DocumentId, place: Option<&DocumentPlaceKnown>) {
        match place {
            Some(DocumentPlaceKnown::Found(place)) => {
                take(&mut self.locations.placed, place, document);
            }
            Some(DocumentPlaceKnown::BeingAskedFor) => {
                self.places.documents.remove(&document);
                self.places.underway.retain(|_, search| !matches!(search.whose, PlaceSearchedFor::Document(whose) if whose == document));
            }
            Some(DocumentPlaceKnown::NotFound(_)) | None => {}
        }
    }

    /// `Err`: they are not as many as were asked for. Those that are missing count as not answered.
    pub(crate) fn places_found(&mut self, search: PlaceSearchId, places: Vec<PlaceFound>) -> Result<(), StoreDiagnostic> {
        // The document has closed, or has moved, or the app is quitting.
        let Some(PlaceSearch { files, whose }) = self.places.underway.remove(&search) else { return Ok(()) };
        let (asked, answered) = (files.len(), places.len());
        let places = places.into_iter().chain(std::iter::repeat(Err(PlaceNotFound::NoAnswerInTime)));
        let mut found: Vec<(PathBuf, PlaceFound)> = files.into_iter().zip(places).collect();
        for (file, place) in &found {
            match place {
                // Whoever opens it says so.
                Ok(_) | Err(PlaceNotFound::NothingThere) => {}
                Err(because @ (PlaceNotFound::NoAnswerInTime | PlaceNotFound::Refused(_))) => {
                    self.diagnostics.write(StoreDiagnostic::PlaceNotFound { file: file.clone(), because: because.clone() });
                }
            }
        }
        match whose {
            PlaceSearchedFor::Document(document) => {
                self.places.documents.remove(&document);
                if let Some((_, place)) = found.pop() {
                    self.document_is_at(document, place);
                }
            }
            PlaceSearchedFor::Request(number) => {
                if let Some(request) = self.places.waiting.get_mut(&number) {
                    request.search = None;
                    request.found = found.into_iter().collect();
                }
            }
        }
        if asked == answered { Ok(()) } else { Err(StoreDiagnostic::PlacesDoNotFit { asked, answered }) }
    }
}

impl Flow<'_> {
    /// Does it, or has it wait for the places that it needs (0066 section 3).
    pub(crate) fn when_places_are_known(&mut self, work: WaitingWork) -> IntentOutcome {
        if self.can_be_done_at_once(&work) { self.do_it(work) } else { IntentOutcome::WaitsForPlaces(Box::new(work)) }
    }

    fn can_be_done_at_once(&self, work: &WaitingWork) -> bool {
        let is_any_file_open = self.store.locations.is_any_file_open();
        match work {
            // They become no documents, so there is nothing to compare them with, each other included.
            WaitingWork::ForEachFile { .. } if !is_any_file_open => true,
            WaitingWork::Open { .. } | WaitingWork::ForEachFile { .. } => match work.files().len() {
                0 => true,
                1 => !is_any_file_open,
                _ => false,
            },
            WaitingWork::AsOne { .. } => match work.files().len() {
                0 => self.document_held_to(work).is_none_or(|document| !self.store.places.documents.contains(&document)),
                1 => !is_any_file_open,
                _ => false,
            },
        }
    }

    /// The document that a job of this may be held to (0068). The store does not know what the job will be, so it
    /// is every operation on a document that runs as one.
    fn document_held_to(&self, work: &WaitingWork) -> Option<DocumentId> {
        let WaitingWork::AsOne { declared, subject, .. } = work else { return None };
        let is_about_it = matches!(declared.target, OperationTarget::Document(_) | OperationTarget::DocumentOrFiles(_));
        subject.document().filter(|_| is_about_it && matches!(declared.runs, OperationRuns::AsJob { .. }))
    }

    pub(crate) fn wait_for_places(&mut self, work: WaitingWork, audience: Audience) {
        let files = work.files();
        let also_needs = match self.document_held_to(&work) {
            Some(document) if files.is_empty() => OpenPlacesNeeded::Of(document),
            _ => OpenPlacesNeeded::OfEach,
        };
        let places = &mut self.store.places;
        places.last_request += 1;
        let number = places.last_request;
        let search = (!files.is_empty()).then(|| places.begin(files.clone(), PlaceSearchedFor::Request(number)));
        places.waiting.insert(number, WaitingRequest { work, asked: self.asked, audience, search, found: HashMap::new(), also_needs });
        let patience = self.store.place_patience;
        self.effects.extend(search.map(|search| Effect::FindPlaces { search, files, patience }));
    }

    /// `false`: nobody waits, or not for what is known by now.
    pub(crate) fn serve_one_that_waited(&mut self) -> bool {
        let Some(WaitingRequest { work, asked, audience, found, .. }) = self.store.places.take_one_that_can_be_served() else { return false };
        self.asked = asked;
        self.last_job_before = self.store.jobs_started().last;
        self.store.places.of_this_request = found;
        let asked_for = if let WaitingWork::Open { locations, .. } = &work { Some(locations.clone()) } else { None };
        let outcome = self.do_it(work);
        self.store.places.of_this_request.clear();
        if let Some(asked_for) = asked_for {
            self.say_what_was_served(asked_for, &outcome);
        }
        self.tell(Ok(outcome), audience);
        true
    }

    /// Somebody quits. Whoever called is told, and the log is; a person who did this themself closes everything that says something
    /// was refused (0053 section 8), and is told nothing new.
    pub(crate) fn refuse_all_that_wait(&mut self) {
        let waiting = std::mem::take(&mut self.store.places.waiting);
        self.store.places.underway.retain(|_, search| matches!(search.whose, PlaceSearchedFor::Document(_)));
        for WaitingRequest { work, audience, .. } in waiting.into_values() {
            let outcome = IntentOutcome::Refused(refused_while_quitting());
            let audience = Audience { is_a_gesture: false, ..audience };
            if let WaitingWork::Open { locations, .. } = work {
                self.say_what_was_served(locations, &outcome);
            }
            self.tell(Ok(outcome), audience);
        }
    }

    fn say_what_was_served(&mut self, asked_for: Vec<DocumentLocation>, outcome: &IntentOutcome) {
        let documents: Vec<_> = match outcome {
            IntentOutcome::ForEach(items) => items.iter().map(|item| item.outcome.document).collect(),
            _ => vec![OpenedDocument::NotOpen; asked_for.len()],
        };
        self.store.outbox.platform_requests.push(StorePlatformRequest::OpenServed { items: asked_for.into_iter().zip(documents).collect() });
    }

    fn do_it(&mut self, work: WaitingWork) -> IntentOutcome {
        match work {
            WaitingWork::Open { locations, origin } => self.open_all(locations, origin),
            WaitingWork::ForEachFile { declared, files, arguments, for_each_file, origin } => {
                self.perform_for_each_file(declared, files, arguments, &for_each_file, origin).unwrap_or_else(IntentOutcome::Refused)
            }
            WaitingWork::AsOne { declared, subject, arguments, origin } => self.perform_as_one(declared, &subject, &arguments, origin),
        }
    }
}

/// Of a script, whose current folder is not ours.
pub(crate) fn give_the_whole_path(file: &Path) -> String {
    format!("“{}” does not say from where it is meant. Give the whole path of the file.", file.display())
}
