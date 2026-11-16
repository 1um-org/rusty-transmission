# Z3a: status of the 19 FIX entries from U0-ub-triage.md

Checked on `port` (HEAD 410fdeb). Sources: unit commits (`git log --grep`), `docs/phase6/u*.md`, the "Fixed in Phase 6" section of `UPSTREAM_BUGS.md`, `DEVIATIONS.md` (p6-fix rows), `DECISIONS.md` D-604, and test presence in `crates/`.

Status: **fixed** = commit, test and DEV row present; **not fixed (decision)** = closed by a recorded decision; **open** = no fix and no decision.

| id | unit | status | commit | test | DEV id | UPSTREAM_BUGS note |
|---|---|---|---|---|---|---|
| UB-blocklist-001 | U-A | fixed | 92b19b8 | `BlocklistTest.p6CidrPrefix32IsASingleAddress` (blocklist_test.rs) | blocklist.101 | y |
| UB-resume-150 | U-A | fixed | 92b19b8 | `ResumeTest.p6TimeCheckedEmptyListLoads` (resume_test.rs) | resume.501 | y |
| UB-session-551 | U-A | not fixed (D-604: premise wrong, no observable effect) | - | none | none | y |
| UB-session-552 | U-A | fixed | 92b19b8 | `SessionTest.p6BandwidthGroupLimitsSurviveRestart` (session_test.rs) | session.555 | y |
| UB-rpc-400 | U-B | fixed | b83f944, 4d4ae8c | `p6_alt_speed_time_end_out_of_range_does_not_hang` (phase6_regress.rs) | session_alt_speeds.005 | y |
| UB-rpc-401 | U-B | fixed | b83f944 | `P6RpcRegress.empty_batch_calls_back_once_with_invalid_request` (phase6_regress.rs) | rpcimpl.502 | y |
| UB-rpc-402 | U-B | fixed | b83f944 | `p6_json_non_finite_double_is_valid_json` (phase6_regress.rs) | variant_json.011 | y |
| UB-inout-001 | U-C | fixed | c7ac65f | `P6UcInoutTest.truncated_file_read_reports_error` (inout.rs) | inout.007 | y |
| UB-file_posix-001 | U-C | fixed | c7ac65f | `uc_copy_fallback_success_leaves_no_error` (file_posix.rs) | file_posix.104 | y |
| UB-file_posix-002 | U-C | fixed | c7ac65f | `uc_copy_fallback_errno_predicate` (file_posix.rs) | file_posix.103 | y |
| UB-edit-300 | U-D | fixed | 526ddde | `edit_remove_last_tracker_does_not_read_erased_announce_list` (utils/src/tests/p6_ud_edit.rs) | edit.270 | y |
| UB-edit-301 | U-D | fixed | 526ddde | `edit_remove_then_noop_add_still_saves`, `edit_remove_then_noop_source_still_saves` (p6_ud_edit.rs) | edit.271, edit.272 | y |
| UB-utils-004 | U-D | fixed | 526ddde | `num_parse_range_int_max_terminates` (utils.rs) | utils.020 | y |
| UB-makemeta-001 | U-E | fixed | 478b0ef, 3075c39 | `makemeta_checksums_of_truncated_file_report_error_instead_of_hanging` (p6_ue_regress.rs) | makemeta.300 | y |
| UB-makemeta-002 | U-E | fixed | 478b0ef | `makemeta_keeps_files_whose_names_differ_only_by_case` (p6_ue_regress.rs) | makemeta.301 | y |
| UB-web_utils-001 | U-E | not fixed (D-604: not reachable; characterization test) | 478b0ef | `web_utils_sitename_of_mixed_case_hosts_matches_lowercase_host` (p6_ue_regress.rs) | none | y |
| UB-torrent_metainfo-002 | U-F | open | - | - | - | n |
| UB-torrent_magnet-001 | U-F | open | - | - | - | n |
| UB-peer_io-001 | U5 | fixed | 7dcaa82 (fix), 62f1311, c1ee533 (notes) | `p6_utp_drained_tests` (peer_io.rs) | peer_io.121 | y |

Counts: 15 fixed, 2 not fixed by decision (D-604: UB-session-551, UB-web_utils-001), 2 open (UB-torrent_metainfo-002, UB-torrent_magnet-001). Total 19.

## Open entries

- UB-torrent_metainfo-002 (U-F): no commit, no test, no DEV row, no UPSTREAM_BUGS note, no D-id.
- UB-torrent_magnet-001 (U-F): no commit, no test, no DEV row, no UPSTREAM_BUGS note, no D-id. The `torrent_magnet.rs` DEV row `torrent_magnet.001-009` predates P6 and does not cover the webseed change.

## docs/upstream-watch

Neither UB-torrent_metainfo-002 nor UB-torrent_magnet-001 is mentioned in `docs/upstream-watch/`. `worklist-4.1.x.md` lists `torrent_magnet.rs` and `torrent_metainfo.rs` as `applies` (hunks in other regions of the upstream files), with no statement that the piece-length or webseed (`ws=`) block was changed in 4.1.x.

## Notes

- Test name for UB-inout-001 in UPSTREAM_BUGS is `inout::p6_uc_tests::P6UcInoutTest_truncated_file_read_reports_error`; the test in the tree is `TEST_F(P6UcInoutTest, truncated_file_read_reports_error)` in `crates/libtransmission/src/inout.rs`. The UPSTREAM_BUGS name is stale.
- UB-rpc-401 test is `TEST_F(P6RpcRegress, empty_batch_calls_back_once_with_invalid_request)` in `phase6_regress.rs`; the UPSTREAM_BUGS name is written differently.

## Addendum (COORD5, 2026-11-16)

- UB-torrent_metainfo-002 and UB-torrent_magnet-001 are **fixed** (were `open` in the table above). Unit uf: commits 8025356 and 52b7326; on `port` via I4 84a83e5. Details, regression tests and DEV rows in `docs/phase6/uf.md` (DEV `torrent_metainfo.013`, `torrent_magnet.108`).
- UB-verify-001 is **closed** by unit U19 (commit 7f626c5, D-609). The race was closed earlier by verify.007; U19 closes the related use-after-free that the flake in the torrent_magnet tests came from.
- Triaged FIX set (U0-ub-triage.md, 19 entries): 17 fixed, plus 2 closed by decision (D-604: UB-session-551, UB-web_utils-001). No FIX entry is open.
