# BUG-64 torrent stays stopped after a verify issued right after completion

Record: D-2302. Fixer note: docs/audit/batches/TB17/BUG-64-fixer-note.md (commit bbd4197). Found by BUG-62 (swarm step 9).

## Change
- torrent.rs set_location_in_session_thread (5004, 5023, 5071): a verify pending before the move is queued again after a successful move, so on_verify_done restarts the torrent. start_when_stable_ is untouched. DEV torrent.581.
- Upstream has the same abort-without-restart (upstream/libtransmission/torrent.cc:1113 verify_remove in set_location_in_session_thread; on_verify_done restarts only when !aborted, torrent.cc ~1700). Deliberate deviation.

## Test (crates/libtransmission/src/tests/tb17_regress.rs)
- SessionTest_tb17Bug64VerifyAbortedByMoveRestartsTorrent (GR): fails on the parent (torrent stays stopped, 11 s), passes after.
- Logs: ci-logs/gr-TB17-BUG-64-before.log (0 passed, 1 failed), ci-logs/gr-TB17-BUG-64-after.log (1 passed).

## Records
- DEVIATIONS: torrent.581 (new row).
- UPSTREAM_BUGS: "Fixed in audit (BUG-64)" note.
- DECISIONS: D-2302.
