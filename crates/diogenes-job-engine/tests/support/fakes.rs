//! Backends that do what a backend should not, around the toy one.

use std::ops::ControlFlow;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend, ToyArchiveSource, toy_format};
use diogenes_archive::{
    ArchiveBackend, ArchiveError, ArchiveIndexedReader, ArchiveListingDigest, ArchiveSequentialReader, ArchiveSession, ArchiveSource,
    BackendAttemptError, JobStageContext, OwnHeaderComparison,
};
use diogenes_archive_model::{
    ArchiveContainer, ArchiveDispute, ArchiveFormat, ArchiveListing, ArchiveListingSeal, ArchiveOpenOptions, ArchiveSessionFacts, BackendId, BackendPresence, BackendRefusal,
    BackendSelfTestReport, EntryOwnHeaderDisagreement, EntryRecord,
};
use diogenes_job_model::{JobSyscall, JobSyscallSite};

use crate::shared::wire;

/// Shut until opened: a disk that does not answer.
#[derive(Debug, Clone, Default)]
pub struct Gate(Arc<(Mutex<bool>, Condvar)>);

impl Gate {
    pub fn open(&self) {
        *self.0.0.lock().unwrap() = true;
        self.0.1.notify_all();
    }

    pub fn pass(&self) {
        let shut = self.0.0.lock().unwrap();
        drop(self.0.1.wait_while(shut, |is_open| !*is_open).unwrap());
    }
}

#[derive(Debug, Clone)]
pub enum Misbehaviour {
    PanicsWhenLookedFor,
    PanicsInOpen,
    /// After every entry was sent.
    SealsSomethingElse,
    /// Half way in, the disk fails.
    MeetsAnIoError,
    /// Not a fault, but it ends a chain as those do (0024).
    FindsADispute(ArchiveDispute),
    /// In `open`, inside a marked system call on the archive.
    IsStuck(Gate),
    /// In `open`, a second of short waits, each inside a marked system call.
    IsSlow,
    /// In `open`, and says nothing about it.
    IsStuckSilently(Gate),
}

#[derive(Debug, Clone)]
pub struct MisbehavingBackend {
    id: String,
    how: Misbehaviour,
}

impl MisbehavingBackend {
    pub fn new(id: &str, how: Misbehaviour) -> Self {
        Self { id: id.to_owned(), how }
    }
}

impl ArchiveBackend for MisbehavingBackend {
    fn id(&self) -> BackendId {
        BackendId(self.id.clone())
    }

    fn presence(&self) -> Result<BackendPresence, BackendRefusal> {
        if let Misbehaviour::PanicsWhenLookedFor = self.how {
            panic!("the library was not what it seemed");
        }
        ToyArchiveBackend::new(&self.id).presence()
    }

    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
        let site = JobSyscallSite { call: JobSyscall::Read, path: wire(source.local_path().unwrap()) };
        match &self.how {
            Misbehaviour::PanicsWhenLookedFor => unreachable!("`presence` came first"),
            Misbehaviour::PanicsInOpen => panic!("index out of bounds: the len is 3 but the index is 7"),
            Misbehaviour::MeetsAnIoError => return Err(BackendAttemptError::Io { site, error: "Input/output error (os error 5)".to_owned() }),
            Misbehaviour::FindsADispute(dispute) => return Err(BackendAttemptError::Disputed(Box::new(dispute.clone()))),
            Misbehaviour::IsStuck(gate) => {
                let _inside = cx.entering(site);
                gate.pass();
            }
            Misbehaviour::IsSlow => {
                for _ in 0..100 {
                    let _inside = cx.entering(site.clone());
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            Misbehaviour::IsStuckSilently(gate) => gate.pass(),
            Misbehaviour::SealsSomethingElse => {}
        }
        let inside = ToyArchiveBackend::new(&self.id).open(source, options, cx)?;
        Ok(Box::new(OddSession { inside, copies: 1, pause: Duration::ZERO, seals_something_else: matches!(self.how, Misbehaviour::SealsSomethingElse) }))
    }

    fn self_test(&self, _cx: &JobStageContext) -> BackendSelfTestReport {
        BackendSelfTestReport::default()
    }
}

/// Opens anything that is called a zip and says nothing about it, as a library does that
/// does not compare what an archive says twice: what stands behind `rust-zip` in a chain
/// until libarchive does (0031 item 5.4). It shows one entry that is in no archive, so
/// that whoever sees it knows who was asked. As the contract has it, it declines `At`.
#[derive(Debug, Clone, Copy)]
pub struct CarelessZipBackend;

impl CarelessZipBackend {
    pub const NAME: &str = "careless";
    pub const ENTRY: &str = "in-no-reading-of-it.txt";
}

impl ArchiveBackend for CarelessZipBackend {
    fn id(&self) -> BackendId {
        BackendId(Self::NAME.to_owned())
    }

    fn presence(&self) -> Result<BackendPresence, BackendRefusal> {
        let mut presence = ToyArchiveBackend::new(Self::NAME).presence()?;
        let zip = ArchiveFormat { container: ArchiveContainer::Zip, filters: Vec::new() };
        presence.offers.iter_mut().filter(|offer| offer.format == toy_format()).for_each(|offer| offer.format = zip.clone());
        Ok(presence)
    }

    fn open(&self, _: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
        let its_own_idea = ToyArchiveSource::new(ToyArchive::independent().file(Self::ENTRY, "").to_bytes());
        ToyArchiveBackend::new(Self::NAME).open(&its_own_idea, options, cx)
    }

    fn self_test(&self, _cx: &JobStageContext) -> BackendSelfTestReport {
        BackendSelfTestReport::default()
    }
}

/// How [`ComparingBackend`] ends.
#[derive(Debug, Clone)]
pub enum ComparisonEnding {
    /// As the contract has it.
    Ends(Result<OwnHeaderComparison, ArchiveError>),
    /// In a marked system call, until the gate is opened.
    IsStuck(Gate),
    Panics,
}

/// The toy one, which says that it compares entries' own headers and makes the answers up.
#[derive(Debug, Clone)]
pub struct ComparingBackend {
    /// What differs of each of the first so many entries.
    pub finds: Vec<EntryOwnHeaderDisagreement>,
    /// Before each of them, as a slow disk has it.
    pub pause: Duration,
    pub ending: ComparisonEnding,
}

impl ArchiveBackend for ComparingBackend {
    fn id(&self) -> BackendId {
        BackendId("comparing".to_owned())
    }

    fn presence(&self) -> Result<BackendPresence, BackendRefusal> {
        ToyArchiveBackend::new("comparing").presence()
    }

    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
        let inside = ToyArchiveBackend::new("comparing").open(source, options, cx)?;
        let facts = ArchiveSessionFacts { compares_descriptions: true, ..inside.facts().clone() };
        let site = JobSyscallSite { call: JobSyscall::Read, path: wire(source.local_path().unwrap()) };
        Ok(Box::new(ComparingSession { inside, facts, site, by: self.clone() }))
    }

    fn self_test(&self, _cx: &JobStageContext) -> BackendSelfTestReport {
        BackendSelfTestReport::default()
    }
}

#[derive(Debug)]
struct ComparingSession {
    inside: Box<dyn ArchiveSession>,
    facts: ArchiveSessionFacts,
    site: JobSyscallSite,
    by: ComparingBackend,
}

impl ArchiveSession for ComparingSession {
    fn facts(&self) -> &ArchiveSessionFacts {
        &self.facts
    }

    fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext) -> Result<ArchiveListing, ArchiveError> {
        self.inside.list(sink, cx)
    }

    fn compare_own_headers(
        &mut self,
        sink: &mut dyn FnMut(u64, EntryOwnHeaderDisagreement) -> ControlFlow<()>,
        cx: &JobStageContext,
    ) -> Result<OwnHeaderComparison, ArchiveError> {
        for (ordinal, disagrees) in (0..).zip(&self.by.finds) {
            cx.checkpoint()?;
            std::thread::sleep(self.by.pause);
            if sink(ordinal, *disagrees).is_break() {
                return Err(ArchiveError::ListingStopped);
            }
        }
        match &self.by.ending {
            ComparisonEnding::Ends(ended) => ended.clone(),
            ComparisonEnding::IsStuck(gate) => {
                let _inside = cx.entering(self.site.clone());
                gate.pass();
                Ok(OwnHeaderComparison::Finished)
            }
            ComparisonEnding::Panics => panic!("the header was longer than it said"),
        }
    }

    fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader> {
        self.inside.indexed()
    }

    fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError> {
        self.inside.try_clone()
    }

    fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError> {
        self.inside.into_sequential()
    }
}

/// Lists the first entry of a toy archive `copies` times, under numbers of their
/// own. Nearly for ever is `u64::MAX`.
#[derive(Debug, Clone)]
pub struct EndlessBackend {
    pub copies: u64,
    /// Before each entry, as a slow disk has it.
    pub pause: Duration,
}

impl EndlessBackend {
    pub fn of(copies: u64) -> Self {
        Self { copies, pause: Duration::ZERO }
    }
}

impl ArchiveBackend for EndlessBackend {
    fn id(&self) -> BackendId {
        BackendId("endless".to_owned())
    }

    fn presence(&self) -> Result<BackendPresence, BackendRefusal> {
        ToyArchiveBackend::new("endless").presence()
    }

    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError> {
        let inside = ToyArchiveBackend::new("endless").open(source, options, cx)?;
        Ok(Box::new(OddSession { inside, copies: self.copies, pause: self.pause, seals_something_else: false }))
    }

    fn self_test(&self, _cx: &JobStageContext) -> BackendSelfTestReport {
        BackendSelfTestReport::default()
    }
}

#[derive(Debug)]
struct OddSession {
    inside: Box<dyn ArchiveSession>,
    copies: u64,
    pause: Duration,
    seals_something_else: bool,
}

impl ArchiveSession for OddSession {
    fn facts(&self) -> &ArchiveSessionFacts {
        self.inside.facts()
    }

    fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext) -> Result<ArchiveListing, ArchiveError> {
        let mut first = None;
        let mut keep_first = |record| {
            first.get_or_insert(record);
            ControlFlow::Continue(())
        };
        let ArchiveListing { seal, findings } = self.inside.list(&mut keep_first, cx)?;
        let mut record = first.expect("the archive has an entry");

        let mut digest = ArchiveListingDigest::new();
        for ordinal in 0..self.copies {
            cx.checkpoint()?;
            std::thread::sleep(self.pause);
            record.ordinal = ordinal;
            digest.add(&record);
            if sink(record.clone()).is_break() {
                return Err(ArchiveError::ListingStopped);
            }
        }
        let entries = digest.entries() + u64::from(self.seals_something_else);
        Ok(ArchiveListing { seal: ArchiveListingSeal { entries, digest: digest.digest(), ..seal }, findings })
    }

    fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader> {
        None
    }

    fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError> {
        self.inside.try_clone()
    }

    fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError> {
        self.inside.into_sequential()
    }
}
