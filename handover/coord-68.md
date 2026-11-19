# COORD 68 handover (track A, cell A68: repair full ASan on `port`)

## State
- Integrated on `port` at 11692ea6 (fast-forward from cf912ccc, under target/port.lock; verify.lock left alone per D-692). Co-author check empty.
- Units: BUG-74 2ca3dcb8, BUG-75 7fad5ac5 (+ BUG-75c 684433b8 allow row, f41f5529 record), BUG-76 0223f281, BUG-77 e63d6598, HK-18 e3aaac0e, gate 11692ea6. Records D-7410, D-7420, D-7421, D-7430, D-7440, D-7450, D-7490; PLAN-units-bugs BUG-74..77, PLAN-units-hk HK-18.
- Gate on f41f5529 (D-7490): G0 ci-logs/ci-A68f.log CI PASSED 1418/0/12 (base 1417/0/12), unsafe 2063 = base; GPe, GL equal to V66; GS 51/51 PASS; full ASan ci-logs/asan-A68f-full.log rc 123, 146/147 groups pass. The only failure is natpmp_mock_gateway_transcript in group libtransmission:non-lib (BUG-78, below). Before the cell: rc 123 with 41 failing groups.

## Done
- BUG-74: peer_io.rs try_read tests `utp_io` before reading the io (TCP heap-use-after-free from UNS-09a). Pinned by the existing ASan test p6_ub_peer_io_001_*. No test can fail without ASan, because the bad read's value is discarded, and Miri cannot run that test (FFI).
- BUG-75: the ip_cache done closure releases its Weak on the run path (leak from UNS-14 part 2, a0a479e6). Test run_done_closure_releases_weak_handle fails without ASan. The intentional unrun-leak test moved to ip_cache::uns14_unrun_leak_tests, with allow rows for groups `ip_cache` and `libtransmission:non-lib`.
- BUG-76: test-only. bug40_regress releases the unrun state after its assertion. Production leaks only on the paths upstream also leaks (shutdown deadline, web_ None, queue torn down at close); opus confirmed this against announcer-http.cc.
- BUG-77: ClockPin pins the global clock for the bug25 and rw21 tests and on drop sets the real time (never an older one). Evidence: 30/30 runs under ASan with the full binary filtered to `announcer_udp`, and 30/30 with `announcer_udp::bug25_tests`.
- HK-18: u8 speed measurement is aligned to whole 500 ms ticks (both daemons burst once per tick). Tolerance tightened on the numbers: compare 0.05, absolute 0.95..1.05. Runs: 10/10 u8-speed-down and 5/5 u8-speed-up, min margin 0.041; u8-speed-up was affected too.

## Reviewers: how did it pass its original gate?
- BUG-74: A52 (D-5800/D-5890) gates were G0, GPe, GS and Miri, with no ASan. The pinning test fails only under ASan, and Miri stops at FFI. The one-line review missed that the rewrite changed evaluation order.
- BUG-75: C58 gates (D-6450) were G0, GL, GRPC and GK, with no ASan. The part-2 test checked only unrun counts.
- BUG-76: B54 (D-6090) had no ASan run.
- BUG-77: B57 ran tests serially and bug25 sorted first. B60's fix added the lock (it serializes but does not reset the clock), and its evidence was the narrow filter where bug25 usually got the lock first. Neither had an ASan run.
- HK-18: U8 (D-174) passed on 2 runs by chance (gaps 0.087 and 0.069 against a 0.10 tolerance were never compared).
- Same defect elsewhere: none found for BUG-74, BUG-75 or BUG-76 (all LeakUnrun sites release on run). u8-speed-up was fixed through the shared `measure`.

## Next (for the OWNER)
- BUG-78 (COORD 63, session.rs): SessionTest::SetUp calls tr_sessionInit without global_state_lock; log writes at session.rs:4914, :5245 and :5340 cut the natpmp transcript. It fails deterministically when any SessionTest module runs in parallel in the whole-lib ASan group (about 26 modules 2/2; natpmp alone 10/10 passes). This is the last thing between full ASan and rc 0. Test-only alternative: SetUp under global_state_lock in tests/test_fixtures.rs, which serializes session starts. OWNER's call.
- Findings:
  - scripts/asan-leaks.py classes allocations under /tests/ as harness, which can hide leaks in test code.
  - The asan.sh `libtransmission:non-lib` selection (`--bins --tests`) re-runs the whole lib executable in parallel. Lib isolation races show only there.
  - peer_io did_write_wrapper front().unwrap() after did_write_ is latent (unreachable today; note for RW-14/15).
- B65 (ip_cache.rs, announcer_http.rs, announcer_udp.rs, tests/ip_cache_test.rs, tests/bug40_regress.rs) and A63 rebase onto 11692ea6.

## Gotchas
- A worktree has an empty upstream/, so run cargo and ASan in the container with $MAIN/upstream mounted read-only (form in target/sched/a68-toolkit.md).
- asan.sh rewrites the tracked ci-logs/asan-p4.log; restore it after each run. The main checkout's copy was already modified before this cell, not by A68.

## Clean-up
- Removed worktrees target/wt/A68, A68-74, A68-75, A68-7677, A68-HK18 (and the A68 build dir).
- Deleted branches: A68 (11692ea6), A68-74 (1403302f), A68-75 (407e2261), A68-7677 (f6ae6fcb), A68-HK18 (277aaa4c). Their content is on port.
- No copy roots, containers or locks left. The swa compose project is down.
- Free disk: 82 GiB before, 83 GiB after.
