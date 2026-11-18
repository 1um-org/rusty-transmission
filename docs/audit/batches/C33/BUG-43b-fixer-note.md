# C33 BUG-43b fixer note (open part: `tau_tracker::sendto`)

## Changes
- `announcer_udp.rs` `tau_tracker::sendto(&mut self, ip_protocol, buf: &[u8])` (was `buf: *const u8, buflen: usize`). The two callers (`upkeep` connect request, `maybe_send_request`) pass `buf.as_slice()`; the `buf.as_slice().as_ptr()` / `.len()` re-splitting is gone. The `(ptr, len)` pair is now formed once, at the mediator call (`buf.as_ptr()`, `buf.len()`).
- Behaviour unchanged.

## Test
`announcer_udp::bug43b_tests::bug43b_tracker_sendto_takes_a_slice` (tracker with a recording mediator; a 4-byte and an empty datagram reach the mediator). Before (`ci-logs/gr-C33-BUG-43b-before.log`): does not compile before (E0061, sendto takes 3 arguments): the defect is the signature. After (`gr-C33-BUG-43b-after.log`): passes; modules announce_list 34, announcer_udp 15, announcer 30, all ok.
fmt --check, clippy -p libtransmission --all-targets -D warnings, line-check announcer_udp.rs, devcheck (findings 0): clean.

## DEFERRED
- `tr_announcer_udp__Mediator::sendto(&mut self, buf: *const c_void, buflen, addr, addrlen)` trait signature (announcer.rs) unchanged: its mock impl is `tests/announcer_udp_test.rs:136` (forbidden, track B); `tr_session__AnnouncerUdpMediator::sendto` (session.rs:289) follows it.

## Unsafe counts (before -> after, `scripts/count-unsafe.sh`)
announcer_udp.rs 123 -> 124 (+1: the test mock's `slice::from_raw_parts` in the new test module; production 0 change). TOTAL 3644 -> 3645 (BUG-24 commit -> now; base 3578).

## Suggested rows
None (no behaviour change). LEDGER: DHT-UDP-B4 `tau_tracker::sendto` closed; mediator trait `sendto` still open (DEFERRED).
