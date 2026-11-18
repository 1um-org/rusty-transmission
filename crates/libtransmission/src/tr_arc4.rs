use crate::*;
//@ upstream: libtransmission/tr-arc4.h
//| // This file Copyright © Mike Gelfand
//| // It may be used under the 3-clause BSD (SPDX: BSD-3-Clause).
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C++ standard library]
//|
//| /**
//|  * This is a tiny and reusable implementation of alleged RC4 cipher.
//|  * https://en.wikipedia.org/wiki/RC4
//|  *
//|  * The use of RC4 is declining due to security concerns.
//|  * Popular cryptographic libraries have deprecated or removed it:
//|  *
//|  *  - OpenSSL: disabled by default in 1.1, moved to "legacy" in 3.0
//|  *  - WolfSSL (CyaSSL): disabled by default in 3.4.6
//|  *  - MbedTLS (PolarSSL): removed in 3.0
//|  *
//|  * Nonetheless it's still used in BitTorrent Protocol Encryption
//|  * https://en.wikipedia.org/wiki/BitTorrent_protocol_encryption,
//|  * so this header file provides an implementation.
//|  */
//| class tr_arc4
//| {
//| public:
// [no-equivalent: access specifier]
//|     constexpr tr_arc4() = default;
impl tr_arc4 {
    pub fn new() -> Self {
        Self { s_: [0; 256], i_: 0, j_: 0 }
    }
}
impl Default for tr_arc4 {
    fn default() -> Self { Self::new() }
}
//|
//|     constexpr tr_arc4(void const* key, size_t key_length)
//|     {
impl tr_arc4 {
    // An empty key is rejected (None): upstream takes `i % key_length` with key_length 0 (UB-tr_arc4-001).
    pub fn new__2(key: &[u8]) -> Option<Self> {
        let mut this = Self { s_: [0; 256], i_: 0, j_: 0 };
//|         init(key, key_length);
        if !this.init(key) {
            return None;
        }
//|     }
        Some(this)
    }
}
//|
//|     constexpr void init(void const* key, size_t key_length)
//|     {
impl tr_arc4 {
    // Returns false (state untouched) for an empty key, which upstream would divide by zero on.
    pub fn init(&mut self, key: &[u8]) -> bool {
        // [deviation: tr_arc4.001]
        if key.is_empty() {
            return false;
        }
//|         for (size_t i = 0; i < 256; ++i)
//|         {
            {
                let mut i: usize = 0;
                while i < 256 {
//|             s_[i] = static_cast<uint8_t>(i);
                    self.s_[i] = i as u8;
//|         }
                    i = i.wrapping_add(1);
                } }
//|
//|         for (size_t i = 0, j = 0; i < 256; ++i)
//|         {
            {
                let mut i: usize = 0;
                let mut j: usize = 0;
                while i < 256 {
//|             j = static_cast<uint8_t>(j + s_[i] + reinterpret_cast<uint8_t const*>(key)[i % key_length]);
                    // [upstream-bug: UB-tr_arc4-001]
                    let __k: u8 = key[i % key.len()];
                    j = ((j.wrapping_add(self.s_[i] as usize)).wrapping_add(__k as usize) as u8) as usize;
//|             arc4_swap(i, j);
                    self.arc4_swap(i, j);
//|         }
                    i = i.wrapping_add(1);
                } }
//|     }
        true
    }
}
//|
//|     constexpr void process(uint8_t const* const src, size_t n_bytes, uint8_t* const tgt)
//|     {
impl tr_arc4 {
    pub fn process(&mut self, src: &[u8], tgt: &mut [u8]) {
        let n_bytes = src.len();
        let tgt = &mut tgt[..n_bytes];
//|         for (size_t i = 0; i != n_bytes; ++i)
//|         {
            {
                let mut i: usize = 0;
                while i != n_bytes {
//|             tgt[i] = src[i] ^ arc4_next();
                    let __next: u8 = self.arc4_next();
                    tgt[i] = ((src[i] as i32) ^ (__next as i32)) as u8;
//|         }
                    i = i.wrapping_add(1);
                } }
//|     }
    }
}
//|
//|     constexpr void discard(size_t length)
//|     {
impl tr_arc4 {
    pub fn discard(&mut self, mut length: usize) {
//|         while (length-- > 0)
//|         {
            while ({ let __old: usize = length; length = length.wrapping_sub(1); __old }) > 0 {
//|             arc4_next();
                self.arc4_next();
//|         }
            }
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     constexpr void arc4_swap(size_t i, size_t j)
//|     {
impl tr_arc4 {
    fn arc4_swap(&mut self, i: usize, j: usize) {
//|         auto const tmp = s_[i];
        let tmp = self.s_[i];
//|         s_[i] = s_[j];
        self.s_[i] = self.s_[j];
//|         s_[j] = tmp;
        self.s_[j] = tmp;
//|     }
    }
}
//|
//|     constexpr uint8_t arc4_next()
//|     {
impl tr_arc4 {
    fn arc4_next(&mut self) -> u8 {
//|         i_ += 1;
        self.i_ = ((self.i_ as i32) + 1) as u8;
//|         j_ += s_[i_];
        self.j_ = ((self.j_ as i32) + (self.s_[self.i_ as usize] as i32)) as u8;
//|
//|         arc4_swap(i_, j_);
        self.arc4_swap(self.i_ as usize, self.j_ as usize);
//|
//|         return s_[static_cast<uint8_t>(s_[i_] + s_[j_])];
        return self.s_[(((self.s_[self.i_ as usize] as i32) + (self.s_[self.j_ as usize] as i32)) as u8) as usize];
//|     }
    }
}
//|
//|     std::array<uint8_t, 256> s_ = {};
// [no-equivalent: field; see struct tr_arc4 below]
//|     uint8_t i_ = 0;
// [no-equivalent: field; see struct tr_arc4 below]
//|     uint8_t j_ = 0;
// [no-equivalent: field; see struct tr_arc4 below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_arc4 {
    s_: [u8; 256],
    i_: u8,
    j_: u8,
}
