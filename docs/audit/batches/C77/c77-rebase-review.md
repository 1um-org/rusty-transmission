# C77 rebase review: C61 onto port 35e0e9e1

Reviewer: opus rebase reviewer (read-only). Revisions: base 7ef247e7, old C61 58d562a9, port 35e0e9e1, rebased code head dc8fc247, record head 4720e4c1. The paperwork commit 91a682c6 on top was not reviewed beyond its file list.

## Verdict

ACCEPT the rebase. It is correct, with one required docs fix before landing: a test-body change C61 made before the rebase is missing from the D-697 list (finding F1).

## 1. Conflicted files: PASS

Method: for each file, compare the +/- lines of `git diff 7ef247e7 58d562a9` (C61's change) with those of `git diff 35e0e9e1 dc8fc247` (rebased minus port), sorted. Then read each hunk for where it lands.

- DECISIONS.md: 7/7 lines identical. C61's D-6710, 6720, 6730, 6750, 7500, 8303 and 8304 are appended after port's D-8300. Additions only; no port line lost.
- DEVIATIONS.md: 19/19 lines identical. C61's in-place updates are applied (tr_lpd.017, daemon.156/109/200, timer_ev.001-005, tr_udp.116). Port's bitfield.005/006 and global.002/003 are kept (4 matches on port and on the rebased head). daemon.257 is appended after global.003.
- UPSTREAM_BUGS.md: 1/1 line identical. The daemon.cc ev_base_ line sits after the BUG-72 line, where C61 put it. Port's BUG-73 section and UB-rpc_server-001 are kept (4 matches on each side).
- docs/audit/batches/P02/c61-test-changes.md: the rebased blob equals 58d562a9's blob (2244c2dc). C61's first commit c3688206 started from port's own version (ac1c4133) plus one row, so taking C61's version loses nothing of port. The only removed lines compared with port are C61's intended rewrites (row 7 becomes 7a-7e, the sigfd row, the timer_test count and the verdict).
- crates/daemon/src/daemon.rs: `git log 7ef247e7..35e0e9e1 -- crates/daemon` lists only 5cb3cb11 (A63 RW-17). Port did not touch daemon_posix.rs or any other daemon file. `git diff 58d562a9 dc8fc247 -- crates/daemon` contains only the RW-17 carry:
  - `tr_sessionGetRawSpeed_KBps(...).as_ref()`: the same text as on port.
  - `SessionRef::save_settings` now calls the safe `tr_sessionSaveSettings(&tr_session, &[u8], &tr_variant)` with `config_dir: Vec<u8>`, the same type as port's `config_dir_`. It replaces the earlier `c_str` pointer form. Both the start and stop call sites go through this helper (lines 101 and 769). Behaviour is the same as port.
- API drift check: I collected every `tr_*`/`event_*` function the rewritten daemon crate calls (46) and compared each `fn` signature on base and on port. Only `tr_sessionGetRawSpeed_KBps` and `tr_sessionSaveSettings` changed, and both are carried. The shim helpers the daemon uses (fmt_runtime, B, c_str, errno, steady_clock, seconds, sleep_for, the stderr helpers) changed on port only through B67 RS-14 behaviour-preserving refactors, with no signature or semantic change at these entry points. The build and clippy logs (rc 0) agree.

## 2. Silent merges: PASS

- The files changed on both sides are DECISIONS.md, DEVIATIONS.md, UPSTREAM_BUGS.md, daemon.rs, rpc_server.rs, session.rs, PLAN-units-rewrites.md, c61-test-changes.md and session_modes.rs. LEDGER.csv was changed by C61 only.
- `git range-diff 7ef247e7..58d562a9 35e0e9e1..dc8fc247`: 35 to 35, all `=` except 10 (records), 12 (RW-25 daemon.rs), 15 (records) and 31 (c61-test-changes add/add), which are exactly the conflict commits.
- rpc_server.rs (10 lines), session.rs (4), session_modes.rs (21), PLAN-units-rewrites.md (3) and LEDGER.csv (6): C61's change lines are identical before and after the rebase.
- Tree checks:
  - Every file that differs between 58d562a9 and dc8fc247 was changed by port.
  - Every file that differs between port and dc8fc247 was changed by C61.
  - So port's hunks survive in every file, and C61's patch is applied unchanged except for the RW-17 carry.
- Minor: C61's 7f28b94e added a stray empty file named `"DEVIATIONS.md\nUPSTREAM_BUGS.md"`. It is still present on 4720e4c1 and is removed by the paperwork commit 91a682c6. It is not a rebase defect.

## 3. No test lost: PASS (one documentation finding)

Independent method: a Python scan of every non-vendor `*.rs` file at each revision. It counts the `fn` after any `#[...test...]` attribute, plus `TEST!`/`TEST_F!`/`TEST_P!`/`TYPED_TEST!` macro invocations. The scope is wider than the worker's, so the counts differ from the worker's 1369/1324/1394.

- Counts: base 2477, port 2547, old C61 2502, rebased 2572. 2572 = port + 25 C61 additions (2502 - 2477), which is exact.
- Bare-name multiset: 0 names from port and 0 from 58d562a9 are missing on 4720e4c1. No name is on the rebased head that is on neither side.
- Path moves (both tests present):
  - `sigfd_is_closed_once` moved from daemon.rs to daemon_posix.rs (RW-25, listed).
  - `unrun_done_closure_dropped_off_thread_leaves_counts` moved from tests/ip_cache_test.rs to ip_cache.rs (port A68).
- Test bodies: I compared each test body in every `.rs` file that differs between port and 4720e4c1. Changed or moved tests:
  - Listed: TimerTest.BUG16a_failedEventAddKeepsTimerStopped (row 2), tr_udp bug43b_event_add_failure_closes_and_resets_the_socket (row 5), daemon_posix redirect_stdio_reports_missing_path (row 6) and sigfd_is_closed_once (rows 7a-7e). Rows 1 (SetUp), 3 and 4 (attributes) are listed too. All are identical to 58d562a9, so they are C61's own changes, not the rebase's.
  - **F1 (not listed):** `crates/daemon/src/daemon.rs::write_pidfile_reports_full_device`. 245e86d5 (RW-25) changed its body, which was the same on base and port:
    `let mut error = tr_error::new(); let mut created = false; assert!(!write_pidfile(c"/dev/full".as_ptr(), b"12345", &mut error, &mut created)); assert!(created); assert!(!error.message().is_empty());`
    became
    `let failure = write_pidfile(b"/dev/full", b"12345").expect_err("a full device must fail"); assert!(failure.created); assert!(!failure.error.message().is_empty());`
    This is a call-form change with the same three expectations (fails, created, non-empty message). The body is identical on 58d562a9, so the rebase did not cause it. It is missing from docs/audit/batches/P02/c61-test-changes.md on 4720e4c1 and on 91a682c6, which breaks the D-697 rule that each test change is listed.

## 4. Cargo.lock and vendor: PASS

`git diff 58d562a9 4720e4c1 -- Cargo.lock vendor '*Cargo.toml'` is empty, and port changed no Cargo.lock or vendor file since 7ef247e7.

## Required fix

1. Add a row to the part 2 table of docs/audit/batches/P02/c61-test-changes.md. Content: daemon.rs `write_pidfile_reports_full_device`, commit 245e86d5, class call form, with old -> new as quoted in F1 and the note "write_pidfile returns Result<_, failure{created, error}>; same input, same three expectations". Update the verdict line's item count to match. This is a docs-only commit and needs no gates.
