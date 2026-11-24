use crate::*;
//@ upstream: libtransmission/announcer.h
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
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint32_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h> // socklen_t
use libc;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/interned-string.h"
use crate::interned_string::*;
//| #include "libtransmission/peer-mgr.h"
use crate::peer_mgr::*;
use crate::net::*;
use crate::announcer_udp::*;
use std::ffi::c_void;
use std::ptr::null_mut;
//|
//| struct tr_address;
// [no-equivalent: forward declaration]
//| class tr_announcer_udp;
// [no-equivalent: forward declaration]
//| struct tr_session;
// [no-equivalent: forward declaration]
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//| struct tr_torrent_announcer;
// [no-equivalent: forward declaration]
//|
//| // --- Tracker Publish / Subscribe
//|
//| /** @brief Notification object to tell listeners about announce or scrape occurrences */
//| struct tr_tracker_event
//| {
//|     enum class Type : uint8_t
//|     {
//|         Error,
impl tr_tracker_event__Type {
    pub const Error: tr_tracker_event__Type = tr_tracker_event__Type(0);
}
//|         ErrorClear,
impl tr_tracker_event__Type {
    pub const ErrorClear: tr_tracker_event__Type = tr_tracker_event__Type(tr_tracker_event__Type::Error.0 + 1);
}
//|         Counts,
impl tr_tracker_event__Type {
    pub const Counts: tr_tracker_event__Type = tr_tracker_event__Type(tr_tracker_event__Type::ErrorClear.0 + 1);
}
//|         Peers,
impl tr_tracker_event__Type {
    pub const Peers: tr_tracker_event__Type = tr_tracker_event__Type(tr_tracker_event__Type::Counts.0 + 1);
}
//|         Warning,
impl tr_tracker_event__Type {
    pub const Warning: tr_tracker_event__Type = tr_tracker_event__Type(tr_tracker_event__Type::Peers.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_tracker_event__Type(pub u8);
//|
//|     // What type of event this is
//|     Type type;
// [no-equivalent: field; see struct tr_tracker_event below]
//|
//|     // for Warning and Error events
//|     std::string_view text;
// [no-equivalent: field; see struct tr_tracker_event below]
//|     tr_interned_string announce_url;
// [no-equivalent: field; see struct tr_tracker_event below]
//|
//|     // for Peers events
//|     std::vector<tr_pex> pex;
// [no-equivalent: field; see struct tr_tracker_event below]
//|
//|     // for Peers and Counts events
//|     std::optional<int64_t> leechers;
// [no-equivalent: field; see struct tr_tracker_event below]
//|     std::optional<int64_t> seeders;
// [no-equivalent: field; see struct tr_tracker_event below]
//|     std::optional<int64_t> downloaders;
// [no-equivalent: field; see struct tr_tracker_event below]
//| };
#[repr(C)]
#[derive(Clone)]
pub struct tr_tracker_event {
    pub r#type: tr_tracker_event__Type,
    pub text: *const [u8],
    pub announce_url: tr_interned_string,
    pub pex: Vec<tr_pex>,
    pub leechers: Option<i64>,
    pub seeders: Option<i64>,
    pub downloaders: Option<i64>,
}
impl tr_tracker_event {
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            text: b"" as *const [u8],
            announce_url: Default::default(),
            pex: Vec::new(),
            leechers: None,
            seeders: None,
            downloaders: None,
        }
    }
}
impl Default for tr_tracker_event {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| using tr_tracker_callback = std::function<void(tr_torrent&, tr_tracker_event const*)>;
pub type tr_tracker_callback = Option<Box<dyn FnMut(&mut tr_torrent, &tr_tracker_event)>>;
//|
//| class tr_announcer
//| {
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] static std::unique_ptr<tr_announcer> create(tr_session* session, tr_announcer_udp& announcer_udp);
// [no-equivalent: declaration; definition in source section]
//|     virtual ~tr_announcer() = default;
// [no-equivalent: destructor is implicit]
//|
//|     virtual tr_torrent_announcer* addTorrent(tr_torrent*, tr_tracker_callback callback) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer below]
//|     virtual void startTorrent(tr_torrent* tor) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer below]
//|     virtual void stopTorrent(tr_torrent* tor) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer below]
//|     virtual void resetTorrent(tr_torrent* tor) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer below]
//|     virtual void removeTorrent(tr_torrent* tor) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer below]
//|     virtual void startShutdown() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer below]
//|
//|     virtual void upkeep() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer below]
//| };
pub trait tr_announcer {
    // RW-20 rest: the announcer keeps its per-torrent state in an id-keyed map, so add/reset/remove take the torrent by reference (they read its id and announce list) and the torrent no longer holds a pointer into the announcer
    fn addTorrent(&mut self, tor: &tr_torrent, callback: tr_tracker_callback);
    fn startTorrent(&mut self, tor: &tr_torrent);
    fn stopTorrent(&mut self, tor: &tr_torrent);
    fn resetTorrent(&mut self, tor: &tr_torrent);
    fn removeTorrent(&mut self, tor: &tr_torrent);
    // RW-20 rest (review B79-R1 finding 5): `&self`, so no `&mut` to the root is live (protected) while upkeep runs the
    // transport completions and the torrent callbacks they reach; the root only reads its `inner` pointer
    fn startShutdown(&self);
    fn upkeep(&self);
    // [gap: Rust-only] RW-20 rest: the one raw root of the announcer state, for the torrent-facing functions that only have a `&tr_torrent` and the transport callbacks that re-enter through the session
    fn impl_ptr(&self) -> *mut tr_announcer_impl;
}
//|
//| // --- For torrent customers
//|
//| void tr_announcerChangeMyPort(tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| bool tr_announcerCanManualAnnounce(tr_torrent const* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_announcerManualAnnounce(tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_announcerTorrentCompleted(tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| enum : uint8_t
//| {
//|     TR_ANN_UP,
pub const TR_ANN_UP: u8 = 0;
//|     TR_ANN_DOWN,
pub const TR_ANN_DOWN: u8 = TR_ANN_UP + 1;
//|     TR_ANN_CORRUPT
pub const TR_ANN_CORRUPT: u8 = TR_ANN_DOWN + 1;
//| };
//|
//| void tr_announcerAddBytes(tr_torrent* tor, int type, uint32_t n_bytes);
// [no-equivalent: declaration; definition in source section]
//|
//| time_t tr_announcerNextManualAnnounce(tr_torrent const* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| tr_tracker_view tr_announcerTracker(tr_torrent const* torrent, size_t nth);
// [no-equivalent: declaration; definition in source section]
//|
//| size_t tr_announcerTrackerCount(tr_torrent const* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| // --- ANNOUNCE
//|
//| enum tr_announce_event : uint8_t
//| {
//|     /* Note: the ordering of this enum's values is important to
//|      * announcer.c's tr_tier.announce_event_priority. If changing
//|      * the enum, ensure announcer.c is compatible with the change. */
//|     TR_ANNOUNCE_EVENT_NONE,
pub const TR_ANNOUNCE_EVENT_NONE: tr_announce_event = tr_announce_event(0);
//|     TR_ANNOUNCE_EVENT_STARTED,
pub const TR_ANNOUNCE_EVENT_STARTED: tr_announce_event = tr_announce_event(TR_ANNOUNCE_EVENT_NONE.0 + 1);
//|     TR_ANNOUNCE_EVENT_COMPLETED,
pub const TR_ANNOUNCE_EVENT_COMPLETED: tr_announce_event = tr_announce_event(TR_ANNOUNCE_EVENT_STARTED.0 + 1);
//|     TR_ANNOUNCE_EVENT_STOPPED,
pub const TR_ANNOUNCE_EVENT_STOPPED: tr_announce_event = tr_announce_event(TR_ANNOUNCE_EVENT_COMPLETED.0 + 1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_announce_event(pub u8);
//|
//| struct tr_announce_request;
// [no-equivalent: forward declaration]
//| struct tr_announce_response;
// [no-equivalent: forward declaration]
//|
//| struct tr_scrape_request;
// [no-equivalent: forward declaration]
//| struct tr_scrape_response;
// [no-equivalent: forward declaration]
//|
//| // --- UDP ANNOUNCER
//|
//| using tr_scrape_response_func = std::function<void(tr_scrape_response const&)>;
pub type tr_scrape_response_func = Option<Box<dyn FnMut(&tr_scrape_response)>>;
//| using tr_announce_response_func = std::function<void(tr_announce_response const&)>;
pub type tr_announce_response_func = Option<Box<dyn FnMut(&tr_announce_response)>>;
//|
//| class tr_announcer_udp
//| {
//| public:
// [no-equivalent: access specifier]
//|     class Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         virtual ~Mediator() noexcept = default;
// [no-equivalent: destructor is implicit]
//|         virtual void sendto(void const* buf, size_t buflen, sockaddr const* addr, socklen_t addrlen) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer_udp__Mediator below]
//|         [[nodiscard]] virtual std::optional<tr_address> announce_ip() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer_udp__Mediator below]
//|         [[nodiscard]] virtual std::optional<tr_socket_address> dns_lookup(
//|             tr_address_type ip_protocol,
//|             std::string_view name,
//|             uint16_t service,
//|             std::string_view log_name) const;
// [no-equivalent: declaration; definition in source section]
//|     };
/// BUG-24 (ANNOUNCER-B10): a DNS resolver that owns what it needs and is `Send + Sync` by type, so the lookup thread never aliases the mediator.
pub type tr_announcer_udp__Resolver = std::sync::Arc<dyn Fn(tr_address_type, &[u8], u16, &[u8]) -> Option<tr_socket_address> + Send + Sync>;
pub trait tr_announcer_udp__Mediator {
    /// BUG-43b (DHT-UDP-B4): safe signature; the datagram is a byte slice and the destination a whole `sockaddr_storage` (the udp core derives the sockaddr length from its family), so a mediator never receives a raw pointer or a length the buffer does not have.
    ///
    /// ```compile_fail
    /// use libtransmission::announcer::tr_announcer_udp__Mediator;
    /// fn old_form(m: &mut dyn tr_announcer_udp__Mediator, buf: *const std::ffi::c_void, addr: *const libc::sockaddr) {
    ///     m.sendto(buf, 4, addr, 16);
    /// }
    /// ```
    ///
    /// ```
    /// use libtransmission::announcer::tr_announcer_udp__Mediator;
    /// fn new_form(m: &mut dyn tr_announcer_udp__Mediator, buf: &[u8], addr: &libc::sockaddr_storage) {
    ///     m.sendto(buf, addr);
    /// }
    /// ```
    fn sendto(&mut self, buf: &[u8], addr: &libc::sockaddr_storage);
    fn announce_ip(&self) -> Option<tr_address>;
    // [gap: Rust-only provided method] BUG-24 (ANNOUNCER-B10): a mediator whose lookup needs no mediator state returns it here, once, and the lookup thread then runs it on owned inputs; `None` keeps the lookup going through `dns_lookup`
    // [deviation: announcer.659]
    fn dns_resolver(&self) -> Option<tr_announcer_udp__Resolver> { None }
    // [gap: provided trait method; its body is defined in announcer_udp.rs as tr_announcer_udp__Mediator__dns_lookup]
    fn dns_lookup(&self, ip_protocol: tr_address_type, name: &[u8], service: u16, log_name: &[u8]) -> Option<tr_socket_address> {
        tr_announcer_udp__Mediator__dns_lookup(ip_protocol, name, service, log_name)
    }
}
//|
//|     virtual ~tr_announcer_udp() noexcept = default;
// [no-equivalent: destructor is implicit]
//|
//|     [[nodiscard]] static std::unique_ptr<tr_announcer_udp> create(Mediator& mediator);
// [no-equivalent: static member; definition in announcer-udp.cc]
//|
//|     virtual void announce(tr_announce_request const& request, tr_announce_response_func on_response) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer_udp below]
//|
//|     virtual void scrape(tr_scrape_request const& request, tr_scrape_response_func on_response) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer_udp below]
//|
//|     virtual void upkeep() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer_udp below]
//|
//|     // @brief process an incoming udp message if it's a tracker response.
//|     // @return true if msg was a tracker response; false otherwise
//|     virtual bool handle_message(uint8_t const* msg, size_t msglen, struct sockaddr const* from, socklen_t fromlen) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer_udp below]
//|
//|     [[nodiscard]] virtual bool is_idle() const noexcept = 0;
// [no-equivalent: pure virtual declaration; see trait tr_announcer_udp below]
//| };
pub trait tr_announcer_udp {
    fn announce(&mut self, request: &tr_announce_request, on_response: tr_announce_response_func);
    fn scrape(&mut self, request: &tr_scrape_request, on_response: tr_scrape_response_func);
    fn upkeep(&mut self);
    /// BUG-43b (DHT-UDP-B9): safe signature; the datagram is a byte slice and the sender a `sockaddr_storage`. `fromlen`, the length `recvfrom` wrote, is checked by the implementation against the length the sender's family needs.
    ///
    /// ```compile_fail
    /// use libtransmission::announcer::tr_announcer_udp;
    /// fn old_form(a: &mut dyn tr_announcer_udp, msg: *const u8, from: *const libc::sockaddr) -> bool {
    ///     a.handle_message(msg, 8, from, 16)
    /// }
    /// ```
    ///
    /// ```
    /// use libtransmission::announcer::tr_announcer_udp;
    /// fn new_form(a: &mut dyn tr_announcer_udp, msg: &[u8], from: &libc::sockaddr_storage) -> bool {
    ///     a.handle_message(msg, from, 16)
    /// }
    /// ```
    fn handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) -> bool;
    fn is_idle(&self) -> bool;
}
use crate::*;
//@ upstream: libtransmission/announcer.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono> // operator""ms
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C++ standard library]
//| #include <deque>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <numeric>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #define LIBTRANSMISSION_ANNOUNCER_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/announce-list.h"
use crate::announce_list::*;
//| #include "libtransmission/announcer-common.h"
use crate::announcer_common::*;
//| #include "libtransmission/announcer.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/crypto-utils.h" /* tr_rand_int() */
use crate::crypto_utils::*;
//| #include "libtransmission/interned-string.h" // tr_interned_string
use crate::interned_string::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t, TR_C...
use crate::tr_macros::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| #define tr_logAddErrorTier(tier, msg) tr_logAddError(msg, (tier)->buildLogName())
macro_rules! tr_logAddErrorTier {
    ($tier:expr, $msg:expr) => {
        tr_logAddError!($msg, &$tier.buildLogName())
    };
}
//| #define tr_logAddWarnTier(tier, msg) tr_logAddWarn(msg, (tier)->buildLogName())
macro_rules! tr_logAddWarnTier {
    ($tier:expr, $msg:expr) => {
        tr_logAddWarn!($msg, &$tier.buildLogName())
    };
}
//| #define tr_logAddDebugTier(tier, msg) tr_logAddDebug(msg, (tier)->buildLogName())
macro_rules! tr_logAddDebugTier {
    ($tier:expr, $msg:expr) => {
        tr_logAddDebug!($msg, &$tier.buildLogName())
    };
}
//| #define tr_logAddTraceTier(tier, msg) tr_logAddTrace(msg, (tier)->buildLogName())
macro_rules! tr_logAddTraceTier {
    ($tier:expr, $msg:expr) => {
        tr_logAddTrace!($msg, &$tier.buildLogName())
    };
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| /* unless the tracker says otherwise, rescrape this frequently */
//| auto constexpr DefaultScrapeIntervalSec = time_t{ 60 * 30 };
const DefaultScrapeIntervalSec: i64 = 60 * 30;
//|
//| /* the value of the 'numwant' argument passed in tracker requests. */
//| auto constexpr Numwant = 80;
const Numwant: i32 = 80;
//|
//| /* how often to announce & scrape */
//| auto constexpr MaxAnnouncesPerUpkeep = 20;
const MaxAnnouncesPerUpkeep: i32 = 20;
//| auto constexpr MaxScrapesPerUpkeep = 20;
const MaxScrapesPerUpkeep: i32 = 20;
//|
//| /* how many infohashes to remove when we get a scrape-too-long error */
//| auto constexpr TrMultiscrapeStep = 5U;
const TrMultiscrapeStep: u32 = 5;
//|
//| struct StopsCompare
//| {
//|     [[nodiscard]] static constexpr auto compare(tr_announce_request const& one, tr_announce_request const& two) noexcept // <=>
//|     {
impl StopsCompare {
    pub fn compare(one: &tr_announce_request, two: &tr_announce_request) -> i32 {
//|         // primary key: volume of data transferred
//|         auto const ax = one.up + one.down;
        let ax: u64 = one.up.wrapping_add(one.down);
//|         auto const bx = two.up + two.down;
        let bx: u64 = two.up.wrapping_add(two.down);
//|         if (auto const val = tr_compare_3way(ax, bx); val != 0)
//|         {
        { let val = tr_compare_3way(&ax, &bx); if val.is_ne() {
//|             return val;
            return val as i32;
//|         }
        } }
//|
//|         // secondary key: the torrent's info_hash
//|         for (size_t i = 0; i < sizeof(tr_sha1_digest_t); ++i)
//|         {
        { let mut i: usize = 0; while i < std::mem::size_of::<tr_sha1_digest_t>() {
//|             if (auto const val = tr_compare_3way(one.info_hash[i], two.info_hash[i]); val != 0)
//|             {
            { let val = tr_compare_3way(&one.info_hash[i], &two.info_hash[i]); if val.is_ne() {
//|                 return val;
                return val as i32;
//|             }
            } }
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // tertiary key: the tracker's announce url
//|         return tr_compare_3way(one.announce_url, two.announce_url);
        return tr_compare_3way(&one.announce_url, &two.announce_url) as i32;
//|     }
    } }
//|
//|     // Suppress STL-instantiation noise from MSVC xutility noexcept(bool(...)).
//|     // NOLINTBEGIN(readability-redundant-casting)
//|     [[nodiscard]] constexpr auto operator()(tr_announce_request const& one, tr_announce_request const& two) const noexcept
//|     {
//|         return compare(one, two) < 0;
//|     }
//|     // NOLINTEND(readability-redundant-casting)
//| };
struct StopsCompare;

// [gap: Rust-only] RS-07: the key of the `stops_` set (upstream: `std::set<tr_announce_request, StopsCompare>`); orders requests by StopsCompare::compare without giving tr_announce_request itself an Ord
struct StopKey(tr_announce_request);
impl PartialEq for StopKey {
    fn eq(&self, that: &Self) -> bool {
        StopsCompare::compare(&self.0, &that.0) == 0
    }
}
impl Eq for StopKey {}
impl PartialOrd for StopKey {
    fn partial_cmp(&self, that: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(that))
    }
}
impl Ord for StopKey {
    fn cmp(&self, that: &Self) -> std::cmp::Ordering {
        StopsCompare::compare(&self.0, &that.0).cmp(&0)
    }
}

//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| struct tr_scrape_info
//| {
//|     size_t multiscrape_max;
// [no-equivalent: field; see struct tr_scrape_info below]
//|
//|     tr_interned_string scrape_url;
// [no-equivalent: field; see struct tr_scrape_info below]
//|
//|     constexpr tr_scrape_info(tr_interned_string scrape_url_in, size_t const multiscrape_max_in)
//|         : multiscrape_max{ multiscrape_max_in }
//|         , scrape_url{ scrape_url_in }
//|     {
impl tr_scrape_info {
    pub fn new(scrape_url_in: tr_interned_string, multiscrape_max_in: usize) -> Self {
        let mut this = Self {
            multiscrape_max: multiscrape_max_in,
            scrape_url: scrape_url_in,
        };
//|     }
        this
    } }
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_scrape_info {
    pub multiscrape_max: usize,
    pub scrape_url: tr_interned_string,
}
//|
//| /**
//|  * "global" (per-tr_session) fields
//|  */
//| class tr_announcer_impl final : public tr_announcer
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_announcer_impl(tr_session* session_in, tr_announcer_udp& announcer_udp)
//|         : session{ session_in }
//|         , announcer_udp_{ announcer_udp }
//|         , upkeep_timer_{ session_in->timerMaker().create() }
//|     {
impl tr_announcer_impl {
    /// BUG-24 (ANNOUNCER-B8, B9): the announcer is returned as the one `NonNull` root that the upkeep timer also captured; it is never turned back into a `Box` until `tr_announcer_root` drops it.
    ///
    /// # Safety
    /// `session_in` must point to a live session, and `announcer_udp` must outlive the returned announcer.
    // SAFETY: the contract is documented above
        // INVARIANT: session_in is the live session; announcer_udp is the session's announcer_udp_ box, which outlives the returned root.
    pub unsafe fn new(session_in: *mut tr_session, announcer_udp: &mut dyn tr_announcer_udp) -> std::ptr::NonNull<Self> {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            session: session_in,
            // SAFETY: the udp announcer is owned by the session that owns this announcer, so it outlives the announcer, as in upstream
            announcer_udp_: unsafe { std::mem::transmute::<*mut (dyn tr_announcer_udp + '_), *mut (dyn tr_announcer_udp + 'static)>(announcer_udp as *mut (dyn tr_announcer_udp + '_)) },
            scrape_info_: std::collections::BTreeMap::new(),
            torrents_: std::collections::HashMap::new(),
            // SAFETY: session_in is a live session while the announcer is created, as in upstream
            upkeep_timer_: unsafe { (*session_in).timerMaker().create() },
            stops_: std::collections::BTreeSet::new(),
            is_shutting_down_: false,
            gate_: std::rc::Rc::new(CompletionGate::default()),
            self_ptr_: null_mut(),
        }));
//|         upkeep_timer_->set_callback([this]() { this->upkeep(); });
        // SAFETY: this_ptr stays valid until tr_announcer_root drops the announcer, and the timer is owned by the announcer, so it cannot fire after the announcer is gone
        unsafe {
            // [gap: Rust-only] RW-20 rest (B79): the root pointer, for the transport closures (the allocation is fresh; no reference to it exists yet)
            (*this_ptr).self_ptr_ = this_ptr;
            // [deviation: timer.002] BUG-95: the timer callback must be Send; the root pointer travels as a SendPtr (a bare address)
            let this_sp = crate::shim::SendPtr::new(this_ptr);
            (*this_ptr).upkeep_timer_.as_mut().unwrap().set_callback(Box::new(move || {
                // SAFETY: the timer is owned by the announcer, so this_ptr is valid whenever the timer fires. The announcer is built on the tr_sessionInit caller thread and the timer fires on the session thread: the writes before start_repeating happen-before the first fire (arming takes the loop's state lock, which the loop takes before a turn). The construction window after the arm is not ordered by anything but the upkeep interval. BUG-98 made the timer's own state safe to share with the loop thread, so that part is closed; what stays open is the owner object's construction window (F-1).
                unsafe { Self::upkeep(this_sp.get()) }
            }));
//|         upkeep_timer_->start_repeating(UpkeepInterval);
            // SAFETY (same block): this_ptr is valid as above
            (*this_ptr).upkeep_timer_.as_mut().unwrap().start_repeating(Self::UpkeepInterval);
        }
//|     }
        // RW-20 step 2: this_ptr comes from Box::into_raw, so it is non-null; the caller owns the allocation from here
        std::ptr::NonNull::new(this_ptr).expect("Box::into_raw returned null")
    } }
//|
//|     ~tr_announcer_impl() override
//|     {
impl Drop for tr_announcer_impl {
    fn drop(&mut self) {
//|         flushCloseMessages();
        self.flushCloseMessages();
//|     }
    } }
//|
//|     tr_announcer_impl(tr_announcer_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_announcer_impl(tr_announcer_impl const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_announcer_impl& operator=(tr_announcer_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_announcer_impl& operator=(tr_announcer_impl const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     tr_torrent_announcer* addTorrent(tr_torrent* tor, tr_tracker_callback callback) override;
// [no-equivalent: declaration; definition in source section]
//|     void startTorrent(tr_torrent* tor) override;
// [no-equivalent: declaration; definition in source section]
//|     void stopTorrent(tr_torrent* tor) override;
// [no-equivalent: declaration; definition in source section]
//|     void resetTorrent(tr_torrent* tor) override;
// [no-equivalent: declaration; definition in source section]
//|     void removeTorrent(tr_torrent* tor) override;
// [no-equivalent: declaration; definition in source section]
//|
//|     void startShutdown() override
//|     {
impl tr_announcer_impl {
    pub fn startShutdown(&mut self) {
//|         is_shutting_down_ = true;
        self.is_shutting_down_ = true;
//|         flushCloseMessages();
        self.flushCloseMessages();
//|     }
    } }
// [gap: Rust-only] RW-20 rest (B79, D-691 as ruled by COORD 79: no timer, no event-loop turn): a transport completion that
// arrives while a `&mut tr_announcer_impl` is live (the HTTP completion that DEV web.610 runs inline inside `announce` /
// `scrape` during the upkeep walk) is queued here and delivered when the outermost announcer scope ends, in arrival order.
// `depth` counts the live announcer scopes, including the delivery of a completion's events to the torrent callbacks, so a
// root call made from inside a callback never drains in the middle of another completion. A separate Rc allocation: the
// transport closures read it without touching announcer memory. Every other completion (UDP upkeep / handle_message, HTTP
// from the web thread) arrives at depth 0 and runs inline, at the upstream point.
#[derive(Default)]
pub(crate) struct CompletionGate {
    depth: std::cell::Cell<u32>,
    pending: std::cell::RefCell<std::collections::VecDeque<Completion>>,
}
pub(crate) enum Completion {
    Announce { tier_id: usize, event: tr_announce_event, is_running_on_success: bool, response: tr_announce_response },
    Scrape { response: tr_scrape_response },
}
// [gap: Rust-only] RW-20 rest (B79): one live announcer scope; dropping it leaves the scope (the drain is the caller's next step)
pub(crate) struct GateGuard<'a>(&'a CompletionGate);
impl Drop for GateGuard<'_> {
    fn drop(&mut self) {
        self.0.depth.set(self.0.depth.get() - 1);
    }
}
impl CompletionGate {
    pub(crate) fn enter(&self) -> GateGuard<'_> {
        self.depth.set(self.depth.get() + 1);
        GateGuard(self)
    }
    pub(crate) fn is_busy(&self) -> bool {
        self.depth.get() > 0
    }
    pub(crate) fn queued(&self) -> usize {
        self.pending.borrow().len()
    }
}
impl tr_announcer_impl {
    // [gap: Rust-only] RW-20 rest (B79): the gate, for the tests of its order rules
    pub(crate) fn completion_gate(&self) -> std::rc::Rc<CompletionGate> {
        self.gate_.clone()
    }
    // [gap: Rust-only] RW-20 rest (B79): the transport closures' target (upstream: `announcer->onAnnounceDone(...)`): queued
    // while an announcer scope is live, else run now
    /// # Safety
    /// `this` is the live announcer that owns `gate` (the closure tests `session->announcer_` first, as upstream).
    // SAFETY: the contract is documented above
    pub(crate) unsafe fn onAnnounceDone_gated(this: *mut Self, gate: &CompletionGate, tier_id: usize, event: tr_announce_event, is_running_on_success: bool, response: &tr_announce_response) {
        if gate.is_busy() {
            gate.pending.borrow_mut().push_back(Completion::Announce { tier_id, event, is_running_on_success, response: response.clone() });
            return;
        }
        // SAFETY: the gate is idle, so no reference to the announcer is live; `this` is live per the contract
        unsafe { Self::onAnnounceDone(this, tier_id, event, is_running_on_success, response) };
    }
    // [gap: Rust-only] RW-20 rest (B79): as onAnnounceDone_gated, for `announcer->onScrapeDone(response)`
    /// # Safety
    /// As `onAnnounceDone_gated`.
    // SAFETY: the contract is documented above
    pub(crate) unsafe fn onScrapeDone_gated(this: *mut Self, gate: &CompletionGate, response: &tr_scrape_response) {
        if gate.is_busy() {
            gate.pending.borrow_mut().push_back(Completion::Scrape { response: response.clone() });
            return;
        }
        // SAFETY: the gate is idle, so no reference to the announcer is live; `this` is live per the contract
        unsafe { Self::onScrapeDone(this, response) };
    }
    // [gap: Rust-only] RW-20 rest (B79): delivers the queued completions, oldest first, while no announcer scope is live
    /// # Safety
    /// `this` is the live announcer that owns `gate`, and no reference to it is live.
    // SAFETY: the contract is documented above
    pub(crate) unsafe fn drain(this: *mut Self, gate: &CompletionGate) {
        while !gate.is_busy() {
            let Some(completion) = gate.pending.borrow_mut().pop_front() else { break };
            let _busy = gate.enter();
            match completion {
                // SAFETY: per the contract no reference to the announcer is live
                Completion::Announce { tier_id, event, is_running_on_success, response } => unsafe { Self::onAnnounceDone_now(this, tier_id, event, is_running_on_success, &response) },
                // SAFETY: as above
                Completion::Scrape { response } => unsafe { Self::onScrapeDone_now(this, &response) },
            }
        }
    }
    // [gap: Rust-only] RW-20 rest (B79; review B79-R1 finding 2): delivers one completion's events to the torrent callback, in
    // order, with no announcer borrow live (the callback may re-enter the announcer, as upstream's publish* calls do). Before
    // each event the entry and the torrent are looked up again by id: a callback that removed the entry or the torrent ends the
    // delivery; an entry without a callback skips the event (base `dispatch`). The callback is taken out of the entry for the
    // call and put back only if the entry still exists and has none (a callback that replaced or reset it keeps the new state).
    /// # Safety
    /// `this` is the live announcer and no reference to it is live; the texts of `events` stay valid for the call.
    // SAFETY: the contract is documented above
    unsafe fn deliver(this: *mut Self, tor_id: tr_torrent_id_t, events: Vec<tr_tracker_event>) {
        for event in events {
            // SAFETY: per the contract no other reference to the announcer is live; this one is not used after the callback is taken
            let me = unsafe { &mut *this };
            let session = me.session;
            let Some(ta) = me.torrents_.get_mut(&tor_id) else { return };
            let callback = ta.callback.take();
            let Some(mut callback) = callback else { continue };
            // SAFETY: the session is live while its announcer is; only its torrent list is read, through a shared borrow (RW-19c S1)
            let tor: *mut tr_torrent = unsafe { (*session).torrents__2().get(tor_id) };
            if !tor.is_null() {
                // SAFETY: tor is a live torrent of the session (looked up just now); no announcer borrow is live during the call
                callback(unsafe { &mut *tor }, &event);
            }
            // SAFETY: as the first block; the callback has returned
            if let Some(ta) = unsafe { &mut *this }.torrents_.get_mut(&tor_id) {
                if ta.callback.is_none() {
                    ta.callback = Some(callback);
                }
            }
            if tor.is_null() {
                return;
            }
        }
    }
}
//|
//|     void upkeep() override;
// [no-equivalent: declaration; definition in source section]
//|
//|     void onAnnounceDone(
//|         size_t tier_id,
//|         tr_announce_event event,
//|         bool is_running_on_success,
//|         tr_announce_response const& response);
// [no-equivalent: declaration; definition in source section]
//|     void onScrapeDone(tr_scrape_response const& response);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] tr_scrape_info* scrape_info(tr_interned_string url)
//|     {
impl tr_announcer_impl {
    pub fn scrape_info(&mut self, url: tr_interned_string) -> Option<&mut tr_scrape_info> {
//|         if (std::empty(url))
//|         {
        if url.empty() {
//|             return nullptr;
            return None;
//|         }
        }
//|
//|         auto const [it, is_new] = scrape_info_.try_emplace(url, url, TrMultiscrapeMax);
        // [deviation: announcer.052]
        let (it, is_new) = match self.scrape_info_.entry(url) {
            std::collections::btree_map::Entry::Vacant(e) => (e.insert(Box::new(tr_scrape_info::new(url, TrMultiscrapeMax as usize))), true),
            std::collections::btree_map::Entry::Occupied(e) => (e.into_mut(), false),
        };
//|         return &it->second;
        return Some(&mut **it);
//|     }
    } }
//|
//|     void scrape(tr_scrape_request const& request, tr_scrape_response_func on_response)
//|     {
impl tr_announcer_impl {
    // RW-20 rest (B79): `&mut self`; a completion that the transport runs inside this call is queued by the gate (CompletionGate)
    pub fn scrape(&mut self, request: &tr_scrape_request, on_response: tr_scrape_response_func) {
//|         TR_ASSERT(!is_shutting_down_);
        TR_ASSERT!(!self.is_shutting_down_);
        // [gap: Rust-only] RW-20: test transport seam (scrape); a test that installed a scrape sink gets the request instead of the network
        #[cfg(test)]
        if announce_test_sink::take_scrape(request) {
            return;
        }
//|
//|         if (auto const scrape_sv = request.scrape_url.sv();
//|             tr_strv_starts_with(scrape_sv, "http://"sv) || tr_strv_starts_with(scrape_sv, "https://"sv))
//|         {
        {
            let scrape_sv = request.scrape_url.sv();
            if tr_strv_starts_with__2(scrape_sv, sv!("http://")) || tr_strv_starts_with__2(scrape_sv, sv!("https://")) {
//|             tr_tracker_http_scrape(session, request, std::move(on_response));
                // SAFETY: `self.session` is the live session that owns this announcer (moved unsafe: the callee became `unsafe fn`, RS-18)
                unsafe { tr_tracker_http_scrape(self.session, request, on_response) };
//|         }
//|         else if (tr_strv_starts_with(scrape_sv, "udp://"sv))
//|         {
            } else if tr_strv_starts_with__2(scrape_sv, sv!("udp://")) {
//|             announcer_udp_.scrape(request, std::move(on_response));
                // SAFETY: the udp announcer is owned by the session and outlives this announcer, as in upstream; a separate object
                unsafe { (*self.announcer_udp_).scrape(request, on_response) }
//|         }
//|         else
//|         {
            } else {
//|             tr_logAddError(fmt::format(fmt::runtime(_("Unsupported URL: '{url}'")), fmt::arg("url", scrape_sv)));
                // [deviation: announcer.050]
                tr_logAddError!(shim::fmt_runtime(__!(b"Unsupported URL: '{url}'"), &[("url", &B(scrape_sv))]));
//|         }
            } }
//|     }
    } }
//|
//|     void announce(tr_announce_request const& request, tr_announce_response_func on_response)
//|     {
/// [gap: Rust-only] RW-20: test-only transport seam. The sink is per thread, so parallel tests do not see each other's requests.
#[cfg(test)]
pub(crate) mod announce_test_sink {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    /// (announce url, event) of every announce request that `tr_announcer_impl::announce` was given while the sink was installed.
    pub type Sink = Rc<RefCell<Vec<(Vec<u8>, tr_announce_event)>>>;
    /// (scrape url, info hashes) of every scrape request that `tr_announcer_impl::scrape` was given while the scrape sink was installed.
    pub type ScrapeSink = Rc<RefCell<Vec<(Vec<u8>, Vec<tr_sha1_digest_t>)>>>;
    thread_local! {
        static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
        static SCRAPE_SINK: RefCell<Option<ScrapeSink>> = const { RefCell::new(None) };
    }
    pub fn install() -> Sink {
        let sink = Sink::default();
        SINK.with(|s| *s.borrow_mut() = Some(sink.clone()));
        sink
    }
    pub fn uninstall() {
        SINK.with(|s| *s.borrow_mut() = None);
    }
    pub fn install_scrape() -> ScrapeSink {
        let sink = ScrapeSink::default();
        SCRAPE_SINK.with(|s| *s.borrow_mut() = Some(sink.clone()));
        sink
    }
    pub fn uninstall_scrape() {
        SCRAPE_SINK.with(|s| *s.borrow_mut() = None);
    }
    pub(super) fn take_scrape(request: &tr_scrape_request) -> bool {
        SCRAPE_SINK.with(|s| match s.borrow().as_ref() {
            Some(sink) => {
                sink.borrow_mut().push((request.scrape_url.sv().to_vec(), request.info_hash[..request.info_hash_count].to_vec()));
                true
            }
            None => false,
        })
    }
    pub(super) fn take(request: &tr_announce_request) -> bool {
        SINK.with(|s| match s.borrow().as_ref() {
            Some(sink) => {
                sink.borrow_mut().push((request.announce_url.sv().to_vec(), request.event));
                true
            }
            None => false,
        })
    }
}
impl tr_announcer_impl {
    // RW-20 rest (B79): `&mut self`; a completion that the transport runs inside this call is queued by the gate (CompletionGate)
    pub fn announce(&mut self, request: &tr_announce_request, on_response: tr_announce_response_func) {
//|         TR_ASSERT(!is_shutting_down_ || request.event == TR_ANNOUNCE_EVENT_STOPPED);
        TR_ASSERT!(!self.is_shutting_down_ || request.event == TR_ANNOUNCE_EVENT_STOPPED);
        // [gap: Rust-only] RW-20: test transport seam; a test that installed a sink gets the request instead of the network
        #[cfg(test)]
        if announce_test_sink::take(request) {
            return;
        }
//|
//|         if (auto const announce_sv = request.announce_url.sv();
//|             tr_strv_starts_with(announce_sv, "http://"sv) || tr_strv_starts_with(announce_sv, "https://"sv))
//|         {
        {
            let announce_sv = request.announce_url.sv();
            if tr_strv_starts_with__2(announce_sv, sv!("http://")) || tr_strv_starts_with__2(announce_sv, sv!("https://")) {
//|             tr_tracker_http_announce(session, request, std::move(on_response));
                // SAFETY: `self.session` is the live session that owns this announcer (moved unsafe: the callee became `unsafe fn`, RS-18)
                unsafe { tr_tracker_http_announce(self.session, request, on_response) };
//|         }
//|         else if (tr_strv_starts_with(announce_sv, "udp://"sv))
//|         {
            } else if tr_strv_starts_with__2(announce_sv, sv!("udp://")) {
//|             announcer_udp_.announce(request, std::move(on_response));
                // SAFETY: the udp announcer is owned by the session and outlives this announcer, as in upstream; a separate object
                unsafe { (*self.announcer_udp_).announce(request, on_response) }
//|         }
//|         else
//|         {
            } else {
//|             tr_logAddWarn(fmt::format(fmt::runtime(_("Unsupported URL: '{url}'")), fmt::arg("url", announce_sv)));
                // [deviation: announcer.051]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Unsupported URL: '{url}'"), &[("url", &B(announce_sv))]));
//|         }
            } }
//|     }
    } }
//|
//|     tr_session* const session;
// [no-equivalent: field; see struct tr_announcer_impl below]
//|
//| private:
// [no-equivalent: access specifier]
//|     void flushCloseMessages()
//|     {
impl tr_announcer_impl {
    fn flushCloseMessages(&mut self) {
//|         for (auto& stop : stops_)
//|         {
        let stops = std::mem::take(&mut self.stops_);
        // [deviation: announcer.053]
        for stop in stops {
//|             announce(stop, [](tr_announce_response const& /*response*/) {});
            self.announce(&stop.0, Some(Box::new(|_response: &tr_announce_response| {})));
//|         }
        }
//|
//|         stops_.clear();
        self.stops_.clear();
//|     }
    } }
//|
//|     static auto constexpr UpkeepInterval = 500ms;
impl tr_announcer_impl {
    const UpkeepInterval: milliseconds = milliseconds(500);
}
//|
//|     tr_announcer_udp& announcer_udp_;
// [no-equivalent: field; see struct tr_announcer_impl below]
//|
//|     std::map<tr_interned_string, tr_scrape_info> scrape_info_;
// [no-equivalent: field; see struct tr_announcer_impl below]
//|
//|     std::unique_ptr<libtransmission::Timer> const upkeep_timer_;
// [no-equivalent: field; see struct tr_announcer_impl below]
//|
//|     std::set<tr_announce_request, StopsCompare> stops_;
// [no-equivalent: field; see struct tr_announcer_impl below]
//|
//|     bool is_shutting_down_ = false;
// [no-equivalent: field; see struct tr_announcer_impl below]
//| };
// [gap: drop order]
#[repr(C)]
pub struct tr_announcer_impl {
    is_shutting_down_: bool,
    stops_: std::collections::BTreeSet<StopKey>,
    upkeep_timer_: Option<Box<dyn Timer>>,
    scrape_info_: std::collections::BTreeMap<tr_interned_string, Box<tr_scrape_info>>,
    // [gap: Rust-only] RW-20 rest: the per-torrent announcer state, keyed by torrent id (upstream: `tr_torrent::torrent_announcer`, a raw pointer owned by the announcer)
    torrents_: std::collections::HashMap<tr_torrent_id_t, Box<tr_torrent_announcer>>,
    // INVARIANT: owned by the same session, declared after announcer_ and dropped after it (closeImplPart2), so it outlives this announcer.
    announcer_udp_: *mut (dyn tr_announcer_udp + 'static),
    // INVARIANT: the session that owns this announcer in announcer_; it is dropped before the session is freed.
    pub session: *mut tr_session,
    // [gap: Rust-only] RW-20 rest (B79): the completion gate (see CompletionGate) and the announcer's own root pointer (the
    // `Box::into_raw` pointer that the timer and the root also hold), which the transport closures capture as upstream's
    // lambdas capture `this`; a pointer derived from a `&mut self` borrow would die with that borrow
    gate_: std::rc::Rc<CompletionGate>,
    self_ptr_: *mut tr_announcer_impl,
}
// [gap: Rust-only] BUG-24 (ANNOUNCER-B9): the session owns the announcer through this handle; the announcer allocation itself never moves through a `Box`, so the upkeep timer's pointer and every call below derive from the same raw root
// [deviation: announcer.659]
pub struct tr_announcer_root {
    inner: std::ptr::NonNull<tr_announcer_impl>,
}
impl tr_announcer_root {
    pub fn inner_ptr(&self) -> *mut tr_announcer_impl {
        self.inner.as_ptr()
    }
    // [gap: Rust-only] RW-20 step 2: the one `&mut` view of the announcer for the non-re-entrant methods (start/stop); the raw-receiver methods (H3) keep `inner_ptr`
    fn impl_mut(&mut self) -> &mut tr_announcer_impl {
        // SAFETY: inner is the live announcer, owned by this root; `&mut self` makes this the only borrow made through the root
        unsafe { self.inner.as_mut() }
    }
}
impl Drop for tr_announcer_root {
    fn drop(&mut self) {
        // SAFETY: inner came from Box::into_raw in tr_announcer_impl::new and is freed exactly once, here
        drop(unsafe { Box::from_raw(self.inner.as_ptr()) });
    }
}
impl tr_announcer for tr_announcer_root {
    fn addTorrent(&mut self, tor: &tr_torrent, callback: tr_tracker_callback) {
        self.impl_mut().addTorrent(tor, callback)
    }
    fn startTorrent(&mut self, tor: &tr_torrent) {
        self.impl_mut().startTorrent(tor)
    }
    fn stopTorrent(&mut self, tor: &tr_torrent) {
        self.impl_mut().stopTorrent(tor)
    }
    fn resetTorrent(&mut self, tor: &tr_torrent) {
        self.impl_mut().resetTorrent(tor)
    }
    fn removeTorrent(&mut self, tor: &tr_torrent) {
        self.impl_mut().removeTorrent(tor)
    }
    fn impl_ptr(&self) -> *mut tr_announcer_impl {
        self.inner.as_ptr()
    }
    fn startShutdown(&self) {
        // SAFETY: inner is the live announcer and no reference to it is live here (the session calls this from its close path, outside every announcer method)
        unsafe { (*self.inner.as_ptr()).startShutdown() }
    }
    fn upkeep(&self) {
        // SAFETY: inner is the live announcer and no reference to it is live here (called from the session, outside every announcer method); the entry takes the root pointer
        unsafe { tr_announcer_impl::upkeep(self.inner.as_ptr()) }
    }
}
//|
//| std::unique_ptr<tr_announcer> tr_announcer::create(tr_session* session, tr_announcer_udp& announcer_udp)
//| {
impl dyn tr_announcer {
    /// # Safety
    /// `session` must be a live `tr_session` that outlives the announcer; `announcer_udp` is owned by that session.
    // SAFETY: the contract is the `# Safety` section above; callers pass the session that owns the announcer
    pub unsafe fn create(session: *mut tr_session, announcer_udp: &mut dyn tr_announcer_udp) -> Option<Box<dyn tr_announcer>> {
//|     TR_ASSERT(session != nullptr);
        TR_ASSERT!(!session.is_null());
//|     return std::make_unique<tr_announcer_impl>(session, announcer_udp);
        // SAFETY: session is non-null (asserted above) and live, and the udp announcer is owned by the session that owns this announcer, as upstream
        return Some(Box::new(tr_announcer_root { inner: unsafe { tr_announcer_impl::new(session, announcer_udp) } }));
//| }
    } }
//|
//| // ---
//|
//| /* a row in tr_tier's list of trackers */
//| struct tr_tracker
//| {
//|     explicit tr_tracker(tr_announcer_impl* announcer, tr_announce_list::tracker_info const& info)
//|         : announce_url{ info.announce }
//|         , announce_parsed{ info.announce_parsed }
//|         , scrape_info{ std::empty(info.scrape) ? nullptr : announcer->scrape_info(info.scrape) }
//|         , id{ info.id }
//|     {
impl tr_tracker {
    pub fn new(announcer: &mut tr_announcer_impl, info: &tr_announce_list__tracker_info) -> Self {
        let mut this = Self {
            announce_url: info.announce,
            announce_parsed: info.announce_parsed,
            scrape_info: announcer.scrape_info(info.scrape).map(|si| si.scrape_url),
            tracker_id: Vec::new(),
            consecutive_failures: 0,
            id: info.id,
            seeder_count_: None,
            leecher_count_: None,
            download_count_: None,
            downloader_count_: None,
        };
//|     }
        this
    } }
//|
//|     [[nodiscard]] time_t getRetryInterval() const
//|     {
impl tr_tracker {
    pub fn getRetryInterval(&self) -> i64 {
//|         switch (consecutive_failures)
//|         {
        match self.consecutive_failures {
//|         case 0U:
//|             return 0U;
            0 => { return 0; }
//|
//|         case 1U:
//|             return 20U;
            1 => { return 20; }
//|
//|         case 2U:
//|             return tr_rand_int(60U) + (60U * 5U);
            2 => { return tr_rand_int(60u32).wrapping_add(60u32.wrapping_mul(5)) as i64; }
//|
//|         case 3U:
//|             return tr_rand_int(60U) + (60U * 15U);
            3 => { return tr_rand_int(60u32).wrapping_add(60u32.wrapping_mul(15)) as i64; }
//|
//|         case 4U:
//|             return tr_rand_int(60U) + (60U * 30U);
            4 => { return tr_rand_int(60u32).wrapping_add(60u32.wrapping_mul(30)) as i64; }
//|
//|         case 5U:
//|             return tr_rand_int(60U) + (60U * 60U);
            5 => { return tr_rand_int(60u32).wrapping_add(60u32.wrapping_mul(60)) as i64; }
//|
//|         default:
//|             return tr_rand_int(60U) + (60U * 120U);
            _ => { return tr_rand_int(60u32).wrapping_add(60u32.wrapping_mul(120)) as i64; }
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto seeder_count() const noexcept
//|     {
impl tr_tracker {
    pub fn seeder_count(&self) -> Option<i64> {
//|         return seeder_count_;
        return self.seeder_count_;
//|     }
    } }
//|
//|     constexpr bool set_seeder_count(std::optional<int64_t> seeder_count_in) noexcept
//|     {
impl tr_tracker {
    pub fn set_seeder_count(&mut self, seeder_count_in: Option<i64>) -> bool {
//|         if (seeder_count_in >= 0)
//|         {
        if seeder_count_in >= Some(0) {
//|             seeder_count_ = seeder_count_in;
            self.seeder_count_ = seeder_count_in;
//|             return true;
            return true;
//|         }
        }
//|         return false;
        return false;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto leecher_count() const noexcept
//|     {
impl tr_tracker {
    pub fn leecher_count(&self) -> Option<i64> {
//|         return leecher_count_;
        return self.leecher_count_;
//|     }
    } }
//|
//|     constexpr bool set_leecher_count(std::optional<int64_t> leecher_count_in) noexcept
//|     {
impl tr_tracker {
    pub fn set_leecher_count(&mut self, leecher_count_in: Option<i64>) -> bool {
//|         if (leecher_count_in >= 0)
//|         {
        if leecher_count_in >= Some(0) {
//|             leecher_count_ = leecher_count_in;
            self.leecher_count_ = leecher_count_in;
//|             return true;
            return true;
//|         }
        }
//|         return false;
        return false;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto download_count() const noexcept
//|     {
impl tr_tracker {
    pub fn download_count(&self) -> Option<i64> {
//|         return download_count_;
        return self.download_count_;
//|     }
    } }
//|
//|     constexpr bool set_download_count(std::optional<int64_t> download_count_in) noexcept
//|     {
impl tr_tracker {
    pub fn set_download_count(&mut self, download_count_in: Option<i64>) -> bool {
//|         if (download_count_in >= 0)
//|         {
        if download_count_in >= Some(0) {
//|             download_count_ = download_count_in;
            self.download_count_ = download_count_in;
//|             return true;
            return true;
//|         }
        }
//|         return false;
        return false;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto downloader_count() const noexcept
//|     {
impl tr_tracker {
    pub fn downloader_count(&self) -> Option<i64> {
//|         return downloader_count_;
        return self.downloader_count_;
//|     }
    } }
//|
//|     constexpr bool set_downloader_count(std::optional<int64_t> downloader_count_in) noexcept
//|     {
impl tr_tracker {
    pub fn set_downloader_count(&mut self, downloader_count_in: Option<i64>) -> bool {
//|         if (downloader_count_in >= 0)
//|         {
        if downloader_count_in >= Some(0) {
//|             downloader_count_ = downloader_count_in;
            self.downloader_count_ = downloader_count_in;
//|             return true;
            return true;
//|         }
        }
//|         return false;
        return false;
//|     }
    } }
//|
//|     tr_interned_string const announce_url;
// [no-equivalent: field; see struct tr_tracker below]
//|     tr_url_parsed_t const announce_parsed;
// [no-equivalent: field; see struct tr_tracker below]
//|     tr_scrape_info* const scrape_info;
// [no-equivalent: field; see struct tr_tracker below]
//|
//|     std::string tracker_id;
// [no-equivalent: field; see struct tr_tracker below]
//|
//|     size_t consecutive_failures = 0;
// [no-equivalent: field; see struct tr_tracker below]
//|
//|     tr_tracker_id_t const id;
// [no-equivalent: field; see struct tr_tracker below]
//|
//| private:
// [no-equivalent: access specifier]
//|     std::optional<int64_t> seeder_count_;
// [no-equivalent: field; see struct tr_tracker below]
//|     std::optional<int64_t> leecher_count_;
// [no-equivalent: field; see struct tr_tracker below]
//|     std::optional<int64_t> download_count_;
// [no-equivalent: field; see struct tr_tracker below]
//|     std::optional<int64_t> downloader_count_;
// [no-equivalent: field; see struct tr_tracker below]
//| };
#[derive(Clone, Debug)]
#[repr(C)]
pub struct tr_tracker {
    pub announce_url: tr_interned_string,
    pub announce_parsed: tr_url_parsed_t<'static>,
    /// UNS-10: the scrape URL, the key of the announcer's `scrape_info_` map (None when the tracker has no scrape URL)
    pub scrape_info: Option<tr_interned_string>,
    pub tracker_id: Vec<u8>,
    pub consecutive_failures: usize,
    pub id: tr_tracker_id_t,
    seeder_count_: Option<i64>,
    leecher_count_: Option<i64>,
    download_count_: Option<i64>,
    downloader_count_: Option<i64>,
}
//|
//| // ---
//|
//| /** @brief A group of trackers in a single tier, as per the multitracker spec */
//| struct tr_tier
//| {
//|     tr_tier(tr_announcer_impl* announcer, tr_torrent* tor_in, std::vector<tr_announce_list::tracker_info const*> const& infos)
//|         : tor{ tor_in }
//|     {
impl tr_tier {
// RW-20 rest: safe; only the id of `tor_in` is kept (the tier finds its torrent again by id through the session), and the tier is built in its own Box
pub fn new(announcer: &mut tr_announcer_impl, tor_in: &tr_torrent, infos: &[&tr_announce_list__tracker_info]) -> Box<Self> {
let mut this = Box::new(Self {
announce_events: std::collections::VecDeque::new(),
last_announce_str: Vec::new(),
last_scrape_str: Vec::new(),
byteCounts: [0; 3],
trackers: Vec::new(),
current_tracker_index_: None,
tor_id: tor_in.id(),
// INVARIANT: the session pointer of the announcer creating this tier; the announcer owns the tier and is dropped before the session is freed.
session: announcer.session,
scrapeAt: 0,
lastScrapeStartTime: 0,
lastScrapeTime: 0,
announceAt: 0,
manualAnnounceAllowedAt: 0,
lastAnnounceStartTime: 0,
lastAnnounceTime: 0,
id: tr_tier__next_key.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
announce_event_priority: 0,
scrapeIntervalSec: DefaultScrapeIntervalSec,
announceIntervalSec: Self::DefaultAnnounceIntervalSec,
announceMinIntervalSec: Self::DefaultAnnounceMinIntervalSec,
lastAnnouncePeerCount: 0,
lastScrapeSucceeded: false,
lastScrapeTimedOut: false,
lastAnnounceSucceeded: false,
lastAnnounceTimedOut: false,
isRunning: false,
isAnnouncing: false,
isScraping: false,
});
//|         trackers.reserve(std::size(infos));
this.trackers.reserve(infos.len());
//|         for (auto const* info : infos)
//|         {
for info in infos.iter() {
//|             trackers.emplace_back(announcer, *info);
this.trackers.push(tr_tracker::new(announcer, info));
//|         }
}
//|         useNextTracker();
this.useNextTracker();
//|         scrapeSoon();
this.scrapeSoon();
//|     }
this
}
}
//|
//|     [[nodiscard]] tr_tracker* currentTracker()
//|     {
impl tr_tier {
pub fn currentTracker(&mut self) -> Option<&mut tr_tracker> {
//|         if (!current_tracker_index_)
//|         {
if self.current_tracker_index_.is_none() {
//|             return nullptr;
return None;
//|         }
}
//|
//|         TR_ASSERT(*current_tracker_index_ < std::size(trackers));
TR_ASSERT!(self.current_tracker_index_.unwrap() < self.trackers.len());
//|         return &trackers[*current_tracker_index_];
return Some(&mut self.trackers[self.current_tracker_index_.unwrap()]);
//|     }
} }
//|
//|     [[nodiscard]] tr_tracker const* currentTracker() const
//|     {
impl tr_tier {
pub fn currentTracker__2(&self) -> Option<&tr_tracker> {
//|         if (!current_tracker_index_)
//|         {
if self.current_tracker_index_.is_none() {
//|             return nullptr;
return None;
//|         }
}
//|
//|         TR_ASSERT(*current_tracker_index_ < std::size(trackers));
TR_ASSERT!(self.current_tracker_index_.unwrap() < self.trackers.len());
//|         return &trackers[*current_tracker_index_];
return Some(&self.trackers[self.current_tracker_index_.unwrap()]);
//|     }
} }
//|
//|     [[nodiscard]] constexpr bool needsToAnnounce(time_t now) const
//|     {
impl tr_tier {
pub fn needsToAnnounce(&self, now: i64) -> bool {
//|         return !isAnnouncing && !isScraping && announceAt != 0 && announceAt <= now && !std::empty(announce_events);
return !self.isAnnouncing && !self.isScraping && self.announceAt != 0 && self.announceAt <= now && !self.announce_events.is_empty();
//|     }
} }
//|
//|     [[nodiscard]] bool needsToScrape(time_t now) const
//|     {
impl tr_tier {
pub fn needsToScrape(&self, now: i64) -> bool {
//|         auto const* const tracker = currentTracker();
let tracker: Option<&tr_tracker> = self.currentTracker__2();
//|
//|         return !isScraping && scrapeAt != 0 && scrapeAt <= now && tracker != nullptr && tracker->scrape_info != nullptr;
return !self.isScraping && self.scrapeAt != 0 && self.scrapeAt <= now && tracker.is_some_and(|t| t.scrape_info.is_some());
//|     }
} }
//|
//|     [[nodiscard]] auto countDownloaders() const
//|     {
impl tr_tier {
pub fn countDownloaders(&self) -> i64 {
//|         auto const* const tracker = currentTracker();
let tracker: Option<&tr_tracker> = self.currentTracker__2();
//|
//|         return tracker == nullptr ? 0 : tracker->downloader_count().value_or(-1) + tracker->leecher_count().value_or(-1);
return match tracker { None => 0, Some(t) => t.downloader_count().unwrap_or(-1) + t.leecher_count().unwrap_or(-1) };
//|     }
} }
//|
//|     tr_tracker* useNextTracker()
//|     {
impl tr_tier {
// RW-20 rest (review B79-R1 finding 9): the current tracker as an option of a reference (was a raw pointer)
pub fn useNextTracker(&mut self) -> Option<&mut tr_tracker> {
//|         // move our index to the next tracker in the tier
//|         if (std::empty(trackers))
//|         {
if self.trackers.is_empty() {
//|             current_tracker_index_ = std::nullopt;
self.current_tracker_index_ = None;
//|         }
//|         else if (!current_tracker_index_)
//|         {
} else if self.current_tracker_index_.is_none() {
//|             current_tracker_index_ = 0;
self.current_tracker_index_ = Some(0);
//|         }
//|         else
//|         {
} else {
//|             current_tracker_index_ = (*current_tracker_index_ + 1) % std::size(trackers);
self.current_tracker_index_ = Some(self.current_tracker_index_.unwrap().wrapping_add(1) % self.trackers.len());
//|         }
}
//|
//|         // reset some of the tier's fields
//|         scrapeIntervalSec = DefaultScrapeIntervalSec;
self.scrapeIntervalSec = DefaultScrapeIntervalSec;
//|         announceIntervalSec = DefaultAnnounceIntervalSec;
self.announceIntervalSec = Self::DefaultAnnounceIntervalSec;
//|         announceMinIntervalSec = DefaultAnnounceMinIntervalSec;
self.announceMinIntervalSec = Self::DefaultAnnounceMinIntervalSec;
//|         isAnnouncing = false;
self.isAnnouncing = false;
//|         isScraping = false;
self.isScraping = false;
//|         lastAnnounceStartTime = 0;
self.lastAnnounceStartTime = 0;
//|         lastScrapeStartTime = 0;
self.lastScrapeStartTime = 0;
//|
//|         return currentTracker();
return self.currentTracker();
//|     }
} }
//|
//|     [[nodiscard]] std::optional<size_t> indexOf(tr_interned_string announce_url) const
//|     {
impl tr_tier {
pub fn indexOf(&self, announce_url: tr_interned_string) -> Option<usize> {
//|         for (size_t i = 0, n = std::size(trackers); i < n; ++i)
//|         {
{
let mut i: usize = 0;
let n: usize = self.trackers.len();
while i < n {
//|             if (announce_url == trackers[i].announce_url)
//|             {
if announce_url == self.trackers[i].announce_url {
//|                 return i;
return Some(i);
//|             }
}
//|         }
i = i.wrapping_add(1);
}
}
//|
//|         return std::nullopt;
return None;
//|     }
} }
//|
//|     [[nodiscard]] auto buildLogName() const
//|     {
impl tr_tier {
// [gap: Rust-only] RW-20 rest: the tier's torrent, found by id through the session (upstream: the `tor` pointer); null if the torrent is gone
pub fn torrent_ptr(&self) -> *mut tr_torrent {
    // SAFETY: the session outlives its torrents and their tiers, as upstream requires; only the torrent list is read, through a shared borrow (RW-19c S1)
    unsafe { (*self.session).torrents__2().get(self.tor_id) }
}
// [gap: Rust-only] RW-20 step 2: the tier's torrent as a shared reference (one unsafe instead of one per read); callers must not hold it across a call that writes the torrent
pub fn torrent(&self) -> &tr_torrent {
    // SAFETY: the tier is dropped before its torrent leaves the session, so the lookup finds the live torrent, as upstream requires; a failed lookup panics instead of dereferencing null
    unsafe { self.torrent_ptr().as_ref() }.expect("torrent of tier")
}
pub fn buildLogName(&self) -> Vec<u8> {
//|         auto const* const tracker = currentTracker();
let tracker: Option<&tr_tracker> = self.currentTracker__2();
let tor_name: &[u8] = self.torrent().name();
//|         return tracker != nullptr ?
//|             fmt::format("{:s} at {:s}:{:d}", tor->name(), tracker->announce_parsed.host, tracker->announce_parsed.port) :
//|             fmt::format("{:s} at ?", tor->name());
return if let Some(tracker) = tracker {
let announce_parsed: &tr_url_parsed_t<'static> = &tracker.announce_parsed;
let host: &[u8] = announce_parsed.host;
// [deviation: announcer.100]
bformat!("{} at {}:{}", shim::B(tor_name), shim::B(host), announce_parsed.port)
} else {
// [deviation: announcer.101]
bformat!("{} at ?", shim::B(tor_name))
};
//|     }
} }
//|
//|     [[nodiscard]] bool canManualAnnounce() const
//|     {
impl tr_tier {
pub fn canManualAnnounce(&self) -> bool {
//|         return this->manualAnnounceAllowedAt <= tr_time();
return self.manualAnnounceAllowedAt <= tr_time();
//|     }
} }
//|
//|     void scheduleNextScrape()
//|     {
impl tr_tier {
pub fn scheduleNextScrape(&mut self) {
//|         scheduleNextScrape(this->scrapeIntervalSec);
self.scheduleNextScrape__2(self.scrapeIntervalSec);
//|     }
} }
//|
//|     void scrapeSoon()
//|     {
impl tr_tier {
pub fn scrapeSoon(&mut self) {
//|         scheduleNextScrape(0);
self.scheduleNextScrape__2(0);
//|     }
} }
//|
//|     void scheduleNextScrape(time_t interval_secs)
//|     {
impl tr_tier {
pub fn scheduleNextScrape__2(&mut self, interval_secs: i64) {
//|         this->scrapeAt = getNextScrapeTime(tor->session, this, interval_secs);
// SAFETY: the torrent's session is live for the torrent's lifetime, as upstream requires
let session: &tr_session = unsafe { &*self.torrent().session };
self.scrapeAt = Self::getNextScrapeTime(session, self, interval_secs);
//|     }
} }
//|
//|     std::deque<tr_announce_event> announce_events;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     std::string last_announce_str;
// [no-equivalent: field; see struct tr_tier below]
//|     std::string last_scrape_str;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     /* number of up/down/corrupt bytes since the last time we sent an
//|      * "event=stopped" message that was acknowledged by the tracker */
//|     std::array<uint64_t, 3> byteCounts = {};
// [no-equivalent: field; see struct tr_tier below]
//|
//|     std::vector<tr_tracker> trackers;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     std::optional<size_t> current_tracker_index_;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     tr_torrent* const tor;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     time_t scrapeAt = 0;
// [no-equivalent: field; see struct tr_tier below]
//|     time_t lastScrapeStartTime = 0;
// [no-equivalent: field; see struct tr_tier below]
//|     time_t lastScrapeTime = 0;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     time_t announceAt = 0;
// [no-equivalent: field; see struct tr_tier below]
//|     time_t manualAnnounceAllowedAt = 0;
// [no-equivalent: field; see struct tr_tier below]
//|     time_t lastAnnounceStartTime = 0;
// [no-equivalent: field; see struct tr_tier below]
//|     time_t lastAnnounceTime = 0;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     size_t const id = next_key++;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     int announce_event_priority = 0;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     time_t scrapeIntervalSec = DefaultScrapeIntervalSec;
// [no-equivalent: field; see struct tr_tier below]
//|     time_t announceIntervalSec = DefaultAnnounceIntervalSec;
// [no-equivalent: field; see struct tr_tier below]
//|     time_t announceMinIntervalSec = DefaultAnnounceMinIntervalSec;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     size_t lastAnnouncePeerCount = 0;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     bool lastScrapeSucceeded = false;
// [no-equivalent: field; see struct tr_tier below]
//|     bool lastScrapeTimedOut = false;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     bool lastAnnounceSucceeded = false;
// [no-equivalent: field; see struct tr_tier below]
//|     bool lastAnnounceTimedOut = false;
// [no-equivalent: field; see struct tr_tier below]
//|
//|     bool isRunning = false;
// [no-equivalent: field; see struct tr_tier below]
//|     bool isAnnouncing = false;
// [no-equivalent: field; see struct tr_tier below]
//|     bool isScraping = false;
// [no-equivalent: field; see struct tr_tier below]
//|
//| private:
// [no-equivalent: access specifier]
//|     // unless the tracker says otherwise, this is the announce interval
//|     static auto constexpr DefaultAnnounceIntervalSec = time_t{ 60 * 10 };
impl tr_tier {
const DefaultAnnounceIntervalSec: i64 = 60 * 10;
}
//|
//|     // unless the tracker says otherwise, this is the announce min_interval
//|     static auto constexpr DefaultAnnounceMinIntervalSec = time_t{ 60 * 2 };
impl tr_tier {
const DefaultAnnounceMinIntervalSec: i64 = 60 * 2;
}
//|
//|     [[nodiscard]] static time_t getNextScrapeTime(tr_session const* session, tr_tier const* tier, time_t interval_secs)
//|     {
impl tr_tier {
fn getNextScrapeTime(session: &tr_session, tier: &tr_tier, interval_secs: i64) -> i64 {
//|         // Maybe don't scrape paused torrents
//|         if (!tier->isRunning && !session->shouldScrapePausedTorrents())
//|         {
if !tier.isRunning && !session.shouldScrapePausedTorrents() {
//|             return 0;
return 0;
//|         }
}
//|
//|         /* Add the interval, and then increment to the nearest 10th second.
//|          * The latter step is to increase the odds of several torrents coming
//|          * due at the same time to improve multiscrape. */
//|         auto ret = tr_time() + interval_secs;
// [deviation: announcer.653] ANNOUNCER-B2: saturating sum / capped interval
let mut ret: i64 = tr_time().saturating_add(interval_secs);
//|         while (ret % 10U != 0U)
//|         {
while ret % 10 != 0 {
//|             ++ret;
ret += 1;
//|         }
}
//|
//|         return ret;
return ret;
//|     }
} }
//|
//|     static inline size_t next_key = {};
static tr_tier__next_key: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
//| };
#[repr(C)]
#[derive(Clone)]
pub struct tr_tier {
pub announce_events: std::collections::VecDeque<tr_announce_event>,
pub last_announce_str: Vec<u8>,
pub last_scrape_str: Vec<u8>,
pub byteCounts: [u64; 3],
pub trackers: Vec<tr_tracker>,
pub current_tracker_index_: Option<usize>,
pub tor_id: tr_torrent_id_t,
// INVARIANT: the session of the announcer that owns this tier; the tier is dropped (removeTorrent) before its torrent leaves the session.
pub session: *mut tr_session,
pub scrapeAt: i64,
pub lastScrapeStartTime: i64,
pub lastScrapeTime: i64,
pub announceAt: i64,
pub manualAnnounceAllowedAt: i64,
pub lastAnnounceStartTime: i64,
pub lastAnnounceTime: i64,
pub id: usize,
pub announce_event_priority: i32,
pub scrapeIntervalSec: i64,
pub announceIntervalSec: i64,
pub announceMinIntervalSec: i64,
pub lastAnnouncePeerCount: usize,
pub lastScrapeSucceeded: bool,
pub lastScrapeTimedOut: bool,
pub lastAnnounceSucceeded: bool,
pub lastAnnounceTimedOut: bool,
pub isRunning: bool,
pub isAnnouncing: bool,
pub isScraping: bool,
}
//|
//| // ---
//|
//| /**
//|  * @brief Opaque, per-torrent data structure for tracker announce information
//|  *
//|  * this opaque data structure can be found in tr_torrent.tiers
//|  */
//| struct tr_torrent_announcer
//| {
//|     tr_torrent_announcer(tr_announcer_impl* announcer, tr_torrent* tor)
//|     {
impl tr_torrent_announcer {
pub fn new(announcer: &mut tr_announcer_impl, tor: &tr_torrent) -> Self {
let mut this = Self { tiers: Vec::new(), callback: None };
//|         // build the trackers
//|         auto tier_to_infos = std::map<tr_tracker_tier_t, std::vector<tr_announce_list::tracker_info const*>>{};
let mut tier_to_infos: std::collections::BTreeMap<tr_tracker_tier_t, Vec<&tr_announce_list__tracker_info>> = std::collections::BTreeMap::new();
//|         auto const announce_list = getAnnounceList(tor);
let announce_list: tr_announce_list = Self::getAnnounceList(tor);
//|         for (auto const& info : announce_list)
//|         {
for info in announce_list.iter() {
//|             tier_to_infos[info.tier].emplace_back(&info);
tier_to_infos.entry(info.tier).or_default().push(info);
//|         }
}
//|
//|         for (auto const& [tier_num, infos] : tier_to_infos)
//|         {
for (tier_num, infos) in tier_to_infos.iter() {
//|             tiers.emplace_back(announcer, tor, infos);
this.tiers.push(tr_tier::new(announcer, tor, infos));
//|         }
}
//|     }
this
}
}
//|
//|     tr_tier* getTier(size_t tier_id)
//|     {
impl tr_torrent_announcer {
// RW-20 rest (review B79-R1 finding 9): an option of a reference into the tier list (was a raw pointer)
pub fn getTier(&mut self, tier_id: usize) -> Option<&mut tr_tier> {
//|         for (auto& tier : tiers)
//|         {
for tier in self.tiers.iter_mut() {
//|             if (tier.id == tier_id)
//|             {
if tier.id == tier_id {
//|                 return &tier;
return Some(&mut **tier);
//|             }
}
//|         }
}
//|
//|         return nullptr;
return None;
//|     }
} }
//|
//|     tr_tier* getTierFromScrape(tr_interned_string scrape_url)
//|     {
impl tr_torrent_announcer {
// RW-20 rest (review B79-R1 finding 9): an option of a reference into the tier list (was a raw pointer)
pub fn getTierFromScrape(&mut self, scrape_url: tr_interned_string) -> Option<&mut tr_tier> {
//|         for (auto& tier : tiers)
//|         {
for tier in self.tiers.iter_mut() {
//|             auto const* const tracker = tier.currentTracker();
let tracker: Option<&tr_tracker> = tier.currentTracker__2();
//|
//|             if (tracker != nullptr && tracker->scrape_info != nullptr && tracker->scrape_info->scrape_url == scrape_url)
//|             {
if tracker.is_some_and(|t| t.scrape_info == Some(scrape_url)) {
//|                 return &tier;
return Some(&mut **tier);
//|             }
}
//|         }
}
//|
//|         return nullptr;
return None;
//|     }
} }
//|
//|     [[nodiscard]] bool canManualAnnounce() const
//|     {
impl tr_torrent_announcer {
pub fn canManualAnnounce(&self) -> bool {
//|         return std::any_of(std::begin(tiers), std::end(tiers), [](auto const& tier) { return tier.canManualAnnounce(); });
return self.tiers.iter().any(|tier| tier.canManualAnnounce());
//|     }
} }
//|
//|     [[nodiscard]] bool findTracker(
//|         tr_interned_string announce_url,
//|         tr_tier const** setme_tier,
//|         tr_tracker const** setme_tracker) const
//|     {
impl tr_torrent_announcer {
// [gap: Rust-only] RW-20 step 2: the two out-pointers become the returned `Option<(&tr_tier, &tr_tracker)>` (same search order, same result)
pub fn findTracker(&self, announce_url: tr_interned_string) -> Option<(&tr_tier, &tr_tracker)> {
//|         for (auto const& tier : tiers)
//|         {
for tier in self.tiers.iter() {
//|             for (auto const& tracker : tier.trackers)
//|             {
for tracker in tier.trackers.iter() {
//|                 if (tracker.announce_url == announce_url)
//|                 {
if tracker.announce_url == announce_url {
//|                     *setme_tier = &tier;
// [out-parameter: returned in the tuple below]
//|                     *setme_tracker = &tracker;
// [out-parameter: returned in the tuple below]
//|                     return true;
return Some((&**tier, tracker));
//|                 }
}
//|             }
}
//|         }
}
//|
//|         return false;
return None;
//|     }
} }
//|
//|     std::vector<tr_tier> tiers;
// [no-equivalent: field; see struct tr_torrent_announcer below]
//|
//|     tr_tracker_callback callback;
// [no-equivalent: field; see struct tr_torrent_announcer below]
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] static tr_announce_list getAnnounceList(tr_torrent const* tor)
//|     {
impl tr_torrent_announcer {
fn getAnnounceList(tor: &tr_torrent) -> tr_announce_list {
//|         auto announce_list = tor->announce_list();
let mut announce_list: tr_announce_list = tor.announce_list().clone();
//|
//|         // if it's a public torrent, add the default trackers
//|         if (tor->is_public())
//|         {
if tor.is_public() {
//|             announce_list.add(tor->session->defaultTrackers());
// SAFETY: tor.session is live while the torrent is, as upstream requires
announce_list.add__3(unsafe { (*tor.session).defaultTrackers() });
//|         }
}
//|
//|         return announce_list;
return announce_list;
//|     }
} }
//| };
#[repr(C)]
pub struct tr_torrent_announcer {
pub tiers: Vec<Box<tr_tier>>,
pub callback: tr_tracker_callback,
}
//|
//| // --- PUBLISH
//|
//| namespace
//| {
impl tr_announcer_impl {
    /// [gap: Rust-only] RW-20 rest: the announcer state of the torrent with this id (the id-keyed lookup that replaced the torrent's raw `torrent_announcer` field)
    pub fn torrent_announcer(&mut self, id: tr_torrent_id_t) -> Option<&mut tr_torrent_announcer> {
        self.torrents_.get_mut(&id).map(|b| &mut **b)
    }
}
// [gap: Rust-only] RW-20 rest: the torrent's announcer state, looked up by torrent id in its session's announcer (None before addTorrent, after removeTorrent and after the announcer is gone); the shared read that the `tor.torrent_announcer` field used to give
fn torrent_announcer_of(tor: &tr_torrent) -> Option<&tr_torrent_announcer> {
    // SAFETY: the session and its announcer are live while the torrent is; announcer state is touched on the session thread only, and the entry is a Box that stays put until removeTorrent/resetTorrent
    unsafe { announcer_impl_of(tor.session).and_then(|imp| (*imp).torrents_.get(&tor.id()).map(|b| &**b)) }
}
// [gap: Rust-only] RW-20 rest: the same entry as a raw pointer, for the callback dispatch, which holds `&mut tr_torrent` at the same time
fn torrent_announcer_ptr(tor: &tr_torrent) -> Option<*mut tr_torrent_announcer> {
    // SAFETY: as torrent_announcer_of; the pointer is to the entry's Box, which stays put until removeTorrent/resetTorrent
    unsafe { announcer_impl_of(tor.session).and_then(|imp| (*imp).torrents_.get_mut(&tor.id()).map(|b| &mut **b as *mut tr_torrent_announcer)) }
}
// [gap: Rust-only] RW-20 rest: the announcer root of a session, None once the session dropped it
fn announcer_impl_of(session: *mut tr_session) -> Option<*mut tr_announcer_impl> {
    // SAFETY: session is live while its torrents are; only the shared field read, as the response callbacks do
    unsafe { (*session).announcer_.as_deref().map(|a| a.impl_ptr()) }
}
// [no-equivalent: anonymous namespace; items are private]
//| namespace publish_helpers
//| {
mod publish_helpers {
use super::*;
// [gap: Rust-only] RW-20 rest (review B79-R1 finding 1): the events built under the tier borrow, and whether the tier's
// torrent has a tracker callback (upstream tests this inline in each publish helper). The `&mut self` caller reads it from
// the same `torrents_` entry that holds the tier, so no helper looks the announcer up through the session while the
// announcer is borrowed; nothing changes the callback before the events are delivered (tr_announcer_impl::deliver)
pub struct tr_tracker_events {
pub has_callback: bool,
pub list: Vec<tr_tracker_event>,
}
impl tr_tracker_events {
pub fn new(has_callback: bool) -> Self {
Self { has_callback, list: Vec::new() }
}
}
//| void publishMessage(tr_tier* tier, std::string_view msg, tr_tracker_event::Type type)
//| {
// [deviation: announcer.601]
// [gap: Rust-only] RW-20: the publish helpers only build the event (while the tier is borrowed) and push it on `events`; `tr_announcer_impl::deliver` delivers the events, in order, after the borrow ends
pub fn publishMessage(tier: &tr_tier, msg: &[u8], r#type: tr_tracker_event__Type, events: &mut tr_tracker_events) {
//|     if (tier != nullptr && tier->tor != nullptr && tier->tor->torrent_announcer != nullptr &&
//|         tier->tor->torrent_announcer->callback != nullptr)
//|     {
if events.has_callback {
//|         auto* const ta = tier->tor->torrent_announcer;
//|         auto event = tr_tracker_event{};
let mut event = tr_tracker_event::new();
//|         event.type = type;
event.r#type = r#type;
//|         event.text = msg;
event.text = msg as *const [u8];
//|
//|         if (auto const* const current_tracker = tier->currentTracker(); current_tracker != nullptr)
//|         {
{
let current_tracker: Option<&tr_tracker> = tier.currentTracker__2();
if let Some(current_tracker) = current_tracker {
//|             event.announce_url = current_tracker->announce_url;
event.announce_url = current_tracker.announce_url;
//|         }
}
}
//|
//|         ta->callback(*tier->tor, &event);
events.list.push(event);
//|     }
}
//| }
}
//|
//| void publishErrorClear(tr_tier* tier)
//| {
pub fn publishErrorClear(tier: &tr_tier, events: &mut tr_tracker_events) {
//|     publishMessage(tier, ""sv, tr_tracker_event::Type::ErrorClear);
publishMessage(tier, sv!(""), tr_tracker_event__Type::ErrorClear, events);
//| }
}
//|
//| void publishWarning(tr_tier* tier, std::string_view msg)
//| {
pub fn publishWarning(tier: &tr_tier, msg: &[u8], events: &mut tr_tracker_events) {
//|     publishMessage(tier, msg, tr_tracker_event::Type::Warning);
publishMessage(tier, msg, tr_tracker_event__Type::Warning, events);
//| }
}
//|
//| void publishError(tr_tier* tier, std::string_view msg)
//| {
pub fn publishError(tier: &tr_tier, msg: &[u8], events: &mut tr_tracker_events) {
//|     publishMessage(tier, msg, tr_tracker_event::Type::Error);
publishMessage(tier, msg, tr_tracker_event__Type::Error, events);
//| }
}
//|
//| void publishPeerCounts(
//|     tr_tier* tier,
//|     std::optional<int64_t> seeders,
//|     std::optional<int64_t> leechers,
//|     std::optional<int64_t> downloaders)
//| {
pub fn publishPeerCounts(tier: &tr_tier, seeders: Option<i64>, leechers: Option<i64>, downloaders: Option<i64>, events: &mut tr_tracker_events) {
//|     if (tier->tor->torrent_announcer->callback != nullptr)
//|     {
if events.has_callback {
//|         auto e = tr_tracker_event{};
let mut e = tr_tracker_event::new();
//|         e.type = tr_tracker_event::Type::Counts;
e.r#type = tr_tracker_event__Type::Counts;
//|         e.seeders = seeders;
e.seeders = seeders;
//|         e.leechers = leechers;
e.leechers = leechers;
//|         e.downloaders = downloaders;
e.downloaders = downloaders;
//|         tr_logAddDebugTier(
//|             tier,
//|             fmt::format(
//|                 "peer counts: {} seeders, {} leechers, {} downloaders.",
//|                 seeders.value_or(-1),
//|                 leechers.value_or(-1),
//|                 downloaders.value_or(-1)));
// [deviation: announcer.102]
tr_logAddDebugTier!(tier, bformat!("peer counts: {} seeders, {} leechers, {} downloaders.", seeders.unwrap_or(-1), leechers.unwrap_or(-1), downloaders.unwrap_or(-1)));
//|
//|         tier->tor->torrent_announcer->callback(*tier->tor, &e);
events.list.push(e);
//|     }
}
//| }
}
//|
//| void publishPeersPex(tr_tier* tier, std::vector<tr_pex> const& pex)
//| {
pub fn publishPeersPex(tier: &tr_tier, pex: &Vec<tr_pex>, events: &mut tr_tracker_events) {
//|     if (tier->tor->torrent_announcer->callback != nullptr)
//|     {
if events.has_callback {
//|         auto e = tr_tracker_event{};
let mut e = tr_tracker_event::new();
//|         e.type = tr_tracker_event::Type::Peers;
e.r#type = tr_tracker_event__Type::Peers;
//|         e.pex = pex;
e.pex = pex.clone();
//|         tr_logAddDebugTier(tier, fmt::format("tracker gave a list of {} peers.", std::size(pex)));
// [deviation: announcer.103]
tr_logAddDebugTier!(tier, bformat!("tracker gave a list of {} peers.", pex.len()));
//|
//|         tier->tor->torrent_announcer->callback(*tier->tor, &e);
events.list.push(e);
//|     }
}
//| }
}
//| } // namespace publish_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| tr_torrent_announcer* tr_announcer_impl::addTorrent(tr_torrent* tor, tr_tracker_callback callback)
//| {
impl tr_announcer_impl {
pub fn addTorrent(&mut self, tor: &tr_torrent, callback: tr_tracker_callback) {
//|     TR_ASSERT(tr_isTorrent(tor));
// SAFETY: `tor` is a reference, live for the call (moved unsafe: the callee became `unsafe fn`, RS-18)
TR_ASSERT!(unsafe { tr_isTorrent_ptr(tor) });
//|
//|     auto* ta = new tr_torrent_announcer{ this, tor };
let mut ta = Box::new(tr_torrent_announcer::new(self, tor));
//|     ta->callback = std::move(callback);
ta.callback = callback;
//|     return ta;
// [gap: Rust-only] RW-20 rest: the announcer is kept in the id-keyed map instead of being returned for the torrent to hold
self.torrents_.insert(tor.id(), ta);
//| }
} }
//|
//| // ---
//|
//| bool tr_announcerCanManualAnnounce(tr_torrent const* tor)
//| {
pub fn tr_announcerCanManualAnnounce(tor: &tr_torrent) -> bool {
//|     TR_ASSERT(tr_isTorrent(tor));
// SAFETY: `tor` is a reference, live for the call (moved unsafe: the callee became `unsafe fn`, RS-18)
TR_ASSERT!(unsafe { tr_isTorrent_ptr(tor) });
//|     TR_ASSERT(tor->torrent_announcer != nullptr);
let tor_ref: &tr_torrent = tor;
TR_ASSERT!(torrent_announcer_of(tor_ref).is_some());
//|
//|     return tor->is_running() && tor->torrent_announcer->canManualAnnounce();
return tor_ref.is_running() && torrent_announcer_of(tor_ref).expect("torrent_announcer is set while the torrent is live").canManualAnnounce();
//| }
}
//|
//| time_t tr_announcerNextManualAnnounce(tr_torrent const* tor)
//| {
pub fn tr_announcerNextManualAnnounce(tor: &tr_torrent) -> Option<i64> {
//|     time_t ret = ~(time_t)0;
// [deviation: announcer.655] ANNOUNCER-B3: start at the maximum, so the minimum over running tiers is returned
let mut ret: i64 = i64::MAX;
//|
//|     for (auto const& tier : tor->torrent_announcer->tiers)
//|     {
let tiers: &Vec<Box<tr_tier>> = &torrent_announcer_of(tor).expect("torrent_announcer is set while the torrent is live").tiers;
for tier in tiers.iter() {
//|         if (tier.isRunning)
//|         {
if tier.isRunning {
//|             ret = std::min(ret, tier.manualAnnounceAllowedAt);
ret = std::cmp::min(ret, tier.manualAnnounceAllowedAt);
//|         }
}
//|     }
}
//|
//|     return ret;
// [deviation: announcer.655] ANNOUNCER-B3: no running tier gives None (the RPC layer maps it to -1)
return if ret == i64::MAX { None } else { Some(ret) };
//| }
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace announce_helpers
//| {
mod announce_helpers {
    use super::*;
//| void tr_logAddTrace_tier_announce_queue(tr_tier const* tier)
//| {
pub fn tr_logAddTrace_tier_announce_queue(tier: &tr_tier) {
//|     if (!tr_logLevelIsActive(TR_LOG_TRACE) || std::empty(tier->announce_events))
//|     {
if !tr_logLevelIsActive(TR_LOG_TRACE) || tier.announce_events.is_empty() {
//|         return;
return;
//|     }
}
//|
//|     auto buf = std::string{};
let mut buf: Vec<u8> = Vec::new();
//|     auto const& events = tier->announce_events;
let events = &tier.announce_events;
//|     buf.reserve(std::size(events) * 20);
buf.reserve(events.len().wrapping_mul(20));
//|     for (size_t i = 0, n = std::size(events); i < n; ++i)
//|     {
let mut i: usize = 0;
let n: usize = events.len();
while i < n {
//|         fmt::format_to(std::back_inserter(buf), "[{:d}:{:s}]", i, tr_announce_event_get_string(events[i]));
// [deviation: announcer.150]
bwrite!(buf, "[{}:{}]", i, shim::B(tr_announce_event_get_string(events[i])));
//|     }
i = i.wrapping_add(1);
}
//|
//|     tr_logAddTraceTier(tier, std::move(buf));
tr_logAddTraceTier!(tier, buf);
//| }
}
//|
//| // higher priorities go to the front of the announce queue
//| void tier_update_announce_priority(tr_tier* tier)
//| {
pub fn tier_update_announce_priority(tier: &mut tr_tier) {
//|     int priority = -1;
let mut priority: i32 = -1;
//|
//|     for (auto const& event : tier->announce_events)
//|     {
for event in tier.announce_events.iter() {
//|         priority = std::max(priority, int{ event });
priority = std::cmp::max(priority, event.0 as i32);
//|     }
}
//|
//|     tier->announce_event_priority = priority;
tier.announce_event_priority = priority;
//| }
}
//|
//| void tier_announce_remove_trailing(tr_tier* tier, tr_announce_event e)
//| {
pub fn tier_announce_remove_trailing(tier: &mut tr_tier, e: tr_announce_event) {
//|     while (!std::empty(tier->announce_events) && tier->announce_events.back() == e)
//|     {
while !tier.announce_events.is_empty() && *tier.announce_events.back().unwrap() == e {
//|         tier->announce_events.pop_back();
tier.announce_events.pop_back();
//|     }
}
//|
//|     tier_update_announce_priority(tier);
tier_update_announce_priority(tier);
//| }
}
//|
//| void tier_announce_event_push(tr_tier* tier, tr_announce_event e, time_t announce_at)
//| {
pub fn tier_announce_event_push(tier: &mut tr_tier, e: tr_announce_event, announce_at: i64) {
//|     TR_ASSERT(tier != nullptr);
// tier is a reference here, so the null check always holds
// [deviation: announcer.650]
// [gap: TR_ASSERT on a reference-typed parameter]
TR_ASSERT!(true);
//|
//|     tr_logAddTrace_tier_announce_queue(tier);
tr_logAddTrace_tier_announce_queue(tier);
//|     tr_logAddTraceTier(tier, fmt::format("queued '{}'", tr_announce_event_get_string(e)));
// [deviation: announcer.151]
tr_logAddTraceTier!(tier, bformat!("queued '{}'", shim::B(tr_announce_event_get_string(e))));
//|
//|     auto& events = tier->announce_events;
// [no-equivalent: local reference alias; each use is the place expression tier.announce_events]
//|     if (!std::empty(events))
//|     {
if !tier.announce_events.is_empty() {
//|         /* special case #1: if we're adding a "stopped" event,
//|          * dump everything leading up to it except "completed" */
//|         if (e == TR_ANNOUNCE_EVENT_STOPPED)
//|         {
if e == TR_ANNOUNCE_EVENT_STOPPED {
//|             auto const has_completed = std::find(std::begin(events), std::end(events), TR_ANNOUNCE_EVENT_COMPLETED) !=
//|                 std::end(events);
let has_completed: bool = tier.announce_events.iter().position(|x| *x == TR_ANNOUNCE_EVENT_COMPLETED).unwrap_or(tier.announce_events.len()) != tier.announce_events.len();
//|             events.clear();
tier.announce_events.clear();
//|             if (has_completed)
//|             {
if has_completed {
//|                 events.push_back(TR_ANNOUNCE_EVENT_COMPLETED);
tier.announce_events.push_back(TR_ANNOUNCE_EVENT_COMPLETED);
//|             }
}
//|         }
}
//|
//|         /* special case #2: dump all empty strings leading up to this event */
//|         tier_announce_remove_trailing(tier, TR_ANNOUNCE_EVENT_NONE);
tier_announce_remove_trailing(tier, TR_ANNOUNCE_EVENT_NONE);
//|
//|         /* special case #3: no consecutive duplicates */
//|         tier_announce_remove_trailing(tier, e);
tier_announce_remove_trailing(tier, e);
//|     }
}
//|
//|     /* add it */
//|     events.push_back(e);
tier.announce_events.push_back(e);
//|     tier->announceAt = announce_at;
tier.announceAt = announce_at;
//|     tier_update_announce_priority(tier);
tier_update_announce_priority(tier);
//|
//|     tr_logAddTrace_tier_announce_queue(tier);
tr_logAddTrace_tier_announce_queue(tier);
//|     tr_logAddTraceTier(tier, fmt::format("announcing in {} seconds", difftime(announce_at, tr_time())));
// [deviation: announcer.152]
tr_logAddTraceTier!(tier, bformat!("announcing in {} seconds", shim::fmt_float((announce_at - tr_time()) as f64)));
//| }
}
//|
//| auto tier_announce_event_pull(tr_tier* tier)
//| {
pub fn tier_announce_event_pull(tier: &mut tr_tier) -> tr_announce_event {
//|     auto const e = tier->announce_events.front();
let e: tr_announce_event = *tier.announce_events.front().unwrap();
//|     tier->announce_events.pop_front();
tier.announce_events.pop_front();
//|     tier_update_announce_priority(tier);
tier_update_announce_priority(tier);
//|     return e;
return e;
//| }
}
//|
//| bool isUnregistered(char const* errmsg)
//| {
pub fn isUnregistered(errmsg: Option<&[u8]>) -> bool {
//|     auto const lower = tr_strlower(errmsg != nullptr ? errmsg : "");
let lower = tr_strlower(errmsg.unwrap_or(b""));
//|
//|     auto constexpr Keys = std::array<std::string_view, 2>{ "unregistered torrent"sv, "torrent not registered"sv };
const Keys: [&[u8]; 2] = [sv!("unregistered torrent"), sv!("torrent not registered")];
//|
//|     return std::any_of(std::begin(Keys), std::end(Keys), [&lower](auto const& key) { return tr_strv_contains(lower, key); });
return Keys.iter().any(|key| tr_strv_contains(&lower, *key));
//| }
}
//|
//| void on_announce_error(tr_tier* tier, char const* err, tr_announce_event e, time_t interval = {})
//| {
pub fn on_announce_error(tier: &mut tr_tier, err: &[u8], e: tr_announce_event, mut interval: i64) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|
//|     auto* current_tracker = tier->currentTracker();
//|     auto const announce_url = current_tracker != nullptr ? tr_urlTrackerLogName(current_tracker->announce_url) : "nullptr"s;
let announce_url: Vec<u8> = if let Some(t) = tier.currentTracker__2() { tr_urlTrackerLogName(t.announce_url.sv()) } else { b"nullptr".to_vec() };
//|
//|     /* increment the error count */
//|     if (current_tracker != nullptr)
//|     {
if let Some(t) = tier.currentTracker() {
//|         ++current_tracker->consecutive_failures;
t.consecutive_failures = t.consecutive_failures.wrapping_add(1);
//|     }
}
//|
//|     /* set the error message */
//|     tier->last_announce_str = err;
tier.last_announce_str = err.to_vec();
//|
//|     /* switch to the next tracker */
//|     current_tracker = tier->useNextTracker();
tier.useNextTracker();
//|
//|     if (isUnregistered(err))
//|     {
if isUnregistered(Some(err)) {
//|         tr_logAddErrorTier(
//|             tier,
//|             fmt::format(
//|                 fmt::runtime(_("Announce error: {error} ({url})")),
//|                 fmt::arg("error", err),
//|                 fmt::arg("url", announce_url)));
// [deviation: announcer.153]
tr_logAddErrorTier!(tier, shim::fmt_runtime(__!(b"Announce error: {error} ({url})"), &[("error", &shim::B(err)), ("url", &shim::B(&announce_url))]));
//|     }
}
//|     else
//|     {
else {
//|         /* schedule a reannounce */
//|         interval = std::max(interval, current_tracker->getRetryInterval());
// RW-20 step 2: upstream dereferences the unchecked pointer; an absent tracker is a precondition violation
interval = std::cmp::max(interval, tier.currentTracker__2().expect("on_announce_error: tier has a current tracker").getRetryInterval());
//|         tr_logAddWarnTier(
//|             tier,
//|             fmt::format(
//|                 fmt::runtime(tr_ngettext(
//|                     "Announce error: {error} (Retrying in {count} second) ({url})",
//|                     "Announce error: {error} (Retrying in {count} seconds) ({url})",
//|                     interval)),
//|                 fmt::arg("error", err),
//|                 fmt::arg("count", interval),
//|                 fmt::arg("url", announce_url)));
// [deviation: announcer.154]
tr_logAddWarnTier!(tier, shim::fmt_runtime(tr_ngettext!(sv!("Announce error: {error} (Retrying in {count} second) ({url})"), sv!("Announce error: {error} (Retrying in {count} seconds) ({url})"), interval), &[("error", &shim::B(err)), ("count", &interval), ("url", &shim::B(&announce_url))]));
//|         tier_announce_event_push(tier, e, tr_time() + interval);
// [deviation: announcer.653] ANNOUNCER-B2: saturating sum / capped interval
tier_announce_event_push(tier, e, tr_time().saturating_add(interval));
//|     }
}
//| }
}
//|
//| [[nodiscard]] tr_announce_request create_announce_request(
//|     tr_announcer_impl const* const announcer,
//|     tr_torrent* const tor,
//|     tr_tier const* const tier,
//|     tr_announce_event const event)
//| {
pub fn create_announce_request(announcer: &tr_announcer_impl, tor: &tr_torrent, tier: &tr_tier, event: tr_announce_event) -> tr_announce_request {
//|     auto const* const current_tracker = tier->currentTracker();
let current_tracker: Option<&tr_tracker> = tier.currentTracker__2();
//|     TR_ASSERT(current_tracker != nullptr);
TR_ASSERT!(current_tracker.is_some());
// SAFETY-free deref below: upstream dereferences without a check, an absent tracker is a precondition violation
let current_tracker: &tr_tracker = current_tracker.expect("create_announce_request: tier has a current tracker");
//|
//|     auto req = tr_announce_request{};
let mut req = tr_announce_request::new();
//|     req.port = announcer->session->advertisedPeerPort();
// SAFETY: announcer and its session are live, as upstream requires
req.port = unsafe { (*announcer.session).advertisedPeerPort() };
//|     req.announce_url = current_tracker->announce_url;
req.announce_url = current_tracker.announce_url.clone();
//|     req.tracker_id = current_tracker->tracker_id;
req.tracker_id = current_tracker.tracker_id.clone();
//|     req.info_hash = tor->info_hash();
req.info_hash = *tor.info_hash();
//|     req.peer_id = tor->peer_id();
req.peer_id = *tor.peer_id();
//|     req.up = tier->byteCounts[TR_ANN_UP];
req.up = tier.byteCounts[TR_ANN_UP as usize];
//|     req.down = tier->byteCounts[TR_ANN_DOWN];
req.down = tier.byteCounts[TR_ANN_DOWN as usize];
//|     req.corrupt = tier->byteCounts[TR_ANN_CORRUPT];
req.corrupt = tier.byteCounts[TR_ANN_CORRUPT as usize];
//|     req.leftUntilComplete = tor->has_metainfo() ? tor->total_size() - tor->has_total() : INT64_MAX;
req.leftUntilComplete = if tor.has_metainfo() { tor.total_size().wrapping_sub(tor.has_total()) } else { i64::MAX as u64 };
//|     req.event = event;
req.event = event;
//|     req.numwant = event == TR_ANNOUNCE_EVENT_STOPPED ? 0 : Numwant;
req.numwant = if event == TR_ANNOUNCE_EVENT_STOPPED { 0 } else { Numwant as i64 };
//|     req.key = tor->announce_key();
req.key = tor.announce_key();
//|     req.partial_seed = tor->is_partial_seed();
req.partial_seed = tor.is_partial_seed();
//|     req.log_name = tier->buildLogName();
req.log_name = tier.buildLogName().to_vec();
//|     return req;
return req;
//| }
}
//|
//| [[nodiscard]] tr_tier* getTier(tr_announcer_impl* announcer, tr_sha1_digest_t const& info_hash, size_t tier_id)
//| {
// RW-20 rest (review B79-R1 findings 1, 9): the tier as a reference, with the callback presence of the same torrent announcer
// entry (for the publish helpers; see publish_helpers::tr_tracker_events)
pub fn getTier<'a>(announcer: Option<&'a mut tr_announcer_impl>, info_hash: &tr_sha1_digest_t, tier_id: usize) -> Option<(&'a mut tr_tier, bool)> {
//|     if (announcer == nullptr)
//|     {
if announcer.is_none() {
//|         return nullptr;
return None;
//|     }
}
//|
//|     auto* const tor = announcer->session->torrents().get(info_hash);
let announcer: &mut tr_announcer_impl = announcer.unwrap();
// SAFETY: announcer and its session are live, as upstream requires; only the torrent list is read, through a shared borrow (RW-19c S1)
let tor: *mut tr_torrent = unsafe { (*announcer.session).torrents__2().get__2(info_hash) };
//|     if (tor == nullptr || tor->torrent_announcer == nullptr)
//|     {
// RW-20 rest: the announcer is found by the torrent's id in the announcer's map (tor is checked non-null before its id is read)
// SAFETY: tor is non-null here (checked in the condition), and a live torrent of the session, as upstream requires
let tor_id: Option<tr_torrent_id_t> = if tor.is_null() { None } else { Some(unsafe { (*tor).id() }) };
let ta: Option<&mut Box<tr_torrent_announcer>> = tor_id.and_then(|id| announcer.torrents_.get_mut(&id));
if ta.is_none() {
//|         return nullptr;
return None;
//|     }
}
//|
//|     return tor->torrent_announcer->getTier(tier_id);
let ta: &mut tr_torrent_announcer = ta.unwrap();
let has_callback: bool = ta.callback.is_some();
return ta.getTier(tier_id).map(|tier| (tier, has_callback));
//| }
}
//| } // namespace announce_helpers
}
//|
//| void torrentAddAnnounce(tr_torrent* tor, tr_announce_event e, time_t announce_at)
//| {
// [gap: Rust-only] RW-20 step 2: the one place that turns a live torrent's announcer into `&mut` tiers for the torrent-facing functions, so they take `&tr_torrent`
fn for_each_tier_mut(tor: &tr_torrent, mut f: impl FnMut(&mut tr_tier)) {
    // announcer state is touched on the session thread only and `f` holds no other reference to the tiers
    let ta = torrent_announcer_ptr(tor).expect("torrent_announcer is set while the torrent is live");
    // SAFETY: ta is the entry's Box, live until removeTorrent/resetTorrent, which `f` does not call; the exclusive borrow lasts for this walk only
    for tier in unsafe { &mut *ta }.tiers.iter_mut() {
        f(tier);
    }
}
// [gap: Rust-only] RW-20 rest: the same walk over an announcer entry the caller already holds (the `&mut self` methods of the announcer, which must not look the entry up through the session again)
fn torrentAddAnnounce_in(ta: &mut tr_torrent_announcer, e: tr_announce_event, announce_at: i64) {
    for tier in ta.tiers.iter_mut() {
        announce_helpers::tier_announce_event_push(tier, e, announce_at);
    }
}
fn torrentAddAnnounce(tor: &tr_torrent, e: tr_announce_event, announce_at: i64) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|
//|     // tell each tier to announce
//|     for (auto& tier : tor->torrent_announcer->tiers)
//|     {
for_each_tier_mut(tor, |tier| {
//|         tier_announce_event_push(&tier, e, announce_at);
announce_helpers::tier_announce_event_push(tier, e, announce_at);
//|     }
});
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_announcer_impl::onAnnounceDone(
//|     size_t tier_id,
//|     tr_announce_event event,
//|     bool is_running_on_success,
//|     tr_announce_response const& response)
//| {
impl tr_announcer_impl {
// [gap: Rust-only] RW-20 rest (B79): an outermost entry (see CompletionGate), pointer form as the transport closures and the
// tests call it: the `&mut self` body below, then the delivery of its events with no borrow live, then the drain
/// # Safety
/// `this` is the live announcer and no reference to it is live.
// SAFETY: the contract is documented above
pub unsafe fn onAnnounceDone(this: *mut Self, tier_id: usize, event: tr_announce_event, is_running_on_success: bool, response: &tr_announce_response) {
    // SAFETY: per the contract no reference to the announcer is live; the gate is a separate allocation
    let gate = unsafe { (*this).gate_.clone() };
    {
        let _busy = gate.enter();
        // SAFETY: as above
        unsafe { Self::onAnnounceDone_now(this, tier_id, event, is_running_on_success, response) };
    }
    // SAFETY: as above
    unsafe { Self::drain(this, &gate) };
}
// [gap: Rust-only] RW-20 rest (B79): the completion under the caller's gate scope: body, then delivery
/// # Safety
/// As `onAnnounceDone`; the caller holds a gate scope.
// SAFETY: the contract is documented above
unsafe fn onAnnounceDone_now(this: *mut Self, tier_id: usize, event: tr_announce_event, is_running_on_success: bool, response: &tr_announce_response) {
    // SAFETY: per the contract no other reference to the announcer is live; this one ends with the call
    let done = unsafe { &mut *this }.onAnnounceDone_tier(tier_id, event, is_running_on_success, response);
    // [deviation: announcer.660]
    if let Some((tor_id, events)) = done {
        // SAFETY: the borrow above has ended; the event texts point into `response`, which the caller holds
        unsafe { Self::deliver(this, tor_id, events) };
    }
}
// RW-20 rest (B79): upstream's onAnnounceDone body, `&mut self`; it returns the torrent id and the events it built, which the
// entry delivers right after it returns (the point where base dispatched them, DEV announcer.660)
fn onAnnounceDone_tier(&mut self, tier_id: usize, event: tr_announce_event, is_running_on_success: bool, response: &tr_announce_response) -> Option<(tr_torrent_id_t, Vec<tr_tracker_event>)> {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|     using namespace publish_helpers;
// [no-equivalent: using-directive]
//|
//|     auto* const tier = getTier(this, response.info_hash, tier_id);
let session: *mut tr_session = self.session;
let found = announce_helpers::getTier(Some(self), &response.info_hash, tier_id);
//|     if (tier == nullptr)
//|     {
let Some((tier, has_callback)) = found else {
//|         return;
return None;
//|     }
};
// [gap: Rust-only] RW-20: the events are collected under the tier borrow and delivered after it, in the same order (see tr_announcer_impl::deliver)
let mut events = publish_helpers::tr_tracker_events::new(has_callback);
//|
//|     auto const now = tr_time();
let now = tr_time();
//|
//|     tr_logAddTraceTier(
//|         tier,
//|         fmt::format(
//|             "Got announce response: "
//|             "connected:{} "
//|             "timeout:{} "
//|             "seeders:{} "
//|             "leechers:{} "
//|             "downloads:{} "
//|             "interval:{} "
//|             "min_interval:{} "
//|             "tracker_id_str:{} "
//|             "pex:{} "
//|             "pex6:{} "
//|             "err:{} "
//|             "warn:{}",
//|             response.did_connect,
//|             response.did_timeout,
//|             response.seeders.value_or(-1),
//|             response.leechers.value_or(-1),
//|             response.downloads.value_or(-1),
//|             response.interval,
//|             response.min_interval,
//|             (!std::empty(response.tracker_id) ? response.tracker_id.c_str() : "none"),
//|             std::size(response.pex),
//|             std::size(response.pex6),
//|             (!std::empty(response.errmsg) ? response.errmsg.c_str() : "none"),
//|             (!std::empty(response.warning) ? response.warning.c_str() : "none")));
// [deviation: announcer.155]
tr_logAddTraceTier!(tier, bformat!("Got announce response: connected:{} timeout:{} seeders:{} leechers:{} downloads:{} interval:{} min_interval:{} tracker_id_str:{} pex:{} pex6:{} err:{} warn:{}",
    response.did_connect,
    response.did_timeout,
    response.seeders.unwrap_or(-1),
    response.leechers.unwrap_or(-1),
    response.downloads.unwrap_or(-1),
    response.interval,
    response.min_interval,
    if !response.tracker_id.is_empty() { shim::B(&response.tracker_id) } else { shim::B(b"none") },
    response.pex.len(),
    response.pex6.len(),
    if !response.errmsg.is_empty() { shim::B(&response.errmsg) } else { shim::B(b"none") },
    if !response.warning.is_empty() { shim::B(&response.warning) } else { shim::B(b"none") }));
//|
//|     // https://github.com/arvidn/libtorrent/issues/5084#issuecomment-688516452
//|     if (response.min_interval != 0)
if response.min_interval != 0 {
//|     {
//|         tier->announceMinIntervalSec = response.min_interval;
// [deviation: announcer.653] ANNOUNCER-B2: clamp to i32::MAX; UDP counts are u32
tier.announceMinIntervalSec = response.min_interval.min(i32::MAX as i64);
//|     }
}
//|
//|     if (response.interval != 0)
if response.interval != 0 {
//|     {
//|         tier->announceIntervalSec = response.interval;
// [deviation: announcer.653] ANNOUNCER-B2: clamp to i32::MAX
tier.announceIntervalSec = response.interval.min(i32::MAX as i64);
//|     }
}
//|
//|     tier->lastAnnounceTime = now;
tier.lastAnnounceTime = now;
//|     tier->lastAnnounceTimedOut = response.did_timeout;
tier.lastAnnounceTimedOut = response.did_timeout;
//|     tier->lastAnnounceSucceeded = false;
tier.lastAnnounceSucceeded = false;
//|     tier->isAnnouncing = false;
tier.isAnnouncing = false;
//|     tier->manualAnnounceAllowedAt = now + tier->announceMinIntervalSec;
// [deviation: announcer.653] ANNOUNCER-B2: saturating sums
tier.manualAnnounceAllowedAt = now.saturating_add(tier.announceMinIntervalSec);
//|
//|     if (response.external_ip)
//|     {
if response.external_ip.is_some() {
//|         session->set_global_address(*response.external_ip);
// SAFETY: the session is live while its announcer is, as upstream requires; the call forms a shared `&tr_session` that writes only ip_cache_'s interior (its own lock), with no callback (RW-19c S1)
unsafe { (*session).set_global_address(&response.external_ip.unwrap()) };
//|     }
}
//|
//|     if (!response.did_connect)
//|     {
if !response.did_connect {
//|         on_announce_error(tier, _("Could not connect to tracker"), event);
announce_helpers::on_announce_error(tier, __!(b"Could not connect to tracker"), event, 0);
//|     }
}
//|     else if (response.did_timeout)
//|     {
else if response.did_timeout {
//|         on_announce_error(tier, _("Tracker did not respond"), event);
announce_helpers::on_announce_error(tier, __!(b"Tracker did not respond"), event, 0);
//|     }
}
//|     else if (!std::empty(response.errmsg))
//|     {
else if !response.errmsg.is_empty() {
//|         /* If the torrent's only tracker returned an error, publish it.
//|            Don't bother publishing if there are other trackers -- it's
//|            all too common for people to load up dozens of dead trackers
//|            in a torrent's metainfo... */
//|         if (std::size(tier->tor->announce_list()) < 2U)
//|         {
if tier.torrent().announce_list().size() < 2 {
//|             publishError(tier, response.errmsg);
publish_helpers::publishError(tier, &response.errmsg, &mut events);
//|         }
}
//|
//|         on_announce_error(
//|             tier,
//|             response.errmsg.c_str(),
//|             event,
//|             response.interval > time_t{} ? response.interval : response.min_interval);
announce_helpers::on_announce_error(tier, &response.errmsg, event, if response.interval > 0 { response.interval } else { response.min_interval });
//|     }
}
//|     else
//|     {
else {
//|         auto const is_stopped = event == TR_ANNOUNCE_EVENT_STOPPED;
let is_stopped = event == TR_ANNOUNCE_EVENT_STOPPED;
//|         auto scrape_fields = uint8_t{};
let mut scrape_fields: u8 = 0;
//|
//|         publishErrorClear(tier);
publish_helpers::publishErrorClear(tier, &mut events);
//|
//|         auto* const tracker = tier->currentTracker();
let tracker: Option<&mut tr_tracker> = tier.currentTracker();
// BUG-24 (ANNOUNCER-B7): the scrape_info presence is read here, before any publish call re-derives the tier
let tracker_lacks_scrape_info: bool = tracker.as_ref().map_or(true, |t| t.scrape_info.is_none());
//|         if (tracker != nullptr)
//|         {
if let Some(tracker) = tracker {
//|             tracker->consecutive_failures = 0;
tracker.consecutive_failures = 0;
//|
//|             if (tracker->set_seeder_count(response.seeders))
//|             {
if tracker.set_seeder_count(response.seeders) {
//|                 ++scrape_fields;
scrape_fields = ((scrape_fields as i32) + 1) as u8;
//|             }
}
//|
//|             if (tracker->set_leecher_count(response.leechers))
//|             {
if tracker.set_leecher_count(response.leechers) {
//|                 ++scrape_fields;
scrape_fields = ((scrape_fields as i32) + 1) as u8;
//|             }
}
//|
//|             if (tracker->set_download_count(response.downloads))
//|             {
if tracker.set_download_count(response.downloads) {
//|                 ++scrape_fields;
scrape_fields = ((scrape_fields as i32) + 1) as u8;
//|             }
}
//|
//|             if (!std::empty(response.tracker_id))
//|             {
if !response.tracker_id.is_empty() {
//|                 tracker->tracker_id = response.tracker_id;
tracker.tracker_id = response.tracker_id.clone();
//|             }
}
//|         }
}
//|
//|         if (auto const& warning = response.warning; !std::empty(warning))
//|         {
{
let warning = &response.warning;
if !warning.is_empty() {
//|             tier->last_announce_str = warning;
tier.last_announce_str = warning.clone();
//|             tr_logAddTraceTier(tier, fmt::format("tracker gave '{}'", warning));
// [deviation: announcer.156]
tr_logAddTraceTier!(tier, bformat!("tracker gave '{}'", shim::B(warning)));
//|             publishWarning(tier, warning);
publish_helpers::publishWarning(tier, warning, &mut events);
//|         }
}
//|         else
//|         {
else {
//|             tier->last_announce_str = _("Success");
tier.last_announce_str = __!(b"Success").to_vec();
//|         }
}
}
//|
//|         if (!std::empty(response.pex))
//|         {
if !response.pex.is_empty() {
//|             publishPeersPex(tier, response.pex);
publish_helpers::publishPeersPex(tier, &response.pex, &mut events);
//|         }
}
//|
//|         if (!std::empty(response.pex6))
//|         {
if !response.pex6.is_empty() {
//|             publishPeersPex(tier, response.pex6);
publish_helpers::publishPeersPex(tier, &response.pex6, &mut events);
//|         }
}
//|
//|         publishPeerCounts(tier, response.seeders, response.leechers, {});
publish_helpers::publishPeerCounts(tier, response.seeders, response.leechers, None, &mut events);
//|
//|         tier->isRunning = is_running_on_success;
tier.isRunning = is_running_on_success;
//|
//|         /* if the tracker included scrape fields in its announce response,
//|            then a separate scrape isn't needed */
//|         if (scrape_fields >= 3U || (scrape_fields >= 1U && tracker->scrape_info == nullptr))
//|         {
if (scrape_fields as u32) >= 3 || ((scrape_fields as u32) >= 1 && tracker_lacks_scrape_info) {
//|             tr_logAddTraceTier(
//|                 tier,
//|                 fmt::format(
//|                     "Announce response has scrape info; bumping next scrape to {} seconds from now.",
//|                     tier->scrapeIntervalSec));
// [deviation: announcer.157]
tr_logAddTraceTier!(tier, bformat!("Announce response has scrape info; bumping next scrape to {} seconds from now.", tier.scrapeIntervalSec));
//|             tier->scheduleNextScrape();
tier.scheduleNextScrape();
//|             tier->lastScrapeTime = now;
tier.lastScrapeTime = now;
//|             tier->lastScrapeSucceeded = true;
tier.lastScrapeSucceeded = true;
//|         }
}
//|         else if (tier->lastScrapeTime + tier->scrapeIntervalSec <= now)
//|         {
// [deviation: announcer.653] ANNOUNCER-B2: saturating sum / capped interval
else if tier.lastScrapeTime.saturating_add(tier.scrapeIntervalSec) <= now {
//|             tier->scrapeSoon();
tier.scrapeSoon();
//|         }
}
//|
//|         tier->lastAnnounceSucceeded = true;
tier.lastAnnounceSucceeded = true;
//|         tier->lastAnnouncePeerCount = std::size(response.pex) + std::size(response.pex6);
tier.lastAnnouncePeerCount = response.pex.len().wrapping_add(response.pex6.len());
//|
//|         if (is_stopped)
//|         {
if is_stopped {
//|             /* now that we've successfully stopped the torrent,
//|              * we can reset the up/down/corrupt count we've kept
//|              * for this tracker */
//|             tier->byteCounts[TR_ANN_UP] = 0;
tier.byteCounts[TR_ANN_UP as usize] = 0;
//|             tier->byteCounts[TR_ANN_DOWN] = 0;
tier.byteCounts[TR_ANN_DOWN as usize] = 0;
//|             tier->byteCounts[TR_ANN_CORRUPT] = 0;
tier.byteCounts[TR_ANN_CORRUPT as usize] = 0;
//|         }
}
//|
//|         if (!is_stopped && std::empty(tier->announce_events))
//|         {
if !is_stopped && tier.announce_events.is_empty() {
//|             /* the queue is empty, so enqueue a periodic update */
//|             auto const i = tier->announceIntervalSec;
let i = tier.announceIntervalSec;
//|             tr_logAddTraceTier(tier, fmt::format("Sending periodic reannounce in {} seconds", i));
// [deviation: announcer.158]
tr_logAddTraceTier!(tier, bformat!("Sending periodic reannounce in {} seconds", i));
//|             tier_announce_event_push(tier, TR_ANNOUNCE_EVENT_NONE, now + i);
// [deviation: announcer.653] ANNOUNCER-B2: saturating sum / capped interval
announce_helpers::tier_announce_event_push(tier, TR_ANNOUNCE_EVENT_NONE, now.saturating_add(i));
//|         }
}
//|     }
}
//| }
// [deviation: announcer.660]
return Some((tier.tor_id, events.list));
} }
//|
//| void tr_announcer_impl::startTorrent(tr_torrent* tor)
//| {
impl tr_announcer_impl {
pub fn startTorrent(&mut self, tor: &tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_STARTED, tr_time());
torrentAddAnnounce_in(self.torrents_.get_mut(&tor.id()).expect("torrent_announcer is set while the torrent is live"), TR_ANNOUNCE_EVENT_STARTED, tr_time());
//| }
} }
//|
//| void tr_announcerManualAnnounce(tr_torrent* tor)
//| {
pub fn tr_announcerManualAnnounce(tor: &tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_NONE, tr_time());
torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_NONE, tr_time());
//| }
}
//|
//| void tr_announcer_impl::stopTorrent(tr_torrent* tor)
//| {
impl tr_announcer_impl {
pub fn stopTorrent(&mut self, tor: &tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_STOPPED, tr_time());
torrentAddAnnounce_in(self.torrents_.get_mut(&tor.id()).expect("torrent_announcer is set while the torrent is live"), TR_ANNOUNCE_EVENT_STOPPED, tr_time());
//| }
} }
//|
//| void tr_announcerTorrentCompleted(tr_torrent* tor)
//| {
pub fn tr_announcerTorrentCompleted(tor: &tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_COMPLETED, tr_time());
torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_COMPLETED, tr_time());
//| }
}
//|
//| void tr_announcerChangeMyPort(tr_torrent* tor)
//| {
pub fn tr_announcerChangeMyPort(tor: &tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_STARTED, tr_time());
torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_STARTED, tr_time());
//| }
}
//|
//| // ---
//|
//| void tr_announcerAddBytes(tr_torrent* tor, int type, uint32_t n_bytes)
//| {
/// BUG-24 (ANNOUNCER-B8): safe code cannot hand a raw torrent pointer to this function.
///
/// ```compile_fail,E0308
/// libtransmission::announcer::tr_announcerAddBytes(std::ptr::null_mut(), 0, 0);
/// ```
pub fn tr_announcerAddBytes(tor: &tr_torrent, r#type: i32, n_bytes: u32) {
//|     TR_ASSERT(tr_isTorrent(tor));
// SAFETY: `tor` is a reference, live for the call (moved unsafe: the callee became `unsafe fn`, RS-18)
TR_ASSERT!(unsafe { tr_isTorrent_ptr(tor) });
//|     TR_ASSERT(type == TR_ANN_UP || type == TR_ANN_DOWN || type == TR_ANN_CORRUPT);
TR_ASSERT!(r#type == TR_ANN_UP as i32 || r#type == TR_ANN_DOWN as i32 || r#type == TR_ANN_CORRUPT as i32);
//|
//|     for (auto& tier : tor->torrent_announcer->tiers)
//|     {
for_each_tier_mut(tor, |tier| {
//|         tier.byteCounts[type] += n_bytes;
tier.byteCounts[r#type as usize] = tier.byteCounts[r#type as usize].wrapping_add(n_bytes as u64);
//|     }
});
//| }
}
//|
//| // ---
//|
//| void tr_announcer_impl::removeTorrent(tr_torrent* tor)
//| {
impl tr_announcer_impl {
pub fn removeTorrent(&mut self, tor: &tr_torrent) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|
//|     // FIXME(ckerr)
//|     auto* const ta = tor->torrent_announcer;
//|     if (ta == nullptr)
//|     {
// [gap: Rust-only] RW-20 rest: the announcer is taken out of the id-keyed map as an owned Box (nothing below reads the map entry), so it is iterated and dropped without raw access
let ta: Box<tr_torrent_announcer> = match self.torrents_.remove(&tor.id()) {
    Some(b) => b,
//|         return;
    None => return,
//|     }
};
let tor_ref: &tr_torrent = tor;
//|
//|     for (auto const& tier : ta->tiers)
//|     {
for tier in ta.tiers.iter() {
//|         if (tier.isRunning && tier.lastAnnounceSucceeded)
//|         {
if tier.isRunning && tier.lastAnnounceSucceeded {
//|             stops_.emplace(create_announce_request(this, tor, &tier, TR_ANNOUNCE_EVENT_STOPPED));
let req = announce_helpers::create_announce_request(self, tor_ref, tier, TR_ANNOUNCE_EVENT_STOPPED);
self.stops_.insert(StopKey(req));
//|         }
}
//|     }
}
//|
//|     tor->torrent_announcer = nullptr;
// [gap: Rust-only] removed from the map above, when the announcer was taken
//|     delete ta;
drop(ta);
//| }
} }
//|
//| // --- SCRAPE
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace on_scrape_done_helpers
//| {
pub(crate) mod on_scrape_done_helpers { // [deviation: announcer.200] visible to the UB-announcer-200 regression test
    use super::*;
//| [[nodiscard]] TR_CONSTEXPR20 bool multiscrape_too_big(std::string_view errmsg)
//| {
pub fn multiscrape_too_big(errmsg: &[u8]) -> bool {
//|     /* Found a tracker that returns some bespoke string for this case?
//|        Add your patch here and open a PR */
//|     auto too_long_errors = std::array<std::string_view, 3>{
//|         "Bad Request",
//|         "GET string too long",
//|         "Request-URI Too Long",
//|     };
let mut too_long_errors: [&[u8]; 3] = [sv!("Bad Request"), sv!("GET string too long"), sv!("Request-URI Too Long")];
//|
//|     return std::any_of(
//|         std::begin(too_long_errors),
//|         std::end(too_long_errors),
//|         [&errmsg](auto const& substr) { return tr_strv_contains(errmsg, substr); });
return too_long_errors.iter().any(|substr| tr_strv_contains(errmsg, *substr));
//| }
}
//|
//| void on_scrape_error(tr_session const* /*session*/, tr_tier* tier, char const* errmsg)
//| {
pub fn on_scrape_error(session: *const tr_session, tier: &mut tr_tier, errmsg: Option<&[u8]>) {
//|     if (auto* const current_tracker = tier->currentTracker(); current_tracker != nullptr)
//|     {
{ if let Some(current_tracker) = tier.currentTracker() {
//|         ++current_tracker->consecutive_failures;
current_tracker.consecutive_failures = current_tracker.consecutive_failures.wrapping_add(1);
//|
//|         tr_logAddDebugTier(
//|             tier,
//|             fmt::format(
//|                 "Tracker '{}' scrape error: {} (Can retry in {} seconds)",
//|                 current_tracker->announce_parsed.authority,
//|                 errmsg,
//|                 current_tracker->getRetryInterval()));
let authority: &[u8] = current_tracker.announce_parsed.authority;
let retry_interval: i64 = current_tracker.getRetryInterval();
// [deviation: announcer.200]
// [upstream-bug: UB-announcer-200]
tr_logAddDebugTier!(tier, bformat!("Tracker '{}' scrape error: {} (Can retry in {} seconds)", B(authority), B(errmsg.unwrap_or(b"")), retry_interval));
//|     }
} }
//|
//|     // set the error message
//|     tier->last_scrape_str = errmsg != nullptr ? errmsg : "";
tier.last_scrape_str = errmsg.unwrap_or(b"").to_vec();
//|     tier->lastScrapeSucceeded = false;
tier.lastScrapeSucceeded = false;
//|
//|     // switch to the next tracker
//|     if (auto* const current_tracker = tier->useNextTracker(); current_tracker != nullptr)
//|     {
{ tier.useNextTracker(); if let Some(retry_interval) = tier.currentTracker__2().map(|t| t.getRetryInterval()) {
//|         // schedule a rescrape
//|         tier->scheduleNextScrape(current_tracker->getRetryInterval());
tier.scheduleNextScrape__2(retry_interval);
//|     }
} }
//| }
}
//|
//| void checkMultiscrapeMax(tr_announcer_impl* announcer, tr_scrape_response const& response)
//| {
pub fn checkMultiscrapeMax(announcer: &mut tr_announcer_impl, response: &tr_scrape_response) {
//|     if (!multiscrape_too_big(response.errmsg))
//|     {
if !multiscrape_too_big(&response.errmsg) {
//|         return;
return;
//|     }
}
//|
//|     auto const& url = response.scrape_url;
let url = &response.scrape_url;
//|     auto* const scrape_info = announcer->scrape_info(url);
let scrape_info: &mut tr_scrape_info = match announcer.scrape_info(*url) { Some(si) => si, None => {
//|     if (scrape_info == nullptr)
//|     {
//|         return;
return;
//|     }
} };
//|
//|     // Lower the max only if it hasn't already lowered for a similar
//|     // error. So if N parallel multiscrapes all have the same `max`
//|     // and error out, lower the value once for that batch, not N times.
//|     auto& multiscrape_max = scrape_info->multiscrape_max;
// [no-equivalent: local reference alias; each use is the place expression (*scrape_info).multiscrape_max]
//|     if (multiscrape_max < response.row_count)
//|     {
if scrape_info.multiscrape_max < response.row_count {
//|         return;
return;
//|     }
}
//|
//|     auto const n = multiscrape_max > TrMultiscrapeStep ? multiscrape_max - TrMultiscrapeStep : 1U;
let n: usize = if scrape_info.multiscrape_max > TrMultiscrapeStep as usize {
    scrape_info.multiscrape_max.wrapping_sub(TrMultiscrapeStep as usize)
} else { 1 };
//|     if (multiscrape_max != n)
//|     {
if scrape_info.multiscrape_max != n {
//|         // don't log the full URL, since that might have a personal announce id
//|         tr_logAddDebug(fmt::format("Reducing multiscrape max to {:d}", n), tr_urlTrackerLogName(url));
// [deviation: announcer.201]
tr_logAddDebug!(bformat!("Reducing multiscrape max to {}", n), &tr_urlTrackerLogName(url.sv()));
//|
//|         multiscrape_max = n;
scrape_info.multiscrape_max = n;
//|     }
}
//| }
}
//| } // namespace on_scrape_done_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_announcer_impl::onScrapeDone(tr_scrape_response const& response)
//| {
impl tr_announcer_impl {
// [gap: Rust-only] RW-20 rest (B79): an outermost entry (see CompletionGate), pointer form as the transport closures and the
// tests call it: the rows below under one gate scope, then the drain
/// # Safety
/// `this` is the live announcer and no reference to it is live.
// SAFETY: the contract is documented above
pub unsafe fn onScrapeDone(this: *mut Self, response: &tr_scrape_response) {
    // SAFETY: per the contract no reference to the announcer is live; the gate is a separate allocation
    let gate = unsafe { (*this).gate_.clone() };
    {
        let _busy = gate.enter();
        // SAFETY: as above
        unsafe { Self::onScrapeDone_now(this, response) };
    }
    // SAFETY: as above
    unsafe { Self::drain(this, &gate) };
}
// RW-20 rest (B79): upstream's onScrapeDone body. Each row is updated under one scoped `&mut` (the `'row` block) and its event
// is delivered after that borrow ends, before the next row is updated, as upstream's publishPeerCounts runs inside the loop
/// # Safety
/// As `onScrapeDone`; the caller holds a gate scope.
// SAFETY: the contract is documented above
unsafe fn onScrapeDone_now(this: *mut Self, response: &tr_scrape_response) {
//|     using namespace on_scrape_done_helpers;
// [no-equivalent: using-directive]
//|     using namespace publish_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const now = tr_time();
let now = tr_time();
//|
//|     for (size_t i = 0; i < response.row_count; ++i)
//|     {
let mut i: usize = 0;
while i < response.row_count {
// SAFETY: per the contract no other reference to the announcer is live (the previous row's delivery has returned); this one ends with the block
let me: &mut Self = unsafe { &mut *this };
let done: Option<(tr_torrent_id_t, Vec<tr_tracker_event>)> = 'cont_1: {
//|         auto const& row = response.rows[i];
let row = &response.rows[i];
//|
//|         auto* const tor = session->torrents().get(row.info_hash);
// SAFETY: the session is live while its announcer is, as upstream requires; only its torrent list is read, through a shared borrow (RW-19c S1)
let tor: *mut tr_torrent = unsafe { (*me.session).torrents__2().get__2(&row.info_hash) };
//|         if (tor == nullptr)
//|         {
if tor.is_null() {
//|             continue;
break 'cont_1 None;
//|         }
}
//|
//|         auto* const tier = tor->torrent_announcer->getTierFromScrape(response.scrape_url);
// SAFETY: tor is a live torrent of the session (non-null, checked above), as upstream requires
let tor_id: tr_torrent_id_t = unsafe { (*tor).id() };
let session: *mut tr_session = me.session;
let Some(ta) = me.torrents_.get_mut(&tor_id) else {
    break 'cont_1 None;
};
// RW-20 rest (review B79-R1 finding 1): the callback presence of the entry that holds the tier, for publishPeerCounts
let has_callback: bool = ta.callback.is_some();
//|         if (tier == nullptr)
//|         {
let Some(tier) = ta.getTierFromScrape(response.scrape_url) else {
//|             continue;
break 'cont_1 None;
//|         }
};
//|
//|         tr_logAddTraceTier(
//|             tier,
//|             fmt::format(
//|                 "scraped url:{} "
//|                 " -- "
//|                 "did_connect:{} "
//|                 "did_timeout:{} "
//|                 "seeders:{} "
//|                 "leechers:{} "
//|                 "downloads:{} "
//|                 "downloaders:{} "
//|                 "min_request_interval:{} "
//|                 "err:{} ",
//|                 response.scrape_url.sv(),
//|                 response.did_connect,
//|                 response.did_timeout,
//|                 row.seeders.value_or(-1),
//|                 row.leechers.value_or(-1),
//|                 row.downloads.value_or(-1),
//|                 row.downloaders.value_or(-1),
//|                 response.min_request_interval,
//|                 std::empty(response.errmsg) ? "none"sv : response.errmsg));
// [deviation: announcer.202]
tr_logAddTraceTier!(tier, bformat!("scraped url:{}  -- did_connect:{} did_timeout:{} seeders:{} leechers:{} downloads:{} downloaders:{} min_request_interval:{} err:{} ",
    B(response.scrape_url.sv()),
    response.did_connect,
    response.did_timeout,
    row.seeders.unwrap_or(-1),
    row.leechers.unwrap_or(-1),
    row.downloads.unwrap_or(-1),
    row.downloaders.unwrap_or(-1),
    response.min_request_interval,
    B(if response.errmsg.is_empty() { sv!("none") } else { response.errmsg.as_slice() })));
//|
//|         tier->isScraping = false;
tier.isScraping = false;
//|         tier->lastScrapeTime = now;
tier.lastScrapeTime = now;
//|         tier->lastScrapeSucceeded = false;
tier.lastScrapeSucceeded = false;
//|         tier->lastScrapeTimedOut = response.did_timeout;
tier.lastScrapeTimedOut = response.did_timeout;
//|
//|         if (!response.did_connect)
//|         {
if !response.did_connect {
//|             on_scrape_error(session, tier, _("Could not connect to tracker"));
on_scrape_done_helpers::on_scrape_error(session as *const tr_session, tier, Some(__!(b"Could not connect to tracker")));
//|         }
}
//|         else if (response.did_timeout)
//|         {
else if response.did_timeout {
//|             on_scrape_error(session, tier, _("Tracker did not respond"));
on_scrape_done_helpers::on_scrape_error(session as *const tr_session, tier, Some(__!(b"Tracker did not respond")));
//|         }
}
//|         else if (!std::empty(response.errmsg))
//|         {
else if !response.errmsg.is_empty() {
//|             on_scrape_error(session, tier, response.errmsg.c_str());
on_scrape_done_helpers::on_scrape_error(session as *const tr_session, tier, Some(response.errmsg.as_slice()));
//|         }
}
//|         else
//|         {
else {
//|             tier->lastScrapeSucceeded = true;
tier.lastScrapeSucceeded = true;
//|             tier->scrapeIntervalSec = std::max(DefaultScrapeIntervalSec, response.min_request_interval);
// [deviation: announcer.653] ANNOUNCER-B2: saturating sum / capped interval
tier.scrapeIntervalSec = std::cmp::max(DefaultScrapeIntervalSec, response.min_request_interval.min(i32::MAX as i64));
//|             tier->scheduleNextScrape();
tier.scheduleNextScrape();
//|             tr_logAddTraceTier(tier, fmt::format("Scrape successful. Rescraping in {} seconds.", tier->scrapeIntervalSec));
// [deviation: announcer.203]
tr_logAddTraceTier!(tier, bformat!("Scrape successful. Rescraping in {} seconds.", tier.scrapeIntervalSec));
//|
//|             if (tr_tracker* const tracker = tier->currentTracker(); tracker != nullptr)
//|             {
{ if let Some(tracker) = tier.currentTracker() {
//|                 tracker->set_seeder_count(row.seeders);
tracker.set_seeder_count(row.seeders);
//|                 tracker->set_leecher_count(row.leechers);
tracker.set_leecher_count(row.leechers);
//|                 tracker->set_download_count(row.downloads);
tracker.set_download_count(row.downloads);
//|                 tracker->set_downloader_count(row.downloaders);
tracker.set_downloader_count(row.downloaders);
//|
//|                 tracker->consecutive_failures = 0;
tracker.consecutive_failures = 0;
//|             }
} }
//|
//|             publishPeerCounts(tier, row.seeders, row.leechers, row.downloaders);
// [gap: Rust-only] RW-20: the event is built under the tier borrow and delivered after it (tier is not used again in this row)
let mut events = publish_helpers::tr_tracker_events::new(has_callback);
publish_helpers::publishPeerCounts(tier, row.seeders, row.leechers, row.downloaders, &mut events);
break 'cont_1 Some((tor_id, events.list));
//|         }
}
//|     }
None
};
if let Some((tor_id, events)) = done {
    // SAFETY: the row's borrow has ended; the callback may re-enter the announcer; the texts point into `response`
    unsafe { Self::deliver(this, tor_id, events) };
}
i = i.wrapping_add(1);
}
//|
//|     checkMultiscrapeMax(this, response);
// SAFETY: per the contract no other reference to the announcer is live; this one ends with the call
on_scrape_done_helpers::checkMultiscrapeMax(unsafe { &mut *this }, response);
//| }
} }
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| void multiscrape(tr_announcer_impl* announcer, std::vector<tr_tier*> const& tiers)
//| {
// [gap: Rust-only] RW-20 rest: a tier is named by its torrent's id and its index in the torrent's tier list (the lists below used to hold `*mut tr_tier`); the tier is looked up when it is used
type TierKey = (tr_torrent_id_t, usize);
impl tr_announcer_impl {
    fn tier_at(&mut self, key: TierKey) -> Option<&mut tr_tier> {
        self.torrents_.get_mut(&key.0).and_then(|ta| ta.tiers.get_mut(key.1)).map(|t| &mut **t)
    }
    fn tier_ref(&self, key: TierKey) -> Option<&tr_tier> {
        self.torrents_.get(&key.0).and_then(|ta| ta.tiers.get(key.1)).map(|t| &**t)
    }
}
// RW-20 rest (B79): `&mut tr_announcer_impl` (was a raw pointer)
fn multiscrape(announcer: &mut tr_announcer_impl, tiers: &Vec<TierKey>) {
//|     auto const now = tr_time();
let now = tr_time();
//|     auto requests = std::array<tr_scrape_request, MaxScrapesPerUpkeep>{};
let mut requests: [tr_scrape_request; MaxScrapesPerUpkeep as usize] = Default::default();
//|     auto request_count = size_t{};
let mut request_count: usize = 0;
//|
//|     // batch as many info_hashes into a request as we can
//|     for (auto* tier : tiers)
//|     {
for tier_key in tiers.iter().copied() {
'cont_1: {
// the tier is borrowed through the `torrents_` field only, so the `scrape_info_` read below is a disjoint borrow
let Some(tier) = announcer.torrents_.get_mut(&tier_key.0).and_then(|ta| ta.tiers.get_mut(tier_key.1)).map(|t| &mut **t) else {
break 'cont_1;
};
//|         auto const* const current_tracker = tier->currentTracker();
let current_tracker: Option<&tr_tracker> = tier.currentTracker__2();
//|         TR_ASSERT(current_tracker != nullptr);
TR_ASSERT!(current_tracker.is_some());
//|         if (current_tracker == nullptr)
//|         {
let Some(current_tracker) = current_tracker else {
//|             continue;
break 'cont_1;
//|         }
};
//|
//|         auto const* const scrape_info = current_tracker->scrape_info;
// UNS-10: the tracker holds the scrape URL, the key of the announcer's scrape_info_ map; the entry is looked up once here
let scrape_info_url: Option<tr_interned_string> = current_tracker.scrape_info;
let scrape_info: Option<tr_scrape_info> = scrape_info_url.and_then(|url| announcer.scrape_info_.get(&url).map(|b| **b));
//|         TR_ASSERT(scrape_info != nullptr);
TR_ASSERT!(scrape_info.is_some());
//|         if (scrape_info == nullptr)
//|         {
let Some(scrape_info) = scrape_info else {
//|             continue;
break 'cont_1;
//|         }
};
//|
//|         bool found = false;
let mut found: bool = false;
//|
//|         /* if there's a request with this scrape URL and a free slot, use it */
//|         for (size_t j = 0; !found && j < request_count; ++j)
//|         {
let mut j: usize = 0;
while !found && j < request_count {
'cont_2: {
//|             auto* const req = &requests[j];
let req = &mut requests[j];
//|
//|             if (req->info_hash_count >= scrape_info->multiscrape_max)
//|             {
if req.info_hash_count >= scrape_info.multiscrape_max {
//|                 continue;
break 'cont_2;
//|             }
}
//|
//|             if (scrape_info->scrape_url != req->scrape_url)
//|             {
if scrape_info.scrape_url != req.scrape_url {
//|                 continue;
break 'cont_2;
//|             }
}
//|
//|             req->info_hash[req->info_hash_count] = tier->tor->info_hash();
req.info_hash[req.info_hash_count] = *tier.torrent().info_hash();
//|             ++req->info_hash_count;
req.info_hash_count = req.info_hash_count.wrapping_add(1);
//|             tier->isScraping = true;
tier.isScraping = true;
//|             tier->lastScrapeStartTime = now;
tier.lastScrapeStartTime = now;
//|             found = true;
found = true;
//|         }
}
j = j.wrapping_add(1);
}
//|
//|         /* otherwise, if there's room for another request, build a new one */
//|         if (!found && request_count < MaxScrapesPerUpkeep)
//|         {
if !found && request_count < MaxScrapesPerUpkeep as usize {
//|             auto* const req = &requests[request_count];
let req = &mut requests[request_count];
//|             req->scrape_url = scrape_info->scrape_url;
req.scrape_url = scrape_info.scrape_url;
//|             req->log_name = tier->buildLogName();
req.log_name = tier.buildLogName();
//|
//|             req->info_hash[req->info_hash_count] = tier->tor->info_hash();
req.info_hash[req.info_hash_count] = *tier.torrent().info_hash();
//|             ++req->info_hash_count;
req.info_hash_count = req.info_hash_count.wrapping_add(1);
//|             tier->isScraping = true;
tier.isScraping = true;
//|             tier->lastScrapeStartTime = now;
tier.lastScrapeStartTime = now;
//|
//|             ++request_count;
request_count = request_count.wrapping_add(1);
//|         }
}
//|     }
} }
//|
//|     /* send the requests we just built */
//|     for (size_t i = 0; i < request_count; ++i)
//|     {
let mut i: usize = 0;
while i < request_count {
//|         announcer->scrape(
//|             requests[i],
//|             [session = announcer->session, announcer](tr_scrape_response const& response)
//|             {
//|                 if (session->announcer_)
//|                 {
//|                     announcer->onScrapeDone(response);
//|                 }
//|             });
{
// RW-20 rest (B79): the closure holds the announcer's root pointer (as upstream's lambda holds `announcer`) and the gate
let session: *mut tr_session = announcer.session;
let announcer_ptr: *mut tr_announcer_impl = announcer.self_ptr_;
let gate = announcer.gate_.clone();
announcer.scrape(&requests[i], Some(Box::new(move |response: &tr_scrape_response| {
    // SAFETY: session is live, as upstream requires
    if unsafe { (*session).announcer_.is_some() } {
        // SAFETY: the announcer is live while the session has it, as upstream requires; the gate queues the completion while an announcer borrow is live
        unsafe { tr_announcer_impl::onScrapeDone_gated(announcer_ptr, &gate, response) };
    }
})));
}
//|     }
i = i.wrapping_add(1);
}
//| }
}
//|
//| namespace upkeep_helpers
//| {
mod upkeep_helpers {
    use super::*;
//| int compareAnnounceTiers(tr_tier const* a, tr_tier const* b)
//| {
// RW-20 rest: safe; the tiers are shared references, looked up by (torrent id, index) by the caller
pub fn compareAnnounceTiers(a: &tr_tier, b: &tr_tier) -> i32 {
let a_ref: &tr_tier = a;
let b_ref: &tr_tier = b;
//|     /* prefer higher-priority events */
//|     if (auto const val = tr_compare_3way(a->announce_event_priority, b->announce_event_priority); val != 0)
//|     {
{ let val = tr_compare_3way(&a_ref.announce_event_priority, &b_ref.announce_event_priority); if val.is_ne() {
//|         return -val;
return val.reverse() as i32;
//|     }
} }
//|
//|     /* prefer swarms where we might upload */
//|     if (auto const val = tr_compare_3way(a->countDownloaders(), b->countDownloaders()); val != 0)
//|     {
{ let val = tr_compare_3way(&a_ref.countDownloaders(), &b_ref.countDownloaders()); if val.is_ne() {
//|         return -val;
return val.reverse() as i32;
//|     }
} }
//|
//|     /* prefer swarms where we might download */
//|     if (auto const val = tr_compare_3way(a->tor->is_done(), b->tor->is_done()); val != 0)
//|     {
{
let a_done: bool = a_ref.torrent().is_done();
let b_done: bool = b_ref.torrent().is_done();
let val = tr_compare_3way(&a_done, &b_done); if val.is_ne() {
//|         return val;
return val as i32;
//|     }
} }
//|
//|     /* prefer larger stats, to help ensure stats get recorded when stopping on shutdown */
//|     if (auto const val = tr_compare_3way(
//|             a->byteCounts[TR_ANN_UP] + a->byteCounts[TR_ANN_DOWN],
//|             b->byteCounts[TR_ANN_UP] + b->byteCounts[TR_ANN_DOWN]);
//|         val != 0)
//|     {
{
let a_bytes: u64 = a_ref.byteCounts[TR_ANN_UP as usize].wrapping_add(a_ref.byteCounts[TR_ANN_DOWN as usize]);
let b_bytes: u64 = b_ref.byteCounts[TR_ANN_UP as usize].wrapping_add(b_ref.byteCounts[TR_ANN_DOWN as usize]);
let val = tr_compare_3way(&a_bytes, &b_bytes); if val.is_ne() {
//|         return -val;
return val.reverse() as i32;
//|     }
} }
//|
//|     // announcements that have been waiting longer go first
//|     if (auto const val = tr_compare_3way(a->announceAt, b->announceAt); val != 0)
//|     {
{ let val = tr_compare_3way(&a_ref.announceAt, &b_ref.announceAt); if val.is_ne() {
//|         return val;
return val as i32;
//|     }
} }
//|
//|     // the tiers are effectively equal priority, but add an arbitrary
//|     // differentiation because ptrArray sorted mode hates equal items.
//|     return tr_compare_3way(a, b);
// RW-20 rest: the tiers' addresses, as upstream compares its pointers; no behaviour change (the old `*const tr_tier` parameters compared the same addresses), the cast now goes through `&tr_tier`
return tr_compare_3way(&(a as *const tr_tier), &(b as *const tr_tier)) as i32;
//| }
}
//|
//| void tierAnnounce(tr_announcer_impl* announcer, tr_tier* tier)
//| {
// RW-20 rest (B79): `&mut tr_announcer_impl` (was a raw receiver); a completion that the transport runs inside the announce
// call is queued by the gate (CompletionGate), so the tier key cannot go stale during the walk
pub fn tierAnnounce(announcer: &mut tr_announcer_impl, tier_key: TierKey) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
// RW-20 rest: the tier is found by (torrent id, index); the references to it end before each re-entrant call, so none is live across the announce call
let Some(tier) = announcer.tier_at(tier_key) else {
    return;
};
//|
//|     TR_ASSERT(!tier->isAnnouncing);
TR_ASSERT!(!tier.isAnnouncing);
//|     TR_ASSERT(!std::empty(tier->announce_events));
TR_ASSERT!(!tier.announce_events.is_empty());
//|     TR_ASSERT(tier->currentTracker() != nullptr);
TR_ASSERT!(tier.currentTracker().is_some());
//|
//|     auto const now = tr_time();
let now = tr_time();
//|
//|     tr_torrent* tor = tier->tor;
//|     auto const event = tier_announce_event_pull(tier);
let event = announce_helpers::tier_announce_event_pull(tier);
//|     auto const req = create_announce_request(announcer, tor, tier, event);
// the request is built from shared references to the announcer and the tier (the torrent is the tier's)
let req = {
    let ann: &tr_announcer_impl = announcer;
    let tier: &tr_tier = ann.tier_ref(tier_key).expect("the tier was found above");
    announce_helpers::create_announce_request(ann, tier.torrent(), tier, event)
};
//|
//|     tier->isAnnouncing = true;
let tier = announcer.tier_at(tier_key).expect("the tier was found above");
tier.isAnnouncing = true;
//|     tier->lastAnnounceStartTime = now;
tier.lastAnnounceStartTime = now;
//|
//|     auto tier_id = tier->id;
let tier_id: usize = tier.id;
//|     auto is_running_on_success = tor->is_running();
let is_running_on_success: bool = tier.torrent().is_running();
//|
//|     announcer->announce(
//|         req,
//|         [session = announcer->session, announcer, tier_id, event, is_running_on_success](tr_announce_response const& response)
//|         {
//|             if (session->announcer_)
//|             {
//|                 announcer->onAnnounceDone(tier_id, event, is_running_on_success, response);
//|             }
//|         });
// the session is read when the lambda is made, as its init-capture does; the closure holds the announcer's root pointer (as
// upstream's lambda holds `announcer`) and the gate
let session: *mut tr_session = announcer.session;
let announcer_ptr: *mut tr_announcer_impl = announcer.self_ptr_;
let gate = announcer.gate_.clone();
announcer.announce(&req, Some(Box::new(move |response: &tr_announce_response| {
    // SAFETY: session is live, as upstream requires
    if unsafe { (*session).announcer_.is_some() } {
        // SAFETY: the announcer is live while the session has it, as upstream requires; the gate queues the completion while an announcer borrow is live
        unsafe { tr_announcer_impl::onAnnounceDone_gated(announcer_ptr, &gate, tier_id, event, is_running_on_success, response) };
    }
})));
//| }
}
//|
//| void scrapeAndAnnounceMore(tr_announcer_impl* announcer)
//| {
// RW-20 rest (B79): `&mut tr_announcer_impl` (was a raw pointer)
pub fn scrapeAndAnnounceMore(announcer: &mut tr_announcer_impl) {
//|     auto const now = tr_time();
let now = tr_time();
//|
//|     /* build a list of tiers that need to be announced */
//|     auto announce_me = std::vector<tr_tier*>{};
let mut announce_me: Vec<TierKey> = Vec::new();
//|     auto scrape_me = std::vector<tr_tier*>{};
let mut scrape_me: Vec<TierKey> = Vec::new();
//|     for (auto* const tor : announcer->session->torrents())
//|     {
// SAFETY: the session is live while its announcer is, as upstream requires; only its torrent list is read, through a shared borrow (RW-19c S1)
for &tor in unsafe { (*announcer.session).torrents__2().iter() } {
//|         for (auto& tier : tor->torrent_announcer->tiers)
//|         {
// SAFETY: tor is a live torrent of the session, as upstream requires
let tor_id: tr_torrent_id_t = unsafe { (*tor).id() };
let ann: &tr_announcer_impl = announcer;
let Some(ta) = ann.torrents_.get(&tor_id) else { continue };
for (tier_index, tier) in ta.tiers.iter().enumerate() {
//|             if (tier.needsToAnnounce(now))
//|             {
if tier.needsToAnnounce(now) {
//|                 announce_me.push_back(&tier);
announce_me.push((tor_id, tier_index));
//|             }
}
//|
//|             if (tier.needsToScrape(now))
//|             {
if tier.needsToScrape(now) {
//|                 scrape_me.push_back(&tier);
scrape_me.push((tor_id, tier_index));
//|             }
}
//|         }
}
//|     }
}
//|
//|     /* First, scrape what we can. We handle scrapes first because
//|      * we can work through that queue much faster than announces
//|      * (thanks to multiscrape) _and_ the scrape responses will tell
//|      * us which swarms are interesting and should be announced next. */
//|     multiscrape(announcer, scrape_me);
multiscrape(announcer, &scrape_me);
//|
//|     /* Second, announce what we can. If there aren't enough slots
//|      * available, use compareAnnounceTiers to prioritize. */
//|     if (announce_me.size() > MaxAnnouncesPerUpkeep)
//|     {
if announce_me.len() > MaxAnnouncesPerUpkeep as usize {
//|         // Suppress STL-instantiation noise from MSVC xutility noexcept(bool(...)).
//|         // NOLINTBEGIN(readability-redundant-casting)
//|         std::partial_sort(
//|             std::begin(announce_me),
//|             std::begin(announce_me) + MaxAnnouncesPerUpkeep,
//|             std::end(announce_me),
//|             [](auto const* a, auto const* b) { return compareAnnounceTiers(a, b) < 0; });
// [gap: stl partial_sort]
// the comparator only reads tiers through shared references
let ann: &tr_announcer_impl = announcer;
announce_me.sort_unstable_by(|a, b| {
    let (ta, tb) = (ann.tier_ref(*a).expect("the tier was collected above"), ann.tier_ref(*b).expect("the tier was collected above"));
    if compareAnnounceTiers(ta, tb) < 0 {
        std::cmp::Ordering::Less
    } else if compareAnnounceTiers(tb, ta) < 0 {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
});
//|         // NOLINTEND(readability-redundant-casting)
//|         announce_me.resize(MaxAnnouncesPerUpkeep);
announce_me.truncate(MaxAnnouncesPerUpkeep as usize);
//|     }
}
//|
//|     for (auto*& tier : announce_me)
//|     {
for tier in announce_me.iter() {
//|         tr_logAddTraceTier(tier, "Announcing to tracker");
if let Some(tier_log) = announcer.tier_ref(*tier) {
    tr_logAddTraceTier!(tier_log, b"Announcing to tracker".to_vec());
}
//|         tierAnnounce(announcer, tier);
tierAnnounce(announcer, *tier);
//|     }
}
//| }
}
//| } // namespace upkeep_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_announcer_impl::upkeep()
//| {
impl tr_announcer_impl {
// [gap: Rust-only] RW-20 rest (B79): an outermost entry (see CompletionGate), pointer form as the timer, the root and the tests
// call it. The flush and the walk run under one scoped `&mut` and one gate scope; the drain then delivers any completion the
// walk queued (the HTTP case of DEV web.610); `announcer_udp_.upkeep()` runs with no announcer borrow live, so the UDP
// completions it fires run inline, as upstream
/// # Safety
/// `this` is the live announcer and no reference to it is live.
// SAFETY: the contract is documented above
pub unsafe fn upkeep(this: *mut Self) {
//|     using namespace upkeep_helpers;
// [no-equivalent: using-directive]
//|
    // SAFETY: per the contract no other reference to the announcer is live; this one is last used before the drain
    let me: &mut Self = unsafe { &mut *this };
    let gate = me.gate_.clone();
//|     auto const lock = session->unique_lock();
// [gap: Rust-only] RW-20: the guard comes from the safe `session_lock(&self)` (UNS-02, DEV session.051); only the deref of the session pointer stays unsafe
// SAFETY: session is live while the announcer is, as upstream requires
let lock = unsafe { (*me.session).session_lock() };
let announcer_udp = {
    let _busy = gate.enter();
//|
//|     // maybe send out some "stopped" messages for closed torrents
//|     flushCloseMessages();
me.flushCloseMessages();
//|
//|     // maybe kick off some scrapes / announces whose time has come
//|     if (!is_shutting_down_)
//|     {
if !me.is_shutting_down_ {
//|         scrapeAndAnnounceMore(this);
upkeep_helpers::scrapeAndAnnounceMore(me);
//|     }
}
    me.announcer_udp_
};
// SAFETY: as above; the borrow `me` is not used again
unsafe { Self::drain(this, &gate) };
//|
//|     announcer_udp_.upkeep();
// SAFETY: the udp announcer is owned by the session and outlives this announcer, as in upstream; no reference into this announcer is live across the call, which can re-enter it through the response callbacks
unsafe { (*announcer_udp).upkeep() };
drop(lock);
//| }
} }
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace tracker_view_helpers
//| {
// [gap: Rust-only] RW-20 step 2: `*fmt::format_to_n(buf, size(buf) - 1, ...).out = '\0'` over a safe slice; same text and truncation as the shim `format_to_n` (clients::format_into)
fn format_into_nul(buf: &mut [u8], args: std::fmt::Arguments<'_>) {
    let (k, _) = crate::clients::format_into(buf, buf.len().wrapping_sub(1), args);
    buf[k] = 0;
}
mod tracker_view_helpers {
    use super::*;
//| [[nodiscard]] auto trackerView(tr_torrent const& tor, size_t tier_index, tr_tier const& tier, tr_tracker const& tracker)
//| {
// [deviation: announcer.656] ANNOUNCER-B5: counts saturate to i32::MAX instead of wrapping negative
fn saturate_count(v: i64) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

pub fn trackerView(tor: &tr_torrent, tier_index: usize, tier: &tr_tier, tracker: &tr_tracker) -> tr_tracker_view {
//|     auto const& announce = tracker.announce_parsed;
let announce = &tracker.announce_parsed;
let host: &[u8] = announce.host;
let sitename: &[u8] = announce.sitename;
//|     auto const now = tr_time();
let now = tr_time();
//|     auto view = tr_tracker_view{};
let mut view = tr_tracker_view::new();
//|
//|     *fmt::format_to_n(
//|          std::data(view.host_and_port),
//|          std::size(view.host_and_port) - 1U,
//|          "{:s}:{:d}",
//|          announce.host,
//|          announce.port)
//|          .out = '\0';
// [deviation: announcer.250]
format_into_nul(&mut view.host_and_port, format_args!("{}:{}", B(host), announce.port));
//|     *fmt::format_to_n(std::data(view.sitename), std::size(view.sitename) - 1U, "{:s}", announce.sitename).out = '\0';
// [deviation: announcer.251]
format_into_nul(&mut view.sitename, format_args!("{}", B(sitename)));
//|     view.announce = tracker.announce_url.c_str();
view.announce = tracker.announce_url.c_str();
//|     view.scrape = tracker.scrape_info == nullptr ? "" : tracker.scrape_info->scrape_url.c_str();
view.scrape = match &tracker.scrape_info { None => c"".as_ptr(), Some(url) => url.c_str() };
//|     view.id = tracker.id;
view.id = tracker.id;
//|     view.tier = tier_index;
view.tier = tier_index;
//|     view.isBackup = &tracker != tier.currentTracker();
view.isBackup = !tier.currentTracker__2().is_some_and(|c| std::ptr::eq(tracker, c));
//|     view.lastScrapeStartTime = tier.lastScrapeStartTime;
view.lastScrapeStartTime = tier.lastScrapeStartTime;
//|     view.seederCount = tracker.seeder_count().value_or(-1);
view.seederCount = tracker.seeder_count().map(saturate_count);
//|     view.leecherCount = tracker.leecher_count().value_or(-1);
view.leecherCount = tracker.leecher_count().map(saturate_count);
//|     view.downloadCount = tracker.download_count().value_or(-1);
view.downloadCount = tracker.download_count().map(saturate_count);
//|     view.downloader_count = tracker.downloader_count().value_or(-1);
view.downloader_count = tracker.downloader_count().map(saturate_count);
//|
//|     if (view.isBackup)
//|     {
if view.isBackup {
//|         view.scrapeState = TR_TRACKER_INACTIVE;
view.scrapeState = TR_TRACKER_INACTIVE;
//|         view.announceState = TR_TRACKER_INACTIVE;
view.announceState = TR_TRACKER_INACTIVE;
//|         view.nextScrapeTime = 0;
view.nextScrapeTime = 0;
//|         view.nextAnnounceTime = 0;
view.nextAnnounceTime = 0;
//|     }
}
//|     else
//|     {
else {
//|         view.hasScraped = tier.lastScrapeTime != 0;
view.hasScraped = tier.lastScrapeTime != 0;
//|         if (view.hasScraped)
//|         {
if view.hasScraped {
//|             view.lastScrapeTime = tier.lastScrapeTime;
view.lastScrapeTime = tier.lastScrapeTime;
//|             view.lastScrapeSucceeded = tier.lastScrapeSucceeded;
view.lastScrapeSucceeded = tier.lastScrapeSucceeded;
//|             view.lastScrapeTimedOut = tier.lastScrapeTimedOut;
view.lastScrapeTimedOut = tier.lastScrapeTimedOut;
//|             auto& buf = view.lastScrapeResult;
let buf = &mut view.lastScrapeResult;
//|             *fmt::format_to_n(buf, sizeof(buf) - 1, "{:s}", tier.last_scrape_str).out = '\0';
// [deviation: announcer.252]
format_into_nul(buf, format_args!("{}", B(tier.last_scrape_str.as_slice())));
//|         }
}
//|
//|         if (tier.isScraping)
//|         {
if tier.isScraping {
//|             view.scrapeState = TR_TRACKER_ACTIVE;
view.scrapeState = TR_TRACKER_ACTIVE;
//|         }
}
//|         else if (tier.scrapeAt == 0)
//|         {
else if tier.scrapeAt == 0 {
//|             view.scrapeState = TR_TRACKER_INACTIVE;
view.scrapeState = TR_TRACKER_INACTIVE;
//|         }
}
//|         else if (tier.scrapeAt > now)
//|         {
else if tier.scrapeAt > now {
//|             view.scrapeState = TR_TRACKER_WAITING;
view.scrapeState = TR_TRACKER_WAITING;
//|             view.nextScrapeTime = tier.scrapeAt;
view.nextScrapeTime = tier.scrapeAt;
//|         }
}
//|         else
//|         {
else {
//|             view.scrapeState = TR_TRACKER_QUEUED;
view.scrapeState = TR_TRACKER_QUEUED;
//|         }
}
//|
//|         view.lastAnnounceStartTime = tier.lastAnnounceStartTime;
view.lastAnnounceStartTime = tier.lastAnnounceStartTime;
//|
//|         view.hasAnnounced = tier.lastAnnounceTime != 0;
view.hasAnnounced = tier.lastAnnounceTime != 0;
//|         if (view.hasAnnounced)
//|         {
if view.hasAnnounced {
//|             view.lastAnnounceTime = tier.lastAnnounceTime;
view.lastAnnounceTime = tier.lastAnnounceTime;
//|             view.lastAnnounceSucceeded = tier.lastAnnounceSucceeded;
view.lastAnnounceSucceeded = tier.lastAnnounceSucceeded;
//|             view.lastAnnounceTimedOut = tier.lastAnnounceTimedOut;
view.lastAnnounceTimedOut = tier.lastAnnounceTimedOut;
//|             view.lastAnnouncePeerCount = tier.lastAnnouncePeerCount;
view.lastAnnouncePeerCount = tier.lastAnnouncePeerCount as i32;
//|             auto& buf = view.lastAnnounceResult;
let buf = &mut view.lastAnnounceResult;
//|             *fmt::format_to_n(buf, sizeof(buf) - 1, "{:s}", tier.last_announce_str).out = '\0';
// [deviation: announcer.253]
format_into_nul(buf, format_args!("{}", B(tier.last_announce_str.as_slice())));
//|         }
}
//|
//|         if (tier.isAnnouncing)
//|         {
if tier.isAnnouncing {
//|             view.announceState = TR_TRACKER_ACTIVE;
view.announceState = TR_TRACKER_ACTIVE;
//|         }
}
//|         else if (!tor.is_running() || tier.announceAt == 0)
//|         {
else if !tor.is_running() || tier.announceAt == 0 {
//|             view.announceState = TR_TRACKER_INACTIVE;
view.announceState = TR_TRACKER_INACTIVE;
//|         }
}
//|         else if (tier.announceAt > now)
//|         {
else if tier.announceAt > now {
//|             view.announceState = TR_TRACKER_WAITING;
view.announceState = TR_TRACKER_WAITING;
//|             view.nextAnnounceTime = tier.announceAt;
view.nextAnnounceTime = tier.announceAt;
//|         }
}
//|         else
//|         {
else {
//|             view.announceState = TR_TRACKER_QUEUED;
view.announceState = TR_TRACKER_QUEUED;
//|         }
}
//|     }
}
//|
//|     return view;
return view;
//| }
}
//| } // namespace tracker_view_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| size_t tr_announcerTrackerCount(tr_torrent const* tor)
//| {
/// BUG-24 (ANNOUNCER-B8): safe code cannot hand a raw torrent pointer to this function.
///
/// ```compile_fail,E0308
/// libtransmission::announcer::tr_announcerTrackerCount(std::ptr::null());
/// ```
pub fn tr_announcerTrackerCount(tor: &tr_torrent) -> usize {
//|     TR_ASSERT(tr_isTorrent(tor));
// SAFETY: `tor` is a reference, live for the call (moved unsafe: the callee became `unsafe fn`, RS-18)
TR_ASSERT!(unsafe { tr_isTorrent_ptr(tor) });
//|     TR_ASSERT(tor->torrent_announcer != nullptr);
let tor_ref: &tr_torrent = tor;
TR_ASSERT!(torrent_announcer_of(tor_ref).is_some());
//|
//|     auto const& tiers = tor->torrent_announcer->tiers;
let tiers: &Vec<Box<tr_tier>> = &torrent_announcer_of(tor_ref).expect("torrent_announcer is set while the torrent is live").tiers;
//|     return std::accumulate(
//|         std::begin(tiers),
//|         std::end(tiers),
//|         size_t{},
//|         [](size_t acc, auto const& cur) { return acc + std::size(cur.trackers); });
return tiers.iter().fold(0usize, |acc, cur| acc.wrapping_add(cur.trackers.len()));
//| }
}
//|
//| tr_tracker_view tr_announcerTracker(tr_torrent const* tor, size_t nth)
//| {
pub fn tr_announcerTracker(tor: &tr_torrent, nth: usize) -> tr_tracker_view {
//|     using namespace tracker_view_helpers;
// [no-equivalent: using-directive]
//|
//|     TR_ASSERT(tr_isTorrent(tor));
// SAFETY: `tor` is a reference, live for the call (moved unsafe: the callee became `unsafe fn`, RS-18)
TR_ASSERT!(unsafe { tr_isTorrent_ptr(tor) });
//|     TR_ASSERT(tor->torrent_announcer != nullptr);
let tor_ref: &tr_torrent = tor;
TR_ASSERT!(torrent_announcer_of(tor_ref).is_some());
//|
//|     auto tier_index = size_t{ 0 };
let mut tier_index: usize = 0;
//|     auto tracker_index = size_t{ 0 };
let mut tracker_index: usize = 0;
//|     for (auto const& tier : tor->torrent_announcer->tiers)
//|     {
for tier in torrent_announcer_of(tor_ref).expect("torrent_announcer is set while the torrent is live").tiers.iter() {
//|         for (auto const& tracker : tier.trackers)
//|         {
for tracker in tier.trackers.iter() {
//|             if (tracker_index == nth)
//|             {
if tracker_index == nth {
//|                 return trackerView(*tor, tier_index, tier, tracker);
return tracker_view_helpers::trackerView(tor, tier_index, tier, tracker);
//|             }
}
//|
//|             ++tracker_index;
tracker_index = tracker_index.wrapping_add(1);
//|         }
}
//|
//|         ++tier_index;
tier_index = tier_index.wrapping_add(1);
//|     }
}
//|
//|     TR_ASSERT(false);
TR_ASSERT!(false);
//|     return {};
return tr_tracker_view::new();
//| }
}
//|
//| // ---
//|
//| // called after the torrent's announceList was rebuilt --
//| // so announcer needs to update the tr_tier / tr_trackers to match
//| void tr_announcer_impl::resetTorrent(tr_torrent* tor)
//| {
impl tr_announcer_impl {
pub fn resetTorrent(&mut self, tor: &tr_torrent) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|
//|     // make a new tr_announcer_tier
//|     auto* const older = tor->torrent_announcer;
// RW-20 rest: the old announcer leaves the id-keyed map here, as the field used to be nulled, and the new one is stored at the end (nothing in between reads the map entry)
let mut older: Option<Box<tr_torrent_announcer>> = self.torrents_.remove(&tor.id());
//|     tor->torrent_announcer = new tr_torrent_announcer{ this, tor };
//|     auto* const newer = tor->torrent_announcer;
// [gap: Rust-only] RW-20 step 2: the new announcer is built as an owned Box and stored at the end
let mut newer: Box<tr_torrent_announcer> = Box::new(tr_torrent_announcer::new(self, tor));
//|
//|     // copy the tracker counts into the new replacementa
//|     if (older != nullptr)
//|     {
if let Some(older) = older.as_mut() {
// [deviation: announcer.654] ANNOUNCER-B1: the callback moves to the replacement announcer, so tracker events survive a tracker-list edit
newer.callback = older.callback.take();
//|         for (auto& new_tier : newer->tiers)
//|         {
for new_tier in newer.tiers.iter_mut() {
let mut matched_old: Vec<&tr_tier> = Vec::new();
//|             for (auto& new_tracker : new_tier.trackers)
//|             {
// the reference new_tracker is the place new_tier.trackers[ti] at each use; the range is evaluated once, as the range-for does
// [deviation: announcer.651]
for ti in 0..new_tier.trackers.len() {
//|                 tr_tier const* old_tier = nullptr;
//|                 tr_tracker const* old_tracker = nullptr;
//|                 if (older->findTracker(new_tracker.announce_url, &old_tier, &old_tracker))
//|                 {
if let Some((old_tier_ref, old_tracker_ref)) = older.findTracker(new_tier.trackers[ti].announce_url) {
//|                     new_tracker.set_seeder_count(old_tracker->seeder_count());
new_tier.trackers[ti].set_seeder_count(old_tracker_ref.seeder_count());
//|                     new_tracker.set_leecher_count(old_tracker->leecher_count());
new_tier.trackers[ti].set_leecher_count(old_tracker_ref.leecher_count());
//|                     new_tracker.set_download_count(old_tracker->download_count());
new_tier.trackers[ti].set_download_count(old_tracker_ref.download_count());
//|                     new_tracker.set_downloader_count(old_tracker->downloader_count());
new_tier.trackers[ti].set_downloader_count(old_tracker_ref.downloader_count());
//|
//|                     new_tier.announce_events = old_tier->announce_events;
//|                     new_tier.announce_event_priority = old_tier->announce_event_priority;
//|
//|                     auto const* const old_current = old_tier->currentTracker();
//|                     new_tier.current_tracker_index_ = old_current == nullptr ? std::nullopt :
//|                                                                                new_tier.indexOf(old_current->announce_url);
// [deviation: announcer.658] ANNOUNCER-B4: tier state is not copied per matched tracker (last one wins); the old tiers matched are collected here and merged after the tracker loop
if !matched_old.iter().any(|t| std::ptr::eq(*t, old_tier_ref)) { matched_old.push(old_tier_ref); }
//|                 }
}
//|             }
}
// [deviation: announcer.658] ANNOUNCER-B4: the old tier whose current tracker is in the new tier (else the first matched) supplies the tier state; pending events of the other matched old tiers are merged in
if !matched_old.is_empty() {
let mut primary: &tr_tier = matched_old[0];
let mut primary_current: Option<&tr_tracker> = None;
for &ot in matched_old.iter() {
let oc: Option<&tr_tracker> = ot.current_tracker_index_.map(|i| &ot.trackers[i]);
if let Some(c) = oc { if new_tier.indexOf(c.announce_url).is_some() { primary = ot; primary_current = oc; break; } }
}
new_tier.announce_events = primary.announce_events.clone();
new_tier.announce_event_priority = primary.announce_event_priority;
new_tier.current_tracker_index_ = primary_current.and_then(|c| new_tier.indexOf(c.announce_url));
let now_merge = tr_time();
for &ot in matched_old.iter() {
if std::ptr::eq(ot, primary) { continue; }
let events: std::collections::VecDeque<tr_announce_event> = ot.announce_events.clone();
for e in events { announce_helpers::tier_announce_event_push(new_tier, e, now_merge); }
}
}
//|         }
}
//|     }
}
//|
//|     // kickstart any tiers that didn't get started:
//|     // 1. ensure every tier has a current tracker
//|     // 2. if we weren't already talking to the current tracker, then say hello
//|     auto const is_running = tor->is_running();
let is_running: bool = tor.is_running();
//|     auto const now = tr_time();
let now = tr_time();
//|     for (auto& tier : newer->tiers)
//|     {
for tier in newer.tiers.iter_mut() {
//|         if (!tier.current_tracker_index_)
//|         {
if tier.current_tracker_index_.is_none() {
//|             tier.useNextTracker();
tier.useNextTracker();
//|
//|             if (is_running)
//|             {
if is_running {
//|                 tier_announce_event_push(&tier, TR_ANNOUNCE_EVENT_STARTED, now);
announce_helpers::tier_announce_event_push(tier, TR_ANNOUNCE_EVENT_STARTED, now);
//|             }
}
//|         }
}
//|     }
}
//|
//|     delete older;
// the new announcer is owned by the map until the next reset or remove (upstream assigns the field right after `new`)
self.torrents_.insert(tor.id(), newer);
drop(older);
//| }
} }

/// BUG-55c (ANNOUNCER-B8): `tr_announcerNextManualAnnounce` takes a reference, so a raw pointer cannot reach it.
///
/// ```compile_fail,E0308
/// use libtransmission::{announcer::tr_announcerNextManualAnnounce, torrent::tr_torrent};
/// fn f(tor: *const tr_torrent) -> Option<i64> {
///     tr_announcerNextManualAnnounce(tor)
/// }
/// ```
///
/// The reference form compiles:
///
/// ```
/// use libtransmission::{announcer::tr_announcerNextManualAnnounce, torrent::tr_torrent};
/// fn f(tor: &tr_torrent) -> Option<i64> {
///     tr_announcerNextManualAnnounce(tor)
/// }
/// ```
#[allow(dead_code)]
const BUG55C_ANNOUNCER_API_DOC: () = ();

/// UNS-03 S0 golden: the tracker view host_and_port / sitename and the tier log name, which read the stored
/// `announce_parsed` views; pinned on base 18dc8d67 before tr_url_parsed_t<'a>; never edited afterwards.
#[cfg(test)]
mod uns03_golden {
    use super::*;
    use crate::tests::announcer_test::bug23_announcer;
    use crate::tests::test_fixtures::*;
    use crate::TEST_F;

    pub type Uns03TrackerViewTest = SessionTest;

    fn cbuf(b: &[u8]) -> String {
        let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        String::from_utf8_lossy(&b[..end]).into_owned()
    }

    TEST_F!(Uns03TrackerViewTest, host_and_port_sitename_log_name, |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        assert!(!tor.is_null());
        let c = std::ffi::CString::new(
            "https://[2001:db8::1]:8443/a/announce?x=1\n\nudp://tracker.example.co.uk:6969/announce\n\nhttp://www.sub.example.com/announce",
        )
        .unwrap();
        assert!(tr_torrentSetTrackerList(torr_mut(tor), Some(c.as_c_str())));
        let mut got = Vec::new();
        for n in 0..tr_announcerTrackerCount(torr(tor)) {
            let v = tr_announcerTracker(torr(tor), n);
            got.push(format!("{}|{}", cbuf(&v.host_and_port), cbuf(&v.sitename)));
        }
        for tier in bug23_announcer(tor).tiers.iter() {
            got.push(String::from_utf8_lossy(&tier.buildLogName()).into_owned());
        }
        assert_eq!(
            got,
            [
                "[2001:db8::1]:8443|[2001:db8::1]",
                "tracker.example.co.uk:6969|example",
                "www.sub.example.com:80|example",
                "files-filled-with-zeroes at [2001:db8::1]:8443",
                "files-filled-with-zeroes at tracker.example.co.uk:6969",
                "files-filled-with-zeroes at www.sub.example.com:80",
            ]
        );
        // SAFETY: tor is the live fixture torrent with no reference to it live; nothing reads it afterwards
        unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
    });
}
