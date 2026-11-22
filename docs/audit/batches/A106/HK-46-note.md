applied on A106-RB a85b093d1 (HK-46-locked-lines.patch, git apply)

# HK-46 note: `verified_mutex_` held across `tr_torrentNew` (worker 110-H46; written, not run)

Branch A106-H46 (on A106-J1, form B, f351551d). Ruling: D-19065 and target/sched/a109-notes.txt ("HK-46 ... fix this cell, D-647 grant after rebase, patch file applied for all runs from now").

## What the mutex protects
`verified_mutex_` guards `verified_` (the list of torrents whose verify finished) and is the mutex of `verified_cv_`. It protects two things: (1) the snapshot `n_previously_verified = size(verified_)` against a callback appending between the snapshot and the wait; (2) no lost wakeup: `wait_for(lock, 20s, stop_waiting)` checks `stop_waiting` first and releases the lock atomically as it parks, so a push + `notify_one` by the verify-done callback cannot fall between the check and the park. Neither needs the lock to be held while the add runs.

## Upstream lines (upstream/tests/libtransmission/test-fixtures.h)
```
356:        auto verified_lock = std::unique_lock(verified_mutex_);
357:        auto const n_previously_verified = std::size(verified_);
359:        ctor->set_verify_done_callback(
360:            [this](tr_torrent* const tor)
361:            {
362:                auto lambda_verified_lock = std::lock_guard{ verified_mutex_ };
363:                verified_.emplace_back(tor);
364:                verified_cv_.notify_one();
365:            });
366:
367:        auto* const tor = tr_torrentNew(ctor, nullptr);
368:        auto const stop_waiting = [this, tor, n_previously_verified]() { ... verified_.back() == tor; };
374:        verified_cv_.wait_for(verified_lock, 20s, stop_waiting);
```
(`blockingTorrentVerify`, :479-487, has the same shape around `tr_torrentVerify`.)
UPSTREAM: yes, upstream holds `verified_mutex_` across `tr_torrentNew` too. It cannot deadlock there because upstream's `tr_torrentNew` runs on the caller's thread (no wait for the session thread). The hold becomes a hang only through form B. So this is a deviation of the fixture caused by our form B, recorded as DEV test_fixtures.019 (018 is taken on B103-17); not an upstream bug.

## The fix (docs/audit/batches/A106/HK-46-locked-lines.patch, commit d4bb8952)
Smallest form: the lock is held only for the snapshot and taken again just before the wait.
- hunk 1, `test_fixtures.rs` @@ -722 (lines 725-727 of the base): `let verified_lock = verify_lock(&notifier);` is dropped; `n_previously_verified` is read as `verify_lock(&notifier).len()` (the guard ends at the semicolon); a `[deviation: test_fixtures.019]` line is added.
- hunk 2, @@ -748 (line 751 of the base): `let verified_lock = verify_lock(&notifier);` is inserted after `EXPECT_NE!(null, tor)` and before `verify_wait`.
Why it stays correct: the callback may push before `verify_wait` is entered (even before `tr_torrentNew` returns); `wait_timeout_while` checks the predicate first under the re-taken lock, so that push is seen (`size > n && back() == tor`). A push by a callback of another torrent queued ahead only raises the size; `back() == tor` still decides. `blockingTorrentVerify` (:973) is untouched: `tr_torrentVerify` is not an add and does not wait for the session thread (not run here; to be re-checked by whoever runs the verify path under form B).

## Why the hang is deterministic (tests/hk46_regress.rs)
Test: add torrent 1 through the fixture; queue on the session thread a closure C (the late verify-done callback: lock, push, notify); add torrent 2 through the fixture. C parks the session thread, polling `try_lock` of the notifier mutex, until it sees the mutex held by another thread (or 5 s pass), and then does its `lock()`.
- Queue order is fixed by construction: C is queued before the second add starts, the add is posted behind it.
- Unfixed fixture: the fixture takes the mutex before it posts the add and keeps it until `tr_torrentNew` returns, which needs the add, which is behind C. So the mutex stays held; C sees it held within 1 ms, then blocks in `lock()` forever; the add never runs; the fixture never returns. A deadlock cycle, no timing window: the test hangs (no 20 s `verify_wait` timeout either: it is only reached after `tr_torrentNew`).
- Fixed fixture: the mutex is free during the add; C's `lock()` succeeds (at the latest after the 5 s bound), the add runs, the verify finishes, the test passes (about 5 s, since C normally misses the short snapshot hold and waits out the bound).
The run uses an outer `timeout`; see HK-46-run-plan.md.

## Applying (D-647 grant)
`test_fixtures.rs` is a track-B file. The patch is applied uncommitted in the worktree of every A106 run from now on (`git apply docs/audit/batches/A106/HK-46-locked-lines.patch`), never committed by cell A106 and never part of an A106 commit; it is committed with the rebase onto the test cell (D-647 grant after the rebase), where the DEV row test_fixtures.019 travels with it (the row is already on this branch).
The test file hk46_regress.rs and its `pub mod hk46_regress;` line in tests/mod.rs are new files/lines, committed here.

## Not run
No build, no container in this task. The test was only `rustfmt --edition 2021 --check`ed; it has not been compiled. A compile error in the new file is possible (imports, `tr_error::new`, `TR_FORCE`, `this.session_`); the run plan names it as the first check.
