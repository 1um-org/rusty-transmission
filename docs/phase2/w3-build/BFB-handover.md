# P2W3 build-fix layer LB: handover (BFB, partial)

## Done
- LB added: lib.rs/tests/mod.rs regenerated (GEN_MODS_EXCLUDE = LC/LD modules); stubs/open_files.rs deleted; stubs/peer_mgr.rs added (forward stub for tr_pex, D-022).
- `cargo build -p libtransmission --all-targets`: 0 errors (log scratchpad BFB/build11.log).
- watchdir_test.rs fixed by a build-fix sub-worker (watchdir_test.001-005 in DEVIATIONS.md); DISABLED_retry carries #[ignore].
- Deviation ids added to DEVIATIONS.md for all LB changes (tr_dht.006-016, blocklist.010-012, session_thread.001-005, shim.conc.001, watchdir_base.002/003, watchdir_generic.002, dht_test.001-007).

## Test run (ci-logs/cargo-test-p2w3-BFB.log)
- 400 passed, 2 failed, 9 ignored.
- FAILED: DhtTest.loadsStateFromStateFile (dht_test.rs:1082 id mismatch, 1086 nodesString mismatch) and DhtTest.loadsStateFromStateFileExpiredId (dht_test.rs:1141 nodesString mismatch). Classification not yet done: likely code translation in tr_dht load path (state file read into mock id/nodes) or test translation (expected values from mock not set); needs investigation against upstream tests/libtransmission/dht-test.cc (path is upstream/tests/libtransmission/tr-dht-test.cc does not exist; find the dht test name under upstream/tests).

## Remaining
1. Classify and fix the 2 DHT failures (no weakening).
2. scripts/ci.sh must end CI PASSED (fmt, clippy, line-check, count-unsafe MISSING 0; watch the SAFETY notes added in tr_dht.rs, session_thread.rs, dht_test.rs).
3. pass-compare (tools/pass-compare) to expect 274/274/0 missing; write ci-logs/pass-compare-p2w3-BFB.txt and ci-logs/ci-run-p2w3-BFB.log.
4. Write docs/phase2/w3-build/BFB.md; commit with pathspec, message "P2W3 BFB: build-fix layer LB" and trailer `Co-Authored-By: Claude <noreply@anthropic.com>`.
