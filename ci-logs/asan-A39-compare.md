# A39 ASan full run vs A38 head
Head bd29e09a (base B31 728a5872), scripts/asan.sh test, rc=123 (same as A38: LEAK-EXIT harness rows). Log: asan-A39-full.log(.rc), asan-A39-full-summary.log.
GR needed the full MAIN/upstream tree copied (the brief copies only third-party + public_html: first two runs, logs under partial/asan-A39-noassets.log and partial/asan-A39-tests-only-upstream.log, failed ~39 tests purely for missing upstream/tests/assets and upstream/libtransmission sources; those are not results).

Failing tests (3) in the final run:
1. session::bug14_tests::corrupt_settings_json_is_logged_and_kept_as_bad (non-lib): session.rs:8516, log capture empty. SAME as A38.
2. tests::port_forwarding_natpmp_test::natpmp_mock_gateway_transcript (non-lib run only): transcript lacks `log:` lines (log-capture race, same class as #1). NEW vs A38; same test PASSED in its own group (tests::port_forwarding_natpmp_test, 3/3 clean). Flaky log capture.
3. tests::quark_test::bug34_interned_c_str_is_nul_terminated: quark_test.rs:235 assert_eq!(d.c_str(), c"".as_ptr()) left != right (pointer identity of the empty-string static). NEW vs A38 (A38 quark group clean). Deterministic in 3 runs (also fails with the first-run GR). All other quark tests pass incl. bug70_concurrent_overlapping_interning_maps_back.
Fixed vs A38: torrents_test invalidArgsAreLogged passed here (flaky log-state).

Required clean groups: bug67_regress clean (3/3), announcer_udp_test clean (14/14), announce_list_test clean (all pass), announcer_test clean (15/15), rename_test clean, quark_test NOT clean (bug34, above).
Leaks: non-lib shows one UNALLOWED rust-project leak site (log.rs:549 tr_logGetQueue); harness-only elsewhere.
