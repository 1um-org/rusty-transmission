# UNS-05 leftovers (A35-UNS05): AssertSend sites in port_forwarding_upnp.rs, cache_test.rs, p6_ue_regress.rs

Behaviour unchanged. Pure unsafe removal: no failing-before test exists.

## Changes
- port_forwarding_upnp.rs: the discovery promise/future now carry `shim::SendPtr<UPNPDev>` (was `*mut UPNPDev`), so `Promise` is `Send` and the `AssertSend::new(promise)` at the discover thread spawn is gone (struct field `discover_future`, `deliver_discover_result`, `close_discover`, `finish_discover` adapted with `SendPtr::new` / `.get()`; tests adapted the same way).
- port_forwarding_upnp.rs test `close_with_second_discovery_in_flight_does_not_deadlock`: the Rig (raw miniupnpc pointers, not Send) is built, driven and closed inside the spawned thread instead of moved across with AssertSend; only `Arc<Stub>` crosses by channel. Same steps and assertions, setup runs on the spawned thread.
- tests/cache_test.rs `cacheTrimErrorGoesToOwningTorrent`: `(SessionPtr, SendPtr<tr_torrent>)` replaces `AssertSend::new((session, tor))`.
- tests/p6_ue_regress.rs: `SendPtr<tr_metainfo_builder>` replaces `AssertSend`.

## Tests (docker, filters `upnp port_forwarding cache_test p6_ue_regress`)
Before: 33 passed, 0 failed (ci-logs/gr-A35-UNS-05-before.log). After: 33 passed, 0 failed (ci-logs/gr-A35-UNS-05-after.log).
fmt --check OK, clippy -p libtransmission --all-targets -D warnings OK, devcheck 0 findings (ci-logs/uns05-chk.log, uns05-dev.log).
line-check: not applicable to port_forwarding_upnp.rs (it uses `//@ rewritten-from:`, not `//@ upstream:`; the tool rejects the marker on line 3 independent of this change).

## Unsafe (scripts/count-unsafe.sh)
port_forwarding_upnp.rs 14 -> 12; tests/cache_test.rs 6 -> 5; tests/p6_ue_regress.rs 4 -> 3; TOTAL 3631 -> 3627.

## DEFERRED
tools/difftest/src/bin/difftest_peer/session_modes.rs (held by track B): its AssertSend sites unchanged. peer_io.rs and tests/peer_msgs_test.rs not in this part's scope.
