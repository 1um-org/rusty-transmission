# HK-46 run plan (worker 110-H46; written, not run)

Branch A106-H46 = A106-J1 + this unit's commits. Container only (heavy slot named by the COORD; one build dir; D-19043). Image and mounts as `scripts/dev.sh` (rusty-transmission/dev:latest, repo mounted at /w, CARGO_TARGET_DIR=/w/target/linux), project swa. Gate runs need upstream/: `rsync -a --exclude=.git /Users/amartins/Desktop/1um/rusty-transmission/upstream/ <worktree>/upstream/` (RULEBOOK-OPS).

Patches (all applied uncommitted, from the worktree root, in this order, only those that `git apply --check` accepts and that the build needs): `docs/audit/batches/A106/BUG-95-locked-lines.patch`, `S4-locked-lines.patch`, `RW-19d-locked-lines.patch` (compile of the lib tests on the J1 base; the COORD knows which of them the base needs), then for the HEAD run `HK-46-locked-lines.patch`. Order of HK-46 vs the other three is free: it touches test_fixtures.rs lines 722-753 only (the worker did not re-check the apply of the other three together with it).

## Container command form
Same form as the other A106 container runs: `scripts/dev.sh <command>` run from the worktree root in the foreground (Bash timeout up to 600000 ms).

## Base (no HK-46 patch): expected HANG, killed by the outer timeout
```
scripts/dev.sh timeout 150 cargo test -p libtransmission --lib hk46_verify_done_queued_between_two_adds -- --test-threads=1 --nocapture
```
First `cargo build`/test compile finishes (so the timer does not count compile time): run `scripts/dev.sh cargo test -p libtransmission --lib --no-run` once beforehand. Expected: no `test ... ok` line, rc 124 (timeout kills cargo). Record rc and the log (docs/audit/batches/A106/HK-46-base-hang.log). If it passes on the base, the test is wrong: report.

## Head (with HK-46-locked-lines.patch): expected PASS
```
scripts/dev.sh timeout 150 cargo test -p libtransmission --lib hk46_verify_done_queued_between_two_adds -- --test-threads=1 --nocapture
```
Expected: `test tests::hk46_regress::SessionTest_hk46_verify_done_queued_between_two_adds ... ok`, rc 0, about 5-8 s. Log: HK-46-head-pass.log.

## Other tests of the touched fixture (head)
```
scripts/dev.sh timeout 600 cargo test -p libtransmission --lib rw29_ -- --test-threads=1
scripts/dev.sh timeout 600 cargo test -p libtransmission --lib rename_test -- --test-threads=1
```
(rw29_regress.rs tests the verify notifier; rename_test.rs calls createTorrentAndWaitForVerifyDone.)

## If the test does not compile
First suspects: `tr_error::new()` import (crate::error), `TR_FORCE` (crate::torrent_ctor / transmission), `this.session_` visibility (pub(crate)), `c_sv`/`cs` in test_fixtures. Fix in hk46_regress.rs only.
