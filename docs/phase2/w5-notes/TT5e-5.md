# TT5e-5 notes (Phase 2 Wave 5, sub-wave 5e, role TT)

File: `crates/libtransmission/parts/announcer_udp_test.cc.03.rs.part` (upstream `tests/libtransmission/announcer-udp-test.cc` lines 843-1253, no `//@` line). 411 `//|` lines, last one is upstream 1253 (`}`), followed by the Rust `});`.

Verification: assembled as scaffold lines 1-843 (upstream 1-842) + this part; `line-check --upstream upstream` prints OK (1 section, 1253 lines). No cargo run. No lib.rs, tests/mod.rs or other module edits.

## Counts vs upstream (lines 843-1253)

| | upstream | Rust part |
|---|---|---|
| TEST_F | 4 (canAnnounceDualStack, announceDualStackOnlyIPv4Successful, announceDualStackOnlyIPv6Successful, announceDualStackNoneSuccessful) | 4 |
| EXPECT_* (active) | 9 | 9 |
| ASSERT_* (active) | 1 | 1 |

Gaps (`[gap:`): 0. DEV ids: none. UB ids: none. `[deviation: test]` tags: none in this range.

## Translation choices (test-only, not rule forms that need a tag)

- The captured `std::optional<tr_announce_response> response` is `Rc<RefCell<Option<tr_announce_response>>>`; the announce callback (`tr_announce_response_func` = `Option<Box<dyn FnMut(&tr_announce_response)>>`, announcer.rs:261) gets a clone of the Rc, because a boxed `'static` closure cannot borrow a local.
- `std::array<tr_announce_response, NUM_TR_AF_INET_TYPES>` is a `Vec` built from `(0..NUM_TR_AF_INET_TYPES.0)`; `std::array<tau_connection_t, ...>` is `vec![0; ...]`; indices use `tr_address_type.0 as usize`.
- Address bytes for `buf.add` are taken from `addr.addr.addr4.s_addr` / `addr.addr.addr6.s6_addr` (union reads in `unsafe`) as a byte array and passed to `BufferWriter::add(ptr, len)` (tr_buffer.rs:537).
- `from_ptr->sa_family` is read through a raw pointer and cast `as i32` for `tr_af_to_ip_protocol(af: i32)` (net.rs:1523).
- `response.has_value()` is `response.borrow().is_some()`; `*response` is `response.borrow().clone().unwrap()`.
- `std::data(buf)` / `std::size(buf)` are `MessageBuffer::data()` (tr_buffer.rs:702) / `size()` (tr_buffer.rs:692).
- `expected_response.leechers/seeders` are `Option<i64>` (announcer_common.rs:298 ff.), so `value_or(-1)` is `unwrap_or(-1) as u32` for `add_uint32`.
- `tr_pex{ addr }` is `tr_pex::new__2(addr.clone(), 0)` (peer_mgr.rs:1082).
- `"Failed"s` / `"fnord"s` are `b"...".to_vec()`; `"..."sv` is `sv!("...")`; `tr_interned_string` built with `new__3(sv)` (interned_string.rs:56).

## Helper names used (from TT5e-3 notes, part .01)

`AnnouncerUdpTest__MockMediator::new()`, `<dyn tr_announcer_udp>::create(&mut mediator)`, `AnnouncerUdpTest::createUpkeepTimer(&mut mediator, &mut announcer)`, `AnnouncerUdpTest::waitForAnnouncerToSendMessage(&mut mediator, from_ptr, &mut fromlen)`, `AnnouncerUdpTest::parseConnectionRequest(&Vec<u8>)`, `AnnouncerUdpTest::sendConnectionResponse(&mut dyn tr_announcer_udp, ...)`, `AnnouncerUdpTest::parseAnnounceRequest(&Vec<u8>, connection_id)`, `AnnouncerUdpTest::sendError(&mut dyn tr_announcer_udp, ...)`, `AnnouncerUdpTest::expectEqual__3(&tr_announce_request, &UdpAnnounceReq)`, `AnnouncerUdpTest::expectEqual__4(&tr_announce_response, &tr_announce_response)`, constants `AnnouncerUdpTest::AnnounceAction`.

Overload suffixes `expectEqual__3` / `__4` are the ones chosen in part .01 (TT5e-3 notes); OVERLOADS.tsv has no entry for them.

## Rulebook problems

rulebook: none.
