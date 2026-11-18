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
    fn fetch(&mut self, options: tr_web__FetchOptions) {}
    fn settings_bind_addr(&mut self, r#type: tr_address_type) -> &[u8] {
        &[]
    }
    fn timer_maker(&mut self) -> &mut dyn TimerMaker;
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
let lock = self.global_addr_mutex_[r#type.0 as usize].lock_shared();
//|         return global_addr_[type];
return self.global_addr_[r#type.0 as usize];
//|     }
} }
//|
//|     [[nodiscard]] std::optional<tr_address> source_addr(tr_address_type type) const noexcept
//|     {
impl tr_ip_cache {
pub fn source_addr(&self, r#type: tr_address_type) -> Option<tr_address> {
//|         auto const lock = std::shared_lock{ source_addr_mutex_[type] };
let lock = self.source_addr_mutex_[r#type.0 as usize].lock_shared();
//|         return source_addr_[type];
return self.source_addr_[r#type.0 as usize];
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
return self.has_ip_protocol_[r#type.0 as usize];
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
fn start_timer(&mut self, r#type: tr_address_type, msec: milliseconds) {
//|         upkeep_timers_[type]->start_repeating(msec);
self.upkeep_timers_[r#type.0 as usize].as_mut().unwrap().start_repeating(msec);
//|     }
} }
//|
//|     void stop_timer(tr_address_type type) noexcept
//|     {
impl tr_ip_cache {
fn stop_timer(&mut self, r#type: tr_address_type) {
//|         upkeep_timers_[type]->stop();
self.upkeep_timers_[r#type.0 as usize].as_mut().unwrap().stop();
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
#[repr(C)]
pub struct tr_ip_cache {
    ix_service_: tr_ip_cache__array_ip_t<usize>,
    has_ip_protocol_: tr_ip_cache__array_ip_t<bool>,
    upkeep_timers_: tr_ip_cache__array_ip_t<Option<Box<dyn Timer>>>,
    source_addr_checked_: tr_ip_cache__array_ip_t<bool>,
    source_addr_: tr_ip_cache__array_ip_t<Option<tr_address>>,
    source_addr_mutex_: tr_ip_cache__array_ip_t<SharedMutex>,
    global_addr_: tr_ip_cache__array_ip_t<Option<tr_address>>,
    global_addr_mutex_: tr_ip_cache__array_ip_t<SharedMutex>,
    is_updating_: tr_ip_cache__array_ip_t<tr_ip_cache__is_updating_t>,
    mediator_: *mut (dyn tr_ip_cache__Mediator + 'static),
    weak_this: WeakPtr<tr_ip_cache>,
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
mod global_source_ip_helpers {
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
let (dst_ss, dst_sslen) = tr_socket_address::to_sockaddr(dst_addr, dst_port);
//|     auto const [bind_ss, bind_sslen] = tr_socket_address::to_sockaddr(bind_addr, {});
let (bind_ss, bind_sslen) = tr_socket_address::to_sockaddr(bind_addr, tr_port::new());
//|     if (auto const sock = socket(dst_ss.ss_family, SOCK_DGRAM, 0); is_valid_socket(sock))
//|     {
// SAFETY: socket() takes plain integer arguments and has no memory preconditions; the result is checked by is_valid_socket
let sock = unsafe { libc::socket(dst_ss.ss_family as i32, libc::SOCK_DGRAM, 0) };
// [deviation: ip_cache.012]
if is_valid_socket(sock) {
//|         if (bind(sock, reinterpret_cast<sockaddr const*>(&bind_ss), bind_sslen) == 0)
//|         {
// SAFETY: sock is a socket created above; bind_ss is a live sockaddr_storage and bind_sslen is its length
if unsafe { libc::bind(sock, &bind_ss as *const libc::sockaddr_storage as *const libc::sockaddr, bind_sslen) } == 0 {
//|             if (connect(sock, reinterpret_cast<sockaddr const*>(&dst_ss), dst_sslen) == 0)
//|             {
// SAFETY: sock is a socket created above; dst_ss is a live sockaddr_storage and dst_sslen is its length
if unsafe { libc::connect(sock, &dst_ss as *const libc::sockaddr_storage as *const libc::sockaddr, dst_sslen) } == 0 {
//|                 auto src_ss = sockaddr_storage{};
// SAFETY: all-zero bytes are a valid sockaddr_storage
let mut src_ss: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|                 auto src_sslen = socklen_t{ sizeof(src_ss) };
let mut src_sslen: libc::socklen_t = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;
//|                 if (getsockname(sock, reinterpret_cast<sockaddr*>(&src_ss), &src_sslen) == 0)
//|                 {
// SAFETY: sock is a socket created above; src_ss is writable for src_sslen bytes
if unsafe { libc::getsockname(sock, &mut src_ss as *mut libc::sockaddr_storage as *mut libc::sockaddr, &mut src_sslen) } == 0 {
//|                     if (auto const addrport = tr_socket_address::from_sockaddr(reinterpret_cast<sockaddr*>(&src_ss)); addrport)
//|                     {
// [deviation: net.024]
// SAFETY: src_ss is a local sockaddr_storage that getsockname has just filled, so it is a valid sockaddr.
{ let addrport = unsafe { tr_socket_address::from_sockaddr(&src_ss as *const libc::sockaddr_storage as *const libc::sockaddr) }; if addrport.is_some() {
//|                         tr_net_close_socket(sock);
tr_net_close_socket(sock);
//|                         set_sockerrno(save);
set_sockerrno!(save);
//|                         return addrport->address();
return Some(*addrport.as_ref().unwrap().address());
//|                     }
} }
//|                 }
}
//|             }
}
//|         }
}
//|
//|         err_out = sockerrno;
*err_out = sockerrno!();
//|         tr_net_close_socket(sock);
tr_net_close_socket(sock);
//|     }
//|     else
//|     {
} else {
//|         err_out = sockerrno;
*err_out = sockerrno!();
//|     }
}
//|
//|     set_sockerrno(save);
set_sockerrno!(save);
//|     return {};
return None;
//| }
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
impl EnableSharedFromThis for tr_ip_cache {
    fn weak_this_mut(&mut self) -> &mut WeakPtr<Self> {
        &mut self.weak_this
    }
}

impl tr_ip_cache {
fn new(mediator_in: *mut dyn tr_ip_cache__Mediator) -> SharedPtr<Self> {
// [deviation: ip_cache.013]
let sp = SharedPtr::from_box(Box::new(tr_ip_cache {
    weak_this: WeakPtr::new(),
    // SAFETY: the caller keeps the mediator valid for the Impl's lifetime (upstream contract); only the borrow lifetime is erased.
    mediator_: unsafe { std::mem::transmute::<*mut (dyn tr_ip_cache__Mediator), *mut (dyn tr_ip_cache__Mediator + 'static)>(mediator_in as *mut dyn tr_ip_cache__Mediator) },
    is_updating_: Default::default(),
    global_addr_mutex_: Default::default(),
    global_addr_: Default::default(),
    source_addr_mutex_: Default::default(),
    source_addr_: Default::default(),
    source_addr_checked_: Default::default(),
    // SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
    upkeep_timers_: unsafe { [(*mediator_in).timer_maker().create(), (*mediator_in).timer_maker().create()] },
    has_ip_protocol_: [true, true],
    ix_service_: Default::default(),
}));
// SAFETY: the pointer is fresh and no other reference exists yet (as make_shared_esft)
unsafe { *(*sp.get()).weak_this_mut() = sp.downgrade() };
// SAFETY: sp owns the boxed object; this_ptr is its stable address and stays valid while sp is alive; the timer callbacks only run after create() returns the SharedPtr
let this_ptr: *mut tr_ip_cache = sp.get();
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
let cb = move || {
//|             update_addr(type);
// SAFETY: this_ptr is the live object created above, as upstream's this
unsafe { tr_ip_cache::update_addr_raw(this_ptr, r#type) };
//|         };
};
//|         upkeep_timers_[i]->set_callback(cb);
// SAFETY: this_ptr is the live object created above; the index is below NUM_TR_AF_INET_TYPES
unsafe { (*this_ptr).upkeep_timers_[i].as_mut().unwrap().set_callback(Box::new(cb)) };
//|         start_timer(type, UpkeepInterval);
// SAFETY: this_ptr is the live object created above
unsafe { (*this_ptr).start_timer(r#type, milliseconds::from(UpkeepInterval)) };
//|     }
i = i.wrapping_add(1); } }
//| }
sp
} }
//|
//| std::shared_ptr<tr_ip_cache> tr_ip_cache::create(Mediator& mediator)
//| {
impl tr_ip_cache {
pub fn create(mediator: *mut dyn tr_ip_cache__Mediator) -> SharedPtr<tr_ip_cache> {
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
let locks = (self.global_addr_mutex_[TR_AF_INET.0 as usize].lock(), self.global_addr_mutex_[TR_AF_INET6.0 as usize].lock(), self.source_addr_mutex_[TR_AF_INET.0 as usize].lock(), self.source_addr_mutex_[TR_AF_INET6.0 as usize].lock());
//|
//|     if (!std::all_of(
//|             std::begin(is_updating_),
//|             std::end(is_updating_),
//|             [](is_updating_t const& v) { return v == is_updating_t::ABORT; }))
//|     {
if !self.is_updating_.iter().all(|v| *v == tr_ip_cache__is_updating_t::ABORT) {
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
pub fn try_shutdown(&mut self) -> bool {
//|     for (auto& timer : upkeep_timers_)
//|     {
for timer in self.upkeep_timers_.iter_mut() {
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
if self.is_updating_[i] == tr_ip_cache__is_updating_t::YES {
//|             return false;
return false;
//|         }
}
//|         is_updating_[i] = is_updating_t::ABORT; // Abort any future updates
self.is_updating_[i] = tr_ip_cache__is_updating_t::ABORT; // Abort any future updates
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
// SAFETY: mediator_ outlives this object, as upstream
{ let addr = tr_address::from_string(unsafe { (*self.mediator_).settings_bind_addr(r#type) }); if addr.is_some() && r#type == addr.as_ref().unwrap().r#type {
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
pub fn set_global_addr(&mut self, addr_new: &tr_address) -> bool {
//|     if (addr_new.is_global_unicast())
//|     {
if addr_new.is_global_unicast() {
//|         auto const lock = std::scoped_lock{ global_addr_mutex_[addr_new.type] };
let lock = self.global_addr_mutex_[addr_new.r#type.0 as usize].lock();
//|         if (auto& addr = global_addr_[addr_new.type]; addr != addr_new)
//|         {
{ let addr = &mut self.global_addr_[addr_new.r#type.0 as usize]; if addr.as_ref().map_or(true, |a| a.operator_ne(addr_new)) {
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
// [deviation: ip_cache.016] raw receiver
/// Raw receiver: no `&mut self` is live across the fetch, so the synchronous done callback may re-enter (MIRI-N-01).
// SAFETY: caller passes a valid, live pointer for the call
pub unsafe fn update_global_addr(this: *mut Self, r#type: tr_address_type) {
    // SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
    if let Some(options) = unsafe { (*this).prepare_global_addr_query(r#type) } {
        // SAFETY: the mediator outlives the cache (upstream contract); no reference into *this is live here
        unsafe { (*(*this).mediator_).fetch(options) };
    }
}
/// Safe wrapper for session.rs (method form). It holds `&mut self` across the fetch; session.rs:5268 should move to update_addr_raw.
pub fn update_addr(&mut self, r#type: tr_address_type) {
    // SAFETY: self is a valid object; see update_addr_raw
    unsafe { Self::update_addr_raw(self as *mut Self, r#type) };
}
/// Raw receiver, see update_global_addr.
// SAFETY: caller passes a valid, live pointer for the call
pub unsafe fn update_addr_raw(this: *mut Self, r#type: tr_address_type) {
//|     update_source_addr(type);
// SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
unsafe { (*this).update_source_addr(r#type) };
//|     if (source_addr(type))
//|     {
// SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
if unsafe { (*this).source_addr(r#type) }.is_some() {
//|         update_global_addr(type);
// SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
unsafe { Self::update_global_addr(this, r#type) };
//|     }
}
//| }
} }
//|
//| void tr_ip_cache::update_global_addr(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
fn prepare_global_addr_query(&mut self, r#type: tr_address_type) -> Option<tr_web__FetchOptions> {
//|     auto const ix_service = ix_service_[type];
let ix_service: usize = self.ix_service_[r#type.0 as usize];
//|     TR_ASSERT(type < NUM_TR_AF_INET_TYPES);
TR_ASSERT!(r#type < NUM_TR_AF_INET_TYPES);
//|     TR_ASSERT(has_ip_protocol_[type]);
TR_ASSERT!(self.has_ip_protocol_[r#type.0 as usize]);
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
TR_ASSERT!(self.is_updating_[r#type.0 as usize] == tr_ip_cache__is_updating_t::YES);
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
let weak = self.weak_this.clone();
let done_func: Box<dyn FnMut(&tr_web__FetchResponse)> = Box::new(move |response: &tr_web__FetchResponse| {
//|             if (auto const ptr = weak.lock())
//|             {
{ let ptr = weak.lock(); if ptr.is_some() {
//|                 ptr->on_response_ip_query(type, response);
// SAFETY: ptr keeps the object alive for the duration of the call, as upstream
unsafe { tr_ip_cache::on_response_ip_query(ptr.get(), r#type, response) };
//|             }
} }
//|         },
});
//|         nullptr,
//|     };
let mut options = tr_web__FetchOptions::new(IPQueryServices[r#type.0 as usize][ix_service], done_func, std::ptr::null_mut(), tr_web__FetchOptions::DefaultTimeoutSecs);
//|     options.ip_proto = IPProtocolMap[type];
options.ip_proto = IPProtocolMap[r#type.0 as usize];
//|     options.sndbuf = 4096;
options.sndbuf = Some(4096);
//|     options.rcvbuf = 4096;
options.rcvbuf = Some(4096);
//|     mediator_.fetch(std::move(options));
// SAFETY: mediator_ outlives this object, as upstream
Some(options)
//| }
} }
//|
//| void tr_ip_cache::update_source_addr(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
pub fn update_source_addr(&mut self, r#type: tr_address_type) {
//|     using namespace global_source_ip_helpers;
// [no-equivalent: using-directive]
//|
//|     auto& has_ip_protocol = has_ip_protocol_[type];
// [no-equivalent: reference alias; uses below index has_ip_protocol_ directly (deviation ip_cache.002)]
//|     TR_ASSERT(has_ip_protocol);
// [deviation: ip_cache.002]
TR_ASSERT!(self.has_ip_protocol_[r#type.0 as usize]);
//|
//|     if (!set_is_updating(type))
//|     {
if !self.set_is_updating(r#type) {
//|         return;
return;
//|     }
}
//|     TR_ASSERT(is_updating_[type] == is_updating_t::YES);
TR_ASSERT!(self.is_updating_[r#type.0 as usize] == tr_ip_cache__is_updating_t::YES);
//|
//|     auto const protocol = tr_ip_protocol_to_sv(type);
let protocol = tr_ip_protocol_to_sv(r#type);
//|     auto err = 0;
let mut err: i32 = 0;
//|     source_addr_checked_[type] = true;
self.source_addr_checked_[r#type.0 as usize] = true;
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
tr_logAddDebug!(shim::fmt_runtime(__!(b"Successfully updated source {protocol} address to {ip}"), &[("protocol", &B(protocol) as &dyn std::fmt::Display), ("ip", &B(&ip_bytes) as &dyn std::fmt::Display)]).to_vec());
//|     }
} else {
//|     else
//|     {
//|         // Stop the update process since we have no public internet connectivity
//|         unset_addr(type);
self.unset_addr(r#type);
//|         upkeep_timers_[type]->set_interval(RetryUpkeepInterval);
self.upkeep_timers_[r#type.0 as usize].as_mut().unwrap().set_interval(milliseconds::from(RetryUpkeepInterval));
//|
//|         tr_logAddDebug(fmt::format("Couldn't obtain source {} address: {} ({})", protocol, tr_net_strerror(err), err));
// [deviation: ip_cache.014]
tr_logAddDebug!(bformat!("Couldn't obtain source {} address: {} ({})", B(protocol), B(&tr_net_strerror(err)), err));
//|         if (std::all_of(std::begin(source_addr_checked_), std::end(source_addr_checked_), [](bool u) { return u; }) &&
//|             std::all_of(std::begin(source_addr_), std::end(source_addr_), std::logical_not{}))
//|         {
if self.source_addr_checked_.iter().all(|u| *u) && self.source_addr_.iter().all(|a| a.is_none()) {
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
self.has_ip_protocol_[r#type.0 as usize] = false;
//|             tr_logAddInfo(
//|                 fmt::format(fmt::runtime(_("Your machine does not support {protocol}")), fmt::arg("protocol", protocol)));
// [deviation: ip_cache.004]
tr_logAddInfo!(shim::fmt_runtime(__!(b"Your machine does not support {protocol}"), &[("protocol", &B(protocol) as &dyn std::fmt::Display)]).to_vec());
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
// SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
pub unsafe fn on_response_ip_query(this: *mut Self, r#type: tr_address_type, response: &tr_web__FetchResponse) {
    // SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
    if unsafe { (*this).handle_ip_query_response(r#type, response) } {
        // SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
        unsafe { Self::update_global_addr(this, r#type) };
    }
}
// [deviation: ip_cache.017] raw on_response wrapper, retry flag
/// Returns true when the caller must retry with the next IP query service.
fn handle_ip_query_response(&mut self, r#type: tr_address_type, response: &tr_web__FetchResponse) -> bool {
//|     auto& ix_service = ix_service_[type];
// [no-equivalent: reference alias; uses below index ix_service_ directly (deviation ip_cache.005)]
//|     TR_ASSERT(is_updating_[type] == is_updating_t::YES);
TR_ASSERT!(self.is_updating_[r#type.0 as usize] == tr_ip_cache__is_updating_t::YES);
//|     TR_ASSERT(ix_service < std::size(IPQueryServices[type]));
// [deviation: ip_cache.005]
TR_ASSERT!(self.ix_service_[r#type.0 as usize] < IPQueryServices[r#type.0 as usize].len());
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
self.upkeep_timers_[r#type.0 as usize].as_mut().unwrap().set_interval(milliseconds::from(UpkeepInterval));
//|
//|             tr_logAddDebug(
//|                 fmt::format(
//|                     fmt::runtime(_("Successfully updated global {type} address to {ip} using {url}")),
//|                     fmt::arg("type", protocol),
//|                     fmt::arg("ip", addr->display_name()),
//|                     fmt::arg("url", IPQueryServices[type][ix_service])));
let ip_bytes = addr.as_ref().unwrap().display_name__2();
// [deviation: ip_cache.006]
tr_logAddDebug!(shim::fmt_runtime(__!(b"Successfully updated global {type} address to {ip} using {url}"), &[("type", &B(protocol) as &dyn std::fmt::Display), ("ip", &B(&ip_bytes) as &dyn std::fmt::Display), ("url", &B(IPQueryServices[r#type.0 as usize][self.ix_service_[r#type.0 as usize]]) as &dyn std::fmt::Display)]).to_vec());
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
self.ix_service_[r#type.0 as usize] = self.ix_service_[r#type.0 as usize].wrapping_add(1); if self.ix_service_[r#type.0 as usize] < IPQueryServices[r#type.0 as usize].len() {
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
self.upkeep_timers_[r#type.0 as usize].as_mut().unwrap().set_interval(milliseconds::from(RetryUpkeepInterval));
//|     }
}
//|
//|     ix_service = 0U;
self.ix_service_[r#type.0 as usize] = 0;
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
fn unset_global_addr_fields(global_addr_mutex_: &tr_ip_cache__array_ip_t<SharedMutex>, global_addr_: &mut tr_ip_cache__array_ip_t<Option<tr_address>>, r#type: tr_address_type) {
//|     auto const lock = std::scoped_lock{ global_addr_mutex_[type] };
let lock = global_addr_mutex_[r#type.0 as usize].lock();
//|     global_addr_[type].reset();
global_addr_[r#type.0 as usize] = None;
//|     tr_logAddTrace(fmt::format("Unset {} global address cache", tr_ip_protocol_to_sv(type)));
// [deviation: ip_cache.008]
tr_logAddTrace!(bformat!("Unset {} global address cache", B(tr_ip_protocol_to_sv(r#type))));
//| }
} }
// [deviation: ip_cache.015]
impl tr_ip_cache {
fn unset_global_addr(&mut self, r#type: tr_address_type) {
Self::unset_global_addr_fields(&self.global_addr_mutex_, &mut self.global_addr_, r#type);
} }
//|
//| void tr_ip_cache::set_source_addr(tr_address const& addr_new) noexcept
//| {
impl tr_ip_cache {
fn set_source_addr(&mut self, addr_new: &tr_address) {
//|     auto const lock = std::scoped_lock{ source_addr_mutex_[addr_new.type] };
let lock = self.source_addr_mutex_[addr_new.r#type.0 as usize].lock();
//|     if (auto& addr = source_addr_[addr_new.type]; addr != addr_new)
//|     {
{ let addr = &mut self.source_addr_[addr_new.r#type.0 as usize]; if addr.as_ref().map_or(true, |a| a.operator_ne(addr_new)) {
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
fn unset_addr(&mut self, r#type: tr_address_type) {
//|     auto const lock = std::scoped_lock{ source_addr_mutex_[type] };
// [deviation: ip_cache.011]
let lock = self.source_addr_mutex_[r#type.0 as usize].lock();
//|     source_addr_[type].reset();
self.source_addr_[r#type.0 as usize] = None;
//|     tr_logAddTrace(fmt::format("Unset {} source address cache", tr_ip_protocol_to_sv(type)));
// [deviation: ip_cache.010]
tr_logAddTrace!(bformat!("Unset {} source address cache", B(tr_ip_protocol_to_sv(r#type))));
//|
//|     // No public internet connectivity means no global IP address
//|     unset_global_addr(type);
// [deviation: ip_cache.011]
Self::unset_global_addr_fields(&self.global_addr_mutex_, &mut self.global_addr_, r#type);
//| }
} }
//|
//| bool tr_ip_cache::set_is_updating(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
fn set_is_updating(&mut self, r#type: tr_address_type) -> bool {
//|     if (is_updating_[type] != is_updating_t::NO)
//|     {
if self.is_updating_[r#type.0 as usize] != tr_ip_cache__is_updating_t::NO {
//|         return false;
return false;
//|     }
}
//|     is_updating_[type] = is_updating_t::YES;
self.is_updating_[r#type.0 as usize] = tr_ip_cache__is_updating_t::YES;
//|     return true;
return true;
//| }
} }
//|
//| void tr_ip_cache::unset_is_updating(tr_address_type type) noexcept
//| {
impl tr_ip_cache {
fn unset_is_updating(&mut self, r#type: tr_address_type) {
//|     TR_ASSERT(is_updating_[type] == is_updating_t::YES);
TR_ASSERT!(self.is_updating_[r#type.0 as usize] == tr_ip_cache__is_updating_t::YES);
//|     is_updating_[type] = is_updating_t::NO;
self.is_updating_[r#type.0 as usize] = tr_ip_cache__is_updating_t::NO;
//| }
} }
