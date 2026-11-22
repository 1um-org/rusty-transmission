# worker 107-C98b (fixer, BUG-98 code review): UNBUILT

Branch A106-C98 (base 59d00d2a). Both heavy slots (heavyA2, heavyA3) were held; nothing was compiled or run. No target dir was created.

Commits (head a1c38472 + this handover):
- 8b11203f tests S2/S3/S4 + per-point cfg(test) holds ("drop", "apply": `LoopCore::hold_at`, `Bridge::set_hold_at_for_test`, `hold_at_test_hook`, `EvTimerHandle::ptr_for_test`); production hook calls are cfg(test) only. R98a now uses EvTimerHandle and asserts !is_running_for_test() after the final stop.
- 6adb691a S3 fix: `EvTimer::dying_` (set in EvTimerHandle::drop before its disarm; start returns when set and removes its own arm when the drop began after the check).
- 7f2bf90e S4 fix: applyChanges counts an armed entry as running (`Bridge::is_armed` -> `LoopCore::pending(id, TIMEOUT)`, both made pub(crate)).
- f7315f24 records/comments: M1 note rewording, S1, S5 (session.rs, announcer.rs, peer_mgr.rs SAFETY), F1 (Bridge::arm SAFETY + lock order), DEV timer_ev.013/.014, PLAN entry BUG-98, BUG-98-locked-lines.patch deleted.
- a1c38472 M2 pin bug95_regress.rs:92 `fn(&EvTimer, ..)`.
Production changes S3+S4: about 14 lines, no new unsafe. No item stopped.

Run plan (worktree target/wt/A106-C98, a heavy slot, PROJ=swa; apply docs/audit/batches/A106/BUG-95-locked-lines.patch uncommitted for builds, revert before commits):
1. cargo fmt in the dev container on timer_ev.rs, ev_loop.rs, bug98_regress.rs (not yet run: check line widths of the new code).
2. S3/S4 base-fail: `git checkout 8b11203f` (tests + holds, no fix); run `cargo test -p libtransmission --lib bug98` ; expect s3_ and s4_ to fail natively (S3: "the loop ran the restarted timer while the drop was past its disarm"; S4: "the timer fires on after stop() returned"). Log docs/audit/batches/A106/C98b-base-s3s4.log. Then head: all bug98 tests (R98a-d, S3, S4) pass; log C98b-head-bug98.log.
3. Head filters: timer, ev_loop, bug95, bug83, port02c, rw31f, ip_cache (logs C98b-head-*.log).
4. Miri: `scripts/miri.sh` form, SB and MIRI_TREE=1, MIRI_ONLY on the bug98 tests (tests::bug98_regress::*, 6 tests). S3 and S4 use unsafe in the test file (raw timer pointer, SAFETY lines given); expect them clean at head.
5. fmt rc 0, line-check rc 0, devcheck rc 0, scripts/count-unsafe.sh: production expected 2304 (no increase; tests gain 2 unsafe in bug98_regress.rs).
6. Watch points: (a) EvTimer::start's post-arm `bridge.disarm` runs on L inside the callback: free_event does not wait on the same thread (wait_not_running checks the thread id); (b) the S3 test depends on the helper's 100 ms sleep to be inside the drop's disarm wait (a false pass on base is possible only if M has not entered drop in 100 ms); (c) S4 relies on a 1 ms repeating fire during the hold; (d) the DEV row line numbers (137, 214-226, 444, 483; 318-330, 620) were taken before fmt: re-check after fmt.
