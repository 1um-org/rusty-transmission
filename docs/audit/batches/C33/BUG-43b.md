# C33 BUG-43b: tau_tracker::sendto takes a slice (records)

Commit "BUG-43b: tau_tracker::sendto takes a slice" (85ceecae) holds the fix, test and logs; this unit doc and the records are in the records commit.

## What changed
- `announcer_udp.rs` `tau_tracker::sendto(&mut self, ip_protocol, buf: &[u8])` (was `buf: *const u8, buflen: usize`). Callers `upkeep` (connect request) and `maybe_send_request` pass `buf.as_slice()`. The `(ptr, len)` pair is formed once, at the mediator call.
- Behaviour unchanged, so no DEV row and no anchor.

## Rows added
- None in DEVIATIONS.md or UPSTREAM_BUGS.md.
- LEDGER.csv: note appended to the `announcer-udp.cc` row (DHT-UDP-B4 closed; mediator trait `sendto` DEFERRED).
- DECISIONS D-3920.

## Tests
- `announcer_udp::bug43b_tests::bug43b_tracker_sendto_takes_a_slice` (recording mediator; a 4-byte and an empty datagram reach the mediator).
- Before: `ci-logs/gr-C33-BUG-43b-before.log` (does not compile: E0061, the signature). After: `ci-logs/gr-C33-BUG-43b-after.log` (pass; announce_list 34, announcer_udp 15, announcer 30, all ok).
- fmt --check, clippy `-p libtransmission --all-targets -D warnings`, line-check of `announcer_udp.rs`, devcheck: clean (as reported by the fixer).

## Unsafe counts (`scripts/count-unsafe.sh`)
announcer_udp.rs 123 -> 124 (+1, the test mock's `slice::from_raw_parts` in the new test module; production 0). TOTAL 3644 -> 3645.

## DEFERRED
- `tr_announcer_udp__Mediator::sendto(&mut self, buf: *const c_void, buflen, addr, addrlen)` trait signature (`announcer.rs`) unchanged: its mock is `tests/announcer_udp_test.rs:136` (track B, forbidden); `tr_session__AnnouncerUdpMediator::sendto` (`session.rs:289`) follows it.
