# A47 UNS-05 fixer note (branch A47-UNS04, second commit): peer_io.rs and tests/peer_msgs_test.rs

## Migrated (all AssertSend sites in both files; none left)
- peer_io.rs tests (`p6_utp_drained_tests`): the session pointer is a `SessionPtr`; closures take no args and capture `SessionPtr` + the `Sender`; the payload that held raw `*mut UTPSocket` now crosses as plain `usize` addresses (only compared, never dereferenced off the session thread) so the channel carries ordinary `Send` data; the second test's `(bool, usize)` payload needed no wrapper.
- tests/peer_msgs_test.rs (`ltep_handshake_v_via_socketpair`, `bug04_feed`): the creation closure runs under `run_for_torrent(session, tor_id, ..)` (torrent re-resolved by id on the session thread; `SessionPtr` for the session). The `SharedPtr<dyn tr_peerMsgs__virtual>` payload, which is not `Send`-safe (libevent objects, session-thread-only), is no longer sent to the test thread at all: it is parked in a session-thread `thread_local` map (`HELD_MSGS`, keyed by fd / test id) and taken out and dropped by the later session-thread closure; the test thread only receives `()` and plain data.

## Kept (genuinely not Send-safe)
- None left in these two files. The `SharedPtr<dyn ...>` payloads stay session-thread-only by construction (thread-local), not by an assertion.

## Unsafe count (count-unsafe.sh): total 3250 -> 3245; peer_io.rs 54 -> 52; tests/peer_msgs_test.rs 15 -> 12; no other module changed.
## Tests (ci-logs/unit-A47-UNS05-tests.log): workspace all-targets build, clippy -D warnings, fmt --check clean; `cargo test -p libtransmission --lib -- --test-threads=1 peer_mgr peer_io peer_msgs handshake ip_cache announcer_udp tr_peer_info shim::ptr`: 106 passed, 0 failed.
