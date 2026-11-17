# BUG-63 fixer note (TB15)

## Cause (not load-dependent verify slowness)
The "20 s verify timeout" is not a slow verify. Under load the verify never starts, so the verify-done callback that
`createTorrentAndWaitForVerifyDone` waits for never fires.
- `tr_torrent::on_metainfo_completed` (torrent.rs:4605-4608) calls `tr_torrentVerify` only if
  `!is_new_torrent_a_seed()` (or full verify mode); otherwise it does `completion_.set_has_all()` and no verify runs.
- `is_new_torrent_a_seed` (torrent.rs:4551) returns true when every file's `last_modified_at` (whole seconds) is
  older than `date_added_` (seconds). Same code upstream.
- `zeroTorrentInit` (test_fixtures.rs ~830-880) writes the files one byte per syscall (~1 s per MiB, more under load), then
  calls `tr_torrentNew`. If the wall clock crosses a second boundary between the last write and `date_added_ = now`, the
  torrent counts as a seed, no verify is queued and the wait times out. The wait itself is fine: the shim Condvar
  (shim/conc.rs:119-188) reads its generation under the lock, so no wakeup is lost.
Evidence: at the timeout the process had the session thread idle in epoll_pwait, no busy thread, torrent
`verify_progress()==None` (no piece ever checked) and `is_running()==false`. Successful waits take 2-100 ms
(0.3 cpu: 1.7-3 ms per verify), so the result is bimodal (ms or never), not a long tail. 20 s is not the defect.
Upstream test-fixtures.h has the same latent race; it is rarer there only because upstream writes the files faster.

## Fix (test design, test_fixtures.rs only)
After each fixture file is closed, its mtime is set one hour ahead ([deviation: test_fixtures.014], line 876), so
"modified after it was added" always holds and the verify always runs. Limit and wait unchanged.
Behaviour change needing a DEV row: test_fixtures.014 (fixture-only; files get a future mtime).

## Evidence (GR = reproduced load)
Load: 8 processes of the three tests at once in one `docker run --cpus=1` (ci-logs/*.log made by running target/par.sh-like loop; test binary, 20 s limit).
- before (parent f95237b): 5 of 8 processes hit "verify did not finish in 20 s" (RpcTest_idAsync x4, SessionTest_cacheTrimSurvivesMissingTorrent x1); 3 of 8 passed. ci-logs/gr-TB15-BUG-63-before.log
- after: 8 of 8 passed, 0 timeouts. ci-logs/gr-TB15-BUG-63-after.log
- Single test, 0.3 cpus: verify wait 1.7-3 ms per torrent; whole idAsync 15-17 s (the byte-wise file writes), 4 cpus: 4 s.
- Normal: full `cargo test -p libtransmission --lib`: 852 passed, 0 failed, 12 ignored.
- clippy -D warnings, fmt --check, line-check (test_fixtures.rs): clean. unsafe count test_fixtures.rs: port 45, branch 45.
Not fixed (outside my files, optional): byte-wise 1-byte writes make the fixture slow (~1 s/MiB); a buffered write would make the race window smaller still.
