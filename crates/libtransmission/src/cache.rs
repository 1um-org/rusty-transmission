use crate::*;
//@ upstream: libtransmission/cache.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <cstddef> // for size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // for intX_t, uintX_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory> // for std::unique_ptr
// [no-equivalent: #include of C/C++ standard library]
//| #include <utility> // for std::pair
// [no-equivalent: #include of C/C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C/C++ standard library]
//|
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/values.h"
use crate::values::*;
//|
//| class tr_torrents;
// [no-equivalent: forward declaration]
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//|
//| class Cache
//| {
//| public:
// [no-equivalent: access specifier]
//|     using BlockData = small::max_size_vector<uint8_t, tr_block_info::BlockSize>;
// [deviation: cache.001]
pub type Cache__BlockData = Vec<u8>;
//|     using Memory = libtransmission::Values::Memory;
pub type Cache__Memory = Memory;
//|
//|     Cache(tr_torrents const& torrents, Memory max_size);
// [no-equivalent: declaration; definition in source section]
//|
//|     int set_limit(Memory max_size);
// [no-equivalent: declaration; definition in source section]
//|
//|     // @return any error code from cacheTrim()
//|     int write_block(tr_torrent_id_t tor, tr_block_index_t block, std::unique_ptr<BlockData> writeme);
// [no-equivalent: declaration; definition in source section]
//|
//|     int read_block(tr_torrent const& tor, tr_block_info::Location const& loc, size_t len, uint8_t* setme);
// [no-equivalent: declaration; definition in source section]
//|     int flush_torrent(tr_torrent_id_t tor_id);
// [no-equivalent: declaration; definition in source section]
//|     int flush_file(tr_torrent const& tor, tr_file_index_t file);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     using Key = std::pair<tr_torrent_id_t, tr_block_index_t>;
pub type Cache__Key = (tr_torrent_id_t, tr_block_index_t);
//|
//|     struct CacheBlock
//|     {
//|         Key key;
// [no-equivalent: field; see struct Cache__CacheBlock below]
//|         std::unique_ptr<BlockData> buf;
// [no-equivalent: field; see struct Cache__CacheBlock below]
//|     };
#[repr(C)]
#[derive(Debug)]
pub struct Cache__CacheBlock {
    pub key: Cache__Key,
    pub buf: Option<Box<Cache__BlockData>>,
}
//|
//|     using Blocks = std::vector<CacheBlock>;
pub type Cache__Blocks = Vec<Cache__CacheBlock>;
//|     using CIter = Blocks::const_iterator;
pub type Cache__CIter = usize;
//|
//|     [[nodiscard]] static Key make_key(tr_torrent const& tor, tr_block_info::Location loc) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static std::pair<CIter, CIter> find_biggest_span(CIter const& begin, CIter const& end) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static CIter find_span_end(CIter const& span_begin, CIter const& end) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // @return any error code from tr_ioWrite()
//|     [[nodiscard]] int write_contiguous(CIter const& begin, CIter const& end) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     // @return any error code from writeContiguous()
//|     [[nodiscard]] int flush_span(CIter const& begin, CIter const& end);
// [no-equivalent: declaration; definition in source section]
//|
//|     // @return any error code from writeContiguous()
//|     [[nodiscard]] int flush_biggest();
// [no-equivalent: declaration; definition in source section]
//|
//|     // @return any error code from writeContiguous()
//|     [[nodiscard]] int cache_trim();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static constexpr size_t get_max_blocks(Memory const max_size) noexcept
//|     {
impl Cache {
fn get_max_blocks(max_size: Cache__Memory) -> usize {
//|         return max_size.base_quantity() / tr_block_info::BlockSize;
return (max_size.base_quantity() / (tr_block_info::BlockSize as u64)) as usize;
//|     }
} }
//|
//|     [[nodiscard]] CIter get_block(tr_torrent const& tor, tr_block_info::Location const& loc) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_torrents const& torrents_;
// [no-equivalent: field; see struct Cache below]
//|
//|     Blocks blocks_;
// [no-equivalent: field; see struct Cache below]
//|     size_t max_blocks_ = 0;
// [no-equivalent: field; see struct Cache below]
//|
//|     mutable size_t disk_writes_ = 0;
// [no-equivalent: field; see struct Cache below]
//|     mutable size_t disk_write_bytes_ = 0;
// [no-equivalent: field; see struct Cache below]
//|     mutable size_t cache_writes_ = 0;
// [no-equivalent: field; see struct Cache below]
//|     mutable size_t cache_write_bytes_ = 0;
// [no-equivalent: field; see struct Cache below]
//|
//|     static constexpr struct
//|     {
//|         [[nodiscard]] constexpr bool operator()(Key const& key, CacheBlock const& block) const
//|         {
impl Cache__CompareCacheBlockByKey {
pub fn operator_call(&self, key: &Cache__Key, block: &Cache__CacheBlock) -> bool {
//|             return key < block.key;
return *key < block.key;
//|         }
} }
//|         [[nodiscard]] constexpr bool operator()(CacheBlock const& block, Key const& key) const
//|         {
impl Cache__CompareCacheBlockByKey {
pub fn operator_call__2(&self, block: &Cache__CacheBlock, key: &Cache__Key) -> bool {
//|             return block.key < key;
return block.key < *key;
//|         }
} }
//|     } CompareCacheBlockByKey{};
// [gap: anonymous struct type named after its member]
#[derive(Clone, Copy)]
pub struct Cache__CompareCacheBlockByKey;
impl Cache {
pub const CompareCacheBlockByKey: Cache__CompareCacheBlockByKey = Cache__CompareCacheBlockByKey;
}
//| };
use std::cell::Cell;
// [gap: mutable members are Cell; the const member functions update them]
#[repr(C)]
pub struct Cache {
    torrents_: *mut tr_torrents,
    blocks_: Cache__Blocks,
    max_blocks_: usize,
    disk_writes_: Cell<usize>,
    disk_write_bytes_: Cell<usize>,
    cache_writes_: Cell<usize>,
    cache_write_bytes_: Cell<usize>,
}

//@ upstream: libtransmission/cache.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno> // EINVAL
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <iterator> // std::distance(), std::next(), std::prev()
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <numeric> // std::accumulate()
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::make_pair()
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/cache.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/inout.h"
use crate::inout::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/torrents.h"
use crate::torrents::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//|
//| Cache::Key Cache::make_key(tr_torrent const& tor, tr_block_info::Location const loc) noexcept
//| {
impl Cache {
fn make_key(tor: &tr_torrent, loc: tr_block_info__Location) -> Cache__Key {
//|     return std::make_pair(tor.id(), loc.block);
return (tor.id(), loc.block);
//| }
} }
//|
//| Cache::CIter Cache::find_span_end(CIter const& span_begin, CIter const& end) noexcept
//| {
impl Cache {
// [gap: static member; it reads elements through CIter indices, so the block array is the first argument (R4.15)]
fn find_span_end(blocks: &[Cache__CacheBlock], span_begin: &usize, end: &usize) -> usize {
//|     static constexpr auto NotAdjacent = [](CacheBlock const& block1, CacheBlock const& block2)
//|     {
let NotAdjacent = |block1: &Cache__CacheBlock, block2: &Cache__CacheBlock| -> bool {
//|         return block1.key.first != block2.key.first || block1.key.second + 1 != block2.key.second;
return block1.key.0 != block2.key.0 || block1.key.1.wrapping_add(1) != block2.key.1;
//|     };
};
//|     auto const span_end = std::adjacent_find(span_begin, end, NotAdjacent);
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
//|     return span_end == end ? end : std::next(span_end);
return if span_end == *end { *end } else { span_end + 1 };
//| }
} }
//|
//| std::pair<Cache::CIter, Cache::CIter> Cache::find_biggest_span(CIter const& begin, CIter const& end) noexcept
//| {
impl Cache {
// [gap: static member; it reads elements through CIter indices, so the block array is the first argument (R4.15)]
fn find_biggest_span(blocks: &[Cache__CacheBlock], begin: &usize, end: &usize) -> (usize, usize) {
//|     auto biggest_begin = begin;
let mut biggest_begin: usize = *begin;
//|     auto biggest_end = begin;
let mut biggest_end: usize = *begin;
//|     auto biggest_len = std::distance(biggest_begin, biggest_end);
let mut biggest_len: isize = (biggest_end as isize) - (biggest_begin as isize);
//|
//|     for (auto span_begin = begin; span_begin < end;)
//|     {
{ let mut span_begin: usize = *begin; while span_begin < *end {
//|         auto span_end = find_span_end(span_begin, end);
let span_end: usize = Cache::find_span_end(blocks, &span_begin, end);
//|
//|         if (auto const len = std::distance(span_begin, span_end); len > biggest_len)
//|         {
{ let len: isize = (span_end as isize) - (span_begin as isize); if len > biggest_len {
//|             biggest_begin = span_begin;
biggest_begin = span_begin;
//|             biggest_end = span_end;
biggest_end = span_end;
//|             biggest_len = len;
biggest_len = len;
//|         }
} }
//|
//|         span_begin = span_end;
span_begin = span_end;
//|     }
} }
//|
//|     return { biggest_begin, biggest_end };
return (biggest_begin, biggest_end);
//| }
} }
//|
//| int Cache::write_contiguous(CIter const& begin, CIter const& end) const
//| {
impl Cache {
fn write_contiguous(&self, torrents: &tr_torrents, begin: &usize, end: &usize) -> i32 {
//|     // The most common case without an extra data copy.
//|     auto const* out = std::data(*begin->buf);
let mut out: &[u8] = &self.blocks_[*begin].buf.as_deref().unwrap()[..];
//|     auto outlen = std::size(*begin->buf);
let mut outlen: usize = out.len();
//|
//|     // Contiguous area to join more than one block, if any.
//|     auto buf = std::vector<uint8_t>{};
let mut buf: Vec<u8> = Vec::new();
//|
//|     if (end - begin > 1)
//|     {
if ((*end as isize) - (*begin as isize)) > 1 {
//|         // copy blocks into contiguous memory
//|         auto const buflen = std::accumulate(
//|             begin,
//|             end,
//|             size_t{},
//|             [](size_t sum, auto const& block) { return sum + std::size(*block.buf); });
let buflen: usize = self.blocks_[*begin..*end].iter().fold(0usize, |sum: usize, block: &Cache__CacheBlock| sum.wrapping_add(block.buf.as_deref().unwrap().len()));
//|         buf.resize(buflen);
buf.reserve(buflen);
//|         auto* walk = std::data(buf);
// [gap: the walk pointer is the end of buf; blocks are appended with extend_from_slice]
//|         for (auto iter = begin; iter != end; ++iter)
//|         {
{ let mut iter: usize = *begin; while iter != *end {
//|             TR_ASSERT(begin->key.first == iter->key.first);
TR_ASSERT!(self.blocks_[*begin].key.0 == self.blocks_[iter].key.0);
//|             TR_ASSERT(begin->key.second + std::distance(begin, iter) == iter->key.second);
TR_ASSERT!((self.blocks_[*begin].key.1 as i64) + (((iter as isize) - (*begin as isize)) as i64) == (self.blocks_[iter].key.1 as i64));
//|             walk = std::copy_n(std::data(*iter->buf), std::size(*iter->buf), walk);
buf.extend_from_slice(&self.blocks_[iter].buf.as_deref().unwrap()[..]);
//|         }
iter += 1; } }
//|         TR_ASSERT(std::data(buf) + std::size(buf) == walk);
TR_ASSERT!(buf.len() == buflen);
//|         out = std::data(buf);
out = &buf[..];
//|         outlen = std::size(buf);
outlen = buf.len();
//|     }
}
//|
//|     // save it
//|     auto const& [torrent_id, block] = begin->key;
let (torrent_id, block) = self.blocks_[*begin].key;
//|     auto* const tor = torrents_.get(torrent_id);
let tor: *mut tr_torrent = torrents.get(torrent_id);
//|     if (tor == nullptr)
//|     {
if tor.is_null() {
// [deviation: cache.007] the torrent left the registry: its span is dropped by the caller, and must not fail other torrents' writes.
tr_logAddError!(bformat!("Dropping cached blocks of removed torrent {}", torrent_id));
return 0;
//|         return EINVAL;
//|     }
}
//|
//|     auto const loc = tor->block_loc(block);
// SAFETY: tor is non-null and live, as checked above.
let loc = unsafe { (*tor).block_loc(block) };
//|
//|     if (auto const err = tr_ioWrite(*tor, loc, outlen, out); err != 0)
//|     {
{
// SAFETY: tor is non-null and live, as checked above.
let err = tr_ioWrite(unsafe { &mut *tor }, &loc, out);
if err != 0 {
//|         return err;
return err;
//|     }
} }
//|
//|     ++disk_writes_;
self.disk_writes_.set(self.disk_writes_.get().wrapping_add(1));
//|     disk_write_bytes_ += outlen;
self.disk_write_bytes_.set(self.disk_write_bytes_.get().wrapping_add(outlen));
//|     return {};
return 0;
//| }
} }
//|
//| int Cache::set_limit(Memory const max_size)
//| {
impl Cache {
pub fn set_limit(&mut self, torrents: &tr_torrents, max_size: Cache__Memory) -> i32 {
//|     max_blocks_ = get_max_blocks(max_size);
self.max_blocks_ = Cache::get_max_blocks(max_size);
//|     tr_logAddDebug(fmt::format("Maximum cache size set to {} ({} blocks)", max_size.to_string(), max_blocks_));
// [deviation: cache.002]
// [deviation: cache.003]
tr_logAddDebug!(bformat!("Maximum cache size set to {} ({} blocks)", B(&max_size.to_string__2()), self.max_blocks_));
//|
//|     return cache_trim();
return self.cache_trim(torrents);
//| }
} }
//|
//| Cache::Cache(tr_torrents const& torrents, Memory const max_size)
//|     : torrents_{ torrents }
//|     , max_blocks_{ get_max_blocks(max_size) }
//| {
impl Cache {
// [deviation: cache.004]
pub fn new(torrents: &mut tr_torrents, max_size: Cache__Memory) -> Self {
let mut this = Self { torrents_: torrents as *mut tr_torrents, blocks_: Vec::new(), max_blocks_: Cache::get_max_blocks(max_size), disk_writes_: Cell::new(0), disk_write_bytes_: Cell::new(0), cache_writes_: Cell::new(0), cache_write_bytes_: Cell::new(0) };
//| }
this } }
//|
//| // ---
//|
//| int Cache::write_block(tr_torrent_id_t const tor_id, tr_block_index_t const block, std::unique_ptr<BlockData> writeme)
//| {
impl Cache {
pub fn write_block_in(&mut self, torrents: &tr_torrents, tor_id: tr_torrent_id_t, block: tr_block_index_t, writeme: Option<Box<Cache__BlockData>>) -> i32 {
//|     if (max_blocks_ == 0U)
//|     {
if self.max_blocks_ == 0 {
//|         TR_ASSERT(std::empty(blocks_));
TR_ASSERT!(self.blocks_.is_empty());
//|
//|         // Bypass cache. This may be helpful for those whose filesystem
//|         // already has a cache layer for the very purpose of this cache
//|         // https://github.com/transmission/transmission/pull/5668
//|         auto* const tor = torrents_.get(tor_id);
let tor: *mut tr_torrent = torrents.get(tor_id);
//|         return tor == nullptr ? EINVAL : tr_ioWrite(*tor, tor->block_loc(block), std::size(*writeme), std::data(*writeme));
return if tor.is_null() { libc::EINVAL } else {
// SAFETY: tor is live when non-null, as checked above.
let loc = unsafe { (*tor).block_loc(block) };
// SAFETY: tor is live when non-null, and writeme is the caller's block buffer.
let tor_ref = unsafe { &mut *tor };
tr_ioWrite(tor_ref, &loc, writeme.as_ref().unwrap()) };
//|     }
}
//|
//|     auto const key = Key{ tor_id, block };
let key: Cache__Key = (tor_id, block);
//|     auto iter = std::lower_bound(std::begin(blocks_), std::end(blocks_), key, CompareCacheBlockByKey);
let mut iter: usize = self.blocks_.partition_point(|e| Cache::CompareCacheBlockByKey.operator_call__2(e, &key));
//|     if (iter == std::end(blocks_) || iter->key != key)
//|     {
if iter == self.blocks_.len() || self.blocks_[iter].key != key {
//|         iter = blocks_.emplace(iter);
self.blocks_.insert(iter, Cache__CacheBlock { key: (0, 0), buf: None });
//|         iter->key = key;
self.blocks_[iter].key = key;
//|     }
}
//|
//|     iter->buf = std::move(writeme);
self.blocks_[iter].buf = writeme;
//|
//|     ++cache_writes_;
self.cache_writes_.set(self.cache_writes_.get().wrapping_add(1));
//|     cache_write_bytes_ += std::size(*iter->buf);
self.cache_write_bytes_.set(self.cache_write_bytes_.get().wrapping_add(self.blocks_[iter].buf.as_deref().unwrap().len()));
//|
//|     return cache_trim();
return self.cache_trim_for(torrents, Some(tor_id));
//| }
} }
//|
//| Cache::CIter Cache::get_block(tr_torrent const& tor, tr_block_info::Location const& loc) noexcept
//| {
impl Cache {
fn get_block(&mut self, tor: &tr_torrent, loc: &tr_block_info__Location) -> usize {
//|     if (auto const [begin, end] = std::equal_range(
//|             std::begin(blocks_),
//|             std::end(blocks_),
//|             make_key(tor, loc),
//|             CompareCacheBlockByKey);
//|         begin < end)
//|     {
{
let key: Cache__Key = Cache::make_key(tor, loc.clone());
let begin: usize = self.blocks_.partition_point(|e| Cache::CompareCacheBlockByKey.operator_call__2(e, &key));
let end: usize = self.blocks_.partition_point(|e| !Cache::CompareCacheBlockByKey.operator_call(&key, e));
if begin < end {
//|         return begin;
return begin;
//|     }
} }
//|
//|     return std::end(blocks_);
return self.blocks_.len();
//| }
} }
//|
//| int Cache::read_block(tr_torrent const& tor, tr_block_info::Location const& loc, size_t len, uint8_t* setme)
//| {
impl Cache {
// [deviation: cache.005]
// [deviation: cache.005] the buffer is a slice (its length is `len`) and the registry is a per-call argument.
pub fn read_block_slice(&mut self, torrents: &tr_torrents, tor: &tr_torrent, loc: &tr_block_info__Location, setme: &mut [u8]) -> i32 {
let len: usize = setme.len();
let me: &mut Cache = self;
//|     if (auto const iter = get_block(tor, loc); iter != std::end(blocks_))
//|     {
{ let iter: usize = me.get_block(tor, loc); if iter != me.blocks_.len() {
//|         std::copy_n(std::begin(*iter->buf), len, setme);
// [deviation: cache.006] serve from block_offset, and only when the whole request lies inside the cached block.
let off: usize = loc.block_offset as usize;
if off + len <= me.blocks_[iter].buf.as_deref().unwrap().len() {
setme.copy_from_slice(&me.blocks_[iter].buf.as_deref().unwrap()[off..off + len]);
//|         return {};
return 0;
}
//|     }
} }
//|
//|     return tr_ioRead(tor, loc, len, setme);
// [deviation: cache.006] flush the cached blocks that overlap [byte, byte+len) before reading the disk.
let tor_id: tr_torrent_id_t = tor.id();
let first: tr_block_index_t = tor.block_info().byte_loc(loc.byte).block;
let last: tr_block_index_t = tor.block_info().byte_loc(loc.byte + (len.max(1) as u64) - 1).block;
let lo: usize = me.blocks_.partition_point(|e| Cache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, first)));
let hi: usize = me.blocks_.partition_point(|e| Cache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, last + 1)));
if me.flush_span(torrents, &lo, &hi) != 0 {
return libc::EIO;
}
return tr_ioRead(tor, loc, setme);
//| }
} }
// DEFERRED (BUG-31 files): the raw entry points below keep peer_msgs.rs:4003/4536 and webseed.rs:1011 compiling unchanged; they
// go with the stored `torrents_` pointer once those callers pass `&session.torrents_` to write_block_in / read_block_slice.
impl Cache {
pub fn write_block(&mut self, tor_id: tr_torrent_id_t, block: tr_block_index_t, writeme: Option<Box<Cache__BlockData>>) -> i32 {
// SAFETY: torrents_ points to the torrent registry that outlives this cache, as upstream.
let torrents: &tr_torrents = unsafe { &*self.torrents_ };
self.write_block_in(torrents, tor_id, block, writeme)
}
// SAFETY: this points to a live Cache; no whole-object &mut is held across the tail call tr_ioRead.
pub unsafe fn read_block(this: *mut Cache, tor: &tr_torrent, loc: &tr_block_info__Location, len: usize, setme: *mut u8) -> i32 {
// SAFETY: this is live (see the function note); the exclusive borrow ends before tr_ioRead inside the call.
let me: &mut Cache = unsafe { &mut *this };
// SAFETY: torrents_ points to the torrent registry that outlives this cache, as upstream.
let torrents: &tr_torrents = unsafe { &*me.torrents_ };
// SAFETY: setme has room for len bytes, as upstream read_block requires.
let buf: &mut [u8] = if len == 0 { &mut [] } else { unsafe { std::slice::from_raw_parts_mut(setme, len) } };
me.read_block_slice(torrents, tor, loc, buf)
}
}
//|
//| // ---
//|
//| int Cache::flush_span(CIter const& begin, CIter const& end)
//| {
impl Cache {
fn flush_span(&mut self, torrents: &tr_torrents, begin: &usize, end: &usize) -> i32 {
//|     for (auto span_begin = begin; span_begin < end;)
//|     {
{ let mut span_begin: usize = *begin; while span_begin < *end {
//|         auto const span_end = find_span_end(span_begin, end);
let span_end: usize = Cache::find_span_end(&self.blocks_, &span_begin, end);
//|
//|         if (auto const err = write_contiguous(span_begin, span_end); err != 0)
//|         {
{ let err = self.write_contiguous(torrents, &span_begin, &span_end); if err != 0 {
//|             return err;
return err;
//|         }
} }
//|
//|         span_begin = span_end;
span_begin = span_end;
//|     }
} }
//|
//|     blocks_.erase(begin, end);
self.blocks_.drain(*begin..*end);
//|     return {};
return 0;
//| }
} }
//|
//| int Cache::flush_file(tr_torrent const& tor, tr_file_index_t const file)
//| {
impl Cache {
pub fn flush_file(&mut self, torrents: &tr_torrents, tor: &tr_torrent, file: tr_file_index_t) -> i32 {
//|     auto const tor_id = tor.id();
let tor_id: tr_torrent_id_t = tor.id();
//|     auto const [block_begin, block_end] = tor.block_span_for_file(file);
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
let tr_block_span_t { begin: block_begin, end: block_end } = tor.block_span_for_file(file);
//|
//|     return flush_span(
//|         std::lower_bound(std::begin(blocks_), std::end(blocks_), std::make_pair(tor_id, block_begin), CompareCacheBlockByKey),
//|         std::lower_bound(std::begin(blocks_), std::end(blocks_), std::make_pair(tor_id, block_end), CompareCacheBlockByKey));
let lo: usize = self.blocks_.partition_point(|e| Cache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, block_begin)));
let hi: usize = self.blocks_.partition_point(|e| Cache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, block_end)));
return self.flush_span(torrents, &lo, &hi);
//| }
} }
//|
//| int Cache::flush_torrent(tr_torrent_id_t const tor_id)
//| {
impl Cache {
pub fn flush_torrent(&mut self, torrents: &tr_torrents, tor_id: tr_torrent_id_t) -> i32 {
//|     return flush_span(
//|         std::lower_bound(std::begin(blocks_), std::end(blocks_), std::make_pair(tor_id, 0), CompareCacheBlockByKey),
//|         std::lower_bound(std::begin(blocks_), std::end(blocks_), std::make_pair(tor_id + 1, 0), CompareCacheBlockByKey));
let lo: usize = self.blocks_.partition_point(|e| Cache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id, 0)));
let hi: usize = self.blocks_.partition_point(|e| Cache::CompareCacheBlockByKey.operator_call__2(e, &(tor_id + 1, 0)));
return self.flush_span(torrents, &lo, &hi);
//| }
} }
//|
//| int Cache::flush_biggest()
//| {
impl Cache {
// [deviation: cache.008] new: drops a closed torrent's cached blocks after its failed close-flush, so they cannot fail later trims.
pub fn discard_torrent(&mut self, tor_id: tr_torrent_id_t) {
tr_logAddError!(bformat!("Discarding unflushed cached blocks of torrent {}", tor_id));
self.blocks_.retain(|b| b.key.0 != tor_id);
}
}
impl Cache {
fn flush_biggest(&mut self, torrents: &tr_torrents, caller: Option<tr_torrent_id_t>) -> i32 {
//|     auto const [begin, end] = find_biggest_span(std::begin(blocks_), std::end(blocks_));
let (begin, end) = Cache::find_biggest_span(&self.blocks_, &0usize, &self.blocks_.len());
//|
//|     if (begin == end) // nothing to flush
//|     {
if begin == end {
//|         return 0;
return 0;
//|     }
}
//|
// the owner is read first: a failed tr_ioWrite stops the torrent, which flushes and discards its blocks
let owner = self.blocks_[begin].key.0;
//|     if (auto const err = write_contiguous(begin, end); err != 0)
//|     {
{ let err = self.write_contiguous(torrents, &begin, &end); if err != 0 {
// [deviation: cache.009] an error flushing another torrent's span is reported to that torrent (tr_ioWrite sets its local error and stops it), logged, and not returned to the writer.
if caller.is_some() && caller != Some(owner) {
tr_logAddError!(bformat!("Cache write error {} for torrent {}", err, owner));
self.discard_torrent(owner);
return 0;
}
//|         return err;
return err;
//|     }
} }
//|
//|     blocks_.erase(begin, end);
self.blocks_.drain(begin..end);
//|     return 0;
return 0;
//| }
} }
//|
//| int Cache::cache_trim()
//| {
impl Cache {
fn cache_trim(&mut self, torrents: &tr_torrents) -> i32 {
return self.cache_trim_for(torrents, None);
}
}
impl Cache {
fn cache_trim_for(&mut self, torrents: &tr_torrents, caller: Option<tr_torrent_id_t>) -> i32 {
//|     while (std::size(blocks_) > max_blocks_)
//|     {
while self.blocks_.len() > self.max_blocks_ {
//|         if (auto const err = flush_biggest(); err != 0)
//|         {
{ let err = self.flush_biggest(torrents, caller); if err != 0 {
//|             return err;
return err;
//|         }
} }
//|     }
}
//|
//|     return 0;
return 0;
//| }
} }
