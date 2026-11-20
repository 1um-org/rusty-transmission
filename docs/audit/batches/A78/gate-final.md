# A78 final gate (branch A78 head 3168eb46 = A78 + A78P + merge of port e0fc64f5 with B79)
Date 2026-11-20, GATE WORKER 78-G3, COORD 78. Heavy slots: heavyA2 (fmt and G0 ci) and heavyA3 (full ASan), each released after its .rc existed. No code changed, no merge or rebase.

## Step 1: fmt
`cargo fmt --all --check` in the dev container (scripts/dev.sh): rc 0. Disk before: 89 GiB free on / (df -h /, 15 GiB used of 460 GiB total).

## Step 2: runs (uptime at start / end)
- Start 08:57 load 4.18 3.34 2.79. End 09:09 load 21.12 16.98 11.13 (ASan and CI ran concurrently).
- G0 `scripts/ci.sh` -> ci-logs/ci-A78f.log, ci-logs/ci-A78f.log.rc = 0, "CI PASSED".
- Full ASan `scripts/asan.sh test` -> ci-logs/asan-A78f-full.log, ci-logs/asan-A78f-full.log.rc = 0.
- Unsafe `scripts/count-unsafe.sh` -> ci-logs/unsafe-A78f.log, rc 0.

## Step 3: G0 test results
- Sum over all 65 `test result:` lines in ci-A78f.log: 1530 passed / 0 failed / 12 ignored. Base ci-logs/ci-B79-G0b.log: 1514 / 0 / 12.
- Expected: 1514 + 3 (rw15d_regress) + 5 (rw22_regress) + 1 (uns18_regress) + 1 (bug85_regress) + 6 (p02b_natpmp_regress) = 1530. Matches exactly.
- New test names (in A78f, not in base by `... ok` string):
  - rw15d_regress: SessionTest_rw15d_facade_reads_after_bitfield, SessionTest_rw15d_got_port_duplicate_connection_disconnects_one, SessionTest_rw15d_pulse_timeout_rerequests_in_same_pulse
  - rw22_regress: Rw22Test_GoldenDispatch, Rw22Test_GoldenSession, Rw22Test_GoldenTorrent, Rw22Test_GoldenTorrentGetKeySet, Rw22Test_GoldenTorrentGetRecentlyActive
  - uns18_regress: Uns18Test_GoldenTorrentAdd
  - bug85_regress: Bug85Test_GroupSetSpeedLimitWrap
  - p02b_natpmp_regress: natpmp_bad_version_opcode_and_unexpected_type, natpmp_invalid_protocol_is_refused, natpmp_mapping_reply_for_another_private_port_is_ignored, natpmpc_add_mapping_flow, natpmpc_public_address_flow, natpmpc_server_result_codes_and_messages
- Base test names missing from ci-A78f.log by `... ok` string: 2 cases checked.
  - `daemon::sigfd_tests::sigfd_is_closed_once`: base line 21. In A78f the name is at line 25, followed by interleaved "Running unittests src/bin/transmission-daemon.rs" and "Running tests/bug50b_writers.rs" text; its own bare `ok` is at line 26. Counted as passed. No direct run needed.
  - `remote::tests::flush_conflict_retries_at_most_once`: base line 1744, interleaved with stderr "The server rejected the session id twice; giving up". In A78f it is line 1764 with its own `ok`. Passed in both.
- Names with no result line after this check: none. No direct-run logs were needed.

## Step 3: ASan
- rc 0. Groups: 164 (base ci-logs/asan-B79-full.log: rc 0, 160 groups). Extra groups: 4.
- Per-group verdicts vs base: identical for the 160 base groups, apart from the new entries below.
  - tests::p02b_natpmp_regress: rc=0, clean (new).
  - tests::rw22_regress: rc=1, LEAK-EXIT+LEAK(harness), test result ok 5 passed (new).
  - tests::uns18_regress: rc=1, LEAK-EXIT+LEAK(harness), test result ok 1 passed (new).
  - tests::bug85_regress: rc=1, LEAK-EXIT+LEAK(harness), test result ok 1 passed (new).
- rw15d is not a separate group; it runs inside rw15b_regress.
- The rc=1 verdicts are the same harness-leak class as the base (LEAK(harness) on passing tests, 87 base groups). The rust-project leak is the same single allowed entry (ip_cache, asan-allow.txt) as in base.

## Step 3: unsafe
- TOTAL unsafe=1820, SAFETY=1875 (base 1826 / 1881 from docs/audit/batches/B79/GATE.md). Delta -6.
- The script gives no production/test split. Split by path (heuristic: tests/, *_test.rs, *_regress.rs): production 1324 (base 1330), test 496 (base 496).
- Per-file diff vs base: peer_mgr.rs 207 -> 204 unsafe, rpcimpl.rs 34 -> 31 unsafe (SAFETY 210 -> 207 and 36 -> 33). All other files unchanged.

## Findings
- None. Every failure check was a pass on the first run; no re-runs were needed.
- Note: the ASan rc=1 per-group pattern (harness LEAK on passing groups) is pre-existing in base and is not an A78 regression.

## Denials
- None.
