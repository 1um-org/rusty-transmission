use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/file-piece-map.h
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
//| #include <algorithm> // for std::binary_search()
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // for uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // for size_t
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/tr-macros.h" // TR_CONSTEXPR20
use crate::tr_macros::*;
//|
//| struct tr_block_info;
// [no-equivalent: forward declaration]
//| struct tr_torrent_metainfo;
// [no-equivalent: forward declaration]
//|
//| class tr_file_piece_map
//| {
//| public:
// [no-equivalent: access specifier]
//|     template<typename T>
//|     struct index_span_t
//|     {
//|         T begin;
// [no-equivalent: field; see struct tr_file_piece_map__index_span_t below]
//|         T end;
// [no-equivalent: field; see struct tr_file_piece_map__index_span_t below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_file_piece_map__index_span_t<T> {
    pub begin: T,
    pub end: T,
}
impl<T: Default> tr_file_piece_map__index_span_t<T> {
    pub fn new() -> Self {
        Self { begin: T::default(), end: T::default() }
    }
}
impl<T: Default> Default for tr_file_piece_map__index_span_t<T> {
    fn default() -> Self {
        Self::new()
    }
}
//|     using file_span_t = index_span_t<tr_file_index_t>;
pub type tr_file_piece_map__file_span_t = tr_file_piece_map__index_span_t<tr_file_index_t>;
//|     using piece_span_t = index_span_t<tr_piece_index_t>;
pub type tr_file_piece_map__piece_span_t = tr_file_piece_map__index_span_t<tr_piece_index_t>;
//|
//|     template<typename T>
//|     struct offset_t
//|     {
//|         T index;
// [no-equivalent: field; see struct tr_file_piece_map__offset_t below]
//|         uint64_t offset;
// [no-equivalent: field; see struct tr_file_piece_map__offset_t below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_file_piece_map__offset_t<T> {
    pub index: T,
    pub offset: u64,
}
//|
//|     using file_offset_t = offset_t<tr_file_index_t>;
pub type tr_file_piece_map__file_offset_t = tr_file_piece_map__offset_t<tr_file_index_t>;
//|     explicit tr_file_piece_map(tr_torrent_metainfo const& tm);
// [no-equivalent: declaration; definition in source section]
//|     tr_file_piece_map(tr_block_info const& block_info, uint64_t const* file_sizes, size_t n_files);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] TR_CONSTEXPR20 piece_span_t piece_span_for_file(tr_file_index_t const file) const noexcept
//|     {
impl tr_file_piece_map {
pub fn piece_span_for_file(&self, file: tr_file_index_t) -> tr_file_piece_map__piece_span_t {
//|         return file_pieces_[file];
return self.file_pieces_[file];
//|     }
} }
//|
//|     [[nodiscard]] file_span_t file_span_for_piece(tr_piece_index_t piece) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] file_offset_t file_offset(uint64_t offset) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] TR_CONSTEXPR20 size_t file_count() const
//|     {
impl tr_file_piece_map {
pub fn file_count(&self) -> usize {
//|         return std::size(file_pieces_);
return self.file_pieces_.len();
//|     }
} }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto byte_span_for_file(tr_file_index_t const file) const
//|     {
impl tr_file_piece_map {
pub fn byte_span_for_file(&self, file: tr_file_index_t) -> tr_byte_span_t {
//|         auto const& span = file_bytes_[file];
let span = &self.file_bytes_[file];
//|         return tr_byte_span_t{ span.begin, span.end };
return tr_byte_span_t { begin: span.begin, end: span.end };
//|     }
} }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool is_edge_piece(tr_piece_index_t const piece) const
//|     {
impl tr_file_piece_map {
pub fn is_edge_piece(&self, piece: tr_piece_index_t) -> bool {
//|         return std::binary_search(std::begin(edge_pieces_), std::end(edge_pieces_), piece);
let idx: usize = self.edge_pieces_.partition_point(|e| *e < piece);
return idx < self.edge_pieces_.len() && self.edge_pieces_[idx] == piece;
//|     }
} }
//|
//| private:
// [no-equivalent: access specifier]
//|     using byte_span_t = index_span_t<uint64_t>;
pub type tr_file_piece_map__byte_span_t = tr_file_piece_map__index_span_t<u64>;
//|
//|     void reset(tr_torrent_metainfo const& tm);
// [no-equivalent: declaration; definition in source section]
//|     void reset(tr_block_info const& block_info, uint64_t const* file_sizes, size_t n_files);
// [no-equivalent: declaration; definition in source section]
//|
//|     std::vector<byte_span_t> file_bytes_;
// [no-equivalent: field; see struct tr_file_piece_map below]
//|     std::vector<piece_span_t> file_pieces_;
// [no-equivalent: field; see struct tr_file_piece_map below]
//|     std::vector<tr_piece_index_t> edge_pieces_;
// [no-equivalent: field; see struct tr_file_piece_map below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_file_piece_map {
    file_bytes_: Vec<tr_file_piece_map__byte_span_t>,
    file_pieces_: Vec<tr_file_piece_map__piece_span_t>,
    edge_pieces_: Vec<tr_piece_index_t>,
}
//|
//| class tr_file_priorities
//| {
//| public:
// [no-equivalent: access specifier]
//|     TR_CONSTEXPR20 explicit tr_file_priorities(tr_file_piece_map const* fpm) noexcept
//|         : fpm_{ fpm }
//|     {
impl tr_file_priorities {
// [deviation: file_piece_map.004] the piece map is not stored (BUG-11b): every method that needs it takes `&tr_file_piece_map`.
pub fn new(_fpm: &tr_file_piece_map) -> Self {
let mut this = Self { priorities_: Vec::new() };
//|     }
this } }
//|
//|     // returns true if any file's priority changed.
//|     [[nodiscard]] bool set(tr_file_index_t file, tr_priority_t priority);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] bool set(tr_file_index_t const* files, size_t n, tr_priority_t priority);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] tr_priority_t file_priority(tr_file_index_t file) const;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] tr_priority_t piece_priority(tr_piece_index_t piece) const;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_file_piece_map const* fpm_;
// [no-equivalent: field; see struct tr_file_priorities below]
//|     std::vector<tr_priority_t> priorities_;
// [no-equivalent: field; see struct tr_file_priorities below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_file_priorities {
    priorities_: Vec<tr_priority_t>,
}
//|
//| class tr_files_wanted
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_files_wanted(tr_file_piece_map const* fpm);
// [no-equivalent: declaration; definition in source section]
//|
//|     void set(tr_file_index_t file, bool wanted);
// [no-equivalent: declaration; definition in source section]
//|     void set(tr_file_index_t const* files, size_t n, bool wanted);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool file_wanted(tr_file_index_t file) const
//|     {
impl tr_files_wanted {
pub fn file_wanted(&self, file: tr_file_index_t) -> bool {
//|         return wanted_.test(file);
return self.wanted_.test(file);
//|     }
} }
//|
//|     [[nodiscard]] bool piece_wanted(tr_piece_index_t piece) const;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_file_piece_map const* fpm_;
// [no-equivalent: field; see struct tr_files_wanted below]
//|     tr_bitfield wanted_;
// [no-equivalent: field; see struct tr_files_wanted below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_files_wanted {
    wanted_: tr_bitfield,
}

//@ upstream: libtransmission/file-piece-map.cc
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
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::exchange()
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/set.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/file-piece-map.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/torrent-metainfo.h"
use crate::torrent_metainfo::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//|
//| tr_file_piece_map::tr_file_piece_map(tr_torrent_metainfo const& tm)
//| {
impl tr_file_piece_map {
pub fn new(tm: &tr_torrent_metainfo) -> Self {
let mut this = Self { file_bytes_: Vec::new(), file_pieces_: Vec::new(), edge_pieces_: Vec::new() };
//|     reset(tm);
this.reset(tm);
//| }
this } }
//|
//| tr_file_piece_map::tr_file_piece_map(tr_block_info const& block_info, uint64_t const* const file_sizes, size_t const n_files)
//| {
impl tr_file_piece_map {
// [deviation: file_piece_map.002]
pub fn new__2(block_info: &tr_block_info, file_sizes: &[u64]) -> Self {
let mut this = Self { file_bytes_: Vec::new(), file_pieces_: Vec::new(), edge_pieces_: Vec::new() };
//|     reset(block_info, file_sizes, n_files);
this.reset__2(block_info, file_sizes);
//| }
this } }
//|
//| void tr_file_piece_map::reset(tr_block_info const& block_info, uint64_t const* const file_sizes, size_t const n_files)
//| {
impl tr_file_piece_map {
// [deviation: file_piece_map.002]
fn reset__2(&mut self, block_info: &tr_block_info, file_sizes: &[u64]) {
let n_files: usize = file_sizes.len();
//|     file_bytes_.resize(n_files);
self.file_bytes_.resize(n_files, Default::default());
//|     file_bytes_.shrink_to_fit();
self.file_bytes_.shrink_to_fit();
//|
//|     file_pieces_.resize(n_files);
self.file_pieces_.resize(n_files, Default::default());
//|     file_pieces_.shrink_to_fit();
self.file_pieces_.shrink_to_fit();
//|
//|     auto edge_pieces = small::set<tr_piece_index_t, 1024U>{};
// [deviation: file_piece_map.001]
let mut edge_pieces: std::collections::BTreeSet<tr_piece_index_t> = std::collections::BTreeSet::new();
//|     edge_pieces.reserve(n_files * 2U);
// [no-equivalent: BTreeSet has no capacity]
//|
//|     uint64_t offset = 0U;
let mut offset: u64 = 0;
//|     for (tr_file_index_t i = 0U; i < n_files; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; while i < n_files {
//|         auto const file_size = file_sizes[i];
let file_size: u64 = file_sizes[i];
//|
//|         auto const begin_byte = offset;
let begin_byte = offset;
//|         auto end_byte = tr_byte_index_t{};
let mut end_byte: tr_byte_index_t = 0;
//|
//|         // N.B. If the last file in the torrent is 0 bytes, and the torrent size is a multiple of piece size,
//|         // then the computed piece index will be past-the-end. We handle this with std::min.
//|         auto const begin_piece = std::min(block_info.byte_loc(begin_byte).piece, block_info.piece_count() - 1U);
let begin_piece: tr_piece_index_t = std::cmp::min(block_info.byte_loc(begin_byte).piece, block_info.piece_count().wrapping_sub(1));
//|         auto end_piece = tr_piece_index_t{};
let mut end_piece: tr_piece_index_t = 0;
//|
//|         edge_pieces.insert(begin_piece);
edge_pieces.insert(begin_piece);
//|
//|         if (file_size != 0U)
//|         {
if file_size != 0 {
//|             end_byte = begin_byte + file_size;
end_byte = begin_byte.wrapping_add(file_size);
//|             auto const final_byte = end_byte - 1U;
let final_byte = end_byte.wrapping_sub(1);
//|             auto const final_piece = block_info.byte_loc(final_byte).piece;
let final_piece = block_info.byte_loc(final_byte).piece;
//|             end_piece = final_piece + 1U;
end_piece = final_piece.wrapping_add(1);
//|
//|             edge_pieces.insert(final_piece);
edge_pieces.insert(final_piece);
//|         }
}
//|         else
//|         {
else {
//|             end_byte = begin_byte;
end_byte = begin_byte;
//|             end_piece = begin_piece + 1U;
end_piece = begin_piece.wrapping_add(1);
//|         }
}
//|         file_bytes_[i] = byte_span_t{ begin_byte, end_byte };
self.file_bytes_[i] = tr_file_piece_map__byte_span_t { begin: begin_byte, end: end_byte };
//|         file_pieces_[i] = piece_span_t{ begin_piece, end_piece };
self.file_pieces_[i] = tr_file_piece_map__piece_span_t { begin: begin_piece, end: end_piece };
//|         offset += file_size;
offset = offset.wrapping_add(file_size);
//|     }
i = i.wrapping_add(1); } }
//|
//|     edge_pieces_.assign(std::begin(edge_pieces), std::end(edge_pieces));
// [gap: vector assign from set range]
self.edge_pieces_ = edge_pieces.iter().copied().collect();
//| }
} }
//|
//| void tr_file_piece_map::reset(tr_torrent_metainfo const& tm)
//| {
impl tr_file_piece_map {
fn reset(&mut self, tm: &tr_torrent_metainfo) {
//|     auto const n = tm.file_count();
let n: usize = tm.file_count();
//|     auto file_sizes = std::vector<uint64_t>(n);
let mut file_sizes: Vec<u64> = vec![0; n];
//|     for (tr_file_index_t i = 0U; i < n; ++i)
//|     {
{ let mut i: tr_file_index_t = 0; while i < n {
//|         file_sizes[i] = tm.file_size(i);
file_sizes[i] = tm.file_size(i);
//|     }
i = i.wrapping_add(1); } }
//|     reset({ tm.total_size(), tm.piece_size() }, std::data(file_sizes), std::size(file_sizes));
self.reset__2(&tr_block_info::new__2(tm.total_size(), tm.piece_size()), &file_sizes);
//| }
} }
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
//| template<typename T>
//| struct CompareToSpan
//| {
//|     using span_t = tr_file_piece_map::index_span_t<T>;
type CompareToSpan__span_t<T> = tr_file_piece_map__index_span_t<T>;
//|
//|     [[nodiscard]] constexpr int compare(T item, span_t span) const // <=>
//|     {
impl<T: PartialOrd> CompareToSpan<T> {
fn compare(&self, item: T, span: CompareToSpan__span_t<T>) -> i32 {
//|         if (item < span.begin)
//|         {
if item < span.begin {
//|             return -1;
return -1;
//|         }
}
//|
//|         if (item >= span.end)
//|         {
if item >= span.end {
//|             return 1;
return 1;
//|         }
}
//|
//|         return 0;
return 0;
//|     }
} }
//|
//|     [[nodiscard]] constexpr bool operator()(T const item, span_t const span) const // <
//|     {
impl<T: PartialOrd> CompareToSpan<T> {
fn operator_call(&self, item: T, span: CompareToSpan__span_t<T>) -> bool {
//|         return compare(item, span) < 0;
return self.compare(item, span) < 0;
//|     }
} }
//|
//|     [[nodiscard]] constexpr int compare(span_t const span, T const item) const // <=>
//|     {
impl<T: PartialOrd> CompareToSpan<T> {
fn compare__2(&self, span: CompareToSpan__span_t<T>, item: T) -> i32 {
//|         return -compare(item, span);
return -self.compare(item, span);
//|     }
} }
//|
//|     [[nodiscard]] constexpr bool operator()(span_t const span, T const item) const // <
//|     {
impl<T: PartialOrd> CompareToSpan<T> {
fn operator_call__2(&self, span: CompareToSpan__span_t<T>, item: T) -> bool {
//|         return compare(span, item) < 0;
return self.compare__2(span, item) < 0;
//|     }
} }
//| };
#[derive(Clone, Copy, Debug)]
struct CompareToSpan<T> {
    _phantom: std::marker::PhantomData<T>,
}
impl<T> CompareToSpan<T> {
    pub const fn new() -> Self {
        Self { _phantom: std::marker::PhantomData }
    }
}
impl<T> Default for CompareToSpan<T> {
    fn default() -> Self {
        Self::new()
    }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_file_piece_map::file_span_t tr_file_piece_map::file_span_for_piece(tr_piece_index_t const piece) const
//| {
impl tr_file_piece_map {
pub fn file_span_for_piece(&self, piece: tr_piece_index_t) -> tr_file_piece_map__file_span_t {
//|     static constexpr auto Compare = CompareToSpan<tr_piece_index_t>{};
const Compare: CompareToSpan<tr_piece_index_t> = CompareToSpan::new();
//|     auto const begin = std::begin(file_pieces_);
let begin: usize = 0;
//|     auto const [equal_begin, equal_end] = std::equal_range(begin, std::end(file_pieces_), piece, Compare);
let equal_begin: usize = self.file_pieces_.partition_point(|e| Compare.operator_call__2(*e, piece));
let equal_end: usize = self.file_pieces_.partition_point(|e| !Compare.operator_call(piece, *e));
//|     return { static_cast<tr_file_index_t>(equal_begin - begin), static_cast<tr_file_index_t>(equal_end - begin) };
return tr_file_piece_map__file_span_t { begin: equal_begin.wrapping_sub(begin) as tr_file_index_t, end: equal_end.wrapping_sub(begin) as tr_file_index_t };
//| }
} }
//|
//| tr_file_piece_map::file_offset_t tr_file_piece_map::file_offset(uint64_t const offset) const
//| {
impl tr_file_piece_map {
pub fn file_offset(&self, offset: u64) -> tr_file_piece_map__file_offset_t {
//|     static constexpr auto Compare = CompareToSpan<uint64_t>{};
const Compare: CompareToSpan<u64> = CompareToSpan::new();
//|     auto const begin = std::begin(file_bytes_);
let begin: usize = 0;
//|     auto const it = std::lower_bound(begin, std::end(file_bytes_), offset, Compare);
let it: usize = self.file_bytes_.partition_point(|e| Compare.operator_call__2(*e, offset));
//|     tr_file_index_t const file_index = std::distance(begin, it);
// [upstream-bug: UB-file_piece_map-001]
// [deviation: file_piece_map.003] offset at or past the total size maps to the last file (offset beyond its end) instead of reading past end()
let it_clamped: usize = if it >= self.file_bytes_.len() { self.file_bytes_.len().saturating_sub(1) } else { it };
let file_index: tr_file_index_t = ((it_clamped as isize) - (begin as isize)) as tr_file_index_t;
//|     auto const file_offset = offset - it->begin;
let file_offset: u64 = offset.wrapping_sub(self.file_bytes_.get(it_clamped).map_or(0, |e| e.begin));
//|     return file_offset_t{ file_index, file_offset };
return tr_file_piece_map__file_offset_t { index: file_index, offset: file_offset };
//| }
} }
//|
//| // ---
//|
//| bool tr_file_priorities::set(tr_file_index_t const file, tr_priority_t const new_priority)
//| {
impl tr_file_priorities {
pub fn set(&mut self, fpm: &tr_file_piece_map, file: tr_file_index_t, new_priority: tr_priority_t) -> bool {
//|     if (file >= fpm_->file_count())
//|     {
if file >= fpm.file_count() {
//|         return false;
return false;
//|     }
}
//|
//|     if (std::empty(priorities_))
//|     {
if self.priorities_.is_empty() {
//|         if (new_priority == TR_PRI_NORMAL)
//|         {
if new_priority == TR_PRI_NORMAL {
//|             return false;
return false;
//|         }
}
//|
//|         priorities_.assign(fpm_->file_count(), TR_PRI_NORMAL);
self.priorities_.clear();
self.priorities_.resize(fpm.file_count(), TR_PRI_NORMAL);
//|         priorities_.shrink_to_fit();
self.priorities_.shrink_to_fit();
//|     }
}
//|
//|     return std::exchange(priorities_[file], new_priority) != new_priority;
return std::mem::replace(&mut self.priorities_[file], new_priority) != new_priority;
//| }
} }
//|
//| bool tr_file_priorities::set(tr_file_index_t const* const files, size_t const n, tr_priority_t const new_priority)
//| {
impl tr_file_priorities {
pub fn set__2(&mut self, fpm: &tr_file_piece_map, files: &[tr_file_index_t], new_priority: tr_priority_t) -> bool {
//|     if (std::any_of(files, files + n, [n_files = fpm_->file_count()](tr_file_index_t file) { return file >= n_files; }))
//|     {
let n_files: usize = fpm.file_count();
let n: usize = files.len();
let files_sl: &[tr_file_index_t] = files;
if files_sl.iter().any(move |file| *file >= n_files) {
//|         return false;
return false;
//|     }
}
//|
//|     auto ret = false;
let mut ret = false;
//|     for (size_t i = 0U; i < n; ++i)
//|     {
{ let mut i: usize = 0; while i < n {
//|         ret |= set(files[i], new_priority);
ret |= self.set(fpm, files_sl[i], new_priority);
//|     }
i = i.wrapping_add(1); } }
//|     return ret;
return ret;
//| }
} }
//|
//| tr_priority_t tr_file_priorities::file_priority(tr_file_index_t const file) const
//| {
impl tr_file_priorities {
pub fn file_priority(&self, file: tr_file_index_t) -> tr_priority_t {
//|     if (file >= priorities_.size())
//|     {
if file >= self.priorities_.len() {
//|         return TR_PRI_NORMAL;
return TR_PRI_NORMAL;
//|     }
}
//|
//|     return priorities_[file];
return self.priorities_[file];
//| }
} }
//|
//| tr_priority_t tr_file_priorities::piece_priority(tr_piece_index_t const piece) const
//| {
impl tr_file_priorities {
pub fn piece_priority(&self, fpm: &tr_file_piece_map, piece: tr_piece_index_t) -> tr_priority_t {
//|     // increase priority if a file begins or ends in this piece
//|     // because that makes life easier for code/users using at incomplete files.
//|     // Xrefs: f2daeb242, https://forum.transmissionbt.com/viewtopic.php?t=10473
//|     if (fpm_->is_edge_piece(piece))
//|     {
if fpm.is_edge_piece(piece) {
//|         return TR_PRI_HIGH;
return TR_PRI_HIGH;
//|     }
}
//|
//|     // check the priorities of the files that touch this piece
//|     if (auto const [begin_file, end_file] = fpm_->file_span_for_piece(piece); end_file <= std::size(priorities_))
//|     {
{ let tr_file_piece_map__file_span_t { begin: begin_file, end: end_file } = fpm.file_span_for_piece(piece);
if end_file <= self.priorities_.len() {
//|         auto const begin = std::begin(priorities_) + begin_file;
let begin = begin_file;
//|         auto const end = std::begin(priorities_) + end_file;
let end = end_file;
//|         if (auto const it = std::max_element(begin, end); it != end)
//|         {
{ let it: Option<usize> = {
    let mut best: usize = begin;
    let mut i: usize = begin;
    while i < end {
        if self.priorities_[i] > self.priorities_[best] { best = i; }
        i = i.wrapping_add(1);
    }
    if begin < end { Some(best) } else { None }
};
if it.is_some() {
//|             return *it;
return self.priorities_[it.unwrap()];
//|         }
} }
//|     }
} }
//|
//|     return TR_PRI_NORMAL;
return TR_PRI_NORMAL;
//| }
} }
//|
//| // ---
//|
//| tr_files_wanted::tr_files_wanted(tr_file_piece_map const* const fpm)
//|     : fpm_{ fpm }
//|     , wanted_{ fpm->file_count() }
//| {
impl tr_files_wanted {
// [deviation: file_piece_map.004] the piece map is only read for its file count; it is not stored (BUG-11b).
pub fn new(fpm: &tr_file_piece_map) -> Self {
let mut this = Self { wanted_: tr_bitfield::new(fpm.file_count()) };
//|     wanted_.set_has_all(); // by default we want all files
this.wanted_.set_has_all();
//| }
this } }
//|
//| void tr_files_wanted::set(tr_file_index_t const file, bool const wanted)
//| {
impl tr_files_wanted {
pub fn set(&mut self, file: tr_file_index_t, wanted: bool) {
//|     wanted_.set(file, wanted);
self.wanted_.set(file, wanted);
//| }
} }
//|
//| void tr_files_wanted::set(tr_file_index_t const* const files, size_t const n_files, bool const wanted)
//| {
impl tr_files_wanted {
pub fn set__2(&mut self, files: &[tr_file_index_t], wanted: bool) {
let n_files: usize = files.len();
let files_sl: &[tr_file_index_t] = files;
//|     for (size_t idx = 0U; idx < n_files; ++idx)
//|     {
{ let mut idx: usize = 0; while idx < n_files {
//|         set(files[idx], wanted);
self.set(files_sl[idx], wanted);
//|     }
idx = idx.wrapping_add(1); } }
//| }
} }
//|
//| bool tr_files_wanted::piece_wanted(tr_piece_index_t const piece) const
//| {
impl tr_files_wanted {
pub fn piece_wanted(&self, fpm: &tr_file_piece_map, piece: tr_piece_index_t) -> bool {
//|     if (wanted_.has_all())
//|     {
if self.wanted_.has_all() {
//|         return true;
return true;
//|     }
}
//|
//|     auto const [begin, end] = fpm_->file_span_for_piece(piece);
let tr_file_piece_map__file_span_t { begin, end } = fpm.file_span_for_piece(piece);
//|     return wanted_.count(begin, end) != 0U;
return self.wanted_.count__2(begin, end) != 0;
//| }
} }

/// BUG-55c (A07-B9): the `set__2` methods take a slice, so a raw pointer plus a count cannot be passed.
///
/// ```compile_fail,E0308
/// use libtransmission::{file_piece_map::*, transmission::*};
/// fn f(w: &mut tr_files_wanted, files: *const tr_file_index_t) {
///     w.set__2(files, 1, true);
/// }
/// ```
///
/// ```compile_fail,E0308
/// use libtransmission::{file_piece_map::*, transmission::*};
/// fn f(p: &mut tr_file_priorities, fpm: &tr_file_piece_map, files: *const tr_file_index_t) {
///     p.set__2(fpm, files, 1, TR_PRI_NORMAL);
/// }
/// ```
///
/// The slice form compiles:
///
/// ```
/// use libtransmission::{file_piece_map::*, transmission::*};
/// fn f(w: &mut tr_files_wanted, p: &mut tr_file_priorities, fpm: &tr_file_piece_map, files: &[tr_file_index_t]) {
///     w.set__2(files, true);
///     let _ = p.set__2(fpm, files, TR_PRI_NORMAL);
/// }
/// ```
#[allow(dead_code)]
const BUG55C_FILE_PIECE_MAP_API_DOC: () = ();
