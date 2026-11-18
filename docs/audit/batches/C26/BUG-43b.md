# BUG-43b (utils_ev part): EvOwned new/reset are unsafe, D-3221

Finding: EvOwned::new and EvOwned::reset took a raw pointer in a safe fn, so safe code could hand libevent a pointer it did not own. Fixer note: docs/audit/batches/C26/BUG-43b-fixer-note.md (commit 57ad1575).

Changed (utils_ev.rs): `unsafe fn new/reset` with # Safety; safe `clear()` added. Callers with a real pointer sit in unsafe blocks under SAFETY lines (peer_io.rs, tr_udp.rs, tr_lpd.rs, session_thread.rs, session.rs, timer_ev.rs, rpc_server.rs, tests/timer_test.rs, tests/announcer_udp_test.rs). Null initialisers use Default or clear().

Rows: DEVIATIONS utils_ev.004; LEDGER utils-ev.cc note; DECISIONS D-3221.

Test: compile_fail doctest utils_ev::evhelpers::EvOwned (line 95), type-level, plus the paired positive doctest. Logs: ci-logs/gr-C26-BUG-43b-before.log (safe fn compiled: FAILED), ci-logs/gr-C26-BUG-43b-after.log (2 passed). Module tests: timer, tr_udp, tr_lpd, lpd, announcer_udp, peer_io pass.

Unsafe (count-unsafe, SAFETY-matched): utils_ev.rs 5 -> 7 (accepted growth, two unsafe fn markers). Other touched modules unchanged.

Deferred: none for the utils_ev part. The sendto raw signature in announcer_udp.rs is the BUG-38 deferred hunk (D-3222).
