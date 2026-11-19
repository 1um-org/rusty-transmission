# RS-16 fixer note (B67-TS)

## Round 1 (e4353bef)
- scripts/asan.sh doc test uses `$tgt`; scripts/disk-compat.sh dead `cleanup()` removed; scripts/swarm.sh compose base array and service list each written once; scripts/difftest-parsers.sh `bs()` defined once; scripts/rpc-diff.sh one `mkd` docker-create function.
- tr-libnatpmp-sys build.rs: each define listed once; tr-wildmat-sys, tr-crcany-sys build.rs: one-element loops replaced by direct calls.
- tools/line-check/tests/cli.rs: `line_check` takes `&Path`.

## Round 2
Done:
1. UNS-20 rest. tr_dht__API `get_nodes` (slices, counts capped at the slice lengths), `ping_node` (new `tr_dht__PingAddr` enum of `&sockaddr_in`/`&sockaddr_in6`, size taken from the referent), `init` (`&[u8; 20]`, `Option<&[u8; 4]>`) and `uninit` are safe fns; the FFI call is inside the default impl with a `// SAFETY:` note. `periodic` and `search` stay `unsafe fn` (C callback and context pointer). Mocks updated: tests/dht_test.rs (inherent mock methods and the `SharedDht` impl; the mock's id copy is a safe `copy_from_slice`), tools/difftest/src/lib_dht.rs. Call lines in tr_dht.rs forced (ping_node x2, get_nodes, init). DEVIATIONS row tr_dht.026 text updated. The 3 dup2 are one (`common::split_stdout`).
2. tools/difftest/src/common.rs (included with `#[path]` by the three bins and tests/lib_regress.rs): `esc`, `hex`, `die`, panic hook and its text (`install_panic_hook`, `panic_text`), `status_err` (STATUS ERR record, 3 users), `refuse_closed_stdout`, `split_stdout`, `dh_with_peer` (DH setup of difftest-lib and difftest-peer). lib_dht.rs uses `common::esc`; its MockTimer inner timer is no longer `Option` (7 unwraps gone). difftest-lib.rs `mem_sto_spd` writes the mem/sto/spd block once; difftest-peer.rs `Reader::bytes` and the clientid id copy are slice copies. session_modes.rs: `torrent_from_obfuscated` uses `values().find(..).copied()`, `mode_idx = flags & 3` named (outside make_socketpair and C61's hunk).
3. tr-miniupnpc-sys, tr-libutp-sys, tr-libpsl-sys build.rs: each define written once for cc and bindgen. tr-crcany-sys and tr-wildmat-sys: bindgen `header(path)` (bindings.rs byte-identical).
4. scripts/lib.sh (root, `bounded`, `difftest_opt`); docker-ci.sh and docker-smoke.sh source it; docker-smoke.sh `start_healthy` for 8 container starts; the three difftest scripts use lib.sh for root and the shared options; disk-compat.sh `edit_json` for the three JSON-edit heredocs.
5. docker/swarm/compose.yml and docker/u11/compose.yml: YAML anchors (config output identical). compose.u8.yml: only the restart policy is left; daemon-entry.u8.sh folded into daemon-entry.sh (`if [ -f /cfg/u8-overrides.json ]` block) and deleted; the duplicate /cfg driver mounts are gone, scen_u8.py `CFG_ROOT = "/cfgs"`. Record for GS u8: the config diff is exactly the removed `/cfg/<daemon>` volumes, the removed `daemon-entry.u8.sh` mounts and the entrypoint `/swarm/daemon-entry.sh` instead of `/swarm/daemon-entry-u8.sh` (ci-logs/gr-B67-RS16-compose-golden.log).
6. tools/line-check: `run` split into `parse_args` and `check_files`; `compare` writes the first-mismatch recording once (`note`); one shared `upstream_dir` (tests/support/mod.rs); `scaffold` is generic over `AsRef<str>` so main borrows the arguments instead of `arg.clone()`.
7. scripts/upstream-watch.py: `main` split (`parse_args`, `output_paths`, `summary_line`); verified offline on a fixture repo.

Skipped: docs/audit/batches/B67/RS-16-skipped.md.

Unsafe: libtransmission count-unsafe total 2045 -> 2040. tr_dht.rs 44 -> 44 (4 `unsafe fn` -> 4 inner `unsafe` blocks in the default impls: moved, not removed; the call-site blocks stay because they dereference `mediator_`). tests/dht_test.rs 11 -> 6 (removed 5: 4 `unsafe fn` and the id `copy_n` block). tools (grep `unsafe`, lines): 43 -> 37; `libc::dup2` 3 -> 1; `unsafe fn` 6 -> 2 (periodic, search in lib_dht.rs). No new unsafe without SAFETY; count-unsafe prints no MISSING.

Tests: `cargo test -p libtransmission --lib dht` 17 passed before and after (ci-logs/gr-B67-RS16-dht-golden-before.log, -after.log); `cargo test -p difftest` lib_regress 5 passed before and after (-difftest-tests-before/-after.log); `cargo test -p line-check` 15 + 10 passed (-line-check-tests-after.log); fmt ok; `cargo clippy --workspace --all-targets -- -D warnings` clean (-clippy.log); devcheck 0 findings before and after.

Golden: ci-logs/gr-B67-RS16-difftest-golden.log (three bins before/after, 137 output files: 131 byte-identical, the rest differ only by the panic location line of a panic in the tool's own code and log timestamps), -line-check-golden.log (over the whole repo, identical), -sys-golden-r2.log (5 bindings.rs and the cc/define lines identical), -shell-r2.log (bash -n, cheap paths, start_healthy stub test, edit_json, upstream-watch fixture), -compose-golden.log, -upstreamwatch-fixture.sh.

`//|` check: `git diff e4353bef -- tr_dht.rs tests/dht_test.rs | grep -E '^[-+]\s*//[|@]'` prints nothing.

Verified by (cell gate): GL (difftest-lib: lib_dht, common.rs), GP (difftest-parsers.sh, main.rs), GPe (difftest-peer.rs, session_modes.rs, difftest-peer.sh), GK (disk-compat.sh edit_json), GS u8 (compose.u8.yml, daemon-entry.sh fold, scen_u8.py /cfgs) plus a plain swarm scenario (daemon-entry.sh, compose anchors), G0 (libtransmission dht tests, sys build scripts, line-check tests), docker-ci (docker-smoke.sh start_healthy, lib.sh), amd64-tests, GRPC and GA smoke as in round 1.
