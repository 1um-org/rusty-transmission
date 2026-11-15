# TT5j-5 notes (Phase 2 Wave 5, sub-wave 5j, test translator TT)

Range: upstream `tests/libtransmission/handshake-test.cc` lines 1-318 (part .01 of 3 in the split, D-132).

## Files

- `crates/libtransmission/parts/handshake_test.cc.01.rs.part`: starts with `use crate::*;` and `use std::ffi::{c_char, c_void};`, then the `//@ upstream: tests/libtransmission/handshake-test.cc` line, then 318 `//|` lines (the whole range, blank line 318 included). Contains the class `HandshakeTest` (with nested `HandshakeTest__MediatorMock`), its fixture impl, and TEST_F `incomingPlaintext`, `incomingPlaintextUnknownInfoHash`, `outgoingPlaintext`.
- The `//|` stream was generated from the upstream file by a script (no retyped original text).

## Verification (RULEBOOK 1.4)

- `//|` lines: 318 (= range length). `//@` lines: 1.
- Assembled with `target/host/debug/line-check scaffold --upstream upstream tests/libtransmission/handshake-test.cc` lines 319-523 (205 lines) in scratch `TT5j-5/assembled.rs`: `line-check --upstream upstream` prints `OK (1 sections, 523 lines)`.
- No cargo run. No `lib.rs`, `tests/mod.rs`, other module or test edited. DEVIATIONS.md not touched.

## Counts, range 1-318 (upstream vs Rust part .01)

| Item | Upstream | Rust part |
|---|---|---|
| TEST_F | 3 | 3 (`HandshakeTest_incomingPlaintext`, `HandshakeTest_incomingPlaintextUnknownInfoHash`, `HandshakeTest_outgoingPlaintext`) |
| EXPECT_TRUE / EXPECT_FALSE | 7 / 2 | 7 / 2 |
| EXPECT_EQ | 15 | 15 (the `EXPECT_EQ(0, ...)` socket checks included) |
| ASSERT_TRUE | 3 | 3 (each followed by `let res = res.unwrap();`) |
| EXPECT/ASSERT total | 27 | 27 |

Gaps (`[gap:`): none. Test deviations (`[deviation: test]`): none. fmt-replacement sites (DEV rows): none in 1-318 (the range has no fmt/cerr use), so DEV ids `handshake_test.001-049` are unused by this part.

Own-line tags in the part: `[no-equivalent: ...]` for includes (std, `already imported` for the POSIX headers in the `#else` branch, `replaced library googletest`), `[no-equivalent-block: out-of-scope platform]` on `#ifdef _WIN32` (the `ws2tcpip.h` branch), `static_assert` (sendToClient), `using-directive`, `namespace flattened`, `access specifier`, `field; see struct ... below`.

## Non-rule forms (rule-mandated, not deviations)

- `[&res]` capture in `waitFor` is `&mut || res.is_some()` (closure over a local, synchronous).
- `startHandshake` default argument `encryption_mode = TR_CLEAR_PREFERRED`: the parameter stays, every call site passes `TR_CLEAR_PREFERRED` (R4.12).
- `[&result]` capture in the handshake done-callback: `Box<dyn FnMut>` is `'static`, so the closure captures `result__p: *mut Option<tr_handshake__Result>` taken before the call, with a SAFETY note (D-040 / R4.16 form, as TT5i-1).
- `std::optional` comparisons: `EXPECT_EQ(peer_id, res->peer_id)` is `EXPECT_EQ!(Some(peer_id), res.peer_id)`; `EXPECT_TRUE(res->peer_id)` is `.is_some()` (R4.10/R4.11).
- `*io->torrent_hash()` through a `shared_ptr` is `unsafe { *(*io.get()).torrent_hash() }` (`SharedPtr::get()`, shim/ptr.rs:132; SharedPtr has no Deref). Every unsafe use has its own SAFETY line above.
- `std::fill_n` is `unsafe { for i in 0..10 { … } }` (strings-containers.md). `std::copy` into arrays is `copy_from_slice`. `std::copy_n` into `private_key_` likewise.
- `tr_sha1_digest_t{}` is `tr_sha1_digest_t::default()`.
- `#define LOCAL_SOCKETPAIR_AF TR_IF_WIN32(AF_INET, AF_UNIX)` is `pub const LOCAL_SOCKETPAIR_AF: i32 = TR_IF_WIN32!(libc::AF_INET, libc::AF_UNIX);` (tr_macros.rs:52, `#[macro_export]`).

## Helpers and fixture names written in part .01 (for part .02)

Use exactly these names and signatures in .02:

| Upstream | Rust (part .01) | Notes |
|---|---|---|
| `auto constexpr MaxWaitMsec = 5000;` | `pub const MaxWaitMsec: i32 = 5000;` | passed to `waitFor__2` (int overload) |
| `LOCAL_SOCKETPAIR_AF` (`#define`) | `pub const LOCAL_SOCKETPAIR_AF: i32` | see above |
| `class HandshakeTest : public SessionTest` | `pub struct HandshakeTest { pub base: SessionTest, DefaultPeerSockAddr: tr_socket_address, TorrentWeAreSeeding: tr_handshake__Mediator__TorrentInfo, UbuntuTorrent: tr_handshake__Mediator__TorrentInfo }` + `impl Fixture for HandshakeTest` (`__new`, `SetUpTestSuite`, `SetUp`, `TearDown`) | `TEST_F!(HandshakeTest, name, \|this\| { … })`; fields reached as `this.TorrentWeAreSeeding`, `this.UbuntuTorrent`, `this.base.session_` |
| `MediatorMock` (nested) | `pub struct HandshakeTest__MediatorMock { pub session_: *mut tr_session, pub torrents: BTreeMap<tr_sha1_digest_t, tr_handshake__Mediator__TorrentInfo>, pub private_key_: DH__private_key_bigend_t }` | `HandshakeTest__MediatorMock::new(session: *mut tr_session) -> Self`; `impl tr_handshake__Mediator for …` (7 forwarders) |
| `MediatorMock::setPrivateKeyFromBase64(std::string_view)` | `pub fn setPrivateKeyFromBase64(&mut self, b64: &[u8])` (inherent) | |
| `sendToClient(sock, data)` (template) | `pub fn sendToClient<Span: AsRef<[u8]> + ?Sized>(&self, sock: evutil_socket_t, data: &Span)` | call with a reference: `this.sendToClient(sock, &peer_id)`; for a `&[u8]` value, pass it bare (`HandshakeTest::PlaintextProtocolName`) |
| `sendB64ToClient(sock, b64)` | `pub fn sendB64ToClient(&self, sock: evutil_socket_t, b64: &[u8])` | |
| `ReservedBytesNoExtensions` (static constexpr) | `HandshakeTest::ReservedBytesNoExtensions: [u8; 8]` (assoc const) | pass as `&HandshakeTest::ReservedBytesNoExtensions` |
| `PlaintextProtocolName` (static constexpr) | `HandshakeTest::PlaintextProtocolName: &[u8]` (assoc const) | |
| `createIncomingIo(session)` | `pub fn createIncomingIo(&self, session: *mut tr_session) -> (shim::SharedPtr<tr_peerIo>, evutil_socket_t)` | `let (io, sock) = this.createIncomingIo(this.base.session_);` |
| `createOutgoingIo(session, info_hash)` | `pub fn createOutgoingIo(&self, session: *mut tr_session, info_hash: &tr_sha1_digest_t) -> (shim::SharedPtr<tr_peerIo>, evutil_socket_t)` | |
| `makePeerId(std::string_view)` (static constexpr) | `pub fn makePeerId(sv: &[u8]) -> tr_peer_id_t` (assoc fn) | .02 uses `HandshakeTest::makePeerId(sv!("-TR300Z-w4bd4mkebkbi"))` |
| `makeRandomPeerId()` (static) | `pub fn makeRandomPeerId() -> tr_peer_id_t` (assoc fn) | `HandshakeTest::makeRandomPeerId()` |
| `startHandshake(res, &mediator, io[, mode])` (static) | `pub fn startHandshake(result: &mut Option<tr_handshake__Result>, mediator: *mut dyn tr_handshake__Mediator, peer_io: &shim::SharedPtr<tr_peerIo>, encryption_mode: tr_encryption_mode) -> Box<tr_handshake>` | assoc fn: `HandshakeTest::startHandshake(&mut res, &mut mediator as *mut HandshakeTest__MediatorMock as *mut dyn tr_handshake__Mediator, &io, TR_CLEAR_PREFERRED)` (mode passed explicitly, R4.12) |

Test-body idioms used in part .01 (copy them in .02): `let mut res: Option<tr_handshake__Result> = None;`, `waitFor__2(&mut || res.is_some(), MaxWaitMsec);`, `ASSERT_TRUE!(res.is_some()); let res = res.unwrap();`, `mediator.torrents.insert(k, v);`, `EXPECT_EQ!(Some(peer_id), res.peer_id);`, `tr_net_close_socket(sock);` at the end of each test.

## Signatures used (Rust definition file:line)

- `tr_handshake__Result { io: shim::SharedPtr<tr_peerIo>, peer_id: Option<tr_peer_id_t>, read_anything_from_peer: bool, is_connected: bool }` (handshake.rs:98, derives Clone, Debug).
- `tr_handshake__Mediator__TorrentInfo { info_hash, client_peer_id, id: tr_torrent_id_t, is_done, is_running }` (handshake.rs:127, Copy).
- `trait tr_handshake__Mediator` (handshake.rs:157): `torrent(&self, &tr_sha1_digest_t)`, `torrent_from_obfuscated`, `timer_maker(&mut self) -> &mut dyn TimerMaker`, `allows_dht(&self)`, `pad(&self, *mut c_void, usize) -> usize`, `private_key(&self) -> DH__private_key_bigend_t` (provided), `set_utp_failed(&mut self, …)`.
- `tr_handshake::new(mediator: *mut dyn tr_handshake__Mediator, peer_io: shim::SharedPtr<tr_peerIo>, mode_in: tr_encryption_mode, on_done: tr_handshake__DoneFunc) -> Box<Self>` (handshake.rs:2242); `tr_handshake__DoneFunc = Box<dyn FnMut(&tr_handshake__Result) -> bool>` (handshake.rs:106).
- `tr_peerIo::new_incoming(session, parent: *mut tr_bandwidth, socket: tr_peer_socket) -> shim::SharedPtr<tr_peerIo>` (peer_io.rs:1005); `pub(crate) fn create(session, socket: tr_peer_socket, parent: *mut tr_bandwidth, info_hash: Option<&tr_sha1_digest_t>, is_incoming: bool, is_seed: bool) -> shim::SharedPtr<tr_peerIo>` (peer_io.rs:943); `torrent_hash(&self) -> &tr_sha1_digest_t` (peer_io.rs:418).
- `tr_peer_socket::new__2(session: &tr_session, socket_address: &tr_socket_address, sock: tr_socket_t) -> Self` (peer_socket.rs:308).
- `tr_socket_address::new__2(address: &tr_address, port: tr_port) -> Self` (net.rs:872); `tr_port::from_host(hport: u16)` (net.rs:133); `tr_address::from_string(&[u8]) -> Option<tr_address>` (net.rs:2188); `tr_net_close_socket(sockfd: tr_socket_t)` (net.rs:2121).
- `tr_sha1::digest<Args: tr_sha1__Args>(args)` (crypto_utils.rs:107; one-element form `digest((sv!("x"),))`); `tr_sha1_from_string(&[u8]) -> Option<tr_sha1_digest_t>` (crypto_utils.rs:921); `tr_sha1_to_string(&tr_sha1_digest_t) -> tr_sha1_string` (crypto_utils.rs:887); `tr_base64_decode(&[u8]) -> Vec<u8>` (crypto_utils.rs:789); `tr_rand_obj::<T: Copy>()` (crypto_utils.rs:302).
- `tr_peerIdInit() -> tr_peer_id_t` (session.rs:4024); `tr_session::timerMaker(&mut self) -> &mut dyn TimerMaker` (session.rs:1886, `impl tr_session` at 1885); `tr_session.top_bandwidth_` (session.rs:3655, pub).
- `waitFor__2(test: &mut dyn FnMut() -> bool, msec: i32) -> bool` (test_fixtures.rs:175; overload chosen by the `int` MaxWaitMsec, OVERLOADS-style ordinal 2); `SessionTest` (test_fixtures.rs:1098); `SessionTest.session_` pub(crate).
- `DH__private_key_bigend_t = [u8; DH::PrivateKeySize]` (peer_mse.rs:69, PrivateKeySize = 20 at peer_mse.rs:56).
- `TR_CLEAR_PREFERRED: tr_encryption_mode` (transmission.rs:142); `tr_encryption_mode(pub u8)` (transmission.rs:150); `tr_torrent_id_t = i32` (transmission.rs:61).
- `tr_peer_id_t = [u8; 20]` (tr_macros.rs:108); `tr_sha1_digest_t = [u8; 20]` (tr_macros.rs:111); `TR_IF_WIN32!` (tr_macros.rs:52).
- `tr_strerror(i32) -> *const c_char` (utils.rs:874); `shim::errno()` (shim/sys.rs:21); `shim::cstr_to_sv`; `shim::B(&[u8])` (shim/strings.rs:21).
- `evutil_socket_t = c_int` (shim/sys.rs:19; also from tr-libevent-sys bindings); `evutil_socketpair(c_int, c_int, c_int, *mut c_int) -> c_int` and `evutil_make_socket_nonblocking` (tr-libevent-sys bindings, allowlisted in crates/tr-libevent-sys/build.rs).
- `sv!` (shim/strings.rs:9); EXPECT/ASSERT macros (shim/gtest.rs:300-335; operands bound by reference, so `io` and `res` are not moved).
- `SharedPtr`: `Clone`, `PartialEq`, `Debug` (shim/ptr.rs:229, 238, 244), `get(&self) -> *mut T` (shim/ptr.rs:132).
- `tr_strbuf<u8, N>: PartialEq` (tr_strbuf.rs:731) for `tr_sha1_string` comparisons.

## Build-fix reconcile points

- `use libc;` follows `#include <cerrno>` (first C std header, names used through libc: `libc::send`, `libc::SOCK_STREAM`, `libc::AF_*`). `<sys/socket.h>` and `<unistd.h>` are `already imported`.
- `use crate::bandwidth::*;` is added after the `session.h` line for the `tr_bandwidth` type named in the `new_incoming`/`create` casts. Drop it if `session::*` already re-exports it.
- `evutil_socket_t` comes from `use tr_libevent_sys::*;` (peer_io.rs:36 precedent). If the glob collides with `shim::sys::evutil_socket_t` (shim/sys.rs:19), the build-fix picks one.
- `tr_peerIo::create` is `pub(crate)`; all calls are inside the crate, so no change expected.
- The `(sv!("req2"), info.info_hash)` tuple form relies on `tr_sha1__Arg` for `[u8; 20]` (crypto_utils.rs:139).
- `let str = …` in `setPrivateKeyFromBase64` shadows nothing (`str` is a primitive type name, not a keyword); rename to `str_` if the compiler objects.
- The `HandshakeTest__MediatorMock` trait forwarders call the inherent methods of the same name by path (`HandshakeTest__MediatorMock::torrent(self, …)`); inherent methods take precedence.
- The TEST_F closure bodies read `this.base.session_` (pub(crate) on `SessionTest`).
- Per the test-file rules, the `[no-equivalent: …]` tags for `#include <sys/socket.h>` (`already imported`) assume the `use libc;` line above.

## Commit

Output and this notes file are committed with a pathspec commit (see the git log entry for TT5j-5).
