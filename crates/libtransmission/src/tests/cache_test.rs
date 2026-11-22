// Regression tests for the block cache (audit BUG-35: DISKIO-B1, DISKIO-B2).
// Not a direct translation of an upstream test file.

use crate::*;
use crate::cache::*;
use crate::inout::*;
use crate::session::tr_session;
use crate::torrent::tr_torrent;
use crate::torrents::tr_torrents;
use crate::block_info::*;
use crate::transmission::*;
use super::test_fixtures::*;
use crate::shim::gtest::*;

fn block_data(block: usize, len: usize) -> Vec<u8> {
    (0..len).map(|i| ((block * 131 + i * 7) % 251 + 1) as u8).collect()
}

// Raw-pointer access for the tests, in one place each; the fixture's session and torrent outlive each test body.
fn refs<'a>(session: *mut tr_session, tor: *mut tr_torrent) -> (&'a mut tr_torrent, &'a mut Cache, &'a tr_torrents) {
    // SAFETY: both pointers are live for the whole test (owned by the SessionTest fixture); distinct objects.
    let tor = unsafe { &mut *tor };
    // SAFETY: as above; the cache is owned by the live session.
    let cache = unsafe { (*session).cache.as_deref_mut().unwrap() };
    // SAFETY: as above; the registry is a different field of the live session.
    let torrents = unsafe { &(*session).torrents_ };
    (tor, cache, torrents)
}

fn read(cache: &mut Cache, torrents: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, got: &mut [u8]) -> i32 {
    cache.read_block_slice(torrents, tor, loc, got)
}

fn close_file(session: *mut tr_session, tor: &tr_torrent, f: tr_file_index_t) {
    tr_session::close_torrent_file(session, tor.id(), f);
}

TEST_F!(SessionTest, cacheReadUnalignedWithinBlock, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let bs = tr_block_info::BlockSize as usize;
    let (tor, cache, torrents) = refs(this.session_, tor);
    let tor_id = tor.id();
    let data = block_data(0, bs);
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 0, Some(Box::new(data.clone()))));

    // unaligned request inside the cached block: must return bytes 100..1100, not 0..1000
    let loc = tor.piece_loc(0, 100, 0);
    let mut got = vec![0u8; 1000];
    assert_eq!(0, read(cache, torrents, tor, &loc, &mut got));
    assert_eq!(&data[100..1100], &got[..]);
});

TEST_F!(SessionTest, cacheReadSpanningBlocks, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let bs = tr_block_info::BlockSize as usize;
    let (tor, cache, torrents) = refs(this.session_, tor);
    let tor_id = tor.id();
    let d0 = block_data(0, bs);
    let d1 = block_data(1, bs);
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 0, Some(Box::new(d0.clone()))));
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 1, Some(Box::new(d1.clone()))));

    // request crosses the block 0 / block 1 boundary: must return the concatenated bytes
    let loc = tor.piece_loc(0, (bs - 500) as u32, 0);
    let mut expected = d0[bs - 500..].to_vec();
    expected.extend_from_slice(&d1[..500]);
    let mut got = vec![0u8; 1000];
    assert_eq!(0, read(cache, torrents, tor, &loc, &mut got));
    assert_eq!(expected, got);
});

TEST_F!(SessionTest, cacheTrimSurvivesMissingTorrent, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let bs = tr_block_info::BlockSize as usize;
    let (tor, cache, torrents) = refs(this.session_, tor);
    let tor_id = tor.id();
    // limit of two blocks
    let _ = cache.set_limit(torrents, crate::values::Memory::new__2(32, crate::values::MemoryUnits::KBytes));

    // two blocks of a torrent id that is not in the registry (the torrent was removed)
    let orphan: tr_torrent_id_t = 9999;
    assert_eq!(0, cache.write_block_in(torrents, orphan, 0, Some(Box::new(vec![1u8; bs]))));
    assert_eq!(0, cache.write_block_in(torrents, orphan, 1, Some(Box::new(vec![1u8; bs]))));

    // this write exceeds the limit, so the trim picks the orphan span; it must not fail this write
    let d0 = block_data(0, bs);
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 0, Some(Box::new(d0.clone()))));
    let d1 = block_data(1, bs);
    assert_eq!(0, cache.write_block_in(torrents, tor_id, 1, Some(Box::new(d1.clone()))));

    // the live torrent's data must reach disk
    assert_eq!(0, cache.flush_torrent(torrents, tor_id));
    let mut got = vec![0u8; bs];
    assert_eq!(0, tr_ioRead(tor, &tor.block_loc(0), &mut got[..bs]));
    assert_eq!(d0, got);
});

// BUG-65: the cache is session-thread-only (as upstream), so the scenario runs on the session thread,
// where a failed tr_ioWrite's tr_torrentStop executes inline as in production (see cache_session_thread_test.rs).
TEST_F!(SessionTest, cacheTrimErrorGoesToOwningTorrent, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let session = this.session_;
    // the pointers are inert; they are dereferenced only inside the closure below (see its SAFETY)
    let ptrs = (crate::session::SessionPtr::new(session), crate::shim::SendPtr::new(tor));
    let (tx, rx) = std::sync::mpsc::channel();
    // SAFETY: session is live for the whole test; the closure runs once on the session thread and the
    // test thread blocks on rx until it is done, so nothing else touches the session or cache meanwhile.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            let (session, tor) = (ptrs.0.get(), ptrs.1.get());
            let bs = tr_block_info::BlockSize as usize;
            let (tor, cache, torrents) = refs(session, tor);
            let tor_id = tor.id();
            let _ = cache.set_limit(torrents, crate::values::Memory::new__2(32, crate::values::MemoryUnits::KBytes));

            let dir = String::from_utf8(tor.current_dir().sv().to_vec()).unwrap();
            // drop open file handles first, so the write must reopen the (now broken) path
            for f in 0..tor.file_count() { close_file(session, tor, f as tr_file_index_t); }
            // a regular file in place of the torrent's directory makes every write fail, even as root
            let sub = std::path::Path::new(&dir).join("files-filled-with-zeroes");
            std::fs::remove_dir_all(&sub).unwrap();
            std::fs::write(&sub, b"x").unwrap();
            // two cached blocks of the torrent
            let e0 = cache.write_block_in(torrents, tor_id, 0, Some(Box::new(block_data(0, bs))));
            let e1 = cache.write_block_in(torrents, tor_id, 1, Some(Box::new(block_data(1, bs))));
            // a write for another torrent trims the span: the error must not reach that writer
            let other: tr_torrent_id_t = 9999;
            let err = tr_session::cache_write_block(session, other, 0, Some(Box::new(vec![1u8; bs])));
            // tr_ioWrite already recorded the failure on the owning torrent
            let et = refs(session, torrents.get(tor_id)).0.error().error_type();
            let _ = tx.send((e0, e1, err, et));
        }, ());
    }
    let (e0, e1, err, et) = rx.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
    assert_eq!(0, e0);
    assert_eq!(0, e1);
    assert_eq!(0, err);
    assert_eq!(TR_STAT_LOCAL_ERROR, et);
});

// Test-only oracle for RW-11: the 1:1 implementation of cache.rs at 0629ecfd (last-1to1), renamed OldCache,
// kept verbatim except that `new` drops the unused registry argument. The differential test below drives it and
// the rewritten Cache with the same sequence and compares the files on disk, the read results and the stats.
#[allow(non_camel_case_types, non_snake_case, dead_code, unused_imports, unused_mut, unused_variables, unused_parens, clippy::all)]
mod oracle {
use crate::*;
use crate::transmission::*;
use crate::block_info::*;
use crate::values::*;
use crate::shim::*;
use crate::inout::*;
use crate::log::*;
use crate::torrent::*;
use crate::torrents::*;
use crate::tr_assert::*;
// [deviation: cache.001]
pub type OldCache__BlockData = Vec<u8>;
pub type OldCache__Memory = Memory;
pub type OldCache__Key = (tr_torrent_id_t, tr_block_index_t);
#[derive(Debug)]
pub struct OldCache__CacheBlock {
    pub key: OldCache__Key,
    pub buf: Option<Box<OldCache__BlockData>>,
}
pub type OldCache__Blocks = Vec<OldCache__CacheBlock>;
pub type OldCache__CIter = usize;
impl OldCache {
fn get_max_blocks(max_size: OldCache__Memory) -> usize {
return (max_size.base_quantity() / (tr_block_info::BlockSize as u64)) as usize;
} }
impl OldCache__CompareCacheBlockByKey {
pub fn operator_call(&self, key: &OldCache__Key, block: &OldCache__CacheBlock) -> bool {
return *key < block.key;
} }
impl OldCache__CompareCacheBlockByKey {
pub fn operator_call__2(&self, block: &OldCache__CacheBlock, key: &OldCache__Key) -> bool {
return block.key < *key;
} }
// [gap: anonymous struct type named after its member]
#[derive(Clone, Copy)]
pub struct OldCache__CompareCacheBlockByKey;
impl OldCache {
pub const CompareCacheBlockByKey: OldCache__CompareCacheBlockByKey = OldCache__CompareCacheBlockByKey;
}
use std::cell::Cell;
// [gap: mutable members are Cell; the const member functions update them]
pub struct OldCache {
    blocks_: OldCache__Blocks,
    max_blocks_: usize,
    pub disk_writes_: Cell<usize>,
    pub disk_write_bytes_: Cell<usize>,
    pub cache_writes_: Cell<usize>,
    pub cache_write_bytes_: Cell<usize>,
}

impl OldCache {
fn make_key(tor: &tr_torrent, loc: tr_block_info__Location) -> OldCache__Key {
return (tor.id(), loc.block);
} }
impl OldCache {
// [gap: static member; it reads elements through CIter indices, so the block array is the first argument (R4.15)]
fn find_span_end(blocks: &[OldCache__CacheBlock], span_begin: &usize, end: &usize) -> usize {
let NotAdjacent = |block1: &OldCache__CacheBlock, block2: &OldCache__CacheBlock| -> bool {
return block1.key.0 != block2.key.0 || block1.key.1.wrapping_add(1) != block2.key.1;
};
// [gap: stl adjacent_find; index loop over the block array]
let span_end: usize = {
    let mut found: usize = *end;
    let mut it: usize = *span_begin;
    while it + 1 < *end {
        if NotAdjacent(&blocks[it], &blocks[it + 1]) {
            found = it;
            break;
        }
        it += 1;
    }
    found
};
return if span_end == *end { *end } else { span_end + 1 };
} }
impl OldCache {
// [gap: static member; it reads elements through CIter indices, so the block array is the first argument (R4.15)]
fn find_biggest_span(blocks: &[OldCache__CacheBlock], begin: &usize, end: &usize) -> (usize, usize) {
let mut biggest_begin: usize = *begin;
let mut biggest_end: usize = *begin;
let mut biggest_len: isize = (biggest_end as isize) - (biggest_begin as isize);
{ let mut span_begin: usize = *begin; while span_begin < *end {
let span_end: usize = OldCache::find_span_end(blocks, &span_begin, end);
{ let len: isize = (span_end as isize) - (span_begin as isize); if len > biggest_len {
biggest_begin = span_begin;
biggest_end = span_end;
biggest_len = len;
} }
span_begin = span_end;
} }
return (biggest_begin, biggest_end);
} }
impl OldCache {
fn write_contiguous(&self, torrents: &tr_torrents, begin: &usize, end: &usize) -> i32 {
let mut out: &[u8] = &self.blocks_[*begin].buf.as_deref().unwrap()[..];
let mut outlen: usize = out.len();
let mut buf: Vec<u8> = Vec::new();
if ((*end as isize) - (*begin as isize)) > 1 {
let buflen: usize = self.blocks_[*begin..*end].iter().fold(0usize, |sum: usize, block: &OldCache__CacheBlock| sum.wrapping_add(block.buf.as_deref().unwrap().len()));
buf.reserve(buflen);
// [gap: the walk pointer is the end of buf; blocks are appended with extend_from_slice]
{ let mut iter: usize = *begin; while iter != *end {
TR_ASSERT!(self.blocks_[*begin].key.0 == self.blocks_[iter].key.0);
TR_ASSERT!((self.blocks_[*begin].key.1 as i64) + (((iter as isize) - (*begin as isize)) as i64) == (self.blocks_[iter].key.1 as i64));
buf.extend_from_slice(&self.blocks_[iter].buf.as_deref().unwrap()[..]);
iter += 1; } }
TR_ASSERT!(buf.len() == buflen);
out = &buf[..];
outlen = buf.len();
}
let (torrent_id, block) = self.blocks_[*begin].key;
let tor: *mut tr_torrent = torrents.get(torrent_id);
if tor.is_null() {
// [deviation: cache.007] the torrent left the registry: its span is dropped by the caller, and must not fail other torrents' writes.
tr_logAddError!(bformat!("Dropping cached blocks of removed torrent {}", torrent_id));
return 0;
}
// SAFETY: tor is non-null and live, as checked above.
let loc = unsafe { (*tor).block_loc(block) };
{
// SAFETY: tor is non-null and live, as checked above.
let err = unsafe { tr_ioWrite(tor, &loc, out) };
if err != 0 {
return err;
} }
self.disk_writes_.set(self.disk_writes_.get().wrapping_add(1));
self.disk_write_bytes_.set(self.disk_write_bytes_.get().wrapping_add(outlen));
return 0;
} }
impl OldCache {
pub fn set_limit(&mut self, torrents: &tr_torrents, max_size: OldCache__Memory) -> i32 {
self.max_blocks_ = OldCache::get_max_blocks(max_size);
// [deviation: cache.002]
// [deviation: cache.003]
tr_logAddDebug!(bformat!("Maximum cache size set to {} ({} blocks)", B(&max_size.to_string__2()), self.max_blocks_));
return self.cache_trim(torrents);
} }
impl OldCache {
// [deviation: cache.004]
pub fn new(max_size: OldCache__Memory) -> Self {
let mut this = Self { blocks_: Vec::new(), max_blocks_: OldCache::get_max_blocks(max_size), disk_writes_: Cell::new(0), disk_write_bytes_: Cell::new(0), cache_writes_: Cell::new(0), cache_write_bytes_: Cell::new(0) };
this } }
impl OldCache {
pub fn write_block_in(&mut self, torrents: &tr_torrents, tor_id: tr_torrent_id_t, block: tr_block_index_t, writeme: Option<Box<OldCache__BlockData>>) -> i32 {
if self.max_blocks_ == 0 {
TR_ASSERT!(self.blocks_.is_empty());
let tor: *mut tr_torrent = torrents.get(tor_id);
return if tor.is_null() { libc::EINVAL } else {
// SAFETY: tor is live when non-null, as checked above.
let loc = unsafe { (*tor).block_loc(block) };
// SAFETY: tor is live when non-null, and writeme is the caller's block buffer.
unsafe { tr_ioWrite(tor, &loc, writeme.as_ref().unwrap()) } };
}
let key: OldCache__Key = (tor_id, block);
let mut iter: usize = self.blocks_.partition_point(|e| OldCache::CompareCacheBlockByKey.operator_call__2(e, &key));
if iter == self.blocks_.len() || self.blocks_[iter].key != key {
self.blocks_.insert(iter, OldCache__CacheBlock { key: (0, 0), buf: None });
self.blocks_[iter].key = key;
}
self.blocks_[iter].buf = writeme;
self.cache_writes_.set(self.cache_writes_.get().wrapping_add(1));
self.cache_write_bytes_.set(self.cache_write_bytes_.get().wrapping_add(self.blocks_[iter].buf.as_deref().unwrap().len()));
return self.cache_trim_for(torrents, Some(tor_id));
} }
impl OldCache {
fn get_block(&mut self, tor: &tr_torrent, loc: &tr_block_info__Location) -> usize {
{
let key: OldCache__Key = OldCache::make_key(tor, loc.clone());
let begin: usize = self.blocks_.partition_point(|e| OldCache::CompareCacheBlockByKey.operator_call__2(e, &key));
let end: usize = self.blocks_.partition_point(|e| !OldCache::CompareCacheBlockByKey.operator_call(&key, e));
if begin < end {
return begin;
} }
return self.blocks_.len();
} }
impl OldCache {
// [deviation: cache.005]
// [deviation: cache.005] the buffer is a slice (its length is `len`) and the registry is a per-call argument.
pub fn read_block_slice(&mut self, torrents: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, setme: &mut [u8]) -> i32 {
let len: usize = setme.len();
let me: &mut OldCache = self;
{ let iter: usize = me.get_block(tor, loc); if iter != me.blocks_.len() {
// [deviation: cache.006] serve from block_offset, and only when the whole request lies inside the cached block.
let off: usize = loc.block_offset as usize;
if off + len <= me.blocks_[iter].buf.as_deref().unwrap().len() {
setme.copy_from_slice(&me.blocks_[iter].buf.as_deref().unwrap()[off..off + len]);
return 0;
}
} }
// [deviation: cache.006] flush the cached blocks that overlap [byte, byte+len) before reading the disk.
let tor_id: tr_torrent_id_t = tor.id();
let first: tr_block_index_t = tor.block_info().byte_loc(loc.byte).block;
let last: tr_block_index_t = tor.block_info().byte_loc(loc.byte + (len.max(1) as u64) - 1).block;
let lo: usize = me.blocks_.partition_point(|e| OldCache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, first)));
let hi: usize = me.blocks_.partition_point(|e| OldCache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, last + 1)));
if me.flush_span(torrents, &lo, &hi) != 0 {
return libc::EIO;
}
return tr_ioRead(tor, loc, setme);
} }
impl OldCache {
fn flush_span(&mut self, torrents: &tr_torrents, begin: &usize, end: &usize) -> i32 {
{ let mut span_begin: usize = *begin; while span_begin < *end {
let span_end: usize = OldCache::find_span_end(&self.blocks_, &span_begin, end);
{ let err = self.write_contiguous(torrents, &span_begin, &span_end); if err != 0 {
return err;
} }
span_begin = span_end;
} }
self.blocks_.drain(*begin..*end);
return 0;
} }
impl OldCache {
pub fn flush_file(&mut self, torrents: &tr_torrents, tor: &tr_torrent, file: tr_file_index_t) -> i32 {
let tor_id: tr_torrent_id_t = tor.id();
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
let tr_block_span_t { begin: block_begin, end: block_end } = tor.block_span_for_file(file);
let lo: usize = self.blocks_.partition_point(|e| OldCache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, block_begin)));
let hi: usize = self.blocks_.partition_point(|e| OldCache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, block_end)));
return self.flush_span(torrents, &lo, &hi);
} }
impl OldCache {
pub fn flush_torrent(&mut self, torrents: &tr_torrents, tor_id: tr_torrent_id_t) -> i32 {
let lo: usize = self.blocks_.partition_point(|e| OldCache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, 0)));
let hi: usize = self.blocks_.partition_point(|e| OldCache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id + 1, 0)));
return self.flush_span(torrents, &lo, &hi);
} }
impl OldCache {
// [deviation: cache.008] new: drops a closed torrent's cached blocks after its failed close-flush, so they cannot fail later trims.
pub fn discard_torrent(&mut self, tor_id: tr_torrent_id_t) {
tr_logAddError!(bformat!("Discarding unflushed cached blocks of torrent {}", tor_id));
self.blocks_.retain(|b| b.key.0 != tor_id);
}
}
impl OldCache {
fn flush_biggest(&mut self, torrents: &tr_torrents, caller: Option<tr_torrent_id_t>) -> i32 {
let (begin, end) = OldCache::find_biggest_span(&self.blocks_, &0usize, &self.blocks_.len());
if begin == end {
return 0;
}
// the owner is read first: a failed tr_ioWrite stops the torrent, which flushes and discards its blocks
let owner = self.blocks_[begin].key.0;
{ let err = self.write_contiguous(torrents, &begin, &end); if err != 0 {
// [deviation: cache.009] an error flushing another torrent's span is reported to that torrent (tr_ioWrite sets its local error and stops it), logged, and not returned to the writer.
if caller.is_some() && caller != Some(owner) {
tr_logAddError!(bformat!("Cache write error {} for torrent {}", err, owner));
self.discard_torrent(owner);
return 0;
}
return err;
} }
self.blocks_.drain(begin..end);
return 0;
} }
impl OldCache {
fn cache_trim(&mut self, torrents: &tr_torrents) -> i32 {
return self.cache_trim_for(torrents, None);
}
}
impl OldCache {
fn cache_trim_for(&mut self, torrents: &tr_torrents, caller: Option<tr_torrent_id_t>) -> i32 {
while self.blocks_.len() > self.max_blocks_ {
{ let err = self.flush_biggest(torrents, caller); if err != 0 {
return err;
} }
}
return 0;
} }

}

trait CacheApi {
    fn write(&mut self, reg: &tr_torrents, id: tr_torrent_id_t, block: tr_block_index_t, data: Vec<u8>) -> i32;
    fn read(&mut self, reg: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, got: &mut [u8]) -> i32;
    fn flush_file(&mut self, reg: &tr_torrents, tor: &tr_torrent, f: tr_file_index_t) -> i32;
    fn flush_torrent(&mut self, reg: &tr_torrents, id: tr_torrent_id_t) -> i32;
    fn set_limit(&mut self, reg: &tr_torrents, kb: u64) -> i32;
    fn stats(&self) -> (usize, usize, usize, usize);
}

fn limit(kb: u64) -> crate::values::Memory {
    crate::values::Memory::new__2(kb, crate::values::MemoryUnits::KBytes)
}

impl CacheApi for Cache {
    fn write(&mut self, reg: &tr_torrents, id: tr_torrent_id_t, block: tr_block_index_t, data: Vec<u8>) -> i32 {
        self.write_block_in(reg, id, block, Some(Box::new(data)))
    }
    fn read(&mut self, reg: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, got: &mut [u8]) -> i32 {
        self.read_block_slice(reg, tor, loc, got)
    }
    fn flush_file(&mut self, reg: &tr_torrents, tor: &tr_torrent, f: tr_file_index_t) -> i32 {
        Cache::flush_file(self, reg, tor, f)
    }
    fn flush_torrent(&mut self, reg: &tr_torrents, id: tr_torrent_id_t) -> i32 {
        Cache::flush_torrent(self, reg, id)
    }
    fn set_limit(&mut self, reg: &tr_torrents, kb: u64) -> i32 {
        Cache::set_limit(self, reg, limit(kb))
    }
    fn stats(&self) -> (usize, usize, usize, usize) {
        let s = Cache::stats(self);
        (s.disk_writes, s.disk_write_bytes, s.cache_writes, s.cache_write_bytes)
    }
}

impl CacheApi for oracle::OldCache {
    fn write(&mut self, reg: &tr_torrents, id: tr_torrent_id_t, block: tr_block_index_t, data: Vec<u8>) -> i32 {
        self.write_block_in(reg, id, block, Some(Box::new(data)))
    }
    fn read(&mut self, reg: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, got: &mut [u8]) -> i32 {
        self.read_block_slice(reg, tor, loc, got)
    }
    fn flush_file(&mut self, reg: &tr_torrents, tor: &tr_torrent, f: tr_file_index_t) -> i32 {
        oracle::OldCache::flush_file(self, reg, tor, f)
    }
    fn flush_torrent(&mut self, reg: &tr_torrents, id: tr_torrent_id_t) -> i32 {
        oracle::OldCache::flush_torrent(self, reg, id)
    }
    fn set_limit(&mut self, reg: &tr_torrents, kb: u64) -> i32 {
        oracle::OldCache::set_limit(self, reg, limit(kb))
    }
    fn stats(&self) -> (usize, usize, usize, usize) {
        (self.disk_writes_.get(), self.disk_write_bytes_.get(), self.cache_writes_.get(), self.cache_write_bytes_.get())
    }
}

fn snapshot(tor: &tr_torrent) -> Vec<u8> {
    let mut all = Vec::new();
    for b in 0..tor.block_count() {
        let mut buf = vec![0u8; tor.block_size(b) as usize];
        assert_eq!(0, tr_ioRead(tor, &tor.block_loc(b), &mut buf));
        all.extend_from_slice(&buf);
    }
    all
}

fn restore(tor: &mut tr_torrent, image: &[u8]) {
    let mut at = 0usize;
    for b in 0..tor.block_count() {
        let n = tor.block_size(b) as usize;
        let loc = tor.block_loc(b);
        // SAFETY: tor is the live torrent; the write succeeds, so nothing else reaches it during the call
        assert_eq!(0, unsafe { tr_ioWrite(tor, &loc, &image[at..at + n]) });
        at += n;
    }
}

// One scripted sequence of block writes, reads, file/torrent flushes and limit changes (including a limit of
// zero, which writes through, and blocks of a torrent id that is not registered). Returns every result code and
// read buffer, so the two caches can be compared step by step.
fn script<C: CacheApi>(cache: &mut C, reg: &tr_torrents, tor: &tr_torrent) -> Vec<(i32, Vec<u8>)> {
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = move |n: u64| -> u64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % n
    };
    let (id, nblocks, nfiles) = (tor.id(), tor.block_count() as u64, tor.file_count() as u64);
    let limits = [64u64, 32, 16, 256, 0, 48];
    let mut log = Vec::new();
    for step in 0..600u64 {
        match next(20) {
            0..=10 => {
                // runs of adjacent blocks, so spans of several lengths form
                let start = next(nblocks);
                for b in start..(start + 1 + next(6)).min(nblocks) {
                    let fill = (step as usize * 31 + b as usize) as u8 | 1;
                    let data = vec![fill; tor.block_size(b as u32) as usize];
                    log.push((cache.write(reg, id, b as u32, data), vec![]));
                }
            }
            11 => {
                let data = vec![0xEEu8; tr_block_info::BlockSize as usize];
                log.push((cache.write(reg, 9999, next(8) as u32, data), vec![]));
            }
            12..=14 => {
                let bs = tr_block_info::BlockSize as u64;
                let byte = next(tor.total_size() - 1);
                let len = (1 + next(3 * bs)).min(tor.total_size() - byte).min(bs - byte % bs + bs) as usize;
                let loc = tor.block_info().byte_loc(byte);
                let mut got = vec![0u8; len];
                log.push((cache.read(reg, tor, &loc, &mut got), got));
            }
            15 | 16 => log.push((cache.flush_file(reg, tor, next(nfiles) as tr_file_index_t), vec![])),
            17 => log.push((cache.flush_torrent(reg, id), vec![])),
            _ => log.push((cache.set_limit(reg, limits[next(limits.len() as u64) as usize]), vec![])),
        }
    }
    log.push((cache.flush_torrent(reg, id), vec![]));
    // the unregistered torrent's blocks are dropped (not written) by its flush
    log.push((cache.flush_torrent(reg, 9999), vec![]));
    log
}

TEST_F!(SessionTest, cacheRewriteMatchesOldImplementation, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null());
    let (tor, _session_cache, torrents) = refs(this.session_, tor);
    let initial = snapshot(tor);

    let mut new_cache = Cache::new(limit(64));
    let new_log = script(&mut new_cache, torrents, tor);
    let new_image = snapshot(tor);
    let new_stats = CacheApi::stats(&new_cache);
    assert!(new_cache.is_empty());

    restore(tor, &initial);
    assert_eq!(initial, snapshot(tor));
    let mut old_cache = oracle::OldCache::new(limit(64));
    let old_log = script(&mut old_cache, torrents, tor);
    let old_image = snapshot(tor);
    let old_stats = CacheApi::stats(&old_cache);

    assert_ne!(initial, new_image, "the sequence must change the files");
    assert!(new_stats.0 > 0, "disk writes must have happened");
    assert_eq!(old_log, new_log, "result codes and read data per step");
    assert!(old_image == new_image, "files on disk");
    assert_eq!(old_stats, new_stats, "disk_writes, disk_write_bytes, cache_writes, cache_write_bytes");
});
