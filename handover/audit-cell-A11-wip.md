# Cell A11 wip (track A, COORD 11, D-629). D- block D-1700..D-1799. Worker brief: handover/a11-unit-worker.md

Baseline: B02 batch gate `ci-logs/ci-B02-batch.log` (841/0/14, unsafe 3828); port code unchanged since (only docs after 816a3a5).
Dropped: BUG-29 (crates/utils/src/create.rs held by track C BUG-50b) -> D-1700.
D-numbers: BUG-01 D-1701, 03 D-1702, 02 D-1703, 43c D-1704, 43d D-1705, 16c D-1706, 17 D-1707, 42 D-1708, 47 D-1709, FU D-1710.

Phase 1 (from port): BUG-01, BUG-43c, BUG-43d, BUG-16c, BUG-17, BUG-42 (no peer_mgr.rs; call-site hunk pending), FU (B02 deferred BUG-61/BUG-59).
Phase 2 (from A11-BUG-01 head): BUG-03 -> BUG-02 (+ BUG-42 call-site hunk peer_mgr.rs:2734) one worker; BUG-47 (torrent.rs caller).
Cell gate (batch branch A11 rebased on port): G0, GA smoke, GS set + u7-ws-*, GRPC, GL, GM(peer_mgr_wishlist_test, SessionAltSpeedsTest, ip_cache_test; SB+TB).

| unit | status | commit |
|---|---|---|
| BUG-01 | fix b4234bc accepted; GR passed before (UAF silent): GR reworked 76292ae (test-only global_allocator counts tr_swarm frees during doomed emit; before FAILED 1 vs 0). test-only unsafe +~6 in torrent.rs (D-1712) | b4234bc 76292ae |
| BUG-43c | done: GR loadsStateFromStateFileOverflowingIdTimestamp, skipsBadBootstrapPorts (B7 log untested) | ebe76c1 |
| BUG-43d | done: GR tests_bug43d (6 failed before, 7 ok after) | c42346c |
| BUG-16c | done 4dd74b5 + 6bd1203 (sonnet): GR scheduler_window_wraps_past_midnight, is_active_minute_unrepresentable_time_is_false. B11 partial (dangling mediator needs session.rs: follow-up) | 6bd1203 |
| BUG-17 | B9 done 07e5c0b (GR session_id_alphabet_is_unbiased). B8 (sv() by value) NOT done: ripples session.rs:1878, rpc_server.rs:1542,1783, rpcimpl.rs:4535 (held by B03): part 2 after B03 lands on port | 07e5c0b |
| BUG-42 | 33c3ad4 accepted; GR is Miri-only (gate: miri ip_cache_test on port vs A11). unsafe ip_cache 14->25, webseed 91->94 (D-1711 at integration). Pending: peer_mgr.rs:2734 hunk (PM2 worker), session.rs:5268 update_addr_raw (after B03 lands, with BUG-17 part 2) | 33c3ad4 |
| FU | bf2dbb0: BUG-61 Rust fd1-closed fixed (exit 2, refuses /dev/null stdout), BUG-59 B25 order bug fixed + fixture tools/depgraph/test_assign.py; cpp paths verified d0948b2 (harness_die exit 2; harness_abort STATUS HARNESS + abort 134 as designed) | bf2dbb0 d0948b2 |
| BUG-03, BUG-02 (+BUG-42 call site, 33c3ad4 cherry-picked) | running, branch A11-BUG-03 from b4234bc | |
| BUG-47 | done: GR spawn_async_does_not_reap_foreign_child (ECHILD before); unsafe subprocess_posix 20->1 | c57408b |

Assembled: branch A11 (target/wt/A11) head 2f2de2c (15 unit commits + dedupe of D-1706/D-1710 lines). devcheck 0 (ci-logs/devcheck-A11-assemble.log).
BUG-03 1a1891c 65623b8 (GR requestOverFullyRequestedPieceDoesNotUnwrapEmptySet; provenance Miri-only). BUG-02 30c9ad7 (no GR yet: sonnet adding tests on A11-BUG-03, then cherry-pick to A11).
Gates: worker 1 GL/GRPC/GS/GA running (brief handover/a11-cell-gates.md); G0 + GM after BUG-02 tests land.
BUG-02 GR: SessionTest_a11_bug02_known_peer_from_count_after_prune (5884cfb -> A11 eeb8bd7); i8 availability clamp untested (needs 128 live peers). Gate worker 2: G0 + GM running on eeb8bd7.
port moved to 83945db (C10 integrated) while gates ran on e91c1d0-based A11: gate workers could not be stopped (TaskStop denied); plan: let them finish, rebase A11 on port, re-run G0 (+ GM if code moved). COORD holds target/heavyA1.lock + heavyA2.lock for the two gate workers (release one when each finishes).
BUG-29 started (D-1713) from 83945db: create.rs freed by C10.
Gate run 1 (pre-rebase, eeb8bd7): GL PASS (31 dht unclassified = BUG-43c port skip, expected) ci-logs/GL-A11-cell.log; GA PASS ci-logs/asan-A11-cell.log; GRPC and GS INVALID (stale daemons from cloned target/linux; GS u7-transport-mixed 17/18). Re-run GRPC (BUILD=1) + GS on fresh builds after rebase (brief updated).
BUG-29 done 563e1f4 (base 83945db): GR saveRefusesEmptyBenc, cancelMidHashIsObserved; transmission-create byte-equal (ci-logs/a11-BUG-29-create-cmp.log); unsafe makemeta 5->2. Leftover worktree target/wt/A11-BUG-29-before (remove at close).
D-637 (OWNER): skip pre-rebase G0/GM; rebase A11 on port tip (36509ac+) + BUG-29, gate once, integrate. Pre-rebase G0 found lib_regress tr_dht_020 stale vs BUG-43c (DEV tr_dht.023) -> sonnet fixer rebasing + adapting (D-1714). After the rebase A11 commits are not rewritten (track B builds on A11).
Rebased: A11 head 3fdb57f on port 36509ac (19 commits: 17 rebased + BUG-29 + D-1714 lib_regress tr_dht_020 adapt). Build rc 0, devcheck 0. upstream/.git gitfile in WT moved to /private/tmp/claude-501/upstream-gitfile.bak by the fixer.
Cell gate run 2 (3fdb57f): worker A G0+GM, worker B fresh builds + GRPC/GS/GL/GA. Logs *-A11-cell2*.
G0 on 3fdb57f FAILED (ci-logs/ci-A11-cell2.log): tests 979/0/12 (TB15 960/0/12) OK; line-check natpmp (43d), session_alt_speeds (16c), subprocess_posix (47, rewrite); 15 MISSING SAFETY (ip_cache, peer_mgr, torrent). Unsafe TOTAL 3779 vs TB15 3786; growth ip_cache, webseed, torrent -> D-1711. GM NOT RUN: miri sysroot cfg-if vendor mismatch (HK-14). Sonnet fixer on branch A11-fix (worktree target/wt/A11-fix) from 3fdb57f; then ff A11 and G0 re-run is its ci-A11-fix.log.
A11-fix 4ecbf6ea (comments/markers only + subprocess_posix declared rewritten, LEDGER last-1to1:f4c00e4; D-1711, D-1712): G0 CI PASSED ci-logs/ci-A11-fix.log 979/0/12, unsafe 3779 (TB15 3786), MISSING 0, devcheck 0.
Gate run 2 results on 3fdb57f (fresh binaries, debug 21:14:43 / release 21:14:18): GRPC ci-logs/rpc-diff-A11-cell2.log 2944/2692 identical/252 differing = TB15 (no regression; BUG-16c wrap gain not separately visible); GS 22/22 PASS swarm-A11-cell2-*.log; GL ci-logs/GL-A11-cell2.log: 31 dht (BUG-43c expected) + 3 remote `-ne -l` rc (pre-existing on port, BUG-51b D-1821; same in difftest-lib-C12-3.log); GA PASS asan-A11-cell2.log.
port moved to fa9edd61 (C16, HK-14 miri fix, UNS-22/23/25): rebase 2 + G0 (ci-A11-final.log) + GM (miri-A11-final-*) running.
Integration note: main checkout has untracked copies of A11's committed ci-logs (gr-A11-*, a11-*, fu-A11-*); all identical except gr-A11-BUG-01-{before,after}.log (older pre-rework copies). They block `git merge --ff-only` in MAIN: delete them one explicit path each before the merge.
