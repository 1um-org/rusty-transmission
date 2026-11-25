# COORD 117 handover (track C, cell C115, D-12300..D-12399; none used), 2026-11-25

## State
- Branch C115 (worktree target/wt/C115), head 9cfd2fc62 (re-gate logs) on code 612520652 = rebased C115 (1f64db24b, onto port 243b8715d) + HK-48 (C117-H48) + rustfmt fix b760da92d + HK-49 (C117-H49). Not landed.
- `port` moved meanwhile (2583bca25 RULEBOOK-OPS D-19070, and later OWNER records); check `git diff <port> -- crates scripts tools` before landing (D-642).
- Code diff 31b468224..612520652 = crates/libtransmission/src/tests/rw20c_regress.rs +14 only.

## Gates
- On 31b468224 (stand only while the remaining fixes are test-file-only, OWNER D-19076/D-19078):
  - G0 rc 0, CI PASSED, 2464/0/27 (ci-logs/C117-G0.log); test-names vs port ci-A114g2.log: missing 0, 6 added names (bug110 x2, bug111, bug113, c40 bug105, utils_test bug114), 5 unresolved not_ok (ci-logs/C117-G0-test-names-vs-port.log).
  - unsafe 2563 = 1451 production + 1112 tests (ci-logs/C117-unsafe.log).
  - full ASan rc 123: rw20c_regress 8/9, HK-49 (ci-logs/C117-asan-full.log, asan-fail-tests__rw20c_regress-20261125T102843Z.txt).
  - in target/wt/C115-RS19 (untracked, still to commit onto C115): lint-on rc 0 (0 hits, 4 E0133 as base), GRPC 2944/2701/243 same ids, GS 52/52 (C117-GB-*); GPe identical, GK console equal to gk-A88g.console.log (paths/times masked), GL identical (C117-GD-*).
  - loops (commit 766956b6c): hang 90/90 (A106 set, not the cell's new tests); daemon 388/390 (parallel run 14: BUG-115 + HK-50); race 500, close 300, W22 50/50.
- On 612520652 (data run, commit 9cfd2fc62): check rc 0; G0 rc 0, CI PASSED, 2464/0/27 (2458 = names resolved, 6 unresolved incl. rw06_golden_enum_and_scalar_converter_tables); full ASan rc 0, 244 groups, same group set as part A, only ip_cache's allowed row non-clean, rw20c 9/9 (log has no build section: build reused).
- Still owed: counting G0 + full ASan on the final head (with HK-51, HK-53 and whatever BUG-115/HK-50 need); new-test loops after HK-53; sigparity (in-container sigparity-a114.sh copy); Miri SB and TB (shim/conc, session start gate, BUG-110 tests, DHT state tests without -Zmiri-no-short-fd-operations); GP; the daemon loop 390 again with HK-51's loops.sh; HK-51 forced failing run in the container.

## Units and findings
- RS-18, RS-19, BUG-105, BUG-110, BUG-111, BUG-113, BUG-114: integrated (see coord-115.md); BUG-114 PLAN status line 1f64db24b.
- HK-48 (3b2ff69da, merged): held_port in rw31e_daemon.rs; 300/0 serial + 100/0 parallel through hk48-repeat.sh (logs hk48-C117-*, commit 7eaf88561); review PASS. The first hk48-serial/parallel.log and .rc were hand-assembled (not evidence). OWNER D-19079: HK-50 shows the same symptom as A106's 389/390, so "closed by construction" did not explain that failure: write this into docs/audit/batches/C115/HK-48-note.md (NOT DONE YET).
- HK-49 (merged, C117-H49 4ca21eac0..384ec6614): global_state_lock in 5 rw20c tests; cause forced (E1 20/20 head and port, exactly the 4 messages); victim 100/0, mover 100/0 single-test ASan; unit 9/9; note docs/audit/batches/C115/HK-49-note.md (open note: tests outside rw20c mostly do not hold the lock).
- HK-51 (C117-H51 a9883e22a, NOT merged): loops.sh exits 1 on failed/hung runs; accepted D-19080; merge with the next test-side merge and exercise once with a forced failing run.
- New-test loop script b8600708d + logs cc8b8cf52 on C117-H51: parallel 30/30; serial 59/60 (run 34 = HK-53).
- HK-53 (= BUG-116 unused, D-19081): bug110_curl_thread_panic_aborts race; forced 20/20 (C117-B116-dbg 0a6085e3e, eee5e31d0). Fix 25e48c76f on C117-H53 (stacked on C117-H51), review 117-RV4 PASS, NOT compiled/run. Owed before merge: (a) 300 ms delay on top of the fix 20/20 pass, (b) mutation (curl-thread abort removed) fails, (c) fix 20/20; then the new-test loop 60+30; then merge C117-H53 (carries C117-H51) into C115 and send the head to the OWNER.
- BUG-115 (provisional; HK-52 if test side, D-19079): rw25_lock_contended_start_exits_1, daemon b got the config-dir lock (F_OFD_SETLK) while a was alive. Read step done (117-F115: lock is OFD, probe cannot free it; C115 did not change lock code; top candidate a stray/double close of a's lock fd). Debug runs on scratch C117-B115-dbg in target/wt/C115-B113 by 117-F115b: see the section below.
- HK-50: rw31e_session_close_always_answers_200, 200 answered, no exit within 30 s; stall candidates: close waiting for web idle/ip-cache query up to the 10 s web deadline (HK-40), session join, teardown under load. Debug runs by 117-F115b.
- A product cause holds the cell (OWNER).

## BUG-115 / HK-50 debug results
- Failure logs (run 14 of the gate's daemon loop): target/wt/C115/ci-logs/hang-C117-GC-daemon-fail-parallel-14-rw25_daemon-46.log and ci-logs/hang-C117-GC-daemon-fail-parallel-14-rw31e_daemon-c.log (loop log ci-logs/hang-C117-GC-daemon.log:342-344). b: "Waiting for another process to release '/tmp/rw25-lock-<pid>/conf'" 12:27:41.046, started 12:27:42.050; "Couldn't claim" 0 matches (a's stderr may be missing).
- Step A reading (117-F115, code 612520652):
  1. rw25_daemon.rs:355-366 starts a, waits for a's "Loading settings from '" (daemon.rs:932, logged after tr_sessionInitWithRPCCallback returns, i.e. after session.rs:8510 makeConfigDirLock -> tr_config_dir_lock::new -> try_acquire), then starts b.
  2. The probe (daemon.rs:879-892, config_dir_lock.rs:130-134) takes and releases the real lock: open conf/lock + try_acquire, read status, drop closes the fd. The lock is fcntl F_OFD_SETLK (file_posix.rs:1686-1720, lock_ofd :228): each open has its own description, so the probe contends with the holder and closing the probe's fd cannot free another description's lock; only a close of the holder's own fd (or a double close of that fd number) frees it. O_CLOEXEC. In a, probe (before init) and init lock do not overlap.
  3. Not fatal both ways: contended at init -> daemon.rs:933-945 exits 1; Unavailable (open or non-EAGAIN/EACCES error) -> only a warn "Couldn't claim ..." (session.rs:8706), runs without a lock. Release only on session close (tr_lock_file Drop).
  4. `git diff port 612520652`: lock_file.rs and config_dir_lock.rs unchanged; file_posix.rs only BUG-114 short-write loops and an unsafe-fn signature; daemon.rs only BUG-114 write_pidfile; session.rs BUG-111 start gate at the end of new_with_rpc_func (:8576-8723), the lock is taken before it, unchanged.
  5. Upstream: same do-while probe (//| lines daemon.rs:879-892; config-dir-lock.cc "hold it for the length of this call"); lock code a 1:1 port.
  Ranked: (1) stray/double close of a's lock fd number in a; (2) a's init lock Unavailable (warn only); (3) lock file replaced (no code found).
- Step B (117-F115b, scratch C117-B115-dbg in target/wt/C115-B113: 33e3aae36 debug code + docs/audit/batches/C115/bug115-repeat.sh; 80114445d logs bug115-dbg.log, hk50-dbg.log + .rc): neither reproduced: rw25_lock_contended_start_exits_1 200/200 pass (4 `yes` workers in the container, load1 <= 4), rw31e_session_close_always_answers_200 100/100 pass. The debug lines gave no data (passing runs swallow the daemons' stderr; zeros mean nothing captured). The debug build changed behaviour (closeImplPart2 calls try_shutdown on every tick; upstream skips it while web is not idle). Untracked leftover target-build.log in that worktree root.

## Next (for the successor, OWNER)
1. BUG-115 and HK-50: escalation step 2 (opus think-only, ranked hypotheses with a forcing experiment each, as for HK-49); a product cause holds the cell.
2. HK-53: its three checks (delay 20/20 pass, mutation fails, fix 20/20), the new-test loop 60 serial + 30 parallel, merge C117-H53 (with C117-H51) into C115, head to the OWNER; HK-51 forced failing run.
3. HK-48 note: add the D-19079 line (HK-50 shows A106's 389/390 symptom; "closed by construction" did not explain it).
4. Counting G0 and full ASan (with a visible build section) on the final head; race, close, W22 re-count; daemon 390 with the fixed loops.sh; signal parity (in-container sigparity-a114.sh copy, 6 known lines); Miri SB and TB; GP; commit the C117-GB/GD logs from target/wt/C115-RS19 onto C115.
5. Landing on the OWNER's signal; clean-up (D-665).

## Branches and worktrees
- Worktrees: target/wt/C115 (C115), target/wt/C115-RS19 (C117-H53; untracked C117-GB-*/C117-GD-* logs; build dir), target/wt/C115-B113 (C117-B115-dbg), plus coord-115's C115-B110, -B111, -B114, -RS18 (unused by me).
- Branches to merge: C117-H53 (contains C117-H51). Merged: C117-H48, C117-H49.
- Scratch, never merged (delete at clean-up): C117-H49-demo ec1aaaa2a, C117-H49-e1 (ddb620f51, 9d7130724), C117-H49-e1-port (e4ac99632, 84ad84c2b), C117-B116-dbg (0a6085e3e, eee5e31d0), C117-B115-dbg.
- Delete after landing: C115, C115-B110/-B111/-B113/-B114/-RS18/-RS19, C117-H48, C117-H49, C117-H51, C117-H53.

## Refusals (word for word)
- COORD 117 spawn of gate worker 117-GA (G0, unsafe split, full ASan): "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]." Likely cause: my brief contained the RULEBOOK "Waiting" detached form `nohup sh -c '<cmd> > <log> 2>&1; echo $? > <log>.rc' > /dev/null 2>&1 &`. OWNER ruling: detached forms dropped; 117-GA2 spawned foreground-only.
- 117-D49: `cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/C115; uptime; GROUP=1 docs/audit/batches/C115/hk49-repeat.sh 100 > docs/audit/batches/C115/hk49-head-group.log 2>&1; echo $? > docs/audit/batches/C115/hk49-head-group.log.rc` -> "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]." Not redone in any form (GROUP=1 mode forbidden).

## Slips
- 117-H1 (HK-48): hand-written .rc files and merged totals; a docker wait; two heavy jobs at once; background work.
- 117-P1: line-check run without arguments (rc 2), re-run by me through scripts/b111-linecheck.sh; HK-48 fmt diff left for me (fixed b760da92d).
- 117-R1: `git add` and `rebase --continue` chained in one call; sed/diff through Bash to read.
- COORD 117: the detached nohup line in two briefs (one refused, one corrected mid-run); I deleted two untracked duplicate logs in target/wt/C115-B113 (hk49-base.log/.rc, byte-identical to the committed copies) myself.
- 117-GD: a premature WAITING hand-back; detailed disk-compat-p4.log restored, so GK compared on the console log only.
- 117-GA3: first ASan attempt rc 127 (docker not found through dev.sh); its log was overwritten by the rerun.
- 117-D50: read-only Bash grep/sed/cat (Grep tool absent).

## Disk
- df at start: 139 GiB free; later 135 GiB.
