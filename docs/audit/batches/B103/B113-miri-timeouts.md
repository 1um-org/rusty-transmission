# B113 gate: Miri Stacked Borrows, tests that timed out (300 s)

Sources: `ci-logs/miri-B113g.log` (rc 1; host load 24 to 33 during the run, `ci-logs/B113g-load-miri.txt`) and `ci-logs/miri-B113g-rerun.log` (re-run of the failing tests, MIRI_JOBS=3, load 19 to 20, `ci-logs/B113g-load-miri-rerun.txt`). The same 12 tests time out in both logs. All 12 also timed out on port 07a54259 (`ci-logs/miri-V66-sb.log`, V66, 2026-11-19), so they predate cell B103.

Each row: not run under Miri (timeout), no UB row.

## Already named in docs/audit/batches/C100/miri-known.md (9)
| Test | Section there |
|---|---|
| tests::completion_test::CompletionTest_sizeWhenDone | 1 |
| tests::clients_test::Client_clientForIdFuzz | 1 |
| tests::api_compat_test::ApiCompatTest_canConvertRpc | 2 |
| tests::torrents_test::TorrentsTest_rangedLoop | 3 |
| tests::torrent_queue_test::TorrentQueueTest_addRemoveToFromQueue | 3 |
| tests::torrent_queue_test::TorrentQueueTest_setQueuePos | 3 |
| tests::torrent_files_test::TorrentFilesTest_mimeType | 3 |
| tests::rpc_test::blocklist_gzip_bomb_over_cap_is_rejected | 5 |
| tests::session_test::session_id_alphabet_is_unbiased | 5 |

## New here (3, not in miri-known.md)
| Test | Result |
|---|---|
| tests::torrents_test::TorrentsTest_removedSince | not run under Miri (timeout), no UB row |
| tests::torrents_test::TorrentsTest_simpleTests | not run under Miri (timeout), no UB row |
| tests::torrent_queue_test::TorrentQueueTest_toFromFile | not run under Miri (timeout), no UB row |

## Other failures of the first run, passed in the re-run
- tests::dht_test::DhtTest_loadsStateFromStateFile: timeout at load 33 in the first run, passed in the re-run: load timeout (D-19000).
- tests::dht_test::DhtTest_stopsBootstrappingWhenSwarmHealthIsGoodEnough: test-failed once in the first run (classification line `[test-failed]` in miri-B113g.log; the assertion text "pinged_ 3 vs 0", dht_test.rs:1209/1225, is the worker report and is not in the saved log), passed in the re-run. OWNER ruling D-19067: recorded as a suspected symptom of BUG-114; track C adds it to BUG-114's Miri regression.
