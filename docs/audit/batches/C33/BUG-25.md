# C33 BUG-25: UDP tracker connect error fails only that family (records)

Commit "BUG-25: UDP tracker connect error fails only that family" (2e8546b5) holds the fix, tests and logs; this unit doc and the records are in the records commit.

## What changed
- `announcer_udp.rs`: new `tau_tracker::fail_family` and `fail_matching` (Rust-only, `[gap:]` comment). `on_connection_response`'s TAU_ACTION_ERROR branch calls `fail_family(this, ip_protocol, true, false, &errmsg)` instead of `fail_all`. It fails the scrape and announce requests whose family equals the failed family, plus UNSPEC requests when no other family is connected or connecting; other requests stay queued in order. The connect-timeout path reaches it through `on_connection_response`. `fail_all` stays (mirrors upstream) with no caller.
- Behaviour change, deliberate: an IPv6 connect error no longer fails queued IPv4 announces or scrapes, and the reverse.

## Rows added
- DEV announcer_udp.601 (anchor `announcer_udp.rs:834`, above the BUG-25 comment in `on_connection_response`).
- UPSTREAM_BUGS.md: "Fixed in audit (BUG-25)" section, UB-announcer_udp-001.
- LEDGER.csv: note appended to the `announcer-udp.cc` row.
- DECISIONS D-3930.

## Tests
- `announcer_udp::bug25_tests::bug25_connect_error_fails_only_the_requests_of_that_family`
- `announcer_udp::bug25_tests::bug25_unspec_request_fails_only_when_no_other_family_is_up`
- Dual-stack `tau_tracker` driven through `on_connection_response`. Existing `AnnouncerUdpTest_announceDualStack*` also pass (announcer_udp 17).
- Before: `ci-logs/gr-C33-BUG-25-before.log` (both FAILED: left 1 right 2; left 0 right 1). After: `ci-logs/gr-C33-BUG-25-after.log` (both pass; announce_list 34, announcer_udp 17, announcer 32, all ok).
- Not run (forbidden by the toolkit): `tools/swarm/ut_udp.sh slow-announce:35`, GS. Owed to the gate run.

## Unsafe counts (`scripts/count-unsafe.sh`)
announcer_udp.rs 124 -> 136 (+12), justified in D-3930. TOTAL 3645 -> 3657.

## DEFERRED
- None.
