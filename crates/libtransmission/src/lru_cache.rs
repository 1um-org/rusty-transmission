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
    pub fn get(&mut self, key: &Key) -> Option<&mut Val> {
//|         if (auto const found = find(key); found != nullptr)
//|         {
        if let Some(found) = self.find(key) {
//|             found->sequence_ = next_sequence_++;
            let seq = self.next_sequence_;
            self.next_sequence_ = seq.wrapping_add(1);
            let entry = &mut self.entries_[found];
            entry.sequence_ = seq;
//|             return &found->val_;
            return Some(&mut entry.val_);
//|         }
        }
//|
//|         return nullptr;
        return None;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool contains(Key const& key) const noexcept
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    pub fn contains(&self, key: &Key) -> bool {
//|         return find(key) != nullptr;
        return self.find__2(key).is_some();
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
        let slot = self.get_free_slot();
        let seq = self.next_sequence_;
        self.next_sequence_ = seq.wrapping_add(1);
        let entry = &mut self.entries_[slot];
//|         entry.key_ = std::move(key);
        entry.key_ = key;
//|         entry.sequence_ = next_sequence_++;
        entry.sequence_ = seq;
//|
//|         key = {};
        key = Default::default();
//|         return entry.val_;
        return &mut entry.val_;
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
        if let Some(found) = self.find(key) {
//|             this->erase(*found);
            Self::erase__2(&mut self.entries_[found]);
//|         }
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
        for entry in self.entries_.iter_mut() {
//|             if (entry.sequence_ != InvalidSeq && test(entry.key_, entry.val_))
//|             {
            if entry.sequence_ != Self::InvalidSeq && test(&entry.key_, &entry.val_) {
//|                 erase(entry);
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
        for entry in self.entries_.iter_mut() {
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
    fn erase__2(entry: &mut tr_lru_cache__Entry<Key, Val>) {
//|         entry.key_ = {};
        entry.key_ = Default::default();
//|         entry.val_ = {};
        entry.val_ = Default::default();
//|         entry.sequence_ = InvalidSeq;
        entry.sequence_ = Self::InvalidSeq;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Entry* find(Key const& key) noexcept
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    fn find(&self, key: &Key) -> Option<usize> {
//|         for (auto& entry : entries_)
//|         {
        for (i, entry) in self.entries_.iter().enumerate() {
//|             if (entry.sequence_ != InvalidSeq && entry.key_ == key)
//|             {
            if entry.sequence_ != Self::InvalidSeq && entry.key_ == *key {
//|                 return &entry;
                return Some(i);
//|             }
            }
//|         }
        }
//|
//|         return nullptr;
        return None;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Entry const* find(Key const& key) const noexcept
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    fn find__2(&self, key: &Key) -> Option<usize> {
//|         for (auto const& entry : entries_)
//|         {
        for (i, entry) in self.entries_.iter().enumerate() {
//|             if (entry.sequence_ != InvalidSeq && entry.key_ == key)
//|             {
            if entry.sequence_ != Self::InvalidSeq && entry.key_ == *key {
//|                 return &entry;
                return Some(i);
//|             }
            }
//|         }
        }
//|
//|         return nullptr;
        return None;
//|     }
    }
}
//|
//|     Entry& get_free_slot()
//|     {
impl<Key: PartialEq + Default, Val: Default, const N: usize> tr_lru_cache<Key, Val, N> {
    fn get_free_slot(&mut self) -> usize {
//|         auto const iter = std::min_element(
//|             std::begin(entries_),
//|             std::end(entries_),
//|             [](auto const& a, auto const& b) { return a.sequence_ < b.sequence_; });
        // [deviation: lru_cache.001]
        // min_by_key keeps the first of equal minima, like std::min_element
        let iter: usize = self.entries_.iter().enumerate().min_by_key(|(_, e)| e.sequence_).map(|(i, _)| i).unwrap_or(0);
//|         erase(*iter);
        Self::erase__2(&mut self.entries_[iter]);
//|         return *iter;
        return iter;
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
