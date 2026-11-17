use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/block-info.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdint> // uint32_t, uint64_t
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| struct tr_block_info
//| {
//| public:
// [no-equivalent: access specifier]
//|     static auto constexpr BlockSize = uint32_t{ 1024U * 16U };
impl tr_block_info {
    pub const BlockSize: u32 = 1024 * 16;
}
//|
//|     tr_block_info() noexcept = default;
impl tr_block_info {
    pub fn new() -> Self {
        Self { total_size_: 0, n_blocks_: 0, n_pieces_: 0, final_block_size_: 0, piece_size_: 0, final_piece_size_: 0 }
    }
}
impl Default for tr_block_info {
    fn default() -> Self { Self::new() }
}
//|
//|     tr_block_info(uint64_t const total_size_in, uint32_t const piece_size_in) noexcept
//|     {
impl tr_block_info {
    pub fn new__2(total_size_in: u64, piece_size_in: u32) -> Self {
        let mut this = Self { total_size_: 0, n_blocks_: 0, n_pieces_: 0, final_block_size_: 0, piece_size_: 0, final_piece_size_: 0 };
//|         init_sizes(total_size_in, piece_size_in);
        this.init_sizes(total_size_in, piece_size_in);
//|     }
        this
    }
}
//|
//|     [[nodiscard]] constexpr auto block_count() const noexcept
//|     {
impl tr_block_info {
    pub fn block_count(&self) -> u32 {
//|         return n_blocks_;
        return self.n_blocks_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto block_size(tr_block_index_t const block) const noexcept
//|     {
impl tr_block_info {
    pub fn block_size(&self, block: tr_block_index_t) -> u32 {
//|         return block + 1U == n_blocks_ ? final_block_size_ : BlockSize;
        return if block.wrapping_add(1) == self.n_blocks_ { self.final_block_size_ } else { tr_block_info::BlockSize };
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto piece_count() const noexcept
//|     {
impl tr_block_info {
    pub fn piece_count(&self) -> u32 {
//|         return n_pieces_;
        return self.n_pieces_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto piece_size() const noexcept
//|     {
impl tr_block_info {
    pub fn piece_size(&self) -> u32 {
//|         return piece_size_;
        return self.piece_size_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto piece_size(tr_piece_index_t const piece) const noexcept
//|     {
impl tr_block_info {
    pub fn piece_size__2(&self, piece: tr_piece_index_t) -> u32 {
//|         return piece + 1U == n_pieces_ ? final_piece_size_ : piece_size();
        return if piece.wrapping_add(1) == self.n_pieces_ { self.final_piece_size_ } else { self.piece_size() };
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto total_size() const noexcept
//|     {
impl tr_block_info {
    pub fn total_size(&self) -> u64 {
//|         return total_size_;
        return self.total_size_;
//|     }
    }
}
//|
//|     struct Location
//|     {
//|         [[nodiscard]] constexpr bool operator==(Location const& that) const noexcept
//|         {
impl tr_block_info__Location {
    pub fn operator_eq(&self, that: &tr_block_info__Location) -> bool {
//|             return this->byte == that.byte;
            return self.byte == that.byte;
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr bool operator<(Location const& that) const noexcept
//|         {
impl tr_block_info__Location {
    pub fn operator_lt(&self, that: &tr_block_info__Location) -> bool {
//|             return this->byte < that.byte;
            return self.byte < that.byte;
//|         }
    }
}
//|
//|         uint64_t byte = {};
// [no-equivalent: field; see struct tr_block_info__Location below]
//|
//|         tr_piece_index_t piece = {};
// [no-equivalent: field; see struct tr_block_info__Location below]
//|         uint32_t piece_offset = {};
// [no-equivalent: field; see struct tr_block_info__Location below]
//|
//|         tr_block_index_t block = {};
// [no-equivalent: field; see struct tr_block_info__Location below]
//|         uint32_t block_offset = {};
// [no-equivalent: field; see struct tr_block_info__Location below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_block_info__Location {
    pub byte: u64,
    pub piece: tr_piece_index_t,
    pub piece_offset: u32,
    pub block: tr_block_index_t,
    pub block_offset: u32,
}
impl tr_block_info__Location {
    pub fn new() -> Self {
        Self { byte: 0, piece: 0, piece_offset: 0, block: 0, block_offset: 0 }
    }
}
impl Default for tr_block_info__Location {
    fn default() -> Self { Self::new() }
}
// Glue (RULEBOOK R4.21, "operator_eq gives impl PartialEq; operator_lt gives impl PartialOrd").
impl PartialEq for tr_block_info__Location {
    fn eq(&self, that: &Self) -> bool {
        self.operator_eq(that)
    }
}
impl Eq for tr_block_info__Location {}
impl PartialOrd for tr_block_info__Location {
    fn partial_cmp(&self, that: &Self) -> Option<std::cmp::Ordering> {
        if self.operator_lt(that) {
            Some(std::cmp::Ordering::Less)
        } else if that.operator_lt(self) {
            Some(std::cmp::Ordering::Greater)
        } else {
            Some(std::cmp::Ordering::Equal)
        }
    }
}
//|
//|     // Location of the torrent's nth byte
//|     [[nodiscard]] constexpr auto byte_loc(uint64_t const byte_idx) const noexcept
//|     {
impl tr_block_info {
    pub fn byte_loc(&self, byte_idx: u64) -> tr_block_info__Location {
//|         auto loc = Location{};
        let mut loc = tr_block_info__Location::new();
//|
//|         if (is_initialized())
//|         {
        if self.is_initialized() {
//|             loc.byte = byte_idx;
            loc.byte = byte_idx;
//|
//|             loc.block = static_cast<tr_block_index_t>(byte_idx / BlockSize);
            loc.block = (byte_idx / (tr_block_info::BlockSize as u64)) as tr_block_index_t;
//|             loc.piece = static_cast<tr_piece_index_t>(byte_idx / piece_size());
            loc.piece = (byte_idx / (self.piece_size() as u64)) as tr_piece_index_t;
//|
//|             loc.block_offset = static_cast<uint32_t>(loc.byte - (uint64_t{ loc.block } * BlockSize));
            loc.block_offset = (loc.byte.wrapping_sub((loc.block as u64).wrapping_mul(tr_block_info::BlockSize as u64))) as u32;
//|             loc.piece_offset = static_cast<uint32_t>(loc.byte - (uint64_t{ loc.piece } * piece_size()));
            loc.piece_offset = (loc.byte.wrapping_sub((loc.piece as u64).wrapping_mul(self.piece_size() as u64))) as u32;
//|         }
        }
//|
//|         return loc;
        return loc;
//|     }
    }
}
//|
//|     // Location of the first byte in `block`.
//|     [[nodiscard]] constexpr auto block_loc(tr_block_index_t const block) const noexcept
//|     {
impl tr_block_info {
    pub fn block_loc(&self, block: tr_block_index_t) -> tr_block_info__Location {
//|         return byte_loc(uint64_t{ block } * BlockSize);
        return self.byte_loc((block as u64).wrapping_mul(tr_block_info::BlockSize as u64));
//|     }
    }
}
//|
//|     // Location of the last byte in `block`.
//|     [[nodiscard]] constexpr auto block_last_loc(tr_block_index_t const block) const noexcept
//|     {
impl tr_block_info {
    pub fn block_last_loc(&self, block: tr_block_index_t) -> tr_block_info__Location {
//|         return byte_loc((uint64_t{ block } * BlockSize) + block_size(block) - 1U);
        return self.byte_loc((block as u64).wrapping_mul(tr_block_info::BlockSize as u64).wrapping_add(self.block_size(block) as u64).wrapping_sub(1));
//|     }
    }
}
//|
//|     // Location of the first byte (+ optional offset and length) in `piece`
//|     [[nodiscard]] constexpr auto piece_loc(tr_piece_index_t piece, uint32_t offset = {}, uint32_t length = {}) const noexcept
//|     {
impl tr_block_info {
    pub fn piece_loc(&self, piece: tr_piece_index_t, offset: u32, length: u32) -> tr_block_info__Location {
//|         return byte_loc((uint64_t{ piece } * piece_size()) + offset + length);
        return self.byte_loc((piece as u64).wrapping_mul(self.piece_size() as u64).wrapping_add(offset as u64).wrapping_add(length as u64));
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_block_span_t block_span_for_piece(tr_piece_index_t const piece) const noexcept
//|     {
impl tr_block_info {
    pub fn block_span_for_piece(&self, piece: tr_piece_index_t) -> tr_block_span_t {
//|         if (!is_initialized())
//|         {
        if !self.is_initialized() {
//|             return { 0U, 0U };
            return tr_block_span_t { begin: 0, end: 0 };
//|         }
        }
//|
//|         return { piece_loc(piece).block, piece_last_loc(piece).block + 1U };
        return tr_block_span_t { begin: self.piece_loc(piece, 0, 0).block, end: self.piece_last_loc(piece).block.wrapping_add(1) };
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_byte_span_t byte_span_for_piece(tr_piece_index_t const piece) const noexcept
//|     {
impl tr_block_info {
    pub fn byte_span_for_piece(&self, piece: tr_piece_index_t) -> tr_byte_span_t {
//|         if (!is_initialized())
//|         {
        if !self.is_initialized() {
//|             return { 0U, 0U };
            return tr_byte_span_t { begin: 0, end: 0 };
//|         }
        }
//|
//|         auto const offset = piece_loc(piece).byte;
        let offset = self.piece_loc(piece, 0, 0).byte;
//|         return { offset, offset + piece_size(piece) };
        return tr_byte_span_t { begin: offset, end: offset.wrapping_add(self.piece_size__2(piece) as u64) };
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     void init_sizes(uint64_t total_size_in, uint32_t piece_size_in) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // Location of the last byte in `piece`.
//|     [[nodiscard]] constexpr Location piece_last_loc(tr_piece_index_t const piece) const noexcept
//|     {
impl tr_block_info {
    fn piece_last_loc(&self, piece: tr_piece_index_t) -> tr_block_info__Location {
//|         return byte_loc((static_cast<uint64_t>(piece) * piece_size()) + piece_size(piece) - 1);
        return self.byte_loc((piece as u64).wrapping_mul(self.piece_size() as u64).wrapping_add(self.piece_size__2(piece) as u64).wrapping_sub(1));
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool is_initialized() const noexcept
//|     {
impl tr_block_info {
    fn is_initialized(&self) -> bool {
//|         return piece_size_ != 0U;
        return self.piece_size_ != 0;
//|     }
    }
}
//|
//|     uint64_t total_size_ = {};
// [no-equivalent: field; see struct tr_block_info below]
//|
//|     tr_block_index_t n_blocks_ = {};
// [no-equivalent: field; see struct tr_block_info below]
//|     tr_piece_index_t n_pieces_ = {};
// [no-equivalent: field; see struct tr_block_info below]
//|
//|     uint32_t final_block_size_ = {};
// [no-equivalent: field; see struct tr_block_info below]
//|
//|     uint32_t piece_size_ = {};
// [no-equivalent: field; see struct tr_block_info below]
//|     uint32_t final_piece_size_ = {};
// [no-equivalent: field; see struct tr_block_info below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_block_info {
    total_size_: u64,
    n_blocks_: tr_block_index_t,
    n_pieces_: tr_piece_index_t,
    final_block_size_: u32,
    piece_size_: u32,
    final_piece_size_: u32,
}
//@ upstream: libtransmission/block-info.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/block-info.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h" // TR_ASSERT
use crate::tr_assert::*;
//|
//| void tr_block_info::init_sizes(uint64_t const total_size_in, uint32_t const piece_size_in) noexcept
//| {
impl tr_block_info {
    fn init_sizes(&mut self, total_size_in: u64, piece_size_in: u32) {
//|     TR_ASSERT(piece_size_in == 0 || piece_size_in >= BlockSize);
        TR_ASSERT!(piece_size_in == 0 || piece_size_in >= tr_block_info::BlockSize);
//|     if (piece_size_in == 0)
//|     {
        if piece_size_in == 0 {
//|         *this = {};
            *self = tr_block_info::new();
//|         return;
            return;
//|     }
        }
//|
//|     total_size_ = total_size_in;
        self.total_size_ = total_size_in;
//|     piece_size_ = piece_size_in;
        self.piece_size_ = piece_size_in;
//|     n_pieces_ = static_cast<tr_piece_index_t>((total_size_ + piece_size_ - 1) / piece_size_);
        self.n_pieces_ = ((self.total_size_.wrapping_add(self.piece_size_ as u64).wrapping_sub(1)) / (self.piece_size_ as u64)) as tr_piece_index_t;
//|     n_blocks_ = static_cast<tr_block_index_t>((total_size_ + BlockSize - 1) / BlockSize);
        // [deviation: block_info.001] [p6-fix: A07-B3] saturate instead of truncating; the parser rejects counts above u32::MAX
        debug_assert!(self.total_size_.div_ceil(tr_block_info::BlockSize as u64) <= u64::from(u32::MAX));
        self.n_blocks_ = u32::try_from(self.total_size_.div_ceil(tr_block_info::BlockSize as u64)).unwrap_or(u32::MAX);
//|
//|     uint32_t remainder = total_size_ % piece_size_;
        let mut remainder: u32 = (self.total_size_ % (self.piece_size_ as u64)) as u32;
//|     final_piece_size_ = remainder != 0U ? remainder : piece_size_;
        self.final_piece_size_ = if remainder != 0 { remainder } else { self.piece_size_ };
//|
//|     remainder = total_size_ % BlockSize;
        remainder = (self.total_size_ % (tr_block_info::BlockSize as u64)) as u32;
//|     final_block_size_ = remainder != 0U ? remainder : BlockSize;
        self.final_block_size_ = if remainder != 0 { remainder } else { tr_block_info::BlockSize };
//| }
    }
}
