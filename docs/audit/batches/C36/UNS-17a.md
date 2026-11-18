# UNS-17a (cell C36): DHT/LPD/UDP local unsafe removal

Base `port` b48a2efc. Fixer commit fa636261 (note: docs/audit/batches/C36/UNS-17a-fixer-note.md).

## Changes
- New `crates/libtransmission/src/sys_net.rs` (+ `pub mod sys_net;` in lib.rs): shared safe socket wrappers, deduplicated from tr_udp.rs and tr_lpd.rs; `CPlain::zeroed()` also for libdht sockaddr and libc addrinfo.
- `tr_dht.rs`: compact node save via `extend_from_slice` (18 unsafe blocks gone); `tr_dht__API::nodes` returns a counts struct (DEV tr_dht.030); `dht_hash` views its output as a slice (DEV tr_dht.031).
- `tr_udp.rs`, `tr_utp.rs`: `CPlain::zeroed()` and `address_of_storage` in place of local unsafe.
- Tests: `dht_test.rs` mock `nodes` returns counts struct (DEV dht_test.014); `lpd_test.rs` one `session_event_base` helper. No test removed or weakened.

## DEV rows
- New: tr_dht.030, tr_dht.031, dht_test.014 (fixer).
- Retargeted: tr_udp.115, tr_lpd.203 now point at sys_net.rs.
- LEDGER: notes on tr-udp.cc and tr-lpd.cc rows record the move. No new row (LEDGER has no convention for Rust-only modules).

## Tests
- `cargo test -p libtransmission --lib -- dht lpd udp utp`: 57 passed, 0 failed, 3 ignored, before and after.
- fmt, clippy -D warnings, line-check and devcheck (0 findings) per fixer note.

## Unsafe counts (scripts/count-unsafe.sh)
- tr_dht 64 -> 45, tr_udp 24 -> 13, tr_lpd 22 -> 14, tr_utp 10 -> 9, dht_test 16 -> 11, lpd_test 11 -> 5, sys_net new 10 (moved, deduplicated). TOTAL 3604 -> 3564.

## Evidence
- ci-logs/gr-C36-UNS-17a-before.log, ci-logs/gr-C36-UNS-17a-after.log
- ci-logs/devcheck-C36-UNS-17a-records.log

## Deferred / not done
- DEFERRED (track A): timer_ev.rs:194, tests/timer_test.rs.
- DEFERRED: `info_hash_str` [u8;40] (tr_lpd.rs:71, tests/lpd_test.rs; struct built in session.rs, forbidden).
- DEFERRED: announcer_udp `sendto` Mediator trait (BUG-43b rest, session.rs); `sys_sendto` keeps raw `to`.
- Not done: single `&mut tr_session` per UDP/uTP callback (unsound while handle_message/utp re-enter; D-106(a)); getaddrinfo walk kept (ToSocketAddrs loses gai error text); Mediator derefs and self-pointer trampolines untouched; `tr_rand_buffer` raw form kept (tr_dht.rs:410); tr_dht.rs FFI `unsafe fn` API methods stay.
