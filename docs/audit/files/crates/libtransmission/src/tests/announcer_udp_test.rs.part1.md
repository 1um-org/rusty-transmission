# crates/libtransmission/src/tests/announcer_udp_test.rs lines 1-1186
lines: 1186 | unsafe: 13

## BUG?
- crates/libtransmission/src/tests/announcer_udp_test.rs:535 — `buf.to_buf(arr.as_mut_ptr(), response_size)` writes `response_size` bytes into a fixed `[u8; 256]` with no bounds check, so an `errmsg` longer than about 240 bytes overflows the array (latent; current callers pass short literals).
- crates/libtransmission/src/tests/announcer_udp_test.rs:284 — `memcpy(&ss_, sa, salen)` copies `salen` bytes into a `sockaddr_storage` without checking `salen <= size_of::<sockaddr_storage>()` (latent overflow if a longer address is ever passed).
- crates/libtransmission/src/tests/announcer_udp_test.rs:761 — the timer callback dereferences the raw `*mut Option<Box<dyn tr_announcer_udp>>` while the test body still holds a live `&mut dyn tr_announcer_udp` from the same `announcer_opt` (set up at 820, 913, 944, 1070, 1152); the aliasing is only sound by convention and relies on the timer being dropped first.
- crates/libtransmission/src/tests/announcer_udp_test.rs:893-901 — the response of the second (cached-connection) scrape is never asserted, so that path only checks the outgoing request, not the processed result (the C++ original at the same spot is also silent).

## UNSAFE
- crates/libtransmission/src/tests/announcer_udp_test.rs:139 — FFI-required — `tr_socket_address::from_sockaddr(sa)` dereferences the raw sockaddr that the Mediator contract hands over.
- crates/libtransmission/src/tests/announcer_udp_test.rs:142 — removable-with-refactor (Mediator::sendto takes `&[u8]` instead of `(*const c_void, usize)`) — the raw-slice construction exists only because the trait mirrors the C++ signature.
- crates/libtransmission/src/tests/announcer_udp_test.rs:278,282,833,973,1081,1165 — FFI-required — zero-initialising a C `sockaddr_storage`, a libc type with no safe constructor.
- crates/libtransmission/src/tests/announcer_udp_test.rs:284,497 — FFI-required — `memcpy` to/from a C-layout `sockaddr_storage` passed as a raw pointer.
- crates/libtransmission/src/tests/announcer_udp_test.rs:303 — FFI-required — `event_base_new()` libevent call.
- crates/libtransmission/src/tests/announcer_udp_test.rs:501 — removable-with-refactor (return the sockaddr length from `waitForAnnouncerToSendMessage` instead of writing through `*mut socklen_t`) — the out-param exists only to match the C++ signature.
- crates/libtransmission/src/tests/announcer_udp_test.rs:761 — removable-with-refactor (hold the announcer in a shared `Rc<RefCell<Option<Box<dyn tr_announcer_udp>>>>` instead of a raw pointer) — removes the only raw deref in this range and the aliasing hazard noted above.

## RUSTIFY
- crates/libtransmission/src/tests/announcer_udp_test.rs:337-343 — manual `while` index loop over `rows` with `i += 1`; use `expected.rows[..n].iter().zip(&actual.rows[..n])`.
- crates/libtransmission/src/tests/announcer_udp_test.rs:358-360 — manual index loop comparing `info_hash[i]` to `actual[i]`; use a zip over the two slices.
- crates/libtransmission/src/tests/announcer_udp_test.rs:397-399 — manual index loop copying `rows[i].info_hash`; use `request.info_hash.iter_mut().zip(&response.rows[..n])`.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1005-1013 — `for i in 0..row_count` indexing `rows[i]` three times; iterate `for row in &expected_response.rows[..expected_response.row_count]`.
- crates/libtransmission/src/tests/announcer_udp_test.rs:490-505 — out-params `*mut sockaddr` / `*mut socklen_t` with null checks at 495 and 499; return the message plus sockaddr info (e.g. `(Vec<u8>, Option<(sockaddr_storage, socklen_t)>)`) instead.
- crates/libtransmission/src/tests/announcer_udp_test.rs:462,535,570,727-728,877,1019 — raw `as_mut_ptr() as *mut c_void` passed to `MessageBuffer::to_buf`; a typed `&mut [u8]` read API on `MessageBuffer` would remove these casts.
- crates/libtransmission/src/tests/announcer_udp_test.rs:758-759,763 — `timer.as_mut().unwrap()` right after `create()`; bind the result once with `.expect(...)` or a `let mut timer = ...` without the Option round-trip.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/announcer_udp_test.rs:328,355,371,392,420,453,489,526,560,645,678,720,754,770,774,778,782,786,791 — 19 separate `impl AnnouncerUdpTest` blocks, one per helper or constant; merge into one block (or module-level consts).
- crates/libtransmission/src/tests/announcer_udp_test.rs:833-837,973-977,1081-1085,1165-1169 — the same four-line `from` / `from_ptr` / `fromlen` setup repeated in four tests; extract a helper.
- crates/libtransmission/src/tests/announcer_udp_test.rs:819-821,912-914,943-945,1069-1071,1151-1153 — the same `createUpkeepTimer` plus `announcer_opt.as_deref_mut().unwrap()` preamble repeated in five tests; extract a helper.
- crates/libtransmission/src/tests/announcer_udp_test.rs:827,829,893,920,922,967,969,1075,1077,1157,1161 — the `Rc<RefCell<None>>` cell and the `Some(Box::new({ let response = Rc::clone(...); move |resp| ... }))` callback are copied verbatim; a single `capture_scrape()` helper returning both would replace them.
- crates/libtransmission/src/tests/announcer_udp_test.rs:841-857,980-994,1089-1103 — the connect-request / connect-response / scrape-request exchange is repeated in three tests; extract one helper that returns the scrape transaction id and info hashes.
- crates/libtransmission/src/tests/announcer_udp_test.rs:866-871,1006-1011 — the same seeders/downloads/leechers `add_uint32(... .unwrap_or(-1) as u32)` triple is written twice; share a helper that serializes one scrape row.
- crates/libtransmission/src/tests/announcer_udp_test.rs:1036-1058,1122-1144 — `expected_response` construction (did_connect, did_timeout, row_count, `info_hash`, four `None` fields, scrape_url, min_request_interval) is duplicated across two tests; only errmsg and the info-hash-present flags differ.
- crates/libtransmission/src/tests/announcer_udp_test.rs:655 — `actual.key as i32 as u32` is an identity round trip; the comparison is correct but the double cast is redundant.
- TEST-ONLY: crates/libtransmission/src/tests/announcer_udp_test.rs:276-279 — `AnnouncerUdpTest__MockMediator__Sent::new()` has no caller anywhere in the file (only `new__2` at 143 is used); unused, not removed now.
- TEST-ONLY: crates/libtransmission/src/tests/announcer_udp_test.rs:270-287,296-308 — `MockMediator` and its `Sent` record exist only to drive `tr_announcer_udp` in tests.
- TEST-ONLY: crates/libtransmission/src/tests/announcer_udp_test.rs:136-158,209-246 — Mediator mock methods (`sendto`, `announce_ip`, `dns_lookup`) used only by the test mediator.
- TEST-ONLY: crates/libtransmission/src/tests/announcer_udp_test.rs:328-344,355-361,645-658,678-694 — `expectEqual` helper overloads, test-only assertions.
- TEST-ONLY: crates/libtransmission/src/tests/announcer_udp_test.rs:371-378,392-401,420-435,453-466,489-505,526-538,560-574 — request/response builders and parsers for the mock UDP tracker (`parseConnectionRequest`, `buildScrapeRequestFromResponse`, `buildSimpleScrapeRequestAndResponse`, `parseScrapeRequest`, `waitForAnnouncerToSendMessage`, `sendError`, `sendConnectionResponse`).
- TEST-ONLY: crates/libtransmission/src/tests/announcer_udp_test.rs:607-629,720-742,754-765 — `UdpAnnounceReq`, `parseAnnounceRequest` (used only from later tests in the file) and `createUpkeepTimer`.
- TEST-ONLY: crates/libtransmission/src/tests/announcer_udp_test.rs:770-791 — BEP 15 protocol and action constants and `DefaultScrapeUrl`, used only by this test module.

## COMPLEXITY
- `dns_lookup` at crates/libtransmission/src/tests/announcer_udp_test.rs:209 — about 9 branches (3-arm match, four if / if-let checks, two `is_localhost` paths), nesting depth 3.
- `waitForAnnouncerToSendMessage` at crates/libtransmission/src/tests/announcer_udp_test.rs:490 — 3 branches (`from` null check, `fromlen` null check, `unwrap` on `front_mut`), low.
- `canScrape` at crates/libtransmission/src/tests/announcer_udp_test.rs:814 — about 90 lines of straight-line test body with no branches; length only, no cyclomatic concern.

## REWRITE?
no — the file is a line-by-line mirror of the upstream gtest file; the useful cleanups are helper extraction and iterator loops, not a rewrite.
