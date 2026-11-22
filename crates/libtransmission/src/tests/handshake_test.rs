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
use crate::ev_loop::evcompat::*;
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

/// The info hash of a peer io the test still holds (the single unsafe read of the io for all asserts).
fn io_torrent_hash(io: &shim::SharedPtr<tr_peerIo>) -> tr_sha1_digest_t {
    // SAFETY: io is the peer io the handshake returned and the test still holds, so the pointer is live.
    unsafe { *(*io.get()).torrent_hash() }
}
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
pub fn timer_maker(&self) -> &dyn TimerMaker {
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
pub fn pad(&self, setme: &mut [u8]) -> usize {
//|             TR_ASSERT(maxlen > 10);
TR_ASSERT!(setme.len() > 10);
//|             auto const len = size_t{ 10 };
let len: usize = 10;
//|             std::fill_n(static_cast<char*>(setme), 10, ' ');
setme[..10].fill(b' ');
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
self.private_key_.copy_from_slice(&str);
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
    fn timer_maker(&self) -> &dyn TimerMaker { HandshakeTest__MediatorMock::timer_maker(self) }
    fn allows_dht(&self) -> bool { HandshakeTest__MediatorMock::allows_dht(self) }
    fn pad(&self, setme: &mut [u8]) -> usize { HandshakeTest__MediatorMock::pad(self, setme) }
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
let mut walk: &[u8] = bytes;
//|         static_assert(sizeof(*walk) == 1);
const _: () = assert!(std::mem::size_of::<u8>() == 1);
//|         size_t len = std::size(data);
let mut len: usize = bytes.len();
//|
//|         while (len > 0)
//|         {
while len > 0 {
//|             auto const n = send(sock, reinterpret_cast<char const*>(walk), len, 0);
// SAFETY: walk is a live slice of exactly len bytes (re-sliced below as bytes are sent).
let n = unsafe { libc::send(sock, walk.as_ptr() as *const c_void, walk.len(), 0) };
//|             TR_ASSERT(n >= 0);
assert!(n >= 0 && (n as usize) <= len);
//|             len -= n;
len -= n as usize;
//|             walk += n;
walk = &walk[n as usize..];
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
let pair = std::os::unix::net::UnixStream::pair();
let socketpair_result = if pair.is_ok() { 0 } else { -1 };
let strerror_msg = tr_strerror(shim::errno());
assert_eq!(0, socketpair_result, "{}", String::from_utf8_lossy(&strerror_msg));
let (stream0, stream1) = pair.unwrap();
//|         EXPECT_EQ(0, evutil_make_socket_nonblocking(sockpair[0]));
let sock0_nonblocking = if stream0.set_nonblocking(true).is_ok() { 0 } else { -1 };
EXPECT_EQ!(0, sock0_nonblocking);
//|         EXPECT_EQ(0, evutil_make_socket_nonblocking(sockpair[1]));
let sock1_nonblocking = if stream1.set_nonblocking(true).is_ok() { 0 } else { -1 };
EXPECT_EQ!(0, sock1_nonblocking);
// the fds are handed on as raw descriptors: the peer socket and the test close them
sockpair = [std::os::fd::IntoRawFd::into_raw_fd(stream0), std::os::fd::IntoRawFd::into_raw_fd(stream1)];
//|         return std::pair{ tr_peerIo::new_incoming(
//|                               session,
//|                               &session->top_bandwidth_,
//|                               tr_peer_socket(session, DefaultPeerSockAddr, sockpair[0])),
//|                           sockpair[1] };
// SAFETY: session is the live session the test created, and its top_bandwidth_ outlives the peer io.
let peer_socket = unsafe { tr_peer_socket::new__2(&*session, &self.DefaultPeerSockAddr, sockpair[0]) };
// SAFETY: session is the live session the test created; the pointer to its top_bandwidth_ is only stored by the peer io, which the session outlives.
let io = tr_peerIo::new_incoming(session, unsafe { Some(&(*session).top_bandwidth_) }, peer_socket);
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
let pair = std::os::unix::net::UnixStream::pair();
let socketpair_result = if pair.is_ok() { 0 } else { -1 };
let strerror_msg = tr_strerror(shim::errno());
assert_eq!(0, socketpair_result, "{}", String::from_utf8_lossy(&strerror_msg));
let (stream0, stream1) = pair.unwrap();
//|         EXPECT_EQ(0, evutil_make_socket_nonblocking(sockpair[0]));
let sock0_nonblocking = if stream0.set_nonblocking(true).is_ok() { 0 } else { -1 };
EXPECT_EQ!(0, sock0_nonblocking);
//|         EXPECT_EQ(0, evutil_make_socket_nonblocking(sockpair[1]));
let sock1_nonblocking = if stream1.set_nonblocking(true).is_ok() { 0 } else { -1 };
EXPECT_EQ!(0, sock1_nonblocking);
// the fds are handed on as raw descriptors: the peer socket and the test close them
sockpair = [std::os::fd::IntoRawFd::into_raw_fd(stream0), std::os::fd::IntoRawFd::into_raw_fd(stream1)];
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
let peer_io = tr_peerIo::create(session, peer_socket, unsafe { Some(&(*session).top_bandwidth_) }, Some(info_hash), false, false);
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
pub fn startHandshake(session: *mut tr_session, result: &std::sync::Arc<std::sync::Mutex<Option<tr_handshake__Result>>>, mediator: *mut dyn tr_handshake__Mediator, peer_io: &shim::SharedPtr<tr_peerIo>, encryption_mode: tr_encryption_mode) -> Box<tr_handshake> {
//|         return tr_handshake{ mediator,
//|                              peer_io,
//|                              encryption_mode,
//|                              [&result](auto const& resin)
//|                              {
//|                                  result = resin;
//|                                  return true;
//|                              } };
let result__p = std::sync::Arc::clone(result);
// HK-32: tr_handshake::new arms the live io (set_callbacks, READ/WRITE): done on the session thread, where the bandwidth pulse's set_enabled also runs
return rw32_on_loop(session, RW32Send((mediator, peer_io.clone())), move |args: (*mut dyn tr_handshake__Mediator, shim::SharedPtr<tr_peerIo>)| {
    let (mediator, peer_io) = args;
    tr_handshake::new(mediator, peer_io, encryption_mode, Box::new(move |resin: &tr_handshake__Result| -> bool {
    // [upstream-bug: UB-handshake_test-250]
    *result__p.lock().unwrap() = Some(resin.clone());
    true
}))
});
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
let res: std::sync::Arc<std::sync::Mutex<Option<tr_handshake__Result>>> = std::sync::Arc::new(std::sync::Mutex::new(None));
//|     auto const handshake = startHandshake(res, &mediator, io);
let handshake = HandshakeTest::startHandshake(this.base.session_, &res, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
ASSERT_TRUE!(waitFor__2(&mut || res.lock().unwrap().is_some(), MaxWaitMsec));
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
let has_value = res.lock().unwrap().is_some();
ASSERT_TRUE!(has_value);
let res = res.lock().unwrap().take().unwrap();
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
let info_hash_io = io_torrent_hash(&io);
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
let res: std::sync::Arc<std::sync::Mutex<Option<tr_handshake__Result>>> = std::sync::Arc::new(std::sync::Mutex::new(None));
//|     auto const handshake = startHandshake(res, &mediator, io);
let handshake = HandshakeTest::startHandshake(this.base.session_, &res, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
ASSERT_TRUE!(waitFor__2(&mut || res.lock().unwrap().is_some(), MaxWaitMsec));
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
let has_value = res.lock().unwrap().is_some();
ASSERT_TRUE!(has_value);
let res = res.lock().unwrap().take().unwrap();
//|     EXPECT_FALSE(res->is_connected);
EXPECT_FALSE!(res.is_connected);
//|     EXPECT_TRUE(res->read_anything_from_peer);
EXPECT_TRUE!(res.read_anything_from_peer);
//|     EXPECT_EQ(io, res->io);
EXPECT_EQ!(io, res.io);
//|     EXPECT_FALSE(res->peer_id);
EXPECT_FALSE!(res.peer_id.is_some());
//|     EXPECT_EQ(tr_sha1_digest_t{}, io->torrent_hash());
let info_hash_io = io_torrent_hash(&io);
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
let res: std::sync::Arc<std::sync::Mutex<Option<tr_handshake__Result>>> = std::sync::Arc::new(std::sync::Mutex::new(None));
//|     auto const handshake = startHandshake(res, &mediator, io);
let handshake = HandshakeTest::startHandshake(this.base.session_, &res, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
//|     waitFor([&res] { return res.has_value(); }, MaxWaitMsec);
ASSERT_TRUE!(waitFor__2(&mut || res.lock().unwrap().is_some(), MaxWaitMsec));
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
let has_value = res.lock().unwrap().is_some();
ASSERT_TRUE!(has_value);
let res = res.lock().unwrap().take().unwrap();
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
let info_hash_io = io_torrent_hash(&io);
EXPECT_EQ!(this.UbuntuTorrent.info_hash, info_hash_io);
//|     EXPECT_EQ(tr_sha1_to_string(UbuntuTorrent.info_hash), tr_sha1_to_string(io->torrent_hash()));
let io_hash_ref = &io_torrent_hash(&io);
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
let res: std::sync::Arc<std::sync::Mutex<Option<tr_handshake__Result>>> = std::sync::Arc::new(std::sync::Mutex::new(None));
//|     auto const handshake = startHandshake(res, &mediator, io);
let handshake = HandshakeTest::startHandshake(this.base.session_, &res, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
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
ASSERT_TRUE!(waitFor__2(&mut || res.lock().unwrap().is_some(), MaxWaitMsec));
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
let has_value = res.lock().unwrap().is_some();
ASSERT_TRUE!(has_value);
let res = res.lock().unwrap().take().unwrap();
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
let info_hash_io = io_torrent_hash(&io);
EXPECT_EQ!(this.UbuntuTorrent.info_hash, info_hash_io);
//|     EXPECT_EQ(tr_sha1_to_string(UbuntuTorrent.info_hash), tr_sha1_to_string(io->torrent_hash()));
let io_hash_ref = &io_torrent_hash(&io);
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
let res: std::sync::Arc<std::sync::Mutex<Option<tr_handshake__Result>>> = std::sync::Arc::new(std::sync::Mutex::new(None));
//|     auto const handshake = startHandshake(res, &mediator, io);
let handshake = HandshakeTest::startHandshake(this.base.session_, &res, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED);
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
ASSERT_TRUE!(waitFor__2(&mut || res.lock().unwrap().is_some(), MaxWaitMsec));
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
let has_value = res.lock().unwrap().is_some();
ASSERT_TRUE!(has_value);
let res = res.lock().unwrap().take().unwrap();
//|     EXPECT_FALSE(res->is_connected);
EXPECT_FALSE!(res.is_connected);
//|     EXPECT_TRUE(res->read_anything_from_peer);
EXPECT_TRUE!(res.read_anything_from_peer);
//|     EXPECT_EQ(tr_sha1_digest_t{}, io->torrent_hash());
let info_hash_io = io_torrent_hash(&io);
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
let res: std::sync::Arc<std::sync::Mutex<Option<tr_handshake__Result>>> = std::sync::Arc::new(std::sync::Mutex::new(None));
//|     auto const handshake = startHandshake(res, &mediator, io, TR_ENCRYPTION_PREFERRED);
let handshake = HandshakeTest::startHandshake(this.base.session_, &res, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_ENCRYPTION_PREFERRED);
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
        let cur = buf.reserve_slice(StepSize);
        // SAFETY: cur is a live mutable slice of cur.len() bytes reserved in buf just above
        let ret = unsafe { libc::recv(sock, cur.as_mut_ptr() as *mut c_void, cur.len(), 0) };
        if ret <= 0 {
            return false;
        }
        buf.commit_space(ret as usize);
        n_read = n_read.wrapping_add(ret as usize);
        let hay = crate::tr_buffer::BufferReader::<u8>::as_slice(&buf);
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
ASSERT_TRUE!(waitFor__2(&mut || res.lock().unwrap().is_some(), MaxWaitMsec));
//|
//|     // check the results
//|     ASSERT_TRUE(res.has_value());
let has_value = res.lock().unwrap().is_some();
ASSERT_TRUE!(has_value);
let res = res.lock().unwrap().take().unwrap();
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
let info_hash_io = io_torrent_hash(&io);
EXPECT_EQ!(this.UbuntuTorrent.info_hash, info_hash_io);
//|     EXPECT_EQ(tr_sha1_to_string(UbuntuTorrent.info_hash), tr_sha1_to_string(io->torrent_hash()));
let io_hash_ref = &io_torrent_hash(&io);
EXPECT_EQ!(tr_sha1_to_string(&this.UbuntuTorrent.info_hash), tr_sha1_to_string(io_hash_ref));
//|
//|     tr_net_close_socket(sock);
tr_net_close_socket(sock);
//| }
});
// BUG-06 regression (PW-B10, UB-handshake-101/102): a buffer of 65536 + 100 bytes must not wrap to 100 and pass the PadMaxlen check.
TEST_F!(HandshakeTest, padLenFromBufferSizeNoWrap, |this| {
    let _ = &this;
    EXPECT_EQ!(tr_handshake::pad_len_from_buffer_size(100), 100u16);
    EXPECT_EQ!(tr_handshake::pad_len_from_buffer_size(65535), u16::MAX);
    EXPECT_EQ!(tr_handshake::pad_len_from_buffer_size(65536 + 100), u16::MAX);
    EXPECT_TRUE!(tr_handshake::pad_len_from_buffer_size(65536 + 100) > tr_handshake::PadaMaxlen);
    EXPECT_TRUE!(tr_handshake::pad_len_from_buffer_size(65536 + 100) > tr_handshake::PadbMaxlen);
    EXPECT_TRUE!(tr_handshake::pad_len_from_buffer_size(usize::MAX) > tr_handshake::PadbMaxlen);
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// HK-32: runs `f(args)` on the session (loop) thread and waits for it. The arming of a live peer io (set_callbacks, READ/WRITE) must not run on the test thread while the bandwidth pulse calls set_enabled on the same io on the loop thread.
struct RW32Send<T>(T);
// SAFETY: the value is moved to the session thread and used only there while the caller waits; the same holds for the result moved back
unsafe impl<T> Send for RW32Send<T> {}
impl<T> RW32Send<T> {
    fn into_inner(self) -> T { self.0 }
}
fn rw32_on_loop<A: 'static, R: 'static>(session: *mut tr_session, args: RW32Send<A>, f: impl FnOnce(A) -> R + 'static) -> R {
    type Outcome<R> = std::thread::Result<R>;
    let (tx, rx) = std::sync::mpsc::channel::<RW32Send<Outcome<R>>>();
    let f = RW32Send(f);
    // SAFETY: session is the live session of the fixture; the recv below waits for the closure to finish
    // A panic in f must not unwind into the extern "C" libevent callback (abort): catch it here and resume it on the test thread. After a timeout the queued closure may still run later (accepted edge: a 20 s stalled loop already fails the test).
    unsafe {
        tr_session::run_in_session_thread(session, move || { let a = args.into_inner(); let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (f.into_inner())(a))); let _ = tx.send(RW32Send(r)); }, ())
    };
    match rx.recv_timeout(std::time::Duration::from_secs(20)) {
        Ok(r) => match r.into_inner() { Ok(v) => v, Err(p) => std::panic::resume_unwind(p) },
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => panic!("HK-32: the session thread did not run the arming closure"),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => panic!("HK-32: the arming closure was dropped without running"),
    }
}

// RW-12 golden tests: pin the exact wire bytes, the error paths and the on_done count of the handshake before and after the state-machine rewrite.
type Rw12Results = std::sync::Arc<std::sync::Mutex<Vec<tr_handshake__Result>>>;

/// Starts a handshake whose on_done pushes every result it gets (so tests can assert it fires exactly once).
fn rw12_start(mediator: &mut HandshakeTest__MediatorMock, io: &shim::SharedPtr<tr_peerIo>, mode: tr_encryption_mode) -> (Box<tr_handshake>, Rw12Results) {
    let results: Rw12Results = Default::default();
    let sink = std::sync::Arc::clone(&results);
    let med = mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator;
    let hs = rw32_on_loop(mediator.session_, RW32Send((med, io.clone())), move |args: (*mut dyn tr_handshake__Mediator, shim::SharedPtr<tr_peerIo>)| {
        let (med, io) = args;
        tr_handshake::new(med, io, mode, Box::new(move |r: &tr_handshake__Result| {
        sink.lock().unwrap().push(r.clone());
        true
    }))
    });
    (hs, results)
}

fn rw12_wait_done(results: &Rw12Results) -> tr_handshake__Result {
    assert!(waitFor__2(&mut || !results.lock().unwrap().is_empty(), MaxWaitMsec));
    let all = results.lock().unwrap();
    assert_eq!(all.len(), 1, "on_done must fire exactly once");
    all[0].clone()
}

/// One nonblocking recv on the test side of the socket pair (through the safe sys_net wrapper; the peer address it reports is unused).
fn rw12_recv(sock: evutil_socket_t, buf: &mut [u8]) -> isize {
    let (mut from, mut from_len) = tr_socket_address::new__2(&tr_address::from_string(sv!("127.0.0.1")).unwrap(), tr_port::from_host(0)).to_sockaddr__2();
    crate::sys_net::sys_recvfrom(sock, buf, &mut from, &mut from_len)
}

fn rw12_recv_exact(sock: evutil_socket_t, n: usize) -> Vec<u8> {
    let mut got: Vec<u8> = Vec::new();
    assert!(waitFor__2(&mut || {
        let mut chunk = [0u8; 256];
        let want = (n - got.len()).min(chunk.len());
        let ret = rw12_recv(sock, &mut chunk[..want]);
        if ret > 0 {
            got.extend_from_slice(&chunk[..ret as usize]);
        }
        got.len() >= n
    }, MaxWaitMsec));
    got
}

/// True when nothing more is waiting on the test end of the socket.
fn rw12_nothing_pending(sock: evutil_socket_t) -> bool {
    let mut b = [0u8; 1];
    rw12_recv(sock, &mut b) <= 0
}

fn rw12_plain_handshake(hash: &tr_sha1_digest_t, peer_id: &tr_peer_id_t, flags: [u8; 8]) -> Vec<u8> {
    let mut v = tr_handshake::HandshakeName.to_vec();
    v.extend_from_slice(&flags);
    v.extend_from_slice(hash);
    v.extend_from_slice(peer_id);
    v
}

/// Our flags: LTEP (bit 43) and FEXT (bit 61), no DHT (the mock refuses it).
const RW12_OUR_FLAGS: [u8; 8] = [0, 0, 0, 0, 0, 0x10, 0, 0x04];

fn rw12_xor_hash(hash: &tr_sha1_digest_t, secret: &DH__key_bigend_t) -> [u8; 20] {
    let req2 = tr_sha1::digest((sv!("req2"), *hash));
    let req3 = tr_sha1::digest((sv!("req3"), secret));
    let mut x = [0u8; 20];
    for i in 0..20 {
        x[i] = req2[i] ^ req3[i];
    }
    x
}

TEST_F!(HandshakeTest, rw12_plaintext_incoming_reply_bytes, |this| {
    let peer_id = HandshakeTest::makeRandomPeerId();
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(this.TorrentWeAreSeeding.info_hash, this.TorrentWeAreSeeding);
    let (io, sock) = this.createIncomingIo(this.base.session_);
    this.sendToClient(sock, &rw12_plain_handshake(&this.TorrentWeAreSeeding.info_hash, &peer_id, [0; 8]));
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_CLEAR_PREFERRED);
    let res = rw12_wait_done(&results);
    EXPECT_TRUE!(res.is_connected);
    EXPECT_TRUE!(res.read_anything_from_peer);
    EXPECT_EQ!(Some(peer_id), res.peer_id);
    // exactly one 68-byte handshake in reply, nothing else
    let want = rw12_plain_handshake(&this.TorrentWeAreSeeding.info_hash, &this.TorrentWeAreSeeding.client_peer_id, RW12_OUR_FLAGS);
    EXPECT_EQ!(want, rw12_recv_exact(sock, 68));
    EXPECT_TRUE!(rw12_nothing_pending(sock));
    tr_net_close_socket(sock);
});

TEST_F!(HandshakeTest, rw12_plaintext_outgoing_first_bytes, |this| {
    let peer_id = HandshakeTest::makeRandomPeerId();
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(this.UbuntuTorrent.info_hash, this.UbuntuTorrent);
    let (io, sock) = this.createOutgoingIo(this.base.session_, &{ this.UbuntuTorrent.info_hash });
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_CLEAR_PREFERRED);
    // we speak first: our handshake is on the wire before the peer sends anything
    let want = rw12_plain_handshake(&this.UbuntuTorrent.info_hash, &this.UbuntuTorrent.client_peer_id, RW12_OUR_FLAGS);
    EXPECT_EQ!(want, rw12_recv_exact(sock, 68));
    EXPECT_TRUE!(results.lock().unwrap().is_empty());
    this.sendToClient(sock, &rw12_plain_handshake(&this.UbuntuTorrent.info_hash, &peer_id, [0; 8]));
    let res = rw12_wait_done(&results);
    EXPECT_TRUE!(res.is_connected);
    EXPECT_EQ!(Some(peer_id), res.peer_id);
    // the reply was already sent: no second handshake
    EXPECT_TRUE!(rw12_nothing_pending(sock));
    tr_net_close_socket(sock);
});

TEST_F!(HandshakeTest, rw12_mse_outgoing_wire_bytes, |this| {
    let peer_id = HandshakeTest::makeRandomPeerId();
    let hash = this.UbuntuTorrent.info_hash;
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(hash, this.UbuntuTorrent);
    let (io, sock) = this.createOutgoingIo(this.base.session_, &hash);
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_ENCRYPTION_PREFERRED);
    // Ya: our 96-byte public key then the mock's 10 bytes of pad
    let ya = rw12_recv_exact(sock, 96 + 10);
    EXPECT_EQ!(vec![b' '; 10], ya[96..].to_vec());
    let mut dh = DH::new(&DH::randomPrivateKey());
    let mut our_pub: DH__key_bigend_t = [0; DH::KeySize];
    our_pub.copy_from_slice(&ya[..96]);
    dh.setPeerPublicKey(&our_pub);
    let mut yb = dh.publicKey().to_vec();
    yb.extend_from_slice(&[b' '; 10]);
    this.sendToClient(sock, &yb);
    // then HASH('req1', S), HASH('req2', SKEY) xor HASH('req3', S), and ENCRYPT(VC, crypto_provide, len(PadC)=0, len(IA)=68, IA)
    let wire = rw12_recv_exact(sock, 20 + 20 + 8 + 4 + 2 + 2 + 68);
    EXPECT_EQ!(tr_sha1::digest((sv!("req1"), dh.secret())).to_vec(), wire[..20].to_vec());
    EXPECT_EQ!(rw12_xor_hash(&hash, dh.secret()).to_vec(), wire[20..40].to_vec());
    let mut filter = Filter::new();
    filter.decrypt_init(true, &dh, &hash);
    let mut plain = wire[40..].to_vec();
    filter.decrypt_in_place(&mut plain);
    let mut want = vec![0u8; 8];
    want.extend_from_slice(&2u32.to_be_bytes());
    want.extend_from_slice(&0u16.to_be_bytes());
    want.extend_from_slice(&68u16.to_be_bytes());
    want.extend_from_slice(&rw12_plain_handshake(&hash, &this.UbuntuTorrent.client_peer_id, RW12_OUR_FLAGS));
    EXPECT_EQ!(want, plain);
    // finish: ENCRYPT(VC, crypto_select=RC4, len(PadD)=0, peer handshake)
    let mut enc = Filter::new();
    enc.encrypt_init(true, &dh, &hash);
    let mut reply = vec![0u8; 8];
    reply.extend_from_slice(&2u32.to_be_bytes());
    reply.extend_from_slice(&0u16.to_be_bytes());
    reply.extend_from_slice(&rw12_plain_handshake(&hash, &peer_id, [0; 8]));
    enc.encrypt_in_place(&mut reply);
    this.sendToClient(sock, &reply);
    let res = rw12_wait_done(&results);
    EXPECT_TRUE!(res.is_connected);
    EXPECT_TRUE!(res.read_anything_from_peer);
    EXPECT_EQ!(Some(peer_id), res.peer_id);
    tr_net_close_socket(sock);
});

TEST_F!(HandshakeTest, rw12_mse_incoming_wire_bytes, |this| {
    let peer_id = HandshakeTest::makeRandomPeerId();
    let hash = this.UbuntuTorrent.info_hash;
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(hash, this.UbuntuTorrent);
    let (io, sock) = this.createIncomingIo(this.base.session_);
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_ENCRYPTION_PREFERRED);
    let mut dh = DH::new(&DH::randomPrivateKey());
    let mut ya = dh.publicKey().to_vec();
    ya.extend_from_slice(&[b' '; 10]);
    this.sendToClient(sock, &ya);
    // Yb: our public key, then 10 bytes of pad
    let yb = rw12_recv_exact(sock, 96 + 10);
    EXPECT_EQ!(vec![b' '; 10], yb[96..].to_vec());
    let mut our_pub: DH__key_bigend_t = [0; DH::KeySize];
    our_pub.copy_from_slice(&yb[..96]);
    dh.setPeerPublicKey(&our_pub);
    // the initiator's second message
    let mut msg = tr_sha1::digest((sv!("req1"), dh.secret())).to_vec();
    msg.extend_from_slice(&rw12_xor_hash(&hash, dh.secret()));
    let mut enc = Filter::new();
    enc.encrypt_init(false, &dh, &hash);
    let mut tail = vec![0u8; 8];
    tail.extend_from_slice(&2u32.to_be_bytes());
    tail.extend_from_slice(&0u16.to_be_bytes());
    tail.extend_from_slice(&68u16.to_be_bytes());
    tail.extend_from_slice(&rw12_plain_handshake(&hash, &peer_id, [0; 8]));
    enc.encrypt_in_place(&mut tail);
    msg.extend_from_slice(&tail);
    this.sendToClient(sock, &msg);
    let res = rw12_wait_done(&results);
    EXPECT_TRUE!(res.is_connected);
    EXPECT_TRUE!(res.read_anything_from_peer);
    EXPECT_EQ!(Some(peer_id), res.peer_id);
    EXPECT_EQ!(hash, io_torrent_hash(&io));
    // our answer: ENCRYPT(VC, crypto_select=RC4, len(PadD)=0), then our handshake, all on one keystream
    let wire = rw12_recv_exact(sock, 8 + 4 + 2 + 68);
    let mut filter = Filter::new();
    filter.decrypt_init(false, &dh, &hash);
    let mut plain = wire.clone();
    filter.decrypt_in_place(&mut plain);
    let mut want = vec![0u8; 8];
    want.extend_from_slice(&2u32.to_be_bytes());
    want.extend_from_slice(&0u16.to_be_bytes());
    want.extend_from_slice(&rw12_plain_handshake(&hash, &this.UbuntuTorrent.client_peer_id, RW12_OUR_FLAGS));
    EXPECT_EQ!(want, plain);
    tr_net_close_socket(sock);
});

TEST_F!(HandshakeTest, rw12_bad_protocol_prefix_fails_once, |this| {
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(this.UbuntuTorrent.info_hash, this.UbuntuTorrent);
    let (io, sock) = this.createOutgoingIo(this.base.session_, &{ this.UbuntuTorrent.info_hash });
    let mut bad = rw12_plain_handshake(&this.UbuntuTorrent.info_hash, &HandshakeTest::makeRandomPeerId(), [0; 8]);
    bad[1] = b'X';
    this.sendToClient(sock, &bad);
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_CLEAR_PREFERRED);
    let res = rw12_wait_done(&results);
    EXPECT_FALSE!(res.is_connected);
    EXPECT_TRUE!(res.read_anything_from_peer);
    EXPECT_FALSE!(res.peer_id.is_some());
    // only our own opening handshake was written
    EXPECT_EQ!(68, rw12_recv_exact(sock, 68).len());
    EXPECT_TRUE!(rw12_nothing_pending(sock));
    tr_net_close_socket(sock);
});

TEST_F!(HandshakeTest, rw12_encryption_required_rejects_plaintext, |this| {
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(this.TorrentWeAreSeeding.info_hash, this.TorrentWeAreSeeding);
    let (io, sock) = this.createIncomingIo(this.base.session_);
    this.sendToClient(sock, &rw12_plain_handshake(&this.TorrentWeAreSeeding.info_hash, &HandshakeTest::makeRandomPeerId(), [0; 8]));
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_ENCRYPTION_REQUIRED);
    let res = rw12_wait_done(&results);
    EXPECT_FALSE!(res.is_connected);
    EXPECT_FALSE!(res.peer_id.is_some());
    EXPECT_TRUE!(rw12_nothing_pending(sock));
    tr_net_close_socket(sock);
});

TEST_F!(HandshakeTest, rw12_wrong_info_hash_outgoing_fails_once, |this| {
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(this.UbuntuTorrent.info_hash, this.UbuntuTorrent);
    mediator.torrents.insert(this.TorrentWeAreSeeding.info_hash, this.TorrentWeAreSeeding);
    let (io, sock) = this.createOutgoingIo(this.base.session_, &{ this.UbuntuTorrent.info_hash });
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_CLEAR_PREFERRED);
    this.sendToClient(sock, &rw12_plain_handshake(&this.TorrentWeAreSeeding.info_hash, &HandshakeTest::makeRandomPeerId(), [0; 8]));
    let res = rw12_wait_done(&results);
    EXPECT_FALSE!(res.is_connected);
    EXPECT_FALSE!(res.peer_id.is_some());
    tr_net_close_socket(sock);
});

TEST_F!(HandshakeTest, rw12_connected_to_self_is_not_connected, |this| {
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(this.UbuntuTorrent.info_hash, this.UbuntuTorrent);
    let (io, sock) = this.createOutgoingIo(this.base.session_, &{ this.UbuntuTorrent.info_hash });
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_CLEAR_PREFERRED);
    this.sendToClient(sock, &rw12_plain_handshake(&this.UbuntuTorrent.info_hash, &this.UbuntuTorrent.client_peer_id, [0; 8]));
    let res = rw12_wait_done(&results);
    EXPECT_FALSE!(res.is_connected);
    EXPECT_TRUE!(res.read_anything_from_peer);
    EXPECT_EQ!(Some(this.UbuntuTorrent.client_peer_id), res.peer_id);
    tr_net_close_socket(sock);
});

TEST_F!(HandshakeTest, rw12_peer_hangup_fires_on_error_once, |this| {
    let mut mediator = HandshakeTest__MediatorMock::new(this.base.session_);
    mediator.torrents.insert(this.TorrentWeAreSeeding.info_hash, this.TorrentWeAreSeeding);
    let (io, sock) = this.createIncomingIo(this.base.session_);
    let (_hs, results) = rw12_start(&mut mediator, &io, TR_CLEAR_PREFERRED);
    tr_net_close_socket(sock);
    let res = rw12_wait_done(&results);
    EXPECT_FALSE!(res.is_connected);
    EXPECT_FALSE!(res.read_anything_from_peer);
    EXPECT_FALSE!(res.peer_id.is_some());
});

// Timeout path: a timer the test fires by hand, so the 30 s handshake timeout runs at once.
use crate::shim::milliseconds;
type Rw12TimerSlot = std::sync::Arc<std::sync::Mutex<Option<Box<dyn FnMut()>>>>;

struct Rw12ManualTimer {
    slot: Rw12TimerSlot,
}
impl Timer for Rw12ManualTimer {
    fn stop(&mut self) {}
    fn set_callback(&mut self, callback: Box<dyn FnMut() + Send>) { *self.slot.lock().unwrap() = Some(callback); }
    fn set_repeating(&mut self, _repeating: bool) {}
    fn set_interval(&mut self, _msec: milliseconds) {}
    fn start(&mut self) {}
    fn interval(&self) -> milliseconds { milliseconds::from(shim::seconds(30)) }
    fn is_repeating(&self) -> bool { false }
}

struct Rw12ManualTimerMaker {
    slot: Rw12TimerSlot,
}
impl TimerMaker for Rw12ManualTimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> { Some(Box::new(Rw12ManualTimer { slot: std::sync::Arc::clone(&self.slot) })) }
}

/// The mock mediator with the timer maker swapped for the manual one.
struct Rw12TimerMediator {
    inner: HandshakeTest__MediatorMock,
    maker: Rw12ManualTimerMaker,
}
impl tr_handshake__Mediator for Rw12TimerMediator {
    fn torrent(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> { self.inner.torrent(info_hash) }
    fn torrent_from_obfuscated(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> { self.inner.torrent_from_obfuscated(info_hash) }
    fn timer_maker(&self) -> &dyn TimerMaker { &self.maker }
    fn allows_dht(&self) -> bool { self.inner.allows_dht() }
    fn pad(&self, setme: &mut [u8]) -> usize { self.inner.pad(setme) }
    fn private_key(&self) -> DH__private_key_bigend_t { self.inner.private_key() }
    fn set_utp_failed(&mut self, info_hash: &tr_sha1_digest_t, socket_address: &tr_socket_address) { self.inner.set_utp_failed(info_hash, socket_address) }
}

/// Runs the registered timer callback once, as the timer would when it expires.
fn rw12_fire_timer(slot: &Rw12TimerSlot) {
    let taken = slot.lock().unwrap().take();
    let mut callback = taken.expect("the handshake registered a timer callback");
    callback();
    *slot.lock().unwrap() = Some(callback);
}

TEST_F!(HandshakeTest, rw12_timeout_fires_on_done_once_with_failure, |this| {
    let mut mediator = Rw12TimerMediator { inner: HandshakeTest__MediatorMock::new(this.base.session_), maker: Rw12ManualTimerMaker { slot: Default::default() } };
    mediator.inner.torrents.insert(this.TorrentWeAreSeeding.info_hash, this.TorrentWeAreSeeding);
    let slot = std::sync::Arc::clone(&mediator.maker.slot);
    let (io, sock) = this.createIncomingIo(this.base.session_);
    let results: Rw12Results = Default::default();
    let sink = std::sync::Arc::clone(&results);
    let med = &mut mediator as *mut Rw12TimerMediator as *mut dyn tr_handshake__Mediator;
    let _hs = rw32_on_loop(this.base.session_, RW32Send((med, io.clone())), move |args: (*mut dyn tr_handshake__Mediator, shim::SharedPtr<tr_peerIo>)| {
        let (med, io) = args;
        tr_handshake::new(med, io, TR_CLEAR_PREFERRED, Box::new(move |r: &tr_handshake__Result| {
        sink.lock().unwrap().push(r.clone());
        true
    }))
    });
    EXPECT_TRUE!(results.lock().unwrap().is_empty());
    rw12_fire_timer(&slot);
    {
        let all = results.lock().unwrap();
        EXPECT_EQ!(1, all.len());
        EXPECT_FALSE!(all[0].is_connected);
        EXPECT_FALSE!(all[0].read_anything_from_peer);
        EXPECT_FALSE!(all[0].peer_id.is_some());
    }
    // a second expiry and a later peer handshake must not fire on_done again
    rw12_fire_timer(&slot);
    this.sendToClient(sock, &rw12_plain_handshake(&this.TorrentWeAreSeeding.info_hash, &HandshakeTest::makeRandomPeerId(), [0; 8]));
    let start = std::time::Instant::now();
    waitFor__2(&mut || start.elapsed() >= std::time::Duration::from_millis(200), MaxWaitMsec);
    EXPECT_EQ!(1, results.lock().unwrap().len());
    tr_net_close_socket(sock);
});
