# RF4b-4 applied: D-081 raw-receiver `unique_lock` (VR4b-2 RS-1)

| item | result |
|---|---|
| `stubs/session.rs` | `unique_lock` is now `pub unsafe fn unique_lock(this: *const tr_session) -> RecursiveRawGuard`; mutex pointer is `addr_of!((*this).session_mutex_)` from the caller's raw pointer. SAFETY notes on the fn and the inner unsafe block. DEV session.004 kept, CORRECTION appended (W5 keeps this signature). |
| call sites (5) | `webseed.rs` `use_fetched_blocks` (DEV webseed.009) and `on_data_received` (webseed.010); `peer_io.rs` `create` (peer_io.118), `Drop for tr_peerIo` (peer_io.119), `can_read_wrapper` (peer_io.120). Each is `tr_session::unique_lock(<raw session ptr>)` with a `// [deviation: id]` tag and a rewritten SAFETY note (provenance from the raw pointer, so later `&mut tr_session` calls from it do not pop the guard pointer; no more "borrows nothing so any `&mut` is fine" overclaim). |
| other callers | grep across crates/: no other `tr_session::unique_lock` callers. `log.rs` uses its own `RecursiveGuard` (RS-3, separate ruling, not touched). |
| carried, not changed | RS-2 (`run_in_session_thread(&mut self)` frame) and R-P1 (peer_io `flush`) to the Phase 4 Miri list; RS-3 (log.rs) needs a COORD ruling; R-W2/R-W3 low, as in VR4b-2. No further webseed.rs / peer_io.rs defects were listed by VR4b-2 beyond RS-1. |

No `//|` lines edited. DEVIATIONS.md appended (5 DEV, 1 CORRECTION), committed whole.

Evidence: `scripts/ci.sh` CI PASSED (`ci-logs/ci-run-p2w4-RF4b-4.log`, unsafe 1671 / SAFETY 1656); `cargo test --workspace -- --test-threads=1`: 470 passed, 0 failed, 9 ignored (`ci-logs/cargo-test-p2w4-RF4b-4.log`); pass-compare 293 expected, 293 passed, 0 failed, 0 missing, 7 extra (`ci-logs/pass-compare-p2w4-RF4b-4.log`). Miri not run (not installed).
