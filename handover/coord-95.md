# COORD 95 handover (track A, cell A95 = RW-19b wave 2 + BUG-88 + BUG-92, D-10100..D-10199), 2026-11-21

## State
- Landed by COORD 95 (job 1): **A88** on port ecd96f98, **A92** wave 1 on port 5bd041dc. Their worktrees and branches were removed. The 67 A88g logs were moved to ci-logs/A88-pre-integration-untracked/.
- **A95 GATED, NOT LANDED.** Branch `A95-gate`: gated code **56aa9951**, records head = this handover commit. Worktree target/wt/A95-gate keeps its build dir (9.5G) until landing. Stacked on B95g bef0bea9 (code f66788dc). Record: docs/audit/batches/A95/GATE.md. Track C (COORD 97, C97) stacks on the A95-gate tip.
- Chain below A95 that is not on port yet: B94 -> C90 -> B95. A95 lands after B95, in the D-19034 form (OWNER): no re-run if port's code equals bef0bea9's code, apart from crates/daemon/tests/rw31e_daemon.rs (D-19047 pt 4). If B95's code changes: rebase and re-run only what the change touches.
- D-ids used: D-10100..D-10105. Next free: D-10106.
- For COORD 98: the OWNER accepted the gate (gated code 56aa9951, records head 166a6c99). F1 has home HK-29. F2 is the new unit HK-34 (test-names pairing; track B). B95 is not on port yet. Track C (C97, gate commit d88ae31f) is stacked on code equal to 79a13d46 (= 56aa9951's code) and owns the rpcimpl.rs places and test files listed under "Next".
- Must stay until A95 lands: worktree target/wt/A95-gate (build dir 9.5G: delete `target/wt/A95-gate/target` once landed, or earlier if disk is short; landing needs no build), branch A95-gate, and the branches listed in step 4 below (deleted after landing).

## Landing A95 (after B95 is on port)
1. In target/wt/A95-gate run `git rebase --onto port bef0bea9 A95-gate` (if B95 landed rebased, `--onto` from bef0bea9 replays only A95's commits). Append conflicts in records and tests/mod.rs: keep both sides. Check duplicate D/DEV ids; the pre-existing duplicate `DEV shim.` is not ours.
2. `git diff --stat 56aa9951 A95-gate -- crates scripts tools vendor Cargo.toml Cargo.lock` must be empty, or show rw31e_daemon.rs only. Then fmt, devcheck, count-unsafe.
3. Under target/port.lock: co-author grep empty, no conflict markers or stray `>` lines, no duplicate D-number, then `git merge --ff-only A95-gate`.
4. Clean-up after landing: `git worktree remove` target/wt/A95-gate (check status first). Delete the branches, one `git branch -D` each: A95-gate, A95-RW (25d12699), A95-B88 (82848dbc), A95-D (166ecb9d), A95-RS5 (14656f7f), A95-RS6 (656c08df), A95-RS7a (32040efe), A95-RS7b (3db8f729), A95-RS7c (75030944), A95-RS7d (3fca2c99), A95-RS7e (fb3ccdc2), A95-gate2 (93e1821f). All of their content is on A95-gate, rebased or cherry-picked. Clear the A95 lines of target/sched/inflight-A.txt.

## Done (notes and reviews in docs/audit/batches/A95/)
- BUG-88 (D-10101): upstream drops the write too (verdict b). The error is set in get_fd's found branch, and the read side is kept. Records: UB-inout-002, DEV inout.014.
- RW-19b S5 item 30 (+3); item 16 closed with it (D-10102). S6 items 15/15b (+5; upstream set_metainfo restored as a raw receiver, D-10103).
- S7 design addendum r1-r3, with 3 reviews and a closure check (RW-19b-S7-design*.md). OWNER rulings D-19050 (form B, bool start_torrents, BUG-91, BUG-92) and the S7e ruling E1.
- S7a +1, S7b +5, S7c +4 (tr_torrentRemove raw; 63 test call lines), S7d +6 (Start/StartNow raw; BUG-92 fixed: re-find by id; same bug in upstream, UB-rpcimpl-start-001), S7e +6 (E1, files-wanted). Each stage had an opus review, and every finding is applied.
- Production unsafe 1164 -> 1194 (+30, all booked). Gate: G0 2153/0/13, ASan rc 0 with 204 groups, Miri 4/4, loops 90/0, GPe/GRPC/GS equal to base.

## Next (wave 3, RW-19b; design r3 docs/audit/batches/A92/RW-19b-design.md sec. 3.6, 3.7, 5 rows 8-9)
- **S8**: items 27, 28, 26d, CL, the read-path flush error, and the S2 own-path error frames (torrent.rs stop_now / tr_torrentRemoveInSessionThread frames). Plus the rests homed here (D-10105): `stop_mut` (inout.rs caller), `do_idle_work`, and the `init_files_wanted` drain that re-resolves through the table under the caller's protector (S7e review F1; callers torrent_ctor.rs:699/701, resume.rs:236/237). Budget 0..+2 plus the rests; needs a stage design addendum and a review first (plan/execute executor). BUG-88 already changed inout.rs get_fd; re-locate lines.
- **S9**: webseed peer handle (closes UNS-06b item (d)); webseed.rs, peer_mgr.rs, tests rw10_webseed_golden.rs, bug72_regress.rs. Budget 0..+2.
- BUG-91 (unlocked `registration()` table read off the session thread): wave 3, plan entry in docs/audit/PLAN-units-bugs.md.
- DC-02 candidate: the uncalled `set_files_wanted` (OWNER S7e ruling).
- **Track C owns these places (OWNER, C97); wave 3 stays out of them and asks the OWNER first if it needs one:** rpcimpl.rs at bef0bea9: Pending struct and its session pointer uses (~203-232), AssertSend at torrentRenamePath (~1255-1300), the add-by-URL owned_done wrap (~1575-1595), owned_done (~2223-2236), the tr_rpc_idle_data literal (~2270-2280), the batch closure (~2314-2340). Also the capture type in tests rpc_test.rs, bug85_regress.rs, bug86_regress.rs, phase6_regress.rs, rs06_rpcimpl_golden.rs, rs07b_sitename_golden.rs, rs07b_trackerstats_golden.rs, rw18_regress.rs, rw22_regress.rs, uns18_regress.rs. rpc_server.rs, timer_ev.rs and crates/daemon/* are not track A's.
- Track B (B95) holds session.rs 2955-2975, 3715-3725, 4864-4990, 7695-7715, 8290-8360; B94 holds session.rs ~4525-4590 and the peer_io.rs hunks (893, 895, 956, 957, ~1140-1160, ~1690-1785).

## Gotchas
- Stage pattern that worked: an opus coder on A95-RW with an opus review in its own worktree at the stage commit, running in parallel with the next stage's coder. Review fixes went to the next coder as its task 1; the review commits were cherry-picked onto the wave branch.
- Reviews caught real issues: a removed upstream function (S6), the S7e by-id form being unsound (S7e went from +2 to +7), and SAFETY texts that were not true. Keep a separate opus review per stage.
- tests::*_regress groups carry the accepted `LEAK(harness)` class in asan.sh (gtest::begin). A targeted ASan run reports it with rc 1; that is not a new leak.
- scripts/test-names.py can mis-file a test when cargo interleaves `Running` headers (GATE.md F2).
- The Miri first run hit a build race (HK-29 class) and passed on re-run (GATE.md F1).
- Workers still slip: `for` loops (not refused) and a relative-path `rm -f`. Say "no loops at all" in bold.
- DEV id clash risk with track B: S7d used session.614 because B95 holds session.613.

## Free disk
- Start 63 GiB. Before the clean-up 66 GiB. After the clean-up 84 GiB: the A95-gate2 and A95-RW worktrees are removed, and the A95-gate build dir is deleted. Only the A95-gate worktree, with no build dir, stays. No swa containers, heavy locks released.
