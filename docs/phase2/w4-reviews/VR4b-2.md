# VR4b-2: verification of RF4b-3 (D-080 session guard, VR4b W-1 / R-P2 / R-P3) and final sub-wave 4b evidence (P2W4)

Verifier VR4b-2 (role R, read-only except this report and the logs). Subject: HEAD 8e7c560 (RF4b-3) on top of 8370d9d (D-080 ruling). Reviewed against DECISIONS.md D-080 (and D-070..D-072, D-075(e)), `docs/phase2/w4-reviews/VR4b.md` (W-1, R-P2, R-P3), `RF4b-3-applied.md`, `git show 8e7c560`. No source file edited. Miri is not installed on the host, so the Stacked Borrows points below are analysis, not a Miri run.

## Verdicts

| File | Verdict | Reason / residuals |
|---|---|---|
| `crates/libtransmission/src/shim/conc.rs` | **sign-off** (guard logic) | `RecursiveRawGuard` (conc.rs:296-335): `new` acquires once and sets `held`; `unlock` releases only if `held`; `relock` acquires only if not `held`; `Drop` calls `unlock`. Exactly one acquire and at most one release per held state. Holds no reference to the session (raw `*const RecursiveMutex`). Its soundness depends on the pointer it is built from; see RS-1 (stubs/session.rs). |
| `crates/libtransmission/src/stubs/session.rs` | **reject** | `unique_lock(&self)` (line 79-81) is a safe `pub fn` returning a lifetime-less guard, and its pointer is derived from the `&self` reference, not from the session's raw pointer. Required fix below (RS-1). |
| `crates/libtransmission/src/webseed.rs` | **reject** (conditional on RS-1) | The two guards (lines 937, 1059) and their SAFETY notes are correct at the type level. Under Stacked Borrows the guard is invalidated by the `&mut tr_session` call made while it lives (`(*session).run_in_session_thread`, line ~985, inside `use_fetched_blocks`). Fix: raw-receiver form of `unique_lock` at the call sites (RS-1). |
| `crates/libtransmission/src/peer_io.rs` | **reject** (conditional on RS-1) | Three guard sites: `create` (948), `Drop for tr_peerIo` (1116), `can_read_wrapper` (1443). `create` runs `tr_peerIo::new` while `lock` is live, and `new` calls `(*session).timerMaker()` (`&mut self`, line 914). Same class as RS-1. R-P2 is closed at the type level. R-P1 carried (below). |
| `crates/tr-libutp-sys` (`build.rs`, `src/lib.rs`, `tests/link.rs`) | **sign-off** | Bindings only (`build.rs` allowlist line removed; `lib.rs` hand declaration). Matches C: `extern const char *utp_error_code_names[]` (utp.h:65, inside the `extern "C"` block 27-179) defined as three entries (utp_api.cpp:51-55); enum `UTP_ECONNREFUSED=0, UTP_ECONNRESET, UTP_ETIMEDOUT` (utp.h:60-62). `[*const c_char; 3]` is the right element type (`const char *`). Link test `error_code_names ... ok` (cargo-test log line 635). No duplicate definition, since bindgen no longer allowlists the name. |

Overall: **4b is not closed**. W-1 is closed at the type level only. The guard must take the raw session pointer for it to hold under Stacked Borrows (RS-1), and RF4b-4 must apply that fix to `stubs/session.rs`, `webseed.rs` and `peer_io.rs` before sub-wave 4b closes.

## Part 1: findings

### RS-1 (blocker, stubs/session.rs:79-81, with call sites in webseed.rs:937, 1059 and peer_io.rs:948, 1116, 1443). Severity: wrong-behaviour (Stacked Borrows), API soundness

1. **Pointer provenance.** `unique_lock(&self)` builds the guard from `addr_of!(self.session_mutex_)`. That pointer is a child of the `&self` reborrow (tag of `&*session_` made at the call site), not of the session's raw pointer `session_`. Each call site then runs a `&mut tr_session` from `session_` while the guard lives: `(*session).run_in_session_thread(..)` in `use_fetched_blocks` (webseed.rs:995) and `(*session).timerMaker()` in `tr_peerIo::new` (peer_io.rs:914, called at 953 from `create` after the lock at 948). Under Stacked Borrows a `&mut` retag from `session_` is a write access that pops the items above `session_`'s tag, including the guard's pointer. The guard's `Drop` (`release`) then uses a popped tag. This is the W-1 class again, now at the raw-pointer level. D-080 asked for "a raw pointer to the session mutex", and the implementation derives it from a reference.
2. **Safe-API hole.** `unique_lock` is a safe `pub fn` returning a guard with no lifetime. Safe code can do `let g = s.unique_lock(); drop(s); drop(g);` and reach a dangling `release`. No safe caller in the tree does this today (all callers are inside `unsafe` blocks on raw pointers), but the signature is unsound as an API.
3. **Required fix (RF4b-4):** `pub unsafe fn unique_lock(this: *const tr_session) -> RecursiveRawGuard { RecursiveRawGuard::new(std::ptr::addr_of!((*this).session_mutex_)) }` (SAFETY: `this` is the live session; the guard must not outlive it, as upstream). Call sites become `unsafe { tr_session::unique_lock(session) }` (the same unsafe blocks already exist; five sites). `addr_of!` through a raw pointer keeps the session pointer's own tag, so a sibling `&mut` from `session_` does not pop it. Keep D-080's no-lifetime form for W5 (W5 requirement unchanged). Update DEV session.004 and the three SAFETY notes at webseed.rs:936, 1058 and peer_io.rs:1442 to match.

### Other findings (non-blocking unless noted)

| ID | Where | Severity | Finding |
|---|---|---|---|
| RS-2 | webseed.rs:981-1003 | medium, Miri list | `run_in_session_thread(&mut self)` holds a `&mut tr_session` receiver for the call; the closure reaches the session through the raw `session` pointer. Same protector class as R-P1 and D-077. The note at 993 ("no reference to the session outlives the call") is literally true. Note that the closure can run after the call returns (W5 decides). Carry to Phase 4 Miri list; W5 `run_in_session_thread` should take the raw form too. |
| RS-3 | log.rs:365, 406, 441-476 (`tr_logAddMessage`), 555, 716 (`tr_logGetQueue` etc.) | medium, pre-existing, not D-080 | Own `RecursiveGuard` from `log_state.get()` (`unsafe fn get(&self) -> &mut T`), then further `log_state.get()` `&mut` accesses while the guard lives. Same Stacked Borrows class as RS-1. Not touched by RF4b-3 (log's guard is not the session's). Brief asked that every other `unique_lock` caller be checked: this one is not sound under Stacked Borrows. COORD ruling needed (separate fix, outside 4b). |
| R-P1 | peer_io.rs `flush`, `flush_outgoing_protocol_msgs` | medium, Miri list | Carried from VR4b. Unchanged by RF4b-3. |
| R-P2 | peer_io.rs:1443 | closed (type level) | Lock no longer borrows the session. Its SB status follows RS-1. |
| R-P3 | tr-libutp-sys | closed | Sized binding (see verdict table). The SAFETY notes at peer_io.rs:2037 and 2081 are accurate (errcode is a libutp enum value 0..2). |
| R-W2, R-W3 | webseed.rs | low, carried | Unchanged. |
| — | conc.rs:296-335 | cosmetic | `RecursiveRawGuard` is not `Send`; matches `RecursiveGuard`. No action. |
| — | DEVIATIONS.md session.004 | cosmetic | Says "W5 keeps this form"; to be updated with RS-1. |

### Check list (brief items)

- Guard locks/unlocks exactly once: **yes** (conc.rs:306-334).
- No borrow of the session: **yes at the type level** (no lifetime; raw `*const RecursiveMutex`); **not** yet for SB provenance (RS-1).
- `stubs/session.rs` `unique_lock` uses the raw-backed guard: **yes**; signature change is the RS-1 fix.
- webseed.rs / peer_io.rs no longer hold a borrow across `&mut` session calls at the type level: **yes** (peer_io.rs:1029-1092 index loop from RF4b-1 is still correct); SB status: RS-1.
- SAFETY notes accurate: the wording "borrows nothing, so `&mut` calls may run while it lives" is accurate at the type level and overclaims under SB (RS-1). The notes at webseed.rs:993 (session call, which should be read with RS-2) and peer_io.rs:2037/2081 are accurate.
- Other `unique_lock` callers: `session_thread.rs`, `web.rs`, `verify.rs`, `test_fixtures.rs`, `transmission.rs` hits are `//|` comment lines only (no Rust call). `log.rs`: RS-3.
- tr-libutp-sys binding: correct against the C declaration (see table).

## Part 2: final sub-wave 4b evidence

All commands run in the foreground under the cargo lock (D-064; `mkdir` lock in the scratchpad, released after each command). Logs committed.

| Item | Result | Log |
|---|---|---|
| `scripts/ci.sh` | **CI PASSED** (rc 0; `TOTAL unsafe=1670 SAFETY=1655`) | `ci-logs/ci-run-p2w4-4b-final.log` |
| `cargo test --workspace -- --test-threads=1` (sum of 47 `test result` lines) | **470 passed, 0 failed, 9 ignored** (identical to 4a end and 4b) | `ci-logs/cargo-test-p2w4-4b-final.log` |
| `tools/pass-compare` (33 files, same list as `pass-compare-p2w4-4b.log`) | **293 expected, 293 passed, 0 failed, 0 missing, 7 extra** (timer-test 4, watchdir-test 2, ip-cache-test 1) | `ci-logs/pass-compare-p2w4-4b-final.log` |
| `scripts/count-unsafe.sh` | **unsafe 1670, SAFETY 1655, MISSING 0**, rc 0 (4b before RF4b-3: 1669/1654). peer_io.rs 54/54, webseed.rs 93/91, stubs/session.rs 1/1. The script excludes `shim/**`, so conc.rs is not counted | `ci-logs/count-unsafe-p2w4-4b-final.txt` |
| `scripts/count-stubs.sh` | **6 stub files, 266 forward-stub items** (4b before RF4b-3: 267; RF4b-3 removed the `unique_lock` stub item, session.rs 142 to 141) | `ci-logs/count-stubs-p2w4-4b-final.txt` |
| DEV ids | 531 `DEV ` lines = 530 entries + 1 format line in the header; 530 distinct entry ids, no duplicates | scratch check |
| UB ids (UPSTREAM_BUGS.md) | 56 `## UB-` headings, 56 distinct | scratch check |
| `unimplemented!` / `todo!` outside `src/stubs/` | none | - |
| `git status --short` | clean except this report and the logs listed here | - |

Note: `cargo test` totals are 470/0/9 while `RF4b-3-applied.md` quoted `libtransmission` alone (421/0/9). Both are consistent.

## Blockers

1. **RS-1** (stubs/session.rs `unique_lock` signature and its five call sites in webseed.rs and peer_io.rs; SAFETY notes; DEV session.004). Needed before sub-wave 4b closes. Route: RF4b-4 (sonnet/low, D-070 class).
2. Carry to COORD: RS-3 (log.rs, pre-existing, separate ruling), RS-2 and R-P1 (Phase 4 Miri list), R-W2, R-W3.
