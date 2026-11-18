# COORD 34 handover (track C, cell C34) — wave closed

State: cell C34 = BUG-49 integrated on `port` at 1533b47a (fast-forward; base 54c7ea14). BUG-55a NOT STARTED. D- block D-4000..D-4099: used D-4010 (BUG-49), D-4040 (gate); next free D-4041. Toolkit target/sched/c34-toolkit.md, gate brief target/sched/c34-gates.md. Branch C34 and worktree target/wt/C34-BUG49 left (sources only; build dir deleted). Gates ran in copy root target/c33root-1 (synced to C34 HEAD with git archive; has upstream/).

Done:
- BUG-49 (81ba79e8 code+tests, 3bd96856 records, DEV log.010): safe slice/&CStr/&'static str forms (tr_logAddMessage_str, tr_logGetQueue_vec, tr_strv_to_buf_slice, tr_env_key_exists_cstr, set__3_cstr, tr_crc32c_slice, tr_rand_buffer*_slice, sha add_slice, tr_clientForId_buf, bitfield set_raw_slice/set_from_bool_slice); daemon uses the Vec queue; difftest-lib A15-B23 slice caller; A12-B17 b &= a assertion; EnvGuard in utils_test.rs; .cargo/config.toml force = true; new crates/libtransmission/tests/log_queue.rs. Already on port before: tr_locale_set_global, tr_wildmat, tr_spawn_async.
- Gate (D-4040): G0 ci-logs/ci-C34.log 1124/0/12 (port 1116), unsafe 3631 -> 3604, MISSING 0, devcheck 0; env tests x4 threads twice ci-logs/env4-C34-{1,2}.log 48 passed; GL ci-logs/difftest-lib-C34.log = C33 (57).

Next:
- BUG-49 rest (DEFERRED, raw forms kept as thin wrappers): callers in A/B-held files peer_msgs.rs, handshake.rs, peer_mgr.rs, session.rs, tr_dht.rs, announcer_http.rs, benc.rs, torrent_metainfo.rs, variant_json.rs, resume.rs, completion.rs, rpc_server.rs, tests/test_fixtures.rs (EnvGuard should move there), difftest-peer.rs; then drop the raw forms. List: docs/audit/batches/C34/BUG-49-fixer-note.md. Dead x509 and *ToBuf: DC.
- BUG-55a: caller list target/sched/c34-bug55a-callers.txt (15 files, 117 fns). Overlaps track B (tests/move_test.rs, rename_test.rs, test_fixtures.rs, difftest_peer/session_modes.rs) and A35 (tests/c30_ses_regress.rs). Start when B31 is on port and A35 frees c30_ses_regress.rs. daemon.rs is free now.
- Unchanged from coord-33: BUG-24 test hunks, BUG-43b mediator sendto, RW-20/21 etc.

Gotchas:
- .cargo/config.toml `force = true` overrides RUST_TEST_THREADS from the env: pass `-- --test-threads=N` on the command line.
- devcheck in a worktree with empty upstream/ reports ~1800 false e-locator findings: run against a root with upstream/.
- Gate logs written to $MAIN/ci-logs block the port fast-forward as untracked files: write them in the worktree, or remove the identical copies before merging.
