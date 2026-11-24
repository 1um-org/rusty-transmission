#![deny(clippy::not_unsafe_ptr_arg_deref)] // BUG-55a: no public fn dereferences a raw pointer argument
use crate::*;
use std::ffi::{c_char, c_void};
use crate::shim::{milliseconds, nanoseconds, seconds, HasCStr, RecursiveMutex, SharedPtr};
use crate::shim::CStrTemp;
use crate::values::*;
use crate::transmission::*;
use crate::tr_dht::tr_dht;
use crate::tr_lpd::tr_lpd;
//@ upstream: libtransmission/session.h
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
//| #define TR_NAME "Transmission"
pub const TR_NAME: &[u8] = b"Transmission";
//|
//| #include <array>
// [no-equivalent: #include of C/C++ standard library]
//| #include <atomic>
// [no-equivalent: #include of C/C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cstdint> // uintX_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <future>
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C/C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C/C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C/C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C/C++ standard library]
//| #include <tuple>
// [no-equivalent: #include of C/C++ standard library]
//| #include <utility> // for std::pair
// [no-equivalent: #include of C/C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C/C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h> // socklen_t
// [no-equivalent: #include of C/C++ standard library]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/util.h> // for evutil_socket_t
// [no-equivalent: replaced library libevent]
//|
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/announce-list.h"
use crate::announce_list::*;
//| #include "libtransmission/announcer.h"
use crate::announcer::*;
//| #include "libtransmission/bandwidth.h"
use crate::bandwidth::*;
//| #include "libtransmission/blocklist.h"
use crate::blocklist::*;
//| #include "libtransmission/cache.h"
use crate::cache::*;
use crate::inout::tr_ioWrite_failed;
//| #include "libtransmission/config-dir-lock.h"
use crate::config_dir_lock::*;
//| #include "libtransmission/interned-string.h"
use crate::interned_string::*;
//| #include "libtransmission/ip-cache.h"
use crate::ip_cache::*;
//| #include "libtransmission/log.h" // for tr_log_level
use crate::log::*;
//| #include "libtransmission/net.h" // for tr_port, tr_tos_t
use crate::net::*;
//| #include "libtransmission/open-files.h"
use crate::open_files::*;
//| #include "libtransmission/peer-io.h" // tr_preferred_transport
use crate::peer_io::*;
//| #include "libtransmission/port-forwarding.h"
use crate::port_forwarding::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/rpc-server.h"
use crate::rpc_server::*;
//| #include "libtransmission/session-alt-speeds.h"
use crate::session_alt_speeds::*;
//| #include "libtransmission/session-id.h"
use crate::session_id::*;
//| #include "libtransmission/session-thread.h"
use crate::session_thread::*;
//| #include "libtransmission/serializer.h"
use crate::serializer::*;
//| #include "libtransmission/stats.h"
use crate::stats::*;
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/torrent-queue.h"
use crate::torrent_queue::*;
//| #include "libtransmission/torrents.h"
use crate::torrents::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-dht.h"
use crate::tr_dht::*;
//| #include "libtransmission/tr-lpd.h"
use crate::tr_lpd::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/utils-ev.h"
use crate::utils_ev::*;
//| #include "libtransmission/verify.h"
use crate::verify::*;
//| #include "libtransmission/web.h"
use crate::web::*;
//|
//| tr_peer_id_t tr_peerIdInit();
// [no-equivalent: declaration; definition in source section]
//|
//| class tr_peer_socket;
// [no-equivalent: forward declaration]
//| struct tr_pex;
// [no-equivalent: forward declaration]
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//| struct struct_utp_context;
// [no-equivalent: forward declaration]
//| struct tr_variant;
// [no-equivalent: forward declaration]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class SessionTest;
// [no-equivalent: forward declaration]
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
//|
//| /** @brief handle to an active libtransmission session */
//| struct tr_session
//| {
//|     using Memory = libtransmission::Values::Memory;
pub type tr_session__Memory = crate::values::Memory;
//|     using Speed = libtransmission::Values::Speed;
pub type tr_session__Speed = crate::values::Speed;
//|
//| private:
// [no-equivalent: access specifier]
//|     class BoundSocket
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         using IncomingCallback = void (*)(tr_socket_t, void*);
pub type tr_session__BoundSocket__IncomingCallback = fn(tr_socket_t, *mut c_void);
//|         BoundSocket(struct event_base* base, tr_address const& addr, tr_port port, IncomingCallback cb, void* cb_data);
// [no-equivalent: declaration; definition in source section]
//|         BoundSocket(BoundSocket&&) = delete;
// [no-equivalent: deleted special member]
//|         BoundSocket(BoundSocket const&) = delete;
// [no-equivalent: deleted special member]
//|         BoundSocket operator=(BoundSocket&&) = delete;
// [no-equivalent: deleted special member]
//|         BoundSocket operator=(BoundSocket const&) = delete;
// [no-equivalent: deleted special member]
//|         ~BoundSocket();
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         static void onCanRead(evutil_socket_t fd, short /*what*/, void* vself)
//|         {
impl tr_session__BoundSocket {
    // [deviation: session.612] called by the FdWatch closure with cb_ and cb_data_ (copied into it) instead of the BoundSocket and `what`
    pub fn onCanRead(fd: tr_socket_t, cb: tr_session__BoundSocket__IncomingCallback, cb_data: usize) {
//|             auto* const self = static_cast<BoundSocket*>(vself);
        // [deviation: session.612] no BoundSocket is reached: the callback and its data are the arguments
//|             self->cb_(fd, self->cb_data_);
        cb(fd, cb_data as *mut c_void);
//|         }
    }
}
//|
//|         IncomingCallback cb_;
// [no-equivalent: field; see struct tr_session__BoundSocket below]
//|         void* cb_data_;
// [no-equivalent: field; see struct tr_session__BoundSocket below]
//|         tr_socket_t socket_ = TR_BAD_SOCKET;
// [no-equivalent: field; see struct tr_session__BoundSocket below]
//|         libtransmission::evhelpers::event_unique_ptr ev_;
// [no-equivalent: field; see struct tr_session__BoundSocket below]
//|     };
#[repr(C)]
pub struct tr_session__BoundSocket {
    pub cb_: tr_session__BoundSocket__IncomingCallback,
    pub cb_data_: *mut c_void,
    pub socket_: tr_socket_t,
    // [deviation: session.612] the listener event is a watch on the base's mio bridge (None: not registered)
    pub ev_: Option<crate::timer_ev::FdWatch>,
}
//|
//|     class AltSpeedMediator final : public tr_session_alt_speeds::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit AltSpeedMediator(tr_session& session) noexcept
//|             : session_{ session }
//|         {
impl tr_session__AltSpeedMediator {
    // INVARIANT: session is the live session being built; null only in the placeholder replaced at new_with_rpc_func (session.rs:8586) before any callback can run.
    pub fn new(session: *mut tr_session) -> Self {
        let mut this = Self { session_: session };
//|         }
        this
    }
}
//|
//|         void is_active_changed(bool is_active, tr_session_alt_speeds::ChangeReason reason) override;
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] time_t time() override;
// [no-equivalent: declaration; definition in source section]
//|
//|         ~AltSpeedMediator() noexcept override = default;
// [no-equivalent: destructor is implicit]
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_session& session_;
// [no-equivalent: field; see struct tr_session__AltSpeedMediator below]
//|     };
#[repr(C)]
pub struct tr_session__AltSpeedMediator {
    // INVARIANT: points at the session whose alt_speeds_ field owns this mediator; the session outlives it (tr_sessionClose drops alt_speeds_ before the allocation is freed).
    pub session_: *mut tr_session,
}
impl tr_session_alt_speeds__Mediator for tr_session__AltSpeedMediator {
    fn is_active_changed(&self, is_active: bool, reason: tr_session_alt_speeds__Mediator__ChangeReason) {
        tr_session__AltSpeedMediator::is_active_changed(self, is_active, reason)
    }
    fn time(&mut self) -> i64 {
        tr_session__AltSpeedMediator::time(self)
    }
}
//|
//|     class AnnouncerUdpMediator final : public tr_announcer_udp::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit AnnouncerUdpMediator(tr_session& session) noexcept
//|             : session_{ session }
//|         {
impl tr_session__AnnouncerUdpMediator {
    // INVARIANT: this is the live session being built; the mediator is moved into announcer_udp_, a field of that session.
    pub fn new(session: *mut tr_session) -> Self {
        let mut this = Self { session_: session };
//|         }
        this
    }
}
//|
//|         ~AnnouncerUdpMediator() noexcept override = default;
// [no-equivalent: destructor is implicit]
//|
//|         void sendto(void const* buf, size_t buflen, sockaddr const* addr, socklen_t addrlen) override
//|         {
impl tr_session__AnnouncerUdpMediator {
    // BUG-43b (DHT-UDP-B4): safe signature, a byte slice and a sockaddr_storage (the udp core derives the sockaddr length from its family)
    pub fn sendto(&mut self, buf: &[u8], addr: &libc::sockaddr_storage) {
//|             session_.udp_core_->sendto(buf, buflen, addr, addrlen);
        // [deviation: session.580] the udp core takes a slice and a sockaddr_storage, as the mediator now does
        // SAFETY: session_ is live; the udp core is owned by the session (as upstream)
        unsafe { (*self.session_).udp_core_.as_ref().unwrap().sendto(buf, addr) };
//|         }
    }
}
//|
//|         [[nodiscard]] std::optional<tr_address> announce_ip() const override
//|         {
impl tr_session__AnnouncerUdpMediator {
    pub fn announce_ip(&self) -> Option<tr_address> {
//|             if (!session_.useAnnounceIP())
//|             {
        // SAFETY: session_ is live (as upstream)
        if !unsafe { (*self.session_).useAnnounceIP() } {
//|                 return {};
            return None;
//|             }
        }
//|
//|             return tr_address::from_string(session_.announceIP());
        // SAFETY: session_ is live (as upstream)
        unsafe { tr_address::from_string((*self.session_).announceIP()) }
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_session& session_;
// [no-equivalent: field; see struct tr_session__AnnouncerUdpMediator below]
//|     };
#[repr(C)]
pub struct tr_session__AnnouncerUdpMediator {
    // INVARIANT: the session owns the tr_announcer_udp that owns this mediator; session outlives it.
    pub session_: *mut tr_session,
}
impl tr_announcer_udp__Mediator for tr_session__AnnouncerUdpMediator {
    fn sendto(&mut self, buf: &[u8], addr: &libc::sockaddr_storage) {
        tr_session__AnnouncerUdpMediator::sendto(self, buf, addr)
    }
    fn announce_ip(&self) -> Option<tr_address> {
        tr_session__AnnouncerUdpMediator::announce_ip(self)
    }
    // BUG-24 (ANNOUNCER-B10): the session mediator's lookup is the default free function and uses no mediator state
    fn dns_resolver(&self) -> Option<tr_announcer_udp__Resolver> {
        Some(std::sync::Arc::new(crate::announcer_udp::tr_announcer_udp__Mediator__dns_lookup))
    }
}
//|
//|     class DhtMediator : public tr_dht::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit DhtMediator(tr_session& session) noexcept
//|             : session_{ session }
//|         {
impl tr_session__DhtMediator {
    // INVARIANT: this is the live session creating dht_ on the session thread; the mediator is handed to tr_dht::create and not kept elsewhere.
    pub fn new(session: *mut tr_session) -> Self {
        let mut this = Self { base: tr_dht__Mediator::new(), session_: session };
//|         }
        this
    }
}
//|
//|         ~DhtMediator() noexcept override = default;
// [no-equivalent: destructor is implicit]
//|
//|         [[nodiscard]] std::vector<tr_torrent_id_t> torrents_allowing_dht() const override;
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] tr_sha1_digest_t torrent_info_hash(tr_torrent_id_t id) const override;
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] std::string_view config_dir() const override
//|         {
impl tr_session__DhtMediator {
    pub fn config_dir(&self) -> &[u8] {
//|             return session_.config_dir_;
        // SAFETY: session_ is live (as upstream)
        unsafe { &(*self.session_).config_dir_ }
//|         }
    }
}
//|
//|         [[nodiscard]] bool may_write_config_dir() const override
//|         {
impl tr_session__DhtMediator {
    pub fn may_write_config_dir(&self) -> bool {
//|             return session_.mayWriteConfigDir();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).mayWriteConfigDir() }
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
//|         {
impl tr_session__DhtMediator {
    pub fn timer_maker(&self) -> &dyn TimerMaker {
//|             return session_.timerMaker();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).timerMaker() }
//|         }
    }
}
//|
//|         void add_pex(tr_sha1_digest_t const& info_hash, tr_pex const* pex, size_t n_pex) override;
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_session& session_;
// [no-equivalent: field; see struct tr_session__DhtMediator below]
//|     };
#[repr(C)]
pub struct tr_session__DhtMediator {
    pub base: tr_dht__Mediator,
    // INVARIANT: session owns dht_ which owns this mediator (freed in tr_dht_impl::drop); session outlives it.
    pub session_: *mut tr_session,
}
impl tr_dht__Mediator__virtual for tr_session__DhtMediator {
    fn base(&self) -> &tr_dht__Mediator {
        &self.base
    }
    fn base_mut(&mut self) -> &mut tr_dht__Mediator {
        &mut self.base
    }
    fn torrents_allowing_dht(&self) -> Vec<tr_torrent_id_t> {
        tr_session__DhtMediator::torrents_allowing_dht(self)
    }
    fn torrent_info_hash(&self, id: tr_torrent_id_t) -> tr_sha1_digest_t {
        tr_session__DhtMediator::torrent_info_hash(self, id)
    }
    fn config_dir(&self) -> &[u8] {
        tr_session__DhtMediator::config_dir(self)
    }
    fn may_write_config_dir(&self) -> bool {
        tr_session__DhtMediator::may_write_config_dir(self)
    }
    fn timer_maker(&self) -> &dyn TimerMaker {
        tr_session__DhtMediator::timer_maker(self)
    }
    fn add_pex(&mut self, info_hash: &tr_sha1_digest_t, pex: &[tr_pex]) {
        tr_session__DhtMediator::add_pex(self, info_hash, pex)
    }
}
//|
//|     class PortForwardingMediator final : public tr_port_forwarding::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit PortForwardingMediator(tr_session& session) noexcept
//|             : session_{ session }
//|         {
impl tr_session__PortForwardingMediator {
    // INVARIANT: this is the live session being built; the mediator is moved into port_forwarding_.
    pub fn new(session: *mut tr_session) -> Self {
        let mut this = Self { session_: session };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] tr_address incoming_peer_address() const override
//|         {
impl tr_session__PortForwardingMediator {
    pub fn incoming_peer_address(&self) -> tr_address {
//|             return session_.bind_address(TR_AF_INET);
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).bind_address(TR_AF_INET) }
//|         }
    }
}
//|
//|         [[nodiscard]] tr_port advertised_peer_port() const override
//|         {
impl tr_session__PortForwardingMediator {
    pub fn advertised_peer_port(&self) -> tr_port {
//|             return session_.advertisedPeerPort();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).advertisedPeerPort() }
//|         }
    }
}
//|
//|         [[nodiscard]] tr_port local_peer_port() const override
//|         {
impl tr_session__PortForwardingMediator {
    pub fn local_peer_port(&self) -> tr_port {
//|             return session_.localPeerPort();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).localPeerPort() }
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
//|         {
impl tr_session__PortForwardingMediator {
    pub fn timer_maker(&self) -> &dyn TimerMaker {
//|             return session_.timerMaker();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).timerMaker() }
//|         }
    }
}
//|
//|         void on_port_forwarded(tr_port public_port) override
//|         {
impl tr_session__PortForwardingMediator {
    pub fn on_port_forwarded(&mut self, public_port: tr_port) {
//|             if (session_.advertised_peer_port_ != public_port)
//|             {
        // SAFETY: session_ is live (as upstream)
        if unsafe { (*self.session_).advertised_peer_port_ } != public_port {
//|                 session_.advertised_peer_port_ = public_port;
            // SAFETY: session_ is live (as upstream)
            unsafe { (*self.session_).advertised_peer_port_ = public_port };
//|                 session_.onAdvertisedPeerPortChanged();
            // SAFETY: session_ is live (as upstream); raw receiver, no `&mut tr_session` is formed or held; this mediator path is the re-entry path into the session from the port-forwarding timer (D-115(a1), Miri list)
            unsafe { tr_session::onAdvertisedPeerPortChanged(self.session_) };
//|             }
        }
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_session& session_;
// [no-equivalent: field; see struct tr_session__PortForwardingMediator below]
//|     };
#[repr(C)]
pub struct tr_session__PortForwardingMediator {
    // INVARIANT: session owns port_forwarding_ which owns this mediator; session outlives it.
    pub session_: *mut tr_session,
}
impl tr_port_forwarding__Mediator for tr_session__PortForwardingMediator {
    fn advertised_peer_port(&self) -> tr_port {
        tr_session__PortForwardingMediator::advertised_peer_port(self)
    }
    fn local_peer_port(&self) -> tr_port {
        tr_session__PortForwardingMediator::local_peer_port(self)
    }
    fn incoming_peer_address(&self) -> tr_address {
        tr_session__PortForwardingMediator::incoming_peer_address(self)
    }
    fn timer_maker(&self) -> &dyn TimerMaker {
        tr_session__PortForwardingMediator::timer_maker(self)
    }
    fn on_port_forwarded(&mut self, advertised_port: tr_port) {
        tr_session__PortForwardingMediator::on_port_forwarded(self, advertised_port)
    }
}
//|
//|     class QueueMediator final : public tr_torrent_queue::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit QueueMediator(tr_session& session) noexcept
//|             : session_{ session }
//|         {
// [deviation: session.615] RW-19c S2: upstream builds one QueueMediator holding `tr_session&` (session.h:1415); here the mediator is built per call from the two session fields it reads (`config_dir_`, `torrents_`, both disjoint from `torrent_queue_`), so there is no stored session pointer and no session field
impl<'a> tr_session__QueueMediator<'a> {
    pub fn new(config_dir: &'a [u8], torrents: &'a tr_torrents) -> Self {
        let this = Self { config_dir_: config_dir, torrents_: torrents };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] std::string config_dir() const override
//|         {
impl tr_session__QueueMediator<'_> {
    pub fn config_dir(&self) -> Vec<u8> {
//|             return session_.configDir();
        self.config_dir_.to_vec()
//|         }
    }
}
//|
//|         [[nodiscard]] std::string store_filename(tr_torrent_id_t id) const override;
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_session& session_;
// [no-equivalent: field; see struct tr_session__QueueMediator below]
//|     };
#[repr(C)]
pub struct tr_session__QueueMediator<'a> {
    pub config_dir_: &'a [u8],
    pub torrents_: &'a tr_torrents,
}
impl tr_torrent_queue__Mediator for tr_session__QueueMediator<'_> {
    fn config_dir(&self) -> Vec<u8> {
        tr_session__QueueMediator::config_dir(self)
    }
    fn store_filename(&self, id: tr_torrent_id_t) -> Vec<u8> {
        tr_session__QueueMediator::store_filename(self, id)
    }
}
//|
//|     class WebMediator final : public tr_web::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit WebMediator(tr_session* session) noexcept
//|             : session_{ session }
//|         {
impl tr_session__WebMediator {
    // INVARIANT: this is the live session; the Send copy is owned by tr_web, the field copy by the session.
    pub fn new(session: *mut tr_session) -> Self {
        let mut this = Self { session_: session };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] std::optional<std::string> cookieFile() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] std::optional<std::string> bind_address_V4() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] std::optional<std::string> bind_address_V6() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] std::optional<std::string_view> userAgent() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] size_t clamp(int torrent_id, size_t byte_count) const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] std::optional<std::string> proxyUrl() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] time_t now() const override;
// [no-equivalent: declaration; definition in source section]
//|         // runs the tr_web::fetch response callback in the libtransmission thread
//|         void run(tr_web::FetchDoneFunc&& func, tr_web::FetchResponse&& response) const override;
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_session* const session_;
// [no-equivalent: field; see struct tr_session__WebMediator below]
//|     };
#[repr(C)]
pub struct tr_session__WebMediator {
    // INVARIANT: points at the session that owns web_ (or the web_mediator_ field); the curl thread is joined in closeImplPart2 (web_.take()) before the session is freed, and the Send/Sync impls rely on that.
    pub session_: *mut tr_session,
}
impl tr_web__Mediator for tr_session__WebMediator {
    fn cookieFile(&self) -> Option<Vec<u8>> {
        tr_session__WebMediator::cookieFile(self)
    }
    fn bind_address_V4(&self) -> Option<Vec<u8>> {
        tr_session__WebMediator::bind_address_V4(self)
    }
    fn bind_address_V6(&self) -> Option<Vec<u8>> {
        tr_session__WebMediator::bind_address_V6(self)
    }
    fn userAgent(&self) -> Option<&[u8]> {
        tr_session__WebMediator::userAgent(self)
    }
    fn clamp(&self, bandwidth_tag: i32, byte_count: usize) -> usize {
        tr_session__WebMediator::clamp(self, bandwidth_tag, byte_count)
    }
    fn proxyUrl(&self) -> Option<Vec<u8>> {
        tr_session__WebMediator::proxyUrl(self)
    }
    fn now(&self) -> i64 {
        tr_session__WebMediator::now(self)
    }
    fn run(&self, func: tr_web__FetchDoneFunc, response: tr_web__FetchResponse) {
        tr_session__WebMediator::run(self, func, response)
    }
}
// [deviation: session.620] RW-19c S4 (A106): the value `tr_web` owns and shares with its curl thread (upstream passes the field
// web_mediator_ by reference, session.h:1459-1460); built only in the session constructor, with the same session pointer as the field.
struct tr_session__WebMediatorSend(tr_session__WebMediator);
// SAFETY: the wrapper holds only the session address. It is built only in the session constructor and moved into the session's
// tr_web, which drops it on the thread that drops web_ after joining the curl thread (Drop for tr_web). On the close path that is
// the session thread in closeImplPart2's `web_.take()` drop, before any member drop (session.621). No other path drops the session:
// tr_sessionClose is the only free (a session dropped without a close does not exist; the field order, web_ before torrents_,
// session_mutex_ and session_thread_, would give the same join-before-drop). The curl thread calls only now (no session access), clamp (takes the session lock through the registry, then reads only the torrents_
// table by field place; the table's writers hold the same lock) and run (posts through SessionLoops by address, no session memory).
// cookieFile and userAgent run in tr_web::create on the constructing thread; proxyUrl and bind_address_* run in tr_web::fetch on the
// fetching thread (the session thread, by tr_sessionFetch's contract; web.611). The curl thread reads no session byte outside the
// lock (this owned mediator holds only the address). While the curl thread can call clamp, no thread holds a `&mut tr_session`
// over the whole session without the session lock (RW-19d): the session thread's unlocked paths borrow the session shared or by
// field place only (tr_netAccept and tr_net_open_peer_socket, restart_timer, update_bandwidth, verify_remove, on_queue_timer,
// on_save_timer, closeImplPart2); getBandwidthGroup uses field places only (bandwidth_groups_, top_bandwidth_), under the lock. A
// whole-session `&mut` is formed only under the session lock (the RPC handlers, setSettings, initImpl,
// tr_sessionSetIncompleteDirEnabled and tr_blocklistSetEnabled; tr_torrent::init forms none: it uses field places under the lock and
// shared retags); during init (initImpl_head, bandwidthGroupRead, both in the init closure on the session thread), before any
// torrent or fetch exists, so the curl thread is idle; or by a caller of a C-API function that takes `&mut tr_session`, which makes
// the exclusivity claim itself (in this repository's production code every such caller holds the lock). So clamp's locked
// field-place read of torrents_ overlaps only shared or disjoint borrows. Construction and destruction are separate windows: the
// constructor returns its `Box::into_raw` pointer with no Box round trip (BUG-101, session.619); on the close path the curl
// thread is joined in closeImplPart2's `web_.take()` drop before the close promise (BUG-102, session.621), and tr_sessionClose
// then drops the members field by field with no whole-session Box or `&mut` (BUG-100, session.618).
unsafe impl Send for tr_session__WebMediatorSend {}
// SAFETY: as above: `now` and `run` touch no session memory, and `clamp` reads under the session lock only what no unlocked
// borrow covers exclusively (RW-19d).
unsafe impl Sync for tr_session__WebMediatorSend {}
impl tr_web__Mediator for tr_session__WebMediatorSend {
    fn cookieFile(&self) -> Option<Vec<u8>> {
        self.0.cookieFile()
    }
    fn bind_address_V4(&self) -> Option<Vec<u8>> {
        self.0.bind_address_V4()
    }
    fn bind_address_V6(&self) -> Option<Vec<u8>> {
        self.0.bind_address_V6()
    }
    fn userAgent(&self) -> Option<&[u8]> {
        self.0.userAgent()
    }
    fn clamp(&self, bandwidth_tag: i32, byte_count: usize) -> usize {
        self.0.clamp(bandwidth_tag, byte_count)
    }
    fn proxyUrl(&self) -> Option<Vec<u8>> {
        self.0.proxyUrl()
    }
    fn now(&self) -> i64 {
        self.0.now()
    }
    fn run(&self, func: tr_web__FetchDoneFunc, response: tr_web__FetchResponse) {
        self.0.run(func, response)
    }
}
//|
//|     class LpdMediator final : public tr_lpd::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit LpdMediator(tr_session& session) noexcept
//|             : session_{ session }
//|         {
impl tr_session__LpdMediator {
    // INVARIANT: this is the live session creating lpd_ on the session thread; the box is moved into tr_lpd::create.
    pub fn new(session: *mut tr_session) -> Self {
        let mut this = Self { session_: session };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] tr_address bind_address(tr_address_type type) const override
//|         {
impl tr_session__LpdMediator {
    pub fn bind_address(&self, r#type: tr_address_type) -> tr_address {
//|             return session_.bind_address(type);
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).bind_address(r#type) }
//|         }
    }
}
//|
//|         [[nodiscard]] tr_port port() const override
//|         {
impl tr_session__LpdMediator {
    pub fn port(&self) -> tr_port {
//|             return session_.advertisedPeerPort();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).advertisedPeerPort() }
//|         }
    }
}
//|
//|         [[nodiscard]] bool allowsLPD() const override
//|         {
impl tr_session__LpdMediator {
    pub fn allowsLPD(&self) -> bool {
//|             return session_.allowsLPD();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).allowsLPD() }
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::TimerMaker& timerMaker() override
//|         {
impl tr_session__LpdMediator {
    pub fn timerMaker(&self) -> &dyn TimerMaker {
//|             return session_.timerMaker();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).timerMaker() }
//|         }
    }
}
//|
//|         [[nodiscard]] std::vector<TorrentInfo> torrents() const override;
// [no-equivalent: declaration; definition in source section]
//|
//|         bool onPeerFound(std::string_view info_hash_str, tr_address address, tr_port port) override;
// [no-equivalent: declaration; definition in source section]
//|
//|         void setNextAnnounceTime(std::string_view info_hash_str, time_t announce_after) override;
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_session& session_;
// [no-equivalent: field; see struct tr_session__LpdMediator below]
//|     };
#[repr(C)]
pub struct tr_session__LpdMediator {
    // INVARIANT: session owns lpd_ which owns this mediator; session outlives it.
    pub session_: *mut tr_session,
}
impl tr_lpd__Mediator for tr_session__LpdMediator {
    fn bind_address(&self, r#type: tr_address_type) -> tr_address {
        tr_session__LpdMediator::bind_address(self, r#type)
    }
    fn port(&self) -> tr_port {
        tr_session__LpdMediator::port(self)
    }
    fn allowsLPD(&self) -> bool {
        tr_session__LpdMediator::allowsLPD(self)
    }
    fn timerMaker(&self) -> &dyn TimerMaker {
        tr_session__LpdMediator::timerMaker(self)
    }
    fn torrents(&self) -> Vec<tr_lpd__Mediator__TorrentInfo> {
        tr_session__LpdMediator::torrents(self)
    }
    fn onPeerFound(&mut self, info_hash_str: &[u8], address: tr_address, port: tr_port) -> bool {
        tr_session__LpdMediator::onPeerFound(self, info_hash_str, address, port)
    }
    fn setNextAnnounceTime(&mut self, info_hash_str: &[u8], announce_after: i64) {
        tr_session__LpdMediator::setNextAnnounceTime(self, info_hash_str, announce_after)
    }
}
//|
//|     class IPCacheMediator final : public tr_ip_cache::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit IPCacheMediator(tr_session& session) noexcept
//|             : session_{ session }
//|         {
impl tr_session__IPCacheMediator {
    // INVARIANT: this is the live session being built; ownership moves into tr_ip_cache::create.
    pub fn new(session: *mut tr_session) -> Self {
        let mut this = Self { session_: session };
//|         }
        this
    }
}
//|
//|         void fetch(tr_web::FetchOptions&& options) override
//|         {
impl tr_session__IPCacheMediator {
    pub fn fetch(&self, options: tr_web__FetchOptions) {
//|             session_.fetch(std::move(options));
        // SAFETY: session_ is live (as upstream); raw receiver, no `&mut tr_session` is formed (D-115(a1)); re-entry path: web_ fetch only
        unsafe { tr_session::fetch(self.session_, options) };
//|         }
    }
}
//|
//|         [[nodiscard]] std::string_view settings_bind_addr(tr_address_type type) override
//|         {
impl tr_session__IPCacheMediator {
    pub fn settings_bind_addr(&self, r#type: tr_address_type) -> &[u8] {
//|             switch (type)
//|             {
        match r#type {
//|             case TR_AF_INET:
            TR_AF_INET => {
//|                 return session_.settings_.bind_address_ipv4;
                // SAFETY: session_ is live (as upstream)
                return unsafe { &(*self.session_).settings_.bind_address_ipv4 };
            }
//|             case TR_AF_INET6:
            TR_AF_INET6 => {
//|                 return session_.settings_.bind_address_ipv6;
                // SAFETY: session_ is live (as upstream)
                return unsafe { &(*self.session_).settings_.bind_address_ipv6 };
            }
//|             default:
            _ => {
//|                 TR_ASSERT_MSG(false, "Invalid type");
                TR_ASSERT_MSG!(false, b"Invalid type");
//|                 return {};
                return &[];
            }
//|             }
        }
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
//|         {
impl tr_session__IPCacheMediator {
    pub fn timer_maker(&self) -> &dyn TimerMaker {
//|             return session_.timerMaker();
        // SAFETY: session_ is live (as upstream)
        unsafe { (*self.session_).timerMaker() }
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_session& session_;
// [no-equivalent: field; see struct tr_session__IPCacheMediator below]
//|     };
#[repr(C)]
pub struct tr_session__IPCacheMediator {
    // INVARIANT: session owns ip_cache_ which owns this mediator; ip_cache_ is dropped on the session thread (closeImplPart2) before the session is freed.
    pub session_: *mut tr_session,
}
impl tr_ip_cache__Mediator for tr_session__IPCacheMediator {
    fn fetch(&self, options: tr_web__FetchOptions) {
        tr_session__IPCacheMediator::fetch(self, options)
    }
    fn settings_bind_addr(&self, r#type: tr_address_type) -> &[u8] {
        tr_session__IPCacheMediator::settings_bind_addr(self, r#type)
    }
    fn timer_maker(&self) -> &dyn TimerMaker {
        tr_session__IPCacheMediator::timer_maker(self)
    }
}
//|
//|     // UDP connectivity used for the DHT and µTP
//|     class tr_udp_core
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         tr_udp_core(tr_session& session, tr_port udp_port);
// [no-equivalent: declaration; definition in source section]
//|         ~tr_udp_core();
// [no-equivalent: declaration; definition in source section]
//|
//|         tr_udp_core(tr_udp_core const&) = delete;
// [no-equivalent: deleted special member]
//|         tr_udp_core(tr_udp_core&&) = delete;
// [no-equivalent: deleted special member]
//|         tr_udp_core& operator=(tr_udp_core const&) = delete;
// [no-equivalent: deleted special member]
//|         tr_udp_core& operator=(tr_udp_core&&) = delete;
// [no-equivalent: deleted special member]
//|
//|         void sendto(void const* buf, size_t buflen, struct sockaddr const* to, socklen_t tolen) const;
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] constexpr auto socket4() const noexcept
//|         {
impl tr_session__tr_udp_core {
    pub fn socket4(&self) -> tr_socket_t {
//|             return udp4_socket_;
        return self.udp4_socket_;
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto socket6() const noexcept
//|         {
impl tr_session__tr_udp_core {
    pub fn socket6(&self) -> tr_socket_t {
//|             return udp6_socket_;
        return self.udp6_socket_;
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_port const udp_port_;
// [no-equivalent: field; see struct tr_session__tr_udp_core below]
//|         tr_session& session_;
// [no-equivalent: field; see struct tr_session__tr_udp_core below]
//|         tr_socket_t udp4_socket_ = TR_BAD_SOCKET;
// [no-equivalent: field; see struct tr_session__tr_udp_core below]
//|         tr_socket_t udp6_socket_ = TR_BAD_SOCKET;
// [no-equivalent: field; see struct tr_session__tr_udp_core below]
//|         libtransmission::evhelpers::event_unique_ptr udp4_event_;
// [no-equivalent: field; see struct tr_session__tr_udp_core below]
//|         libtransmission::evhelpers::event_unique_ptr udp6_event_;
// [no-equivalent: field; see struct tr_session__tr_udp_core below]
//|     };
#[repr(C)]
pub struct tr_session__tr_udp_core {
    pub udp_port_: tr_port,
    // INVARIANT: session owns udp_core_ (field); this object never outlives the session.
    pub session_: *mut tr_session,
    pub udp4_socket_: tr_socket_t,
    pub udp6_socket_: tr_socket_t,
    pub udp4_event_: Option<crate::timer_ev::FdWatch>,
    pub udp6_event_: Option<crate::timer_ev::FdWatch>,
}
//|
//| public:
// [no-equivalent: access specifier]
//|     struct Settings final
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         Settings() = default;
impl tr_session__Settings {
    pub fn new() -> Self {
        let mut this = Self {
            announce_ip_enabled: false,
            blocklist_enabled: false,
            dht_enabled: true,
            download_queue_enabled: true,
            idle_seeding_limit_enabled: false,
            incomplete_dir_enabled: false,
            is_incomplete_file_naming_enabled: true,
            lpd_enabled: true,
            peer_port_random_on_start: false,
            pex_enabled: true,
            port_forwarding_enabled: true,
            queue_stalled_enabled: true,
            ratio_limit_enabled: false,
            script_torrent_added_enabled: false,
            script_torrent_done_enabled: false,
            script_torrent_done_seeding_enabled: false,
            seed_queue_enabled: false,
            sequential_download: false,
            should_delete_source_torrents: false,
            should_scrape_paused_torrents: true,
            should_start_added_torrents: true,
            speed_limit_down_enabled: false,
            speed_limit_up_enabled: false,
            tcp_enabled: true,
            torrent_complete_verify_enabled: false,
            utp_enabled: true,
            ratio_limit: 2.0,
            cache_size_mbytes: 4,
            download_queue_size: 5,
            idle_seeding_limit_minutes: 30,
            peer_limit_global: TrDefaultPeerLimitGlobal as usize,
            peer_limit_per_torrent: TrDefaultPeerLimitTorrent as usize,
            queue_stalled_minutes: 30,
            reqq: 2000,
            seed_queue_size: 10,
            speed_limit_down: 100,
            speed_limit_up: 100,
            upload_slots_per_torrent: 8,
            preferred_transports: vec![TR_PREFER_UTP, TR_PREFER_TCP],
            sleep_per_seconds_during_verify: milliseconds(100),
            proxy_url: None,
            announce_ip: Vec::new(),
            bind_address_ipv4: Vec::new(),
            bind_address_ipv6: Vec::new(),
            blocklist_url: b"http://www.example.com/blocklist".to_vec(),
            default_trackers_str: Vec::new(),
            download_dir: tr_getDefaultDownloadDir(),
            incomplete_dir: tr_getDefaultDownloadDir(),
            peer_congestion_algorithm: Vec::new(),
            script_torrent_added_filename: Vec::new(),
            script_torrent_done_filename: Vec::new(),
            script_torrent_done_seeding_filename: Vec::new(),
            encryption_mode: TR_ENCRYPTION_PREFERRED,
            log_level: TR_LOG_INFO,
            umask: 0o22,
            preallocation_mode: tr_open_files__Preallocation::Sparse,
            peer_port_random_high: tr_port::from_host(65535),
            peer_port_random_low: tr_port::from_host(49152),
            peer_port: tr_port::from_host(TrDefaultPeerPort as u16),
            peer_socket_diffserv: tr_diffserv_t::new__2(0x04),
            torrent_added_verify_mode: TR_VERIFY_ADDED_FAST,
        };
        this
    }
}
impl Default for tr_session__Settings {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|         explicit Settings(tr_variant const& src)
//|         {
impl tr_session__Settings {
    pub fn new__2(src: &tr_variant) -> Self {
        let mut this = Self::new();
//|             load(src);
            this.load(src);
//|         }
            this
    }
}
//|
//|         void fixup_from_preferred_transports();
// [no-equivalent: declaration; definition in source section]
//|         void fixup_to_preferred_transports();
// [no-equivalent: declaration; definition in source section]
//|
//|         void load(tr_variant const& src)
//|         {
impl tr_session__Settings {
    pub fn load(&mut self, src: &tr_variant) {
//|             libtransmission::serializer::load(*this, Fields, src);
        load(self, &tr_session__Settings::Fields, src);
//|
//|             if (auto const* map = src.get_if<tr_variant::Map>())
//|             {
        if let Some(map) = src.get_if__2::<tr_variant__Map>() {
//|                 if (map->contains(TR_KEY_preferred_transports))
//|                 {
            if map.contains(TR_KEY_preferred_transports) {
//|                     fixup_from_preferred_transports();
                self.fixup_from_preferred_transports();
//|                 }
            }
//|                 else
//|                 {
            else {
//|                     fixup_to_preferred_transports();
                self.fixup_to_preferred_transports();
//|                 }
            }
//|             }
        }
//|         }
    }
}
//|
//|         [[nodiscard]] tr_variant::Map save() const
//|         {
impl tr_session__Settings {
    pub fn save(&self) -> tr_variant__Map {
//|             return libtransmission::serializer::save(*this, Fields);
        return save(self, &tr_session__Settings::Fields);
//|         }
    }
}
//|
//|         // NB: When adding a field here, you must also add it to
//|         // `Fields` if you want it to be in session-settings.json
//|         bool announce_ip_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool blocklist_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool dht_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool download_queue_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool idle_seeding_limit_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool incomplete_dir_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool is_incomplete_file_naming_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool lpd_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool peer_port_random_on_start = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool pex_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool port_forwarding_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool queue_stalled_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool ratio_limit_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool script_torrent_added_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool script_torrent_done_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool script_torrent_done_seeding_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool seed_queue_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool sequential_download = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool should_delete_source_torrents = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool should_scrape_paused_torrents = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool should_start_added_torrents = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool speed_limit_down_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool speed_limit_up_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool tcp_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool torrent_complete_verify_enabled = false;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         bool utp_enabled = true;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         double ratio_limit = 2.0;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t cache_size_mbytes = 4U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t download_queue_size = 5U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t idle_seeding_limit_minutes = 30U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t peer_limit_global = TrDefaultPeerLimitGlobal;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t peer_limit_per_torrent = TrDefaultPeerLimitTorrent;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t queue_stalled_minutes = 30U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t reqq = 2000U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t seed_queue_size = 10U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t speed_limit_down = 100U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t speed_limit_up = 100U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         size_t upload_slots_per_torrent = 8U;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         small::max_size_vector<tr_preferred_transport, TR_NUM_PREFERRED_TRANSPORT> preferred_transports = {
//|             TR_PREFER_UTP,
//|             TR_PREFER_TCP,
//|         };
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::chrono::milliseconds sleep_per_seconds_during_verify = std::chrono::milliseconds{ 100 };
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::optional<std::string> proxy_url;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string announce_ip;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string bind_address_ipv4;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string bind_address_ipv6;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string blocklist_url = "http://www.example.com/blocklist";
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string default_trackers_str;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string download_dir = tr_getDefaultDownloadDir();
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string incomplete_dir = tr_getDefaultDownloadDir();
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string peer_congestion_algorithm;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string script_torrent_added_filename;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string script_torrent_done_filename;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         std::string script_torrent_done_seeding_filename;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_encryption_mode encryption_mode = TR_ENCRYPTION_PREFERRED;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_log_level log_level = TR_LOG_INFO;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_mode_t umask = 022;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_open_files::Preallocation preallocation_mode = tr_open_files::Preallocation::Sparse;
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_port peer_port_random_high = tr_port::from_host(65535);
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_port peer_port_random_low = tr_port::from_host(49152);
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_port peer_port = tr_port::from_host(TrDefaultPeerPort);
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_diffserv_t peer_socket_diffserv{ 0x04 };
// [no-equivalent: field; see struct tr_session__Settings below]
//|         tr_verify_added_mode torrent_added_verify_mode = TR_VERIFY_ADDED_FAST;
// [no-equivalent: field; see struct tr_session__Settings below]
//|
//|     private:
// [no-equivalent: access specifier]
//|         template<auto MemberPtr>
//|         using Field = libtransmission::serializer::Field<MemberPtr>;
pub type tr_session__Settings__Field<MemberPtr> = Field<MemberPtr>;
//|
//|         static constexpr auto Fields = std::tuple{
//|             Field<&Settings::announce_ip>{ TR_KEY_announce_ip },
//|             Field<&Settings::announce_ip_enabled>{ TR_KEY_announce_ip_enabled },
//|             Field<&Settings::bind_address_ipv4>{ TR_KEY_bind_address_ipv4 },
//|             Field<&Settings::bind_address_ipv6>{ TR_KEY_bind_address_ipv6 },
//|             Field<&Settings::blocklist_enabled>{ TR_KEY_blocklist_enabled },
//|             Field<&Settings::blocklist_url>{ TR_KEY_blocklist_url },
//|             Field<&Settings::cache_size_mbytes>{ TR_KEY_cache_size_mib },
//|             Field<&Settings::default_trackers_str>{ TR_KEY_default_trackers },
//|             Field<&Settings::dht_enabled>{ TR_KEY_dht_enabled },
//|             Field<&Settings::download_dir>{ TR_KEY_download_dir },
//|             Field<&Settings::download_queue_enabled>{ TR_KEY_download_queue_enabled },
//|             Field<&Settings::download_queue_size>{ TR_KEY_download_queue_size },
//|             Field<&Settings::encryption_mode>{ TR_KEY_encryption },
//|             Field<&Settings::idle_seeding_limit_minutes>{ TR_KEY_idle_seeding_limit },
//|             Field<&Settings::idle_seeding_limit_enabled>{ TR_KEY_idle_seeding_limit_enabled },
//|             Field<&Settings::incomplete_dir>{ TR_KEY_incomplete_dir },
//|             Field<&Settings::incomplete_dir_enabled>{ TR_KEY_incomplete_dir_enabled },
//|             Field<&Settings::lpd_enabled>{ TR_KEY_lpd_enabled },
//|             Field<&Settings::log_level>{ TR_KEY_message_level },
//|             Field<&Settings::peer_congestion_algorithm>{ TR_KEY_peer_congestion_algorithm },
//|             Field<&Settings::peer_limit_global>{ TR_KEY_peer_limit_global },
//|             Field<&Settings::peer_limit_per_torrent>{ TR_KEY_peer_limit_per_torrent },
//|             Field<&Settings::peer_port>{ TR_KEY_peer_port },
//|             Field<&Settings::peer_port_random_high>{ TR_KEY_peer_port_random_high },
//|             Field<&Settings::peer_port_random_low>{ TR_KEY_peer_port_random_low },
//|             Field<&Settings::peer_port_random_on_start>{ TR_KEY_peer_port_random_on_start },
//|             Field<&Settings::peer_socket_diffserv>{ TR_KEY_peer_socket_diffserv },
//|             Field<&Settings::pex_enabled>{ TR_KEY_pex_enabled },
//|             Field<&Settings::port_forwarding_enabled>{ TR_KEY_port_forwarding_enabled },
//|             Field<&Settings::preallocation_mode>{ TR_KEY_preallocation },
//|             Field<&Settings::preferred_transports>{ TR_KEY_preferred_transports },
//|             Field<&Settings::proxy_url>{ TR_KEY_proxy_url },
//|             Field<&Settings::queue_stalled_enabled>{ TR_KEY_queue_stalled_enabled },
//|             Field<&Settings::queue_stalled_minutes>{ TR_KEY_queue_stalled_minutes },
//|             Field<&Settings::ratio_limit>{ TR_KEY_ratio_limit },
//|             Field<&Settings::ratio_limit_enabled>{ TR_KEY_ratio_limit_enabled },
//|             Field<&Settings::is_incomplete_file_naming_enabled>{ TR_KEY_rename_partial_files },
//|             Field<&Settings::reqq>{ TR_KEY_reqq },
//|             Field<&Settings::should_scrape_paused_torrents>{ TR_KEY_scrape_paused_torrents_enabled },
//|             Field<&Settings::script_torrent_added_enabled>{ TR_KEY_script_torrent_added_enabled },
//|             Field<&Settings::script_torrent_added_filename>{ TR_KEY_script_torrent_added_filename },
//|             Field<&Settings::script_torrent_done_enabled>{ TR_KEY_script_torrent_done_enabled },
//|             Field<&Settings::script_torrent_done_filename>{ TR_KEY_script_torrent_done_filename },
//|             Field<&Settings::script_torrent_done_seeding_enabled>{ TR_KEY_script_torrent_done_seeding_enabled },
//|             Field<&Settings::script_torrent_done_seeding_filename>{ TR_KEY_script_torrent_done_seeding_filename },
//|             Field<&Settings::seed_queue_enabled>{ TR_KEY_seed_queue_enabled },
//|             Field<&Settings::seed_queue_size>{ TR_KEY_seed_queue_size },
//|             Field<&Settings::sequential_download>{ TR_KEY_sequential_download },
//|             Field<&Settings::sleep_per_seconds_during_verify>{ TR_KEY_sleep_per_seconds_during_verify },
//|             Field<&Settings::speed_limit_down>{ TR_KEY_speed_limit_down },
//|             Field<&Settings::speed_limit_down_enabled>{ TR_KEY_speed_limit_down_enabled },
//|             Field<&Settings::speed_limit_up>{ TR_KEY_speed_limit_up },
//|             Field<&Settings::speed_limit_up_enabled>{ TR_KEY_speed_limit_up_enabled },
//|             Field<&Settings::should_start_added_torrents>{ TR_KEY_start_added_torrents },
//|             Field<&Settings::tcp_enabled>{ TR_KEY_tcp_enabled },
//|             Field<&Settings::torrent_added_verify_mode>{ TR_KEY_torrent_added_verify_mode },
//|             Field<&Settings::torrent_complete_verify_enabled>{ TR_KEY_torrent_complete_verify_enabled },
//|             Field<&Settings::should_delete_source_torrents>{ TR_KEY_trash_original_torrent_files },
//|             Field<&Settings::umask>{ TR_KEY_umask },
//|             Field<&Settings::upload_slots_per_torrent>{ TR_KEY_upload_slots_per_torrent },
//|             Field<&Settings::utp_enabled>{ TR_KEY_utp_enabled },
//|         };
macro_rules! field_member_ptr {
    ($marker:ident, $owner:ty, $field:ident, $t:ty) => {
        struct $marker;
        impl Field__MemberPtr for $marker {
            type Owner = $owner;
            type T = $t;
            fn member(owner: &$owner) -> &$t { &owner.$field }
            fn member_mut(owner: &mut $owner) -> &mut $t { &mut owner.$field }
        }
    };
}
field_member_ptr!(tr_session__Settings__announce_ip, tr_session__Settings, announce_ip, Vec<u8>);
field_member_ptr!(tr_session__Settings__announce_ip_enabled, tr_session__Settings, announce_ip_enabled, bool);
field_member_ptr!(tr_session__Settings__bind_address_ipv4, tr_session__Settings, bind_address_ipv4, Vec<u8>);
field_member_ptr!(tr_session__Settings__bind_address_ipv6, tr_session__Settings, bind_address_ipv6, Vec<u8>);
field_member_ptr!(tr_session__Settings__blocklist_enabled, tr_session__Settings, blocklist_enabled, bool);
field_member_ptr!(tr_session__Settings__blocklist_url, tr_session__Settings, blocklist_url, Vec<u8>);
field_member_ptr!(tr_session__Settings__cache_size_mbytes, tr_session__Settings, cache_size_mbytes, usize);
field_member_ptr!(tr_session__Settings__default_trackers_str, tr_session__Settings, default_trackers_str, Vec<u8>);
field_member_ptr!(tr_session__Settings__dht_enabled, tr_session__Settings, dht_enabled, bool);
field_member_ptr!(tr_session__Settings__download_dir, tr_session__Settings, download_dir, Vec<u8>);
field_member_ptr!(tr_session__Settings__download_queue_enabled, tr_session__Settings, download_queue_enabled, bool);
field_member_ptr!(tr_session__Settings__download_queue_size, tr_session__Settings, download_queue_size, usize);
field_member_ptr!(tr_session__Settings__encryption_mode, tr_session__Settings, encryption_mode, tr_encryption_mode);
field_member_ptr!(tr_session__Settings__idle_seeding_limit_minutes, tr_session__Settings, idle_seeding_limit_minutes, usize);
field_member_ptr!(tr_session__Settings__idle_seeding_limit_enabled, tr_session__Settings, idle_seeding_limit_enabled, bool);
field_member_ptr!(tr_session__Settings__incomplete_dir, tr_session__Settings, incomplete_dir, Vec<u8>);
field_member_ptr!(tr_session__Settings__incomplete_dir_enabled, tr_session__Settings, incomplete_dir_enabled, bool);
field_member_ptr!(tr_session__Settings__lpd_enabled, tr_session__Settings, lpd_enabled, bool);
field_member_ptr!(tr_session__Settings__log_level, tr_session__Settings, log_level, tr_log_level);
field_member_ptr!(tr_session__Settings__peer_congestion_algorithm, tr_session__Settings, peer_congestion_algorithm, Vec<u8>);
field_member_ptr!(tr_session__Settings__peer_limit_global, tr_session__Settings, peer_limit_global, usize);
field_member_ptr!(tr_session__Settings__peer_limit_per_torrent, tr_session__Settings, peer_limit_per_torrent, usize);
field_member_ptr!(tr_session__Settings__peer_port, tr_session__Settings, peer_port, tr_port);
field_member_ptr!(tr_session__Settings__peer_port_random_high, tr_session__Settings, peer_port_random_high, tr_port);
field_member_ptr!(tr_session__Settings__peer_port_random_low, tr_session__Settings, peer_port_random_low, tr_port);
field_member_ptr!(tr_session__Settings__peer_port_random_on_start, tr_session__Settings, peer_port_random_on_start, bool);
field_member_ptr!(tr_session__Settings__peer_socket_diffserv, tr_session__Settings, peer_socket_diffserv, tr_diffserv_t);
field_member_ptr!(tr_session__Settings__pex_enabled, tr_session__Settings, pex_enabled, bool);
field_member_ptr!(tr_session__Settings__port_forwarding_enabled, tr_session__Settings, port_forwarding_enabled, bool);
field_member_ptr!(tr_session__Settings__preallocation_mode, tr_session__Settings, preallocation_mode, tr_open_files__Preallocation);
field_member_ptr!(tr_session__Settings__preferred_transports, tr_session__Settings, preferred_transports, Vec<tr_preferred_transport>);
field_member_ptr!(tr_session__Settings__proxy_url, tr_session__Settings, proxy_url, Option<Vec<u8>>);
field_member_ptr!(tr_session__Settings__queue_stalled_enabled, tr_session__Settings, queue_stalled_enabled, bool);
field_member_ptr!(tr_session__Settings__queue_stalled_minutes, tr_session__Settings, queue_stalled_minutes, usize);
field_member_ptr!(tr_session__Settings__ratio_limit, tr_session__Settings, ratio_limit, f64);
field_member_ptr!(tr_session__Settings__ratio_limit_enabled, tr_session__Settings, ratio_limit_enabled, bool);
field_member_ptr!(tr_session__Settings__is_incomplete_file_naming_enabled, tr_session__Settings, is_incomplete_file_naming_enabled, bool);
field_member_ptr!(tr_session__Settings__reqq, tr_session__Settings, reqq, usize);
field_member_ptr!(tr_session__Settings__should_scrape_paused_torrents, tr_session__Settings, should_scrape_paused_torrents, bool);
field_member_ptr!(tr_session__Settings__script_torrent_added_enabled, tr_session__Settings, script_torrent_added_enabled, bool);
field_member_ptr!(tr_session__Settings__script_torrent_added_filename, tr_session__Settings, script_torrent_added_filename, Vec<u8>);
field_member_ptr!(tr_session__Settings__script_torrent_done_enabled, tr_session__Settings, script_torrent_done_enabled, bool);
field_member_ptr!(tr_session__Settings__script_torrent_done_filename, tr_session__Settings, script_torrent_done_filename, Vec<u8>);
field_member_ptr!(tr_session__Settings__script_torrent_done_seeding_enabled, tr_session__Settings, script_torrent_done_seeding_enabled, bool);
field_member_ptr!(tr_session__Settings__script_torrent_done_seeding_filename, tr_session__Settings, script_torrent_done_seeding_filename, Vec<u8>);
field_member_ptr!(tr_session__Settings__seed_queue_enabled, tr_session__Settings, seed_queue_enabled, bool);
field_member_ptr!(tr_session__Settings__seed_queue_size, tr_session__Settings, seed_queue_size, usize);
field_member_ptr!(tr_session__Settings__sequential_download, tr_session__Settings, sequential_download, bool);
field_member_ptr!(tr_session__Settings__sleep_per_seconds_during_verify, tr_session__Settings, sleep_per_seconds_during_verify, milliseconds);
field_member_ptr!(tr_session__Settings__speed_limit_down, tr_session__Settings, speed_limit_down, usize);
field_member_ptr!(tr_session__Settings__speed_limit_down_enabled, tr_session__Settings, speed_limit_down_enabled, bool);
field_member_ptr!(tr_session__Settings__speed_limit_up, tr_session__Settings, speed_limit_up, usize);
field_member_ptr!(tr_session__Settings__speed_limit_up_enabled, tr_session__Settings, speed_limit_up_enabled, bool);
field_member_ptr!(tr_session__Settings__should_start_added_torrents, tr_session__Settings, should_start_added_torrents, bool);
field_member_ptr!(tr_session__Settings__tcp_enabled, tr_session__Settings, tcp_enabled, bool);
field_member_ptr!(tr_session__Settings__torrent_added_verify_mode, tr_session__Settings, torrent_added_verify_mode, tr_verify_added_mode);
field_member_ptr!(tr_session__Settings__torrent_complete_verify_enabled, tr_session__Settings, torrent_complete_verify_enabled, bool);
field_member_ptr!(tr_session__Settings__should_delete_source_torrents, tr_session__Settings, should_delete_source_torrents, bool);
field_member_ptr!(tr_session__Settings__umask, tr_session__Settings, umask, tr_mode_t);
field_member_ptr!(tr_session__Settings__upload_slots_per_torrent, tr_session__Settings, upload_slots_per_torrent, usize);
field_member_ptr!(tr_session__Settings__utp_enabled, tr_session__Settings, utp_enabled, bool);
// [deviation: session.054]
impl tr_session__Settings {
    const Fields: (
        Field<tr_session__Settings__announce_ip>,
        Field<tr_session__Settings__announce_ip_enabled>,
        Field<tr_session__Settings__bind_address_ipv4>,
        Field<tr_session__Settings__bind_address_ipv6>,
        Field<tr_session__Settings__blocklist_enabled>,
        Field<tr_session__Settings__blocklist_url>,
        Field<tr_session__Settings__cache_size_mbytes>,
        Field<tr_session__Settings__default_trackers_str>,
        Field<tr_session__Settings__dht_enabled>,
        Field<tr_session__Settings__download_dir>,
        Field<tr_session__Settings__download_queue_enabled>,
        Field<tr_session__Settings__download_queue_size>,
        Field<tr_session__Settings__encryption_mode>,
        Field<tr_session__Settings__idle_seeding_limit_minutes>,
        Field<tr_session__Settings__idle_seeding_limit_enabled>,
        Field<tr_session__Settings__incomplete_dir>,
        Field<tr_session__Settings__incomplete_dir_enabled>,
        Field<tr_session__Settings__lpd_enabled>,
        Field<tr_session__Settings__log_level>,
        Field<tr_session__Settings__peer_congestion_algorithm>,
        Field<tr_session__Settings__peer_limit_global>,
        Field<tr_session__Settings__peer_limit_per_torrent>,
        Field<tr_session__Settings__peer_port>,
        Field<tr_session__Settings__peer_port_random_high>,
        Field<tr_session__Settings__peer_port_random_low>,
        Field<tr_session__Settings__peer_port_random_on_start>,
        Field<tr_session__Settings__peer_socket_diffserv>,
        Field<tr_session__Settings__pex_enabled>,
        Field<tr_session__Settings__port_forwarding_enabled>,
        Field<tr_session__Settings__preallocation_mode>,
        Field<tr_session__Settings__preferred_transports>,
        Field<tr_session__Settings__proxy_url>,
        Field<tr_session__Settings__queue_stalled_enabled>,
        Field<tr_session__Settings__queue_stalled_minutes>,
        Field<tr_session__Settings__ratio_limit>,
        Field<tr_session__Settings__ratio_limit_enabled>,
        Field<tr_session__Settings__is_incomplete_file_naming_enabled>,
        Field<tr_session__Settings__reqq>,
        Field<tr_session__Settings__should_scrape_paused_torrents>,
        Field<tr_session__Settings__script_torrent_added_enabled>,
        Field<tr_session__Settings__script_torrent_added_filename>,
        Field<tr_session__Settings__script_torrent_done_enabled>,
        Field<tr_session__Settings__script_torrent_done_filename>,
        Field<tr_session__Settings__script_torrent_done_seeding_enabled>,
        Field<tr_session__Settings__script_torrent_done_seeding_filename>,
        Field<tr_session__Settings__seed_queue_enabled>,
        Field<tr_session__Settings__seed_queue_size>,
        Field<tr_session__Settings__sequential_download>,
        Field<tr_session__Settings__sleep_per_seconds_during_verify>,
        Field<tr_session__Settings__speed_limit_down>,
        Field<tr_session__Settings__speed_limit_down_enabled>,
        Field<tr_session__Settings__speed_limit_up>,
        Field<tr_session__Settings__speed_limit_up_enabled>,
        Field<tr_session__Settings__should_start_added_torrents>,
        Field<tr_session__Settings__tcp_enabled>,
        Field<tr_session__Settings__torrent_added_verify_mode>,
        Field<tr_session__Settings__torrent_complete_verify_enabled>,
        Field<tr_session__Settings__should_delete_source_torrents>,
        Field<tr_session__Settings__umask>,
        Field<tr_session__Settings__upload_slots_per_torrent>,
        Field<tr_session__Settings__utp_enabled>,
    ) = (
        Field { key: TR_KEY_announce_ip, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_announce_ip_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_bind_address_ipv4, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_bind_address_ipv6, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_blocklist_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_blocklist_url, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_cache_size_mib, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_default_trackers, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_dht_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_download_dir, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_download_queue_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_download_queue_size, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_encryption, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_idle_seeding_limit, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_idle_seeding_limit_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_incomplete_dir, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_incomplete_dir_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_lpd_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_message_level, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_peer_congestion_algorithm, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_peer_limit_global, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_peer_limit_per_torrent, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_peer_port, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_peer_port_random_high, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_peer_port_random_low, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_peer_port_random_on_start, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_peer_socket_diffserv, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_pex_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_port_forwarding_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_preallocation, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_preferred_transports, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_proxy_url, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_queue_stalled_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_queue_stalled_minutes, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_ratio_limit, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_ratio_limit_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rename_partial_files, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_reqq, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_scrape_paused_torrents_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_script_torrent_added_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_script_torrent_added_filename, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_script_torrent_done_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_script_torrent_done_filename, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_script_torrent_done_seeding_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_script_torrent_done_seeding_filename, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_seed_queue_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_seed_queue_size, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_sequential_download, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_sleep_per_seconds_during_verify, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_speed_limit_down, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_speed_limit_down_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_speed_limit_up, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_speed_limit_up_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_start_added_torrents, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_tcp_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_torrent_added_verify_mode, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_torrent_complete_verify_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_trash_original_torrent_files, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_umask, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_upload_slots_per_torrent, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_utp_enabled, _phantom: std::marker::PhantomData },
    );
}
//|     };
#[repr(C)]
#[derive(Clone)]
pub struct tr_session__Settings {
    pub announce_ip_enabled: bool,
    pub blocklist_enabled: bool,
    pub dht_enabled: bool,
    pub download_queue_enabled: bool,
    pub idle_seeding_limit_enabled: bool,
    pub incomplete_dir_enabled: bool,
    pub is_incomplete_file_naming_enabled: bool,
    pub lpd_enabled: bool,
    pub peer_port_random_on_start: bool,
    pub pex_enabled: bool,
    pub port_forwarding_enabled: bool,
    pub queue_stalled_enabled: bool,
    pub ratio_limit_enabled: bool,
    pub script_torrent_added_enabled: bool,
    pub script_torrent_done_enabled: bool,
    pub script_torrent_done_seeding_enabled: bool,
    pub seed_queue_enabled: bool,
    pub sequential_download: bool,
    pub should_delete_source_torrents: bool,
    pub should_scrape_paused_torrents: bool,
    pub should_start_added_torrents: bool,
    pub speed_limit_down_enabled: bool,
    pub speed_limit_up_enabled: bool,
    pub tcp_enabled: bool,
    pub torrent_complete_verify_enabled: bool,
    pub utp_enabled: bool,
    pub ratio_limit: f64,
    pub cache_size_mbytes: usize,
    pub download_queue_size: usize,
    pub idle_seeding_limit_minutes: usize,
    pub peer_limit_global: usize,
    pub peer_limit_per_torrent: usize,
    pub queue_stalled_minutes: usize,
    pub reqq: usize,
    pub seed_queue_size: usize,
    pub speed_limit_down: usize,
    pub speed_limit_up: usize,
    pub upload_slots_per_torrent: usize,
    // [deviation: session.050]
    pub preferred_transports: Vec<tr_preferred_transport>,
    pub sleep_per_seconds_during_verify: milliseconds,
    pub proxy_url: Option<Vec<u8>>,
    pub announce_ip: Vec<u8>,
    pub bind_address_ipv4: Vec<u8>,
    pub bind_address_ipv6: Vec<u8>,
    pub blocklist_url: Vec<u8>,
    pub default_trackers_str: Vec<u8>,
    pub download_dir: Vec<u8>,
    pub incomplete_dir: Vec<u8>,
    pub peer_congestion_algorithm: Vec<u8>,
    pub script_torrent_added_filename: Vec<u8>,
    pub script_torrent_done_filename: Vec<u8>,
    pub script_torrent_done_seeding_filename: Vec<u8>,
    pub encryption_mode: tr_encryption_mode,
    pub log_level: tr_log_level,
    pub umask: tr_mode_t,
    pub preallocation_mode: tr_open_files__Preallocation,
    pub peer_port_random_high: tr_port,
    pub peer_port_random_low: tr_port,
    pub peer_port: tr_port,
    pub peer_socket_diffserv: tr_diffserv_t,
    pub torrent_added_verify_mode: tr_verify_added_mode,
}
//|
//|     explicit tr_session(std::string_view config_dir, tr_variant const& settings_dict);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::string_view sessionId() const noexcept
//|     {
impl tr_session {
    // [deviation: session_id.008] by value, see tr_session_id::sv
    pub fn sessionId(&self) -> [u8; 48] {
//|         return session_id_.sv();
        self.session_id_.sv()
//|     }
    }
}
//|
//|     [[nodiscard]] libtransmission::TimerMaker& timerMaker() noexcept
//|     {
impl tr_session {
    // [deviation: timer.001] RW-19 S5 (RW-17b): `&self` returning `&dyn TimerMaker` (upstream non-const): callers form no `&mut tr_session`
    pub fn timerMaker(&self) -> &dyn crate::timer::TimerMaker {
//|         return *timer_maker_;
        &*self.timer_maker_
//|     }
    }
}
//|
//|     [[nodiscard]] auto am_in_session_thread() const noexcept
//|     {
impl tr_session {
    pub fn am_in_session_thread(&self) -> bool {
//|         return session_thread_->am_in_session_thread();
        self.session_thread_.as_deref().unwrap().am_in_session_thread()
//|     }
    }
}
//|
//|     template<typename Func, typename... Args>
//|     void queue_session_thread(Func&& func, Args&&... args)
//|     {
// [deviation: session.053]
// [deviation: session.603]
/// BUG-15a (SESSION-B3): the one place that states the cross-thread contract of the session-thread queue. A `SessionPtr`
/// carries a raw pointer to an object that the session owns (`tr_session`, a torrent, ...) into a closure that is queued
/// to the session thread. The pointer itself is inert; every dereference is `unsafe` and happens inside that closure,
/// on the session thread, which is the only thread that mutates these objects (upstream relies on the same rule).
pub struct SessionPtr<T = tr_session>(*mut T);
// SAFETY: see the type note: the pointer is only dereferenced on the session thread, by the closure that owns it, and the pointee outlives every queued closure (the session thread is joined before the session is freed).
unsafe impl<T> Send for SessionPtr<T> {}
impl<T> Clone for SessionPtr<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for SessionPtr<T> {}
impl<T> SessionPtr<T> {
    pub fn new(p: *mut T) -> Self {
        SessionPtr(p)
    }
    // A method (not a field read) so that a closure captures the whole `SessionPtr`, which is `Send`, and not the raw field.
    pub fn get(self) -> *mut T {
        self.0
    }
}
impl tr_session {
    // [deviation: session.053]
    // SAFETY: kept an `unsafe fn` (its callers are not made safe, RW-31f design r4 sec. 2.11); RW-31f S4c (R1): `this` is only the session loop registry key, never dereferenced, so a caller on another thread (the curl thread) forms no reference into the session; a miss or a closed loop (BUG-102, session_thread.017) drops `func` unrun on the caller (design r4 sec. 2.7)
    // [deviation: session.616]
    pub unsafe fn queue_session_thread<F: FnOnce() + Send + 'static>(this: *mut tr_session, func: F) {
//|         session_thread_->queue(std::forward<Func>(func), std::forward<Args>(args)...);
        crate::session_thread::SessionLoops::post(this as usize, Box::new(move || func()));
//|     }
    }
}
//|
//|     template<typename Func, typename... Args>
//|     void run_in_session_thread(Func&& func, Args&&... args)
//|     {
impl tr_session {
    // [deviation: session.052]
    // SAFETY: kept an `unsafe fn` (its callers are not made safe, RW-31f design r4 sec. 2.11); RW-31f S4c (R1): `this` is only the session loop registry key, never dereferenced; on the session thread `func` runs inline, elsewhere it is queued; a miss or a closed loop (BUG-102, session_thread.017) drops `func` unrun on the caller (design r4 sec. 2.7)
    pub unsafe fn run_in_session_thread<Func: Send + 'static, Args: crate::session_thread::tr_session_thread__Args<Func> + Send + 'static>(this: *mut tr_session, func: Func, args: Args) {
//|         session_thread_->run(std::forward<Func>(func), std::forward<Args>(args)...);
        crate::session_thread::SessionLoops::run(this as usize, Box::new(move || Args::apply(func, args)));
//|     }
    }
    // [deviation: session.629] BUG-109: run_in_session_thread that returns whether the closure ran or was queued (false:
    // a miss or a closed loop, the closure was dropped unrun on the caller). A safe fn: `this` is only the session loop
    // registry key, never dereferenced (SessionLoops::run is safe); the callers that ignore the bool use the twin above
    #[must_use]
    pub(crate) fn run_in_session_thread_r<Func: Send + 'static, Args: crate::session_thread::tr_session_thread__Args<Func> + Send + 'static>(this: *mut tr_session, func: Func, args: Args) -> bool {
        crate::session_thread::SessionLoops::run(this as usize, Box::new(move || Args::apply(func, args)))
    }
}
//|
//|     [[nodiscard]] auto* event_base() noexcept
//|     {
impl tr_session {
    pub fn event_base(&mut self) -> *mut crate::ev_loop::evcompat::event_base {
//|         return session_thread_->event_base();
        self.session_thread_.as_deref_mut().unwrap().event_base()
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_torrents& torrents()
//|     {
impl tr_session {
    pub fn torrents(&mut self) -> &mut tr_torrents {
//|         return torrents_;
        &mut self.torrents_
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_torrents const& torrents() const
//|     {
impl tr_session {
    pub fn torrents__2(&self) -> &tr_torrents {
//|         return torrents_;
        &self.torrents_
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto& torrent_queue()
//|     {
impl tr_session {
    pub fn torrent_queue(&mut self) -> &mut crate::torrent_queue::tr_torrent_queue {
//|         return torrent_queue_;
        &mut self.torrent_queue_
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& torrent_queue() const
//|     {
impl tr_session {
    pub fn torrent_queue__2(&self) -> &crate::torrent_queue::tr_torrent_queue {
//|         return torrent_queue_;
        &self.torrent_queue_
//|     }
    }
}
//|
//|     [[nodiscard]] auto unique_lock() const
//|     {
impl tr_session {
    // [deviation: session.051]
    // SAFETY: `this` is a raw pointer to the live session (not a reference); the guard must not outlive the session, as upstream (D-081)
    pub unsafe fn unique_lock(this: *const tr_session) -> crate::shim::RecursiveRawGuard {
//|         return std::unique_lock(session_mutex_);
        // RW-31f S4c (design r4 sec. 2.7): the registry's clone of the session mutex first; a miss happens only while the
        // session is constructed or dropped, on that thread, where the field read below is sound
        if let Some(m) = crate::session_thread::SessionLoops::session_mutex(this as usize) {
            return crate::shim::RecursiveRawGuard::new(m);
        }
        // SAFETY: `this` is live (function note); `addr_of!` keeps the caller's pointer provenance, only the `Arc` field is borrowed (for the clone), and the guard owns that clone, so it holds no borrow of the session (D-080, D-081, UNS-02)
        let m = unsafe { (*std::ptr::addr_of!((*this).session_mutex_)).clone() };
        crate::shim::RecursiveRawGuard::new(m)
//|     }
    }
}
impl tr_session {
    // [deviation: session.051] UNS-02: the safe form of `unique_lock` for a session reached through a reference; the guard owns an `Arc` of the mutex and holds no borrow of `self`
    pub fn session_lock(&self) -> crate::shim::RecursiveRawGuard {
        crate::shim::RecursiveRawGuard::new(self.session_mutex_.clone())
    }
}
//|
//|     [[nodiscard]] constexpr auto const& settings() const noexcept
//|     {
impl tr_session {
    pub fn settings(&self) -> &tr_session__Settings {
//|         return settings_;
        &self.settings_
//|     }
    }
}
//|
//|     // paths
//|
//|     [[nodiscard]] constexpr std::string const& configDir() const noexcept
//|     {
impl tr_session {
    pub fn configDir(&self) -> &Vec<u8> {
//|         return config_dir_;
        &self.config_dir_
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_config_dir_lock::Status configDirLockStatus() const noexcept
//|     {
impl tr_session {
    pub fn configDirLockStatus(&self) -> tr_config_dir_lock__Status {
//|         return config_dir_lock_.status();
        self.config_dir_lock_.status()
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool configDirIsContended() const noexcept
//|     {
impl tr_session {
    pub fn configDirIsContended(&self) -> bool {
//|         return configDirLockStatus() == tr_config_dir_lock::Status::Contended;
        self.configDirLockStatus() == tr_config_dir_lock__Status::Contended
//|     }
    }
}
//|
//|     // Whether this session may save its state to the config dir.
//|     // False when another session holds the dir. Anything we wrote there would clobber
//|     // the owner's files.
//|     // True when we could not take the lock at all. That tells us nothing about who else
//|     // is using the dir, so we go on saving.
//|     [[nodiscard]] constexpr bool mayWriteConfigDir() const noexcept
//|     {
impl tr_session {
    pub fn mayWriteConfigDir(&self) -> bool {
//|         return !configDirIsContended();
        !self.configDirIsContended()
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& torrentDir() const noexcept
//|     {
impl tr_session {
    pub fn torrentDir(&self) -> &Vec<u8> {
//|         return torrent_dir_;
        &self.torrent_dir_
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& resumeDir() const noexcept
//|     {
impl tr_session {
    pub fn resumeDir(&self) -> &Vec<u8> {
//|         return resume_dir_;
        &self.resume_dir_
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& downloadDir() const noexcept
//|     {
impl tr_session {
    pub fn downloadDir(&self) -> &Vec<u8> {
//|         return settings().download_dir;
        &self.settings().download_dir
//|     }
    }
}
//|
//|     void setDownloadDir(std::string_view dir)
//|     {
impl tr_session {
    pub fn setDownloadDir(&mut self, dir: &[u8]) {
//|         settings_.download_dir = dir;
        self.settings_.download_dir = dir.to_vec();
        // [deviation: session.302] the NUL-terminated copy returned by tr_sessionGetDownloadDir is refreshed here (D-111(b)).
        self.download_dir_c_ = shim::c_str(&self.settings_.download_dir);
//|     }
    }
}
//|
//|     // default trackers
//|     // (trackers to apply automatically to public torrents)
//|
//|     [[nodiscard]] constexpr auto const& defaultTrackersStr() const noexcept
//|     {
impl tr_session {
    pub fn defaultTrackersStr(&self) -> &Vec<u8> {
//|         return settings().default_trackers_str;
        &self.settings().default_trackers_str
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& defaultTrackers() const noexcept
//|     {
impl tr_session {
    pub fn defaultTrackers(&self) -> &tr_announce_list {
//|         return default_trackers_;
        &self.default_trackers_
//|     }
    }
}
//|
//|     void setDefaultTrackers(std::string_view trackers);
// [no-equivalent: declaration; definition in source section]
//|
//|     // incomplete dir
//|
//|     [[nodiscard]] constexpr auto const& incompleteDir() const noexcept
//|     {
impl tr_session {
    pub fn incompleteDir(&self) -> &Vec<u8> {
//|         return settings().incomplete_dir;
        &self.settings().incomplete_dir
//|     }
    }
}
//|
//|     void setIncompleteDir(std::string_view dir)
//|     {
impl tr_session {
    pub fn setIncompleteDir(&mut self, dir: &[u8]) {
//|         settings_.incomplete_dir = dir;
        self.settings_.incomplete_dir = dir.to_vec();
        // [deviation: session.302] the NUL-terminated copy returned by tr_sessionGetIncompleteDir is refreshed here (D-111(b)).
        self.incomplete_dir_c_ = shim::c_str(&self.settings_.incomplete_dir);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto useIncompleteDir() const noexcept
//|     {
impl tr_session {
    pub fn useIncompleteDir(&self) -> bool {
        // [deviation: session.605] BUG-15a (SESSION-B4): read under the session lock, the one the writers hold
        let _lock = self.session_lock();
//|         return settings().incomplete_dir_enabled;
        self.settings().incomplete_dir_enabled
//|     }
    }
}
//|
//|     constexpr void useIncompleteDir(bool enabled) noexcept
//|     {
impl tr_session {
    pub fn useIncompleteDir__2(&mut self, enabled: bool) {
        // [deviation: session.605] BUG-15a (SESSION-B4): written under the session lock, as the getters read it
        let _lock = self.session_lock();
//|         settings_.incomplete_dir_enabled = enabled;
        self.settings_.incomplete_dir_enabled = enabled;
//|     }
    }
}
//|
//|     // scripts
//|
//|     constexpr void useScript(TrScript i, bool enabled)
//|     {
impl tr_session {
    pub fn useScript(&mut self, i: TrScript, enabled: bool) {
//|         scriptEnabledFlag(i) = enabled;
        *self.scriptEnabledFlag(i) = enabled;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool useScript(TrScript i) const
//|     {
impl tr_session {
    pub fn useScript__2(&self, i: TrScript) -> bool {
//|         return const_cast<tr_session*>(this)->scriptEnabledFlag(i);
        // [deviation: session.552] the flag is read through `&self` (no `*mut` or `&mut` from a shared borrow); the selection is scriptEnabledFlag's.
        match i {
            TR_SCRIPT_ON_TORRENT_ADDED => self.settings_.script_torrent_added_enabled,
            TR_SCRIPT_ON_TORRENT_DONE => self.settings_.script_torrent_done_enabled,
            TR_SCRIPT_ON_TORRENT_DONE_SEEDING => self.settings_.script_torrent_done_seeding_enabled,
        }
//|     }
    }
}
//|
//|     void setScript(TrScript i, std::string_view path)
//|     {
impl tr_session {
    pub fn setScript(&mut self, i: TrScript, path: &[u8]) {
//|         scriptFilename(i) = path;
        *self.scriptFilename(i) = path.to_vec();
        // [deviation: session.401]
        self.script_c_[i as usize] = ScriptSlot(shim::c_str(path));
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& script(TrScript i) const
//|     {
impl tr_session {
    pub fn script(&self, i: TrScript) -> &Vec<u8> {
//|         return const_cast<tr_session*>(this)->scriptFilename(i);
        // [deviation: session.552] the filename is read through `&self` (see useScript__2); the selection is scriptFilename's.
        match i {
            TR_SCRIPT_ON_TORRENT_ADDED => &self.settings_.script_torrent_added_filename,
            TR_SCRIPT_ON_TORRENT_DONE => &self.settings_.script_torrent_done_filename,
            TR_SCRIPT_ON_TORRENT_DONE_SEEDING => &self.settings_.script_torrent_done_seeding_filename,
        }
//|     }
    }
}
//|
//|     // blocklist
//|
//|     [[nodiscard]] constexpr auto& blocklist() noexcept
//|     {
impl tr_session {
    pub fn blocklist(&mut self) -> &mut crate::blocklist::Blocklists {
//|         return blocklists_;
        &mut self.blocklists_
//|     }
    }
}
//|
//|     void set_blocklist_enabled(bool is_enabled)
//|     {
impl tr_session {
    // [deviation: session.609] set_blocklist_enabled without the emit: the settings write, then every setEnabled. Every
    // caller (setSettings__2, tr_blocklistSetEnabled, the RPC row in rpcimpl.rs) calls this quiet part and then
    // `blocklists_.emit_changed()`, so no `&mut tr_session` is live across the emit (RW-19 S6: the `&mut self` wrapper
    // that emitted is gone).
    pub fn set_blocklist_enabled_quiet(&mut self, is_enabled: bool) {
//|         settings_.blocklist_enabled = is_enabled;
        self.settings_.blocklist_enabled = is_enabled;
//|         blocklist().set_enabled(is_enabled);
        self.blocklist().set_enabled_quiet(is_enabled);
//|     }
    }
}
//|
//|     [[nodiscard]] auto blocklist_enabled() const noexcept
//|     {
impl tr_session {
    pub fn blocklist_enabled(&self) -> bool {
//|         return settings().blocklist_enabled;
        self.settings().blocklist_enabled
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& blocklistUrl() const noexcept
//|     {
impl tr_session {
    pub fn blocklistUrl(&self) -> &Vec<u8> {
//|         return settings().blocklist_url;
        &self.settings().blocklist_url
//|     }
    }
}
//|
//|     void setBlocklistUrl(std::string_view url)
//|     {
impl tr_session {
    pub fn setBlocklistUrl(&mut self, url: &[u8]) {
//|         settings_.blocklist_url = url;
        self.settings_.blocklist_url = url.to_vec();
        // [deviation: session.400]
        self.blocklist_url_c_ = shim::c_str(url);
//|     }
    }
}
//|
//|     // RPC
//|
//|     void setRpcWhitelist(std::string_view whitelist) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void useRpcWhitelist(bool enabled) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool useRpcWhitelist() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     // peer networking
//|
//|     [[nodiscard]] constexpr auto const& peerCongestionAlgorithm() const noexcept
//|     {
impl tr_session {
    pub fn peerCongestionAlgorithm(&self) -> &Vec<u8> {
//|         return settings().peer_congestion_algorithm;
        &self.settings().peer_congestion_algorithm
//|     }
    }
}
//|
//|     void setSocketDiffServ(tr_socket_t sock, tr_address_type type) const
//|     {
impl tr_session {
    pub fn setSocketDiffServ(&self, sock: tr_socket_t, r#type: tr_address_type) {
//|         tr_netSetDiffServ(sock, settings_.peer_socket_diffserv, type);
        // SAFETY: `sock` is a socket the caller owns, as upstream requires for tr_netSetDiffServ
        unsafe { tr_netSetDiffServ(sock, self.settings_.peer_socket_diffserv.operator_int(), r#type) }
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto peerLimit() const noexcept
//|     {
impl tr_session {
    pub fn peerLimit(&self) -> usize {
//|         return settings().peer_limit_global;
        self.settings().peer_limit_global
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto peerLimitPerTorrent() const noexcept
//|     {
impl tr_session {
    pub fn peerLimitPerTorrent(&self) -> usize {
//|         return settings().peer_limit_per_torrent;
        self.settings().peer_limit_per_torrent
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto reqq() const noexcept
//|     {
impl tr_session {
    pub fn reqq(&self) -> usize {
//|         return settings().reqq;
        self.settings().reqq
//|     }
    }
}
//|
//|     constexpr void set_reqq(size_t reqq) noexcept
//|     {
impl tr_session {
    pub fn set_reqq(&mut self, reqq: usize) {
//|         settings_.reqq = reqq;
        self.settings_.reqq = reqq;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto sequential_download() const noexcept
//|     {
impl tr_session {
    pub fn sequential_download(&self) -> bool {
//|         return settings().sequential_download;
        self.settings().sequential_download
//|     }
    }
}
//|
//|     void set_sequential_download(bool seq) noexcept
//|     {
impl tr_session {
    pub fn set_sequential_download(&mut self, seq: bool) {
//|         settings_.sequential_download = seq;
        self.settings_.sequential_download = seq;
//|     }
    }
}
//|
//|     // bandwidth
//|
//|     [[nodiscard]] tr_bandwidth& getBandwidthGroup(std::string_view name);
// [no-equivalent: declaration; definition in source section]
//|
//|     //
//|
//|     [[nodiscard]] constexpr auto& openFiles() noexcept
//|     {
impl tr_session {
    pub fn openFiles(&mut self) -> &mut tr_open_files {
//|         return open_files_;
        &mut self.open_files_
//|     }
    }
}
//|
//|     void flush_torrent_files(tr_torrent_id_t tor_id) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void close_torrent_files(tr_torrent_id_t tor_id) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void close_torrent_file(tr_torrent const& tor, tr_file_index_t file_num) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // announce ip
//|
//|     [[nodiscard]] constexpr std::string const& announceIP() const noexcept
//|     {
impl tr_session {
    pub fn announceIP(&self) -> &Vec<u8> {
//|         return settings().announce_ip;
        return &self.settings().announce_ip;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool useAnnounceIP() const noexcept
//|     {
impl tr_session {
    pub fn useAnnounceIP(&self) -> bool {
//|         return settings().announce_ip_enabled;
        return self.settings().announce_ip_enabled;
//|     }
    }
}
//|
//|     constexpr void useAnnounceIP(bool enabled) noexcept
//|     {
impl tr_session {
    pub fn useAnnounceIP__2(&mut self, enabled: bool) {
//|         settings_.announce_ip_enabled = enabled;
        self.settings_.announce_ip_enabled = enabled;
//|     }
    }
}
//|
//|     // callbacks
//|
//|     using queue_start_callback_t = void (*)(tr_session*, tr_torrent*, void* user_data);
pub type tr_session__queue_start_callback_t = Option<fn(*mut tr_session, *mut tr_torrent, *mut c_void)>;
// [deviation: session.556] each callback slot holds its (fn, user_data) pair in one Copy field, read once at the invoke site
pub type SessionTorrentCallback = (fn(*mut tr_session, *mut tr_torrent, *mut c_void), *mut c_void);
pub type SessionCompletenessCallback = (fn(*mut tr_torrent, tr_completeness, bool, *mut c_void), *mut c_void);
pub type SessionAltSpeedCallback = (fn(*mut tr_session, bool, bool, *mut c_void), *mut c_void);
//|
//|     constexpr void setQueueStartCallback(queue_start_callback_t cb, void* user_data)
//|     {
impl tr_session {
    pub fn setQueueStartCallback(&mut self, cb: tr_session__queue_start_callback_t, user_data: *mut c_void) {
//|         queue_start_callback_ = cb;
        self.queue_start_callback_ = cb.map(|f| (f, user_data));
//|         queue_start_user_data_ = user_data;
//|     }
    }
}
//|
//|     constexpr void setIdleLimitHitCallback(tr_session_idle_limit_hit_func cb, void* user_data)
//|     {
impl tr_session {
    pub fn setIdleLimitHitCallback(&mut self, cb: tr_session_idle_limit_hit_func, user_data: *mut c_void) {
//|         idle_limit_hit_callback_ = cb;
        self.idle_limit_hit_callback_ = cb.map(|f| (f, user_data));
//|         idle_limit_hit_user_data_ = user_data;
//|     }
    }
}
//|
//|     void onIdleLimitHit(tr_torrent* tor)
//|     {
impl tr_session {
    // [deviation: session.553]
    // SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
    pub unsafe fn onIdleLimitHit(this: *mut tr_session, tor: *mut tr_torrent) {
//|         if (idle_limit_hit_callback_ != nullptr)
//|         {
        // SAFETY: `this` is the live session (raw receiver, D-081/D-115(a1)); no `&mut tr_session` is live across the callback, which may re-enter the session; the slot is copied out in one read, so no borrow of the field is held during the call
        if let Some((cb, ud)) = unsafe { (*this).idle_limit_hit_callback_ } {
//|             idle_limit_hit_callback_(this, tor, idle_limit_hit_user_data_);
        cb(this, tor, ud);
//|         }
        }
//|     }
    }
}
//|
//|     constexpr void setRatioLimitHitCallback(tr_session_ratio_limit_hit_func cb, void* user_data)
//|     {
impl tr_session {
    pub fn setRatioLimitHitCallback(&mut self, cb: tr_session_ratio_limit_hit_func, user_data: *mut c_void) {
//|         ratio_limit_hit_cb_ = cb;
        self.ratio_limit_hit_cb_ = cb.map(|f| (f, user_data));
//|         ratio_limit_hit_user_data_ = user_data;
//|     }
    }
}
//|
//|     void onRatioLimitHit(tr_torrent* tor)
//|     {
impl tr_session {
    // [deviation: session.553]
    // SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
    pub unsafe fn onRatioLimitHit(this: *mut tr_session, tor: *mut tr_torrent) {
//|         if (ratio_limit_hit_cb_ != nullptr)
//|         {
        // SAFETY: `this` is the live session (raw receiver, D-081/D-115(a1)); no `&mut tr_session` is live across the callback, which may re-enter the session; the slot is copied out in one read, so no borrow of the field is held during the call
        if let Some((cb, ud)) = unsafe { (*this).ratio_limit_hit_cb_ } {
//|             ratio_limit_hit_cb_(this, tor, ratio_limit_hit_user_data_);
        cb(this, tor, ud);
//|         }
        }
//|     }
    }
}
//|
//|     constexpr void setMetadataCallback(tr_session_metadata_func cb, void* user_data)
//|     {
impl tr_session {
    pub fn setMetadataCallback(&mut self, cb: tr_session_metadata_func, user_data: *mut c_void) {
//|         got_metadata_cb_ = cb;
        self.got_metadata_cb_ = cb.map(|f| (f, user_data));
//|         got_metadata_user_data_ = user_data;
//|     }
    }
}
//|
//|     void onMetadataCompleted(tr_torrent* tor)
//|     {
impl tr_session {
    // [deviation: session.553]
    // SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
    pub unsafe fn onMetadataCompleted(this: *mut tr_session, tor: *mut tr_torrent) {
//|         if (got_metadata_cb_ != nullptr)
//|         {
        // SAFETY: `this` is the live session (raw receiver, D-081/D-115(a1)); no `&mut tr_session` is live across the callback, which may re-enter the session; the slot is copied out in one read, so no borrow of the field is held during the call
        if let Some((cb, ud)) = unsafe { (*this).got_metadata_cb_ } {
//|             got_metadata_cb_(this, tor, got_metadata_user_data_);
        cb(this, tor, ud);
//|         }
        }
//|     }
    }
}
//|
//|     constexpr void setTorrentCompletenessCallback(tr_torrent_completeness_func cb, void* user_data)
//|     {
impl tr_session {
    pub fn setTorrentCompletenessCallback(&mut self, cb: tr_torrent_completeness_func, user_data: *mut c_void) {
//|         completeness_func_ = cb;
        self.completeness_func_ = cb.map(|f| (f, user_data));
//|         completeness_func_user_data_ = user_data;
//|     }
    }
}
//|
//|     void onTorrentCompletenessChanged(tr_torrent* tor, tr_completeness completeness, bool was_running)
//|     {
impl tr_session {
    // [deviation: session.553]
    // SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
    pub unsafe fn onTorrentCompletenessChanged(this: *mut tr_session, tor: *mut tr_torrent, completeness: tr_completeness, was_running: bool) {
//|         if (completeness_func_ != nullptr)
//|         {
        // SAFETY: `this` is the live session (raw receiver, D-081/D-115(a1)); no `&mut tr_session` is live across the callback, which may re-enter the session; the slot is copied out in one read, so no borrow of the field is held during the call
        if let Some((cb, ud)) = unsafe { (*this).completeness_func_ } {
//|             completeness_func_(tor, completeness, was_running, completeness_func_user_data_);
        cb(tor, completeness, was_running, ud);
//|         }
        }
//|     }
    }
}
//|
//|     /// stats
//|
//|     [[nodiscard]] constexpr auto& stats() noexcept
//|     {
impl tr_session {
    pub fn stats(&mut self) -> &mut tr_stats {
//|         return session_stats_;
        return &mut self.session_stats_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& stats() const noexcept
//|     {
impl tr_session {
    pub fn stats__2(&self) -> &tr_stats {
//|         return session_stats_;
        return &self.session_stats_;
//|     }
    }
}
//|
//|     constexpr void add_uploaded(uint32_t n_bytes) noexcept
//|     {
impl tr_session {
pub fn add_uploaded(&mut self, n_bytes: u32) {
//|         stats().add_uploaded(n_bytes);
self.stats().add_uploaded(n_bytes);
//|     }
} }
//|
//|     constexpr void add_downloaded(uint32_t n_bytes) noexcept
//|     {
impl tr_session {
pub fn add_downloaded(&mut self, n_bytes: u32) {
//|         stats().add_downloaded(n_bytes);
self.stats().add_downloaded(n_bytes);
//|     }
} }
//|
//|     constexpr void add_file_created() noexcept
//|     {
impl tr_session {
pub fn add_file_created(&mut self) {
//|         stats().add_file_created();
self.stats().add_file_created();
//|     }
} }
//|
//|     // The incoming peer port that's been opened on the local machine
//|     // that Transmission is running on.
//|     [[nodiscard]] constexpr tr_port localPeerPort() const noexcept
//|     {
impl tr_session {
pub fn localPeerPort(&self) -> tr_port {
//|         return local_peer_port_;
return self.local_peer_port_;
//|     }
} }
//|
//|     [[nodiscard]] constexpr tr_port udpPort() const noexcept
//|     {
impl tr_session {
pub fn udpPort(&self) -> tr_port {
//|         // Always use the same port number that's used for incoming TCP connections.
//|         // This simplifies port forwarding and reduces the chance of confusion,
//|         // since incoming UDP and TCP connections will use the same port number
//|         return localPeerPort();
return self.localPeerPort();
//|     }
} }
//|
//|     // The incoming peer port that's been opened on the public-facing
//|     // device. This is usually the same as localPeerPort() but can differ,
//|     // e.g. if the public device is a router that chose to use a different
//|     // port than the one requested by Transmission.
//|     [[nodiscard]] constexpr tr_port advertisedPeerPort() const noexcept
//|     {
impl tr_session {
pub fn advertisedPeerPort(&self) -> tr_port {
//|         return advertised_peer_port_;
return self.advertised_peer_port_;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto queueEnabled(tr_direction dir) const noexcept
//|     {
impl tr_session {
pub fn queueEnabled(&self, dir: tr_direction) -> bool {
//|         return dir == TR_DOWN ? settings_.download_queue_enabled : settings_.seed_queue_enabled;
return match dir { TR_DOWN => self.settings_.download_queue_enabled, _ => self.settings_.seed_queue_enabled };
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto queueSize(tr_direction dir) const noexcept
//|     {
impl tr_session {
pub fn queueSize(&self, dir: tr_direction) -> usize {
//|         return dir == TR_DOWN ? settings_.download_queue_size : settings_.seed_queue_size;
return match dir { TR_DOWN => self.settings_.download_queue_size, _ => self.settings_.seed_queue_size };
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto queueStalledEnabled() const noexcept
//|     {
impl tr_session {
pub fn queueStalledEnabled(&self) -> bool {
//|         return settings().queue_stalled_enabled;
return self.settings().queue_stalled_enabled;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto queueStalledMinutes() const noexcept
//|     {
impl tr_session {
pub fn queueStalledMinutes(&self) -> usize {
//|         return settings().queue_stalled_minutes;
return self.settings().queue_stalled_minutes;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto uploadSlotsPerTorrent() const noexcept
//|     {
impl tr_session {
pub fn uploadSlotsPerTorrent(&self) -> usize {
//|         return settings().upload_slots_per_torrent;
return self.settings().upload_slots_per_torrent;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto isClosing() const noexcept
//|     {
impl tr_session {
pub fn isClosing(&self) -> bool {
//|         return is_closing_;
return self.is_closing_;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto encryptionMode() const noexcept
//|     {
impl tr_session {
pub fn encryptionMode(&self) -> tr_encryption_mode {
//|         return settings().encryption_mode;
return self.settings().encryption_mode;
//|     }
} }
//|
//|     [[nodiscard]] auto serialize_encryption_mode() const noexcept
//|     {
impl tr_session {
pub fn serialize_encryption_mode(&self) -> tr_variant {
//|         auto var = libtransmission::serializer::to_variant(settings().encryption_mode);
let var = crate::serializer::to_variant(&self.settings().encryption_mode);
//|         TR_ASSERT(var.has_value());
TR_ASSERT!(var.has_value());
//|         return var;
return var;
//|     }
} }
//|
//|     bool deserialize_encryption_mode(tr_variant const& var) noexcept
//|     {
impl tr_session {
pub fn deserialize_encryption_mode(&mut self, var: &tr_variant) -> bool {
//|         return libtransmission::serializer::Converters::deserialize(var, &settings_.encryption_mode);
return crate::serializer::Converters::deserialize(var, &mut self.settings_.encryption_mode);
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto preallocationMode() const noexcept
//|     {
impl tr_session {
pub fn preallocationMode(&self) -> tr_open_files__Preallocation {
//|         return settings().preallocation_mode;
return self.settings().preallocation_mode;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto shouldScrapePausedTorrents() const noexcept
//|     {
impl tr_session {
pub fn shouldScrapePausedTorrents(&self) -> bool {
//|         return settings().should_scrape_paused_torrents;
return self.settings().should_scrape_paused_torrents;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto shouldPauseAddedTorrents() const noexcept
//|     {
impl tr_session {
pub fn shouldPauseAddedTorrents(&self) -> bool {
        // [deviation: session.605] BUG-15a (SESSION-B4): read under the session lock, the one the writers hold
        let _lock = self.session_lock();
//|         return !settings_.should_start_added_torrents;
return !self.settings_.should_start_added_torrents;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto shouldFullyVerifyAddedTorrents() const noexcept
//|     {
impl tr_session {
pub fn shouldFullyVerifyAddedTorrents(&self) -> bool {
//|         return settings().torrent_added_verify_mode == TR_VERIFY_ADDED_FULL;
return self.settings().torrent_added_verify_mode == TR_VERIFY_ADDED_FULL;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto shouldFullyVerifyCompleteTorrents() const noexcept
//|     {
impl tr_session {
pub fn shouldFullyVerifyCompleteTorrents(&self) -> bool {
//|         return settings().torrent_complete_verify_enabled;
return self.settings().torrent_complete_verify_enabled;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto shouldDeleteSource() const noexcept
//|     {
impl tr_session {
pub fn shouldDeleteSource(&self) -> bool {
//|         return settings().should_delete_source_torrents;
return self.settings().should_delete_source_torrents;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto allowsDHT() const noexcept
//|     {
impl tr_session {
pub fn allowsDHT(&self) -> bool {
//|         return settings().dht_enabled;
return self.settings().dht_enabled;
//|     }
} }
//|
//|     [[nodiscard]] constexpr bool allowsLPD() const noexcept
//|     {
impl tr_session {
pub fn allowsLPD(&self) -> bool {
//|         return settings().lpd_enabled;
return self.settings().lpd_enabled;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto allows_pex() const noexcept
//|     {
impl tr_session {
pub fn allows_pex(&self) -> bool {
//|         return settings().pex_enabled;
return self.settings().pex_enabled;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto allowsTCP() const noexcept
//|     {
impl tr_session {
pub fn allowsTCP(&self) -> bool {
//|         return settings().tcp_enabled;
return self.settings().tcp_enabled;
//|     }
} }
//|
//|     [[nodiscard]] bool allowsUTP() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto const& preferred_transports() const noexcept
//|     {
impl tr_session {
pub fn preferred_transports(&self) -> &Vec<tr_preferred_transport> {
//|         return settings().preferred_transports;
return &self.settings().preferred_transports;
//|     }
} }
//|
//|     [[nodiscard]] auto save_preferred_transports() const
//|     {
impl tr_session {
pub fn save_preferred_transports(&self) -> tr_variant {
//|         auto var = libtransmission::serializer::Converters::serialize(settings_.preferred_transports);
let var = crate::serializer::Converters::serialize(&self.settings_.preferred_transports);
//|         TR_ASSERT(var.has_value());
TR_ASSERT!(var.has_value());
//|         return var;
return var;
//|     }
} }
//|
//|     bool load_preferred_transports(tr_variant const& var) noexcept
//|     {
impl tr_session {
pub fn load_preferred_transports(&mut self, var: &tr_variant) -> bool {
//|         if (!libtransmission::serializer::Converters::deserialize(var, &settings_.preferred_transports))
//|         {
if !crate::serializer::Converters::deserialize(var, &mut self.settings_.preferred_transports) {
//|             return false;
return false;
//|         }
}
//|         settings_.fixup_from_preferred_transports();
self.settings_.fixup_from_preferred_transports();
//|         return true;
return true;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto isIdleLimited() const noexcept
//|     {
impl tr_session {
pub fn isIdleLimited(&self) -> bool {
//|         return settings().idle_seeding_limit_enabled;
return self.settings().idle_seeding_limit_enabled;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto idleLimitMinutes() const noexcept
//|     {
impl tr_session {
pub fn idleLimitMinutes(&self) -> usize {
//|         return settings().idle_seeding_limit_minutes;
return self.settings().idle_seeding_limit_minutes;
//|     }
} }
//|
//|     /*module_visible*/
//|
//|     auto rpcNotify(tr_rpc_callback_type type, tr_torrent* tor = nullptr)
//|     {
impl tr_session {
// [deviation: session.553]
// SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
pub unsafe fn rpcNotify(this: *mut tr_session, r#type: tr_rpc_callback_type, tor: *mut tr_torrent) -> tr_rpc_callback_status {
// [deviation: session.613] BUG-89: the (func, user_data) pair is one Mutex field; it is copied out and the lock is
// released at the end of this statement, before the callback runs (the callback may re-enter the session, including
// tr_sessionSetRPCCallback); a poisoned lock is read through (into_inner): it guards two Copy values and no panic can
// happen while it is held, so there is no panic path upstream lacks.
// SAFETY: `this` is the live session (D-081/D-115(a1)); only a shared reference to the Mutex field is formed and no `&mut tr_session` is live
let (rpc_func, rpc_func_user_data) = *unsafe { &(*this).rpc_func_ }.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
//|         if (rpc_func_ != nullptr)
//|         {
if let Some(cb) = rpc_func {
//|             return (*rpc_func_)(this, type, tor, rpc_func_user_data_);
return cb(this, r#type, tor, rpc_func_user_data);
//|         }
}
//|
//|         return TR_RPC_OK;
return TR_RPC_OK;
//|     }
} }
//|
//|     [[nodiscard]] size_t count_queue_free_slots(tr_direction dir) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool has_ip_protocol(tr_address_type type) const noexcept
//|     {
impl tr_session {
pub fn has_ip_protocol(&self, r#type: tr_address_type) -> bool {
//|         TR_ASSERT(tr_address::is_valid(type));
TR_ASSERT!(tr_address::is_valid(r#type));
//|         return ip_cache_->has_ip_protocol(type);
// [deviation: session.617] after closeImplPart2 took ip_cache_ (BUG-99 OPEN-1) a late setSettings reaches here; upstream's cache with no data answers its initial value:
// upstream ip-cache.h:142: array_ip_t<bool> has_ip_protocol_ = { true, true };
return match self.ip_cache_.as_ref() { Some(c) => c.has_ip_protocol(r#type), None => true };
//|     }
} }
//|
//|     [[nodiscard]] tr_address bind_address(tr_address_type type) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::optional<tr_address> global_address(tr_address_type type) const noexcept
//|     {
impl tr_session {
pub fn global_address(&self, r#type: tr_address_type) -> Option<tr_address> {
//|         TR_ASSERT(tr_address::is_valid(type));
TR_ASSERT!(tr_address::is_valid(r#type));
//|         return ip_cache_->global_addr(type);
return self.ip_cache_.as_ref().expect("ip_cache_").global_addr(r#type);
//|     }
} }
//|
//|     bool set_global_address(tr_address const& addr) noexcept
//|     {
impl tr_session {
// [deviation: session.559] upstream's member is non-const; the Rust form takes `&self` because `ip_cache_` locks inside (set_global_addr is `&self`), so the announcer forms only a shared borrow of the session for the call (RW-19c S1)
pub fn set_global_address(&self, addr: &tr_address) -> bool {
//|         return ip_cache_->set_global_addr(addr);
return self.ip_cache_.as_ref().expect("ip_cache_").set_global_addr(addr);
//|     }
} }
//|
//|     [[nodiscard]] std::optional<tr_address> source_address(tr_address_type type) const noexcept
//|     {
impl tr_session {
pub fn source_address(&self, r#type: tr_address_type) -> Option<tr_address> {
//|         TR_ASSERT(tr_address::is_valid(type));
TR_ASSERT!(tr_address::is_valid(r#type));
//|         return ip_cache_->source_addr(type);
// [deviation: session.617] ip_cache_ already taken (BUG-99 OPEN-1); upstream's cache with no data holds its initial value, an empty optional:
// upstream ip-cache.h:133: array_ip_t<std::optional<tr_address>> source_addr_; (never set -> source_addr() returns nullopt, ip-cache.h:72-77)
return match self.ip_cache_.as_ref() { Some(c) => c.source_addr(r#type), None => None };
//|     }
} }
//|
//|     [[nodiscard]] auto speed_limit(tr_direction const dir) const noexcept
//|     {
impl tr_session {
pub fn speed_limit(&self, dir: tr_direction) -> Speed {
//|         auto const kbyps = dir == TR_DOWN ? settings_.speed_limit_down : settings_.speed_limit_up;
let kbyps = match dir { TR_DOWN => self.settings_.speed_limit_down, _ => self.settings_.speed_limit_up };
//|         return Speed{ kbyps, Speed::Units::KByps };
return Speed::new__2(kbyps as u64, SpeedUnits::KByps);
//|     }
} }
//|
//|     void set_speed_limit(tr_direction dir, Speed limit) noexcept
//|     {
impl tr_session {
pub fn set_speed_limit(&mut self, dir: tr_direction, limit: Speed) {
//|         auto& tgt = dir == TR_DOWN ? settings_.speed_limit_down : settings_.speed_limit_up;
let tgt = match dir { TR_DOWN => &mut self.settings_.speed_limit_down, _ => &mut self.settings_.speed_limit_up };
//|         tgt = limit.count(Speed::Units::KByps);
*tgt = limit.count(SpeedUnits::KByps) as usize;
//|         update_bandwidth(dir);
self.update_bandwidth(dir);
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto is_speed_limited(tr_direction dir) const noexcept
//|     {
impl tr_session {
pub fn is_speed_limited(&self, dir: tr_direction) -> bool {
//|         return dir == TR_DOWN ? settings_.speed_limit_down_enabled : settings_.speed_limit_up_enabled;
return match dir { TR_DOWN => self.settings_.speed_limit_down_enabled, _ => self.settings_.speed_limit_up_enabled };
//|     }
} }
//|
//|     [[nodiscard]] auto piece_speed(tr_direction dir) const noexcept
//|     {
impl tr_session {
pub fn piece_speed(&self, dir: tr_direction) -> tr_bandwidth__Speed {
//|         return top_bandwidth_.get_piece_speed(0, dir);
return self.top_bandwidth_.get_piece_speed(0, dir);
//|     }
} }
//|
//|     [[nodiscard]] std::optional<Speed> active_speed_limit(tr_direction dir) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto isIncompleteFileNamingEnabled() const noexcept
//|     {
impl tr_session {
pub fn isIncompleteFileNamingEnabled(&self) -> bool {
//|         return settings().is_incomplete_file_naming_enabled;
return self.settings().is_incomplete_file_naming_enabled;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto isPortRandom() const noexcept
//|     {
impl tr_session {
pub fn isPortRandom(&self) -> bool {
//|         return settings().peer_port_random_on_start;
return self.settings().peer_port_random_on_start;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto isRatioLimited() const noexcept
//|     {
impl tr_session {
pub fn isRatioLimited(&self) -> bool {
//|         return settings().ratio_limit_enabled;
return self.settings().ratio_limit_enabled;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto desiredRatio() const noexcept
//|     {
impl tr_session {
pub fn desiredRatio(&self) -> f64 {
//|         return settings().ratio_limit;
return self.settings().ratio_limit;
//|     }
} }
//|
//|     void verify_add(tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|     void verify_remove(tr_torrent const* tor);
// [no-equivalent: declaration; definition in source section]
//|
//|     void fetch(tr_web::FetchOptions&& options) const
//|     {
impl tr_session {
// [deviation: session.100] raw receiver kept (RW-19c S3): the synchronous BUG-40 done re-entry writes session memory, so no `&tr_session` may be held across the call; only `web_` is read, shared
// SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
pub unsafe fn fetch(this: *mut tr_session, options: tr_web__FetchOptions) {
//|         if (web_)
//|         {
// SAFETY: `this` is the live session (raw receiver, D-081, kept because the synchronous BUG-40 done re-entry writes session memory); only the web_ field is read, by place expression, and only a shared `&tr_web` is formed from it: a nested tr_sessionFetch from the done function forms a second shared borrow (RW-19c S3)
if let Some(web) = unsafe { (*this).web_.as_deref() } {
//|             web_->fetch(std::move(options));
web.fetch(options);
//|         }
}
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto const& bandwidthGroups() const noexcept
//|     {
impl tr_session {
pub fn bandwidthGroups(&self) -> &Vec<(tr_interned_string, Option<Box<tr_bandwidth>>)> {
//|         return bandwidth_groups_;
return &self.bandwidth_groups_;
//|     }
} }
//|
//|     void addIncoming(tr_peer_socket&& socket);
// [no-equivalent: declaration; definition in source section]
//|
//|     void addTorrent(tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|
//|     // NOLINTNEXTLINE(readability-make-member-function-const)
//|     void maybe_add_dht_node(tr_address const& addr, tr_port port)
//|     {
impl tr_session {
pub fn maybe_add_dht_node(&mut self, addr: &tr_address, port: tr_port) {
//|         if (dht_)
//|         {
if self.dht_.is_some() {
//|             dht_->maybe_add_node(addr, port);
self.dht_.as_mut().unwrap().maybe_add_node(addr, port);
//|         }
}
//|     }
} }
//|
//| private:
// [no-equivalent: access specifier]
//|     constexpr bool& scriptEnabledFlag(TrScript i)
//|     {
//|         if (i == TR_SCRIPT_ON_TORRENT_ADDED)
//|         {
//|             return settings_.script_torrent_added_enabled;
//|         }
//|
//|         if (i == TR_SCRIPT_ON_TORRENT_DONE)
//|         {
//|             return settings_.script_torrent_done_enabled;
//|         }
//|
//|         return settings_.script_torrent_done_seeding_enabled;
//|     }
impl tr_session {
    fn scriptEnabledFlag(&mut self, i: TrScript) -> &mut bool {
        match i {
            TR_SCRIPT_ON_TORRENT_ADDED => &mut self.settings_.script_torrent_added_enabled,
            TR_SCRIPT_ON_TORRENT_DONE => &mut self.settings_.script_torrent_done_enabled,
            TR_SCRIPT_ON_TORRENT_DONE_SEEDING => &mut self.settings_.script_torrent_done_seeding_enabled,
        }
    }
}
//|
//|     constexpr std::string& scriptFilename(TrScript i)
//|     {
//|         if (i == TR_SCRIPT_ON_TORRENT_ADDED)
//|         {
//|             return settings_.script_torrent_added_filename;
//|         }
//|
//|         if (i == TR_SCRIPT_ON_TORRENT_DONE)
//|         {
//|             return settings_.script_torrent_done_filename;
//|         }
//|
//|         return settings_.script_torrent_done_seeding_filename;
//|     }
impl tr_session {
    fn scriptFilename(&mut self, i: TrScript) -> &mut Vec<u8> {
        match i {
            TR_SCRIPT_ON_TORRENT_ADDED => &mut self.settings_.script_torrent_added_filename,
            TR_SCRIPT_ON_TORRENT_DONE => &mut self.settings_.script_torrent_done_filename,
            TR_SCRIPT_ON_TORRENT_DONE_SEEDING => &mut self.settings_.script_torrent_done_seeding_filename,
        }
    }
}
//|
//|     void update_bandwidth(tr_direction dir);
//|
//|     [[nodiscard]] tr_port randomPort() const;
//|
//|     void onAdvertisedPeerPortChanged();
//|
// [no-equivalent: forward declaration of nested type init_data; defined by the part holding its `};`]
//|     struct init_data;
//|     void initImpl(init_data& data);
//|     void setSettings(tr_variant const& settings_map, bool force);
//|     void setSettings(Settings&& settings, bool force);
//|
//|     void closeImplPart1(std::promise<void>* closed_promise, std::chrono::time_point<std::chrono::steady_clock> deadline);
//|     void closeImplPart2(std::promise<void>* closed_promise, std::chrono::time_point<std::chrono::steady_clock> deadline);
//|
//|     void on_now_timer();
//|     void on_queue_timer();
//|     void on_save_timer();
//|
//|     static void onIncomingPeerConnection(tr_socket_t fd, void* vsession);
//|
// [no-equivalent: friend]
//|     friend class libtransmission::test::SessionTest;
//|
// [no-equivalent: friend]
//|     friend bool tr_blocklistExists(tr_session const* session);
// [no-equivalent: friend]
//|     friend bool tr_sessionGetAntiBruteForceEnabled(tr_session const* session);
// [no-equivalent: friend]
//|     friend bool tr_sessionIsPortForwardingEnabled(tr_session const* session);
// [no-equivalent: friend]
//|     friend bool tr_sessionIsRPCEnabled(tr_session const* session);
// [no-equivalent: friend]
//|     friend bool tr_sessionIsRPCPasswordEnabled(tr_session const* session);
// [no-equivalent: friend]
//|     friend bool tr_sessionUsesAltSpeed(tr_session const* session);
// [no-equivalent: friend]
//|     friend bool tr_sessionUsesAltSpeedTime(tr_session const* session);
// [no-equivalent: friend]
//|     friend char const* tr_sessionGetRPCPassword(tr_session const* session);
// [no-equivalent: friend]
//|     friend char const* tr_sessionGetRPCUsername(tr_session const* session);
// [no-equivalent: friend]
//|     friend char const* tr_sessionGetRPCWhitelist(tr_session const* session);
// [no-equivalent: friend]
//|     friend int tr_sessionGetAntiBruteForceThreshold(tr_session const* session);
// [no-equivalent: friend]
//|     friend size_t tr_blocklistGetRuleCount(tr_session const* session);
// [no-equivalent: friend]
//|     friend size_t tr_blocklistSetContent(tr_session* session, char const* content_filename);
// [no-equivalent: friend]
//|     friend size_t tr_sessionGetAltSpeedBegin(tr_session const* session);
// [no-equivalent: friend]
//|     friend size_t tr_sessionGetAltSpeedEnd(tr_session const* session);
// [no-equivalent: friend]
//|     friend size_t tr_sessionGetCacheLimit_MB(tr_session const* session);
// [no-equivalent: friend]
//|     friend size_t tr_sessionGetAltSpeed_KBps(tr_session const* session, tr_direction dir);
// [no-equivalent: friend]
//|     friend tr_port_forwarding_state tr_sessionGetPortForwarding(tr_session const* session);
// [no-equivalent: friend]
//|     friend tr_sched_day tr_sessionGetAltSpeedDay(tr_session const* session);
// [no-equivalent: friend]
//|     friend tr_session* tr_sessionInit(
//|         std::string_view config_dir,
//|         bool message_queueing_enabled,
//|         tr_variant const& client_settings);
// [no-equivalent: friend]
//|     friend uint16_t tr_sessionGetPeerPort(tr_session const* session);
// [no-equivalent: friend]
//|     friend uint16_t tr_sessionGetRPCPort(tr_session const* session);
// [no-equivalent: friend]
//|     friend uint16_t tr_sessionSetPeerPortRandom(tr_session* session);
// [no-equivalent: friend]
//|     friend void tr_sessionClose(tr_session* session, size_t timeout_secs);
// [no-equivalent: friend]
//|     friend tr_variant tr_sessionGetSettings(tr_session const* s);
// [no-equivalent: friend]
//|     friend void tr_sessionLimitSpeed(tr_session* session, tr_direction dir, bool limited);
// [no-equivalent: friend]
//|     friend void tr_sessionReloadBlocklists(tr_session* session);
// [no-equivalent: friend]
//|     friend void tr_sessionSet(tr_session* session, tr_variant const& settings);
// [no-equivalent: friend]
//|     friend void tr_sessionSetAltSpeedBegin(tr_session* session, size_t minutes_since_midnight);
// [no-equivalent: friend]
//|     friend void tr_sessionSetAltSpeedDay(tr_session* session, tr_sched_day days);
// [no-equivalent: friend]
//|     friend void tr_sessionSetAltSpeedEnd(tr_session* session, size_t minutes_since_midnight);
// [no-equivalent: friend]
//|     friend void tr_sessionSetAltSpeedFunc(tr_session* session, tr_altSpeedFunc func, void* user_data);
// [no-equivalent: friend]
//|     friend void tr_sessionSetAltSpeed_KBps(tr_session* session, tr_direction dir, size_t limit_kbyps);
// [no-equivalent: friend]
//|     friend void tr_sessionSetAntiBruteForceEnabled(tr_session* session, bool is_enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetAntiBruteForceThreshold(tr_session* session, int max_bad_requests);
// [no-equivalent: friend]
//|     friend void tr_sessionSetCacheLimit_MB(tr_session* session, size_t mbytes);
// [no-equivalent: friend]
//|     friend void tr_sessionSetCompleteVerifyEnabled(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetDHTEnabled(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetDeleteSource(tr_session* session, bool delete_source);
// [no-equivalent: friend]
//|     friend void tr_sessionSetEncryption(tr_session* session, tr_encryption_mode mode);
// [no-equivalent: friend]
//|     friend void tr_sessionSetIdleLimit(tr_session* session, uint16_t idle_minutes);
// [no-equivalent: friend]
//|     friend void tr_sessionSetIdleLimited(tr_session* session, bool is_limited);
// [no-equivalent: friend]
//|     friend void tr_sessionSetIncompleteFileNamingEnabled(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetLPDEnabled(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetPaused(tr_session* session, bool is_paused);
// [no-equivalent: friend]
//|     friend void tr_sessionSetPeerLimit(tr_session* session, uint16_t max_global_peers);
// [no-equivalent: friend]
//|     friend void tr_sessionSetPeerLimitPerTorrent(tr_session* session, uint16_t max_peers);
// [no-equivalent: friend]
//|     friend void tr_sessionSetPeerPort(tr_session* session, uint16_t hport);
// [no-equivalent: friend]
//|     friend void tr_sessionSetPeerPortRandomOnStart(tr_session* session, bool random);
// [no-equivalent: friend]
//|     friend void tr_sessionSetPexEnabled(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetPortForwardingEnabled(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetQueueEnabled(tr_session* session, tr_direction dir, bool do_limit_simultaneous_torrents);
// [no-equivalent: friend]
//|     friend void tr_sessionSetQueueSize(tr_session* session, tr_direction dir, size_t max_simultaneous_torrents);
// [no-equivalent: friend]
//|     friend void tr_sessionSetQueueStalledEnabled(tr_session* session, bool is_enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetQueueStalledMinutes(tr_session* session, int minutes);
// [no-equivalent: friend]
//|     friend void tr_sessionSetRPCCallback(tr_session* session, tr_rpc_func func, void* user_data);
// [no-equivalent: friend]
//|     friend void tr_sessionSetRPCEnabled(tr_session* session, bool is_enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetRPCPassword(tr_session* session, char const* password);
// [no-equivalent: friend]
//|     friend void tr_sessionSetRPCPasswordEnabled(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionSetRPCPort(tr_session* session, uint16_t hport);
// [no-equivalent: friend]
//|     friend void tr_sessionSetRPCUsername(tr_session* session, char const* username);
// [no-equivalent: friend]
//|     friend void tr_sessionSetRatioLimit(tr_session* session, double desired_ratio);
// [no-equivalent: friend]
//|     friend void tr_sessionSetRatioLimited(tr_session* session, bool is_limited);
// [no-equivalent: friend]
//|     friend void tr_sessionSetUTPEnabled(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionUseAltSpeed(tr_session* session, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_sessionUseAltSpeedTime(tr_session* session, bool enabled);
//|
//| public:
// [no-equivalent: access specifier]
//|     /// constexpr fields
//|
//|     struct ScriptInfo
//|     {
//|         tr_quark enabled_key;
//|         tr_quark filename_key;
//|         TrScript script;
//|     };
#[derive(Clone, Copy)]
pub struct tr_session__ScriptInfo {
    pub enabled_key: tr_quark,
    pub filename_key: tr_quark,
    pub script: TrScript,
}
//|
//|     static constexpr std::array<ScriptInfo, 3U> Scripts{ {
//|         { TR_KEY_script_torrent_added_enabled, TR_KEY_script_torrent_added_filename, TR_SCRIPT_ON_TORRENT_ADDED },
//|         { TR_KEY_script_torrent_done_enabled, TR_KEY_script_torrent_done_filename, TR_SCRIPT_ON_TORRENT_DONE },
//|         { TR_KEY_script_torrent_done_seeding_enabled,
//|           TR_KEY_script_torrent_done_seeding_filename,
//|           TR_SCRIPT_ON_TORRENT_DONE_SEEDING },
//|     } };
impl tr_session {
    pub const Scripts: [tr_session__ScriptInfo; 3] = [
        tr_session__ScriptInfo {
            enabled_key: TR_KEY_script_torrent_added_enabled,
            filename_key: TR_KEY_script_torrent_added_filename,
            script: TR_SCRIPT_ON_TORRENT_ADDED,
        },
        tr_session__ScriptInfo {
            enabled_key: TR_KEY_script_torrent_done_enabled,
            filename_key: TR_KEY_script_torrent_done_filename,
            script: TR_SCRIPT_ON_TORRENT_DONE,
        },
        tr_session__ScriptInfo {
            enabled_key: TR_KEY_script_torrent_done_seeding_enabled,
            filename_key: TR_KEY_script_torrent_done_seeding_filename,
            script: TR_SCRIPT_ON_TORRENT_DONE_SEEDING,
        },
    ];
}
//|
//| private:
// [no-equivalent: access specifier]
//|     /// const fields
//|
// [no-equivalent: field; see struct tr_session below]
//|     std::string const config_dir_;
//|
//|     // Held for the session's lifetime.
// [no-equivalent: field; see struct tr_session below]
//|     tr_config_dir_lock const config_dir_lock_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     std::string const resume_dir_;
// [no-equivalent: field; see struct tr_session below]
//|     std::string const torrent_dir_;
// [no-equivalent: field; see struct tr_session below]
//|     std::string const blocklist_dir_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_session_thread> const session_thread_;
//|
//|     // depends-on: session_thread_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<libtransmission::TimerMaker> const timer_maker_;
//|
//|     /// trivial type fields
//|
// [no-equivalent: field; see struct tr_session below]
//|     Settings settings_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     queue_start_callback_t queue_start_callback_ = nullptr;
// [no-equivalent: field; see struct tr_session below]
//|     void* queue_start_user_data_ = nullptr;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_session_idle_limit_hit_func idle_limit_hit_callback_ = nullptr;
// [no-equivalent: field; see struct tr_session below]
//|     void* idle_limit_hit_user_data_ = nullptr;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_session_ratio_limit_hit_func ratio_limit_hit_cb_ = nullptr;
// [no-equivalent: field; see struct tr_session below]
//|     void* ratio_limit_hit_user_data_ = nullptr;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_session_metadata_func got_metadata_cb_ = nullptr;
// [no-equivalent: field; see struct tr_session below]
//|     void* got_metadata_user_data_ = nullptr;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_torrent_completeness_func completeness_func_ = nullptr;
// [no-equivalent: field; see struct tr_session below]
//|     void* completeness_func_user_data_ = nullptr;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_rpc_func rpc_func_ = nullptr;
// [no-equivalent: field; see struct tr_session below]
//|     void* rpc_func_user_data_ = nullptr;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_altSpeedFunc alt_speed_active_changed_func_ = nullptr;
// [no-equivalent: field; see struct tr_session below]
//|     void* alt_speed_active_changed_func_user_data_ = nullptr;
//|
//|     // The local peer port that we bind a socket to for listening
//|     // to incoming peer connections. Usually the same as
//|     // `settings_.peer_port` but can differ if
//|     // `settings_.peer_port_random_on_start` is enabled.
// [no-equivalent: field; see struct tr_session below]
//|     tr_port local_peer_port_;
//|
//|     // The incoming peer port that's been opened on the public-facing
//|     // device. This is usually the same as localPeerPort() but can differ,
//|     // e.g. if the public device is a router that chose to use a different
//|     // port than the one requested by Transmission.
// [no-equivalent: field; see struct tr_session below]
//|     tr_port advertised_peer_port_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     bool is_closing_ = false;
//|
//|     /// fields that aren't trivial,
//|     /// but are self-contained / don't hold references to others
//|
// [no-equivalent: field; see struct tr_session below]
//|     mutable std::recursive_mutex session_mutex_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_stats session_stats_{ config_dir_, time(nullptr), mayWriteConfigDir() };
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_announce_list default_trackers_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_session_id session_id_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     tr_open_files open_files_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     libtransmission::Blocklists blocklists_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     QueueMediator torrent_queue_mediator_{ *this };
// [no-equivalent: field; see struct tr_session below]
//|     tr_torrent_queue torrent_queue_{ torrent_queue_mediator_ };
//|
//|     /// other fields
//|
//|     // depends-on: session_thread_, settings_.bind_address_ipv4, local_peer_port_, global_ip_cache (via tr_session::bind_address())
// [no-equivalent: field; see struct tr_session below]
//|     std::optional<BoundSocket> bound_ipv4_;
//|
//|     // depends-on: session_thread_, settings_.bind_address_ipv6, local_peer_port_, global_ip_cache (via tr_session::bind_address())
// [no-equivalent: field; see struct tr_session below]
//|     std::optional<BoundSocket> bound_ipv6_;
//|
//| public:
// [no-equivalent: access specifier]
//|     // depends-on: settings_, announcer_udp_, global_ip_cache_
//|     // FIXME(ckerr): circular dependency udp_core -> announcer_udp -> announcer_udp_mediator -> udp_core
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_udp_core> udp_core_;
//|
//|     // monitors the "global pool" speeds
// [no-equivalent: field; see struct tr_session below]
//|     tr_bandwidth top_bandwidth_{ true };
//|
//| private:
// [no-equivalent: access specifier]
//|     // depends-on: top_bandwidth_
// [no-equivalent: field; see struct tr_session below]
//|     std::vector<std::pair<tr_interned_string, std::unique_ptr<tr_bandwidth>>> bandwidth_groups_;
//|
//|     // depends-on: timer_maker_, settings_, local_peer_port_
// [no-equivalent: field; see struct tr_session below]
//|     PortForwardingMediator port_forwarding_mediator_{ *this };
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_port_forwarding> port_forwarding_ = tr_port_forwarding::create(port_forwarding_mediator_);
//|
//|     // depends-on: session_thread_, top_bandwidth_
// [no-equivalent: field; see struct tr_session below]
//|     AltSpeedMediator alt_speed_mediator_{ *this };
// [no-equivalent: field; see struct tr_session below]
//|     tr_session_alt_speeds alt_speeds_{ alt_speed_mediator_ };
//|
//| public:
// [no-equivalent: access specifier]
//|     // depends-on: udp_core_
// [no-equivalent: field; see struct tr_session below]
//|     struct struct_utp_context* utp_context = nullptr;
//|
//| private:
// [no-equivalent: access specifier]
//|     // depends-on: open_files_
// [no-equivalent: field; see struct tr_session below]
//|     tr_torrents torrents_;
//|
//|     // depends-on: settings_, session_thread_, timer_maker_, web_
// [no-equivalent: field; see struct tr_session below]
//|     IPCacheMediator ip_cache_mediator_{ *this };
// [no-equivalent: field; see struct tr_session below]
//|     std::shared_ptr<tr_ip_cache> ip_cache_ = tr_ip_cache::create(ip_cache_mediator_);
//|
//|     // depends-on: settings_, session_thread_, torrents_, global_ip_cache (via tr_session::bind_address())
// [no-equivalent: field; see struct tr_session below]
//|     WebMediator web_mediator_{ this };
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_web> web_ = tr_web::create(this->web_mediator_);
//|
//| public:
// [no-equivalent: access specifier]
//|     // depends-on: settings_, open_files_, torrents_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<Cache> cache = std::make_unique<Cache>(torrents_, Memory{ 2U, Memory::Units::MBytes });
//|
//| private:
// [no-equivalent: access specifier]
//|     // depends-on: timer_maker_, blocklists_, top_bandwidth_, utp_context, torrents_, web_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<struct tr_peerMgr, void (*)(struct tr_peerMgr*)> peer_mgr_;
//|
//|     // depends-on: peer_mgr_, advertised_peer_port_, torrents_
// [no-equivalent: field; see struct tr_session below]
//|     LpdMediator lpd_mediator_{ *this };
//|
//|     // depends-on: lpd_mediator_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_lpd> lpd_;
//|
//|     // depends-on: udp_core_
// [no-equivalent: field; see struct tr_session below]
//|     AnnouncerUdpMediator announcer_udp_mediator_{ *this };
//|
//|     // depends-on: timer_maker_, torrents_, peer_mgr_
// [no-equivalent: field; see struct tr_session below]
//|     DhtMediator dht_mediator_{ *this };
//|
//| public:
// [no-equivalent: access specifier]
//|     // depends-on: announcer_udp_mediator_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_announcer_udp> announcer_udp_ = tr_announcer_udp::create(announcer_udp_mediator_);
//|
//|     // depends-on: settings_, torrents_, web_, announcer_udp_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_announcer> announcer_ = tr_announcer::create(this, *announcer_udp_);
//|
//|     // depends-on: public_peer_port_, udp_core_, dht_mediator_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_dht> dht_;
//|
//| private:
// [no-equivalent: access specifier]
//|     // depends-on: session_thread_, timer_maker_, settings_, torrents_, web_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_rpc_server> rpc_server_;
//|
//|     // depends-on: alt_speeds_, udp_core_, torrents_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<libtransmission::Timer> now_timer_;
//|
//|     // depends-on: torrents_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<libtransmission::Timer> queue_timer_;
//|
//|     // depends-on: torrents_
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<libtransmission::Timer> save_timer_;
//|
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<tr_verify_worker> verifier_ = std::make_unique<tr_verify_worker>();
//|
//| public:
// [no-equivalent: access specifier]
// [no-equivalent: field; see struct tr_session below]
//|     std::unique_ptr<libtransmission::Timer> utp_timer;
//| };
// `std::unique_ptr<tr_peerMgr, void (*)(tr_peerMgr*)>` (deleter tr_peerMgrFree, session.cc): a struct holding the raw pointer, freed in Drop
// (RW-19 S1: the Drop is the deleter; tr_peerMgrFree is gone, see the peer_mgr.683 note at its upstream lines in peer_mgr.rs)
pub struct tr_session__peer_mgr_unique_ptr {
    pub ptr_: *mut tr_peerMgr,
}

impl Drop for tr_session__peer_mgr_unique_ptr {
    fn drop(&mut self) {
        if !self.ptr_.is_null() {
            // the deleter's body (upstream tr_peerMgrFree: `delete manager;`): the one owner frees the manager once
            // SAFETY: ptr_ is the non-null peer manager this owner created with tr_peerMgrNew (Box::into_raw) and frees exactly once (BUG-55b).
            unsafe { drop(Box::from_raw(self.ptr_)) };
        }
    }
}
/// One script's NUL-terminated filename for `tr_sessionGetScript`; `tr_session::script_c_` holds one per `TrScript`, indexed by it.
pub struct ScriptSlot(pub CStrTemp);

impl ScriptSlot {
    /// The three slots, in `TrScript` order, built from the script filenames of `settings`.
    fn from_settings(settings: &tr_session__Settings) -> [ScriptSlot; 3] {
        [
            ScriptSlot(shim::c_str(&settings.script_torrent_added_filename)),
            ScriptSlot(shim::c_str(&settings.script_torrent_done_filename)),
            ScriptSlot(shim::c_str(&settings.script_torrent_done_seeding_filename)),
        ]
    }
}

pub struct tr_session { // [gap: drop order] the fields are declared in reverse of the C++ order (R4.7): tr_session has no destructor body, but the member destructors (timers, ip_cache_, web_, announcer_, ...) use the event base owned by session_thread_ (the depends-on notes), so C++'s reverse-declaration destruction order is kept; tr_sessionClose drops them in this order by hand, field by field (BUG-100, with_tr_session_fields! below)
    pub utp_timer: Option<Box<dyn Timer>>,
    pub verifier_: Option<Box<tr_verify_worker>>,
    pub save_timer_: Option<Box<dyn Timer>>,
    pub queue_timer_: Option<Box<dyn Timer>>,
    pub now_timer_: Option<Box<dyn Timer>>,
    pub rpc_server_: Option<Box<tr_rpc_server>>,
    pub dht_: Option<Box<dyn tr_dht>>,
    pub announcer_: Option<Box<dyn tr_announcer>>,
    pub announcer_udp_: Option<Box<dyn tr_announcer_udp>>,
    // [deviation: session.581] BUG-43a (DHT-UDP-B3): the dht_mediator_ and lpd_mediator_ fields are gone; tr_dht and tr_lpd own the mediator they are created with. RW-19 S2: the announcer_udp_mediator_ field is gone too; tr_announcer_udp owns the Box it is created with
    pub lpd_: Option<Box<dyn tr_lpd>>,
    pub peer_mgr_: tr_session__peer_mgr_unique_ptr,
    pub cache: Option<Box<Cache>>,
    pub web_: Option<Box<tr_web>>,
    pub web_mediator_: tr_session__WebMediator,
    // [deviation: session.606] shared handle; the cache owns its mediator (UNS-14), so there is no ip_cache_mediator_ field
    pub ip_cache_: Option<std::rc::Rc<tr_ip_cache>>,
    pub torrents_: tr_torrents,
    pub utp_context: *mut tr_libutp_sys::utp_context,
    pub alt_speeds_: tr_session_alt_speeds,
    pub port_forwarding_: Option<Box<dyn tr_port_forwarding>>,
    // [deviation: session.600] BUG-43b (DHT-UDP-B3): the port_forwarding_mediator_ field is gone; the port-forwarding object owns its mediator
    pub bandwidth_groups_: Vec<(tr_interned_string, Option<Box<tr_bandwidth>>)>,
    pub top_bandwidth_: tr_bandwidth,
    pub udp_core_: Option<Box<tr_session__tr_udp_core>>,
    pub bound_ipv6_: Option<Box<tr_session__BoundSocket>>,
    pub bound_ipv4_: Option<Box<tr_session__BoundSocket>>,
    pub torrent_queue_: tr_torrent_queue,
    pub blocklists_: Blocklists,
    pub open_files_: tr_open_files,
    pub session_id_: tr_session_id,
    pub default_trackers_: tr_announce_list,
    pub session_stats_: tr_stats,
    pub session_mutex_: std::sync::Arc<RecursiveMutex>,
    pub is_closing_: bool,
    pub advertised_peer_port_: tr_port,
    pub local_peer_port_: tr_port,
    pub alt_speed_active_changed_func_: Option<SessionAltSpeedCallback>,
    // [deviation: session.613] BUG-89: rpc_func_ and rpc_func_user_data_ are one Mutex-guarded pair (written by the
    // constructor or tr_sessionSetRPCCallback on any thread, read by rpcNotify on the session thread)
    pub rpc_func_: std::sync::Mutex<(tr_rpc_func, *mut c_void)>,
    pub completeness_func_: Option<SessionCompletenessCallback>,
    pub got_metadata_cb_: Option<SessionTorrentCallback>,
    pub ratio_limit_hit_cb_: Option<SessionTorrentCallback>,
    pub idle_limit_hit_callback_: Option<SessionTorrentCallback>,
    pub queue_start_callback_: Option<SessionTorrentCallback>,
    pub incomplete_dir_c_: CStrTemp,
    pub download_dir_c_: CStrTemp,
    // [deviation: session.302] NUL-terminated copies of config_dir_, download_dir and incomplete_dir for the C API getters (D-111(b)).
    pub config_dir_c_: CStrTemp,
    // [deviation: session.401] NUL-terminated copies of the three script filenames for tr_sessionGetScript (D-106(b)).
    pub script_c_: [ScriptSlot; 3],
    // [deviation: session.400] NUL-terminated copy of settings_.blocklist_url for tr_blocklistGetURL (D-106(b)).
    pub blocklist_url_c_: CStrTemp,
    pub settings_: tr_session__Settings,
    pub timer_maker_: Box<dyn TimerMaker>,
    pub session_thread_: Option<Box<dyn tr_session_thread>>,
    pub blocklist_dir_: Vec<u8>,
    pub torrent_dir_: Vec<u8>,
    pub resume_dir_: Vec<u8>,
    pub config_dir_lock_: tr_config_dir_lock,
    pub config_dir_: Vec<u8>,
}
// [deviation: session.618] BUG-100: the one list of tr_session's fields, in declaration order (= ~tr_session's member
// destruction order: session.h's declaration order reversed). It feeds the per-field drops in tr_sessionClose and the
// exhaustive guard below; tests::bug100_regress checks the order against the struct's source text.
macro_rules! with_tr_session_fields {
    ($m:ident!($($a:tt)*)) => {
        $m!(($($a)*)
            utp_timer verifier_ save_timer_ queue_timer_ now_timer_ rpc_server_ dht_ announcer_ announcer_udp_ lpd_
            peer_mgr_ cache web_ web_mediator_ ip_cache_ torrents_ utp_context alt_speeds_ port_forwarding_
            bandwidth_groups_ top_bandwidth_ udp_core_ bound_ipv6_ bound_ipv4_ torrent_queue_ blocklists_
            open_files_ session_id_ default_trackers_ session_stats_ session_mutex_ is_closing_
            advertised_peer_port_ local_peer_port_ alt_speed_active_changed_func_ rpc_func_ completeness_func_
            got_metadata_cb_ ratio_limit_hit_cb_ idle_limit_hit_callback_ queue_start_callback_ incomplete_dir_c_
            download_dir_c_ config_dir_c_ script_c_ blocklist_url_c_ settings_ timer_maker_ session_thread_
            blocklist_dir_ torrent_dir_ resume_dir_ config_dir_lock_ config_dir_);
    };
}
// The guard: a field added to or removed from tr_session without an edit of the list above fails to build (E0027), and a
// field listed twice fails too (E0025). It forces the edit; the order is checked by the test, not by the compiler.
macro_rules! tr_session_field_guard {
    (() $($f:ident)*) => {
        #[allow(dead_code)]
        fn _tr_session_field_guard(s: tr_session) {
            let tr_session { $($f: _),* } = s;
        }
    };
}
with_tr_session_fields! { tr_session_field_guard!() }
// tr_sessionClose's drops: each field through its own place (no whole-object Box or `&mut`), each under catch_unwind; the
// first panic payload is kept in `$first` and re-raised after the last drop. A second panicking field aborts the process,
// as the Box drop glue does (a panic while unwinding). The caller's unsafe block covers the expansion.
macro_rules! tr_session_drop_fields {
    (($s:ident, $first:ident) $($f:ident)*) => {$(
        // The list is dropped uniformly on purpose; a Copy field's drop is a no-op by design (BUG-100).
        #[allow(dropping_copy_types)]
        if let Err(p) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| std::ptr::drop_in_place(std::ptr::addr_of_mut!((*$s).$f)))) {
            if $first.is_none() {
                $first = Some(p);
            } else {
                std::process::abort();
            }
        }
    )*};
}
//@ upstream: libtransmission/session.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::partial_sort(), std::min(), std::max()
// [no-equivalent: #include of C++ standard library]
//| #include <condition_variable>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <csignal>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <future>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> // for std::back_inserter
// [no-equivalent: #include of C++ standard library]
//| #include <limits> // std::numeric_limits
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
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
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//| #include <sys/stat.h> /* umask() */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
use crate::ev_loop::evcompat::*;
//|
//| #include <fmt/format.h> // fmt::ptr
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/api-compat.h"
use crate::api_compat::*;
//| #include "libtransmission/bandwidth.h"
// [no-equivalent: already imported]
//| #include "libtransmission/blocklist.h"
// [no-equivalent: already imported]
//| #include "libtransmission/cache.h"
// [no-equivalent: already imported]
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/ip-cache.h"
// [no-equivalent: already imported]
//| #include "libtransmission/interned-string.h"
// [no-equivalent: already imported]
//| #include "libtransmission/log.h"
// [no-equivalent: already imported]
//| #include "libtransmission/net.h"
// [no-equivalent: already imported]
//| #include "libtransmission/peer-mgr.h"
use crate::peer_mgr::*;
//| #include "libtransmission/peer-socket.h"
use crate::peer_socket::*;
//| #include "libtransmission/port-forwarding.h"
// [no-equivalent: already imported]
//| #include "libtransmission/quark.h"
// [no-equivalent: already imported]
//| #include "libtransmission/rpc-server.h"
// [no-equivalent: already imported]
//| #include "libtransmission/session.h"
// [no-equivalent: already imported]
//| #include "libtransmission/session-alt-speeds.h"
// [no-equivalent: already imported]
//| #include "libtransmission/timer-ev.h"
use crate::timer_ev::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/torrent-ctor.h"
use crate::torrent_ctor::*;
//| #include "libtransmission/tr-assert.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-dht.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-lpd.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/tr-utp.h"
use crate::tr_utp::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//| #include "libtransmission/version.h"
use crate::version::*;
//| #include "libtransmission/web.h"
// [no-equivalent: already imported]
//|
//| struct tr_ctor;
// [no-equivalent: forward declaration]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
//| namespace bandwidth_group_helpers
//| {
mod bandwidth_group_helpers {
    use super::*;
//| auto constexpr BandwidthGroupsFilename = "bandwidth-groups.json"sv;
pub const BandwidthGroupsFilename: &[u8] = b"bandwidth-groups.json";
//|
// [deviation: session.557] local helper for the two limit reads below: the limit is saved as a double (Speed::count), so a real is accepted too
fn read_limit(group_map: &tr_variant__Map, key: tr_quark) -> Option<i64> {
    group_map.value_if::<i64>(key).or_else(|| group_map.value_if::<f64>(key).map(|d| d as i64))
}
//| void bandwidthGroupRead(tr_session* session, std::string_view config_dir)
//| {
/// # Safety
/// `session` must be non-null, aligned and point at a live `tr_session` for the whole call, and the caller must be on the session thread holding the session lock (getBandwidthGroup's contract). The only caller is the init closure of `tr_sessionInitWithRPCCallback`, which runs on the session thread before initImpl's head (BUG-101 H1, session.639); upstream calls it on the constructing thread while the session thread and the timers already run.
// SAFETY: the caller upholds the `# Safety` contract above (BUG-104)
pub unsafe fn bandwidthGroupRead(session: *mut tr_session, config_dir: &[u8]) {
    // BUG-101 H1 test hook (test builds only; Rust-only, no upstream counterpart): which thread runs the read, and whether it holds the session lock
    #[cfg(test)]
    bwgroup_hooks::record(session as usize);
//|     auto const filename = tr_pathbuf{ config_dir, '/', BandwidthGroupsFilename };
    let filename = tr_pathbuf::from_parts(&[config_dir, b"/", BandwidthGroupsFilename]);
//|     if (!tr_sys_path_exists(filename))
    if !tr_sys_path_exists__2(&filename, None) {
//|     {
//|         return;
        return;
//|     }
    }
//|
//|     auto groups_var = tr_variant_serde::json().parse_file(filename);
    let Some(mut groups_var) = tr_variant_serde::json().parse_file(filename.sv()) else {
//|     if (!groups_var)
//|     {
//|         return;
        return;
//|     }
    };
//|     libtransmission::api_compat::convert_incoming_data(*groups_var);
    api_compat::convert_incoming_data(&mut groups_var);
//|
//|     auto const* const groups_map = groups_var->get_if<tr_variant::Map>();
    let Some(groups_map) = groups_var.get_if__2::<tr_variant__Map>() else {
//|     if (groups_map == nullptr)
//|     {
//|         return;
        return;
//|     }
    };
//|
//|     for (auto const& [key, group_var] : *groups_map)
    for (key, group_var) in groups_map.iter() {
//|     {
//|         auto const* const group_map = group_var.get_if<tr_variant::Map>();
        let Some(group_map) = group_var.get_if__2::<tr_variant__Map>() else {
//|         if (group_map == nullptr)
//|         {
//|             continue;
            continue;
//|         }
        };
//|
//|         auto& group = session->getBandwidthGroup(tr_interned_string{ key });
        // SAFETY: session is the live session passed by the caller, on the session thread under the session lock (BUG-101 H1); getBandwidthGroup
        // borrows only its two fields (RW-19d)
        let group = unsafe { tr_session::getBandwidthGroup(session, tr_interned_string::new__2(*key).sv()) };
//|         auto limits = tr_bandwidth_limits{};
        let mut limits = tr_bandwidth_limits::new();
//|
//|         if (auto const val = group_map->value_if<bool>(TR_KEY_upload_limited); val)
        if let Some(val) = group_map.value_if::<bool>(TR_KEY_upload_limited) {
//|         {
//|             limits.up_limited = *val;
            limits.up_limited = val;
//|         }
        }
//|
//|         if (auto const val = group_map->value_if<bool>(TR_KEY_download_limited); val)
        if let Some(val) = group_map.value_if::<bool>(TR_KEY_download_limited) {
//|         {
//|             limits.down_limited = *val;
            limits.down_limited = val;
//|         }
        }
//|
//|         if (auto const val = group_map->value_if<int64_t>(TR_KEY_upload_limit); val)
        // [deviation: session.555]
        // [p6-fix: UB-session-552] the limit is saved as a double (Speed::count), so accept a real too
        if let Some(val) = read_limit(group_map, TR_KEY_upload_limit) {
//|         {
//|             limits.up_limit = Speed{ *val, Speed::Units::KByps };
            limits.up_limit = Speed::new__3(val, SpeedUnits::KByps);
//|         }
        }
//|
//|         if (auto const val = group_map->value_if<int64_t>(TR_KEY_download_limit); val)
        // [deviation: session.555]
        // [p6-fix: UB-session-552] the limit is saved as a double (Speed::count), so accept a real too
        if let Some(val) = read_limit(group_map, TR_KEY_download_limit) {
//|         {
//|             limits.down_limit = Speed{ *val, Speed::Units::KByps };
            limits.down_limit = Speed::new__3(val, SpeedUnits::KByps);
//|         }
        }
//|
//|         group.set_limits(limits);
        group.set_limits(&limits);
//|
//|         if (auto const val = group_map->value_if<bool>(TR_KEY_honors_session_limits); val)
        if let Some(val) = group_map.value_if::<bool>(TR_KEY_honors_session_limits) {
//|         {
//|             group.honor_parent_limits(TR_UP, *val);
            group.honor_parent_limits(TR_UP, val);
//|             group.honor_parent_limits(TR_DOWN, *val);
            group.honor_parent_limits(TR_DOWN, val);
//|         }
        }
//|     }
    }
//| }
}
//|
//| void bandwidthGroupWrite(tr_session const* session, std::string_view config_dir)
//| {
// [deviation: session.628] BUG-104: takes `&tr_session` (upstream: `tr_session const*`), so the contract is the type's and no pointer is dereferenced here
pub fn bandwidthGroupWrite(session: &tr_session, config_dir: &[u8]) {
//|     auto const& groups = session->bandwidthGroups();
    let groups = session.bandwidthGroups();
//|     auto groups_map = tr_variant::Map{ std::size(groups) };
    let mut groups_map = tr_variant__Map::new__2(groups.len());
//|     for (auto const& [name, group] : groups)
    for (name, group) in groups.iter() {
//|     {
//|         auto const limits = group->get_limits();
        let group = group.as_deref().unwrap();
        let limits = group.get_limits();
//|         auto group_map = tr_variant::Map{ 6U };
        let mut group_map = tr_variant__Map::new__2(6);
//|         group_map.try_emplace(TR_KEY_download_limit, limits.down_limit.count(Speed::Units::KByps));
        group_map.try_emplace(TR_KEY_download_limit, limits.down_limit.count(SpeedUnits::KByps));
//|         group_map.try_emplace(TR_KEY_download_limited, limits.down_limited);
        group_map.try_emplace(TR_KEY_download_limited, limits.down_limited);
//|         group_map.try_emplace(TR_KEY_honors_session_limits, group->are_parent_limits_honored(TR_UP));
        group_map.try_emplace(TR_KEY_honors_session_limits, group.are_parent_limits_honored(TR_UP));
//|         group_map.try_emplace(TR_KEY_name, name.sv());
        group_map.try_emplace(TR_KEY_name, name.sv());
//|         group_map.try_emplace(TR_KEY_upload_limit, limits.up_limit.count(Speed::Units::KByps));
        group_map.try_emplace(TR_KEY_upload_limit, limits.up_limit.count(SpeedUnits::KByps));
//|         group_map.try_emplace(TR_KEY_upload_limited, limits.up_limited);
        group_map.try_emplace(TR_KEY_upload_limited, limits.up_limited);
//|         groups_map.try_emplace(name.quark(), std::move(group_map));
        groups_map.try_emplace(name.quark(), group_map);
//|     }
    }
//|
//|     auto out = tr_variant{ std::move(groups_map) };
    let mut out = tr_variant::new__2(groups_map);
//|     libtransmission::api_compat::convert_outgoing_data(out);
    api_compat::convert_outgoing_data(&mut out);
//|     tr_variant_serde::json().to_file(out, tr_pathbuf{ config_dir, '/', BandwidthGroupsFilename });
    tr_variant_serde::json().to_file(&out, tr_pathbuf::from_parts(&[config_dir, b"/", BandwidthGroupsFilename]).sv());
//| }
}
//| } // namespace bandwidth_group_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_session::update_bandwidth(tr_direction const dir)
//| {
impl tr_session {
    // [deviation: session.624] RW-19d: `&self`; the body writes only top_bandwidth_'s band, which is behind its mutex (bandwidth.011)
    pub fn update_bandwidth(&self, dir: tr_direction) {
//|     if (auto const limit = active_speed_limit(dir); limit)
        if let Some(limit) = self.active_speed_limit(dir) {
//|     {
//|         top_bandwidth_.set_limited(dir, limit->base_quantity() > 0U);
            self.top_bandwidth_.set_limited(dir, limit.base_quantity() > 0);
//|         top_bandwidth_.set_desired_speed(dir, *limit);
            self.top_bandwidth_.set_desired_speed(dir, limit);
//|     }
        } else {
//|     else
//|     {
//|         top_bandwidth_.set_limited(dir, false);
            self.top_bandwidth_.set_limited(dir, false);
//|     }
        }
//| }
    }
}
//|
//| tr_port tr_session::randomPort() const
//| {
impl tr_session {
    pub fn randomPort(&self) -> tr_port {
//|     auto const lower = std::min(settings_.peer_port_random_low.host(), settings_.peer_port_random_high.host());
        let lower: u16 = std::cmp::min(self.settings_.peer_port_random_low.host(), self.settings_.peer_port_random_high.host());
//|     auto const upper = std::max(settings_.peer_port_random_low.host(), settings_.peer_port_random_high.host());
        let upper: u16 = std::cmp::max(self.settings_.peer_port_random_low.host(), self.settings_.peer_port_random_high.host());
//|     auto const range = upper - lower;
        let range: i32 = (upper as i32) - (lower as i32);
//|     return tr_port::from_host(lower + tr_rand_int(range + 1U));
        tr_port::from_host((lower as u32).wrapping_add(tr_rand_int((range as u32).wrapping_add(1))) as u16)
//| }
    }
}
//|
//| /* Generate a peer id : "-TRxyzb-" + 12 random alphanumeric
//|    characters, where x is the major version number, y is the
//|    minor version number, z is the maintenance number, and b
//|    designates beta (Azureus-style) */
//| tr_peer_id_t tr_peerIdInit()
//| {
pub fn tr_peerIdInit() -> tr_peer_id_t {
//|     auto peer_id = tr_peer_id_t{};
    let mut peer_id: tr_peer_id_t = Default::default();
//|     auto* it = std::data(peer_id);
    let mut it: usize = 0;
//|
//|     // starts with -TRXXXX-
//|     auto constexpr Prefix = std::string_view{ PEERID_PREFIX };
    let prefix: &[u8] = PEERID_PREFIX;
//|     auto const* const end = it + std::size(peer_id);
    let end: usize = peer_id.len();
//|     it = std::copy_n(std::data(Prefix), std::size(Prefix), it);
    peer_id[it..it + prefix.len()].copy_from_slice(prefix);
    it += prefix.len();
//|
//|     // remainder is randomly-generated characters
//|     auto constexpr Pool = std::string_view{ "0123456789abcdefghijklmnopqrstuvwxyz" };
    let pool: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
//|     auto total = 0;
    let mut total: i32 = 0;
//|     tr_rand_buffer(it, end - it);
    tr_rand_buffer_slice(&mut peer_id[it..]);
//|     while (it + 1 < end)
    while it + 1 < end {
//|     {
//|         int const val = *it % std::size(Pool);
        // [upstream-bug: UB-session-550]
        let val: usize = (peer_id[it] as usize) % pool.len();
//|         total += val;
        total += val as i32;
//|         *it++ = Pool[val];
        peer_id[it] = pool[val];
        it += 1;
//|     }
    }
//|     int const val = total % std::size(Pool) != 0 ? std::size(Pool) - (total % std::size(Pool)) : 0;
    let pool_len = pool.len() as i32;
    let val: usize = if total % pool_len != 0 { (pool_len - total % pool_len) as usize } else { 0 };
//|     *it = Pool[val];
    peer_id[it] = pool[val];
//|
//|     return peer_id;
    peer_id
//| }
}
//|
//| // ---
//|
//| std::vector<tr_torrent_id_t> tr_session::DhtMediator::torrents_allowing_dht() const
//| {
impl tr_session__DhtMediator {
    pub fn torrents_allowing_dht(&self) -> Vec<tr_torrent_id_t> {
//|     auto ids = std::vector<tr_torrent_id_t>{};
        let mut ids: Vec<tr_torrent_id_t> = Vec::new();
//|     auto const& torrents = session_.torrents();
        // SAFETY: session_ outlives this mediator (as upstream). BUG-16b (SESSION-B5): the const overload `torrents__2(&self)` forms only a shared `&tr_session`, so no `&mut tr_session` overlaps the mediator's owner or the caller's borrow.
        let torrents = unsafe { (*self.session_).torrents__2() };
//|
//|     ids.reserve(std::size(torrents));
        ids.reserve(torrents.size());
//|     for (auto const* const tor : torrents)
        for &tor in torrents.iter() {
            #[cfg(test)]
            bug106_hook("dht_walk", self.session_ as usize);
//|     {
//|         if (tor->is_running() && tor->allows_dht())
            // SAFETY: tor is a live torrent of this session (as upstream)
            if unsafe { (*tor).is_running() && (*tor).allows_dht() } {
//|         {
//|             ids.push_back(tor->id());
                // SAFETY: tor is a live torrent of this session (as upstream)
                ids.push(unsafe { (*tor).id() });
//|         }
            }
//|     }
        }
//|
//|     return ids;
        ids
//| }
    }
}
//|
//| tr_sha1_digest_t tr_session::DhtMediator::torrent_info_hash(tr_torrent_id_t id) const
//| {
impl tr_session__DhtMediator {
    pub fn torrent_info_hash(&self, id: tr_torrent_id_t) -> tr_sha1_digest_t {
//|     if (auto const* const tor = session_.torrents().get(id); tor != nullptr)
        // SAFETY: session_ outlives this mediator (as upstream). BUG-16b (SESSION-B5): the const overload `torrents__2(&self)` forms only a shared `&tr_session`, so no `&mut tr_session` overlaps the mediator's owner or the caller's borrow.
        let tor = unsafe { (*self.session_).torrents__2().get(id) };
        if !tor.is_null() {
//|     {
//|         return tor->info_hash();
            // SAFETY: tor is a live torrent of this session (as upstream)
            return unsafe { *(*tor).info_hash() };
//|     }
        }
//|
//|     return {};
        Default::default()
//| }
    }
}
//|
//| void tr_session::DhtMediator::add_pex(tr_sha1_digest_t const& info_hash, tr_pex const* pex, size_t n_pex)
//| {
impl tr_session__DhtMediator {
    // [deviation: session.582] BUG-43b (DHT-UDP-B4): pex is a slice
    pub fn add_pex(&mut self, info_hash: &tr_sha1_digest_t, pex: &[tr_pex]) {
//|     if (auto* const tor = session_.torrents().get(info_hash); tor != nullptr)
        // SAFETY: session_ outlives this mediator (as upstream). BUG-16b (SESSION-B5): the const overload `torrents__2(&self)` forms only a shared `&tr_session`, so no `&mut tr_session` overlaps the mediator's owner or the caller's borrow.
        let tor = unsafe { (*self.session_).torrents__2().get__2(info_hash) };
        if !tor.is_null() {
//|     {
//|         tr_peerMgrAddPex(tor, TR_PEER_FROM_DHT, pex, n_pex);
            // SAFETY: tor is the non-null torrent just found in the session's torrents, on the session thread (BUG-55b).
            unsafe { tr_peerMgrAddPex(&*tor, TR_PEER_FROM_DHT, pex) };
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| std::string tr_session::QueueMediator::store_filename(tr_torrent_id_t id) const
//| {
impl tr_session__QueueMediator<'_> {
    pub fn store_filename(&self, id: tr_torrent_id_t) -> Vec<u8> {
//|     auto const* const tor = session_.torrents().get(id);
        #[cfg(test)]
        bug103_hook("queue_file", self.torrents_ as *const tr_torrents as usize);
        let tor = self.torrents_.get(id);
//|     return tor != nullptr ? tor->store_filename() : std::string{};
        // SAFETY: tor is a live torrent of this session (as upstream)
        if !tor.is_null() { unsafe { (*tor).store_filename() } } else { Vec::new() }
//| }
    }
}
//|
//| // ---
//|
//| bool tr_session::LpdMediator::onPeerFound(std::string_view info_hash_str, tr_address address, tr_port port)
//| {
impl tr_session__LpdMediator {
    pub fn onPeerFound(&mut self, info_hash_str: &[u8], address: tr_address, port: tr_port) -> bool {
//|     auto const digest = tr_sha1_from_string(info_hash_str);
        let Some(digest) = tr_sha1_from_string(info_hash_str) else {
//|     if (!digest)
//|     {
//|         return false;
            return false;
//|     }
        };
//|
//|     tr_torrent* const tor = session_.torrents_.get(*digest);
        // SAFETY: session_ outlives this mediator (as upstream). RW-19c S1: a shared place access to the `torrents_` field only (`get__2` is `&self`), so no `&mut tr_session` is formed through session_; the mediator is invoked from a session-owned object (here a trait-object callback).
        let tor: *mut tr_torrent = unsafe { (*self.session_).torrents_.get__2(&digest) };
//|     if (!tr_isTorrent(tor) || !tor->allows_lpd())
        // SAFETY: tor is null or a live torrent of this session (as upstream)
        if !unsafe { tr_isTorrent_ptr(tor) } || !unsafe { (*tor).allows_lpd() } {
//|     {
//|         return false;
            return false;
//|     }
        }
//|
//|     // we found a suitable peer, add it to the torrent
//|     auto const socket_address = tr_socket_address{ address, port };
        let socket_address = tr_socket_address::new__2(&address, port);
//|     auto const pex = tr_pex{ socket_address };
        let pex = tr_pex::new__2(socket_address, 0);
//|     tr_peerMgrAddPex(tor, TR_PEER_FROM_LPD, &pex, 1U);
        // SAFETY: tor is a live torrent of the session, passed by the LPD mediator on the session thread (BUG-55b).
        unsafe { tr_peerMgrAddPex(&*tor, TR_PEER_FROM_LPD, std::slice::from_ref(&pex)) };
//|     tr_logAddDebugTor(tor, fmt::format("Found a local peer from LPD ({:s})", socket_address.display_name()));
        // [deviation: session.200]
        // SAFETY: tor is a live torrent of this session (as upstream)
        unsafe { tr_logAddDebugTor!(*tor, bformat!("Found a local peer from LPD ({})", shim::B(&socket_address.display_name__2()))) };
//|     return true;
        true
//| }
    }
}
//|
//| std::vector<tr_lpd::Mediator::TorrentInfo> tr_session::LpdMediator::torrents() const
//| {
impl tr_session__LpdMediator {
    pub fn torrents(&self) -> Vec<tr_lpd__Mediator__TorrentInfo> {
//|     auto ret = std::vector<tr_lpd::Mediator::TorrentInfo>{};
        let mut ret: Vec<tr_lpd__Mediator__TorrentInfo> = Vec::new();
//|     ret.reserve(std::size(session_.torrents()));
        // SAFETY: session_ outlives this mediator (as upstream). RW-19b C6s: a shared place access to the `torrents_` field, so no `&mut tr_session` is formed through session_ while the mediator's owner field (or the caller's borrow) is live; the mediator is invoked from a session-owned object (here a trait-object callback).
        let torrents = unsafe { &(*self.session_).torrents_ };
        ret.reserve(torrents.size());
//|     for (auto const* const tor : session_.torrents())
        for &tor in torrents.iter() {
            #[cfg(test)]
            bug106_hook("lpd_walk", self.session_ as usize);
//|     {
//|         auto info = tr_lpd::Mediator::TorrentInfo{};
            let mut info = tr_lpd__Mediator__TorrentInfo {
                info_hash_str: [0u8; 40],
                // SAFETY: tor is a live torrent of this session (as upstream)
                activity: unsafe { (*tor).activity() },
                allows_lpd: false,
                announce_after: 0,
            };
//|         info.info_hash_str = tor->info_hash_string();
            // SAFETY: tor is a live torrent of this session (as upstream)
            info.info_hash_str.copy_from_slice(unsafe { (*tor).info_hash_string().sv() });
//|         info.activity = tor->activity();
            // SAFETY: tor is a live torrent of this session (as upstream)
            info.activity = unsafe { (*tor).activity() };
//|         info.allows_lpd = tor->allows_lpd();
            // SAFETY: tor is a live torrent of this session (as upstream)
            info.allows_lpd = unsafe { (*tor).allows_lpd() };
//|         info.announce_after = tor->lpdAnnounceAt;
            // SAFETY: tor is a live torrent of this session (as upstream)
            info.announce_after = unsafe { (*tor).lpdAnnounceAt };
//|         ret.emplace_back(info);
            ret.push(info);
//|     }
        }
//|     return ret;
        ret
//| }
    }
}
//|
//| void tr_session::LpdMediator::setNextAnnounceTime(std::string_view info_hash_str, time_t announce_after)
//| {
impl tr_session__LpdMediator {
    pub fn setNextAnnounceTime(&mut self, info_hash_str: &[u8], announce_after: i64) {
//|     if (auto digest = tr_sha1_from_string(info_hash_str); digest)
        if let Some(digest) = tr_sha1_from_string(info_hash_str) {
//|     {
//|         if (tr_torrent* const tor = session_.torrents_.get(*digest); tr_isTorrent(tor))
            // SAFETY: session_ outlives this mediator (as upstream). RW-19c S1: a shared place access to the `torrents_` field only (`get__2` is `&self`), so no `&mut tr_session` is formed through session_; the mediator is invoked from a session-owned object (here a trait-object callback).
            let tor: *mut tr_torrent = unsafe { (*self.session_).torrents_.get__2(&digest) };
            // SAFETY: tor is null or a live torrent of this session (moved unsafe: the callee became `unsafe fn`, RS-18)
            if unsafe { tr_isTorrent_ptr(tor) } {
//|         {
//|             tor->lpdAnnounceAt = announce_after;
                // SAFETY: tor is a live torrent of this session (as upstream)
                unsafe { (*tor).lpdAnnounceAt = announce_after };
//|         }
            }
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| std::optional<std::string> tr_session::WebMediator::cookieFile() const
//| {
impl tr_session__WebMediator {
    pub fn cookieFile(&self) -> Option<Vec<u8>> {
//|     auto const path = tr_pathbuf{ session_->configDir(), "/cookies.txt"sv };
        // SAFETY: the pointer is live for the duration of this access (as upstream)
        let path = tr_pathbuf::from_parts(&[unsafe { (*self.session_).configDir() }, b"/cookies.txt"]);
//|
//|     if (!tr_sys_path_exists(path))
        if !tr_sys_path_exists__2(&path, None) {
//|     {
//|         return {};
            return None;
//|     }
        }
//|
//|     return std::string{ path };
        Some(path.sv().to_vec())
//| }
    }
}
//|
//| std::optional<std::string_view> tr_session::WebMediator::userAgent() const
//| {
impl tr_session__WebMediator {
    pub fn userAgent(&self) -> Option<&[u8]> {
//|     return TR_NAME "/" SHORT_VERSION_STRING;
// TR_NAME "/" SHORT_VERSION_STRING via concat! (ruling L, WITHDRAWN session.201)
        Some(concat!("Transmission", "/", crate::tr_short_version_string!()).as_bytes())
//| }
    }
}
//|
//| std::optional<std::string> tr_session::WebMediator::bind_address_V4() const
//| {
impl tr_session__WebMediator {
    pub fn bind_address_V4(&self) -> Option<Vec<u8>> {
//|     if (auto const addr = session_->bind_address(TR_AF_INET); !addr.is_any())
        // SAFETY: the pointer is live for the duration of this access (as upstream)
        let addr = unsafe { (*self.session_).bind_address(TR_AF_INET) };
        if !addr.is_any() {
//|     {
//|         return addr.display_name();
            return Some(addr.display_name__2());
//|     }
        }
//|
//|     return std::nullopt;
        None
//| }
    }
}
//|
//| std::optional<std::string> tr_session::WebMediator::bind_address_V6() const
//| {
impl tr_session__WebMediator {
    pub fn bind_address_V6(&self) -> Option<Vec<u8>> {
//|     if (auto const addr = session_->bind_address(TR_AF_INET6); !addr.is_any())
        // SAFETY: the pointer is live for the duration of this access (as upstream)
        let addr = unsafe { (*self.session_).bind_address(TR_AF_INET6) };
        if !addr.is_any() {
//|     {
//|         return addr.display_name();
            return Some(addr.display_name__2());
//|     }
        }
//|
//|     return std::nullopt;
        None
//| }
    }
}
//|
//| size_t tr_session::WebMediator::clamp(int torrent_id, size_t byte_count) const
//| {
impl tr_session__WebMediator {
    pub fn clamp(&self, torrent_id: i32, byte_count: usize) -> usize {
//|     auto const lock = session_->unique_lock();
        // SAFETY: the pointer is live for the duration of this access (as upstream)
        let lock = unsafe { tr_session::unique_lock(self.session_) };
//|
//|     auto const* const tor = session_->torrents().get(torrent_id);
        // SAFETY: session_ outlives this mediator (as upstream). RW-19b C6s: a shared place access to the `torrents_` field, so no `&mut tr_session` is formed through session_ while the mediator's owner field (or the caller's borrow) is live; the mediator is invoked from a session-owned object (here a trait-object callback). A91 R3: the lookup clones the torrent's bandwidth share out of the table while `lock` is held, and the table's writers (addTorrent, remove) hold the same lock, so the read is serialized against them as upstream's; no byte of the torrent itself is read on this thread.
        let tor = unsafe { (*self.session_).torrents_.bandwidth_share(torrent_id) };
//|     return tor == nullptr ? 0U : tor->bandwidth().clamp(TR_DOWN, byte_count);
        // [deviation: torrents.003] `tor` is the torrent's bandwidth share (None where upstream's tor is null); it drops in the arm, before `lock`
        match tor { None => 0, Some(tor) => tor.clamp(TR_DOWN, byte_count) }
//| }
    }
}
//|
//| std::optional<std::string> tr_session::WebMediator::proxyUrl() const
//| {
impl tr_session__WebMediator {
    pub fn proxyUrl(&self) -> Option<Vec<u8>> {
//|     return session_->settings().proxy_url;
        // SAFETY: the pointer is live for the duration of this access (as upstream)
        unsafe { (*self.session_).settings().proxy_url.clone() }
//| }
    }
}
//|
//| void tr_session::WebMediator::run(tr_web::FetchDoneFunc&& func, tr_web::FetchResponse&& response) const
//| {
impl tr_session__WebMediator {
    pub fn run(&self, func: tr_web__FetchDoneFunc, response: tr_web__FetchResponse) {
//|     session_->run_in_session_thread(std::move(func), std::move(response));
        // SAFETY: session_ is live; run_in_session_thread takes the raw pointer (D-111(a))
        // [deviation: session.603]
        // BUG-15a: the done function and the response (opaque user_data pointer) come from the curl thread and are used only on the session thread
        // SAFETY: nothing else keeps a copy of func or response; the session thread is the only one to touch them from here on, as upstream
        let payload = unsafe { shim::AssertSend::new((func, response)) };
        // SAFETY: session_ is the live session; func and response were moved into the payload and are used only on the session thread, as upstream
        unsafe { tr_session::run_in_session_thread(self.session_, move || { let (mut func, response) = payload.into_inner(); func(&response) }, ()) };
//| }
    }
}
//|
//| time_t tr_session::WebMediator::now() const
//| {
impl tr_session__WebMediator {
    pub fn now(&self) -> i64 {
//|     return tr_time();
        // [deviation: session.601] wall clock for the web deadline (BUG-54)
        // BUG-54: the web shutdown deadline is measured on the wall clock. tr_time() is a cached counter that now_timer_ updates and closeImplPart1 stops, so it froze and the web 10 s deadline never arrived (upstream has the same defect)
        shim::time_now()
//| }
    }
}
//|
//| void tr_sessionFetch(tr_session* session, tr_web::FetchOptions&& options)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionFetch(session: *mut tr_session, options: tr_web__FetchOptions) {
//|     session->fetch(std::move(options));
    // SAFETY: session is the live session passed by the caller (as upstream); raw receiver (D-115(a1))
    unsafe { tr_session::fetch(session, options) };
//| }
}
//|
//| // ---
//|
//| tr_encryption_mode tr_sessionGetEncryption(tr_session const* session)
//| {
pub fn tr_sessionGetEncryption(session: &tr_session) -> tr_encryption_mode {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->encryptionMode();
    session.encryptionMode()
//| }
}
//|
//| void tr_sessionSetEncryption(tr_session* session, tr_encryption_mode mode)
//| {
pub fn tr_sessionSetEncryption(session: &mut tr_session, mode: tr_encryption_mode) {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(mode == TR_ENCRYPTION_PREFERRED || mode == TR_ENCRYPTION_REQUIRED || mode == TR_CLEAR_PREFERRED);
    TR_ASSERT!(mode == TR_ENCRYPTION_PREFERRED || mode == TR_ENCRYPTION_REQUIRED || mode == TR_CLEAR_PREFERRED);
//|
//|     session->settings_.encryption_mode = mode;
    session.settings_.encryption_mode = mode;
//| }
}
//|
//| // ---
//|
//| void tr_session::onIncomingPeerConnection(tr_socket_t fd, void* vsession)
//| {
impl tr_session {
    pub fn onIncomingPeerConnection(fd: tr_socket_t, vsession: *mut c_void) {
//|     auto* session = static_cast<tr_session*>(vsession);
        let session = vsession as *mut tr_session;
//|
//|     if (auto const incoming_info = tr_netAccept(session, fd); incoming_info)
//|     {
        {
            // SAFETY: a shared borrow for the accept; the session is the listener's user data and outlives the call (as upstream); no
            // `&mut tr_session` is formed (RW-19d)
            let incoming_info = unsafe { tr_netAccept(&*session, fd) };
            if incoming_info.is_some() {
//|         auto const& [socket_address, sock] = *incoming_info;
                let (socket_address, sock) = incoming_info.unwrap();
//|         tr_logAddTrace(fmt::format("new incoming connection {} ({})", sock, socket_address.display_name()));
                // [deviation: session.250]
                tr_logAddTrace!(bformat!("new incoming connection {} ({})", sock, shim::B(&socket_address.display_name__2())));
//|         session->addIncoming({ session, socket_address, sock });
                // SAFETY: session is the live session that accepted this connection, as upstream.
                unsafe { tr_session::addIncoming(session, tr_peer_socket::new__2(&*session, &socket_address, sock)) };
//|     }
            }
        }
//| }
    }
}
//|
//| tr_session::BoundSocket::BoundSocket(
//|     struct event_base* evbase,
//|     tr_address const& addr,
//|     tr_port port,
//|     IncomingCallback cb,
//|     void* cb_data)
//|     : cb_{ cb }
//|     , cb_data_{ cb_data }
//|     , socket_{ tr_netBindTCP(addr, port, false) }
//|     , ev_{ event_new(evbase, socket_, EV_READ | EV_PERSIST, &BoundSocket::onCanRead, this) }
//| {
impl tr_session__BoundSocket {
    /// # Safety
    /// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
    // SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
    pub unsafe fn new(evbase: *mut crate::ev_loop::evcompat::event_base, addr: &tr_address, port: tr_port, cb: tr_session__BoundSocket__IncomingCallback, cb_data: *mut c_void) -> Box<Self> {
        let mut this = Box::new(tr_session__BoundSocket {
            cb_: cb,
            cb_data_: cb_data,
            socket_: tr_netBindTCP(addr, port, false),
            // [deviation: session.612] the event_new line: no watch yet; it is registered at the event_add line below (the closure does not hold `this`)
            ev_: None,
        });
//|     if (!is_valid_socket(socket_))
//|     {
        if !is_valid_socket(this.socket_) {
//|         return;
            return this;
//|     }
        }
//|
//|     tr_logAddInfo(
//|         fmt::format(
//|             fmt::runtime(_("Listening to incoming peer connections on {hostport}")),
//|             fmt::arg("hostport", tr_socket_address::display_name(addr, port))));
        // [deviation: session.251]
        tr_logAddInfo!(shim::fmt_runtime(__!(b"Listening to incoming peer connections on {hostport}"), &[("hostport", &shim::B(&tr_socket_address::display_name(addr, port)))]));
//|     event_add(ev_.get(), nullptr);
        // [deviation: session.612] one FdWatch (persistent READ on the base's mio bridge) replaces event_new and event_add; it lives until this BoundSocket drops it
        let (cb, cb_data) = (this.cb_, this.cb_data_ as usize);
        this.ev_ = crate::timer_ev::FdWatch::new(evbase, this.socket_, Box::new(move |fd| tr_session__BoundSocket::onCanRead(fd, cb, cb_data)));
        // [deviation: session.563] a failed registration (null base, or epoll refused the socket) logs an error and gives the inert BoundSocket (socket bound, no callback); upstream never checks the event
        if this.ev_.is_none() {
            tr_logAddError!(bformat!("Couldn't create the listening event for port {}", port.host()));
        }
//| }
        this
    }
}
//|
//| tr_session::BoundSocket::~BoundSocket()
//| {
impl Drop for tr_session__BoundSocket {
    fn drop(&mut self) {
//|     ev_.reset();
        // [deviation: session.612] dropping the FdWatch deregisters the socket from the bridge, before it is closed below; no callback runs after it
        self.ev_ = None;
//|
//|     if (is_valid_socket(socket_))
//|     {
        if is_valid_socket(self.socket_) {
//|         tr_net_close_socket(socket_);
            tr_net_close_socket(self.socket_);
//|         socket_ = TR_BAD_SOCKET;
            self.socket_ = TR_BAD_SOCKET;
//|     }
        }
//| }
    }
}
//|
//| tr_address tr_session::bind_address(tr_address_type type) const noexcept
//| {
impl tr_session {
    pub fn bind_address(&self, r#type: tr_address_type) -> tr_address {
//|     if (type == TR_AF_INET)
//|     {
        if r#type == TR_AF_INET {
//|         // if user provided an address, use it.
//|         // otherwise, use any_ipv4 (0.0.0.0).
//|         return ip_cache_->bind_addr(type);
            // [deviation: session.617] ip_cache_ already taken (BUG-99 OPEN-1); bind_addr holds no data of its own, it is computed from the mediator's settings_bind_addr (session.h:339) which is settings_.bind_address_ipv4, so the same computation runs on the session settings:
// upstream ip-cache.cc:201-205: if (auto const addr = tr_address::from_string(mediator_.settings_bind_addr(type)); addr && type == addr->type) { return *addr; } return tr_address::any(type);
            return match self.ip_cache_.as_ref() {
                Some(c) => c.bind_addr(r#type),
                None => { let addr = tr_address::from_string(&self.settings_.bind_address_ipv4); if addr.is_some() && r#type == addr.as_ref().unwrap().r#type { addr.unwrap() } else { tr_address::any(r#type) } }
            };
//|     }
        }
//|
//|     if (type == TR_AF_INET6)
//|     {
        if r#type == TR_AF_INET6 {
//|         // if user provided an address, use it.
//|         // otherwise, if we can determine which one to use via global_source_address(ipv6) magic, use it.
//|         // otherwise, use any_ipv6 (::).
//|         auto const source_addr = source_address(type);
        let source_addr = self.source_address(r#type);
//|         auto const default_addr = source_addr && source_addr->is_global_unicast() ? *source_addr : tr_address::any(TR_AF_INET6);
        let default_addr = if source_addr.is_some() && source_addr.unwrap().is_global_unicast() { source_addr.unwrap() } else { tr_address::any(TR_AF_INET6) };
//|         return tr_address::from_string(settings_.bind_address_ipv6).value_or(default_addr);
        return tr_address::from_string(&self.settings_.bind_address_ipv6).unwrap_or(default_addr);
//|     }
        }
//|
//|     TR_ASSERT_MSG(false, "invalid type");
        TR_ASSERT_MSG!(false, b"invalid type");
//|     return {};
        return tr_address::new();
//| }
    }
}
//|
//| // ---
//|
//| std::unique_lock<std::recursive_mutex> tr_sessionLock(tr_session const* const session)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionLock(session: *const tr_session) -> shim::RecursiveRawGuard {
//|     return session->unique_lock();
    // SAFETY: session is the live session the caller passed in, as upstream.
    return unsafe { tr_session::unique_lock(session) };
//| }
}
//|
//| // ---
//|
//| tr_variant tr_sessionGetDefaultSettings()
//| {
pub fn tr_sessionGetDefaultSettings() -> tr_variant {
//|     auto ret = tr_variant::make_map();
    let mut ret = tr_variant::make_map(0);
//|     ret.merge(tr_rpc_server::Settings{}.save());
    ret.merge(&tr_variant::new__2(tr_rpc_server__Settings::new().save()));
//|     ret.merge(tr_session_alt_speeds::Settings{}.save());
    ret.merge(&tr_variant::new__2(tr_session_alt_speeds__Settings::new().save()));
//|     ret.merge(tr_session::Settings{}.save());
    ret.merge(&tr_variant::new__2(tr_session__Settings::new().save()));
//|
//|     // TODO(5.0.0): remove this if block
//|     if (auto* const map = ret.get_if<tr_variant::Map>())
//|     {
    {
        let map = ret.get_if::<tr_variant__Map>();
        if map.is_some() {
//|         // N.B. Because `tr_session::Settings::load()` calls
//|         // `tr_session::Settings::fixup_to_preferred_transports()`,
//|         // the defaults of `preferred_transports` essentially
//|         // just repeats `utp_enabled` + `tcp_enabled`.
//|         //
//|         // Erase `preferred_transports` from the defaults to avoid
//|         // overwriting `utp_enabled` and `tcp_enabled` that is set
//|         // by the user.
//|         map->erase(TR_KEY_preferred_transports);
            map.unwrap().erase(TR_KEY_preferred_transports);
//|     }
        }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| tr_variant tr_sessionGetSettings(tr_session const* session)
//| {
pub fn tr_sessionGetSettings(session: &tr_session) -> tr_variant {
//|     auto settings = tr_variant::make_map();
    let mut settings = tr_variant::make_map(0);
//|     settings.merge(session->alt_speeds_.settings().save());
    settings.merge(&tr_variant::new__2(session.alt_speeds_.settings().save()));
//|     settings.merge(session->rpc_server_->settings().save());
    settings.merge(&tr_variant::new__2(session.rpc_server_.as_ref().unwrap().settings().save()));
//|     settings.merge(session->settings_.save());
    settings.merge(&tr_variant::new__2(session.settings_.save()));
//|     tr_variantDictAddInt(&settings, TR_KEY_message_level, tr_logGetLevel());
    tr_variantDictAddInt(Some(&mut settings), TR_KEY_message_level, tr_logGetLevel().0 as i64);
//|     return settings;
    return settings;
//| }
}
//|
//| tr_variant tr_sessionLoadSettings(std::string_view const config_dir, tr_variant const* const app_defaults)
//| {
pub fn tr_sessionLoadSettings(config_dir: &[u8], app_defaults: Option<&tr_variant>) -> tr_variant {
//|     // start with session defaults...
//|     auto settings = tr_sessionGetDefaultSettings();
    let mut settings = tr_sessionGetDefaultSettings();
//|
//|     // ...app defaults (if provided) override session defaults...
//|     if (app_defaults != nullptr && app_defaults->holds_alternative<tr_variant::Map>())
//|     {
    if app_defaults.is_some() && app_defaults.unwrap().holds_alternative::<tr_variant__Map>() {
//|         settings.merge(*app_defaults);
        settings.merge(app_defaults.unwrap());
//|     }
    }
//|
//|     // ...and settings.json (if available) override the defaults
//|     if (auto const filename = fmt::format("{:s}/settings.json", config_dir); tr_sys_path_exists(filename))
//|     {
    {
        // [deviation: session.252]
        let filename = bformat!("{}/settings.json", shim::B(config_dir));
        if tr_sys_path_exists__2(&filename, None) {
//|         if (auto file_settings = tr_variant_serde::json().parse_file(filename))
//|         {
        {
            let mut serde = tr_variant_serde::json();
            let mut file_settings = serde.parse_file(&filename);
            if file_settings.is_some() {
//|             libtransmission::api_compat::convert_incoming_data(*file_settings);
                api_compat::convert_incoming_data(file_settings.as_mut().unwrap());
//|             settings.merge(*file_settings);
                settings.merge(file_settings.as_ref().unwrap());
//|         }
            } else {
                // [deviation: session.565] the parse error is logged (upstream drops it and starts with defaults silently).
                tr_logAddError!(bformat!("Couldn't load '{}': {} ({})", shim::B(&filename), shim::B(serde.error_.message()), serde.error_.code()));
            }
        }
//|     }
    }
    }
//|
//|     return settings;
    return settings;
//| }
}
//|
//| void tr_sessionSaveSettings(tr_session* session, char const* config_dir, tr_variant const& client_settings)
//| {
pub fn tr_sessionSaveSettings(session: &tr_session, config_dir: &[u8], client_settings: &tr_variant) {
//|     using namespace bandwidth_group_helpers;
    // [no-equivalent: using namespace directive; names are qualified below]
//|
//|     TR_ASSERT(client_settings.holds_alternative<tr_variant::Map>());
    TR_ASSERT!(client_settings.holds_alternative::<tr_variant__Map>());
//|
//|     if (!session->mayWriteConfigDir())
    if !session.mayWriteConfigDir() {
//|     {
//|         return;
        return;
//|     }
    }
//|
//|     auto const filename = tr_pathbuf{ config_dir, "/settings.json"sv };
    let config_dir_sv = config_dir;
    let filename = tr_pathbuf::from_parts(&[config_dir_sv, sv!("/settings.json")]);
//|
//|     // from highest to lowest precedence:
//|     // - actual values
//|     // - client settings
//|     // - previous session's settings stored in settings.json
//|     // - built-in defaults
//|     auto settings = tr_sessionGetDefaultSettings();
    let mut settings = tr_sessionGetDefaultSettings();
//|     if (auto file_settings = tr_variant_serde::json().parse_file(filename); file_settings)
//|     {
    {
        let mut serde = tr_variant_serde::json();
        let mut file_settings = serde.parse_file(filename.sv());
        if file_settings.is_some() {
//|         libtransmission::api_compat::convert_incoming_data(*file_settings);
            api_compat::convert_incoming_data(file_settings.as_mut().unwrap());
//|         settings.merge(*file_settings);
            settings.merge(file_settings.as_ref().unwrap());
//|     }
        } else if tr_sys_path_exists__2(&filename, None) {
            // [deviation: session.566] an existing settings.json that does not parse is kept as settings.json.bad before the defaults are written over it (upstream overwrites it silently).
            let bad = tr_pathbuf::from_parts(&[config_dir_sv, sv!("/settings.json.bad")]);
            if tr_sys_path_rename__2(&filename, &bad, None) {
                tr_logAddError!(bformat!("'{}' could not be parsed ({}); it was kept as '{}'", shim::B(filename.sv()), shim::B(serde.error_.message()), shim::B(bad.sv())));
            } else {
                tr_logAddError!(bformat!("'{}' could not be parsed ({}) and could not be renamed to '{}'", shim::B(filename.sv()), shim::B(serde.error_.message()), shim::B(bad.sv())));
            }
        }
    }
//|     settings.merge(client_settings);
    settings.merge(client_settings);
//|     settings.merge(tr_sessionGetSettings(session));
    settings.merge(&tr_sessionGetSettings(session));
//|
//|     // save 'em
//|     libtransmission::api_compat::convert_outgoing_data(settings);
    api_compat::convert_outgoing_data(&mut settings);
//|     tr_variant_serde::json().to_file(settings, filename);
    tr_variant_serde::json().to_file(&settings, filename.sv());
//|
//|     // write bandwidth groups limits to file
//|     bandwidthGroupWrite(session, config_dir);
    bandwidth_group_helpers::bandwidthGroupWrite(session, config_dir_sv);
//| }
}
//|
//| // ---
//|
// BUG-16b (UB-session-551): the early `message-level` read; seam for the regression test
pub(crate) fn apply_early_log_level(settings_map: &tr_variant__Map) {
    let val = settings_map.value_if::<i64>(TR_KEY_message_level);
    if val.is_some() {
        tr_logSetLevel(tr_log_level(val.unwrap() as _));
    }
}
//| struct tr_session::init_data
//| {
//|     init_data(bool message_queuing_enabled_in, std::string_view config_dir_in, tr_variant const& settings_in)
//|         : message_queuing_enabled{ message_queuing_enabled_in }
//|         , config_dir{ config_dir_in }
//|         , settings{ settings_in }
//|     {
impl tr_session__init_data {
    // D-667 ruling 3: the init data is owned (config dir and settings moved in) and `done` replaces done_cv.
    pub fn new(message_queuing_enabled_in: bool, config_dir_in: &[u8], settings_in: tr_variant, done: std::sync::mpsc::Sender<()>) -> Self {
        let this = Self {
            message_queuing_enabled: message_queuing_enabled_in,
            config_dir: config_dir_in.to_vec(),
            settings: settings_in,
            done,
        };
//|     }
        this
    }
}
//|
//|     bool message_queuing_enabled;
// [no-equivalent: field; see struct tr_session__init_data below]
//|     std::string_view config_dir;
// [no-equivalent: field; see struct tr_session__init_data below]
//|     tr_variant const& settings;
// [no-equivalent: field; see struct tr_session__init_data below]
//|
//|     std::condition_variable_any done_cv;
// [no-equivalent: field; see struct tr_session__init_data below]
//| };
pub struct tr_session__init_data {
    pub message_queuing_enabled: bool,
    pub config_dir: Vec<u8>,
    pub settings: tr_variant,
    pub done: std::sync::mpsc::Sender<()>,
}
//|
//| tr_session* tr_sessionInit(std::string_view const config_dir, bool message_queueing_enabled, tr_variant const& client_settings)
//| {
pub fn tr_sessionInit(config_dir: &[u8], message_queueing_enabled: bool, client_settings: &tr_variant) -> *mut tr_session {
    // [deviation: session.613] BUG-89: the body is tr_sessionInitWithRPCCallback's, with no RPC callback
    tr_sessionInitWithRPCCallback(config_dir, message_queueing_enabled, client_settings, None, std::ptr::null_mut())
}
// [deviation: session.613] BUG-89 (UB-daemon-002): tr_sessionInit that also takes the RPC callback pair and hands it to
// the session constructor, so the callback is in place before the RPC server can answer (it is started by setSettings
// in initImpl on the session thread; the constructor posts a start only for a direct tr_session::new with rpc-enabled,
// after rpc_server_ is stored, BUG-112); upstream callers can only call tr_sessionSetRPCCallback after tr_sessionInit returned. Storing `user_data`
// dereferences nothing; the callback receives it as given.
pub fn tr_sessionInitWithRPCCallback(config_dir: &[u8], message_queueing_enabled: bool, client_settings: &tr_variant, rpc_func: tr_rpc_func, rpc_func_user_data: *mut c_void) -> *mut tr_session {
//|     using namespace bandwidth_group_helpers;
    // [no-equivalent: using namespace directive; names are qualified below]
//|
//|     TR_ASSERT(client_settings.holds_alternative<tr_variant::Map>());
    TR_ASSERT!(client_settings.holds_alternative::<tr_variant__Map>());
//|
//|     tr_timeUpdate(time(nullptr));
    tr_timeUpdate(shim::time_now());
//|
//|     // settings order of precedence from highest to lowest:
//|     // - client settings
//|     // - previous session's values in settings.json
//|     // - hardcoded defaults
//|     auto settings = tr_sessionLoadSettings(config_dir);
    let mut settings = tr_sessionLoadSettings(config_dir, None);
//|     settings.merge(client_settings);
    settings.merge(client_settings);
//|
//|     // if logging is desired, start it now before doing more work
//|     if (auto const* settings_map = settings.get_if<tr_variant::Map>(); settings_map != nullptr)
//|     {
    {
        let settings_map = settings.get_if::<tr_variant__Map>();
        if settings_map.is_some() {
//|         if (auto const val = settings_map->value_if<bool>(TR_KEY_message_level))
//|         {
            {
                // [upstream-bug: UB-session-551]
                // BUG-16b: the early level read is a function so a test can observe it (the bool accessor skipped levels 2-6)
//|             tr_logSetLevel(static_cast<tr_log_level>(*val));
                apply_early_log_level(settings_map.unwrap());
//|         }
            }
//|     }
        }
    }
//|
//|     // initialize the bare skeleton of the session object
//|     auto* const session = new tr_session{ config_dir, tr_variant::make_map() };
    // [deviation: session.613] BUG-89: the constructor also receives the RPC callback pair
    // [deviation: session.619] BUG-101: the constructor returns its own raw pointer (the one its timers hold), no Box round trip
    let session = tr_session::new_with_rpc_func(config_dir, &tr_variant::make_map(0), rpc_func, rpc_func_user_data);
    // [deviation: session.639] BUG-101 (H1): upstream's `bandwidthGroupRead(session, config_dir);` call (session.cc:608) moved into the session-thread closure below, before initImpl's head (see there)
//|     bandwidthGroupRead(session, config_dir);
//|
//|     // run initImpl() in the libtransmission thread
//|     auto data = tr_session::init_data{ message_queueing_enabled, config_dir, settings };
    // D-667 ruling 3: the settings are moved into the init data, which moves into the session-thread closure.
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
    let data = tr_session__init_data::new(message_queueing_enabled, config_dir, settings, done_tx);
//|     auto lock = session->unique_lock();
    // SAFETY: session is the live session created above and is not yet shared with the session thread.
    let lock = unsafe { tr_session::unique_lock(session) };
//|     session->run_in_session_thread([&session, &data]() { session->initImpl(data); });
    let session_p = SessionPtr::new(session);
    // SAFETY: session is live: it is closed only by its owner, after this function returned.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            let session = session_p.get();
            // BUG-109 test hook H2 (test builds only): a test's closure runs first (the I1 case panics here)
            #[cfg(test)]
            init_hooks::run(&data.config_dir);
            // [deviation: session.610] initImpl = head, then the blocklist load, the version log, setSettings and
            // tr_utp_init on this root, under the head's guard.
            // [deviation: session.639] BUG-101 (H1): upstream calls bandwidthGroupRead on the constructing thread, after the
            // constructor returned (session.cc:608), i.e. after the session thread was spawned and the timers armed. Here it runs
            // first on the session thread, before initImpl's head, under the session lock (getBandwidthGroup's contract; the
            // constructing thread's guard is dropped before it waits, so this blocks only until then). Its writes to
            // `bandwidth_groups_` are then serialized with every timer callback and RPC call, which also run on the session
            // thread; they are not ordered before them (a timer may have run first, as it can in upstream; the RPC start is posted by setSettings in this same closure, after the read: BUG-112).
            // SAFETY: session is the live Box::into_raw root and, on the session thread, no other reference to it is live
            // during initImpl; bandwidthGroupRead runs under the session lock taken here and getBandwidthGroup borrows only the
            // `bandwidth_groups_` and `top_bandwidth_` field places (RW-19d), its guard dropped before the head takes its own;
            // the head's `&mut` ends with its statement, the blocklist load borrows only the `blocklists_` field
            // (`blocklist_dir_` shared), setSettings takes the raw root, and tr_utp_init only stores the root's address, as upstream
            unsafe {
                let groups_lock = tr_session::unique_lock(session);
                bandwidth_group_helpers::bandwidthGroupRead(session, &data.config_dir);
                drop(groups_lock);
                let lock = (*session).initImpl_head(&data);
                // [deviation: session.610] RW-19b S3a (item 35): initImpl's blocklist load and version log, on the root,
                // so no `&mut tr_session` is protected across the load's emit (the peer manager's observer).
                // [deviation: session.253]
                let blocklist_enabled_now = (*session).blocklist_enabled();
                // [deviation: blocklist.108] RW-19b S3b (item 35b): the quiet load, then its emit with only
                // `&Blocklists` live.
                (*session).blocklists_.load_quiet(&(*session).blocklist_dir_, blocklist_enabled_now);
                (*session).blocklists_.emit_changed();
                // [deviation: session.255]
                tr_logAddInfo!(shim::fmt_runtime(__!(b"Transmission version {version} starting"), &[("version", &shim::B(LONG_VERSION_STRING))]));
                tr_session::setSettings(session, &data.settings, true);
                tr_utp_init(session);
                drop(lock);
            }
            // initImpl's steps are done: its lock guard is dropped and no `&mut` is live before the waiter is woken.
            let _ = data.done.send(());
        }, ());
    }
//|     data.done_cv.wait(lock); // wait for the session to be ready
    // [deviation: session.501] condition_variable_any::wait(lock) is an mpsc channel (D-667 ruling 3): the session lock
    // is released, then this thread blocks until `done` is sent after initImpl returned; no reference to the session is held here.
    drop(lock);
    // [deviation: session.630] BUG-109 (folded in): `done` is dropped unsent only if initImpl's closure was refused or
    // unwound (a panic on the session thread: in production the process has aborted); upstream's wait has no such case.
    // Debug builds abort; release builds return the session as before (the function has no error return)
    let done = done_rx.recv().is_ok();
    TR_ASSERT_MSG!(done, b"tr_sessionInit: initImpl's closure was dropped without running to its end");
//|
//|     return session;
    return session;
//| }
}
//|
//| void tr_session::on_now_timer()
//| {
impl tr_session {
    // [deviation: session.553]
    // SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
    pub unsafe fn on_now_timer(this: *mut tr_session) {
//|     TR_ASSERT(now_timer_);
        // SAFETY: `this` is the live session (raw receiver, D-081/D-115(a1)); the timer callback holds no `&mut tr_session`
        TR_ASSERT!(unsafe { (*this).now_timer_.is_some() });
//|     auto const now = std::chrono::system_clock::now();
        let now = shim::system_clock::now();
//|
//|     // tr_session upkeep tasks to perform once per second
//|     tr_timeUpdate(std::chrono::system_clock::to_time_t(now));
        tr_timeUpdate(shim::system_clock::to_time_t(now));
//|     alt_speeds_.check_scheduler();
        // [deviation: session_alt_speeds.009] decide on the field, then apply on the field's raw place (RW-19b S1, item 32)
        // SAFETY: as above; field place expressions, no `&mut tr_session` is formed; the decide `&mut` ends with its statement, and set_active__2 takes the field's raw pointer across the mediator, which may re-enter the session (re-entry path, Miri list)
        unsafe {
            let d = (*this).alt_speeds_.check_scheduler_decide_();
            if let Some(a) = d {
                tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*this).alt_speeds_), a, tr_session_alt_speeds__ChangeReason::Scheduler, false);
            }
        };
//|
//|     // set the timer to kick again right after (10ms after) the next second
//|     auto const target_time = std::chrono::time_point_cast<std::chrono::seconds>(now) + 1s + 10ms;
        // [gap: chrono time_point_cast]
        // [deviation: session.500]
        let target_time = shim::time_point::<shim::system_clock>::new(shim::duration_cast::<shim::seconds>(now.time_since_epoch())) + seconds(1) + milliseconds(10);
//|     auto target_interval = target_time - now;
        let mut target_interval = target_time - now;
//|     if (target_interval < 100ms)
//|     {
        if target_interval < milliseconds(100) {
//|         target_interval += 1s;
            target_interval += nanoseconds::from(seconds(1));
//|     }
        }
//|     now_timer_->set_interval(std::chrono::duration_cast<std::chrono::milliseconds>(target_interval));
        // SAFETY: as above
        unsafe { (*this).now_timer_.as_mut().unwrap().set_interval(shim::duration_cast::<milliseconds>(target_interval)) };
//| }
    }
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace queue_helpers
//| {
mod queue_helpers {
    use super::*;
//| std::vector<tr_torrent*> get_next_queued_torrents(tr_torrents& torrents, tr_direction dir, size_t num_wanted)
//| {
    // [deviation: session.623] RW-19d: `&tr_torrents`; the body only reads (get_matching is const)
    pub fn get_next_queued_torrents(torrents: &tr_torrents, dir: tr_direction, mut num_wanted: usize) -> Vec<*mut tr_torrent> {
//|     TR_ASSERT(tr_isDirection(dir));
        TR_ASSERT!(tr_isDirection(dir));
//|
//|     auto candidates = torrents.get_matching([dir](auto const* const tor) { return tor->is_queued(dir); });
        #[cfg(test)]
        let table = torrents as *const tr_torrents as usize;
        let mut candidates = torrents.get_matching(Box::new(move |tor: *const tr_torrent| {
            #[cfg(test)]
            bug103_hook("queue_candidates", table);
            // SAFETY: tor is a live torrent of the container being filtered, as upstream.
            unsafe { (*tor).is_queued(dir) }
        }));
//|
//|     // find the best n candidates
//|     num_wanted = std::min(num_wanted, std::size(candidates));
        num_wanted = std::cmp::min(num_wanted, candidates.len());
//|     if (num_wanted < candidates.size())
//|     {
        if num_wanted < candidates.len() {
//|         std::partial_sort(
//|             std::begin(candidates),
//|             std::begin(candidates) + num_wanted,
//|             std::end(candidates),
//|             tr_torrent::CompareQueuePosition);
            // [deviation: session.550] std::partial_sort becomes a full sort_unstable_by: the selected prefix is the same; the tie order is unspecified in both.
            // [gap: stl partial_sort]
            // [deviation: session.558] queue positions can tie, so the full sort stays (select_nth would change the tie order); one Ordering from the two comparator calls: (b<a).cmp(a<b) is Less/Greater/Equal exactly as the old chain
            candidates.sort_unstable_by(|a, b| {
                tr_torrent::CompareQueuePosition.operator_call(*b, *a).cmp(&tr_torrent::CompareQueuePosition.operator_call(*a, *b))
            });
//|         candidates.resize(num_wanted);
            candidates.truncate(num_wanted);
//|     }
        }
//|
//|     return candidates;
        return candidates;
//| }
    }
//| } // namespace queue_helpers
}
//| } // namespace
//|
//| size_t tr_session::count_queue_free_slots(tr_direction dir) const noexcept
//| {
impl tr_session {
    pub fn count_queue_free_slots(&self, dir: tr_direction) -> usize {
//|     if (!queueEnabled(dir))
//|     {
        if !self.queueEnabled(dir) {
//|         return std::numeric_limits<size_t>::max();
            return usize::MAX;
//|     }
        }
//|
//|     auto const max = queueSize(dir);
        let max = self.queueSize(dir);
//|     auto const activity = dir == TR_UP ? TR_STATUS_SEED : TR_STATUS_DOWNLOAD;
        let activity = match dir { TR_UP => TR_STATUS_SEED, _ => TR_STATUS_DOWNLOAD };
//|
//|     // count how many torrents are active
//|     auto active_count = size_t{};
        let mut active_count = 0usize;
//|     auto const stalled_enabled = queueStalledEnabled();
        let stalled_enabled = self.queueStalledEnabled();
//|     auto const stalled_if_idle_for_n_seconds = queueStalledMinutes() * 60;
        let stalled_if_idle_for_n_seconds = self.queueStalledMinutes().wrapping_mul(60);
//|     auto const now = tr_time();
        let now = tr_time();
        // [upstream-bug: UB-session-555] upstream walks `torrents()` here, in onQueueTimer and in onSaveTimer without the session lock (session.cc:665-750)
        // [deviation: session.627] BUG-103: the walk of `torrents_` holds the session lock (upstream takes none): the daemon's watch-dir add pushes to the table from another thread under that lock, and a reallocation under an unlocked walk is a use after free. The lock is recursive and nothing below takes another lock or waits on another thread.
        let _lock = self.session_lock();
//|     for (auto const* const tor : torrents())
//|     {
        for tor in self.torrents__2().iter().copied().inspect(|_| {
            #[cfg(test)]
            bug103_hook("queue_count", &self.torrents_ as *const tr_torrents as usize);
        }) {
//|         // is it the right activity?
//|         if (activity != tor->activity())
//|         {
            // SAFETY: tor is a live torrent of the session's container, as upstream.
            if activity != unsafe { (*tor).activity() } {
//|             continue;
                continue;
//|         }
            }
//|
//|         // is it stalled?
//|         if (stalled_enabled)
//|         {
            if stalled_enabled {
//|             auto const idle_seconds = tor->idle_seconds(now);
                // SAFETY: tor is a live torrent of the session's container, as upstream.
                let idle_seconds = unsafe { (*tor).idle_seconds(now) };
//|             if (idle_seconds && *idle_seconds >= stalled_if_idle_for_n_seconds)
//|             {
                if idle_seconds.is_some_and(|n| n >= stalled_if_idle_for_n_seconds) {
//|                 continue;
                    continue;
//|             }
                }
//|         }
            }
//|
//|         ++active_count;
            active_count = active_count.wrapping_add(1);
//|
//|         /* if we've reached the limit, no need to keep counting */
//|         if (active_count >= max)
//|         {
            if active_count >= max {
//|             return 0;
                return 0;
//|         }
            }
//|     }
        }
//|
//|     return max - active_count;
        return max.wrapping_sub(active_count);
//| }
    }
}
//|
//| void tr_session::on_queue_timer()
//| {
impl tr_session {
    // [deviation: session.553]
    // SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
    pub unsafe fn on_queue_timer(this: *mut tr_session) {
//|     using namespace queue_helpers;
        // [no-equivalent: using namespace directive; names are qualified below]
//|
//|     for (auto const dir : { TR_UP, TR_DOWN })
//|     {
        for dir in [TR_UP, TR_DOWN].iter().copied() {
//|         if (!queueEnabled(dir))
//|         {
            // SAFETY: `this` is the live session (raw receiver, D-081/D-115(a1)); no `&mut tr_session` is live across tr_torrentStartNow or the callback (re-entry paths)
            if !unsafe { (*this).queueEnabled(dir) } {
//|             continue;
                continue;
//|         }
            }
//|
//|         auto const n_wanted = count_queue_free_slots(dir);
            // SAFETY: as above
            let n_wanted = unsafe { (*this).count_queue_free_slots(dir) };
//|
//|         for (auto* tor : get_next_queued_torrents(torrents(), dir, n_wanted))
//|         {
            // [deviation: session.614] BUG-92: the candidates are kept as ids; each is looked up in the table before its start and
            // again after it (a start may free the torrent), and a torrent that is gone gets no start and no callback
            // [deviation: session.623] a shared place borrow of the torrents_ field instead of the non-const torrents() accessor
            // SAFETY: as above; the `&tr_torrents` is a temporary shared place borrow of the field (RW-19b C6s, RW-19d) that ends
            // when the candidate vector is built; each candidate is a live table pointer, read for its id only; the table read
            // runs under the session lock, which excludes the off-thread push (addTorrent)
            // [deviation: session.627] BUG-103: the candidate walk holds the session lock (the lock ends with the vector, before any start or callback)
            let ids = unsafe {
                let _lock = (*this).session_lock();
                queue_helpers::get_next_queued_torrents(&(*this).torrents_, dir, n_wanted).iter().map(|&t| (*t).id()).collect::<Vec<_>>()
            };
            for id in ids {
//|             tr_torrentStartNow(tor);
                // SAFETY: as above; the table pointer is live (looked up on the session thread) and unreferenced; the start
                // may free it (a completeness callback, BUG-86), so it is looked up again after the start; each table lookup
                // runs under the session lock, which excludes the off-thread push (addTorrent)
                // [deviation: session.627] BUG-103: each of the two lookups holds the session lock for its own read (neither guard spans the start)
                let tor = unsafe {
                    let t = {
                        let _lock = (*this).session_lock();
                        (*this).torrents_.get(id)
                    };
                    if t.is_null() {
                        continue;
                    }
                    tr_torrentStartNow(t);
                    let _lock = (*this).session_lock();
                    (*this).torrents_.get(id)
                };
                if tor.is_null() {
                    continue;
                }
//|
//|             if (queue_start_callback_ != nullptr)
//|             {
                // SAFETY: as above
                if let Some((cb, ud)) = unsafe { (*this).queue_start_callback_ } {
//|                 queue_start_callback_(this, tor, queue_start_user_data_);
                    cb(this, tor, ud);
//|             }
                }
//|         }
            }
//|     }
        }
//| }
    }
}
//|
//| // Periodically save the .resume files of any torrents whose
//| // status has recently changed. This prevents loss of metadata
//| // in the case of a crash, unclean shutdown, clumsy user, etc.
//| void tr_session::on_save_timer()
//| {
impl tr_session {
    // [deviation: session.553]
    // SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
    pub unsafe fn on_save_timer(this: *mut tr_session) {
//|     if (!mayWriteConfigDir())
//|     {
        // SAFETY: `this` is the live session (raw receiver, D-081/D-115(a1)); no `&mut tr_session` is live across save_resume_file (re-entry path)
        if !unsafe { (*this).mayWriteConfigDir() } {
//|         return;
            return;
//|     }
        }
//|
//|     for (auto* const tor : torrents())
//|     {
        // [deviation: session.554] the range-for runs over a snapshot of the torrent pointers (as session.551), so the loop body does not borrow the container while save_resume_file re-enters the session.
        // SAFETY: as above; the `&tr_torrents` is a temporary place borrow of the field (RW-19b C6s) that ends with the snapshot; the
        // snapshot is taken under the session lock, which excludes the off-thread push (addTorrent)
        // [deviation: session.627] BUG-103: the snapshot holds the session lock (the lock ends with the snapshot, before any save)
        let torrents: Vec<*mut tr_torrent> = unsafe {
            let _lock = (*this).session_lock();
            (*this).torrents_.iter().copied().inspect(|_| {
                #[cfg(test)]
                bug103_hook("save_walk", &(*this).torrents_ as *const tr_torrents as usize);
            }).collect()
        };
        for tor in torrents {
//|         tor->save_resume_file();
            // SAFETY: tor is a live torrent of the session's container, as upstream.
            unsafe { (*tor).save_resume_file() };
//|     }
        }
//|
//|     stats().save_if_dirty();
        // [deviation: session.623] the session_stats_ field by place instead of the non-const stats() accessor (RW-19d)
        // SAFETY: as above; only the session_stats_ field is borrowed (`&mut`, for its dirty flag)
        unsafe { (*this).session_stats_.save_if_dirty() };
//|     torrent_queue().to_file();
        // SAFETY: as above; the QueueMediator's id lookups in `torrents_` run under the session lock, which excludes the off-thread push (addTorrent)
        // [deviation: session.627] BUG-103: the queue file's id lookups in `torrents_` hold the session lock
        unsafe {
            let _lock = (*this).session_lock();
            (*this).torrent_queue_.to_file(&tr_session__QueueMediator::new(&(*this).config_dir_, &(*this).torrents_))
        };
//| }
    }
}
//|
//| void tr_session::initImpl(init_data& data)
//| {
impl tr_session {
    // [deviation: session.610] initImpl ends after tr_logSetQueueEnabled: it returns its lock guard, and the caller (the
    // session-thread closure of tr_sessionInit) runs the blocklist load, the version log, setSettings and tr_utp_init on
    // the Box::into_raw root under that guard, then drops it, so no `&mut tr_session` is live across the blocklist emit
    // or setSettings__2, and the utp user data is the root (RW-19b S3a, item 35).
    pub fn initImpl_head(&mut self, data: &tr_session__init_data) -> crate::shim::RecursiveRawGuard {
//|     auto lock = unique_lock();
        let lock = self.session_lock();
//|     TR_ASSERT(am_in_session_thread());
        TR_ASSERT!(self.am_in_session_thread());
//|
//|     auto const& settings = data.settings;
        let settings = &data.settings;
//|     TR_ASSERT(settings.holds_alternative<tr_variant::Map>());
        TR_ASSERT!(settings.holds_alternative::<tr_variant__Map>());
//|
//|     tr_logAddTrace(fmt::format("tr_sessionInit: the session's top-level bandwidth object is {}", fmt::ptr(&top_bandwidth_)));
        // [deviation: session.254]
        tr_logAddTrace!(bformat!("tr_sessionInit: the session's top-level bandwidth object is {:p}", &self.top_bandwidth_ as *const tr_bandwidth));
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|     /* Don't exit when writing on a broken socket */
//|     (void)signal(SIGPIPE, SIG_IGN);
        // SAFETY: installing SIG_IGN for SIGPIPE has no memory effects on the session, as upstream.
        let _ = unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) };
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     tr_logSetQueueEnabled(data.message_queuing_enabled);
        tr_logSetQueueEnabled(data.message_queuing_enabled);
//|
//|     blocklists_.load(blocklist_dir_, blocklist_enabled());
        // [deviation: session.610] RW-19b S3a (item 35): the blocklist load runs in tr_sessionInit's session-thread
        // closure, on the root pointer, right after this head returns: its emit reaches the peer manager's observer,
        // which reads the session through stored pointers, so no `&mut tr_session` may be protected across it.
//|
//|     tr_logAddInfo(
//|         fmt::format(fmt::runtime(_("Transmission version {version} starting")), fmt::arg("version", LONG_VERSION_STRING)));
        // [deviation: session.610] the version log runs in the same closure, right after the blocklist load (order kept).
//|
//|     setSettings(settings, true);
//|
//|     tr_utp_init(this);
        // [deviation: session.610] setSettings(settings, true) and tr_utp_init run in tr_sessionInit's session-thread
        // closure, on the root pointer, after the blocklist load and the version log, before the head's guard is dropped.
//|
//|     /* cleanup */
//|     data.done_cv.notify_one();
        // [deviation: session.501] `done` is sent by the session-thread closure in tr_sessionInit after initImpl's steps have
        // run, i.e. after this lock guard and every `&mut` of the session have ended (upstream's waiter reacquires the lock).
        lock
//| }
    }
}
//|
// [RW-18 test hook] (A75, D-8130): test builds record the side effects of setSettings__2, in order, for the
// table test tests/rw18_regress.rs (sessions whose config dir contains "rw18-" only); other builds expand to nothing.
macro_rules! rw18_trace {
    ($tag:expr, $($fmt:tt)*) => {
        #[cfg(test)]
        rw18_trace::push(&$tag, format!($($fmt)*));
    };
}
#[cfg(test)]
pub(crate) mod rw18_trace {
    use std::sync::Mutex;
    static TRACE: Mutex<Vec<(Vec<u8>, String)>> = Mutex::new(Vec::new());
    pub(crate) fn push(config_dir: &[u8], step: String) {
        if config_dir.windows(5).any(|w| w == b"rw18-") {
            TRACE.lock().unwrap_or_else(|e| e.into_inner()).push((config_dir.to_vec(), step));
        }
    }
    // the steps recorded for the session with this config dir since the last take
    pub(crate) fn take(config_dir: &[u8]) -> Vec<String> {
        let mut all = TRACE.lock().unwrap_or_else(|e| e.into_inner());
        let (mine, rest): (Vec<_>, Vec<_>) = all.drain(..).partition(|(d, _)| d == config_dir);
        *all = rest;
        mine.into_iter().map(|(_, s)| s).collect()
    }
}
//| void tr_session::setSettings(tr_variant const& settings, bool force)
//| {
impl tr_session {
    // [deviation: session.611] raw receiver: setSettings__2, the alt-speeds load and the rpc server load reach the session
    // through stored pointers (mediators, observers, callbacks), so no `&mut tr_session` is held across them.
    /// # Safety
    /// `this` must point at the live session, on the session thread, with no reference to it live across the call.
    // SAFETY: the caller upholds the `# Safety` contract above
    pub unsafe fn setSettings(this: *mut tr_session, settings: &tr_variant, force: bool) {
        // SAFETY: `this` is the live session (fn contract); every access below is a raw place or a statement-scoped
        // borrow (am_in_session_thread `&`, the alt_speeds_ field pointer, the rpc_server_ box), none of the whole
        // session across the re-entrant calls
        unsafe {
//|     TR_ASSERT(am_in_session_thread());
        TR_ASSERT!((*this).am_in_session_thread());
//|     TR_ASSERT(settings.holds_alternative<tr_variant::Map>());
        TR_ASSERT!(settings.holds_alternative::<tr_variant__Map>());
//|
//|     setSettings(tr_session::Settings{ settings }, force);
        tr_session::setSettings__2(this, tr_session__Settings::new__2(settings), force);
//|
//|     // delegate loading out the other settings
//|     alt_speeds_.load(tr_session_alt_speeds::Settings{ settings });
        tr_session_alt_speeds::load(std::ptr::addr_of_mut!((*this).alt_speeds_), tr_session_alt_speeds__Settings::new__2(settings));
//|     rpc_server_->load(tr_rpc_server::Settings{ settings });
        // [deviation: rpc_server.266] BUG-21 (A05-B8): load returns want_start and the server is started after its `&mut` ended
        let rpc_server = (*this).rpc_server_.as_deref_mut().unwrap();
        if rpc_server.load(tr_rpc_server__Settings::new__2(settings)) {
            rpc_server.start();
        }
        }
//| }
    }
//|
    // [deviation: session.302] refreshes the NUL-terminated copies of the directories, the blocklist URL and the script
    // filenames from settings_ (D-111(b)); called wherever settings_ is replaced (setSettings__2).
    fn refresh_c_str_copies(&mut self) {
        self.download_dir_c_ = shim::c_str(&self.settings_.download_dir);
        self.incomplete_dir_c_ = shim::c_str(&self.settings_.incomplete_dir);
        self.blocklist_url_c_ = shim::c_str(&self.settings_.blocklist_url);
        self.script_c_ = ScriptSlot::from_settings(&self.settings_);
    }
    // RW-18 (A75, D-8130): the steps of setSettings__2 that touch only the session's own fields run as `&mut self`
    // methods; setSettings__2 calls them between the re-entrant calls, in upstream order, and no `&mut tr_session` from
    // them is live across a re-entrant call. Each names the upstream lines it implements (those lines stay in place in
    // setSettings__2).

    // `std::swap(settings_, settings_in)` plus the owned `new_settings`/`old_settings` copies ([deviation: session.300],
    // [deviation: session.302]); returns (new, old).
    fn swap_settings(&mut self, settings_in: tr_session__Settings) -> (tr_session__Settings, tr_session__Settings) {
        let old_settings = std::mem::replace(&mut self.settings_, settings_in);
        self.refresh_c_str_copies();
        (self.settings_.clone(), old_settings)
    }

    // `local_peer_port = force && settings_.peer_port_random_on_start ? randomPort() : new_settings.peer_port` and the
    // `local_peer_port_`/`advertised_peer_port_` update; returns (local_peer_port, port_changed).
    fn apply_peer_port(&mut self, new_settings: &tr_session__Settings, force: bool) -> (tr_port, bool) {
        let local_peer_port = if force && self.settings_.peer_port_random_on_start { self.randomPort() } else { new_settings.peer_port };
        let mut port_changed = false;
        if force || self.local_peer_port_ != local_peer_port {
            self.local_peer_port_ = local_peer_port;
            self.advertised_peer_port_ = local_peer_port;
            port_changed = true;
        }
        (local_peer_port, port_changed)
    }

    // `bound_ipvN_.emplace(event_base(), addr, local_peer_port_, &tr_session::onIncomingPeerConnection, this)` for one
    // family. `addr` is computed by the caller (bind_address reads the session through the ip cache's mediator, so it
    // runs before this `&mut self`); `cb_data` is the caller's raw session pointer, stored as the listener's callback
    // argument exactly as before (upstream `this`). BoundSocket::new and the old socket's drop do not reach the session.
    // [deviation: session.564] emplace order: the old listener is dropped before the new one binds (a plain assignment binds first and fails with EADDRINUSE on the same port).
    fn emplace_listener(&mut self, family: tr_address_type, addr: &tr_address, cb_data: *mut c_void) {
        let ev_base = self.event_base();
        let port = self.local_peer_port_;
        let slot = if family == TR_AF_INET { &mut self.bound_ipv4_ } else { &mut self.bound_ipv6_ };
        *slot = None;
        // SAFETY: ev_base is the session thread's live event base; cb_data is the live session, used only by the
        // listener's callback on the session thread after this call (as upstream)
        *slot = Some(unsafe { tr_session__BoundSocket::new(ev_base, addr, port, tr_session::onIncomingPeerConnection, cb_data) });
    }

    // `bound_ipv4_.reset(); bound_ipv6_.reset();`
    fn drop_listeners(&mut self) {
        self.bound_ipv4_ = None;
        self.bound_ipv6_ = None;
    }

    // `!udp_core_ || force || addr_changed || port_changed || utp_changed` and `udpPort()`: the port when the UDP core
    // is to be rebuilt.
    fn udp_core_rebuild_port(&self, changed: bool) -> Option<tr_port> {
        (self.udp_core_.is_none() || changed).then(|| self.udpPort())
    }

    // `force || !dht_ || port_changed || addr_changed || dht_enabled changed` and the arguments of tr_dht::create:
    // `advertisedPeerPort(), udp_core_->socket4(), udp_core_->socket6()`.
    fn dht_create_args(&self, changed: bool) -> Option<(tr_port, tr_socket_t, tr_socket_t)> {
        if !(changed || self.dht_.is_none()) {
            return None;
        }
        let udp_core = self.udp_core_.as_deref().unwrap();
        Some((self.advertisedPeerPort(), udp_core.socket4(), udp_core.socket6()))
    }

    // `verifier_->set_sleep_per_seconds_during_verify(val)` (when changed or forced) and `update_bandwidth(TR_UP);
    // update_bandwidth(TR_DOWN);` (the verifier and the bandwidth node do not reach the session).
    fn apply_verify_and_bandwidth(&mut self, new_settings: &tr_session__Settings, old_settings: &tr_session__Settings, force: bool) {
        if force || new_settings.sleep_per_seconds_during_verify != old_settings.sleep_per_seconds_during_verify {
            rw18_trace!(self.config_dir_, "verify_sleep={:?}", new_settings.sleep_per_seconds_during_verify);
            self.verifier_.as_deref().unwrap().set_sleep_per_seconds_during_verify(new_settings.sleep_per_seconds_during_verify);
        }
        self.update_bandwidth(TR_UP);
        self.update_bandwidth(TR_DOWN);
        rw18_trace!(self.config_dir_, "bandwidth");
    }

    // RW-18 (A75, D-8130): the one v4/v6 listener helper of setSettings__2: `auto const addr = bind_address(type);` then
    // the emplace. Raw receiver: bind_address reaches the session again through the ip cache's mediator (a read), so it
    // runs under a shared `&tr_session` that ends before emplace_listener takes `&mut`.
    // SAFETY: the caller passes the live session and holds no reference into it (D-115(a2))
    unsafe fn rebind_listener(this: *mut tr_session, family: tr_address_type) {
        // SAFETY: `this` is the live session; the shared borrow ends with the call (the mediator only reads)
        let addr = unsafe { (*this).bind_address(family) };
        // SAFETY: `this` is the live session; no other reference into it is live, and emplace_listener does not reach the session again
        unsafe { (*this).emplace_listener(family, &addr, this as *mut c_void) };
    }
//| void tr_session::setSettings(tr_session::Settings&& settings_in, bool force)
//| {
    // [deviation: session.604] BUG-16b (SESSION-B5): setSettings__2 and setDefaultTrackers__raw take a raw `*mut tr_session` receiver (upstream: `&mut self`), so no `&mut tr_session` is live across re-entrant calls.
    // BUG-16b (SESSION-B5): raw receiver. Re-entry paths below: ip_cache_ update_addr (fetch through the mediator), setDefaultTrackers/announcer, tr_sessionSetPortForwardingEnabled, tr_udp_core::new, lpd/dht create (all reach the session through their mediators), so no `&mut tr_session` is live across them.
    // RW-18 (A75, D-8130): the field-only steps are the `&mut self` helpers above (swap_settings, apply_peer_port,
    // emplace_listener via rebind_listener, drop_listeners, udp_core_rebuild_port, dht_create_args,
    // apply_verify_and_bandwidth); each `&mut` ends before the next re-entrant call. The re-entrant calls stay raw here,
    // in upstream order (re-entrancy table: docs/audit/batches/A75/RW-18-fixer-note.md).
    // SAFETY: the caller passes the live session and holds no reference into it (D-115(a2))
    pub unsafe fn setSettings__2(this: *mut tr_session, settings_in: tr_session__Settings, force: bool) {
//|     auto const lock = unique_lock();
        // SAFETY: `this` is live for the call; the guard holds only the session mutex's address (D-081)
        let _lock = unsafe { tr_session::unique_lock(this as *const tr_session) };
//|
//|     std::swap(settings_, settings_in);
        // [deviation: session.302] the copies (session.400, session.401) follow the new settings.
        #[cfg(test)]
        let rw18_tag: Vec<u8>;
//|     auto const& new_settings = settings_;
//|     auto const& old_settings = settings_in;
        // [deviation: session.300] `new_settings` and `old_settings` are owned copies, so the
        // mediator and session calls below do not hold a borrow of `self.settings_` (rule form).
        // SAFETY: `this` is the live session (see the function note); the `&mut` ends with swap_settings, before any re-entrant call
        let (new_settings, old_settings) = unsafe {
            #[cfg(test)]
            {
                rw18_tag = (*this).config_dir_.clone();
            }
            (*this).swap_settings(settings_in)
        };
//|
//|     // the rest of the func is session_ responding to settings changes
//|
//|     if (auto const& val = new_settings.log_level; force || val != old_settings.log_level)
//|     {
//|         tr_logSetLevel(val);
//|     }
        if force || new_settings.log_level != old_settings.log_level {
            rw18_trace!(rw18_tag, "log_level={}", new_settings.log_level.0);
            tr_logSetLevel(new_settings.log_level);
        }
//|
//| #ifndef _WIN32
//|     if (auto const& val = new_settings.umask; force || val != old_settings.umask)
//|     {
//|         ::umask(val);
//|     }
//| #endif
        #[cfg(not(windows))]
        {
            if force || new_settings.umask != old_settings.umask {
                rw18_trace!(rw18_tag, "umask={:o}", new_settings.umask);
                // SAFETY: umask has no memory-safety preconditions
                unsafe { libc::umask(new_settings.umask as libc::mode_t) };
            }
        }
//|
//|     if (auto const& val = new_settings.cache_size_mbytes; force || val != old_settings.cache_size_mbytes)
//|     {
//|         tr_sessionSetCacheLimit_MB(this, val);
//|     }
        if force || new_settings.cache_size_mbytes != old_settings.cache_size_mbytes {
            rw18_trace!(rw18_tag, "cache_mb={}", new_settings.cache_size_mbytes);
            // SAFETY: `this` is the live session on which setSettings runs, on the session thread (as upstream); no reference into it is live
            unsafe { tr_sessionSetCacheLimit_MB(this, new_settings.cache_size_mbytes) };
        }
//|
//|     if (auto const& val = new_settings.bind_address_ipv4; force || val != old_settings.bind_address_ipv4)
//|     {
//|         ip_cache_->update_addr(TR_AF_INET);
//|     }
        if force || new_settings.bind_address_ipv4 != old_settings.bind_address_ipv4 {
            // [deviation: session.617] BUG-99: an API call racing tr_sessionClose finds the cache already dropped (Part2); no panic, nothing to update
            // SAFETY: `this` is the live session (raw receiver); `ip_cache_` is read and cloned (a shared handle) with no &mut held across the fetch, so the fetch may re-enter; the cache may be None after closeImplPart2, which the `if let Some` handles.
            if let Some(ip_cache) = unsafe { &(*this).ip_cache_ }.clone() {
                rw18_trace!(rw18_tag, "ip_cache4");
                ip_cache.update_addr(TR_AF_INET);
            }
        }
//|     if (auto const& val = new_settings.bind_address_ipv6; force || val != old_settings.bind_address_ipv6)
//|     {
//|         ip_cache_->update_addr(TR_AF_INET6);
//|     }
        if force || new_settings.bind_address_ipv6 != old_settings.bind_address_ipv6 {
            // [deviation: session.617] BUG-99: an API call racing tr_sessionClose finds the cache already dropped (Part2); no panic, nothing to update
            // SAFETY: `this` is the live session (raw receiver); `ip_cache_` is read and cloned (a shared handle) with no &mut held across the fetch, so the fetch may re-enter; the cache may be None after closeImplPart2, which the `if let Some` handles.
            if let Some(ip_cache) = unsafe { &(*this).ip_cache_ }.clone() {
                rw18_trace!(rw18_tag, "ip_cache6");
                ip_cache.update_addr(TR_AF_INET6);
            }
        }
//|
//|     if (auto const& val = new_settings.default_trackers_str; force || val != old_settings.default_trackers_str)
//|     {
//|         setDefaultTrackers(val);
//|     }
        if force || new_settings.default_trackers_str != old_settings.default_trackers_str {
            rw18_trace!(rw18_tag, "trackers={}", String::from_utf8_lossy(&new_settings.default_trackers_str));
            // SAFETY: `this` is the live session (the raw pointer derived once above from `&mut self`; `self` is not used after it, D-115(a2)); no field `&mut` is held across the re-entrant call
            unsafe { tr_session::setDefaultTrackers__raw(this, &new_settings.default_trackers_str) };
        }
//|
//|     bool const utp_changed = new_settings.utp_enabled != old_settings.utp_enabled;
        let utp_changed = new_settings.utp_enabled != old_settings.utp_enabled;
//|
//|     set_blocklist_enabled(new_settings.blocklist_enabled);
        // [deviation: session.609] quiet part, then the emit with only `&Blocklists` live (observers read the session).
        // SAFETY: `this` is the live session; the quiet call's `&mut tr_session` ends with its statement, and the emit
        // borrows only the blocklists_ field (shared), so no `&mut` is live across the observers' re-entry
        unsafe {
            (*this).set_blocklist_enabled_quiet(new_settings.blocklist_enabled);
            (*this).blocklists_.emit_changed();
        }
        rw18_trace!(rw18_tag, "blocklist={}", new_settings.blocklist_enabled);
//|
//|     auto local_peer_port = force && settings_.peer_port_random_on_start ? randomPort() : new_settings.peer_port;
//|     bool port_changed = false;
//|     if (force || local_peer_port_ != local_peer_port)
//|     {
//|         local_peer_port_ = local_peer_port;
//|         advertised_peer_port_ = local_peer_port;
//|         port_changed = true;
//|     }
        // SAFETY: `this` is the live session; apply_peer_port reads and writes only its own fields and ends before the next call
        let (local_peer_port, port_changed) = unsafe { (*this).apply_peer_port(&new_settings, force) };
        rw18_trace!(rw18_tag, "peer_port={} changed={}", local_peer_port.host(), port_changed);
//|
//|     bool addr_changed = false;
        let mut addr_changed = false;
//|     if (new_settings.tcp_enabled)
//|     {
        if new_settings.tcp_enabled {
//|         if (auto const& val = new_settings.bind_address_ipv4; force || port_changed || val != old_settings.bind_address_ipv4)
//|         {
//|             auto const addr = bind_address(TR_AF_INET);
//|             bound_ipv4_.emplace(event_base(), addr, local_peer_port_, &tr_session::onIncomingPeerConnection, this);
//|             addr_changed = true;
//|         }
            if force || port_changed || new_settings.bind_address_ipv4 != old_settings.bind_address_ipv4 {
                // SAFETY: `this` is the live session and no reference into it is live here
                unsafe { tr_session::rebind_listener(this, TR_AF_INET) };
                rw18_trace!(rw18_tag, "bind4={}", local_peer_port.host());
                addr_changed = true;
            }
//|
//|         if (auto const& val = new_settings.bind_address_ipv6; force || port_changed || val != old_settings.bind_address_ipv6)
//|         {
//|             auto const addr = bind_address(TR_AF_INET6);
//|             bound_ipv6_.emplace(event_base(), addr, local_peer_port_, &tr_session::onIncomingPeerConnection, this);
//|             addr_changed = true;
//|         }
            if force || port_changed || new_settings.bind_address_ipv6 != old_settings.bind_address_ipv6 {
                // SAFETY: `this` is the live session and no reference into it is live here
                unsafe { tr_session::rebind_listener(this, TR_AF_INET6) };
                rw18_trace!(rw18_tag, "bind6={}", local_peer_port.host());
                addr_changed = true;
            }
//|     }
        } else {
//|     else
//|     {
//|         bound_ipv4_.reset();
//|         bound_ipv6_.reset();
//|         addr_changed = true;
//|     }
            // SAFETY: `this` is the live session; dropping the listeners does not reach the session
            unsafe { (*this).drop_listeners() };
            rw18_trace!(rw18_tag, "unbind");
            addr_changed = true;
        }
//|
//|     if (auto const& val = new_settings.port_forwarding_enabled; force || val != old_settings.port_forwarding_enabled)
//|     {
//|         tr_sessionSetPortForwardingEnabled(this, val);
//|     }
        if force || new_settings.port_forwarding_enabled != old_settings.port_forwarding_enabled {
            rw18_trace!(rw18_tag, "pf_enabled={}", new_settings.port_forwarding_enabled);
            // SAFETY: `this` is the live session on which setSettings runs, on the session thread (as upstream); no reference into it is live
            unsafe { tr_sessionSetPortForwardingEnabled(this, new_settings.port_forwarding_enabled) };
        }
//|
//|     if (port_changed)
//|     {
//|         port_forwarding_->local_port_changed();
//|     }
        if port_changed {
            rw18_trace!(rw18_tag, "pf_local_port_changed");
            // SAFETY: `this` is the live session (the raw pointer derived once above from `&mut self`; `self` is not used after it, D-115(a2)); no field `&mut` is held across the re-entrant call
            unsafe { (*this).port_forwarding_.as_deref_mut().unwrap().local_port_changed() };
        }
//|
//|     if (!udp_core_ || force || addr_changed || port_changed || utp_changed)
//|     {
//|         udp_core_ = std::make_unique<tr_session::tr_udp_core>(*this, udpPort());
//|     }
        // SAFETY: `this` is the live session; the shared borrow ends with the call
        if let Some(port) = unsafe { (*this).udp_core_rebuild_port(force || addr_changed || port_changed || utp_changed) } {
            // SAFETY: `this` is the live session (the raw pointer derived once above from `&mut self`; `self` is not used after it, D-115(a2)); no field `&mut` is held across the re-entrant call
            unsafe { (*this).udp_core_ = Some(Box::new(tr_session__tr_udp_core::new(this, port))) };
            rw18_trace!(rw18_tag, "udp={}", port.host());
        }
//|
//|     // Sends out announce messages with advertisedPeerPort(), so this
//|     // section needs to happen here after the peer port settings changes
//|     if (auto const& val = new_settings.lpd_enabled; force || val != old_settings.lpd_enabled)
//|     {
//|         if (val)
//|         {
//|             lpd_ = tr_lpd::create(lpd_mediator_, event_base());
//|         }
//|         else
//|         {
//|             lpd_.reset();
//|         }
//|     }
        if force || new_settings.lpd_enabled != old_settings.lpd_enabled {
            if new_settings.lpd_enabled {
                // SAFETY: `this` is the live session (the raw pointer derived once above from `&mut self`; `self` is not used after it, D-115(a2)); no field `&mut` is held across the re-entrant call
                let ev_base = unsafe { (*this).event_base() };
                // SAFETY: `this` is the live session (the raw pointer derived once above from `&mut self`; `self` is not used after it, D-115(a2)); no field `&mut` is held across the re-entrant call
                unsafe { (*this).lpd_ = <dyn tr_lpd>::create(Box::new(tr_session__LpdMediator::new(this)), ev_base) };
                rw18_trace!(rw18_tag, "lpd=on");
            } else {
                // SAFETY: `this` is the live session (the raw pointer derived once above from `&mut self`; `self` is not used after it, D-115(a2)); no field `&mut` is held across the re-entrant call
                unsafe { (*this).lpd_ = None };
                rw18_trace!(rw18_tag, "lpd=off");
            }
        }
//|
//|     if (!new_settings.dht_enabled)
//|     {
//|         dht_.reset();
//|     }
        if !new_settings.dht_enabled {
            // SAFETY: `this` is the live session (the raw pointer derived once above from `&mut self`; `self` is not used after it, D-115(a2)); no field `&mut` is held across the re-entrant call
            unsafe { (*this).dht_ = None };
            rw18_trace!(rw18_tag, "dht=off");
//|     else if (force || !dht_ || port_changed || addr_changed || new_settings.dht_enabled != old_settings.dht_enabled)
//|     {
//|         dht_ = tr_dht::create(dht_mediator_, advertisedPeerPort(), udp_core_->socket4(), udp_core_->socket6());
//|     }
        // SAFETY: `this` is the live session; the shared borrow ends with the call
        } else if let Some((port, sock4, sock6)) = unsafe { (*this).dht_create_args(force || port_changed || addr_changed || new_settings.dht_enabled != old_settings.dht_enabled) } {
            // SAFETY: `this` is the live session (the raw pointer derived once above from `&mut self`; `self` is not used after it, D-115(a2)); no field `&mut` is held across the re-entrant call
            unsafe { (*this).dht_ = <dyn tr_dht>::create(Box::new(tr_session__DhtMediator::new(this)), port, sock4, sock6) };
            rw18_trace!(rw18_tag, "dht=on port={}", port.host());
        }
//|
//|     if (auto const& val = new_settings.sleep_per_seconds_during_verify;
//|         force || val != old_settings.sleep_per_seconds_during_verify)
//|     {
//|         verifier_->set_sleep_per_seconds_during_verify(val);
//|     }
//|
//|     // We need to update bandwidth if speed settings changed.
//|     // It's a harmless call, so just call it instead of checking for settings changes
//|     update_bandwidth(TR_UP);
//|     update_bandwidth(TR_DOWN);
        // SAFETY: `this` is the live session; apply_verify_and_bandwidth reaches only the verifier and the bandwidth node
        unsafe { (*this).apply_verify_and_bandwidth(&new_settings, &old_settings, force) };
//| }
    }
}
//|
//| void tr_sessionSet(tr_session* session, tr_variant const& settings)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; no session-thread requirement on the caller: this function marshals itself, posting the work to the session thread and waiting for it (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSet(session: *mut tr_session, settings: *const tr_variant) {
//|     // do the work in the session thread
//|     auto done_promise = std::promise<void>{};
//|     auto done_future = done_promise.get_future();
    // [deviation: session.301] std::promise/std::future become an mpsc channel (the caller blocks on recv).
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
//|     session->run_in_session_thread(
//|         [&session, &settings, &done_promise]()
//|         {
//|             session->setSettings(settings, false);
//|             done_promise.set_value();
//|         });
    // SAFETY: `session` and `settings` stay live until done_rx returns below (as upstream)
    let (session_p, settings_p) = (SessionPtr::new(session), SessionPtr::new(settings as *mut tr_variant));
    // SAFETY: the pointers wrapped above stay live until the session-thread closure has completed, as upstream
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let (session, settings) = (session_p.get(), settings_p.get() as *const tr_variant);
                tr_session::setSettings(session, &*settings, false);
                let _ = done_tx.send(());
            },
            (),
        );
    }
//|     done_future.wait();
    // [deviation: session.630] BUG-109 (folded in): `done_tx` is dropped unsent only if the closure was refused (the
    // session's close has begun: a contract breach) or unwound; debug builds abort, release builds return (as before)
    let done = done_rx.recv().is_ok();
    TR_ASSERT_MSG!(done, b"tr_sessionSet: the settings closure was dropped without running");
//| }
}
//|
//| // ---
//|
//| void tr_session::Settings::fixup_from_preferred_transports()
//| {
impl tr_session__Settings {
    pub fn fixup_from_preferred_transports(&mut self) {
//|     utp_enabled = false;
        self.utp_enabled = false;
//|     tcp_enabled = false;
        self.tcp_enabled = false;
//|     for (auto const& transport : preferred_transports)
//|     {
        for transport in self.preferred_transports.iter() {
//|         switch (transport)
//|         {
//|         case TR_PREFER_UTP:
//|             utp_enabled = true;
//|             break;
//|         case TR_PREFER_TCP:
//|             tcp_enabled = true;
//|             break;
//|         default:
//|             break;
//|         }
            match *transport {
                TR_PREFER_UTP => self.utp_enabled = true,
                TR_PREFER_TCP => self.tcp_enabled = true,
                _ => {}
            }
//|     }
        }
//| }
    }
//|
//| void tr_session::Settings::fixup_to_preferred_transports()
//| {
    pub fn fixup_to_preferred_transports(&mut self) {
//|     if (!utp_enabled)
//|     {
//|         auto const remove_it = std::remove(std::begin(preferred_transports), std::end(preferred_transports), TR_PREFER_UTP);
//|         preferred_transports.erase(remove_it, std::end(preferred_transports));
//|     }
        if !self.utp_enabled {
            self.preferred_transports.retain(|t| *t != TR_PREFER_UTP);
        } else if !self.preferred_transports.contains(&TR_PREFER_UTP) {
//|     else if (
//|         std::find(std::begin(preferred_transports), std::end(preferred_transports), TR_PREFER_UTP) ==
//|         std::end(preferred_transports))
//|     {
//|         TR_ASSERT(std::size(preferred_transports) < preferred_transports.max_size());
            // [deviation: session.303] max_size() has no Vec equivalent; the bound is isize::MAX elements
            TR_ASSERT!(self.preferred_transports.len() < isize::MAX as usize);
//|         preferred_transports.emplace(std::begin(preferred_transports), TR_PREFER_UTP);
            self.preferred_transports.insert(0, TR_PREFER_UTP);
//|     }
        }
//|
//|     if (!tcp_enabled)
//|     {
//|         auto const remove_it = std::remove(std::begin(preferred_transports), std::end(preferred_transports), TR_PREFER_TCP);
//|         preferred_transports.erase(remove_it, std::end(preferred_transports));
//|     }
        if !self.tcp_enabled {
            self.preferred_transports.retain(|t| *t != TR_PREFER_TCP);
        } else if !self.preferred_transports.contains(&TR_PREFER_TCP) {
//|     else if (
//|         std::find(std::begin(preferred_transports), std::end(preferred_transports), TR_PREFER_TCP) ==
//|         std::end(preferred_transports))
//|     {
//|         TR_ASSERT(std::size(preferred_transports) < preferred_transports.max_size());
            // [deviation: session.303] max_size() has no Vec equivalent; the bound is isize::MAX elements
            TR_ASSERT!(self.preferred_transports.len() < isize::MAX as usize);
//|         preferred_transports.emplace_back(TR_PREFER_TCP);
            self.preferred_transports.push(TR_PREFER_TCP);
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| void tr_sessionSetDownloadDir(tr_session* session, char const* dir)
//| {
// [deviation: session.304] `dir != nullptr ? dir : ""` as a helper: null maps to the empty byte string.
// SAFETY: a non-null `dir` is a live NUL-terminated string for the returned lifetime (the caller's contract, as upstream)
unsafe fn session_c_bytes_or_empty<'a>(dir: *const c_char) -> Option<&'a std::ffi::CStr> {
    if dir.is_null() {
        None
    } else {
        // SAFETY: non-null and NUL-terminated per the caller contract above
        Some(unsafe { std::ffi::CStr::from_ptr(dir) })
    }
}

pub fn tr_sessionSetDownloadDir(session: &mut tr_session, dir: Option<&[u8]>) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->setDownloadDir(dir != nullptr ? dir : "");
    session.setDownloadDir(dir.unwrap_or(b""));
//| }
}
//|
//| char const* tr_sessionGetDownloadDir(tr_session const* session)
//| {
pub fn tr_sessionGetDownloadDir(session: &tr_session) -> *const c_char {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->downloadDir().c_str();
    // [deviation: session.302] returns the stored NUL-terminated copy (D-111(b)), valid until the directory changes.
    session.download_dir_c_.as_ptr()
//| }
}
//|
//| char const* tr_sessionGetConfigDir(tr_session const* session)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; it reads only `config_dir_c_`, a field fixed after construction (no whole-struct borrow is formed), so no thread is required; the returned pointer is valid until the directory changes (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionGetConfigDir(session: *const tr_session) -> *const c_char {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     return session->configDir().c_str();
    // [deviation: session.302] returns the stored NUL-terminated copy (D-111(b)), valid until the directory changes.
    // SAFETY: session is the live session passed by the caller (as upstream)
    unsafe { (*session).config_dir_c_.as_ptr() }
//| }
}
//|
//| bool tr_sessionConfigDirIsContended(tr_session const* session)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the call forms a `&tr_session` over the whole struct, so the caller must be the session thread or hold the session lock (the daemon posts it to the session thread, BUG-107 S1) (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionConfigDirIsContended(session: *const tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     return session->configDirIsContended();
    // SAFETY: session is the live session passed by the caller (as upstream)
    unsafe { (*session).configDirIsContended() }
//| }
}
//|
//| // ---
//|
//| void tr_sessionSetIncompleteFileNamingEnabled(tr_session* session, bool enabled)
//| {
pub fn tr_sessionSetIncompleteFileNamingEnabled(session: &mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.is_incomplete_file_naming_enabled = enabled;
    session.settings_.is_incomplete_file_naming_enabled = enabled;
//| }
}
//|
//| bool tr_sessionIsIncompleteFileNamingEnabled(tr_session const* session)
//| {
pub fn tr_sessionIsIncompleteFileNamingEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->isIncompleteFileNamingEnabled();
    session.isIncompleteFileNamingEnabled()
//| }
}
//|
//| // ---
//|
//| void tr_sessionSetIncompleteDir(tr_session* session, char const* dir)
//| {
pub fn tr_sessionSetIncompleteDir(session: &mut tr_session, dir: Option<&[u8]>) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->setIncompleteDir(dir != nullptr ? dir : "");
    session.setIncompleteDir(dir.unwrap_or(b""));
//| }
}
//|
//| char const* tr_sessionGetIncompleteDir(tr_session const* session)
//| {
pub fn tr_sessionGetIncompleteDir(session: &tr_session) -> *const c_char {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->incompleteDir().c_str();
    // [deviation: session.302] returns the stored NUL-terminated copy (D-111(b)), valid until the directory changes.
    session.incomplete_dir_c_.as_ptr()
//| }
}
//|
//| void tr_sessionSetIncompleteDirEnabled(tr_session* session, bool enabled)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetIncompleteDirEnabled(session: *mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     session->useIncompleteDir(enabled);
    // SAFETY: session is the live session passed by the caller (as upstream); the session lock is taken before the `&mut` is formed
    // (RW-19d), so no other thread that takes the session lock uses the session while it lives; unlocked readers are the RW-19d rests
    // (BUG-106); useIncompleteDir__2 re-enters the recursive lock (session.605)
    unsafe {
        // [deviation: session.605] RW-19d: the lock useIncompleteDir__2 takes is taken here first, before the `&mut tr_session`
        let _lock = tr_session::unique_lock(session);
        #[cfg(test)]
        rw19d_hook("incomplete_dir", session);
        (*session).useIncompleteDir__2(enabled)
    };
//| }
}
// RW-19d H1 (test only, tests/rw19d_regress.rs): called just before tr_sessionSetIncompleteDirEnabled and tr_blocklistSetEnabled
// form their `&mut tr_session`; the test's hook records whether the calling thread holds the session lock there.
#[cfg(test)]
pub(crate) static RW19D_HOOK: std::sync::Mutex<Option<fn(&'static str, *mut tr_session)>> = std::sync::Mutex::new(None);
#[cfg(test)]
pub(crate) fn rw19d_hook(site: &'static str, session: *mut tr_session) {
    let hook = *RW19D_HOOK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(h) = hook {
        h(site, session);
    }
}
// BUG-103 test hook (test only, tests/bug103_regress.rs): called inside the reads of `torrents_` that the save and queue
// timers make (once per walked element, or before the lookup), so the test can park the timer thread mid-walk and add
// torrents from another thread; the hook also records whether the calling thread holds the session lock. `table` is the address of the
// walked `tr_torrents`, so a test acts only on its own session's table.
#[cfg(test)]
pub(crate) static BUG103_HOOK: std::sync::Mutex<Option<fn(&'static str, usize)>> = std::sync::Mutex::new(None);
#[cfg(test)]
pub(crate) fn bug103_hook(site: &'static str, table: usize) {
    let hook = *BUG103_HOOK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(h) = hook {
        h(site, table);
    }
}
// BUG-106 test hook (test only, tests/bug106_regress.rs): called on the session thread inside the unlocked walks of
// `torrents_` (B1 the port-change snapshot, B2 the DHT walk, B6 the LPD walk; once per walked element), in addTorrent (the
// writer, "add") and at tr_torrentNew's duplicate check ("dup_check"), with the session's address, so a test acts only
// on its own session.
#[cfg(test)]
pub(crate) static BUG106_HOOK: std::sync::Mutex<Option<fn(&'static str, usize)>> = std::sync::Mutex::new(None);
#[cfg(test)]
pub(crate) fn bug106_hook(site: &'static str, session: usize) {
    let hook = *BUG106_HOOK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(h) = hook {
        h(site, session);
    }
}
//|
//| bool tr_sessionIsIncompleteDirEnabled(tr_session const* session)
//| {
// [deviation: session.608] RW-19 S2: a plain `&tr_session` getter (the reference makes TR_ASSERT(session != nullptr) hold)
pub fn tr_sessionIsIncompleteDirEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->useIncompleteDir();
    session.useIncompleteDir()
//| }
}
//|
//| // --- Peer Port
//|
//| void tr_sessionSetPeerPort(tr_session* session, uint16_t hport)
//| {
// [deviation: session.602] BUG-15a (SESSION-B4): the four toggles (PeerPort, DHT, UTP, LPD) share one helper. On the
// session thread it skips when `unchanged` holds, else copies the settings, applies `set` and calls setSettings__2.
// It stays raw: the closure writes the session through the root pointer on the session thread (RW-19 home).
// SAFETY: the caller passes the live session (the contract of the four toggles); the closure runs on the session
// thread, where no other reference to the session is live (as upstream).
unsafe fn set_in_session_thread(
    session: *mut tr_session,
    unchanged: impl FnOnce(&tr_session) -> bool + Send + 'static,
    set: impl FnOnce(&mut tr_session__Settings) + Send + 'static,
) {
    let session_p = SessionPtr::new(session);
    // SAFETY: session is live (see above); the closure runs on the session thread (as upstream)
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let session = session_p.get();
                if unchanged(&*session) {
                    return;
                }
                let mut settings = (*session).settings_.clone();
                set(&mut settings);
                tr_session::setSettings__2(session, settings, false);
            },
            (),
        );
    }
}
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetPeerPort(session: *mut tr_session, hport: u16) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     if (auto const port = tr_port::from_host(hport); port != session->localPeerPort())
//|     {
    let port = tr_port::from_host(hport);
    // [deviation: session.602]
    // BUG-15a (SESSION-B4): the comparison with the current port runs inside the closure, on the session thread, not on the caller's thread
    {
//|         session->run_in_session_thread(
//|             [session, port]()
//|             {
//|                 auto settings = session->settings_;
//|                 settings.peer_port = port;
//|                 session->setSettings(std::move(settings), false);
//|             });
        // SAFETY: session is live (the caller's contract); the helper runs the compare and setSettings on the session thread (as upstream)
        unsafe { set_in_session_thread(session, move |session| port == session.localPeerPort(), move |settings| settings.peer_port = port) };
//|     }
    }
//| }
}
//|
//| uint16_t tr_sessionGetPeerPort(tr_session const* session)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionGetPeerPort(session: *const tr_session) -> u16 {
//|     return session != nullptr ? session->localPeerPort().host() : 0U;
    // SAFETY: session is the live session passed by the caller (as upstream)
    // [deviation: session.602]
    // BUG-15a (SESSION-B4): read under the session lock, which the session-thread writer holds
    if !session.is_null() { unsafe { let _lock = tr_session::unique_lock(session); (*session).localPeerPort().host() } } else { 0 }
//| }
}
//|
//| uint16_t tr_sessionSetPeerPortRandom(tr_session* session)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetPeerPortRandom(session: *mut tr_session) -> u16 {
//|     auto const p = session->randomPort();
    // SAFETY: session is the live session passed by the caller (as upstream)
    let p = unsafe { (*session).randomPort() };
//|     tr_sessionSetPeerPort(session, p.host());
    // SAFETY: `session` is the live session passed by the caller (`# Safety` contract above); same thread requirement as upstream; no reference into it is live
    unsafe { tr_sessionSetPeerPort(session, p.host()) };
//|     return p.host();
    p.host()
//| }
}
//|
//| void tr_sessionSetPeerPortRandomOnStart(tr_session* session, bool random)
//| {
pub fn tr_sessionSetPeerPortRandomOnStart(session: &mut tr_session, random: bool) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.peer_port_random_on_start = random;
    session.settings_.peer_port_random_on_start = random;
//| }
}
//|
//| bool tr_sessionGetPeerPortRandomOnStart(tr_session const* session)
//| {
pub fn tr_sessionGetPeerPortRandomOnStart(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->isPortRandom();
    session.isPortRandom()
//| }
}
//|
//| tr_port_forwarding_state tr_sessionGetPortForwarding(tr_session const* session)
//| {
pub fn tr_sessionGetPortForwarding(session: &tr_session) -> tr_port_forwarding_state {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->port_forwarding_->state();
    session.port_forwarding_.as_deref().unwrap().state()
//| }
}
//|
//| void tr_session::onAdvertisedPeerPortChanged()
//| {
impl tr_session {
    // [deviation: session.553]
    // SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
    pub unsafe fn onAdvertisedPeerPortChanged(this: *mut tr_session) {
//|     for (auto* const tor : torrents())
//|     {
//|         tr_torrentChangeMyPort(tor);
//|     }
        // [deviation: session.551] the range-for runs over a snapshot of the torrent pointers (as session.404), so the loop body does not borrow the container.
        // SAFETY: `this` is the live session (raw receiver, D-081/D-115(a1)); the `&tr_torrents` is a temporary place borrow of the field (RW-19b C6s) that ends with the snapshot, so no borrow is live across tr_torrentChangeMyPort (re-entry path)
        let torrents: Vec<*mut tr_torrent> = unsafe {
            let walk = (*this).torrents_.iter().copied();
            #[cfg(test)]
            let walk = walk.inspect(|_| bug106_hook("port_walk", this as usize));
            walk.collect()
        };
        for tor in torrents {
            // SAFETY: tor is a live torrent of this session, read from the table above on the session thread; no other reference to it is live for the call (moved unsafe: the callee became `unsafe fn`, RS-18)
            tr_torrentChangeMyPort(unsafe { torrent_from_ptr_mut(tor) });
        }
//| }
    }
}
//|
//| // ---
//|
//| void tr_sessionSetRatioLimited(tr_session* session, bool is_limited)
//| {
pub fn tr_sessionSetRatioLimited(session: &mut tr_session, is_limited: bool) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.ratio_limit_enabled = is_limited;
    session.settings_.ratio_limit_enabled = is_limited;
//| }
}
//|
//| void tr_sessionSetRatioLimit(tr_session* session, double desired_ratio)
//| {
pub fn tr_sessionSetRatioLimit(session: &mut tr_session, desired_ratio: f64) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.ratio_limit = desired_ratio;
    session.settings_.ratio_limit = desired_ratio;
//| }
}
//|
//| bool tr_sessionIsRatioLimited(tr_session const* session)
//| {
pub fn tr_sessionIsRatioLimited(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->isRatioLimited();
    session.isRatioLimited()
//| }
}
//|
//| double tr_sessionGetRatioLimit(tr_session const* session)
//| {
pub fn tr_sessionGetRatioLimit(session: &tr_session) -> f64 {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->desiredRatio();
    session.desiredRatio()
//| }
}
//|
//| // ---
//|
//| void tr_sessionSetIdleLimited(tr_session* session, bool is_limited)
//| {
pub fn tr_sessionSetIdleLimited(session: &mut tr_session, is_limited: bool) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.idle_seeding_limit_enabled = is_limited;
    session.settings_.idle_seeding_limit_enabled = is_limited;
//| }
}
//|
//| void tr_sessionSetIdleLimit(tr_session* session, uint16_t idle_minutes)
//| {
pub fn tr_sessionSetIdleLimit(session: &mut tr_session, idle_minutes: u16) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.idle_seeding_limit_minutes = idle_minutes;
    session.settings_.idle_seeding_limit_minutes = idle_minutes as usize;
//| }
}
//|
//| bool tr_sessionIsIdleLimited(tr_session const* session)
//| {
pub fn tr_sessionIsIdleLimited(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->isIdleLimited();
    session.isIdleLimited()
//| }
}
//|
//| uint16_t tr_sessionGetIdleLimit(tr_session const* session)
//| {
pub fn tr_sessionGetIdleLimit(session: &tr_session) -> u16 {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->idleLimitMinutes();
    session.idleLimitMinutes() as u16
//| }
}
//|
//| // --- Speed limits
//|
//| std::optional<Speed> tr_session::active_speed_limit(tr_direction dir) const noexcept
//| {
impl tr_session {
    pub fn active_speed_limit(&self, dir: tr_direction) -> Option<tr_session_alt_speeds__Speed> {
//|     if (tr_sessionUsesAltSpeed(this))
//|     {
//|         return alt_speeds_.speed_limit(dir);
//|     }
        if tr_sessionUsesAltSpeed(self) {
            return Some(self.alt_speeds_.speed_limit(dir));
        }
//|
//|     if (is_speed_limited(dir))
//|     {
//|         return speed_limit(dir);
//|     }
        if self.is_speed_limited(dir) {
            return Some(self.speed_limit(dir));
        }
//|
//|     return {};
        None
//| }
    }
}
//|
//| time_t tr_session::AltSpeedMediator::time()
//| {
impl tr_session__AltSpeedMediator {
    pub fn time(&mut self) -> i64 {
//|     return tr_time();
        tr_time()
//| }
    }
//|
//| void tr_session::AltSpeedMediator::is_active_changed(bool is_active, tr_session_alt_speeds::ChangeReason reason)
//| {
    // [deviation: session_alt_speeds.007] RW-19b S1 (32c): `&self`; the mediator holds only the session pointer
    pub fn is_active_changed(&self, is_active: bool, reason: tr_session_alt_speeds__Mediator__ChangeReason) {
//|     auto const in_session_thread = [session = &session_, is_active, reason]()
//|     {
        let session = self.session_;
        let session_p = SessionPtr::new(session);
        let in_session_thread = move || {
            let session = session_p.get();
            // SAFETY: session is live while the session thread runs this task (as upstream); shared borrows only, update_bandwidth
            // takes `&self` (RW-19d)
            unsafe {
//|         session->update_bandwidth(TR_UP);
//|         session->update_bandwidth(TR_DOWN);
                (*session).update_bandwidth(TR_UP);
                (*session).update_bandwidth(TR_DOWN);
//|
//|         if (session->alt_speed_active_changed_func_ != nullptr)
//|         {
//|             session->alt_speed_active_changed_func_(
//|                 session,
//|                 is_active,
//|                 reason == tr_session_alt_speeds::ChangeReason::User,
//|                 session->alt_speed_active_changed_func_user_data_);
//|         }
                // re-entry: the slot is copied out in one read and no borrow of the field is held during the call, so a setter or a nested event inside the callback behaves as with a fn pointer
                if let Some((func, ud)) = (*session).alt_speed_active_changed_func_ {
                    func(session, is_active, reason == tr_session_alt_speeds__Mediator__ChangeReason::User, ud);
                }
            }
//|     };
        };
//|
//|     session_.run_in_session_thread(in_session_thread);
        // SAFETY: session is live (as upstream); the task runs on the session thread
        unsafe { tr_session::run_in_session_thread(session, in_session_thread, ()) };
//| }
    }
}
//|
//| // --- Session primary speed limits
//|
//| void tr_sessionSetSpeedLimit_KBps(tr_session* const session, tr_direction const dir, size_t const limit_kbyps)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     session->set_speed_limit(dir, Speed{ limit_kbyps, Speed::Units::KByps });
//| }
//|
pub fn tr_sessionSetSpeedLimit_KBps(session: &mut tr_session, dir: tr_direction, limit_kbyps: usize) {
    TR_ASSERT!(tr_isDirection(dir));
    session.set_speed_limit(dir, Speed::new__2(limit_kbyps as u64, SpeedUnits::KByps));
}
//| size_t tr_sessionGetSpeedLimit_KBps(tr_session const* session, tr_direction dir)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     return session->speed_limit(dir).count(Speed::Units::KByps);
//| }
//|
pub fn tr_sessionGetSpeedLimit_KBps(session: &tr_session, dir: tr_direction) -> usize {
    TR_ASSERT!(tr_isDirection(dir));
    session.speed_limit(dir).count(SpeedUnits::KByps) as usize
}
//| void tr_sessionLimitSpeed(tr_session* session, tr_direction const dir, bool limited)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     if (dir == TR_DOWN)
//|     {
//|         session->settings_.speed_limit_down_enabled = limited;
//|     }
//|     else
//|     {
//|         session->settings_.speed_limit_up_enabled = limited;
//|     }
//|
//|     session->update_bandwidth(dir);
//| }
//|
pub fn tr_sessionLimitSpeed(session: &mut tr_session, dir: tr_direction, limited: bool) {
    TR_ASSERT!(tr_isDirection(dir));
    match dir {
        TR_DOWN => session.settings_.speed_limit_down_enabled = limited,
        _ => session.settings_.speed_limit_up_enabled = limited,
    }
    session.update_bandwidth(dir);
}
//| bool tr_sessionIsSpeedLimited(tr_session const* session, tr_direction const dir)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     return session->is_speed_limited(dir);
//| }
//|
//| // --- Session alt speed limits
//|
pub fn tr_sessionIsSpeedLimited(session: &tr_session, dir: tr_direction) -> bool {
    TR_ASSERT!(tr_isDirection(dir));
    session.is_speed_limited(dir)
}
//| void tr_sessionSetAltSpeed_KBps(tr_session* const session, tr_direction const dir, size_t const limit_kbyps)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     session->alt_speeds_.set_speed_limit(dir, Speed{ limit_kbyps, Speed::Units::KByps });
//|     session->update_bandwidth(dir);
//| }
//|
pub fn tr_sessionSetAltSpeed_KBps(session: &mut tr_session, dir: tr_direction, limit_kbyps: usize) {
    TR_ASSERT!(tr_isDirection(dir));
    session.alt_speeds_.set_speed_limit(dir, tr_session_alt_speeds__Speed::new__2(limit_kbyps as u64, SpeedUnits::KByps));
    session.update_bandwidth(dir);
}
//| size_t tr_sessionGetAltSpeed_KBps(tr_session const* session, tr_direction dir)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     return session->alt_speeds_.speed_limit(dir).count(Speed::Units::KByps);
//| }
//|
pub fn tr_sessionGetAltSpeed_KBps(session: &tr_session, dir: tr_direction) -> usize {
    TR_ASSERT!(tr_isDirection(dir));
    session.alt_speeds_.speed_limit(dir).count(SpeedUnits::KByps) as usize
}
//| void tr_sessionUseAltSpeedTime(tr_session* session, bool enabled)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->alt_speeds_.set_scheduler_enabled(enabled);
//| }
//|
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionUseAltSpeedTime(session: *mut tr_session, enabled: bool) {
    TR_ASSERT!(!session.is_null());
    // [deviation: session_alt_speeds.009] decide on the field, then apply on the field's raw place (RW-19b S1, item 32)
    // SAFETY: session is the live session passed by the caller (as upstream); the decide `&mut` ends with its statement, and set_active__2 takes the field's raw pointer across the mediator
    unsafe {
        let d = (*session).alt_speeds_.set_scheduler_enabled_decide(enabled);
        if let Some(a) = d {
            tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), a, tr_session_alt_speeds__ChangeReason::Scheduler, false);
        }
    };
}
//| bool tr_sessionUsesAltSpeedTime(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->alt_speeds_.is_scheduler_enabled();
//| }
//|
pub fn tr_sessionUsesAltSpeedTime(session: &tr_session) -> bool {
    session.alt_speeds_.is_scheduler_enabled()
}
//| void tr_sessionSetAltSpeedBegin(tr_session* session, size_t minutes_since_midnight)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->alt_speeds_.set_start_minute(minutes_since_midnight);
//| }
//|
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetAltSpeedBegin(session: *mut tr_session, minutes_since_midnight: usize) {
    TR_ASSERT!(!session.is_null());
    // [deviation: session_alt_speeds.009] decide on the field, then apply on the field's raw place (RW-19b S1, item 32)
    // SAFETY: session is the live session passed by the caller (as upstream); the decide `&mut` ends with its statement, and set_active__2 takes the field's raw pointer across the mediator
    unsafe {
        let d = (*session).alt_speeds_.set_start_minute_decide(minutes_since_midnight);
        if let Some(a) = d {
            tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), a, tr_session_alt_speeds__ChangeReason::Scheduler, false);
        }
    };
}
//| size_t tr_sessionGetAltSpeedBegin(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->alt_speeds_.start_minute();
//| }
pub fn tr_sessionGetAltSpeedBegin(session: &tr_session) -> usize {
    session.alt_speeds_.start_minute()
}
//| void tr_sessionSetAltSpeedEnd(tr_session* session, size_t minutes_since_midnight)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->alt_speeds_.set_end_minute(minutes_since_midnight);
//| }
//|
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetAltSpeedEnd(session: *mut tr_session, minutes_since_midnight: usize) {
    TR_ASSERT!(!session.is_null());
    // [deviation: session_alt_speeds.009] decide on the field, then apply on the field's raw place (RW-19b S1, item 32)
    // SAFETY: session is the live session passed by the caller (as upstream); the decide `&mut` ends with its statement, and set_active__2 takes the field's raw pointer across the mediator
    unsafe {
        let d = (*session).alt_speeds_.set_end_minute_decide(minutes_since_midnight);
        if let Some(a) = d {
            tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), a, tr_session_alt_speeds__ChangeReason::Scheduler, false);
        }
    };
}
//| size_t tr_sessionGetAltSpeedEnd(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->alt_speeds_.end_minute();
//| }
//|
pub fn tr_sessionGetAltSpeedEnd(session: &tr_session) -> usize {
    session.alt_speeds_.end_minute()
}
//| void tr_sessionSetAltSpeedDay(tr_session* session, tr_sched_day days)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->alt_speeds_.set_weekdays(days);
//| }
//|
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetAltSpeedDay(session: *mut tr_session, days: tr_sched_day) {
    TR_ASSERT!(!session.is_null());
    // [deviation: session_alt_speeds.009] decide on the field, then apply on the field's raw place (RW-19b S1, item 32)
    // SAFETY: session is the live session passed by the caller (as upstream); the decide `&mut` ends with its statement, and set_active__2 takes the field's raw pointer across the mediator
    unsafe {
        let d = (*session).alt_speeds_.set_weekdays_decide(days);
        if let Some(a) = d {
            tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), a, tr_session_alt_speeds__ChangeReason::Scheduler, false);
        }
    };
}
//| tr_sched_day tr_sessionGetAltSpeedDay(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->alt_speeds_.weekdays();
//| }
//|
pub fn tr_sessionGetAltSpeedDay(session: &tr_session) -> tr_sched_day {
    session.alt_speeds_.weekdays()
}
//| void tr_sessionUseAltSpeed(tr_session* session, bool enabled)
//| {
//|     session->alt_speeds_.set_active(enabled, tr_session_alt_speeds::ChangeReason::User);
//| }
//|
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionUseAltSpeed(session: *mut tr_session, enabled: bool) {
    // [deviation: session_alt_speeds.009] set_active__2 on the field's raw place, no `&mut` protected across the mediator (RW-19b S1, item 32)
    // SAFETY: session is the live session passed by the caller (as upstream); only the field's raw pointer is passed
    unsafe { tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), enabled, tr_session_alt_speeds__ChangeReason::User, false) };
}
//| bool tr_sessionUsesAltSpeed(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->alt_speeds_.is_active();
//| }
//|
pub fn tr_sessionUsesAltSpeed(session: &tr_session) -> bool {
    session.alt_speeds_.is_active()
}
//| void tr_sessionSetAltSpeedFunc(tr_session* session, tr_altSpeedFunc func, void* user_data)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->alt_speed_active_changed_func_ = func;
//|     session->alt_speed_active_changed_func_user_data_ = user_data;
//| }
//|
//| // ---
//|
pub fn tr_sessionSetAltSpeedFunc(session: &mut tr_session, func: tr_altSpeedFunc, user_data: *mut c_void) {
    session.alt_speed_active_changed_func_ = func.map(|f| (f, user_data));
}
//| void tr_sessionSetPeerLimit(tr_session* session, uint16_t max_global_peers)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.peer_limit_global = max_global_peers;
//| }
//|
/// Takes the session by reference (BUG-55a, SESSION-B2, RW-17): a raw `session` pointer does not compile, not even
/// inside `unsafe`.
///
/// ```compile_fail
/// use libtransmission::session::{tr_session, tr_sessionSetPeerLimit};
/// let p: *mut tr_session = std::ptr::null_mut();
/// // SAFETY: doctest only, never compiles
/// unsafe { tr_sessionSetPeerLimit(p, 5) };
/// ```
///
/// A caller holding a raw pointer vouches for it once, where it makes the reference (`no_run`: the pointer is null).
///
/// ```no_run
/// use libtransmission::session::{tr_session, tr_sessionSetPeerLimit};
/// let p: *mut tr_session = std::ptr::null_mut();
/// // SAFETY: doctest only, never run
/// tr_sessionSetPeerLimit(unsafe { &mut *p }, 5);
/// ```
pub fn tr_sessionSetPeerLimit(session: &mut tr_session, max_global_peers: u16) {
    session.settings_.peer_limit_global = max_global_peers as usize;
}
//| uint16_t tr_sessionGetPeerLimit(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->peerLimit();
//| }
//|
/// A dangling or null `*const tr_session` cannot reach this getter: it takes `&tr_session` (RW-17).
///
/// ```compile_fail
/// use libtransmission::session::{tr_session, tr_sessionGetPeerLimit};
/// let p: *const tr_session = std::ptr::null();
/// // SAFETY: doctest only, never compiles
/// let _ = unsafe { tr_sessionGetPeerLimit(p) };
/// ```
///
/// ```no_run
/// use libtransmission::session::{tr_session, tr_sessionGetPeerLimit};
/// let p: *const tr_session = std::ptr::null();
/// // SAFETY: doctest only, never run
/// let _ = tr_sessionGetPeerLimit(unsafe { &*p });
/// ```
pub fn tr_sessionGetPeerLimit(session: &tr_session) -> u16 {
    session.peerLimit() as u16
}
//| void tr_sessionSetPeerLimitPerTorrent(tr_session* session, uint16_t max_peers)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.peer_limit_per_torrent = max_peers;
//| }
//|
pub fn tr_sessionSetPeerLimitPerTorrent(session: &mut tr_session, max_peers: u16) {
    session.settings_.peer_limit_per_torrent = max_peers as usize;
}
//| uint16_t tr_sessionGetPeerLimitPerTorrent(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->peerLimitPerTorrent();
//| }
//|
//| // ---
//|
pub fn tr_sessionGetPeerLimitPerTorrent(session: &tr_session) -> u16 {
    session.peerLimitPerTorrent() as u16
}
//| void tr_sessionSetPaused(tr_session* session, bool is_paused)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.should_start_added_torrents = !is_paused;
//| }
//|
pub fn tr_sessionSetPaused(session: &mut tr_session, is_paused: bool) {
    session.settings_.should_start_added_torrents = !is_paused;
}
//| bool tr_sessionGetPaused(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->shouldPauseAddedTorrents();
//| }
//|
// [deviation: session.608] RW-19 S2: a plain `&tr_session` getter (the reference makes TR_ASSERT(session != nullptr) hold)
pub fn tr_sessionGetPaused(session: &tr_session) -> bool {
    session.shouldPauseAddedTorrents()
}
//| void tr_sessionSetDeleteSource(tr_session* session, bool delete_source)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.should_delete_source_torrents = delete_source;
//| }
//|
//| // ---
//|
pub fn tr_sessionSetDeleteSource(session: &mut tr_session, delete_source: bool) {
    session.settings_.should_delete_source_torrents = delete_source;
}
//| double tr_sessionGetRawSpeed_KBps(tr_session const* session, tr_direction dir)
//| {
//|     if (session != nullptr)
//|     {
//|         return session->top_bandwidth_.get_raw_speed(0, dir).count(Speed::Units::KByps);
//|     }
//|
//|     return {};
//| }
//|
pub fn tr_sessionGetRawSpeed_KBps(session: Option<&tr_session>, dir: tr_direction) -> f64 {
    if let Some(session) = session {
        return session.top_bandwidth_.get_raw_speed(0, dir).count(SpeedUnits::KByps);
    }
    0.0
}
//| void tr_session::closeImplPart1(std::promise<void>* closed_promise, std::chrono::time_point<std::chrono::steady_clock> deadline)
//| {
//|     is_closing_ = true;
//|
//|     // close the low-hanging fruit that can be closed immediately w/o consequences
//|     utp_timer.reset();
//|     verifier_.reset();
//|     save_timer_.reset();
//|     queue_timer_.reset();
//|     now_timer_.reset();
//|     rpc_server_.reset();
//|     dht_.reset();
//|     lpd_.reset();
//|
//|     port_forwarding_.reset();
//|     bound_ipv6_.reset();
//|     bound_ipv4_.reset();
//|
//|     if (mayWriteConfigDir())
//|     {
//|         torrent_queue().to_file();
//|     }
//|
//|     // Close the torrents in order of most active to least active
//|     // so that the most important announce=stopped events are
//|     // fired out first...
//|     auto torrents = torrents_.get_all();
//|     std::sort(
//|         std::begin(torrents),
//|         std::end(torrents),
//|         [](auto const* a, auto const* b)
//|         {
//|             auto const a_cur = a->bytes_downloaded_.ever();
//|             auto const b_cur = b->bytes_downloaded_.ever();
//|             return a_cur > b_cur; // larger xfers go first
//|         });
//|     for (auto* tor : torrents)
//|     {
//|         tr_torrentFreeInSessionThread(tor);
//|     }
//|     torrents.clear();
//|     // ...now that all the torrents have been closed, any remaining
//|     // `&event=stopped` announce messages are queued in the announcer.
//|     // Tell the announcer to start shutdown, which sends out the stop
//|     // events and stops scraping.
//|     this->announcer_->startShutdown();
//|     // ...since global_ip_cache_ relies on web_ to update global addresses,
//|     // we tell it to stop updating before web_ starts to refuse new requests.
//|     // But we keep it intact for now, so that udp_core_ can continue.
//|     this->ip_cache_->try_shutdown();
//|     // ...and now that those are done, tell web_ that we're shutting
//|     // down soon. This leaves the `event=stopped` going but refuses any
//|     // new tasks.
//|     this->web_->startShutdown(10s);
//|     this->cache.reset();
//|
//|     // recycle the now-unused save_timer_ here to wait for UDP shutdown
//|     TR_ASSERT(!save_timer_);
//|     save_timer_ = timerMaker().create([this, closed_promise, deadline]() { closeImplPart2(closed_promise, deadline); });
//|     save_timer_->start_repeating(50ms);
//| }
//|
impl tr_session {
/// # Safety
/// `this` points at the live session, on the session thread, with no reference to it live across the call; `closed_promise` is non-null and live for the call (D-111(a)).
// Raw receiver: runs from the session thread and from timers that re-enter the session (D-111(a)).
// SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
pub unsafe fn closeImplPart1(this: *mut tr_session, closed_promise: *mut shim::Promise<()>, deadline: std::time::Instant) {
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).is_closing_ = true };

    // close the low-hanging fruit that can be closed immediately w/o consequences
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).utp_timer = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).verifier_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).save_timer_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).queue_timer_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).now_timer_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).rpc_server_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).dht_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).lpd_ = None };

    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).port_forwarding_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).bound_ipv6_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).bound_ipv4_ = None };

    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    if unsafe { (*this).mayWriteConfigDir() } {
        // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream); the three dereferences share one statement, so one block
        unsafe { (*this).torrent_queue_.to_file(&tr_session__QueueMediator::new(&(*this).config_dir_, &(*this).torrents_)) };
    }

    // Close the torrents in order of most active to least active
    // so that the most important announce=stopped events are
    // fired out first...
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    let mut torrents = unsafe { (*this).torrents_.get_all() };
    torrents.sort_by(|a, b| {
        // SAFETY: `a` is a live torrent pointer held in the session's torrent list (torrent liveness is a session invariant: the pointer comes from the session's torrent list); read-only access (as upstream)
        let a_cur = unsafe { (**a).bytes_downloaded_.ever() };
        // SAFETY: `b` is a live torrent pointer held in the session's torrent list (torrent liveness is a session invariant: the pointer comes from the session's torrent list); read-only access (as upstream)
        let b_cur = unsafe { (**b).bytes_downloaded_.ever() };
        b_cur.cmp(&a_cur) // larger xfers go first
    });
    for tor in torrents.iter() {
        tr_torrentFreeInSessionThread(*tor);
    }
    torrents.clear();
    // ...now that all the torrents have been closed, any remaining
    // `&event=stopped` announce messages are queued in the announcer.
    // Tell the announcer to start shutdown, which sends out the stop
    // events and stops scraping.
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).announcer_.as_mut().expect("announcer_").startShutdown() };
    // ...since global_ip_cache_ relies on web_ to update global addresses,
    // we tell it to stop updating before web_ starts to refuse new requests.
    // But we keep it intact for now, so that udp_core_ can continue.
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    let _ = unsafe { (*this).ip_cache_.as_ref().expect("ip_cache_").try_shutdown() };
    // ...and now that those are done, tell web_ that we're shutting
    // down soon. This leaves the `event=stopped` going but refuses any
    // new tasks.
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).web_.as_mut().expect("web_").startShutdown(crate::shim::milliseconds(10_000)) };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).cache = None };

    // recycle the now-unused save_timer_ here to wait for UDP shutdown
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    TR_ASSERT!(unsafe { (*this).save_timer_.is_none() });
    // [deviation: timer.002] BUG-95: the timer closure must be Send; both pointers travel as SessionPtr (a bare address)
    let this_sp = SessionPtr::new(this);
    let promise_sp = SessionPtr::new(closed_promise);
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    let new_save_timer = unsafe { (*this).timerMaker() }.create__2(Box::new(move || {
        // SAFETY: made on the session thread and fired there (closeImplPart1 runs on it); the session and the caller's promise outlive the timer, which closeImplPart2 stops before it sets the promise
        unsafe { tr_session::closeImplPart2(this_sp.get(), promise_sp.get(), deadline) }
    }));
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).save_timer_ = new_save_timer };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart1); no other reference to it is live across this access (as upstream)
    unsafe { (*this).save_timer_.as_mut().expect("save_timer_").start_repeating(crate::shim::milliseconds(50)) };
}
}
//| void tr_session::closeImplPart2(std::promise<void>* closed_promise, std::chrono::time_point<std::chrono::steady_clock> deadline)
//| {
//|     // try to keep web_ and the UDP announcer alive long enough to send out
//|     // all the &event=stopped tracker announces.
//|     // also wait for all ip cache updates to finish so that web_ can
//|     // safely destruct.
//|     if ((!web_->is_idle() || !announcer_udp_->is_idle() || !ip_cache_->try_shutdown()) &&
//|         std::chrono::steady_clock::now() < deadline)
//|     {
//|         announcer_->upkeep();
//|         return;
//|     }
//|
//|     save_timer_.reset();
//|
//|     this->announcer_.reset();
//|     this->announcer_udp_.reset();
//|
//|     stats().save();
//|     peer_mgr_.reset();
//|     openFiles().close_all();
//|     tr_utp_close(this);
//|     this->udp_core_.reset();
//|
//|     // tada we are done!
//|     closed_promise->set_value();
//| }
//|
impl tr_session {
/// # Safety
/// `this` points at the live session, on the session thread, with no reference to it live across the call; `closed_promise` is non-null and live for the call (D-111(a)).
// SAFETY: the caller upholds the pointer and liveness contract named in the function note (as upstream)
pub unsafe fn closeImplPart2(this: *mut tr_session, closed_promise: *mut shim::Promise<()>, deadline: std::time::Instant) {
    // try to keep web_ and the UDP announcer alive long enough to send out
    // all the &event=stopped tracker announces.
    // also wait for all ip cache updates to finish so that web_ can
    // safely destruct.
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
    if (!unsafe { (*this).web_.as_ref().expect("web_").is_idle() }
        // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
        || !unsafe { (*this).announcer_udp_.as_ref().expect("announcer_udp_").is_idle() }
        // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
        || !unsafe { (*this).ip_cache_.as_ref().expect("ip_cache_").try_shutdown() })
        && std::time::Instant::now() < deadline
    {
        // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
        unsafe { (*this).announcer_.as_mut().expect("announcer_").upkeep() };
        return;
    }

    // [deviation: session.560] BUG-16a (SESSION-B6): this runs inside save_timer_'s own callback, so the timer is stopped and its drop is deferred to the session thread queue instead of freeing the running timer and its executing closure here
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
    if let Some(mut t) = unsafe { (*this).save_timer_.take() } {
        t.stop();
        // SAFETY: the timer is handed over whole and dropped by the queued closure on the session thread; nothing else holds it
        let t = unsafe { shim::AssertSend::new(t) };
        // SAFETY: `this` is the live session (`# Safety` contract of closeImplPart2); the queued closure only drops the timer and runs on the session thread (as upstream)
        unsafe { tr_session::queue_session_thread(this, move || drop(t.into_inner())) };
    }

    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
    unsafe { (*this).announcer_ = None };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
    unsafe { (*this).announcer_udp_ = None };

    // [deviation: session.623] the const overload stats() const instead of the non-const accessor (RW-19d)
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); a shared temporary (save is `&self`)
    unsafe { (*this).stats__2().save() };
    // peer_mgr_ reset: the Drop of tr_session__peer_mgr_unique_ptr frees the old manager
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
    unsafe { (*this).peer_mgr_ = tr_session__peer_mgr_unique_ptr { ptr_: std::ptr::null_mut() } };
    // [deviation: session.623] the open_files_ field by place instead of the non-const openFiles() accessor (RW-19d)
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); only the open_files_ field is borrowed
    unsafe { (*this).open_files_.close_all() };
    // SAFETY: `this` is the live session (`# Safety` contract of closeImplPart2); tr_utp_close requires a live session, which holds here (as upstream)
    unsafe { tr_utp_close(this) };
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access (as upstream)
    unsafe { (*this).udp_core_ = None };
    // [deviation: session.621] BUG-102: web_ is dropped here, on the session thread, before the ip cache and before any
    // member drop on the tr_sessionClose caller (~tr_session drops it there, session.cc:1533). Its drop joins the curl
    // thread, whose last turn queues the remaining done functions behind this call; the promise below is queued after
    // them, so they all run before tr_sessionClose drops a member. A later fetch sees no web_ (fetch's `if (web_)`).
    // SAFETY: `this` is the live session (`# Safety` contract of closeImplPart2); this is the session thread, so no late
    // done function runs while the field is written. The curl thread holds no reference into web_ or its Box: it holds
    // its Arc of the web's shared state and its own boxed mediator (tr_session__WebMediatorSend: the session address,
    // session.620); in clamp it reads torrents_ by place, a session field
    // that tr_sessionClose drops later. The join cannot deadlock: the session thread
    // holds no lock across it (closeImplPart2 runs as the save timer's callback, which takes no lock; BUG-103/RW-19d
    // must not lock closeImplPart1/2); the curl thread only posts to the session thread (non-blocking: complete,
    // web.rs:561) and takes the session lock in two places, clamp (web.rs:338 -> session.rs:4040) and webseed
    // on_data_received (web.rs:346 -> webseed.rs:663, its post at :678), a lock that no thread holds while it waits for
    // the session thread (tr_sessionClose `# Safety`)
    drop(unsafe { (*this).web_.take() });
    // [deviation: session.617] BUG-99: the ip cache is dropped here, on the session thread, not with the session's members on the tr_sessionClose caller thread; on the deadline exit its in-flight query's done closure runs on this thread after web_'s shutdown and then finds its Weak dead, so every Rc/Weak count change stays on this thread
    // SAFETY: `this` is the live session passed by the caller (`# Safety` contract of closeImplPart2); no other reference to it is live across this access, and this is the session thread, which owns every Rc/Weak count of the cache
    drop(unsafe { (*this).ip_cache_.take() });

    // tada we are done!
    // [deviation: session.621] BUG-102 (replaces review R-3): the guard is made here, just before the final post, not
    // before web_'s drop. A panic in the tail above (web_'s drop, the ip cache's drop) therefore unwinds before any guard
    // exists and the promise stays unset: tr_sessionClose keeps waiting (closed_future.wait(), no deadline, so unbounded:
    // the closeImplPart1 deadline bounds only the part-1 drain) and never frees the session under a curl thread that
    // is detached on that unwind. This is not reachable today: Drop for tr_web discards the join result of a panicked
    // curl thread (web.rs:806-809) and tr_ip_cache's drop only reads its state and logs, so neither drop panics; the
    // wait would be a hang, chosen over a use after free. [deviation: session.629] BUG-109: in production a panic there
    // aborts the process (session_thread.018); the set during an unwind remains for test builds with the abort flag off
    let guard = ClosePromiseGuard(SessionPtr::new(closed_promise));
    // [deviation: session.621] the promise is set by a closure queued behind the done functions that web_'s drop
    // queued, so that they have all run when tr_sessionClose starts to drop the members (BUG-102); the guard also sets
    // it if that closure is dropped unrun (a panic on the session thread), as a finished closeImplPart2 did before
    // (BUG-109: in production a panic there aborts the process; this remains for test builds with the abort flag off).
    // It is the final post the session loop accepts (session_thread.017): later posts are refused and dropped unrun on
    // the posting thread, so no work runs behind the promise
    crate::session_thread::SessionLoops::post_final(this as usize, Box::new(move || drop(guard)));
}
}
// [gap: Rust-only] BUG-102: sets tr_sessionClose's promise when dropped, whether its closure ran on the session thread
// or was dropped unrun (an unwinding batch, or a registry miss on the queueing thread).
pub(crate) struct ClosePromiseGuard(SessionPtr<shim::Promise<()>>);
// BUG-109 test scaffolding: tests::bug109_regress G0/G1 build a guard on a local promise (absent from a non-test build)
#[cfg(test)]
impl ClosePromiseGuard {
    pub(crate) fn new_for_test(p: *mut shim::Promise<()>) -> Self {
        Self(SessionPtr::new(p))
    }
}
impl Drop for ClosePromiseGuard {
    fn drop(&mut self) {
        // [deviation: session.629] BUG-109: dropped during an unwind on any thread (today only the session thread: a
        // refused post_final drops it synchronously, not while unwinding), in abort mode the process aborts next (the
        // hook, or the backstop of session_thread.018); the promise stays unset, so tr_sessionClose never starts the member
        // drops beside the unwind. Test builds with the abort flag off keep the set (today's re-raise path).
        if std::thread::panicking() && crate::session_thread::session_thread_panic_aborts() {
            return;
        }
        // SAFETY: the promise is tr_sessionClose's local `closed_promise`, which that frame keeps until after the member
        // drops have joined the session thread (session_thread_'s drop), so it outlives this `&` on any thread; the
        // guard is made once per close and dropped once, so the promise is set exactly once (as upstream)
        unsafe { (*self.0.get()).set_value(()) };
    }
}
//| void tr_sessionClose(tr_session* session, size_t timeout_secs)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(!session->am_in_session_thread());
//|
//|     tr_logAddInfo(
//|         fmt::format(fmt::runtime(_("Transmission version {version} shutting down")), fmt::arg("version", LONG_VERSION_STRING)));
//|
//|     auto closed_promise = std::promise<void>{};
//|     auto closed_future = closed_promise.get_future();
//|     auto const deadline = std::chrono::steady_clock::now() + std::chrono::seconds{ timeout_secs };
//|     session->run_in_session_thread([&closed_promise, deadline, session]()
//|                                    { session->closeImplPart1(&closed_promise, deadline); });
//|     closed_future.wait();
//|
//|     delete session;
//| }
//|
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller is NOT on the session thread (the body asserts `!am_in_session_thread()`: it posts the close to that thread and waits for it), as upstream requires (BUG-55a, SESSION-B2). The call frees the session (field by field, then dealloc; BUG-100), so the pointer is invalid afterwards. An event a client registered on the session's event base (`SessionLoops::event_base`, `tr_session::event_base`) is not gated by the close and must be removed before the call: the members drop while the session thread still runs its loop until session_thread_'s drop joins it, and such an event must read no session memory.
/// The caller must not hold the session lock (`tr_sessionLock`) across the call: the curl thread waits on that lock (clamp, webseed on_data_received), the session thread waits on the curl thread's join (closeImplPart2), and the caller waits on the close promise, a deadlock (BUG-102 R-5; the same before the fix and upstream).
/// The session is consumed: a second tr_sessionClose of the same session, concurrent with the first or after it, is a contract breach. If its post to the session loop is refused (the first close's guard has closed the loop, or the session is gone; if the freed address was reused by a new session, the call closes that session instead of returning), a debug build aborts (assertion) and a release build returns at once without touching the session; a second close posted before the first close's guard is undefined, as upstream. A panic on the session thread aborts the process (BUG-109), so a close never meets a dead session thread.
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionClose(session: *mut tr_session, timeout_secs: usize) {
    TR_ASSERT!(!session.is_null());
    // RW-31f S4c: by the session loop registry (the address only)
    TR_ASSERT!(!crate::session_thread::SessionLoops::am_in_session_thread(session as usize).unwrap_or(false));

    // [deviation: session.351] fmt::format(fmt::runtime(_(...))) becomes bformat!; the gettext lookup is dropped
    tr_logAddInfo!(bformat!("Transmission version {} shutting down", shim::B(LONG_VERSION_STRING)));

    let mut closed_promise = shim::Promise::<()>::new();
    let closed_future = closed_promise.get_future();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(timeout_secs as u64);
    let closed_promise_ptr: *mut shim::Promise<()> = &mut closed_promise;
    // SAFETY: the pointer is live for the duration of this access (as upstream)
    let (session_p, promise_p) = (SessionPtr::new(session), SessionPtr::new(closed_promise_ptr));
    // [deviation: session.629] BUG-109: a session loop never dies with the process alive (session_thread.018), so a
    // refused post is a second tr_sessionClose of the same session (closed by the first close's guard, or freed): a
    // contract breach (# Safety). It never reaches the member drops (a double free): debug builds abort, release
    // builds return without touching the session (upstream would use the freed session_thread_). A refused closure is
    // dropped on the caller: its captures are two SessionPtrs and an Instant (no Drop), and `closed_promise` drops
    // unset with no waiter
    let posted = tr_session::run_in_session_thread_r(
        session,
        // SAFETY: the pointers wrapped above stay live until the session-thread closure has completed, as upstream
        move || unsafe { tr_session::closeImplPart1(session_p.get(), promise_p.get(), deadline) },
        (),
    );
    TR_ASSERT_MSG!(posted, b"tr_sessionClose: second close of the same session");
    if !posted {
        return;
    }
    closed_future.wait();
    // BUG-102 test hook H1 (test builds only): the closer is about to drop the first member
    #[cfg(test)]
    close_hooks::run(session as usize);
    // BUG-101 H1 test hook: drop this address's records so a session allocated at the reused address starts clean
    #[cfg(test)]
    let _ = bwgroup_hooks::take(session as usize);

    // [deviation: session.357] `delete session` (upstream) frees the boxed session field by field (session.618)
    // [deviation: session.618] BUG-100: the members are dropped one by one through their field places, in declaration
    // order (~tr_session's order), each under catch_unwind; after the last one the allocation is freed and the first
    // panic, if any, is re-raised (the drop glue's behaviour; a second panicking member aborts the process, as the glue
    // does). No whole-session Box or `&mut` is formed, so no retag of the whole object while the session
    // thread still runs (it is joined by session_thread_'s drop, field 49)
    let mut first_panic: Option<Box<dyn std::any::Any + Send>> = None;
    // SAFETY: session is the live session of tr_sessionInit (the constructor's Box::into_raw of a Box::new, BUG-101);
    // every field is dropped exactly once through its own place (the list is exhaustive: the guard after the struct), and
    // the allocation is freed once afterwards with the layout Box::new used. After BUG-102 the curl thread is joined and
    // every done function it posted has run (closeImplPart2: the guard's closure, which sets the promise, was queued
    // after them), and the session thread idles in its loop until session_thread_'s drop joins it. No post is accepted
    // after the close guard (session_thread.017), and no session-owned timer or socket event is left on the loop (their
    // owners were dropped on the session thread in closeImplPart1/2), so nothing on the session thread reads session
    // memory while the members drop. An event a client put on the session base (SessionLoops::event_base,
    // tr_session::event_base) is not gated by the closed flag: removing it before tr_sessionClose is the client's part of
    // the contract (BUG-100 T2 fires such a timer on purpose, and it reads no session memory). If the guard's closure was
    // dropped unrun (a panic on the session thread), the guard set the promise during that unwind; the curl thread was
    // joined before the guard existed (web_'s drop precedes it, DEV session.621)
    unsafe {
        with_tr_session_fields!(tr_session_drop_fields!(session, first_panic));
        std::alloc::dealloc(
            session.cast::<u8>(),
            std::alloc::Layout::new::<tr_session>(),
        );
    }
    if let Some(p) = first_panic {
        std::panic::resume_unwind(p);
    }
}
/// BUG-101 H1 test hook (Rust-only; compiled into test builds only): `bandwidthGroupRead` records, at entry, the session
/// address it was called for, whether the calling thread is that session's loop thread and whether the calling thread
/// holds the session lock. Keyed by address because tests run in parallel; `take` removes the entry.
#[cfg(test)]
pub(crate) mod bwgroup_hooks {
    use std::sync::{Mutex, PoisonError};
    #[derive(Clone, Copy, Debug)]
    pub(crate) struct Record {
        pub(crate) on_session_thread: bool,
        pub(crate) lock_held: bool,
        pub(crate) thread: std::thread::ThreadId,
    }
    static RECORDS: Mutex<Vec<(usize, Record)>> = Mutex::new(Vec::new());
    pub(crate) fn record(session: usize) {
        let on_session_thread = crate::session_thread::SessionLoops::am_in_session_thread(session).unwrap_or(false);
        let lock_held = crate::session_thread::SessionLoops::session_mutex(session).is_some_and(|m| m.held_by_current_thread());
        let rec = Record { on_session_thread, lock_held, thread: std::thread::current().id() };
        RECORDS.lock().unwrap_or_else(PoisonError::into_inner).push((session, rec));
    }
    /// Takes the records of `session` (one per bandwidthGroupRead call).
    pub(crate) fn take(session: usize) -> Vec<Record> {
        let mut all = RECORDS.lock().unwrap_or_else(PoisonError::into_inner);
        let (mine, rest): (Vec<_>, Vec<_>) = all.drain(..).partition(|(k, _)| *k == session);
        *all = rest;
        mine.into_iter().map(|(_, r)| r).collect()
    }
}
/// BUG-102 test hook H1 (Rust-only; compiled into test builds only, absent from a non-test build): a closure that a test
/// registers for one session address runs in tr_sessionClose after the close promise is set and before the first member
/// is dropped. Keyed by address because tests run in parallel; the entry is removed when it is taken, so it never fires
/// for a later session at the same address, and the closure runs after the registry lock is released. Precedent:
/// after_join_hook_ (session_thread.rs).
#[cfg(test)]
pub(crate) mod close_hooks {
    use std::sync::{Mutex, PoisonError};
    type Hook = Box<dyn FnOnce() + Send>;
    static CLOSE_HOOKS: Mutex<Vec<(usize, Hook)>> = Mutex::new(Vec::new());
    /// Registers `f` for the session at `session` (replacing an earlier entry for that address).
    pub(crate) fn set(session: usize, f: impl FnOnce() + Send + 'static) {
        let mut hooks = CLOSE_HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
        hooks.retain(|(k, _)| *k != session);
        hooks.push((session, Box::new(f)));
    }
    /// Takes the entry for `session`, if any, and runs it with the registry lock released.
    pub(crate) fn run(session: usize) {
        let hook = {
            let mut hooks = CLOSE_HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
            hooks.iter().position(|(k, _)| *k == session).map(|i| hooks.swap_remove(i).1)
        };
        if let Some(f) = hook {
            f();
        }
    }
}
/// BUG-109 test hook H2 (Rust-only; compiled into test builds only, absent from a non-test build): a closure that a test
/// registers for one config dir runs as the first statement of initImpl's closure in tr_sessionInitWithRPCCallback (on
/// the session thread). Keyed by the config dir because tests run in parallel (a sandbox dir is unique); the entry is
/// removed when it is taken. Same shape as close_hooks.
#[cfg(test)]
pub(crate) mod init_hooks {
    use std::sync::{Mutex, PoisonError};
    type Hook = Box<dyn FnOnce() + Send>;
    static INIT_HOOKS: Mutex<Vec<(Vec<u8>, Hook)>> = Mutex::new(Vec::new());
    /// Registers `f` for the session initialised in `config_dir` (replacing an earlier entry for that dir).
    pub(crate) fn set(config_dir: &[u8], f: impl FnOnce() + Send + 'static) {
        let mut hooks = INIT_HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
        hooks.retain(|(k, _)| k.as_slice() != config_dir);
        hooks.push((config_dir.to_vec(), Box::new(f)));
    }
    /// Takes the entry for `config_dir`, if any, and runs it with the lock released.
    pub(crate) fn run(config_dir: &[u8]) {
        let hook = {
            let mut hooks = INIT_HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
            hooks.iter().position(|(k, _)| k.as_slice() == config_dir).map(|i| hooks.swap_remove(i).1)
        };
        if let Some(f) = hook {
            f();
        }
    }
}
/// BUG-111 test hook (Rust-only; compiled into test builds only): a closure that a test registers for one config dir runs
/// on the constructing thread inside `tr_session::new_with_rpc_func`, right after the session loop is registered (and, on
/// the fixed code, the start gate posted) and before any of the constructor's field stores. It receives the session
/// address. Keyed by the config dir; the entry is removed when it is taken. Same shape as init_hooks.
#[cfg(test)]
pub(crate) mod ctor_hooks {
    use std::sync::{Mutex, PoisonError};
    type Hook = Box<dyn FnOnce(usize) + Send>;
    static CTOR_HOOKS: Mutex<Vec<(Vec<u8>, Hook)>> = Mutex::new(Vec::new());
    /// Registers `f` for the session constructed in `config_dir` (replacing an earlier entry for that dir).
    pub(crate) fn set(config_dir: &[u8], f: impl FnOnce(usize) + Send + 'static) {
        let mut hooks = CTOR_HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
        hooks.retain(|(k, _)| k.as_slice() != config_dir);
        hooks.push((config_dir.to_vec(), Box::new(f)));
    }
    /// Takes the entry for `config_dir`, if any, and runs it with `addr` and the lock released.
    pub(crate) fn run(config_dir: &[u8], addr: usize) {
        let hook = {
            let mut hooks = CTOR_HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
            hooks.iter().position(|(k, _)| k.as_slice() == config_dir).map(|i| hooks.swap_remove(i).1)
        };
        if let Some(f) = hook {
            f(addr);
        }
    }
}
//| namespace
//| {
//| namespace load_torrents_helpers
//| {
mod load_torrents_helpers {
use super::*;
//| auto get_remaining_files(std::string_view folder, std::vector<std::string>& queue_order)
//| {
//|     auto files = tr_sys_dir_get_files(folder);
//|     auto ret = std::vector<std::string>{};
//|     ret.reserve(std::size(files));
//|     std::sort(std::begin(queue_order), std::end(queue_order));
//|     std::sort(std::begin(files), std::end(files));
//|
//|     std::set_difference(
//|         std::begin(files),
//|         std::end(files),
//|         std::begin(queue_order),
//|         std::end(queue_order),
//|         std::back_inserter(ret));
//|
//|     // Read .torrent first if somehow a .magnet of the same hash exists
//|     // Example of possible cause: https://github.com/transmission/transmission/issues/5007
//|     std::stable_partition(
//|         std::begin(ret),
//|         std::end(ret),
//|         [](std::string_view name) { return tr_strv_ends_with(name, ".torrent"sv); });
//|
//|     return ret;
//| }
//|
pub fn get_remaining_files(folder: &[u8], queue_order: &mut Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    // [deviation: session.569]
    // [p6-fix: BUG-36] a listing error is logged (the result stays empty) instead of being dropped
    let mut error = crate::error::tr_error::new();
    let mut files = tr_sys_dir_get_files(folder, &mut |_: &[u8]| true, Some(&mut error));
    if error.operator_bool() {
        tr_logAddWarn!(bformat!("Couldn't list '{}': {} ({})", shim::B(folder), shim::B(error.message()), error.code()));
        files = Vec::new();
    }
    queue_order.sort();
    files.sort();

    // [deviation: session.353] std::set_difference over the two sorted ranges written as a filter with binary_search (the directory listing has no duplicates)
    let ret: Vec<Vec<u8>> = files.into_iter().filter(|f| queue_order.binary_search(f).is_err()).collect();

    // Read .torrent first if somehow a .magnet of the same hash exists
    // Example of possible cause: https://github.com/transmission/transmission/issues/5007
    // [deviation: session.353] std::stable_partition: partition keeps the relative order of both halves
    let (torrents, others): (Vec<Vec<u8>>, Vec<Vec<u8>>) =
        ret.into_iter().partition(|name| tr_strv_ends_with(name, b".torrent"));
    torrents.into_iter().chain(others).collect()
}
//| void session_load_torrents(tr_session* session, tr_ctor* ctor, std::promise<size_t>* loaded_promise)
//| {
//|     auto n_torrents = size_t{};
//|     auto const& folder = session->torrentDir();
//|
//|     auto load_func = [&folder, &n_torrents, ctor, buf = std::vector<char>{}](std::string_view name) mutable
//|     {
//|         if (tr_strv_ends_with(name, ".torrent"sv))
//|         {
//|             auto const path = tr_pathbuf{ folder, '/', name };
//|             if (ctor->set_metainfo_from_file(path.sv()) && tr_torrentNew(ctor, nullptr) != nullptr)
//|             {
//|                 ++n_torrents;
//|             }
//|         }
//|         else if (tr_strv_ends_with(name, ".magnet"sv))
//|         {
//|             auto const path = tr_pathbuf{ folder, '/', name };
//|             if (tr_file_read(path, buf) &&
//|                 ctor->set_metainfo_from_magnet_link(std::string_view{ std::data(buf), std::size(buf) }, nullptr) &&
//|                 tr_torrentNew(ctor, nullptr) != nullptr)
//|             {
//|                 ++n_torrents;
//|             }
//|         }
//|     };
//|
//|     auto queue_order = session->torrent_queue().from_file();
//|     for (auto const& filename : queue_order)
//|     {
//|         load_func(filename);
//|     }
//|     for (auto const& filename : get_remaining_files(folder, queue_order))
//|     {
//|         load_func(filename);
//|     }
//|
//|     if (n_torrents != 0U)
//|     {
//|         tr_logAddInfo(
//|             fmt::format(
//|                 fmt::runtime(tr_ngettext("Loaded {count} torrent", "Loaded {count} torrents", n_torrents)),
//|                 fmt::arg("count", n_torrents)));
//|     }
//|
//|     loaded_promise->set_value(n_torrents);
//| }
//| } // namespace load_torrents_helpers
//| } // namespace
//|
/// # Safety
/// All three pointers must be non-null, aligned and point at live objects of their type for the whole call: `loaded_promise` alive until `set_value` returns. As for tr_sessionLoadTorrents, the caller holds no reference to `session` or `ctor` across the call, and the function runs on the session thread (it re-enters the session, e.g. through `tr_torrentNew`) (BUG-104; BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-104)
pub unsafe fn session_load_torrents(session: *mut tr_session, ctor: *mut tr_ctor, loaded_promise: *mut shim::Promise<usize>) {
    let mut n_torrents: usize = 0;
    // [deviation: session.354] the folder is copied out of the session (upstream holds a const ref); the loads below can re-enter the session
    // SAFETY: session is the live session passed by the caller (as upstream)
    let folder: Vec<u8> = unsafe { (*session).torrentDir().clone() };

    let mut buf: Vec<u8> = Vec::new();
    let mut load_func = |name: &[u8]| {
        // [deviation: session.355] tr_pathbuf (tr_strbuf) replaced by a Vec<u8> join
        let path = || -> Vec<u8> { [&folder[..], &b"/"[..], name].concat() };
        let loaded = if tr_strv_ends_with(name, b".torrent") {
            let p = path();
            // SAFETY: the pointer is live for the duration of this access (as upstream)
            (unsafe { (*ctor).set_metainfo_from_file(&p, None) })
                // SAFETY: the pointer is live for the duration of this access (as upstream)
                && !unsafe { tr_torrentNew(Some(&mut *ctor), None) }.is_null()
        } else if tr_strv_ends_with(name, b".magnet") {
            tr_file_read(&path(), &mut buf, None)
                // SAFETY: the pointer is live for the duration of this access (as upstream)
                && unsafe { (*ctor).set_metainfo_from_magnet_link(&buf, None) }
                // SAFETY: the pointer is live for the duration of this access (as upstream)
                && !unsafe { tr_torrentNew(Some(&mut *ctor), None) }.is_null()
        } else {
            false
        };
        if loaded {
            n_torrents += 1;
        }
    };

    // SAFETY: session is the live session passed by the caller (as upstream)
    let mut queue_order: Vec<Vec<u8>> = unsafe { { let q = &mut (*session).torrent_queue_; q.from_file(&tr_session__QueueMediator::new(&(*session).config_dir_, &(*session).torrents_)) } };
    for filename in queue_order.iter() {
        load_func(filename.as_slice());
    }
    for filename in get_remaining_files(&folder, &mut queue_order) {
        load_func(filename.as_slice());
    }

    if n_torrents != 0 {
        // [deviation: session.352] tr_ngettext + fmt::format become bformat! with the plural picked by the count; gettext dropped
        if n_torrents == 1 {
            tr_logAddInfo!(bformat!("Loaded {} torrent", n_torrents));
        } else {
            tr_logAddInfo!(bformat!("Loaded {} torrents", n_torrents));
        }
    }

    // SAFETY: the promise is the waiter's stack promise; it is live until set_value has cloned its shared state, which
    // comes before the value is published, and the waiter frees it only after the publish (BUG-108); this is the only
    // access from this thread
    unsafe { (*loaded_promise).set_value(n_torrents) };
}
} // mod load_torrents_helpers
//| size_t tr_sessionLoadTorrents(tr_session* session, tr_ctor* ctor)
//| {
//|     using namespace load_torrents_helpers;
//|
//|     auto loaded_promise = std::promise<size_t>{};
//|     auto loaded_future = loaded_promise.get_future();
//|
//|     session->run_in_session_thread(session_load_torrents, session, ctor, &loaded_promise);
//|     loaded_future.wait();
//|     auto const n_torrents = loaded_future.get();
//|
//|     return n_torrents;
//| }
//|
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live, as upstream requires (BUG-55a, SESSION-B2). It may be called on or off the session thread; once the close guard is queued (BUG-102) it returns 0 without loading.
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionLoadTorrents(session: *mut tr_session, ctor: *mut tr_ctor) -> usize {
    // (`using namespace load_torrents_helpers;` is replaced by qualified paths below)
    let mut loaded_promise = shim::Promise::<usize>::new();
    let loaded_future = loaded_promise.get_future();

    // SAFETY: the pointer is live for the duration of this access (as upstream)
    let (session_p, ctor_p, promise_p) = (SessionPtr::new(session), SessionPtr::new(ctor), SessionPtr::new(&mut loaded_promise as *mut shim::Promise<usize>));
    // [deviation: session.626] BUG-102: a refused post (the session loop closed by the close guard, session_thread.017,
    // or gone) drops the closure, the only holder of promise_p, on this thread before `run` returns; nothing would then
    // set the promise, so return the empty result instead of waiting. The call is the one run_in_session_thread makes
    // (inline on the session thread, else queued); the pointers stay live until the closure has completed, as upstream
    if !crate::session_thread::SessionLoops::run(
        session as usize,
        // [deviation: session.628] BUG-104: session_load_torrents is an `unsafe fn`; this call is the dereference that used to sit inside it
        // SAFETY: `session` and `ctor` are the caller's pointers; exclusivity comes from the tr_sessionLoadTorrents contract (no caller reference held across the call; closure runs once on the session thread). `loaded_promise` is on this frame: `Future::wait` returns inside `set_value` (shim/conc.rs:453-458, 482-485) once the value is stored and the lock released, so the frame may pop while set_value's `&mut self` epilogue is live (open window BUG-108: the promise should move into the closure by value)
        Box::new(move || unsafe { load_torrents_helpers::session_load_torrents(session_p.get(), ctor_p.get(), promise_p.get()) }),
    ) {
        return 0;
    }
    loaded_future.wait();
    let n_torrents = loaded_future.get();

    n_torrents
}
//| size_t tr_sessionGetAllTorrents(tr_session* session, tr_torrent** buf, size_t buflen)
//| {
//|     auto& torrents = session->torrents();
//|     auto const n = std::size(torrents);
//|
//|     if (buflen >= n)
//|     {
//|         std::copy_n(std::begin(torrents), n, buf);
//|     }
//|
//|     return n;
//| }
//|
/// Returns the torrents as a `Vec` (BUG-55a); the caller no longer supplies an out-buffer. It takes the session by
/// reference (RW-17).
///
/// ```no_run
/// use libtransmission::session::{tr_session, tr_sessionGetAllTorrents};
/// use libtransmission::torrent::tr_torrent;
/// let p: *mut tr_session = std::ptr::null_mut();
/// // SAFETY: doctest only, never run
/// let _v: Vec<*mut tr_torrent> = tr_sessionGetAllTorrents(unsafe { &*p });
/// ```
// [deviation: session.624] RW-19d: `&tr_session`; the body only reads the table
pub fn tr_sessionGetAllTorrents(session: &tr_session) -> Vec<*mut tr_torrent> {
    // [deviation: session.356] BUG-55a: returns the torrents as a Vec instead of filling a `tr_torrent**` buffer (the buflen/size_t return form is gone; no caller used it)
    session.torrents__2().get_all()
}
//| // ---
//|
//| void tr_sessionSetPexEnabled(tr_session* session, bool enabled)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetPexEnabled(session: *mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     session->settings_.pex_enabled = enabled;
    // [deviation: session.602]
    // BUG-15a (SESSION-B4): the write goes through the session thread, under the session lock, like every other setter; callers on the session thread run it in place
    let session_p = SessionPtr::new(session);
    // SAFETY: session is live (asserted above, as upstream); the closure runs on the session thread
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let session = session_p.get();
                let _lock = tr_session::unique_lock(session as *const tr_session);
                (*session).settings_.pex_enabled = enabled;
            },
            (),
        )
    };
//| }
}
//|
//| bool tr_sessionIsPexEnabled(tr_session const* session)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionIsPexEnabled(session: *const tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     return session->allows_pex();
    // [deviation: session.602]
    // BUG-15a (SESSION-B4): the settings are read under the session lock, the one the session-thread writers hold
    // SAFETY: session is live (asserted above, as upstream)
    unsafe {
        let _lock = tr_session::unique_lock(session);
        (*session).allows_pex()
    }
//| }
}
//|
//| bool tr_sessionIsDHTEnabled(tr_session const* session)
//| {
pub fn tr_sessionIsDHTEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->allowsDHT();
    session.allowsDHT()
//| }
}
//|
//| void tr_sessionSetDHTEnabled(tr_session* session, bool enabled)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetDHTEnabled(session: *mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     if (enabled != session->allowsDHT())
//|     {
    // [deviation: session.602]
    // BUG-15a (SESSION-B4): the comparison runs inside the closure, on the session thread
    {
//|         session->run_in_session_thread(
//|             [session, enabled]()
//|             {
//|                 auto settings = session->settings_;
//|                 settings.dht_enabled = enabled;
//|                 session->setSettings(std::move(settings), false);
//|             });
        // SAFETY: session is live (the caller's contract); the helper runs the compare and setSettings on the session thread (as upstream)
        unsafe { set_in_session_thread(session, move |session| enabled == session.allowsDHT(), move |settings| settings.dht_enabled = enabled) };
//|     }
    }
//| }
}
//|
//| // ---
//|
//| bool tr_session::allowsUTP() const noexcept
//| {
impl tr_session {
    pub fn allowsUTP(&self) -> bool {
        // [deviation: session.605] BUG-15a (SESSION-B4): read under the session lock, the one the writers hold
        let _lock = self.session_lock();
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|     return settings_.utp_enabled;
//| #else
// [no-equivalent: preprocessor directive]
//|     return false;
//| #endif
        // [deviation: session.406] WITH_UTP is treated as defined (the Rust port always links libutp); both branches are kept as a constant test.
        const WITH_UTP_ENABLED: bool = true;
        if WITH_UTP_ENABLED { self.settings_.utp_enabled } else { false }
//| }
    }
}
//|
//| bool tr_sessionIsUTPEnabled(tr_session const* session)
//| {
// [deviation: session.608] RW-19 S2: a plain `&tr_session` getter (the reference makes TR_ASSERT(session != nullptr) hold)
pub fn tr_sessionIsUTPEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->allowsUTP();
    session.allowsUTP()
//| }
}
//|
//| void tr_sessionSetUTPEnabled(tr_session* session, bool enabled)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetUTPEnabled(session: *mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     if (enabled == session->allowsUTP())
//|     {
//|         return;
//|     }
    // [deviation: session.602]
    // BUG-15a (SESSION-B4): the comparison runs inside the closure, on the session thread
//|
//|     session->run_in_session_thread(
//|         [session, enabled]()
//|         {
//|             auto settings = session->settings_;
//|             settings.utp_enabled = enabled;
//|             settings.fixup_to_preferred_transports();
//|             session->setSettings(std::move(settings), false);
//|         });
    // SAFETY: session is live (the caller's contract); the helper runs the compare and setSettings on the session thread (as upstream)
    unsafe { set_in_session_thread(session, move |session| enabled == session.allowsUTP(), move |settings| { settings.utp_enabled = enabled; settings.fixup_to_preferred_transports(); }) };
//| }
}
//|
//| void tr_sessionSetLPDEnabled(tr_session* session, bool enabled)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetLPDEnabled(session: *mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     if (enabled != session->allowsLPD())
//|     {
    // [deviation: session.602]
    // BUG-15a (SESSION-B4): the comparison runs inside the closure, on the session thread
    {
//|         session->run_in_session_thread(
//|             [session, enabled]()
//|             {
//|                 auto settings = session->settings_;
//|                 settings.lpd_enabled = enabled;
//|                 session->setSettings(std::move(settings), false);
//|             });
        // SAFETY: session is live (the caller's contract); the helper runs the compare and setSettings on the session thread (as upstream)
        unsafe { set_in_session_thread(session, move |session| enabled == session.allowsLPD(), move |settings| settings.lpd_enabled = enabled) };
//|     }
    }
//| }
}
//|
//| bool tr_sessionIsLPDEnabled(tr_session const* session)
//| {
pub fn tr_sessionIsLPDEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->allowsLPD();
    session.allowsLPD()
//| }
}
//|
//| // ---
//|
//| void tr_sessionSetCacheLimit_MB(tr_session* session, size_t mbytes)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetCacheLimit_MB(session: *mut tr_session, mbytes: usize) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     session->settings_.cache_size_mbytes = mbytes;
    // SAFETY: session is live (asserted above, as upstream)
    unsafe { (*session).settings_.cache_size_mbytes = mbytes };
//|     session->cache->set_limit(Memory{ mbytes, Memory::Units::MBytes });
    // RW-19b S8a: through the executor, which runs a failed trim write's error step with no Cache borrow live
    let _ = tr_session::cache_run(session, |c, r| {
        c.set_limit_in(r, crate::values::Memory::new__2(mbytes as u64, crate::values::MemoryUnits::MBytes))
    });
//| }
}
//|
//| size_t tr_sessionGetCacheLimit_MB(tr_session const* session)
//| {
pub fn tr_sessionGetCacheLimit_MB(session: &tr_session) -> usize {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->settings_.cache_size_mbytes;
    session.settings_.cache_size_mbytes
//| }
}
//|
//| // ---
//|
//| void tr_sessionSetCompleteVerifyEnabled(tr_session* session, bool enabled)
//| {
pub fn tr_sessionSetCompleteVerifyEnabled(session: &mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.torrent_complete_verify_enabled = enabled;
    session.settings_.torrent_complete_verify_enabled = enabled;
//| }
}
//|
//| // ---
//|
//| void tr_session::setDefaultTrackers(std::string_view trackers)
//| {
impl tr_session {
    // BUG-16b (SESSION-B5): the `&mut self` form stays for callers that hold a `&mut tr_session` (rpcimpl.rs, DEFERRED); session-internal callers use the raw form.
    pub fn setDefaultTrackers(&mut self, trackers: &[u8]) {
        // SAFETY: self is the live session and is not used after the raw pointer is derived
        unsafe { tr_session::setDefaultTrackers__raw(self as *mut tr_session, trackers) };
    }
    // BUG-16b (SESSION-B5): raw receiver; the announcer re-enters the session through its own pointer, so no `&mut tr_session` is live across resetTorrent.
    // SAFETY: the caller passes the live session and holds no reference into it
    pub unsafe fn setDefaultTrackers__raw(this: *mut tr_session, trackers: &[u8]) {
//|     auto const oldval = default_trackers_;
        // SAFETY: `this` is the live session (see the function note); the `&mut` borrows end within this block, before the re-entrant call below
        let (oldval, parsed_ok) = unsafe {
            let oldval = (*this).default_trackers_.clone();
            let parsed = (*this).default_trackers_.parse(trackers);
            if parsed {
                (*this).settings_.default_trackers_str = trackers.to_vec();
            }
            (oldval, parsed)
        };
//|
//|     settings_.default_trackers_str = trackers;
//|     default_trackers_.parse(trackers);
        // [deviation: session.567] on a parse failure the old setting string is kept and a warning names the bad text (upstream stores the string although the list did not change).
        if !parsed_ok {
            tr_logAddWarn!(bformat!("Ignoring invalid default-trackers '{}'", shim::B(trackers)));
        }
//|
//|     // if the list changed, update all the public torrents
//|     if (default_trackers_ != oldval)
//|     {
        // SAFETY: as above
        if unsafe { (*this).default_trackers_.operator_ne(&oldval) } {
//|         for (auto* const tor : torrents())
//|         {
            // [deviation: session.404] the loop runs over a snapshot of the torrent list (get_all), so the announcer call does not borrow the torrent container.
            // SAFETY: `this` is the live session; the temporary `&tr_torrents` place borrow of the field (RW-19b C6s) ends with the snapshot
            let tors = unsafe { (*this).torrents_.get_all() };
            for tor in tors {
//|             if (tor->is_public())
//|             {
                // SAFETY: tor is a live torrent of this session (the list is the session's own)
                if unsafe { (*tor).is_public() } {
//|                 announcer_->resetTorrent(tor);
                    // SAFETY: as above (raw `this`, no field `&mut` held across the re-entrant call)
                    unsafe { (*this).announcer_.as_deref_mut().unwrap().resetTorrent(&*tor) };
//|             }
                }
//|         }
            }
//|     }
        }
//| }
    }
}
//|
//| void tr_sessionSetDefaultTrackers(tr_session* session, char const* trackers)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetDefaultTrackers(session: *mut tr_session, trackers: *const c_char) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     session->setDefaultTrackers(trackers != nullptr ? trackers : "");
    // SAFETY: session is live (asserted above, as upstream)
    unsafe { tr_session::setDefaultTrackers__raw(session, session_c_bytes_or_empty(trackers).map_or(&b""[..], |c| c.to_bytes())) };
//| }
}
//|
//| // ---
//|
//| tr_bandwidth& tr_session::getBandwidthGroup(std::string_view name)
//| {
impl tr_session {
    // [deviation: session.625] RW-19d: a raw receiver (D-19050 form B); the body borrows only bandwidth_groups_ and top_bandwidth_ by
    // field place, because the function is reached on the daemon thread (tr_torrent::init) while the session thread uses the session
    /// # Safety
    /// `this` must be the live session, and the caller must hold the session lock (tr_torrent::init, the RPC handlers) or be the init closure on the session thread (bandwidthGroupRead holds the lock there). The `'a` is not bounded by any borrow: the caller must not keep the result past the session's life, and must not keep it alive next to a second result for the same name (two calls yield two `&mut` to one group).
    // SAFETY: the caller upholds the `# Safety` contract above (RW-19d)
    pub unsafe fn getBandwidthGroup<'a>(this: *mut tr_session, name: &[u8]) -> &'a mut tr_bandwidth {
//|     auto& groups = this->bandwidth_groups_;
        // [deviation: session.405] the `groups` alias is bound by field place; top_bandwidth_ is borrowed shared next to it.
        // SAFETY: `this` is live (function note); two disjoint field places, bandwidth_groups_ exclusive and top_bandwidth_ shared.
        let (groups, top_bandwidth) = unsafe { (&mut (*this).bandwidth_groups_, &(*this).top_bandwidth_) };
//|
//|     for (auto const& [group_name, group] : groups)
//|     {
//|         if (group_name == name)
//|         {
//|             return *group;
//|         }
//|     }
        // [deviation: session.405] index search, then return; the Option<Box> is unwrapped (always Some for stored groups).
        if let Some(i) = groups.iter().position(|(group_name, _)| group_name.sv() == name) {
            return groups[i].1.as_deref_mut().unwrap();
        }
//|
//|     auto& [group_name, group] = groups.emplace_back(name, std::make_unique<tr_bandwidth>(&top_bandwidth_, true));
        let group = tr_bandwidth::new_shared(Some(top_bandwidth), true);
        groups.push((tr_interned_string::new__3(name), Some(group)));
//|     return *group;
        groups.last_mut().unwrap().1.as_deref_mut().unwrap()
//| }
    }
}
//|
//| // ---
//|
//| void tr_sessionSetPortForwardingEnabled(tr_session* session, bool enabled)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetPortForwardingEnabled(session: *mut tr_session, enabled: bool) {
//|     session->run_in_session_thread(
//|         [session, enabled]()
//|         {
//|             session->settings_.port_forwarding_enabled = enabled;
//|             session->port_forwarding_->set_enabled(enabled);
//|         });
    // SAFETY: session is live; the closure runs on the session thread (as upstream)
    let session_p = SessionPtr::new(session);
    // SAFETY: the pointers wrapped above stay live until the session-thread closure has completed, as upstream
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let session = session_p.get();
                (*session).settings_.port_forwarding_enabled = enabled;
                (*session).port_forwarding_.as_deref_mut().unwrap().set_enabled(enabled);
            },
            (),
        );
    }
//| }
}
//|
//| bool tr_sessionIsPortForwardingEnabled(tr_session const* session)
//| {
pub fn tr_sessionIsPortForwardingEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->port_forwarding_->is_enabled();
    session.port_forwarding_.as_deref().unwrap().is_enabled()
//| }
}
//|
//| // ---
//|
//| void tr_sessionReloadBlocklists(tr_session* session)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionReloadBlocklists(session: *mut tr_session) {
//|     session->blocklists_.load(session->blocklist_dir_, session->blocklist_enabled());
    // SAFETY: session is live (upstream contract); the enabled flag is read before the mutable borrow of blocklists_
    let enabled = unsafe { (*session).blocklist_enabled() };
    // [deviation: blocklist.108] RW-19b S3b (item 35b): the quiet load, then its emit with only `&Blocklists` live.
    // SAFETY: session is the live session passed by the caller (as upstream); load_quiet's `&mut Blocklists` ends with
    // its statement, and the emit borrows only the blocklists_ field (shared) across the observers' re-entry
    unsafe {
        (*session).blocklists_.load_quiet(&(*session).blocklist_dir_, enabled);
        (*session).blocklists_.emit_changed();
    }
//| }
}
//|
//| size_t tr_blocklistGetRuleCount(tr_session const* session)
//| {
// [deviation: session.608] RW-19 S6: a plain `&tr_session` getter (the reference makes TR_ASSERT(session != nullptr) hold)
pub fn tr_blocklistGetRuleCount(session: &tr_session) -> usize {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->blocklists_.num_rules();
    session.blocklists_.num_rules()
//| }
}
//|
//| bool tr_blocklistIsEnabled(tr_session const* session)
//| {
pub fn tr_blocklistIsEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->blocklist_enabled();
    session.blocklist_enabled()
//| }
}
//|
//| void tr_blocklistSetEnabled(tr_session* session, bool enabled)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_blocklistSetEnabled(session: *mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     session->set_blocklist_enabled(enabled);
    // [deviation: session.609] quiet part, then the emit with only `&Blocklists` live (observers read the session).
    // SAFETY: session is live (asserted above, as upstream); the session lock is held over both calls (RW-19d), so no other thread
    // that takes the session lock uses the session while the quiet call's `&mut tr_session` lives (it ends with its statement);
    // unlocked readers are the RW-19d rests (BUG-106); a caller off the session thread makes its own claim (tests only); the emit borrows only the
    // blocklists_ field (shared) across the observers' re-entry, which re-enters the recursive lock
    unsafe {
        // [deviation: session.609] RW-19d: the session lock first, over the quiet call and the emit, as the RPC row and setSettings hold
        // it for the same sequence; upstream takes no lock here
        let _lock = tr_session::unique_lock(session);
        #[cfg(test)]
        rw19d_hook("blocklist", session);
        (*session).set_blocklist_enabled_quiet(enabled);
        (*session).blocklists_.emit_changed();
    }
//| }
}
//|
//| bool tr_blocklistExists(tr_session const* session)
//| {
pub fn tr_blocklistExists(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->blocklists_.num_lists() > 0U;
    session.blocklists_.num_lists() > 0
//| }
}
//|
//| size_t tr_blocklistSetContent(tr_session* session, char const* content_filename)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_blocklistSetContent(session: *mut tr_session, content_filename: Option<&[u8]>) -> usize {
//|     auto const lock = session->unique_lock();
    // SAFETY: session is live (upstream contract); the guard holds only the session mutex address (D-081)
    let _lock = unsafe { tr_session::unique_lock(session as *const tr_session) };
//|     return session->blocklists_.update_primary_blocklist(content_filename, session->blocklist_enabled());
    // [deviation: session.408] a null `content_filename` (`None`) is mapped to the empty string; upstream passes the pointer unchecked.
    // SAFETY: session is live and locked above
    let enabled = unsafe { (*session).blocklist_enabled() };
    // [deviation: blocklist.108] RW-19b S3b (item 35b): the quiet update; on `Some(n)` its emit with only
    // `&Blocklists` live (still under the lock), then n; on `None` no emit and 0, as upstream's early return.
    // SAFETY: session is the live session passed by the caller (as upstream); the quiet call's `&mut Blocklists` ends
    // with its statement, and the emit borrows only the blocklists_ field (shared) across the observers' re-entry
    unsafe {
        let n_rules = (*session).blocklists_.update_primary_blocklist_quiet(content_filename.unwrap_or(b""), enabled);
        match n_rules {
            None => 0,
            Some(n) => {
                (*session).blocklists_.emit_changed();
                n
            }
        }
    }
//| }
}
//|
//| void tr_blocklistSetURL(tr_session* session, char const* url)
//| {
pub fn tr_blocklistSetURL(session: &mut tr_session, url: Option<&[u8]>) {
//|     session->setBlocklistUrl(url != nullptr ? url : "");
    session.setBlocklistUrl(url.unwrap_or(b""));
    // [deviation: session.400] the NUL-terminated copy returned by tr_blocklistGetURL is refreshed here (D-111(b)); the header writers of the URL refresh it too (see notes T5d-9).
    session.blocklist_url_c_ = crate::shim::c_str(session.blocklistUrl());
//| }
}
//|
//| char const* tr_blocklistGetURL(tr_session const* session)
//| {
pub fn tr_blocklistGetURL(session: &tr_session) -> *const c_char {
//|     return session->blocklistUrl().c_str();
    // [deviation: session.400] returns the stored NUL-terminated copy (D-106(b)), valid until the URL changes.
    session.blocklist_url_c_.as_ptr()
//| }
}
//|
//| // ---
//|
//| void tr_session::setRpcWhitelist(std::string_view whitelist) const
//| {
impl tr_session {
    pub fn setRpcWhitelist(&mut self, whitelist: &[u8]) {
//|     this->rpc_server_->set_whitelist(whitelist);
        // [deviation: session.402] `const` upstream; `&mut self` because the owned rpc server is mutated through the Option<Box>.
        // [deviation: session.403] upstream dereferences rpc_server_ unconditionally; the Rust Option is unwrapped (panic on None where upstream is UB).
        self.rpc_server_.as_deref_mut().unwrap().set_whitelist(whitelist);
//| }
    }
}
//|
//| void tr_session::useRpcWhitelist(bool enabled) const
//| {
impl tr_session {
    pub fn useRpcWhitelist(&mut self, enabled: bool) {
//|     this->rpc_server_->set_whitelist_enabled(enabled);
        // [deviation: session.402] `const` upstream (see setRpcWhitelist); [deviation: session.403] unwrap as above.
        self.rpc_server_.as_deref_mut().unwrap().set_whitelist_enabled(enabled);
//| }
    }
}
//|
//| bool tr_session::useRpcWhitelist() const
//| {
impl tr_session {
    // [deviation: session.402] the overload suffix `__2` names the getter (as useScript__2).
    pub fn useRpcWhitelist__2(&self) -> bool {
//|     return this->rpc_server_->is_whitelist_enabled();
        // [deviation: session.403] unwrap as above.
        self.rpc_server_.as_deref().unwrap().is_whitelist_enabled()
//| }
    }
}
//|
//| void tr_sessionSetRPCEnabled(tr_session* session, bool is_enabled)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetRPCEnabled(session: *mut tr_session, is_enabled: bool) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     session->rpc_server_->set_enabled(is_enabled);
    // SAFETY: session is live (asserted above, as upstream)
    unsafe { (*session).rpc_server_.as_deref_mut().unwrap().set_enabled(is_enabled) };
//| }
}
//|
//| bool tr_sessionIsRPCEnabled(tr_session const* session)
//| {
pub fn tr_sessionIsRPCEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->rpc_server_->is_enabled();
    session.rpc_server_.as_deref().unwrap().is_enabled()
//| }
}
//|
//| void tr_sessionSetRPCPort(tr_session* session, uint16_t hport)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetRPCPort(session: *mut tr_session, hport: u16) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     if (session->rpc_server_)
//|     {
    // SAFETY: session is live (asserted above, as upstream)
    if let Some(rpc_server) = unsafe { (*session).rpc_server_.as_deref_mut() } {
//|         session->rpc_server_->set_port(tr_port::from_host(hport));
        rpc_server.set_port(tr_port::from_host(hport));
//|     }
    }
//| }
}
//|
//| uint16_t tr_sessionGetRPCPort(tr_session const* session)
//| {
pub fn tr_sessionGetRPCPort(session: &tr_session) -> u16 {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->rpc_server_ ? session->rpc_server_->port().host() : uint16_t{};
    session.rpc_server_.as_deref().map_or(0u16, |rpc_server| rpc_server.port().host())
//| }
}
//|
//| void tr_sessionSetRPCCallback(tr_session* session, tr_rpc_func func, void* user_data)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; since BUG-89 (session.613) the pair is behind a Mutex, so this may be called from any thread (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn tr_sessionSetRPCCallback(session: *mut tr_session, func: tr_rpc_func, user_data: *mut c_void) {
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|
//|     session->rpc_func_ = func;
//|     session->rpc_func_user_data_ = user_data;
    // [deviation: session.613] BUG-89: both values are stored together under the pair's Mutex (race-free against
    // rpcNotify on the session thread); a poisoned lock is written through (into_inner), see rpcNotify
    // SAFETY: session is live (asserted above, as upstream); only a shared reference to the Mutex field is formed
    *unsafe { &(*session).rpc_func_ }.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = (func, user_data);
//| }
}
//|
//| void tr_sessionSetRPCWhitelist(tr_session* session, char const* whitelist)
//| {
pub fn tr_sessionSetRPCWhitelist(session: &mut tr_session, whitelist: Option<&[u8]>) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->setRpcWhitelist(whitelist != nullptr ? whitelist : "");
    session.setRpcWhitelist(whitelist.unwrap_or(b""));
//| }
}
//|
//| char const* tr_sessionGetRPCWhitelist(tr_session const* session)
//| {
pub fn tr_sessionGetRPCWhitelist(session: &tr_session) -> *const c_char {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->rpc_server_->whitelist().c_str();
    // [deviation: session.407] the NUL-terminated copy is owned by tr_rpc_server (whitelist_c_str, D-106(b)); see notes T5d-9.
    session.rpc_server_.as_deref().unwrap().whitelist_c_str()
//| }
}
//|
//| void tr_sessionSetRPCWhitelistEnabled(tr_session* session, bool enabled)
//| {
pub fn tr_sessionSetRPCWhitelistEnabled(session: &mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->useRpcWhitelist(enabled);
    session.useRpcWhitelist(enabled);
//| }
}
//|
//| bool tr_sessionGetRPCWhitelistEnabled(tr_session const* session)
//| {
pub fn tr_sessionGetRPCWhitelistEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->useRpcWhitelist();
    session.useRpcWhitelist__2()
//| }
}
//|
//| void tr_sessionSetRPCPassword(tr_session* session, char const* password)
//| {
pub fn tr_sessionSetRPCPassword(session: &mut tr_session, password: Option<&[u8]>) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->rpc_server_->set_password(password != nullptr ? password : "");
    session.rpc_server_.as_deref_mut().unwrap().set_password(password.unwrap_or(b""));
//| }
}
//|
//| char const* tr_sessionGetRPCPassword(tr_session const* session)
//| {
pub fn tr_sessionGetRPCPassword(session: &tr_session) -> *const c_char {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->rpc_server_->get_salted_password().c_str();
    // [deviation: session.407] the NUL-terminated copy is owned by tr_rpc_server (get_salted_password_c_str, D-106(b)); see notes T5d-9.
    session.rpc_server_.as_deref().unwrap().get_salted_password_c_str()
//| }
}
//|
//| void tr_sessionSetRPCUsername(tr_session* session, char const* username)
//| {
pub fn tr_sessionSetRPCUsername(session: &mut tr_session, username: Option<&[u8]>) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->rpc_server_->set_username(username != nullptr ? username : "");
    session.rpc_server_.as_deref_mut().unwrap().set_username(username.unwrap_or(b""));
//| }
}
//|
//| char const* tr_sessionGetRPCUsername(tr_session const* session)
//| {
pub fn tr_sessionGetRPCUsername(session: &tr_session) -> *const c_char {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->rpc_server_->username().c_str();
    // [deviation: session.407] the NUL-terminated copy is owned by tr_rpc_server (username_c_str, D-106(b)); see notes T5d-9.
    session.rpc_server_.as_deref().unwrap().username_c_str()
//| }
}
//|
//| void tr_sessionSetRPCPasswordEnabled(tr_session* session, bool enabled)
//| {
pub fn tr_sessionSetRPCPasswordEnabled(session: &mut tr_session, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->rpc_server_->set_password_enabled(enabled);
    session.rpc_server_.as_deref_mut().unwrap().set_password_enabled(enabled);
//| }
}
//|
//| bool tr_sessionIsRPCPasswordEnabled(tr_session const* session)
//| {
pub fn tr_sessionIsRPCPasswordEnabled(session: &tr_session) -> bool {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->rpc_server_->is_password_enabled();
    session.rpc_server_.as_deref().unwrap().is_password_enabled()
//| }
}
//|
//| // ---
//|
//| void tr_sessionSetScriptEnabled(tr_session* session, TrScript type, bool enabled)
//| {
pub fn tr_sessionSetScriptEnabled(session: &mut tr_session, type_: TrScript, enabled: bool) {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(type < TR_SCRIPT_N_TYPES);
    TR_ASSERT!((type_ as usize) < TR_SCRIPT_N_TYPES);
//|
//|     session->useScript(type, enabled);
    session.useScript(type_, enabled);
//| }
}
//|
//| bool tr_sessionIsScriptEnabled(tr_session const* session, TrScript type)
//| {
pub fn tr_sessionIsScriptEnabled(session: &tr_session, type_: TrScript) -> bool {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(type < TR_SCRIPT_N_TYPES);
    TR_ASSERT!((type_ as usize) < TR_SCRIPT_N_TYPES);
//|
//|     return session->useScript(type);
    session.useScript__2(type_)
//| }
}
//|
//| void tr_sessionSetScript(tr_session* session, TrScript type, char const* script)
//| {
pub fn tr_sessionSetScript(session: &mut tr_session, type_: TrScript, script: Option<&[u8]>) {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(type < TR_SCRIPT_N_TYPES);
    TR_ASSERT!((type_ as usize) < TR_SCRIPT_N_TYPES);
//|
//|     session->setScript(type, script != nullptr ? script : "");
    session.setScript(type_, script.unwrap_or(b""));
    // [deviation: session.401] setScript refreshed the NUL-terminated copy returned by tr_sessionGetScript (D-111(b)).
//| }
}
//|
//| char const* tr_sessionGetScript(tr_session const* session, TrScript type)
//| {
pub fn tr_sessionGetScript(session: &tr_session, type_: TrScript) -> *const c_char {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(type < TR_SCRIPT_N_TYPES);
    TR_ASSERT!((type_ as usize) < TR_SCRIPT_N_TYPES);
//|
//|     return session->script(type).c_str();
    // [deviation: session.401] returns the stored NUL-terminated copy (D-106(b)), not a temporary.
    session.script_c_[type_ as usize].0.as_ptr()
//| }
}
//|
//| // ---
//|
//| void tr_sessionSetQueueSize(tr_session* session, tr_direction dir, size_t max_simultaneous_torrents)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     if (dir == TR_DOWN)
//|     {
//|         session->settings_.download_queue_size = max_simultaneous_torrents;
//|     }
//|     else
//|     {
//|         session->settings_.seed_queue_size = max_simultaneous_torrents;
//|     }
//| }
//|
pub fn tr_sessionSetQueueSize(session: &mut tr_session, dir: tr_direction, max_simultaneous_torrents: usize) {
    TR_ASSERT!(tr_isDirection(dir));
    match dir {
        TR_DOWN => session.settings_.download_queue_size = max_simultaneous_torrents,
        _ => session.settings_.seed_queue_size = max_simultaneous_torrents,
    }
}
//| size_t tr_sessionGetQueueSize(tr_session const* session, tr_direction dir)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     return session->queueSize(dir);
//| }
//|
pub fn tr_sessionGetQueueSize(session: &tr_session, dir: tr_direction) -> usize {
    TR_ASSERT!(tr_isDirection(dir));
    session.queueSize(dir)
}
//| void tr_sessionSetQueueEnabled(tr_session* session, tr_direction dir, bool do_limit_simultaneous_torrents)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     if (dir == TR_DOWN)
//|     {
//|         session->settings_.download_queue_enabled = do_limit_simultaneous_torrents;
//|     }
//|     else
//|     {
//|         session->settings_.seed_queue_enabled = do_limit_simultaneous_torrents;
//|     }
//| }
//|
pub fn tr_sessionSetQueueEnabled(session: &mut tr_session, dir: tr_direction, do_limit_simultaneous_torrents: bool) {
    TR_ASSERT!(tr_isDirection(dir));
    match dir {
        TR_DOWN => session.settings_.download_queue_enabled = do_limit_simultaneous_torrents,
        _ => session.settings_.seed_queue_enabled = do_limit_simultaneous_torrents,
    }
}
//| bool tr_sessionGetQueueEnabled(tr_session const* session, tr_direction dir)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(tr_isDirection(dir));
//|
//|     return session->queueEnabled(dir);
//| }
//|
pub fn tr_sessionGetQueueEnabled(session: &tr_session, dir: tr_direction) -> bool {
    TR_ASSERT!(tr_isDirection(dir));
    session.queueEnabled(dir)
}
//| void tr_sessionSetQueueStalledMinutes(tr_session* session, int minutes)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(minutes > 0);
//|
//|     session->settings_.queue_stalled_minutes = minutes;
//| }
//|
pub fn tr_sessionSetQueueStalledMinutes(session: &mut tr_session, minutes: i32) {
    // [deviation: session.561] upstream asserts minutes > 0 (abort in debug, wraps to SIZE_MAX in release): a value
    // <= 0 is rejected here (old value kept) so no caller (RPC, settings, C API) can reach the narrowing.
    let Some(minutes) = usize::try_from(minutes).ok().filter(|m| *m > 0) else { return };
    session.settings_.queue_stalled_minutes = minutes;
}
//| void tr_sessionSetQueueStalledEnabled(tr_session* session, bool is_enabled)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->settings_.queue_stalled_enabled = is_enabled;
//| }
//|
pub fn tr_sessionSetQueueStalledEnabled(session: &mut tr_session, is_enabled: bool) {
    session.settings_.queue_stalled_enabled = is_enabled;
}
//| bool tr_sessionGetQueueStalledEnabled(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->queueStalledEnabled();
//| }
//|
pub fn tr_sessionGetQueueStalledEnabled(session: &tr_session) -> bool {
    session.queueStalledEnabled()
}
//| size_t tr_sessionGetQueueStalledMinutes(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->queueStalledMinutes();
//| }
//|
pub fn tr_sessionGetQueueStalledMinutes(session: &tr_session) -> usize {
    session.queueStalledMinutes()
}
//| // ---
//|
//| void tr_sessionSetAntiBruteForceThreshold(tr_session* session, int max_bad_requests)
//| {
//|     TR_ASSERT(session != nullptr);
//|     TR_ASSERT(max_bad_requests > 0);
//|
//|     session->rpc_server_->set_anti_brute_force_limit(max_bad_requests);
//| }
//|
pub fn tr_sessionSetAntiBruteForceThreshold(session: &mut tr_session, max_bad_requests: i32) {
    // [deviation: session.562] same as session.561: max_bad_requests <= 0 is rejected (old value kept), not asserted.
    let Some(max_bad_requests) = usize::try_from(max_bad_requests).ok().filter(|m| *m > 0) else { return };
    // [deviation: session.454] rpc_server_ is an Option in Rust; upstream dereferences it unconditionally.
    session.rpc_server_.as_deref_mut().unwrap().set_anti_brute_force_limit(max_bad_requests);
}
//| int tr_sessionGetAntiBruteForceThreshold(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->rpc_server_->get_anti_brute_force_limit();
//| }
//|
pub fn tr_sessionGetAntiBruteForceThreshold(session: &tr_session) -> i32 {
    // [deviation: session.454] see tr_sessionSetAntiBruteForceThreshold.
    session.rpc_server_.as_deref().unwrap().get_anti_brute_force_limit() as i32
}
//| void tr_sessionSetAntiBruteForceEnabled(tr_session* session, bool is_enabled)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     session->rpc_server_->set_anti_brute_force_enabled(is_enabled);
//| }
//|
pub fn tr_sessionSetAntiBruteForceEnabled(session: &mut tr_session, is_enabled: bool) {
    // [deviation: session.454] see tr_sessionSetAntiBruteForceThreshold.
    session.rpc_server_.as_deref_mut().unwrap().set_anti_brute_force_enabled(is_enabled);
}
//| bool tr_sessionGetAntiBruteForceEnabled(tr_session const* session)
//| {
//|     TR_ASSERT(session != nullptr);
//|
//|     return session->rpc_server_->is_anti_brute_force_enabled();
//| }
//|
pub fn tr_sessionGetAntiBruteForceEnabled(session: &tr_session) -> bool {
    // [deviation: session.454] see tr_sessionSetAntiBruteForceThreshold.
    session.rpc_server_.as_deref().unwrap().is_anti_brute_force_enabled()
}
//| // ---
//|
//| void tr_session::verify_remove(tr_torrent const* const tor)
//| {
//|     if (verifier_)
//|     {
//|         verifier_->remove(tor->info_hash());
//|     }
//| }
//|
impl tr_session {
// [deviation: session.624] RW-19d: `&self`; the body only reads verifier_
/// # Safety
/// The session is live (shared borrow); `tor` points at a live torrent of this session; the caller is on the session thread, as
/// upstream requires (BUG-55a, SESSION-B2, RW-19d).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn verify_remove(&self, tor: *const tr_torrent) {
    if let Some(verifier) = self.verifier_.as_deref() {
        // SAFETY: tor is a live torrent of this session (as upstream)
        verifier.remove(unsafe { (*tor).info_hash() });
    }
}
//| void tr_session::verify_add(tr_torrent* const tor)
//| {
//|     if (verifier_)
//|     {
//|         verifier_->add(std::make_unique<tr_torrent::VerifyMediator>(tor), tor->get_priority());
//|     }
//| }
//|
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55a, SESSION-B2).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn verify_add(&mut self, tor: *mut tr_torrent) {
    // SAFETY (D-115(a2)): `this` is derived once from `&mut self`; `self` is not used after it. Public `&mut self` receiver kept (upstream member signature, D-112 W2); the re-entry path is tr_verify_worker::add (it may start the worker thread, which reaches the session through the torrent's VerifyMediator). Phase 4 Miri list.
    let this: *mut tr_session = self as *mut tr_session;
    // SAFETY: `this` was just derived from the live `&mut self`; only a raw pointer to the boxed worker escapes, so no field borrow is held across the add call
    let verifier = unsafe { (*this).verifier_.as_deref().map(|v| v as *const tr_verify_worker) };
    if let Some(verifier) = verifier {
        // SAFETY: tor is a live torrent of this session (as upstream)
        let priority = unsafe { (*tor).get_priority() };
        // SAFETY: the pointer is live for the duration of this access (as upstream)
        unsafe {
            (*verifier).add(
                Some(Box::new(tr_torrent__VerifyMediator::new(tor))),
                priority,
            )
        };
    }
}
//| // ---
//| void tr_session::flush_torrent_files(tr_torrent_id_t const tor_id) const noexcept
//| {
//|     this->cache->flush_torrent(tor_id);
//| }
//|
// [deviation: session.453] `const noexcept` becomes a raw `this: *mut tr_session` receiver with place borrows of the Cache and the registry (upstream's unique_ptr<Cache> lets a const member call the non-const Cache); upstream's id form (RW-19b S8c), the flush through the executor.
pub(crate) fn flush_torrent_files(this: *mut tr_session, tor_id: tr_torrent_id_t) {
    let _ = tr_session::cache_run(this, |c, r| c.flush_torrent_in(r, tor_id));
}
//| void tr_session::close_torrent_files(tr_torrent_id_t const tor_id) noexcept
//| {
//|     this->cache->flush_torrent(tor_id);
//|     openFiles().close_torrent(tor_id);
//| }
//|
// [deviation: session.459] a failed close-flush is logged and its blocks discarded, not dropped silently (DISKIO-B2).
// RW-19b S8a: upstream's id form; the flush goes through the executor (a failed write's error step may stop this torrent
// and re-enter this fn: no Cache, registry or torrent borrow is live then).
pub(crate) fn close_torrent_files(this: *mut tr_session, tor_id: tr_torrent_id_t) {
    let err = tr_session::cache_run(this, |c, r| c.flush_torrent_in(r, tor_id));
    // SAFETY: `this` is the live session (it outlives all crate code that holds its pointer); only its boxed Cache and its fd pool are borrowed, never the whole session, each for its statement.
    unsafe {
        if err != 0 {
            tr_logAddError!(bformat!("Failed to flush torrent {}; its unwritten data is lost", tor_id));
            if let Some(cache) = (*this).cache.as_deref_mut() {
                cache.discard_torrent(tor_id);
            }
        }
        (*this).open_files_.close_torrent(tor_id);
    }
}
//| void tr_session::close_torrent_file(tr_torrent const& tor, tr_file_index_t file_num) noexcept
//| {
//|     this->cache->flush_file(tor, file_num);
//|     openFiles().close_file(tor.id(), file_num);
//| }
//|
// [deviation: session.459] RW-19b S8b: the torrent by id (the flush's error step may stop it inline).
pub(crate) fn close_torrent_file(this: *mut tr_session, tor_id: tr_torrent_id_t, file_num: tr_file_index_t) {
    let _ = tr_session::cache_flush_file(this, tor_id, file_num);
    // SAFETY: `this` is the live session (it outlives all crate code that holds its pointer); only its fd pool is borrowed, never the whole session.
    unsafe { (*this).open_files_.close_file(tor_id, file_num) };
}

// RW-19b S8a: the Cache's session entries and its executor (C10 form: safe fns over the raw session pointer).
// [deviation: cache.010]
/// Runs a Cache operation, then, for a failed write, tr_ioWrite's error step (local error, `tr_torrentStop`, inline on
/// the session thread) with no Cache, registry or torrent borrow live, then the Cache's own remaining steps
/// (`resume_after_failure`: cache.009). Returns the errno (0 on success; 0 for a failure of another torrent's span, which
/// the writer does not get, cache.009). With no Cache (session closed) nothing is cached and nothing runs. Before the error
/// step the torrent's queued-stop guard is lifted (review F1), so the stop's own close-flush does its real I/O.
pub(crate) fn cache_run(this: *mut tr_session, op: impl FnOnce(&mut Cache, &tr_torrents) -> Result<(), CacheFail>) -> i32 {
    // SAFETY: `this` is the live session (it outlives all crate code that holds its pointer, C10); the first Cache and registry borrows end when `op` returns, the guard-lift and resume borrows are taken afresh, each for its statement, so none is live at the error step, which may re-enter this fn (stop_now -> close_torrent_files); the torrent `&mut` of `tr_ioWrite_failed` ends with its call, and `tr_torrentStop` gets the registry's raw pointer. Every caller passes the torrent by id and holds no torrent reference across this call (the S2 residual of the own-form callers `cache_flush_file`/`flush_torrent_files` was closed by S8b/S8c, review F2).
    unsafe {
        let Some(cache) = (*this).cache.as_deref_mut() else { return 0 };
        let mut r = op(cache, &(*this).torrents_);
        loop {
            match r {
                Ok(()) => return 0,
                Err(CacheFail::Io(e)) => return e,
                Err(CacheFail::Write(f)) => {
                    if let Some(cache) = (*this).cache.as_deref_mut() {
                        cache.clear_stop_pending(f.tor_id);
                    }
                    let tor = (*this).torrents_.get(f.tor_id);
                    if !tor.is_null() && tr_ioWrite_failed(&mut *tor, &f.error) {
                        crate::torrent::tr_torrentStop(tor);
                    }
                    if f.resume.is_none() {
                        return f.error.code();
                    }
                    let Some(cache) = (*this).cache.as_deref_mut() else { return 0 };
                    r = cache.resume_after_failure(&(*this).torrents_, &f);
                }
            }
        }
    }
}

/// upstream `session->cache->write_block(tor_id, block, std::move(data))`, with the error step (RW-19b S8a, item 26d).
pub(crate) fn cache_write_block(this: *mut tr_session, tor_id: tr_torrent_id_t, block: tr_block_index_t, data: Option<Box<Cache__BlockData>>) -> i32 {
    // upstream moves a non-null unique_ptr in; a missing block is refused (EINVAL) instead of a session-thread panic
    tr_session::cache_run(this, move |c, r| match data {
        Some(d) => c.write(r, tor_id, block, *d),
        None => Err(CacheFail::Io(libc::EINVAL)),
    })
}

/// upstream `session->cache->flush_file(tor, file)`, with the error step (RW-19b S8a; the torrent by id since S8b).
pub(crate) fn cache_flush_file(this: *mut tr_session, tor_id: tr_torrent_id_t, file: tr_file_index_t) -> i32 {
    tr_session::cache_run(this, |c, r| c.flush_file_in(r, tor_id, file))
}

/// upstream `session->cache->read_block(tor, loc, len, setme)`. A read that crosses a cached block flushes it first
/// (port-only, cache.006); when that flush fails the read answers EIO and the error step is queued to the session
/// thread (R2, BUG-93): the caller may be a peer's pulse, which the stop would free (the swarm drops its peers). Until
/// that step runs, the Cache holds back every further read and write of the torrent (review F1: no I/O of it before the
/// stop, in this pulse too), when a stop will run (no local error yet, as tr_ioWrite's test).
// [deviation: cache.006]
pub(crate) fn cache_read(this: *mut tr_session, tor: &tr_torrent, loc: &crate::block_info::tr_block_info__Location, setme: &mut [u8]) -> i32 {
    // SAFETY: `this` is the live session (C10); the Cache and registry are place borrows for the read and the guard mark only; the queued task re-resolves the torrent by id when it runs (gone: nothing; already LOCAL: no second stop) and runs on the session thread, where the session is live.
    unsafe {
        let Some(cache) = (*this).cache.as_deref_mut() else { return libc::EIO };
        match cache.read(&(*this).torrents_, tor, loc, setme) {
            Ok(()) => 0,
            Err(CacheFail::Io(e)) => e,
            Err(CacheFail::Write(f)) => {
                if tor.error_.error_type() != TR_STAT_LOCAL_ERROR {
                    cache.set_stop_pending(&f);
                }
                let sp = SessionPtr::new(this);
                tr_session::queue_session_thread(this, move || {
                    let _ = tr_session::cache_run(sp.get(), move |_, _| Err(CacheFail::Write(f)));
                });
                libc::EIO
            }
        }
    }
}
}
//| // ---
//|
//| void tr_sessionSetQueueStartCallback(tr_session* session, void (*callback)(tr_session*, tr_torrent*, void*), void* user_data)
//| {
//|     session->setQueueStartCallback(callback, user_data);
//| }
//|
pub fn tr_sessionSetQueueStartCallback(session: &mut tr_session, callback: tr_session__queue_start_callback_t, user_data: *mut c_void) {
    session.setQueueStartCallback(callback, user_data);
}
//| void tr_sessionSetRatioLimitHitCallback(tr_session* session, tr_session_ratio_limit_hit_func callback, void* user_data)
//| {
//|     session->setRatioLimitHitCallback(callback, user_data);
//| }
//|
pub fn tr_sessionSetRatioLimitHitCallback(session: &mut tr_session, callback: tr_session_ratio_limit_hit_func, user_data: *mut c_void) {
    session.setRatioLimitHitCallback(callback, user_data);
}
//| void tr_sessionSetIdleLimitHitCallback(tr_session* session, tr_session_idle_limit_hit_func callback, void* user_data)
//| {
//|     session->setIdleLimitHitCallback(callback, user_data);
//| }
//|
pub fn tr_sessionSetIdleLimitHitCallback(session: &mut tr_session, callback: tr_session_idle_limit_hit_func, user_data: *mut c_void) {
    session.setIdleLimitHitCallback(callback, user_data);
}
//| void tr_sessionSetMetadataCallback(tr_session* session, tr_session_metadata_func callback, void* user_data)
//| {
//|     session->setMetadataCallback(callback, user_data);
//| }
//|
pub fn tr_sessionSetMetadataCallback(session: &mut tr_session, callback: tr_session_metadata_func, user_data: *mut c_void) {
    session.setMetadataCallback(callback, user_data);
}
//| void tr_sessionSetCompletenessCallback(tr_session* session, tr_torrent_completeness_func callback, void* user_data)
//| {
//|     session->setTorrentCompletenessCallback(callback, user_data);
//| }
//|
pub fn tr_sessionSetCompletenessCallback(session: &mut tr_session, callback: tr_torrent_completeness_func, user_data: *mut c_void) {
    session.setTorrentCompletenessCallback(callback, user_data);
}
//| tr_session_stats tr_sessionGetStats(tr_session const* session)
//| {
//|     return session->stats().current();
//| }
//|
pub fn tr_sessionGetStats(session: &tr_session) -> tr_session_stats {
    // stats__2 is the const accessor; `current()` is tr_stats' method (header type note in T5d-10.md).
    session.stats__2().current()
}
//| tr_session_stats tr_sessionGetCumulativeStats(tr_session const* session)
//| {
//|     return session->stats().cumulative();
//| }
//|
pub fn tr_sessionGetCumulativeStats(session: &tr_session) -> tr_session_stats {
    session.stats__2().cumulative()
}
//| void tr_sessionClearStats(tr_session* session)
//| {
//|     session->stats().clear();
//| }
//|
pub fn tr_sessionClearStats(session: &mut tr_session) {
    session.stats().clear();
}
//| // ---
//|
//| namespace
//| {
//| auto constexpr QueueInterval = 1s;
pub const QueueInterval: crate::shim::milliseconds = crate::shim::milliseconds(1000);
//| auto constexpr SaveInterval = 360s;
pub const SaveInterval: crate::shim::milliseconds = crate::shim::milliseconds(360_000);
//|
//| auto makeResumeDir(std::string_view config_dir)
//| {
//| #if defined(__APPLE__) || defined(_WIN32)
//|     auto dir = fmt::format("{:s}/Resume"sv, config_dir);
//| #else
//|     auto dir = fmt::format("{:s}/resume"sv, config_dir);
//| #endif
//|     tr_sys_dir_create(dir.c_str(), TR_SYS_DIR_CREATE_PARENTS, 0777);
//|     return dir;
//| }
//|
// [deviation: session.568] a directory that cannot be created is logged as a warning (upstream drops the error).
fn makeDirLogged(dir: &[u8]) {
    let mut error = crate::error::tr_error::new();
    if !tr_sys_dir_create__2(&dir.to_vec(), TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, Some(&mut error)) {
        tr_logAddWarn!(bformat!("Couldn't create '{}': {} ({})", shim::B(dir), shim::B(error.message()), error.code()));
    }
}
// The three make*Dir functions differ only by the sub-directory: join it as bytes, create it (logged), return it.
fn make_subdir(config_dir: &[u8], sub: &[u8]) -> Vec<u8> {
    let dir = [config_dir, b"/".as_slice(), sub].concat();
    makeDirLogged(&dir);
    dir
}
fn makeResumeDir(config_dir: &[u8]) -> Vec<u8> {
    // [deviation: session.456] the sub-directory name's case is picked by cfg! (upstream __APPLE__ / _WIN32); the path is joined as bytes.
    let sub: &[u8] = if cfg!(any(target_os = "macos", target_os = "ios", windows)) { b"Resume" } else { b"resume" };
    make_subdir(config_dir, sub)
}
//| auto makeTorrentDir(std::string_view config_dir)
//| {
//| #if defined(__APPLE__) || defined(_WIN32)
//|     auto dir = fmt::format("{:s}/Torrents"sv, config_dir);
//| #else
//|     auto dir = fmt::format("{:s}/torrents"sv, config_dir);
//| #endif
//|     tr_sys_dir_create(dir.c_str(), TR_SYS_DIR_CREATE_PARENTS, 0777);
//|     return dir;
//| }
//|
fn makeTorrentDir(config_dir: &[u8]) -> Vec<u8> {
    // [deviation: session.456] see makeResumeDir.
    let sub: &[u8] = if cfg!(any(target_os = "macos", target_os = "ios", windows)) { b"Torrents" } else { b"torrents" };
    make_subdir(config_dir, sub)
}
//| auto makeBlocklistDir(std::string_view config_dir)
//| {
//|     auto dir = fmt::format("{:s}/blocklists"sv, config_dir);
//|     tr_sys_dir_create(dir.c_str(), TR_SYS_DIR_CREATE_PARENTS, 0777);
//|     return dir;
//| }
//|
fn makeBlocklistDir(config_dir: &[u8]) -> Vec<u8> {
    // [deviation: session.456] see makeResumeDir.
    make_subdir(config_dir, b"blocklists")
}
//| auto makeConfigDirLock(std::string_view const config_dir)
//| {
//|     // A dir has to exist before it can be locked,
//|     // so create it here rather than wait for the first write.
//|     tr_sys_dir_create(std::string{ config_dir }, TR_SYS_DIR_CREATE_PARENTS, 0777);
//|     return tr_config_dir_lock{ config_dir };
//| }
//| } // namespace
//|
fn makeConfigDirLock(config_dir: &[u8]) -> tr_config_dir_lock {
    // A dir has to exist before it can be locked,
    // so create it here rather than wait for the first write.
    let _ = tr_sys_dir_create__2(&config_dir.to_vec(), TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, None);
    tr_config_dir_lock::new(config_dir)
}
//| tr_session::tr_session(std::string_view config_dir, tr_variant const& settings_dict)
//|     : config_dir_{ config_dir }
//|     , config_dir_lock_{ makeConfigDirLock(config_dir) }
//|     , resume_dir_{ makeResumeDir(config_dir) }
//|     , torrent_dir_{ makeTorrentDir(config_dir) }
//|     , blocklist_dir_{ makeBlocklistDir(config_dir) }
//|     , session_thread_{ tr_session_thread::create() }
//|     , timer_maker_{ std::make_unique<libtransmission::EvTimerMaker>(event_base()) }
//|     , settings_{ settings_dict }
//|     , session_id_{ tr_time }
//|     , peer_mgr_{ tr_peerMgrNew(this), &tr_peerMgrFree }
//|     , rpc_server_{ std::make_unique<tr_rpc_server>(this, tr_rpc_server::Settings{ settings_dict }) }
//|     , now_timer_{ timer_maker_->create([this]() { on_now_timer(); }) }
//|     , queue_timer_{ timer_maker_->create([this]() { on_queue_timer(); }) }
//|     , save_timer_{ timer_maker_->create([this]() { on_save_timer(); }) }
//| {
// Constructor. The C++ member initialisers (including the header default member initialisers that
// refer to `this`) are split as follows (R4.8, D-046, classes-ctors.md): values that do not need the
// session address are computed first, in member order; the struct literal then holds placeholders
// for the `this`-dependent members; once the Box exists, every such member is set through `this_ptr`
// in the upstream order, and the constructor returns `this_ptr` itself (BUG-101, below).
// [deviation: session.457] header default member initialisers (port forwarding, ip cache, web, cache,
// announcers, verifier) are run here instead of in the class; no upstream statement is dropped.
impl tr_session {
pub fn new(config_dir: &[u8], settings_dict: &tr_variant) -> *mut Self {
    // [deviation: session.613] BUG-89: the body is new_with_rpc_func's, with no RPC callback (as upstream's nullptr)
    Self::new_with_rpc_func(config_dir, settings_dict, None, std::ptr::null_mut())
}
// [deviation: session.613] BUG-89: the constructor also takes the RPC callback pair, so it is in the session before
// any start of the RPC server is queued (setSettings in initImpl; for a direct call with rpc-enabled,
// tr_rpc_server::start below, BUG-112) (tr_sessionInitWithRPCCallback)
// INVARIANT: the returned pointer stays valid until the single tr_sessionClose; the caller drops every holder (watchdir handler, speed probe, SessionRef copies) first.
// [deviation: session.619] BUG-101: returns the raw pointer of Box::into_raw below (upstream's `new` result), the same
// pointer the timers capture; rebuilding a Box from it after the timers were started gave the session a second pointer
// lineage for its life (Stacked Borrows: the Box retag invalidates the timers' pointer)
pub fn new_with_rpc_func(config_dir: &[u8], settings_dict: &tr_variant, rpc_func: tr_rpc_func, rpc_func_user_data: *mut c_void) -> *mut Self {
    // member initialisers that do not refer to `this`, in member order
    let config_dir_lock = makeConfigDirLock(config_dir);
    let resume_dir = makeResumeDir(config_dir);
    let torrent_dir = makeTorrentDir(config_dir);
    let blocklist_dir = makeBlocklistDir(config_dir);
    let mut session_thread = <dyn tr_session_thread>::create();
    let timer_maker = EvTimerMaker::new(session_thread.as_deref_mut().unwrap().event_base());
    let settings = tr_session__Settings::new__2(settings_dict);
    // [deviation: session.458] `tr_time` (time(nullptr)) is passed as the current-time function.
    let session_id = tr_session_id::new(Some(tr_time as fn() -> i64));
    let may_write_config_dir = config_dir_lock.status() != tr_config_dir_lock__Status::Contended;
    let session_stats = tr_stats::new(config_dir, tr_time(), may_write_config_dir);
    // The mediator-holding members are built with a placeholder session address and
    // re-created in place once the Box exists (see below): [deviation: session.457] stale
    // mediator address in the placeholder, overwritten before any use.
    let torrent_queue = tr_torrent_queue::new();
    // [deviation: session.590] SESSION-B11: the alt-speeds object owns its own mediator (a placeholder here, re-created below)
    let alt_speeds = tr_session_alt_speeds::new(Box::new(tr_session__AltSpeedMediator::new(std::ptr::null_mut())));

    let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
        config_dir_: config_dir.to_vec(),
        config_dir_lock_: config_dir_lock,
        resume_dir_: resume_dir,
        torrent_dir_: torrent_dir,
        blocklist_dir_: blocklist_dir,
        session_thread_: session_thread,
        timer_maker_: Box::new(timer_maker),
        // [deviation: session.302] NUL-terminated copies for the C API getters (D-111(b)).
        config_dir_c_: shim::c_str(config_dir),
        download_dir_c_: shim::c_str(&settings.download_dir),
        incomplete_dir_c_: shim::c_str(&settings.incomplete_dir),
        blocklist_url_c_: shim::c_str(&settings.blocklist_url),
        script_c_: ScriptSlot::from_settings(&settings),
        settings_: settings,
        queue_start_callback_: None,
        idle_limit_hit_callback_: None,
        ratio_limit_hit_cb_: None,
        got_metadata_cb_: None,
        completeness_func_: None,
        // [deviation: session.613] BUG-89: the pair is set from the constructor's arguments, before any RPC server start
        // is queued (new_unstarted + start below, BUG-112, or setSettings in initImpl), so no request can reach rpcNotify before it
        rpc_func_: std::sync::Mutex::new((rpc_func, rpc_func_user_data)),
        alt_speed_active_changed_func_: None,
        local_peer_port_: tr_port::default(),
        advertised_peer_port_: tr_port::default(),
        is_closing_: false,
        session_mutex_: std::sync::Arc::new(RecursiveMutex::new()),
        session_stats_: session_stats,
        default_trackers_: Default::default(),
        session_id_: session_id,
        open_files_: Default::default(),
        blocklists_: Default::default(),
        torrent_queue_: torrent_queue,
        bound_ipv4_: None,
        bound_ipv6_: None,
        udp_core_: None,
        top_bandwidth_: *tr_bandwidth::new__2(true),
        bandwidth_groups_: Vec::new(),
        port_forwarding_: None,
        alt_speeds_: alt_speeds,
        utp_context: std::ptr::null_mut(),
        torrents_: Default::default(),
        ip_cache_: None,
        web_mediator_: tr_session__WebMediator::new(std::ptr::null_mut()),
        web_: None,
        cache: None,
        peer_mgr_: tr_session__peer_mgr_unique_ptr { ptr_: std::ptr::null_mut() },
        lpd_: None,
        announcer_udp_: None,
        announcer_: None,
        dht_: None,
        rpc_server_: None,
        now_timer_: None,
        queue_timer_: None,
        save_timer_: None,
        verifier_: Some(tr_verify_worker::new()),
        utp_timer: None,
    }));

    // [deviation: session.641] BUG-111: the start gate's sender; the gate itself is posted right after the loop is registered
    let (gate_tx, gate_rx) = std::sync::mpsc::channel::<()>();
    // SAFETY: this_ptr is the live Box just created and stays valid for the whole block. It is not exclusive: the session thread S is
    // spawned above, but from the statement after `register_session_loop` until the constructor's end S is held behind the start gate
    // (session.641), so no turn of S (timer, socket, posted closure) overlaps these stores; only the register call itself and the
    // gate post run with S ungated.
    unsafe {
        let this = this_ptr;
        // RW-31f S4c (design r4 sec. 2.7): the session loop registry entry, before anything can queue (web, rpc server)
        (*this).session_thread_.as_deref().unwrap().register_session_loop(this as usize, std::sync::Arc::clone(&(*this).session_mutex_));
        // [deviation: session.641] BUG-111: start gate: S runs nothing until the constructor's last statement. The closure takes no
        // lock; if D unwinds, gate_tx drops and recv returns Err, so S goes on.
        let gated = crate::session_thread::SessionLoops::post(this as usize, Box::new(move || { let _ = gate_rx.recv(); }));
        TR_ASSERT!(gated);
        // [deviation: session.641] BUG-111 test hook (test builds only): runs here, before every field store below
        #[cfg(test)]
        ctor_hooks::run(config_dir, this as usize);
        (*this).torrent_queue_ = tr_torrent_queue::new();
        // [deviation: session.590] SESSION-B11: owned mediator
        (*this).alt_speeds_ = tr_session_alt_speeds::new(Box::new(tr_session__AltSpeedMediator::new(this)));
        // [deviation: session.600] BUG-43b (DHT-UDP-B3): owned mediator
        (*this).port_forwarding_ = <dyn tr_port_forwarding>::create(Box::new(tr_session__PortForwardingMediator::new(this)));
        (*this).ip_cache_ = Some(tr_ip_cache::create(Box::new(tr_session__IPCacheMediator::new(this))));
        (*this).web_mediator_ = tr_session__WebMediator::new(this);
        // [deviation: session.620] RW-19c S4: tr_web owns a second mediator value with the same session pointer; the field above is kept (A91's tests read it)
        (*this).web_ = Some(tr_web::create(Box::new(tr_session__WebMediatorSend(tr_session__WebMediator::new(this)))));
        (*this).cache = Some(Box::new(Cache::new(crate::values::Memory::new__2(2, crate::values::MemoryUnits::MBytes))));
        // [deviation: session.581] RW-19 S2: the announcer UDP mediator is created here and owned by tr_announcer_udp (no session field);
        // RW-19 S7: the Box impl of tr_announcer_udp__IntoMediator is the only one
        (*this).announcer_udp_ = <dyn tr_announcer_udp>::create(Box::new(tr_session__AnnouncerUdpMediator::new(this)) as Box<dyn tr_announcer_udp__Mediator>);
        // SAFETY: `this` is live (above). The announcer_udp_ object is reached through a raw pointer taken from the field place (addr_of_mut!), so no `&mut` to the field is live across create(); the `&mut dyn` handed to create() points at the boxed object, not at the field, and is the only access to it for the call. Re-entry path: the announcer created here is given the raw session pointer `this` and may reach `(*this).announcer_udp_` through it during create(); no `&mut` to that field is live across the call (D-115(a3)).
        let announcer_udp_field = std::ptr::addr_of_mut!((*this).announcer_udp_);
        let announcer_udp: *mut dyn tr_announcer_udp = &mut **(*announcer_udp_field).as_mut().unwrap();
        (*this).announcer_ = <dyn tr_announcer>::create(this, &mut *announcer_udp);
        (*this).peer_mgr_ = tr_session__peer_mgr_unique_ptr { ptr_: tr_peerMgrNew(this) };
        // [deviation: session.640] BUG-112: the server is stored before its start is posted (upstream's member initialiser posts
        // start_server from load, rpc-server.cc:1014, before rpc_server_ is assigned, session.cc:2286). The start goes through
        // `&self` of the stored box: no `&mut tr_rpc_server` is live on this thread once S can serve a request.
        let (rpc_server, rpc_want_start) = tr_rpc_server::new_unstarted(this, tr_rpc_server__Settings::new__2(settings_dict));
        (*this).rpc_server_ = Some(rpc_server);
        if rpc_want_start {
            (*this).rpc_server_.as_deref().unwrap().start();
        }
        // [deviation: timer.002] BUG-95: the timer closures must be Send; the session pointer travels as a SessionPtr (a bare address)
        let this_sp = SessionPtr::new(this);
        // SAFETY: `this` is the live session (the caller's raw pointer); no other reference to it is live across this access (as upstream). The closure's deref: the timers are armed on this (tr_sessionInit caller) thread and fire on the session thread after the gate is released (session.641); the writes before the arm happen-before the first fire (arming takes the loop's state lock, which the loop takes before a turn); the construction window after the arm (this function reads the config dir lock field below) is ordered only by the timers' interval. BUG-98 made the timers' own state (flags, interval, callback) safe to share with the loop thread, so that part is closed; what stays open is the owner object's construction window (BUG-101 (construction window): this function reads `this` while a timer may already fire).
        (*this).now_timer_ = (*this).timerMaker().create__2(Box::new(move || unsafe { tr_session::on_now_timer(this_sp.get()) }));
        // SAFETY: as the now timer above.
        (*this).queue_timer_ = (*this).timerMaker().create__2(Box::new(move || unsafe { tr_session::on_queue_timer(this_sp.get()) }));
        // SAFETY: as the now timer above.
        (*this).save_timer_ = (*this).timerMaker().create__2(Box::new(move || unsafe { tr_session::on_save_timer(this_sp.get()) }));
    }

    // SAFETY: as above; the timers exist and are only started here; S is gated (session.641).
    unsafe {
        let this = this_ptr;
//|     now_timer_->start_repeating(1s);
        (*this).now_timer_.as_deref_mut().unwrap().start_repeating(crate::shim::milliseconds(1000));
//|     queue_timer_->start_repeating(QueueInterval);
        (*this).queue_timer_.as_deref_mut().unwrap().start_repeating(QueueInterval);
//|     save_timer_->start_repeating(SaveInterval);
        (*this).save_timer_.as_deref_mut().unwrap().start_repeating(SaveInterval);
    }
//|
//|     // Warn here rather than in each client, and only when locking failed outright.
//|     // Nobody can then tell whether another session is using the dir.
//|     // A dir another session holds is a different matter. The caller decides what to do
//|     // about that (see tr_sessionConfigDirIsContended()).
//|     if (configDirLockStatus() == tr_config_dir_lock::Status::Unavailable)
//|     {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(
//|                     _("Couldn't claim '{path}'. If another session is using it, the two will "
//|                       "overwrite each other's settings, resume files and stats.")),
//|                 fmt::arg("path", config_dir_)));
//|     }
    // [deviation: session.451] the warning's fmt::format/fmt::runtime/_() becomes shim::fmt_runtime (blocklist.rs form); gettext dropped.
    // [deviation: session.619] BUG-101: configDirLockStatus()'s body on the field place, so no whole-session `&tr_session`
    // is formed on this thread (S is still gated, session.641; the field-place reads stay)
    // SAFETY: the pointer is live for the duration of this access (as upstream); only the config_dir_lock_ and config_dir_
    // fields are read, by place, and the session thread never writes either of them
    unsafe {
        if (*this_ptr).config_dir_lock_.status() == tr_config_dir_lock__Status::Unavailable {
            tr_logAddWarn!(shim::fmt_runtime(
                __!(b"Couldn't claim '{path}'. If another session is using it, the two will overwrite each other's settings, resume files and stats."),
                &[("path", &shim::B(&(*this_ptr).config_dir_))]
            ));
        }
    }
//| }
    // [deviation: session.641] BUG-111: release the start gate (the constructor's last statement)
    let _ = gate_tx.send(());
    this_ptr
}
}
//|
//| void tr_session::addIncoming(tr_peer_socket&& socket)
//| {
//|     tr_peerMgrAddIncoming(peer_mgr_.get(), std::move(socket));
//| }
//|
impl tr_session {
// [deviation: session.607] raw receiver: no `&mut tr_session` is live across the manager's add_incoming
/// # Safety
/// `this` must be the live session (non-null, aligned), with no reference to it live across the call; the caller holds the session thread, as upstream requires (BUG-55b).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b)
pub unsafe fn addIncoming(this: *mut tr_session, socket: tr_peer_socket) {
    // SAFETY: `this` is the live session (raw receiver) and peer_mgr_ its live peer manager, used on the session thread (BUG-55b).
    unsafe { (*(*this).peer_mgr_.ptr_).add_incoming(socket) };
}
//| void tr_session::addTorrent(tr_torrent* tor)
//| {
//|     tor->init_id(torrents().add(tor));
//|     torrent_queue_.add(tor->id());
//|
//|     tr_peerMgrAddTorrent(peer_mgr_.get(), tor);
//| }
// [deviation: session.607] raw receiver: no `&mut tr_session` is live across tr_peerMgrAddTorrent
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type for the whole call, with no other reference to it live, as upstream requires (BUG-55a, SESSION-B2). The caller holds the session lock (`tr_torrent::init` does, as upstream; BUG-91: off-thread readers take that lock) and, in steady state, is on the session thread: tr_torrentNew runs an add from another thread on the session thread (BUG-106 form B, DEV torrent.596), so the unlocked session-thread readers of the table are serialized with this write. Exceptions, run inline on the calling thread: a caller off the session thread that already holds the session lock (no production caller does) and a call with no registered session loop (construction or teardown windows: BUG-101, BUG-100/BUG-102).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55a, SESSION-B2)
pub unsafe fn addTorrent(this: *mut tr_session, tor: *mut tr_torrent) {
    #[cfg(test)]
    bug106_hook("add", this as usize);
    // SAFETY: `this` is the live session (raw receiver) and tor a live torrent of it (as upstream); the `&mut tr_torrents` is a place borrow of the field (RW-19b A3) and ends with its statement
    unsafe {
        let id = (*this).torrents_.add(tor);
        (*this).torrents_.set_bandwidth_share(id, (*tor).bandwidth__2().share()); // [deviation: torrents.003] SAFETY (A91 R3): the `&tr_torrent` of bandwidth__2 is shared, under the session lock and, in steady state, on the session thread (# Safety above; the daemon's add reaches here on the session thread since BUG-106 form B), with no `&mut` to tor live (# Safety), and ends with this statement; the table borrow is a place borrow as `add`'s
        (*tor).init_id(id);
    }
    // SAFETY: as above; the queue is the session field reached through the place `(*this).torrent_queue_`
    unsafe { (*this).torrent_queue_.add((*tor).id()) };

    // SAFETY: peer_mgr_ is this session's live peer manager and tor is the live torrent being added (BUG-55b).
    unsafe { tr_peerMgrAddTorrent((*this).peer_mgr_.ptr_, tor) };
}
}

#[cfg(test)]
pub(crate) mod bug14_tests {
    use super::*;
    use std::sync::{MutexGuard, PoisonError};

    // [BUG-69] the log level/queue are process-global: these tests take turns on the one shared
    // `global_state_lock` (the same lock every other log-state test holds) and filter by their own marker.
    // `lock()` keeps the old `LOG_TURN.lock().unwrap_or_else(..)` call shape for stats.rs.
    pub(crate) struct LogTurn;
    pub(crate) static LOG_TURN: LogTurn = LogTurn;
    impl LogTurn {
        pub(crate) fn lock(&self) -> Result<MutexGuard<'static, ()>, PoisonError<MutexGuard<'static, ()>>> {
            Ok(crate::shim::gtest::global_state_lock())
        }
    }

    fn tmp_dir(label: &str) -> String {
        let d = std::env::temp_dir().join(format!("bug14-{}-{}", label, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.to_str().unwrap().to_string()
    }

    pub(crate) fn log_begin() {
        tr_logSetQueueEnabled(true);
        tr_logSetLevel(TR_LOG_DEBUG);
        let _ = tr_logGetQueue_vec();
    }

    // the (level, message) pairs queued since log_begin
    pub(crate) fn log_take() -> Vec<(i32, String)> {
        let out: Vec<(i32, String)> =
            tr_logGetQueue_vec().iter().map(|m| (m.level.0 as i32, String::from_utf8_lossy(&m.message).to_string())).collect();
        tr_logSetQueueEnabled(false);
        tr_logSetLevel(TR_LOG_ERROR);
        out
    }

    fn quiet_settings(dir: &str, port: i64) -> tr_variant {
        crate::utils::tr_lib_init();
        let mut settings = tr_sessionGetDefaultSettings();
        {
            let map = settings.get_if::<tr_variant__Map>().unwrap();
            map.insert_or_assign(TR_KEY_port_forwarding_enabled as tr_quark, false);
            map.insert_or_assign(TR_KEY_dht_enabled as tr_quark, false);
            map.insert_or_assign(TR_KEY_lpd_enabled as tr_quark, false);
            map.insert_or_assign(TR_KEY_rpc_enabled as tr_quark, false);
            map.insert_or_assign(TR_KEY_message_level as tr_quark, TR_LOG_ERROR.0 as i64);
            map.insert_or_assign(TR_KEY_peer_port_random_on_start as tr_quark, false);
            map.insert_or_assign(TR_KEY_peer_port as tr_quark, port);
            map.insert_or_assign(TR_KEY_download_dir as tr_quark, dir.as_bytes());
            map.insert_or_assign(TR_KEY_incomplete_dir as tr_quark, dir.as_bytes());
        }
        settings
    }

    pub(crate) fn sess<'a>(p: *mut tr_session) -> &'a mut tr_session {
        // SAFETY: every caller passes a live session from tr_sessionInit that is not closed yet.
        unsafe { &mut *p }
    }

    fn free_port() -> i64 {
        std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port() as i64
    }

    // SESSION-B1
    #[test]
    fn rebind_same_port_drops_old_listener_first() {
        // [BUG-69] session init/close change the process-global log level and queue
        let _turn = LOG_TURN.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tmp_dir("b1");
        let port = free_port();
        let settings = quiet_settings(&dir, port);
        let session = tr_sessionInit(dir.as_bytes(), true, &settings);
        let before = sess(session).bound_ipv4_.as_ref().map(|b| is_valid_socket(b.socket_));
        assert_eq!(before, Some(true), "the first bind failed");
        let mut next = tr_sessionGetSettings(sess(session));
        next.get_if::<tr_variant__Map>().unwrap().insert_or_assign(TR_KEY_bind_address_ipv4 as tr_quark, b"127.0.0.1".as_slice());
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSet(session, &next) };
        let after = sess(session).bound_ipv4_.as_ref().map(|b| is_valid_socket(b.socket_));
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionClose(session, 5) };
        assert_eq!(after, Some(true), "the rebind on the same port left a dead listener (EADDRINUSE)");
    }

    // SESSION-B15
    #[test]
    fn invalid_default_trackers_keeps_old_string_and_warns() {
        let _turn = LOG_TURN.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tmp_dir("b15");
        let settings = quiet_settings(&dir, free_port());
        let session = tr_sessionInit(dir.as_bytes(), true, &settings);
        sess(session).setDefaultTrackers(b"udp://tracker.bug14.example:80/announce");
        let good = sess(session).settings_.default_trackers_str.clone();
        log_begin();
        sess(session).setDefaultTrackers(b"not a url bug14bad");
        let logs = log_take();
        let kept = sess(session).settings_.default_trackers_str.clone();
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionClose(session, 5) };
        assert!(!good.is_empty());
        assert_eq!(kept, good, "the setting string changed although the list did not");
        assert!(logs.iter().any(|(l, m)| *l == TR_LOG_WARN.0 as i32 && m.contains("bug14bad")), "no warning naming the bad text: {:?}", logs);
    }

    // SESSION-B16
    #[test]
    fn dir_create_failure_is_logged() {
        let _turn = LOG_TURN.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tmp_dir("b16");
        let blocker = format!("{}/blocker", dir);
        std::fs::write(&blocker, b"x").unwrap();
        log_begin();
        let _ = makeResumeDir(blocker.as_bytes());
        let _ = makeTorrentDir(blocker.as_bytes());
        let _ = makeBlocklistDir(blocker.as_bytes());
        let logs = log_take();
        let n = logs.iter().filter(|(l, m)| *l == TR_LOG_WARN.0 as i32 && m.contains("blocker")).count();
        assert_eq!(n, 3, "{:?}", logs);
    }

    // SESSION-B20
    #[test]
    fn corrupt_settings_json_is_logged_and_kept_as_bad() {
        let _turn = LOG_TURN.lock().unwrap_or_else(|e| e.into_inner());
        crate::utils::tr_lib_init();
        let dir = tmp_dir("b20");
        let original = b"{\"peer-port\": 1,}";
        std::fs::write(format!("{}/settings.json", dir), original).unwrap();
        log_begin();
        let _ = tr_sessionLoadSettings(dir.as_bytes(), None);
        let load_logs = log_take();
        assert!(load_logs.iter().any(|(l, m)| *l == TR_LOG_ERROR.0 as i32 && m.contains("settings.json")), "load logged nothing: {:?}", load_logs);

        let settings = quiet_settings(&dir, free_port());
        log_begin();
        let session = tr_sessionInit(dir.as_bytes(), true, &settings);
        tr_sessionSaveSettings(sess(session), dir.as_bytes(), &tr_variant::make_map(0));
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionClose(session, 5) };
        let logs = log_take();
        let bad = std::fs::read(format!("{}/settings.json.bad", dir));
        assert_eq!(bad.ok().as_deref(), Some(original.as_slice()), "the corrupt file was not kept");
        assert!(logs.iter().any(|(l, m)| *l == TR_LOG_ERROR.0 as i32 && m.contains("settings.json.bad")), "{:?}", logs);
        // the fresh file is valid again
        let fresh = std::fs::read_to_string(format!("{}/settings.json", dir)).unwrap();
        assert!(fresh.contains("peer-port"));
    }
}
