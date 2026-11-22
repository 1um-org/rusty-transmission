#![deny(clippy::not_unsafe_ptr_arg_deref)] // BUG-13: no public fn dereferences a raw pointer argument
use crate::*;
//@ upstream: libtransmission/torrents.h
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
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/torrent-metainfo.h"
use crate::torrent_metainfo::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| struct tr_torrent;
// [no-equivalent: forward declaration]
use crate::torrent::*;
//|
//| // A helper class to manage tracking sets of tr_torrent objects.
//| class tr_torrents
//| {
//| public:
// [no-equivalent: access specifier]
//|     // returns a fast lookup id for `tor`
//|     [[nodiscard]] tr_torrent_id_t add(tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|
//|     void remove(tr_torrent const* tor, time_t current_time);
// [no-equivalent: declaration; definition in source section]
//|
//|     // O(1)
//|     [[nodiscard]] TR_CONSTEXPR20 tr_torrent* get(tr_torrent_id_t id) const
//|     {
impl tr_torrents {
    pub fn get(&self, id: tr_torrent_id_t) -> *mut tr_torrent {
//|         auto const uid = static_cast<size_t>(id);
        let uid: usize = id as usize;
//|         return uid >= std::size(by_id_) ? nullptr : by_id_.at(uid);
        return if uid >= self.by_id_.len() { std::ptr::null_mut() } else { self.by_id_[uid] };
//|     }
    } }
//|
//|     // O(log n)
//|     [[nodiscard]] tr_torrent* get(tr_sha1_digest_t const& hash) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] tr_torrent* get(tr_torrent_metainfo const& metainfo) const
//|     {
impl tr_torrents {
    pub fn get__3(&self, metainfo: &tr_torrent_metainfo) -> *mut tr_torrent {
//|         return get(metainfo.info_hash());
        return self.get__2(metainfo.base.info_hash());
//|     }
    } }
//|
//|     // O(n)}
//|     [[nodiscard]] tr_torrent* find_from_obfuscated_hash(tr_sha1_digest_t const& obfuscated_hash) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     // These convenience functions use get(tr_sha1_digest_t const&)
//|     // after parsing the magnet link to get the info hash. If you have
//|     // the info hash already, use get() instead to avoid excess parsing.
//|     [[nodiscard]] tr_torrent* get(std::string_view magnet_link) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     template<typename T>
//|     [[nodiscard]] bool contains(T const& key) const
//|     {
    // [gap: overload dispatch on the template parameter (contains<T>); glue trait tr_torrents__Key]
impl tr_torrents {
    pub fn contains<T: tr_torrents__Key + ?Sized>(&self, key: &T) -> bool {
//|         return get(key) != nullptr;
        return !key.get_from(self).is_null();
//|     }
    } }
//|
//|     [[nodiscard]] std::vector<tr_torrent_id_t> removedSince(time_t timestamp) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto cbegin() const noexcept
//|     {
impl tr_torrents {
    pub fn cbegin(&self) -> usize {
//|         return std::cbegin(by_hash_);
        return 0;
//|     }
    } }
//|     [[nodiscard]] TR_CONSTEXPR20 auto begin() const noexcept
//|     {
impl tr_torrents {
    pub fn begin(&self) -> usize {
//|         return cbegin();
        return self.cbegin();
//|     }
    } }
//|     [[nodiscard]] TR_CONSTEXPR20 auto begin() noexcept
//|     {
impl tr_torrents {
    pub fn begin__2(&mut self) -> usize {
//|         return std::begin(by_hash_);
        return 0;
//|     }
    } }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto cend() const noexcept
//|     {
impl tr_torrents {
    pub fn cend(&self) -> usize {
//|         return std::cend(by_hash_);
        return self.by_hash_.len();
//|     }
    } }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto end() const noexcept
//|     {
impl tr_torrents {
    pub fn end(&self) -> usize {
//|         return cend();
        return self.cend();
//|     }
    } }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto end() noexcept
//|     {
impl tr_torrents {
    pub fn end__2(&mut self) -> usize {
//|         return std::end(by_hash_);
        return self.by_hash_.len();
//|     }
    } }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto size() const noexcept
//|     {
impl tr_torrents {
    pub fn size(&self) -> usize {
//|         return std::size(by_hash_);
        return self.by_hash_.len();
//|     }
    } }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto empty() const noexcept
//|     {
impl tr_torrents {
    pub fn empty(&self) -> bool {
//|         return std::empty(by_hash_);
        return self.by_hash_.is_empty();
//|     }
    } }
//|
//|     [[nodiscard]] auto get_matching(std::function<bool(tr_torrent const*)> pred_in) const
//|     {
impl tr_torrents {
    pub fn get_matching(&self, mut pred_in: Box<dyn FnMut(*const tr_torrent) -> bool>) -> Vec<*mut tr_torrent> {
//|         auto const pred = [&pred_in](tr_torrent const* const tor)
//|         {
        // [deviation: torrents.002]
        let mut pred = |tor: *const tr_torrent| -> bool {
//|             return tor != nullptr && pred_in(tor);
            return !tor.is_null() && pred_in(tor);
//|         };
        };
//|
//|         auto vec = std::vector<tr_torrent*>{};
        let mut vec: Vec<*mut tr_torrent> = Vec::new();
//|         vec.reserve(size());
        vec.reserve(self.size());
//|         std::copy_if(std::begin(by_id_), std::end(by_id_), std::back_inserter(vec), pred);
        vec.extend(self.by_id_[0..self.by_id_.len()].iter().filter(|e| pred(**e as *const tr_torrent)).cloned());
//|         return vec;
        return vec;
//|     }
    } }
//|
//|     [[nodiscard]] auto get_all() const
//|     {
impl tr_torrents {
    pub fn get_all(&self) -> Vec<*mut tr_torrent> {
//|         return get_matching([](tr_torrent const*) { return true; });
        return self.get_matching(Box::new(|_tor: *const tr_torrent| -> bool { return true; }));
//|     }
    } }
//|
//| private:
// [no-equivalent: access specifier]
//|     std::vector<tr_torrent*> by_hash_;
// [no-equivalent: field; see struct tr_torrents below]
//|
//|     // This is a lookup table where by_id_[id]->id() == id.
//|     // There is a small tradeoff here -- lookup is O(1) at the cost
//|     // of a wasted slot in the lookup table whenever a torrent is
//|     // removed. This improves speed for all use cases at the cost of
//|     // wasting a small amount of memory in uncommon use cases, e.g. a
//|     // long-lived session where thousands of torrents are removed.
//|     //
//|     // Insert an empty pointer at by_id_[0] to ensure that the first
//|     // added torrent doesn't get an ID of 0; ie, that every torrent has
//|     // a positive ID number. This constraint isn't needed by libtransmission
//|     // code but the ID is exported in the RPC API to 3rd party clients that
//|     // may be testing for >0 as a validity check.
//|     std::vector<tr_torrent*> by_id_{ nullptr };
// [no-equivalent: field; see struct tr_torrents below]
//|
//|     std::vector<std::pair<tr_torrent_id_t, time_t>> removed_;
// [no-equivalent: field; see struct tr_torrents below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_torrents {
    by_hash_: Vec<*mut tr_torrent>,
    by_id_: Vec<*mut tr_torrent>,
    removed_: Vec<(tr_torrent_id_t, i64)>,
    // [deviation: torrents.003] A91 R3: per id, a share of the torrent's bandwidth node for WebMediator::clamp (Rust-only)
    bandwidth_shares_: Vec<Option<crate::bandwidth::tr_bandwidth_share>>,
}
impl tr_torrents {
    pub fn new() -> Self {
        let mut this = Self {
            by_hash_: Vec::new(),
            by_id_: vec![std::ptr::null_mut()],
            removed_: Vec::new(),
            bandwidth_shares_: Vec::new(),
        };
        this
    }
}
impl Default for tr_torrents {
    fn default() -> Self {
        Self::new()
    }
}
impl tr_torrents {
    pub fn iter(&self) -> std::slice::Iter<'_, *mut tr_torrent> {
        self.by_hash_.iter()
    }
}
pub trait tr_torrents__Key {
    fn get_from(&self, torrents: &tr_torrents) -> *mut tr_torrent;
}
impl tr_torrents__Key for tr_torrent_id_t {
    fn get_from(&self, torrents: &tr_torrents) -> *mut tr_torrent {
        torrents.get(*self)
    }
}
impl tr_torrents__Key for [u8; 20] {
    fn get_from(&self, torrents: &tr_torrents) -> *mut tr_torrent {
        torrents.get__2(self)
    }
}
impl tr_torrents__Key for tr_torrent_metainfo {
    fn get_from(&self, torrents: &tr_torrents) -> *mut tr_torrent {
        torrents.get__3(self)
    }
}
impl tr_torrents__Key for [u8] {
    fn get_from(&self, torrents: &tr_torrents) -> *mut tr_torrent {
        torrents.get__4(self)
    }
}

//@ upstream: libtransmission/torrents.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/magnet-metainfo.h"
use crate::magnet_metainfo::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/torrents.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| constexpr struct
//| {
//|     bool operator()(tr_sha1_digest_t const& a, tr_sha1_digest_t const& b) const
//|     {
impl CompareTorrentByHash__Type {
    pub fn operator_call(&self, a: &tr_sha1_digest_t, b: &tr_sha1_digest_t) -> bool {
//|         return a < b;
        return a < b;
//|     }
    } }
//|
//|     bool operator()(tr_torrent const* a, tr_torrent const* b) const
//|     {
impl CompareTorrentByHash__Type {
    pub fn operator_call__2(&self, a: *const tr_torrent, b: *const tr_torrent) -> bool {
//|         return (*this)(a->info_hash(), b->info_hash());
        // SAFETY: a and b point to live torrents, as upstream dereferences them
        return unsafe { self.operator_call((*a).info_hash(), (*b).info_hash()) };
//|     }
    } }
//|
//|     bool operator()(tr_torrent const* a, tr_sha1_digest_t const& b) const
//|     {
impl CompareTorrentByHash__Type {
    pub fn operator_call__3(&self, a: *const tr_torrent, b: &tr_sha1_digest_t) -> bool {
//|         return (*this)(a->info_hash(), b);
        // SAFETY: a points to a live torrent, as upstream dereferences it
        return unsafe { self.operator_call((*a).info_hash(), b) };
//|     }
    } }
//|
//|     bool operator()(tr_sha1_digest_t const& a, tr_torrent const* b) const
//|     {
impl CompareTorrentByHash__Type {
    pub fn operator_call__4(&self, a: &tr_sha1_digest_t, b: *const tr_torrent) -> bool {
//|         return (*this)(a, b->info_hash());
        // SAFETY: b points to a live torrent, as upstream dereferences it
        return unsafe { self.operator_call(a, (*b).info_hash()) };
//|     }
    } }
//| } CompareTorrentByHash{};
// [gap: anonymous struct type named after its member]
struct CompareTorrentByHash__Type;
const CompareTorrentByHash: CompareTorrentByHash__Type = CompareTorrentByHash__Type;
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_torrent* tr_torrents::get(std::string_view magnet_link) const
//| {
impl tr_torrents {
    pub fn get__4(&self, magnet_link: &[u8]) -> *mut tr_torrent {
//|     auto magnet = tr_magnet_metainfo{};
        let mut magnet = tr_magnet_metainfo::new();
//|     return magnet.parseMagnet(magnet_link) ? get(magnet.info_hash()) : nullptr;
        return if magnet.parseMagnet(magnet_link, None) { self.get__2(magnet.info_hash()) } else { std::ptr::null_mut() };
//| }
    } }
//|
//| tr_torrent* tr_torrents::get(tr_sha1_digest_t const& hash) const
//| {
impl tr_torrents {
    pub fn get__2(&self, hash: &tr_sha1_digest_t) -> *mut tr_torrent {
//|     auto [begin, end] = std::equal_range(std::cbegin(by_hash_), std::cend(by_hash_), hash, CompareTorrentByHash);
        let (begin, end): (usize, usize) = (self.by_hash_.partition_point(|e| CompareTorrentByHash.operator_call__3(*e as *const tr_torrent, hash)), self.by_hash_.partition_point(|e| !CompareTorrentByHash.operator_call__4(hash, *e as *const tr_torrent)));
//|     return begin == end ? nullptr : *begin;
        return if begin == end { std::ptr::null_mut() } else { self.by_hash_[begin] };
//| }
    } }
//|
//| tr_torrent* tr_torrents::find_from_obfuscated_hash(tr_sha1_digest_t const& obfuscated_hash) const
//| {
impl tr_torrents {
    pub fn find_from_obfuscated_hash(&self, obfuscated_hash: &tr_sha1_digest_t) -> *mut tr_torrent {
//|     for (auto* const tor : *this)
//|     {
        for tor in self.iter().copied() {
//|         if (tor->obfuscated_hash_equals(obfuscated_hash))
//|         {
            // SAFETY: tor is a live torrent of this set, as upstream dereferences it
            if unsafe { (*tor).obfuscated_hash_equals(obfuscated_hash) } {
//|             return tor;
                return tor;
//|         }
            }
//|     }
        }
//|
//|     return nullptr;
        return std::ptr::null_mut();
//| }
    } }
//|
//| tr_torrent_id_t tr_torrents::add(tr_torrent* tor)
//| {
impl tr_torrents {
    pub fn add(&mut self, tor: *mut tr_torrent) -> tr_torrent_id_t {
//|     auto const id = static_cast<tr_torrent_id_t>(std::size(by_id_));
        let id: tr_torrent_id_t = self.by_id_.len() as tr_torrent_id_t;
//|     by_id_.push_back(tor);
        self.by_id_.push(tor);
//|     by_hash_.insert(std::lower_bound(std::begin(by_hash_), std::end(by_hash_), tor, CompareTorrentByHash), tor);
        let pos: usize = self.by_hash_.partition_point(|e| CompareTorrentByHash.operator_call__2(*e as *const tr_torrent, tor as *const tr_torrent));
        self.by_hash_.insert(pos, tor);
//|     return id;
        return id;
//| }
    } }
//|
//| void tr_torrents::remove(tr_torrent const* tor, time_t current_time)
//| {
impl tr_torrents {
    pub fn remove(&mut self, tor: &tr_torrent, current_time: i64) {
//|     TR_ASSERT(tor != nullptr);
        // BUG-13: `tor` is a reference, so the `tor != nullptr` assert is the type.
//|     TR_ASSERT(get(tor->id()) == tor);
        let tor_id: tr_torrent_id_t = tor.id();
        let tor: *const tr_torrent = tor;
        TR_ASSERT!(self.get(tor_id) == tor as *mut tr_torrent);

//|
//|     by_id_[tor->id()] = nullptr;
        self.by_id_[tor_id as usize] = std::ptr::null_mut();
        // [deviation: torrents.003] the bandwidth share leaves with the table entry (same call, same session lock)
        if let Some(share) = self.bandwidth_shares_.get_mut(tor_id as usize) { *share = None; }
//|     auto const [begin, end] = std::equal_range(std::begin(by_hash_), std::end(by_hash_), tor, CompareTorrentByHash);
        let (begin, end): (usize, usize) = (self.by_hash_.partition_point(|e| CompareTorrentByHash.operator_call__2(*e as *const tr_torrent, tor)), self.by_hash_.partition_point(|e| !CompareTorrentByHash.operator_call__2(tor, *e as *const tr_torrent)));
//|     by_hash_.erase(begin, end);
        self.by_hash_.drain(begin..end);
//|     removed_.emplace_back(tor->id(), current_time);
        self.removed_.push((tor_id, current_time));
//| }
    } }
// [deviation: torrents.003] A91 R3 (BUG-94), Rust-only: the table keeps a share of each torrent's bandwidth node, so the
// curl thread's WebMediator::clamp reads no byte of the torrent (upstream reads it through get(id)). Both functions run
// under the session lock: addTorrent writes, remove clears, WebMediator::clamp reads.
impl tr_torrents {
    /// Registers the bandwidth share of the torrent `add` gave `id` (tr_session::addTorrent, right after `add`).
    pub(crate) fn set_bandwidth_share(&mut self, id: tr_torrent_id_t, share: crate::bandwidth::tr_bandwidth_share) {
        let Ok(uid) = usize::try_from(id) else { return };
        if uid >= self.bandwidth_shares_.len() { self.bandwidth_shares_.resize_with(uid + 1, || None); }
        if let Some(slot) = self.bandwidth_shares_.get_mut(uid) { *slot = Some(share); }
    }
    /// The bandwidth share of torrent `id`; `None` where `get(id)` is null (unknown or removed id).
    pub(crate) fn bandwidth_share(&self, id: tr_torrent_id_t) -> Option<crate::bandwidth::tr_bandwidth_share> {
        self.bandwidth_shares_.get(id as usize)?.clone()
    }
}
//|
//| std::vector<tr_torrent_id_t> tr_torrents::removedSince(time_t timestamp) const
//| {
impl tr_torrents {
    pub fn removedSince(&self, timestamp: i64) -> Vec<tr_torrent_id_t> {
//|     auto ids = std::vector<tr_torrent_id_t>{};
        let mut ids: Vec<tr_torrent_id_t> = Vec::new();
//|     ids.reserve(std::size(removed_));
        ids.reserve(self.removed_.len());
//|
//|     for (auto const& [id, removed_at] : removed_)
//|     {
        for &(id, removed_at) in self.removed_.iter() {
//|         if (removed_at >= timestamp)
//|         {
            if removed_at >= timestamp {
//|             ids.emplace_back(id);
                ids.push(id);
//|         }
            }
//|     }
        }
//|
//|     std::sort(std::begin(ids), std::end(ids));
        ids.sort_unstable_by(|a, b| a.cmp(b));
//|     ids.erase(std::unique(std::begin(ids), std::end(ids)), std::end(ids));
        ids.dedup();
//|     return ids;
        return ids;
//| }
    } }
