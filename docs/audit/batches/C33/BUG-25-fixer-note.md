# C33 BUG-25 fixer note (UB-announcer_udp-001, UDP tracker dual-stack)

## Changes
- `announcer_udp.rs`: new `tau_tracker::fail_family` and `fail_matching` (Rust-only, `[gap:]` comment). `on_connection_response`'s `TAU_ACTION_ERROR` branch calls `fail_family(this, ip_protocol, true, false, &errmsg)` instead of `fail_all`. It fails the scrape and announce requests whose `request_ip_protocol()` equals the failed family, plus requests of no valid family (UNSPEC) when no other family is connected (`is_connected`) or connecting (`connecting_at != 0`); all other requests stay queued (the failed ones are removed, order kept). The connect-timeout path (`timeout_requests`) reaches it through `on_connection_response`. `fail_all` stays (mirrors upstream) but has no caller.
- Behaviour change (deliberate, the recorded bug fix): an IPv6 connect error no longer fails the queued IPv4 announce/scrape (and the reverse).

## Tests
`announcer_udp::bug25_tests::bug25_connect_error_fails_only_the_requests_of_that_family` and `bug25_unspec_request_fails_only_when_no_other_family_is_up` (dual-stack `tau_tracker` driven through `on_connection_response`, in-module). Before (`ci-logs/gr-C33-BUG-25-before.log`, ERROR path calling `fail_all`): both FAILED (left 1 right 2; left 0 right 1). After (`gr-C33-BUG-25-after.log`): both pass; modules announce_list 34, announcer_udp 17 (includes the existing `AnnouncerUdpTest_announceDualStack*`), announcer 32: all ok. Not run here (forbidden by the toolkit): `tools/swarm/ut_udp.sh slow-announce:35`, GS.
fmt --check, clippy -p libtransmission --all-targets -D warnings, line-check announcer_udp.rs, devcheck (findings 0): clean.

## Unsafe counts (before -> after, `scripts/count-unsafe.sh`)
announcer_udp.rs 124 -> 136 (+12), TOTAL 3645 -> 3657 (base before this track 3578). Justification: the two new fns follow `fail_all`'s raw-receiver pattern (callbacks can re-enter the tracker, so no `&mut` is held across them); each `unsafe` has a SAFETY line; no new kind of operation. The dead `fail_all` (-0) can be dropped in a later cleanup.

## Suggested rows
- DEV announcer_udp.NNN (free id: check `git grep announcer_udp\\. port DEVIATIONS.md`): on a connect ERROR only the failed family's requests (plus UNSPEC when no other family is up) fail, upstream `fail_all` fails both. Anchor: add `// [deviation: announcer_udp.NNN]` above the `fail_family` call in `on_connection_response` (no anchor placed here).
- UPSTREAM_BUGS: UB-announcer_udp-001 "Fixed in audit" (`announcer_udp.rs` `on_connection_response`). LEDGER note: fixed, test names above.
