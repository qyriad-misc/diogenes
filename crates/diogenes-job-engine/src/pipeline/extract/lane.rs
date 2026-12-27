//! One thread decodes, others write: the stream lane, and the one decoder of an
//! archive that has to be read in order (0008 §4).
//!
//! Between them is a fixed number of chunks that go round, so that a lane's memory is
//! `chunk × depth` whatever the size of an entry, or what the archive says it is.

use std::fmt;
use std::io::Read;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use diogenes_archive::{ArchiveError, JobCancelled};

use super::entry::{EntryToWrite, ExtractionTicket, fill};
use crate::pipeline::queue::{JobQueue, JobQueueRefusal, LOOK_AGAIN};
use crate::pipeline::stage::JobStage;

/// What the decoder and its writers share.
#[derive(Debug)]
pub(crate) struct ExtractionLane {
    chunks: Arc<ChunkPool>,
    entries: JobQueue<LaneEntry>,
    depth: usize,
    /// Entries that were sent and that no writer has done with.
    under_way: Mutex<u64>,
    one_is_done: Condvar,
}

/// One entry on its way through a lane. Its writer has the last word about it.
#[derive(Debug)]
pub(crate) struct LaneEntry {
    pub(crate) entry: EntryToWrite,
    pub(crate) ticket: ExtractionTicket,
    pub(crate) data: Arc<JobQueue<LanePiece>>,
}

/// Of an entry's data. If the queue ends without any of the last three, the decoder was
/// cancelled.
#[derive(Debug)]
pub(crate) enum LanePiece {
    Chunk(PooledChunk),
    /// And the end. Most entries are one of these and nothing else: handing over each
    /// piece can cost two threads a turn, which is as much as making a small file.
    LastChunk(PooledChunk),
    End,
    /// It cannot be read any further.
    Failed(ArchiveError),
}

impl ExtractionLane {
    pub(crate) fn new(chunk: u32, depth: u32) -> Self {
        let depth = depth as usize;
        // As many entries ahead as there are chunks: small ones have one each, and a
        // decoder that waited for a writer after every entry would hand its processor over
        // twice for each.
        Self { chunks: Arc::new(ChunkPool::new(chunk as usize, depth)), entries: JobQueue::holding(depth), depth, under_way: Mutex::new(0), one_is_done: Condvar::new() }
    }

    /// For a writer: the next entry, or `None` if there are no more.
    pub(crate) fn next(&self, stage: &JobStage) -> Result<Option<LaneEntry>, JobCancelled> {
        self.entries.pop(stage)
    }

    /// For a writer: the entry that it got last has its place, or never will.
    pub(crate) fn done(&self) {
        *self.under_way() -= 1;
        self.one_is_done.notify_all();
    }

    /// For the decoder: waits until nothing that it has sent is still to get its place.
    pub(crate) fn wait_until_all_is_done(&self, stage: &JobStage) -> Result<(), JobCancelled> {
        let mut waiting = None;
        loop {
            let under_way = self.under_way();
            if *under_way == 0 {
                return Ok(());
            }
            waiting.get_or_insert_with(|| stage.waiting());
            let _ = self.one_is_done.wait_timeout(under_way, LOOK_AGAIN).unwrap_or_else(PoisonError::into_inner);
            stage.cx.checkpoint()?;
        }
    }

    fn under_way(&self) -> MutexGuard<'_, u64> {
        self.under_way.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The decoder has read its last entry.
    pub(crate) fn close(&self) {
        self.entries.close();
    }

    /// Sends one entry through. Returns when the last of it is on its way, or when its
    /// writer has given it up.
    pub(crate) fn feed(&self, entry: EntryToWrite, ticket: ExtractionTicket, data: &mut dyn Read, stage: &JobStage) -> Result<(), JobCancelled> {
        let pieces = Arc::new(JobQueue::holding(self.depth));
        *self.under_way() += 1;
        // The writers close it only when they are gone, and then the job ends.
        self.entries.push(LaneEntry { entry, ticket, data: pieces.clone() }, stage).map_err(|_| JobCancelled)?;
        loop {
            let piece = match self.chunks.take(stage)? {
                Err(no_memory) => LanePiece::Failed(no_memory),
                Ok(mut chunk) => match fill(data, &mut chunk.bytes, stage) {
                    Ok(0) => LanePiece::End,
                    Ok(len) => {
                        chunk.len = len;
                        if len < chunk.bytes.len() { LanePiece::LastChunk(chunk) } else { LanePiece::Chunk(chunk) }
                    }
                    Err(ArchiveError::Cancelled) => return Err(JobCancelled),
                    Err(error) => LanePiece::Failed(error),
                },
            };
            let is_last = !matches!(piece, LanePiece::Chunk(_));
            match pieces.push(piece, stage) {
                Ok(()) if is_last => return Ok(()),
                Ok(()) => {}
                Err(JobQueueRefusal::Closed(_)) => return Ok(()),
                Err(JobQueueRefusal::Cancelled) => return Err(JobCancelled),
            }
        }
    }
}

/// The chunks of one lane, made when they are first needed: most jobs have no entry
/// that needs all of them.
struct ChunkPool {
    chunk: usize,
    most: usize,
    state: Mutex<ChunkPoolState>,
    returned: Condvar,
}

#[derive(Default)]
struct ChunkPoolState {
    free: Vec<Vec<u8>>,
    made: usize,
}

/// How many and not what is in them: they are megabytes of somebody's files.
impl fmt::Debug for ChunkPoolState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { free, made } = self;
        f.debug_struct("ChunkPoolState").field("free", &free.len()).field("made", made).finish()
    }
}

impl ChunkPool {
    fn new(chunk: usize, most: usize) -> Self {
        Self { chunk, most, state: Mutex::default(), returned: Condvar::new() }
    }

    /// Waits until one is free. The inner `Err`: there is no memory for even one.
    fn take(self: &Arc<Self>, stage: &JobStage) -> Result<Result<PooledChunk, ArchiveError>, JobCancelled> {
        let mut waiting = None;
        loop {
            let mut state = self.state();
            if let Some(bytes) = state.free.pop() {
                return Ok(Ok(PooledChunk { bytes, len: 0, pool: self.clone() }));
            }
            if state.made < self.most {
                let mut bytes = Vec::new();
                if bytes.try_reserve_exact(self.chunk).is_ok() {
                    bytes.resize(self.chunk, 0);
                    state.made += 1;
                    return Ok(Ok(PooledChunk { bytes, len: 0, pool: self.clone() }));
                }
                if state.made == 0 {
                    return Ok(Err(ArchiveError::FacilityFailed { what: format!("there is no memory for a chunk of {} bytes", self.chunk) }));
                }
            }
            waiting.get_or_insert_with(|| stage.waiting());
            let _ = self.returned.wait_timeout(state, LOOK_AGAIN).unwrap_or_else(PoisonError::into_inner);
            stage.cx.checkpoint()?;
        }
    }

    fn state(&self) -> MutexGuard<'_, ChunkPoolState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl fmt::Debug for ChunkPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let made = self.state().made;
        f.debug_struct("ChunkPool").field("chunk", &self.chunk).field("most", &self.most).field("made", &made).finish_non_exhaustive()
    }
}

/// Goes back to its pool when it is dropped, wherever that is.
pub(crate) struct PooledChunk {
    bytes: Vec<u8>,
    len: usize,
    pool: Arc<ChunkPool>,
}

impl PooledChunk {
    pub(crate) fn data(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

impl Drop for PooledChunk {
    fn drop(&mut self) {
        self.pool.state().free.push(std::mem::take(&mut self.bytes));
        self.pool.returned.notify_one();
    }
}

impl fmt::Debug for PooledChunk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PooledChunk({} of {} bytes)", self.len, self.bytes.len())
    }
}
