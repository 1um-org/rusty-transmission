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
    /// # Safety
    /// `tor` must point to a live torrent of this announcer's session.
    // SAFETY: the contract is documented above
    unsafe fn addTorrent(&mut self, tor: *mut tr_torrent, callback: tr_tracker_callback) -> *mut tr_torrent_announcer;
    // BUG-24 (ANNOUNCER-B8): these four dereference `tor`, so each is `unsafe fn`
    /// # Safety
    /// `tor` must point to a live torrent of this announcer's session.
    // SAFETY: the contract is documented above
    unsafe fn startTorrent(&mut self, tor: *mut tr_torrent);
    /// # Safety
    /// `tor` must point to a live torrent of this announcer's session.
    // SAFETY: the contract is documented above
    unsafe fn stopTorrent(&mut self, tor: *mut tr_torrent);
    /// # Safety
    /// `tor` must point to a live torrent of this announcer's session.
    // SAFETY: the contract is documented above
    unsafe fn resetTorrent(&mut self, tor: *mut tr_torrent);
    /// # Safety
    /// `tor` must point to a live torrent of this announcer's session.
    // SAFETY: the contract is documented above
    unsafe fn removeTorrent(&mut self, tor: *mut tr_torrent);
    fn startShutdown(&mut self);
    fn upkeep(&mut self);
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
        { let val = tr_compare_3way(&ax, &bx); if val != 0 {
//|             return val;
            return val;
//|         }
        } }
//|
//|         // secondary key: the torrent's info_hash
//|         for (size_t i = 0; i < sizeof(tr_sha1_digest_t); ++i)
//|         {
        { let mut i: usize = 0; while i < std::mem::size_of::<tr_sha1_digest_t>() {
//|             if (auto const val = tr_compare_3way(one.info_hash[i], two.info_hash[i]); val != 0)
//|             {
            { let val = tr_compare_3way(&one.info_hash[i], &two.info_hash[i]); if val != 0 {
//|                 return val;
                return val;
//|             }
            } }
//|         }
            i = i.wrapping_add(1);
        } }
//|
//|         // tertiary key: the tracker's announce url
//|         return tr_compare_3way(one.announce_url, two.announce_url);
        return tr_compare_3way(&one.announce_url, &two.announce_url);
//|     }
    } }
//|
//|     // Suppress STL-instantiation noise from MSVC xutility noexcept(bool(...)).
//|     // NOLINTBEGIN(readability-redundant-casting)
//|     [[nodiscard]] constexpr auto operator()(tr_announce_request const& one, tr_announce_request const& two) const noexcept
//|     {
impl StopsCompare {
    pub fn operator_call(&self, one: &tr_announce_request, two: &tr_announce_request) -> bool {
//|         return compare(one, two) < 0;
        return Self::compare(one, two) < 0;
//|     }
    } }
//|     // NOLINTEND(readability-redundant-casting)
//| };
struct StopsCompare;

impl PartialEq for tr_announce_request {
    fn eq(&self, that: &Self) -> bool {
        StopsCompare::compare(self, that) == 0
    }
}
impl Eq for tr_announce_request {}
impl PartialOrd for tr_announce_request {
    fn partial_cmp(&self, that: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(that))
    }
}
impl Ord for tr_announce_request {
    fn cmp(&self, that: &Self) -> std::cmp::Ordering {
        StopsCompare::compare(self, that).cmp(&0)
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
    pub unsafe fn new(session_in: *mut tr_session, announcer_udp: &mut dyn tr_announcer_udp) -> std::ptr::NonNull<Self> {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            session: session_in,
            // SAFETY: the udp announcer is owned by the session that owns this announcer, so it outlives the announcer, as in upstream
            announcer_udp_: unsafe { std::mem::transmute::<*mut (dyn tr_announcer_udp + '_), *mut (dyn tr_announcer_udp + 'static)>(announcer_udp as *mut (dyn tr_announcer_udp + '_)) },
            scrape_info_: std::collections::BTreeMap::new(),
            // SAFETY: session_in is a live session while the announcer is created, as in upstream
            upkeep_timer_: unsafe { (*session_in).timerMaker().create() },
            stops_: std::collections::BTreeSet::new(),
            is_shutting_down_: false,
        }));
//|         upkeep_timer_->set_callback([this]() { this->upkeep(); });
        // SAFETY: this_ptr stays valid until tr_announcer_root drops the announcer, and the timer is owned by the announcer, so it cannot fire after the announcer is gone
        unsafe {
            (*this_ptr).upkeep_timer_.as_mut().unwrap().set_callback(Box::new(move || {
                // SAFETY: the timer is owned by the announcer, so this_ptr is valid whenever the timer fires
                unsafe { Self::upkeep(this_ptr) }
            }));
        }
//|         upkeep_timer_->start_repeating(UpkeepInterval);
        // SAFETY: this_ptr is valid as above
        unsafe {
            (*this_ptr).upkeep_timer_.as_mut().unwrap().start_repeating(Self::UpkeepInterval);
        }
//|     }
        // SAFETY: this_ptr comes from Box::into_raw, so it is non-null; the caller owns the allocation from here
        unsafe { std::ptr::NonNull::new_unchecked(this_ptr) }
    } }
//|
//|     ~tr_announcer_impl() override
//|     {
impl Drop for tr_announcer_impl {
    fn drop(&mut self) {
//|         flushCloseMessages();
        // SAFETY: self is the live announcer being destroyed; flushCloseMessages takes the raw receiver
        unsafe { Self::flushCloseMessages(self as *mut Self); }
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
    // [deviation: announcer.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn startShutdown(this: *mut Self) {
//|         is_shutting_down_ = true;
        // SAFETY: this is the live announcer, as upstream requires; no reference into it is live
        unsafe { (*this).is_shutting_down_ = true; }
//|         flushCloseMessages();
        // SAFETY: this is the live announcer; flushCloseMessages takes the raw receiver
        unsafe { Self::flushCloseMessages(this); }
//|     }
    } }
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
    pub fn scrape_info(&mut self, url: tr_interned_string) -> *mut tr_scrape_info {
//|         if (std::empty(url))
//|         {
        if url.empty() {
//|             return nullptr;
            return std::ptr::null_mut();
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
        return &mut **it as *mut tr_scrape_info;
//|     }
    } }
//|
//|     void scrape(tr_scrape_request const& request, tr_scrape_response_func on_response)
//|     {
impl tr_announcer_impl {
    // [deviation: announcer.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn scrape(this: *mut Self, request: &tr_scrape_request, on_response: tr_scrape_response_func) {
//|         TR_ASSERT(!is_shutting_down_);
        // SAFETY: this is the live announcer, as upstream requires
        let is_shutting_down_ = unsafe { (*this).is_shutting_down_ };
        TR_ASSERT!(!is_shutting_down_);
//|
//|         if (auto const scrape_sv = request.scrape_url.sv();
//|             tr_strv_starts_with(scrape_sv, "http://"sv) || tr_strv_starts_with(scrape_sv, "https://"sv))
//|         {
        {
            let scrape_sv = request.scrape_url.sv();
            if tr_strv_starts_with__2(scrape_sv, sv!("http://")) || tr_strv_starts_with__2(scrape_sv, sv!("https://")) {
//|             tr_tracker_http_scrape(session, request, std::move(on_response));
                // SAFETY: this is the live announcer, as upstream requires
                let session = unsafe { (*this).session };
                tr_tracker_http_scrape(session, request, on_response);
//|         }
//|         else if (tr_strv_starts_with(scrape_sv, "udp://"sv))
//|         {
            } else if tr_strv_starts_with__2(scrape_sv, sv!("udp://")) {
//|             announcer_udp_.scrape(request, std::move(on_response));
                // SAFETY: the udp announcer outlives this announcer, as in upstream; no reference into this announcer is live across the call
                unsafe { (*(*this).announcer_udp_).scrape(request, on_response) }
//|         }
//|         else
//|         {
            } else {
//|             tr_logAddError(fmt::format(fmt::runtime(_("Unsupported URL: '{url}'")), fmt::arg("url", scrape_sv)));
                // [deviation: announcer.050]
                tr_logAddError!(shim::fmt_runtime(__!(b"Unsupported URL: '{url}'"), &[("url", &B(scrape_sv) as &dyn std::fmt::Display)]));
//|         }
            } }
//|     }
    } }
//|
//|     void announce(tr_announce_request const& request, tr_announce_response_func on_response)
//|     {
impl tr_announcer_impl {
    // [deviation: announcer.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    pub unsafe fn announce(this: *mut Self, request: &tr_announce_request, on_response: tr_announce_response_func) {
//|         TR_ASSERT(!is_shutting_down_ || request.event == TR_ANNOUNCE_EVENT_STOPPED);
        // SAFETY: this is the live announcer, as upstream requires
        let is_shutting_down_ = unsafe { (*this).is_shutting_down_ };
        TR_ASSERT!(!is_shutting_down_ || request.event == TR_ANNOUNCE_EVENT_STOPPED);
//|
//|         if (auto const announce_sv = request.announce_url.sv();
//|             tr_strv_starts_with(announce_sv, "http://"sv) || tr_strv_starts_with(announce_sv, "https://"sv))
//|         {
        {
            let announce_sv = request.announce_url.sv();
            if tr_strv_starts_with__2(announce_sv, sv!("http://")) || tr_strv_starts_with__2(announce_sv, sv!("https://")) {
//|             tr_tracker_http_announce(session, request, std::move(on_response));
                // SAFETY: this is the live announcer, as upstream requires
                let session = unsafe { (*this).session };
                tr_tracker_http_announce(session, request, on_response);
//|         }
//|         else if (tr_strv_starts_with(announce_sv, "udp://"sv))
//|         {
            } else if tr_strv_starts_with__2(announce_sv, sv!("udp://")) {
//|             announcer_udp_.announce(request, std::move(on_response));
                // SAFETY: the udp announcer outlives this announcer, as in upstream; no reference into this announcer is live across the call
                unsafe { (*(*this).announcer_udp_).announce(request, on_response) }
//|         }
//|         else
//|         {
            } else {
//|             tr_logAddWarn(fmt::format(fmt::runtime(_("Unsupported URL: '{url}'")), fmt::arg("url", announce_sv)));
                // [deviation: announcer.051]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Unsupported URL: '{url}'"), &[("url", &B(announce_sv) as &dyn std::fmt::Display)]));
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
    // [deviation: announcer.600]
    // SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
    unsafe fn flushCloseMessages(this: *mut Self) {
//|         for (auto& stop : stops_)
//|         {
        // SAFETY: this is the live announcer; the set is moved out in one step and no reference into it outlives that step
        let stops = unsafe { std::mem::take(&mut (*this).stops_) };
        // [deviation: announcer.053]
        for stop in stops {
//|             announce(stop, [](tr_announce_response const& /*response*/) {});
            // SAFETY: this is the live announcer; announce takes the raw receiver
            unsafe { Self::announce(this, &stop, Some(Box::new(|_response: &tr_announce_response| {}))); }
//|         }
        }
//|
//|         stops_.clear();
        // SAFETY: this is the live announcer; no reference into it is live
        unsafe { (*this).stops_.clear(); }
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
    stops_: std::collections::BTreeSet<tr_announce_request>,
    upkeep_timer_: Option<Box<dyn Timer>>,
    scrape_info_: std::collections::BTreeMap<tr_interned_string, Box<tr_scrape_info>>,
    announcer_udp_: *mut (dyn tr_announcer_udp + 'static),
    pub session: *mut tr_session,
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
}
impl Drop for tr_announcer_root {
    fn drop(&mut self) {
        // SAFETY: inner came from Box::into_raw in tr_announcer_impl::new and is freed exactly once, here
        drop(unsafe { Box::from_raw(self.inner.as_ptr()) });
    }
}
impl tr_announcer for tr_announcer_root {
    // SAFETY: the caller upholds the trait contract
    unsafe fn addTorrent(&mut self, tor: *mut tr_torrent, callback: tr_tracker_callback) -> *mut tr_torrent_announcer {
        // SAFETY: inner is the live announcer; the caller's torrent is live, as upstream requires
        unsafe { (*self.inner.as_ptr()).addTorrent(tor, callback) }
    }
    // SAFETY: the caller upholds the trait contract
    unsafe fn startTorrent(&mut self, tor: *mut tr_torrent) {
        // SAFETY: inner is the live announcer; the caller upholds the trait contract for tor
        unsafe { (*self.inner.as_ptr()).startTorrent(tor) }
    }
    // SAFETY: the caller upholds the trait contract
    unsafe fn stopTorrent(&mut self, tor: *mut tr_torrent) {
        // SAFETY: inner is the live announcer; the caller upholds the trait contract for tor
        unsafe { (*self.inner.as_ptr()).stopTorrent(tor) }
    }
    // SAFETY: the caller upholds the trait contract
    unsafe fn resetTorrent(&mut self, tor: *mut tr_torrent) {
        // SAFETY: inner is the live announcer; the caller upholds the trait contract for tor
        unsafe { (*self.inner.as_ptr()).resetTorrent(tor) }
    }
    // SAFETY: the caller upholds the trait contract
    unsafe fn removeTorrent(&mut self, tor: *mut tr_torrent) {
        // SAFETY: inner is the live announcer; the caller upholds the trait contract for tor
        unsafe { (*self.inner.as_ptr()).removeTorrent(tor) }
    }
    fn startShutdown(&mut self) {
        // SAFETY: inner is the live announcer; the inherent method takes the raw receiver
        unsafe { tr_announcer_impl::startShutdown(self.inner.as_ptr()) }
    }
    fn upkeep(&mut self) {
        // SAFETY: inner is the live announcer; the inherent method takes the raw receiver
        unsafe { tr_announcer_impl::upkeep(self.inner.as_ptr()) }
    }
}
//|
//| std::unique_ptr<tr_announcer> tr_announcer::create(tr_session* session, tr_announcer_udp& announcer_udp)
//| {
impl dyn tr_announcer {
    pub fn create(session: *mut tr_session, announcer_udp: &mut dyn tr_announcer_udp) -> Option<Box<dyn tr_announcer>> {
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
            scrape_info: if info.scrape.empty() { std::ptr::null_mut() } else { announcer.scrape_info(info.scrape) },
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
    pub announce_parsed: tr_url_parsed_t,
    pub scrape_info: *mut tr_scrape_info,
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
/// # Safety
/// `announcer` and `tor_in` must be live, and every pointer in `infos` must point to a live tracker info.
// SAFETY: the contract is documented above
pub unsafe fn new(announcer: *mut tr_announcer_impl, tor_in: *mut tr_torrent, infos: &Vec<*const tr_announce_list__tracker_info>) -> Box<Self> {
let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
announce_events: std::collections::VecDeque::new(),
last_announce_str: Vec::new(),
last_scrape_str: Vec::new(),
byteCounts: [0; 3],
trackers: Vec::new(),
current_tracker_index_: None,
tor: tor_in,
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
}));
//|         trackers.reserve(std::size(infos));
// SAFETY: this_ptr is live until Box::from_raw at the end of this ctor, as upstream
unsafe { (*this_ptr).trackers.reserve(infos.len()); }
//|         for (auto const* info : infos)
//|         {
for info in infos.iter() {
//|             trackers.emplace_back(announcer, *info);
// SAFETY: announcer and every info pointer are live for this ctor, as upstream
unsafe { (*this_ptr).trackers.push(tr_tracker::new(&mut *announcer, &**info)); }
//|         }
}
//|         useNextTracker();
// SAFETY: this_ptr is live until Box::from_raw at the end of this ctor, as upstream
unsafe { (*this_ptr).useNextTracker(); }
//|         scrapeSoon();
// SAFETY: this_ptr is live until Box::from_raw at the end of this ctor, as upstream
unsafe { (*this_ptr).scrapeSoon(); }
//|     }
// SAFETY: this_ptr comes from Box::into_raw above and is reclaimed here, the tier being owned by its Box
unsafe { Box::from_raw(this_ptr) }
}
}
//|
//|     [[nodiscard]] tr_tracker* currentTracker()
//|     {
impl tr_tier {
pub fn currentTracker(&mut self) -> *mut tr_tracker {
//|         if (!current_tracker_index_)
//|         {
if self.current_tracker_index_.is_none() {
//|             return nullptr;
return null_mut();
//|         }
}
//|
//|         TR_ASSERT(*current_tracker_index_ < std::size(trackers));
TR_ASSERT!(self.current_tracker_index_.unwrap() < self.trackers.len());
//|         return &trackers[*current_tracker_index_];
return &mut self.trackers[self.current_tracker_index_.unwrap()] as *mut tr_tracker;
//|     }
} }
//|
//|     [[nodiscard]] tr_tracker const* currentTracker() const
//|     {
impl tr_tier {
pub fn currentTracker__2(&self) -> *const tr_tracker {
//|         if (!current_tracker_index_)
//|         {
if self.current_tracker_index_.is_none() {
//|             return nullptr;
return std::ptr::null();
//|         }
}
//|
//|         TR_ASSERT(*current_tracker_index_ < std::size(trackers));
TR_ASSERT!(self.current_tracker_index_.unwrap() < self.trackers.len());
//|         return &trackers[*current_tracker_index_];
return &self.trackers[self.current_tracker_index_.unwrap()] as *const tr_tracker;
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
let tracker: *const tr_tracker = self.currentTracker__2();
//|
//|         return !isScraping && scrapeAt != 0 && scrapeAt <= now && tracker != nullptr && tracker->scrape_info != nullptr;
// SAFETY: tracker is checked for null before it is dereferenced, as upstream
return !self.isScraping && self.scrapeAt != 0 && self.scrapeAt <= now && !tracker.is_null() && unsafe { !(*tracker).scrape_info.is_null() };
//|     }
} }
//|
//|     [[nodiscard]] auto countDownloaders() const
//|     {
impl tr_tier {
pub fn countDownloaders(&self) -> i64 {
//|         auto const* const tracker = currentTracker();
let tracker: *const tr_tracker = self.currentTracker__2();
//|
//|         return tracker == nullptr ? 0 : tracker->downloader_count().value_or(-1) + tracker->leecher_count().value_or(-1);
// SAFETY: tracker is dereferenced only in the else branch, where it is non-null, as upstream
return if tracker.is_null() { 0 } else { unsafe { (*tracker).downloader_count().unwrap_or(-1) + (*tracker).leecher_count().unwrap_or(-1) } };
//|     }
} }
//|
//|     tr_tracker* useNextTracker()
//|     {
impl tr_tier {
pub fn useNextTracker(&mut self) -> *mut tr_tracker {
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
pub fn buildLogName(&self) -> Vec<u8> {
//|         auto const* const tracker = currentTracker();
let tracker: *const tr_tracker = self.currentTracker__2();
// SAFETY: self.tor is live for the tier's lifetime, as upstream requires
let tor_name: &[u8] = unsafe { (*self.tor).name() };
//|         return tracker != nullptr ?
//|             fmt::format("{:s} at {:s}:{:d}", tor->name(), tracker->announce_parsed.host, tracker->announce_parsed.port) :
//|             fmt::format("{:s} at ?", tor->name());
return if !tracker.is_null() {
// SAFETY: tracker is non-null here and points into self.trackers, as checked above
let announce_parsed: &tr_url_parsed_t = unsafe { &(*tracker).announce_parsed };
// SAFETY: the host string of the tracker's parsed URL is live while the tracker is, as upstream requires
let host: &[u8] = unsafe { &*announce_parsed.host };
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
// SAFETY: self.tor is live for the tier's lifetime, as upstream requires
let session: &tr_session = unsafe { &*(*self.tor).session };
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
pub tor: *mut tr_torrent,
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
/// # Safety
/// `announcer` and `tor` must point to a live announcer and torrent.
// SAFETY: the contract is documented above
pub unsafe fn new(announcer: *mut tr_announcer_impl, tor: *mut tr_torrent) -> Self {
let mut this = Self { tiers: Vec::new(), callback: None };
//|         // build the trackers
//|         auto tier_to_infos = std::map<tr_tracker_tier_t, std::vector<tr_announce_list::tracker_info const*>>{};
let mut tier_to_infos: std::collections::BTreeMap<tr_tracker_tier_t, Vec<*const tr_announce_list__tracker_info>> = std::collections::BTreeMap::new();
//|         auto const announce_list = getAnnounceList(tor);
// SAFETY: tor is a live torrent, as upstream requires
let announce_list: tr_announce_list = Self::getAnnounceList(unsafe { &*tor });
//|         for (auto const& info : announce_list)
//|         {
for info in announce_list.iter() {
//|             tier_to_infos[info.tier].emplace_back(&info);
tier_to_infos.entry(info.tier).or_default().push(info as *const tr_announce_list__tracker_info);
//|         }
}
//|
//|         for (auto const& [tier_num, infos] : tier_to_infos)
//|         {
for (tier_num, infos) in tier_to_infos.iter() {
//|             tiers.emplace_back(announcer, tor, infos);
// SAFETY: announcer, tor and every info pointer are live, as this constructor's contract requires
this.tiers.push(unsafe { tr_tier::new(announcer, tor, infos) });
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
pub fn getTier(&mut self, tier_id: usize) -> *mut tr_tier {
//|         for (auto& tier : tiers)
//|         {
for tier in self.tiers.iter_mut() {
//|             if (tier.id == tier_id)
//|             {
if tier.id == tier_id {
//|                 return &tier;
return &mut **tier as *mut tr_tier;
//|             }
}
//|         }
}
//|
//|         return nullptr;
return null_mut();
//|     }
} }
//|
//|     tr_tier* getTierFromScrape(tr_interned_string scrape_url)
//|     {
impl tr_torrent_announcer {
pub fn getTierFromScrape(&mut self, scrape_url: tr_interned_string) -> *mut tr_tier {
//|         for (auto& tier : tiers)
//|         {
for tier in self.tiers.iter_mut() {
//|             auto const* const tracker = tier.currentTracker();
let tracker: *const tr_tracker = tier.currentTracker();
//|
//|             if (tracker != nullptr && tracker->scrape_info != nullptr && tracker->scrape_info->scrape_url == scrape_url)
//|             {
// SAFETY: tracker is checked for null before each dereference, as upstream
if !tracker.is_null() && unsafe { !(*tracker).scrape_info.is_null() && (*(*tracker).scrape_info).scrape_url == scrape_url } {
//|                 return &tier;
return &mut **tier as *mut tr_tier;
//|             }
}
//|         }
}
//|
//|         return nullptr;
return null_mut();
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
pub fn findTracker(&self, announce_url: tr_interned_string, setme_tier: &mut *const tr_tier, setme_tracker: &mut *const tr_tracker) -> bool {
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
*setme_tier = &**tier as *const tr_tier;
//|                     *setme_tracker = &tracker;
*setme_tracker = tracker as *const tr_tracker;
//|                     return true;
return true;
//|                 }
}
//|             }
}
//|         }
}
//|
//|         return false;
return false;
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
// [no-equivalent: anonymous namespace; items are private]
//| namespace publish_helpers
//| {
mod publish_helpers {
use super::*;
//| void publishMessage(tr_tier* tier, std::string_view msg, tr_tracker_event::Type type)
//| {
// [deviation: announcer.601]
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn publishMessage(tier: *mut tr_tier, msg: &[u8], r#type: tr_tracker_event__Type) {
//|     if (tier != nullptr && tier->tor != nullptr && tier->tor->torrent_announcer != nullptr &&
//|         tier->tor->torrent_announcer->callback != nullptr)
//|     {
// SAFETY: tier.tor is live whenever tier is non-null, as upstream dereferences it
if !tier.is_null() && unsafe { !(*tier).tor.is_null() && !(*(*tier).tor).torrent_announcer.is_null() && (*(*(*tier).tor).torrent_announcer).callback.is_some() } {
//|         auto* const ta = tier->tor->torrent_announcer;
// SAFETY: tier.tor is live, as checked above
let ta: *mut tr_torrent_announcer = unsafe { (*(*tier).tor).torrent_announcer };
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
// SAFETY: tier is live; the temporary reference ends with the call
let current_tracker: *mut tr_tracker = unsafe { (*tier).currentTracker() };
if !current_tracker.is_null() {
//|             event.announce_url = current_tracker->announce_url;
// SAFETY: current_tracker is non-null, as checked above
event.announce_url = unsafe { (*current_tracker).announce_url };
//|         }
}
}
//|
//|         ta->callback(*tier->tor, &event);
// SAFETY: ta is the live announcer of tor and tor is live, as upstream requires; no reference to the tier is live across the callback
unsafe { ((*ta).callback.as_mut().unwrap())(&mut *(*tier).tor, &event); }
//|     }
}
//| }
}
//|
//| void publishErrorClear(tr_tier* tier)
//| {
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn publishErrorClear(tier: *mut tr_tier) {
//|     publishMessage(tier, ""sv, tr_tracker_event::Type::ErrorClear);
// SAFETY: tier is null or live, as publishMessage requires
unsafe { publishMessage(tier, sv!(""), tr_tracker_event__Type::ErrorClear); }
//| }
}
//|
//| void publishWarning(tr_tier* tier, std::string_view msg)
//| {
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn publishWarning(tier: *mut tr_tier, msg: &[u8]) {
//|     publishMessage(tier, msg, tr_tracker_event::Type::Warning);
// SAFETY: tier is null or live, as publishMessage requires
unsafe { publishMessage(tier, msg, tr_tracker_event__Type::Warning); }
//| }
}
//|
//| void publishError(tr_tier* tier, std::string_view msg)
//| {
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn publishError(tier: *mut tr_tier, msg: &[u8]) {
//|     publishMessage(tier, msg, tr_tracker_event::Type::Error);
// SAFETY: tier is null or live, as publishMessage requires
unsafe { publishMessage(tier, msg, tr_tracker_event__Type::Error); }
//| }
}
//|
//| void publishPeerCounts(
//|     tr_tier* tier,
//|     std::optional<int64_t> seeders,
//|     std::optional<int64_t> leechers,
//|     std::optional<int64_t> downloaders)
//| {
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn publishPeerCounts(tier: *mut tr_tier, seeders: Option<i64>, leechers: Option<i64>, downloaders: Option<i64>) {
//|     if (tier->tor->torrent_announcer->callback != nullptr)
//|     {
// SAFETY: tier.tor and its torrent_announcer are live, as upstream dereferences them
if unsafe { (*(*(*tier).tor).torrent_announcer).callback.is_some() } {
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
// SAFETY: tier is live; this shared reference ends with the log call, before the callback below
let tier_log: &tr_tier = unsafe { &*tier };
tr_logAddDebugTier!(tier_log, bformat!("peer counts: {} seeders, {} leechers, {} downloaders.", seeders.unwrap_or(-1), leechers.unwrap_or(-1), downloaders.unwrap_or(-1)));
//|
//|         tier->tor->torrent_announcer->callback(*tier->tor, &e);
// SAFETY: tier.tor and its torrent_announcer are live, as checked above; no reference to the tier is live across the callback
unsafe { ((*(*(*tier).tor).torrent_announcer).callback.as_mut().unwrap())(&mut *(*tier).tor, &e); }
//|     }
}
//| }
}
//|
//| void publishPeersPex(tr_tier* tier, std::vector<tr_pex> const& pex)
//| {
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn publishPeersPex(tier: *mut tr_tier, pex: &Vec<tr_pex>) {
//|     if (tier->tor->torrent_announcer->callback != nullptr)
//|     {
// SAFETY: tier.tor and its torrent_announcer are live, as upstream dereferences them
if unsafe { (*(*(*tier).tor).torrent_announcer).callback.is_some() } {
//|         auto e = tr_tracker_event{};
let mut e = tr_tracker_event::new();
//|         e.type = tr_tracker_event::Type::Peers;
e.r#type = tr_tracker_event__Type::Peers;
//|         e.pex = pex;
e.pex = pex.clone();
//|         tr_logAddDebugTier(tier, fmt::format("tracker gave a list of {} peers.", std::size(pex)));
// [deviation: announcer.103]
// SAFETY: tier is live; this shared reference ends with the log call, before the callback below
let tier_log: &tr_tier = unsafe { &*tier };
tr_logAddDebugTier!(tier_log, bformat!("tracker gave a list of {} peers.", pex.len()));
//|
//|         tier->tor->torrent_announcer->callback(*tier->tor, &e);
// SAFETY: tier.tor and its torrent_announcer are live, as checked above; no reference to the tier is live across the callback
unsafe { ((*(*(*tier).tor).torrent_announcer).callback.as_mut().unwrap())(&mut *(*tier).tor, &e); }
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
/// # Safety
/// `tor` must point to a live torrent of this announcer's session.
// SAFETY: the contract is documented above
pub unsafe fn addTorrent(&mut self, tor: *mut tr_torrent, callback: tr_tracker_callback) -> *mut tr_torrent_announcer {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|
//|     auto* ta = new tr_torrent_announcer{ this, tor };
// SAFETY: self and tor are live, as the contract of addTorrent requires
let ta: *mut tr_torrent_announcer = Box::into_raw(Box::new(unsafe { tr_torrent_announcer::new(self as *mut tr_announcer_impl, tor) }));
//|     ta->callback = std::move(callback);
// SAFETY: ta was just created by Box::into_raw and is owned by the caller until removed, as upstream
unsafe { (*ta).callback = callback; }
//|     return ta;
return ta;
//| }
} }
//|
//| // ---
//|
//| bool tr_announcerCanManualAnnounce(tr_torrent const* tor)
//| {
/// # Safety
/// `tor` must point to a live torrent that has a torrent announcer.
// SAFETY: the contract is documented above
pub unsafe fn tr_announcerCanManualAnnounce(tor: *const tr_torrent) -> bool {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     TR_ASSERT(tor->torrent_announcer != nullptr);
// SAFETY: tor is a live torrent, as the assert above and upstream require
let tor_ref: &tr_torrent = unsafe { &*tor };
TR_ASSERT!(!tor_ref.torrent_announcer.is_null());
//|
//|     return tor->is_running() && tor->torrent_announcer->canManualAnnounce();
// SAFETY: torrent_announcer is live while the torrent is, and is read only when the torrent is running, as upstream
return tor_ref.is_running() && unsafe { (*tor_ref.torrent_announcer).canManualAnnounce() };
//| }
}
//|
//| time_t tr_announcerNextManualAnnounce(tr_torrent const* tor)
//| {
pub fn tr_announcerNextManualAnnounce(tor: &tr_torrent) -> i64 {
//|     time_t ret = ~(time_t)0;
// [deviation: announcer.655] ANNOUNCER-B3: start at the maximum, so the minimum over running tiers is returned
let mut ret: i64 = i64::MAX;
//|
//|     for (auto const& tier : tor->torrent_announcer->tiers)
//|     {
// SAFETY: its torrent_announcer is live while the torrent is, as upstream requires
let tiers: &Vec<Box<tr_tier>> = unsafe { &(*tor.torrent_announcer).tiers };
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
// [deviation: announcer.655] ANNOUNCER-B3: no running tier gives -1
return if ret == i64::MAX { -1 } else { ret };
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
let mut current_tracker: *mut tr_tracker = tier.currentTracker();
//|     auto const announce_url = current_tracker != nullptr ? tr_urlTrackerLogName(current_tracker->announce_url) : "nullptr"s;
// SAFETY: current_tracker is checked non-null before it is read
let announce_url: Vec<u8> = if !current_tracker.is_null() { tr_urlTrackerLogName(unsafe { (*current_tracker).announce_url.sv() }) } else { b"nullptr".to_vec() };
//|
//|     /* increment the error count */
//|     if (current_tracker != nullptr)
//|     {
if !current_tracker.is_null() {
//|         ++current_tracker->consecutive_failures;
// SAFETY: current_tracker is non-null on this branch, as checked above
unsafe { (*current_tracker).consecutive_failures = (*current_tracker).consecutive_failures.wrapping_add(1); }
//|     }
}
//|
//|     /* set the error message */
//|     tier->last_announce_str = err;
tier.last_announce_str = err.to_vec();
//|
//|     /* switch to the next tracker */
//|     current_tracker = tier->useNextTracker();
current_tracker = tier.useNextTracker();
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
tr_logAddErrorTier!(tier, shim::fmt_runtime(__!(b"Announce error: {error} ({url})"), &[("error", &shim::B(err) as &dyn std::fmt::Display), ("url", &shim::B(&announce_url) as &dyn std::fmt::Display)]));
//|     }
}
//|     else
//|     {
else {
//|         /* schedule a reannounce */
//|         interval = std::max(interval, current_tracker->getRetryInterval());
// SAFETY: current_tracker is non-null here, as upstream requires
interval = std::cmp::max(interval, unsafe { (*current_tracker).getRetryInterval() });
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
tr_logAddWarnTier!(tier, shim::fmt_runtime(tr_ngettext!(sv!("Announce error: {error} (Retrying in {count} second) ({url})"), sv!("Announce error: {error} (Retrying in {count} seconds) ({url})"), interval), &[("error", &shim::B(err) as &dyn std::fmt::Display), ("count", &interval as &dyn std::fmt::Display), ("url", &shim::B(&announce_url) as &dyn std::fmt::Display)]));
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
pub fn create_announce_request(announcer: &tr_announcer_impl, tor: &mut tr_torrent, tier: &tr_tier, event: tr_announce_event) -> tr_announce_request {
//|     auto const* const current_tracker = tier->currentTracker();
let current_tracker: *const tr_tracker = tier.currentTracker__2();
//|     TR_ASSERT(current_tracker != nullptr);
TR_ASSERT!(!current_tracker.is_null());
//|
//|     auto req = tr_announce_request{};
let mut req = tr_announce_request::new();
//|     req.port = announcer->session->advertisedPeerPort();
// SAFETY: announcer and its session are live, as upstream requires
req.port = unsafe { (*announcer.session).advertisedPeerPort() };
//|     req.announce_url = current_tracker->announce_url;
// SAFETY: current_tracker is non-null, as asserted above
req.announce_url = unsafe { (*current_tracker).announce_url.clone() };
//|     req.tracker_id = current_tracker->tracker_id;
// SAFETY: current_tracker is non-null, as asserted above
req.tracker_id = unsafe { (*current_tracker).tracker_id.clone() };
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
pub fn getTier(announcer: Option<&mut tr_announcer_impl>, info_hash: &tr_sha1_digest_t, tier_id: usize) -> *mut tr_tier {
//|     if (announcer == nullptr)
//|     {
if announcer.is_none() {
//|         return nullptr;
return std::ptr::null_mut();
//|     }
}
//|
//|     auto* const tor = announcer->session->torrents().get(info_hash);
// SAFETY: announcer and its session are live, as upstream requires
let tor: *mut tr_torrent = unsafe { (*announcer.unwrap().session).torrents().get__2(info_hash) };
//|     if (tor == nullptr || tor->torrent_announcer == nullptr)
//|     {
// SAFETY: tor is checked non-null before its torrent_announcer is read
if tor.is_null() || unsafe { (*tor).torrent_announcer.is_null() } {
//|         return nullptr;
return std::ptr::null_mut();
//|     }
}
//|
//|     return tor->torrent_announcer->getTier(tier_id);
// SAFETY: tor and its torrent_announcer are live, as upstream requires
return unsafe { (*(*tor).torrent_announcer).getTier(tier_id) };
//| }
}
//| } // namespace announce_helpers
}
//|
//| void torrentAddAnnounce(tr_torrent* tor, tr_announce_event e, time_t announce_at)
//| {
fn torrentAddAnnounce(tor: &mut tr_torrent, e: tr_announce_event, announce_at: i64) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|
//|     // tell each tier to announce
//|     for (auto& tier : tor->torrent_announcer->tiers)
//|     {
// SAFETY: tor and its torrent_announcer are live, as upstream requires
for tier in unsafe { (*tor.torrent_announcer).tiers.iter_mut() } {
//|         tier_announce_event_push(&tier, e, announce_at);
announce_helpers::tier_announce_event_push(tier, e, announce_at);
//|     }
}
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
// [deviation: announcer.600]
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn onAnnounceDone(this: *mut Self, tier_id: usize, event: tr_announce_event, is_running_on_success: bool, response: &tr_announce_response) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|     using namespace publish_helpers;
// [no-equivalent: using-directive]
//|
//|     auto* const tier = getTier(this, response.info_hash, tier_id);
// SAFETY: this is the live announcer, as upstream requires; the temporary reference ends with the call
let tier_raw: *mut tr_tier = announce_helpers::getTier(Some(unsafe { &mut *this }), &response.info_hash, tier_id);
//|     if (tier == nullptr)
//|     {
if tier_raw.is_null() {
//|         return;
return;
//|     }
}
// SAFETY: getTier returned a non-null tier that lives in its torrent's announcer, as upstream requires; the reference is re-derived from tier_raw after every call that can re-enter the announcer
let mut tier: &mut tr_tier = unsafe { &mut *tier_raw };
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
// SAFETY: this is the live announcer and its session is live, as upstream requires; set_global_address can re-enter the announcer, so no reference to it or to the tier is live across it
unsafe { tr_session::set_global_address((*this).session, &response.external_ip.unwrap()) };
// SAFETY: tier_raw is still the live tier; the earlier reference is not used again
tier = unsafe { &mut *tier_raw };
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
// SAFETY: tier.tor is live, as upstream requires
if (unsafe { (*tier.tor).announce_list().size() }) < 2 {
//|             publishError(tier, response.errmsg);
// SAFETY: tier_raw is the live tier; the callback can re-enter the announcer, so no reference to it is live across the call
unsafe { publish_helpers::publishError(tier_raw, &response.errmsg); }
// SAFETY: tier_raw is still the live tier; the earlier reference is not used again
tier = unsafe { &mut *tier_raw };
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
// SAFETY: tier_raw is the live tier; the callback can re-enter the announcer, so no reference to it is live across the call
unsafe { publish_helpers::publishErrorClear(tier_raw); }
// SAFETY: tier_raw is still the live tier; the earlier reference is not used again
tier = unsafe { &mut *tier_raw };
//|
//|         auto* const tracker = tier->currentTracker();
let tracker: *mut tr_tracker = tier.currentTracker();
// BUG-24 (ANNOUNCER-B7): the scrape_info presence is read here, before any publish call re-derives the tier and invalidates the tag `tracker` was derived from
// SAFETY: tracker is non-null on the branch that reads it, as checked first
let tracker_lacks_scrape_info: bool = tracker.is_null() || unsafe { (*tracker).scrape_info.is_null() };
//|         if (tracker != nullptr)
//|         {
if !tracker.is_null() {
//|             tracker->consecutive_failures = 0;
// SAFETY: tracker is non-null on this branch, as checked above
unsafe { (*tracker).consecutive_failures = 0; }
//|
//|             if (tracker->set_seeder_count(response.seeders))
//|             {
// SAFETY: tracker is non-null on this branch, as checked above
if unsafe { (*tracker).set_seeder_count(response.seeders) } {
//|                 ++scrape_fields;
scrape_fields = ((scrape_fields as i32) + 1) as u8;
//|             }
}
//|
//|             if (tracker->set_leecher_count(response.leechers))
//|             {
// SAFETY: tracker is non-null on this branch, as checked above
if unsafe { (*tracker).set_leecher_count(response.leechers) } {
//|                 ++scrape_fields;
scrape_fields = ((scrape_fields as i32) + 1) as u8;
//|             }
}
//|
//|             if (tracker->set_download_count(response.downloads))
//|             {
// SAFETY: tracker is non-null on this branch, as checked above
if unsafe { (*tracker).set_download_count(response.downloads) } {
//|                 ++scrape_fields;
scrape_fields = ((scrape_fields as i32) + 1) as u8;
//|             }
}
//|
//|             if (!std::empty(response.tracker_id))
//|             {
if !response.tracker_id.is_empty() {
//|                 tracker->tracker_id = response.tracker_id;
// SAFETY: tracker is non-null on this branch, as checked above
unsafe { (*tracker).tracker_id = response.tracker_id.clone(); }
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
// SAFETY: tier_raw is the live tier; the callback can re-enter the announcer, so no reference to it is live across the call
unsafe { publish_helpers::publishWarning(tier_raw, warning); }
// SAFETY: tier_raw is still the live tier; the earlier reference is not used again
tier = unsafe { &mut *tier_raw };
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
// SAFETY: tier_raw is the live tier; the callback can re-enter the announcer, so no reference to it is live across the call
unsafe { publish_helpers::publishPeersPex(tier_raw, &response.pex); }
// SAFETY: tier_raw is still the live tier; the earlier reference is not used again
tier = unsafe { &mut *tier_raw };
//|         }
}
//|
//|         if (!std::empty(response.pex6))
//|         {
if !response.pex6.is_empty() {
//|             publishPeersPex(tier, response.pex6);
// SAFETY: tier_raw is the live tier; the callback can re-enter the announcer, so no reference to it is live across the call
unsafe { publish_helpers::publishPeersPex(tier_raw, &response.pex6); }
// SAFETY: tier_raw is still the live tier; the earlier reference is not used again
tier = unsafe { &mut *tier_raw };
//|         }
}
//|
//|         publishPeerCounts(tier, response.seeders, response.leechers, {});
// SAFETY: tier_raw is the live tier; the callback can re-enter the announcer, so no reference to it is live across the call
unsafe { publish_helpers::publishPeerCounts(tier_raw, response.seeders, response.leechers, None); }
// SAFETY: tier_raw is still the live tier; the earlier reference is not used again
tier = unsafe { &mut *tier_raw };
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
} }
//|
//| void tr_announcer_impl::startTorrent(tr_torrent* tor)
//| {
impl tr_announcer_impl {
/// # Safety
/// `tor` must point to a live torrent of this announcer's session.
// SAFETY: the contract is documented above
pub unsafe fn startTorrent(&mut self, tor: *mut tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_STARTED, tr_time());
// SAFETY: tor is live, as upstream requires
torrentAddAnnounce(unsafe { &mut *tor }, TR_ANNOUNCE_EVENT_STARTED, tr_time());
//| }
} }
//|
//| void tr_announcerManualAnnounce(tr_torrent* tor)
//| {
/// # Safety
/// `tor` must point to a live torrent.
// SAFETY: the contract is documented above
pub unsafe fn tr_announcerManualAnnounce(tor: *mut tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_NONE, tr_time());
// SAFETY: tor is live, as upstream requires
torrentAddAnnounce(unsafe { &mut *tor }, TR_ANNOUNCE_EVENT_NONE, tr_time());
//| }
}
//|
//| void tr_announcer_impl::stopTorrent(tr_torrent* tor)
//| {
impl tr_announcer_impl {
/// # Safety
/// `tor` must point to a live torrent of this announcer's session.
// SAFETY: the contract is documented above
pub unsafe fn stopTorrent(&mut self, tor: *mut tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_STOPPED, tr_time());
// SAFETY: tor is live, as upstream requires
torrentAddAnnounce(unsafe { &mut *tor }, TR_ANNOUNCE_EVENT_STOPPED, tr_time());
//| }
} }
//|
//| void tr_announcerTorrentCompleted(tr_torrent* tor)
//| {
/// # Safety
/// `tor` must point to a live torrent.
// SAFETY: the contract is documented above
pub unsafe fn tr_announcerTorrentCompleted(tor: *mut tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_COMPLETED, tr_time());
// SAFETY: tor is live, as upstream requires
torrentAddAnnounce(unsafe { &mut *tor }, TR_ANNOUNCE_EVENT_COMPLETED, tr_time());
//| }
}
//|
//| void tr_announcerChangeMyPort(tr_torrent* tor)
//| {
/// # Safety
/// `tor` must point to a live torrent.
// SAFETY: the contract is documented above
pub unsafe fn tr_announcerChangeMyPort(tor: *mut tr_torrent) {
//|     torrentAddAnnounce(tor, TR_ANNOUNCE_EVENT_STARTED, tr_time());
// SAFETY: tor is live, as upstream requires
torrentAddAnnounce(unsafe { &mut *tor }, TR_ANNOUNCE_EVENT_STARTED, tr_time());
//| }
}
//|
//| // ---
//|
//| void tr_announcerAddBytes(tr_torrent* tor, int type, uint32_t n_bytes)
//| {
/// BUG-24 (ANNOUNCER-B8): safe code cannot hand a raw torrent pointer to this function.
///
/// ```compile_fail,E0133
/// libtransmission::announcer::tr_announcerAddBytes(std::ptr::null_mut(), 0, 0);
/// ```
///
/// # Safety
/// `tor` must point to a live torrent that has a torrent announcer.
// SAFETY: the contract is documented above
pub unsafe fn tr_announcerAddBytes(tor: *mut tr_torrent, r#type: i32, n_bytes: u32) {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     TR_ASSERT(type == TR_ANN_UP || type == TR_ANN_DOWN || type == TR_ANN_CORRUPT);
TR_ASSERT!(r#type == TR_ANN_UP as i32 || r#type == TR_ANN_DOWN as i32 || r#type == TR_ANN_CORRUPT as i32);
//|
//|     for (auto& tier : tor->torrent_announcer->tiers)
//|     {
// SAFETY: tor and its torrent_announcer are live, as upstream requires
for tier in unsafe { (*(*tor).torrent_announcer).tiers.iter_mut() } {
//|         tier.byteCounts[type] += n_bytes;
tier.byteCounts[r#type as usize] = tier.byteCounts[r#type as usize].wrapping_add(n_bytes as u64);
//|     }
}
//| }
}
//|
//| // ---
//|
//| void tr_announcer_impl::removeTorrent(tr_torrent* tor)
//| {
impl tr_announcer_impl {
/// # Safety
/// `tor` must point to a live torrent of this announcer's session.
// SAFETY: the contract is documented above
pub unsafe fn removeTorrent(&mut self, tor: *mut tr_torrent) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|
//|     // FIXME(ckerr)
//|     auto* const ta = tor->torrent_announcer;
// SAFETY: tor is live, as upstream requires
let ta: *mut tr_torrent_announcer = unsafe { (*tor).torrent_announcer };
//|     if (ta == nullptr)
//|     {
if ta.is_null() {
//|         return;
return;
//|     }
}
//|
//|     for (auto const& tier : ta->tiers)
//|     {
// SAFETY: ta is non-null here and live, as upstream requires
for tier in unsafe { (*ta).tiers.iter() } {
//|         if (tier.isRunning && tier.lastAnnounceSucceeded)
//|         {
if tier.isRunning && tier.lastAnnounceSucceeded {
//|             stops_.emplace(create_announce_request(this, tor, &tier, TR_ANNOUNCE_EVENT_STOPPED));
// SAFETY: tor is live, as upstream requires
let req = announce_helpers::create_announce_request(self, unsafe { &mut *tor }, tier, TR_ANNOUNCE_EVENT_STOPPED);
self.stops_.insert(req);
//|         }
}
//|     }
}
//|
//|     tor->torrent_announcer = nullptr;
// SAFETY: tor is live, as upstream requires
unsafe { (*tor).torrent_announcer = std::ptr::null_mut(); }
//|     delete ta;
// SAFETY: ta came from Box::into_raw in addTorrent and is not referenced after this
drop(unsafe { Box::from_raw(ta) });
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
{ let current_tracker: *mut tr_tracker = tier.currentTracker(); if !current_tracker.is_null() {
//|         ++current_tracker->consecutive_failures;
// SAFETY: current_tracker is non-null on this branch, as checked above
unsafe { (*current_tracker).consecutive_failures = (*current_tracker).consecutive_failures.wrapping_add(1); }
//|
//|         tr_logAddDebugTier(
//|             tier,
//|             fmt::format(
//|                 "Tracker '{}' scrape error: {} (Can retry in {} seconds)",
//|                 current_tracker->announce_parsed.authority,
//|                 errmsg,
//|                 current_tracker->getRetryInterval()));
// SAFETY: current_tracker is non-null on this branch, as checked above
let authority: &[u8] = unsafe { &*(*current_tracker).announce_parsed.authority };
// SAFETY: current_tracker is non-null on this branch, as checked above
let retry_interval: i64 = unsafe { (*current_tracker).getRetryInterval() };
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
{ let current_tracker: *mut tr_tracker = tier.useNextTracker(); if !current_tracker.is_null() {
//|         // schedule a rescrape
//|         tier->scheduleNextScrape(current_tracker->getRetryInterval());
// SAFETY: current_tracker is non-null on this branch, as checked above
tier.scheduleNextScrape__2(unsafe { (*current_tracker).getRetryInterval() });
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
let scrape_info: *mut tr_scrape_info = announcer.scrape_info(*url);
//|     if (scrape_info == nullptr)
//|     {
if scrape_info.is_null() {
//|         return;
return;
//|     }
}
//|
//|     // Lower the max only if it hasn't already lowered for a similar
//|     // error. So if N parallel multiscrapes all have the same `max`
//|     // and error out, lower the value once for that batch, not N times.
//|     auto& multiscrape_max = scrape_info->multiscrape_max;
// [no-equivalent: local reference alias; each use is the place expression (*scrape_info).multiscrape_max]
//|     if (multiscrape_max < response.row_count)
//|     {
// SAFETY: scrape_info is non-null, checked above
if unsafe { (*scrape_info).multiscrape_max } < response.row_count {
//|         return;
return;
//|     }
}
//|
//|     auto const n = multiscrape_max > TrMultiscrapeStep ? multiscrape_max - TrMultiscrapeStep : 1U;
// SAFETY: scrape_info is non-null, checked above
let n: usize = if unsafe { (*scrape_info).multiscrape_max } > TrMultiscrapeStep as usize {
    // SAFETY: scrape_info is non-null, checked above
    unsafe { (*scrape_info).multiscrape_max }.wrapping_sub(TrMultiscrapeStep as usize)
} else { 1 };
//|     if (multiscrape_max != n)
//|     {
// SAFETY: scrape_info is non-null, checked above
if unsafe { (*scrape_info).multiscrape_max } != n {
//|         // don't log the full URL, since that might have a personal announce id
//|         tr_logAddDebug(fmt::format("Reducing multiscrape max to {:d}", n), tr_urlTrackerLogName(url));
// [deviation: announcer.201]
tr_logAddDebug!(bformat!("Reducing multiscrape max to {}", n), &tr_urlTrackerLogName(url.sv()));
//|
//|         multiscrape_max = n;
// SAFETY: scrape_info is non-null, checked above
unsafe { (*scrape_info).multiscrape_max = n; }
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
// [deviation: announcer.600]
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn onScrapeDone(this: *mut Self, response: &tr_scrape_response) {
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
'cont_1: {
//|         auto const& row = response.rows[i];
let row = &response.rows[i];
//|
//|         auto* const tor = session->torrents().get(row.info_hash);
// SAFETY: this is the live announcer and its session is live, as upstream requires
let tor: *mut tr_torrent = unsafe { (*(*this).session).torrents().get__2(&row.info_hash) };
//|         if (tor == nullptr)
//|         {
if tor.is_null() {
//|             continue;
break 'cont_1;
//|         }
}
//|
//|         auto* const tier = tor->torrent_announcer->getTierFromScrape(response.scrape_url);
// SAFETY: tor is live, as upstream requires
let tier_raw: *mut tr_tier = unsafe { (*(*tor).torrent_announcer).getTierFromScrape(response.scrape_url) };
//|         if (tier == nullptr)
//|         {
if tier_raw.is_null() {
//|             continue;
break 'cont_1;
//|         }
}
// SAFETY: tier_raw is non-null, checked above, and lives in its torrent's announcer; the reference is re-derived from tier_raw after every call that can re-enter the announcer
let mut tier: &mut tr_tier = unsafe { &mut *tier_raw };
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
// SAFETY: this is the live announcer, as upstream requires
let session: *mut tr_session = unsafe { (*this).session };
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
{ let tracker: *mut tr_tracker = tier.currentTracker(); if !tracker.is_null() {
//|                 tracker->set_seeder_count(row.seeders);
// SAFETY: tracker is non-null on this branch, as checked above
unsafe { (*tracker).set_seeder_count(row.seeders); }
//|                 tracker->set_leecher_count(row.leechers);
// SAFETY: tracker is non-null on this branch, as checked above
unsafe { (*tracker).set_leecher_count(row.leechers); }
//|                 tracker->set_download_count(row.downloads);
// SAFETY: tracker is non-null on this branch, as checked above
unsafe { (*tracker).set_download_count(row.downloads); }
//|                 tracker->set_downloader_count(row.downloaders);
// SAFETY: tracker is non-null on this branch, as checked above
unsafe { (*tracker).set_downloader_count(row.downloaders); }
//|
//|                 tracker->consecutive_failures = 0;
// SAFETY: tracker is non-null on this branch, as checked above
unsafe { (*tracker).consecutive_failures = 0; }
//|             }
} }
//|
//|             publishPeerCounts(tier, row.seeders, row.leechers, row.downloaders);
// SAFETY: tier_raw is the live tier; the callback can re-enter the announcer, so no reference to it is live across the call
unsafe { publish_helpers::publishPeerCounts(tier_raw, row.seeders, row.leechers, row.downloaders); }
//|         }
}
//|     }
}
i = i.wrapping_add(1);
}
//|
//|     checkMultiscrapeMax(this, response);
// SAFETY: this is the live announcer; the temporary reference ends with the call
on_scrape_done_helpers::checkMultiscrapeMax(unsafe { &mut *this }, response);
//| }
} }
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| void multiscrape(tr_announcer_impl* announcer, std::vector<tr_tier*> const& tiers)
//| {
fn multiscrape(announcer: *mut tr_announcer_impl, tiers: &Vec<*mut tr_tier>) {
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
for tier in tiers.iter().copied() {
'cont_1: {
//|         auto const* const current_tracker = tier->currentTracker();
// SAFETY: tier is live and currentTracker returns one of its trackers, as upstream requires
let current_tracker: *const tr_tracker = unsafe { (*tier).currentTracker() };
//|         TR_ASSERT(current_tracker != nullptr);
TR_ASSERT!(!current_tracker.is_null());
//|         if (current_tracker == nullptr)
//|         {
if current_tracker.is_null() {
//|             continue;
break 'cont_1;
//|         }
}
//|
//|         auto const* const scrape_info = current_tracker->scrape_info;
// SAFETY: current_tracker is non-null here, as checked above
let scrape_info: *mut tr_scrape_info = unsafe { (*current_tracker).scrape_info };
//|         TR_ASSERT(scrape_info != nullptr);
TR_ASSERT!(!scrape_info.is_null());
//|         if (scrape_info == nullptr)
//|         {
if scrape_info.is_null() {
//|             continue;
break 'cont_1;
//|         }
}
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
// SAFETY: scrape_info is non-null, checked above
if req.info_hash_count >= unsafe { (*scrape_info).multiscrape_max } {
//|                 continue;
break 'cont_2;
//|             }
}
//|
//|             if (scrape_info->scrape_url != req->scrape_url)
//|             {
// SAFETY: scrape_info is non-null, checked above
if unsafe { (*scrape_info).scrape_url } != req.scrape_url {
//|                 continue;
break 'cont_2;
//|             }
}
//|
//|             req->info_hash[req->info_hash_count] = tier->tor->info_hash();
// SAFETY: tier and its tor are live, as upstream requires
req.info_hash[req.info_hash_count] = unsafe { *(*(*tier).tor).info_hash() };
//|             ++req->info_hash_count;
req.info_hash_count = req.info_hash_count.wrapping_add(1);
//|             tier->isScraping = true;
// SAFETY: tier is live, as upstream requires
unsafe { (*tier).isScraping = true; }
//|             tier->lastScrapeStartTime = now;
// SAFETY: tier is live, as upstream requires
unsafe { (*tier).lastScrapeStartTime = now; }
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
// SAFETY: scrape_info is non-null, checked above
req.scrape_url = unsafe { (*scrape_info).scrape_url };
//|             req->log_name = tier->buildLogName();
// SAFETY: tier is live, as upstream requires
req.log_name = unsafe { (*tier).buildLogName() };
//|
//|             req->info_hash[req->info_hash_count] = tier->tor->info_hash();
// SAFETY: tier and its tor are live, as upstream requires
req.info_hash[req.info_hash_count] = unsafe { *(*(*tier).tor).info_hash() };
//|             ++req->info_hash_count;
req.info_hash_count = req.info_hash_count.wrapping_add(1);
//|             tier->isScraping = true;
// SAFETY: tier is live, as upstream requires
unsafe { (*tier).isScraping = true; }
//|             tier->lastScrapeStartTime = now;
// SAFETY: tier is live, as upstream requires
unsafe { (*tier).lastScrapeStartTime = now; }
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
// SAFETY: announcer is live, as upstream requires
let session: *mut tr_session = unsafe { (*announcer).session };
// SAFETY: announcer is live; the udp and http announcers it dispatches to outlive this call, as upstream requires; scrape takes the raw receiver
unsafe { tr_announcer_impl::scrape(announcer, &requests[i], Some(Box::new(move |response: &tr_scrape_response| {
    // SAFETY: session is live, as upstream requires
    if unsafe { (*session).announcer_.is_some() } {
        // SAFETY: announcer is live, as upstream requires; onScrapeDone takes the raw receiver
        unsafe { tr_announcer_impl::onScrapeDone(announcer, response) };
    }
}))) };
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
/// # Safety
/// `a` and `b` must point to live tiers.
// SAFETY: the contract is documented above
pub unsafe fn compareAnnounceTiers(a: *const tr_tier, b: *const tr_tier) -> i32 {
// SAFETY: a and b are live tiers, as upstream requires
let a_ref: &tr_tier = unsafe { &*a };
// SAFETY: b is a live tier, as upstream requires
let b_ref: &tr_tier = unsafe { &*b };
//|     /* prefer higher-priority events */
//|     if (auto const val = tr_compare_3way(a->announce_event_priority, b->announce_event_priority); val != 0)
//|     {
{ let val = tr_compare_3way(&a_ref.announce_event_priority, &b_ref.announce_event_priority); if val != 0 {
//|         return -val;
return -val;
//|     }
} }
//|
//|     /* prefer swarms where we might upload */
//|     if (auto const val = tr_compare_3way(a->countDownloaders(), b->countDownloaders()); val != 0)
//|     {
{ let val = tr_compare_3way(&a_ref.countDownloaders(), &b_ref.countDownloaders()); if val != 0 {
//|         return -val;
return -val;
//|     }
} }
//|
//|     /* prefer swarms where we might download */
//|     if (auto const val = tr_compare_3way(a->tor->is_done(), b->tor->is_done()); val != 0)
//|     {
{
// SAFETY: tor of a live tier is live, as upstream requires
let a_done: bool = unsafe { (*a_ref.tor).is_done() };
// SAFETY: tor of a live tier is live, as upstream requires
let b_done: bool = unsafe { (*b_ref.tor).is_done() };
let val = tr_compare_3way(&a_done, &b_done); if val != 0 {
//|         return val;
return val;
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
let val = tr_compare_3way(&a_bytes, &b_bytes); if val != 0 {
//|         return -val;
return -val;
//|     }
} }
//|
//|     // announcements that have been waiting longer go first
//|     if (auto const val = tr_compare_3way(a->announceAt, b->announceAt); val != 0)
//|     {
{ let val = tr_compare_3way(&a_ref.announceAt, &b_ref.announceAt); if val != 0 {
//|         return val;
return val;
//|     }
} }
//|
//|     // the tiers are effectively equal priority, but add an arbitrary
//|     // differentiation because ptrArray sorted mode hates equal items.
//|     return tr_compare_3way(a, b);
return tr_compare_3way(&a, &b);
//| }
}
//|
//| void tierAnnounce(tr_announcer_impl* announcer, tr_tier* tier)
//| {
// [deviation: announcer.600]
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn tierAnnounce(announcer: *mut tr_announcer_impl, tier_raw: *mut tr_tier) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
// SAFETY: tier_raw is a live tier, as upstream requires; this reference's last use is before the announce call, so none is live across it
let tier: &mut tr_tier = unsafe { &mut *tier_raw };
//|
//|     TR_ASSERT(!tier->isAnnouncing);
TR_ASSERT!(!tier.isAnnouncing);
//|     TR_ASSERT(!std::empty(tier->announce_events));
TR_ASSERT!(!tier.announce_events.is_empty());
//|     TR_ASSERT(tier->currentTracker() != nullptr);
TR_ASSERT!(!tier.currentTracker().is_null());
//|
//|     auto const now = tr_time();
let now = tr_time();
//|
//|     tr_torrent* tor = tier->tor;
let tor: *mut tr_torrent = tier.tor;
//|     auto const event = tier_announce_event_pull(tier);
let event = announce_helpers::tier_announce_event_pull(tier);
//|     auto const req = create_announce_request(announcer, tor, tier, event);
// SAFETY: announcer and tor are live, as upstream requires
let req = announce_helpers::create_announce_request(unsafe { &*announcer }, unsafe { &mut *tor }, tier, event);
//|
//|     tier->isAnnouncing = true;
tier.isAnnouncing = true;
//|     tier->lastAnnounceStartTime = now;
tier.lastAnnounceStartTime = now;
//|
//|     auto tier_id = tier->id;
let tier_id: usize = tier.id;
//|     auto is_running_on_success = tor->is_running();
// SAFETY: tor is live, as upstream requires
let is_running_on_success: bool = unsafe { (*tor).is_running() };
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
// SAFETY: announcer is live for this call, as upstream requires; the session is read when the lambda is made, as its init-capture does
let session: *mut tr_session = unsafe { (*announcer).session };
// SAFETY: announcer is live while the request is pending, as upstream requires; announce takes the raw receiver
unsafe {
    tr_announcer_impl::announce(announcer, &req, Some(Box::new(move |response: &tr_announce_response| {
        // SAFETY: session and announcer are live, as upstream requires
        if unsafe { (*session).announcer_.is_some() } {
            // SAFETY: announcer is live, as upstream requires; onAnnounceDone takes the raw receiver
            unsafe { tr_announcer_impl::onAnnounceDone(announcer, tier_id, event, is_running_on_success, response) };
        }
    })));
}
//| }
}
//|
//| void scrapeAndAnnounceMore(tr_announcer_impl* announcer)
//| {
/// # Safety
/// `announcer` must point to the live announcer.
// SAFETY: the contract is documented above
pub unsafe fn scrapeAndAnnounceMore(announcer: *mut tr_announcer_impl) {
//|     auto const now = tr_time();
let now = tr_time();
//|
//|     /* build a list of tiers that need to be announced */
//|     auto announce_me = std::vector<tr_tier*>{};
let mut announce_me: Vec<*mut tr_tier> = Vec::new();
//|     auto scrape_me = std::vector<tr_tier*>{};
let mut scrape_me: Vec<*mut tr_tier> = Vec::new();
//|     for (auto* const tor : announcer->session->torrents())
//|     {
// SAFETY: announcer and its session are live, as upstream requires
for &tor in unsafe { (*(*announcer).session).torrents().iter() } {
//|         for (auto& tier : tor->torrent_announcer->tiers)
//|         {
// SAFETY: tor and its torrent_announcer are live, as upstream requires
for tier in unsafe { (*(*tor).torrent_announcer).tiers.iter_mut() } {
//|             if (tier.needsToAnnounce(now))
//|             {
if tier.needsToAnnounce(now) {
//|                 announce_me.push_back(&tier);
announce_me.push(&mut **tier as *mut tr_tier);
//|             }
}
//|
//|             if (tier.needsToScrape(now))
//|             {
if tier.needsToScrape(now) {
//|                 scrape_me.push_back(&tier);
scrape_me.push(&mut **tier as *mut tr_tier);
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
announce_me.sort_unstable_by(|a, b| {
    if compareAnnounceTiers(*a, *b) < 0 {
        std::cmp::Ordering::Less
    } else if compareAnnounceTiers(*b, *a) < 0 {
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
// SAFETY: each entry is a live tier of a torrent in the session, as upstream requires; this shared reference ends with the log call
let tier_log: &tr_tier = unsafe { &*(*tier) };
tr_logAddTraceTier!(tier_log, b"Announcing to tracker".to_vec());
//|         tierAnnounce(announcer, tier);
// SAFETY: each entry is a live tier of a torrent in the session, as upstream requires; tierAnnounce takes the raw tier
unsafe { tierAnnounce(announcer, *tier) };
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
// [deviation: announcer.600]
// SAFETY: the caller passes a live object (the receiver or tier), as upstream requires; the raw receiver exists so that no reference to it is live across the callbacks
pub unsafe fn upkeep(this: *mut Self) {
//|     using namespace upkeep_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const lock = session->unique_lock();
// SAFETY: session is live while the announcer is, as upstream requires
let lock = unsafe { tr_session::unique_lock((*this).session) };
//|
//|     // maybe send out some "stopped" messages for closed torrents
//|     flushCloseMessages();
// SAFETY: this is the live announcer; flushCloseMessages takes the raw receiver
unsafe { Self::flushCloseMessages(this); }
//|
//|     // maybe kick off some scrapes / announces whose time has come
//|     if (!is_shutting_down_)
//|     {
// SAFETY: this is the live announcer, as upstream requires
if unsafe { !(*this).is_shutting_down_ } {
//|         scrapeAndAnnounceMore(this);
upkeep_helpers::scrapeAndAnnounceMore(this);
//|     }
}
//|
//|     announcer_udp_.upkeep();
// SAFETY: the udp announcer outlives this announcer, as in upstream; no reference into this announcer is live across the call, which can re-enter it through the response callbacks
unsafe { (*(*this).announcer_udp_).upkeep() }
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
// SAFETY: host and sitename point into the tracker's interned announce URL, which lives as long as the tracker, as upstream requires
let host: &[u8] = unsafe { &*announce.host };
// SAFETY: sitename points into the tracker's interned announce URL, which lives as long as the tracker, as upstream requires
let sitename: &[u8] = unsafe { &*announce.sitename };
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
// SAFETY: view.host_and_port has room for the NUL, and host is live, as upstream requires
unsafe { *format_to_n(view.host_and_port.as_mut_ptr(), view.host_and_port.len().wrapping_sub(1), format_args!("{}:{}", B(host), announce.port)).out = 0; }
//|     *fmt::format_to_n(std::data(view.sitename), std::size(view.sitename) - 1U, "{:s}", announce.sitename).out = '\0';
// [deviation: announcer.251]
// SAFETY: view.sitename has room for the NUL, and sitename is live, as upstream requires
unsafe { *format_to_n(view.sitename.as_mut_ptr(), view.sitename.len().wrapping_sub(1), format_args!("{}", B(sitename))).out = 0; }
//|     view.announce = tracker.announce_url.c_str();
view.announce = tracker.announce_url.c_str();
//|     view.scrape = tracker.scrape_info == nullptr ? "" : tracker.scrape_info->scrape_url.c_str();
// SAFETY: scrape_info, when non-null, points to a live tr_scrape_info owned by the tracker's torrent, as upstream requires
view.scrape = if tracker.scrape_info.is_null() { c"".as_ptr() } else { unsafe { (*tracker.scrape_info).scrape_url.c_str() } };
//|     view.id = tracker.id;
view.id = tracker.id;
//|     view.tier = tier_index;
view.tier = tier_index;
//|     view.isBackup = &tracker != tier.currentTracker();
view.isBackup = (tracker as *const tr_tracker) != tier.currentTracker__2();
//|     view.lastScrapeStartTime = tier.lastScrapeStartTime;
view.lastScrapeStartTime = tier.lastScrapeStartTime;
//|     view.seederCount = tracker.seeder_count().value_or(-1);
view.seederCount = saturate_count(tracker.seeder_count().unwrap_or(-1));
//|     view.leecherCount = tracker.leecher_count().value_or(-1);
view.leecherCount = saturate_count(tracker.leecher_count().unwrap_or(-1));
//|     view.downloadCount = tracker.download_count().value_or(-1);
view.downloadCount = saturate_count(tracker.download_count().unwrap_or(-1));
//|     view.downloader_count = tracker.downloader_count().value_or(-1);
view.downloader_count = saturate_count(tracker.downloader_count().unwrap_or(-1));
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
// SAFETY: buf has room for the NUL, and tier is live, as upstream requires
unsafe { *format_to_n(buf.as_mut_ptr(), buf.len().wrapping_sub(1), format_args!("{}", B(tier.last_scrape_str.as_slice()))).out = 0; }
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
// SAFETY: buf has room for the NUL, and tier is live, as upstream requires
unsafe { *format_to_n(buf.as_mut_ptr(), buf.len().wrapping_sub(1), format_args!("{}", B(tier.last_announce_str.as_slice()))).out = 0; }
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
/// ```compile_fail,E0133
/// libtransmission::announcer::tr_announcerTrackerCount(std::ptr::null());
/// ```
///
/// # Safety
/// `tor` must point to a live torrent that has a torrent announcer.
// SAFETY: the contract is documented above
pub unsafe fn tr_announcerTrackerCount(tor: *const tr_torrent) -> usize {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     TR_ASSERT(tor->torrent_announcer != nullptr);
// SAFETY: tor is a live torrent, as the assert above and upstream require
let tor_ref: &tr_torrent = unsafe { &*tor };
TR_ASSERT!(!tor_ref.torrent_announcer.is_null());
//|
//|     auto const& tiers = tor->torrent_announcer->tiers;
// SAFETY: torrent_announcer is live while the torrent is, as upstream requires
let tiers: &Vec<Box<tr_tier>> = unsafe { &(*tor_ref.torrent_announcer).tiers };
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
/// # Safety
/// `tor` must point to a live torrent that has a torrent announcer.
// SAFETY: the contract is documented above
pub unsafe fn tr_announcerTracker(tor: *const tr_torrent, nth: usize) -> tr_tracker_view {
//|     using namespace tracker_view_helpers;
// [no-equivalent: using-directive]
//|
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     TR_ASSERT(tor->torrent_announcer != nullptr);
// SAFETY: tor is a live torrent, as the assert above and upstream require
let tor_ref: &tr_torrent = unsafe { &*tor };
TR_ASSERT!(!tor_ref.torrent_announcer.is_null());
//|
//|     auto tier_index = size_t{ 0 };
let mut tier_index: usize = 0;
//|     auto tracker_index = size_t{ 0 };
let mut tracker_index: usize = 0;
//|     for (auto const& tier : tor->torrent_announcer->tiers)
//|     {
// SAFETY: torrent_announcer is live while the torrent is, as upstream requires
for tier in unsafe { (*tor_ref.torrent_announcer).tiers.iter() } {
//|         for (auto const& tracker : tier.trackers)
//|         {
for tracker in tier.trackers.iter() {
//|             if (tracker_index == nth)
//|             {
if tracker_index == nth {
//|                 return trackerView(*tor, tier_index, tier, tracker);
// SAFETY: tor is live, as upstream requires
return tracker_view_helpers::trackerView(unsafe { &*tor }, tier_index, tier, tracker);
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
/// # Safety
/// `tor` must point to a live torrent of this announcer's session.
// SAFETY: the contract is documented above
pub unsafe fn resetTorrent(&mut self, tor: *mut tr_torrent) {
//|     using namespace announce_helpers;
// [no-equivalent: using-directive]
//|
//|     // make a new tr_announcer_tier
//|     auto* const older = tor->torrent_announcer;
// SAFETY: tor is live, as upstream requires
let older: *mut tr_torrent_announcer = unsafe { (*tor).torrent_announcer };
//|     tor->torrent_announcer = new tr_torrent_announcer{ this, tor };
// SAFETY: tor is live; the new announcer is owned by the torrent until the next reset
unsafe { (*tor).torrent_announcer = Box::into_raw(Box::new(tr_torrent_announcer::new(self as *mut tr_announcer_impl, tor))) };
//|     auto* const newer = tor->torrent_announcer;
// SAFETY: tor is live, as upstream requires
let newer: *mut tr_torrent_announcer = unsafe { (*tor).torrent_announcer };
//|
//|     // copy the tracker counts into the new replacementa
//|     if (older != nullptr)
//|     {
if !older.is_null() {
// [deviation: announcer.654] ANNOUNCER-B1: the callback moves to the replacement announcer, so tracker events survive a tracker-list edit
// SAFETY: older and newer are live, as above; older is dropped below
unsafe { (*newer).callback = (*older).callback.take(); }
//|         for (auto& new_tier : newer->tiers)
//|         {
// SAFETY: newer is live, as just created
for new_tier in unsafe { (*newer).tiers.iter_mut() } {
let mut matched_old: Vec<&tr_tier> = Vec::new();
//|             for (auto& new_tracker : new_tier.trackers)
//|             {
// the reference new_tracker is the place new_tier.trackers[ti] at each use; the range is evaluated once, as the range-for does
// [deviation: announcer.651]
for ti in 0..new_tier.trackers.len() {
//|                 tr_tier const* old_tier = nullptr;
let mut old_tier: *const tr_tier = std::ptr::null();
//|                 tr_tracker const* old_tracker = nullptr;
let mut old_tracker: *const tr_tracker = std::ptr::null();
//|                 if (older->findTracker(new_tracker.announce_url, &old_tier, &old_tracker))
//|                 {
// SAFETY: older is the live announcer of this torrent, as upstream requires
if unsafe { (*older).findTracker(new_tier.trackers[ti].announce_url, &mut old_tier, &mut old_tracker) } {
// SAFETY: findTracker set these to live objects of older, which lives until the end of this function
let old_tier_ref: &tr_tier = unsafe { &*old_tier };
// SAFETY: findTracker set old_tracker to a live tracker of older, as upstream requires
let old_tracker_ref: &tr_tracker = unsafe { &*old_tracker };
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
// SAFETY: tor is live, as upstream requires
let is_running: bool = unsafe { (*tor).is_running() };
//|     auto const now = tr_time();
let now = tr_time();
//|     for (auto& tier : newer->tiers)
//|     {
// SAFETY: newer is live, as above
for tier in unsafe { (*newer).tiers.iter_mut() } {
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
// SAFETY: older came from Box::into_raw and is no longer referenced here; deleting null is a no-op, as upstream
if !older.is_null() { drop(unsafe { Box::from_raw(older) }); }
//| }
} }

/// BUG-55c (ANNOUNCER-B8): `tr_announcerNextManualAnnounce` takes a reference, so a raw pointer cannot reach it.
///
/// ```compile_fail,E0308
/// use libtransmission::{announcer::tr_announcerNextManualAnnounce, torrent::tr_torrent};
/// fn f(tor: *const tr_torrent) -> i64 {
///     tr_announcerNextManualAnnounce(tor)
/// }
/// ```
///
/// The reference form compiles:
///
/// ```
/// use libtransmission::{announcer::tr_announcerNextManualAnnounce, torrent::tr_torrent};
/// fn f(tor: &tr_torrent) -> i64 {
///     tr_announcerNextManualAnnounce(tor)
/// }
/// ```
#[allow(dead_code)]
const BUG55C_ANNOUNCER_API_DOC: () = ();
