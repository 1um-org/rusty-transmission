# COORD 120 handover (track C, cell C115, D-12600..D-12699; none used), 2026-11-25

## State
- Branch C115 (worktree target/wt/C115): code = dc507e28e. Head 9e15d4653 + G2 log commits that came after it. G2 is still running in this worktree (see Gates).
- `port` = 6bbbd8819 (HK-57 test-names.py, track B). The landing rebase goes onto it. Before landing, run `git diff <port> -- crates scripts tools` (D-642).
- NOT merged yet: C120-H55 (HK-55, eed629f65 fix + 5a22d04a0 logs). The diff is checked (announcer_udp_test.rs +33/-33 only, no `//|` or assertion lines touched, included only at tests/mod.rs:19, co-author grep empty). Merge it into C115 as one plain `git merge --no-edit C120-H55` in target/wt/C115 AFTER G2 has ended (D-19043). The head then moves. Owed on the new head for that module only (OWNER rule): its ASan group, and the native name list equal to before (17 names). TB 0 UB and native 17/0 are done (ci-logs/C120-H55-*). All other counting runs stand.
- Main checkout: repaired under D-19086 (`git read-tree -m -u 1dcbcb43f HEAD`; outputs sent to OWNER). Keep branch C120-H50b (1dcbcb43f) until the session ends. A plain `git diff` in the main checkout fails on the upstream submodule ("bad object HEAD"), so use --ignore-submodules=all.

## Done in this block
- D-19082 on port 942900826 (DECISIONS.md only).
- GP: identical to gp-A114g (e7b4aeef9).
- HK-53: delay-on-fix 20/20 pass, BUG-110 mutation killed, fix 20/20, new-test loop 60/60 + 30/30. HK-51 forced fail: rc 1 + .fail. C117-H53 (with H51) is merged. Logs are docs/audit/batches/C115/hk53-C120-*.
- BUG-115 + HK-50 (OWNER D-19085: BUG-115 -> HK-52, folded into HK-50, test side, older than C115):
  - Cause: a cross-binary RPC port collision (rw25 dropped its probe ports; rw31e's non-listening SO_REUSEADDR hold does not stop another process listening there). Forced 10/10 on head and on port (C120-B115-E / -E-port logs); control 10/10. A line-by-line match with the run-14 logs was sent to OWNER.
  - fdguard close() shim: 0 hits.
  - Fix: crates/daemon/tests/common/ports.rs (flock claim per port + held socket), used by rw25, rw31e and bug89. Review fixes: claim errors panic; CLOEXEC on the probe sockets.
  - Fix evidence: forced 10/10 with 10 REFUSED, control 10/10, unit 1/7/6 (hk50b-*). Notes HK-50-note.md and HK-48-note.md addendum.
  - The daemon loop on the pre-review code was 390/390 rc=0 (counted from the log). It was stopped by OWNER ruling during race (rc 137 written by the run itself; b875fa938, 595f18870). It is not the counting run.
- Miri (logs on branch C117-H53):
  - Extra modules (shim::conc, bug110..113): SB and TB clean.
  - Default modules on head vs port: TB has 22 rows, all base (7 HK-55 UB at announcer_udp_test.rs:519 + 15 timeouts).
  - SB: 14 timeouts are base. The 13 rows that differed in the full run pass on the targeted head run with seed 1001 (0 failing; e9912eef3). OWNER ruling: these are load rows of the full run, which ran beside the daemon loop. They are recorded with both loads (full run 6.3/5.2; targeted 2.5-4.3).
  - A114 had no baseline for these modules; the base is 120-M2/M3's port runs (no-seed C120-miri-base-*, seed C120-miri-base-sb-seed*).
- HK-55: TB UB in the announcer_udp_test from_ptr, base on port too. Fixed on C120-H55 (see State).

## Gates (120-G2, worker a616fcd9a19fb6849, on code dc507e28e, heavyC1; commits b18cdf043, 9e15d4653, later ones its own)
- Pre-checks rc 0 (check, clippy step, count-unsafe, devcheck, fmt, gen-mods, line-check): ci-logs/C120-PC-*. unsafe TOTAL 2563.
- G0: rc 0, CI PASSED (ci-logs/C120-G0.log). Test-names compare with the port 6bbbd8819 tool (ci-logs/C120-test-names-tool.py, log C120-G0-test-names-vs-port-hk57.log): judge that one. The old-tool log shows base 2485, new 2491, missing 0, 5 unresolved NOT-OK (same kind as C117), 7 added names (bug110 x2, bug111, bug113, c40 bug105, utils bug114, session_test SessionTest_honorsSettings: check that the last one is an earlier pairing artefact).
- Full ASan: rc 123, 1 failure, tests::bug86_regress 19/20 (ci-logs/C120-asan-full.log:81-83; asan-fail-tests__bug86_regress-20261125T181627Z.txt): Bug86Test_bug86_set_download_dir_completeness_callback_removes_torrent, "bug86_regress.rs:242 Expected (1usize) == COMPLETENESS_HITS, actual 1 vs 2". This is a FINDING (sent to OWNER, needs a number and forcing; possibly a cross-test race on the static counter like HK-49, not shown). The build section is visible: check it in the log head. Group count vs C117's 244 is still to be counted.
- Hang loops: A106 set ci-logs/C120-hang-a106.log (+ dir hang-C120-a106); new tests C120-hang-newtests-serial/parallel.log. Read each .rc yourself.
- loops.sh final (tag C120-final): ci-logs/C120-final-loops.stdout, hang-C120-final-daemon.log, then race/close/w22-C120-final logs, .fail file. Count daemon 390 / race 500 / close 300 / W22 50 from the per-run lines. Running at handover time.
- Signal parity (docs/audit/batches/A106/sigparity-a114.sh, 6 known lines): ci-logs/C120-sigparity.log. Pending at handover time.
- GP: done (e7b4aeef9). GRPC, GS, GPe, GK, GL, lint-on, race, close, W22 from C117 stand only on a test-files-only code diff since 31b468224 (rw20c, bug110, daemon tests, announcer_udp_test after HK-55). Show the diff stat when landing.

## HK-58 (OWNER number; not started)
- What failed: full ASan on dc507e28e, rc 123. NOT accepted as the ASan counting run.
- Log lines: ci-logs/C120-asan-full.log:81-83. Fail file: ci-logs/asan-fail-tests__bug86_regress-20261125T181627Z.txt (lines 8, 26-32, 39).
- Test: tests::bug86_regress::Bug86Test_bug86_set_download_dir_completeness_callback_removes_torrent. Text: "crates/libtransmission/src/tests/bug86_regress.rs:242: Failure / Expected: (1usize) == (COMPLETENESS_HITS.load(Ordering::SeqCst)), actual: 1 vs 2". The rest of the group passed (19 passed, 1 failed).
- Older failure on `port`, 2026-11-22: a different test, Bug86Test_bug86_idle_pulse_completeness_callback_removes_torrent, bug86_regress.rs:270, actual 1 vs 0. File ci-logs/asan-fail-tests__bug86_regress-20261122T232049Z.txt (on port since f3feca06b).
- Clean elsewhere: B118's full ASan on baf3b6b98 and C117's on 612520652 were both clean.
- COORD 121 owes, in order:
  1. Find who else raises COMPLETENESS_HITS and under which lock (global_state_lock or none).
  2. Forcing on head and on `port` that gives exactly the :242 text.
  3. A test-side fix.
  4. The bug86_regress group under ASan after the fix.
- Merge order (OWNER): after G2 ends, C120-H55; then the HK-58 fix; then the module runs (announcer_udp_test ASan group + 17 names, bug86_regress ASan group).

## Still to judge / do (COORD 121)
1. G2's report (it may arrive at OWNER): every .rc, the loops.sh counts, sigparity lines.
2. HK-58 (above).
3. 120-M6 (heavyC2, worktree C115-RS19, detached at C120-H55): announceDualStackOnlyIPv4Successful alone under SB seed 1001, at most 5 runs, assertion text, HK-44 fit or not; logs ci-logs/C120-miri-alone-dualv4-* on C117-H53.
4. Merge C120-H55 after G2; then the module's ASan group + 17-name list on the new head.
5. Landing on OWNER's signal (form in coord-117.md), onto port 6bbbd8819.

## Clean-up list (after landing)
- Worktrees: target/wt/C115, C115-RS19, C115-B113, plus coord-115's C115-B110/-B111/-B114/-RS18 (`git worktree remove`; --force only after status shows only logs/build output).
- Branches to delete after landing: C115, C115-B110/-B111/-B113/-B114/-RS18/-RS19, C117-H48, C117-H49, C117-H51, C117-H53, C120-H50, C120-H50b (keep until session end per D-19086), C120-H55.
- Scratch, never merged: C117-H49-demo, C117-H49-e1, C117-H49-e1-port, C117-B116-dbg, C117-B115-dbg, C120-B115-E, C120-B115-E-port, C120-H50-force, C120-H50b-force, C120-H51-fail, C120-H53-delay, C120-H53-mut, C120-M3-scripts (if created).
- Docker: only project swc leftovers; swc-c120-daemon is already gone. Disk now 98 GiB free (139 GiB at the start of C117).

## Refusals (word for word)
- 120-M3: "Permission for this action was denied by the Claude Code auto mode classifier. Reason: [Destructive or Unwanted Actions]." Command (from its transcript, start): `cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/C115-RS19 && export PROJ=swc; for_row() { :; }; r=AnnouncerUdpTest_canHandleScrapeError; for n in 2 3; do :; done; MIRI_JOBS=1 MIRI_ONLY="...` (port-side alone runs 2 and 3 of canHandleScrapeError). Not redone by anyone (OWNER ruling).

## Slips
- COORD 120: one read-only host `for` loop (a cmp check of 15 log files); SendMessage to 120-M1 resumed it while it waited.
- 120-E1: first test patch written with a python heredoc (scratch only).
- 120-F1: one chained git checkout + uptime.
- 120-F3: ran `git branch` + `git switch` in the MAIN checkout; this left the index and working tree at 1dcbcb43f (repaired, D-19086).
- 120-M1/M2: Miri baselines without -Zmiri-seed=1001 (M2 ignored the order for TB too).
- 120-M3: void no-seed run, its .rc deleted with rm; C117-H53's miri.sh checked out onto the port checkout and restored; miri-p4.log restored before the rows were read; a stray detached commit 19f4d1e38 cherry-picked.
- 120-M5: `git add ci-logs` on a detached HEAD took 101 files; undone with `git reset --soft HEAD~1` and `git reset`.
- 120-L1: ran the full loops.sh instead of the daemon set only.
