# COORD 7 handover (track C, B04a: BUG-46, BUG-50a) — wave done

State: both units closed and integrated on `port`. Worktrees target/wt/BUG-46, target/wt/BUG-50a and their branches removed. target/sched/inflight-C.txt cleared. No locks held. D- block D-1300..D-1399: used D-1300 (BUG-46), D-1310 (BUG-50a); next free D-1301 / D-1311.

Done:
- BUG-46 observable rewrite: 4f19c83..d334f3b + logs 10beac5. Rc/Weak handles, snapshot emit, observable.rs 0 unsafe, new_move/operator_move_assign deleted. GR tests observable::tests::{observable_self_drop_during_emit, observable_move_then_drop_tag, observable_first_removes_second_during_emit} (before: 2 SIGTRAP, ci-logs/gr-audit-BUG-46-before.log; after 3/3). Miri SB+TB clean (ci-logs/miri-audit-BUG-46.log). G0 839/0/14 (ci-logs/ci-audit-BUG-46.log), GS 15/15 PASS (ci-logs/swarm-audit-BUG-46.console, PROJ=swc). Review: docs/audit/batches/B04/BUG-46-review.md. Known limit recorded (DEV observable.007, D-1300): re-entrant emit of the same observable panics (no caller does it).
- BUG-50a shim API: f79818f..e011454 + logs a8d2f8f, 5a87c21. &CStr/&[u8] APIs (tr_strbuf *__3, std_locale CString, tr_locale_set_global, gtest CharPtr, tr_getopt slices, tr_option &'static [u8], usage via bprint!), c_stdio_write private, moved-from strbuf re-terminated, getopt_test bounds. GR StrbufTest.movedFromStaysNulTerminated (ci-logs/gr-audit-BUG-50a-{before,after}.log; "before" = new tree minus the two ensure_sz lines, since the old API no longer compiles with the test). Usage of 5 binaries byte-identical (ci-logs/usage-audit-BUG-50a.log). New DEV remote.652. No module's unsafe grows.
- B04a batch gate (D-626): G0 on e011454 842/0/14, devcheck 0, unsafe TOTAL 3810 (ci-logs/ci-audit-B04a.log); GL identical to baseline 580/577/3 known (ci-logs/difftest-lib-audit-B04a-tip.log).

Next (not this track's wave): B04b/B04c per handover/schedule.md §2 (BUG-15b W, BUG-31 W, then BUG-34, 16a, 08), then GDC B04. BUG-51a/b, BUG-52 (B10) build on BUG-50a's new tr_getopt API (`tr_getopt(&[u8], &[&CStr], &[tr_option], ..)`, mains take `&[&CStr]`).

Gotchas:
- swarm PROJ must be lowercase (`swC` failed; use `swc`).
- scripts/miri.sh default filter does not select `observable::tests`; the worker ran cargo +nightly miri directly.
- A worker once committed to port then moved port back with update-ref (own commit only, nothing lost; reflog port@{2..3}); later briefs forbid reset/update-ref on port.
- difftest-lib in a fresh worktree needs a populated upstream/ (copy, never commit).
- Haiku ran out on BUG-50a's compile ripple (~30 test call sites); sonnet finished it. Worktree target/wt/BUG-50a-base was a leftover from that and is removed.
- Worker toolkit for track C: target/sched/c-toolkit.md (heavy lock target/heavyC.lock, WAITING, D-625 records).
