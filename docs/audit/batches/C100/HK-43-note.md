# HK-43: two S4b session tests wrote the process-global log level / queue flag without global_state_lock (C104-H43, test-only)

Test (OWNER ruling HK-43, 2026-11-22): `tr_dht::rw31f_s4d_dht_tests::rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns`
(crates/libtransmission/src/tr_dht.rs:1497-1514 on ea461e09 and 57beb2ab) failed 43/300 in a parallel group repeat, queue `[]` at :1513
(the `any(|m| m.message == want)` assert).

## Cause
- The dht test holds `crate::shim::gtest::global_state_lock()` (shim/gtest.rs:63-68, BUG-69) and sets `tr_logSetLevel(TR_LOG_WARN)`
  (tr_dht.rs:1501), `tr_logSetQueueEnabled(true)` (:1502), drains the queue (:1503), then expects the WARN of the failed lookup.
- Two S4b tests of ours call `tr_sessionInit(... message_level: ERROR ...)` WITHOUT that lock (on ea461e09):
  `tr_udp::rw31f_s4b_tests::rw31f_s4b_session_udp_watch_drains_the_socket` (tr_udp.rs:280) and
  `tr_lpd::rw31f_s4b_lpd_tests::rw31f_s4b_lpd_watch_reads_a_bt_search_datagram` (tr_lpd.rs:1579).
- `tr_sessionInit` writes both globals: `tr_logSetQueueEnabled(data.message_queuing_enabled)` (session.rs:4904, false here) and
  `setSettings(force=true)` -> `tr_logSetLevel(new_settings.log_level)` (session.rs:5121, ERROR here); the early
  `apply_early_log_level` (session.rs:4452, via :4534) writes the level too.
- When one of them runs between the dht test's setup (:1501-1503) and its lookup, the queue is off and the level is ERROR: the
  WARN is dropped, the queue stays `[]`.

## Production
Queue flag and level are process-global by upstream design (upstream/libtransmission/log.cc:55-57 `level`, `queue_enabled_`
members of the one `log_state`; :120 `if (log_state.queue_enabled_)`; :173-180 `tr_logSetLevel` / `tr_logSetQueueEnabled`),
and the session sets them at init (upstream/libtransmission/session.cc:769 `tr_logSetQueueEnabled(data.message_queuing_enabled)`,
:808 `tr_logSetLevel(val)`). One session per process: a warning cannot be lost or misrouted by another session's init.
Only the test binary runs several sessions at once. No product change.

## Repro (ci-logs/C104-H43-repro.log; scratch test in tr_dht.rs, uncommitted, reverted, `git diff` empty)
Under global_state_lock: WARN, queue on, drain; a thread runs exactly the S4b `tr_sessionInit(dir, false, {message_level ERROR,
dht/lpd/pf/rpc off, free peer_port})` + `tr_sessionClose(session, 5)` and is joined; then `get_nodes_from_name("rw31f-s4d-dht.invalid")`.
- repro: `queue=[]`, level after = 2 (ERROR).
- control (init thread before the WARN/enable lines): queue holds `Couldn't look up 'rw31f-s4d-dht.invalid:6881': Name or service
  not known (-2)`, level 3 (WARN). Host load 15.04 -> 10.22 (1-min).

## Fix (commit 57beb2ab, test-only, 2 files, +10 lines)
The two S4b tests hold the lock for their whole body (BUG-78 fixture pattern, tests/test_fixtures.rs:694-696; whole body as the
rw18/rw19c tests, e.g. tests/rw19c_regress.rs:137-138, 164) and restore the saved level at the end. The dht test is byte-identical.

| | old (ea461e09) | new (57beb2ab) |
|---|---|---|
| udp test start | `crate::utils::tr_lib_init();` (tr_udp.rs:261) | `let _g = crate::shim::gtest::global_state_lock();` (:263), `let saved = crate::log::tr_logGetLevel();` (:264), then `tr_lib_init` (:265) |
| udp init | `tr_sessionInit(...)` :280, unlocked | same line :284, under the lock |
| udp end | `tr_sessionClose(session, 5)` :317, `remove_dir_all` :318, `assert!(drained, ..)` :319 | close :321, remove :322, `crate::log::tr_logSetLevel(saved);` :323, assert :324 (lock dropped at the end of the body) |
| lpd test start | `crate::utils::tr_lib_init();` (tr_lpd.rs:1560) | `let _g = ...global_state_lock();` (:1562), `let saved = crate::log::tr_logGetLevel();` (:1563), then `tr_lib_init` (:1564) |
| lpd init | `tr_sessionInit(...)` :1579, unlocked | same line :1583, under the lock |
| lpd end | close :1642, `remove_dir_all` :1643, asserts :1644-1646 | close :1646, remove :1647, `crate::log::tr_logSetLevel(saved);` :1648, asserts :1649-1651 |

Changed lines of existing tests: only the 2 x 5 added lines above (2 comment lines, lock, saved level, restore); no line removed or
changed, no assertion touched. Queue flag: there is no reader (`tr_logGetQueueEnabled` exists neither upstream, log.h:73-81, nor
here), so it is not saved; `tr_sessionInit(.., false, ..)` writes `false`, which is the flag's state outside a lock holder (every
holder that enables it disables it before its guard drops, e.g. tr_dht.rs:1507), so nothing is left to restore.

## Mutations (ci-logs/C104-H43-mutations.log, on 57beb2ab, reverted after each)
- S4b M1 (tr_lpd.rs:902, FdWatch closure does not call `onCanRead`): `rw31f_s4b_lpd_watch_reads_a_bt_search_datagram` FAILED at
  tr_lpd.rs:1651 "the session loop never passed a queued BT-SEARCH to onCanRead (5 deliveries ...)", rc 101.
- S4b M3 (tr_udp.rs:70, closure does not call `on_readable`): `rw31f_s4b_session_udp_watch_drains_the_socket` FAILED at
  tr_udp.rs:324 "the session loop never read the UDP socket (watch_udp_socket -> on_readable)", rc 101.
- S4d M1/M2 not re-run: they mutate sys_net.rs (`sys_getaddrinfo_bytes` NUL stop, `sys_gai_strerror` text) and are killed by the
  sys_net `rw31f_s4d_tests` (S4d-record.md:73-74); HK-43 touches neither sys_net.rs, those tests, nor the dht test.

## Repeats (ci-logs/C104-H43-repeat/, script docs/audit/batches/C100/hk43-repeat.sh)
Lib test binary of 57beb2ab, filter `rw31f_s4` (all 15 S4a..S4d tests, parallel test threads), 4 parallel processes x 75 = 300 runs,
in one container. 300/300 runs rc 0. Per test: dht `rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns` ok 300 FAILED 0;
`rw31f_s4b_session_udp_watch_drains_the_socket` ok 300 FAILED 0; `rw31f_s4b_lpd_watch_reads_a_bt_search_datagram` ok 300 FAILED 0.
Host load (1/5/15 min) at launch 14.80 15.56 19.03, at end 17.76 17.82 18.85; Docker VM load 3.21 -> 1.54. Before the fix: 43/300.

## Mechanical list: test-side writers of the log level / queue flag
Command (from the repo root; exit 1 when an unlocked writer is found):

    python3 docs/audit/batches/C100/hk43-writers.py .

Step 1 is the grep it prints:

    grep -rnE '\b(tr_logSetLevel|tr_logSetQueueEnabled|apply_early_log_level|tr_sessionInit|tr_sessionInitWithRPCCallback|setSettings|setSettings__2|tr_sessionSet)[[:space:]]*\(' ./crates/libtransmission/src

(the direct writers, and every production path into them: tr_sessionInit[WithRPCCallback] -> apply_early_log_level, initImpl_head
-> tr_logSetQueueEnabled, setSettings(force) -> tr_logSetLevel; tr_sessionSet -> setSettings). Step 2 keeps the hits in test code
(src/tests/, shim/gtest.rs, inline `#[cfg(test)]` modules) and marks each LOCKED when a `global_state_lock()` binding (or its
forms `LOG_TURN.lock(`, a guard-returning helper: rw18_regress.rs `rw19_start`, uns07r_regress.rs `start`; or a fixture holding the
guard as a field: `AnnouncerUdpTest`) precedes it in the same fn / TEST_F body in an enclosing block; a hit in a helper fn
(fixtures: SessionTest init in test_fixtures.rs:696, rw18 `start`/`apply`, session.rs `log_begin`/`log_take`, ...) is resolved
through all its test-code call sites, transitively.

Result: on ea461e09 84 sites, 2 UNLOCKED (tr_lpd.rs:1579, tr_udp.rs:280; ci-logs/C104-H43-writers-before.log); on 57beb2ab
86 sites (the two restores added), 0 UNLOCKED (ci-logs/C104-H43-writers-after.log, which also lists every helper's callers).
Out of the list: crates/libtransmission/tests/log_queue.rs:12-13, 105 (an integration-test binary of its own with one test, so no
other test shares its process).

| file:line (57beb2ab) | fn / test | lock | how |
|---|---|---|---|
| crates/libtransmission/src/rpc_server.rs:3013 | set_password_does_not_log_the_salted_hash | LOCKED | lock held in set_password_does_not_log_the_salted_hash |
| crates/libtransmission/src/rpc_server.rs:3014 | set_password_does_not_log_the_salted_hash | LOCKED | lock held in set_password_does_not_log_the_salted_hash |
| crates/libtransmission/src/rpc_server.rs:3029 | set_password_does_not_log_the_salted_hash | LOCKED | lock held in set_password_does_not_log_the_salted_hash |
| crates/libtransmission/src/rpc_server.rs:3030 | set_password_does_not_log_the_salted_hash | LOCKED | lock held in set_password_does_not_log_the_salted_hash |
| crates/libtransmission/src/session.rs:8211 | log_begin | LOCKED | helper log_begin, all 5 test-code callers locked |
| crates/libtransmission/src/session.rs:8212 | log_begin | LOCKED | helper log_begin, all 5 test-code callers locked |
| crates/libtransmission/src/session.rs:8220 | log_take | LOCKED | helper log_take, all 5 test-code callers locked |
| crates/libtransmission/src/session.rs:8221 | log_take | LOCKED | helper log_take, all 5 test-code callers locked |
| crates/libtransmission/src/session.rs:8260 | rebind_same_port_drops_old_listener_first | LOCKED | lock held in rebind_same_port_drops_old_listener_first |
| crates/libtransmission/src/session.rs:8266 | rebind_same_port_drops_old_listener_first | LOCKED | lock held in rebind_same_port_drops_old_listener_first |
| crates/libtransmission/src/session.rs:8279 | invalid_default_trackers_keeps_old_string_and_warns | LOCKED | lock held in invalid_default_trackers_keeps_old_string_and_warns |
| crates/libtransmission/src/session.rs:8324 | corrupt_settings_json_is_logged_and_kept_as_bad | LOCKED | lock held in corrupt_settings_json_is_logged_and_kept_as_bad |
| crates/libtransmission/src/sys_net.rs:1949 | rw31f_s4d_announcer_dns_failure_logs_the_raw_name_and_the_gai_text | LOCKED | lock held in rw31f_s4d_announcer_dns_failure_logs_the_raw_name_and_the_gai_text |
| crates/libtransmission/src/sys_net.rs:1950 | rw31f_s4d_announcer_dns_failure_logs_the_raw_name_and_the_gai_text | LOCKED | lock held in rw31f_s4d_announcer_dns_failure_logs_the_raw_name_and_the_gai_text |
| crates/libtransmission/src/sys_net.rs:1955 | rw31f_s4d_announcer_dns_failure_logs_the_raw_name_and_the_gai_text | LOCKED | lock held in rw31f_s4d_announcer_dns_failure_logs_the_raw_name_and_the_gai_text |
| crates/libtransmission/src/tests/announcer_test.rs:588 | SessionTest.phase6_announcer_scrape_error_null_message | LOCKED | lock held in SessionTest.phase6_announcer_scrape_error_null_message |
| crates/libtransmission/src/tests/announcer_test.rs:590 | SessionTest.phase6_announcer_scrape_error_null_message | LOCKED | lock held in SessionTest.phase6_announcer_scrape_error_null_message |
| crates/libtransmission/src/tests/announcer_udp_test.rs:2486 | rw21_dns_lookup_failure_logs_the_cxx_text_shape | LOCKED | lock held in rw21_dns_lookup_failure_logs_the_cxx_text_shape |
| crates/libtransmission/src/tests/announcer_udp_test.rs:2487 | rw21_dns_lookup_failure_logs_the_cxx_text_shape | LOCKED | lock held in rw21_dns_lookup_failure_logs_the_cxx_text_shape |
| crates/libtransmission/src/tests/announcer_udp_test.rs:2491 | rw21_dns_lookup_failure_logs_the_cxx_text_shape | LOCKED | lock held in rw21_dns_lookup_failure_logs_the_cxx_text_shape |
| crates/libtransmission/src/tests/c30_ses_regress.rs:16 | SessionTest.bug16bEarlyLogLevelAcceptsAllLevels | LOCKED | lock held in SessionTest.bug16bEarlyLogLevelAcceptsAllLevels |
| crates/libtransmission/src/tests/c30_ses_regress.rs:19 | SessionTest.bug16bEarlyLogLevelAcceptsAllLevels | LOCKED | lock held in SessionTest.bug16bEarlyLogLevelAcceptsAllLevels |
| crates/libtransmission/src/tests/c30_ses_regress.rs:22 | SessionTest.bug16bEarlyLogLevelAcceptsAllLevels | LOCKED | lock held in SessionTest.bug16bEarlyLogLevelAcceptsAllLevels |
| crates/libtransmission/src/tests/c30_ses_regress.rs:35 | SessionTest.bug16bInitWithMessageLevel5 | LOCKED | lock held in SessionTest.bug16bInitWithMessageLevel5 |
| crates/libtransmission/src/tests/c30_ses_regress.rs:36 | SessionTest.bug16bInitWithMessageLevel5 | LOCKED | lock held in SessionTest.bug16bInitWithMessageLevel5 |
| crates/libtransmission/src/tests/c30_ses_regress.rs:40 | SessionTest.bug16bInitWithMessageLevel5 | LOCKED | lock held in SessionTest.bug16bInitWithMessageLevel5 |
| crates/libtransmission/src/tests/c30_tor_regress.rs:213 | SessionTest.c30Bug12CreateEmptyFilesLogsFailure | LOCKED | lock held in SessionTest.c30Bug12CreateEmptyFilesLogsFailure |
| crates/libtransmission/src/tests/c30_tor_regress.rs:214 | SessionTest.c30Bug12CreateEmptyFilesLogsFailure | LOCKED | lock held in SessionTest.c30Bug12CreateEmptyFilesLogsFailure |
| crates/libtransmission/src/tests/c30_tor_regress.rs:228 | SessionTest.c30Bug12CreateEmptyFilesLogsFailure | LOCKED | lock held in SessionTest.c30Bug12CreateEmptyFilesLogsFailure |
| crates/libtransmission/src/tests/c30_tor_regress.rs:229 | SessionTest.c30Bug12CreateEmptyFilesLogsFailure | LOCKED | lock held in SessionTest.c30Bug12CreateEmptyFilesLogsFailure |
| crates/libtransmission/src/tests/cache_session_thread_test.rs:106 | s8_case | LOCKED | lock held in s8_case |
| crates/libtransmission/src/tests/cache_session_thread_test.rs:107 | s8_case | LOCKED | lock held in s8_case |
| crates/libtransmission/src/tests/cache_session_thread_test.rs:109 | s8_case | LOCKED | lock held in s8_case |
| crates/libtransmission/src/tests/cache_session_thread_test.rs:111 | s8_case | LOCKED | lock held in s8_case |
| crates/libtransmission/src/tests/port_forwarding_natpmp_test.rs:257 | natpmp_mock_gateway_transcript | LOCKED | lock held in natpmp_mock_gateway_transcript |
| crates/libtransmission/src/tests/port_forwarding_natpmp_test.rs:258 | natpmp_mock_gateway_transcript | LOCKED | lock held in natpmp_mock_gateway_transcript |
| crates/libtransmission/src/tests/port_forwarding_natpmp_test.rs:261 | natpmp_mock_gateway_transcript | LOCKED | lock held in natpmp_mock_gateway_transcript |
| crates/libtransmission/src/tests/port_forwarding_natpmp_test.rs:262 | natpmp_mock_gateway_transcript | LOCKED | lock held in natpmp_mock_gateway_transcript |
| crates/libtransmission/src/tests/rpc_test.rs:2057 | RpcTest.Rw23SessionCloseWithRequestInFlight | LOCKED | lock held in RpcTest.Rw23SessionCloseWithRequestInFlight |
| crates/libtransmission/src/tests/rw18_regress.rs:55 | start | LOCKED | helper start, all 3 test-code callers locked |
| crates/libtransmission/src/tests/rw18_regress.rs:78 | apply | LOCKED | helper apply, all 4 test-code callers locked |
| crates/libtransmission/src/tests/rw18_regress.rs:95 | apply_forced | LOCKED | helper apply_forced, all 2 test-code callers locked |
| crates/libtransmission/src/tests/rw18_regress.rs:199 | rw18_init_and_force_true_take_every_step_in_order | LOCKED | lock held in rw18_init_and_force_true_take_every_step_in_order |
| crates/libtransmission/src/tests/rw18_regress.rs:609 | rw18_each_setting_force_false | LOCKED | lock held in rw18_each_setting_force_false |
| crates/libtransmission/src/tests/rw18_regress.rs:674 | rw19_stop | LOCKED | helper rw19_stop, all 35 test-code callers locked |
| crates/libtransmission/src/tests/rw18_regress.rs:1374 | rw19b_session_set_alt_schedule_order | LOCKED | lock held in rw19b_session_set_alt_schedule_order |
| crates/libtransmission/src/tests/rw18_regress.rs:1792 | rw19b_own_flush_error_case | LOCKED | lock held in rw19b_own_flush_error_case |
| crates/libtransmission/src/tests/rw18_regress.rs:1793 | rw19b_own_flush_error_case | LOCKED | lock held in rw19b_own_flush_error_case |
| crates/libtransmission/src/tests/rw18_regress.rs:1844 | rw19b_own_flush_error_case | LOCKED | lock held in rw19b_own_flush_error_case |
| crates/libtransmission/src/tests/rw18_regress.rs:1953 | rw19b_init_loads_blocklist | LOCKED | lock held in rw19b_init_loads_blocklist |
| crates/libtransmission/src/tests/rw19c_regress.rs:85 | rw19c_init | LOCKED | helper rw19c_init, all 4 test-code callers locked |
| crates/libtransmission/src/tests/rw19c_regress.rs:164 | rw19c_queue_file_lists_store_filenames_in_queue_order | LOCKED | lock held in rw19c_queue_file_lists_store_filenames_in_queue_order |
| crates/libtransmission/src/tests/rw19c_regress.rs:219 | rw19c_queue_order_restored_on_load | LOCKED | lock held in rw19c_queue_order_restored_on_load |
| crates/libtransmission/src/tests/rw19c_regress.rs:614 | rw19c_web_reads_user_agent_cookie_and_proxy | LOCKED | lock held in rw19c_web_reads_user_agent_cookie_and_proxy |
| crates/libtransmission/src/tests/rw31c_listener.rs:308 | rw31c_listener_session_hands_connections_to_add_incoming | LOCKED | lock held in rw31c_listener_session_hands_connections_to_add_incoming |
| crates/libtransmission/src/tests/rw31d_common.rs:209 | start | LOCKED | lock held in start |
| crates/libtransmission/src/tests/rw31d_conn_extra.rs:104 | rw31d_n01_peer_strings_tcp_and_unix | LOCKED | lock held in rw31d_n01_peer_strings_tcp_and_unix |
| crates/libtransmission/src/tests/rw31d_conn_extra.rs:105 | rw31d_n01_peer_strings_tcp_and_unix | LOCKED | lock held in rw31d_n01_peer_strings_tcp_and_unix |
| crates/libtransmission/src/tests/rw31d_conn_extra.rs:132 | rw31d_n01_peer_strings_tcp_and_unix | LOCKED | lock held in rw31d_n01_peer_strings_tcp_and_unix |
| crates/libtransmission/src/tests/rw31d_conn_extra.rs:133 | rw31d_n01_peer_strings_tcp_and_unix | LOCKED | lock held in rw31d_n01_peer_strings_tcp_and_unix |
| crates/libtransmission/src/tests/session_test.rs:666 | SessionTest.honorsSettings | LOCKED | lock held in SessionTest.honorsSettings |
| crates/libtransmission/src/tests/session_test.rs:795 | configDirIsContended | LOCKED | lock held in configDirIsContended |
| crates/libtransmission/src/tests/session_test.rs:868 | SessionTest.doesNotWriteToAConfigDirAnotherSessionHolds | LOCKED | lock held in SessionTest.doesNotWriteToAConfigDirAnotherSessionHolds |
| crates/libtransmission/src/tests/session_test.rs:952 | SessionTest.startsOnAConfigDirItCannotLock | LOCKED | lock held in SessionTest.startsOnAConfigDirItCannotLock |
| crates/libtransmission/src/tests/session_test.rs:978 | SessionTest.p6BandwidthGroupLimitsSurviveRestart | LOCKED | lock held in SessionTest.p6BandwidthGroupLimitsSurviveRestart |
| crates/libtransmission/src/tests/session_test.rs:990 | SessionTest.p6BandwidthGroupLimitsSurviveRestart | LOCKED | lock held in SessionTest.p6BandwidthGroupLimitsSurviveRestart |
| crates/libtransmission/src/tests/session_test.rs:1110 | SessionTest.rw17_initReturnsAfterSettingsApplied | LOCKED | lock held in SessionTest.rw17_initReturnsAfterSettingsApplied |
| crates/libtransmission/src/tests/test_fixtures.rs:696 | sessionInit | LOCKED | lock held in sessionInit |
| crates/libtransmission/src/tests/torrent_files_test.rs:386 | bug30_move_trace_names_destination | LOCKED | lock held in bug30_move_trace_names_destination |
| crates/libtransmission/src/tests/torrent_files_test.rs:387 | bug30_move_trace_names_destination | LOCKED | lock held in bug30_move_trace_names_destination |
| crates/libtransmission/src/tests/torrent_files_test.rs:399 | bug30_move_trace_names_destination | LOCKED | lock held in bug30_move_trace_names_destination |
| crates/libtransmission/src/tests/torrent_files_test.rs:400 | bug30_move_trace_names_destination | LOCKED | lock held in bug30_move_trace_names_destination |
| crates/libtransmission/src/tests/torrent_metainfo_test.rs:154 | TorrentMetainfoTest.bucket | LOCKED | lock held in TorrentMetainfoTest.bucket |
| crates/libtransmission/src/tests/torrent_metainfo_test.rs:165 | TorrentMetainfoTest.bucket | LOCKED | lock held in TorrentMetainfoTest.bucket |
| crates/libtransmission/src/tests/torrents_test.rs:55 | TorrentsTest.invalidArgsAreLogged | LOCKED | lock held in TorrentsTest.invalidArgsAreLogged |
| crates/libtransmission/src/tests/torrents_test.rs:57 | TorrentsTest.invalidArgsAreLogged | LOCKED | lock held in TorrentsTest.invalidArgsAreLogged |
| crates/libtransmission/src/tests/torrents_test.rs:342 | TorrentsTest.invalidArgsAreLogged | LOCKED | lock held in TorrentsTest.invalidArgsAreLogged |
| crates/libtransmission/src/tests/uns07r_regress.rs:60 | start | LOCKED | lock held in start |
| crates/libtransmission/src/tests/uns07r_regress.rs:68 | stop | LOCKED | helper stop, all 4 test-code callers locked |
| crates/libtransmission/src/tr_dht.rs:1501 | rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns | LOCKED | lock held in rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns |
| crates/libtransmission/src/tr_dht.rs:1502 | rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns | LOCKED | lock held in rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns |
| crates/libtransmission/src/tr_dht.rs:1507 | rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns | LOCKED | lock held in rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns |
| crates/libtransmission/src/tr_lpd.rs:1583 | rw31f_s4b_lpd_watch_reads_a_bt_search_datagram | LOCKED | lock held in rw31f_s4b_lpd_watch_reads_a_bt_search_datagram |
| crates/libtransmission/src/tr_lpd.rs:1648 | rw31f_s4b_lpd_watch_reads_a_bt_search_datagram | LOCKED | lock held in rw31f_s4b_lpd_watch_reads_a_bt_search_datagram |
| crates/libtransmission/src/tr_udp.rs:284 | rw31f_s4b_session_udp_watch_drains_the_socket | LOCKED | lock held in rw31f_s4b_session_udp_watch_drains_the_socket |
| crates/libtransmission/src/tr_udp.rs:323 | rw31f_s4b_session_udp_watch_drains_the_socket | LOCKED | lock held in rw31f_s4b_session_udp_watch_drains_the_socket |

## Part 2 (C108-H41d, OWNER ruling C, test-only; commits 58fcd89a, 28a9307b)
The saved level is restored by a scope guard, also on a panic. In both S4b tests (tr_udp.rs:261-272, tr_lpd.rs:1560-1571), right after
`let _g = crate::shim::gtest::global_state_lock();`: a local `struct OnDrop<F: FnMut()>(F)` whose `Drop` calls the closure,
`let saved = crate::log::tr_logGetLevel();` and `let _restore = OnDrop(move || crate::log::tr_logSetLevel(saved));`. Declared after `_g`,
`_restore` drops first: the level is restored while the lock is still held. The explicit `crate::log::tr_logSetLevel(saved);` before the
asserts is removed (an assert or any earlier panic used to skip it). No assertion changed.
First form (58fcd89a): `struct RestoreLevel(tr_log_level)` with the write inside `fn drop`; hk43-writers.py then reported 2 unlocked sites
("helper drop: callers not resolved"), rc 1. Second form (28a9307b): the write is in a closure written in the test body, under the lock:
`python3 docs/audit/batches/C100/hk43-writers.py .` rc 0, 86 sites, unlocked 0 (ci-logs/C108-H41d-writers.log).
Mutations (hk41d-mutations.sh): on 28a9307b (ci-logs/C108-H41d-mutations43/summary.txt) S4b M1 kills the lpd test 3 of 3 (tr_lpd.rs:1658 "the
session loop never passed a queued BT-SEARCH to onCanRead (5 deliveries ...)"), S4b M3 kills the udp test 3 of 3 (tr_udp.rs:331 "the session
loop never read the UDP socket ..."); the same on 58fcd89a (ci-logs/C108-H41d-mutations/summary.txt). Restored identical.
Repeats (hk43-repeat.sh, filter rw31f_s4, 4 x 75 = 300 runs): on 28a9307b (ci-logs/C108-H41d-repeat43b/) 300 of 300 rc 0; dht, udp and lpd
tests each ok 300, FAILED 0; container VM load 13.44 -> 14.35, macOS host 44.60 at launch and 39.37 at the end (other work, above the gate
limit of 20). On 58fcd89a (ci-logs/C108-H41d-repeat43/) also 300 of 300, container 5.48 -> 2.82, host 7.95 at launch.
