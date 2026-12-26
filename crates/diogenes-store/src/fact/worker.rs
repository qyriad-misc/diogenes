//! The threads on which facts are worked out: one for each part that is in view, so that a sum over a
//! million entries holds up nobody else's (0025 item 5.3).
#![expect(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "these are threads that work facts out: waiting is what they do between requests, and nothing here is called by `update`"
)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

use diogenes_ui_model::PartId;

use super::{FactRequest, StoreFactSource};
use crate::{DocumentId, Message, StoreInbox};

/// Works out what was asked for last, of each part, and posts it.
#[derive(Debug)]
pub(crate) struct FactThreads {
    source: Arc<dyn StoreFactSource>,
    inbox: StoreInbox,
    running: BTreeMap<(DocumentId, PartId), FactThread>,
}

impl FactThreads {
    pub fn new(source: Arc<dyn StoreFactSource>, inbox: StoreInbox) -> Self {
        Self { source, inbox, running: BTreeMap::new() }
    }

    /// Whatever is being worked out for the same part is given up. Does not wait.
    pub fn submit(&mut self, request: FactRequest) {
        let key @ (document, part) = (request.basis.publication.document, request.part);
        // One that has panicked has said so, and takes nothing any more.
        if self.running.get(&key).is_some_and(|thread| thread.0.ask(&request)) {
            return;
        }
        let shared = Arc::new(Shared { wanted: Mutex::new(Wanted { request: Some(request), cancelled: Arc::default(), over: false }), changed: Condvar::new() });
        let works = FactWorks { shared: Arc::clone(&shared), source: Arc::clone(&self.source), inbox: self.inbox.clone(), document, part };
        match thread::Builder::new().name("diogenes-facts".to_owned()).spawn(move || works.run()) {
            Ok(_) => drop(self.running.insert(key, FactThread(shared))),
            Err(error) => {
                let because = format!("no thread could be started to work it out ({error}); it shows nothing new");
                self.inbox.post(Message::FactsNotDerived { document, part, because });
            }
        }
    }

    pub fn forget(&mut self, document: DocumentId, part: PartId) {
        self.running.remove(&(document, part));
    }

    pub fn forget_all_of(&mut self, document: DocumentId) {
        self.running.retain(|(of, _), _| *of != document);
    }
}

/// Ends its thread when it goes, as soon as that looks up.
struct FactThread(Arc<Shared>);

impl fmt::Debug for FactThread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FactThread")
    }
}

impl Drop for FactThread {
    fn drop(&mut self) {
        self.0.end();
    }
}

#[derive(Debug)]
struct Shared {
    wanted: Mutex<Wanted>,
    changed: Condvar,
}

#[derive(Debug)]
struct Wanted {
    request: Option<FactRequest>,
    /// Of the one that is being worked on.
    cancelled: Arc<AtomicBool>,
    over: bool,
}

impl Shared {
    fn wanted(&self) -> MutexGuard<'_, Wanted> {
        // Every statement that writes to it leaves it whole.
        self.wanted.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `false`: there is nobody to ask.
    fn ask(&self, request: &FactRequest) -> bool {
        let mut wanted = self.wanted();
        if wanted.over {
            return false;
        }
        wanted.cancelled.store(true, Ordering::Relaxed);
        wanted.request = Some(request.clone());
        self.changed.notify_one();
        true
    }

    fn end(&self) {
        let mut wanted = self.wanted();
        wanted.cancelled.store(true, Ordering::Relaxed);
        (wanted.over, wanted.request) = (true, None);
        self.changed.notify_one();
    }

    fn next(&self) -> Option<(FactRequest, Arc<AtomicBool>)> {
        let mut wanted = self.wanted();
        loop {
            if wanted.over {
                return None;
            }
            if let Some(request) = wanted.request.take() {
                wanted.cancelled = Arc::default();
                return Some((request, Arc::clone(&wanted.cancelled)));
            }
            wanted = self.changed.wait(wanted).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[derive(Debug)]
struct FactWorks {
    shared: Arc<Shared>,
    source: Arc<dyn StoreFactSource>,
    inbox: StoreInbox,
    document: DocumentId,
    part: PartId,
}

impl FactWorks {
    fn run(self) {
        while let Some((FactRequest { part, sheet, basis }, cancelled)) = self.shared.next() {
            let values = self.source.facts(sheet, &basis, &cancelled);
            let revision = basis.publication.revision;
            // It may hold the last of an old snapshot, and the next request may be long in coming.
            drop(basis);
            if !cancelled.load(Ordering::Relaxed) {
                self.inbox.post(Message::FactsDerived { document: self.document, part, revision, values });
            }
        }
    }
}

/// The application's code has panicked, or this has. Whoever looks at the part would else see old
/// values and nobody know why.
impl Drop for FactWorks {
    fn drop(&mut self) {
        if thread::panicking() {
            self.shared.end();
            let because = "the thread that works it out has panicked, which is a mistake in the application's fact source; it shows what it did until something changes".to_owned();
            self.inbox.post(Message::FactsNotDerived { document: self.document, part: self.part, because });
        }
    }
}
