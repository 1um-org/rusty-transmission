use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: tests/libtransmission/handshake-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cstddef> // size_t, std::byte
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
use std::collections::BTreeMap;
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h>
// [no-equivalent: already imported]
//| #include <unistd.h> // write()
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/util.h>
use tr_libevent_sys::*;
use crate::shim::sys::evutil_socket_t;
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/crypto-utils.h> // tr_sha1_to_string, tr_base...
use crate::crypto_utils::*;
//| #include <libtransmission/handshake.h>
use crate::handshake::*;
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/peer-io.h>
use crate::peer_io::*;
//| #include <libtransmission/peer-mse.h>
use crate::peer_mse::*;
//| #include <libtransmission/peer-socket.h>
use crate::peer_socket::*;
//| #include <libtransmission/session.h> // tr_peerIdInit()
use crate::session::*;
use crate::bandwidth::*;
//| #include <libtransmission/timer.h>
use crate::timer::*;
//| #include <libtransmission/tr-assert.h>
use crate::tr_assert::*;
//| #include <libtransmission/tr-macros.h>
use crate::tr_macros::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| #define LOCAL_SOCKETPAIR_AF TR_IF_WIN32(AF_INET, AF_UNIX)
pub const LOCAL_SOCKETPAIR_AF: i32 = TR_IF_WIN32!(libc::AF_INET, libc::AF_UNIX);
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| auto constexpr MaxWaitMsec = 5000;
pub const MaxWaitMsec: i32 = 5000;
//|
//| class HandshakeTest : public SessionTest
//| {
//| public:
// [no-equivalent: access specifier]
//|     class MediatorMock final : public tr_handshake::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit MediatorMock(tr_session* session)
//|             : session_{ session }
//|         {
impl HandshakeTest__MediatorMock {
pub fn new(session: *mut tr_session) -> Self {
let mut this = Self { session_: session, torrents: Default::default(), private_key_: Default::default() };
//|         }
this
}
}
//|
//|         [[nodiscard]] std::optional<TorrentInfo> torrent(tr_sha1_digest_t const& info_hash) const override
//|         {
impl HandshakeTest__MediatorMock {
pub fn torrent(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
//|             if (auto const iter = torrents.find(info_hash); iter != std::end(torrents))
//|             {
if let Some(iter) = self.torrents.get(info_hash) {
//|                 return iter->second;
return Some(*iter);
//|             }
}
//|
//|             return {};
return None;
//|         }
}
}
//|
//|         [[nodiscard]] std::optional<TorrentInfo> torrent_from_obfuscated(tr_sha1_digest_t const& obfuscated) const override
//|         {
impl HandshakeTest__MediatorMock {
pub fn torrent_from_obfuscated(&self, obfuscated: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
//|             for (auto const& [info_hash, info] : torrents)
//|             {
for (info_hash, info) in self.torrents.iter() {
//|                 if (obfuscated == tr_sha1::digest("req2"sv, info.info_hash))
//|                 {
if *obfuscated == tr_sha1::digest((sv!("req2"), info.info_hash)) {
//|                     return info;
return Some(*info);
//|                 }
}
//|             }
}
//|
//|             return {};
return None;
//|         }
}
}
//|
//|         [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
//|         {
impl HandshakeTest__MediatorMock {
pub fn timer_maker(&mut self) -> &mut dyn TimerMaker {
//|             return session_->timerMaker();
// SAFETY: session_ is the live session this mock was built for; the test keeps it alive for the whole test body.
return unsafe { (*self.session_).timerMaker() };
//|         }
}
}
//|
//|         [[nodiscard]] bool allows_dht() const override
//|         {
impl HandshakeTest__MediatorMock {
pub fn allows_dht(&self) -> bool {
//|             return false;
return false;
//|         }
}
}
//|
//|         [[nodiscard]] size_t pad(void* setme, [[maybe_unused]] size_t maxlen) const override
//|         {
impl HandshakeTest__MediatorMock {
pub fn pad(&self, setme: *mut c_void, maxlen: usize) -> usize {
//|             TR_ASSERT(maxlen > 10);
TR_ASSERT!(maxlen > 10);
//|             auto const len = size_t{ 10 };
let len: usize = 10;
//|             std::fill_n(static_cast<char*>(setme), 10, ' ');
// SAFETY: setme is the handshake's padding buffer, which holds at least maxlen (> 10, asserted above) writable bytes.
unsafe { for i in 0..10 { *(setme as *mut c_char).add(i) = b' ' as c_char; } }
//|             return len;
return len;
//|         }
}
}
//|
//|         [[nodiscard]] tr_message_stream_encryption::DH::private_key_bigend_t private_key() const override
//|         {
impl HandshakeTest__MediatorMock {
pub fn private_key(&self) -> DH__private_key_bigend_t {
//|             return private_key_;
return self.private_key_;
//|         }
}
}
//|
//|         void set_utp_failed(tr_sha1_digest_t const& /*info_hash*/, tr_socket_address const& /*socket_address*/) override
//|         {
impl HandshakeTest__MediatorMock {
pub fn set_utp_failed(&mut self, info_hash: &tr_sha1_digest_t, socket_address: &tr_socket_address) {
//|         }
}
}
//|
//|         void setPrivateKeyFromBase64(std::string_view b64)
//|         {
impl HandshakeTest__MediatorMock {
pub fn setPrivateKeyFromBase64(&mut self, b64: &[u8]) {
//|             auto const str = tr_base64_decode(b64);
let str = tr_base64_decode(b64);
//|             TR_ASSERT(std::size(str) == std::size(private_key_));
TR_ASSERT!(str.len() == self.private_key_.len());
//|             std::copy_n(reinterpret_cast<std::byte const*>(std::data(str)), std::size(str), std::begin(private_key_));
// SAFETY: str.len() equals private_key_.len() (the TR_ASSERT above), so every write lands inside private_key_.
unsafe { shim::copy_n(&str, str.len(), self.private_key_.as_mut_ptr()) };
//|         }
}
}
//|
//|         tr_session* const session_;
// [no-equivalent: field; see struct HandshakeTest__MediatorMock below]
//|         std::map<tr_sha1_digest_t, TorrentInfo> torrents;
// [no-equivalent: field; see struct HandshakeTest__MediatorMock below]
//|         tr_message_stream_encryption::DH::private_key_bigend_t private_key_ = {};
// [no-equivalent: field; see struct HandshakeTest__MediatorMock below]
//|     };
#[repr(C)]
pub struct HandshakeTest__MediatorMock {
    pub session_: *mut tr_session,
    pub torrents: BTreeMap<tr_sha1_digest_t, tr_handshake__Mediator__TorrentInfo>,
    pub private_key_: DH__private_key_bigend_t,
}
impl tr_handshake__Mediator for HandshakeTest__MediatorMock {
    fn torrent(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> { HandshakeTest__MediatorMock::torrent(self, info_hash) }
    fn torrent_from_obfuscated(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> { HandshakeTest__MediatorMock::torrent_from_obfuscated(self, info_hash) }
    fn timer_maker(&mut self) -> &mut dyn TimerMaker { HandshakeTest__MediatorMock::timer_maker(self) }
    fn allows_dht(&self) -> bool { HandshakeTest__MediatorMock::allows_dht(self) }
    fn pad(&self, setme: *mut c_void, max_bytes: usize) -> usize { HandshakeTest__MediatorMock::pad(self, setme, max_bytes) }
    fn private_key(&self) -> DH__private_key_bigend_t { HandshakeTest__MediatorMock::private_key(self) }
    fn set_utp_failed(&mut self, info_hash: &tr_sha1_digest_t, socket_address: &tr_socket_address) { HandshakeTest__MediatorMock::set_utp_failed(self, info_hash, socket_address) }
}
//|
//|     template<typename Span>
//|     void sendToClient(evutil_socket_t sock, Span const& data)
//|     {
impl HandshakeTest {
pub fn sendToClient<Span: AsRef<[u8]> + ?Sized>(&mut self, sock: evutil_socket_t, data: &Span) {
//|         auto const* walk = std::data(data);
let bytes: &[u8] = data.as_ref();
let mut walk: *const u8 = bytes.as_ptr();
//|         static_assert(sizeof(*walk) == 1);
const _: () = assert!(std::mem::size_of::<u8>() == 1);
//|         size_t len = std::size(data);
let mut len: usize = bytes.len();
//|
//|         while (len > 0)
//|         {
while len > 0 {
//|             auto const n = send(sock, reinterpret_cast<char const*>(walk), len, 0);
// SAFETY: walk points into bytes and at least len bytes remain from it, as the loop condition and the walk update keep.
let n = unsafe { libc::send(sock, walk as *const c_void, len, 0) };
//|             TR_ASSERT(n >= 0);
TR_ASSERT!(n >= 0);
//|             len -= n;
len = len.wrapping_sub(n as usize);
//|             walk += n;
// SAFETY: n bytes were just sent from walk, so walk + n is still within bytes (one past the end at most).
walk = unsafe { walk.add(n as usize) };
//|         }
}
//|     }
}
}
//|
//|     void sendB64ToClient(evutil_socket_t sock, std::string_view b64)
//|     {
impl HandshakeTest {
pub fn sendB64ToClient(&mut self, sock: evutil_socket_t, b64: &[u8]) {
//|         sendToClient(sock, tr_base64_decode(b64));
self.sendToClient(sock, &tr_base64_decode(b64));
//|     }
}
}
//|
//|     static auto constexpr ReservedBytesNoExtensions = std::array<uint8_t, 8>{ 0, 0, 0, 0, 0, 0, 0, 0 };
impl HandshakeTest {
pub const ReservedBytesNoExtensions: [u8; 8] = [0; 8];
}
//|     static auto constexpr PlaintextProtocolName = "\023BitTorrent protocol"sv;
impl HandshakeTest {
pub const PlaintextProtocolName: &[u8] = sv!("\x13BitTorrent protocol");
}
//|
//|     tr_socket_address const DefaultPeerSockAddr{ *tr_address::from_string("127.0.0.1"sv), tr_port::from_host(8080) };
// [no-equivalent: field; see struct HandshakeTest below]
//|     tr_handshake::Mediator::TorrentInfo const TorrentWeAreSeeding{ tr_sha1::digest("abcde"sv),
//|                                                                    tr_peerIdInit(),
//|                                                                    tr_torrent_id_t{ 100 },
//|                                                                    true /*is_done*/,
//|                                                                    true /*is_running*/ };
// [no-equivalent: field; see struct HandshakeTest below]
//|     tr_handshake::Mediator::TorrentInfo const UbuntuTorrent{ *tr_sha1_from_string("2c6b6858d61da9543d4231a71db4b1c9264b0685"sv),
//|                                                              tr_peerIdInit(),
//|                                                              tr_torrent_id_t{ 101 },
//|                                                              false /*is_done*/,
//|                                                              true /*is_running*/ };
// [no-equivalent: field; see struct HandshakeTest below]
//|
//|     auto createIncomingIo(tr_session* session)
//|     {
impl HandshakeTest {
pub fn createIncomingIo(&mut self, session: *mut tr_session) -> (shim::SharedPtr<tr_peerIo>, evutil_socket_t) {
//|         auto sockpair = std::array<evutil_socket_t, 2>{ -1, -1 };
let mut sockpair: [evutil_socket_t; 2] = [-1, -1];
//|         EXPECT_EQ(0, evutil_socketpair(LOCAL_SOCKETPAIR_AF, SOCK_STREAM, 0, std::data(sockpair))) << tr_strerror(errno);
// SAFETY: sockpair is a live two-element array, which evutil_socketpair fills in.
let socketpair_result = unsafe { evutil_socketpair(LOCAL_SOCKETPAIR_AF, libc::SOCK_STREAM, 0, sockpair.as_mut_ptr()) };
// SAFETY: tr_strerror returns the NUL-terminated message of strerror (or a static literal), which is read at once.
let strerror_msg = unsafe { shim::cstr_to_sv(tr_strerror(shim::errno())) };
EXPECT_EQ!(0, socketpair_result; shim::B(strerror_msg));
//|         EXPECT_EQ(0, evutil_make_socket_nonblocking(sockpair[0]));
// SAFETY: sockpair[0] was just created by evutil_socketpair.
let sock0_nonblocking = unsafe { evutil_make_socket_nonblocking(sockpair[0]) };
EXPECT_EQ!(0, sock0_nonblocking);
//|         EXPECT_EQ(0, evutil_make_socket_nonblocking(sockpair[1]));
// SAFETY: sockpair[1] was just created by evutil_socketpair.
let sock1_nonblocking = unsafe { evutil_make_socket_nonblocking(sockpair[1]) };
EXPECT_EQ!(0, sock1_nonblocking);
//|         return std::pair{ tr_peerIo::new_incoming(
//|                               session,
//|                               &session->top_bandwidth_,
//|                               tr_peer_socket(session, DefaultPeerSockAddr, sockpair[0])),
//|                           sockpair[1] };
// SAFETY: session is the live session the test created, and its top_bandwidth_ outlives the peer io.
let peer_socket = unsafe { tr_peer_socket::new__2(&*session, &self.DefaultPeerSockAddr, sockpair[0]) };
// SAFETY: session is the live session the test created; the pointer to its top_bandwidth_ is only stored by the peer io, which the session outlives.
let io = tr_peerIo::new_incoming(session, unsafe { &mut (*session).top_bandwidth_ as *mut tr_bandwidth }, peer_socket);
return (io, sockpair[1]);
//|     }
}
}
//|
//|     auto createOutgoingIo(tr_session* session, tr_sha1_digest_t const& info_hash)
//|     {
impl HandshakeTest {
pub fn createOutgoingIo(&mut self, session: *mut tr_session, info_hash: &tr_sha1_digest_t) -> (shim::SharedPtr<tr_peerIo>, evutil_socket_t) {
//|         auto sockpair = std::array<evutil_socket_t, 2>{ -1, -1 };
let mut sockpair: [evutil_socket_t; 2] = [-1, -1];
//|         EXPECT_EQ(0, evutil_socketpair(LOCAL_SOCKETPAIR_AF, SOCK_STREAM, 0, std::data(sockpair))) << tr_strerror(errno);
// SAFETY: sockpair is a live two-element array, which evutil_socketpair fills in.
let socketpair_result = unsafe { evutil_socketpair(LOCAL_SOCKETPAIR_AF, libc::SOCK_STREAM, 0, sockpair.as_mut_ptr()) };
// SAFETY: tr_strerror returns the NUL-terminated message of strerror (or a static literal), which is read at once.
let strerror_msg = unsafe { shim::cstr_to_sv(tr_strerror(shim::errno())) };
EXPECT_EQ!(0, socketpair_result; shim::B(strerror_msg));
//|         EXPECT_EQ(0, evutil_make_socket_nonblocking(sockpair[0]));
// SAFETY: sockpair[0] was just created by evutil_socketpair.
let sock0_nonblocking = unsafe { evutil_make_socket_nonblocking(sockpair[0]) };
EXPECT_EQ!(0, sock0_nonblocking);
//|         EXPECT_EQ(0, evutil_make_socket_nonblocking(sockpair[1]));
// SAFETY: sockpair[1] was just created by evutil_socketpair.
let sock1_nonblocking = unsafe { evutil_make_socket_nonblocking(sockpair[1]) };
EXPECT_EQ!(0, sock1_nonblocking);
//|         auto peer_io = tr_peerIo::create(
//|             session,
//|             { session, DefaultPeerSockAddr, static_cast<tr_socket_t>(sockpair[0]) },
//|             &session->top_bandwidth_,
//|             &info_hash,
//|             false /*incoming*/,
//|             false /*seed*/);
// SAFETY: session is the live session the test created, and its top_bandwidth_ outlives the peer io.
let peer_socket = unsafe { tr_peer_socket::new__2(&*session, &self.DefaultPeerSockAddr, sockpair[0] as tr_socket_t) };
// SAFETY: session is the live session the test created; the pointer to its top_bandwidth_ is only stored by the peer io, which the session outlives.
let peer_io = tr_peerIo::create(session, peer_socket, unsafe { &mut (*session).top_bandwidth_ as *mut tr_bandwidth }, Some(info_hash), false, false);
//|         return std::pair{ std::move(peer_io), sockpair[1] };
return (peer_io, sockpair[1]);
//|     }
}
}
//|
//|     static constexpr auto makePeerId(std::string_view sv)
//|     {
impl HandshakeTest {
pub fn makePeerId(sv: &[u8]) -> tr_peer_id_t {
//|         auto peer_id = tr_peer_id_t{};
let mut peer_id: tr_peer_id_t = Default::default();
//|         for (size_t i = 0, n = std::size(sv); i < n; ++i)
//|         {
{
let mut i: usize = 0;
let n: usize = sv.len();
while i < n {
//|             peer_id[i] = sv[i];
peer_id[i] = sv[i];
//|         }
i = i.wrapping_add(1);
}
}
//|         return peer_id;
return peer_id;
//|     }
}
}
//|
//|     static auto makeRandomPeerId()
//|     {
impl HandshakeTest {
pub fn makeRandomPeerId() -> tr_peer_id_t {
//|         auto peer_id = tr_rand_obj<tr_peer_id_t>();
let mut peer_id = tr_rand_obj::<tr_peer_id_t>();
//|         auto const peer_id_prefix = "-UW110Q-"sv;
let peer_id_prefix: &[u8] = sv!("-UW110Q-");
//|         std::copy(std::begin(peer_id_prefix), std::end(peer_id_prefix), std::begin(peer_id));
peer_id[..peer_id_prefix.len()].copy_from_slice(peer_id_prefix);
//|         return peer_id;
return peer_id;
//|     }
}
}
//|
//|     static auto startHandshake(
//|         std::optional<tr_handshake::Result>& result,
//|         tr_handshake::Mediator* mediator,
//|         std::shared_ptr<tr_peerIo> const& peer_io,
//|         tr_encryption_mode encryption_mode = TR_CLEAR_PREFERRED)
//|     {
impl HandshakeTest {
pub fn startHandshake(result: &mut Option<tr_handshake__Result>, mediator: *mut dyn tr_handshake__Mediator, peer_io: &shim::SharedPtr<tr_peerIo>, encryption_mode: tr_encryption_mode) -> Box<tr_handshake> {
//|         return tr_handshake{ mediator,
//|                              peer_io,
//|                              encryption_mode,
//|                              [&result](auto const& resin)
//|                              {
//|                                  result = resin;
//|                                  return true;
//|                              } };
let result__p: *mut Option<tr_handshake__Result> = result;
return tr_handshake::new(mediator, peer_io.clone(), encryption_mode, Box::new(move |resin: &tr_handshake__Result| -> bool {
    // [upstream-bug: UB-handshake_test-250]
    // SAFETY: result__p is derived from the caller's res_p and is valid while the test function runs; the callback runs on the session thread while the test polls res only through res_p (unsynchronised, as upstream's std::optional), and a callback that fires after a failed ASSERT has returned is the upstream hazard of UB-handshake_test-250.
    unsafe { *result__p = Some(resin.clone()); }
    true
}));
//|     }
}
}
//| };
#[repr(C)]
pub struct HandshakeTest {
    pub base: SessionTest,
    pub DefaultPeerSockAddr: tr_socket_address,
    pub TorrentWeAreSeeding: tr_handshake__Mediator__TorrentInfo,
    pub UbuntuTorrent: tr_handshake__Mediator__TorrentInfo,
}
impl Fixture for HandshakeTest {
    fn __new() -> Self {
        HandshakeTest {
            base: SessionTest::__new(),
            DefaultPeerSockAddr: tr_socket_address::new__2(&tr_address::from_string(sv!("127.0.0.1")).unwrap(), tr_port::from_host(8080)),
            TorrentWeAreSeeding: tr_handshake__Mediator__TorrentInfo { info_hash: tr_sha1::digest((sv!("abcde"),)), client_peer_id: tr_peerIdInit(), id: 100, is_done: true, is_running: true },
            UbuntuTorrent: tr_handshake__Mediator__TorrentInfo { info_hash: tr_sha1_from_string(sv!("2c6b6858d61da9543d4231a71db4b1c9264b0685")).unwrap(), client_peer_id: tr_peerIdInit(), id: 101, is_done: false, is_running: true },
        }
    }
    fn SetUpTestSuite() { SessionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(HandshakeTest, incomingPlaintext)
//| {
TEST_F!(HandshakeTest, incomingPlaintext, |this| {
//|     auto const peer_id = makeRandomPeerId();
let peer_id = HandshakeTest::makeRandomPeerId();
//|     auto mediator = MediatorMock{ session_ };
let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
//|     mediator.torrents.emplace(TorrentWeAreSeeding.info_hash, TorrentWeAreSeeding);
if !mediator.torrents.contains_key(&this.TorrentWeAreSeeding.info_hash) { mediator.torrents.insert(this.TorrentWeAreSeeding.info_hash, this.TorrentWeAreSeeding); }
//|
//|     // The simplest handshake there is. "The handshake starts with character
//|     // nineteen (decimal) followed by the string 'BitTorrent protocol'.
//|     // The leading character is a length prefix[.]. After the fixed headers
//|     // come eight reserved bytes, which are all zero in all current
//|     // implementations[.] Next comes the 20 byte sha1 hash of the bencoded
//|     // form of the info value from the metainfo file[.] After the download
//|     // hash comes the 20-byte peer id which is reported in tracker requests
//|     // and contained in peer lists in tracker responses."
//|     // https://www.bittorrent.org/beps/bep_0052.html
//|     auto [io, sock] = createIncomingIo(session_);
let (io, sock) = this.createIncomingIo(this.base.session_);
//|     sendToClient(sock, PlaintextProtocolName);
this.sendToClient(sock, HandshakeTest::PlaintextProtocolName);
//|     sendToClient(sock, ReservedBytesNoExtensions);
this.sendToClient(sock, &HandshakeTest::ReservedBytesNoExtensions);
//|     sendToClient(sock, TorrentWeAreSeeding.info_hash);
this.sendToClient(sock, &{ this.TorrentWeAreSeeding.info_hash });
//|     sendToClient(sock, peer_id);
this.sendToClient(sock, &peer_id);
//|
//|     auto res = std::optional<tr_handshake::Result>{};
let mut res: Option<tr_handshake__Result> = None;
let res_p: *mut Option<tr_handshake__Result> = &mut res;
//|     auto const handshake = startHandshake(res, &mediator, io);
// SAFETY: res_p points at the local res, which is declared before the handshake and so outlives it; no other reference to res exists while the handshake keeps the pointer.
let handshake = HandshakeTest::startHandshake(unsafe { &mut *res_p }, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
// SAFETY: res_p points at the local res, which outlives the wait; the test reads res only through res_p, while the handshake callback writes it from the session thread (an unsynchronised hand-off, as upstream's std::optional).
waitFor__2(&mut || unsafe { (*res_p).is_some() }, MaxWaitMsec);
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
// SAFETY: res_p points at the local res, which is alive for this read; if the wait returned true the callback has finished writing res, so the read is valid. On a timed-out wait (the wait result is not checked here, as upstream) a late callback write may race with this read, the upstream hazard recorded as UB-handshake_test-250; the ASSERT below fails the test unless a value is present.
let has_value = unsafe { (*res_p).is_some() };
ASSERT_TRUE!(has_value);
// SAFETY: res_p points at the local res, which holds a value (asserted above) and is no longer written by the handshake callback.
let res = unsafe { (*res_p).take() }.unwrap();
//|     EXPECT_TRUE(res->is_connected);
EXPECT_TRUE!(res.is_connected);
//|     EXPECT_TRUE(res->read_anything_from_peer);
EXPECT_TRUE!(res.read_anything_from_peer);
//|     EXPECT_EQ(io, res->io);
EXPECT_EQ!(io, res.io);
//|     EXPECT_TRUE(res->peer_id);
EXPECT_TRUE!(res.peer_id.is_some());
//|     EXPECT_EQ(peer_id, res->peer_id);
EXPECT_EQ!(Some(peer_id), res.peer_id);
//|     EXPECT_EQ(TorrentWeAreSeeding.info_hash, io->torrent_hash());
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let info_hash_io = unsafe { *(*io.get()).torrent_hash() };
EXPECT_EQ!(this.TorrentWeAreSeeding.info_hash, info_hash_io);
//|
//|     tr_net_close_socket(sock);
tr_net_close_socket(sock);
//| }
});
//|
//| // The datastream is identical to HandshakeTest.incomingPlaintext,
//| // but this time we don't recognize the infohash sent by the peer.
//| TEST_F(HandshakeTest, incomingPlaintextUnknownInfoHash)
//| {
TEST_F!(HandshakeTest, incomingPlaintextUnknownInfoHash, |this| {
//|     auto mediator = MediatorMock{ session_ };
let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
//|     mediator.torrents.emplace(TorrentWeAreSeeding.info_hash, TorrentWeAreSeeding);
if !mediator.torrents.contains_key(&this.TorrentWeAreSeeding.info_hash) { mediator.torrents.insert(this.TorrentWeAreSeeding.info_hash, this.TorrentWeAreSeeding); }
//|
//|     auto [io, sock] = createIncomingIo(session_);
let (io, sock) = this.createIncomingIo(this.base.session_);
//|     sendToClient(sock, PlaintextProtocolName);
this.sendToClient(sock, HandshakeTest::PlaintextProtocolName);
//|     sendToClient(sock, ReservedBytesNoExtensions);
this.sendToClient(sock, &HandshakeTest::ReservedBytesNoExtensions);
//|     sendToClient(sock, tr_sha1::digest("some other torrent unknown to us"sv));
this.sendToClient(sock, &tr_sha1::digest((sv!("some other torrent unknown to us"),)));
//|     sendToClient(sock, makeRandomPeerId());
this.sendToClient(sock, &HandshakeTest::makeRandomPeerId());
//|
//|     auto res = std::optional<tr_handshake::Result>{};
let mut res: Option<tr_handshake__Result> = None;
let res_p: *mut Option<tr_handshake__Result> = &mut res;
//|     auto const handshake = startHandshake(res, &mediator, io);
// SAFETY: res_p points at the local res, which is declared before the handshake and so outlives it; no other reference to res exists while the handshake keeps the pointer.
let handshake = HandshakeTest::startHandshake(unsafe { &mut *res_p }, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
// SAFETY: res_p points at the local res, which outlives the wait; the test reads res only through res_p, while the handshake callback writes it from the session thread (an unsynchronised hand-off, as upstream's std::optional).
waitFor__2(&mut || unsafe { (*res_p).is_some() }, MaxWaitMsec);
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
// SAFETY: res_p points at the local res, which is alive for this read; if the wait returned true the callback has finished writing res, so the read is valid. On a timed-out wait (the wait result is not checked here, as upstream) a late callback write may race with this read, the upstream hazard recorded as UB-handshake_test-250; the ASSERT below fails the test unless a value is present.
let has_value = unsafe { (*res_p).is_some() };
ASSERT_TRUE!(has_value);
// SAFETY: res_p points at the local res, which holds a value (asserted above) and is no longer written by the handshake callback.
let res = unsafe { (*res_p).take() }.unwrap();
//|     EXPECT_FALSE(res->is_connected);
EXPECT_FALSE!(res.is_connected);
//|     EXPECT_TRUE(res->read_anything_from_peer);
EXPECT_TRUE!(res.read_anything_from_peer);
//|     EXPECT_EQ(io, res->io);
EXPECT_EQ!(io, res.io);
//|     EXPECT_FALSE(res->peer_id);
EXPECT_FALSE!(res.peer_id.is_some());
//|     EXPECT_EQ(tr_sha1_digest_t{}, io->torrent_hash());
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let info_hash_io = unsafe { *(*io.get()).torrent_hash() };
EXPECT_EQ!(tr_sha1_digest_t::default(), info_hash_io);
//|
//|     tr_net_close_socket(sock);
tr_net_close_socket(sock);
//| }
});
//|
//| TEST_F(HandshakeTest, outgoingPlaintext)
//| {
TEST_F!(HandshakeTest, outgoingPlaintext, |this| {
//|     auto const peer_id = makeRandomPeerId();
let peer_id = HandshakeTest::makeRandomPeerId();
//|     auto mediator = MediatorMock{ session_ };
let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
//|     mediator.torrents.emplace(UbuntuTorrent.info_hash, TorrentWeAreSeeding);
if !mediator.torrents.contains_key(&this.UbuntuTorrent.info_hash) { mediator.torrents.insert(this.UbuntuTorrent.info_hash, this.TorrentWeAreSeeding); }
//|
//|     auto [io, sock] = createOutgoingIo(session_, UbuntuTorrent.info_hash);
let (io, sock) = this.createOutgoingIo(this.base.session_, &{ this.UbuntuTorrent.info_hash });
//|     sendToClient(sock, PlaintextProtocolName);
this.sendToClient(sock, HandshakeTest::PlaintextProtocolName);
//|     sendToClient(sock, ReservedBytesNoExtensions);
this.sendToClient(sock, &HandshakeTest::ReservedBytesNoExtensions);
//|     sendToClient(sock, UbuntuTorrent.info_hash);
this.sendToClient(sock, &{ this.UbuntuTorrent.info_hash });
//|     sendToClient(sock, peer_id);
this.sendToClient(sock, &peer_id);
//|
//|     auto res = std::optional<tr_handshake::Result>{};
let mut res: Option<tr_handshake__Result> = None;
let res_p: *mut Option<tr_handshake__Result> = &mut res;
//|     auto const handshake = startHandshake(res, &mediator, io);
// SAFETY: res_p points at the local res, which is declared before the handshake and so outlives it; no other reference to res exists while the handshake keeps the pointer.
let handshake = HandshakeTest::startHandshake(unsafe { &mut *res_p }, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
// SAFETY: res_p points at the local res, which outlives the wait; the test reads res only through res_p, while the handshake callback writes it from the session thread (an unsynchronised hand-off, as upstream's std::optional).
waitFor__2(&mut || unsafe { (*res_p).is_some() }, MaxWaitMsec);
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
// SAFETY: res_p points at the local res, which is alive for this read; if the wait returned true the callback has finished writing res, so the read is valid. On a timed-out wait (the wait result is not checked here, as upstream) a late callback write may race with this read, the upstream hazard recorded as UB-handshake_test-250; the ASSERT below fails the test unless a value is present.
let has_value = unsafe { (*res_p).is_some() };
ASSERT_TRUE!(has_value);
// SAFETY: res_p points at the local res, which holds a value (asserted above) and is no longer written by the handshake callback.
let res = unsafe { (*res_p).take() }.unwrap();
//|     EXPECT_TRUE(res->is_connected);
EXPECT_TRUE!(res.is_connected);
//|     EXPECT_TRUE(res->read_anything_from_peer);
EXPECT_TRUE!(res.read_anything_from_peer);
//|     EXPECT_EQ(io, res->io);
EXPECT_EQ!(io, res.io);
//|     EXPECT_TRUE(res->peer_id);
EXPECT_TRUE!(res.peer_id.is_some());
//|     EXPECT_EQ(peer_id, res->peer_id);
EXPECT_EQ!(Some(peer_id), res.peer_id);
//|     EXPECT_EQ(UbuntuTorrent.info_hash, io->torrent_hash());
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let info_hash_io = unsafe { *(*io.get()).torrent_hash() };
EXPECT_EQ!(this.UbuntuTorrent.info_hash, info_hash_io);
//|     EXPECT_EQ(tr_sha1_to_string(UbuntuTorrent.info_hash), tr_sha1_to_string(io->torrent_hash()));
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let io_hash_ref = unsafe { (*io.get()).torrent_hash() };
EXPECT_EQ!(tr_sha1_to_string(&this.UbuntuTorrent.info_hash), tr_sha1_to_string(io_hash_ref));
//|
//|     tr_net_close_socket(sock);
tr_net_close_socket(sock);
//| }
});
//|
//| TEST_F(HandshakeTest, incomingEncrypted)
//| {
TEST_F!(HandshakeTest, incomingEncrypted, |this| {
//|     static auto constexpr ExpectedPeerId = makePeerId("-TR300Z-w4bd4mkebkbi"sv);
let ExpectedPeerId = HandshakeTest::makePeerId(sv!("-TR300Z-w4bd4mkebkbi"));
//|
//|     auto mediator = MediatorMock{ session_ };
let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
//|     mediator.torrents.emplace(UbuntuTorrent.info_hash, UbuntuTorrent);
if !mediator.torrents.contains_key(&this.UbuntuTorrent.info_hash) { mediator.torrents.insert(this.UbuntuTorrent.info_hash, this.UbuntuTorrent); }
//|     mediator.setPrivateKeyFromBase64("0EYKCwBWQ4Dg9kX3c5xxjVtBDKw="sv);
mediator.setPrivateKeyFromBase64(sv!("0EYKCwBWQ4Dg9kX3c5xxjVtBDKw="));
//|
//|     auto [io, sock] = createIncomingIo(session_);
let (io, sock) = this.createIncomingIo(this.base.session_);
//|
//|     auto res = std::optional<tr_handshake::Result>{};
let mut res: Option<tr_handshake__Result> = None;
let res_p: *mut Option<tr_handshake__Result> = &mut res;
//|     auto const handshake = startHandshake(res, &mediator, io);
// SAFETY: res_p points at the local res, which is declared before the handshake and so outlives it; no other reference to res exists while the handshake keeps the pointer.
let handshake = HandshakeTest::startHandshake(unsafe { &mut *res_p }, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
//|
//|     // Peer->Client data from a successful encrypted handshake recorded
//|     // in the wild for replay here. This test will play as the peer.
//|     // 1. Peer sends Ya.
//|     sendB64ToClient(
//|         sock,
//|         "svkySIFcCsrDTeHjPt516UFbsoR+5vfbe5/m6stE7u5JLZ10kJ19NmP64E10qI"
//|         "nn78sCrJgjw1yEHHwrzOcKiRlYvcMotzJMe+SjrFUnaw3KBfn2bcKBhxb/sfM9"
//|         "J7nJ"sv);
this.sendB64ToClient(sock, sv!("svkySIFcCsrDTeHjPt516UFbsoR+5vfbe5/m6stE7u5JLZ10kJ19NmP64E10qInn78sCrJgjw1yEHHwrzOcKiRlYvcMotzJMe+SjrFUnaw3KBfn2bcKBhxb/sfM9J7nJ"));
//|
//|     // 2. Wait for client to reply with Yb.
//|     ASSERT_TRUE(waitFor(
//|         [&s = std::as_const(sock), buf = std::array<char, 16>{}, n_read = size_t{}]() mutable
//|         {
//|             if (auto ret = recv(s, std::data(buf), std::size(buf), 0); ret > 0)
//|             {
//|                 n_read += ret;
//|             }
//|             return n_read >= tr_handshake::DH::KeySize;
//|         },
//|         MaxWaitMsec));
let mut buf = [0u8; 16];
let mut n_read: usize = 0;
ASSERT_TRUE!(waitFor__2(&mut move || {
    // SAFETY: buf holds 16 writable bytes and buf.len() is the length passed, as upstream
    let ret = unsafe { libc::recv(sock, buf.as_mut_ptr() as *mut c_void, buf.len(), 0) };
    if ret > 0 {
        n_read = n_read.wrapping_add(ret as usize);
    }
    n_read >= tr_handshake__DH::KeySize
}, MaxWaitMsec));
//|
//|     // 3. Peer sends the rest of the handshake.
//|     sendB64ToClient(
//|         sock,
//|         "ICAgICAgICAgIKdr4jIBZ4xFfO4xNiRV7Gl2azTSuTFuu06NU1WyRPif018JYe"
//|         "VGwrTPstEPu3V5lmzjtMGVLaL5EErlpJ93Xrz+ea6EIQEUZA+D4jKaV/to9NVi"
//|         "04/1W1A2PHgg+I9puac/i9BsFPcjdQeoVtU73lNCbTDQgTieyjDWmwo="sv);
this.sendB64ToClient(sock, sv!("ICAgICAgICAgIKdr4jIBZ4xFfO4xNiRV7Gl2azTSuTFuu06NU1WyRPif018JYeVGwrTPstEPu3V5lmzjtMGVLaL5EErlpJ93Xrz+ea6EIQEUZA+D4jKaV/to9NVi04/1W1A2PHgg+I9puac/i9BsFPcjdQeoVtU73lNCbTDQgTieyjDWmwo="));
//|
//|     // 4. Wait for handshake to complete.
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
// SAFETY: res_p points at the local res, which outlives the wait; the test reads res only through res_p, while the handshake callback writes it from the session thread (an unsynchronised hand-off, as upstream's std::optional).
waitFor__2(&mut || unsafe { (*res_p).is_some() }, MaxWaitMsec);
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
// SAFETY: res_p points at the local res, which is alive for this read; if the wait returned true the callback has finished writing res, so the read is valid. On a timed-out wait (the wait result is not checked here, as upstream) a late callback write may race with this read, the upstream hazard recorded as UB-handshake_test-250; the ASSERT below fails the test unless a value is present.
let has_value = unsafe { (*res_p).is_some() };
ASSERT_TRUE!(has_value);
// SAFETY: res_p points at the local res, which holds a value (asserted above) and is no longer written by the handshake callback.
let res = unsafe { (*res_p).take() }.unwrap();
//|     EXPECT_TRUE(res->is_connected);
EXPECT_TRUE!(res.is_connected);
//|     EXPECT_TRUE(res->read_anything_from_peer);
EXPECT_TRUE!(res.read_anything_from_peer);
//|     EXPECT_EQ(io, res->io);
EXPECT_EQ!(io, res.io);
//|     EXPECT_TRUE(res->peer_id);
EXPECT_TRUE!(res.peer_id.is_some());
//|     EXPECT_EQ(ExpectedPeerId, res->peer_id);
EXPECT_EQ!(Some(ExpectedPeerId), res.peer_id);
//|     EXPECT_EQ(UbuntuTorrent.info_hash, io->torrent_hash());
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let info_hash_io = unsafe { *(*io.get()).torrent_hash() };
EXPECT_EQ!(this.UbuntuTorrent.info_hash, info_hash_io);
//|     EXPECT_EQ(tr_sha1_to_string(UbuntuTorrent.info_hash), tr_sha1_to_string(io->torrent_hash()));
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let io_hash_ref = unsafe { (*io.get()).torrent_hash() };
EXPECT_EQ!(tr_sha1_to_string(&this.UbuntuTorrent.info_hash), tr_sha1_to_string(io_hash_ref));
//|
//|     tr_net_close_socket(sock);
tr_net_close_socket(sock);
//| }
});
//|
//| // The datastream is identical to HandshakeTest.incomingEncrypted,
//| // but this time we don't recognize the infohash sent by the peer.
//| TEST_F(HandshakeTest, incomingEncryptedUnknownInfoHash)
//| {
TEST_F!(HandshakeTest, incomingEncryptedUnknownInfoHash, |this| {
//|     auto mediator = MediatorMock{ session_ };
let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
//|     mediator.setPrivateKeyFromBase64("0EYKCwBWQ4Dg9kX3c5xxjVtBDKw="sv);
mediator.setPrivateKeyFromBase64(sv!("0EYKCwBWQ4Dg9kX3c5xxjVtBDKw="));
//|
//|     auto [io, sock] = createIncomingIo(session_);
let (io, sock) = this.createIncomingIo(this.base.session_);
//|
//|     auto res = std::optional<tr_handshake::Result>{};
let mut res: Option<tr_handshake__Result> = None;
let res_p: *mut Option<tr_handshake__Result> = &mut res;
//|     auto const handshake = startHandshake(res, &mediator, io);
// SAFETY: res_p points at the local res, which is declared before the handshake and so outlives it; no other reference to res exists while the handshake keeps the pointer.
let handshake = HandshakeTest::startHandshake(unsafe { &mut *res_p }, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
//|
//|     // Peer->Client data from a successful encrypted handshake recorded
//|     // in the wild for replay here. This test will play as the peer.
//|     // 1. Peer sends Ya.
//|     sendB64ToClient(
//|         sock,
//|         "svkySIFcCsrDTeHjPt516UFbsoR+5vfbe5/m6stE7u5JLZ10kJ19NmP64E10qI"
//|         "nn78sCrJgjw1yEHHwrzOcKiRlYvcMotzJMe+SjrFUnaw3KBfn2bcKBhxb/sfM9"
//|         "J7nJ"sv);
this.sendB64ToClient(sock, sv!("svkySIFcCsrDTeHjPt516UFbsoR+5vfbe5/m6stE7u5JLZ10kJ19NmP64E10qInn78sCrJgjw1yEHHwrzOcKiRlYvcMotzJMe+SjrFUnaw3KBfn2bcKBhxb/sfM9J7nJ"));
//|
//|     // 2. Wait for client to reply with Yb.
//|     ASSERT_TRUE(waitFor(
//|         [&s = std::as_const(sock), buf = std::array<char, 16>{}, n_read = size_t{}]() mutable
//|         {
//|             if (auto ret = recv(s, std::data(buf), std::size(buf), 0); ret >= 0)
//|             {
//|                 n_read += ret;
//|             }
//|             return n_read >= tr_handshake::DH::KeySize;
//|         },
//|         MaxWaitMsec));
let mut buf = [0u8; 16];
let mut n_read: usize = 0;
ASSERT_TRUE!(waitFor__2(&mut move || {
    // SAFETY: buf holds 16 writable bytes and buf.len() is the length passed, as upstream
    let ret = unsafe { libc::recv(sock, buf.as_mut_ptr() as *mut c_void, buf.len(), 0) };
    if ret >= 0 {
        n_read = n_read.wrapping_add(ret as usize);
    }
    n_read >= tr_handshake__DH::KeySize
}, MaxWaitMsec));
//|
//|     // 3. Peer sends the rest of the handshake.
//|     sendB64ToClient(
//|         sock,
//|         "ICAgICAgICAgIKdr4jIBZ4xFfO4xNiRV7Gl2azTSuTFuu06NU1WyRPif018JYe"
//|         "VGwrTPstEPu3V5lmzjtMGVLaL5EErlpJ93Xrz+ea6EIQEUZA+D4jKaV/to9NVi"
//|         "04/1W1A2PHgg+I9puac/i9BsFPcjdQeoVtU73lNCbTDQgTieyjDWmwo="sv);
this.sendB64ToClient(sock, sv!("ICAgICAgICAgIKdr4jIBZ4xFfO4xNiRV7Gl2azTSuTFuu06NU1WyRPif018JYeVGwrTPstEPu3V5lmzjtMGVLaL5EErlpJ93Xrz+ea6EIQEUZA+D4jKaV/to9NVi04/1W1A2PHgg+I9puac/i9BsFPcjdQeoVtU73lNCbTDQgTieyjDWmwo="));
//|
//|     // 4. Wait for handshake to complete.
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
// SAFETY: res_p points at the local res, which outlives the wait; the test reads res only through res_p, while the handshake callback writes it from the session thread (an unsynchronised hand-off, as upstream's std::optional).
waitFor__2(&mut || unsafe { (*res_p).is_some() }, MaxWaitMsec);
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
// SAFETY: res_p points at the local res, which is alive for this read; if the wait returned true the callback has finished writing res, so the read is valid. On a timed-out wait (the wait result is not checked here, as upstream) a late callback write may race with this read, the upstream hazard recorded as UB-handshake_test-250; the ASSERT below fails the test unless a value is present.
let has_value = unsafe { (*res_p).is_some() };
ASSERT_TRUE!(has_value);
// SAFETY: res_p points at the local res, which holds a value (asserted above) and is no longer written by the handshake callback.
let res = unsafe { (*res_p).take() }.unwrap();
//|     EXPECT_FALSE(res->is_connected);
EXPECT_FALSE!(res.is_connected);
//|     EXPECT_TRUE(res->read_anything_from_peer);
EXPECT_TRUE!(res.read_anything_from_peer);
//|     EXPECT_EQ(tr_sha1_digest_t{}, io->torrent_hash());
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let info_hash_io = unsafe { *(*io.get()).torrent_hash() };
EXPECT_EQ!(tr_sha1_digest_t::default(), info_hash_io);
//|
//|     tr_net_close_socket(sock);
tr_net_close_socket(sock);
//| }
});
//|
//| TEST_F(HandshakeTest, outgoingEncrypted)
//| {
TEST_F!(HandshakeTest, outgoingEncrypted, |this| {
//|     static auto constexpr ExpectedPeerId = makePeerId("-qB4250-scysDI_JuVN3"sv);
let ExpectedPeerId = HandshakeTest::makePeerId(sv!("-qB4250-scysDI_JuVN3"));
//|
//|     auto mediator = MediatorMock{ session_ };
let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
//|     mediator.torrents.emplace(UbuntuTorrent.info_hash, UbuntuTorrent);
if !mediator.torrents.contains_key(&this.UbuntuTorrent.info_hash) { mediator.torrents.insert(this.UbuntuTorrent.info_hash, this.UbuntuTorrent); }
//|     mediator.setPrivateKeyFromBase64("0EYKCwBWQ4Dg9kX3c5xxjVtBDKw="sv);
mediator.setPrivateKeyFromBase64(sv!("0EYKCwBWQ4Dg9kX3c5xxjVtBDKw="));
//|
//|     auto [io, sock] = createOutgoingIo(session_, UbuntuTorrent.info_hash);
let (io, sock) = this.createOutgoingIo(this.base.session_, &{ this.UbuntuTorrent.info_hash });
//|
//|     auto res = std::optional<tr_handshake::Result>{};
let mut res: Option<tr_handshake__Result> = None;
let res_p: *mut Option<tr_handshake__Result> = &mut res;
//|     auto const handshake = startHandshake(res, &mediator, io, TR_ENCRYPTION_PREFERRED);
// SAFETY: res_p points at the local res, which is declared before the handshake and so outlives it; no other reference to res exists while the handshake keeps the pointer.
let handshake = HandshakeTest::startHandshake(unsafe { &mut *res_p }, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_ENCRYPTION_PREFERRED);
//|
//|     // Peer->Client data from a successful encrypted handshake recorded
//|     // in the wild for replay here. This test will play as the peer.
//|     // 1. Wait for client to send Ya.
//|     ASSERT_TRUE(waitFor(
//|         [&s = std::as_const(sock), buf = std::array<char, 16>{}, n_read = size_t{}]() mutable
//|         {
//|             if (auto ret = recv(s, std::data(buf), std::size(buf), 0); ret >= 0)
//|             {
//|                 n_read += ret;
//|             }
//|             return n_read >= tr_handshake::DH::KeySize;
//|         },
//|         MaxWaitMsec));
let mut buf = [0u8; 16];
let mut n_read: usize = 0;
ASSERT_TRUE!(waitFor__2(&mut move || {
    // SAFETY: buf holds 16 writable bytes and buf.len() is the length passed, as upstream
    let ret = unsafe { libc::recv(sock, buf.as_mut_ptr() as *mut c_void, buf.len(), 0) };
    if ret >= 0 {
        n_read = n_read.wrapping_add(ret as usize);
    }
    n_read >= tr_handshake__DH::KeySize
}, MaxWaitMsec));
//|
//|     // 2. Peer replies with Yb.
//|     sendB64ToClient(
//|         sock,
//|         "Sfgoq/nrQfD4Iwirfk+uhOmQMOC/QwK/vYiOact1NF9TpWXms3cvlKEKxs0VU"
//|         "mnmytRh9bh4Lcs1bswlC6R05XrJGzLhZqAqcLUUAR1VTLA5oKSjR1038zFbhn"
//|         "c71jql"sv);
this.sendB64ToClient(sock, sv!("Sfgoq/nrQfD4Iwirfk+uhOmQMOC/QwK/vYiOact1NF9TpWXms3cvlKEKxs0VUmnmytRh9bh4Lcs1bswlC6R05XrJGzLhZqAqcLUUAR1VTLA5oKSjR1038zFbhnc71jql"));
//|
//|     // 3. Wait for client to send HASH('req1', S).
//|     static auto constexpr WantedLen = tr_handshake::PadbMaxlen + std::tuple_size_v<tr_sha1_digest_t>;
// [gap: std::tuple_size_v; size_of of the [u8; 20] alias used instead]
const WantedLen: usize = tr_handshake::PadbMaxlen as usize + std::mem::size_of::<tr_sha1_digest_t>();
//|     static auto constexpr NeedleBase64 = "mbpZFBwdi4U1snVvboN3sMEpNmU="sv;
const NeedleBase64: &[u8] = sv!("mbpZFBwdi4U1snVvboN3sMEpNmU=");
//|     auto const needle = tr_base64_decode(NeedleBase64);
let needle = tr_base64_decode(NeedleBase64);
//|     auto buf = libtransmission::StackBuffer<WantedLen, char>{};
let mut buf = crate::tr_buffer::StackBuffer::<WantedLen, u8>::new();
//|     ASSERT_TRUE(waitFor(
//|         [&s = sock, &buf, &needle, n_read = size_t{}]() mutable
//|         {
//|             static auto constexpr StepSize = 14U;
//|             static_assert(WantedLen % StepSize == 0U);
//|             while (n_read < WantedLen)
//|             {
//|                 auto const [cur, curlen] = buf.reserve_space(StepSize);
//|                 auto const ret = recv(s, cur, curlen, 0);
//|                 if (ret <= 0)
//|                 {
//|                     return false;
//|                 }
//|                 buf.commit_space(ret);
//|                 n_read += ret;
//|                 if (auto const it = std::search(std::begin(buf), std::end(buf), std::begin(needle), std::end(needle));
//|                     it != std::end(buf))
//|                 {
//|                     return true;
//|                 }
//|             }
//|             return false;
//|         },
//|         MaxWaitMsec));
let mut n_read: usize = 0;
ASSERT_TRUE!(waitFor__2(&mut || {
    const StepSize: usize = 14;
    const _: () = assert!(WantedLen % StepSize == 0);
    while n_read < WantedLen {
        let (cur, curlen) = buf.reserve_space(StepSize);
        // SAFETY: cur points at curlen bytes reserved in buf just above, as upstream
        let ret = unsafe { libc::recv(sock, cur as *mut c_void, curlen, 0) };
        if ret <= 0 {
            return false;
        }
        buf.commit_space(ret as usize);
        n_read = n_read.wrapping_add(ret as usize);
        // SAFETY: begin() .. begin() + size() is the readable region of buf, as upstream
        let hay = unsafe { std::slice::from_raw_parts(crate::tr_buffer::BufferReader::<u8>::begin(&buf), buf.size()) };
        if hay.windows(needle.len()).any(|w| w == needle.as_slice()) {
            return true;
        }
    }
    return false;
}, MaxWaitMsec));
//|
//|     // 4. Peer sends the rest of the handshake.
//|     sendB64ToClient(
//|         sock,
//|         "paZ3steQoTE58dNkLfvPJdGfTli1FCa1FcvjqCGkzEigwxVTo7o9MviInBNGZ"
//|         "zetXtP0f4PgD0SubXoMNEi2dza/PsuA5e+7GcnNeNT0fcbw49HWtXgL3wb18s"
//|         "g3puL1I6oi1DQhFfCg1xDDwj2AEKA2cy7zMjhLSTP4n9KNFDfPElrbdZI0Q/F"
//|         "Db1JVyHzNGLJyYSgOnye/+IHiu/lqNmonH2ixTshuSBCW04PTkGGwxxWqFcw9"
//|         "MWNA8fidJaKjPgs6z4/FKXlyHGw+6Sa091zxAmxUNdnAmOS1uUcplSMfEz9Go"
//|         "xok8aLtS+w2xg+eEmIFf+KhW2n0bFqfQDvmAyXKLhXf44lTfq95aMb309APR/"
//|         "Q0QDEdK2SqUKV2dWQIQLgDlxhxSL7cPMHenT8m3rufi6EdkvdPyKcB1iI2zW8"
//|         "qUGbgPYZ+CXxTFjz/UxvxNdZaAePjJKz9tlO9ns4y+YqXe+ABBD9P7vMBo9bd"
//|         "pF4TQ/TjX2rAPqWNucvBjNODNAe/tMSprBz+7Z7cECwBmQEx/N6zsWkjt/qP0"
//|         "XYikCQLBsTCFNPLHAXOVTpqwJo3mKyzaRZ6V1bmrx+Yn++PdMzArtwxJxvYaW"
//|         "2G4l/eU/hFHEWzOqUgr6908KtU"sv);
this.sendB64ToClient(sock, sv!("paZ3steQoTE58dNkLfvPJdGfTli1FCa1FcvjqCGkzEigwxVTo7o9MviInBNGZzetXtP0f4PgD0SubXoMNEi2dza/PsuA5e+7GcnNeNT0fcbw49HWtXgL3wb18sg3puL1I6oi1DQhFfCg1xDDwj2AEKA2cy7zMjhLSTP4n9KNFDfPElrbdZI0Q/FDb1JVyHzNGLJyYSgOnye/+IHiu/lqNmonH2ixTshuSBCW04PTkGGwxxWqFcw9MWNA8fidJaKjPgs6z4/FKXlyHGw+6Sa091zxAmxUNdnAmOS1uUcplSMfEz9Goxok8aLtS+w2xg+eEmIFf+KhW2n0bFqfQDvmAyXKLhXf44lTfq95aMb309APR/Q0QDEdK2SqUKV2dWQIQLgDlxhxSL7cPMHenT8m3rufi6EdkvdPyKcB1iI2zW8qUGbgPYZ+CXxTFjz/UxvxNdZaAePjJKz9tlO9ns4y+YqXe+ABBD9P7vMBo9bdpF4TQ/TjX2rAPqWNucvBjNODNAe/tMSprBz+7Z7cECwBmQEx/N6zsWkjt/qP0XYikCQLBsTCFNPLHAXOVTpqwJo3mKyzaRZ6V1bmrx+Yn++PdMzArtwxJxvYaW2G4l/eU/hFHEWzOqUgr6908KtU"));
//|
//|     // 5. Wait for handshake to complete.
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
// SAFETY: res_p points at the local res, which outlives the wait; the test reads res only through res_p, while the handshake callback writes it from the session thread (an unsynchronised hand-off, as upstream's std::optional).
waitFor__2(&mut || unsafe { (*res_p).is_some() }, MaxWaitMsec);
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
// SAFETY: res_p points at the local res, which is alive for this read; if the wait returned true the callback has finished writing res, so the read is valid. On a timed-out wait (the wait result is not checked here, as upstream) a late callback write may race with this read, the upstream hazard recorded as UB-handshake_test-250; the ASSERT below fails the test unless a value is present.
let has_value = unsafe { (*res_p).is_some() };
ASSERT_TRUE!(has_value);
// SAFETY: res_p points at the local res, which holds a value (asserted above) and is no longer written by the handshake callback.
let res = unsafe { (*res_p).take() }.unwrap();
//|     EXPECT_TRUE(res->is_connected);
EXPECT_TRUE!(res.is_connected);
//|     EXPECT_TRUE(res->read_anything_from_peer);
EXPECT_TRUE!(res.read_anything_from_peer);
//|     EXPECT_EQ(io, res->io);
EXPECT_EQ!(io, res.io);
//|     EXPECT_TRUE(res->peer_id);
EXPECT_TRUE!(res.peer_id.is_some());
//|     EXPECT_EQ(ExpectedPeerId, res->peer_id);
EXPECT_EQ!(Some(ExpectedPeerId), res.peer_id);
//|     EXPECT_EQ(UbuntuTorrent.info_hash, io->torrent_hash());
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let info_hash_io = unsafe { *(*io.get()).torrent_hash() };
EXPECT_EQ!(this.UbuntuTorrent.info_hash, info_hash_io);
//|     EXPECT_EQ(tr_sha1_to_string(UbuntuTorrent.info_hash), tr_sha1_to_string(io->torrent_hash()));
// SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
let io_hash_ref = unsafe { (*io.get()).torrent_hash() };
EXPECT_EQ!(tr_sha1_to_string(&this.UbuntuTorrent.info_hash), tr_sha1_to_string(io_hash_ref));
//|
//|     tr_net_close_socket(sock);
tr_net_close_socket(sock);
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
