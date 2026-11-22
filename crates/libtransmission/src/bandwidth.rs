use crate::*;
//@ upstream: libtransmission/bandwidth.h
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
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // for std::move()
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/values.h"
use crate::values::*;
//|
//| class tr_peerIo;
// [no-equivalent: forward declaration]
use crate::peer_io::*;
use std::sync::Arc;
//|
//| /**
//|  * @addtogroup networked_io Networked IO
//|  * @{
//|  */
//|
//| struct tr_bandwidth_limits
//| {
//|     libtransmission::Values::Speed up_limit;
// [no-equivalent: field; see struct tr_bandwidth_limits below]
//|     libtransmission::Values::Speed down_limit;
// [no-equivalent: field; see struct tr_bandwidth_limits below]
//|     bool up_limited = false;
// [no-equivalent: field; see struct tr_bandwidth_limits below]
//|     bool down_limited = false;
// [no-equivalent: field; see struct tr_bandwidth_limits below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct tr_bandwidth_limits {
    pub up_limit: Speed,
    pub down_limit: Speed,
    pub up_limited: bool,
    pub down_limited: bool,
}
impl tr_bandwidth_limits {
    pub fn new() -> Self {
        Self::default()
    }
}
//|
//| /**
//|  * `tr_bandwidth` is an object for measuring and constraining bandwidth speeds.
//|  *
//|  * `tr_bandwidth` objects can be "stacked" so that a peer can be made to obey
//|  * multiple constraints (for example, obeying the global speed limit and a
//|  * per-torrent speed limit).
//|  *
//|  * HIERARCHY
//|  *
//|  *   Transmission's bandwidth hierarchy is a tree.
//|  *   At the top is the global bandwidth object owned by `tr_session`.
//|  *   Its children are per-torrent bandwidth objects owned by `tr_torrent`.
//|  *   Underneath those are per-peer bandwidth objects owned by `tr_peer`.
//|  *
//|  *   `tr_session` also owns a `tr_handshake`'s bandwidths, so that the handshake
//|  *   I/O can be counted in the global raw totals. When the handshake is done,
//|  *   the bandwidth's ownership passes to a `tr_peer`.
//|  *
//|  * MEASURING
//|  *
//|  *   When you ask a bandwidth object for its speed, it gives the speed of the
//|  *   subtree underneath it as well. So you can get Transmission's overall
//|  *   speed by querying `tr_session`'s bandwidth, per-torrent speeds by asking
//|  *   `tr_torrent`'s bandwidth, and per-peer speeds by asking `tr_peer`'s bandwidth.
//|  *
//|  * CONSTRAINING
//|  *
//|  *   Call `tr_bandwidth::allocate()` periodically. `tr_bandwidth` knows its current
//|  *   speed and will decide how many bytes to make available over the
//|  *   user-specified period to reach the user-specified desired speed.
//|  *   If appropriate, it notifies its peer-ios that new bandwidth is available.
//|  *
//|  *   `tr_bandwidth::allocate()` operates on the `tr_bandwidth` subtree, so usually
//|  *   you'll only need to invoke it for the top-level `tr_session` bandwidth.
//|  *
//|  *   The peer-ios all have a pointer to their associated `tr_bandwidth` object,
//|  *   and call `tr_bandwidth::clamp()` before performing I/O to see how much
//|  *   bandwidth they can safely use.
//|  */
//| struct tr_bandwidth
//| {
//| private:
// [no-equivalent: access specifier]
//|     using Speed = libtransmission::Values::Speed;
pub type tr_bandwidth__Speed = Speed;
//|
//|     static constexpr auto HistoryMSec = 2000U;
impl tr_bandwidth {
    const HistoryMSec: u32 = 2000;
}
//|     static constexpr auto GranularityMSec = 250U;
impl tr_bandwidth {
    const GranularityMSec: u32 = 250;
}
//|     static constexpr auto HistorySize = HistoryMSec / GranularityMSec;
impl tr_bandwidth {
    const HistorySize: u32 = Self::HistoryMSec / Self::GranularityMSec;
}
//|
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_bandwidth(tr_bandwidth* parent, bool is_group = false);
// [no-equivalent: declaration; definition in source section]
//|
//|     explicit tr_bandwidth(bool is_group = false)
//|         : tr_bandwidth{ nullptr, is_group }
//|     {
impl tr_bandwidth {
    pub fn new__2(is_group: bool) -> Box<Self> {
        let this = Self::new(None, is_group);
//|     }
        this
    }
}
//|
//|     ~tr_bandwidth() noexcept
//|     {
impl Drop for Node {
    fn drop(&mut self) {
//|         deparent();
        self.deparent();
//|     }
    }
}
//|
//|     tr_bandwidth& operator=(tr_bandwidth&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_bandwidth& operator=(tr_bandwidth) = delete;
// [no-equivalent: deleted special member]
//|     tr_bandwidth(tr_bandwidth&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_bandwidth(tr_bandwidth&) = delete;
// [no-equivalent: deleted special member]
//|
//|     /**
//|      * @brief Sets the peer. nullptr is allowed.
//|      */
//|     void set_peer(std::weak_ptr<tr_peerIo> peer) noexcept
//|     {
impl tr_bandwidth {
    pub fn set_peer(&mut self, peer: shim::WeakPtr<tr_peerIo>) {
//|         peer_ = std::move(peer);
        *self.node.peer_.lock().unwrap() = peer;
//|     }
    }
}
//|
//|     /**
//|      * @brief Notify the bandwidth object that some of its allocated bandwidth has been consumed.
//|      * This is is usually invoked by the peer-io after a read or write.
//|      */
//|     void notify_bandwidth_consumed(tr_direction dir, size_t byte_count, bool is_piece_data, uint64_t now);
// [no-equivalent: declaration; definition in source section]
//|
//|     /**
//|      * @brief allocate the next `period_msec`'s worth of bandwidth for the peer-ios to consume
//|      */
//|     void allocate(uint64_t period_msec);
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_parent(tr_bandwidth* new_parent);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto get_priority() const noexcept
//|     {
impl tr_bandwidth {
    pub fn get_priority(&self) -> tr_priority_t {
//|         return priority_;
        return *self.node.priority_.lock().unwrap();
//|     }
    }
}
//|
//|     constexpr void set_priority(tr_priority_t prio) noexcept
//|     {
impl tr_bandwidth {
    pub fn set_priority(&mut self, prio: tr_priority_t) {
//|         priority_ = prio;
        *self.node.priority_.lock().unwrap() = prio;
//|     }
    }
}
//|
//|     /**
//|      * @brief clamps `byte_count` down to a number that this bandwidth will allow to be consumed
//|      */
//|     [[nodiscard]] size_t clamp(tr_direction dir, size_t byte_count) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     /** @brief Get the raw total of bytes read or sent by this bandwidth subtree. */
//|     [[nodiscard]] auto get_raw_speed(uint64_t const now, tr_direction const dir) const
//|     {
impl tr_bandwidth {
    pub fn get_raw_speed(&self, now: u64, dir: tr_direction) -> tr_bandwidth__Speed {
//|         TR_ASSERT(tr_isDirection(dir));
        TR_ASSERT!(tr_isDirection(dir));
//|
//|         return get_speed(band_[dir].raw_, HistoryMSec, now);
        // [deviation: bandwidth.002]
        return self.node.with_band(dir, |band| Self::get_speed(&mut band.raw_, Self::HistoryMSec, now));
//|     }
    }
}
//|
//|     /** @brief Get the number of piece data bytes read or sent by this bandwidth subtree. */
//|     [[nodiscard]] auto get_piece_speed(uint64_t const now, tr_direction const dir) const
//|     {
impl tr_bandwidth {
    pub fn get_piece_speed(&self, now: u64, dir: tr_direction) -> tr_bandwidth__Speed {
//|         TR_ASSERT(tr_isDirection(dir));
        TR_ASSERT!(tr_isDirection(dir));
//|
//|         return get_speed(band_[dir].piece_, HistoryMSec, now);
        // [deviation: bandwidth.002]
        return self.node.with_band(dir, |band| Self::get_speed(&mut band.piece_, Self::HistoryMSec, now));
//|     }
    }
}
//|
//|     /**
//|      * @brief Set the desired speed for this bandwidth subtree.
//|      * @see `tr_bandwidth::allocate`
//|      * @see `tr_bandwidth::getDesiredSpeed`
//|      */
//|     constexpr bool set_desired_speed(tr_direction dir, Speed desired_speed)
//|     {
impl tr_bandwidth {
    // [deviation: bandwidth.011] RW-19d: `&self`; the band is behind its mutex (bandwidth.002)
    pub fn set_desired_speed(&self, dir: tr_direction, desired_speed: tr_bandwidth__Speed) -> bool {
//|         auto& value = band_[dir].desired_speed_;
        // [deviation: bandwidth.002]
        let mut band_guard = self.node.band_.lock().unwrap();
        let value = &mut band_guard[dir as usize].desired_speed_;
//|         auto const did_change = desired_speed != value;
        let did_change = set_if_changed(value, desired_speed);
//|         value = desired_speed;
//|         return did_change;
        return did_change;
//|     }
    }
}
//|
//|     /**
//|      * @brief Get the desired speed for the bandwidth subtree.
//|      * @see `tr_bandwidth::setDesiredSpeed`
//|      */
//|     [[nodiscard]] constexpr auto get_desired_speed(tr_direction dir) const
//|     {
impl tr_bandwidth {
    pub fn get_desired_speed(&self, dir: tr_direction) -> tr_bandwidth__Speed {
//|         return band_[dir].desired_speed_;
        // [deviation: bandwidth.002]
        return self.node.with_band(dir, |band| band.desired_speed_);
//|     }
    }
}
//|
//|     [[nodiscard]] bool is_maxed_out(tr_direction dir, uint64_t now_msec) const noexcept
//|     {
impl tr_bandwidth {
    pub fn is_maxed_out(&self, dir: tr_direction, now_msec: u64) -> bool {
//|         if (!is_limited(dir))
//|         {
        if !self.is_limited(dir) {
//|             return false;
            return false;
//|         }
        }
//|
//|         auto const got = get_raw_speed(now_msec, dir);
        let got = self.get_raw_speed(now_msec, dir);
//|         auto const want = get_desired_speed(dir);
        let want = self.get_desired_speed(dir);
//|         return got >= want;
        return got >= want;
//|     }
    }
}
//|
//|     /**
//|      * @brief Set whether or not this bandwidth should throttle its peer-io's speeds
//|      */
//|     constexpr bool set_limited(tr_direction dir, bool is_limited)
//|     {
impl tr_bandwidth {
    // [deviation: bandwidth.011] RW-19d: `&self`; the band is behind its mutex (bandwidth.002)
    pub fn set_limited(&self, dir: tr_direction, is_limited: bool) -> bool {
//|         auto& value = band_[dir].is_limited_;
        // [deviation: bandwidth.002]
        let mut band_guard = self.node.band_.lock().unwrap();
        let value = &mut band_guard[dir as usize].is_limited_;
//|         auto const did_change = is_limited != value;
        let did_change = set_if_changed(value, is_limited);
//|         value = is_limited;
//|         return did_change;
        return did_change;
//|     }
    }
}
//|
//|     /**
//|      * @return nonzero if this bandwidth throttles its peer-ios speeds
//|      */
//|     [[nodiscard]] constexpr bool is_limited(tr_direction dir) const noexcept
//|     {
impl tr_bandwidth {
    pub fn is_limited(&self, dir: tr_direction) -> bool {
//|         return band_[dir].is_limited_;
        // [deviation: bandwidth.002]
        return self.node.with_band(dir, |band| band.is_limited_);
//|     }
    }
}
//|
//|     /**
//|      * Almost all the time we do want to honor a parents' bandwidth cap, so that
//|      * (for example) a peer is constrained by a per-torrent cap and the global cap.
//|      * But when we set a torrent's speed mode to `TR_SPEEDLIMIT_UNLIMITED`, then
//|      * in that particular case we want to ignore the global speed limit...
//|      */
//|     constexpr bool honor_parent_limits(tr_direction direction, bool is_enabled)
//|     {
impl tr_bandwidth {
    pub fn honor_parent_limits(&mut self, direction: tr_direction, is_enabled: bool) -> bool {
//|         auto& value = band_[direction].honor_parent_limits_;
        // [deviation: bandwidth.002]
        let mut band_guard = self.node.band_.lock().unwrap();
        let value = &mut band_guard[direction as usize].honor_parent_limits_;
//|         auto const did_change = is_enabled != value;
        let did_change = set_if_changed(value, is_enabled);
//|         value = is_enabled;
//|         return did_change;
        return did_change;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool are_parent_limits_honored(tr_direction direction) const
//|     {
impl tr_bandwidth {
    pub fn are_parent_limits_honored(&self, direction: tr_direction) -> bool {
//|         return band_[direction].honor_parent_limits_;
        // [deviation: bandwidth.002]
        return self.node.with_band(direction, |band| band.honor_parent_limits_);
//|     }
    }
}
//|
//|     [[nodiscard]] tr_bandwidth_limits get_limits() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_limits(tr_bandwidth_limits const& limits);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     struct RateControl
//|     {
//|         std::array<uint64_t, HistorySize> date_;
// [no-equivalent: field; see struct tr_bandwidth__RateControl below]
//|         std::array<size_t, HistorySize> size_;
// [no-equivalent: field; see struct tr_bandwidth__RateControl below]
//|         uint64_t cache_time_;
// [no-equivalent: field; see struct tr_bandwidth__RateControl below]
//|         Speed cache_val_;
// [no-equivalent: field; see struct tr_bandwidth__RateControl below]
//|         int newest_;
// [no-equivalent: field; see struct tr_bandwidth__RateControl below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct tr_bandwidth__RateControl {
    date_: [u64; tr_bandwidth::HistorySize as usize],
    size_: [usize; tr_bandwidth::HistorySize as usize],
    cache_time_: u64,
    cache_val_: tr_bandwidth__Speed,
    newest_: i32,
}
impl tr_bandwidth__RateControl {
    pub fn new() -> Self {
        Self::default()
    }
}
//|
//|     struct Band
//|     {
//|         RateControl raw_;
// [no-equivalent: field; see struct tr_bandwidth__Band below]
//|         RateControl piece_;
// [no-equivalent: field; see struct tr_bandwidth__Band below]
//|         size_t bytes_left_;
// [no-equivalent: field; see struct tr_bandwidth__Band below]
//|         Speed desired_speed_;
// [no-equivalent: field; see struct tr_bandwidth__Band below]
//|         bool is_limited_ = false;
// [no-equivalent: field; see struct tr_bandwidth__Band below]
//|         bool honor_parent_limits_ = true;
// [no-equivalent: field; see struct tr_bandwidth__Band below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_bandwidth__Band {
    raw_: tr_bandwidth__RateControl,
    piece_: tr_bandwidth__RateControl,
    bytes_left_: usize,
    desired_speed_: tr_bandwidth__Speed,
    is_limited_: bool,
    honor_parent_limits_: bool,
}
impl tr_bandwidth__Band {
    pub fn new() -> Self {
        Self { raw_: Default::default(), piece_: Default::default(), bytes_left_: 0, desired_speed_: Default::default(), is_limited_: false, honor_parent_limits_: true }
    }
}
impl Default for tr_bandwidth__Band {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     static Speed get_speed(RateControl& r, unsigned int interval_msec, uint64_t now);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto* parent() noexcept
//|     {
// [no-equivalent: parent() had no caller; the link is read through Node::parent_node]
//|         return parent_;
//|     }
//|
//|     void deparent() noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     static void notify_bandwidth_consumed_bytes(uint64_t now, RateControl& r, size_t size);
// [no-equivalent: declaration; definition in source section]
//|
//|     static void phase_one(std::vector<tr_peerIo*>& peers, tr_direction dir);
// [no-equivalent: declaration; definition in source section]
//|
//|     void allocate_bandwidth(
//|         tr_priority_t parent_priority,
//|         uint64_t period_msec,
//|         std::vector<std::shared_ptr<tr_peerIo>>& peer_pool);
// [no-equivalent: declaration; definition in source section]
//|
//|     mutable std::array<Band, 2> band_ = {};
// [no-equivalent: field; see struct tr_bandwidth below]
//|     std::vector<tr_bandwidth*> children_;
// [no-equivalent: field; see struct tr_bandwidth below]
//|     tr_bandwidth* parent_ = nullptr;
// [no-equivalent: field; see struct tr_bandwidth below]
//|     std::weak_ptr<tr_peerIo> peer_;
// [no-equivalent: field; see struct tr_bandwidth below]
//|     tr_priority_t priority_;
// [no-equivalent: field; see struct tr_bandwidth below]
//| };
/// Cheap handle to a bandwidth node. The node lives in an `Arc`; parent and child links are `Weak`, so a node
/// that outlives its parent is simply unparented and moving or dropping a handle never leaves a dangling link.
pub struct tr_bandwidth {
    node: Arc<Node>,
}
/// Shared state of one bandwidth node.
struct Node {
    // [deviation: bandwidth.002]
    // [deviation: bandwidth.006]
    band_: std::sync::Mutex<[tr_bandwidth__Band; 2]>,
    links_: std::sync::Mutex<Links>,
    peer_: std::sync::Mutex<shim::WeakPtr<tr_peerIo>>,
    priority_: std::sync::Mutex<tr_priority_t>,
}
#[derive(Default)]
struct Links {
    children_: Vec<std::sync::Weak<Node>>,
    parent_: std::sync::Weak<Node>,
}
// [deviation: bandwidth.007] [deviation: bandwidth.010]
/// Sets `slot` to `value` and says whether that changed it (the body of the three `set_*` of the bandwidth).
fn set_if_changed<T: PartialEq>(slot: &mut T, value: T) -> bool {
    let did_change = *slot != value;
    *slot = value;
    did_change
}
impl Node {
    /// Runs `f` on the band of `dir` under the band lock.
    fn with_band<R>(&self, dir: tr_direction, f: impl FnOnce(&mut tr_bandwidth__Band) -> R) -> R {
        f(&mut self.band_.lock().unwrap()[dir as usize])
    }
    fn parent_node(&self) -> Option<Arc<Node>> {
        self.links_.lock().unwrap().parent_.upgrade()
    }
    fn live_children(&self) -> Vec<Arc<Node>> {
        self.links_.lock().unwrap().children_.iter().filter_map(|c| c.upgrade()).collect()
    }
}
impl tr_bandwidth {
    /// True if this node is linked under a live parent.
    pub(crate) fn is_parented(&self) -> bool {
        self.node.parent_node().is_some()
    }
    /// Number of live children.
    pub(crate) fn child_count(&self) -> usize {
        self.node.live_children().len()
    }
    /// True if `other` is this node's parent.
    pub(crate) fn has_parent(&self, other: &tr_bandwidth) -> bool {
        self.node.parent_node().is_some_and(|p| Arc::ptr_eq(&p, &other.node))
    }
}
// [deviation: torrents.003]
/// A91 R3 (BUG-94), Rust-only: a second owner of one torrent's bandwidth node, kept in the session's torrent table so
/// `tr_session::WebMediator::clamp` (curl thread) clamps that node without reading any byte of the torrent. It exposes
/// `clamp` only: that reads the node's `band_` and `links_` (both `Mutex`), never `peer_` (not thread-safe).
pub(crate) struct tr_bandwidth_share(tr_bandwidth);
impl Clone for tr_bandwidth_share {
    fn clone(&self) -> Self {
        Self(tr_bandwidth { node: self.0.node.clone() })
    }
}
impl std::fmt::Debug for tr_bandwidth_share {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("tr_bandwidth_share")
    }
}
impl tr_bandwidth_share {
    /// `tr_bandwidth::clamp` of the shared node.
    pub(crate) fn clamp(&self, dir: tr_direction, byte_count: usize) -> usize {
        self.0.clamp(dir, byte_count)
    }
    /// True if this share and `bandwidth` are the same node (tests only).
    #[cfg(test)]
    pub(crate) fn is_node_of(&self, bandwidth: &tr_bandwidth) -> bool {
        Arc::ptr_eq(&self.0.node, &bandwidth.node)
    }
}
impl tr_bandwidth {
    /// A share of this node (`tr_bandwidth` itself has no `Clone`, as upstream deletes its copy constructor).
    pub(crate) fn share(&self) -> tr_bandwidth_share {
        tr_bandwidth_share(tr_bandwidth { node: self.node.clone() })
    }
}
//|
//| /* @} */
//|
//| constexpr auto tr_isPriority(tr_priority_t p)
//| {
pub fn tr_isPriority(p: tr_priority_t) -> bool {
//|     return p == TR_PRI_LOW || p == TR_PRI_NORMAL || p == TR_PRI_HIGH;
    return p == TR_PRI_LOW || p == TR_PRI_NORMAL || p == TR_PRI_HIGH;
//| }
}
//@ upstream: libtransmission/bandwidth.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <initializer_list>
// [no-equivalent: #include of C++ standard library]
//| #include <limits>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // for std::swap()
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/bandwidth.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/peer-io.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
// [no-equivalent: already imported]
//| #include "libtransmission/utils.h" // tr_time_msec()
use crate::utils::*;
//| #include "libtransmission/values.h"
// [no-equivalent: already imported]
//|
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| Speed tr_bandwidth::get_speed(RateControl& r, unsigned int interval_msec, uint64_t now)
//| {
impl tr_bandwidth {
    fn get_speed(r: &mut tr_bandwidth__RateControl, interval_msec: u32, mut now: u64) -> tr_bandwidth__Speed {
//|     if (now == 0U)
//|     {
        if now == 0 {
//|         now = tr_time_msec();
            now = tr_time_msec();
//|     }
        }
//|
//|     if (now != r.cache_time_)
//|     {
        if now != r.cache_time_ {
//|         uint64_t bytes = 0U;
            let mut bytes: u64 = 0;
//|         uint64_t const cutoff = now - interval_msec;
            // [upstream-bug: UB-bandwidth-001]
            // [deviation: bandwidth.008]
            let cutoff: u64 = now.saturating_sub(interval_msec as u64);
//|
//|         for (int i = r.newest_; r.date_[i] > cutoff;)
//|         {
            { let mut i: i32 = r.newest_; while r.date_[i as usize] > cutoff {
//|             bytes += r.size_[i];
                bytes = bytes.wrapping_add(r.size_[i as usize] as u64);
//|
//|             if (--i == -1)
//|             {
                i -= 1;
                if i == -1 {
//|                 i = HistorySize - 1; /* circular history */
                    i = (Self::HistorySize.wrapping_sub(1)) as i32;
//|             }
                }
//|
//|             if (i == r.newest_)
//|             {
                if i == r.newest_ {
//|                 break; /* we've come all the way around */
                    break;
//|             }
                }
//|         }
            } }
//|
//|         r.cache_val_ = Speed{ bytes * 1000U / interval_msec, Speed::Units::Byps };
            r.cache_val_ = tr_bandwidth__Speed::new__2(bytes.wrapping_mul(1000) / (interval_msec as u64), SpeedUnits::Byps);
//|         r.cache_time_ = now;
            r.cache_time_ = now;
//|     }
        }
//|
//|     return r.cache_val_;
        return r.cache_val_;
//| }
    }
}
//|
//| void tr_bandwidth::notify_bandwidth_consumed_bytes(uint64_t const now, RateControl& r, size_t size)
//| {
impl tr_bandwidth {
    fn notify_bandwidth_consumed_bytes(now: u64, r: &mut tr_bandwidth__RateControl, size: usize) {
//|     if (r.date_[r.newest_] + GranularityMSec >= now)
//|     {
        if r.date_[r.newest_ as usize].wrapping_add(Self::GranularityMSec as u64) >= now {
//|         r.size_[r.newest_] += size;
            r.size_[r.newest_ as usize] = r.size_[r.newest_ as usize].wrapping_add(size);
//|     }
        } else {
//|     else
//|     {
//|         if (++r.newest_ == HistorySize)
//|         {
            r.newest_ += 1;
            if (r.newest_ as u32) == Self::HistorySize {
//|             r.newest_ = 0;
                r.newest_ = 0;
//|         }
            }
//|
//|         r.date_[r.newest_] = now;
            r.date_[r.newest_ as usize] = now;
//|         r.size_[r.newest_] = size;
            r.size_[r.newest_ as usize] = size;
//|     }
        }
//|
//|     /* invalidate cache_val*/
//|     r.cache_time_ = 0U;
        r.cache_time_ = 0;
//| }
    }
}
//|
//| // ---
//|
//| tr_bandwidth::tr_bandwidth(tr_bandwidth* parent, bool is_group)
//|     : priority_(is_group ? std::numeric_limits<tr_priority_t>::max() : TR_PRI_NORMAL)
//| {
impl tr_bandwidth {
    pub fn new(parent: Option<&mut tr_bandwidth>, is_group: bool) -> Box<Self> {
        Self::new_shared(parent.as_deref(), is_group)
    }
    /// `new` for a parent that is only borrowed shared (the tree needs no exclusive access to link a child).
    pub fn new_shared(parent: Option<&tr_bandwidth>, is_group: bool) -> Box<Self> {
        // [deviation: bandwidth.007]
        let this = Box::new(Self {
            node: Arc::new(Node {
                // [deviation: bandwidth.002]
                // [deviation: bandwidth.006]
                band_: std::sync::Mutex::new([tr_bandwidth__Band::new(), tr_bandwidth__Band::new()]),
                links_: std::sync::Mutex::new(Links::default()),
                peer_: std::sync::Mutex::new(shim::WeakPtr::default()),
                priority_: std::sync::Mutex::new(if is_group { tr_priority_t(i8::MAX) } else { TR_PRI_NORMAL }),
            }),
        });
//|     set_parent(parent);
        this.set_parent_shared(parent);
//| }
        this
    }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace deparent_helpers
//| {
mod deparent_helpers {
    use super::*;
//| void remove_child(std::vector<tr_bandwidth*>& v, tr_bandwidth* remove_me) noexcept
//| {
pub fn remove_child(v: &mut Vec<std::sync::Weak<Node>>, remove_me: *const Node) {
//|     // the list isn't sorted -- so instead of erase()ing `it`,
//|     // do the cheaper option of overwriting it with the final item
//|     if (auto it = std::find(std::begin(v), std::end(v), remove_me); it != std::end(v))
//|     {
        { let it: usize = match v.iter().position(|x| std::ptr::eq(x.as_ptr(), remove_me)) { Some(i) => i, None => v.len() }; if it != v.len() {
//|         std::swap(*it, v.back());
            let last = v.len().wrapping_sub(1);
            v.swap(it, last);
//|         v.pop_back();
            v.pop();
//|     }
        } }
//| }
}
//| } // namespace deparent_helpers
}
// [no-equivalent: anonymous namespace; items are private]
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_bandwidth::deparent() noexcept
//| {
impl Node {
    fn deparent(&self) {
//|     using namespace deparent_helpers;
// [no-equivalent: using-directive]
//|
//|     if (parent_ == nullptr)
//|     {
        let parent = std::mem::take(&mut self.links_.lock().unwrap().parent_);
        let Some(parent) = parent.upgrade() else {
//|         return;
            return;
//|     }
        };
//|
//|     remove_child(parent_->children_, this);
        // [deviation: bandwidth.007]
        {
            let mut links = parent.links_.lock().unwrap();
            deparent_helpers::remove_child(&mut links.children_, self as *const Node);
            links.children_.retain(|c| c.strong_count() > 0);
        }
//|     parent_ = nullptr;
//| }
    }
}
impl tr_bandwidth {
    fn deparent(&mut self) {
        self.node.deparent();
    }
}
//|
//| void tr_bandwidth::set_parent(tr_bandwidth* new_parent)
//| {
impl tr_bandwidth {
    pub(crate) fn set_parent(&mut self, new_parent: Option<&mut tr_bandwidth>) {
        self.set_parent_shared(new_parent.as_deref());
    }
    pub(crate) fn set_parent_shared(&self, new_parent: Option<&tr_bandwidth>) {
//|     TR_ASSERT(this != new_parent);
        TR_ASSERT!(new_parent.map_or(true, |p| !Arc::ptr_eq(&p.node, &self.node)));
//|
//|     deparent();
        self.node.deparent();
//|
//|     if (new_parent != nullptr)
//|     {
        if let Some(new_parent) = new_parent {
//| #ifdef TR_ENABLE_ASSERTS
// [no-equivalent: preprocessor directive]
//|         TR_ASSERT(new_parent->parent_ != this);
            // [upstream-bug: UB-bandwidth-002]
            // [deviation: bandwidth.009]
            // Walk the whole parent chain of new_parent: linking self under a descendant of self would form a cycle.
            {
                let mut cur: Option<Arc<Node>> = Some(new_parent.node.clone());
                while let Some(node) = cur {
                    if Arc::ptr_eq(&node, &self.node) {
                        // refuse the link: the node stays unparented (tr_assert_report would abort the process)
                        return;
                    }
                    cur = node.parent_node();
                }
            }
//|         auto& children = new_parent->children_;
            let mut children = new_parent.node.links_.lock().unwrap();
//|         TR_ASSERT(std::find(std::begin(children), std::end(children), this) == std::end(children)); // not already there
            #[cfg(debug_assertions)]
            TR_ASSERT!(!children.children_.iter().any(|c| std::ptr::eq(c.as_ptr(), Arc::as_ptr(&self.node))));
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|         new_parent->children_.push_back(this);
            children.children_.push(Arc::downgrade(&self.node));
            drop(children);
//|         parent_ = new_parent;
            self.node.links_.lock().unwrap().parent_ = Arc::downgrade(&new_parent.node);
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| void tr_bandwidth::allocate_bandwidth(
//|     tr_priority_t parent_priority,
//|     uint64_t period_msec,
//|     std::vector<std::shared_ptr<tr_peerIo>>& peer_pool)
//| {
impl tr_bandwidth {
    fn allocate_bandwidth(&self, parent_priority: tr_priority_t, period_msec: u64, peer_pool: &mut Vec<shim::SharedPtr<tr_peerIo>>) {
//|     auto const priority = std::min(parent_priority, priority_);
        let own_priority = *self.node.priority_.lock().unwrap();
        let priority = own_priority.min(parent_priority);
//|
//|     // set the available bandwidth
//|     for (auto const dir : { TR_UP, TR_DOWN })
//|     {
        for dir in [TR_UP, TR_DOWN].iter().copied() {
//|         if (auto& bandwidth = band_[dir]; bandwidth.is_limited_)
//|         {
            // [deviation: bandwidth.002]
            { let mut band_guard = self.node.band_.lock().unwrap(); let bandwidth = &mut band_guard[dir as usize]; if bandwidth.is_limited_ {
//|             auto const next_pulse_speed = bandwidth.desired_speed_;
                let next_pulse_speed = bandwidth.desired_speed_;
//|             bandwidth.bytes_left_ = next_pulse_speed.base_quantity() * period_msec / 1000U;
                bandwidth.bytes_left_ = (next_pulse_speed.base_quantity().wrapping_mul(period_msec) / 1000) as usize;
//|         }
            } }
//|     }
        }
//|
//|     // add this bandwidth's peer, if any, to the peer pool
//|     if (auto shared = peer_.lock(); shared)
//|     {
        { let shared = self.node.peer_.lock().unwrap().lock(); if !shared.get().is_null() {
//|         TR_ASSERT(tr_isPriority(priority));
            TR_ASSERT!(tr_isPriority(priority));
//|         shared->set_priority(priority);
            // SAFETY: shared holds a strong reference to the live peer-io for the rest of this scope
            unsafe { (*shared.get()).set_priority(priority) };
//|         peer_pool.push_back(std::move(shared));
            peer_pool.push(shared);
//|     }
        } }
//|
//|     // traverse & repeat for the subtree
//|     for (auto* child : children_)
//|     {
        for child in self.node.live_children() {
//|         child->allocate_bandwidth(priority, period_msec, peer_pool);
            tr_bandwidth { node: child }.allocate_bandwidth(priority, period_msec, peer_pool);
//|     }
        }
//| }
    }
}
//|
//| void tr_bandwidth::phase_one(std::vector<tr_peerIo*>& peers, tr_direction dir)
//| {
impl tr_bandwidth {
    fn phase_one(peers: &mut Vec<*mut tr_peerIo>, dir: tr_direction) {
//|     // First phase of IO. Tries to distribute bandwidth fairly to keep faster
//|     // peers from starving the others.
//|     tr_logAddTrace(fmt::format("{} peers to go round-robin for {}", peers.size(), dir == TR_UP ? "upload" : "download"));
        // [deviation: bandwidth.004]
        tr_logAddTrace!(bformat!("{} peers to go round-robin for {}", peers.len(), shim::B(if dir == TR_UP { sv!("upload") } else { sv!("download") })));
//|
//|     // Shuffle the peers so they all have equal chance to be first in line.
//|     static thread_local auto urbg = tr_urbg<size_t>{};
        thread_local! {
            static URBG: std::cell::RefCell<tr_urbg<usize>> = std::cell::RefCell::new(tr_urbg::<usize>::default());
        }
//|     std::shuffle(std::begin(peers), std::end(peers), urbg);
        // [gap: stl shuffle]
        URBG.with(|urbg| shim::shuffle(peers, &mut *urbg.borrow_mut()));
//|
//|     // Give each peer `Increment` bandwidth bytes to use. Repeat this
//|     // process until we run out of bandwidth and/or peers that can use it.
//|     for (size_t n_unfinished = std::size(peers); n_unfinished > 0U;)
//|     {
        { let mut n_unfinished: usize = peers.len(); while n_unfinished > 0 {
//|         for (size_t i = 0U; i < n_unfinished;)
//|         {
            { let mut i: usize = 0; while i < n_unfinished {
//|             // Value of 3000 bytes chosen so that when using µTP we'll send a full-size
//|             // frame right away and leave enough buffered data for the next frame to go
//|             // out in a timely manner.
//|             static auto constexpr Increment = 3000U;
                const Increment: u32 = 3000;
//|
//|             auto const bytes_used = peers[i]->flush(dir, Increment);
                // SAFETY: each peer in the list is kept alive by refs in allocate for the whole call
                let bytes_used = unsafe { (*peers[i]).flush(dir, Increment as usize) };
//|             tr_logAddTrace(fmt::format("peer #{} of {} used {} bytes in this pass", i, n_unfinished, bytes_used));
                // [deviation: bandwidth.005]
                tr_logAddTrace!(bformat!("peer #{} of {} used {} bytes in this pass", i, n_unfinished, bytes_used));
//|
//|             if (bytes_used != Increment)
//|             {
                if bytes_used != Increment as usize {
//|                 // peer is done writing for now; move it to the end of the list
//|                 std::swap(peers[i], peers[n_unfinished - 1]);
                    peers.swap(i, n_unfinished.wrapping_sub(1));
//|                 --n_unfinished;
                    n_unfinished = n_unfinished.wrapping_sub(1);
//|             }
                } else {
//|             else
//|             {
//|                 ++i;
                    i = i.wrapping_add(1);
//|             }
                }
//|         }
            } }
//|     }
        } }
//| }
    }
}
//|
//| void tr_bandwidth::allocate(uint64_t period_msec)
//| {
impl tr_bandwidth {
    pub fn allocate(&self, period_msec: u64) {
//|     // keep these peers alive for the scope of this function
//|     auto refs = std::vector<std::shared_ptr<tr_peerIo>>{};
        let mut refs: Vec<shim::SharedPtr<tr_peerIo>> = Vec::new();
//|
//|     auto peer_arrays = std::array<std::vector<tr_peerIo*>, 3>{};
        let mut peer_arrays: [Vec<*mut tr_peerIo>; 3] = [Vec::new(), Vec::new(), Vec::new()];
//|     auto& high = peer_arrays[0];
// [no-equivalent: alias of peer_arrays[0]; bound by the split borrow on the next line]
//|     auto& normal = peer_arrays[1];
// [no-equivalent: alias of peer_arrays[1]; bound by the split borrow on the next line]
//|     auto& low = peer_arrays[2];
        let [high, normal, low] = &mut peer_arrays;
//|
//|     // allocateBandwidth () is a helper function with two purposes:
//|     // 1. allocate bandwidth to b and its subtree
//|     // 2. accumulate an array of all the peerIos from b and its subtree.
//|     allocate_bandwidth(std::numeric_limits<tr_priority_t>::max(), period_msec, refs);
        self.allocate_bandwidth(tr_priority_t(i8::MAX), period_msec, &mut refs);
//|
//|     for (auto const& io : refs)
//|     {
        for io in refs.iter() {
//|         io->flush_outgoing_protocol_msgs();
            // [deviation: bandwidth.007]
            // SAFETY: io holds a strong reference to the live peer-io for the rest of this function, and nothing else borrows it while the reference is used.
            let peer = unsafe { &mut *io.get() };
            peer.flush_outgoing_protocol_msgs();
//|
//|         switch (io->priority())
//|         {
            // the C++ switch falls through from high to normal to low: which of the three arrays the io joins
            let (to_high, to_normal, to_low) = priority_lists(peer.priority());
//|         case TR_PRI_HIGH:
//|             high.push_back(io.get());
                if to_high { high.push(io.get()); }
//|             [[fallthrough]];
// [no-equivalent: fallthrough attribute; the flag form falls through by construction]
//|
//|         case TR_PRI_NORMAL:
//|             normal.push_back(io.get());
                if to_normal { normal.push(io.get()); }
//|             [[fallthrough]];
// [no-equivalent: fallthrough attribute; the flag form falls through by construction]
//|
//|         case TR_PRI_LOW:
//|             low.push_back(io.get());
                if to_low { low.push(io.get()); }
//|             break;
//|
//|         default:
//|             TR_ASSERT_MSG(false, "invalid priority");
//|             break;
//|         }
//|     }
        }
//|
//|     // First phase of IO. Tries to distribute bandwidth fairly to keep faster
//|     // peers from starving the others. Loop through the peers, giving each a
//|     // small chunk of bandwidth. Keep looping until we run out of bandwidth
//|     // and/or peers that can use it
//|     for (auto& peers : peer_arrays)
//|     {
        for peers in peer_arrays.iter_mut() {
//|         phase_one(peers, TR_UP);
            tr_bandwidth::phase_one(peers, TR_UP);
//|         phase_one(peers, TR_DOWN);
            tr_bandwidth::phase_one(peers, TR_DOWN);
//|     }
        }
//|
//|     // Second phase of IO. To help us scale in high bandwidth situations,
//|     // enable on-demand IO for peers with bandwidth left to burn.
//|     // This on-demand IO is enabled until (1) the peer runs out of bandwidth,
//|     // or (2) the next tr_bandwidth::allocate () call, when we start over again.
//|     for (auto const& io : refs)
//|     {
        for io in refs.iter() {
//|         io->set_enabled(TR_UP, io->has_bandwidth_left(TR_UP));
            // [deviation: bandwidth.007]
            // SAFETY: io holds a strong reference to the live peer-io for the rest of this function, and nothing else borrows it while the reference is used.
            let peer = unsafe { &mut *io.get() };
            peer.set_enabled(TR_UP, peer.has_bandwidth_left(TR_UP));
//|         io->set_enabled(TR_DOWN, io->has_bandwidth_left(TR_DOWN));
            peer.set_enabled(TR_DOWN, peer.has_bandwidth_left(TR_DOWN));
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| size_t tr_bandwidth::clamp(tr_direction const dir, size_t byte_count) const noexcept
//| {
impl tr_bandwidth {
    pub fn clamp(&self, dir: tr_direction, mut byte_count: usize) -> usize {
//|     TR_ASSERT(tr_isDirection(dir));
        TR_ASSERT!(tr_isDirection(dir));
//|
//|     if (band_[dir].is_limited_)
//|     {
        // [deviation: bandwidth.002]
        if self.node.with_band(dir, |band| band.is_limited_) {
//|         byte_count = std::min(byte_count, band_[dir].bytes_left_);
            byte_count = byte_count.min(self.node.with_band(dir, |band| band.bytes_left_));
//|     }
        }
//|
//|     if (parent_ != nullptr && band_[dir].honor_parent_limits_ && byte_count > 0U)
//|     {
        // [deviation: bandwidth.002]
        if self.node.with_band(dir, |band| band.honor_parent_limits_) && byte_count > 0 {
//|         byte_count = parent_->clamp(dir, byte_count);
            if let Some(parent) = self.node.parent_node() { byte_count = tr_bandwidth { node: parent }.clamp(dir, byte_count); }
//|     }
        }
//|
//|     return byte_count;
        return byte_count;
//| }
    }
}
//|
//| void tr_bandwidth::notify_bandwidth_consumed(tr_direction dir, size_t byte_count, bool is_piece_data, uint64_t now)
//| {
impl tr_bandwidth {
    pub fn notify_bandwidth_consumed(&self, dir: tr_direction, byte_count: usize, is_piece_data: bool, now: u64) {
//|     TR_ASSERT(tr_isDirection(dir));
        TR_ASSERT!(tr_isDirection(dir));
//|
//|     auto& band = band_[dir];
        // [deviation: bandwidth.002]
        let mut band_guard = self.node.band_.lock().unwrap();
        let band = &mut band_guard[dir as usize];
//|
//|     if (is_piece_data)
//|     {
        if is_piece_data {
//|         notify_bandwidth_consumed_bytes(now, band.piece_, byte_count);
            tr_bandwidth::notify_bandwidth_consumed_bytes(now, &mut band.piece_, byte_count);
//|     }
        } else {
//|     else
//|     {
//|         notify_bandwidth_consumed_bytes(now, band.raw_, byte_count);
            tr_bandwidth::notify_bandwidth_consumed_bytes(now, &mut band.raw_, byte_count);
//|
//|         if (band.is_limited_)
//|         {
            if band.is_limited_ {
//|             band.bytes_left_ -= std::min(band.bytes_left_, byte_count);
                band.bytes_left_ -= byte_count.min(band.bytes_left_);
//|         }
            }
//|     }
        }
//|
//|     if (parent_ != nullptr)
//|     {
        drop(band_guard);
        if let Some(parent) = self.node.parent_node() {
//|         parent_->notify_bandwidth_consumed(dir, byte_count, is_piece_data, now);
            tr_bandwidth { node: parent }.notify_bandwidth_consumed(dir, byte_count, is_piece_data, now);
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| tr_bandwidth_limits tr_bandwidth::get_limits() const
//| {
impl tr_bandwidth {
    pub fn get_limits(&self) -> tr_bandwidth_limits {
//|     auto limits = tr_bandwidth_limits{};
        let mut limits = tr_bandwidth_limits::new();
//|     limits.up_limit = get_desired_speed(TR_UP);
        limits.up_limit = self.get_desired_speed(TR_UP);
//|     limits.down_limit = get_desired_speed(TR_DOWN);
        limits.down_limit = self.get_desired_speed(TR_DOWN);
//|     limits.up_limited = is_limited(TR_UP);
        limits.up_limited = self.is_limited(TR_UP);
//|     limits.down_limited = is_limited(TR_DOWN);
        limits.down_limited = self.is_limited(TR_DOWN);
//|     return limits;
        return limits;
//| }
    }
}
//|
//| void tr_bandwidth::set_limits(tr_bandwidth_limits const& limits)
//| {
impl tr_bandwidth {
    pub fn set_limits(&mut self, limits: &tr_bandwidth_limits) {
//|     set_desired_speed(TR_UP, limits.up_limit);
        self.set_desired_speed(TR_UP, limits.up_limit);
//|     set_desired_speed(TR_DOWN, limits.down_limit);
        self.set_desired_speed(TR_DOWN, limits.down_limit);
//|     set_limited(TR_UP, limits.up_limited);
        self.set_limited(TR_UP, limits.up_limited);
//|     set_limited(TR_DOWN, limits.down_limited);
        self.set_limited(TR_DOWN, limits.down_limited);
//| }
    }
}

// Phase 6 (U14): tree tests for the parent/child pointer handling (no upstream counterpart).
#[cfg(test)]
mod p6_bandwidth_tests {
    use super::*;

    fn byps(n: u64) -> tr_bandwidth__Speed {
        tr_bandwidth__Speed::new__2(n, SpeedUnits::Byps)
    }

    #[test]
    fn child_clamp_follows_parent_limit_and_consumption_propagates() {
        let mut root = tr_bandwidth::new__2(true);
        let mut child = tr_bandwidth::new(Some(&mut root), false);
        assert_eq!(root.child_count(), 1);
        assert!(child.is_parented());
        // no limit anywhere
        assert_eq!(child.clamp(TR_DOWN, 5000), 5000);
        // the parent is limited to 1000 bytes per 1000 ms period
        root.set_limited(TR_DOWN, true);
        root.set_desired_speed(TR_DOWN, byps(1000));
        root.allocate(1000);
        assert_eq!(root.clamp(TR_DOWN, 5000), 1000);
        assert_eq!(child.clamp(TR_DOWN, 5000), 1000);
        // a child that does not honour the parent's limit is not clamped by it
        child.honor_parent_limits(TR_DOWN, false);
        assert_eq!(child.clamp(TR_DOWN, 5000), 5000);
        child.honor_parent_limits(TR_DOWN, true);
        // consumption in the child is charged to the parent (raw, not piece data)
        child.notify_bandwidth_consumed(TR_DOWN, 300, false, 1);
        assert_eq!(root.clamp(TR_DOWN, 5000), 700);
        assert_eq!(child.clamp(TR_DOWN, 5000), 700);
        // piece data does not reduce the allowance
        child.notify_bandwidth_consumed(TR_DOWN, 300, true, 2);
        assert_eq!(child.clamp(TR_DOWN, 5000), 700);
        // the other direction is independent
        assert_eq!(child.clamp(TR_UP, 5000), 5000);
    }

    #[test]
    fn dropping_a_child_deparents_it_and_set_parent_moves_it() {
        let mut a = tr_bandwidth::new__2(true);
        let mut b = tr_bandwidth::new__2(true);
        {
            let child = tr_bandwidth::new(Some(&mut a), false);
            assert_eq!(a.child_count(), 1);
            drop(child);
        }
        assert_eq!(a.child_count(), 0);
        let mut c1 = tr_bandwidth::new(Some(&mut a), false);
        let c2 = tr_bandwidth::new(Some(&mut a), false);
        assert_eq!(a.child_count(), 2);
        c1.set_parent(Some(&mut b));
        assert_eq!(a.child_count(), 1);
        assert_eq!(b.child_count(), 1);
        assert!(c1.has_parent(&b));
        c1.set_parent(None);
        assert_eq!(b.child_count(), 0);
        assert!(!c1.is_parented());
        drop(c2);
        assert_eq!(a.child_count(), 0);
    }

    // B31-rest: the owners (session group, torrent) link through the shared forms only; the parent link and the parent's limit still reach the child.
    #[test]
    fn shared_forms_keep_the_parent_link_and_limit() {
        let mut top = tr_bandwidth::new__2(true);
        let group = tr_bandwidth::new_shared(Some(&top), true);
        // a torrent's bandwidth is created unparented, then linked to the session top or to a group
        let torrent = tr_bandwidth::new_shared(None, false);
        assert!(!torrent.is_parented());
        torrent.set_parent_shared(Some(&top));
        assert!(torrent.has_parent(&top));
        assert_eq!(top.child_count(), 2);
        top.set_limited(TR_DOWN, true);
        top.set_desired_speed(TR_DOWN, byps(1000));
        top.allocate(1000);
        assert_eq!(torrent.clamp(TR_DOWN, 5000), 1000);
        assert_eq!(group.clamp(TR_DOWN, 5000), 1000);
        // moving the torrent into the group: top loses it, the group keeps it and the limit still comes through the group
        torrent.set_parent_shared(Some(&group));
        assert!(torrent.has_parent(&group));
        assert_eq!(top.child_count(), 1);
        assert_eq!(group.child_count(), 1);
        assert_eq!(torrent.clamp(TR_DOWN, 5000), 1000);
        // back to the top
        torrent.set_parent_shared(Some(&top));
        assert_eq!(group.child_count(), 0);
        assert_eq!(top.child_count(), 2);
    }
}

// RS-03: which of the (high, normal, low) arrays an io of priority `p` joins; the C++ switch falls through from high to normal to low.
pub fn priority_lists(p: tr_priority_t) -> (bool, bool, bool) {
    match p {
        TR_PRI_HIGH => (true, true, true),
        TR_PRI_NORMAL => (false, true, true),
        TR_PRI_LOW => (false, false, true),
        _ => {
            // [deviation: bandwidth.001]
            TR_ASSERT_MSG!(false, b"invalid priority");
            (false, false, false)
        }
    }
}
