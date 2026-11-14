# P2W3 build-fix layer LB (BFB)

Layer LB (D-060): modules `tr_dht`, `blocklist`, `session_thread`, `watchdir*`, `shim` (concurrency), `peer_mgr` forward stub; tests `dht_test`, `watchdir_test`. Layers LC/LD modules excluded via `GEN_MODS_EXCLUDE` (`tools/gen-mods/gen_mods.py`). `lib.rs` and `tests/mod.rs` regenerated.

## Result

- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-BFB.log`): **CI PASSED** (fmt, build --all-targets, clippy -D warnings, workspace tests, line-check of 106 translated files, line-check self-test, count-unsafe with 0 MISSING).
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-BFB.log`): **402 passed, 0 failed, 9 ignored**.
- pass-compare (`ci-logs/pass-compare-p2w3-BFB.txt`, LA files plus `dht-test.cc` and `watchdir-test.cc`): **274 expected, 274 passed, 0 failed, 0 missing**, 7 extra (timer-test 4, ip-cache-test 1, watchdir-test 2; the DISABLED_/SKIP cases). dht-test 12/12, watchdir-test 6/6.

## Changes

Layer setup (previous worker, commit 4ea9c02):
- `lib.rs`/`tests/mod.rs` regenerated; `stubs/open_files.rs` deleted; `stubs/peer_mgr.rs` added as the forward stub for `tr_pex` (D-022). Covered by `tr_dht.008`.
- `watchdir_test.rs` fixed by a build-fix sub-worker (`watchdir_test.001`-`005`). `DISABLED_retry` carries `#[ignore]`.

Build-fix (previous worker, all `compile` or `test` unless noted; see DEVIATIONS.md):
- `tr_dht.006`-`016`: default API instance, sockaddr types, pathbuf tuple form, `milliseconds::from` conversions, variant `Option<&mut>` calls, swarm_status tail restored (`tr_dht.012`, test), mediator lifetime erased (`tr_dht.013`), union reads, announce_times raw pointer (`tr_dht.015`), handle_message casts (`tr_dht.016`).
- `blocklist.010`-`012`, `session_thread.001`-`005`, `shim.conc.001`, `watchdir_base.002`/`003`, `watchdir_generic.002`.
- `dht_test.001`-`007`: mock API socket types, sockaddr cast, borrow split, i64 duration widening (`dht_test.004`), tr_pex import, static call path, trait path.

This session:
- `tr_dht.017` (compile): `init_state` passed `filename.as_ptr()` to `tr_sys_path_exists`. `state_filename_` is stored without its NUL (`sv().to_vec()`), so the C path read past the end and the state file was never found. Now a NUL-terminated copy is passed.
- `dht_test.rs:1457`: a `//|` line had been edited away from upstream text (line-check failure). Restored to the upstream line; the Rust (`MockTimerInterval * (Periods as i64)`) keeps `dht_test.004`.
- SAFETY notes added where the `unsafe` line had none: `dht_test.rs` (2, `copy_from_slice` in the mock DHT callbacks), `tr_dht.rs` (2, `announce_after` raw deref in `tr_dht_impl`'s announce loop).
- `cargo fmt --all` applied to `shim/mod.rs` and `stubs/peer_mgr.rs` (formatting only, no logic change).

## Failure classification

| Test | Symptom | Class | Fix |
|---|---|---|---|
| DhtTest.loadsStateFromStateFile | id mismatch (`dht_test.rs:1082`), nodesString from bootstrap defaults instead of state file (`:1086`) | code translation (C-string NUL missing in `init_state`) | `tr_dht.017` |
| DhtTest.loadsStateFromStateFileExpiredId | nodesString mismatch (`:1141`) | code translation, same cause | `tr_dht.017` |

Test translations were checked against `upstream/tests/libtransmission/dht-test.cc` (lines 445-510) and are faithful; no test was changed for these two. Expected values come from the state file in both.

## Open problems (not fixed here, for the reviewer)

- `tr_dht.rs` `get_nodes_from_bootstrap_file`: `line` is never cleared before `read_until` (R08 finding 2, `getline` replaces, `read_until` appends). Wrong behaviour on multi-line bootstrap files; the bootstrap test passes only because it is a single-entry case. Needs `line.clear()` at the loop top.
- `tr_dht.rs`: port-parse failure sets `bad` (R08 finding 3), and the upstream `bad()` vs `fail()` check (R08 finding 13) is not logged in UPSTREAM_BUGS.md. Also the non-UTF-8 path `unwrap_or("")` (R08 finding 4).
- R08 rule findings still open: SAFETY notes on the remaining unsafe lines are now complete per count-unsafe, but finding 8 (`shim::cstr_to_sv` outside `unsafe`), 9 (`tr_socket_address::new` should be `new__2`), 10 (UB-tr_dht-001 translated-as), 11 (drop order gap), 12 (AnnounceInfo derives), 14 (clone/unwrap_or not logged) were not re-checked by this session.
- R18 rule findings on `dht_test.rs` still open: `copy_n` gap tags that are false (`shim::copy_n` exists, `shim/iter.rs:61`), `static` locals that should be `const` (`ArbitraryPeerPort`, `BootstrapNodePort`), the `std::ofstream` gap tag with no DEV entry (`dht_test.rs:1303`), and `TT02`'s wrong claim. The test still compiles and passes; these need a re-review and a fix before LEDGER `reviewed` can be set.
- Stub `tr_pex::from_compact_ipv6` and similar forward stubs are `unimplemented!` by design (D-022).
