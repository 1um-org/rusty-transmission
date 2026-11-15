# TT5e-4 notes (Phase 2 Wave 5, sub-wave 5e, role TT)

Files:
- `crates/libtransmission/parts/announcer_udp_test.cc.02.rs.part` (upstream `tests/libtransmission/announcer-udp-test.cc` lines 400-842: TEST_F canScrape .. canAnnounceIPv6; 443 `//|` lines, ends with blank line 842 as `//|`). No `//@` line.
- Part .01 (lines 1-399) and part .03 (lines 843-end, TT5e-5) are separate parts.

Verification: part .01 + part .02 + scaffold lines for upstream 843-1253 assembled in scratch; `line-check --upstream upstream` prints OK (1 section, 1253 lines). No cargo run. No lib.rs, tests/mod.rs or module edits.

## Counts vs upstream (lines 400-842)

| | upstream | Rust part |
|---|---|---|
| TEST_F | 8 | 8 |
| EXPECT/ASSERT (active) | 16 | 16 |

TEST_F names: canScrape, canDestructCleanlyEvenWhenBusy, canMultiScrape, canHandleScrapeError, canHandleConnectError, handleMessageReturnsFalseOnInvalidMessage, canAnnounceIPv4, canAnnounceIPv6.

Gaps (`[gap:`): 0. DEV ids: none. UB ids: none.

## Deviations (`[deviation: test]`, test-only)

1. Eight response callbacks (`scrape`/`announce` `on_response`): upstream captures `&response` (std::optional) by reference in a lambda. Rust `tr_scrape_response_func` / `tr_announce_response_func` are `Option<Box<dyn FnMut(&T)>>` ('static), so the capture is `Rc<RefCell<Option<T>>>` with a cloned Rc moved into the closure. `response.reset()` becomes `*response.borrow_mut() = None`; `has_value()` becomes `is_some()`.

Other non-rule forms (test-only, no tag):
- `MockMediator{}` -> `AnnouncerUdpTest__MockMediator::new()`; `tr_announcer_udp::create(mediator)` -> `<dyn tr_announcer_udp>::create(&mut mediator)`, which returns `Option<Box<dyn tr_announcer_udp>>`. The variable is `announcer_opt` and `announcer` is `announcer_opt.as_deref_mut().unwrap()`, because `createUpkeepTimer` takes `*mut Option<Box<dyn tr_announcer_udp>>` (part .01).
- `sockaddr_storage{}` -> zeroed `libc::sockaddr_storage` (unsafe, SAFETY comment); `socklen_t{}` -> `0`.
- `waitForAnnouncerToSendMessage(mediator)` (default args) -> explicit `std::ptr::null_mut()` for both pointers.
- `std::tie(a, b) = ...` -> Rust destructuring assignment `(a, b) = ...`.
- `buf.to_buf(std::data(arr), n)` / `EXPECT_TRUE(announcer->handle_message(std::data(buf), std::size(buf), ...))` -> bytes copied via `to_buf` into `[u8; 256]`, then `handle_message(arr.as_ptr(), size, ...)`. Equivalent: the buffer is not reused afterwards.
- `static auto constexpr Interval/Leechers/Seeders` -> local `const` items.
- `"..."sv` -> `sv!("...")`; `"..."s` -> `b"...".to_vec()`; `std::nullopt` -> `None`; `value_or(-1)` -> `unwrap_or(-1) as u32`.
- `transaction_id + 1` -> `transaction_id.wrapping_add(1)` (unsigned wrap as C++).
- `for (auto const& [addr, port] : addresses)` -> `for addr_port in addresses.iter()`; union reads (`addr4.s_addr`, `addr6.s6_addr`) inside `unsafe`.
- `NOLINTNEXTLINE` comments kept as Rust comments.
- `tr_socket_address{ addr, port }` -> `tr_socket_address::new__2(&addr, port)`; `tr_pex{ addr }` -> `tr_pex::new__2(addr, 0)`.

Overload suffixes used (same as part .01, not in OVERLOADS.tsv): `expectEqual` (scrape response), `expectEqual__2` (scrape request vs info hashes), `expectEqual__3` (announce request vs UDP announce req), `expectEqual__4` (announce response).

## Rust definitions used (file:line)

- announcer.rs:316 `trait tr_announcer_udp` (announce, scrape, upkeep, handle_message, is_idle); announcer.rs:259 `tr_scrape_response_func`; announcer.rs:261 `tr_announce_response_func`; announcer.rs:236 `TR_ANNOUNCE_EVENT_STARTED`.
- announcer_common.rs:159 `tr_announce_request` (`new()`), :298 `tr_announce_response` (`new()`, Clone), :379 `tr_scrape_request` (`new()`), :427 `tr_scrape_response_row` (5 pub fields, literal), :484 `tr_scrape_response` (`new()`, `rows: [_; TrMultiscrapeMax]`).
- net.rs:1110 `tr_socket_address` (Copy); net.rs:872 `new__2(&tr_address, tr_port)`; net.rs:133 `tr_port::from_host`; net.rs:151 `host()`; net.rs:2188 `tr_address::from_string(&[u8])`; net.rs:765 `tr_address__addr` union (`addr4`, `addr6`).
- peer_mgr.rs:1234 `tr_pex`; peer_mgr.rs:1082 `tr_pex::new__2(tr_socket_address, u8)`.
- session.rs:4024 `tr_peerIdInit()`.
- interned_string.rs:56 `tr_interned_string::new__3(&[u8])`.
- tr_buffer.rs:537 `add`, :561-587 `add_uint8..64`, :692 `size`, :271 `to_buf`, :325 `clear`.
- shim/strings.rs:9 `sv!`.
- crypto_utils.rs:302 `tr_rand_obj<T: Copy>()`.

## Rulebook problems

rulebook: none.
