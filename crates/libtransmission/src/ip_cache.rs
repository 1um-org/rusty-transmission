use crate::*;
//@ upstream: libtransmission/ip-cache.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono> // std::chrono::milliseconds
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
//| #include <condition_variable>
// [no-equivalent: #include of C++ standard library]
//| #include <memory> // std::unique_ptr
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <shared_mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/web.h"
use crate::web::*;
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
//| /**
//|  * Cache IP addresses.
//|  *
//|  * This class caches 3 useful info:
//|  * 1. Whether your machine supports the IP protocol
//|  * 2. Source address used for global connections
//|  * 3. Global address (IPv4 public address/IPv6 global unicast address)
//|  *
//|  * The idea is, if this class successfully cached a source address, that means
//|  * your system is capable in that IP protocol. And if the global address is
//|  * the same as the source address, then you are not behind a NAT.
//|  */
//| class tr_ip_cache : public std::enable_shared_from_this<tr_ip_cache>
//| {
//| public:
// [no-equivalent: access specifier]
//|     struct Mediator
//|     {
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|
//|         virtual void fetch(tr_web::FetchOptions&& /* options */)
// [no-equivalent: trait member; body in trait tr_ip_cache__Mediator at class end]
//|         {
// [no-equivalent: trait member; body in trait tr_ip_cache__Mediator at class end]
//|         }
// [no-equivalent: trait member; body in trait tr_ip_cache__Mediator at class end]
//|
// [no-equivalent: trait member; body in trait tr_ip_cache__Mediator at class end]
//|         [[nodiscard]] virtual std::string_view settings_bind_addr(tr_address_type /* type */)
// [no-equivalent: trait member; body in trait tr_ip_cache__Mediator at class end]
//|         {
// [no-equivalent: trait member; body in trait tr_ip_cache__Mediator at class end]
//|             return {};
// [no-equivalent: trait member; body in trait tr_ip_cache__Mediator at class end]
//|         }
// [no-equivalent: trait member; body in trait tr_ip_cache__Mediator at class end]
//|
//|         [[nodiscard]] virtual libtransmission::TimerMaker& timer_maker() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_ip_cache__Mediator below]
//|     };
pub trait tr_ip_cache__Mediator {
    // [deviation: ip_cache.018] fetch and settings_bind_addr take `&self`: the cache owns the mediator and a synchronous done callback re-enters fetch (UNS-14)
    fn fetch(&self, options: tr_web__FetchOptions) {}
    fn settings_bind_addr(&self, r#type: tr_address_type) -> &[u8] {
        &[]
    }
    // [deviation: timer.001] RW-19 S5 (RW-17b): `&self` returning `&dyn TimerMaker` (upstream non-const pure virtual)
    fn timer_maker(&self) -> &dyn TimerMaker;
}
//|
//|     static std::shared_ptr<tr_ip_cache> create(Mediator& mediator);
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_ip_cache() = delete;
// [no-equivalent: deleted special member]
//|     ~tr_ip_cache();
// [no-equivalent: declaration; definition in source section]
//|     tr_ip_cache(tr_ip_cache const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_ip_cache(tr_ip_cache&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_ip_cache& operator=(tr_ip_cache const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_ip_cache& operator=(tr_ip_cache&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     bool try_shutdown() noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::optional<tr_address> global_addr(tr_address_type type) const noexcept
//|     {
impl tr_ip_cache {
pub fn global_addr(&self, r#type: tr_address_type) -> Option<tr_address> {
//|         auto const lock = std::shared_lock{ global_addr_mutex_[type] };
// [deviation: ip_cache.018] one state mutex replaces the per-protocol shared mutexes
//|         return global_addr_[type];
return self.state().global_addr_[r#type.0 as usize];
//|     }
} }
//|
//|     [[nodiscard]] std::optional<tr_address> source_addr(tr_address_type type) const noexcept
//|     {
impl tr_ip_cache {
pub fn source_addr(&self, r#type: tr_address_type) -> Option<tr_address> {
//|         auto const lock = std::shared_lock{ source_addr_mutex_[type] };
// [deviation: ip_cache.018]
//|         return source_addr_[type];
return self.state().source_addr_[r#type.0 as usize];
//|     }
} }
//|
//|     [[nodiscard]] tr_address bind_addr(tr_address_type type) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     bool set_global_addr(tr_address const& addr_new) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     void update_addr(tr_address_type type) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void update_global_addr(tr_address_type type) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void update_source_addr(tr_address_type type) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // Only use as a callback for web_->fetch()
//|     void on_response_ip_query(tr_address_type type, tr_web::FetchResponse const& response) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto has_ip_protocol(tr_address_type type) const noexcept
//|     {
impl tr_ip_cache {
pub fn has_ip_protocol(&self, r#type: tr_address_type) -> bool {
//|         return has_ip_protocol_[type];
return self.state().has_ip_protocol_[r#type.0 as usize];
//|     }
} }
//|
//| private:
// [no-equivalent: access specifier]
//|     template<typename T>
//|     using array_ip_t = std::array<T, NUM_TR_AF_INET_TYPES>;
type tr_ip_cache__array_ip_t<T> = [T; NUM_TR_AF_INET_TYPES.0 as usize];
//|
//|     explicit tr_ip_cache(Mediator& mediator_in);
// [no-equivalent: declaration; definition in source section]
//|
//|     void unset_global_addr(tr_address_type type) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void set_source_addr(tr_address const& addr_new) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void unset_addr(tr_address_type type) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     void start_timer(tr_address_type type, std::chrono::milliseconds msec) noexcept
//|     {
impl tr_ip_cache {
// [deviation: ip_cache.018] locks for the interior state; a poisoned lock is still usable (the data are plain values)
fn state(&self) -> std::sync::MutexGuard<'_, tr_ip_cache__State> {
    self.state_.lock().unwrap_or_else(|e| e.into_inner())
}
fn timers(&self) -> std::sync::MutexGuard<'_, tr_ip_cache__array_ip_t<Option<Box<dyn Timer>>>> {
    self.upkeep_timers_.lock().unwrap_or_else(|e| e.into_inner())
}
fn start_timer(&self, r#type: tr_address_type, msec: milliseconds) {
//|         upkeep_timers_[type]->start_repeating(msec);
self.timers()[r#type.0 as usize].as_mut().unwrap().start_repeating(msec);
//|     }
} }
//|
//|     void stop_timer(tr_address_type type) noexcept
//|     {
impl tr_ip_cache {
fn stop_timer(&self, r#type: tr_address_type) {
//|         upkeep_timers_[type]->stop();
self.timers()[r#type.0 as usize].as_mut().unwrap().stop();
//|     }
} }
//|
//|     [[nodiscard]] bool set_is_updating(tr_address_type type) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     void unset_is_updating(tr_address_type type) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     Mediator& mediator_;
// [no-equivalent: field; see struct tr_ip_cache below]
//|
//|     enum class is_updating_t : uint8_t
//|     {
//|         NO = 0,
impl tr_ip_cache__is_updating_t {
    const NO: tr_ip_cache__is_updating_t = tr_ip_cache__is_updating_t(0);
}
//|         YES,
impl tr_ip_cache__is_updating_t {
    const YES: tr_ip_cache__is_updating_t = tr_ip_cache__is_updating_t(tr_ip_cache__is_updating_t::NO.0 + 1);
}
//|         ABORT
impl tr_ip_cache__is_updating_t {
    const ABORT: tr_ip_cache__is_updating_t = tr_ip_cache__is_updating_t(tr_ip_cache__is_updating_t::YES.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_ip_cache__is_updating_t(pub u8);
//|     array_ip_t<is_updating_t> is_updating_ = {};
// [no-equivalent: field; see struct tr_ip_cache below]
//|
//|     // Never directly read/write IP addresses for the sake of being thread safe
//|     // Use global_*_addr() for read, and set_*_addr()/unset_*_addr() for write instead
//|     mutable array_ip_t<std::shared_mutex> global_addr_mutex_;
// [no-equivalent: field; see struct tr_ip_cache below]
//|     array_ip_t<std::optional<tr_address>> global_addr_;
// [no-equivalent: field; see struct tr_ip_cache below]
//|     mutable array_ip_t<std::shared_mutex> source_addr_mutex_;
// [no-equivalent: field; see struct tr_ip_cache below]
//|     array_ip_t<std::optional<tr_address>> source_addr_;
// [no-equivalent: field; see struct tr_ip_cache below]
//|     array_ip_t<bool> source_addr_checked_ = {};
// [no-equivalent: field; see struct tr_ip_cache below]
//|
//|     // Keep the timer at the bottom of the class definition so that it will be destructed first
//|     // We don't want it to trigger after the IP addresses have been destroyed
//|     // (The destructor will acquire the IP address locks before proceeding, but still)
//|     array_ip_t<std::unique_ptr<libtransmission::Timer>> upkeep_timers_;
// [no-equivalent: field; see struct tr_ip_cache below]
//|
//|     // Whether this machine supports this IP protocol
//|     array_ip_t<bool> has_ip_protocol_ = { true, true };
// [no-equivalent: field; see struct tr_ip_cache below]
//|
//|     array_ip_t<size_t> ix_service_ = {};
// [no-equivalent: field; see struct tr_ip_cache below]
//| };
// [gap: drop order]
// [deviation: ip_cache.018] the mutable fields live in `state_` (one mutex, never held across a mediator call); the cache is shared as `Rc`, the mediator is owned
pub struct tr_ip_cache {
    upkeep_timers_: std::sync::Mutex<tr_ip_cache__array_ip_t<Option<Box<dyn Timer>>>>,
    state_: std::sync::Mutex<tr_ip_cache__State>,
    mediator_: Box<dyn tr_ip_cache__Mediator>,
    weak_this: std::rc::Weak<tr_ip_cache>,
}
// [deviation: ip_cache.018] the data fields of the C++ class, guarded together (they were one shared_mutex per protocol)
struct tr_ip_cache__State {
    ix_service_: tr_ip_cache__array_ip_t<usize>,
    has_ip_protocol_: tr_ip_cache__array_ip_t<bool>,
    source_addr_checked_: tr_ip_cache__array_ip_t<bool>,
    source_addr_: tr_ip_cache__array_ip_t<Option<tr_address>>,
    global_addr_: tr_ip_cache__array_ip_t<Option<tr_address>>,
    is_updating_: tr_ip_cache__array_ip_t<tr_ip_cache__is_updating_t>,
}

//@ upstream: libtransmission/ip-cache.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::all_of
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::move
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <cerrno>
use libc;
//| #include <sys/socket.h>
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/ip-cache.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/web.h"
// [no-equivalent: already imported]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| static_assert(TR_AF_INET == 0);
const _: () = assert!(TR_AF_INET.0 == 0);
//| static_assert(TR_AF_INET6 == 1);
const _: () = assert!(TR_AF_INET6.0 == 1);
//|
//| auto constexpr IPQueryServices = std::array{ std::array{ "https://ip4.transmissionbt.com/"sv },
//|                                              std::array{ "https://ip6.transmissionbt.com/"sv } };
const IPQueryServices: [[&[u8]; 1]; 2] = [[sv!("https://ip4.transmissionbt.com/")], [sv!("https://ip6.transmissionbt.com/")]];
//|
//| auto constexpr UpkeepInterval = 30min;
const UpkeepInterval: minutes = minutes(30);
//| auto constexpr RetryUpkeepInterval = 30s;
const RetryUpkeepInterval: seconds = seconds(30);
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| // Functions contained in global_source_ip_helpers are modified from code
//| // by Juliusz Chroboczek and is covered under the same license as dht.cc.
//| // Please feel free to copy them into your software if it can help
//| // unbreaking the double-stack Internet.
//| namespace global_source_ip_helpers
//| {
pub(crate) mod global_source_ip_helpers {
use super::*;
//|
//| // Get the source address used for a given destination address.
//| // Since there is no official interface to get this information,
//| // we create a connected UDP socket (connected UDP... hmm...)
//| // and check its source address.
//| //
//| // Since it's a UDP socket, this doesn't actually send any packets
//| //
//| // N.B. Successfully obtaining a source address does not imply
//| // connectivity to the given destination address, since all connect()
//| // does is setting the default remote address for subsequent send() and
//| // recv() calls.
//| //
//| // Having said that, the connect() step is still needed because on Windows,
//| // calling getsockname() might not return what we want before calling
//| // connect() if we are binding to 0.0.0.0 or ::.
//| [[nodiscard]] std::optional<tr_address> get_source_address(
//|     tr_address const& dst_addr,
//|     tr_port dst_port,
//|     tr_address const& bind_addr,
//|     int& err_out) noexcept
//| {
pub fn get_source_address(dst_addr: &tr_address, dst_port: tr_port, bind_addr: &tr_address, err_out: &mut i32) -> Option<tr_address> {
//|     TR_ASSERT(dst_addr.type == bind_addr.type);
TR_ASSERT!(dst_addr.r#type == bind_addr.r#type);
//|
//|     [[maybe_unused]] auto const save = sockerrno;
let save = sockerrno!();
//|
//|     auto const [dst_ss, dst_sslen] = tr_socket_address::to_sockaddr(dst_addr, dst_port);
// [deviation: ip_cache.019] std::net::UdpSocket replaces the libc socket/bind/connect/getsockname calls (safe, closed on drop)
let dst_sa = std_socket_addr(dst_addr, dst_port.host());
//|     auto const [bind_ss, bind_sslen] = tr_socket_address::to_sockaddr(bind_addr, {});
let bind_sa = std_socket_addr(bind_addr, 0);
//|     if (auto const sock = socket(dst_ss.ss_family, SOCK_DGRAM, 0); is_valid_socket(sock))
//|     {
//|         if (bind(sock, reinterpret_cast<sockaddr const*>(&bind_ss), bind_sslen) == 0)
//|         {
//|             if (connect(sock, reinterpret_cast<sockaddr const*>(&dst_ss), dst_sslen) == 0)
//|             {
//|                 auto src_ss = sockaddr_storage{};
//|                 auto src_sslen = socklen_t{ sizeof(src_ss) };
//|                 if (getsockname(sock, reinterpret_cast<sockaddr*>(&src_ss), &src_sslen) == 0)
//|                 {
//|                     if (auto const addrport = tr_socket_address::from_sockaddr(reinterpret_cast<sockaddr*>(&src_ss)); addrport)
//|                     {
//|                         tr_net_close_socket(sock);
//|                         set_sockerrno(save);
//|                         return addrport->address();
//|                     }
//|                 }
//|             }
//|         }
//|
//|         err_out = sockerrno;
//|         tr_net_close_socket(sock);
//|     }
//|     else
//|     {
//|         err_out = sockerrno;
//|     }
//|
//|     set_sockerrno(save);
//|     return {};
//| }
match std_source_address(&bind_sa, &dst_sa) {
    Ok(src) => {
        set_sockerrno!(save);
        return Some(src);
    }
    Err(code) => *err_out = code.unwrap_or_else(|| sockerrno!()),
}
set_sockerrno!(save);
return None;
}
// [deviation: ip_cache.019] the connected-UDP probe on std sockets: Err carries the OS error code when there is one
fn std_socket_addr(addr: &tr_address, port: u16) -> std::net::SocketAddr {
    match addr.v4_octets() {
        Some(o) => std::net::SocketAddr::from((std::net::Ipv4Addr::from(o), port)),
        None => std::net::SocketAddr::from((std::net::Ipv6Addr::from(addr.v6_octets().unwrap_or([0; 16])), port)),
    }
}
fn std_source_address(bind_sa: &std::net::SocketAddr, dst_sa: &std::net::SocketAddr) -> Result<tr_address, Option<i32>> {
    let sock = std::net::UdpSocket::bind(bind_sa).map_err(|e| e.raw_os_error())?;
    sock.connect(dst_sa).map_err(|e| e.raw_os_error())?;
    match sock.local_addr().map_err(|e| e.raw_os_error())? {
        std::net::SocketAddr::V4(a) => Ok(tr_address::from_v4_octets(a.ip().octets())),
        std::net::SocketAddr::V6(a) => Ok(tr_address::from_v6_octets(a.ip().octets())),
    }
}
//|
//| [[nodiscard]] std::optional<tr_address> get_global_source_address(tr_address const& bind_addr, int& err_out) noexcept
//| {
pub fn get_global_source_address(bind_addr: &tr_address, err_out: &mut i32) -> Option<tr_address> {
//|     // Pick some destination address to pretend to send a packet to
//|     static auto constexpr DstIP = std::array{ "91.121.74.28"sv, "2001:1890:1112:1::20"sv };
const DstIP: [&[u8]; 2] = [sv!("91.121.74.28"), sv!("2001:1890:1112:1::20")];
//|     auto const dst_addr = tr_address::from_string(DstIP[bind_addr.type]);
let dst_addr = tr_address::from_string(DstIP[bind_addr.r#type.0 as usize]);
//|     auto const dst_port = tr_port::from_host(6969);
let dst_port = tr_port::from_host(6969);
//|
//|     // In order for address selection to work right,
//|     // this should be a global unicast address, not Teredo or 6to4
//|     TR_ASSERT(dst_addr && dst_addr->is_global_unicast() && !dst_addr->is_ipv6_teredo() && !dst_addr->is_ipv6_6to4());
TR_ASSERT!(dst_addr.is_some() && dst_addr.as_ref().unwrap().is_global_unicast() && !dst_addr.as_ref().unwrap().is_ipv6_teredo() && !dst_addr.as_ref().unwrap().is_ipv6_6to4());
//|
//|     if (dst_addr)
//|     {
if dst_addr.is_some() {
//|         return get_source_address(*dst_addr, dst_port, bind_addr, err_out);
return get_source_address(dst_addr.as_ref().unwrap(), dst_port, bind_addr, err_out);
//|     }
}
//|
//|     return {};
return None;
//| }
}
//|
//| } // namespace global_source_ip_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_ip_cache::tr_ip_cache(Mediator& mediator_in)
//|     : mediator_{ mediator_in }
//|     , upkeep_timers_{ mediator_in.timer_maker().create(), mediator_in.timer_maker().create() }
//| {
impl tr_ip_cache {
fn new(mediator_in: Box<dyn tr_ip_cache__Mediator>) -> std::rc::Rc<Self> {
// [deviation: ip_cache.013]
// [deviation: ip_cache.018] the cache owns the mediator; the timers are made from it before it moves into the cache
let upkeep_timers = [mediator_in.timer_maker().create(), mediator_in.timer_maker().create()];
let sp = std::rc::Rc::new_cyclic(|weak| tr_ip_cache {
    upkeep_timers_: std::sync::Mutex::new(upkeep_timers),
    state_: std::sync::Mutex::new(tr_ip_cache__State {
        ix_service_: Default::default(),
        has_ip_protocol_: [true, true],
        source_addr_checked_: Default::default(),
        source_addr_: Default::default(),
        global_addr_: Default::default(),
        is_updating_: Default::default(),
    }),
    mediator_: mediator_in,
    weak_this: weak.clone(),
});
//|     static_assert(TR_AF_INET == 0);
const _: () = assert!(TR_AF_INET.0 == 0);
//|     static_assert(TR_AF_INET6 == 1);
const _: () = assert!(TR_AF_INET6.0 == 1);
//|     static_assert(NUM_TR_AF_INET_TYPES == 2);
const _: () = assert!(NUM_TR_AF_INET_TYPES.0 == 2);
//|
//|     for (std::size_t i = 0; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
{ let mut i: usize = 0; while i < NUM_TR_AF_INET_TYPES.0 as usize {
//|         auto const type = static_cast<tr_address_type>(i);
let r#type: tr_address_type = tr_address_type(i as u8);
//|         auto const cb = [this, type]()
//|         {
// [deviation: ip_cache.018] the timer holds a weak handle (upstream's raw `this`); it runs only while the cache is alive
// SAFETY: AssertSend of the cache's own `Weak` (non-atomic count): every count change happens on one thread at a time, ordered. (a) Creation: Rc::new_cyclic, the first clone and the closure's move into the timer happen on the tr_sessionInit caller thread before start_timer arms timer 0; arming takes the loop's state lock and the loop takes it before any turn, so these writes happen-before every run of the closure on the session thread. The second loop iteration clones the Weak on the caller thread after timer 0 is armed: sound because a clone changes only the weak count, an upgrade reads only the strong count, and the interval is 30 min. (b) Between creation and drop the caller thread changes no count: tr_session keeps the Rc in `ip_cache_` and only forms `&` to it; every clone and every upgrade (this closure) runs on the session thread. (c) Drop: sound once BUG-99 lands (BUG-99's `ip_cache_.take()` in closeImplPart2 on the session thread, branch A106-C99; BUG-99 lands before BUG-95 on the cell branch): until then the deadline exit of closeImplPart2 can drop `ip_cache_` on the tr_sessionClose caller thread while a late upgrade runs on the session thread (BUG-99). (d) The closure is dropped with the cache's upkeep_timers_ (cache Drop), never while it runs (EvTimer Drop waits for a running turn, timer_ev.rs). [deviation: timer.002] BUG-95
let weak = unsafe { crate::shim::AssertSend::new(sp.weak_this.clone()) };
let cb = move || {
//|             update_addr(type);
if let Some(this) = (*weak).upgrade() { this.update_addr(r#type); }
//|         };
};
//|         upkeep_timers_[i]->set_callback(cb);
sp.timers()[i].as_mut().unwrap().set_callback(Box::new(cb));
//|         start_timer(type, UpkeepInterval);
sp.start_timer(r#type, milliseconds::from(UpkeepInterval));
//|     }
i = i.wrapping_add(1); } }
//| }
sp
} }
//|
//| std::shared_ptr<tr_ip_cache> tr_ip_cache::create(Mediator& mediator)
//| {
impl tr_ip_cache {
pub fn create(mediator: Box<dyn tr_ip_cache__Mediator>) -> std::rc::Rc<tr_ip_cache> {
//|     return std::shared_ptr<tr_ip_cache>{ new tr_ip_cache{ mediator } };
return tr_ip_cache::new(mediator);
//| }
} }
//|
//| tr_ip_cache::~tr_ip_cache()
//| {
impl Drop for tr_ip_cache {
fn drop(&mut self) {
//|     // Destroying mutex while someone owns it is undefined behaviour, so we acquire it first
//|     auto const locks = std::scoped_lock{ global_addr_mutex_[TR_AF_INET],
//|                                          global_addr_mutex_[TR_AF_INET6],
//|                                          source_addr_mutex_[TR_AF_INET],
//|                                          source_addr_mutex_[TR_AF_INET6] };
// [gap: scoped_lock of four mutexes; shim::lock_all takes two (shim arity limit)]
// [deviation: ip_cache.018] the one state mutex stands for the four
let locks = self.state();
//|
//|     if (!std::all_of(
//|             std::begin(is_updating_),
//|             std::end(is_updating_),
//|             [](is_updating_t const& v) { return v == is_updating_t::ABORT; }))
//|     {
if !locks.is_updating_.iter().all(|v| *v == tr_ip_cache__is_updating_t::ABORT) {
//|         tr_logAddDebug("Destructed while some global IP queries were pending.");
tr_logAddDebug!(b"Destructed while some global IP queries were pending.".to_vec());
//|     }
}
//| }
} }
//|
//| bool tr_ip_cache::try_shutdown() noexcept
//| {
impl tr_ip_cache {
pub fn try_shutdown(&self) -> bool {
//|     for (auto& timer : upkeep_timers_)
//|     {
for timer in self.timers().iter_mut() {
//|         timer->stop();
timer.as_mut().unwrap().stop();
//|     }
}
//|
//|     for (std::size_t i = 0; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
{ let mut i: usize = 0; while i < NUM_TR_AF_INET_TYPES.0 as usize {
//|         if (is_updating_[i] == is_updating_t::YES)
//|         {
if self.state().is_updating_[i] == tr_ip_cache__is_updating_t::YES {
//|             return false;
return false;
//|         }
}
//|         is_updating_[i] = is_updating_t::ABORT; // Abort any future updates
self.state().is_updating_[i] = tr_ip_cache__is_updating_t::ABORT; // Abort any future updates
//|     }
i = i.wrapping_add(1); } }
//|     return true;
return true;
//| }
} }
//|
//| tr_address tr_ip_cache::bind_addr(tr_address_type type) const noexcept
//| {
impl tr_ip_cache {
pub fn bind_addr(&self, r#type: tr_address_type) -> tr_address {
//|     if (tr_address::is_valid(type))
//|     {
if tr_address::is_valid(r#type) {
//|         if (auto const addr = tr_address::from_string(mediator_.settings_bind_addr(type)); addr && type == addr->type)
//|         {
{ let addr = tr_address::from_string(self.mediator_.settings_bind_addr(r#type)); if addr.is_some() && r#type == addr.as_ref().unwrap().r#type {
//|             return *addr;
return addr.unwrap();
//|         }
} }
//|         return tr_address::any(type);
return tr_address::any(r#type);
//|     }
}
//|
//|     TR_ASSERT_MSG(false, "invalid type");
TR_ASSERT_MSG!(false, b"invalid type");
//|     return {};
return tr_address::new();
//| }
} }
//|
//| bool tr_ip_cache::set_global_addr(tr_address const& addr_new) noexcept
//| {
impl tr_ip_cache {
pub fn set_global_addr(&self, addr_new: &tr_address) -> bool {
//|     if (addr_new.is_global_unicast())
//|     {
if addr_new.is_global_unicast() {
//|         auto const lock = std::scoped_lock{ global_addr_mutex_[addr_new.type] };
let mut lock = self.state();
//|         if (auto& addr = global_addr_[addr_new.type]; addr != addr_new)
//|         {
{ let addr = &mut lock.global_addr_[addr_new.r#type.0 as usize]; if addr.as_ref().map_or(true, |a| a.operator_ne(addr_new)) {
//|             addr = addr_new;
*addr = Some(*addr_new);
//|             tr_logAddInfo(fmt::format("Cached {} global address {}", tr_ip_protocol_to_sv(addr->type), addr->display_name()));
// [deviation: ip_cache.001]
tr_logAddInfo!(bformat!("Cached {} global address {}", B(tr_ip_protocol_to_sv(addr.as_ref().unwrap().r#type)), B(&addr.as_ref().unwrap().display_name__2())));
//|         }
} }
//|         return true;
return true;
//|     }
}
//|     return false;
return false;
//| }
} }
//|
//| void tr_ip_cache::update_addr(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
// [deviation: ip_cache.016] `&self` with no lock held across the fetch, so the synchronous done callback may re-enter (MIRI-N-01)
pub fn update_addr(&self, r#type: tr_address_type) {
//|     update_source_addr(type);
self.update_source_addr(r#type);
//|     if (source_addr(type))
//|     {
if self.source_addr(r#type).is_some() {
//|         update_global_addr(type);
self.update_global_addr(r#type);
//|     }
}
//| }
} }
//|
//| void tr_ip_cache::update_global_addr(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
pub fn update_global_addr(&self, r#type: tr_address_type) {
    if let Some(options) = self.prepare_global_addr_query(r#type) {
        self.mediator_.fetch(options);
    }
}
fn prepare_global_addr_query(&self, r#type: tr_address_type) -> Option<tr_web__FetchOptions> {
//|     auto const ix_service = ix_service_[type];
let ix_service: usize = self.state().ix_service_[r#type.0 as usize];
//|     TR_ASSERT(type < NUM_TR_AF_INET_TYPES);
TR_ASSERT!(r#type < NUM_TR_AF_INET_TYPES);
//|     TR_ASSERT(has_ip_protocol_[type]);
TR_ASSERT!(self.state().has_ip_protocol_[r#type.0 as usize]);
//|     TR_ASSERT(ix_service < std::size(IPQueryServices[type]));
TR_ASSERT!(ix_service < IPQueryServices[r#type.0 as usize].len());
//|
//|     if (ix_service == 0U && !set_is_updating(type))
//|     {
if ix_service == 0 && !self.set_is_updating(r#type) {
//|         return;
return None;
//|     }
}
//|     TR_ASSERT(is_updating_[type] == is_updating_t::YES);
TR_ASSERT!(self.state().is_updating_[r#type.0 as usize] == tr_ip_cache__is_updating_t::YES);
//|
//|     // Update global address
//|     static auto constexpr IPProtocolMap = std::array{
//|         tr_web::FetchOptions::IPProtocol::V4,
//|         tr_web::FetchOptions::IPProtocol::V6,
//|     };
const IPProtocolMap: [tr_web__FetchOptions__IPProtocol; 2] = [tr_web__FetchOptions__IPProtocol::V4, tr_web__FetchOptions__IPProtocol::V6];
//|     auto options = tr_web::FetchOptions{
//|         IPQueryServices[type][ix_service],
//|         [weak = weak_from_this(), type](tr_web::FetchResponse const& response)
//|         {
// [deviation: ip_cache.018] the weak handle (a non-atomic count) is cloned, upgraded and dropped only on the session thread; a closure dropped unrun on the curl thread (web shutdown) leaks it via LeakUnrun, as upstream's weak_ptr copy is never touched there (UNS-14)
let mut weak = crate::web::LeakUnrun::new(self.weak_this.clone());
let done_func: tr_web__FetchDoneFunc = Box::new(move |response: &tr_web__FetchResponse| {
//|             if (auto const ptr = weak.lock())
//|             {
// the run path (session thread) takes the weak handle, so it is dropped here, else the cache allocation is never freed (BUG-75)
if let Some(w) = weak.take() { if let Some(ptr) = w.upgrade() {
//|                 ptr->on_response_ip_query(type, response);
// ptr keeps the object alive for the duration of the call, as upstream
ptr.on_response_ip_query(r#type, response);
//|             }
} }
//|         },
});
//|         nullptr,
//|     };
let mut options = tr_web__FetchOptions::with_closure(IPQueryServices[r#type.0 as usize][ix_service], done_func, tr_web__FetchOptions::DefaultTimeoutSecs);
//|     options.ip_proto = IPProtocolMap[type];
options.ip_proto = IPProtocolMap[r#type.0 as usize];
//|     options.sndbuf = 4096;
options.sndbuf = Some(4096);
//|     options.rcvbuf = 4096;
options.rcvbuf = Some(4096);
//|     mediator_.fetch(std::move(options));
Some(options)
//| }
} }
//|
//| void tr_ip_cache::update_source_addr(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
pub fn update_source_addr(&self, r#type: tr_address_type) {
//|     using namespace global_source_ip_helpers;
// [no-equivalent: using-directive]
//|
//|     auto& has_ip_protocol = has_ip_protocol_[type];
// [no-equivalent: reference alias; uses below index has_ip_protocol_ directly (deviation ip_cache.002)]
//|     TR_ASSERT(has_ip_protocol);
// [deviation: ip_cache.002]
TR_ASSERT!(self.state().has_ip_protocol_[r#type.0 as usize]);
//|
//|     if (!set_is_updating(type))
//|     {
if !self.set_is_updating(r#type) {
//|         return;
return;
//|     }
}
//|     TR_ASSERT(is_updating_[type] == is_updating_t::YES);
TR_ASSERT!(self.state().is_updating_[r#type.0 as usize] == tr_ip_cache__is_updating_t::YES);
//|
//|     auto const protocol = tr_ip_protocol_to_sv(type);
let protocol = tr_ip_protocol_to_sv(r#type);
//|     auto err = 0;
let mut err: i32 = 0;
//|     source_addr_checked_[type] = true;
self.state().source_addr_checked_[r#type.0 as usize] = true;
//|     if (auto const& source_addr = get_global_source_address(bind_addr(type), err); source_addr)
//|     {
{ let source_addr = global_source_ip_helpers::get_global_source_address(&self.bind_addr(r#type), &mut err); if source_addr.is_some() {
//|         set_source_addr(*source_addr);
self.set_source_addr(source_addr.as_ref().unwrap());
//|         tr_logAddDebug(
//|             fmt::format(
//|                 fmt::runtime(_("Successfully updated source {protocol} address to {ip}")),
//|                 fmt::arg("protocol", protocol),
//|                 fmt::arg("ip", source_addr->display_name())));
let ip_bytes = source_addr.as_ref().unwrap().display_name__2();
// [deviation: ip_cache.003]
tr_logAddDebug!(shim::fmt_runtime(__!(b"Successfully updated source {protocol} address to {ip}"), &[("protocol", &B(protocol)), ("ip", &B(&ip_bytes))]).to_vec());
//|     }
} else {
//|     else
//|     {
//|         // Stop the update process since we have no public internet connectivity
//|         unset_addr(type);
self.unset_addr(r#type);
//|         upkeep_timers_[type]->set_interval(RetryUpkeepInterval);
self.timers()[r#type.0 as usize].as_mut().unwrap().set_interval(milliseconds::from(RetryUpkeepInterval));
//|
//|         tr_logAddDebug(fmt::format("Couldn't obtain source {} address: {} ({})", protocol, tr_net_strerror(err), err));
// [deviation: ip_cache.014]
tr_logAddDebug!(bformat!("Couldn't obtain source {} address: {} ({})", B(protocol), B(&tr_net_strerror(err)), err));
//|         if (std::all_of(std::begin(source_addr_checked_), std::end(source_addr_checked_), [](bool u) { return u; }) &&
//|             std::all_of(std::begin(source_addr_), std::end(source_addr_), std::logical_not{}))
//|         {
if { let st = self.state(); st.source_addr_checked_.iter().all(|u| *u) && st.source_addr_.iter().all(|a| a.is_none()) } {
//|             tr_logAddError(_("Couldn't obtain source address in any IP protocol, no network connections possible"));
tr_logAddError!(__!(b"Couldn't obtain source address in any IP protocol, no network connections possible").to_vec());
//|         }
}
//|
//|         if (err == EAFNOSUPPORT)
//|         {
if err == libc::EAFNOSUPPORT {
//|             stop_timer(type); // No point in retrying
self.stop_timer(r#type); // No point in retrying
//|             has_ip_protocol = false;
self.state().has_ip_protocol_[r#type.0 as usize] = false;
//|             tr_logAddInfo(
//|                 fmt::format(fmt::runtime(_("Your machine does not support {protocol}")), fmt::arg("protocol", protocol)));
// [deviation: ip_cache.004]
tr_logAddInfo!(shim::fmt_runtime(__!(b"Your machine does not support {protocol}"), &[("protocol", &B(protocol))]).to_vec());
//|         }
}
//|     }
} }
//|
//|     unset_is_updating(type);
self.unset_is_updating(r#type);
//| }
} }
//|
//| void tr_ip_cache::on_response_ip_query(tr_address_type type, tr_web::FetchResponse const& response) noexcept
//| {
impl tr_ip_cache {
pub fn on_response_ip_query(&self, r#type: tr_address_type, response: &tr_web__FetchResponse) {
    if self.handle_ip_query_response(r#type, response) {
        self.update_global_addr(r#type);
    }
}
// [deviation: ip_cache.017] on_response_ip_query split into handle_ip_query_response and a retry flag
/// Returns true when the caller must retry with the next IP query service.
fn handle_ip_query_response(&self, r#type: tr_address_type, response: &tr_web__FetchResponse) -> bool {
//|     auto& ix_service = ix_service_[type];
// [no-equivalent: reference alias; uses below index ix_service_ directly (deviation ip_cache.005)]
//|     TR_ASSERT(is_updating_[type] == is_updating_t::YES);
TR_ASSERT!(self.state().is_updating_[r#type.0 as usize] == tr_ip_cache__is_updating_t::YES);
//|     TR_ASSERT(ix_service < std::size(IPQueryServices[type]));
// [deviation: ip_cache.005]
TR_ASSERT!(self.state().ix_service_[r#type.0 as usize] < IPQueryServices[r#type.0 as usize].len());
//|
//|     auto const protocol = tr_ip_protocol_to_sv(type);
let protocol = tr_ip_protocol_to_sv(r#type);
//|     auto success = false;
let mut success = false;
//|
//|     if (response.status == 200 /* HTTP_OK */)
//|     {
if response.status == 200 /* HTTP_OK */ {
//|         // Update member
//|         if (auto const addr = tr_address::from_string(tr_strv_strip(response.body));
//|             addr && type == addr->type && set_global_addr(*addr))
//|         {
{ let addr = tr_address::from_string(tr_strv_strip(&response.body)); if addr.is_some() && r#type == addr.as_ref().unwrap().r#type && self.set_global_addr(addr.as_ref().unwrap()) {
//|             success = true;
success = true;
//|             upkeep_timers_[type]->set_interval(UpkeepInterval);
self.timers()[r#type.0 as usize].as_mut().unwrap().set_interval(milliseconds::from(UpkeepInterval));
//|
//|             tr_logAddDebug(
//|                 fmt::format(
//|                     fmt::runtime(_("Successfully updated global {type} address to {ip} using {url}")),
//|                     fmt::arg("type", protocol),
//|                     fmt::arg("ip", addr->display_name()),
//|                     fmt::arg("url", IPQueryServices[type][ix_service])));
let ip_bytes = addr.as_ref().unwrap().display_name__2();
let ix_service = self.state().ix_service_[r#type.0 as usize];
// [deviation: ip_cache.006]
tr_logAddDebug!(shim::fmt_runtime(__!(b"Successfully updated global {type} address to {ip} using {url}"), &[("type", &B(protocol)), ("ip", &B(&ip_bytes)), ("url", &B(IPQueryServices[r#type.0 as usize][ix_service]))]).to_vec());
//|         }
} }
//|     }
}
//|
//|     // Try next IP query URL
//|     if (!success)
//|     {
if !success {
//|         if (++ix_service < std::size(IPQueryServices[type]))
//|         {
let ix_next = { let mut st = self.state(); st.ix_service_[r#type.0 as usize] = st.ix_service_[r#type.0 as usize].wrapping_add(1); st.ix_service_[r#type.0 as usize] }; if ix_next < IPQueryServices[r#type.0 as usize].len() {
//|             update_global_addr(type);
//|             return;
return true;
//|         }
}
//|
//|         tr_logAddDebug(
//|             fmt::format(
//|                 "Couldn't obtain global {} address, HTTP status = {}, did_connect = {}, did_timeout = {}",
//|                 protocol,
//|                 response.status,
//|                 response.did_connect,
//|                 response.did_timeout));
// [deviation: ip_cache.007]
tr_logAddDebug!(bformat!("Couldn't obtain global {} address, HTTP status = {}, did_connect = {}, did_timeout = {}", B(protocol), response.status, response.did_connect, response.did_timeout));
//|         unset_global_addr(type);
self.unset_global_addr(r#type);
//|         upkeep_timers_[type]->set_interval(RetryUpkeepInterval);
self.timers()[r#type.0 as usize].as_mut().unwrap().set_interval(milliseconds::from(RetryUpkeepInterval));
//|     }
}
//|
//|     ix_service = 0U;
self.state().ix_service_[r#type.0 as usize] = 0;
//|     unset_is_updating(type);
self.unset_is_updating(r#type);
false
//| }
} }
//|
//| void tr_ip_cache::unset_global_addr(tr_address_type type) noexcept
//| {
// [deviation: ip_cache.015]
impl tr_ip_cache {
fn unset_global_addr_fields(st: &mut tr_ip_cache__State, r#type: tr_address_type) {
//|     auto const lock = std::scoped_lock{ global_addr_mutex_[type] };
// [deviation: ip_cache.018] the caller holds the state lock
//|     global_addr_[type].reset();
st.global_addr_[r#type.0 as usize] = None;
//|     tr_logAddTrace(fmt::format("Unset {} global address cache", tr_ip_protocol_to_sv(type)));
// [deviation: ip_cache.008]
tr_logAddTrace!(bformat!("Unset {} global address cache", B(tr_ip_protocol_to_sv(r#type))));
//| }
} }
// [deviation: ip_cache.015]
impl tr_ip_cache {
fn unset_global_addr(&self, r#type: tr_address_type) {
Self::unset_global_addr_fields(&mut self.state(), r#type);
} }
//|
//| void tr_ip_cache::set_source_addr(tr_address const& addr_new) noexcept
//| {
impl tr_ip_cache {
fn set_source_addr(&self, addr_new: &tr_address) {
//|     auto const lock = std::scoped_lock{ source_addr_mutex_[addr_new.type] };
let mut lock = self.state();
//|     if (auto& addr = source_addr_[addr_new.type]; addr != addr_new)
//|     {
{ let addr = &mut lock.source_addr_[addr_new.r#type.0 as usize]; if addr.as_ref().map_or(true, |a| a.operator_ne(addr_new)) {
//|         addr = addr_new;
*addr = Some(*addr_new);
//|         tr_logAddInfo(fmt::format("Cached {} source address {}", tr_ip_protocol_to_sv(addr->type), addr->display_name()));
// [deviation: ip_cache.009]
tr_logAddInfo!(bformat!("Cached {} source address {}", B(tr_ip_protocol_to_sv(addr.as_ref().unwrap().r#type)), B(&addr.as_ref().unwrap().display_name__2())));
//|     }
} }
//| }
} }
//|
//| void tr_ip_cache::unset_addr(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
// [upstream-bug: UB-ip_cache-001]
fn unset_addr(&self, r#type: tr_address_type) {
//|     auto const lock = std::scoped_lock{ source_addr_mutex_[type] };
// [deviation: ip_cache.011]
let mut lock = self.state();
//|     source_addr_[type].reset();
lock.source_addr_[r#type.0 as usize] = None;
//|     tr_logAddTrace(fmt::format("Unset {} source address cache", tr_ip_protocol_to_sv(type)));
// [deviation: ip_cache.010]
tr_logAddTrace!(bformat!("Unset {} source address cache", B(tr_ip_protocol_to_sv(r#type))));
//|
//|     // No public internet connectivity means no global IP address
//|     unset_global_addr(type);
// [deviation: ip_cache.011]
Self::unset_global_addr_fields(&mut lock, r#type);
//| }
} }
//|
//| bool tr_ip_cache::set_is_updating(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
fn set_is_updating(&self, r#type: tr_address_type) -> bool {
let mut st = self.state();
//|     if (is_updating_[type] != is_updating_t::NO)
//|     {
if st.is_updating_[r#type.0 as usize] != tr_ip_cache__is_updating_t::NO {
//|         return false;
return false;
//|     }
}
//|     is_updating_[type] = is_updating_t::YES;
st.is_updating_[r#type.0 as usize] = tr_ip_cache__is_updating_t::YES;
//|     return true;
return true;
//| }
} }
//|
//| void tr_ip_cache::unset_is_updating(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
fn unset_is_updating(&self, r#type: tr_address_type) {
let mut st = self.state();
//|     TR_ASSERT(is_updating_[type] == is_updating_t::YES);
TR_ASSERT!(st.is_updating_[r#type.0 as usize] == tr_ip_cache__is_updating_t::YES);
//|     is_updating_[type] = is_updating_t::NO;
st.is_updating_[r#type.0 as usize] = tr_ip_cache__is_updating_t::NO;
//| }
} }

// UNS-14 (part 2): a done closure dropped unrun on another thread (web shutdown) must not touch the cache's Rc/Weak counts.
// Own module so asan.sh groups it as `ip_cache`: the test leaks one weak handle on purpose (see docs/audit/asan-allow.txt).
#[cfg(test)]
mod uns14_unrun_leak_tests {
    use crate::tests::ip_cache_test::uns14_done_handle::Capture;
    use crate::tests::ip_cache_test::*;
    use crate::net::*;
    use super::*;
    #[test]
    fn unrun_done_closure_dropped_off_thread_leaves_counts() {
        let taken = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let cache = tr_ip_cache::create(Box::new(Capture { base: IPCacheTest__MockMediator { timer_maker_: IPCacheTest__MockTimerMaker }, taken: taken.clone() }));
        cache.update_global_addr(TR_AF_INET);
        let options = taken.borrow_mut().pop().expect("a query was issued");
        let (strong, weak) = (std::rc::Rc::strong_count(&cache), std::rc::Rc::weak_count(&cache));
        // SAFETY: the options are moved whole to one thread and dropped there while this thread only waits (join), so nothing races; this simulates the curl thread dropping a pending request at web shutdown
        let moved = unsafe { crate::shim::AssertSend::new(options) };
        std::thread::spawn(move || drop(moved.into_inner())).join().unwrap();
        assert_eq!(std::rc::Rc::strong_count(&cache), strong);
        assert_eq!(std::rc::Rc::weak_count(&cache), weak, "the unrun closure's weak handle is leaked, never dropped off the session thread");
    }
}
