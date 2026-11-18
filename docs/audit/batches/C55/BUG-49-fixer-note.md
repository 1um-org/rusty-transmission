# BUG-49 rest + UNS-15 rest fixer note (C55, D-6110)

Base `port` e5c08de4, branch C55-BUG49. Every caller of a BUG-49 raw-pointer wrapper that lives in an editable file moved to the safe form; a wrapper with no caller left was deleted.

## Changes
- Callers moved: peer_msgs.rs (`myLogMacro` to `tr_logAddMessage_str(file!(), ..)`, `set_raw_slice`, `tr_clientForId_buf` with a `[u8; 128]` buf), handshake.rs (`set_raw_slice`, `tr_clientForId_buf`), peer_mgr.rs (`tr_rand_buffer_slice`, `tr_crc32c_slice` x2), session.rs (`tr_rand_buffer_slice`; test helpers `log_begin`/`log_take` on `tr_logGetQueue_vec`), announcer_http.rs (`tr_env_key_exists_cstr`), resume.rs, completion.rs, variant_json.rs (`set__3_cstr`), inout.rs and verify.rs (`add_slice`), rpc_server.rs test, crypto_utils_openssl.rs (`log_openssl_error` takes `&'static str`, calls `tr_logAddMessage_str`), crypto_utils.rs (`tr_sha1/256__Arg::data_and_size` became `bytes() -> &[u8]`, digest macros use `add_slice`).
- Tests moved to the safe forms: bitfield_test, clients_test, phase5_regress, completion_test, crypto_test, copy_test, magnet_metainfo_test, torrent_metainfo_test, utils_test, c30_tor_regress, port_forwarding_natpmp_test, test_fixtures, torrents_test, uns25_openssl_oracle (sha), p6_u16_regress (helper), difftest-peer.rs, difftest tests/lib_regress.rs, `crates/libtransmission/tests/log_queue.rs` (now on `tr_logAddMessage_str` + `tr_logGetQueue_vec`; one last phase keeps the raw list form, whose wrappers stay).
- Test adaptations: error.rs `set_cstr_matches_set_raw` renamed `set_cstr_matches_set_bytes` (compares with `set__2`, same assertion on message/code); the legs that exercise a raw wrapper were restored byte-for-byte in part 2 (bitfield_test `sliceApiBug49` `set_raw` leg, log_queue.rs interned leg, error.rs `set_cstr_matches_set_raw`, crypto_utils.rs `sha_add_slice_matches_add` raw leg, crypto_test randBuf `tr_rand_buffer_std`).

## Wrappers deleted
Part 2 (PLAN.md §1: a function whose only caller is a test stays with its test until DC): final deleted list is bitfield.rs `set_from_bools` (callers were only completion.rs and difftest-peer, both moved) and clients.rs `tr_clientForId`.
Restored with comment "test-only caller left (<test>); removal belongs to DC (TEST-ONLY)": log.rs `tr_logAddMessage` (tests/log_queue.rs interned leg), bitfield.rs `set_raw` (sliceApiBug49), error.rs `set__3` (set_cstr_matches_set_raw), crypto_utils_openssl.rs `tr_sha256::add` (sha_add_slice_matches_add), crypto_utils.rs raw `tr_rand_buffer_std` (crypto_test randBuf; `tr_rand_buffer` calls it again).

## Wrappers kept (caller that keeps each)
- `tr_logGetQueue` / `tr_logFreeQueue`: tests/torrent_files_test.rs:375-404 (not editable in C55); also log_queue.rs last phase pins the list form.
- `tr_env_key_exists`: web.rs:648-650.
- `tr_sha1::add`: makemeta.rs:958.
- `tr_rand_buffer`: tr_dht.rs:420 (`dht_random_bytes`, a C callback), tr_salt_shaker in crypto_utils.rs, tests/makemeta_test.rs:92, tests/web_utils_test.rs:416.
- `tr_rand_buffer_crypto` (raw): tests/uns25_openssl_oracle.rs:116 (null buffer with length 0 returns true: raw-pointer behaviour) and `tr_rand_buffer`.
- `tr_crc32c` (raw): tests/p6_u16_regress.rs:44-46 (null pointer returns 0 for count 0 and 5, compared with the C oracle; a slice cannot express null).
- `tzset` FFI in log.rs `time_str_tests` stays: std has no way to make libc re-read TZ, and a safe wrapper would belong in shim/ (not an allowed file in C55). Two `unsafe` stay there, each with its SAFETY line.
- UNS-15 platform `*ToBuf` is DC, not touched; `tr_strv_to_buf` callers in platform.rs/torrent_magnet.rs pass their own raw args, left.

## DEFERRED
None: no file outside the list was edited.

## Evidence
- ci-logs/gr-C55-BUG-49-before.log / -after.log: module filters (bitfield utils_test platform crypto log clients error completion torrents copy magnet_metainfo torrent_metainfo port_forwarding_natpmp p6_u16 uns25 c30_tor phase5 resume variant_json handshake peer_msgs peer_mgr time_str bug49 sliceApi), `--test log_queue`, `-p difftest`: all pass after (289 lib tests, 1 log_queue, 5 difftest). Env tests (platform_test utils_test subprocess_test time_str bug49) run twice with `-- --test-threads=4`: 53 passed both times, before and after.
- `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` clean; line-check OK on every changed file with `//@ upstream:`; devcheck 0 findings.
- No behaviour change (callers pass the same data to the same code), so no GR test and no DEV rows.

## Unsafe (scripts/count-unsafe.sh)
Part 2: TOTAL 3331 before, 3324 after (-7). Per module vs e5c08de4: bitfield.rs 2 to 1, clients.rs 1 to 0, error.rs 1 to 1, log.rs 4 to 4, crypto_utils.rs and crypto_utils_openssl.rs unchanged, rpc_server.rs 52 to 51, session.rs 466 to 465, tests/c30_tor_regress.rs 17 to 16, tests/port_forwarding_natpmp_test.rs 10 to 9, tests/torrents_test.rs 17 to 16. No module grew. Part 2 evidence: ci-logs/gr-C55-BUG-49-after2.log (bitfield, error, crypto, log, bug49 lib filters and --test log_queue all pass), gr-C55-BUG-49-lint2.log (fmt, clippy -D warnings workspace, line-check OK).

## Suggested records
LEDGER: BUG-49 rest done except the kept wrappers above; UNS-15 rest: raw wrappers deleted where the caller list was empty, tzset stays.
