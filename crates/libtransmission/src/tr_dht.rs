use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/tr-dht.h
//| // This file Copyright © Juliusz Chroboczek.
//| // It may be used under the MIT (SPDX: MIT) license.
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
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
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
//| #include <sys/socket.h>
use libc;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <dht/dht.h>
use tr_dht_sys::*;
use crate::sys_net::CPlain;
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/net.h" // tr_port
use crate::net::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| struct tr_pex;
// [no-equivalent: forward declaration]
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| class TimerMaker;
// [no-equivalent: forward declaration]
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
//|
//| class tr_dht
//| {
//| public:
// [no-equivalent: access specifier]
//|     // Wrapper around DHT library.
//|     // This calls `jech/dht` in production, but makes it possible for tests to inject a mock.
//|     struct API
//|     {
//|         virtual ~API() = default;
// [no-equivalent: destructor is implicit]
//|
//|         virtual int get_nodes(struct sockaddr_in* sin, int* num, struct sockaddr_in6* sin6, int* num6)
//|         {
//|             return ::dht_get_nodes(sin, num, sin6, num6);
// [no-equivalent: body emitted in trait tr_dht__API below]
//|         }
//|
//|         virtual int nodes(int af, int* good_return, int* dubious_return, int* cached_return, int* incoming_return)
//|         {
//|             return ::dht_nodes(af, good_return, dubious_return, cached_return, incoming_return);
// [no-equivalent: body emitted in trait tr_dht__API below]
//|         }
//|
//|         virtual int periodic(
//|             void const* buf,
//|             size_t buflen,
//|             struct sockaddr const* from,
//|             int fromlen,
//|             time_t* tosleep,
//|             dht_callback_t callback,
//|             void* closure)
//|         {
//|             return ::dht_periodic(buf, buflen, from, fromlen, tosleep, callback, closure);
// [no-equivalent: body emitted in trait tr_dht__API below]
//|         }
//|
//|         virtual int ping_node(struct sockaddr const* sa, int salen)
//|         {
//|             return ::dht_ping_node(sa, salen);
// [no-equivalent: body emitted in trait tr_dht__API below]
//|         }
//|
//|         virtual int search(unsigned char const* id, int port, int af, dht_callback_t callback, void* closure)
//|         {
//|             return ::dht_search(id, port, af, callback, closure);
// [no-equivalent: body emitted in trait tr_dht__API below]
//|         }
//|
//|         virtual int init(int s, int s6, unsigned char const* id, unsigned char const* v)
//|         {
//|             return ::dht_init(s, s6, id, v);
// [no-equivalent: body emitted in trait tr_dht__API below]
//|         }
//|
//|         virtual int uninit()
//|         {
//|             return ::dht_uninit();
// [no-equivalent: body emitted in trait tr_dht__API below]
//|         }
//|     };
// the node counts of one address family, as dht_nodes reports them
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct tr_dht__NodeCounts {
    pub good: i32,
    pub dubious: i32,
    pub cached: i32,
    pub incoming: i32,
}
// the socket address ping_node is given: a reference to the real sockaddr_in or sockaddr_in6, so the size passed to the library is the size of the referent
#[derive(Clone, Copy)]
pub enum tr_dht__PingAddr<'a> {
    V4(&'a tr_dht_sys::sockaddr_in),
    V6(&'a tr_dht_sys::sockaddr_in6),
}
impl tr_dht__PingAddr<'_> {
    // true when the family stored in the referent is the one the variant names; a reader that trusts the family (tr_socket_address::from_sockaddr) must check this first
    pub fn family_matches(&self) -> bool {
        match *self {
            Self::V4(sin) => sin.sin_family as i32 == libc::AF_INET,
            Self::V6(sin6) => sin6.sin6_family as i32 == libc::AF_INET6,
        }
    }
    // the address as the C API takes it: a pointer to the referent and its size
    pub fn as_raw(&self) -> (*const tr_dht_sys::sockaddr, i32) {
        match *self {
            Self::V4(sin) => (sin as *const tr_dht_sys::sockaddr_in as *const tr_dht_sys::sockaddr, std::mem::size_of_val(sin) as i32),
            Self::V6(sin6) => (sin6 as *const tr_dht_sys::sockaddr_in6 as *const tr_dht_sys::sockaddr, std::mem::size_of_val(sin6) as i32),
        }
    }
}
pub trait tr_dht__API {
    // [deviation: tr_dht.007] [deviation: tr_dht.026] BUG-43b (DHT-UDP-B4): the methods whose arguments are all references are safe (get_nodes takes the node arrays as slices and caps the counts at their lengths, ping_node an address reference, init array references); periodic and search take a C callback and its context pointer, so they carry a safety contract, and init and uninit (which allocate and free the library's process-global routing table) and periodic and search (which write it) require exclusive use of the library
    fn get_nodes(&mut self, sin: &mut [tr_dht_sys::sockaddr_in], num: &mut i32, sin6: &mut [tr_dht_sys::sockaddr_in6], num6: &mut i32) -> i32 {
        *num = (*num).min(sin.len() as i32);
        *num6 = (*num6).min(sin6.len() as i32);
        // SAFETY: the arrays are live exclusive slices and the counts, capped just above, do not exceed their lengths; num and num6 are live exclusive references
        unsafe { dht_get_nodes(sin.as_mut_ptr(), num, sin6.as_mut_ptr(), num6) }
    }
    // [deviation: tr_dht.030] the four node counts come back in one struct instead of four out-pointers (the cached count is always asked for; upstream passes nullptr for it)
    fn nodes(&mut self, af: i32) -> tr_dht__NodeCounts {
        let mut c = tr_dht__NodeCounts::default();
        // SAFETY: the four pointers are live exclusive references to fields of c, valid for the dht library as the C API requires
        unsafe { dht_nodes(af, &mut c.good, &mut c.dubious, &mut c.cached, &mut c.incoming) };
        c
    }
    /// # Safety
    /// The pointers must be valid for the dht library, as the C API requires. No other call into the dht library runs at the same time (periodic and search write the routing table), and the call is not made from inside a libdht callback.
    // SAFETY: the caller upholds the `# Safety` contract above: the pointers are valid for the dht library
    unsafe fn periodic(&mut self, buf: *const c_void, buflen: usize, from: *const tr_dht_sys::sockaddr, fromlen: i32, tosleep: *mut i64, callback: dht_callback_t, closure: *mut c_void) -> i32 {
        // SAFETY: the pointers are the caller's and valid for the dht library, as upstream
        unsafe { dht_periodic(buf, buflen, from, fromlen, tosleep, callback, closure) }
    }
    fn ping_node(&mut self, sa: tr_dht__PingAddr) -> i32 {
        let (sa, salen) = sa.as_raw();
        // SAFETY: sa points to the referent of the address passed and salen is its size
        unsafe { dht_ping_node(sa, salen) }
    }
    /// # Safety
    /// The pointers must be valid for the dht library, as the C API requires. No other call into the dht library runs at the same time (periodic and search write the routing table), and the call is not made from inside a libdht callback.
    // SAFETY: the caller upholds the `# Safety` contract above: the pointers are valid for the dht library
    unsafe fn search(&mut self, id: *const u8, port: i32, af: i32, callback: dht_callback_t, closure: *mut c_void) -> i32 {
        // SAFETY: id points to the 20-byte info hash, as upstream
        unsafe { dht_search(id, port, af, callback, closure) }
    }
    /// # Safety
    /// No other call into the dht library runs at the same time (its routing table lives in process globals), and the call is not made from inside a libdht callback.
    // SAFETY: the caller upholds the `# Safety` contract above: exclusive use of the dht library
    unsafe fn init(&mut self, s: i32, s6: i32, id: &[u8; 20], v: Option<&[u8; 4]>) -> i32 {
        // SAFETY: id is a live 20-byte node id and v, when given, a live 4-byte version string, the sizes the library reads
        unsafe { dht_init(s, s6, id.as_ptr(), v.map_or(std::ptr::null(), |v| v.as_ptr())) }
    }
    /// # Safety
    /// No other call into the dht library runs at the same time (uninit frees the routing table the readers walk), and the call is not made from inside a libdht callback.
    // SAFETY: the caller upholds the `# Safety` contract above: exclusive use of the dht library
    unsafe fn uninit(&mut self) -> i32 {
        // SAFETY: no arguments; uninit on an uninitialised library only returns an error, as upstream
        unsafe { dht_uninit() }
    }
}
//|
//|     class Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|
//|         [[nodiscard]] virtual std::vector<tr_torrent_id_t> torrents_allowing_dht() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_dht__Mediator__virtual below]
//|         [[nodiscard]] virtual tr_sha1_digest_t torrent_info_hash(tr_torrent_id_t) const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_dht__Mediator__virtual below]
//|
//|         [[nodiscard]] virtual std::string_view config_dir() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_dht__Mediator__virtual below]
//|
//|         // False when the config dir belongs to another session, whose dht.dat this one
//|         // must not overwrite. See tr_session::mayWriteConfigDir().
//|         [[nodiscard]] virtual bool may_write_config_dir() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_dht__Mediator__virtual below]
//|         [[nodiscard]] virtual libtransmission::TimerMaker& timer_maker() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_dht__Mediator__virtual below]
//|         [[nodiscard]] virtual API& api()
//|         {
//|             return api_;
// [no-equivalent: body emitted in trait tr_dht__Mediator__virtual below]
//|         }
//|
//|         virtual void add_pex(tr_sha1_digest_t const&, tr_pex const* pex, size_t n_pex) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_dht__Mediator__virtual below]
//|
//|     private:
// [no-equivalent: access specifier]
//|         API api_;
// [no-equivalent: field; see struct tr_dht__Mediator below]
//|     };
// [gap: API held by value in Mediator; the default instance has no concrete Rust type]
pub struct tr_dht__Mediator {
    api_: Box<dyn tr_dht__API>,
}
// [deviation: tr_dht.006]
// The C library API as the default instance: no virtual overrides, so every call reaches dht.
pub struct tr_dht__DefaultAPI;
impl tr_dht__API for tr_dht__DefaultAPI {}
impl tr_dht__Mediator {
    pub fn new() -> Self {
        Self { api_: Box::new(tr_dht__DefaultAPI) }
    }
}
pub trait tr_dht__Mediator__virtual {
    fn base(&self) -> &tr_dht__Mediator;
    fn base_mut(&mut self) -> &mut tr_dht__Mediator;
    fn torrents_allowing_dht(&self) -> Vec<tr_torrent_id_t>;
    fn torrent_info_hash(&self, _: tr_torrent_id_t) -> tr_sha1_digest_t;
    fn config_dir(&self) -> &[u8];
    fn may_write_config_dir(&self) -> bool;
    // [deviation: timer.001] RW-19 S5 (RW-17b): `&self` returning `&dyn TimerMaker` (upstream non-const pure virtual)
    fn timer_maker(&self) -> &dyn TimerMaker;
    fn api(&mut self) -> &mut dyn tr_dht__API {
        &mut *self.base_mut().api_
    }
    // [deviation: tr_dht.027] BUG-43b (DHT-UDP-B4): a slice of peers instead of pointer and count
    fn add_pex(&mut self, _: &tr_sha1_digest_t, pex: &[tr_pex]);
}
//|
//|     [[nodiscard]] static std::unique_ptr<tr_dht> create(
//|         Mediator& mediator,
//|         tr_port peer_port,
//|         tr_socket_t udp4_socket,
//|         tr_socket_t udp6_socket);
// [no-equivalent: declaration; definition in source section]
//|     virtual ~tr_dht() = default;
// [no-equivalent: destructor is implicit]
//|
//|     virtual void maybe_add_node(tr_address const& address, tr_port port) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_dht below]
//|     virtual void handle_message(unsigned char const* msg, size_t msglen, struct sockaddr* from, socklen_t fromlen) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_dht below]
//| };
pub trait tr_dht {
    fn maybe_add_node(&mut self, address: &tr_address, port: tr_port);
    // [deviation: tr_dht.027] BUG-43b (DHT-UDP-B4): `msg` is the datagram followed by the NUL byte libdht requires (len >= 1, last byte 0); `from` is the sender's address storage
    fn handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t);
}
//@ upstream: libtransmission/tr-dht.cc
//| // This file Copyright © Juliusz Chroboczek.
//| // It may be used under the MIT (SPDX: MIT) license.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint16_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstring> // memcpy()
// [no-equivalent: already imported]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <deque>
// [no-equivalent: #include of C++ standard library]
//| #include <fstream>
// [no-equivalent: #include of C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <sstream>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple> // std::tie()
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #undef gai_strerror
//| #define gai_strerror gai_strerrorA
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h> /* socket(), bind() */
// [no-equivalent: already imported]
//| #include <netdb.h>
// [no-equivalent: already imported]
//| #include <netinet/in.h> /* sockaddr_in */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
// [no-equivalent: already imported]
//| #include "libtransmission/peer-mgr.h" // for tr_peerMgrCompactToPex()
// [no-equivalent: already imported]
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/timer.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-dht.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//| #include "libtransmission/utils.h" // for tr_time(), _()
use crate::utils::*;
use crate::timer::*;
// [deviation: tr_dht.008]
use crate::peer_mgr::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| // the dht library needs us to implement these:
//| extern "C"
// [no-equivalent: linkage specification]
//| {
//|     // This function should return true when a node is blacklisted.
//|     // We don't support using a blacklist with the DHT in Transmission,
//|     // since massive (ab)use of this feature could harm the DHT. However,
//|     // feel free to add support to your private copy as long as you don't
//|     // redistribute it.
//|     int dht_blacklisted(sockaddr const* /*sa*/, int /*salen*/)
//|     {
#[no_mangle]
pub extern "C" fn dht_blacklisted(sa: *const tr_dht_sys::sockaddr, salen: i32) -> i32 {
//|         return 0;
    return 0;
}
//|     }
//|
//|     void dht_hash(
//|         void* hash_return,
//|         int hash_size,
//|         void const* v1,
//|         int len1,
//|         void const* v2,
//|         int len2,
//|         void const* v3,
//|         int len3)
//|     {
#[no_mangle]
pub extern "C" fn dht_hash(hash_return: *mut c_void, hash_size: i32, v1: *const c_void, len1: i32, v2: *const c_void, len2: i32, v3: *const c_void, len3: i32) {
//|         auto* setme = reinterpret_cast<std::byte*>(hash_return);
    // [deviation: tr_dht.031] the output buffer is viewed once as a slice (empty for a null or non-positive request), so the fill and the copy are safe slice operations
    // SAFETY: hash_return is a buffer of hash_size bytes, as the dht library passes it; the slice is created only for a non-null pointer and a positive size.
    let setme: &mut [u8] = if hash_return.is_null() || hash_size <= 0 { &mut [] } else { unsafe { std::slice::from_raw_parts_mut(hash_return as *mut u8, hash_size as usize) } };
//|         std::fill_n(static_cast<char*>(hash_return), hash_size, '\0');
    setme.fill(0);
//|
//|         auto const sv1 = std::string_view{ static_cast<char const*>(v1), size_t(len1) };
    // SAFETY: v1 points to len1 bytes, as the dht library passes them
    let sv1: &[u8] = unsafe { shim::slice_from_raw_parts(v1 as *const u8, len1 as usize) };
//|         auto const sv2 = std::string_view{ static_cast<char const*>(v2), size_t(len2) };
    // SAFETY: v2 points to len2 bytes, as the dht library passes them
    let sv2: &[u8] = unsafe { shim::slice_from_raw_parts(v2 as *const u8, len2 as usize) };
//|         auto const sv3 = std::string_view{ static_cast<char const*>(v3), size_t(len3) };
    // SAFETY: v3 points to len3 bytes, as the dht library passes them
    let sv3: &[u8] = unsafe { shim::slice_from_raw_parts(v3 as *const u8, len3 as usize) };
//|         auto const digest = tr_sha1::digest(sv1, sv2, sv3);
    let digest = tr_sha1::digest((sv1, sv2, sv3));
//|         std::copy_n(std::data(digest), std::min(size_t(hash_size), std::size(digest)), setme);
    let n = setme.len().min(digest.len());
    setme[..n].copy_from_slice(&digest[..n]);
//|     }
}
//|
//|     int dht_random_bytes(void* buf, size_t size)
//|     {
#[no_mangle]
pub extern "C" fn dht_random_bytes(buf: *mut c_void, size: usize) -> i32 {
//|         tr_rand_buffer(buf, size);
    // SAFETY: buf points to size writable bytes, as the dht library passes them (null only when size is 0)
    let slice: &mut [u8] = unsafe { shim::slice_from_raw_parts_mut(buf as *mut u8, size) };
    tr_rand_buffer_slice(slice);
//|         return static_cast<int>(size);
    return size as i32;
//|     }
}
//|
//|     int dht_sendto(int sockfd, void const* buf, int len, int flags, struct sockaddr const* to, int tolen)
//|     {
#[no_mangle]
/// # Safety
/// `buf` must be valid for reads of `len` bytes and `to` for reads of `tolen` bytes (the dht library's buffers).
// SAFETY: the contract is the `# Safety` section above; the dht library passes its own buffers
pub unsafe extern "C" fn dht_sendto(sockfd: i32, buf: *const c_void, len: i32, flags: i32, to: *const libc::sockaddr, tolen: i32) -> i32 {
//|         // NOLINTNEXTLINE(readability-redundant-casting)
//|         return static_cast<int>(sendto(sockfd, static_cast<char const*>(buf), len, flags, to, tolen));
    // SAFETY: buf and to are the dht library's buffers, len and tolen describe them
    return unsafe { libc::sendto(sockfd, buf, len as usize, flags, to, tolen as libc::socklen_t) } as i32;
//|     }
}
//|
//| #if defined(_WIN32) && !defined(__MINGW32__)
// [no-equivalent-block: out-of-scope platform]
//|     int dht_gettimeofday(struct timeval* tv, [[maybe_unused]] struct timezone* tz)
//|     {
//|         TR_ASSERT(tz == nullptr);
//|
//|         auto const d = std::chrono::system_clock::now().time_since_epoch();
//|         auto const s = std::chrono::duration_cast<std::chrono::seconds>(d);
//|         tv->tv_sec = s.count();
//|         tv->tv_usec = std::chrono::duration_cast<std::chrono::microseconds>(d - s).count();
//|
//|         return 0;
//|     }
// [no-equivalent: preprocessor directive]
//| #endif
//|
//| } // extern "C"
// [no-equivalent: linkage specification]
//|
//| class tr_dht_impl final : public tr_dht
//| {
//| private:
// [no-equivalent: access specifier]
//|     using Node = tr_socket_address;
pub type tr_dht_impl__Node = tr_socket_address;
//|     using Nodes = std::deque<Node>;
pub type tr_dht_impl__Nodes = std::collections::VecDeque<tr_dht_impl__Node>;
//|     using Id = std::array<unsigned char, 20>;
pub type tr_dht_impl__Id = [u8; 20];
//|
//|     enum class SwarmStatus : uint8_t
//|     {
//|         Stopped,
//|         Broken,
//|         Poor,
//|         Firewalled,
//|         Good
//|     };
// [deviation: tr_dht.032] the enum class is a Rust enum (variants in declaration order, derived Ord), not a u8 newtype with associated consts
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum tr_dht_impl__SwarmStatus {
    #[default]
    Stopped,
    Broken,
    Poor,
    Firewalled,
    Good,
}
//|
//| public:
// [no-equivalent: access specifier]
//|     tr_dht_impl(Mediator& mediator, tr_port peer_port, tr_socket_t udp4_socket, tr_socket_t udp6_socket)
//|         : peer_port_{ peer_port }
//|         , udp4_socket_{ udp4_socket }
//|         , udp6_socket_{ udp6_socket }
//|         , mediator_{ mediator }
//|         , state_filename_{ tr_pathbuf{ mediator_.config_dir(), "/dht.dat" } }
//|         , announce_timer_{ mediator_.timer_maker().create([this]() { on_announce_timer(); }) }
//|         , bootstrap_timer_{ mediator_.timer_maker().create([this]() { on_bootstrap_timer(); }) }
//|         , periodic_timer_{ mediator_.timer_maker().create([this]() { on_periodic_timer(); }) }
//|     {
impl tr_dht_impl {
    // [deviation: tr_dht.025] BUG-43a (DHT-UDP-B2): returns the leaked root pointer; the handle (tr_dht_handle) and the timer closures hold this one pointer (BUG-96: the libdht callback closure is `self`, as upstream's `this`, not this pointer); the Box is rebuilt only in the handle's Drop
    pub fn new_raw(mediator: Box<dyn tr_dht__Mediator__virtual>, peer_port: tr_port, udp4_socket: tr_socket_t, udp6_socket: tr_socket_t) -> *mut Self {
    // SAFETY: this_ptr is released only by Box::from_raw at the end of this constructor, so it stays valid while the object is built
    let this_ptr: *mut tr_dht_impl = Box::into_raw(Box::new(tr_dht_impl {
        self_: std::ptr::null_mut(),
        peer_port_: peer_port,
        udp4_socket_: udp4_socket,
        udp6_socket_: udp6_socket,
        // [deviation: tr_dht.013] [deviation: tr_dht.028] BUG-43a (DHT-UDP-B3): the object owns its mediator; the box is reclaimed in Drop
        mediator_: Box::into_raw(mediator),
        state_filename_: Vec::new(),
        announce_timer_: None,
        bootstrap_timer_: None,
        periodic_timer_: None,
        id_: [0; 20],
        id_timestamp_: 0,
        bootstrap_queue_: std::collections::VecDeque::new(),
        n_bootstrapped_: 0,
        announce_times_: std::collections::BTreeMap::new(),
    }));
    // SAFETY: this_ptr is the live object boxed above; the mediator outlives the DHT object, as upstream
    unsafe {
        (*this_ptr).self_ = this_ptr;
        // [deviation: tr_dht.025] one timer-closure factory: every closure holds the same raw root pointer
        // [deviation: timer.002] BUG-95: the closure must be Send; the root pointer travels as a SendPtr (a bare address)
        let this_sp = crate::shim::SendPtr::new(this_ptr);
        // SAFETY: the closure is only called while this_ptr's object is alive (its timers are dropped with it), as upstream's [this] capture assumes; the DHT object is made on the session thread (setSettings) and its timers fire there
        let tick = move |f: fn(&mut tr_dht_impl)| -> Box<dyn FnMut() + Send> { Box::new(move || unsafe { f(&mut *this_sp.get()) }) };
        // [deviation: tr_dht.010]
        (*this_ptr).state_filename_ = tr_pathbuf::from_parts(&[&(*(*this_ptr).mediator_).config_dir(), b"/dht.dat"]).sv().to_vec();
        // SAFETY: the closure is only called while this_ptr's object is alive, as upstream's [this] capture assumes
        (*this_ptr).announce_timer_ = (*(*this_ptr).mediator_).timer_maker().create__2(tick(tr_dht_impl::on_announce_timer));
        // SAFETY: the closure is only called while this_ptr's object is alive, as upstream's [this] capture assumes
        (*this_ptr).bootstrap_timer_ = (*(*this_ptr).mediator_).timer_maker().create__2(tick(tr_dht_impl::on_bootstrap_timer));
        // SAFETY: the closure is only called while this_ptr's object is alive, as upstream's [this] capture assumes
        (*this_ptr).periodic_timer_ = (*(*this_ptr).mediator_).timer_maker().create__2(tick(tr_dht_impl::on_periodic_timer));
//|         tr_logAddDebug(fmt::format("Starting DHT on port {port}", fmt::arg("port", peer_port.host())));
        // [deviation: tr_dht.001]
        tr_logAddDebug!(bformat!("Starting DHT on port {}", peer_port.host()));
//|
//|         // init state from scratch, or load from state file if it exists
//|         init_state(state_filename_);
        // [deviation: tr_dht.021]
        let state_filename = (*this_ptr).state_filename_.clone();
        (*this_ptr).init_state(&state_filename);
//|
//|         get_nodes_from_bootstrap_file(tr_pathbuf{ mediator_.config_dir(), "/dht.bootstrap"sv }, bootstrap_queue_);
        Self::get_nodes_from_bootstrap_file(tr_pathbuf::from_parts(&[&(*(*this_ptr).mediator_).config_dir(), b"/dht.bootstrap"]).sv(), &mut (*this_ptr).bootstrap_queue_);
//|         get_nodes_from_name("dht.transmissionbt.com", tr_port::from_host(6881), bootstrap_queue_);
        Self::get_nodes_from_name(c"dht.transmissionbt.com".as_ptr(), tr_port::from_host(6881), &mut (*this_ptr).bootstrap_queue_);
//|         bootstrap_timer_->start_single_shot(100ms);
        (*this_ptr).bootstrap_timer_.as_mut().unwrap().start_single_shot(milliseconds(100));
//|
//|         mediator_.api().init(udp4_socket_, udp6_socket_, std::data(id_), nullptr);
        // SAFETY: construction: the dht library is used by this instance only, and no callback is running
        (*(*this_ptr).mediator_).api().init((*this_ptr).udp4_socket_, (*this_ptr).udp6_socket_, &(*this_ptr).id_, None);
//|
//|         on_announce_timer();
        (*this_ptr).on_announce_timer();
//|         announce_timer_->start_repeating(1s);
        // [deviation: tr_dht.010]
        (*this_ptr).announce_timer_.as_mut().unwrap().start_repeating(milliseconds::from(seconds(1)));
//|
//|         on_periodic_timer();
        (*this_ptr).on_periodic_timer();
    }
//|     }
    this_ptr
    }
}
//|
//|     tr_dht_impl(tr_dht_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_dht_impl(tr_dht_impl const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_dht_impl& operator=(tr_dht_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_dht_impl& operator=(tr_dht_impl const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_dht_impl() override
//|     {
impl Drop for tr_dht_impl {
    // INVARIANT: mediator_ is freed here while the timers are still alive (they drop after this body); safe only because the drop runs on the loop thread (closeImplPart1 `dht_ = None`); the timers' drop waits only for callbacks on other threads.
    fn drop(&mut self) {
//|         tr_logAddTrace("Uninitializing DHT");
        tr_logAddTrace!(bformat!("Uninitializing DHT"));
//|
//|         // Since we only save known good nodes,
//|         // only overwrite older data if we know enough nodes --
//|         // and only when this session may write the config dir.
//|         if (mediator_.may_write_config_dir() && (is_ready(AF_INET) || is_ready(AF_INET6)))
//|         {
        // SAFETY: the mediator outlives the DHT object, as upstream
        if unsafe { (*self.mediator_).may_write_config_dir() } && (self.is_ready__2(libc::AF_INET) || self.is_ready__2(libc::AF_INET6)) {
//|             save_state();
            self.save_state();
//|         }
        }
//|
//|         mediator_.api().uninit();
        // SAFETY: the mediator outlives the DHT object, as upstream
        // SAFETY: shutdown: the timers drop after this body, so they are still alive here; no other call into the dht library runs, and no callback is running on the loop thread
        unsafe { (*self.mediator_).api().uninit() };
//|         tr_logAddTrace("Done uninitializing DHT");
        tr_logAddTrace!(bformat!("Done uninitializing DHT"));
        // [deviation: tr_dht.028] BUG-43a (DHT-UDP-B3)
        // SAFETY: mediator_ came from Box::into_raw in new_raw, is freed exactly once here, and nothing reads it afterwards (the timers own no mediator state).
        unsafe { drop(Box::from_raw(self.mediator_)) };
//|     }
    }
}
//|
//|     void maybe_add_node(tr_address const& addr, tr_port port) override
//|     {
impl tr_dht_impl {
    pub fn maybe_add_node(&mut self, addr: &tr_address, port: tr_port) {
//|         if (addr.is_ipv4())
//|         {
        if addr.is_ipv4() {
//|             auto sin = sockaddr_in{};
            let mut sin: tr_dht_sys::sockaddr_in = CPlain::zeroed();
//|             sin.sin_family = AF_INET;
            sin.sin_family = libc::AF_INET as libc::sa_family_t;
//|             sin.sin_addr = addr.addr.addr4;
            // [deviation: tr_dht.014]
            sin.sin_addr = tr_dht_sys::in_addr { s_addr: u32::from_ne_bytes(addr.v4_octets().unwrap_or([0; 4])) };
//|             sin.sin_port = port.network();
            sin.sin_port = port.network();
//|             mediator_.api().ping_node(reinterpret_cast<sockaddr*>(&sin), sizeof(sin));
            // SAFETY: the mediator outlives the DHT object
            unsafe { (*self.mediator_).api().ping_node(tr_dht__PingAddr::V4(&sin)) };
//|         }
        }
//|         else if (addr.is_ipv6())
//|         {
        else if addr.is_ipv6() {
//|             auto sin6 = sockaddr_in6{};
            let mut sin6: tr_dht_sys::sockaddr_in6 = CPlain::zeroed();
//|             sin6.sin6_family = AF_INET6;
            sin6.sin6_family = libc::AF_INET6 as libc::sa_family_t;
//|             sin6.sin6_addr = addr.addr.addr6;
            // [deviation: tr_dht.014]
            sin6.sin6_addr = tr_dht_sys::in6_addr { __in6_u: tr_dht_sys::in6_addr__bindgen_ty_1 { __u6_addr8: addr.v6_octets().unwrap_or([0; 16]) } };
//|             sin6.sin6_port = port.network();
            sin6.sin6_port = port.network();
//|             mediator_.api().ping_node(reinterpret_cast<sockaddr*>(&sin6), sizeof(sin6));
            // SAFETY: the mediator outlives the DHT object
            unsafe { (*self.mediator_).api().ping_node(tr_dht__PingAddr::V6(&sin6)) };
//|         }
        }
//|     }
    }
}
//|
//|     void handle_message(unsigned char const* msg, size_t msglen, struct sockaddr* from, socklen_t fromlen) override
//|     {
impl tr_dht_impl {
    pub fn handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) {
//|         auto const call_again_in_n_secs = periodic(msg, msglen, from, fromlen);
        // [deviation: tr_dht.016] [deviation: tr_dht.027] msg carries its NUL terminator, so the length libdht gets excludes it
        debug_assert!(msg.last() == Some(&0), "libdht requires a zero-terminated msg");
        let msglen = msg.len().saturating_sub(1);
        let call_again_in_n_secs = self.periodic(msg.as_ptr(), msglen, from as *const libc::sockaddr_storage as *const tr_dht_sys::sockaddr, fromlen);
//|
//|         // Being slightly late is fine,
//|         // and has the added benefit of adding some jitter.
//|         auto const interval = call_again_in_n_secs + std::chrono::milliseconds{ tr_rand_int(1000U) };
        let interval = milliseconds::from(call_again_in_n_secs) + milliseconds(tr_rand_int(1000u32) as i64);
//|         periodic_timer_->start_single_shot(interval);
        self.periodic_timer_.as_mut().unwrap().start_single_shot(interval);
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] constexpr tr_socket_t udp_socket(int af) const noexcept
//|     {
//|         switch (af)
//|         {
impl tr_dht_impl {
    fn udp_socket(&self, af: i32) -> tr_socket_t {
        match af {
//|         case AF_INET:
            libc::AF_INET => {
//|             return udp4_socket_;
                return self.udp4_socket_;
//|
//|         case AF_INET6:
            }
            libc::AF_INET6 => {
//|             return udp6_socket_;
                return self.udp6_socket_;
//|
//|         default:
            }
            _ => {
//|             return TR_BAD_SOCKET;
                return TR_BAD_SOCKET;
//|         }
            }
        }
//|     }
    }
}
//|
//|     [[nodiscard]] SwarmStatus swarm_status(int family, int* const setme_node_count = nullptr) const
//|     {
impl tr_dht_impl {
    fn swarm_status(&self, family: i32, setme_node_count: Option<&mut i32>) -> tr_dht_impl__SwarmStatus {
//|         if (!is_valid_socket(udp_socket(family)))
//|         {
        if !is_valid_socket(self.udp_socket(family)) {
//|             if (setme_node_count != nullptr)
//|             {
            if let Some(setme_node_count) = setme_node_count {
//|                 *setme_node_count = 0;
                *setme_node_count = 0;
//|             }
            }
//|
//|             return SwarmStatus::Stopped;
            return tr_dht_impl__SwarmStatus::Stopped;
//|         }
        }
//|
//|         int good = 0;
//|         int dubious = 0;
//|         int incoming = 0;
//|         mediator_.api().nodes(family, &good, &dubious, nullptr, &incoming);
        // [deviation: tr_dht.030]
        // SAFETY: the mediator outlives the DHT object
        let tr_dht__NodeCounts { good, dubious, incoming, .. } = unsafe { (*self.mediator_).api().nodes(family) };
//|
//|         if (setme_node_count != nullptr)
//|         {
        if let Some(setme_node_count) = setme_node_count {
//|             *setme_node_count = good + dubious;
            *setme_node_count = good + dubious;
//|         }
        }
//|
//|         if (good < 4 || good + dubious <= 8)
//|         {
        if good < 4 || good + dubious <= 8 {
//|             return SwarmStatus::Broken;
            return tr_dht_impl__SwarmStatus::Broken;
//|         }
        }
//|
//|         if (good < 40)
//|         {
        if good < 40 {
//|             return SwarmStatus::Poor;
            return tr_dht_impl__SwarmStatus::Poor;
//|         }
        }
//|
//|         if (incoming < 8)
//|         {
        if incoming < 8 {
//|             return SwarmStatus::Firewalled;
            return tr_dht_impl__SwarmStatus::Firewalled;
//|         }
        }
//|
//|         return SwarmStatus::Good;
        tr_dht_impl__SwarmStatus::Good
//|     }
    }
}
//|
//|     [[nodiscard]] static constexpr auto is_ready(SwarmStatus const status)
//|     {
impl tr_dht_impl {
    fn is_ready(status: tr_dht_impl__SwarmStatus) -> bool {
//|         return status >= SwarmStatus::Firewalled;
        return status >= tr_dht_impl__SwarmStatus::Firewalled;
//|     }
    }
}
//|
//|     [[nodiscard]] bool is_ready(int af) const noexcept
//|     {
impl tr_dht_impl {
    fn is_ready__2(&self, af: i32) -> bool {
//|         return is_ready(swarm_status(af));
        return Self::is_ready(self.swarm_status(af, None));
//|     }
    }
}
//|
//|     [[nodiscard]] bool is_ready() const noexcept
//|     {
impl tr_dht_impl {
    fn is_ready__3(&self) -> bool {
//|         return is_ready(AF_INET) && is_ready(AF_INET6);
        return self.is_ready__2(libc::AF_INET) && self.is_ready__2(libc::AF_INET6);
//|     }
    }
}
//|
//|     ///
//|
//|     // how long to wait between adding nodes during bootstrap
//|     [[nodiscard]] static constexpr auto bootstrap_interval(size_t n_added)
//|     {
impl tr_dht_impl {
    fn bootstrap_interval(n_added: usize) -> seconds {
//|         // Our DHT code is able to take up to 9 nodes in a row without
//|         // dropping any. After that, it takes some time to split buckets.
//|         // So ping the first 8 nodes quickly, then slow down.
//|         if (n_added < 8U)
//|         {
        if n_added < 8 {
//|             return 2s;
            return seconds(2);
//|         }
        }
//|
//|         if (n_added < 16U)
//|         {
        if n_added < 16 {
//|             return 15s;
            return seconds(15);
//|         }
        }
//|
//|         return 40s;
        return seconds(40);
//|     }
    }
}
//|
//|     void on_bootstrap_timer()
//|     {
impl tr_dht_impl {
    fn on_bootstrap_timer(&mut self) {
//|         // Since we don't want to abuse our bootstrap nodes,
//|         // we don't ping them if the DHT is in a good state.
//|         if (is_ready() || std::empty(bootstrap_queue_))
//|         {
        if self.is_ready__3() || self.bootstrap_queue_.is_empty() {
//|             return;
            return;
//|         }
        }
//|
//|         auto [address, port] = bootstrap_queue_.front();
        let (address, port) = { let sa = self.bootstrap_queue_.front().unwrap().clone(); (sa.address_, sa.port_) };
//|         bootstrap_queue_.pop_front();
        self.bootstrap_queue_.pop_front();
//|         maybe_add_node(address, port);
        self.maybe_add_node(&address, port);
//|         ++n_bootstrapped_;
        self.n_bootstrapped_ = self.n_bootstrapped_.wrapping_add(1);
//|
//|         bootstrap_timer_->start_single_shot(bootstrap_interval(n_bootstrapped_));
        self.bootstrap_timer_.as_mut().unwrap().start_single_shot(milliseconds::from(Self::bootstrap_interval(self.n_bootstrapped_)));
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] auto announce_torrent(tr_sha1_digest_t const& info_hash, int af, tr_port port)
//|     {
impl tr_dht_impl {
    fn announce_torrent(&mut self, info_hash: &tr_sha1_digest_t, af: i32, port: tr_port) -> seconds {
//|         auto const* dht_hash = reinterpret_cast<unsigned char const*>(std::data(info_hash));
        let dht_hash = info_hash.as_ptr();
//|         auto const rc = mediator_.api().search(dht_hash, port.host(), af, callback, this);
        // SAFETY: dht_hash points to the 20-byte info hash; this is the object that callback receives, as upstream
        let rc = unsafe { (*self.mediator_).api().search(dht_hash, port.host() as i32, af, Some(Self::callback), self as *mut Self as *mut c_void) };
//|         auto const announce_again_in_n_secs = rc < 0 ? 5s + std::chrono::seconds{ tr_rand_int(5U) } :
//|                                                        25min + std::chrono::seconds{ tr_rand_int(3U * 60U) };
        let announce_again_in_n_secs: seconds = if rc < 0 { seconds(5) + seconds(tr_rand_int(5u32) as i64) } else { seconds::from(minutes(25)) + seconds(tr_rand_int(3u32 * 60u32) as i64) };
//|         return announce_again_in_n_secs;
        return announce_again_in_n_secs;
//|     }
    }
}
//|
//|     void on_announce_timer()
//|     {
impl tr_dht_impl {
    fn on_announce_timer(&mut self) {
//|         // don't announce if the swarm isn't ready
//|         if (swarm_status(AF_INET) < SwarmStatus::Poor && swarm_status(AF_INET6) < SwarmStatus::Poor)
//|         {
        if self.swarm_status(libc::AF_INET, None) < tr_dht_impl__SwarmStatus::Poor && self.swarm_status(libc::AF_INET6, None) < tr_dht_impl__SwarmStatus::Poor {
//|             return;
            return;
//|         }
        }
//|
//|         auto const now = tr_time();
        let now = tr_time();
//|         for (auto const id : mediator_.torrents_allowing_dht())
//|         {
        // SAFETY: the mediator outlives the DHT object, as upstream
        for id in unsafe { (*self.mediator_).torrents_allowing_dht() }.into_iter() {
//|             auto& times = announce_times_[id];
            // [deviation: tr_dht.015]
            let times = self.announce_times_.entry(id).or_default() as *mut tr_dht_impl__AnnounceInfo;
//|
//|             if (auto& announce_after = times.ipv4_announce_after; announce_after < now)
//|             {
            {
                // SAFETY: times points into self.announce_times_, which is not resized here
                let announce_after = unsafe { &mut (*times).ipv4_announce_after };
                if *announce_after < now {
//|                 auto const announce_again_in_n_secs = announce_torrent(mediator_.torrent_info_hash(id), AF_INET, peer_port_);
                    // SAFETY: the mediator outlives the DHT object, as upstream
                    let announce_again_in_n_secs = self.announce_torrent(&unsafe { (*self.mediator_).torrent_info_hash(id) }, libc::AF_INET, self.peer_port_);
//|                 announce_after = now + std::chrono::seconds{ announce_again_in_n_secs }.count();
                    *announce_after = now + announce_again_in_n_secs.count();
//|             }
                }
            }
//|
//|             if (auto& announce_after = times.ipv6_announce_after; announce_after < now)
//|             {
            {
                // SAFETY: times points into self.announce_times_, which is not resized here
                let announce_after = unsafe { &mut (*times).ipv6_announce_after };
                if *announce_after < now {
//|                 auto const announce_again_in_n_secs = announce_torrent(mediator_.torrent_info_hash(id), AF_INET6, peer_port_);
                    // SAFETY: the mediator outlives the DHT object, as upstream
                    let announce_again_in_n_secs = self.announce_torrent(&unsafe { (*self.mediator_).torrent_info_hash(id) }, libc::AF_INET6, self.peer_port_);
//|                 announce_after = now + std::chrono::seconds{ announce_again_in_n_secs }.count();
                    *announce_after = now + announce_again_in_n_secs.count();
//|             }
                }
            }
//|         }
        }
//|     }
    }
}
//|
//|     ///
//|
//|     void on_periodic_timer()
//|     {
impl tr_dht_impl {
    fn on_periodic_timer(&mut self) {
//|         auto const call_again_in_n_secs = periodic(nullptr, 0, nullptr, 0);
        let call_again_in_n_secs = self.periodic(std::ptr::null(), 0, std::ptr::null(), 0);
//|
//|         // Being slightly late is fine,
//|         // and has the added benefit of adding some jitter.
//|         auto const interval = call_again_in_n_secs + std::chrono::milliseconds{ tr_rand_int(1000U) };
        let interval = milliseconds::from(call_again_in_n_secs) + milliseconds(tr_rand_int(1000u32) as i64);
//|         periodic_timer_->start_single_shot(interval);
        self.periodic_timer_.as_mut().unwrap().start_single_shot(interval);
//|     }
    }
}
//|
//|     [[nodiscard]] std::chrono::seconds periodic(
//|         unsigned char const* msg,
//|         size_t msglen,
//|         struct sockaddr const* from,
//|         socklen_t fromlen)
//|     {
impl tr_dht_impl {
    fn periodic(&mut self, msg: *const u8, msglen: usize, from: *const tr_dht_sys::sockaddr, fromlen: libc::socklen_t) -> seconds {
//|         TR_ASSERT_MSG(msglen == 0 || msg[msglen] == '\0', "libdht requires zero-terminated msg");
        // [upstream-bug: UB-tr_dht-001]
        // SAFETY: msg has msglen bytes and the byte at msglen is the NUL the library requires, as upstream asserts
        TR_ASSERT_MSG!(msglen == 0 || unsafe { *msg.add(msglen) } == b'\0', b"libdht requires zero-terminated msg");
//|
//|         auto call_again_in_n_secs = time_t{};
        let mut call_again_in_n_secs: i64 = 0;
//|         mediator_.api().periodic(msg, msglen, from, static_cast<int>(fromlen), &call_again_in_n_secs, callback, this);
        // SAFETY: the mediator outlives the DHT object, and call_again_in_n_secs is a live local, as upstream
        unsafe { (*self.mediator_).api().periodic(msg as *const c_void, msglen, from, fromlen as i32, &mut call_again_in_n_secs, Some(Self::callback), self as *mut Self as *mut c_void) };
//|         return std::chrono::seconds{ call_again_in_n_secs };
        return seconds(call_again_in_n_secs);
//|     }
    }
}
//|
//|     static auto remove_bad_pex(std::vector<tr_pex>&& pex)
//|     {
impl tr_dht_impl {
    fn remove_bad_pex(mut pex: Vec<tr_pex>) -> Vec<tr_pex> {
//|         static constexpr auto IsBadPex = [](tr_pex const& candidate)
//|         {
        // [gap: static constexpr closure; a closure cannot be const-evaluated here, so it is a plain let]
        let is_bad_pex = |candidate: &tr_pex| -> bool {
//|             // paper over a bug in some DHT implementation that gives port 1.
//|             // Xref: https://github.com/transmission/transmission/issues/527
//|             return candidate.socket_address.port_ == tr_port::from_host(1);
            return candidate.socket_address.port_ == tr_port::from_host(1);
//|         };
        };
//|
//|         pex.erase(std::remove_if(std::begin(pex), std::end(pex), IsBadPex), std::end(pex));
        pex.retain(|e| !is_bad_pex(e));
//|         return std::move(pex);
        return pex;
//|     }
    }
}
//|
//|     static void callback(void* vself, int event, unsigned char const* info_hash, void const* data, size_t data_len)
//|     {
impl tr_dht_impl {
    // SAFETY: the library calls this with the vself it was given in search() or periodic(), a live tr_dht_impl
    pub unsafe extern "C" fn callback(vself: *mut c_void, event: i32, info_hash: *const u8, data: *const c_void, data_len: usize) {
//|         auto* const self = static_cast<tr_dht_impl*>(vself);
        let self__ = vself as *mut tr_dht_impl;
//|         auto hash = tr_sha1_digest_t{};
        let mut hash: tr_sha1_digest_t = [0; 20];
//|         std::copy_n(reinterpret_cast<std::byte const*>(info_hash), std::size(hash), std::data(hash));
        // SAFETY: info_hash points to the 20-byte hash the library passes
        let src = unsafe { shim::slice_from_raw_parts(info_hash, hash.len()) };
        hash.copy_from_slice(src);
//|
//|         if (event == DHT_EVENT_VALUES)
//|         {
        // [deviation: tr_dht.029] the compact peers are read from a slice
        // SAFETY: the library passes data_len readable bytes at data for the VALUES events (data may be null when data_len is 0)
        let values: &[u8] = unsafe { shim::slice_from_raw_parts(data as *const u8, data_len) };
        if event == DHT_EVENT_VALUES as i32 {
//|             auto const pex = remove_bad_pex(tr_pex::from_compact_ipv4(data, data_len, nullptr, 0));
            let pex = Self::remove_bad_pex(tr_pex::from_compact_ipv4(values, &[]));
//|             self->mediator_.add_pex(hash, std::data(pex), std::size(pex));
            // SAFETY: self is the live object the library was given; its mediator outlives it
            unsafe { (*(*self__).mediator_).add_pex(&hash, &pex) };
//|         }
        }
//|         else if (event == DHT_EVENT_VALUES6)
//|         {
        else if event == DHT_EVENT_VALUES6 as i32 {
//|             auto const pex = remove_bad_pex(tr_pex::from_compact_ipv6(data, data_len, nullptr, 0));
            let pex = Self::remove_bad_pex(tr_pex::from_compact_ipv6(values, &[]));
//|             self->mediator_.add_pex(hash, std::data(pex), std::size(pex));
            // SAFETY: self is the live object the library was given; its mediator outlives it
            unsafe { (*(*self__).mediator_).add_pex(&hash, &pex) };
//|         }
        }
//|     }
    }
}
//|
//|     ///
//|
//|     void save_state() const
//|     {
// the 16 address bytes of a libdht in6_addr (a bindgen union of byte and word views of the same 16 bytes)
fn in6_addr_bytes(a: &tr_dht_sys::in6_addr) -> [u8; 16] {
    // SAFETY: in6_addr is 16 bytes of plain data, so reading it as [u8; 16] is valid for any value.
    unsafe { std::mem::transmute_copy::<tr_dht_sys::in6_addr, [u8; 16]>(a) }
}
impl tr_dht_impl {
    fn save_state(&self) {
//|         static auto constexpr MaxNodes = 300;
        const MaxNodes: usize = 300;
//|         static auto constexpr PortLen = tr_port::CompactPortBytes;
        const PortLen: usize = tr_port::CompactPortBytes as usize;
//|         static auto constexpr CompactAddrLen = tr_address::CompactAddrBytes[TR_AF_INET];
        // [deviation: tr_dht.009]
        const CompactAddrLen: usize = tr_address::CompactAddrBytes[TR_AF_INET.0 as usize] as usize;
//|         static auto constexpr CompactLen = tr_socket_address::CompactSockAddrBytes[TR_AF_INET];
//|         static auto constexpr Compact6AddrLen = tr_address::CompactAddrBytes[TR_AF_INET6];
        const Compact6AddrLen: usize = tr_address::CompactAddrBytes[TR_AF_INET6.0 as usize] as usize;
//|         static auto constexpr Compact6Len = tr_socket_address::CompactSockAddrBytes[TR_AF_INET6];
        const Compact6Len: usize = tr_socket_address::CompactSockAddrBytes[TR_AF_INET6.0 as usize] as usize;
//|
//|         auto sins4 = std::array<struct sockaddr_in, MaxNodes>{};
        let mut sins4: [tr_dht_sys::sockaddr_in; MaxNodes] = [CPlain::zeroed(); MaxNodes];
//|         auto sins6 = std::array<struct sockaddr_in6, MaxNodes>{};
        let mut sins6: [tr_dht_sys::sockaddr_in6; MaxNodes] = [CPlain::zeroed(); MaxNodes];
//|         auto num4 = int{ MaxNodes };
        let mut num4: i32 = MaxNodes as i32;
//|         auto num6 = int{ MaxNodes };
        let mut num6: i32 = MaxNodes as i32;
//|         auto const n = mediator_.api().get_nodes(std::data(sins4), &num4, std::data(sins6), &num6);
        // SAFETY: the mediator outlives the DHT object
        let n = unsafe { (*self.mediator_).api().get_nodes(&mut sins4, &mut num4, &mut sins6, &mut num6) };
//|         tr_logAddTrace(fmt::format("Saving {} ({} + {}) nodes", n, num4, num6));
        // [deviation: tr_dht.002]
        tr_logAddTrace!(bformat!("Saving {} ({} + {}) nodes", n, num4, num6));
//|
//|         tr_variant benc;
        let mut benc: tr_variant = tr_variant::new();
//|         tr_variantInitDict(&benc, 4);
        tr_variantInitDict(&mut benc, 4);
//|         tr_variantDictAddRaw(&benc, TR_KEY_id, std::data(id_), std::size(id_));
        // [deviation: tr_dht.011]
        tr_variantDictAddRaw(Some(&mut benc), TR_KEY_id, &self.id_);
//|         tr_variantDictAddInt(&benc, TR_KEY_id_timestamp, id_timestamp_);
        tr_variantDictAddInt(Some(&mut benc), TR_KEY_id_timestamp, self.id_timestamp_);
//|
//|         if (num4 > 0)
//|         {
        if num4 > 0 {
//|             auto compact = std::array<char, MaxNodes * CompactLen>{};
            // [deviation: tr_dht.030] the compact node string is built with extend_from_slice over the filled entries (no raw output pointer)
            let mut compact: Vec<u8> = Vec::with_capacity(MaxNodes * CompactLen);
//|             char* out = std::data(compact);
// [no-equivalent: the output pointer is replaced by the growing Vec]
//|             for (auto const* in = std::data(sins4), *end = in + num4; in != end; ++in)
//|             {
            for entry in &sins4[..(num4.max(0) as usize).min(MaxNodes)] {
//|                 memcpy(out, &in->sin_addr, CompactAddrLen);
//|                 out += CompactAddrLen;
                compact.extend_from_slice(&entry.sin_addr.s_addr.to_ne_bytes()[..CompactAddrLen]);
//|                 memcpy(out, &in->sin_port, PortLen); // saved in network byte order
//|                 out += PortLen;
                compact.extend_from_slice(&entry.sin_port.to_ne_bytes()[..PortLen]);
//|             }
            }
//|
//|             tr_variantDictAddRaw(&benc, TR_KEY_nodes, std::data(compact), out - std::data(compact));
            tr_variantDictAddRaw(Some(&mut benc), TR_KEY_nodes, &compact[..]);
//|         }
        }
//|
//|         if (num6 > 0)
//|         {
        if num6 > 0 {
//|             auto compact6 = std::array<char, MaxNodes * Compact6Len>{};
            // [deviation: tr_dht.030]
            let mut compact6: Vec<u8> = Vec::with_capacity(MaxNodes * Compact6Len);
//|             char* out6 = std::data(compact6);
// [no-equivalent: the output pointer is replaced by the growing Vec]
//|             for (auto const* in = std::data(sins6), *end = in + num6; in != end; ++in)
//|             {
            for entry in &sins6[..(num6.max(0) as usize).min(MaxNodes)] {
//|                 memcpy(out6, &in->sin6_addr, Compact6AddrLen);
//|                 out6 += Compact6AddrLen;
                compact6.extend_from_slice(&in6_addr_bytes(&entry.sin6_addr)[..Compact6AddrLen]);
//|                 memcpy(out6, &in->sin6_port, PortLen); // saved in network byte order
//|                 out6 += PortLen;
                compact6.extend_from_slice(&entry.sin6_port.to_ne_bytes()[..PortLen]);
//|             }
            }
//|
//|             tr_variantDictAddRaw(&benc, TR_KEY_nodes6, std::data(compact6), out6 - std::data(compact6));
            tr_variantDictAddRaw(Some(&mut benc), TR_KEY_nodes6, &compact6[..]);
//|         }
        }
//|
//|         tr_variant_serde::benc().to_file(benc, state_filename_);
        tr_variant_serde::benc().to_file(&benc, &self.state_filename_);
//|     }
    }
}
//|
//|     void init_state(std::string_view filename)
//|     {
impl tr_dht_impl {
    fn init_state(&mut self, filename: &[u8]) {
//|         // Note that DHT ids need to be distributed uniformly,
//|         // so it should be something truly random
//|         id_ = tr_rand_obj<Id>();
        self.id_ = tr_rand_obj::<tr_dht_impl__Id>();
//|         id_timestamp_ = tr_time();
        self.id_timestamp_ = tr_time();
//|
//|         if (!tr_sys_path_exists(std::data(filename)))
//|         {
        // [deviation: tr_dht.017]
        let mut filename_c = filename.to_vec();
        filename_c.push(0);
        if !tr_sys_path_exists(filename_c.as_ptr() as *const c_char, None) {
//|             return;
            return;
//|         }
        }
//|
//|         auto otop = tr_variant_serde::benc().parse_file(filename);
        let mut otop = tr_variant_serde::benc().parse_file(filename);
//|         if (!otop)
//|         {
        if otop.is_none() {
//|             return;
            return;
//|         }
        }
//|
//|         static auto constexpr CompactLen = tr_socket_address::CompactSockAddrBytes[TR_AF_INET];
//|         static auto constexpr Compact6Len = tr_socket_address::CompactSockAddrBytes[TR_AF_INET6];
        const Compact6Len: usize = tr_socket_address::CompactSockAddrBytes[TR_AF_INET6.0 as usize] as usize;
//|         static auto constexpr IdTtl = time_t{ 30 * 24 * 60 * 60 }; // 30 days
        const IdTtl: i64 = 30 * 24 * 60 * 60; // 30 days
//|
//|         auto& top = *otop;
        let top = otop.as_mut().unwrap();
//|
//|         if (auto t = int64_t{}; tr_variantDictFindInt(&top, TR_KEY_id_timestamp, &t) && t + IdTtl > id_timestamp_)
//|         {
        {
            let mut t: i64 = 0;
            // [deviation: tr_dht.022] checked_add: an overflowing timestamp counts as expired (DHT-UDP-B5)
            if tr_variantDictFindInt(Some(&mut *top), TR_KEY_id_timestamp, Some(&mut t)) && t.checked_add(IdTtl).is_some_and(|e| e > self.id_timestamp_) {
//|             if (auto sv = std::string_view{};
//|                 tr_variantDictFindStrView(&top, TR_KEY_id, &sv) && std::size(sv) == std::size(id_))
//|             {
                {
                    let mut sv: &[u8] = &[];
                    if tr_variantDictFindStrView(Some(&mut *top), TR_KEY_id, Some(&mut sv)) && sv.len() == self.id_.len() {
//|                 id_timestamp_ = t;
                        self.id_timestamp_ = t;
//|                 std::copy(std::begin(sv), std::end(sv), std::begin(id_));
                        self.id_[0..sv.len()].copy_from_slice(sv);
//|             }
                    }
                }
//|         }
            }
        }
//|
//|         size_t raw_len = 0U;
//|         std::byte const* raw = nullptr;
        // [deviation: tr_dht.029] the raw node strings are read as slices (tr_variantGetRaw is a string view)
        let mut raw: &[u8] = &[];
//|         if (tr_variantDictFindRaw(&top, TR_KEY_nodes, &raw, &raw_len) && raw_len % CompactLen == 0)
//|         {
        if tr_variantDictFindStrView(Some(&mut *top), TR_KEY_nodes, Some(&mut raw)) && raw.len() % CompactLen == 0 {
//|             auto* walk = raw;
            let mut walk: &[u8] = raw;
//|             auto const* const end = raw + raw_len;
//|             while (walk < end)
//|             {
            while !walk.is_empty() {
//|                 auto addr = tr_address{};
                let addr: tr_address;
//|                 auto port = tr_port{};
                let port: tr_port;
//|                 std::tie(addr, walk) = tr_address::from_compact_ipv4(walk);
                // raw_len is a multiple of the record length, so whole records remain
                let Some((a, rest)) = tr_address::from_compact_ipv4(walk) else { break };
                (addr, walk) = (a, rest);
//|                 std::tie(port, walk) = tr_port::from_compact(walk);
                let Some((p, rest)) = tr_port::from_compact(walk) else { break };
                (port, walk) = (p, rest);
//|                 bootstrap_queue_.emplace_back(addr, port);
                self.bootstrap_queue_.push_back(tr_socket_address { address_: addr, port_: port });
//|             }
            }
//|         }
        }
//|
//|         if (tr_variantDictFindRaw(&top, TR_KEY_nodes6, &raw, &raw_len) && raw_len % Compact6Len == 0)
//|         {
        // a fresh view: the first one borrows `top` (the views are tied to the variant's borrow)
        let mut raw: &[u8] = &[];
        if tr_variantDictFindStrView(Some(&mut *top), TR_KEY_nodes6, Some(&mut raw)) && raw.len() % Compact6Len == 0 {
//|             auto* walk = raw;
            let mut walk: &[u8] = raw;
//|             auto const* const end = raw + raw_len;
//|             while (walk < end)
//|             {
            while !walk.is_empty() {
//|                 auto addr = tr_address{};
                let addr: tr_address;
//|                 auto port = tr_port{};
                let port: tr_port;
//|                 std::tie(addr, walk) = tr_address::from_compact_ipv6(walk);
                // raw_len is a multiple of the record length, so whole records remain
                let Some((a, rest)) = tr_address::from_compact_ipv6(walk) else { break };
                (addr, walk) = (a, rest);
//|                 std::tie(port, walk) = tr_port::from_compact(walk);
                let Some((p, rest)) = tr_port::from_compact(walk) else { break };
                (port, walk) = (p, rest);
//|                 bootstrap_queue_.emplace_back(addr, port);
                self.bootstrap_queue_.push_back(tr_socket_address { address_: addr, port_: port });
//|             }
            }
//|         }
        }
//|     }
    }
}
//|
//|     ///
// [deviation: tr_dht.033] the port word of a bootstrap line as libstdc++ unsigned extraction reads it: optional sign, then the digit prefix;
// no digits is None; an overflowing port is None (the node is skipped with a warning, UB-tr_dht-002); a minus sign negates modulo 2^16
pub(crate) fn parse_port(w: &[u8]) -> Option<u16> {
    let (neg, digits) = match w.first() {
        Some(b'-') => (true, &w[1..]),
        Some(b'+') => (false, &w[1..]),
        _ => (false, w),
    };
    let n_digits = digits.iter().take_while(|c| c.is_ascii_digit()).count();
    if n_digits == 0 {
        return None;
    }
    let mut v: u32 = 0;
    for c in &digits[..n_digits] {
        v = v * 10 + (*c - b'0') as u32;
        if v > u16::MAX as u32 {
            return None;
        }
    }
    Some(if neg { (v as u16).wrapping_neg() } else { v as u16 })
}
// [deviation: tr_dht.034] the IPv4 compact length, shared by the save and load of dht.dat (upstream declares it twice, locally)
const CompactLen: usize = tr_socket_address::CompactSockAddrBytes[TR_AF_INET.0 as usize] as usize;
//|
//|     static void get_nodes_from_bootstrap_file(std::string_view filename, Nodes& nodes)
//|     {
impl tr_dht_impl {
    fn get_nodes_from_bootstrap_file(filename: &[u8], nodes: &mut tr_dht_impl__Nodes) {
//|         auto in = std::ifstream{ std::string{ filename } };
        // [deviation: tr_dht.018]
        let in_ = std::fs::File::open(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(filename));
//|         if (!in.is_open())
//|         {
        let Ok(in_) = in_ else {
//|             return;
            return;
//|         }
        };
//|
//|         // format is each line has host, a space char, and port number
//|         auto line = std::string{};
//|         while (std::getline(in, line))
//|         {
        // [deviation: tr_dht.019] [deviation: tr_dht.033]
        // BufRead::split(b'\n') gives each line without its delimiter, as getline does
        let reader = std::io::BufReader::new(in_);
        for line in std::io::BufRead::split(reader, b'\n') {
            // [deviation: tr_dht.024] a read error is logged and ends the file instead of reading as EOF (DHT-UDP-B7)
            let line = match line {
                Ok(line) => line,
                Err(err) => {
                    tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't read '{filename}': {error}"), &[("filename", &shim::B(filename)), ("error", &shim::B(&err.to_string().into_bytes()))]));
                    break;
                }
            };
//|             auto line_stream = std::istringstream{ line };
            // [deviation: tr_dht.020]
            // operator>> skips whitespace and stops at the next whitespace; a failed port read leaves hport at 0
            // [deviation: tr_dht.023] \x0B is whitespace too, as in libstdc++ isspace (DHT-UDP-B6)
            let mut words = line.split(|c| c.is_ascii_whitespace() || *c == 0x0B).filter(|w| !w.is_empty());
//|             auto addrstr = std::string{};
            let mut addrstr: Vec<u8> = Vec::new();
//|             auto hport = uint16_t{};
            let mut hport: Option<u16> = None;
            if let Some(w) = words.next() {
                addrstr = w.to_vec();
            }
            if let Some(w) = words.next() {
                hport = parse_port(w);
            }
//|             line_stream >> addrstr >> hport;
//|
//|             if (line_stream.bad() || std::empty(addrstr))
//|             {
            // [upstream-bug: UB-tr_dht-002]
            if addrstr.is_empty() {
//|                 tr_logAddWarn(
//|                     fmt::format(
//|                         fmt::runtime(_("Couldn't parse '{filename}' line: '{line}'")),
//|                         fmt::arg("filename", filename),
//|                         fmt::arg("line", line)));
                // [deviation: tr_dht.003]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't parse '{filename}' line: '{line}'"), &[("filename", &shim::B(filename)), ("line", &shim::B(&line))]));
//|             }
            }
//|             else
//|             {
            else if let Some(hport) = hport {
//|                 get_nodes_from_name(addrstr.c_str(), tr_port::from_host(hport), nodes);
                // SAFETY: addrstr is a live buffer; the guard lives for the call
                Self::get_nodes_from_name(shim::c_str(&addrstr).as_ptr(), tr_port::from_host(hport), nodes);
//|             }
            } else {
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't parse '{filename}' port in line: '{line}'"), &[("filename", &shim::B(filename)), ("line", &shim::B(&line))]));
            }
//|         }
        }
//|     }
    }
}
//|
//|     static void get_nodes_from_name(char const* name, tr_port port_in, Nodes& nodes)
//|     {
impl tr_dht_impl {
    fn get_nodes_from_name(name: *const c_char, port_in: tr_port, nodes: &mut tr_dht_impl__Nodes) {
        // SAFETY: callers pass a NUL-terminated host name (a C string literal, or shim::c_str of a live buffer) that outlives this call
        let name = unsafe { std::ffi::CStr::from_ptr(name) }.to_bytes();
//|         auto hints = addrinfo{};
//|         hints.ai_socktype = SOCK_DGRAM;
//|         hints.ai_family = AF_UNSPEC;
//|         hints.ai_protocol = 0;
//|         hints.ai_flags = 0;
        // [no-equivalent: the hints struct: RW-31f S4d passes its fields to sys_getaddrinfo_bytes, which owns the addrinfo list]
        let (ai_socktype, ai_family, ai_protocol, ai_flags) = (libc::SOCK_DGRAM, libc::AF_UNSPEC, 0, 0);
//|
//|         auto const port_str = fmt::format("{:d}", port_in.host());
        // [deviation: tr_dht.004]
        let port_str = bformat!("{}", port_in.host());
//|         addrinfo* info = nullptr;
//|         if (int const rc = getaddrinfo(name, port_str.c_str(), &hints, &info); rc != 0)
//|         {
        // Miri seam (D-10608): Miri cannot call getaddrinfo (a foreign function). Under Miri a numeric host gives its one
        // address (tr_address::from_string, std-based) and any other name succeeds with no address, so a test that reaches
        // this function (tr_dht_impl::create: "dht.transmissionbt.com", the dht.bootstrap file) runs without FFI.
        // [deviation: tr_dht.036]
        #[cfg(miri)]
        let found: Result<Vec<Option<libc::sockaddr_storage>>, i32> = {
            let _ = (&port_str, ai_family, ai_socktype, ai_protocol, ai_flags);
            Ok(tr_address::from_string(name).map(|a| Some(tr_socket_address::to_sockaddr(&a, port_in).0)).into_iter().collect())
        };
        // [deviation: tr_dht.035]
        #[cfg(not(miri))]
        let found = crate::sys_net::sys_getaddrinfo_bytes(name, &port_str, ai_family, ai_socktype, ai_protocol, ai_flags);
        let info = match found {
            Ok(info) => info,
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't look up '{address}:{port}': {error} ({error_code})")),
//|                     fmt::arg("address", name),
//|                     fmt::arg("port", port_in.host()),
//|                     fmt::arg("error", gai_strerror(rc)),
//|                     fmt::arg("error_code", rc)));
            Err(rc) => {
                // [deviation: tr_dht.005]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't look up '{address}:{port}': {error} ({error_code})"), &[("address", &shim::B(name)), ("port", &shim::B(&port_in.host().to_string().into_bytes())), ("error", &shim::B(&crate::sys_net::sys_gai_strerror(rc))), ("error_code", &shim::B(&rc.to_string().into_bytes()))]));
//|             return;
                return;
//|         }
            }
        };
//|
//|         for (auto* infop = info; infop != nullptr; infop = infop->ai_next)
//|         {
        for infop in &info {
//|             if (auto addrport = tr_socket_address::from_sockaddr(infop->ai_addr); addrport)
//|             {
            // [deviation: net.024] from_storage of the copied infop->ai_addr
            if let Some(addrport) = infop.as_ref().and_then(tr_socket_address::from_storage) {
//|                 nodes.emplace_back(*addrport);
                nodes.push_back(addrport);
//|             }
            }
//|         }
        }
//|
//|         freeaddrinfo(info);
        // [no-equivalent: freeaddrinfo: sys_getaddrinfo_bytes has freed the list; info holds copies of its addresses]
//|     }
    }
}
// [no-equivalent: RW-31f S4d tests (design 3.5) of get_nodes_from_name; under Miri they run through the D-10608 seam]
#[cfg(test)]
mod rw31f_s4d_dht_tests {
    use super::*;

    #[test]
    fn rw31f_s4d_get_nodes_from_name_numeric_host() {
        let mut nodes = tr_dht_impl__Nodes::new();
        nodes.push_back(tr_socket_address::new__2(&tr_address::from_v4_octets([10, 0, 0, 1]), tr_port::from_host(1)));
        tr_dht_impl::get_nodes_from_name(c"127.0.0.1".as_ptr(), tr_port::from_host(6881), &mut nodes);
        // appended after what the queue held (emplace_back)
        assert_eq!(b"10.0.0.1:1".to_vec(), nodes[0].display_name__2());
        #[cfg(not(miri))]
        {
            assert!(nodes.len() > 1);
            assert!(nodes.iter().skip(1).all(|n| n.display_name__2() == b"127.0.0.1:6881"));
        }
        #[cfg(miri)]
        {
            assert_eq!(2, nodes.len());
            assert_eq!(b"127.0.0.1:6881".to_vec(), nodes[1].display_name__2());
            // the seam: a name that is not a numeric host finds no node under Miri
            tr_dht_impl::get_nodes_from_name(c"dht.transmissionbt.com".as_ptr(), tr_port::from_host(6881), &mut nodes);
            assert_eq!(2, nodes.len());
        }
    }

    #[cfg(not(miri))]
    #[test]
    fn rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns() {
        let _lock = crate::shim::gtest::global_state_lock();
        tr_logSetLevel(TR_LOG_WARN);
        tr_logSetQueueEnabled(true);
        let _ = tr_logGetQueue_vec();
        let mut nodes = tr_dht_impl__Nodes::new();
        tr_dht_impl::get_nodes_from_name(c"rw31f-s4d-dht.invalid".as_ptr(), tr_port::from_host(6881), &mut nodes);
        let queue = tr_logGetQueue_vec();
        tr_logSetQueueEnabled(false);
        assert!(nodes.is_empty());
        let rc = crate::sys_net::sys_getaddrinfo_bytes(b"rw31f-s4d-dht.invalid", b"6881", libc::AF_UNSPEC, libc::SOCK_DGRAM, 0, 0).unwrap_err();
        let mut want = b"Couldn't look up 'rw31f-s4d-dht.invalid:6881': ".to_vec();
        want.extend_from_slice(&crate::sys_net::sys_gai_strerror(rc));
        want.extend_from_slice(format!(" ({rc})").as_bytes());
        assert!(queue.iter().any(|m| m.message == want), "{:?}", queue.iter().map(|m| String::from_utf8_lossy(&m.message).into_owned()).collect::<Vec<_>>());
    }
}
//|
//|     ///
//|
//|     tr_port const peer_port_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|     tr_socket_t const udp4_socket_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|     tr_socket_t const udp6_socket_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|
//|     Mediator& mediator_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|     std::string const state_filename_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|     std::unique_ptr<libtransmission::Timer> const announce_timer_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|     std::unique_ptr<libtransmission::Timer> const bootstrap_timer_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|     std::unique_ptr<libtransmission::Timer> const periodic_timer_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|
//|     Id id_ = {};
// [no-equivalent: field; see struct tr_dht_impl below]
//|     int64_t id_timestamp_ = {};
// [no-equivalent: field; see struct tr_dht_impl below]
//|
//|     Nodes bootstrap_queue_;
// [no-equivalent: field; see struct tr_dht_impl below]
//|     size_t n_bootstrapped_ = 0;
// [no-equivalent: field; see struct tr_dht_impl below]
//|
//|     struct AnnounceInfo
//|     {
//|         time_t ipv4_announce_after = 0;
// [no-equivalent: field; see struct tr_dht_impl__AnnounceInfo below]
//|         time_t ipv6_announce_after = 0;
// [no-equivalent: field; see struct tr_dht_impl__AnnounceInfo below]
//|     };
#[derive(Clone, Copy, Debug)]
pub struct tr_dht_impl__AnnounceInfo {
    ipv4_announce_after: i64,
    ipv6_announce_after: i64,
}
impl tr_dht_impl__AnnounceInfo {
    pub fn new() -> Self {
        Self { ipv4_announce_after: 0, ipv6_announce_after: 0 }
    }
}
impl Default for tr_dht_impl__AnnounceInfo {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     std::map<tr_torrent_id_t, AnnounceInfo> announce_times_;
// [no-equivalent: field; see struct tr_dht_impl below]
//| };
// [gap: drop order; fields are declared in reverse C++ member order so Rust drops them in C++ destruction order]
pub struct tr_dht_impl {
    // INVARIANT: the Box::into_raw root of this object; freed only by tr_dht_handle::drop, after which the timers (owned fields) are gone.
    self_: *mut tr_dht_impl,
    announce_times_: std::collections::BTreeMap<tr_torrent_id_t, tr_dht_impl__AnnounceInfo>,
    n_bootstrapped_: usize,
    bootstrap_queue_: tr_dht_impl__Nodes,
    id_timestamp_: i64,
    id_: tr_dht_impl__Id,
    periodic_timer_: Option<Box<dyn Timer>>,
    bootstrap_timer_: Option<Box<dyn Timer>>,
    announce_timer_: Option<Box<dyn Timer>>,
    state_filename_: Vec<u8>,
    // INVARIANT: Box::into_raw of the owned mediator; freed once in Drop, after the last use.
    mediator_: *mut dyn tr_dht__Mediator__virtual,
    udp6_socket_: tr_socket_t,
    udp4_socket_: tr_socket_t,
    peer_port_: tr_port,
}
// [deviation: tr_dht.025] BUG-43a (DHT-UDP-B2): the owner-side handle holds only the raw root pointer
pub struct tr_dht_handle {
    root: *mut tr_dht_impl,
}
impl Drop for tr_dht_handle {
    fn drop(&mut self) {
        // SAFETY: root came from Box::into_raw in tr_dht_impl::new_raw and is reclaimed exactly once, here.
        unsafe { drop(Box::from_raw(self.root)) }
    }
}
impl tr_dht_handle {
    fn root(&mut self) -> &mut tr_dht_impl {
        // SAFETY: root is live until this handle is dropped; the borrow lasts for one owner call; libdht callbacks run during it (handle_message -> periodic) receive a pointer derived from this borrow (BUG-96), and timer closures use the raw root pointer and never run during it.
        unsafe { &mut *self.root }
    }
}
impl tr_dht for tr_dht_handle {
    fn maybe_add_node(&mut self, addr: &tr_address, port: tr_port) {
        self.root().maybe_add_node(addr, port)
    }
    fn handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) {
        self.root().handle_message(msg, from, fromlen)
    }
}
impl tr_dht for tr_dht_impl {
    fn maybe_add_node(&mut self, addr: &tr_address, port: tr_port) {
        tr_dht_impl::maybe_add_node(self, addr, port)
    }
    fn handle_message(&mut self, msg: &[u8], from: &libc::sockaddr_storage, fromlen: libc::socklen_t) {
        tr_dht_impl::handle_message(self, msg, from, fromlen)
    }
}
//|
//| [[nodiscard]] std::unique_ptr<tr_dht> tr_dht::create(
//|     Mediator& mediator,
//|     tr_port peer_port,
//|     tr_socket_t udp4_socket,
//|     tr_socket_t udp6_socket)
//| {
impl dyn tr_dht {
    // [deviation: tr_dht.028] BUG-43a (DHT-UDP-B3): the mediator is moved into the object
    pub fn create(mediator: Box<dyn tr_dht__Mediator__virtual>, peer_port: tr_port, udp4_socket: tr_socket_t, udp6_socket: tr_socket_t) -> Option<Box<dyn tr_dht>> {
//|     return std::make_unique<tr_dht_impl>(mediator, peer_port, udp4_socket, udp6_socket);
        return Some(Box::new(tr_dht_handle { root: tr_dht_impl::new_raw(mediator, peer_port, udp4_socket, udp6_socket) }) as Box<dyn tr_dht>);
//| }
    }
}
