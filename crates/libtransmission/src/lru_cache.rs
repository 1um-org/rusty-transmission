use crate::*;
//@ upstream: libtransmission/lru-cache.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| // A fixed-size cache that erases least-recently-used items to make room for new ones.
//| template<typename Key, typename Val, std::size_t N>
//| class tr_lru_cache
//| {
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] constexpr Val* get(Key const& key) noexcept
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    pub fn get(&mut self, key: &Key) -> *mut Val {
//|         if (auto const found = find(key); found != nullptr)
//|         {
        {
            let found = self.find(key);
            if !found.is_null() {
//|             found->sequence_ = next_sequence_++;
                let seq = self.next_sequence_;
                self.next_sequence_ = seq.wrapping_add(1);
                // SAFETY: found is non-null and points into self.entries_, as returned by find.
                unsafe { (*found).sequence_ = seq; }
//|             return &found->val_;
                // SAFETY: found is non-null and points into self.entries_, as returned by find.
                return unsafe { std::ptr::addr_of_mut!((*found).val_) };
//|         }
            }
        }
//|
//|         return nullptr;
        return std::ptr::null_mut();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool contains(Key const& key) const noexcept
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    pub fn contains(&self, key: &Key) -> bool {
//|         return find(key) != nullptr;
        return !self.find__2(key).is_null();
//|     }
    }
}
//|
//|     Val& add(Key&& key)
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    pub fn add(&mut self, mut key: Key) -> &mut Val {
//|         auto& entry = get_free_slot();
        // [deviation: lru_cache.003]
        let entry = self.get_free_slot();
//|         entry.key_ = std::move(key);
        // SAFETY: entry is the live element of self.entries_ returned by get_free_slot.
        unsafe { (*entry).key_ = key; }
//|         entry.sequence_ = next_sequence_++;
        let seq = self.next_sequence_;
        self.next_sequence_ = seq.wrapping_add(1);
        // SAFETY: entry is the live element of self.entries_ returned by get_free_slot.
        unsafe { (*entry).sequence_ = seq; }
//|
//|         key = {};
        key = Default::default();
//|         return entry.val_;
        // SAFETY: entry is the live element of self.entries_ returned by get_free_slot.
        return unsafe { &mut (*entry).val_ };
//|     }
    }
}
//|
//|     void erase(Key const& key)
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    pub fn erase(&mut self, key: &Key) {
//|         if (auto* const found = find(key); found != nullptr)
//|         {
        {
            let found = self.find(key);
            if !found.is_null() {
//|             this->erase(*found);
                Self::erase__2(found);
//|         }
            }
        }
//|     }
    }
}
//|
//|     void erase_if(std::function<bool(Key const&, Val const&)> const& test)
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    pub fn erase_if(&mut self, test: &mut dyn FnMut(&Key, &Val) -> bool) {
//|         for (auto& entry : entries_)
//|         {
        // [deviation: lru_cache.004]
        for i in 0..N {
            let entry: *mut tr_lru_cache__Entry<Key, Val> = &mut self.entries_[i];
//|             if (entry.sequence_ != InvalidSeq && test(entry.key_, entry.val_))
//|             {
            // SAFETY: entry points into self.entries_, which is neither moved nor resized during the loop.
            let cond = unsafe { (*entry).sequence_ != Self::InvalidSeq && test(&(*entry).key_, &(*entry).val_) };
            if cond {
//|                 erase(entry);
                // SAFETY: entry points into self.entries_, as above.
                Self::erase__2(entry);
//|             }
            }
//|         }
        }
//|     }
    }
}
//|
//|     void clear()
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    pub fn clear(&mut self) {
//|         for (auto& entry : entries_)
//|         {
        // [deviation: lru_cache.005]
        for i in 0..N {
            let entry: *mut tr_lru_cache__Entry<Key, Val> = &mut self.entries_[i];
//|             erase(entry);
            Self::erase__2(entry);
//|         }
        }
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     struct Entry
//|     {
//|         Key key_ = {};
// [no-equivalent: field; see struct tr_lru_cache__Entry below]
//|         Val val_ = {};
// [no-equivalent: field; see struct tr_lru_cache__Entry below]
//|         uint64_t sequence_ = InvalidSeq;
// [no-equivalent: field; see struct tr_lru_cache__Entry below]
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
struct tr_lru_cache__Entry<Key, Val> {
    key_: Key,
    val_: Val,
    sequence_: u64,
}
// implicit default constructor of the nested struct (default-constructed by std::array<Entry, N>)
// [gap: nested default member initialiser reads outer static constexpr InvalidSeq; its value 0 is written]
impl<Key: Default, Val: Default> tr_lru_cache__Entry<Key, Val> {
    pub fn new() -> Self {
        Self { key_: Default::default(), val_: Default::default(), sequence_: 0 }
    }
}
impl<Key: Default, Val: Default> Default for tr_lru_cache__Entry<Key, Val> {
    fn default() -> Self { Self::new() }
}
//|
//|     void erase(Entry& entry) const
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    // [deviation: lru_cache.002]
    fn erase__2(entry: *mut tr_lru_cache__Entry<Key, Val>) {
//|         entry.key_ = {};
        // SAFETY: entry is a live element of self.entries_, as passed by the callers in this file.
        unsafe { (*entry).key_ = Default::default(); }
//|         entry.val_ = {};
        // SAFETY: entry is a live element of self.entries_, as above.
        unsafe { (*entry).val_ = Default::default(); }
//|         entry.sequence_ = InvalidSeq;
        // SAFETY: entry is a live element of self.entries_, as above.
        unsafe { (*entry).sequence_ = Self::InvalidSeq; }
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Entry* find(Key const& key) noexcept
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    fn find(&mut self, key: &Key) -> *mut tr_lru_cache__Entry<Key, Val> {
//|         for (auto& entry : entries_)
//|         {
        for entry in self.entries_.iter_mut() {
//|             if (entry.sequence_ != InvalidSeq && entry.key_ == key)
//|             {
            if entry.sequence_ != Self::InvalidSeq && entry.key_ == *key {
//|                 return &entry;
                return entry as *mut tr_lru_cache__Entry<Key, Val>;
//|             }
            }
//|         }
        }
//|
//|         return nullptr;
        return std::ptr::null_mut();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Entry const* find(Key const& key) const noexcept
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    fn find__2(&self, key: &Key) -> *const tr_lru_cache__Entry<Key, Val> {
//|         for (auto const& entry : entries_)
//|         {
        for entry in self.entries_.iter() {
//|             if (entry.sequence_ != InvalidSeq && entry.key_ == key)
//|             {
            if entry.sequence_ != Self::InvalidSeq && entry.key_ == *key {
//|                 return &entry;
                return entry as *const tr_lru_cache__Entry<Key, Val>;
//|             }
            }
//|         }
        }
//|
//|         return nullptr;
        return std::ptr::null();
//|     }
    }
}
//|
//|     Entry& get_free_slot()
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    fn get_free_slot(&mut self) -> *mut tr_lru_cache__Entry<Key, Val> {
//|         auto const iter = std::min_element(
//|             std::begin(entries_),
//|             std::end(entries_),
//|             [](auto const& a, auto const& b) { return a.sequence_ < b.sequence_; });
        // [deviation: lru_cache.001]
        let iter: usize = {
            let mut best: usize = 0;
            let mut i: usize = 0;
            while i < N {
                if self.entries_[i].sequence_ < self.entries_[best].sequence_ { best = i; }
                i = i.wrapping_add(1);
            }
            best
        };
        let entry: *mut tr_lru_cache__Entry<Key, Val> = &mut self.entries_[iter];
//|         erase(*iter);
        Self::erase__2(entry);
//|         return *iter;
        return entry;
//|     }
    }
}
//|
//|     std::array<Entry, N> entries_;
// [no-equivalent: field; see struct tr_lru_cache below]
//|     uint64_t next_sequence_ = 1U;
// [no-equivalent: field; see struct tr_lru_cache below]
//|     static uint64_t constexpr InvalidSeq = 0U;
impl<Key, Val, const N: usize> tr_lru_cache<Key, Val, N> {
    pub const InvalidSeq: u64 = 0;
}
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_lru_cache<Key, Val, const N: usize> {
    entries_: [tr_lru_cache__Entry<Key, Val>; N],
    next_sequence_: u64,
}
// implicit default constructor (open-files.h:78 default-constructs pool_)
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    pub fn new() -> Self {
        Self { entries_: std::array::from_fn(|_| tr_lru_cache__Entry::new()), next_sequence_: 1 }
    }
}
impl<Key: PartialEq + Default, Val: Default, const N: usize> Default for tr_lru_cache<Key, Val, N> {
    fn default() -> Self { Self::new() }
}
