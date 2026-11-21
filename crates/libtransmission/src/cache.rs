use crate::*;
//@ rewritten-from: libtransmission/cache.h
//@ rewritten-from: libtransmission/cache.cc
// RW-11 rewrite (B41): the 1:1 text of this module is retrievable at last-1to1 commit 0629ecfd.
//
// Blocks are kept in a BTreeMap keyed by (torrent id, block index), so iteration is already in the order the
// old sorted Vec had, and a "span" (a run of adjacent blocks of one torrent) is found by walking a key range.
// The public entry points keep their old shapes and return an errno-style i32; each is a thin adapter over a
// method that returns `Result<(), i32>`.
use crate::block_info::*;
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

/// The registered torrent `id`, if any.
fn torrent_of(reg: &tr_torrents, id: tr_torrent_id_t) -> Option<&mut tr_torrent> {
    let tor: *mut tr_torrent = reg.get(id);
    // SAFETY: a non-null registry entry is a live torrent, and the registry is borrowed for this call.
    if tor.is_null() { None } else { Some(unsafe { &mut *tor }) }
}

impl Cache {
    fn max_blocks_for(max_size: Memory) -> usize {
        (max_size.base_quantity() / (tr_block_info::BlockSize as u64)) as usize
    }

    // [deviation: cache.004]
    pub fn new(max_size: Cache__Memory) -> Self {
        Self { blocks: BTreeMap::new(), max_blocks: Cache::max_blocks_for(max_size), stats: CacheStats::default() }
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
    /// write then goes through it (`tr_ioWrite_io`, a shared reference), so no torrent `&mut` is formed under the
    /// caller's reference on success; only a failed write reaches the torrent `&mut` through the registry for
    /// `tr_ioWrite_failed` (the error path, RW-19b S8). Without `own`, the registry entry is written as before.
    fn write_span(&mut self, reg: &tr_torrents, span: Span, own: Option<&tr_torrent>) -> Result<(), Errno> {
        let (tor_id, block) = span.first;
        // the registry entry is only compared with null here: no reference to the torrent is formed
        if reg.get(tor_id).is_null() {
            // [deviation: cache.007] the torrent left the registry: its span is dropped by the caller, and must not fail other torrents' writes.
            tr_logAddError!(bformat!("Dropping cached blocks of removed torrent {}", tor_id));
            return Ok(());
        }
        let out: Vec<u8> = span.keys().flat_map(|k| self.blocks[&k].iter().copied()).collect();
        let err = match own.filter(|t| t.id() == tor_id) {
            Some(tor) => {
                let loc = tor.block_loc(block);
                let error = tr_ioWrite_io(tor, &loc, &out);
                if error.operator_bool() {
                    // the error step forms the torrent `&mut` through the registry (RW-19b S8 residual)
                    if let Some(failed) = torrent_of(reg, tor_id) {
                        tr_ioWrite_failed(failed, &error);
                    }
                }
                error.code()
            }
            // registered (tested above), so `torrent_of` is Some
            None => torrent_of(reg, tor_id).map_or(0, |tor| {
                let loc = tor.block_loc(block);
                tr_ioWrite(tor, &loc, &out)
            }),
        };
        if err != 0 {
            return Err(err);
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
    fn flush_range(&mut self, reg: &tr_torrents, tor_id: tr_torrent_id_t, blocks: RangeInclusive<tr_block_index_t>, own: Option<&tr_torrent>) -> Result<(), Errno> {
        let spans = self.spans(Some(tor_id), blocks);
        for span in &spans {
            self.write_span(reg, *span, own)?;
        }
        spans.into_iter().for_each(|s| self.remove_span(s));
        Ok(())
    }

    pub fn flush_torrent_in(&mut self, reg: &tr_torrents, tor_id: tr_torrent_id_t) -> Result<(), Errno> {
        self.flush_range(reg, tor_id, 0..=tr_block_index_t::MAX, None)
    }

    /// Flushes all cached blocks of the caller's own torrent `tor`, writing through the caller's reference
    /// (RW-19b S2, items 26b/26f: the session's flush_torrent_files and close_torrent_files).
    pub(crate) fn flush_torrent_own(&mut self, reg: &tr_torrents, tor: &tr_torrent) -> i32 {
        errno_of(self.flush_range(reg, tor.id(), 0..=tr_block_index_t::MAX, Some(tor)))
    }

    pub fn flush_file_in(&mut self, reg: &tr_torrents, tor: &tr_torrent, file: tr_file_index_t) -> Result<(), Errno> {
        let tr_block_span_t { begin, end } = tor.block_span_for_file(file);
        if begin >= end {
            return Ok(());
        }
        self.flush_range(reg, tor.id(), begin..=end - 1, Some(tor))
    }

    // [deviation: cache.008] new: drops a closed torrent's cached blocks after its failed close-flush, so they cannot fail later trims.
    pub fn discard_torrent(&mut self, tor_id: tr_torrent_id_t) {
        tr_logAddError!(bformat!("Discarding unflushed cached blocks of torrent {}", tor_id));
        self.blocks.retain(|k, _| k.0 != tor_id);
    }

    /// Writes the longest span (the first of equal lengths) and drops it.
    fn flush_biggest(&mut self, reg: &tr_torrents, caller: Option<tr_torrent_id_t>) -> Result<(), Errno> {
        let mut biggest: Option<Span> = None;
        for s in self.spans(None, 0..=tr_block_index_t::MAX) {
            if s.len > biggest.map_or(0, |b| b.len) {
                biggest = Some(s);
            }
        }
        let Some(span) = biggest else { return Ok(()) };
        // the owner is read first: a failed tr_ioWrite stops the torrent, which flushes and discards its blocks
        let owner = span.first.0;
        match self.write_span(reg, span, None) {
            Ok(()) => self.remove_span(span),
            Err(err) => {
                // [deviation: cache.009] an error flushing another torrent's span is reported to that torrent (tr_ioWrite sets its local error and stops it), logged, and not returned to the writer.
                if caller.is_some() && caller != Some(owner) {
                    tr_logAddError!(bformat!("Cache write error {} for torrent {}", err, owner));
                    self.discard_torrent(owner);
                } else {
                    return Err(err);
                }
            }
        }
        Ok(())
    }

    fn trim(&mut self, reg: &tr_torrents, caller: Option<tr_torrent_id_t>) -> Result<(), Errno> {
        while self.blocks.len() > self.max_blocks {
            self.flush_biggest(reg, caller)?;
        }
        Ok(())
    }

    pub fn set_limit_in(&mut self, reg: &tr_torrents, max_size: Cache__Memory) -> Result<(), Errno> {
        self.max_blocks = Cache::max_blocks_for(max_size);
        // [deviation: cache.002]
        // [deviation: cache.003]
        tr_logAddDebug!(bformat!("Maximum cache size set to {} ({} blocks)", B(&max_size.to_string__2()), self.max_blocks));
        self.trim(reg, None)
    }

    /// Caches a block (a limit of zero writes it straight through), then trims to the limit.
    pub fn write(&mut self, reg: &tr_torrents, tor_id: tr_torrent_id_t, block: tr_block_index_t, data: Vec<u8>) -> Result<(), Errno> {
        if self.max_blocks == 0 {
            debug_assert!(self.blocks.is_empty());
            let tor = torrent_of(reg, tor_id).ok_or(libc::EINVAL)?;
            let loc = tor.block_loc(block);
            return match tr_ioWrite(tor, &loc, &data) {
                0 => Ok(()),
                err => Err(err),
            };
        }
        self.stats.cache_writes += 1;
        self.stats.cache_write_bytes += data.len();
        self.blocks.insert((tor_id, block), data);
        self.trim(reg, Some(tor_id))
    }

    // [deviation: cache.005] the buffer is a slice (its length is the request length) and the registry is a per-call argument.
    pub fn read(&mut self, reg: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, setme: &mut [u8]) -> Result<(), Errno> {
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
        self.flush_range(reg, tor.id(), first..=last, Some(tor)).map_err(|_| libc::EIO)?;
        match tr_ioRead(tor, loc, setme) {
            0 => Ok(()),
            err => Err(err),
        }
    }
}

fn errno_of(r: Result<(), Errno>) -> i32 {
    r.err().unwrap_or(0)
}

/// The i32-returning entry points of the callers.
impl Cache {
    pub fn set_limit(&mut self, torrents: &tr_torrents, max_size: Cache__Memory) -> i32 {
        errno_of(self.set_limit_in(torrents, max_size))
    }

    pub fn flush_file(&mut self, torrents: &tr_torrents, tor: &tr_torrent, file: tr_file_index_t) -> i32 {
        errno_of(self.flush_file_in(torrents, tor, file))
    }

    pub fn flush_torrent(&mut self, torrents: &tr_torrents, tor_id: tr_torrent_id_t) -> i32 {
        errno_of(self.flush_torrent_in(torrents, tor_id))
    }

    pub fn read_block_slice(&mut self, torrents: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, setme: &mut [u8]) -> i32 {
        errno_of(self.read(torrents, tor, loc, setme))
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
