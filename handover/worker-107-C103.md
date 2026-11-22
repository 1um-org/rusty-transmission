# Worker 107-C103 handover (BUG-103 fixer; COORD 107, cell A106)

State: branch A106-C103 on top of 18a879c2, worktree target/wt/A106-C103 (build dir removed at the end). Heavy slot target/heavyA2.lock released.

Commits: test (hook + tests/bug103_regress.rs + one appended line in tests/mod.rs), fix (session.rs), records (DEVIATIONS session.627, UPSTREAM_BUGS UB-session-555, PLAN-units-bugs BUG-103, BUG-103-note.md), logs (docs/audit/batches/A106/C103-*). Ids are on the branch: `git log 18a879c2..A106-C103 --oneline`.

Fix: the session lock (recursive) over each read of `torrents_` in the save and queue timers: `count_queue_free_slots` (walk), `on_queue_timer` (candidate vector, and each by-id lookup around `tr_torrentStartNow`), `on_save_timer` (snapshot, `to_file`). 0 new unsafe blocks in production (session.rs 290 -> 290); tests +4.

Test: three bug103 tests park the timer inside its walk (cfg(test) `bug103_hook(site, table)`), add 10 torrents from the test thread, then release. Base: ASan heap-use-after-free in all three; head: pass.

Builds need BUG-95, S4 and RW-19d locked-lines patches applied uncommitted (docs/audit/batches/A106/*-locked-lines.patch); they were reverted before each commit.

Notes for COORD:
- tests/mod.rs got one appended line (`pub mod bug103_regress;`) although the task did not name it (track B holds that file): needed to register the test; rebase conflict is an append at the end.
- DEV session.627 and UB-session-555 are the "next free" ids on this branch; another branch may take the same ids (session.626 exists on A106-C100/C102; UB-session-553/554 exist on port).
- Residual, not fixed (out of the timer paths): `onAdvertisedPeerPortChanged` snapshot (session.rs ~5814) and the close-path `get_all`/`to_file` also read `torrents_` without the lock; see BUG-103-note.md.
- Test hook is per table address and tests take a static turn lock, so the three tests do not interfere in one process.
