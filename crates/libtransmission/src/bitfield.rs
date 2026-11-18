use crate::*;
//@ upstream: libtransmission/bitfield.h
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
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C++ standard library]
//| #include <vector> // std::vector
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/tr-macros.h" // TR_CONSTEXPR20
use crate::tr_macros::*;
//|
//| /**
//|  * @brief Implementation of the BitTorrent spec's Bitfield array of bits.
//|  *
//|  * This is for tracking the pieces a peer has. Its functionality is like
//|  * a bitset or vector<bool> with some added use cases:
//|  *
//|  * - It needs to be able to read/write the left-to-right bitfield format
//|  *   specified in the bittorrent spec. This is what raw() and getRaw()
//|  *   are for.
//|  *
//|  * - "Have all" is a special case where we know the peer has all the
//|  *   pieces and don't need to check the bit array. This is useful since
//|  *   (a) it's very common (i.e. seeds) and saves memory and work of
//|  *   allocating a bit array and doing lookups, and (b) if we have a
//|  *   magnet link and haven't gotten the metainfo yet, we may not know
//|  *   how many pieces there are -- but we can still know "this peer has
//|  *   all of them".
//|  *
//|  * - "Have none" is another special case that has the same advantages
//|  *   and motivations as "Have all".
//|  */
//| class tr_bitfield
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_bitfield(size_t bit_count);
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_has_all() noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void set_has_none() noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // set one or more bits
//|     void set(size_t nth, bool value = true);
// [no-equivalent: declaration; definition in source section]
//|     void set_span(size_t begin, size_t end, bool value = true);
// [no-equivalent: declaration; definition in source section]
//|     void unset(size_t bit)
//|     {
impl tr_bitfield {
    pub fn unset(&mut self, bit: usize) {
//|         set(bit, false);
        self.set(bit, false);
//|     }
    }
}
//|     void unset_span(size_t begin, size_t end)
//|     {
impl tr_bitfield {
    pub fn unset_span(&mut self, begin: usize, end: usize) {
//|         set_span(begin, end, false);
        self.set_span(begin, end, false);
//|     }
    }
}
//|     void set_from_bools(bool const* flags, size_t n);
// [no-equivalent: declaration; definition in source section]
//|
//|     // "raw" here is in BEP0003 format: "The first byte of the bitfield
//|     // corresponds to indices 0 - 7 from high bit to low bit, respectively.
//|     // The next one 8-15, etc. Spare bits at the end are set to zero."
//|     void set_raw(uint8_t const* raw, size_t byte_count);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] std::vector<uint8_t> raw() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr bool has_all() const noexcept
//|     {
impl tr_bitfield {
    pub fn has_all(&self) -> bool {
//|         return have_all_hint_ || (bit_count_ > 0 && bit_count_ == true_count_);
        return self.have_all_hint_ || (self.bit_count_ > 0 && self.bit_count_ == self.true_count_);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool has_none() const noexcept
//|     {
impl tr_bitfield {
    pub fn has_none(&self) -> bool {
//|         return have_none_hint_ || (bit_count_ > 0 && true_count_ == 0);
        return self.have_none_hint_ || (self.bit_count_ > 0 && self.true_count_ == 0);
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool test(size_t bit) const
//|     {
impl tr_bitfield {
    pub fn test(&self, bit: usize) -> bool {
//|         return has_all() || (!has_none() && test_flag(bit));
        return self.has_all() || (!self.has_none() && self.test_flag(bit));
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr size_t count() const noexcept
//|     {
impl tr_bitfield {
    pub fn count(&self) -> usize {
//|         return true_count_;
        return self.true_count_;
//|     }
    }
}
//|
//|     [[nodiscard]] size_t count(size_t begin, size_t end) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr size_t size() const noexcept
//|     {
impl tr_bitfield {
    pub fn size(&self) -> usize {
//|         return bit_count_;
        return self.bit_count_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool empty() const noexcept
//|     {
impl tr_bitfield {
    pub fn empty(&self) -> bool {
//|         return size() == 0;
        return self.size() == 0;
//|     }
    }
}
//|
//|     [[nodiscard]] bool is_valid() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto percent() const noexcept
//|     {
impl tr_bitfield {
    pub fn percent(&self) -> f32 {
//|         if (has_all())
//|         {
            if self.has_all() {
//|             return 1.0F;
                return 1.0;
//|         }
            }
//|
//|         if (has_none() || empty())
//|         {
            if self.has_none() || self.empty() {
//|             return 0.0F;
                return 0.0;
//|         }
            }
//|
//|         return static_cast<float>(count()) / size();
        return (self.count() as f32) / (self.size() as f32);
//|     }
    }
}
//|
//|     tr_bitfield& operator|=(tr_bitfield const& that) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     tr_bitfield& operator&=(tr_bitfield const& that) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] bool intersects(tr_bitfield const& that) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] size_t count_flags() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] size_t count_flags(size_t begin, size_t end) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool test_flag(size_t n) const
//|     {
impl tr_bitfield {
    fn test_flag(&self, n: usize) -> bool {
//|         if (n >> 3U >= std::size(flags_))
//|         {
        if (n >> 3) >= self.flags_.len() {
//|             return false;
            return false;
//|         }
        }
//|
//|         return (flags_[n >> 3U] << (n & 7U) & 0x80) != 0;
        return (((self.flags_[n >> 3] as i32) << (n & 7)) & 0x80) != 0;
//|     }
    }
}
//|
//|     void ensure_bits_alloced(size_t n);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] bool ensure_nth_bit_alloced(size_t nth);
// [no-equivalent: declaration; definition in source section]
//|
//|     void free_array() noexcept
//|     {
impl tr_bitfield {
    fn free_array(&mut self) {
//|         // move-assign to ensure the reserve memory is cleared
//|         flags_ = std::vector<uint8_t>{};
        self.flags_ = Vec::new();
//|     }
    }
}
//|
//|     void increment_true_count(size_t inc) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void decrement_true_count(size_t dec) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void set_true_count(size_t n) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void rebuild_true_count() noexcept
//|     {
impl tr_bitfield {
    fn rebuild_true_count(&mut self) {
//|         set_true_count(count_flags());
        self.set_true_count(self.count_flags());
//|     }
    }
}
//|
//|     std::vector<uint8_t> flags_;
// [no-equivalent: field; see struct tr_bitfield below]
//|
//|     size_t bit_count_ = 0;
// [no-equivalent: field; see struct tr_bitfield below]
//|     size_t true_count_ = 0;
// [no-equivalent: field; see struct tr_bitfield below]
//|
//|     /* Special cases for when full or empty but we don't know the bitCount.
//|        This occurs when a magnet link's peers send have all / have none */
//|     bool have_all_hint_ = false;
// [no-equivalent: field; see struct tr_bitfield below]
//|     bool have_none_hint_ = false;
// [no-equivalent: field; see struct tr_bitfield below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_bitfield {
    flags_: Vec<u8>,
    bit_count_: usize,
    true_count_: usize,
    have_all_hint_: bool,
    have_none_hint_: bool,
}

//@ upstream: libtransmission/bitfield.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::copy, std::fill_n, std::min, std::max
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <vector> // std::vector
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/bitfield.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h" // TR_ASSERT, TR_ENABLE_ASSERTS
use crate::tr_assert::*;
//| #include "libtransmission/tr-popcount.h" // tr_popcnt
use crate::tr_popcount::*;
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| [[nodiscard]] constexpr size_t getBytesNeeded(size_t bit_count) noexcept
//| {
fn getBytesNeeded(bit_count: usize) -> usize {
//|     /* NB: If can guarantee bit_count <= SIZE_MAX - 8 then faster logic
//|        is ((bit_count + 7) >> 3). */
//|     return (bit_count >> 3) + ((bit_count & 7) != 0 ? 1 : 0);
    return (bit_count >> 3).wrapping_add(if (bit_count & 7) != 0 { 1 } else { 0 });
//| }
}
//|
//| /* Used only in cases where it can be guaranteed bit_count <= SIZE_MAX - 8 */
//| [[nodiscard]] constexpr size_t getBytesNeededSafe(size_t bit_count) noexcept
//| {
fn getBytesNeededSafe(bit_count: usize) -> usize {
//|     return ((bit_count + 7) >> 3);
    return (bit_count.wrapping_add(7)) >> 3;
//| }
}
//|
//| void setAllTrue(uint8_t* array, size_t bit_count)
//| {
fn setAllTrue(array: *mut u8, bit_count: usize) {
//|     uint8_t constexpr Val = 0xFF;
    const Val: u8 = 0xFF;
//|     /* Only ever called internally with in-use bit counts. Impossible
//|        for bitcount > SIZE_MAX - 8. */
//|     size_t const n = getBytesNeededSafe(bit_count);
    let n: usize = getBytesNeededSafe(bit_count);
//|
//|     if (n > 0)
//|     {
    if n > 0 {
//|         std::fill_n(array, n, Val);
        // SAFETY: array points to at least n bytes, as upstream requires.
        unsafe { for i in 0..n { *array.add(i) = Val; } }
//|         /* -bit_count & 7U. Since bitcount is unsigned do ~bitcount +
//|            1 to replace -bitcount as linters warn about negating
//|            unsigned types. Any compiler will optimize ~x + 1 to -x in
//|            the backend. */
//|         uint32_t const shift = ((~bit_count) + 1) & 7U;
        let shift: u32 = (((!bit_count).wrapping_add(1)) & 7) as u32;
//|         array[n - 1] = Val << shift;
        // SAFETY: n > 0 in this branch, so n - 1 is an in-bounds index of array.
        unsafe { *array.add(n.wrapping_sub(1)) = ((Val as i32) << shift) as u8; }
//|     }
    }
//| }
}
//|
//| /* Switch to std::popcount if project upgrades to c++20 or newer */
//| [[nodiscard]] uint32_t doPopcount(uint8_t flags) noexcept
//| {
fn doPopcount(flags: u8) -> u32 {
//|     /* If flags are ever expanded to use machine words instead of
//|        uint8_t popcnt64 is also available */
//|     return tr_popcnt<uint8_t>::count(flags);
    return tr_popcnt::<u8>::count(flags);
//| }
}
//|
//| [[nodiscard]] size_t rawCountFlags(uint8_t const* flags, size_t n) noexcept
//| {
fn rawCountFlags(mut flags: *const u8, n: usize) -> usize {
//|     auto ret = size_t{};
    let mut ret: usize = 0;
//|
//|     for (auto const* const end = flags + n; flags != end; ++flags)
//|     {
    {
        // SAFETY: flags points to n bytes of the caller's array, as upstream requires.
        let end: *const u8 = unsafe { flags.add(n) };
        while flags != end {
//|         ret += doPopcount(*flags);
            // SAFETY: flags lies between the start and end of the caller's array, as the loop condition guarantees.
            ret = ret.wrapping_add(doPopcount(unsafe { *flags }) as usize);
//|     }
            // SAFETY: flags lies in the caller's array, so advancing it by one stays in or one past the array.
            flags = unsafe { flags.add(1) };
        }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| size_t tr_bitfield::count_flags() const noexcept
//| {
impl tr_bitfield {
    fn count_flags(&self) -> usize {
//|     return rawCountFlags(std::data(flags_), std::size(flags_));
        return rawCountFlags(self.flags_.as_ptr(), self.flags_.len());
//| }
    }
}
//|
//| size_t tr_bitfield::count_flags(size_t begin, size_t end) const noexcept
//| {
impl tr_bitfield {
    fn count_flags__2(&self, begin: usize, end: usize) -> usize {
//|     auto ret = size_t{};
        let mut ret: usize = 0;
//|     size_t const first_byte = begin >> 3U;
        let first_byte: usize = begin >> 3;
//|     size_t const last_byte = (end - 1) >> 3U;
        let last_byte: usize = (end.wrapping_sub(1)) >> 3;
//|
//|     if (bit_count_ == 0)
//|     {
        if self.bit_count_ == 0 {
//|         return 0;
            return 0;
//|     }
        }
//|
//|     if (first_byte >= std::size(flags_))
//|     {
        if first_byte >= self.flags_.len() {
//|         return 0;
            return 0;
//|     }
        }
//|
//|     TR_ASSERT(begin < end);
        TR_ASSERT!(begin < end);
//|     TR_ASSERT(!std::empty(flags_));
        TR_ASSERT!(!self.flags_.is_empty());
//|
//|     if (first_byte == last_byte)
//|     {
        if first_byte == last_byte {
//|         uint8_t val = flags_[first_byte];
            let mut val: u8 = self.flags_[first_byte];
//|
//|         auto i = begin & 7U;
            let mut i: usize = begin & 7;
//|         val <<= i;
            val = ((val as i32) << i) as u8;
//|         i = (begin - end) & 7U;
            i = (begin.wrapping_sub(end)) & 7;
//|         val >>= i;
            val = ((val as i32) >> i) as u8;
//|         ret = doPopcount(val);
            ret = doPopcount(val) as usize;
//|     }
        }
//|     else
// [no-equivalent: else; Rust else is emitted with the next block]
//|     {
        else {
//|         size_t const walk_end = std::min(std::size(flags_), last_byte);
            let walk_end: usize = std::cmp::min(self.flags_.len(), last_byte);
//|
//|         /* first byte */
//|         size_t const first_shift = begin & 7U;
            let first_shift: usize = begin & 7;
//|         uint8_t val = flags_[first_byte];
            let mut val: u8 = self.flags_[first_byte];
//|         val <<= first_shift;
            val = ((val as i32) << first_shift) as u8;
//|         /* No need to shift back val for correct popcount. */
//|         ret = doPopcount(val);
            ret = doPopcount(val) as usize;
//|
//|         /* middle bytes */
//|
//|         /* Use 2x accumulators to help alleviate high latency of
//|            popcnt instruction on many architectures. */
//|         size_t tmp_accum = 0;
            let mut tmp_accum: usize = 0;
//|         for (size_t i = first_byte + 1; i < walk_end;)
//|         {
            {
                let mut i: usize = first_byte.wrapping_add(1);
                while i < walk_end {
//|             tmp_accum += doPopcount(flags_[i]);
                    tmp_accum = tmp_accum.wrapping_add(doPopcount(self.flags_[i]) as usize);
//|             i += 2;
                    i = i.wrapping_add(2);
//|             if (i > walk_end)
//|             {
                    if i > walk_end {
//|                 break;
                        break;
//|             }
                    }
//|             ret += doPopcount(flags_[i - 1]);
                    ret = ret.wrapping_add(doPopcount(self.flags_[i.wrapping_sub(1)]) as usize);
//|         }
                }
            }
//|         ret += tmp_accum;
            ret = ret.wrapping_add(tmp_accum);
//|
//|         /* last byte */
//|         if (last_byte < std::size(flags_))
//|         {
            if last_byte < self.flags_.len() {
//|             /* -end & 7U. Since bitcount is unsigned do ~end + 1 to
//|                replace -end as linters warn about negating unsigned
//|                types. Any compiler will optimize ~x + 1 to -x in the
//|                backend. */
//|             uint32_t const last_shift = (~end + 1) & 7U;
                let last_shift: u32 = (((!end).wrapping_add(1)) & 7) as u32;
//|             val = flags_[last_byte];
                val = self.flags_[last_byte];
//|             val >>= last_shift;
                val = ((val as i32) >> last_shift) as u8;
//|             /* No need to shift back val for correct popcount. */
//|             ret += doPopcount(val);
                ret = ret.wrapping_add(doPopcount(val) as usize);
//|         }
            }
//|     }
        }
//|
//|     TR_ASSERT(ret <= (begin - end));
        // [upstream-bug: UB-bitfield-001]
        TR_ASSERT!(ret <= begin.wrapping_sub(end));
//|     return ret;
        return ret;
//| }
    }
}
//|
//| size_t tr_bitfield::count(size_t begin, size_t end) const
//| {
impl tr_bitfield {
    pub fn count__2(&self, begin: usize, end: usize) -> usize {
        let end: usize = std::cmp::min(end, self.bit_count_); // [deviation: bitfield.003]
        if begin >= end {
            return 0;
        }
//|     if (has_all())
//|     {
        if self.has_all() {
//|         return end - begin;
            return end.wrapping_sub(begin);
//|     }
        }
//|
//|     if (has_none())
//|     {
        if self.has_none() {
//|         return 0;
            return 0;
//|     }
        }
//|
//|     return count_flags(begin, end);
        return self.count_flags__2(begin, end);
//| }
    }
}
//|
//| // ---
//|
//| bool tr_bitfield::is_valid() const
//| {
impl tr_bitfield {
    pub fn is_valid(&self) -> bool {
//|     return std::empty(flags_) || true_count_ == count_flags();
        return self.flags_.is_empty() || self.true_count_ == self.count_flags();
//| }
    }
}
//|
//| std::vector<uint8_t> tr_bitfield::raw() const
//| {
impl tr_bitfield {
    pub fn raw(&self) -> Vec<u8> {
//|     /* Impossible for bit_count_ to exceed SIZE_MAX - 8 */
//|     auto const n = getBytesNeededSafe(bit_count_);
        let n: usize = getBytesNeededSafe(self.bit_count_);
//|
//|     if (!std::empty(flags_))
//|     {
        if !self.flags_.is_empty() {
//|         return flags_;
            return self.flags_.clone();
//|     }
        }
//|
//|     auto raw = std::vector<uint8_t>(n);
        let mut raw: Vec<u8> = vec![0; n];
//|
//|     if (has_all())
//|     {
        if self.has_all() {
//|         setAllTrue(std::data(raw), bit_count_);
            setAllTrue(raw.as_mut_ptr(), self.bit_count_);
//|     }
        }
//|
//|     return raw;
        return raw;
//| }
    }
}
//|
//| void tr_bitfield::ensure_bits_alloced(size_t n)
//| {
impl tr_bitfield {
    fn ensure_bits_alloced(&mut self, n: usize) {
//|     bool const has_all = this->has_all();
        let has_all: bool = self.has_all();
//|
//|     /* Can't use getBytesNeededSafe as n can be > SIZE_MAX - 8. */
//|     size_t const bytes_needed = has_all ? getBytesNeeded(std::max(n, true_count_)) : getBytesNeeded(n);
        let bytes_needed: usize = if has_all { getBytesNeeded(std::cmp::max(n, self.true_count_)) } else { getBytesNeeded(n) };
//|
//|     if (std::size(flags_) < bytes_needed)
//|     {
        if self.flags_.len() < bytes_needed {
//|         flags_.resize(bytes_needed);
            self.flags_.resize(bytes_needed, Default::default());
//|         if (has_all)
//|         {
            if has_all {
//|             setAllTrue(std::data(flags_), true_count_);
                setAllTrue(self.flags_.as_mut_ptr(), self.true_count_);
//|         }
            }
//|     }
        }
//| }
    }
}
//|
//| bool tr_bitfield::ensure_nth_bit_alloced(size_t nth)
//| {
impl tr_bitfield {
    fn ensure_nth_bit_alloced(&mut self, nth: usize) -> bool {
//|     // count is zero-based, so we need to allocate nth+1 bits before setting the nth */
//|     if (nth == SIZE_MAX)
//|     {
        if nth == usize::MAX {
//|         return false;
            return false;
//|     }
        }
//|
//|     ensure_bits_alloced(nth + 1);
        self.ensure_bits_alloced(nth.wrapping_add(1));
//|     return true;
        return true;
//| }
    }
}
//|
//| void tr_bitfield::set_true_count(size_t n) noexcept
//| {
impl tr_bitfield {
    fn set_true_count(&mut self, n: usize) {
//|     TR_ASSERT(bit_count_ == 0 || n <= bit_count_);
        TR_ASSERT!(self.bit_count_ == 0 || n <= self.bit_count_);
//|
//|     true_count_ = n;
        self.true_count_ = n;
//|     have_all_hint_ = n == bit_count_;
        self.have_all_hint_ = self.bit_count_ > 0 && n == self.bit_count_; // [deviation: bitfield.001]
//|     have_none_hint_ = n == 0;
        self.have_none_hint_ = n == 0;
//|
//|     if (has_all() || has_none())
//|     {
        if self.has_all() || self.has_none() {
//|         free_array();
            self.free_array();
//|     }
        }
//|
//|     TR_ASSERT(is_valid());
        TR_ASSERT!(self.is_valid());
//| }
    }
}
//|
//| void tr_bitfield::increment_true_count(size_t inc) noexcept
//| {
impl tr_bitfield {
    fn increment_true_count(&mut self, inc: usize) {
//|     TR_ASSERT(bit_count_ == 0 || inc <= bit_count_);
        TR_ASSERT!(self.bit_count_ == 0 || inc <= self.bit_count_);
//|     TR_ASSERT(bit_count_ == 0 || true_count_ <= bit_count_ - inc);
        TR_ASSERT!(self.bit_count_ == 0 || self.true_count_ <= self.bit_count_.wrapping_sub(inc));
//|
//|     set_true_count(true_count_ + inc);
        self.set_true_count(self.true_count_.wrapping_add(inc));
//| }
    }
}
//|
//| void tr_bitfield::decrement_true_count(size_t dec) noexcept
//| {
impl tr_bitfield {
    fn decrement_true_count(&mut self, dec: usize) {
//|     TR_ASSERT(bit_count_ == 0 || dec <= bit_count_);
        TR_ASSERT!(self.bit_count_ == 0 || dec <= self.bit_count_);
//|     TR_ASSERT(bit_count_ == 0 || true_count_ >= dec);
        TR_ASSERT!(self.bit_count_ == 0 || self.true_count_ >= dec);
//|
//|     set_true_count(true_count_ - dec);
        self.set_true_count(self.true_count_.wrapping_sub(dec));
//| }
    }
}
//|
//| // ---
//|
//| tr_bitfield::tr_bitfield(size_t bit_count)
//|     : bit_count_{ bit_count }
//| {
impl tr_bitfield {
    pub fn new(bit_count: usize) -> Self {
        let mut this = Self { flags_: Vec::new(), bit_count_: bit_count, true_count_: 0, have_all_hint_: false, have_none_hint_: false };
//|     TR_ASSERT(is_valid());
        TR_ASSERT!(this.is_valid());
//| }
        this
    }
}
//|
//| void tr_bitfield::set_has_none() noexcept
//| {
impl tr_bitfield {
    pub fn set_has_none(&mut self) {
//|     free_array();
        self.free_array();
//|     true_count_ = 0;
        self.true_count_ = 0;
//|     have_all_hint_ = false;
        self.have_all_hint_ = false;
//|     have_none_hint_ = true;
        self.have_none_hint_ = true;
//|
//|     TR_ASSERT(is_valid());
        TR_ASSERT!(self.is_valid());
//| }
    }
}
//|
//| void tr_bitfield::set_has_all() noexcept
//| {
impl tr_bitfield {
    pub fn set_has_all(&mut self) {
//|     free_array();
        self.free_array();
//|     true_count_ = bit_count_;
        self.true_count_ = self.bit_count_;
//|     have_all_hint_ = true;
        self.have_all_hint_ = true;
//|     have_none_hint_ = false;
        self.have_none_hint_ = false;
//|
//|     TR_ASSERT(is_valid());
        TR_ASSERT!(self.is_valid());
//| }
    }
}
//|
//| void tr_bitfield::set_raw(uint8_t const* raw, size_t byte_count)
//| {
impl tr_bitfield {
    // [no-equivalent: BUG-49 (A12-B1) slice form of set_raw, the safe API; the raw-pointer set_raw below delegates to it]
    pub fn set_raw_slice(&mut self, raw: &[u8]) {
        let byte_count: usize = raw.len();
//|     flags_.assign(raw, raw + byte_count);
        self.flags_ = raw.to_vec();
//|
//|     // ensure any excess bits at the end of the array are set to '0'.
//|     if (byte_count == getBytesNeededSafe(bit_count_))
//|     {
        self.flags_.truncate(getBytesNeededSafe(self.bit_count_)); // [deviation: bitfield.004]
        if self.flags_.len() == getBytesNeededSafe(self.bit_count_) {
//|         auto const excess_bit_count = (byte_count * 8) - bit_count_;
            let excess_bit_count: usize = self.flags_.len().wrapping_mul(8).wrapping_sub(self.bit_count_);
//|
//|         TR_ASSERT(excess_bit_count <= 7);
            TR_ASSERT!(excess_bit_count <= 7);
//|
//|         if (excess_bit_count != 0)
//|         {
            if excess_bit_count != 0 {
//|             flags_.back() &= 0xff << excess_bit_count;
                let back: &mut u8 = self.flags_.last_mut().unwrap();
                *back = ((*back as i32) & (0xffi32 << excess_bit_count)) as u8;
//|         }
            }
//|     }
        }
//|
//|     rebuild_true_count();
        self.rebuild_true_count();
//| }
    }
}
impl tr_bitfield {
    // [no-equivalent: BUG-49 raw-pointer form of set_raw_slice, kept for call sites in files other units own (resume.rs, handshake.rs, peer_msgs.rs, difftest-peer)]
    pub fn set_raw(&mut self, raw: *const u8, byte_count: usize) {
        // SAFETY: raw points to byte_count bytes, as the caller guarantees in upstream.
        self.set_raw_slice(unsafe { shim::slice_from_raw_parts(raw, byte_count) });
    }
}
//|
//| void tr_bitfield::set_from_bools(bool const* flags, size_t n)
//| {
impl tr_bitfield {
    // [no-equivalent: BUG-49 (A12-B1) slice form of set_from_bools, the safe API; the raw-pointer set_from_bools below delegates to it]
    pub fn set_from_bool_slice(&mut self, flags: &[bool]) {
        let n: usize = flags.len();
//|     size_t true_count = 0;
        let mut true_count: usize = 0;
//|
//|     free_array();
        self.free_array();
//|     ensure_bits_alloced(n);
        self.ensure_bits_alloced(n);
//|
//|     for (size_t i = 0; i < n; ++i)
//|     {
    {
        let mut i: usize = 0;
        while i < n {
//|         if (flags[i])
//|         {
            let flag: bool = flags[i];
            if flag {
//|             ++true_count;
                true_count = true_count.wrapping_add(1);
//|             flags_[i >> 3U] |= (0x80 >> (i & 7U));
                self.flags_[i >> 3] = ((self.flags_[i >> 3] as i32) | (0x80i32 >> (i & 7))) as u8;
//|         }
            }
//|     }
            i = i.wrapping_add(1);
        }
    }
//|
//|     set_true_count(true_count);
        self.set_true_count(true_count);
//| }
    }
}
impl tr_bitfield {
    // [no-equivalent: BUG-49 raw-pointer form of set_from_bool_slice, kept for call sites in files other units own (completion.rs, difftest-peer)]
    pub fn set_from_bools(&mut self, flags: *const bool, n: usize) {
        // SAFETY: flags points to n bools, as upstream requires.
        self.set_from_bool_slice(unsafe { shim::slice_from_raw_parts(flags, n) });
    }
}
//|
//| void tr_bitfield::set(size_t nth, bool value)
//| {
impl tr_bitfield {
    pub fn set(&mut self, nth: usize, value: bool) {
        if self.bit_count_ > 0 && nth >= self.bit_count_ { // [deviation: bitfield.002]
            return;
        }
//|     if (test(nth) == value)
//|     {
        if self.test(nth) == value {
//|         return;
            return;
//|     }
        }
//|
//|     if (!ensure_nth_bit_alloced(nth))
//|     {
        if !self.ensure_nth_bit_alloced(nth) {
//|         return;
            return;
//|     }
        }
//|
//|     /* Already tested that val != nth bit so just swap */
//|     auto& byte = flags_[nth >> 3U];
        let byte: &mut u8 = &mut self.flags_[nth >> 3];
//| #ifdef TR_ENABLE_ASSERTS
// [no-equivalent: preprocessor directive]
//|     auto const old_byte_pop = doPopcount(byte);
        #[cfg(debug_assertions)]
        let old_byte_pop: u32 = doPopcount(*byte);
//| #endif
// [no-equivalent: preprocessor directive]
//|     byte ^= 0x80 >> (nth & 7U);
        *byte = ((*byte as i32) ^ (0x80i32 >> (nth & 7))) as u8;
//| #ifdef TR_ENABLE_ASSERTS
// [no-equivalent: preprocessor directive]
//|     auto const new_byte_pop = doPopcount(byte);
        #[cfg(debug_assertions)]
        let new_byte_pop: u32 = doPopcount(*byte);
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     if (value)
//|     {
        if value {
//|         ++true_count_;
            self.true_count_ = self.true_count_.wrapping_add(1);
//|         TR_ASSERT(old_byte_pop + 1 == new_byte_pop);
            TR_ASSERT!(old_byte_pop.wrapping_add(1) == new_byte_pop);
//|     }
        }
//|     else
// [no-equivalent: else; Rust else is emitted with the next block]
//|     {
        else {
//|         --true_count_;
            self.true_count_ = self.true_count_.wrapping_sub(1);
//|         TR_ASSERT(new_byte_pop + 1 == old_byte_pop);
            TR_ASSERT!(new_byte_pop.wrapping_add(1) == old_byte_pop);
//|     }
        }
//|     have_all_hint_ = true_count_ == bit_count_;
        self.have_all_hint_ = self.bit_count_ > 0 && self.true_count_ == self.bit_count_; // [deviation: bitfield.001]
//|     have_none_hint_ = true_count_ == 0;
        self.have_none_hint_ = self.true_count_ == 0;
//| }
    }
}
//|
//| /* Sets bit range [begin, end) to 1 */
//| void tr_bitfield::set_span(size_t begin, size_t end, bool value)
//| {
impl tr_bitfield {
    pub fn set_span(&mut self, begin: usize, mut end: usize, value: bool) {
//|     // bounds check
//|     end = std::min(end, bit_count_);
        end = std::cmp::min(end, self.bit_count_);
//|     if (end == 0 || begin >= end)
//|     {
        if end == 0 || begin >= end {
//|         return;
            return;
//|     }
        }
//|
//|     // NB: count(begin, end) can be quite expensive. Might be worth it
//|     // to fuse the count and set loop
//|     size_t const old_count = count(begin, end);
        let old_count: usize = self.count__2(begin, end);
//|     size_t const new_count = value ? (end - begin) : 0;
        let new_count: usize = if value { end.wrapping_sub(begin) } else { 0 };
//|     // did anything change?
//|     if (old_count == new_count)
//|     {
        if old_count == new_count {
//|         return;
            return;
//|     }
        }
//|
//|     --end;
        end = end.wrapping_sub(1);
//|     if (!ensure_nth_bit_alloced(end))
//|     {
        if !self.ensure_nth_bit_alloced(end) {
//|         return;
            return;
//|     }
        }
//|
//|     auto walk = begin >> 3;
        let mut walk: usize = begin >> 3;
//|     auto const last_byte = end >> 3;
        let last_byte: usize = end >> 3;
//|
//|     unsigned char first_mask = 0xff >> (begin & 7U);
        let mut first_mask: u8 = (0xffi32 >> (begin & 7)) as u8;
//|     unsigned char last_mask = 0xff << ((~end) & 7U);
        let mut last_mask: u8 = (0xffi32 << ((!end) & 7)) as u8;
//|     if (value)
//|     {
        if value {
//|         if (walk == last_byte)
//|         {
            if walk == last_byte {
//|             flags_[walk] |= first_mask & last_mask;
                self.flags_[walk] = ((self.flags_[walk] as i32) | ((first_mask as i32) & (last_mask as i32))) as u8;
//|         }
            }
//|         else
// [no-equivalent: else; Rust else is emitted with the next block]
//|         {
            else {
//|             flags_[walk] |= first_mask;
                self.flags_[walk] = ((self.flags_[walk] as i32) | (first_mask as i32)) as u8;
//|             /* last_byte is expected to be hot in cache due to earlier
//|                count(begin, end) */
//|             flags_[last_byte] |= last_mask;
                self.flags_[last_byte] = ((self.flags_[last_byte] as i32) | (last_mask as i32)) as u8;
//|             if (++walk < last_byte)
//|             {
                walk = walk.wrapping_add(1);
                if walk < last_byte {
//|                 std::fill_n(std::data(flags_) + walk, last_byte - walk, 0xff);
                    // SAFETY: walk..last_byte lies inside flags_, which was allocated to hold end.
                    unsafe {
                        let p: *mut u8 = self.flags_.as_mut_ptr().add(walk);
                        for i in 0..last_byte.wrapping_sub(walk) { *p.add(i) = 0xff; }
                    }
//|             }
                }
//|         }
            }
//|
//|         increment_true_count(new_count - old_count);
            self.increment_true_count(new_count.wrapping_sub(old_count));
//|     }
        }
//|     else
// [no-equivalent: else; Rust else is emitted with the next block]
//|     {
        else {
//|         first_mask = ~first_mask;
            first_mask = (!(first_mask as i32)) as u8;
//|         last_mask = ~last_mask;
            last_mask = (!(last_mask as i32)) as u8;
//|         if (walk == last_byte)
//|         {
            if walk == last_byte {
//|             flags_[walk] &= first_mask | last_mask;
                self.flags_[walk] = ((self.flags_[walk] as i32) & ((first_mask as i32) | (last_mask as i32))) as u8;
//|         }
            }
//|         else
// [no-equivalent: else; Rust else is emitted with the next block]
//|         {
            else {
//|             flags_[walk] &= first_mask;
                self.flags_[walk] = ((self.flags_[walk] as i32) & (first_mask as i32)) as u8;
//|             /* last_byte is expected to be hot in cache due to earlier
//|                count(begin, end) */
//|             flags_[last_byte] &= last_mask;
                self.flags_[last_byte] = ((self.flags_[last_byte] as i32) & (last_mask as i32)) as u8;
//|             if (++walk < last_byte)
//|             {
                walk = walk.wrapping_add(1);
                if walk < last_byte {
//|                 std::fill_n(std::data(flags_) + walk, last_byte - walk, 0);
                    // SAFETY: walk..last_byte lies inside flags_, which was allocated to hold end.
                    unsafe {
                        let p: *mut u8 = self.flags_.as_mut_ptr().add(walk);
                        for i in 0..last_byte.wrapping_sub(walk) { *p.add(i) = 0; }
                    }
//|             }
                }
//|         }
            }
//|
//|         decrement_true_count(old_count);
            self.decrement_true_count(old_count);
//|     }
        }
//| }
    }
}
//|
//| tr_bitfield& tr_bitfield::operator|=(tr_bitfield const& that) noexcept
//| {
impl tr_bitfield {
    pub fn operator_bitor_assign(&mut self, that: &tr_bitfield) -> &mut tr_bitfield {
//|     if (has_all() || that.has_none())
//|     {
        if self.has_all() || that.has_none() {
//|         return *this;
            return self;
//|     }
        }
//|
//|     if (that.has_all() || has_none())
//|     {
        if that.has_all() || self.has_none() {
//|         *this = that;
            *self = that.clone();
//|         return *this;
            return self;
//|     }
        }
//|
//|     flags_.resize(std::max(std::size(flags_), std::size(that.flags_)));
        self.flags_.resize(std::cmp::max(self.flags_.len(), that.flags_.len()), Default::default());
//|
//|     for (size_t i = 0, n = std::size(that.flags_); i < n; ++i)
//|     {
    {
        let mut i: usize = 0;
        let n: usize = that.flags_.len();
        while i < n {
//|         flags_[i] |= that.flags_[i];
            self.flags_[i] = ((self.flags_[i] as i32) | (that.flags_[i] as i32)) as u8;
//|     }
            i = i.wrapping_add(1);
        }
    }
//|
//|     rebuild_true_count();
        self.rebuild_true_count();
//|     return *this;
        return self;
//| }
    }
}
//|
//| tr_bitfield& tr_bitfield::operator&=(tr_bitfield const& that) noexcept
//| {
impl tr_bitfield {
    pub fn operator_bitand_assign(&mut self, that: &tr_bitfield) -> &mut tr_bitfield {
//|     if (has_none() || that.has_all())
//|     {
        if self.has_none() || that.has_all() {
//|         return *this;
            return self;
//|     }
        }
//|
//|     if (that.has_none() || has_all())
//|     {
        if that.has_none() || self.has_all() {
//|         *this = that;
            *self = that.clone();
//|         return *this;
            return self;
//|     }
        }
//|
//|     flags_.resize(std::min(std::size(flags_), std::size(that.flags_)));
        self.flags_.resize(std::cmp::min(self.flags_.len(), that.flags_.len()), Default::default());
//|
//|     for (size_t i = 0, n = std::size(flags_); i < n; ++i)
//|     {
    {
        let mut i: usize = 0;
        let n: usize = self.flags_.len();
        while i < n {
//|         flags_[i] &= that.flags_[i];
            self.flags_[i] = ((self.flags_[i] as i32) & (that.flags_[i] as i32)) as u8;
//|     }
            i = i.wrapping_add(1);
        }
    }
//|
//|     rebuild_true_count();
        self.rebuild_true_count();
//|     return *this;
        return self;
//| }
    }
}
//|
//| bool tr_bitfield::intersects(tr_bitfield const& that) const noexcept
//| {
impl tr_bitfield {
    pub fn intersects(&self, that: &tr_bitfield) -> bool {
//|     if (has_none() || that.has_none())
//|     {
        if self.has_none() || that.has_none() {
//|         return false;
            return false;
//|     }
        }
//|
//|     if (has_all() || that.has_all())
//|     {
        if self.has_all() || that.has_all() {
//|         return true;
            return true;
//|     }
        }
//|
//|     for (size_t i = 0, n = std::min(std::size(flags_), std::size(that.flags_)); i < n; ++i)
//|     {
    {
        let mut i: usize = 0;
        let n: usize = std::cmp::min(self.flags_.len(), that.flags_.len());
        while i < n {
//|         if ((flags_[i] & that.flags_[i]) != 0U)
//|         {
            if (((self.flags_[i] as i32) & (that.flags_[i] as i32)) as u32) != 0 {
//|             return true;
                return true;
//|         }
            }
//|     }
            i = i.wrapping_add(1);
        }
    }
//|
//|     return false;
        return false;
//| }
    }
}
