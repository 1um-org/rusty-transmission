# BUG-64 fixer note (TB17-T)

## Cause
`tr_torrentVerify` stops a running torrent (`stop_now`) and leaves the restart to the verify-done step
(`tr_torrent__VerifyMediator::on_verify_done`: `if start_when_stable_ -> start()`), which runs only when the verify FINISHED (`!aborted`).
A torrent that completes by download is moved out of the incomplete dir by `recheck_completeness` -> `set_location` ->
`set_location_in_session_thread`, which calls `session->verify_remove(this)` ("ensure the files are all closed and idle before moving").
`verify_remove` aborts a queued or running verify (`on_verify_done(aborted=true)`), nothing queues it again, and the torrent that the
verify had stopped stays stopped with no error. Seen by BUG-62 (swarm step 9: verify issued right after completion; the docker daemon
runs with `incomplete-dir-enabled: true`, `docker/daemon/entrypoint.sh:37`). Upstream has the same code (upstream bug).

## Fix
`torrent.rs` `set_location_in_session_thread`: remember whether a verify was pending (`verify_state_ != None`) before the `verify_remove`;
after a successful move (`ok`, not deleting) call `tr_torrentVerify(this)` again, so the verify runs on the new location and its done step
restarts the torrent (`start_when_stable_` is untouched, so a user stop still wins). Anchor `[deviation: torrent.581]`
(3 places). No `unsafe` added (torrent.rs 327 -> 324 with BUG-10).

## Test (crates/libtransmission/src/tests/tb17_regress.rs)
`SessionTest_tb17Bug64VerifyAbortedByMoveRestartsTorrent`: running complete torrent; in one session-thread step `tr_torrentVerify` then
`set_location_in_session_thread(newdir, true)` (the verify's first piece sleeps 100 ms, so it is still pending); the torrent must be running again
within 10 s. FAILS on the parent (stays stopped, 11 s), PASSES after.
Logs: `ci-logs/gr-TB17-BUG-64-before.log`, `ci-logs/gr-TB17-BUG-64-after.log`.
Module tests (completion torrent verify move rename remove resume session_test tb17): 138 passed; clippy -D warnings, fmt, line-check clean.

## DEV rows needed
torrent.581 (set_location_in_session_thread re-queues a verify aborted by the move). UPSTREAM_BUGS: upstream bug (aborted verify never restarts the torrent).
