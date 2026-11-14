# RF4b-3 applied: D-080 session guard (VR4b W-1, R-P2) and R-P3

| item | result |
|---|---|
| shim | `shim::RecursiveRawGuard` added in `shim/conc.rs` (raw `*const RecursiveMutex`, `unsafe fn new` locks; `owns_lock`/`unlock`/`relock`/`Drop` as `RecursiveGuard`), re-exported from `shim/mod.rs` |
| `stubs/session.rs` | `tr_session` gains `session_mutex_: RecursiveMutex`; `unique_lock(&self) -> RecursiveRawGuard` built from `addr_of!(self.session_mutex_)`, no lifetime tied to `&self` (DEV session.004). W5 keeps this form. |
| W-1 `webseed.rs` | `use_fetched_blocks` and `on_data_received` keep `session_->unique_lock()` unchanged; the guard no longer borrows the session. SAFETY notes corrected (guard raw-backed, no reference to the session outlives the `run_in_session_thread` call). |
| R-P2 `peer_io.rs` | `can_read_wrapper` lock SAFETY note corrected (same guard type, no borrow across `can_read_`). |
| other `unique_lock` callers | `peer_io.rs` `create` (uses `let mut lock`, unchanged API), `Drop for tr_peerIo`: compile unchanged and sound (raw-backed). `log.rs` uses its own `RecursiveGuard`, untouched. |
| R-P3 | `utp_error_code_names` dropped from the bindgen allowlist (`tr-libutp-sys/build.rs`) and declared by hand in `lib.rs` as `[*const c_char; 3]` (libutp's length, utp_api.cpp:51); `tests/link.rs` indexes it directly; the two peer_io.rs SAFETY notes no longer claim out-of-bounds (CORRECTION peer_io.111). |

Not touched: R-P1 (carried to the Phase 4 Miri list). No `//|` lines edited. UPSTREAM_BUGS.md unchanged; DEVIATIONS.md appended (DEV session.004, CORRECTION peer_io.111), committed whole.

Evidence: `scripts/ci.sh` CI PASSED (`ci-logs/ci-run-p2w4-RF4b-3.log`; unsafe 1670 / SAFETY 1655, MISSING 0); `cargo test -p libtransmission`: 421 passed, 0 failed, 9 ignored (`ci-logs/cargo-test-p2w4-RF4b-3.log`); pass-compare 293 expected, 293 passed, 0 failed, 0 missing, 7 extra (`ci-logs/pass-compare-p2w4-RF4b-3.log`).
