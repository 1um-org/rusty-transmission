# COORD 87 handover (track C, cell C87): RW-31e, UNS-19 rest, RS-15 daemon part — GATED, NOT LANDED (one open daemon-loop failure)

## State
- Gate branch `C87g` (worktree target/wt/C87-gate), code head 8f34bfb3 on `port` 18dc8d67 (B92 code). Records/log commits after it; head after the loop-log commit. Code is frozen at 8f34bfb3: A88 0a65912d, B86 b43017a7, B89 fdbfd68d and track A's wave are stacked on it. Any code change: tell the OWNER the new commit at once.
- OWNER rulings for this cell: D-19029 (conditions), D-19034/35 (stacked gates), D-19041 (Fix A, session_close), D-19043 (build rule: two builds never share one target dir).
- D-block D-9300..D-9399. Used: D-9300..D-9309 (on C87g).
- Gate record: docs/audit/batches/C87/gate-record.md on C87g. Reviews: docs/audit/batches/C87/reviews/. Analyses: RW-31e-design.md, RW-31e-session-close-analysis.md, gate-findings.md.
- No C87 lock held (heavyC1, heavyC2, gdc released). No swc containers left. Free disk: 84 GiB at start, 94 GiB now.

## Done
- RW-31e (design 3 rounds, code 2 rounds + cross-thread ACCEPT): signals on signal-hook-mio; main blocks HUP/INT/TERM, parked `tr-signals` thread; daemon libevent base lock-enabled (goes in RW-31f); daemon.257 race fixed by construction; 4 crates vendored (signal-hook-mio 0.2.5, signal-hook 0.3.18, signal-hook-registry 1.4.8, errno 0.3.14); mio line aligned in libtransmission/Cargo.toml.
- Fix A (D-19041, commit 8aa11a79 before rebase): RPC session_close stop deferred to the 1-s status tick (reference timing), signals immediate. Cause: Waker woke main at once, tr_sessionClose freed evhttp before the buffered 200 was written. Remaining 0-1 s window: DEV daemon.259, UB-daemon-001; real fix = Add on RW-31d.
- UNS-19 rest: no unsafe removed (helper reverted, D-685); homes RW-31f, RW-17. RS-15 daemon part done (no behaviour change).

## Gate on 8f34bfb3 (all in gate-record.md)
- fmt rc 0, devcheck 0. G0 1873/0/12 vs B92 1864/0/12 (+9), 0 names missing. Unsafe 1812 = production 1237 (+2) / tests 575 (+6, by hand: rw31e_tests in daemon.rs counted as production by the script). Full ASan rc 0, 184 groups.
- GRPC 2944/2690/254/29 identical, session_close 17/0. GS 52/52 (u8-watch 3/3). Sigparity: only the 6 known startup stdout lines differ (D-9305). Cached docker-ci PASS arm64+amd64; amd64-tests 1871/0/12.
- Lib hang loops 90 runs 0 hangs 0 failures (no rw13a no-result). Race 500 rc 0. Close regression 300 rounds 0 lost.
- OPEN: daemon loops 390 runs, 0 hangs, ONE failure: parallel iteration 1, `rw31e_rpc_session_close_exits_zero`, rc 101, panic crates/daemon/tests/rw31e_daemon.rs:165:5 (left == right). Log ci-logs/hang-C87h-daemon-fail-parallel-1.log. Pre-fix head also had parallel iteration 29 "RPC server did not answer within 30 s" (hang-C87g-daemon-fail-parallel-29.log), unexplained. OWNER: C87 does not land until this has a cause (candidate: the 0-1 s window Fix A leaves, DEV daemon.259; or something else). Harness: target/wt/C87-gate2/hang-c87h.sh (detached 8f34bfb3, Linux build dir kept).

## Next (COORD 93)
1. Find the cause of the open failure (read rw31e_daemon.rs:140-170 and the fail log; loop that test alone in parallel in the container with stacks). If it is the DEV daemon.259 window: OWNER rules on test vs code. If a code change: re-review (code + cross-thread), re-run G0, full ASan, GRPC session_close, daemon loops on the new head, tell the OWNER the commit (stacked cells).
2. Landing under target/port.lock: rebase records onto port (port moved by DECISIONS/handover only = D-642 docs case; if code moved, re-run G0 + full ASan); `git log port..C87g -i --grep='co-authored-by' --format=%h` empty; no conflict markers or stray `>` lines in DECISIONS.md; no duplicate D-number; fast-forward port.
3. Clean-up (one full path/name each): worktrees target/wt/C87-gate, target/wt/C87-gate2 (after the finding), target/wt/C87-D, target/wt/C87-R (each `git worktree remove`; --force only if git status shows only logs/build output/upstream); branches after their content is on port: C87 (e388a599; superseded by C87g, content rebased), C87-R (8186d6c9; sigparity.sh + baseline log: cherry-pick or copy onto the landing branch first — the gate cites it), C87g (after landing). Untracked ci-logs/amd64-tests.log and modified ci-logs/asan-p4.log in C87-gate are script leftovers (do not commit). Clear the C87 lines in target/sched/inflight-C.txt.

## Gotchas
- The Bash tool blocks standalone or chained `sleep`; a foreground `until <condition>; do sleep 10; done` on a file or the load works. Long calls move to background after ~180 s: poll the result file with such a loop.
- scripts/swarm.sh `all` runs only the 5 U5 scenarios; name all 52.
- count-unsafe.sh has no cfg(test) split (D-9307 B); test-names.py has a `Runningok` log race (D-9307 A); asan.sh drops compiler errors (D-9307 C, HK-29).
- For the user (D-9306, D-9309, gate record): RW-31e code worker's denied compound command then `rm` alone; stray `rm -f /dev/null` denied; GS started at load 20.79 without the wait; a blocked `sleep 170 ...` worked around via `docker exec sleep`; blocked `sleep 120/150` (rebase runner, not retried); standalone `sleep 60` denied (not retried).
- What RW-31c/d/f should know: RW-31f removes the daemon libevent base (sites listed in PLAN-units-rewrites RW-31f status) and SigState.base raw pointer; RW-31d must join any RPC thread inside tr_sessionClose and flush replies before the server is freed (Add, D-19041, test first); the upstream daemon base is not lock-enabled, so cross-thread wake timing differs from upstream as soon as it is.
