# BUG-49 fixer note (C34): core-utils slice APIs and env tests (A12-B1 remaining, A12-B17, A12-B18)

Base `port` b6447443, branch C34. Pattern: a sound safe API is added; where a caller lives in a file another unit owns (inflight-A/B lists) the old raw-pointer fn stays and now delegates to (or sits next to) the safe one. No test was removed or weakened.

## Changes (file:line approximate)
- `log.rs`: `tr_logAddMessage_str(file: &'static str, ..)` carries the upstream body; macro `tr_logAddLevel!` passes `file!()`. Raw `tr_logAddMessage(*const c_char, ..)` interns the path (leaked, deduplicated) so the repeat-map key can never dangle. New `tr_logGetQueue_vec() -> Vec<tr_log_message>` (no list, nothing to free); `tr_logGetQueue` is built on it. TZ test uses `EnvGuard`. Anchor `[deviation: log.010]` (DEV row added to DEVIATIONS.md).
- `utils.rs`: `tr_strv_to_buf_slice(src, &mut [u8])`, `tr_env_key_exists_cstr(&CStr)` (no unsafe). `tr_locale_set_global` and `tr_wildmat` were already slice/`&CStr` on port: nothing to do.
- `error.rs`: `set__3_cstr(&CStr)`.
- `crypto_utils.rs`: `tr_crc32c_slice`, `tr_rand_buffer_slice`, `tr_rand_buffer_std_slice`. `crypto_utils_openssl.rs`: `tr_sha1/256::add_slice`, `tr_rand_buffer_crypto_slice` (raw fn delegates). `tr_rand_obj` uses the slice form.
- `clients.rs`: `tr_clientForId_buf(&mut [u8], id)` carries the body; raw `tr_clientForId` delegates.
- `bitfield.rs`: `set_raw_slice(&[u8])`, `set_from_bool_slice(&[bool])` carry the bodies; raw `set_raw`/`set_from_bools` delegate (no unsafe added or removed there).
- `daemon.rs` `pumpLogMessages`: uses `tr_logGetQueue_vec` (2 unsafe blocks removed, `tr_logFreeQueue` no longer needed).
- `difftest-lib.rs` (A15-B23 caller): `tr_clientForId_buf(&mut buf[..buflen.min(127)], id)`; unused `c_char` import dropped.
- Tests: `bitfield_test.rs` A12-B17 `EXPECT_NEAR(0.05, b.percent(), 0.01)` plus slice-API test (callers moved to slice forms); `EnvGuard` (re-entrant process-wide env lock, restore on drop incl. panic, safe `std::env::set_var`, edition 2021) lives in `tests/utils_test.rs` (tests/test_fixtures.rs is forbidden); used in `utils_test.rs` (env test), `platform_test.rs` (all 11 set/unset pairs), `subprocess_test.rs` (FOO, ZOO), `log.rs` (TZ). `.cargo/config.toml`: `force = true`.
- New regression tests: `bug49_*` in `utils_test.rs`, `bug49_slice_tests` (crypto_utils.rs), `bug49_tests` (error.rs), `client_for_id_buf_stays_inside_the_slice` (clients_test.rs), `Bitfield.sliceApiBug49`, and a second phase in `crates/libtransmission/tests/log_queue.rs` (outside all lists, own process).

## DEFERRED (callers in files other units own; old raw API kept compiling unchanged)
- DEFERRED: peer_msgs.rs:960 `tr_logAddMessage` raw; peer_msgs.rs:4789, handshake.rs:1297 `tr_clientForId` raw; difftest-peer.rs:322,327 same.
- DEFERRED: peer_mgr.rs:1787,1863 `tr_crc32c`; peer_mgr.rs:1539, session.rs:4078, tr_dht.rs:410 `tr_rand_buffer`; handshake.rs, peer_msgs.rs `tr_sha1/256::add`.
- DEFERRED: announcer_http.rs:93 `tr_env_key_exists`; benc.rs, torrent_metainfo.rs, variant_json.rs `set__3`.
- DEFERRED: resume.rs:1062,1346, handshake.rs:1196, peer_msgs.rs:3500, completion.rs:683, difftest-peer.rs:276-296 `set_raw`/`set_from_bools`.
- DEFERRED: rpc_server.rs:2663-2680, session.rs:8395-8409, tests/test_fixtures.rs:1084 `tr_logGetQueue`/`tr_logFreeQueue`; torrent.rs/torrent_magnet.rs/platform.rs `tr_strv_to_buf` (their own args are raw pointers).
- Only for DC (per unit text): dead x509 fns and `platform.rs *ToBuf` deletion. `tr_spawn_async` slice argv was done in BUG-47. `tr_arc4` is not in this unit's file list.
- The raw forms stay safe `pub fn` over raw pointers until those callers move; then the raw forms can be deleted.

## Evidence
- `ci-logs/gr-C34-BUG-49-before.log`: base sources + new tests: `cargo test -p libtransmission --lib --no-run` fails to compile (18 errors: missing `*_slice`, `tr_clientForId_buf`, `tr_env_key_exists_cstr`).
- `ci-logs/gr-C34-BUG-49-after.log`: filters bitfield 11, utils 38, platform 8, subprocess 7, crypto 21, log 6, clients 11, error 20, bug49 6, sliceApi 1, `--test log_queue` 1: all pass. Env tests (platform_test 8, utils_test 33, subprocess_test 7, time_str 1, bug49 6) pass twice with `-- --test-threads=4` (with `force = true` the env var `RUST_TEST_THREADS=4` is overridden by design, so the thread count is given on the test command line).
- fmt clean; clippy `-D warnings` clean for libtransmission, daemon, difftest (all targets); line-check OK for each touched file; devcheck 0 findings.
- `scripts/count-unsafe.sh` TOTAL unsafe: 3629 before, 3602 after (-27: platform_test 20 to 0, utils_test 8 to 5, subprocess_test 6 to 4, daemon.rs 102 to 100; log.rs unchanged at 4: two TZ unsafe blocks replaced by two tzset calls; no module grew).

## Suggested records
- DEV log.010 (added to DEVIATIONS.md, p6-fix, log.cc:257), anchors in log.rs at `tr_logGetQueue` and `tr_logAddMessage_str`. New safe fns carry `[no-equivalent: ...]` lines, no DEV rows needed.
- LEDGER: A12-B1 partial (listed fns have a safe form; raw forms deferred), A12-B17 fixed, A12-B18 fixed, A15-B23 fixed.
