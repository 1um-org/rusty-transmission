use crate::*;
use std::ffi::c_void;
use crate::interned_string::tr_interned_string;
//@ upstream: tests/libtransmission/announcer-udp-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint32_t, uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstring> // for std::memcpy()
// [no-equivalent: #include of C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C++ standard library]
//| #include <deque>
// [no-equivalent: #include of C++ standard library]
use std::collections::VecDeque;
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent: preprocessor directive]
//| #include <ws2tcpip.h>
// [no-equivalent: #include of Windows system header]
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h> // socklen_t, sockaddr_st...
// [no-equivalent: #include of C system header; see crate::libc]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
use tr_libevent_sys::*;
use crate::utils_ev::*;
use crate::utils_ev::evhelpers;
//|
//| #define LIBTRANSMISSION_ANNOUNCER_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include <libtransmission/announcer.h>
use crate::announcer::*;
//| #include <libtransmission/announcer-common.h>
use crate::announcer_common::*;
//| #include <libtransmission/crypto-utils.h> // for tr_rand_obj()
use crate::crypto_utils::*;
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/peer-mgr.h> // for tr_pex
use crate::peer_mgr::*;
//| #include <libtransmission/session.h> // tr_peerIdInit
use crate::session::*;
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include <libtransmission/timer-ev.h>
use crate::timer_ev::*;
//| #include <libtransmission/tr-buffer.h>
use crate::tr_buffer::*;
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t, tr_p...
use crate::tr_macros::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
use crate::shim::time::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| using tau_connection_t = uint64_t;
pub type tau_connection_t = u64;
//| using tau_transaction_t = uint32_t;
pub type tau_transaction_t = u32;
//|
//| using MessageBuffer = libtransmission::StackBuffer<4096, std::byte>;
pub type MessageBuffer = StackBuffer<4096, u8>;
//|
//| class AnnouncerUdpTest : public ::libtransmission::test::TransmissionTest
//| {
//| private:
//|     void SetUp() override
//|     {
//|         ::testing::Test::SetUp();
//|         tr_timeUpdate(time(nullptr));
//|     }
impl Fixture for AnnouncerUdpTest {
    fn __new() -> Self {
        AnnouncerUdpTest { base: TransmissionTest::__new() }
    }
    fn SetUpTestSuite() {
        TransmissionTest::SetUpTestSuite()
    }
    fn SetUp(&mut self) {
        self.base.SetUp();
        tr_timeUpdate(shim::time_now());
    }
}
//|
//| protected:
//|     class MockMediator final : public tr_announcer_udp::Mediator
//|     {
//|     public:
//|         MockMediator()
//|             : event_base_{ event_base_new(), event_base_free }
//|         {
//|         }
// [no-equivalent: constructor; see AnnouncerUdpTest__MockMediator::new below]
//|
impl tr_announcer_udp__Mediator for AnnouncerUdpTest__MockMediator {
//|         void sendto(void const* buf, size_t buflen, sockaddr const* sa, socklen_t salen) override
//|         {
//|             auto target = tr_socket_address::from_sockaddr(sa);
//|             ASSERT_TRUE(target);
//|             sent_.emplace_back(static_cast<char const*>(buf), buflen, sa, salen);
//|         }
    fn sendto(&mut self, buf: *const c_void, buflen: usize, sa: *const libc::sockaddr, salen: libc::socklen_t) {
        // SAFETY: sa is null or points at a valid sockaddr, per the Mediator contract
        let target = tr_socket_address::from_sockaddr(unsafe { sa.as_ref() });
        ASSERT_TRUE!(target.is_some());
        // SAFETY: buf points at buflen readable bytes, per the Mediator contract
        let bytes = unsafe { shim::slice_from_raw_parts(buf as *const u8, buflen) };
        self.sent_.push_back(AnnouncerUdpTest__MockMediator__Sent::new__2(bytes, sa, salen));
    }
//|
//|         [[nodiscard]] auto* eventBase()
//|         {
//|             return event_base_.get();
//|         }
// [no-equivalent: inherent method; see impl AnnouncerUdpTest__MockMediator below]
//|
//|         [[nodiscard]] std::optional<tr_address> announce_ip() const override
//|         {
//|             return {};
//|         }
    fn announce_ip(&self) -> Option<tr_address> {
        return None;
    }
//|
//|         // Mock DNS lookup that only resolves localhost
//|         [[nodiscard]] std::optional<tr_socket_address> dns_lookup(
//|             tr_address_type const ip_protocol,
//|             std::string_view const name,
//|             uint16_t const service,
//|             std::string_view /*log_name*/) const override
//|         {
//|             auto const is_localhost = name == "localhost"sv;
//|             auto const port = tr_port::from_host(service);
//|             switch (ip_protocol)
//|             {
//|             case TR_AF_INET:
//|                 if (is_localhost)
//|                 {
//|                     auto const addr = tr_address::from_string("127.0.0.1"sv);
//|                     EXPECT_TRUE(addr);
//|                     EXPECT_TRUE(addr->is_ipv4_loopback());
//|                     return tr_socket_address{ *addr, port };
//|                 }
//|
//|                 if (auto const addr = tr_address::from_string(name); addr && addr->is_ipv4_loopback())
//|                 {
//|                     return tr_socket_address{ *addr, port };
//|                 }
//|
//|                 break;
//|
//|             case TR_AF_INET6:
//|                 if (is_localhost)
//|                 {
//|                     auto const addr = tr_address::from_string("::1");
//|                     EXPECT_TRUE(addr);
//|                     EXPECT_TRUE(addr->is_ipv6_loopback());
//|                     return tr_socket_address{ *addr, port };
//|                 }
//|
//|                 if (auto const addr = tr_address::from_string(name); addr && addr->is_ipv6_loopback())
//|                 {
//|                     return tr_socket_address{ *addr, port };
//|                 }
//|
//|                 break;
//|
//|             default:
//|                 break;
//|             }
//|
//|             return {};
//|         }
    fn dns_lookup(&self, ip_protocol: tr_address_type, name: &[u8], service: u16, _log_name: &[u8]) -> Option<tr_socket_address> {
        let is_localhost = name == sv!("localhost");
        let port = tr_port::from_host(service);
        match ip_protocol {
            TR_AF_INET => {
                if is_localhost {
                    // [deviation: test] C++ dereferences a possibly empty optional after EXPECT_TRUE; Rust unwraps only after the EXPECT has failed
                    let addr = tr_address::from_string(sv!("127.0.0.1"));
                    EXPECT_TRUE!(addr.is_some());
                    EXPECT_TRUE!(addr.as_ref().is_some_and(|a| a.is_ipv4_loopback()));
                    return Some(tr_socket_address::new__2(&addr.unwrap(), port));
                }

                if let Some(addr) = tr_address::from_string(name) {
                    if addr.is_ipv4_loopback() {
                        return Some(tr_socket_address::new__2(&addr, port));
                    }
                }
            }
            TR_AF_INET6 => {
                if is_localhost {
                    let addr = tr_address::from_string(sv!("::1"));
                    EXPECT_TRUE!(addr.is_some());
                    EXPECT_TRUE!(addr.as_ref().is_some_and(|a| a.is_ipv6_loopback()));
                    return Some(tr_socket_address::new__2(&addr.unwrap(), port));
                }

                if let Some(addr) = tr_address::from_string(name) {
                    if addr.is_ipv6_loopback() {
                        return Some(tr_socket_address::new__2(&addr, port));
                    }
                }
            }
            _ => {}
        }

        return None;
    }
}
//|
//|         struct Sent
//|         {
//|             Sent() = default;
// [no-equivalent: defaulted constructor; see AnnouncerUdpTest__MockMediator__Sent::new below]
//|
//|             Sent(char const* buf, size_t buflen, sockaddr const* sa, socklen_t salen)
//|                 : sslen_{ salen }
//|             {
//|                 buf_.insert(std::end(buf_), buf, buf + buflen);
//|                 std::memcpy(&ss_, sa, salen);
//|             }
// [no-equivalent: constructor; see AnnouncerUdpTest__MockMediator__Sent::new__2 below]
//|
//|             std::vector<char> buf_;
// [no-equivalent: field; see struct AnnouncerUdpTest__MockMediator__Sent below]
//|             sockaddr_storage ss_ = {};
// [no-equivalent: field; see struct AnnouncerUdpTest__MockMediator__Sent below]
//|             socklen_t sslen_ = {};
// [no-equivalent: field; see struct AnnouncerUdpTest__MockMediator__Sent below]
//|         };
// [no-equivalent: struct; emitted below]
pub struct AnnouncerUdpTest__MockMediator__Sent {
    pub buf_: Vec<u8>,
    pub ss_: libc::sockaddr_storage,
    pub sslen_: libc::socklen_t,
}
impl AnnouncerUdpTest__MockMediator__Sent {
    pub fn new() -> Self {
        // SAFETY: all-zero bytes are the value of sockaddr_storage{}
        Self { buf_: Vec::new(), ss_: unsafe { std::mem::zeroed() }, sslen_: 0 }
    }
    pub fn new__2(buf: &[u8], sa: *const libc::sockaddr, salen: libc::socklen_t) -> Self {
        // SAFETY: all-zero bytes are the value of sockaddr_storage{}
        let mut this = Self { buf_: buf.to_vec(), ss_: unsafe { std::mem::zeroed() }, sslen_: salen };
        // SAFETY: sa points at salen bytes of a sockaddr, per the caller contract
        unsafe { libc::memcpy(&mut this.ss_ as *mut libc::sockaddr_storage as *mut c_void, sa as *const c_void, salen as usize) };
        this
    }
}
//|
//|         std::deque<Sent> sent_;
// [no-equivalent: field; see struct AnnouncerUdpTest__MockMediator below]
//|
//|         std::unique_ptr<event_base, void (*)(event_base*)> const event_base_;
// [no-equivalent: field; see struct AnnouncerUdpTest__MockMediator below]
//|     };
// [no-equivalent: struct; emitted below]
pub struct AnnouncerUdpTest__MockMediator {
    pub sent_: VecDeque<AnnouncerUdpTest__MockMediator__Sent>,
    pub event_base_: evhelpers::evbase_unique_ptr,
}
impl AnnouncerUdpTest__MockMediator {
    pub fn new() -> Self {
        // SAFETY: event_base_new() takes no pointer arguments
        Self { sent_: VecDeque::new(), event_base_: evhelpers::evbase_unique_ptr::new(unsafe { event_base_new() }) }
    }
    pub fn eventBase(&self) -> *mut event_base {
        self.event_base_.get()
    }
}
//|
//|     static void expectEqual(tr_scrape_response const& expected, tr_scrape_response const& actual)
//|     {
//|         EXPECT_EQ(expected.did_connect, actual.did_connect);
//|         EXPECT_EQ(expected.did_timeout, actual.did_timeout);
//|         EXPECT_EQ(expected.errmsg, actual.errmsg);
//|         EXPECT_EQ(expected.min_request_interval, actual.min_request_interval);
//|         EXPECT_EQ(expected.scrape_url, actual.scrape_url);
//|
//|         EXPECT_EQ(expected.row_count, actual.row_count);
//|         for (size_t i = 0; i < std::min(expected.row_count, actual.row_count); ++i)
//|         {
//|             EXPECT_EQ(expected.rows[i].info_hash, actual.rows[i].info_hash);
//|             EXPECT_EQ(expected.rows[i].seeders, actual.rows[i].seeders);
//|             EXPECT_EQ(expected.rows[i].leechers, actual.rows[i].leechers);
//|             EXPECT_EQ(expected.rows[i].downloads, actual.rows[i].downloads);
//|             EXPECT_EQ(expected.rows[i].downloaders, actual.rows[i].downloaders);
//|         }
//|     }
impl AnnouncerUdpTest {
    pub fn expectEqual(expected: &tr_scrape_response, actual: &tr_scrape_response) {
        EXPECT_EQ!(expected.did_connect, actual.did_connect);
        EXPECT_EQ!(expected.did_timeout, actual.did_timeout);
        EXPECT_EQ!(expected.errmsg, actual.errmsg);
        EXPECT_EQ!(expected.min_request_interval, actual.min_request_interval);
        EXPECT_EQ!(expected.scrape_url, actual.scrape_url);

        EXPECT_EQ!(expected.row_count, actual.row_count);
        { let mut i: usize = 0; while i < std::cmp::min(expected.row_count, actual.row_count) {
            EXPECT_EQ!(expected.rows[i].info_hash, actual.rows[i].info_hash);
            EXPECT_EQ!(expected.rows[i].seeders, actual.rows[i].seeders);
            EXPECT_EQ!(expected.rows[i].leechers, actual.rows[i].leechers);
            EXPECT_EQ!(expected.rows[i].downloads, actual.rows[i].downloads);
            EXPECT_EQ!(expected.rows[i].downloaders, actual.rows[i].downloaders);
            i += 1; } }
    }
}
//|
//|     static void expectEqual(tr_scrape_request const& expected, std::vector<tr_sha1_digest_t> const& actual)
//|     {
//|         EXPECT_EQ(expected.info_hash_count, std::size(actual));
//|         for (size_t i = 0; i < std::min(expected.info_hash_count, std::size(actual)); ++i)
//|         {
//|             EXPECT_EQ(expected.info_hash[i], actual[i]);
//|         }
//|     }
impl AnnouncerUdpTest {
    pub fn expectEqual__2(expected: &tr_scrape_request, actual: &Vec<tr_sha1_digest_t>) {
        EXPECT_EQ!(expected.info_hash_count, actual.len());
        { let mut i: usize = 0; while i < std::cmp::min(expected.info_hash_count, actual.len()) {
            EXPECT_EQ!(expected.info_hash[i], actual[i]);
            i += 1; } }
    }
}
//|
//|     [[nodiscard]] static tau_transaction_t parseConnectionRequest(std::vector<char> const& data)
//|     {
//|         auto buf = MessageBuffer(data);
//|         EXPECT_EQ(ProtocolId, buf.to_uint64());
//|         EXPECT_EQ(ConnectAction, buf.to_uint32());
//|         return buf.to_uint32();
//|     }
impl AnnouncerUdpTest {
    // [deviation: test] std::vector<char> is Vec<u8> (char buffers are bytes)
    pub fn parseConnectionRequest(data: &Vec<u8>) -> tau_transaction_t {
        let mut buf = MessageBuffer::new__2(data);
        EXPECT_EQ!(Self::ProtocolId, buf.to_uint64());
        EXPECT_EQ!(Self::ConnectAction, buf.to_uint32());
        return buf.to_uint32();
    }
}
//|
//|     [[nodiscard]] static auto buildScrapeRequestFromResponse(tr_scrape_response const& response)
//|     {
//|         auto request = tr_scrape_request{};
//|         request.scrape_url = response.scrape_url;
//|         request.info_hash_count = response.row_count;
//|         for (size_t i = 0; i < request.info_hash_count; ++i)
//|         {
//|             request.info_hash[i] = response.rows[i].info_hash;
//|         }
//|         return request;
//|     }
impl AnnouncerUdpTest {
    pub fn buildScrapeRequestFromResponse(response: &tr_scrape_response) -> tr_scrape_request {
        let mut request = tr_scrape_request::new();
        request.scrape_url = response.scrape_url.clone();
        request.info_hash_count = response.row_count;
        { let mut i: usize = 0; while i < request.info_hash_count {
            request.info_hash[i] = response.rows[i].info_hash;
            i += 1; } }
        return request;
    }
}
//|
//|     [[nodiscard]] static auto buildSimpleScrapeRequestAndResponse()
//|     {
//|         auto response = tr_scrape_response{};
//|         response.did_connect = true;
//|         response.did_timeout = false;
//|         response.row_count = 1U;
//|         response.rows[0].info_hash = tr_rand_obj<tr_sha1_digest_t>();
//|         response.rows[0].seeders = 1;
//|         response.rows[0].leechers = 2;
//|         response.rows[0].downloads = 3;
//|         response.rows[0].downloaders = std::nullopt;
//|         response.scrape_url = DefaultScrapeUrl;
//|         response.min_request_interval = 0;
//|
//|         return std::make_pair(buildScrapeRequestFromResponse(response), response);
//|     }
impl AnnouncerUdpTest {
    pub fn buildSimpleScrapeRequestAndResponse() -> (tr_scrape_request, tr_scrape_response) {
        let mut response = tr_scrape_response::new();
        response.did_connect = true;
        response.did_timeout = false;
        response.row_count = 1;
        response.rows[0].info_hash = tr_rand_obj::<tr_sha1_digest_t>();
        response.rows[0].seeders = Some(1);
        response.rows[0].leechers = Some(2);
        response.rows[0].downloads = Some(3);
        response.rows[0].downloaders = None;
        response.scrape_url = tr_interned_string::new__3(Self::DefaultScrapeUrl);
        response.min_request_interval = 0;

        return (AnnouncerUdpTest::buildScrapeRequestFromResponse(&response), response);
    }
}
//|
//|     [[nodiscard]] static auto parseScrapeRequest(std::vector<char> const& data, tau_connection_t expected_connection_id)
//|     {
//|         auto buf = MessageBuffer(data);
//|         EXPECT_EQ(expected_connection_id, buf.to_uint64());
//|         EXPECT_EQ(ScrapeAction, buf.to_uint32());
//|         auto const transaction_id = buf.to_uint32();
//|         auto info_hashes = std::vector<tr_sha1_digest_t>{};
//|         while (!std::empty(buf))
//|         {
//|             auto tmp = tr_sha1_digest_t{};
//|             buf.to_buf(std::data(tmp), std::size(tmp));
//|             info_hashes.emplace_back(tmp);
//|         }
//|         return std::make_pair(transaction_id, info_hashes);
//|     }
impl AnnouncerUdpTest {
    pub fn parseScrapeRequest(data: &Vec<u8>, expected_connection_id: tau_connection_t) -> (tau_transaction_t, Vec<tr_sha1_digest_t>) {
        let mut buf = MessageBuffer::new__2(data);
        EXPECT_EQ!(expected_connection_id, buf.to_uint64());
        EXPECT_EQ!(Self::ScrapeAction, buf.to_uint32());
        let transaction_id = buf.to_uint32();
        let mut info_hashes: Vec<tr_sha1_digest_t> = Vec::new();
        while !buf.empty() {
            let mut tmp = tr_sha1_digest_t::default();
            buf.to_buf(tmp.as_mut_ptr() as *mut c_void, tmp.len());
            info_hashes.push(tmp);
        }
        return (transaction_id, info_hashes);
    }
}
//|
//|     [[nodiscard]] static auto waitForAnnouncerToSendMessage(
//|         MockMediator& mediator,
//|         sockaddr* const from = nullptr,
//|         socklen_t* const fromlen = nullptr)
//|     {
//|         EXPECT_TRUE(
//|             libtransmission::test::waitFor(mediator.eventBase(), [&mediator]() { return !std::empty(mediator.sent_); }));
//|         auto& sent = mediator.sent_.front();
//|         auto const buf = std::move(sent.buf_);
//|         if (from != nullptr)
//|         {
//|             std::memcpy(from, &sent.ss_, sent.sslen_);
//|         }
//|         if (fromlen != nullptr)
//|         {
//|             *fromlen = sent.sslen_;
//|         }
//|         mediator.sent_.pop_front();
//|         return buf;
//|     }
impl AnnouncerUdpTest {
    pub fn waitForAnnouncerToSendMessage(mediator: &mut AnnouncerUdpTest__MockMediator, from: *mut libc::sockaddr, fromlen: *mut libc::socklen_t) -> Vec<u8> {
        EXPECT_TRUE!(waitFor__3(mediator.eventBase(), &mut || !mediator.sent_.is_empty(), milliseconds(5000)));
        // [deviation: test] C++ front() on an empty deque is UB; Rust panics instead
        let sent = mediator.sent_.front_mut().unwrap();
        let buf = std::mem::take(&mut sent.buf_);
        if !from.is_null() {
            // SAFETY: from points at caller storage of at least sslen_ bytes, per the upstream contract
            unsafe { libc::memcpy(from as *mut c_void, &sent.ss_ as *const libc::sockaddr_storage as *const c_void, sent.sslen_ as usize) };
        }
        if !fromlen.is_null() {
            // SAFETY: fromlen points at caller storage, per the upstream contract
            unsafe { *fromlen = sent.sslen_ };
        }
        mediator.sent_.pop_front();
        return buf;
    }
}
//|
//|     [[nodiscard]] static bool sendError(
//|         tr_announcer_udp& announcer,
//|         tau_transaction_t transaction_id,
//|         std::string_view errmsg,
//|         struct sockaddr const* from,
//|         socklen_t fromlen)
//|     {
//|         auto buf = MessageBuffer{};
//|         buf.add_uint32(ErrorAction);
//|         buf.add_uint32(transaction_id);
//|         buf.add(errmsg);
//|
//|         auto const response_size = std::size(buf);
//|         auto arr = std::array<uint8_t, 256>{};
//|         buf.to_buf(std::data(arr), response_size);
//|
//|         return announcer.handle_message(std::data(arr), response_size, from, fromlen);
//|     }
impl AnnouncerUdpTest {
    pub fn sendError(announcer: &mut dyn tr_announcer_udp, transaction_id: tau_transaction_t, errmsg: &[u8], from: *const libc::sockaddr, fromlen: libc::socklen_t) -> bool {
        let mut buf = MessageBuffer::new();
        buf.add_uint32(Self::ErrorAction);
        buf.add_uint32(transaction_id);
        buf.add(errmsg.as_ptr() as *const c_void, errmsg.len());

        let response_size = buf.size();
        let mut arr = [0u8; 256];
        buf.to_buf(arr.as_mut_ptr() as *mut c_void, response_size);

        return announcer.handle_message(arr.as_ptr(), response_size, from, fromlen);
    }
}
//|
//|     [[nodiscard]] static auto sendConnectionResponse(
//|         tr_announcer_udp& announcer,
//|         tau_transaction_t transaction_id,
//|         struct sockaddr const* from,
//|         socklen_t fromlen)
//|     {
//|         auto const connection_id = tr_rand_obj<tau_connection_t>();
//|         auto buf = MessageBuffer{};
//|         buf.add_uint32(ConnectAction);
//|         buf.add_uint32(transaction_id);
//|         buf.add_uint64(connection_id);
//|
//|         auto arr = std::array<uint8_t, 16>{};
//|         auto response_size = std::size(buf);
//|         buf.to_buf(std::data(arr), response_size);
//|         EXPECT_TRUE(announcer.handle_message(std::data(arr), response_size, from, fromlen));
//|
//|         return connection_id;
//|     }
impl AnnouncerUdpTest {
    pub fn sendConnectionResponse(announcer: &mut dyn tr_announcer_udp, transaction_id: tau_transaction_t, from: *const libc::sockaddr, fromlen: libc::socklen_t) -> tau_connection_t {
        let connection_id = tr_rand_obj::<tau_connection_t>();
        let mut buf = MessageBuffer::new();
        buf.add_uint32(Self::ConnectAction);
        buf.add_uint32(transaction_id);
        buf.add_uint64(connection_id);

        let mut arr = [0u8; 16];
        let response_size = buf.size();
        buf.to_buf(arr.as_mut_ptr() as *mut c_void, response_size);
        EXPECT_TRUE!(announcer.handle_message(arr.as_ptr(), response_size, from, fromlen));

        return connection_id;
    }
}
//|
//|     struct UdpAnnounceReq
//|     {
//|         uint64_t connection_id = 0;
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint32_t action = 0; // 1: announce
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         tau_transaction_t transaction_id = 0;
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         tr_sha1_digest_t info_hash = {};
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         tr_peer_id_t peer_id = {};
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint64_t downloaded = 0;
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint64_t left = 0;
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint64_t uploaded = 0;
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint32_t event = 0; // 0: none; 1: completed; 2: started; 3: stopped
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint32_t ip_address = 0;
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint32_t key;
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint32_t num_want = static_cast<uint32_t>(-1); // default
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|         uint16_t port;
// [no-equivalent: field; see struct AnnouncerUdpTest__UdpAnnounceReq below]
//|     };
// [no-equivalent: struct; emitted below]
pub struct AnnouncerUdpTest__UdpAnnounceReq {
    pub connection_id: u64,
    pub action: u32, // 1: announce
    pub transaction_id: tau_transaction_t,
    pub info_hash: tr_sha1_digest_t,
    pub peer_id: tr_peer_id_t,
    pub downloaded: u64,
    pub left: u64,
    pub uploaded: u64,
    pub event: u32, // 0: none; 1: completed; 2: started; 3: stopped
    pub ip_address: u32,
    pub key: u32,
    pub num_want: u32, // default
    pub port: u16,
}
impl AnnouncerUdpTest__UdpAnnounceReq {
    pub fn new() -> Self {
        Self {
            connection_id: 0, action: 0, transaction_id: 0, info_hash: tr_sha1_digest_t::default(), peer_id: tr_peer_id_t::default(),
            downloaded: 0, left: 0, uploaded: 0, event: 0, ip_address: 0, key: 0, num_want: u32::MAX, port: 0,
        }
    }
}
//|
//|     static void expectEqual(tr_announce_request const& expected, UdpAnnounceReq const& actual)
//|     {
//|         EXPECT_EQ(AnnounceAction, actual.action);
//|         EXPECT_EQ(expected.info_hash, actual.info_hash);
//|         EXPECT_EQ(expected.peer_id, actual.peer_id);
//|         EXPECT_EQ(expected.down, actual.downloaded);
//|         EXPECT_EQ(expected.leftUntilComplete, actual.left);
//|         EXPECT_EQ(expected.up, actual.uploaded);
//|         // EXPECT_EQ(foo, actual.event); ; // 0: none; 1: completed; 2: started; 3: stopped // FIXME
//|         // EXPECT_EQ(foo, actual.ip_address); // FIXME
//|         EXPECT_EQ(expected.key, static_cast<int>(actual.key));
//|         EXPECT_EQ(expected.numwant, static_cast<int64_t>(actual.num_want));
//|         EXPECT_EQ(expected.port.host(), actual.port);
//|     }
impl AnnouncerUdpTest {
    pub fn expectEqual__3(expected: &tr_announce_request, actual: &AnnouncerUdpTest__UdpAnnounceReq) {
        EXPECT_EQ!(Self::AnnounceAction, actual.action);
        EXPECT_EQ!(expected.info_hash, actual.info_hash);
        EXPECT_EQ!(expected.peer_id, actual.peer_id);
        EXPECT_EQ!(expected.down, actual.downloaded);
        EXPECT_EQ!(expected.leftUntilComplete, actual.left);
        EXPECT_EQ!(expected.up, actual.uploaded);
        // EXPECT_EQ(foo, actual.event); ; // 0: none; 1: completed; 2: started; 3: stopped // FIXME
        // EXPECT_EQ(foo, actual.ip_address); // FIXME
        EXPECT_EQ!(expected.key, actual.key);
        EXPECT_EQ!(expected.numwant, actual.num_want as i64);
        EXPECT_EQ!(expected.port.host(), actual.port);
    }
}
//|
//|     static void expectEqual(tr_announce_response const& expected, tr_announce_response const& actual)
//|     {
//|         EXPECT_EQ(actual.info_hash, expected.info_hash);
//|         EXPECT_EQ(actual.did_connect, expected.did_connect);
//|         EXPECT_EQ(actual.did_timeout, expected.did_timeout);
//|         EXPECT_EQ(actual.interval, expected.interval);
//|         EXPECT_EQ(actual.min_interval, expected.min_interval);
//|         EXPECT_EQ(actual.seeders, expected.seeders);
//|         EXPECT_EQ(actual.leechers, expected.leechers);
//|         EXPECT_EQ(actual.downloads, expected.downloads);
//|         EXPECT_EQ(actual.pex, expected.pex);
//|         EXPECT_EQ(actual.pex6, expected.pex6);
//|         EXPECT_EQ(actual.errmsg, expected.errmsg);
//|         EXPECT_EQ(actual.warning, expected.warning);
//|         EXPECT_EQ(actual.tracker_id, expected.tracker_id);
//|         EXPECT_EQ(actual.external_ip, expected.external_ip);
//|     }
impl AnnouncerUdpTest {
    pub fn expectEqual__4(expected: &tr_announce_response, actual: &tr_announce_response) {
        EXPECT_EQ!(actual.info_hash, expected.info_hash);
        EXPECT_EQ!(actual.did_connect, expected.did_connect);
        EXPECT_EQ!(actual.did_timeout, expected.did_timeout);
        EXPECT_EQ!(actual.interval, expected.interval);
        EXPECT_EQ!(actual.min_interval, expected.min_interval);
        EXPECT_EQ!(actual.seeders, expected.seeders);
        EXPECT_EQ!(actual.leechers, expected.leechers);
        EXPECT_EQ!(actual.downloads, expected.downloads);
        EXPECT_EQ!(actual.pex, expected.pex);
        EXPECT_EQ!(actual.pex6, expected.pex6);
        EXPECT_EQ!(actual.errmsg, expected.errmsg);
        EXPECT_EQ!(actual.warning, expected.warning);
        EXPECT_EQ!(actual.tracker_id, expected.tracker_id);
        EXPECT_EQ!(actual.external_ip, expected.external_ip);
    }
}
//|
//|     [[nodiscard]] static auto parseAnnounceRequest(std::vector<char> const& data, uint64_t connection_id)
//|     {
//|         auto buf = MessageBuffer{ data };
//|         auto req = UdpAnnounceReq{};
//|         req.connection_id = buf.to_uint64();
//|         req.action = buf.to_uint32();
//|         req.transaction_id = buf.to_uint32();
//|         buf.to_buf(std::data(req.info_hash), std::size(req.info_hash));
//|         buf.to_buf(std::data(req.peer_id), std::size(req.peer_id));
//|         req.downloaded = buf.to_uint64();
//|         req.left = buf.to_uint64();
//|         req.uploaded = buf.to_uint64();
//|         req.event = buf.to_uint32();
//|         req.ip_address = buf.to_uint32();
//|         req.key = buf.to_uint32();
//|         req.num_want = buf.to_uint32();
//|         req.port = buf.to_uint16();
//|
//|         EXPECT_EQ(AnnounceAction, req.action);
//|         EXPECT_EQ(connection_id, req.connection_id);
//|
//|         return req;
//|     }
impl AnnouncerUdpTest {
    pub fn parseAnnounceRequest(data: &Vec<u8>, connection_id: u64) -> AnnouncerUdpTest__UdpAnnounceReq {
        let mut buf = MessageBuffer::new__2(data);
        let mut req = AnnouncerUdpTest__UdpAnnounceReq::new();
        req.connection_id = buf.to_uint64();
        req.action = buf.to_uint32();
        req.transaction_id = buf.to_uint32();
        buf.to_buf(req.info_hash.as_mut_ptr() as *mut c_void, req.info_hash.len());
        buf.to_buf(req.peer_id.as_mut_ptr() as *mut c_void, req.peer_id.len());
        req.downloaded = buf.to_uint64();
        req.left = buf.to_uint64();
        req.uploaded = buf.to_uint64();
        req.event = buf.to_uint32();
        req.ip_address = buf.to_uint32();
        req.key = buf.to_uint32();
        req.num_want = buf.to_uint32();
        req.port = buf.to_uint16();

        EXPECT_EQ!(Self::AnnounceAction, req.action);
        EXPECT_EQ!(connection_id, req.connection_id);

        return req;
    }
}
//|
//|     // emulate the upkeep timer that tr_announcer runs in production
//|     static auto createUpkeepTimer(MockMediator& mediator, std::unique_ptr<tr_announcer_udp>& announcer)
//|     {
//|         auto timer_maker = libtransmission::EvTimerMaker{ mediator.eventBase() };
//|         auto timer = timer_maker.create();
//|         timer->set_callback([&announcer]() { announcer->upkeep(); });
//|         timer->start_repeating(200ms);
//|         return timer;
//|     }
impl AnnouncerUdpTest {
    // emulate the upkeep timer that tr_announcer runs in production
    pub fn createUpkeepTimer(mediator: &mut AnnouncerUdpTest__MockMediator, announcer: *mut Option<Box<dyn tr_announcer_udp>>) -> Option<Box<dyn Timer>> {
        let mut timer_maker = EvTimerMaker::new(mediator.eventBase());
        let mut timer = timer_maker.create();
        timer.as_mut().unwrap().set_callback(Box::new(move || {
            // SAFETY: the announcer outlives the timer, which the caller drops first
            unsafe { (*announcer).as_mut().unwrap().upkeep() };
        }));
        timer.as_mut().unwrap().start_repeating(milliseconds(200));
        return timer;
    }
}
//|
//|     // https://www.bittorrent.org/beps/bep_0015.html
//|     static auto constexpr ProtocolId = uint64_t{ 0x41727101980ULL };
impl AnnouncerUdpTest {
    const ProtocolId: u64 = 0x41727101980;
}
//|     static auto constexpr ConnectAction = uint32_t{ 0 };
impl AnnouncerUdpTest {
    const ConnectAction: u32 = 0;
}
//|     static auto constexpr AnnounceAction = uint32_t{ 1 };
impl AnnouncerUdpTest {
    const AnnounceAction: u32 = 1;
}
//|     static auto constexpr ScrapeAction = uint32_t{ 2 };
impl AnnouncerUdpTest {
    const ScrapeAction: u32 = 2;
}
//|     static auto constexpr ErrorAction = uint32_t{ 3 };
impl AnnouncerUdpTest {
    const ErrorAction: u32 = 3;
}
//|
//|     static auto constexpr DefaultScrapeUrl = "https://127.0.0.1/scrape"sv;
impl AnnouncerUdpTest {
    const DefaultScrapeUrl: &'static [u8] = sv!("https://127.0.0.1/scrape");
}
//| };
// [no-equivalent: class end; struct emitted below]
pub struct AnnouncerUdpTest {
    pub base: TransmissionTest,
}
//|
//| TEST_F(AnnouncerUdpTest, canInstantiate)
//| {
TEST_F!(AnnouncerUdpTest, canInstantiate, |this| {
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let announcer = <dyn tr_announcer_udp>::create(&mut mediator);
//|     EXPECT_TRUE(announcer);
    EXPECT_TRUE!(announcer.is_some());
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, canScrape)
//| {
TEST_F!(AnnouncerUdpTest, canScrape, |this| {
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer_opt = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto upkeep_timer = createUpkeepTimer(mediator, announcer);
    let _upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer_opt);
    let announcer = announcer_opt.as_deref_mut().unwrap();
//|
//|     // tell announcer to scrape
    // tell announcer to scrape
//|     auto [request, expected_response] = buildSimpleScrapeRequestAndResponse();
    let (request, expected_response) = AnnouncerUdpTest::buildSimpleScrapeRequestAndResponse();
//|     auto response = std::optional<tr_scrape_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_scrape_response>)); // [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)
//|     announcer->scrape(request, [&response](tr_scrape_response const& resp) { response = resp; });
    announcer.scrape(&request, Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_scrape_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     // The announcer should have sent a UDP connection request.
    // The announcer should have sent a UDP connection request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
    let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|
//|     // Have the tracker respond to the request
    // Have the tracker respond to the request
//|     auto const connection_id = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
    let connection_id = AnnouncerUdpTest::sendConnectionResponse(announcer, connect_transaction_id, from_ptr, fromlen);
//|
//|     // The announcer should have sent a UDP scrape request.
    // The announcer should have sent a UDP scrape request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto [scrape_transaction_id, info_hashes] = parseScrapeRequest(
//|         waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen),
//|         connection_id);
    let (mut scrape_transaction_id, mut info_hashes) = AnnouncerUdpTest::parseScrapeRequest(
        &AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen),
        connection_id);
//|     expectEqual(request, info_hashes);
    AnnouncerUdpTest::expectEqual__2(&request, &info_hashes);
//|
//|     // Have the tracker respond to the request
    // Have the tracker respond to the request
//|     auto buf = MessageBuffer{};
    let mut buf = MessageBuffer::new();
//|     buf.add_uint32(ScrapeAction);
    buf.add_uint32(AnnouncerUdpTest::ScrapeAction);
//|     buf.add_uint32(scrape_transaction_id);
    buf.add_uint32(scrape_transaction_id);
//|     buf.add_uint32(expected_response.rows[0].seeders.value_or(-1));
    buf.add_uint32(expected_response.rows[0].seeders.unwrap_or(-1) as u32);
//|     buf.add_uint32(expected_response.rows[0].downloads.value_or(-1));
    buf.add_uint32(expected_response.rows[0].downloads.unwrap_or(-1) as u32);
//|     buf.add_uint32(expected_response.rows[0].leechers.value_or(-1));
    buf.add_uint32(expected_response.rows[0].leechers.unwrap_or(-1) as u32);
//|     auto response_size = std::size(buf);
    let response_size = buf.size();
//|     auto arr = std::array<uint8_t, 256>{};
    let mut arr = [0u8; 256];
//|     buf.to_buf(std::data(arr), response_size);
    buf.to_buf(arr.as_mut_ptr() as *mut c_void, response_size);
//|     EXPECT_TRUE(announcer->handle_message(std::data(arr), response_size, from_ptr, fromlen));
    EXPECT_TRUE!(announcer.handle_message(arr.as_ptr(), response_size, from_ptr, fromlen));
//|
//|     // confirm that announcer processed the response
    // confirm that announcer processed the response
//|     ASSERT_TRUE(response.has_value());
    ASSERT_TRUE!(response.borrow().is_some());
//|     expectEqual(expected_response, *response);
    AnnouncerUdpTest::expectEqual(&expected_response, response.borrow().as_ref().unwrap());
//|
//|     // Now scrape again.
    // Now scrape again.
//|     // Since the timestamp hasn't changed, the connection should be good
    // Since the timestamp hasn't changed, the connection should be good
//|     // and announcer-udp should skip the `connect` step, going straight to the scrape.
    // and announcer-udp should skip the `connect` step, going straight to the scrape.
//|     response.reset();
    *response.borrow_mut() = None;
//|     announcer->scrape(request, [&response](tr_scrape_response const& resp) { response = resp; });
    announcer.scrape(&request, Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_scrape_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     // The announcer should have sent a UDP connection request.
    // The announcer should have sent a UDP connection request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     std::tie(scrape_transaction_id, info_hashes) = parseScrapeRequest(waitForAnnouncerToSendMessage(mediator), connection_id);
    (scrape_transaction_id, info_hashes) = AnnouncerUdpTest::parseScrapeRequest(
        &AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, std::ptr::null_mut(), std::ptr::null_mut()), connection_id);
//|     expectEqual(request, info_hashes);
    AnnouncerUdpTest::expectEqual__2(&request, &info_hashes);
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, canDestructCleanlyEvenWhenBusy)
//| {
TEST_F!(AnnouncerUdpTest, canDestructCleanlyEvenWhenBusy, |this| {
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer_opt = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto upkeep_timer = createUpkeepTimer(mediator, announcer);
    let _upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer_opt);
    let announcer = announcer_opt.as_deref_mut().unwrap();
//|
//|     // tell announcer to scrape
    // tell announcer to scrape
//|     auto [request, expected_response] = buildSimpleScrapeRequestAndResponse();
    let (request, expected_response) = AnnouncerUdpTest::buildSimpleScrapeRequestAndResponse();
//|     auto response = std::optional<tr_scrape_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_scrape_response>)); // [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)
//|     announcer->scrape(request, [&response](tr_scrape_response const& resp) { response = resp; });
    announcer.scrape(&request, Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_scrape_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     // The announcer should have sent a UDP connection request.
    // The announcer should have sent a UDP connection request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto const connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator));
    let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, std::ptr::null_mut(), std::ptr::null_mut()));
//|     EXPECT_NE(0U, connect_transaction_id);
    EXPECT_NE!(0, connect_transaction_id);
//|
//|     // now just end the test before responding to the request.
    // now just end the test before responding to the request.
//|     // the announcer and mediator will go out-of-scope & be destroyed.
    // the announcer and mediator will go out-of-scope & be destroyed.
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, canMultiScrape)
//| {
TEST_F!(AnnouncerUdpTest, canMultiScrape, |this| {
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer_opt = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto upkeep_timer = createUpkeepTimer(mediator, announcer);
    let _upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer_opt);
    let announcer = announcer_opt.as_deref_mut().unwrap();
//|
//|     auto expected_response = tr_scrape_response{};
    let mut expected_response = tr_scrape_response::new();
//|     expected_response.did_connect = true;
    expected_response.did_connect = true;
//|     expected_response.did_timeout = false;
    expected_response.did_timeout = false;
//|     expected_response.row_count = 2U;
    expected_response.row_count = 2;
//|     expected_response.rows[0] = { tr_rand_obj<tr_sha1_digest_t>(), 1, 2, 3, std::nullopt };
    expected_response.rows[0] = tr_scrape_response_row { info_hash: tr_rand_obj::<tr_sha1_digest_t>(), seeders: Some(1), leechers: Some(2), downloads: Some(3), downloaders: None };
//|     expected_response.rows[1] = { tr_rand_obj<tr_sha1_digest_t>(), 4, 5, 6, std::nullopt };
    expected_response.rows[1] = tr_scrape_response_row { info_hash: tr_rand_obj::<tr_sha1_digest_t>(), seeders: Some(4), leechers: Some(5), downloads: Some(6), downloaders: None };
//|     expected_response.scrape_url = DefaultScrapeUrl;
    expected_response.scrape_url = tr_interned_string::new__3(AnnouncerUdpTest::DefaultScrapeUrl);
//|     expected_response.min_request_interval = 0;
    expected_response.min_request_interval = 0;
//|
//|     auto request = buildScrapeRequestFromResponse(expected_response);
    let request = AnnouncerUdpTest::buildScrapeRequestFromResponse(&expected_response);
//|     auto response = std::optional<tr_scrape_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_scrape_response>)); // [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)
//|     announcer->scrape(request, [&response](tr_scrape_response const& resp) { response = resp; });
    announcer.scrape(&request, Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_scrape_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     // Announcer will request a connection. Verify and grant the request
    // Announcer will request a connection. Verify and grant the request
//|     auto connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
    let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|     auto const connection_id = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
    let connection_id = AnnouncerUdpTest::sendConnectionResponse(announcer, connect_transaction_id, from_ptr, fromlen);
//|
//|     // The announcer should have sent a UDP scrape request.
    // The announcer should have sent a UDP scrape request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto [scrape_transaction_id, info_hashes] = parseScrapeRequest(
//|         waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen),
//|         connection_id);
    let (scrape_transaction_id, info_hashes) = AnnouncerUdpTest::parseScrapeRequest(
        &AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen),
        connection_id);
//|     expectEqual(request, info_hashes);
    AnnouncerUdpTest::expectEqual__2(&request, &info_hashes);
//|
//|     // Have the tracker respond to the request
    // Have the tracker respond to the request
//|     auto buf = MessageBuffer{};
    let mut buf = MessageBuffer::new();
//|     buf.add_uint32(ScrapeAction);
    buf.add_uint32(AnnouncerUdpTest::ScrapeAction);
//|     buf.add_uint32(scrape_transaction_id);
    buf.add_uint32(scrape_transaction_id);
//|     for (size_t i = 0; i < expected_response.row_count; ++i)
//|     {
    for i in 0..expected_response.row_count {
//|         buf.add_uint32(expected_response.rows[i].seeders.value_or(-1));
        buf.add_uint32(expected_response.rows[i].seeders.unwrap_or(-1) as u32);
//|         buf.add_uint32(expected_response.rows[i].downloads.value_or(-1));
        buf.add_uint32(expected_response.rows[i].downloads.unwrap_or(-1) as u32);
//|         buf.add_uint32(expected_response.rows[i].leechers.value_or(-1));
        buf.add_uint32(expected_response.rows[i].leechers.unwrap_or(-1) as u32);
//|     }
    }
//|     auto response_size = std::size(buf);
    let response_size = buf.size();
//|     auto arr = std::array<uint8_t, 256>{};
    let mut arr = [0u8; 256];
//|     buf.to_buf(std::data(arr), response_size);
    buf.to_buf(arr.as_mut_ptr() as *mut c_void, response_size);
//|     EXPECT_TRUE(announcer->handle_message(std::data(arr), response_size, from_ptr, fromlen));
    EXPECT_TRUE!(announcer.handle_message(arr.as_ptr(), response_size, from_ptr, fromlen));
//|
//|     // Confirm that announcer processed the response
    // Confirm that announcer processed the response
//|     ASSERT_TRUE(response.has_value());
    ASSERT_TRUE!(response.borrow().is_some());
//|     expectEqual(expected_response, *response);
    AnnouncerUdpTest::expectEqual(&expected_response, response.borrow().as_ref().unwrap());
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, canHandleScrapeError)
//| {
TEST_F!(AnnouncerUdpTest, canHandleScrapeError, |this| {
//|     // build the expected response
    // build the expected response
//|     auto expected_response = tr_scrape_response{};
    let mut expected_response = tr_scrape_response::new();
//|     expected_response.did_connect = true;
    expected_response.did_connect = true;
//|     expected_response.did_timeout = false;
    expected_response.did_timeout = false;
//|     expected_response.row_count = 1U;
    expected_response.row_count = 1;
//|     expected_response.rows[0].info_hash = tr_rand_obj<tr_sha1_digest_t>();
    expected_response.rows[0].info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|     expected_response.rows[0].seeders = std::nullopt;
    expected_response.rows[0].seeders = None;
//|     expected_response.rows[0].leechers = std::nullopt;
    expected_response.rows[0].leechers = None;
//|     expected_response.rows[0].downloads = std::nullopt;
    expected_response.rows[0].downloads = None;
//|     expected_response.rows[0].downloaders = std::nullopt;
    expected_response.rows[0].downloaders = None;
//|     expected_response.scrape_url = DefaultScrapeUrl;
    expected_response.scrape_url = tr_interned_string::new__3(AnnouncerUdpTest::DefaultScrapeUrl);
//|     expected_response.min_request_interval = 0;
    expected_response.min_request_interval = 0;
//|     expected_response.errmsg = "Unrecognized info-hash"s;
    expected_response.errmsg = b"Unrecognized info-hash".to_vec();
//|
//|     // build the request
    // build the request
//|     auto request = buildScrapeRequestFromResponse(expected_response);
    let request = AnnouncerUdpTest::buildScrapeRequestFromResponse(&expected_response);
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer_opt = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto upkeep_timer = createUpkeepTimer(mediator, announcer);
    let _upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer_opt);
    let announcer = announcer_opt.as_deref_mut().unwrap();
//|
//|     // tell announcer to scrape
    // tell announcer to scrape
//|     auto response = std::optional<tr_scrape_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_scrape_response>)); // [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)
//|     announcer->scrape(request, [&response](tr_scrape_response const& resp) { response = resp; });
    announcer.scrape(&request, Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_scrape_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     // The announcer should have sent a UDP connection request.
    // The announcer should have sent a UDP connection request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
    let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|
//|     // Have the tracker respond to the request
    // Have the tracker respond to the request
//|     auto const connection_id = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
    let connection_id = AnnouncerUdpTest::sendConnectionResponse(announcer, connect_transaction_id, from_ptr, fromlen);
//|
//|     // The announcer should have sent a UDP scrape request.
    // The announcer should have sent a UDP scrape request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto const [scrape_transaction_id, info_hashes] = parseScrapeRequest(
//|         waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen),
//|         connection_id);
    let (scrape_transaction_id, info_hashes) = AnnouncerUdpTest::parseScrapeRequest(
        &AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen),
        connection_id);
//|
//|     // Have the tracker respond to the request with an "unable to scrape" error
    // Have the tracker respond to the request with an "unable to scrape" error
//|     EXPECT_TRUE(sendError(*announcer, scrape_transaction_id, expected_response.errmsg, from_ptr, fromlen));
    EXPECT_TRUE!(AnnouncerUdpTest::sendError(announcer, scrape_transaction_id, &expected_response.errmsg, from_ptr, fromlen));
//|
//|     // confirm that announcer processed the response
    // confirm that announcer processed the response
//|     ASSERT_TRUE(response.has_value());
    ASSERT_TRUE!(response.borrow().is_some());
//|     expectEqual(expected_response, *response);
    AnnouncerUdpTest::expectEqual(&expected_response, response.borrow().as_ref().unwrap());
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, canHandleConnectError)
//| {
TEST_F!(AnnouncerUdpTest, canHandleConnectError, |this| {
//|     // build the response we'd expect for a connect failure
    // build the response we'd expect for a connect failure
//|     auto expected_response = tr_scrape_response{};
    let mut expected_response = tr_scrape_response::new();
//|     expected_response.did_connect = true;
    expected_response.did_connect = true;
//|     expected_response.did_timeout = false;
    expected_response.did_timeout = false;
//|     expected_response.row_count = 1U;
    expected_response.row_count = 1;
//|     expected_response.rows[0].info_hash = tr_rand_obj<tr_sha1_digest_t>();
    expected_response.rows[0].info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|     expected_response.rows[0].seeders = std::nullopt; // empty optional here & on next lines means error
    expected_response.rows[0].seeders = None; // empty optional here & on next lines means error
//|     expected_response.rows[0].leechers = std::nullopt;
    expected_response.rows[0].leechers = None;
//|     expected_response.rows[0].downloads = std::nullopt;
    expected_response.rows[0].downloads = None;
//|     expected_response.rows[0].downloaders = std::nullopt;
    expected_response.rows[0].downloaders = None;
//|     expected_response.scrape_url = DefaultScrapeUrl;
    expected_response.scrape_url = tr_interned_string::new__3(AnnouncerUdpTest::DefaultScrapeUrl);
//|     expected_response.min_request_interval = 0;
    expected_response.min_request_interval = 0;
//|     expected_response.errmsg = "Unable to Connect"s;
    expected_response.errmsg = b"Unable to Connect".to_vec();
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer_opt = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto upkeep_timer = createUpkeepTimer(mediator, announcer);
    let _upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer_opt);
    let announcer = announcer_opt.as_deref_mut().unwrap();
//|
//|     // tell the announcer to scrape
    // tell the announcer to scrape
//|     auto response = std::optional<tr_scrape_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_scrape_response>)); // [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)
//|     announcer->scrape(
//|         buildScrapeRequestFromResponse(expected_response),
//|         [&response](tr_scrape_response const& resp) { response = resp; });
    announcer.scrape(&AnnouncerUdpTest::buildScrapeRequestFromResponse(&expected_response), Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_scrape_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     // The announcer should have sent a UDP connection request.
    // The announcer should have sent a UDP connection request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
    let transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|
//|     // Have the tracker respond to the request with an "unable to connect" error
    // Have the tracker respond to the request with an "unable to connect" error
//|     EXPECT_TRUE(sendError(*announcer, transaction_id, expected_response.errmsg, from_ptr, fromlen));
    EXPECT_TRUE!(AnnouncerUdpTest::sendError(announcer, transaction_id, &expected_response.errmsg, from_ptr, fromlen));
//|
//|     // Confirm that announcer processed the response
    // Confirm that announcer processed the response
//|     ASSERT_TRUE(response.has_value());
    ASSERT_TRUE!(response.borrow().is_some());
//|     expectEqual(expected_response, *response);
    AnnouncerUdpTest::expectEqual(&expected_response, response.borrow().as_ref().unwrap());
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, handleMessageReturnsFalseOnInvalidMessage)
//| {
TEST_F!(AnnouncerUdpTest, handleMessageReturnsFalseOnInvalidMessage, |this| {
//|     // build a simple scrape request
    // build a simple scrape request
//|     auto request = tr_scrape_request{};
    let mut request = tr_scrape_request::new();
//|     request.scrape_url = DefaultScrapeUrl;
    request.scrape_url = tr_interned_string::new__3(AnnouncerUdpTest::DefaultScrapeUrl);
//|     request.info_hash_count = 1U;
    request.info_hash_count = 1;
//|     request.info_hash[0] = tr_rand_obj<tr_sha1_digest_t>();
    request.info_hash[0] = tr_rand_obj::<tr_sha1_digest_t>();
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer_opt = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto upkeep_timer = createUpkeepTimer(mediator, announcer);
    let _upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer_opt);
    let announcer = announcer_opt.as_deref_mut().unwrap();
//|
//|     // tell the announcer to scrape
    // tell the announcer to scrape
//|     auto response = std::optional<tr_scrape_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_scrape_response>)); // [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)
//|     announcer->scrape(request, [&response](tr_scrape_response const& resp) { response = resp; });
    announcer.scrape(&request, Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_scrape_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     // The announcer should have sent a UDP connection request.
    // The announcer should have sent a UDP connection request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
    let transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|
//|     // send a connection response but with an *invalid* transaction id
    // send a connection response but with an *invalid* transaction id
//|     auto buf = MessageBuffer{};
    let mut buf = MessageBuffer::new();
//|     buf.add_uint32(ConnectAction);
    buf.add_uint32(AnnouncerUdpTest::ConnectAction);
//|     buf.add_uint32(transaction_id + 1);
    buf.add_uint32(transaction_id.wrapping_add(1));
//|     buf.add_uint64(tr_rand_obj<uint64_t>());
    buf.add_uint64(tr_rand_obj::<u64>());
//|     auto response_size = std::size(buf);
    let mut response_size = buf.size();
//|     auto arr = std::array<uint8_t, 256>{};
    let mut arr = [0u8; 256];
//|     buf.to_buf(std::data(arr), response_size);
    buf.to_buf(arr.as_mut_ptr() as *mut c_void, response_size);
//|     EXPECT_FALSE(announcer->handle_message(std::data(arr), response_size, from_ptr, fromlen));
    EXPECT_FALSE!(announcer.handle_message(arr.as_ptr(), response_size, from_ptr, fromlen));
//|
//|     // send a connection response but with an *invalid* action
    // send a connection response but with an *invalid* action
//|     buf.clear();
    buf.clear();
//|     buf.add_uint32(ScrapeAction);
    buf.add_uint32(AnnouncerUdpTest::ScrapeAction);
//|     buf.add_uint32(transaction_id);
    buf.add_uint32(transaction_id);
//|     buf.add_uint64(tr_rand_obj<uint64_t>());
    buf.add_uint64(tr_rand_obj::<u64>());
//|     response_size = std::size(buf);
    response_size = buf.size();
//|     buf.to_buf(std::data(arr), response_size);
    buf.to_buf(arr.as_mut_ptr() as *mut c_void, response_size);
//|     EXPECT_FALSE(announcer->handle_message(std::data(arr), response_size, from_ptr, fromlen));
    EXPECT_FALSE!(announcer.handle_message(arr.as_ptr(), response_size, from_ptr, fromlen));
//|
//|     // but after discarding invalid messages,
    // but after discarding invalid messages,
//|     // a valid connection response should still work
    // a valid connection response should still work
//|     auto const connection_id = sendConnectionResponse(*announcer, transaction_id, from_ptr, fromlen);
    let connection_id = AnnouncerUdpTest::sendConnectionResponse(announcer, transaction_id, from_ptr, fromlen);
//|     EXPECT_NE(0, connection_id);
    EXPECT_NE!(0, connection_id);
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, canAnnounceIPv4)
//| {
TEST_F!(AnnouncerUdpTest, canAnnounceIPv4, |this| {
//|     static auto constexpr Interval = time_t{ 3600 };
    const Interval: i64 = 3600;
//|     static auto constexpr Leechers = uint32_t{ 10 };
    const Leechers: u32 = 10;
//|     static auto constexpr Seeders = uint32_t{ 20 };
    const Seeders: u32 = 20;
//|     auto const addresses = std::array<tr_socket_address, 3>{ {
    let addresses: [tr_socket_address; 3] = [
//|         { tr_address::from_string("10.10.10.5"sv).value_or(tr_address{}), tr_port::from_host(128) },
        tr_socket_address::new__2(&tr_address::from_string(sv!("10.10.10.5")).unwrap_or_default(), tr_port::from_host(128)),
//|         { tr_address::from_string("192.168.1.2"sv).value_or(tr_address{}), tr_port::from_host(2021) },
        tr_socket_address::new__2(&tr_address::from_string(sv!("192.168.1.2")).unwrap_or_default(), tr_port::from_host(2021)),
//|         { tr_address::from_string("192.168.1.3"sv).value_or(tr_address{}), tr_port::from_host(2022) },
        tr_socket_address::new__2(&tr_address::from_string(sv!("192.168.1.3")).unwrap_or_default(), tr_port::from_host(2022)),
//|     } };
    ];
//|
//|     auto request = tr_announce_request{};
    let mut request = tr_announce_request::new();
//|     request.event = TR_ANNOUNCE_EVENT_STARTED;
    request.event = TR_ANNOUNCE_EVENT_STARTED;
//|     request.port = tr_port::from_host(80);
    request.port = tr_port::from_host(80);
//|     request.key = 0xCAFE;
    request.key = 0xCAFE;
//|     request.numwant = 20;
    request.numwant = 20;
//|     request.up = 1;
    request.up = 1;
//|     request.down = 2;
    request.down = 2;
//|     request.corrupt = 3;
    request.corrupt = 3;
//|     request.leftUntilComplete = 100;
    request.leftUntilComplete = 100;
//|     request.announce_url = "https://127.0.0.1/announce"sv;
    request.announce_url = tr_interned_string::new__3(sv!("https://127.0.0.1/announce"));
//|     request.tracker_id = "fnord"s;
    request.tracker_id = b"fnord".to_vec();
//|     request.peer_id = tr_peerIdInit();
    request.peer_id = tr_peerIdInit();
//|     request.info_hash = tr_rand_obj<tr_sha1_digest_t>();
    request.info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|
//|     auto expected_response = tr_announce_response{};
    let mut expected_response = tr_announce_response::new();
//|     expected_response.info_hash = request.info_hash;
    expected_response.info_hash = request.info_hash;
//|     expected_response.did_connect = true;
    expected_response.did_connect = true;
//|     expected_response.did_timeout = false;
    expected_response.did_timeout = false;
//|     expected_response.interval = Interval;
    expected_response.interval = Interval;
//|     expected_response.min_interval = 0; // not specified in UDP announce
    expected_response.min_interval = 0; // not specified in UDP announce
//|     expected_response.seeders = Seeders;
    expected_response.seeders = Some(Seeders as i64);
//|     expected_response.leechers = Leechers;
    expected_response.leechers = Some(Leechers as i64);
//|     expected_response.downloads = std::nullopt; // not specified in UDP announce
    expected_response.downloads = None; // not specified in UDP announce
//|     expected_response.pex = std::vector<tr_pex>{ tr_pex{ addresses[0] }, tr_pex{ addresses[1] }, tr_pex{ addresses[2] } };
    expected_response.pex = vec![tr_pex::new__2(addresses[0], 0), tr_pex::new__2(addresses[1], 0), tr_pex::new__2(addresses[2], 0)];
//|     expected_response.pex6 = {};
    expected_response.pex6 = Vec::new();
//|     expected_response.errmsg = {};
    expected_response.errmsg = Vec::new();
//|     expected_response.warning = {};
    expected_response.warning = Vec::new();
//|     expected_response.tracker_id = {}; // not specified in UDP announce
    expected_response.tracker_id = Vec::new(); // not specified in UDP announce
//|     expected_response.external_ip = {};
    expected_response.external_ip = None;
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer_opt = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto const upkeep_timer = createUpkeepTimer(mediator, announcer);
    let _upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer_opt);
    let announcer = announcer_opt.as_deref_mut().unwrap();
//|
//|     auto response = std::optional<tr_announce_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_announce_response>)); // [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)
//|     announcer->announce(request, [&response](tr_announce_response const& resp) { response = resp; });
    announcer.announce(&request, Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_announce_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     // Announcer will request a connection. Verify and grant the request
    // Announcer will request a connection. Verify and grant the request
//|     auto const connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
    let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|     auto const connection_id = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
    let connection_id = AnnouncerUdpTest::sendConnectionResponse(announcer, connect_transaction_id, from_ptr, fromlen);
//|
//|     // The announcer should have sent a UDP announce request.
    // The announcer should have sent a UDP announce request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto const udp_ann_req = parseAnnounceRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen), connection_id);
    let udp_ann_req = AnnouncerUdpTest::parseAnnounceRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen), connection_id);
//|     expectEqual(request, udp_ann_req);
    AnnouncerUdpTest::expectEqual__3(&request, &udp_ann_req);
//|
//|     // Have the tracker respond to the request
    // Have the tracker respond to the request
//|     auto buf = MessageBuffer{};
    let mut buf = MessageBuffer::new();
//|     buf.add_uint32(AnnounceAction);
    buf.add_uint32(AnnouncerUdpTest::AnnounceAction);
//|     buf.add_uint32(udp_ann_req.transaction_id);
    buf.add_uint32(udp_ann_req.transaction_id);
//|     buf.add_uint32(expected_response.interval);
    buf.add_uint32(expected_response.interval as u32);
//|     buf.add_uint32(expected_response.leechers.value_or(-1));
    buf.add_uint32(expected_response.leechers.unwrap_or(-1) as u32);
//|     buf.add_uint32(expected_response.seeders.value_or(-1));
    buf.add_uint32(expected_response.seeders.unwrap_or(-1) as u32);
//|     for (auto const& [addr, port] : addresses)
//|     {
    for addr_port in addresses.iter() {
        let addr = &addr_port.address_;
        let port = addr_port.port_;
//|         // NOLINTNEXTLINE(cppcoreguidelines-pro-type-union-access)
        // NOLINTNEXTLINE(cppcoreguidelines-pro-type-union-access)
//|         buf.add(&addr.addr.addr4.s_addr, sizeof(addr.addr.addr4.s_addr));
        // SAFETY: the union holds an in_addr for an IPv4 address
        let s_addr = unsafe { addr.addr.addr4.s_addr };
        buf.add(&s_addr as *const u32 as *const c_void, std::mem::size_of::<u32>());
//|         buf.add_uint16(port.host());
        buf.add_uint16(port.host());
//|     }
    }
//|
//|     EXPECT_TRUE(announcer->handle_message(reinterpret_cast<uint8_t const*>(std::data(buf)), std::size(buf), from_ptr, fromlen));
    let response_size = buf.size();
    let mut arr = [0u8; 256];
    buf.to_buf(arr.as_mut_ptr() as *mut c_void, response_size);
    EXPECT_TRUE!(announcer.handle_message(arr.as_ptr(), response_size, from_ptr, fromlen));
//|
//|     // Confirm that announcer processed the response
    // Confirm that announcer processed the response
//|     ASSERT_TRUE(response.has_value());
    ASSERT_TRUE!(response.borrow().is_some());
//|     expectEqual(expected_response, *response);
    AnnouncerUdpTest::expectEqual__4(&expected_response, response.borrow().as_ref().unwrap());
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, canAnnounceIPv6)
//| {
TEST_F!(AnnouncerUdpTest, canAnnounceIPv6, |this| {
//|     static auto constexpr Interval = time_t{ 3600 };
    const Interval: i64 = 3600;
//|     static auto constexpr Leechers = uint32_t{ 10 };
    const Leechers: u32 = 10;
//|     static auto constexpr Seeders = uint32_t{ 20 };
    const Seeders: u32 = 20;
//|     auto const addresses = std::array<tr_socket_address, 3>{ {
    let addresses: [tr_socket_address; 3] = [
//|         { tr_address::from_string("fd12:3456:789a:1::1"sv).value_or(tr_address{}), tr_port::from_host(128) },
        tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::1")).unwrap_or_default(), tr_port::from_host(128)),
//|         { tr_address::from_string("fd12:3456:789a:1::2"sv).value_or(tr_address{}), tr_port::from_host(2021) },
        tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::2")).unwrap_or_default(), tr_port::from_host(2021)),
//|         { tr_address::from_string("fd12:3456:789a:1::3"sv).value_or(tr_address{}), tr_port::from_host(2022) },
        tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::3")).unwrap_or_default(), tr_port::from_host(2022)),
//|     } };
    ];
//|
//|     auto request = tr_announce_request{};
    let mut request = tr_announce_request::new();
//|     request.event = TR_ANNOUNCE_EVENT_STARTED;
    request.event = TR_ANNOUNCE_EVENT_STARTED;
//|     request.port = tr_port::from_host(80);
    request.port = tr_port::from_host(80);
//|     request.key = 0xCAFE;
    request.key = 0xCAFE;
//|     request.numwant = 20;
    request.numwant = 20;
//|     request.up = 1;
    request.up = 1;
//|     request.down = 2;
    request.down = 2;
//|     request.corrupt = 3;
    request.corrupt = 3;
//|     request.leftUntilComplete = 100;
    request.leftUntilComplete = 100;
//|     request.announce_url = "https://[::1]/announce"sv;
    request.announce_url = tr_interned_string::new__3(sv!("https://[::1]/announce"));
//|     request.tracker_id = "fnord"s;
    request.tracker_id = b"fnord".to_vec();
//|     request.peer_id = tr_peerIdInit();
    request.peer_id = tr_peerIdInit();
//|     request.info_hash = tr_rand_obj<tr_sha1_digest_t>();
    request.info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|
//|     auto expected_response = tr_announce_response{};
    let mut expected_response = tr_announce_response::new();
//|     expected_response.info_hash = request.info_hash;
    expected_response.info_hash = request.info_hash;
//|     expected_response.did_connect = true;
    expected_response.did_connect = true;
//|     expected_response.did_timeout = false;
    expected_response.did_timeout = false;
//|     expected_response.interval = Interval;
    expected_response.interval = Interval;
//|     expected_response.min_interval = 0; // not specified in UDP announce
    expected_response.min_interval = 0; // not specified in UDP announce
//|     expected_response.seeders = Seeders;
    expected_response.seeders = Some(Seeders as i64);
//|     expected_response.leechers = Leechers;
    expected_response.leechers = Some(Leechers as i64);
//|     expected_response.downloads = std::nullopt; // not specified in UDP announce
    expected_response.downloads = None; // not specified in UDP announce
//|     expected_response.pex = {};
    expected_response.pex = Vec::new();
//|     expected_response.pex6 = std::vector<tr_pex>{ tr_pex{ addresses[0] }, tr_pex{ addresses[1] }, tr_pex{ addresses[2] } };
    expected_response.pex6 = vec![tr_pex::new__2(addresses[0], 0), tr_pex::new__2(addresses[1], 0), tr_pex::new__2(addresses[2], 0)];
//|     expected_response.errmsg = {};
    expected_response.errmsg = Vec::new();
//|     expected_response.warning = {};
    expected_response.warning = Vec::new();
//|     expected_response.tracker_id = {}; // not specified in UDP announce
    expected_response.tracker_id = Vec::new(); // not specified in UDP announce
//|     expected_response.external_ip = {};
    expected_response.external_ip = None;
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer_opt = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto const upkeep_timer = createUpkeepTimer(mediator, announcer);
    let _upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer_opt);
    let announcer = announcer_opt.as_deref_mut().unwrap();
//|
//|     auto response = std::optional<tr_announce_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_announce_response>)); // [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)
//|     announcer->announce(request, [&response](tr_announce_response const& resp) { response = resp; });
    announcer.announce(&request, Some(Box::new({ let response = std::rc::Rc::clone(&response); move |resp: &tr_announce_response| { *response.borrow_mut() = Some(resp.clone()); } })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     // Announcer will request a connection. Verify and grant the request
    // Announcer will request a connection. Verify and grant the request
//|     auto const connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
    let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|     auto const connection_id = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
    let connection_id = AnnouncerUdpTest::sendConnectionResponse(announcer, connect_transaction_id, from_ptr, fromlen);
//|
//|     // The announcer should have sent a UDP announce request.
    // The announcer should have sent a UDP announce request.
//|     // Inspect that request for validity.
    // Inspect that request for validity.
//|     auto const udp_ann_req = parseAnnounceRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen), connection_id);
    let udp_ann_req = AnnouncerUdpTest::parseAnnounceRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen), connection_id);
//|     expectEqual(request, udp_ann_req);
    AnnouncerUdpTest::expectEqual__3(&request, &udp_ann_req);
//|
//|     // Have the tracker respond to the request
    // Have the tracker respond to the request
//|     auto buf = MessageBuffer{};
    let mut buf = MessageBuffer::new();
//|     buf.add_uint32(AnnounceAction);
    buf.add_uint32(AnnouncerUdpTest::AnnounceAction);
//|     buf.add_uint32(udp_ann_req.transaction_id);
    buf.add_uint32(udp_ann_req.transaction_id);
//|     buf.add_uint32(expected_response.interval);
    buf.add_uint32(expected_response.interval as u32);
//|     buf.add_uint32(expected_response.leechers.value_or(-1));
    buf.add_uint32(expected_response.leechers.unwrap_or(-1) as u32);
//|     buf.add_uint32(expected_response.seeders.value_or(-1));
    buf.add_uint32(expected_response.seeders.unwrap_or(-1) as u32);
//|     for (auto const& [addr, port] : addresses)
//|     {
    for addr_port in addresses.iter() {
        let addr = &addr_port.address_;
        let port = addr_port.port_;
//|         // NOLINTNEXTLINE(cppcoreguidelines-pro-type-union-access)
        // NOLINTNEXTLINE(cppcoreguidelines-pro-type-union-access)
//|         buf.add(&addr.addr.addr6.s6_addr, sizeof(addr.addr.addr6.s6_addr));
        // SAFETY: the union holds an in6_addr for an IPv6 address
        let s6_addr = unsafe { addr.addr.addr6.s6_addr };
        buf.add(s6_addr.as_ptr() as *const c_void, s6_addr.len());
//|         buf.add_uint16(port.host());
        buf.add_uint16(port.host());
//|     }
    }
//|
//|     EXPECT_TRUE(announcer->handle_message(reinterpret_cast<uint8_t const*>(std::data(buf)), std::size(buf), from_ptr, fromlen));
    let response_size = buf.size();
    let mut arr = [0u8; 256];
    buf.to_buf(arr.as_mut_ptr() as *mut c_void, response_size);
    EXPECT_TRUE!(announcer.handle_message(arr.as_ptr(), response_size, from_ptr, fromlen));
//|
//|     // Confirm that announcer processed the response
    // Confirm that announcer processed the response
//|     ASSERT_TRUE(response.has_value());
    ASSERT_TRUE!(response.borrow().is_some());
//|     expectEqual(expected_response, *response);
    AnnouncerUdpTest::expectEqual__4(&expected_response, response.borrow().as_ref().unwrap());
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, canAnnounceDualStack)
//| {
TEST_F!(AnnouncerUdpTest, canAnnounceDualStack, |this| {
//|     static auto constexpr Interval = time_t{ 3600 };
    const Interval: i64 = 3600;
//|     static auto constexpr Leechers = uint32_t{ 10 };
    const Leechers: u32 = 10;
//|     static auto constexpr Seeders = uint32_t{ 20 };
    const Seeders: u32 = 20;
//|     auto const addresses = std::array{
//|         std::array<tr_socket_address, 3>{ {
//|             { tr_address::from_string("10.10.10.5"sv).value_or(tr_address{}), tr_port::from_host(128) },
//|             { tr_address::from_string("192.168.1.2"sv).value_or(tr_address{}), tr_port::from_host(2021) },
//|             { tr_address::from_string("192.168.1.3"sv).value_or(tr_address{}), tr_port::from_host(2022) },
//|         } },
//|         std::array<tr_socket_address, 3>{ {
//|             { tr_address::from_string("fd12:3456:789a:1::1"sv).value_or(tr_address{}), tr_port::from_host(128) },
//|             { tr_address::from_string("fd12:3456:789a:1::2"sv).value_or(tr_address{}), tr_port::from_host(2021) },
//|             { tr_address::from_string("fd12:3456:789a:1::3"sv).value_or(tr_address{}), tr_port::from_host(2022) },
//|         } },
//|     };
    let addresses: [[tr_socket_address; 3]; 2] = [
        [
            tr_socket_address::new__2(&tr_address::from_string(sv!("10.10.10.5")).unwrap_or_default(), tr_port::from_host(128)),
            tr_socket_address::new__2(&tr_address::from_string(sv!("192.168.1.2")).unwrap_or_default(), tr_port::from_host(2021)),
            tr_socket_address::new__2(&tr_address::from_string(sv!("192.168.1.3")).unwrap_or_default(), tr_port::from_host(2022)),
        ],
        [
            tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::1")).unwrap_or_default(), tr_port::from_host(128)),
            tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::2")).unwrap_or_default(), tr_port::from_host(2021)),
            tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::3")).unwrap_or_default(), tr_port::from_host(2022)),
        ],
    ];
//|
//|     auto request = tr_announce_request{};
    let mut request = tr_announce_request::new();
//|     request.event = TR_ANNOUNCE_EVENT_STARTED;
    request.event = TR_ANNOUNCE_EVENT_STARTED;
//|     request.port = tr_port::from_host(80);
    request.port = tr_port::from_host(80);
//|     request.key = 0xCAFE;
    request.key = 0xCAFE;
//|     request.numwant = 20;
    request.numwant = 20;
//|     request.up = 1;
    request.up = 1;
//|     request.down = 2;
    request.down = 2;
//|     request.corrupt = 3;
    request.corrupt = 3;
//|     request.leftUntilComplete = 100;
    request.leftUntilComplete = 100;
//|     request.announce_url = "https://localhost/announce"sv;
    request.announce_url = tr_interned_string::new__3(sv!("https://localhost/announce"));
//|     request.tracker_id = "fnord"s;
    request.tracker_id = b"fnord".to_vec();
//|     request.peer_id = tr_peerIdInit();
    request.peer_id = tr_peerIdInit();
//|     request.info_hash = tr_rand_obj<tr_sha1_digest_t>();
    request.info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|
//|     auto expected_responses = std::array<tr_announce_response, NUM_TR_AF_INET_TYPES>{};
    let mut expected_responses: Vec<tr_announce_response> = (0..NUM_TR_AF_INET_TYPES.0).map(|_| tr_announce_response::new()).collect();
//|     for (auto& expected_response : expected_responses)
//|     {
    for expected_response in expected_responses.iter_mut() {
//|         expected_response.info_hash = request.info_hash;
        expected_response.info_hash = request.info_hash;
//|         expected_response.did_connect = true;
        expected_response.did_connect = true;
//|         expected_response.did_timeout = false;
        expected_response.did_timeout = false;
//|         expected_response.interval = Interval;
        expected_response.interval = Interval;
//|         expected_response.min_interval = 0; // not specified in UDP announce
        expected_response.min_interval = 0; // not specified in UDP announce
//|         expected_response.seeders = Seeders;
        expected_response.seeders = Some(Seeders as i64);
//|         expected_response.leechers = Leechers;
        expected_response.leechers = Some(Leechers as i64);
//|         expected_response.downloads = std::nullopt; // not specified in UDP announce
        expected_response.downloads = None; // not specified in UDP announce
//|         expected_response.errmsg = {};
        expected_response.errmsg = Vec::new();
//|         expected_response.warning = {};
        expected_response.warning = Vec::new();
//|         expected_response.tracker_id = {}; // not specified in UDP announce
        expected_response.tracker_id = Vec::new(); // not specified in UDP announce
//|         expected_response.external_ip = {};
        expected_response.external_ip = None;
//|     }
    }
//|     expected_responses[TR_AF_INET].pex = std::vector<tr_pex>{
//|         tr_pex{ addresses[TR_AF_INET][0] },
//|         tr_pex{ addresses[TR_AF_INET][1] },
//|         tr_pex{ addresses[TR_AF_INET][2] },
//|     };
    expected_responses[TR_AF_INET.0 as usize].pex = vec![
        tr_pex::new__2(addresses[TR_AF_INET.0 as usize][0].clone(), 0),
        tr_pex::new__2(addresses[TR_AF_INET.0 as usize][1].clone(), 0),
        tr_pex::new__2(addresses[TR_AF_INET.0 as usize][2].clone(), 0),
    ];
//|     expected_responses[TR_AF_INET6].pex6 = std::vector<tr_pex>{
//|         tr_pex{ addresses[TR_AF_INET6][0] },
//|         tr_pex{ addresses[TR_AF_INET6][1] },
//|         tr_pex{ addresses[TR_AF_INET6][2] },
//|     };
    expected_responses[TR_AF_INET6.0 as usize].pex6 = vec![
        tr_pex::new__2(addresses[TR_AF_INET6.0 as usize][0].clone(), 0),
        tr_pex::new__2(addresses[TR_AF_INET6.0 as usize][1].clone(), 0),
        tr_pex::new__2(addresses[TR_AF_INET6.0 as usize][2].clone(), 0),
    ];
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto const upkeep_timer = createUpkeepTimer(mediator, announcer);
    let upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer);
//|
//|     auto response = std::optional<tr_announce_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_announce_response>));
//|     announcer->announce(request, [&response](tr_announce_response const& resp) { response = resp; });
    let response_cb = response.clone();
    announcer.as_mut().unwrap().announce(&request, Some(Box::new(move |resp: &tr_announce_response| {
        *response_cb.borrow_mut() = Some(resp.clone());
    })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     auto connection_ids = std::array<tau_connection_t, NUM_TR_AF_INET_TYPES>{};
    let mut connection_ids: Vec<tau_connection_t> = vec![0; NUM_TR_AF_INET_TYPES.0 as usize];
//|     for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    let mut i: u8 = 0;
    while i < NUM_TR_AF_INET_TYPES.0 {
//|         // Announcer will request a connection. Verify and grant the request
//|         auto const connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
        let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|         auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
        // SAFETY: from_ptr points at a live sockaddr_storage owned by the test, set by the mediator
        let ipp = tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize;
//|         connection_ids[ipp] = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
        connection_ids[ipp] = AnnouncerUdpTest::sendConnectionResponse(announcer.as_deref_mut().unwrap(), connect_transaction_id, from_ptr, fromlen);
//|     }
        i += 1;
    }
//|
//|     for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    i = 0;
    while i < NUM_TR_AF_INET_TYPES.0 {
//|         response.reset();
        *response.borrow_mut() = None;
//|
//|         // The announcer should have sent a UDP announce request.
//|         // Inspect that request for validity.
//|         auto const data = waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen);
        let data = AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen);
//|         auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
        // SAFETY: from_ptr points at a live sockaddr_storage owned by the test, set by the mediator
        let ipp = tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize;
//|         auto const udp_ann_req = parseAnnounceRequest(data, connection_ids[ipp]);
        let udp_ann_req = AnnouncerUdpTest::parseAnnounceRequest(&data, connection_ids[ipp]);
//|         expectEqual(request, udp_ann_req);
        AnnouncerUdpTest::expectEqual__3(&request, &udp_ann_req);
//|
//|         // Have the tracker respond to the request
//|         auto const& expected_response = expected_responses[ipp];
        let expected_response = &expected_responses[ipp];
//|         auto buf = MessageBuffer{};
        let mut buf = MessageBuffer::new();
//|         buf.add_uint32(AnnounceAction);
        buf.add_uint32(AnnouncerUdpTest::AnnounceAction);
//|         buf.add_uint32(udp_ann_req.transaction_id);
        buf.add_uint32(udp_ann_req.transaction_id);
//|         buf.add_uint32(expected_response.interval);
        buf.add_uint32(expected_response.interval as u32);
//|         buf.add_uint32(expected_response.leechers.value_or(-1));
        buf.add_uint32(expected_response.leechers.unwrap_or(-1) as u32);
//|         buf.add_uint32(expected_response.seeders.value_or(-1));
        buf.add_uint32(expected_response.seeders.unwrap_or(-1) as u32);
//|         for (auto const& [addr, port] : addresses[ipp])
//|         {
        for socket_addr in addresses[ipp].iter() {
            let addr = &socket_addr.address_;
            let port = socket_addr.port_;
//|             if (ipp == TR_AF_INET)
//|             {
            if ipp == TR_AF_INET.0 as usize {
//|                 // NOLINTNEXTLINE(cppcoreguidelines-pro-type-union-access)
//|                 buf.add(&addr.addr.addr4.s_addr, sizeof(addr.addr.addr4.s_addr));
                // SAFETY: reading the address bytes of the in_addr union member that the test just filled as IPv4
                let bytes = unsafe { addr.addr.addr4.s_addr }.to_ne_bytes();
                buf.add(bytes.as_ptr() as *const c_void, bytes.len());
//|             }
//|             else
//|             {
            } else {
//|                 // NOLINTNEXTLINE(cppcoreguidelines-pro-type-union-access)
//|                 buf.add(&addr.addr.addr6.s6_addr, sizeof(addr.addr.addr6.s6_addr));
                // SAFETY: reading the address bytes of the in6_addr union member that the test just filled as IPv6
                let bytes = unsafe { addr.addr.addr6.s6_addr };
                buf.add(bytes.as_ptr() as *const c_void, bytes.len());
//|             }
            }
//|             buf.add_uint16(port.host());
            buf.add_uint16(port.host());
//|         }
        }
//|
//|         EXPECT_TRUE(
//|             announcer->handle_message(reinterpret_cast<uint8_t const*>(std::data(buf)), std::size(buf), from_ptr, fromlen));
        EXPECT_TRUE!(announcer.as_deref_mut().unwrap().handle_message(buf.data(), buf.size(), from_ptr, fromlen));
//|
//|         // Confirm that announcer processed the response
//|         ASSERT_TRUE(response.has_value());
        ASSERT_TRUE!(response.borrow().is_some());
//|         expectEqual(expected_response, *response);
        let resp = response.borrow().clone().unwrap();
        AnnouncerUdpTest::expectEqual__4(expected_response, &resp);
//|     }
        i += 1;
    }
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, announceDualStackOnlyIPv4Successful)
//| {
TEST_F!(AnnouncerUdpTest, announceDualStackOnlyIPv4Successful, |this| {
//|     static auto constexpr Interval = time_t{ 3600 };
    const Interval: i64 = 3600;
//|     static auto constexpr Leechers = uint32_t{ 10 };
    const Leechers: u32 = 10;
//|     static auto constexpr Seeders = uint32_t{ 20 };
    const Seeders: u32 = 20;
//|     auto const addresses = std::array<tr_socket_address, 3>{ {
//|         { tr_address::from_string("10.10.10.5"sv).value_or(tr_address{}), tr_port::from_host(128) },
//|         { tr_address::from_string("192.168.1.2"sv).value_or(tr_address{}), tr_port::from_host(2021) },
//|         { tr_address::from_string("192.168.1.3"sv).value_or(tr_address{}), tr_port::from_host(2022) },
//|     } };
    let addresses: [tr_socket_address; 3] = [
        tr_socket_address::new__2(&tr_address::from_string(sv!("10.10.10.5")).unwrap_or_default(), tr_port::from_host(128)),
        tr_socket_address::new__2(&tr_address::from_string(sv!("192.168.1.2")).unwrap_or_default(), tr_port::from_host(2021)),
        tr_socket_address::new__2(&tr_address::from_string(sv!("192.168.1.3")).unwrap_or_default(), tr_port::from_host(2022)),
    ];
//|
//|     auto request = tr_announce_request{};
    let mut request = tr_announce_request::new();
//|     request.event = TR_ANNOUNCE_EVENT_STARTED;
    request.event = TR_ANNOUNCE_EVENT_STARTED;
//|     request.port = tr_port::from_host(80);
    request.port = tr_port::from_host(80);
//|     request.key = 0xCAFE;
    request.key = 0xCAFE;
//|     request.numwant = 20;
    request.numwant = 20;
//|     request.up = 1;
    request.up = 1;
//|     request.down = 2;
    request.down = 2;
//|     request.corrupt = 3;
    request.corrupt = 3;
//|     request.leftUntilComplete = 100;
    request.leftUntilComplete = 100;
//|     request.announce_url = "https://localhost/announce"sv;
    request.announce_url = tr_interned_string::new__3(sv!("https://localhost/announce"));
//|     request.tracker_id = "fnord"s;
    request.tracker_id = b"fnord".to_vec();
//|     request.peer_id = tr_peerIdInit();
    request.peer_id = tr_peerIdInit();
//|     request.info_hash = tr_rand_obj<tr_sha1_digest_t>();
    request.info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|
//|     auto expected_response = tr_announce_response{};
    let mut expected_response = tr_announce_response::new();
//|     expected_response.info_hash = request.info_hash;
    expected_response.info_hash = request.info_hash;
//|     expected_response.did_connect = true;
    expected_response.did_connect = true;
//|     expected_response.did_timeout = false;
    expected_response.did_timeout = false;
//|     expected_response.interval = Interval;
    expected_response.interval = Interval;
//|     expected_response.min_interval = 0; // not specified in UDP announce
    expected_response.min_interval = 0; // not specified in UDP announce
//|     expected_response.seeders = Seeders;
    expected_response.seeders = Some(Seeders as i64);
//|     expected_response.leechers = Leechers;
    expected_response.leechers = Some(Leechers as i64);
//|     expected_response.downloads = std::nullopt; // not specified in UDP announce
    expected_response.downloads = None; // not specified in UDP announce
//|     expected_response.pex = std::vector<tr_pex>{ tr_pex{ addresses[0] }, tr_pex{ addresses[1] }, tr_pex{ addresses[2] } };
    expected_response.pex = vec![
        tr_pex::new__2(addresses[0].clone(), 0),
        tr_pex::new__2(addresses[1].clone(), 0),
        tr_pex::new__2(addresses[2].clone(), 0),
    ];
//|     expected_response.pex6 = {};
    expected_response.pex6 = Vec::new();
//|     expected_response.errmsg = {};
    expected_response.errmsg = Vec::new();
//|     expected_response.warning = {};
    expected_response.warning = Vec::new();
//|     expected_response.tracker_id = {}; // not specified in UDP announce
    expected_response.tracker_id = Vec::new(); // not specified in UDP announce
//|     expected_response.external_ip = {};
    expected_response.external_ip = None;
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto const upkeep_timer = createUpkeepTimer(mediator, announcer);
    let upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer);
//|
//|     auto response = std::optional<tr_announce_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_announce_response>));
//|     announcer->announce(request, [&response](tr_announce_response const& resp) { response = resp; });
    let response_cb = response.clone();
    announcer.as_mut().unwrap().announce(&request, Some(Box::new(move |resp: &tr_announce_response| {
        *response_cb.borrow_mut() = Some(resp.clone());
    })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     auto connection_ids = std::array<tau_connection_t, NUM_TR_AF_INET_TYPES>{};
    let mut connection_ids: Vec<tau_connection_t> = vec![0; NUM_TR_AF_INET_TYPES.0 as usize];
//|     for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    let mut i: u8 = 0;
    while i < NUM_TR_AF_INET_TYPES.0 {
//|         // Announcer will request a connection. Verify and grant the request
//|         auto const connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
        let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|         auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
        // SAFETY: from_ptr points at a live sockaddr_storage owned by the test, set by the mediator
        let ipp = tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize;
//|         connection_ids[ipp] = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
        connection_ids[ipp] = AnnouncerUdpTest::sendConnectionResponse(announcer.as_deref_mut().unwrap(), connect_transaction_id, from_ptr, fromlen);
//|     }
        i += 1;
    }
//|
//|     for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    i = 0;
    while i < NUM_TR_AF_INET_TYPES.0 {
//|         response.reset();
        *response.borrow_mut() = None;
//|
//|         // The announcer should have sent a UDP announce request.
//|         // Inspect that request for validity.
//|         auto const data = waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen);
        let data = AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen);
//|         auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
        // SAFETY: from_ptr points at a live sockaddr_storage owned by the test, set by the mediator
        let ipp = tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize;
//|         auto const udp_ann_req = parseAnnounceRequest(data, connection_ids[ipp]);
        let udp_ann_req = AnnouncerUdpTest::parseAnnounceRequest(&data, connection_ids[ipp]);
//|         expectEqual(request, udp_ann_req);
        AnnouncerUdpTest::expectEqual__3(&request, &udp_ann_req);
//|
//|         // Have the tracker respond to the request
//|         if (ipp == TR_AF_INET)
//|         {
        if ipp == TR_AF_INET.0 as usize {
//|             auto buf = MessageBuffer{};
            let mut buf = MessageBuffer::new();
//|             buf.add_uint32(AnnounceAction);
            buf.add_uint32(AnnouncerUdpTest::AnnounceAction);
//|             buf.add_uint32(udp_ann_req.transaction_id);
            buf.add_uint32(udp_ann_req.transaction_id);
//|             buf.add_uint32(expected_response.interval);
            buf.add_uint32(expected_response.interval as u32);
//|             buf.add_uint32(expected_response.leechers.value_or(-1));
            buf.add_uint32(expected_response.leechers.unwrap_or(-1) as u32);
//|             buf.add_uint32(expected_response.seeders.value_or(-1));
            buf.add_uint32(expected_response.seeders.unwrap_or(-1) as u32);
//|             for (auto const& [addr, port] : addresses)
//|             {
            for socket_addr in addresses.iter() {
                let addr = &socket_addr.address_;
                let port = socket_addr.port_;
//|                 // NOLINTNEXTLINE(cppcoreguidelines-pro-type-union-access)
//|                 buf.add(&addr.addr.addr4.s_addr, sizeof(addr.addr.addr4.s_addr));
                // SAFETY: reading the address bytes of the in_addr union member that the test just filled as IPv4
                let bytes = unsafe { addr.addr.addr4.s_addr }.to_ne_bytes();
                buf.add(bytes.as_ptr() as *const c_void, bytes.len());
//|                 buf.add_uint16(port.host());
                buf.add_uint16(port.host());
//|             }
            }
//|
//|             EXPECT_TRUE(
//|                 announcer->handle_message(reinterpret_cast<uint8_t const*>(std::data(buf)), std::size(buf), from_ptr, fromlen));
            EXPECT_TRUE!(announcer.as_deref_mut().unwrap().handle_message(buf.data(), buf.size(), from_ptr, fromlen));
//|         }
        }
//|         else
//|         {
        else {
//|             EXPECT_TRUE(sendError(*announcer, udp_ann_req.transaction_id, "Failed"sv, from_ptr, fromlen));
            EXPECT_TRUE!(AnnouncerUdpTest::sendError(announcer.as_deref_mut().unwrap(), udp_ann_req.transaction_id, sv!("Failed"), from_ptr, fromlen));
//|         }
        }
//|
//|         // Failed responses won't be processed if one of the other announce requests succeeded
//|         EXPECT_TRUE(ipp == TR_AF_INET6 ? !response.has_value() : response.has_value());
        let has_response = response.borrow().is_some();
        EXPECT_TRUE!(if ipp == TR_AF_INET6.0 as usize { !has_response } else { has_response });
//|         if (response)
//|         {
        if response.borrow().is_some() {
//|             expectEqual(expected_response, *response);
            let resp = response.borrow().clone().unwrap();
            AnnouncerUdpTest::expectEqual__4(&expected_response, &resp);
//|         }
        }
//|     }
        i += 1;
    }
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, announceDualStackOnlyIPv6Successful)
//| {
TEST_F!(AnnouncerUdpTest, announceDualStackOnlyIPv6Successful, |this| {
//|     static auto constexpr Interval = time_t{ 3600 };
    const Interval: i64 = 3600;
//|     static auto constexpr Leechers = uint32_t{ 10 };
    const Leechers: u32 = 10;
//|     static auto constexpr Seeders = uint32_t{ 20 };
    const Seeders: u32 = 20;
//|     auto const addresses = std::array<tr_socket_address, 3>{ {
//|         { tr_address::from_string("fd12:3456:789a:1::1"sv).value_or(tr_address{}), tr_port::from_host(128) },
//|         { tr_address::from_string("fd12:3456:789a:1::2"sv).value_or(tr_address{}), tr_port::from_host(2021) },
//|         { tr_address::from_string("fd12:3456:789a:1::3"sv).value_or(tr_address{}), tr_port::from_host(2022) },
//|     } };
    let addresses: [tr_socket_address; 3] = [
        tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::1")).unwrap_or_default(), tr_port::from_host(128)),
        tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::2")).unwrap_or_default(), tr_port::from_host(2021)),
        tr_socket_address::new__2(&tr_address::from_string(sv!("fd12:3456:789a:1::3")).unwrap_or_default(), tr_port::from_host(2022)),
    ];
//|
//|     auto request = tr_announce_request{};
    let mut request = tr_announce_request::new();
//|     request.event = TR_ANNOUNCE_EVENT_STARTED;
    request.event = TR_ANNOUNCE_EVENT_STARTED;
//|     request.port = tr_port::from_host(80);
    request.port = tr_port::from_host(80);
//|     request.key = 0xCAFE;
    request.key = 0xCAFE;
//|     request.numwant = 20;
    request.numwant = 20;
//|     request.up = 1;
    request.up = 1;
//|     request.down = 2;
    request.down = 2;
//|     request.corrupt = 3;
    request.corrupt = 3;
//|     request.leftUntilComplete = 100;
    request.leftUntilComplete = 100;
//|     request.announce_url = "https://localhost/announce"sv;
    request.announce_url = tr_interned_string::new__3(sv!("https://localhost/announce"));
//|     request.tracker_id = "fnord"s;
    request.tracker_id = b"fnord".to_vec();
//|     request.peer_id = tr_peerIdInit();
    request.peer_id = tr_peerIdInit();
//|     request.info_hash = tr_rand_obj<tr_sha1_digest_t>();
    request.info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|
//|     auto expected_response = tr_announce_response{};
    let mut expected_response = tr_announce_response::new();
//|     expected_response.info_hash = request.info_hash;
    expected_response.info_hash = request.info_hash;
//|     expected_response.did_connect = true;
    expected_response.did_connect = true;
//|     expected_response.did_timeout = false;
    expected_response.did_timeout = false;
//|     expected_response.interval = Interval;
    expected_response.interval = Interval;
//|     expected_response.min_interval = 0; // not specified in UDP announce
    expected_response.min_interval = 0; // not specified in UDP announce
//|     expected_response.seeders = Seeders;
    expected_response.seeders = Some(Seeders as i64);
//|     expected_response.leechers = Leechers;
    expected_response.leechers = Some(Leechers as i64);
//|     expected_response.downloads = std::nullopt; // not specified in UDP announce
    expected_response.downloads = None; // not specified in UDP announce
//|     expected_response.pex = {};
    expected_response.pex = Vec::new();
//|     expected_response.pex6 = std::vector<tr_pex>{ tr_pex{ addresses[0] }, tr_pex{ addresses[1] }, tr_pex{ addresses[2] } };
    expected_response.pex6 = vec![
        tr_pex::new__2(addresses[0].clone(), 0),
        tr_pex::new__2(addresses[1].clone(), 0),
        tr_pex::new__2(addresses[2].clone(), 0),
    ];
//|     expected_response.errmsg = {};
    expected_response.errmsg = Vec::new();
//|     expected_response.warning = {};
    expected_response.warning = Vec::new();
//|     expected_response.tracker_id = {}; // not specified in UDP announce
    expected_response.tracker_id = Vec::new(); // not specified in UDP announce
//|     expected_response.external_ip = {};
    expected_response.external_ip = None;
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto const upkeep_timer = createUpkeepTimer(mediator, announcer);
    let upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer);
//|
//|     auto response = std::optional<tr_announce_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_announce_response>));
//|     announcer->announce(request, [&response](tr_announce_response const& resp) { response = resp; });
    let response_cb = response.clone();
    announcer.as_mut().unwrap().announce(&request, Some(Box::new(move |resp: &tr_announce_response| {
        *response_cb.borrow_mut() = Some(resp.clone());
    })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     auto connection_ids = std::array<tau_connection_t, NUM_TR_AF_INET_TYPES>{};
    let mut connection_ids: Vec<tau_connection_t> = vec![0; NUM_TR_AF_INET_TYPES.0 as usize];
//|     for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    let mut i: u8 = 0;
    while i < NUM_TR_AF_INET_TYPES.0 {
//|         // Announcer will request a connection. Verify and grant the request
//|         auto const connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
        let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|         auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
        // SAFETY: from_ptr points at a live sockaddr_storage owned by the test, set by the mediator
        let ipp = tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize;
//|         connection_ids[ipp] = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
        connection_ids[ipp] = AnnouncerUdpTest::sendConnectionResponse(announcer.as_deref_mut().unwrap(), connect_transaction_id, from_ptr, fromlen);
//|     }
        i += 1;
    }
//|
//|     for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    i = 0;
    while i < NUM_TR_AF_INET_TYPES.0 {
//|         response.reset();
        *response.borrow_mut() = None;
//|
//|         // The announcer should have sent a UDP announce request.
//|         // Inspect that request for validity.
//|         auto const data = waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen);
        let data = AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen);
//|         auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
        // SAFETY: from_ptr points at a live sockaddr_storage owned by the test, set by the mediator
        let ipp = tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize;
//|         auto const udp_ann_req = parseAnnounceRequest(data, connection_ids[ipp]);
        let udp_ann_req = AnnouncerUdpTest::parseAnnounceRequest(&data, connection_ids[ipp]);
//|         expectEqual(request, udp_ann_req);
        AnnouncerUdpTest::expectEqual__3(&request, &udp_ann_req);
//|
//|         // Have the tracker respond to the request
//|         if (ipp == TR_AF_INET6)
//|         {
        if ipp == TR_AF_INET6.0 as usize {
//|             auto buf = MessageBuffer{};
            let mut buf = MessageBuffer::new();
//|             buf.add_uint32(AnnounceAction);
            buf.add_uint32(AnnouncerUdpTest::AnnounceAction);
//|             buf.add_uint32(udp_ann_req.transaction_id);
            buf.add_uint32(udp_ann_req.transaction_id);
//|             buf.add_uint32(expected_response.interval);
            buf.add_uint32(expected_response.interval as u32);
//|             buf.add_uint32(expected_response.leechers.value_or(-1));
            buf.add_uint32(expected_response.leechers.unwrap_or(-1) as u32);
//|             buf.add_uint32(expected_response.seeders.value_or(-1));
            buf.add_uint32(expected_response.seeders.unwrap_or(-1) as u32);
//|             for (auto const& [addr, port] : addresses)
//|             {
            for socket_addr in addresses.iter() {
                let addr = &socket_addr.address_;
                let port = socket_addr.port_;
//|                 // NOLINTNEXTLINE(cppcoreguidelines-pro-type-union-access)
//|                 buf.add(&addr.addr.addr6.s6_addr, sizeof(addr.addr.addr6.s6_addr));
                // SAFETY: reading the address bytes of the in6_addr union member that the test just filled as IPv6
                let bytes = unsafe { addr.addr.addr6.s6_addr };
                buf.add(bytes.as_ptr() as *const c_void, bytes.len());
//|                 buf.add_uint16(port.host());
                buf.add_uint16(port.host());
//|             }
            }
//|
//|             EXPECT_TRUE(
//|                 announcer->handle_message(reinterpret_cast<uint8_t const*>(std::data(buf)), std::size(buf), from_ptr, fromlen));
            EXPECT_TRUE!(announcer.as_deref_mut().unwrap().handle_message(buf.data(), buf.size(), from_ptr, fromlen));
//|         }
        }
//|         else
//|         {
        else {
//|             EXPECT_TRUE(sendError(*announcer, udp_ann_req.transaction_id, "Failed"sv, from_ptr, fromlen));
            EXPECT_TRUE!(AnnouncerUdpTest::sendError(announcer.as_deref_mut().unwrap(), udp_ann_req.transaction_id, sv!("Failed"), from_ptr, fromlen));
//|         }
        }
//|
//|         // Failed responses won't be processed if one of the other announce requests succeeded
//|         EXPECT_TRUE(ipp == TR_AF_INET ? !response.has_value() : response.has_value());
        let has_response = response.borrow().is_some();
        EXPECT_TRUE!(if ipp == TR_AF_INET.0 as usize { !has_response } else { has_response });
//|         if (response)
//|         {
        if response.borrow().is_some() {
//|             expectEqual(expected_response, *response);
            let resp = response.borrow().clone().unwrap();
            AnnouncerUdpTest::expectEqual__4(&expected_response, &resp);
//|         }
        }
//|     }
        i += 1;
    }
//| }
});
//|
//| TEST_F(AnnouncerUdpTest, announceDualStackNoneSuccessful)
//| {
TEST_F!(AnnouncerUdpTest, announceDualStackNoneSuccessful, |this| {
//|     auto request = tr_announce_request{};
    let mut request = tr_announce_request::new();
//|     request.event = TR_ANNOUNCE_EVENT_STARTED;
    request.event = TR_ANNOUNCE_EVENT_STARTED;
//|     request.port = tr_port::from_host(80);
    request.port = tr_port::from_host(80);
//|     request.key = 0xCAFE;
    request.key = 0xCAFE;
//|     request.numwant = 20;
    request.numwant = 20;
//|     request.up = 1;
    request.up = 1;
//|     request.down = 2;
    request.down = 2;
//|     request.corrupt = 3;
    request.corrupt = 3;
//|     request.leftUntilComplete = 100;
    request.leftUntilComplete = 100;
//|     request.announce_url = "https://localhost/announce"sv;
    request.announce_url = tr_interned_string::new__3(sv!("https://localhost/announce"));
//|     request.tracker_id = "fnord"s;
    request.tracker_id = b"fnord".to_vec();
//|     request.peer_id = tr_peerIdInit();
    request.peer_id = tr_peerIdInit();
//|     request.info_hash = tr_rand_obj<tr_sha1_digest_t>();
    request.info_hash = tr_rand_obj::<tr_sha1_digest_t>();
//|
//|     auto expected_response = tr_announce_response{};
    let mut expected_response = tr_announce_response::new();
//|     expected_response.info_hash = request.info_hash;
    expected_response.info_hash = request.info_hash;
//|     expected_response.did_connect = true;
    expected_response.did_connect = true;
//|     expected_response.did_timeout = false;
    expected_response.did_timeout = false;
//|     expected_response.interval = {};
    expected_response.interval = 0;
//|     expected_response.min_interval = 0; // not specified in UDP announce
    expected_response.min_interval = 0; // not specified in UDP announce
//|     expected_response.seeders = {};
    expected_response.seeders = None;
//|     expected_response.leechers = {};
    expected_response.leechers = None;
//|     expected_response.downloads = std::nullopt; // not specified in UDP announce
    expected_response.downloads = None; // not specified in UDP announce
//|     expected_response.pex = {};
    expected_response.pex = Vec::new();
//|     expected_response.pex6 = {};
    expected_response.pex6 = Vec::new();
//|     expected_response.errmsg = "Failed"s;
    expected_response.errmsg = b"Failed".to_vec();
//|     expected_response.warning = {};
    expected_response.warning = Vec::new();
//|     expected_response.tracker_id = {}; // not specified in UDP announce
    expected_response.tracker_id = Vec::new(); // not specified in UDP announce
//|     expected_response.external_ip = {};
    expected_response.external_ip = None;
//|
//|     // build the announcer
    // build the announcer
//|     auto mediator = MockMediator{};
    let mut mediator = AnnouncerUdpTest__MockMediator::new();
//|     auto announcer = tr_announcer_udp::create(mediator);
    let mut announcer = <dyn tr_announcer_udp>::create(&mut mediator);
//|     auto const upkeep_timer = createUpkeepTimer(mediator, announcer);
    let upkeep_timer = AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer);
//|
//|     auto response = std::optional<tr_announce_response>{};
    let response = std::rc::Rc::new(std::cell::RefCell::new(None::<tr_announce_response>));
//|     announcer->announce(request, [&response](tr_announce_response const& resp) { response = resp; });
    let response_cb = response.clone();
    announcer.as_mut().unwrap().announce(&request, Some(Box::new(move |resp: &tr_announce_response| {
        *response_cb.borrow_mut() = Some(resp.clone());
    })));
//|
//|     auto from = sockaddr_storage{};
    // SAFETY: all-zero bytes are the value of sockaddr_storage{}
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto* const from_ptr = reinterpret_cast<struct sockaddr*>(&from);
    let from_ptr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto fromlen = socklen_t{};
    let mut fromlen: libc::socklen_t = 0;
//|
//|     auto connection_ids = std::array<tau_connection_t, NUM_TR_AF_INET_TYPES>{};
    let mut connection_ids: Vec<tau_connection_t> = vec![0; NUM_TR_AF_INET_TYPES.0 as usize];
//|     for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    let mut i: u8 = 0;
    while i < NUM_TR_AF_INET_TYPES.0 {
//|         // Announcer will request a connection. Verify and grant the request
//|         auto const connect_transaction_id = parseConnectionRequest(waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen));
        let connect_transaction_id = AnnouncerUdpTest::parseConnectionRequest(&AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen));
//|         auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
        // SAFETY: from_ptr points at a live sockaddr_storage owned by the test, set by the mediator
        let ipp = tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize;
//|         connection_ids[ipp] = sendConnectionResponse(*announcer, connect_transaction_id, from_ptr, fromlen);
        connection_ids[ipp] = AnnouncerUdpTest::sendConnectionResponse(announcer.as_deref_mut().unwrap(), connect_transaction_id, from_ptr, fromlen);
//|     }
        i += 1;
    }
//|
//|     for (uint8_t i = 0U; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
    i = 0;
    while i < NUM_TR_AF_INET_TYPES.0 {
//|         auto const received_response = response.has_value();
        let received_response = response.borrow().is_some();
//|
//|         // The announcer should have sent a UDP announce request.
//|         // Inspect that request for validity.
//|         auto const data = waitForAnnouncerToSendMessage(mediator, from_ptr, &fromlen);
        let data = AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen);
//|         auto const ipp = tr_af_to_ip_protocol(from_ptr->sa_family);
        // SAFETY: from_ptr points at a live sockaddr_storage owned by the test, set by the mediator
        let ipp = tr_af_to_ip_protocol(unsafe { (*from_ptr).sa_family } as i32).0 as usize;
//|         auto const udp_ann_req = parseAnnounceRequest(data, connection_ids[ipp]);
        let udp_ann_req = AnnouncerUdpTest::parseAnnounceRequest(&data, connection_ids[ipp]);
//|         expectEqual(request, udp_ann_req);
        AnnouncerUdpTest::expectEqual__3(&request, &udp_ann_req);
//|
//|         // Have the tracker respond to the request
//|         EXPECT_TRUE(sendError(*announcer, udp_ann_req.transaction_id, expected_response.errmsg, from_ptr, fromlen));
        EXPECT_TRUE!(AnnouncerUdpTest::sendError(announcer.as_deref_mut().unwrap(), udp_ann_req.transaction_id, &expected_response.errmsg, from_ptr, fromlen));
//|
//|         // Failed responses will only be processed if none of the announce requests are successful
//|         // Or in other words, at most one failed response will be processed for each announce event
//|         EXPECT_FALSE(received_response && response.has_value());
        EXPECT_FALSE!(received_response && response.borrow().is_some());
//|         if (response)
//|         {
        if response.borrow().is_some() {
//|             expectEqual(expected_response, *response);
            let resp = response.borrow().clone().unwrap();
            AnnouncerUdpTest::expectEqual__4(&expected_response, &resp);
//|         }
        }
//|     }
        i += 1;
    }
//| }
});
