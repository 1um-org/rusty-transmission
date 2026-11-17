# BUG-63 G0 tests time out under load (TB15, D-2102)

## Cause
Not a slow verify. Under load the verify never starts: `tr_torrent::on_metainfo_completed` (torrent.rs:876) skips `tr_torrentVerify` when `is_new_torrent_a_seed()` (torrent.rs:819) holds, i.e. every file's mtime second is older than `date_added_`. The fixture writes its files one byte per syscall (~1 s per MiB, more under load), so the clock can tick between the last write and `tr_torrentNew`. The verify-done wait in `createTorrentAndWaitForVerifyDone` then expires after 20 s. The same race exists upstream (tests/libtransmission/test-fixtures.h:438, torrent.cc:876); see UB-test_fixtures-001.

## Fix
tests/test_fixtures.rs (zeroTorrentInit, after each file is closed): the mtime is set one hour ahead, so the verify always runs. Anchor `[deviation: test_fixtures.014]` at line 876; DEV row `test_fixtures.014`. Test-only change; the 20 s limit is unchanged (the limit is not the defect).

## Records
- DEVIATIONS.md: DEV test_fixtures.014
- UPSTREAM_BUGS.md: UB-test_fixtures-001 (fixed in audit, test harness only)
- DECISIONS.md: D-2102
- LEDGER.csv: no row (no source file translated)

## Tests and evidence
- GR (reproduced load: 8 concurrent runs of RpcTest_idAsync, SessionTest_cacheTrimSurvivesMissingTorrent and P6UcInoutTest_truncated_file_read_reports_error in `docker run --cpus=1`): before 5/8 timeouts (ci-logs/gr-TB15-BUG-63-before.log), after 0/8 (ci-logs/gr-TB15-BUG-63-after.log).
- Full `cargo test -p libtransmission --lib` on the fix: see fixer note; clippy, fmt and line-check clean.
- Fixer note: docs/audit/batches/TB15/BUG-63-fixer-note.md
