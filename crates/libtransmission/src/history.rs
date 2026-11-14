use crate::*;
//@ upstream: libtransmission/history.h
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
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // for size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // for uint32_t
// [no-equivalent: #include of C++ standard library]
//| #include <ctime> // for time_t
// [no-equivalent: #include of C++ standard library]
//|
//| /**
//|  * A short-term memory object that remembers how many times something
//|  * happened over the last Seconds seconds. `tr_peer` uses it to count
//|  * how many bytes transferred to estimate the speed over the last
//|  * Seconds seconds.
//|  */
//| template<typename SizeType, std::size_t Seconds = 60>
//| class tr_recentHistory
//| {
//| public:
// [no-equivalent: access specifier]
//|     /**
//|      * @brief add a counter to the recent history object.
//|      * @param now the current time in seconds, such as from tr_time()
//|      * @param n how many items to add to the history's counter
//|      */
//|     constexpr void add(time_t now, SizeType n)
//|     {
impl<SizeType: shim::CInt, const Seconds: usize> tr_recentHistory<SizeType, Seconds> {
    pub fn add(&mut self, now: i64, n: SizeType) {
//|         if (timestamps_[newest_] != now)
//|         {
        if self.timestamps_[self.newest_ as usize] != now {
//|             newest_ = (newest_ + 1) % Seconds;
            self.newest_ = ((self.newest_.wrapping_add(1)) as usize % Seconds) as u32;
//|             timestamps_[newest_] = now;
            self.timestamps_[self.newest_ as usize] = now;
//|             count_[newest_] = {};
            self.count_[self.newest_ as usize] = SizeType::from_wide(0);
//|         }
        }
//|
//|         count_[newest_] += n;
        self.count_[self.newest_ as usize] = self.count_[self.newest_ as usize].wrapping_add(n);
//|     }
    }
}
//|
//|     /**
//|      * @brief count how many events have occurred in the last N seconds.
//|      * @param now the current time in seconds, such as from tr_time()
//|      * @param age_sec how many seconds to count back through.
//|      */
//|     [[nodiscard]] constexpr SizeType count(time_t now, unsigned int age_sec) const
//|     {
impl<SizeType: shim::CInt, const Seconds: usize> tr_recentHistory<SizeType, Seconds> {
    pub fn count(&self, now: i64, age_sec: u32) -> SizeType {
//|         auto sum = SizeType{};
        let mut sum = SizeType::from_wide(0);
//|         time_t const oldest = now - age_sec;
        let oldest: i64 = now - (age_sec as i64);
//|
//|         for (std::size_t i = 0; i < Seconds; ++i)
//|         {
        {
            let mut i: usize = 0;
            while i < Seconds {
//|             if (timestamps_[i] >= oldest)
//|             {
                if self.timestamps_[i] >= oldest {
//|                 sum += count_[i];
                    sum = sum.wrapping_add(self.count_[i]);
//|             }
                }
//|         }
                i = i.wrapping_add(1);
            }
        }
//|
//|         return sum;
        return sum;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     std::array<time_t, Seconds> timestamps_ = {};
// [no-equivalent: field; see struct tr_recentHistory below]
//|     std::array<SizeType, Seconds> count_ = {};
// [no-equivalent: field; see struct tr_recentHistory below]
//|     uint32_t newest_ = 0;
// [no-equivalent: field; see struct tr_recentHistory below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_recentHistory<SizeType: shim::CInt, const Seconds: usize = 60> {
    timestamps_: [i64; Seconds],
    count_: [SizeType; Seconds],
    newest_: u32,
}
// implicit default constructor (class has no user-declared constructor; default-constructed by tr_peer)
impl<SizeType: shim::CInt, const Seconds: usize> tr_recentHistory<SizeType, Seconds> {
    pub fn new() -> Self {
        Self { timestamps_: [0; Seconds], count_: [SizeType::from_wide(0); Seconds], newest_: 0 }
    }
}
impl<SizeType: shim::CInt, const Seconds: usize> Default for tr_recentHistory<SizeType, Seconds> {
    fn default() -> Self { Self::new() }
}
