# VR4b-3: verification of RF4b-4 (D-081 raw-receiver `unique_lock`, VR4b-2 RS-1) and final sub-wave 4b evidence (P2W4)

Verifier VR4b-3 (role R, read-only except this report and the logs). Subject: source at cf13df7 (RF4b-4); HEAD at evidence time aa2c542 (COORD wip commit, touches only `handover/phase-2-wave-4-wip.md`, so the source tree is identical to cf13df7). Reviewed against DECISIONS.md D-080, D-081, `docs/phase2/w4-reviews/VR4b-2.md` (RS-1, RS-2, RS-3, R-P1), `RF4b-4-applied.md`, `git show cf13df7`. No source file edited. Miri is not installed on the host, so the Stacked Borrows points below are analysis, not a Miri run.

## Verdicts

| File | Verdict | Reason / residuals |
|---|---|---|
| `crates/libtransmission/src/stubs/session.rs` | **sign-off** | RS-1 closed. `pub unsafe fn unique_lock(this: *const tr_session)` (line 80) derives the mutex pointer by `addr_of!((*this).session_mutex_)` (line 82), so no reference to the session is created on that path. Residuals (non-blocking): DEV session.004 `line` field says 21, the field is now at line 29 and the fn at 80 (informational line numbers, bugs-deviations 3.2); `RecursiveRawGuard::new` makes a transient `&RecursiveMutex` to the mutex field for the duration of `acquire` (not the session; its SAFETY note says so). |
| `crates/libtransmission/src/webseed.rs` | **sign-off** (RS-1 closed at both sites) | Residuals, none blocking: RS-2 (`run_in_session_thread(&mut self)` frame at ~line 985, Phase 4 Miri list; W5 should take the raw form, see below), R-W2 and R-W3 (low, carried). Cosmetic: the SAFETY note at line 1060 (`on_data_received`) refers to "the `&mut tr_session` calls below", but the body below the lock has none (only `got_piece_data` on the webseed impl). The note overclaims wording only; it is not unsound. |
| `crates/libtransmission/src/peer_io.rs` | **sign-off** (RS-1 closed at all three sites) | R-P2 closed (no borrow). Residual: R-P1 (`flush`, `flush_outgoing_protocol_msgs`, Phase 4 Miri list, carried from VR4b, unchanged). |

RS-3 (log.rs, `log_state.get()` guards) is out of scope here: it stays with COORD for a separate ruling. The other `unique_lock` names in the tree (`session_thread.rs`, `web.rs`, `verify.rs`, `test_fixtures.rs`, `transmission.rs`) are `//|` comment lines only.

Sub-wave 4b verdict: the RS-1 blocker is closed. Remaining items are carried to COORD and Phase 4 (below), not blockers for 4b.

## Part 1: RF4b-4 against D-081 and RS-1

Checked item by item:

1. **`unique_lock` is a raw-receiver `unsafe fn`.** Yes: `stubs/session.rs:80`, `pub unsafe fn unique_lock(this: *const tr_session) -> crate::shim::RecursiveRawGuard`. The SAFETY notes at lines 78-79 and 81 state the live-session obligation.
2. **Mutex pointer from the raw receiver via `addr_of!`.** Yes: `RecursiveRawGuard::new(std::ptr::addr_of!((*this).session_mutex_))`. A place projection through a raw pointer with `addr_of!` creates no reference and no new borrow tag, so the pointer keeps the caller's session-pointer tag.
3. **No reference to the session on that path.** Yes. The only reference created is the transient `&RecursiveMutex` inside `RecursiveRawGuard::new`/`unlock`/`relock` (`shim/conc.rs:301-334`), which borrows the mutex field, not the session, and ends when the call returns. Guard is `held`-tracked, one acquire and at most one release (unchanged from VR4b-2).
4. **All 5 call sites pass a raw pointer with the same provenance as later `&mut` session calls.** Yes, each one:
   - `peer_io.rs:949` (`create`): `session: *mut tr_session` parameter; `tr_peerIo::new(session, ..)` then calls `(*session).timerMaker()` (new, line ~914). Same pointer value; `*mut` to `*const` coercion keeps the tag.
   - `peer_io.rs:1118` (`Drop for tr_peerIo`): `self.session_` (stored raw pointer, copied out of `&mut self`).
   - `peer_io.rs:1446` (`can_read_wrapper`): `(*this).session_`; the can_read_ callback at line 1481 is reached with the same raw pointer's descendants.
   - `webseed.rs:938` (`use_fetched_blocks`): `(*this).session_`; the `run_in_session_thread` call (~985) uses `session = (*this).session_`, a copy of the same stored pointer.
   - `webseed.rs:1061` (`on_data_received`): `(*this).session_`.
   No other `tr_session::unique_lock` callers exist in `crates/` (grep).
5. **SAFETY notes accurate.** Yes, with one wording point: `webseed.rs:1060` says "the `&mut tr_session` calls below" but there are none in that function after the lock; the note is broader than the code (cosmetic, see webseed verdict). The `use_fetched_blocks` note (936-938) matches the `run_in_session_thread` call. The `create` note (947-948) matches the `timerMaker` call in `new`. The `Drop` and `can_read_wrapper` notes match their sites.
6. **DEV entries present and unique.** Yes. `DEV session.004` (DEVIATIONS.md line 651) with `CORRECTION session.004` (653); `DEV webseed.009` (654, line 936 = tag line), `webseed.010` (655, 1059 = tag line), `peer_io.118` (656, 947), `peer_io.119` (657, 1116), `peer_io.120` (658, 1444). Each `// [deviation: id]` tag sits directly above its SAFETY note and code line (order per RULEBOOK 1.4 item 36). Only appended lines in the RF4b-4 diff to DEVIATIONS.md; no DEV id is duplicated (535 entries, 0 duplicates).
7. **RS-2 (if listed).** Not changed by RF4b-4 (as RF4b-4-applied.md says). VR4b-2 classed it medium, Miri list. Its note (`webseed.rs:993`) is literally true for the call. Carried.
8. **Unchanged `//|` lines.** Yes (the diff only touches the lines below each `//|` line).

**New residuals found by this verification:** none that change a verdict. The cosmetic items are the webseed.rs:1060 note wording and the stale session.004 line field.

## Part 2: final sub-wave 4b evidence

All cargo commands ran in the foreground under the cargo lock (D-064; `mkdir` lock at `<scratchpad>/cargo.lock`, released after each command). Logs committed.

| Item | Result | Log |
|---|---|---|
| `scripts/ci.sh` | **CI PASSED** (rc 0). `TOTAL unsafe=1671 SAFETY=1656` | `ci-logs/ci-run-p2w4-4b-final2.log` |
| `cargo test --workspace -- --test-threads=1` (sum of 47 `test result` lines) | **470 passed, 0 failed, 9 ignored** (same as 4a end, 4b, RF4b-4) | `ci-logs/cargo-test-p2w4-4b-final2.log` |
| `tools/pass-compare/pass_compare.py` on the same 33 files as `pass-compare-p2w4-4b-final.log` | **293 expected, 293 passed, 0 failed, 0 missing, 7 extra** (timer-test 4, watchdir-test 2, ip-cache-test 1). Per-file rows identical to the prior 4b-final log | `ci-logs/pass-compare-p2w4-4b-final2.log` |
| `scripts/count-unsafe.sh` | **unsafe 1671, SAFETY 1656, MISSING 0**, rc 0. peer_io.rs 54/54, webseed.rs 93/91, stubs/session.rs 2/2. Delta vs VR4b-2 (1670/1655): +1, from the `unsafe fn` signature in stubs/session.rs (1/1 to 2/2), which RF4b-4 changed. Same as the RF4b-4 CI run | `ci-logs/count-unsafe-p2w4-4b-final2.txt` |
| `scripts/count-stubs.sh` | **6 stub files, 266 forward-stub items** (stubs/session.rs 141), unchanged by RF4b-4 | `ci-logs/count-stubs-p2w4-4b-final2.txt` |
| line-check `peer_io.rs` | `OK` (2 sections, 1206 lines), rc 0 | - |
| line-check `webseed.rs` | `OK` (2 sections, 550 lines), rc 0 | - |
| DEV ids | 535 entries (plus 1 format line in the header), 0 duplicate ids (ids include dotted modules such as `shim.conc.001`) | scratch check |
| UB ids (UPSTREAM_BUGS.md) | 56 `## UB-` headings, 56 distinct | scratch check |
| `git status --short` | clean, except the new logs and this report committed in the VR4b-3 commit | - |

Note: the earlier pass-compare and cargo logs were not regenerated. The new logs were produced from the same source tree (cf13df7 to aa2c542 touch only the wip handover). `pass_compare.py` was run with the cargo log as input under zsh (`${=FILES}` word split).

## Carried to COORD and Phase 4 (not blockers for 4b)

1. **RS-3** (`log.rs:365, 406, 441-476, 555, 716`, pre-existing): own `RecursiveGuard` from `log_state.get()` with further `&mut` accesses while it lives. Same Stacked Borrows class as RS-1, separate ruling needed (outside 4b).
2. **RS-2** (`webseed.rs` `run_in_session_thread(&mut self)` frame; Miri list). Carried; the W5 `run_in_session_thread` should take the raw form (same argument as D-081). This is not written into D-081 yet, so COORD should record it with the W5 requirement.
3. **R-P1** (`peer_io.rs` `flush`, `flush_outgoing_protocol_msgs`; Miri list, like D-077). Unchanged.
4. **R-W2, R-W3** (`webseed.rs`, low). Unchanged.
5. Miri is not installed on the host. The Stacked Borrows checks in Part 1 are analysis only and should be run under Miri in Phase 4 for the Miri list (RS-2, R-P1, and the RS-1 sites).
