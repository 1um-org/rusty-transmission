use crate::*;
//@ rewritten-from: libtransmission/cache.h
//@ rewritten-from: libtransmission/cache.cc
// RW-11 rewrite (B41): the 1:1 text of this module is retrievable at last-1to1 commit 0629ecfd.
//
// Blocks are kept in a BTreeMap keyed by (torrent id, block index), so iteration is already in the order the
// old sorted Vec had, and a "span" (a run of adjacent blocks of one torrent) is found by walking a key range.
// The methods return `Result<(), CacheFail>`: a failed disk write comes back as a value (`CacheFail::Write`), and the
// Cache never runs tr_ioWrite's error step (local error, stop) itself, so no Cache borrow is live while the stop
// re-enters the session (RW-19b S8a). The session's executor `tr_session::cache_run` runs that step, then the Cache's
// own remaining steps (`resume_after_failure`). The i32 adapters below return the errno only.
use crate::block_info::*;
use crate::error::tr_error;
use crate::inout::*;
use crate::log::*;
use crate::torrent::*;
use crate::shim::*;
use crate::torrents::*;
use crate::transmission::*;
use crate::values::*;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

// [deviation: cache.001]
pub type Cache__BlockData = Vec<u8>;
pub type Cache__Memory = Memory;

type Key = (tr_torrent_id_t, tr_block_index_t);
/// Errno of the failed disk operation.
type Errno = i32;

/// What the cache has written so far (`disk_*` count the writes that reached tr_ioWrite).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    pub disk_writes: usize,
    pub disk_write_bytes: usize,
    pub cache_writes: usize,
    pub cache_write_bytes: usize,
}

pub struct Cache {
    blocks: BTreeMap<Key, Vec<u8>>,
    max_blocks: usize,
    stats: CacheStats,
    /// Torrents whose read-path write failure has queued its error step (`tr_session::cache_read`, BUG-93), with that
    /// failure. Until the executor runs a step for the torrent, no read or write of it (cache or disk) runs: reads answer
    /// EIO, writes return the stored failure, so the stop runs before any further I/O of that torrent, as upstream's
    /// inline stop (RW-19b S8a review F1, D-10406).
    stop_pending: BTreeMap<tr_torrent_id_t, tr_error>,
}

/// A run of `len` adjacent blocks of one torrent, starting at `first`.
#[derive(Clone, Copy)]
struct Span {
    first: Key,
    len: usize,
}

impl Span {
    fn keys(self) -> impl Iterator<Item = Key> {
        (0..self.len).map(move |i| (self.first.0, self.first.1 + i as tr_block_index_t))
    }
}

/// The registered torrent `id`, if any (a shared reference: the Cache never forms a torrent `&mut`, RW-19b S8a).
fn torrent_ref(reg: &tr_torrents, id: tr_torrent_id_t) -> Option<&tr_torrent> {
    let tor: *mut tr_torrent = reg.get(id);
    // SAFETY: a non-null registry entry is a live torrent, and the registry is borrowed for this call.
    if tor.is_null() { None } else { Some(unsafe { &*tor }) }
}

/// A failed disk write of a torrent's blocks, returned to the session's executor (`tr_session::cache_run`), which runs
/// tr_ioWrite's error step for `tor_id` with no Cache borrow live.
// [deviation: cache.010]
pub struct WriteFailure {
    pub tor_id: tr_torrent_id_t,
    pub error: tr_error,
    /// Set when a trim for another torrent's write (`caller`) failed on this torrent's span: after the error step the
    /// Cache logs, discards this torrent's blocks and goes on trimming for the caller (cache.009).
    pub resume: Option<tr_torrent_id_t>,
}

/// Why a Cache operation failed: an errno with nothing left to do, or a failed write whose error step is pending.
// [deviation: cache.010]
pub enum CacheFail {
    Io(Errno),
    Write(WriteFailure),
}

impl Cache {
    fn max_blocks_for(max_size: Memory) -> usize {
        (max_size.base_quantity() / (tr_block_info::BlockSize as u64)) as usize
    }

    // [deviation: cache.004]
    pub fn new(max_size: Cache__Memory) -> Self {
        Self { blocks: BTreeMap::new(), max_blocks: Cache::max_blocks_for(max_size), stats: CacheStats::default(), stop_pending: BTreeMap::new() }
    }

    pub fn stats(&self) -> CacheStats {
        self.stats
    }

    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Marks `f`'s torrent as having its error step queued (the first failure is kept) (review F1).
    pub(crate) fn set_stop_pending(&mut self, f: &WriteFailure) {
        self.stop_pending.entry(f.tor_id).or_insert_with(|| f.error.clone());
    }

    /// The executor is about to run the error step of `tor_id`: its I/O is no longer held back (review F1).
    pub(crate) fn clear_stop_pending(&mut self, tor_id: tr_torrent_id_t) {
        self.stop_pending.remove(&tor_id);
    }

    /// The stored failure of a torrent whose error step is queued, returned in place of any write of it (review F1).
    fn pending_failure(&self, tor_id: tr_torrent_id_t) -> Option<CacheFail> {
        self.stop_pending.get(&tor_id).map(|error| CacheFail::Write(WriteFailure { tor_id, error: error.clone(), resume: None }))
    }

    /// Maximal runs of adjacent blocks of one torrent among the cached blocks of `tor` (all torrents if None) in `blocks`.
    fn spans(&self, tor: Option<tr_torrent_id_t>, blocks: RangeInclusive<tr_block_index_t>) -> Vec<Span> {
        let mut spans: Vec<Span> = Vec::new();
        let mut push = |key: Key| match spans.last_mut() {
            Some(s) if s.first.0 == key.0 && s.first.1.checked_add(s.len as tr_block_index_t) == Some(key.1) => s.len += 1,
            _ => spans.push(Span { first: key, len: 1 }),
        };
        match tor {
            Some(id) => self.blocks.range((id, *blocks.start())..=(id, *blocks.end())).for_each(|(k, _)| push(*k)),
            None => self.blocks.keys().for_each(|k| push(*k)),
        }
        spans
    }

    /// Writes one span to disk as a single write. A span of a torrent that left the registry is dropped by the
    /// caller without error.
    ///
    /// `own` is the caller's reference to the span's torrent, when the caller holds one (RW-19b S2, item 26b): the
    /// write then goes through it (`tr_ioWrite_io`, a shared reference); otherwise through a shared reference to the
    /// registry entry. A failed write is returned with nothing else done (RW-19b S8a): its error step is the caller's.
    fn write_span(&mut self, reg: &tr_torrents, span: Span, own: Option<&tr_torrent>) -> Result<(), CacheFail> {
        let (tor_id, block) = span.first;
        // the registry entry is only compared with null here: no reference to the torrent is formed
        if reg.get(tor_id).is_null() {
            // [deviation: cache.007] the torrent left the registry: its span is dropped by the caller, and must not fail other torrents' writes.
            tr_logAddError!(bformat!("Dropping cached blocks of removed torrent {}", tor_id));
            return Ok(());
        }
        // review F1: the torrent's error step is queued: no disk write before it; the executor runs the step now
        if let Some(f) = self.pending_failure(tor_id) {
            return Err(f);
        }
        let out: Vec<u8> = span.keys().flat_map(|k| self.blocks[&k].iter().copied()).collect();
        // registered (tested above), so `torrent_ref` is Some
        let Some(tor) = own.filter(|t| t.id() == tor_id).or_else(|| torrent_ref(reg, tor_id)) else { return Ok(()) };
        let loc = tor.block_loc(block);
        let error = tr_ioWrite_io(tor, &loc, &out);
        if error.operator_bool() {
            return Err(CacheFail::Write(WriteFailure { tor_id, error, resume: None }));
        }
        self.stats.disk_writes += 1;
        self.stats.disk_write_bytes += out.len();
        Ok(())
    }

    fn remove_span(&mut self, span: Span) {
        span.keys().for_each(|k| {
            self.blocks.remove(&k);
        });
    }

    /// Writes (as spans) and drops the cached blocks of `tor_id` within `blocks`; on error nothing is dropped.
    /// `own`: the caller's reference to that torrent, if it holds one (see `write_span`).
    fn flush_range(&mut self, reg: &tr_torrents, tor_id: tr_torrent_id_t, blocks: RangeInclusive<tr_block_index_t>, own: Option<&tr_torrent>) -> Result<(), CacheFail> {
        let spans = self.spans(Some(tor_id), blocks);
        for span in &spans {
            self.write_span(reg, *span, own)?;
        }
        spans.into_iter().for_each(|s| self.remove_span(s));
        Ok(())
    }

    pub fn flush_torrent_in(&mut self, reg: &tr_torrents, tor_id: tr_torrent_id_t) -> Result<(), CacheFail> {
        self.flush_range(reg, tor_id, 0..=tr_block_index_t::MAX, None)
    }

    /// The torrent by id (RW-19b S8b): its block span is read through a statement-scoped shared reference to the
    /// registry entry; an unregistered torrent has nothing to flush here.
    pub fn flush_file_in(&mut self, reg: &tr_torrents, tor_id: tr_torrent_id_t, file: tr_file_index_t) -> Result<(), CacheFail> {
        let Some(span) = torrent_ref(reg, tor_id).map(|tor| tor.block_span_for_file(file)) else { return Ok(()) };
        self.flush_file_span(reg, tor_id, span)
    }

    fn flush_file_span(&mut self, reg: &tr_torrents, tor_id: tr_torrent_id_t, span: tr_block_span_t) -> Result<(), CacheFail> {
        let tr_block_span_t { begin, end } = span;
        if begin >= end {
            return Ok(());
        }
        self.flush_range(reg, tor_id, begin..=end - 1, None)
    }

    // [deviation: cache.008] new: drops a closed torrent's cached blocks after its failed close-flush, so they cannot fail later trims.
    pub fn discard_torrent(&mut self, tor_id: tr_torrent_id_t) {
        tr_logAddError!(bformat!("Discarding unflushed cached blocks of torrent {}", tor_id));
        self.blocks.retain(|k, _| k.0 != tor_id);
    }

    /// Writes the longest span (the first of equal lengths) and drops it.
    fn flush_biggest(&mut self, reg: &tr_torrents, caller: Option<tr_torrent_id_t>) -> Result<(), CacheFail> {
        let mut biggest: Option<Span> = None;
        for s in self.spans(None, 0..=tr_block_index_t::MAX) {
            if s.len > biggest.map_or(0, |b| b.len) {
                biggest = Some(s);
            }
        }
        let Some(span) = biggest else { return Ok(()) };
        let owner = span.first.0;
        match self.write_span(reg, span, None) {
            Ok(()) => self.remove_span(span),
            Err(CacheFail::Write(mut f)) => {
                // [deviation: cache.009] an error flushing another torrent's span is reported to that torrent (tr_ioWrite sets its local error and stops it), logged, and not returned to the writer.
                // [deviation: cache.010] the error step runs in the executor first, then `resume_after_failure` (the log, the discard, the trim goes on).
                if caller.is_some() && caller != Some(owner) {
                    f.resume = caller;
                }
                return Err(CacheFail::Write(f));
            }
            Err(e) => return Err(e),
        }
        Ok(())
    }

    /// The Cache's own steps after a failed trim write of another torrent's span (`f.resume`), once the executor ran the
    /// error step: the cache.009 log and discard, then the trim for the writer goes on where it stopped.
    // [deviation: cache.010]
    pub(crate) fn resume_after_failure(&mut self, reg: &tr_torrents, f: &WriteFailure) -> Result<(), CacheFail> {
        let Some(caller) = f.resume else { return Ok(()) };
        // [deviation: cache.009]
        let (err, owner): (Errno, tr_torrent_id_t) = (f.error.code(), f.tor_id);
        tr_logAddError!(bformat!("Cache write error {} for torrent {}", err, owner));
        self.discard_torrent(f.tor_id);
        self.trim(reg, Some(caller))
    }

    fn trim(&mut self, reg: &tr_torrents, caller: Option<tr_torrent_id_t>) -> Result<(), CacheFail> {
        while self.blocks.len() > self.max_blocks {
            self.flush_biggest(reg, caller)?;
        }
        Ok(())
    }

    pub fn set_limit_in(&mut self, reg: &tr_torrents, max_size: Cache__Memory) -> Result<(), CacheFail> {
        self.max_blocks = Cache::max_blocks_for(max_size);
        // [deviation: cache.002]
        // [deviation: cache.003]
        tr_logAddDebug!(bformat!("Maximum cache size set to {} ({} blocks)", B(&max_size.to_string__2()), self.max_blocks));
        self.trim(reg, None)
    }

    /// Caches a block (a limit of zero writes it straight through), then trims to the limit.
    pub fn write(&mut self, reg: &tr_torrents, tor_id: tr_torrent_id_t, block: tr_block_index_t, data: Vec<u8>) -> Result<(), CacheFail> {
        // review F1: the torrent's error step is queued: nothing is cached or written before it runs
        if let Some(f) = self.pending_failure(tor_id) {
            return Err(f);
        }
        if self.max_blocks == 0 {
            debug_assert!(self.blocks.is_empty());
            let tor = torrent_ref(reg, tor_id).ok_or(CacheFail::Io(libc::EINVAL))?;
            let loc = tor.block_loc(block);
            let error = tr_ioWrite_io(tor, &loc, &data);
            if error.operator_bool() {
                return Err(CacheFail::Write(WriteFailure { tor_id, error, resume: None }));
            }
            return Ok(());
        }
        self.stats.cache_writes += 1;
        self.stats.cache_write_bytes += data.len();
        self.blocks.insert((tor_id, block), data);
        self.trim(reg, Some(tor_id))
    }

    // [deviation: cache.005] the buffer is a slice (its length is the request length) and the registry is a per-call argument.
    /// A failed flush returns its `Write` value (the entries answer EIO, as before; `tr_session::cache_read` queues the
    /// error step, RW-19b S8a, BUG-93).
    pub fn read(&mut self, reg: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, setme: &mut [u8]) -> Result<(), CacheFail> {
        // review F1: the torrent's error step is queued: no cache or disk read before it runs
        if self.stop_pending.contains_key(&tor.id()) {
            return Err(CacheFail::Io(libc::EIO));
        }
        let len = setme.len();
        // [deviation: cache.006] serve from block_offset, and only when the whole request lies inside the cached block.
        if let Some(cached) = self.blocks.get(&(tor.id(), loc.block)) {
            let off = loc.block_offset as usize;
            if off + len <= cached.len() {
                setme.copy_from_slice(&cached[off..off + len]);
                return Ok(());
            }
        }
        // [deviation: cache.006] flush the cached blocks that overlap [byte, byte+len) before reading the disk.
        let first = tor.block_info().byte_loc(loc.byte).block;
        let last = tor.block_info().byte_loc(loc.byte + (len.max(1) as u64) - 1).block;
        self.flush_range(reg, tor.id(), first..=last, Some(tor))?;
        match tr_ioRead(tor, loc, setme) {
            0 => Ok(()),
            err => Err(CacheFail::Io(err)),
        }
    }
}

fn errno_of(r: Result<(), CacheFail>) -> i32 {
    match r {
        Ok(()) => 0,
        Err(CacheFail::Io(e)) => e,
        Err(CacheFail::Write(f)) => f.error.code(),
    }
}

/// The i32-returning entry points (tests, the RW-11 oracle comparison). They return the errno only and do not run a
/// failed write's error step (no local error, no stop: RW-19b S8a, cache.010); production calls the session's entries
/// `tr_session::cache_write_block`, `cache_read`, `cache_flush_file` and `cache_run`, which do.
impl Cache {
    pub fn set_limit(&mut self, torrents: &tr_torrents, max_size: Cache__Memory) -> i32 {
        errno_of(self.set_limit_in(torrents, max_size))
    }

    pub fn flush_file(&mut self, torrents: &tr_torrents, tor: &tr_torrent, file: tr_file_index_t) -> i32 {
        errno_of(self.flush_file_span(torrents, tor.id(), tor.block_span_for_file(file)))
    }

    pub fn flush_torrent(&mut self, torrents: &tr_torrents, tor_id: tr_torrent_id_t) -> i32 {
        errno_of(self.flush_torrent_in(torrents, tor_id))
    }

    pub fn read_block_slice(&mut self, torrents: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, setme: &mut [u8]) -> i32 {
        match self.read(torrents, tor, loc, setme) {
            Err(CacheFail::Write(_)) => libc::EIO,
            r => errno_of(r),
        }
    }

    /// Writes a block through the caller's registry. The raw entry points that went through a stored registry
    /// pointer (`write_block`, `read_block`) are gone (UNS-13c, B31):
    ///
    /// ```compile_fail
    /// fn f(cache: &mut libtransmission::cache::Cache) { cache.write_block(1, 0, None); }
    /// ```
    ///
    /// ```compile_fail
    /// use libtransmission::cache::Cache;
    /// let _ = Cache::read_block;
    /// ```
    ///
    /// ```
    /// fn f(cache: &mut libtransmission::cache::Cache, torrents: &libtransmission::torrents::tr_torrents) { cache.write_block_in(torrents, 1, 0, None); }
    /// ```
    pub fn write_block_in(&mut self, torrents: &tr_torrents, tor_id: tr_torrent_id_t, block: tr_block_index_t, writeme: Option<Box<Cache__BlockData>>) -> i32 {
        errno_of(self.write(torrents, tor_id, block, *writeme.expect("cache write needs the block data")))
    }
}
