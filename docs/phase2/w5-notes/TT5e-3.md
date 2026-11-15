# TT5e-3 notes (Phase 2 Wave 5, sub-wave 5e, role TT)

Files:
- `crates/libtransmission/parts/announcer_udp_test.cc.01.rs.part` (upstream `tests/libtransmission/announcer-udp-test.cc` lines 1-399, holds the `//@` line). Ends with the blank line 399 as `//|`.
- Part .02 (lines 400-...) and .03 are translated after this part and must use the names below.

Verification: part assembled with `line-check scaffold` lines 401-1254 (upstream 400-1253) into a scratch file; `line-check --upstream upstream` prints OK (1253 lines, 1 section). 399 `//|` lines in the part. No cargo run. No lib.rs, tests/mod.rs or module edits.

## Counts vs upstream (lines 1-399)

| | upstream | Rust part |
|---|---|---|
| TEST_F | 1 (canInstantiate) | 1 |
| EXPECT/ASSERT (active) | 50 (+1 ASSERT in sendto; 2 commented-out EXPECT_EQ at 324-325 kept as comments) | 50 |

Gaps (`[gap:`): 0. DEV ids: none. UB ids: none.

## Deviations (`[deviation: test]`, test-only)

1. `dns_lookup`: C++ derefs an optional after a failed EXPECT_TRUE; Rust uses `is_some_and` for the EXPECT and `unwrap()` on the return path.
2. `waitForAnnouncerToSendMessage`: C++ `front()` on an empty deque is UB; Rust `front_mut().unwrap()` panics.
3. `parseConnectionRequest` (and the other `std::vector<char>` helpers): `std::vector<char>` is `Vec<u8>`.

Other non-rule forms (no tag, test-only): C++ default arguments of `waitForAnnouncerToSendMessage` become explicit `*mut` parameters (callers pass `std::ptr::null_mut()`); `time(nullptr)` is `shim::time_now()`; `200ms` / `5s` (waitFor default) are `milliseconds(200)` / `milliseconds(5000)`; C-style `for` loops are `while` loops (as bitfield_test.rs); `static_cast<int>(actual.key)` is dropped because `tr_announce_key_t = u32` (tr_macros.rs:101); `std::deque` is `VecDeque`; `std::unique_ptr<event_base>` is `evhelpers::evbase_unique_ptr`; `tr_announcer_udp::create` is called as `<dyn tr_announcer_udp>::create`; the `Sent` constructor takes `&[u8]` (ptr+len built with `shim::slice_from_raw_parts`).

Overload suffixes (`expectEqual__2..4`) are chosen here; OVERLOADS.tsv has no entry for them (build-fix may reconcile).

## Fixture and helper signatures (for parts .02/.03)

Types and aliases (part .01):
- `pub type tau_connection_t = u64;` `pub type tau_transaction_t = u32;` `pub type MessageBuffer = StackBuffer<4096, u8>;` (tr_buffer.rs:800)

Fixture:
- `pub struct AnnouncerUdpTest { pub base: TransmissionTest }`. `impl Fixture` gives `__new()`, `SetUpTestSuite()`, `SetUp(&mut self)` (calls `self.base.SetUp()` then `tr_timeUpdate(shim::time_now())`). Test-body uses: `AnnouncerUdpTest__MockMediator::new()`, `AnnouncerUdpTest::<helper>(...)` for static helpers, `Self::<CONST>` inside helpers, `AnnouncerUdpTest::<CONST>` in bodies.

Nested mock:
- `pub struct AnnouncerUdpTest__MockMediator { pub sent_: VecDeque<AnnouncerUdpTest__MockMediator__Sent>, pub event_base_: evhelpers::evbase_unique_ptr }`
- `AnnouncerUdpTest__MockMediator::new() -> Self`, `fn eventBase(&self) -> *mut event_base`.
- `impl tr_announcer_udp__Mediator for AnnouncerUdpTest__MockMediator` (sendto, announce_ip, dns_lookup override; trait at announcer.rs:284).
- `pub struct AnnouncerUdpTest__MockMediator__Sent { pub buf_: Vec<u8>, pub ss_: libc::sockaddr_storage, pub sslen_: libc::socklen_t }`; `::new() -> Self`; `::new__2(buf: &[u8], sa: *const libc::sockaddr, salen: libc::socklen_t) -> Self`.

Static helpers (`impl AnnouncerUdpTest`):
- `expectEqual(&tr_scrape_response, &tr_scrape_response)`
- `expectEqual__2(&tr_scrape_request, &Vec<tr_sha1_digest_t>)`
- `expectEqual__3(&tr_announce_request, &AnnouncerUdpTest__UdpAnnounceReq)`
- `expectEqual__4(&tr_announce_response, &tr_announce_response)`
- `parseConnectionRequest(&Vec<u8>) -> tau_transaction_t`
- `buildScrapeRequestFromResponse(&tr_scrape_response) -> tr_scrape_request`
- `buildSimpleScrapeRequestAndResponse() -> (tr_scrape_request, tr_scrape_response)`
- `parseScrapeRequest(&Vec<u8>, tau_connection_t) -> (tau_transaction_t, Vec<tr_sha1_digest_t>)`
- `waitForAnnouncerToSendMessage(mediator: &mut AnnouncerUdpTest__MockMediator, from: *mut libc::sockaddr, fromlen: *mut libc::socklen_t) -> Vec<u8>`
- `sendError(announcer: &mut dyn tr_announcer_udp, transaction_id: tau_transaction_t, errmsg: &[u8], from: *const libc::sockaddr, fromlen: libc::socklen_t) -> bool`
- `sendConnectionResponse(announcer: &mut dyn tr_announcer_udp, transaction_id: tau_transaction_t, from: *const libc::sockaddr, fromlen: libc::socklen_t) -> tau_connection_t`
- `parseAnnounceRequest(&Vec<u8>, connection_id: u64) -> AnnouncerUdpTest__UdpAnnounceReq`
- `createUpkeepTimer(mediator: &mut AnnouncerUdpTest__MockMediator, announcer: *mut Option<Box<dyn tr_announcer_udp>>) -> Option<Box<dyn Timer>>`

Nested data:
- `pub struct AnnouncerUdpTest__UdpAnnounceReq { connection_id: u64, action: u32, transaction_id: tau_transaction_t, info_hash: tr_sha1_digest_t, peer_id: tr_peer_id_t, downloaded: u64, left: u64, uploaded: u64, event: u32, ip_address: u32, key: u32, num_want: u32, port: u16 }`; `::new()` (num_want = u32::MAX, others zero).

Constants (`impl AnnouncerUdpTest`): `ProtocolId: u64`, `ConnectAction: u32`, `AnnounceAction: u32`, `ScrapeAction: u32`, `ErrorAction: u32`, `DefaultScrapeUrl: &'static [u8]`.

Test macro for this range: `TEST_F!(AnnouncerUdpTest, canInstantiate, |this| { ... });` (fn `AnnouncerUdpTest_canInstantiate`).

## Rust definitions used (file:line)

- announcer.rs:284 `trait tr_announcer_udp__Mediator` (sendto, announce_ip, dns_lookup provided); announcer.rs:316 `trait tr_announcer_udp`.
- announcer_udp.rs:1802 `impl dyn tr_announcer_udp { pub fn create(mediator: &mut dyn tr_announcer_udp__Mediator) }`.
- announcer_common.rs:159 `tr_announce_request`, :298 `tr_announce_response`, :379 `tr_scrape_request`, :427 `tr_scrape_response_row`, :484 `tr_scrape_response` (each has `new()`).
- net.rs:1110 `tr_socket_address`; net.rs:872 `new__2(&tr_address, tr_port)`; net.rs:2597 `from_sockaddr(Option<&libc::sockaddr>)`; net.rs:2188 `tr_address::from_string(&[u8])`; net.rs:151 `tr_port::host()`.
- tr_buffer.rs:652/675 `StackBuffer::new()` / `new__2(&ContiguousContainer)`; tr_buffer.rs:692 `size()`; BufferReader `to_uint*`, `to_buf`, `empty()` (tr_buffer.rs:241, 271-296); BufferWriter `add(ptr, len)`, `add_uint*` (tr_buffer.rs:537-587).
- test_fixtures.rs:186 `waitFor__3(evb, &mut dyn FnMut() -> bool, milliseconds)`.
- timer_ev.rs:40 `EvTimerMaker::new(*mut event_base)`; timer_ev.rs:411 `create(&mut self) -> Option<Box<dyn Timer>>`; timer.rs:95 `set_callback(Box<dyn FnMut()>)`, timer.rs:105 `start_repeating(milliseconds)`.
- crypto_utils.rs:302 `tr_rand_obj<T>()`.
- utils_ev.rs:44 `evbase_unique_ptr` (`new` at :49, `get` at :52, Drop at :71).
- shim/time.rs:217 `time_now() -> i64`; shim/slice.rs:20 `slice_from_raw_parts`.
- tr_macros.rs:101 `tr_announce_key_t = u32`; tr_macros.rs:108 `tr_peer_id_t = [u8; 20]`; tr_macros.rs:111 `tr_sha1_digest_t = [u8; 20]`.

## Rulebook problems

rulebook: none.
