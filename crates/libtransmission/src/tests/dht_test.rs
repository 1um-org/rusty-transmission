use crate::*;
use crate::peer_mgr::tr_pex;
//@ upstream: tests/libtransmission/dht-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cassert>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t, std::byte
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // time(), time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <fstream>
// [no-equivalent: #include of C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> // std::back_inserter
// [no-equivalent: #include of C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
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
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <netdb.h> // addrinfo, freeaddrinfo
use libc;
use std::ffi::{c_void};
//| #include <sys/socket.h> // AF_INET, AF_INET6, AF_UN...
// [no-equivalent: #include of a system header; its names come from the libc crate]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <dht/dht.h> // dht_callback_t
use tr_dht_sys::*;
//|
//| #include <event2/event.h>
use crate::ev_loop::evcompat::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/crypto-utils.h> // tr_rand_obj
use crate::crypto_utils::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/log.h>
use crate::log::*;
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/session-thread.h> // for tr_evthread_init();
use crate::session_thread::*;
//| #include <libtransmission/timer.h>
use crate::timer::*;
//| #include <libtransmission/timer-ev.h>
use crate::timer_ev::*;
//| #include <libtransmission/tr-dht.h>
use crate::tr_dht::*;
//| #include <libtransmission/tr-macros.h>
use crate::tr_macros::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
use crate::shim::gtest::*;
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #undef gai_strerror
//| #define gai_strerror gai_strerrorA
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| bool waitFor(struct event_base* event_base, std::chrono::milliseconds msec)
//| {
fn waitFor(event_base: *mut event_base, msec: milliseconds) -> bool {
//|     return libtransmission::test::waitFor(event_base, []() { return false; }, msec);
return waitFor__3(event_base, &mut || false, msec);
//| }
}
//|
//| auto constexpr IdLength = size_t{ 20U };
const IdLength: usize = 20usize;
//| auto constexpr MockTimerInterval = 40ms;
const MockTimerInterval: milliseconds = milliseconds(40);
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| class DhtTest : public SandboxedTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     // Helper for creating a mock dht.dat state file
//|     struct MockStateFile
//|     {
//|         // Fake data to be written to the test state file
//|
//|         std::array<char, IdLength> const id_ = tr_rand_obj<std::array<char, IdLength>>();
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|         int64_t id_timestamp_ = std::time(nullptr);
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|
//|         std::vector<tr_socket_address> ipv4_nodes_ = { { *tr_address::from_string("10.10.10.1"), tr_port::from_host(128) },
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|                                                        { *tr_address::from_string("10.10.10.2"), tr_port::from_host(129) },
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|                                                        { *tr_address::from_string("10.10.10.3"), tr_port::from_host(130) },
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|                                                        { *tr_address::from_string("10.10.10.4"), tr_port::from_host(131) },
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|                                                        { *tr_address::from_string("10.10.10.5"), tr_port::from_host(132) } };
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|
//|         std::vector<tr_socket_address> ipv6_nodes_ = {
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|             { *tr_address::from_string("1002:1035:4527:3546:7854:1237:3247:3217"), tr_port::from_host(6881) },
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|             { *tr_address::from_string("1002:1035:4527:3546:7854:1237:3247:3218"), tr_port::from_host(6882) },
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|             { *tr_address::from_string("1002:1035:4527:3546:7854:1237:3247:3219"), tr_port::from_host(6883) },
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|             { *tr_address::from_string("1002:1035:4527:3546:7854:1237:3247:3220"), tr_port::from_host(6884) },
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|             { *tr_address::from_string("1002:1035:4527:3546:7854:1237:3247:3221"), tr_port::from_host(6885) }
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|         };
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
// [no-equivalent: field; see struct DhtTest__MockStateFile below]
//|
//|         [[nodiscard]] auto nodesString() const
//|         {
impl DhtTest__MockStateFile {
    pub fn nodesString(&self) -> Vec<u8> {
//|             auto str = std::string{};
let mut str = Vec::<u8>::new();
//|             for (auto const& socket_address : ipv4_nodes_)
//|             {
for socket_address in self.ipv4_nodes_.iter() {
//|                 str += socket_address.display_name();
str.extend(socket_address.display_name__2());
//|                 str += ',';
str.push(b',');
//|             }
}
//|             for (auto const& socket_address : ipv6_nodes_)
//|             {
for socket_address in self.ipv6_nodes_.iter() {
//|                 str += socket_address.display_name();
str.extend(socket_address.display_name__2());
//|                 str += ',';
str.push(b',');
//|             }
}
//|             return str;
return str;
//|         }
    }
}
//|
//|         [[nodiscard]] static auto filename(std::string_view dirname)
//|         {
impl DhtTest__MockStateFile {
    pub fn filename(dirname: &[u8]) -> Vec<u8> {
//|             return std::string{ dirname } + "/dht.dat";
return [dirname.to_vec(), b"/dht.dat".to_vec()].concat();
//|         }
    }
}
//|
//|         void save(std::string_view path) const
//|         {
impl DhtTest__MockStateFile {
    pub fn save(&self, path: &[u8]) {
//|             auto const dat_file = MockStateFile::filename(path);
let dat_file = DhtTest__MockStateFile::filename(path);
//|
//|             auto map = tr_variant::Map{ 3U };
let mut map = tr_variant__Map::new__2(3usize);
//|             map.try_emplace(TR_KEY_id, tr_variant::make_raw(id_));
map.try_emplace(TR_KEY_id, tr_variant::make_raw__2(&self.id_));
//|             map.try_emplace(TR_KEY_id_timestamp, id_timestamp_);
map.try_emplace(TR_KEY_id_timestamp, self.id_timestamp_);
//|             auto compact = std::vector<std::byte>{};
let mut compact = Vec::<u8>::new();
//|             for (auto const& socket_address : ipv4_nodes_)
//|             {
for socket_address in self.ipv4_nodes_.iter() {
//|                 socket_address.to_compact(std::back_inserter(compact));
socket_address.to_compact__2(&mut compact);
//|             }
}
//|             map.try_emplace(TR_KEY_nodes, tr_variant::make_raw(compact));
map.try_emplace(TR_KEY_nodes, tr_variant::make_raw__2(&compact));
//|             compact.clear();
compact.clear();
//|             for (auto const& socket_address : ipv6_nodes_)
//|             {
for socket_address in self.ipv6_nodes_.iter() {
//|                 socket_address.to_compact(std::back_inserter(compact));
socket_address.to_compact__2(&mut compact);
//|             }
}
//|             map.try_emplace(TR_KEY_nodes6, tr_variant::make_raw(compact));
map.try_emplace(TR_KEY_nodes6, tr_variant::make_raw__2(&compact));
//|             tr_variant_serde::benc().to_file(tr_variant{ std::move(map) }, dat_file);
tr_variant_serde::benc().to_file(&tr_variant::new__2(map), &dat_file);
//|         }
    }
}
//|     };
#[repr(C)]
#[derive(Clone)]
pub struct DhtTest__MockStateFile {
    pub id_: [u8; IdLength],
    pub id_timestamp_: i64,
    pub ipv4_nodes_: Vec<tr_socket_address>,
    pub ipv6_nodes_: Vec<tr_socket_address>,
}
impl DhtTest__MockStateFile {
    pub fn new() -> Self {
        let mut this = Self {
            id_: tr_rand_obj::<[u8; IdLength]>(),
            id_timestamp_: shim::time_now(),
            ipv4_nodes_: vec![
                tr_socket_address::new__2(&tr_address::from_string(b"10.10.10.1").unwrap(), tr_port::from_host(128)),
                tr_socket_address::new__2(&tr_address::from_string(b"10.10.10.2").unwrap(), tr_port::from_host(129)),
                tr_socket_address::new__2(&tr_address::from_string(b"10.10.10.3").unwrap(), tr_port::from_host(130)),
                tr_socket_address::new__2(&tr_address::from_string(b"10.10.10.4").unwrap(), tr_port::from_host(131)),
                tr_socket_address::new__2(&tr_address::from_string(b"10.10.10.5").unwrap(), tr_port::from_host(132)),
            ],
            ipv6_nodes_: vec![
                tr_socket_address::new__2(&tr_address::from_string(b"1002:1035:4527:3546:7854:1237:3247:3217").unwrap(), tr_port::from_host(6881)),
                tr_socket_address::new__2(&tr_address::from_string(b"1002:1035:4527:3546:7854:1237:3247:3218").unwrap(), tr_port::from_host(6882)),
                tr_socket_address::new__2(&tr_address::from_string(b"1002:1035:4527:3546:7854:1237:3247:3219").unwrap(), tr_port::from_host(6883)),
                tr_socket_address::new__2(&tr_address::from_string(b"1002:1035:4527:3546:7854:1237:3247:3220").unwrap(), tr_port::from_host(6884)),
                tr_socket_address::new__2(&tr_address::from_string(b"1002:1035:4527:3546:7854:1237:3247:3221").unwrap(), tr_port::from_host(6885)),
            ],
        };
        this
    }
}
impl Default for DhtTest__MockStateFile {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     // A fake libdht for the tests to call
//|     class MockDht final : public tr_dht::API
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         int get_nodes(struct sockaddr_in* /*sin*/, int* /*max*/, struct sockaddr_in6* /*sin6*/, int* /*max6*/) override
//|         {
impl DhtTest__MockDht {
    pub fn get_nodes(&mut self, sin: &mut [tr_dht_sys::sockaddr_in], max: &mut i32, sin6: &mut [tr_dht_sys::sockaddr_in6], max6: &mut i32) -> i32 {
//|             return 0;
return 0;
//|         }
    }
}
//|
//|         int nodes(int /*af*/, int* good, int* dubious, int* cached, int* incoming) override
//|         {
impl DhtTest__MockDht {
    pub fn nodes(&mut self, af: i32) -> tr_dht__NodeCounts {
//|             if (good != nullptr)
//|             {
// [no-equivalent: the out-pointers and their null checks are replaced by the returned counts struct]
//|                 *good = good_;
//|             }
//|
//|             if (dubious != nullptr)
//|             {
// [no-equivalent: the out-pointers and their null checks are replaced by the returned counts struct]
//|                 *dubious = dubious_;
//|             }
//|
//|             if (cached != nullptr)
//|             {
// [no-equivalent: the out-pointers and their null checks are replaced by the returned counts struct]
//|                 *cached = cached_;
//|             }
//|
//|             if (incoming != nullptr)
//|             {
// [no-equivalent: the out-pointers and their null checks are replaced by the returned counts struct]
//|                 *incoming = incoming_;
//|             }
//|
//|             return 0;
// [deviation: dht_test.014] returns the four counts instead of 0 (see tr_dht__API::nodes)
tr_dht__NodeCounts { good: self.good_, dubious: self.dubious_, cached: self.cached_, incoming: self.incoming_ }
//|         }
    }
}
//|
//|         int periodic(
//|             void const* /*buf*/,
//|             size_t /*buflen*/,
//|             sockaddr const /*from*/*,
//|             int /*fromlen*/,
//|             time_t* /*tosleep*/,
//|             dht_callback_t /*callback*/,
//|             void* /*closure*/) override
//|         {
impl DhtTest__MockDht {
    pub fn periodic(&mut self, buf: *const c_void, buflen: usize, from: *const tr_dht_sys::sockaddr, fromlen: i32, tosleep: *mut i64, callback: dht_callback_t, closure: *mut c_void) -> i32 {
//|             ++n_periodic_calls_;
self.n_periodic_calls_ = self.n_periodic_calls_.wrapping_add(1);
//|             return 0;
return 0;
//|         }
    }
}
//|
//|         int ping_node(struct sockaddr const* sa, int /*salen*/) override
//|         {
impl DhtTest__MockDht {
    pub fn ping_node(&mut self, sa: tr_dht__PingAddr, salen: i32) -> i32 {
//|             auto addrport = tr_socket_address::from_sockaddr(sa);
// [deviation: dht_test.002]
// SAFETY: the family stored in the referent matches the variant (checked here), so from_sockaddr reads only the live sockaddr_in or sockaddr_in6 sa refers to.
let addrport = if sa.family_matches() { unsafe { tr_socket_address::from_sockaddr(sa.as_raw().0 as *const libc::sockaddr) } } else { None };
//|             assert(addrport);
debug_assert!(addrport.is_some());
//|             pinged_.push_back(Pinged{ *addrport, tr_time() });
self.pinged_.push(DhtTest__MockDht__Pinged { addrport: addrport.unwrap(), timestamp: tr_time() });
//|             return 0;
return 0;
//|         }
    }
}
//|
//|         int search(unsigned char const* id, int port, int af, dht_callback_t /*callback*/, void* /*closure*/) override
//|         {
impl DhtTest__MockDht {
    pub fn search(&mut self, id: *const u8, port: i32, af: i32, _callback: dht_callback_t, _closure: *mut c_void) -> i32 {
//|             auto info_hash = tr_sha1_digest_t{};
let mut info_hash = tr_sha1_digest_t::default();
//|             std::copy_n(reinterpret_cast<std::byte const*>(id), std::size(info_hash), std::data(info_hash));
// [deviation: dht_test.003]
// SAFETY: id points to a 20-byte SHA-1 digest, as the DHT library passes it.
let src = unsafe { shim::slice_from_raw_parts(id, info_hash.len()) };
info_hash.copy_from_slice(src);
//|             searched_.push_back(Searched{ info_hash, tr_port::from_host(port), af });
self.searched_.push(DhtTest__MockDht__Searched { info_hash, port: tr_port::from_host(port as u16), af });
//|             return 0;
return 0;
//|         }
    }
}
//|
//|         int init(int dht_socket, int dht_socket6, unsigned char const* id, unsigned char const* /*v*/) override
//|         {
impl DhtTest__MockDht {
    pub fn init(&mut self, dht_socket: i32, dht_socket6: i32, id: &[u8; 20], _v: Option<&[u8; 4]>) -> i32 {
//|             inited_ = true;
self.inited_ = true;
//|             dht_socket_ = dht_socket;
self.dht_socket_ = dht_socket;
//|             dht_socket6_ = dht_socket6;
self.dht_socket6_ = dht_socket6;
//|             std::copy_n(id, std::size(id_), std::begin(id_));
self.id_.copy_from_slice(id);
//|             return 0;
return 0;
//|         }
    }
}
//|
//|         int uninit() override
//|         {
impl DhtTest__MockDht {
    pub fn uninit(&mut self) -> i32 {
//|             inited_ = false;
self.inited_ = false;
//|             return 0;
return 0;
//|         }
    }
}
//|
//|         constexpr void setHealthySwarm()
//|         {
impl DhtTest__MockDht {
    pub fn setHealthySwarm(&mut self) {
//|             good_ = 50;
self.good_ = 50;
//|             incoming_ = 10;
self.incoming_ = 10;
//|         }
    }
}
//|
//|         constexpr void setFirewalledSwarm()
//|         {
impl DhtTest__MockDht {
    pub fn setFirewalledSwarm(&mut self) {
//|             good_ = 50;
self.good_ = 50;
//|             incoming_ = 0;
self.incoming_ = 0;
//|         }
    }
}
//|
//|         constexpr void setPoorSwarm()
//|         {
impl DhtTest__MockDht {
    pub fn setPoorSwarm(&mut self) {
//|             good_ = 10;
self.good_ = 10;
//|             incoming_ = 1;
self.incoming_ = 1;
//|         }
    }
}
//|
//|         struct Searched
//|         {
//|             tr_sha1_digest_t info_hash;
// [no-equivalent: field; see struct DhtTest__MockDht__Searched below]
//|             tr_port port;
// [no-equivalent: field; see struct DhtTest__MockDht__Searched below]
//|             int af;
// [no-equivalent: field; see struct DhtTest__MockDht__Searched below]
//|         };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DhtTest__MockDht__Searched {
    pub info_hash: tr_sha1_digest_t,
    pub port: tr_port,
    pub af: i32,
}
//|
//|         struct Pinged
//|         {
//|             tr_socket_address addrport;
// [no-equivalent: field; see struct DhtTest__MockDht__Pinged below]
//|             time_t timestamp;
// [no-equivalent: field; see struct DhtTest__MockDht__Pinged below]
//|         };
#[repr(C)]
#[derive(Clone)]
pub struct DhtTest__MockDht__Pinged {
    pub addrport: tr_socket_address,
    pub timestamp: i64,
}
//|
//|         int good_ = 0;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         int dubious_ = 0;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         int cached_ = 0;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         int incoming_ = 0;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         size_t n_periodic_calls_ = 0;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         bool inited_ = false;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         std::vector<Pinged> pinged_;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         std::vector<Searched> searched_;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         std::array<char, IdLength> id_ = {};
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         int64_t id_timestamp_ = {};
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         tr_socket_t dht_socket_ = TR_BAD_SOCKET;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|         tr_socket_t dht_socket6_ = TR_BAD_SOCKET;
// [no-equivalent: field; see struct DhtTest__MockDht below]
//|     };
#[repr(C)]
#[derive(Clone)]
pub struct DhtTest__MockDht {
    pub good_: i32,
    pub dubious_: i32,
    pub cached_: i32,
    pub incoming_: i32,
    pub n_periodic_calls_: usize,
    pub inited_: bool,
    pub pinged_: Vec<DhtTest__MockDht__Pinged>,
    pub searched_: Vec<DhtTest__MockDht__Searched>,
    pub id_: [u8; IdLength],
    pub id_timestamp_: i64,
    pub dht_socket_: tr_socket_t,
    pub dht_socket6_: tr_socket_t,
}
impl DhtTest__MockDht {
    pub fn new() -> Self {
        let mut this = Self {
            good_: 0,
            dubious_: 0,
            cached_: 0,
            incoming_: 0,
            n_periodic_calls_: 0,
            inited_: false,
            pinged_: Vec::new(),
            searched_: Vec::new(),
            id_: [0u8; IdLength],
            id_timestamp_: 0,
            dht_socket_: TR_BAD_SOCKET,
            dht_socket6_: TR_BAD_SOCKET,
        };
        this
    }
}
pub struct DhtTest__SharedDht(pub std::rc::Rc<std::cell::RefCell<DhtTest__MockDht>>);
impl Default for DhtTest__MockDht {
    fn default() -> Self {
        Self::new()
    }
}
// [deviation: dht_test.013] BUG-43a (DHT-UDP-B3): the mediator is owned by the DHT object, so the mock state is shared through this handle
impl tr_dht__API for DhtTest__SharedDht {
    // [deviation: dht_test.001] [deviation: tr_dht.026] periodic, search, init and uninit carry a safety contract (BUG-43b); get_nodes, nodes and ping_node take references and are safe
    fn get_nodes(&mut self, sin: &mut [tr_dht_sys::sockaddr_in], max: &mut i32, sin6: &mut [tr_dht_sys::sockaddr_in6], max6: &mut i32) -> i32 {
        DhtTest__MockDht::get_nodes(&mut *self.0.borrow_mut(), sin, max, sin6, max6)
    }
    fn nodes(&mut self, af: i32) -> tr_dht__NodeCounts {
        DhtTest__MockDht::nodes(&mut *self.0.borrow_mut(), af)
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; the mock only forwards the pointers unchanged
    unsafe fn periodic(&mut self, buf: *const c_void, buflen: usize, from: *const tr_dht_sys::sockaddr, fromlen: i32, tosleep: *mut i64, callback: dht_callback_t, closure: *mut c_void) -> i32 {
        DhtTest__MockDht::periodic(&mut *self.0.borrow_mut(), buf, buflen, from, fromlen, tosleep, callback, closure)
    }
    fn ping_node(&mut self, sa: tr_dht__PingAddr) -> i32 {
        DhtTest__MockDht::ping_node(&mut *self.0.borrow_mut(), sa, sa.as_raw().1)
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; the mock only forwards the pointers unchanged
    unsafe fn search(&mut self, id: *const u8, port: i32, af: i32, callback: dht_callback_t, closure: *mut c_void) -> i32 {
        DhtTest__MockDht::search(&mut *self.0.borrow_mut(), id, port, af, callback, closure)
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; the mock touches no library state
    unsafe fn init(&mut self, s: i32, s6: i32, id: &[u8; 20], v: Option<&[u8; 4]>) -> i32 {
        DhtTest__MockDht::init(&mut *self.0.borrow_mut(), s, s6, id, v)
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; the mock touches no library state
    unsafe fn uninit(&mut self) -> i32 {
        DhtTest__MockDht::uninit(&mut *self.0.borrow_mut())
    }
}
//|
//|     // Creates real timers, but with shortened intervals so that tests can run faster
//|     class MockTimer final : public libtransmission::Timer
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit MockTimer(std::unique_ptr<Timer> real_timer)
//|             : real_timer_{ std::move(real_timer) }
//|         {
impl DhtTest__MockTimer {
    pub fn new(real_timer: Option<Box<dyn Timer>>) -> Self {
        let mut this = Self { real_timer_: real_timer };
//|         }
        this
    }
}
//|
//|         void stop() override
//|         {
impl DhtTest__MockTimer {
    pub fn stop(&mut self) {
//|             real_timer_->stop();
self.real_timer_.as_mut().unwrap().stop();
//|         }
    }
}
//|
//|         void set_callback(std::function<void()> callback) override
//|         {
impl DhtTest__MockTimer {
    pub fn set_callback(&mut self, callback: Box<dyn FnMut() + Send>) {
//|             real_timer_->set_callback(std::move(callback));
self.real_timer_.as_mut().unwrap().set_callback(callback);
//|         }
    }
}
//|
//|         void set_repeating(bool repeating = true) override
//|         {
impl DhtTest__MockTimer {
    pub fn set_repeating(&mut self, repeating: bool) {
//|             real_timer_->set_repeating(repeating);
self.real_timer_.as_mut().unwrap().set_repeating(repeating);
//|         }
    }
}
//|
//|         void set_interval(std::chrono::milliseconds /*interval*/) override
//|         {
impl DhtTest__MockTimer {
    pub fn set_interval(&mut self, _interval: milliseconds) {
//|             real_timer_->set_interval(MockTimerInterval);
self.real_timer_.as_mut().unwrap().set_interval(MockTimerInterval);
//|         }
    }
}
//|
//|         void start() override
//|         {
impl DhtTest__MockTimer {
    pub fn start(&mut self) {
//|             real_timer_->start();
self.real_timer_.as_mut().unwrap().start();
//|         }
    }
}
//|
//|         [[nodiscard]] std::chrono::milliseconds interval() const noexcept override
//|         {
impl DhtTest__MockTimer {
    pub fn interval(&self) -> milliseconds {
//|             return real_timer_->interval();
return self.real_timer_.as_ref().unwrap().interval();
//|         }
    }
}
//|
//|         [[nodiscard]] bool is_repeating() const noexcept override
//|         {
impl DhtTest__MockTimer {
    pub fn is_repeating(&self) -> bool {
//|             return real_timer_->is_repeating();
return self.real_timer_.as_ref().unwrap().is_repeating();
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         std::unique_ptr<Timer> const real_timer_;
// [no-equivalent: field; see struct DhtTest__MockTimer below]
//|     };
#[repr(C)]
pub struct DhtTest__MockTimer {
    pub real_timer_: Option<Box<dyn Timer>>,
}
impl Timer for DhtTest__MockTimer {
    fn stop(&mut self) {
        DhtTest__MockTimer::stop(self)
    }
    fn set_callback(&mut self, callback: Box<dyn FnMut() + Send>) {
        DhtTest__MockTimer::set_callback(self, callback)
    }
    fn set_repeating(&mut self, repeating: bool) {
        DhtTest__MockTimer::set_repeating(self, repeating)
    }
    fn set_interval(&mut self, interval: milliseconds) {
        DhtTest__MockTimer::set_interval(self, interval)
    }
    fn start(&mut self) {
        DhtTest__MockTimer::start(self)
    }
    fn interval(&self) -> milliseconds {
        DhtTest__MockTimer::interval(self)
    }
    fn is_repeating(&self) -> bool {
        DhtTest__MockTimer::is_repeating(self)
    }
}
//|
//|     // Creates MockTimers
//|     class MockTimerMaker final : public libtransmission::TimerMaker
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit MockTimerMaker(struct event_base* evb)
//|             : real_timer_maker_{ evb }
//|         {
impl DhtTest__MockTimerMaker {
    pub fn new(evb: *mut event_base) -> Self {
        let mut this = Self { real_timer_maker_: EvTimerMaker::new(evb) };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] std::unique_ptr<Timer> create() override
//|         {
impl DhtTest__MockTimerMaker {
    pub fn create(&self) -> Option<Box<dyn Timer>> {
//|             return std::make_unique<MockTimer>(real_timer_maker_.create());
return Some(Box::new(DhtTest__MockTimer::new(self.real_timer_maker_.create())));
//|         }
    }
}
//|
//|         EvTimerMaker real_timer_maker_;
// [no-equivalent: field; see struct DhtTest__MockTimerMaker below]
//|     };
#[repr(C)]
pub struct DhtTest__MockTimerMaker {
    pub real_timer_maker_: EvTimerMaker,
}
impl TimerMaker for DhtTest__MockTimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        DhtTest__MockTimerMaker::create(self)
    }
}
//|
//|     class MockMediator final : public tr_dht::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit MockMediator(struct event_base* event_base)
//|             : mock_timer_maker_{ event_base }
//|         {
impl DhtTest__MockMediator {
    pub fn new(event_base: *mut event_base) -> Self {
        // [deviation: dht_test.009]
        let mut this = Self { base: tr_dht__Mediator::new(), config_dir_: Vec::new(), may_write_config_dir_: true, torrents_allowing_dht_: Vec::new(), info_hashes_: std::collections::BTreeMap::new(), mock_dht_: DhtTest__SharedDht(std::rc::Rc::new(std::cell::RefCell::new(DhtTest__MockDht::new()))), mock_timer_maker_: DhtTest__MockTimerMaker::new(event_base) };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] std::vector<tr_torrent_id_t> torrents_allowing_dht() const override
//|         {
impl DhtTest__MockMediator {
    pub fn torrents_allowing_dht(&self) -> Vec<tr_torrent_id_t> {
//|             return torrents_allowing_dht_;
return self.torrents_allowing_dht_.clone();
//|         }
    }
}
//|
//|         [[nodiscard]] tr_sha1_digest_t torrent_info_hash(tr_torrent_id_t id) const override
//|         {
impl DhtTest__MockMediator {
    pub fn torrent_info_hash(&self, id: tr_torrent_id_t) -> tr_sha1_digest_t {
//|             if (auto const iter = info_hashes_.find(id); iter != std::end(info_hashes_))
//|             {
{
    let iter = self.info_hashes_.get(&id);
    if iter.is_some() {
//|                 return iter->second;
        return *iter.unwrap();
//|             }
    }
}
//|
//|             return {};
return tr_sha1_digest_t::default();
//|         }
    }
}
//|
//|         [[nodiscard]] std::string_view config_dir() const override
//|         {
impl DhtTest__MockMediator {
    pub fn config_dir(&self) -> &[u8] {
//|             return config_dir_;
return self.config_dir_.as_slice();
//|         }
    }
}
//|
//|         [[nodiscard]] bool may_write_config_dir() const override
//|         {
impl DhtTest__MockMediator {
    pub fn may_write_config_dir(&self) -> bool {
//|             return may_write_config_dir_;
return self.may_write_config_dir_;
//|         }
    }
}
//|
//|         [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
//|         {
impl DhtTest__MockMediator {
    pub fn timer_maker(&self) -> &dyn TimerMaker {
//|             return mock_timer_maker_;
return &self.mock_timer_maker_;
//|         }
    }
}
//|
//|         [[nodiscard]] tr_dht::API& api() override
//|         {
impl DhtTest__MockMediator {
    pub fn api(&mut self) -> &mut dyn tr_dht__API {
//|             return mock_dht_;
return &mut self.mock_dht_;
//|         }
    }
}
//|
//|         void add_pex(tr_sha1_digest_t const& /*info_hash*/, tr_pex const* /*pex*/, size_t /*n_pex*/) override
//|         {
impl DhtTest__MockMediator {
    pub fn add_pex(&mut self, _info_hash: &tr_sha1_digest_t, _pex: &[tr_pex]) {
//|         }
    }
}
//|
//|         std::string config_dir_;
// [no-equivalent: field; see struct DhtTest__MockMediator below]
//|         bool may_write_config_dir_ = true;
// [no-equivalent: field; see struct DhtTest__MockMediator below]
//|         std::vector<tr_torrent_id_t> torrents_allowing_dht_;
// [no-equivalent: field; see struct DhtTest__MockMediator below]
//|         std::map<tr_torrent_id_t, tr_sha1_digest_t> info_hashes_;
// [no-equivalent: field; see struct DhtTest__MockMediator below]
//|         MockDht mock_dht_;
// [no-equivalent: field; see struct DhtTest__MockMediator below]
//|         MockTimerMaker mock_timer_maker_;
// [no-equivalent: field; see struct DhtTest__MockMediator below]
//|     };
#[repr(C)]
pub struct DhtTest__MockMediator {
    pub base: tr_dht__Mediator,
    pub config_dir_: Vec<u8>,
    pub may_write_config_dir_: bool,
    pub torrents_allowing_dht_: Vec<tr_torrent_id_t>,
    pub info_hashes_: std::collections::BTreeMap<tr_torrent_id_t, tr_sha1_digest_t>,
    pub mock_dht_: DhtTest__SharedDht,
    pub mock_timer_maker_: DhtTest__MockTimerMaker,
}
impl tr_dht__Mediator__virtual for DhtTest__MockMediator {
    fn base(&self) -> &tr_dht__Mediator {
        &self.base
    }
    fn base_mut(&mut self) -> &mut tr_dht__Mediator {
        &mut self.base
    }
    fn torrents_allowing_dht(&self) -> Vec<tr_torrent_id_t> {
        DhtTest__MockMediator::torrents_allowing_dht(self)
    }
    fn torrent_info_hash(&self, id: tr_torrent_id_t) -> tr_sha1_digest_t {
        DhtTest__MockMediator::torrent_info_hash(self, id)
    }
    fn config_dir(&self) -> &[u8] {
        DhtTest__MockMediator::config_dir(self)
    }
    fn may_write_config_dir(&self) -> bool {
        DhtTest__MockMediator::may_write_config_dir(self)
    }
    fn timer_maker(&self) -> &dyn TimerMaker {
        DhtTest__MockMediator::timer_maker(self)
    }
    fn api(&mut self) -> &mut dyn tr_dht__API {
        DhtTest__MockMediator::api(self)
    }
    fn add_pex(&mut self, info_hash: &tr_sha1_digest_t, pex: &[tr_pex]) {
        DhtTest__MockMediator::add_pex(self, info_hash, pex)
    }
}
//|
//|     void SetUp() override
//|     {
impl DhtTest {
    pub fn SetUp(&mut self) {
//|         SandboxedTest::SetUp();
self.base.SetUp();
//|
//|         tr_session_thread::tr_evthread_init();
// [deviation: dht_test.006]
<dyn crate::session_thread::tr_session_thread>::tr_evthread_init();
//|         event_base_ = event_base_new();
// SAFETY: event_base_new takes no pointer arguments.
self.event_base_ = unsafe { event_base_new() };
//|     }
    }
}
//|
//|     void TearDown() override
//|     {
impl DhtTest {
    pub fn TearDown(&mut self) {
//|         event_base_free(event_base_);
// SAFETY: event_base_ was created by event_base_new in SetUp.
unsafe { event_base_free(self.event_base_) };
//|         event_base_ = nullptr;
self.event_base_ = std::ptr::null_mut();
//|
//|         SandboxedTest::TearDown();
self.base.TearDown();
//|     }
    }
}
//|
//|     struct event_base* event_base_ = nullptr;
// [no-equivalent: field; see struct DhtTest below]
//|
//|     // Arbitrary values. Several tests requires socket/port values
//|     // to be provided but they aren't central to the tests, so they're
//|     // declared here with "Arbitrary" in the name to make that clear.
//|     static auto constexpr ArbitrarySock4 = tr_socket_t{ 404 };
impl DhtTest {
    pub const ArbitrarySock4: tr_socket_t = 404;
}
//|     static auto constexpr ArbitrarySock6 = tr_socket_t{ 418 };
impl DhtTest {
    pub const ArbitrarySock6: tr_socket_t = 418;
}
//|     static auto constexpr ArbitraryPeerPort = tr_port::from_host(909);
// [gap: tr_port::from_host is not const fn in net.rs, so this constexpr static stays a shim::Global]
static DhtTest__ArbitraryPeerPort: std::sync::LazyLock<tr_port> = std::sync::LazyLock::new(|| tr_port::from_host(909));
//| };
#[repr(C)]
pub struct DhtTest {
    pub base: SandboxedTest,
    pub(crate) event_base_: *mut event_base,
}
impl Fixture for DhtTest {
    fn __new() -> Self {
        DhtTest { base: SandboxedTest::__new(), event_base_: std::ptr::null_mut() }
    }
    fn SetUpTestSuite() {
        SandboxedTest::SetUpTestSuite()
    }
    fn SetUp(&mut self) {
        DhtTest::SetUp(self)
    }
    fn TearDown(&mut self) {
        DhtTest::TearDown(self)
    }
}
//|
//| TEST_F(DhtTest, initsWithCorrectSockets)
//| {
TEST_F!(DhtTest, initsWithCorrectSockets, |this| {
//|     static auto constexpr Sock4 = tr_socket_t{ 1000 };
const Sock4: tr_socket_t = 1000;
//|     static auto constexpr Sock6 = tr_socket_t{ 2000 };
const Sock6: tr_socket_t = 2000;
//|
//|     // Make the DHT
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|     auto dht = tr_dht::create(mediator, ArbitraryPeerPort, Sock4, Sock6);
// [deviation: dht_test.007]
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, Sock4, Sock6);
//|
//|     // Confirm that dht_init() was called with the right sockets
//|     EXPECT_EQ(Sock4, mediator.mock_dht_.dht_socket_);
EXPECT_EQ!(Sock4, mock_dht_.borrow().dht_socket_);
//|     EXPECT_EQ(Sock6, mediator.mock_dht_.dht_socket6_);
EXPECT_EQ!(Sock6, mock_dht_.borrow().dht_socket6_);
//| }
});
//|
//| TEST_F(DhtTest, callsUninitOnDestruct)
//| {
TEST_F!(DhtTest, callsUninitOnDestruct, |this| {
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|     EXPECT_FALSE(mediator.mock_dht_.inited_);
EXPECT_FALSE!(mock_dht_.borrow().inited_);
//|
//|     {
{
//|         auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|         EXPECT_TRUE(mediator.mock_dht_.inited_);
EXPECT_TRUE!(mock_dht_.borrow().inited_);
//|
//|         // dht goes out-of-scope here
//|     }
}
//|
//|     EXPECT_FALSE(mediator.mock_dht_.inited_);
EXPECT_FALSE!(mock_dht_.borrow().inited_);
//| }
});
//|
//| TEST_F(DhtTest, loadsStateFromStateFile)
//| {
TEST_F!(DhtTest, loadsStateFromStateFile, |this| {
//|     auto const state_file = MockStateFile{};
let state_file = DhtTest__MockStateFile::new();
//|     state_file.save(sandboxDir());
state_file.save(&this.base.sandboxDir());
//|
//|     tr_timeUpdate(time(nullptr));
tr_timeUpdate(shim::time_now());
//|
//|     // Make the DHT
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|     auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|     // Wait for all the state nodes to be pinged
//|     auto& pinged = mediator.mock_dht_.pinged_;
// [no-equivalent: reference alias; uses are written as mediator.mock_dht_ (no reference held across the DHT callbacks)]
//|     auto const n_expected_nodes = std::size(state_file.ipv4_nodes_) + std::size(state_file.ipv6_nodes_);
let n_expected_nodes = state_file.ipv4_nodes_.len() + state_file.ipv6_nodes_.len();
//|     waitFor(event_base_, [&pinged, n_expected_nodes]() { return std::size(pinged) >= n_expected_nodes; });
#[cfg(not(miri))]
waitFor__3(this.event_base_, &mut || mock_dht_.borrow().pinged_.len() >= n_expected_nodes, milliseconds::from(seconds(5)));
// [deviation: dht_test.015] Miri only: the wait ends when all nodes are pinged; 5 s of wall clock fit too few 40 ms mock ticks under Miri, so the deadline is long.
#[cfg(miri)]
waitFor__3(this.event_base_, &mut || mock_dht_.borrow().pinged_.len() >= n_expected_nodes, milliseconds::from(seconds(1800)));
//|     auto actual_nodes_str = std::string{};
let mut actual_nodes_str = Vec::<u8>::new();
//|     for (auto const& [addrport, timestamp] : pinged)
//|     {
for DhtTest__MockDht__Pinged { addrport, timestamp } in mock_dht_.borrow().pinged_.iter() {
//|         actual_nodes_str += addrport.display_name();
actual_nodes_str.extend(addrport.display_name__2());
//|         actual_nodes_str += ',';
actual_nodes_str.push(b',');
//|     }
}
//|
//|     /// Confirm that the state was loaded
//|
//|     // dht_init() should have been called with the state file's id
//|     EXPECT_EQ(state_file.id_, mediator.mock_dht_.id_);
EXPECT_EQ!(state_file.id_, mock_dht_.borrow().id_);
//|
//|     // dht_ping_nodedht_init() should have been called with state file's nodes
//|     EXPECT_EQ(state_file.nodesString(), actual_nodes_str);
EXPECT_EQ!(state_file.nodesString(), actual_nodes_str);
//| }
});
//|
//| TEST_F(DhtTest, loadsStateFromStateFileExpiredId)
//| {
TEST_F!(DhtTest, loadsStateFromStateFileExpiredId, |this| {
//|     auto state_file = MockStateFile{};
let mut state_file = DhtTest__MockStateFile::new();
//|     state_file.id_timestamp_ = 0;
state_file.id_timestamp_ = 0;
//|     state_file.save(sandboxDir());
state_file.save(&this.base.sandboxDir());
//|
//|     tr_timeUpdate(time(nullptr));
tr_timeUpdate(shim::time_now());
//|
//|     // Make the DHT
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|     auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|     // Wait for all the state nodes to be pinged
//|     auto& pinged = mediator.mock_dht_.pinged_;
// [no-equivalent: reference alias; uses are written as mediator.mock_dht_ (no reference held across the DHT callbacks)]
//|     auto const n_expected_nodes = std::size(state_file.ipv4_nodes_) + std::size(state_file.ipv6_nodes_);
let n_expected_nodes = state_file.ipv4_nodes_.len() + state_file.ipv6_nodes_.len();
//|     waitFor(event_base_, [&pinged, n_expected_nodes]() { return std::size(pinged) >= n_expected_nodes; });
#[cfg(not(miri))]
waitFor__3(this.event_base_, &mut || mock_dht_.borrow().pinged_.len() >= n_expected_nodes, milliseconds::from(seconds(5)));
// [deviation: dht_test.016] Miri only: the wait ends when all nodes are pinged; 5 s of wall clock fit too few 40 ms mock ticks under Miri, so the deadline is long.
#[cfg(miri)]
waitFor__3(this.event_base_, &mut || mock_dht_.borrow().pinged_.len() >= n_expected_nodes, milliseconds::from(seconds(1800)));
//|     auto actual_nodes_str = std::string{};
let mut actual_nodes_str = Vec::<u8>::new();
//|     for (auto const& [addrport, timestamp] : pinged)
//|     {
for DhtTest__MockDht__Pinged { addrport, timestamp } in mock_dht_.borrow().pinged_.iter() {
//|         actual_nodes_str += addrport.display_name();
actual_nodes_str.extend(addrport.display_name__2());
//|         actual_nodes_str += ',';
actual_nodes_str.push(b',');
//|     }
}
//|
//|     /// Confirm that the state was loaded
//|
//|     // dht_init() should have been called with the state file's id
//|     // N.B. There is a minuscule chance for this to fail, this is
//|     // normal because id generation is random
//|     EXPECT_NE(state_file.id_, mediator.mock_dht_.id_);
EXPECT_NE!(state_file.id_, mock_dht_.borrow().id_);
//|
//|     // dht_ping_nodedht_init() should have been called with state file's nodes
//|     EXPECT_EQ(state_file.nodesString(), actual_nodes_str);
EXPECT_EQ!(state_file.nodesString(), actual_nodes_str);
//| }
});
//|
//| TEST_F(DhtTest, stopsBootstrappingWhenSwarmHealthIsGoodEnough)
//| {
// [deviation: dht_test.011] new regression test (DHT-UDP-B5); no upstream equivalent
TEST_F!(DhtTest, loadsStateFromStateFileOverflowingIdTimestamp, |this| {
    let mut state_file = DhtTest__MockStateFile::new();
    state_file.id_timestamp_ = i64::MAX;
    state_file.save(&this.base.sandboxDir());

    tr_timeUpdate(shim::time_now());

    let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
    mediator.config_dir_ = this.base.sandboxDir();
    let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);

    // an overflowing timestamp counts as expired: the id is regenerated, and the load does not panic
    EXPECT_NE!(state_file.id_, mock_dht_.borrow().id_);
});

// [deviation: dht_test.012] new regression test (DHT-UDP-B6, UB-tr_dht-002); no upstream equivalent
TEST_F!(DhtTest, skipsBadBootstrapPorts, |this| {
    // a vertical tab separates host and port; an overflowing or missing port skips the node
    std::fs::write(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(tr_pathbuf::from_parts(&[&this.base.sandboxDir(), b"/dht.bootstrap"]).sv()), b"91.121.74.286881
91.121.74.28 70000
91.121.74.28 x
").unwrap();

    let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
    mediator.config_dir_ = this.base.sandboxDir();
    let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);

    waitFor__3(this.event_base_, &mut || !mock_dht_.borrow().pinged_.is_empty(), milliseconds::from(seconds(5)));
    ASSERT_EQ!(1, mock_dht_.borrow().pinged_.len());
    EXPECT_EQ!(tr_port::from_host(6881), mock_dht_.borrow().pinged_[0].addrport.port());
});

TEST_F!(DhtTest, stopsBootstrappingWhenSwarmHealthIsGoodEnough, |this| {
//|     auto const state_file = MockStateFile{};
let state_file = DhtTest__MockStateFile::new();
//|     state_file.save(sandboxDir());
state_file.save(&this.base.sandboxDir());
//|
//|     // Make the DHT
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|     auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|     // Wait for N pings to occur...
//|     auto& mock_dht = mediator.mock_dht_;
// [no-equivalent: reference alias; uses are written as mediator.mock_dht_ (no reference held across the DHT callbacks)]
//|     static auto constexpr TurnGoodAfterNthPing = size_t{ 3 };
const TurnGoodAfterNthPing: usize = 3usize;
//|     waitFor(event_base_, [&mock_dht]() { return std::size(mock_dht.pinged_) == TurnGoodAfterNthPing; });
waitFor__3(this.event_base_, &mut || mock_dht_.borrow().pinged_.len() == TurnGoodAfterNthPing, milliseconds::from(seconds(5)));
//|     EXPECT_EQ(TurnGoodAfterNthPing, std::size(mock_dht.pinged_));
EXPECT_EQ!(TurnGoodAfterNthPing, mock_dht_.borrow().pinged_.len());
//|
//|     // Now fake that libdht says the swarm is healthy.
//|     // This should cause bootstrapping to end.
//|     mock_dht.setHealthySwarm();
mock_dht_.borrow_mut().setHealthySwarm();
//|
//|     // Now test to see if bootstrapping is done.
//|     // There's not public API for `isBootstrapping()`,
//|     // so to test this we just a moment to confirm that no more bootstrap nodes are pinged.
//|     waitFor(event_base_, MockTimerInterval * 10);
waitFor(this.event_base_, MockTimerInterval * 10);
//|
//|     // Confirm that the number of nodes pinged is unchanged,
//|     // indicating that bootstrapping is done
//|     EXPECT_EQ(TurnGoodAfterNthPing, std::size(mock_dht.pinged_));
EXPECT_EQ!(TurnGoodAfterNthPing, mock_dht_.borrow().pinged_.len());
//| }
});
//|
//| TEST_F(DhtTest, savesStateIfSwarmIsGood)
//| {
TEST_F!(DhtTest, savesStateIfSwarmIsGood, |this| {
//|     auto const state_file = MockStateFile{};
let state_file = DhtTest__MockStateFile::new();
//|     auto const dat_file = MockStateFile::filename(sandboxDir());
let dat_file = DhtTest__MockStateFile::filename(&this.base.sandboxDir());
//|     EXPECT_FALSE(tr_sys_path_exists(dat_file.c_str()));
EXPECT_FALSE!(tr_sys_path_exists(c_str(&dat_file).as_ptr(), None));
//|
//|     {
{
//|         auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|         mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|         mediator.mock_dht_.setHealthySwarm();
mock_dht_.borrow_mut().setHealthySwarm();
//|
//|         auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|         // as dht goes out of scope,
//|         // it should save its state if the swarm is healthy
//|         EXPECT_FALSE(tr_sys_path_exists(dat_file.c_str()));
EXPECT_FALSE!(tr_sys_path_exists(c_str(&dat_file).as_ptr(), None));
//|     }
}
//|
//|     EXPECT_TRUE(tr_sys_path_exists(dat_file.c_str()));
EXPECT_TRUE!(tr_sys_path_exists(c_str(&dat_file).as_ptr(), None));
//| }
});
//|
//| // dht.dat lives in the config dir, so a session that found the dir held by another leaves
//| // it alone, however healthy its own view of the swarm.
//| TEST_F(DhtTest, doesNotSaveStateToAConfigDirAnotherSessionHolds)
//| {
TEST_F!(DhtTest, doesNotSaveStateToAConfigDirAnotherSessionHolds, |this| {
//|     auto const state_file = MockStateFile{};
let state_file = DhtTest__MockStateFile::new();
//|     auto const dat_file = MockStateFile::filename(sandboxDir());
let dat_file = DhtTest__MockStateFile::filename(&this.base.sandboxDir());
//|     EXPECT_FALSE(tr_sys_path_exists(dat_file.c_str()));
EXPECT_FALSE!(tr_sys_path_exists(c_str(&dat_file).as_ptr(), None));
//|
//|     {
{
//|         auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|         mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|         mediator.may_write_config_dir_ = false;
mediator.may_write_config_dir_ = false;
//|         mediator.mock_dht_.setHealthySwarm();
mock_dht_.borrow_mut().setHealthySwarm();
//|
//|         auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|     }
}
//|
//|     EXPECT_FALSE(tr_sys_path_exists(dat_file.c_str()));
EXPECT_FALSE!(tr_sys_path_exists(c_str(&dat_file).as_ptr(), None));
//| }
});
//|
//| TEST_F(DhtTest, doesNotSaveStateIfSwarmIsBad)
//| {
TEST_F!(DhtTest, doesNotSaveStateIfSwarmIsBad, |this| {
//|     auto const state_file = MockStateFile{};
let state_file = DhtTest__MockStateFile::new();
//|     auto const dat_file = MockStateFile::filename(sandboxDir());
let dat_file = DhtTest__MockStateFile::filename(&this.base.sandboxDir());
//|     EXPECT_FALSE(tr_sys_path_exists(dat_file.c_str()));
EXPECT_FALSE!(tr_sys_path_exists(c_str(&dat_file).as_ptr(), None));
//|
//|     {
{
//|         auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|         mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|         mediator.mock_dht_.setPoorSwarm();
mock_dht_.borrow_mut().setPoorSwarm();
//|
//|         auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|         // as dht goes out of scope,
//|         // it should save its state if the swarm is healthy
//|         EXPECT_FALSE(tr_sys_path_exists(dat_file.c_str()));
EXPECT_FALSE!(tr_sys_path_exists(c_str(&dat_file).as_ptr(), None));
//|     }
}
//|
//|     EXPECT_FALSE(tr_sys_path_exists(dat_file.c_str()));
EXPECT_FALSE!(tr_sys_path_exists(c_str(&dat_file).as_ptr(), None));
//| }
});
//|
//| TEST_F(DhtTest, usesBootstrapFile)
//| {
TEST_F!(DhtTest, usesBootstrapFile, |this| {
//|     // Make the 'dht.bootstrap' file.
//|     // This a file with each line holding `${host} ${port}`
//|     // which tr-dht will try to ping as nodes
//|     static auto constexpr BootstrapNodeName = "91.121.74.28"sv;
const BootstrapNodeName: &[u8] = b"91.121.74.28";
//|     static auto constexpr BootstrapNodePort = tr_port::from_host(8080);
// [gap: tr_port::from_host is not const fn in net.rs, so this constexpr static stays a shim::Global]
static BootstrapNodePort: std::sync::LazyLock<tr_port> = std::sync::LazyLock::new(|| tr_port::from_host(8080));
//|     if (auto ofs = std::ofstream{ tr_pathbuf{ sandboxDir(), "/dht.bootstrap" } }; ofs)
//|     {
// [deviation: dht_test.008]
    {
        // [deviation: dht_test.010] fs::write(..).unwrap(): a failed write fails the test here (DHT-UDP-B14)
//|         ofs << BootstrapNodeName << ' ' << BootstrapNodePort.host() << '\n';
        std::fs::write(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(tr_pathbuf::from_parts(&[&this.base.sandboxDir(), b"/dht.bootstrap"]).sv()), format!("{} {}\n", B(BootstrapNodeName), BootstrapNodePort.host()).as_bytes()).unwrap();
//|         ofs.close();
//|     }
    }
//|
//|     // Make the DHT
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|     auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|     // We didn't create a 'dht.dat' file to load state from,
//|     // so 'dht.bootstrap' should be the first nodes in the bootstrap list.
//|     // Confirm that BootstrapNodeName gets pinged first.
//|     auto const expected = tr_socket_address{ tr_address::from_string(BootstrapNodeName).value_or(tr_address{}),
//|                                              BootstrapNodePort };
let expected = tr_socket_address::new__2(&tr_address::from_string(BootstrapNodeName).unwrap_or(tr_address::new()), *BootstrapNodePort);
//|     auto& pinged = mediator.mock_dht_.pinged_;
// [no-equivalent: reference alias; uses are written as mediator.mock_dht_ (no reference held across the DHT callbacks)]
//|     waitFor(event_base_, [&pinged]() { return !std::empty(pinged); }, 5s);
waitFor__3(this.event_base_, &mut || !mock_dht_.borrow().pinged_.is_empty(), milliseconds::from(seconds(5)));
//|     ASSERT_EQ(1U, std::size(pinged));
ASSERT_EQ!(1, mock_dht_.borrow().pinged_.len());
//|     auto const [actual_addrport, time] = pinged.front();
let (actual_addrport, time) = (mock_dht_.borrow().pinged_[0].addrport.clone(), mock_dht_.borrow().pinged_[0].timestamp);
//|     EXPECT_EQ(expected.address(), actual_addrport.address());
EXPECT_EQ!(expected.address(), actual_addrport.address());
//|     EXPECT_EQ(expected.port(), actual_addrport.port());
EXPECT_EQ!(expected.port(), actual_addrport.port());
//|     EXPECT_EQ(expected.display_name(), actual_addrport.display_name());
EXPECT_EQ!(expected.display_name__2(), actual_addrport.display_name__2());
//| }
});
//|
//| TEST_F(DhtTest, pingsAddedNodes)
//| {
TEST_F!(DhtTest, pingsAddedNodes, |this| {
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|     auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|     EXPECT_EQ(0U, std::size(mediator.mock_dht_.pinged_));
EXPECT_EQ!(0, mock_dht_.borrow().pinged_.len());
//|
//|     auto const addr = tr_address::from_string("10.10.10.1");
let addr = tr_address::from_string(b"10.10.10.1");
//|     EXPECT_TRUE(addr.has_value());
EXPECT_TRUE!(addr.is_some());
//|     assert(addr.has_value());
debug_assert!(addr.is_some());
//|     auto constexpr Port = tr_port::from_host(128);
let Port = tr_port::from_host(128);
//|     dht->maybe_add_node(*addr, Port);
dht.as_mut().unwrap().maybe_add_node(addr.as_ref().unwrap(), Port);
//|
//|     ASSERT_EQ(1U, std::size(mediator.mock_dht_.pinged_));
ASSERT_EQ!(1, mock_dht_.borrow().pinged_.len());
//|     EXPECT_EQ(addr, mediator.mock_dht_.pinged_.front().addrport.address());
EXPECT_EQ!(addr.clone(), Some(mock_dht_.borrow().pinged_[0].addrport.address().clone()));
//|     EXPECT_EQ(Port, mediator.mock_dht_.pinged_.front().addrport.port());
EXPECT_EQ!(Port, mock_dht_.borrow().pinged_[0].addrport.port());
//| }
});
//|
//| TEST_F(DhtTest, announcesTorrents)
//| {
TEST_F!(DhtTest, announcesTorrents, |this| {
//|     auto constexpr Id = tr_torrent_id_t{ 1 };
const Id: tr_torrent_id_t = 1;
//|     auto constexpr PeerPort = tr_port::from_host(999);
let PeerPort = tr_port::from_host(999);
//|     auto const info_hash = tr_rand_obj<tr_sha1_digest_t>();
let info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|
//|     tr_timeUpdate(time(nullptr));
tr_timeUpdate(shim::time_now());
//|
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.info_hashes_[Id] = info_hash;
mediator.info_hashes_.insert(Id, info_hash);
//|     mediator.torrents_allowing_dht_ = { Id };
mediator.torrents_allowing_dht_ = vec![Id];
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|
//|     // Since we're mocking a swarm that's magically healthy out-of-the-box,
//|     // the DHT object we create can skip bootstrapping and proceed straight
//|     // to announces
//|     auto& mock_dht = mediator.mock_dht_;
// [no-equivalent: reference alias; uses are written as mediator.mock_dht_ (a live reference would conflict with the &mut borrow in create)]
//|     mock_dht.setHealthySwarm();
mock_dht_.borrow_mut().setHealthySwarm();
//|
//|     auto dht = tr_dht::create(mediator, PeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), PeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|     waitFor(event_base_, MockTimerInterval * 10);
waitFor(this.event_base_, MockTimerInterval * 10);
//|
//|     ASSERT_EQ(2U, std::size(mock_dht.searched_));
ASSERT_EQ!(2, mock_dht_.borrow().searched_.len());
//|
//|     EXPECT_EQ(info_hash, mock_dht.searched_[0].info_hash);
EXPECT_EQ!(info_hash, mock_dht_.borrow().searched_[0].info_hash);
//|     EXPECT_EQ(PeerPort, mock_dht.searched_[0].port);
EXPECT_EQ!(PeerPort, mock_dht_.borrow().searched_[0].port);
//|     EXPECT_EQ(AF_INET, mock_dht.searched_[0].af);
EXPECT_EQ!(libc::AF_INET, mock_dht_.borrow().searched_[0].af);
//|
//|     EXPECT_EQ(info_hash, mock_dht.searched_[1].info_hash);
EXPECT_EQ!(info_hash, mock_dht_.borrow().searched_[1].info_hash);
//|     EXPECT_EQ(PeerPort, mock_dht.searched_[1].port);
EXPECT_EQ!(PeerPort, mock_dht_.borrow().searched_[1].port);
//|     EXPECT_EQ(AF_INET6, mock_dht.searched_[1].af);
EXPECT_EQ!(libc::AF_INET6, mock_dht_.borrow().searched_[1].af);
//| }
});
//|
//| TEST_F(DhtTest, callsPeriodicPeriodically)
//| {
// [deviation: dht_test.017] Miri only: skipped. The test measures how many 40 ms mock ticks the Rust loop delivers in 400 ms of wall clock; Miri runs far too slowly to fit them (1 tick, expected 10 +- 5), so the result says nothing about the code.
TEST_F!(#[cfg_attr(miri, ignore = "wall-clock tick count (10 x 40 ms): Miri is too slow to deliver the ticks")] DhtTest, callsPeriodicPeriodically, |this| {
//|     auto mediator = MockMediator{ event_base_ };
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
//|     mediator.config_dir_ = sandboxDir();
mediator.config_dir_ = this.base.sandboxDir();
//|     auto dht = tr_dht::create(mediator, ArbitraryPeerPort, ArbitrarySock4, ArbitrarySock6);
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
//|
//|     auto& mock_dht = mediator.mock_dht_;
// [no-equivalent: reference alias; uses are written as mediator.mock_dht_ (no reference held across the DHT callbacks)]
//|     auto const baseline = mock_dht.n_periodic_calls_;
let baseline = mock_dht_.borrow().n_periodic_calls_;
//|     static auto constexpr Periods = 10;
const Periods: i32 = 10;
//|     waitFor(event_base_, std::chrono::duration_cast<std::chrono::milliseconds>(MockTimerInterval * Periods));
// [deviation: dht_test.004]
waitFor(this.event_base_, duration_cast::<milliseconds>(MockTimerInterval * (Periods as i64)));
//|     EXPECT_NEAR(mock_dht.n_periodic_calls_, baseline + Periods, Periods / 2.0);
// [deviation: dht_test.004]
EXPECT_NEAR!(mock_dht_.borrow().n_periodic_calls_ as f64, (baseline + Periods as usize) as f64, Periods as f64 / 2.0);
//| }
});
//|
// [no-equivalent: Rust-only regression test for DHT-UDP-B3 (BUG-43a), deviation tr_dht.028]
// The DHT object owns its mediator: dropping the caller's handle to the shared mock state keeps the state alive, and dropping the object frees the mediator.
TEST_F!(DhtTest, BUG43a_objectOwnsItsMediator, |this| {
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
mediator.config_dir_ = this.base.sandboxDir();
let shared = mediator.mock_dht_.0.clone();
let weak = std::rc::Rc::downgrade(&shared);
let dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
EXPECT_TRUE!(dht.is_some());
drop(shared);
EXPECT_TRUE!(weak.upgrade().is_some());
EXPECT_TRUE!(weak.upgrade().unwrap().borrow().inited_);
drop(dht);
EXPECT_TRUE!(weak.upgrade().is_none());
});
// [no-equivalent: Rust-only test for DHT-UDP-B4 (BUG-43b), deviation tr_dht.027] handle_message takes the datagram as a slice that ends with libdht's NUL
TEST_F!(DhtTest, BUG43b_handleMessageTakesASlice, |this| {
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
mediator.config_dir_ = this.base.sandboxDir();
let mock_dht_ = mediator.mock_dht_.0.clone();
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
let before = mock_dht_.borrow().n_periodic_calls_;
let addr = tr_address::from_string(b"10.10.10.1");
let (from, fromlen) = tr_socket_address::to_sockaddr(addr.as_ref().unwrap(), tr_port::from_host(6881));
dht.as_mut().unwrap().handle_message(b"d1:ad2:id20:aaaaaaaaaaaaaaaaaaaaee\0", &from, fromlen);
EXPECT_EQ!(before + 1, mock_dht_.borrow().n_periodic_calls_);
});
// DHT-UDP-B2 (BUG-43a): the timers must still reach the object after the owner made `&mut` calls on it. Only Miri Stacked Borrows distinguishes the old pattern.
TEST_F!(DhtTest, BUG43a_timersFireAfterOwnerMutCall, |this| {
let mut mediator = DhtTest__MockMediator::new(this.event_base_);
let mock_dht_ = mediator.mock_dht_.0.clone();
mediator.config_dir_ = this.base.sandboxDir();
let mut dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), *DhtTest__ArbitraryPeerPort, DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
let baseline = mock_dht_.borrow().n_periodic_calls_;
let addr = tr_address::from_string(b"10.10.10.1");
dht.as_mut().unwrap().maybe_add_node(addr.as_ref().unwrap(), tr_port::from_host(128));
dht.as_mut().unwrap().maybe_add_node(addr.as_ref().unwrap(), tr_port::from_host(129));
#[cfg(not(miri))]
waitFor(this.event_base_, duration_cast::<milliseconds>(MockTimerInterval * 3));
// [deviation: dht_test.018] Miri only: the waits are on the call counter (3 more periodic calls each) with a long deadline instead of 3 x 40 ms of wall clock, which Miri cannot fit.
#[cfg(miri)]
{
    let want = baseline + 3;
    waitFor__3(this.event_base_, &mut || mock_dht_.borrow().n_periodic_calls_ >= want, milliseconds::from(seconds(1800)));
}
dht.as_mut().unwrap().maybe_add_node(addr.as_ref().unwrap(), tr_port::from_host(130));
#[cfg(not(miri))]
waitFor(this.event_base_, duration_cast::<milliseconds>(MockTimerInterval * 3));
#[cfg(miri)]
{
    let want = mock_dht_.borrow().n_periodic_calls_ + 3;
    waitFor__3(this.event_base_, &mut || mock_dht_.borrow().n_periodic_calls_ >= want, milliseconds::from(seconds(1800)));
}
EXPECT_TRUE!(mock_dht_.borrow().n_periodic_calls_ > baseline + 2);
});
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
// [no-equivalent: Rust-only regression tests for BUG-96] The mock API never calls libdht's callback, so these tests use their own API that does,
// synchronously and with the closure it was given, as libdht does (dht.c: dht_periodic and dht_search call the callback before they return).
// Only Miri Stacked Borrows distinguishes passing the Box root (self.self_) from passing `self` as the closure. The fixture (libevent) does not
// run under Miri, so these are plain tests with fake timers that keep their callbacks and never fire them (the timers are inert): no libevent, and the announce runs inside create().
struct DhtTest__Bug96Timer {
    callbacks_: std::rc::Rc<std::cell::RefCell<Vec<Box<dyn FnMut()>>>>,
    interval_: milliseconds,
    repeating_: bool,
}
impl Timer for DhtTest__Bug96Timer {
    fn stop(&mut self) {}
    fn set_callback(&mut self, callback: Box<dyn FnMut() + Send>) {
        self.callbacks_.borrow_mut().push(callback);
    }
    fn set_repeating(&mut self, repeating: bool) {
        self.repeating_ = repeating;
    }
    fn set_interval(&mut self, interval: milliseconds) {
        self.interval_ = interval;
    }
    fn start(&mut self) {}
    fn interval(&self) -> milliseconds {
        self.interval_
    }
    fn is_repeating(&self) -> bool {
        self.repeating_
    }
}
struct DhtTest__Bug96TimerMaker {
    callbacks_: std::rc::Rc<std::cell::RefCell<Vec<Box<dyn FnMut()>>>>,
}
impl TimerMaker for DhtTest__Bug96TimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        Some(Box::new(DhtTest__Bug96Timer { callbacks_: self.callbacks_.clone(), interval_: milliseconds(0), repeating_: false }))
    }
}
struct DhtTest__Bug96Counts {
    periodic_callbacks_: std::cell::Cell<usize>,
    search_callbacks_: std::cell::Cell<usize>,
    add_pex_: std::cell::Cell<usize>,
    // what the callback chain saw, asserted by the test body after the call returns (no panic inside the extern "C" chain)
    add_pex_bad_len_: std::cell::Cell<usize>,
    callback_none_: std::cell::Cell<usize>,
}
struct DhtTest__Bug96Api {
    counts_: std::rc::Rc<DhtTest__Bug96Counts>,
}
impl DhtTest__Bug96Api {
    // SAFETY: the caller passes the closure the dht object gave to periodic or search, which is what the callback expects
    unsafe fn call_back(counts: &DhtTest__Bug96Counts, callback: dht_callback_t, closure: *mut c_void) {
        let info_hash = [7u8; 20];
        let peer = [10u8, 1, 2, 3, 0x1a, 0xe1];
        match callback {
            // SAFETY: closure is the pointer given to periodic or search; info_hash and peer are live for the call
            Some(cb) => unsafe {
                cb(closure, DHT_EVENT_VALUES as i32, info_hash.as_ptr(), peer.as_ptr() as *const c_void, peer.len())
            },
            None => counts.callback_none_.set(counts.callback_none_.get() + 1),
        }
    }
}
impl tr_dht__API for DhtTest__Bug96Api {
    fn get_nodes(&mut self, _sin: &mut [tr_dht_sys::sockaddr_in], max: &mut i32, _sin6: &mut [tr_dht_sys::sockaddr_in6], max6: &mut i32) -> i32 {
        *max = 0;
        *max6 = 0;
        0
    }
    fn nodes(&mut self, _af: i32) -> tr_dht__NodeCounts {
        tr_dht__NodeCounts { good: 50, incoming: 10, ..Default::default() }
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; the callback gets the closure unchanged
    unsafe fn periodic(&mut self, _buf: *const c_void, _buflen: usize, _from: *const tr_dht_sys::sockaddr, _fromlen: i32, tosleep: *mut i64, callback: dht_callback_t, closure: *mut c_void) -> i32 {
        self.counts_.periodic_callbacks_.set(self.counts_.periodic_callbacks_.get() + 1);
        // SAFETY: callback and closure are the pair the dht object passed to periodic, forwarded unchanged to call_back
        unsafe { Self::call_back(&self.counts_, callback, closure); }
        // SAFETY: tosleep is the live local the dht object passed
        unsafe { *tosleep = 1; }
        0
    }
    fn ping_node(&mut self, _sa: tr_dht__PingAddr) -> i32 {
        0
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; the callback gets the closure unchanged
    unsafe fn search(&mut self, _id: *const u8, _port: i32, _af: i32, callback: dht_callback_t, closure: *mut c_void) -> i32 {
        self.counts_.search_callbacks_.set(self.counts_.search_callbacks_.get() + 1);
        // SAFETY: callback and closure are the pair the dht object passed to search, forwarded unchanged to call_back
        unsafe { Self::call_back(&self.counts_, callback, closure); }
        0
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; this API touches no library state
    unsafe fn init(&mut self, _s: i32, _s6: i32, _id: &[u8; 20], _v: Option<&[u8; 4]>) -> i32 {
        0
    }
    // SAFETY: the caller upholds the trait's `# Safety` contract; this API touches no library state
    unsafe fn uninit(&mut self) -> i32 {
        0
    }
}
struct DhtTest__Bug96Mediator {
    base_: tr_dht__Mediator,
    // boxed on purpose: the API is borrowed (&mut) while the callback re-enters the mediator, so it must not be inline in the mediator's own bytes
    api_: Box<DhtTest__Bug96Api>,
    counts_: std::rc::Rc<DhtTest__Bug96Counts>,
    timer_maker_: DhtTest__Bug96TimerMaker,
}
impl tr_dht__Mediator__virtual for DhtTest__Bug96Mediator {
    fn base(&self) -> &tr_dht__Mediator {
        &self.base_
    }
    fn base_mut(&mut self) -> &mut tr_dht__Mediator {
        &mut self.base_
    }
    fn torrents_allowing_dht(&self) -> Vec<tr_torrent_id_t> {
        vec![1]
    }
    fn torrent_info_hash(&self, _id: tr_torrent_id_t) -> tr_sha1_digest_t {
        [9u8; 20]
    }
    fn config_dir(&self) -> &[u8] {
        b"/nonexistent-bug96-dht-config-dir"
    }
    fn may_write_config_dir(&self) -> bool {
        false
    }
    fn timer_maker(&self) -> &dyn TimerMaker {
        &self.timer_maker_
    }
    fn api(&mut self) -> &mut dyn tr_dht__API {
        &mut *self.api_
    }
    fn add_pex(&mut self, _info_hash: &tr_sha1_digest_t, pex: &[tr_pex]) {
        if pex.len() != 1 {
            self.counts_.add_pex_bad_len_.set(self.counts_.add_pex_bad_len_.get() + 1);
        }
        self.counts_.add_pex_.set(self.counts_.add_pex_.get() + 1);
    }
}
fn dht_test__bug96_make() -> (Option<Box<dyn crate::tr_dht::tr_dht>>, std::rc::Rc<DhtTest__Bug96Counts>, std::rc::Rc<std::cell::RefCell<Vec<Box<dyn FnMut()>>>>) {
    let counts = std::rc::Rc::new(DhtTest__Bug96Counts { periodic_callbacks_: std::cell::Cell::new(0), search_callbacks_: std::cell::Cell::new(0), add_pex_: std::cell::Cell::new(0), add_pex_bad_len_: std::cell::Cell::new(0), callback_none_: std::cell::Cell::new(0) });
    let callbacks = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mediator = DhtTest__Bug96Mediator { base_: tr_dht__Mediator::new(), api_: Box::new(DhtTest__Bug96Api { counts_: counts.clone() }), counts_: counts.clone(), timer_maker_: DhtTest__Bug96TimerMaker { callbacks_: callbacks.clone() } };
    tr_timeUpdate(shim::time_now());
    let dht = <dyn crate::tr_dht::tr_dht>::create(Box::new(mediator), tr_port::from_host(999), DhtTest::ArbitrarySock4, DhtTest::ArbitrarySock6);
    (dht, counts, callbacks)
}
// BUG-96 path (a): periodic() runs the callback synchronously inside dht.periodic; the callback reads the mediator through its closure.
#[test]
fn DhtTest_BUG96_callbackInsidePeriodic() {
    let (mut dht, counts, _callbacks) = dht_test__bug96_make();
    let addr = tr_address::from_string(b"10.10.10.1");
    let (from, fromlen) = tr_socket_address::to_sockaddr(addr.as_ref().unwrap(), tr_port::from_host(6881));
    // creation itself runs periodic and the announce, so count from here
    let (periodic_before, pex_before) = (counts.periodic_callbacks_.get(), counts.add_pex_.get());
    dht.as_mut().unwrap().handle_message(b"d1:ad2:id20:aaaaaaaaaaaaaaaaaaaaee\0", &from, fromlen);
    assert_eq!(periodic_before + 1, counts.periodic_callbacks_.get());
    assert_eq!(pex_before + 1, counts.add_pex_.get());
    assert_eq!(0, counts.add_pex_bad_len_.get());
    assert_eq!(0, counts.callback_none_.get());
}
// BUG-96 path (b): announce_torrent() runs the callback synchronously inside dht.search. Creating the object announces the torrent at once
// (the fake API reports a healthy swarm), so the search and its callback run inside create().
#[test]
fn DhtTest_BUG96_callbackInsideSearch() {
    let (dht, counts, _callbacks) = dht_test__bug96_make();
    assert!(dht.is_some());
    assert_eq!(2, counts.search_callbacks_.get()); // one torrent, IPv4 and IPv6
    assert_eq!(counts.search_callbacks_.get() + counts.periodic_callbacks_.get(), counts.add_pex_.get());
    assert_eq!(0, counts.add_pex_bad_len_.get());
    assert_eq!(0, counts.callback_none_.get());
}
