# C34 BUG-49: core-utils slice and CStr APIs, EnvGuard for env tests (records)

Commit 81ba79e8 "BUG-49: ..." holds the fix, tests, logs and fixer note; this unit doc, the LEDGER notes and the DECISIONS line are in the "BUG-49: records" commit. Fixer note: `docs/audit/batches/C34/BUG-49-fixer-note.md`.

## What changed
- `log.rs`: `tr_logAddMessage_str(file: &'static str, ..)` carries the body; macro `tr_logAddLevel!` passes `file!()`. Raw `tr_logAddMessage(*const c_char, ..)` interns the path (leaked, deduplicated), so the repeat-map key cannot dangle. New `tr_logGetQueue_vec() -> Vec<tr_log_message>`; `tr_logGetQueue` is built on it. TZ test uses `EnvGuard`. Anchor `[deviation: log.010]` at `tr_logGetQueue` and `tr_logAddMessage_str`.
- `utils.rs`: `tr_strv_to_buf_slice(&mut [u8])`, `tr_env_key_exists_cstr(&CStr)`. `tr_locale_set_global` and `tr_wildmat` were already slice / `&CStr` on port: nothing to do.
- `error.rs`: `set__3_cstr(&CStr)`.
- `crypto_utils.rs`: `tr_crc32c_slice`, `tr_rand_buffer_slice`, `tr_rand_buffer_std_slice`. `crypto_utils_openssl.rs`: `tr_sha1/256::add_slice`, `tr_rand_buffer_crypto_slice` (raw fn delegates). `tr_rand_obj` uses the slice form.
- `clients.rs`: `tr_clientForId_buf(&mut [u8], id)` carries the body; raw `tr_clientForId` delegates.
- `bitfield.rs`: `set_raw_slice(&[u8])`, `set_from_bool_slice(&[bool])`; raw `set_raw` and `set_from_bools` delegate.
- `daemon.rs` `pumpLogMessages`: uses `tr_logGetQueue_vec`; 2 unsafe blocks removed, `tr_logFreeQueue` no longer needed.
- `difftest-lib.rs` (A15-B23 caller): `tr_clientForId_buf(&mut buf[..buflen.min(127)], id)`.
- Test helper `EnvGuard` (re-entrant process-wide env lock, restores on drop incl. panic, safe `std::env::set_var`) lives in `tests/utils_test.rs`; used in `platform_test.rs`, `subprocess_test.rs`, `utils_test.rs` and `log.rs` (TZ). `.cargo/config.toml`: `force = true`.
- Regression tests: `bug49_*` in `utils_test.rs`, `bug49_slice_tests` (crypto_utils.rs), `bug49_tests` (error.rs), `client_for_id_buf_stays_inside_the_slice` (clients_test.rs), `Bitfield.sliceApiBug49`, and a second phase in `crates/libtransmission/tests/log_queue.rs`.
- No test removed or weakened. `bitfield_test.rs` A12-B17 uses `EXPECT_NEAR(0.05, b.percent(), 0.01)`.

## Rows
- DEV log.010 (DEVIATIONS.md, added by the fixer; the only DEV row, matches the anchors above).
- LEDGER.csv: BUG-49 note appended to the rows of log.cc, utils.cc, error.cc, crypto-utils.cc, crypto-utils-openssl.cc, clients.cc, bitfield.cc, daemon.cc, and tests bitfield-test, clients-test, platform-test, subprocess-test, utils-test.
- DECISIONS D-4010.
- No UPSTREAM_BUGS row: A12-B1 / A12-B17 / A12-B18 are port defects (fixer note does not name an upstream bug).

## Tests
- Before: `ci-logs/gr-C34-BUG-49-before.log`. Base sources plus new tests: `cargo test -p libtransmission --lib --no-run` fails to compile (18 errors: missing `*_slice`, `tr_clientForId_buf`, `tr_env_key_exists_cstr`).
- After: `ci-logs/gr-C34-BUG-49-after.log`. Filters bitfield 11, utils 38, platform 8, subprocess 7, crypto 21, log 6, clients 11, error 20, bug49 6, sliceApi 1, `--test log_queue` 1: all pass. Env tests pass twice with `--test-threads=4`.
- fmt clean; clippy `-D warnings` clean for libtransmission, daemon, difftest; line-check OK for each touched file; devcheck 0 findings (per fixer note).

## Unsafe counts (`scripts/count-unsafe.sh`)
TOTAL 3629 -> 3602 (-27): platform_test 20 -> 0, utils_test 8 -> 5, subprocess_test 6 -> 4, daemon.rs 102 -> 100. log.rs unchanged at 4 (two TZ unsafe blocks replaced by two tzset calls). No module grew.

## DEFERRED (callers in files other units own; old raw API kept compiling, unchanged)
- `peer_msgs.rs:960` `tr_logAddMessage` raw; `peer_msgs.rs:4789`, `handshake.rs:1297` `tr_clientForId` raw; `difftest-peer.rs:322,327` same.
- `peer_mgr.rs:1787,1863` `tr_crc32c`; `peer_mgr.rs:1539`, `session.rs:4078`, `tr_dht.rs:410` `tr_rand_buffer`; `handshake.rs`, `peer_msgs.rs` `tr_sha1/256::add`.
- `announcer_http.rs:93` `tr_env_key_exists`; `benc.rs`, `torrent_metainfo.rs`, `variant_json.rs` `set__3`.
- `resume.rs:1062,1346`, `handshake.rs:1196`, `peer_msgs.rs:3500`, `completion.rs:683`, `difftest-peer.rs:276-296` `set_raw` / `set_from_bools`.
- `rpc_server.rs:2663-2680`, `session.rs:8395-8409`, `tests/test_fixtures.rs:1084` `tr_logGetQueue` / `tr_logFreeQueue`; `torrent.rs`, `torrent_magnet.rs`, `platform.rs` `tr_strv_to_buf` (their args are raw pointers).
- Left for DC (per unit text): dead x509 fns and `platform.rs` `*ToBuf` deletion. Raw forms can be deleted once the callers above move.
