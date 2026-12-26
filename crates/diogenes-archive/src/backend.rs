//! The entry-level backend: something that opens an archive and can be asked
//! about its entries (0007 D1, D3).

use std::fmt::Debug;
use std::io::Read;
use std::ops::ControlFlow;

use diogenes_archive_model::{
    ArchiveCreateOptions, ArchiveListing, ArchiveOpenOptions, ArchiveSessionFacts, ArchiveVerb, BackendId, BackendPresence, BackendRefusal,
    BackendSelfTestReport, EntryDisagreementCounts, EntryOwnHeaderDisagreement, EntryRecord, EntryRef,
};

use crate::{
    ArchiveError, ArchiveRewriter, ArchiveSecrets, ArchiveSink, ArchiveSource, ArchiveWriter, BackendAttemptError, JobStageContext,
};

/// Opens an archive into a session that can list and read entries; may create
/// and rewrite (0007 D1).
///
/// One value per process, shared by all of a job's threads: it holds what it
/// takes to find the facility and nothing about any archive.
pub trait ArchiveBackend: Debug + Send + Sync {
    /// The same every time, and the same as the row's in the candidate set.
    fn id(&self) -> BackendId;

    /// Finds and loads the facility. Reads no archive bytes. Runs under the job
    /// host (0008), since loading foreign code can crash the process.
    ///
    /// The offers are an upper bound: `false` promises that it cannot, `true`
    /// says to ask a session (0007 D2), and every `true` has a fixture behind
    /// it (0007 D8). `code` is `Foreign` if anything but Rust runs *in this
    /// process*; the engine then refuses outside a worker (0007 D4.8), and the
    /// backend need not check.
    ///
    /// Called often and from several threads, so remember what was loaded. If
    /// the facility is not on this machine: `Absent`, with what was looked for
    /// and the system's own text.
    fn presence(&self) -> Result<BackendPresence, BackendRefusal>;

    /// Tries this file. The probe that counts: evidence about THIS file (0007
    /// D3).
    ///
    /// Read as much as it takes to fill in
    /// [`ArchiveSessionFacts`](ArchiveSession::facts) truthfully, and no more: the first
    /// thing a person does with an archive is to open it, and it may lie on a slow
    /// share. What takes going through the entries themselves is for later. If the
    /// archive has no index, say
    /// [`AfterAllEntries`](diogenes_archive_model::ArchiveContentsFacts::AfterAllEntries) of what
    /// is true of all of them, and [`list`](ArchiveSession::list) finds it out; what an entry's own
    /// header says against the index is for
    /// [`compare_own_headers`](ArchiveSession::compare_own_headers) (0037). The session may
    /// outlive `source` and `cx`: take a reader from the one and clone the other.
    ///
    /// What protects whoever reads, such as a bound on data that entries share, has to be
    /// settled here all the same, and by each session anew: no session is told what an earlier
    /// one found (0037 item 5.1).
    ///
    /// # Refusing
    ///
    /// Any refusal lets the next candidate try (0007 D4.2). `NotThisFormat`: it
    /// does not look like one. `Malformed`: it does, and is broken; whoever
    /// accepts it later is recorded as lenient. `Unsupported`: a sound archive
    /// that needs something this backend lacks. `Failed`: the backend's own
    /// trouble. Say which in the archive's terms: the text is for the log, and for
    /// scripts, when nothing opens it. A person is told what kind of refusal it was
    /// (0024 item 3).
    ///
    /// The other variants of [`BackendAttemptError`] stop the chain (0007 D4.2;
    /// 0016 item 1). What is returned is believed: the engine does not look
    /// behind it.
    ///
    /// # An archive that says two things
    ///
    /// If it leads to two sets of files, return
    /// [`Disputed`](BackendAttemptError::Disputed) unless `options.reading` says
    /// which to open; if it leads to one and something it says about that is false,
    /// open it and report that (0024 item 1). A backend that does not look sets
    /// [`compares_descriptions`](ArchiveSessionFacts::compares_descriptions) to
    /// `false`, ignores `Undisputed` and `Preferred`, and refuses `At` with
    /// `Unsupported(Other(..))`: it would seal a wish that it did not grant.
    ///
    /// A backend that has found a dispute returns a session, `Disputed`, `Io`,
    /// `Cancelled` or `PasswordRequired`. It never returns `Refused`, whatever
    /// `options.reading` says: a refusal invites the next candidate, and what was
    /// agreed to is a reading of *yours* (0031 item 2). So
    /// [`readings`](diogenes_archive_model::ArchiveDispute::readings) names only what
    /// was tried and opens; if nothing does, `Preferred` is `Disputed` again.
    /// `testing::assert_a_dispute_is_answered_by_whoever_found_it` holds you to it.
    ///
    /// # An encrypted directory
    ///
    /// [`ask`](JobStageContext::ask) for the password (`for_entry: None`,
    /// `attempt` from 1 and rising until one fits), since this method is given no
    /// [`ArchiveSecrets`]; if the answer is `Dismissed`, return
    /// [`PasswordRequired`](BackendAttemptError::PasswordRequired). The session
    /// keeps a password that fitted and tries it on locked entries while
    /// `secrets` is `NotAsked`, so that nobody is asked twice for one thing.
    fn open(&self, source: &dyn ArchiveSource, options: &ArchiveOpenOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveSession>, BackendAttemptError>;

    /// Starts a new archive of `sink.format`. Called only for a format whose
    /// offer has `create`.
    ///
    /// Refuse an option that cannot be honoured, with `Unsupported`; never
    /// replace it in silence. The staged file may be made here or by the first
    /// `add`; another candidate's attempt may have left one, so
    /// [`ArchiveSink::open`] empties it. If `options.encryption` is set, ask for
    /// the password as in [`open`](Self::open).
    ///
    /// By default declines: `NotOffered` (0007 D3).
    fn create(&self, sink: &ArchiveSink, options: &ArchiveCreateOptions, cx: &JobStageContext) -> Result<Box<dyn ArchiveWriter>, BackendAttemptError> {
        let _ = (options, cx);
        Err(BackendRefusal::NotOffered { verb: ArchiveVerb::Create, format: sink.format.clone() }.into())
    }

    /// Embedded fixtures per offered format: open, list, read one entry,
    /// compare (0007 D3).
    ///
    /// Report each format as passed or failed; leave out one that was not
    /// tested, which is a different thing (0014 item 1). A failure is a finding
    /// and not an error, so there is no `Result`; if `cx` says the job is
    /// cancelled, return what is known.
    ///
    /// Do not test writing. Reading back what one wrote oneself does not notice
    /// an error made both ways, and a backend cannot name another (0012 "The
    /// crates"). The engine can: a probe job has every backend that offers
    /// `create` write an archive through this trait, and another read it (0016
    /// item 2).
    fn self_test(&self, cx: &JobStageContext) -> BackendSelfTestReport;
}

/// One opened archive (0007 D3). Used by one thread at a time, and may move
/// between threads.
///
/// The same backend build, on the same bytes, with the same options, must give
/// every session the same entries under the same ordinals: every later job
/// addresses entries by them (0007 D5).
pub trait ArchiveSession: Debug + Send {
    /// What this archive turned out to be. Known when `open` returns, and the
    /// same for the life of the session.
    fn facts(&self) -> &ArchiveSessionFacts;

    /// Every record of the archive, in this backend's order, exactly once. No
    /// folding, hiding or synthesis (0007 D3): two entries of one name are two
    /// records, a folder that only a path implies is none, and `__MACOSX/` is
    /// listed like anything else.
    ///
    /// Ordinals count from 0 in that order. Hand each record over as soon as it
    /// is known and keep none: a million of them are most of a gigabyte (0014).
    /// Checkpoint between entries. May be called again. `sink` may take its time
    /// (the job is paused, a pipe is full), so hold no lock across it that
    /// another session of the archive needs.
    ///
    /// The result has what is true of all entries, the same as in the facts if those have it
    /// already, and seals what was sent; fold that with
    /// [`ArchiveListingDigest`](crate::ArchiveListingDigest). `archive` is the
    /// source's [`len`](crate::ArchiveSource::len) and
    /// [`modified`](crate::ArchiveSource::modified), kept since `open`, and, for a
    /// zip, where its directory is.
    ///
    /// If `sink` answers `Break`, return
    /// [`ListingStopped`](ArchiveError::ListingStopped): there is no seal for
    /// part of a listing (0014 item 5).
    fn list(&mut self, sink: &mut dyn FnMut(EntryRecord) -> ControlFlow<()>, cx: &JobStageContext) -> Result<ArchiveListing, ArchiveError>;

    /// Compares what listing did not need: each entry's own header with the index (0024 item 2;
    /// 0037 item 3). One call of `sink` for each entry, in the listing's order, with the
    /// entry's ordinal and what differs, which is mostly nothing.
    ///
    /// Called after [`list`](Self::list), if the facts say `compares_descriptions`. Nobody waits
    /// for it, and an error says nothing about the listing. So it can take as long as it
    /// has to; but it must not cost out of proportion to the archive either. Stop with
    /// [`LongerThanTheFile`](OwnHeaderComparison::LongerThanTheFile) if the headers together are.
    /// Checkpoint between entries. If `sink` answers `Break`, return
    /// [`ListingStopped`](ArchiveError::ListingStopped).
    ///
    /// By default there is nothing to compare.
    fn compare_own_headers(
        &mut self,
        sink: &mut dyn FnMut(u64, EntryOwnHeaderDisagreement) -> ControlFlow<()>,
        cx: &JobStageContext,
    ) -> Result<OwnHeaderComparison, ArchiveError> {
        let _ = (sink, cx);
        Ok(OwnHeaderComparison::NotCompared)
    }

    /// Any entry, any order, repeatedly. `None`: this session, on this file,
    /// cannot. The answer does not change during a session.
    ///
    /// `Some` says that it can be done and not that it is cheap: a solid 7z
    /// answers `Some`, with `independence: SolidBlocks`, and the planner reads
    /// it in sequence all the same (0007 D3).
    fn indexed(&mut self) -> Option<&mut dyn ArchiveIndexedReader>;

    /// A second handle on the same archive for another thread to read from
    /// (0008 §4's `PerEntryFanOut`), with the same facts and ordinals and
    /// nothing else in common. Do not parse the archive again: share what was
    /// learnt and [`reopen`](crate::ArchiveSourceReader::reopen) the reader.
    ///
    /// Called only if [`indexed`](Self::indexed) is `Some`: threads have no use
    /// for several handles that can each only read everything in turn. A session
    /// that has no index and cannot do this returns
    /// [`Unsupported`](ArchiveError::Unsupported).
    fn try_clone(&self) -> Result<Box<dyn ArchiveSession>, ArchiveError>;

    /// One forward pass in archive order. Every session can do this; it uses
    /// the session up (0007 D3). It starts at the first entry whatever was done
    /// with the session before.
    fn into_sequential(self: Box<Self>) -> Result<Box<dyn ArchiveSequentialReader>, ArchiveError>;

    /// A writer into `sink` that can copy this session's entries without
    /// re-encoding them (0007 D3). Not called if the facts say `modifiability:
    /// None`. As for refusals and errors, see [`ArchiveBackend::create`].
    ///
    /// The new archive holds only what is added and carried over. `sink` is
    /// never the archive being read, and its format is this session's.
    ///
    /// By default declines: `NotOffered`.
    fn begin_rewrite<'s>(
        &'s mut self,
        sink: &ArchiveSink,
        options: &ArchiveCreateOptions,
        cx: &JobStageContext,
    ) -> Result<Box<dyn ArchiveRewriter + 's>, BackendAttemptError> {
        let _ = (sink, options, cx);
        Err(BackendRefusal::NotOffered { verb: ArchiveVerb::Rewrite, format: self.facts().format.clone() }.into())
    }
}

/// How [`ArchiveSession::compare_own_headers`] ended, if nothing kept it from its end (0037
/// item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnHeaderComparison {
    /// There is no second description, or this backend does not look at it.
    NotCompared,
    /// Every entry was.
    Finished,
    /// So many that they would be longer than the file if they were all true.
    LongerThanTheFile,
}

/// Reads entries in any order (0007 D3).
///
/// Both methods first verify `entry`: there is an entry of that ordinal here
/// and its check is the same, or else
/// [`EntryDoesNotMatch`](ArchiveError::EntryDoesNotMatch). Never look for a
/// better match (0007 D5).
pub trait ArchiveIndexedReader: Debug + Send {
    /// What [`ArchiveSession::list`] says of one entry, without listing the
    /// others: a job that has only an `EntryRef` must know what the entry is
    /// called and whether it is a file before it asks for any data. In constant
    /// time, since one entry of a large archive is opened with a double click
    /// (0016 item 9).
    fn record(&mut self, entry: &EntryRef) -> Result<EntryRecord, ArchiveError>;

    /// The data of one entry, decoded and decrypted, from its start.
    ///
    /// The reader ends after the last byte, and its last read compares the
    /// checksum if the archive has one: a difference is
    /// [`Damaged`](ArchiveError::Damaged) and not an end. An entry that is not a
    /// file has no data; its link target is in the metadata.
    ///
    /// If the entry is locked and `secrets` does not open it:
    /// [`PasswordRequired`](ArchiveError::PasswordRequired), here and not from
    /// the first read if the format can tell. The engine checkpoints between
    /// reads, so a single `read` must not decode without bound; a solid block
    /// that has to be skipped through is the exception, and there use the clone
    /// of the context the session was opened with.
    ///
    /// Only the data: what a named attribute or stream of the entry *holds* has
    /// no way out of a backend yet, nor into a writer (0016 Deferred 2).
    ///
    /// If an entry has a header of its own, compare it here and now, whatever was compared
    /// before: a job trusts no other for that (0037 item 5). The index is believed (0024
    /// item 4).
    fn open_entry(&mut self, entry: &EntryRef, secrets: &ArchiveSecrets) -> Result<Box<dyn Read + Send + '_>, ArchiveError>;

    /// How many entries' own headers this handle has compared because their data was asked for,
    /// and how that came out. A clone starts at 0, and whoever has several adds them up.
    ///
    /// By default none, as where there is nothing to compare.
    fn own_headers_met(&self) -> (u64, EntryDisagreementCounts) {
        (0, EntryDisagreementCounts::default())
    }
}

/// Reads all entries once, in archive order (0007 D3).
pub trait ArchiveSequentialReader: Debug + Send {
    /// The next entry and its data, or `None` after the last. The previous
    /// entry's data becomes unreadable when this is called. That is the format,
    /// stated in the signature (0007 D3).
    ///
    /// The records are those [`ArchiveSession::list`] gives, in the same order.
    /// Data that was not read is skipped, checkpointing with a clone of the
    /// context the session was opened with, since skipping may mean decoding. As for the reader, see
    /// [`ArchiveIndexedReader::open_entry`].
    ///
    /// # A locked entry
    ///
    /// There is no going back, so what happens depends on whether there may yet
    /// be a password (no ruling fixes this; 0008 §3 needs both, to park for an
    /// answer and to skip):
    ///
    /// - `NotAsked`, or a `Password` that does not open it:
    ///   [`PasswordRequired`](ArchiveError::PasswordRequired), and the reader
    ///   stays where it is. The next call offers the same entry again.
    /// - `Declined`: the record, with a reader that fails with
    ///   `PasswordRequired`. The next call goes on.
    ///
    /// After any other error the reader is finished and is not called again. An
    /// error from an entry's *data* does not finish it.
    fn next_entry(&mut self, secrets: &ArchiveSecrets) -> Result<Option<(EntryRecord, &mut dyn Read)>, ArchiveError>;

    /// As [`ArchiveIndexedReader::own_headers_met`].
    fn own_headers_met(&self) -> (u64, EntryDisagreementCounts) {
        (0, EntryDisagreementCounts::default())
    }
}
