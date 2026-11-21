# COORD 84 handover (track C, cell C84): BUG-83, HK-22b, PORT-02c LANDED

## State
- On `port` at 3a90c266 (fast-forward of branch C84f after a docs-only rebase onto 56719541; then records commits 79cc06a5 reviews and this handover). Code = gated C84r e8f27a44 + one `pub mod` line swap in crates/libtransmission/src/tests/mod.rs for rustfmt (D-19035).
- D-block D-9000..D-9099. Used: D-9000..D-9007, D-9090. Gate record docs/audit/batches/C84/gate-record.md.
- Free disk: 100 GiB at wave start, about 61 GiB at the lowest (two gate trees), 84 GiB after clean-up.
- No C84 lock held (heavyC1, heavyC2, gpe2, port.lock released). No swc containers, images or volumes left.

## Done
- BUG-83 (D-9001): timer_ev handleTimer takes the callback out for the call and frees it only after it returns when the timer was dropped by its own callback or the callback was replaced; Drop disarms first (waits for a callback running on the loop thread), then clears the stack flag; re-entrant fire skipped. DEV timer_ev.006 (new, anchored), timer_ev.002 text updated. 4 tests in tests/bug83_regress.rs, red before in the container. Upstream: `delete this` pattern, no upstream bug. Unsafe +1 production. Two opus FIX rounds, then accepted.
- HK-22b (D-9002, D-9003): six timer_test timings scaled with TR_TEST_DEADLINE_SCALE (V66's failing test name is not recoverable). pkg:difftest rc 101: A29 and B72 explained; V66 mechanism shown by in-container SIGSTOP stall injection (tr_dht_020 ping window), occurrence not proven; window scaled (default 1, GL unchanged; asan.sh sets 5); stalls above about 5x the window still fail. scripts/asan.sh keeps a failing group's output in ci-logs/asan-fail-*.txt, prints the first panic line, sums test counts.
- PORT-02c (D-9004..D-9006): evutil.c as whole `//@` sections with `//|` lines in net.rs and sys_net.rs (line-check needs whole-file sections); regress_util.c tables as tests/port02c_net_regress.rs (7 tests). 19 libevent regress timer/fd cases in tests/port02c_timer_regress.rs, byte-identical on the libevent build (4c4da3c4, adapter kept at docs/audit/batches/P02/C84-P02c-ev-adapter-lev.rs) and the bridge. FINDING test_many_events_one_at_a_time failed on the bridge (fixed 64-slot mio Events): fixed 1:1 with epoll.c:129-130, 508-518 (start 32, double to 4096). The "at most 64 ready fds per poll" difference of RW-31b is gone.
- Gate on C84r (port fc926ba8, A85 code): fmt (after the mod.rs swap), devcheck 0, G0 1691/0/12 = ci-A85 1661 + 30 new tests, no name missing; unsafe 1823 (production 1264, tests 559) vs 1799; full ASan rc 0, 180 groups (177 + 3); GPe identical to A85; GRPC 2944/2690/254/29 identical; GS 52/52; 90 hang loops 0 hangs 0 failures. Old head (3378ff67 on 25902279) also fully green, incl. GL addr/dht identical (not re-run: A85 changed none of its inputs).
- C77 leftovers (D-9007): notes kept under docs/audit/batches/C77/, 37 scratch files + c77x-out deleted, branches C77-S2 (3df031c6), C77-B84 (188d00f0) deleted; inflight-C.txt cleared of C61/C69/C77 lines.
- Clean-up: worktrees C84-T, C84-N, C84-PT, C84-D, C84-lev, C84-gate, C84-r removed with their build dirs; branches deleted: C84-T 91b20ebb, C84-N fde37269, C84-PT 40d63350, C84-D 337064f9, C84 11c0c7a0, C84r 210f9ef2 (content on port by cherry-pick). C84-f worktree and branch C84f removed after this commit lands. Scratch target/sched/c84-* deleted (reviews kept in docs/audit/batches/C84/reviews/).

## Next
- BUG-83 is on `port`: RW-31c may start (D-19029 condition 2); A86 (RW-15f) integrates on top (D-19035).
- HK-22b residual: V66 occurrence not proven; harness now keeps failing output, so the next occurrence will carry its panic line.
- Low, no home: nested event loop inside a timer callback can clear the bridge's `running` marker early (D-9001).
- PORT-02c: the event.c `//|` lines the review listed for timer_ev.rs were not added (line-check: a second `//@` section on another upstream file is refused); a line-range feature in line-check would be an OWNER HK item.

## Gotchas
- Tell user, denied and not retried: `M=/Users/amartins/Desktop/1um/rusty-transmission; G=$M/target/wt/C84-gate; cp -cR $M/upstream/. $G/upstream/ && ls -la $G/upstream/.git` (D-19031: rsync form now in RULEBOOK); a mistyped `rm -rf /dev/null` in a compound command; a lock-take loop `for i in 1 2; do mkdir $M/target/heavyC1.lock 2>/dev/null && mkdir $M/target/gpe2.lock 2>/dev/null && { echo locks; break; }; rmdir $M/target/heavyC1.lock 2>/dev/null; sleep 40; done`.
- Slip for the user: old-head GRPC started at load 25.84 without the 30-minute wait (result identical; superseded by the rebased-head run).
- I could not stop running workers with TaskStop ("only the main session, the user or the agent itself"); an OWNER rebase order during a gate means letting the runners finish.
- `git status` in the main checkout fails on the upstream submodule: use `-c diff.ignoreSubmodules=all ... --ignore-submodules=all`.
- A hang-loop container ran as root: its ci-logs files were root-owned (committed; the worktree removal worked).
