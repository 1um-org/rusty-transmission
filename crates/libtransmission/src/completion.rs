use crate::*;
//@ upstream: libtransmission/completion.h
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
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| /**
//|  * @brief knows which blocks and pieces we have
//|  */
//| struct tr_completion
//| {
//|     using PieceIsWantedFunc = std::function<bool(tr_piece_index_t piece)>;
pub type tr_completion__PieceIsWantedFunc = Box<dyn FnMut(tr_piece_index_t) -> bool + Send>; // [p6-fix: completion-state]
//|
//|     tr_completion(PieceIsWantedFunc&& piece_is_wanted, tr_block_info const* block_info)
//|         : piece_is_wanted_{ std::move(piece_is_wanted) }
//|         , block_info_{ block_info }
//|         , blocks_{ block_info_->block_count() }
//|     {
impl tr_completion {
    pub fn new(piece_is_wanted: tr_completion__PieceIsWantedFunc, block_info: *const tr_block_info) -> Self {
        // placeholder for blocks_: its mem-initialiser reads block_info_, so it is set after the literal (R4.8)
        let mut this = Self {
            piece_is_wanted_: std::sync::Mutex::new(piece_is_wanted), // [p6-fix: completion-state]
            block_info_: std::sync::atomic::AtomicPtr::new(block_info as *mut tr_block_info), // [p6-fix: completion-state]
            state_: std::sync::Mutex::new(tr_completion__State { blocks_: tr_bitfield::new(0), size_now_: 0, epoch_: 0 }), // [p6-fix: completion-state]
            size_when_done_: tr_completion__Cache::new(None), // [p6-fix: completion-cells]
            has_valid_: tr_completion__Cache::new(None), // [p6-fix: completion-cells]
        };
        let block_count: u32 = this.block_info().block_count();
        this.state_.get_mut().unwrap_or_else(|e| e.into_inner()).blocks_ = tr_bitfield::new(block_count as usize); // [p6-fix: completion-state]
//|         blocks_.set_has_none();
        this.state_.get_mut().unwrap_or_else(|e| e.into_inner()).blocks_.set_has_none(); // [p6-fix: completion-state]
        this
//|     }
    }
}
//|
//|     tr_completion(tr_torrent const* tor, tr_block_info const* block_info);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr tr_bitfield const& blocks() const noexcept
//|     {
impl tr_completion {
    // [deviation: completion.006]
    pub fn blocks(&self) -> tr_bitfield { // [p6-fix: completion-state] a snapshot: a reference cannot outlive the lock
//|         return blocks_;
        return self.state().blocks_.clone(); // [p6-fix: completion-state]
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool has_all() const noexcept
//|     {
impl tr_completion {
    pub fn has_all(&self) -> bool {
//|         return has_metainfo() && blocks_.has_all();
        return self.has_metainfo() && self.state().blocks_.has_all();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool has_block(tr_block_index_t block) const
//|     {
impl tr_completion {
    pub fn has_block(&self, block: tr_block_index_t) -> bool {
//|         return blocks_.test(block);
        return self.state().blocks_.test(block as usize);
//|     }
    }
}
//|
//|     [[nodiscard]] bool has_blocks(tr_block_span_t span) const
//|     {
impl tr_completion {
    pub fn has_blocks(&self, span: tr_block_span_t) -> bool {
//|         return blocks_.count(span.begin, span.end) == span.end - span.begin;
        return self.state().blocks_.count__2(span.begin as usize, span.end as usize) == (span.end.wrapping_sub(span.begin) as usize);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool has_none() const noexcept
//|     {
impl tr_completion {
    pub fn has_none(&self) -> bool {
//|         return !has_metainfo() || blocks_.has_none();
        return !self.has_metainfo() || self.state().blocks_.has_none();
//|     }
    }
}
//|
//|     [[nodiscard]] bool has_piece(tr_piece_index_t piece) const
//|     {
impl tr_completion {
    pub fn has_piece(&self, piece: tr_piece_index_t) -> bool {
//|         return block_info_->piece_size() != 0 && count_missing_blocks_in_piece(piece) == 0;
        let piece_size: u32 = self.block_info().piece_size();
        return piece_size != 0 && self.count_missing_blocks_in_piece(piece) == 0;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr uint64_t has_total() const noexcept
//|     {
impl tr_completion {
    pub fn has_total(&self) -> u64 {
//|         return size_now_;
        return self.state().size_now_; // [p6-fix: completion-state]
//|     }
    }
}
//|
//|     [[nodiscard]] uint64_t has_valid() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] auto left_until_done() const
//|     {
impl tr_completion {
    // [deviation: completion.003]
    pub fn left_until_done(&self) -> u64 {
//|         return size_when_done() - has_total();
        return self.size_when_done().wrapping_sub(self.has_total());
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr double percent_complete() const
//|     {
impl tr_completion {
    pub fn percent_complete(&self) -> f64 {
//|         auto const denom = block_info_->total_size();
        let denom: u64 = self.block_info().total_size();
//|         return denom != 0U ? std::clamp(double(size_now_) / denom, 0.0, 1.0) : 0.0;
        return if denom != 0 {
            let v: f64 = (self.has_total() as f64) / (denom as f64);
            if v < 0.0 { 0.0 } else if 1.0 < v { 1.0 } else { v }
        } else {
            0.0
        };
//|     }
    }
}
//|
//|     [[nodiscard]] double percent_done() const
//|     {
impl tr_completion {
    // [deviation: completion.003]
    pub fn percent_done(&self) -> f64 {
//|         auto const denom = size_when_done();
        let denom: u64 = self.size_when_done();
//|         return denom != 0U ? std::clamp(double(size_now_) / denom, 0.0, 1.0) : 0.0;
        return if denom != 0 {
            let v: f64 = (self.has_total() as f64) / (denom as f64);
            if v < 0.0 { 0.0 } else if 1.0 < v { 1.0 } else { v }
        } else {
            0.0
        };
//|     }
    }
}
//|
//|     [[nodiscard]] uint64_t size_when_done() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] tr_completeness status() const
//|     {
impl tr_completion {
    // [deviation: completion.003]
    pub fn status(&self) -> tr_completeness {
        // [deviation: completion.020] BUG-10: has_metainfo, has_all and size_now_ are read from ONE guard of the state (upstream reads them one by one, and the verify thread can change them in between, e.g. TR_SEED reported for a torrent whose size_now_ no longer matches); size_when_done() takes the lock itself, so it is read after the guard is released.
        let (has_metainfo, has_all, size_now): (bool, bool, u64) = {
            let st = self.state();
            let has_metainfo = !st.blocks_.empty();
            (has_metainfo, has_metainfo && st.blocks_.has_all(), st.size_now_)
        };
//|         if (!has_metainfo())
//|         {
        if !has_metainfo {
//|             return TR_LEECH;
            return TR_LEECH;
//|         }
        }
//|
//|         if (has_all())
//|         {
        if has_all {
//|             return TR_SEED;
            return TR_SEED;
//|         }
        }
//|
//|         if (size_now_ == size_when_done())
//|         {
        if size_now == self.size_when_done() {
//|             return TR_PARTIAL_SEED;
            return TR_PARTIAL_SEED;
//|         }
        }
//|
//|         return TR_LEECH;
        return TR_LEECH;
//|     }
    }
}
//|
//|     [[nodiscard]] std::vector<uint8_t> create_piece_bitfield() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] size_t count_missing_blocks_in_piece(tr_piece_index_t piece) const
//|     {
impl tr_completion {
    pub fn count_missing_blocks_in_piece(&self, piece: tr_piece_index_t) -> usize {
//|         auto const [begin, end] = block_info_->block_span_for_piece(piece);
        let tr_block_span_t { begin, end } = self.block_info().block_span_for_piece(piece);
//|         return (end - begin) - blocks_.count(begin, end);
        return (end.wrapping_sub(begin) as usize).wrapping_sub(self.state().blocks_.count__2(begin as usize, end as usize));
//|     }
    }
}
//|
//|     [[nodiscard]] size_t count_missing_bytes_in_piece(tr_piece_index_t piece) const
//|     {
impl tr_completion {
    pub fn count_missing_bytes_in_piece(&self, piece: tr_piece_index_t) -> usize {
//|         return block_info_->piece_size(piece) - count_has_bytes_in_piece(piece);
        let piece_bytes: u32 = self.block_info().piece_size__2(piece);
        return ((piece_bytes as u64).wrapping_sub(self.count_has_bytes_in_piece(piece))) as usize;
//|     }
    }
}
//|
//|     void amount_done(float* tab, size_t n_tabs) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void add_block(tr_block_index_t block);
// [no-equivalent: declaration; definition in source section]
//|     void add_piece(tr_piece_index_t piece);
// [no-equivalent: declaration; definition in source section]
//|     void remove_piece(tr_piece_index_t piece);
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_has_piece(tr_piece_index_t i, bool has)
//|     {
impl tr_completion {
    pub fn set_has_piece(&self, i: tr_piece_index_t, has: bool) {
//|         if (has)
//|         {
        if has {
//|             add_piece(i);
            self.add_piece(i);
//|         }
//|         else
//|         {
        } else {
//|             remove_piece(i);
            self.remove_piece(i);
//|         }
        }
//|     }
    }
}
//|
//|     void set_has_all() noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_blocks(tr_bitfield blocks);
// [no-equivalent: declaration; definition in source section]
//|
//|     void invalidate_size_when_done()
//|     {
impl tr_completion {
    pub fn invalidate_size_when_done(&self) {
//|         size_when_done_.reset();
        let mut st = self.state(); // [p6-fix: completion-state]
        st.epoch_ = st.epoch_.wrapping_add(1); // [p6-fix: completion-state]
        self.size_when_done_.set(None);
//|     }
    }
}
//|
//|     [[nodiscard]] uint64_t count_has_bytes_in_span(tr_byte_span_t span) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr bool has_metainfo() const noexcept
//|     {
impl tr_completion {
    pub fn has_metainfo(&self) -> bool {
//|         return !std::empty(blocks_);
        return !self.state().blocks_.empty();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] uint64_t compute_has_valid() const;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] uint64_t compute_size_when_done() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] uint64_t count_has_bytes_in_piece(tr_piece_index_t piece) const
//|     {
impl tr_completion {
    fn count_has_bytes_in_piece(&self, piece: tr_piece_index_t) -> u64 {
//|         return count_has_bytes_in_span(block_info_->byte_span_for_piece(piece));
        let span: tr_byte_span_t = self.block_info().byte_span_for_piece(piece);
        return self.count_has_bytes_in_span(span);
//|     }
    }
}
//|
//|     void remove_block(tr_block_index_t block);
// [no-equivalent: declaration; definition in source section]
//|
//|     PieceIsWantedFunc piece_is_wanted_;
// [no-equivalent: field; see struct tr_completion below]
//|     tr_block_info const* block_info_;
// [no-equivalent: field; see struct tr_completion below]
//|
//|     tr_bitfield blocks_{ 0 };
// [no-equivalent: field; see struct tr_completion below]
//|
//|     // Number of bytes we'll have when done downloading. [0..totalSize]
//|     // Mutable because lazy-calculated
//|     mutable std::optional<uint64_t> size_when_done_;
// [no-equivalent: field; see struct tr_completion below]
//|
//|     // Number of verified bytes we have right now. [0..totalSize]
//|     // Mutable because lazy-calculated
//|     mutable std::optional<uint64_t> has_valid_;
// [no-equivalent: field; see struct tr_completion below]
//|
//|     // Number of bytes we have now. [0..sizeWhenDone]
//|     uint64_t size_now_ = 0;
// [no-equivalent: field; see struct tr_completion below]
//| };
// [gap: std::function copy]
#[repr(C)]
pub struct tr_completion {
    // [deviation: completion.003]
    piece_is_wanted_: std::sync::Mutex<tr_completion__PieceIsWantedFunc>, // [p6-fix: completion-state]
    block_info_: std::sync::atomic::AtomicPtr<tr_block_info>, // [p6-fix: completion-state] read-only; AtomicPtr is Send + Sync
    // [deviation: completion.005]
    state_: std::sync::Mutex<tr_completion__State>, // [p6-fix: completion-state]
    // [deviation: completion.001]
    size_when_done_: tr_completion__Cache, // [p6-fix: completion-cells]
    // [deviation: completion.002]
    has_valid_: tr_completion__Cache, // [p6-fix: completion-cells]
}

// [p6-fix: completion-state] blocks_ and size_now_ (and the generation counter that keeps a racing lazy
// computation from storing a stale cache value) live behind one lock, because the verify thread mutates them
// (on_piece_checked -> set_has_piece) while the session thread reads and mutates them too. Lock order is
// always state_ then a cache; a cache lock is never held while taking another lock, and the piece_is_wanted_
// callback is never called with state_ held.
struct tr_completion__State { // [p6-fix: completion-state]
    blocks_: tr_bitfield, // [p6-fix: completion-state]
    size_now_: u64, // [p6-fix: completion-state]
    epoch_: u64, // [p6-fix: completion-state]
} // [p6-fix: completion-state]

// [p6-fix: completion-cells] The lazy caches are written by the verify thread while the session thread reads
// them, so they are a Mutex<Option<u64>> behind a Cell-like get/set API (each call locks once and never holds
// the lock across a call into other code, so it cannot deadlock). Poisoning cannot matter for the caches: the guarded
// value is a plain Copy Option, so a poisoned lock is simply taken over.
#[derive(Debug, Default)]
pub struct tr_completion__Cache(std::sync::Mutex<Option<u64>>); // [p6-fix: completion-cells]

impl tr_completion__Cache {
    fn new(v: Option<u64>) -> Self { // [p6-fix: completion-cells]
        Self(std::sync::Mutex::new(v)) // [p6-fix: completion-cells]
    } // [p6-fix: completion-cells]
    fn get(&self) -> Option<u64> { // [p6-fix: completion-cells]
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) // [p6-fix: completion-cells]
    } // [p6-fix: completion-cells]
    fn set(&self, v: Option<u64>) { // [p6-fix: completion-cells]
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = v; // [p6-fix: completion-cells]
    } // [p6-fix: completion-cells]
} // [p6-fix: completion-cells]

impl tr_completion {
    // [p6-fix: completion-cells] one unsafe deref of the torrent's block info instead of one per use
    fn state(&self) -> std::sync::MutexGuard<'_, tr_completion__State> { // [p6-fix: completion-state]
        // a poisoned lock is taken over: after a panic inside a mutator the state is best effort (the cache
        // epoch is bumped first, so a stale lazy value is still never stored)
        self.state_.lock().unwrap_or_else(|e| e.into_inner()) // [p6-fix: completion-state]
    } // [p6-fix: completion-state]
    // [p6-fix: completion-state] the current generation (bumped by every mutation and invalidation)
    fn epoch(&self) -> u64 { // [p6-fix: completion-state]
        self.state().epoch_ // [p6-fix: completion-state]
    } // [p6-fix: completion-state]
    // [p6-fix: completion-state] store a lazily computed value only if nothing changed since `epoch` was read
    fn cache_store_if_unchanged(&self, cache: &tr_completion__Cache, epoch: u64, value: u64) { // [p6-fix: completion-state]
        let st = self.state(); // [p6-fix: completion-state]
        if st.epoch_ == epoch { // [p6-fix: completion-state]
            cache.set(Some(value)); // [p6-fix: completion-state]
        } // [p6-fix: completion-state]
    } // [p6-fix: completion-state]
    pub fn count_has_bytes_in_span(&self, span: tr_byte_span_t) -> u64 { // [p6-fix: completion-state]
        let st = self.state(); // [p6-fix: completion-state]
        self.count_has_bytes_in_span__st(&st, span) // [p6-fix: completion-state]
    } // [p6-fix: completion-state]
    // [deviation: completion.004]
    fn block_info(&self) -> &tr_block_info { // [p6-fix: completion-cells]
        // SAFETY: block_info_ is the torrent's live block info, which outlives its completion, as upstream
        unsafe { &*self.block_info_.load(std::sync::atomic::Ordering::Relaxed) } // [p6-fix: completion-cells]
    } // [p6-fix: completion-cells]
} // [p6-fix: completion-cells]
//@ upstream: libtransmission/completion.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/bitfield.h"
// [no-equivalent: already imported]
//| #include "libtransmission/block-info.h"
// [no-equivalent: already imported]
//| #include "libtransmission/completion.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//|
//| tr_completion::tr_completion(tr_torrent const* tor, tr_block_info const* block_info)
//|     : tr_completion{ [tor](tr_piece_index_t const piece) { return tor->piece_is_wanted(piece); }, block_info }
//| {
impl tr_completion {
    pub fn new__2(tor: *const tr_torrent, block_info: *const tr_block_info) -> Self {
        let tor = std::sync::atomic::AtomicPtr::new(tor as *mut tr_torrent); // [p6-fix: completion-state] Send capture
        let mut this = Self::new(
            Box::new(move |piece: tr_piece_index_t| -> bool {
                // SAFETY: the torrent outlives its completion, as upstream
                unsafe { (*tor.load(std::sync::atomic::Ordering::Relaxed)).piece_is_wanted(piece) } // [p6-fix: completion-state]
            }),
            block_info,
        );
        this
//| }
    }
}
//|
//| uint64_t tr_completion::compute_has_valid() const
//| {
impl tr_completion {
    fn compute_has_valid(&self) -> u64 {
//|     uint64_t size = 0;
        let mut size: u64 = 0;
//|
//|     for (tr_piece_index_t piece = 0, n_pieces = block_info_->piece_count(); piece < n_pieces; ++piece)
//|     {
        {
            let n_pieces: u32 = self.block_info().piece_count();
            let mut piece: tr_piece_index_t = 0;
            while piece < n_pieces {
//|         if (has_piece(piece))
//|         {
                if self.has_piece(piece) {
//|             size += block_info_->piece_size(piece);
                    let piece_size: u32 = self.block_info().piece_size__2(piece);
                    size = size.wrapping_add(piece_size as u64);
//|         }
                }
//|     }
                piece = piece.wrapping_add(1);
            }
        }
//|
//|     return size;
        return size;
//| }
    }
}
//|
//| uint64_t tr_completion::has_valid() const
//| {
impl tr_completion {
    pub fn has_valid(&self) -> u64 {
//|     if (!has_valid_)
//|     {
        // [p6-fix: completion-cells] read the cache once, so a concurrent reset cannot reach the final unwrap
        let cached: Option<u64> = self.has_valid_.get(); // [p6-fix: completion-cells]
        if cached.is_none() {
            let epoch: u64 = self.epoch(); // [p6-fix: completion-state]
//|         auto const val = compute_has_valid();
            let val: u64 = self.compute_has_valid();
//|         has_valid_ = val;
            self.cache_store_if_unchanged(&self.has_valid_, epoch, val); // [p6-fix: completion-state]
//|         return val;
            return val;
//|     }
        }
//|
//|     return *has_valid_;
        return cached.unwrap();
//| }
    }
}
//|
//| uint64_t tr_completion::compute_size_when_done() const
//| {
impl tr_completion {
    // [deviation: completion.003]
    fn compute_size_when_done(&self) -> u64 {
//|     if (has_all())
//|     {
        if self.has_all() {
//|         return block_info_->total_size();
            return self.block_info().total_size();
//|     }
        }
//|
//|     // count bytes that we want or that we already have
//|     auto size = uint64_t{ 0 };
        let mut size: u64 = 0;
//|     for (tr_piece_index_t piece = 0, n_pieces = block_info_->piece_count(); piece < n_pieces; ++piece)
//|     {
        {
            let n_pieces: u32 = self.block_info().piece_count();
            let mut piece: tr_piece_index_t = 0;
            while piece < n_pieces {
//|         if (piece_is_wanted_(piece))
//|         {
                if (self.piece_is_wanted_.lock().unwrap_or_else(|e| e.into_inner()))(piece) { // [p6-fix: completion-state]
//|             size += block_info_->piece_size(piece);
                    let piece_size: u32 = self.block_info().piece_size__2(piece);
                    size = size.wrapping_add(piece_size as u64);
//|         }
//|         else
//|         {
                } else {
//|             size += count_has_bytes_in_piece(piece);
                    size = size.wrapping_add(self.count_has_bytes_in_piece(piece));
//|         }
                }
//|     }
                piece = piece.wrapping_add(1);
            }
        }
//|
//|     return size;
        return size;
//| }
    }
}
//|
//| uint64_t tr_completion::size_when_done() const
//| {
impl tr_completion {
    // [deviation: completion.003]
    // [p6-fix: completion-state] must run on the session thread (or under the torrent lock): the piece_is_wanted_
    // callback reads the torrent's files_wanted_, which is not guarded by the completion's locks
    pub fn size_when_done(&self) -> u64 {
//|     if (!size_when_done_)
//|     {
        // [p6-fix: completion-cells] read the cache once, so a concurrent reset cannot reach the final unwrap
        let cached: Option<u64> = self.size_when_done_.get(); // [p6-fix: completion-cells]
        if cached.is_none() {
            let epoch: u64 = self.epoch(); // [p6-fix: completion-state]
//|         auto const value = compute_size_when_done();
            let value: u64 = self.compute_size_when_done();
//|         size_when_done_ = value;
            self.cache_store_if_unchanged(&self.size_when_done_, epoch, value); // [p6-fix: completion-state]
//|         return value;
            return value;
//|     }
        }
//|
//|     return *size_when_done_;
        return cached.unwrap();
//| }
    }
}
//|
//| void tr_completion::amount_done(float* tab, size_t n_tabs) const
//| {
impl tr_completion {
    pub fn amount_done(&self, tab: *mut f32, n_tabs: usize) {
//|     if (n_tabs < 1)
//|     {
        if n_tabs < 1 {
//|         return;
            return;
//|     }
        }
//|
//|     auto const blocks_per_tab = std::size(blocks_) / n_tabs;
        let st = self.state(); // [p6-fix: completion-state] one consistent view for all tabs
        let blocks_per_tab: usize = st.blocks_.size() / n_tabs;
//|     for (size_t i = 0; i < n_tabs; ++i)
//|     {
        {
            let mut i: usize = 0;
            while i < n_tabs {
//|         auto const begin = i * blocks_per_tab;
                let begin: usize = i.wrapping_mul(blocks_per_tab);
//|         auto const end = std::min(begin + blocks_per_tab, std::size(blocks_));
                let end: usize = std::cmp::min(begin.wrapping_add(blocks_per_tab), st.blocks_.size());
//|         auto const numerator = blocks_.count(begin, end);
                let numerator: usize = st.blocks_.count__2(begin, end);
//|         tab[i] = float(numerator) / (end - begin);
                let width: usize = end.wrapping_sub(begin);
                // [deviation: completion.008] an empty tab (n_tabs > block count) is 0, not 0/0 = NaN
                let value: f32 = if width == 0 { 0.0 } else { (numerator as f32) / (width as f32) };
                // SAFETY: tab holds n_tabs entries, as upstream
                unsafe { *tab.add(i) = value };
//|     }
                i = i.wrapping_add(1);
            }
        }
//| }
    }
}
//|
//| std::vector<uint8_t> tr_completion::create_piece_bitfield() const
//| {
impl tr_completion {
    pub fn create_piece_bitfield(&self) -> Vec<u8> {
//|     size_t const n = block_info_->piece_count();
        let piece_count: u32 = self.block_info().piece_count();
        let n: usize = piece_count as usize;
//|     auto pieces = tr_bitfield{ n };
        let mut pieces = tr_bitfield::new(n);
//|
//|     // NOLINTNEXTLINE modernize-avoid-c-arrays
//|     auto flags = std::make_unique<bool[]>(n);
        // [gap: make_unique<bool[]> array; no rule row for unique_ptr<T[]>]
        let mut flags: Box<[bool]> = vec![false; n].into_boxed_slice();
//|     for (tr_piece_index_t piece = 0; piece < n; ++piece)
//|     {
        {
            let mut piece: tr_piece_index_t = 0;
            while (piece as usize) < n {
//|         flags[piece] = has_piece(piece);
                flags[piece as usize] = self.has_piece(piece);
//|     }
                piece = piece.wrapping_add(1);
            }
        }
//|     pieces.set_from_bools(flags.get(), n);
        pieces.set_from_bools(flags.as_ptr(), n);
//|
//|     return pieces.raw();
        return pieces.raw();
//| }
    }
}
//|
//| // --- mutators
//|
//| void tr_completion::add_block(tr_block_index_t block)
//| {
impl tr_completion {
    pub fn add_block(&self, block: tr_block_index_t) {
        let mut st = self.state(); // [p6-fix: completion-state] one lock for the whole mutation (blocks_, size_now_, caches)
        st.epoch_ = st.epoch_.wrapping_add(1); // [p6-fix: completion-state] first, so a panic below cannot let a stale cache store through
//|     if (has_block(block))
//|     {
        if st.blocks_.test(block as usize) {
//|         return; // already had it
            return;
//|     }
        }
//|
//|     blocks_.set(block);
        st.blocks_.set(block as usize, true);
//|     size_now_ += block_info_->block_size(block);
        let block_size: u32 = self.block_info().block_size(block);
        st.size_now_ = st.size_now_.wrapping_add(block_size as u64);
//|
//|     size_when_done_.reset();
        self.size_when_done_.set(None);
//|     has_valid_.reset();
        self.has_valid_.set(None);
//| }
    }
}
//|
//| void tr_completion::set_blocks(tr_bitfield blocks)
//| {
impl tr_completion {
    pub fn set_blocks(&self, blocks: tr_bitfield) {
        let mut st = self.state(); // [p6-fix: completion-state] one lock for the whole mutation (blocks_, size_now_, caches)
        st.epoch_ = st.epoch_.wrapping_add(1); // [p6-fix: completion-state] first, so a panic below cannot let a stale cache store through
//|     TR_ASSERT(std::size(blocks_) == std::size(blocks));
        TR_ASSERT!(st.blocks_.size() == blocks.size());
//|
//|     blocks_ = std::move(blocks);
        st.blocks_ = blocks;
//|     size_now_ = count_has_bytes_in_span({ 0, block_info_->total_size() });
        let total_size: u64 = self.block_info().total_size();
        let size_now: u64 = self.count_has_bytes_in_span__st(&st, tr_byte_span_t { begin: 0, end: total_size }); // [p6-fix: completion-state]
        st.size_now_ = size_now; // [p6-fix: completion-state]
//|     size_when_done_.reset();
        self.size_when_done_.set(None);
//|     has_valid_.reset();
        self.has_valid_.set(None);
//| }
    }
}
//|
//| void tr_completion::set_has_all() noexcept
//| {
impl tr_completion {
    pub fn set_has_all(&self) {
        let mut st = self.state(); // [p6-fix: completion-state] one lock for the whole mutation (blocks_, size_now_, caches)
        st.epoch_ = st.epoch_.wrapping_add(1); // [p6-fix: completion-state] first, so a panic below cannot let a stale cache store through
//|     auto const total_size = block_info_->total_size();
        let total_size: u64 = self.block_info().total_size();
//|
//|     blocks_.set_has_all();
        st.blocks_.set_has_all();
//|     size_now_ = total_size;
        st.size_now_ = total_size;
//|     size_when_done_ = total_size;
        self.size_when_done_.set(Some(total_size));
//|     has_valid_ = total_size;
        self.has_valid_.set(Some(total_size));
//| }
    }
}
//|
//| void tr_completion::add_piece(tr_piece_index_t piece)
//| {
impl tr_completion {
    pub fn add_piece(&self, piece: tr_piece_index_t) {
//|     auto const span = block_info_->block_span_for_piece(piece);
        let span: tr_block_span_t = self.block_info().block_span_for_piece(piece);
//|
//|     for (tr_block_index_t block = span.begin; block < span.end; ++block)
//|     {
        {
            let mut block: tr_block_index_t = span.begin;
            while block < span.end {
//|         add_block(block);
                self.add_block(block);
//|     }
                block = block.wrapping_add(1);
            }
        }
//| }
    }
}
//|
//| void tr_completion::remove_block(tr_block_index_t block)
//| {
impl tr_completion {
    fn remove_block(&self, block: tr_block_index_t) {
        let mut st = self.state(); // [p6-fix: completion-state] one lock for the whole mutation (blocks_, size_now_, caches)
        st.epoch_ = st.epoch_.wrapping_add(1); // [p6-fix: completion-state] first, so a panic below cannot let a stale cache store through
//|     if (!has_block(block))
//|     {
        if !st.blocks_.test(block as usize) {
//|         return; // already didn't have it
            return;
//|     }
        }
//|
//|     blocks_.unset(block);
        st.blocks_.unset(block as usize);
//|     size_now_ -= block_info_->block_size(block);
        let block_size: u32 = self.block_info().block_size(block);
        st.size_now_ = st.size_now_.wrapping_sub(block_size as u64);
//|
//|     size_when_done_.reset();
        self.size_when_done_.set(None);
//|     has_valid_.reset();
        self.has_valid_.set(None);
//| }
    }
}
//|
//| void tr_completion::remove_piece(tr_piece_index_t piece)
//| {
impl tr_completion {
    pub fn remove_piece(&self, piece: tr_piece_index_t) {
//|     for (auto [block, end] = block_info_->block_span_for_piece(piece); block < end; ++block)
//|     {
        {
            let tr_block_span_t { begin, end } = self.block_info().block_span_for_piece(piece);
            let mut block: tr_block_index_t = begin;
            while block < end {
//|         remove_block(block);
                self.remove_block(block);
//|     }
                block = block.wrapping_add(1);
            }
        }
//| }
    }
}
//|
//| uint64_t tr_completion::count_has_bytes_in_span(tr_byte_span_t span) const
//| {
impl tr_completion {
    // [deviation: completion.007]
    fn count_has_bytes_in_span__st(&self, st: &tr_completion__State, mut span: tr_byte_span_t) -> u64 {
//|     // confirm the span is valid
        let total_size: u64 = self.block_info().total_size();
//|     span.begin = std::clamp(span.begin, uint64_t{ 0 }, block_info_->total_size());
        span.begin = if span.begin < 0 { 0 } else if total_size < span.begin { total_size } else { span.begin };
//|     span.end = std::clamp(span.end, uint64_t{ 0 }, block_info_->total_size());
        span.end = if span.end < 0 { 0 } else if total_size < span.end { total_size } else { span.end };
//|     auto const [begin_byte, end_byte] = span;
        let tr_byte_span_t { begin: begin_byte, end: end_byte } = span;
//|     TR_ASSERT(end_byte >= begin_byte);
        TR_ASSERT!(end_byte >= begin_byte);
//|     if (begin_byte >= end_byte)
//|     {
        if begin_byte >= end_byte {
//|         return 0;
            return 0;
//|     }
        }
//|
//|     // get the block span of the byte span
//|     auto const begin_block = block_info_->byte_loc(begin_byte).block;
        let begin_block: tr_block_index_t = self.block_info().byte_loc(begin_byte).block;
//|     auto const final_block = block_info_->byte_loc(end_byte - 1).block;
        let final_block: tr_block_index_t = self.block_info().byte_loc(end_byte.wrapping_sub(1)).block;
//|
//|     // if the entire span is in a single block
//|     if (begin_block == final_block)
//|     {
        if begin_block == final_block {
//|         return has_block(begin_block) ? end_byte - begin_byte : 0;
            return if st.blocks_.test(begin_block as usize) { end_byte.wrapping_sub(begin_byte) } else { 0 };
//|     }
        }
//|
//|     auto total = uint64_t{};
        let mut total: u64 = 0;
//|
//|     // the first block
//|     if (has_block(begin_block))
//|     {
        if st.blocks_.test(begin_block as usize) {
//|         uint64_t u = begin_block + 1;
            let mut u: u64 = begin_block.wrapping_add(1) as u64;
//|         u *= tr_block_info::BlockSize;
            u = u.wrapping_mul(tr_block_info::BlockSize as u64);
//|         u -= begin_byte;
            u = u.wrapping_sub(begin_byte);
//|         total += u;
            total = total.wrapping_add(u);
//|     }
        }
//|
//|     // the middle blocks
//|     if (begin_block + 1 < final_block)
//|     {
        if begin_block.wrapping_add(1) < final_block {
//|         uint64_t u = blocks_.count(begin_block + 1, final_block);
            let mut u: u64 = st.blocks_.count__2(begin_block.wrapping_add(1) as usize, final_block as usize) as u64;
//|         u *= tr_block_info::BlockSize;
            u = u.wrapping_mul(tr_block_info::BlockSize as u64);
//|         total += u;
            total = total.wrapping_add(u);
//|     }
        }
//|
//|     // the last block
//|     if (has_block(final_block))
//|     {
        if st.blocks_.test(final_block as usize) {
//|         uint64_t u = final_block;
            let mut u: u64 = final_block as u64;
//|         u *= tr_block_info::BlockSize;
            u = u.wrapping_mul(tr_block_info::BlockSize as u64);
//|         total += end_byte - u;
            total = total.wrapping_add(end_byte.wrapping_sub(u));
//|     }
        }
//|
//|     return total;
        return total;
//| }
    }
}

// [p6-fix: completion-cells] regression test for the cross-thread lazy caches (docs/phase6/u6.md). Not translated.
#[cfg(test)]
mod p6_completion_cells_tests {
    use super::*;

    fn assert_sync<T: Sync>(_: &T) {}

    // Compile-time check: the lazy caches are written by the verify thread while the session thread reads
    // them, so their type must be Sync. With std::cell::Cell this function does not compile.
    #[allow(dead_code)]
    fn caches_are_sync(c: &tr_completion) {
        assert_sync(&c.size_when_done_);
        assert_sync(&c.has_valid_);
    }

    // Stress: one writer thread flips the cache (set / reset) while reader threads read it. Every value read
    // must be None or a value the writer stored.
    #[test]
    fn cache_concurrent_reader_writer() {
        let cache = tr_completion__Cache::new(None);
        let stop = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|s| {
            let readers: Vec<_> = (0..3)
                .map(|_| {
                    s.spawn(|| {
                        let mut seen = 0u64;
                        while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                            if let Some(v) = cache.get() {
                                assert!(v % 7 == 0, "torn or foreign value {v}");
                                seen += 1;
                            }
                        }
                        seen
                    })
                })
                .collect();
            for i in 0..200_000u64 {
                cache.set(Some(i * 7));
                cache.set(None);
            }
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
            for r in readers {
                r.join().unwrap();
            }
        });
        assert_eq!(cache.get(), None);
    }
}

// [p6-fix: completion-state] Regression tests for the whole completion state (blocks_, size_now_, the caches).
// The verify thread calls add_piece/remove_piece/set_blocks through the torrent's raw pointer while the session
// thread reads and mutates the same completion, so every operation must be safe to run concurrently.
#[cfg(test)]
mod p6_completion_state_tests {
    use super::*;

    const WRITERS: usize = 4;

    // Compile-time check: the whole completion (not only the two lazy caches) is Sync. With no manual
    // `unsafe impl`, the compiler checks every field, so a future non-Sync field breaks this.
    #[allow(dead_code)]
    fn completion_is_sync() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<tr_completion>();
    }

    // Several threads add and remove interleaved (same byte of the bitfield) blocks of one completion while
    // readers check that blocks_ and size_now_ always agree. At the end the state must be exactly what the
    // single-threaded outcome is. Before the fix (unsynchronised blocks_/size_now_, shared through a raw
    // pointer the way torrent.rs shares the torrent) updates are lost or the bitfield's debug assertion
    // aborts the process; see docs/phase6/u6b.md. The deterministic gate is `completion_is_sync`.
    #[test]
    fn concurrent_mutation_keeps_blocks_and_size_now_consistent() {
        let block_size = tr_block_info::BlockSize as u64;
        let total = block_size * 512;
        let block_info = tr_block_info::new__2(total, (block_size * 64) as u32);
        let n_blocks = block_info.block_count();
        for _round in 0..400 {
            let comp = tr_completion::new(Box::new(|_| true), &block_info as *const tr_block_info);
            let comp = &comp;
            let barrier = std::sync::Barrier::new(WRITERS + 2);
            let stop = std::sync::atomic::AtomicBool::new(false);
            std::thread::scope(|s| {
                let writers: Vec<_> = (0..WRITERS)
                    .map(|k| {
                        let barrier = &barrier;
                        s.spawn(move || {
                            barrier.wait();
                            let mut b = k as u32;
                            while b < n_blocks {
                                comp.add_block(b);
                                b += WRITERS as u32;
                            }
                            // remove this writer's blocks again (neighbouring blocks share bitfield bytes with
                            // the other writers' blocks), then add them back
                            let mut b = k as u32;
                            while b < n_blocks {
                                comp.remove_block(b);
                                b += WRITERS as u32;
                            }
                            let mut b = k as u32;
                            while b < n_blocks {
                                comp.add_block(b);
                                b += WRITERS as u32;
                            }
                        })
                    })
                    .collect();
                let readers: Vec<_> = (0..2)
                    .map(|_| {
                        let (barrier, stop) = (&barrier, &stop);
                        s.spawn(move || {
                            barrier.wait();
                            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                                {
                                    // every block has the full block size, so under one lock the two agree
                                    let st = comp.state();
                                    assert_eq!(st.blocks_.count() as u64 * block_size, st.size_now_, "torn blocks_/size_now_");
                                }
                                assert!(comp.has_total() <= total);
                                let _ = comp.has_valid();
                                let _ = comp.blocks().count();
                            }
                        })
                    })
                    .collect();
                for w in writers {
                    w.join().unwrap();
                }
                stop.store(true, std::sync::atomic::Ordering::Relaxed);
                for r in readers {
                    r.join().unwrap();
                }
            });
            // final state
            assert_eq!(comp.blocks().count() as u32, n_blocks, "lost bitfield updates");
            assert_eq!(comp.has_total(), total, "lost size_now_ updates");
            assert_eq!(comp.count_has_bytes_in_span(tr_byte_span_t { begin: 0, end: total }), comp.has_total());
        }
    }

    // set_has_all / set_blocks / remove_piece against a reader, and the lazy-cache epoch rule.
    #[test]
    fn concurrent_bulk_mutators_and_stale_cache_store() {
        let block_size = tr_block_info::BlockSize as u64;
        let total = block_size * 512;
        let block_info = tr_block_info::new__2(total, (block_size * 64) as u32);
        let comp = tr_completion::new(Box::new(|_| true), &block_info as *const tr_block_info);
        let comp = &comp;
        let stop = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|s| {
            let reader = s.spawn(|| {
                let mut tab = [0f32; 8];
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    {
                        let st = comp.state();
                        assert_eq!(st.blocks_.count() as u64 * block_size, st.size_now_, "torn blocks_/size_now_");
                    }
                    let _ = comp.size_when_done();
                    let _ = comp.status();
                    comp.amount_done(tab.as_mut_ptr(), 8);
                }
            });
            for i in 0..2000u32 {
                match i % 3 {
                    0 => comp.set_has_all(),
                    1 => comp.remove_piece(i % 8),
                    _ => {
                        let mut bf = tr_bitfield::new(512);
                        bf.set_has_none();
                        comp.set_blocks(bf);
                    }
                }
            }
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
            reader.join().unwrap();
        });
        // a lazy value computed before a mutation must not be cached after it
        comp.set_blocks({
            let mut bf = tr_bitfield::new(512);
            bf.set_has_none();
            bf
        });
        let epoch = comp.epoch();
        comp.add_block(0);
        comp.cache_store_if_unchanged(&comp.has_valid_, epoch, 12345);
        assert_eq!(comp.has_valid_.get(), None);
        assert_eq!(comp.has_valid(), 0);
    }
}
