# Phase 6 WIP (Rust improvements)

Live state for the Phase 6 COORD. Brief: `handover/coord-brief-phase-6.md`. Baseline tag `port-1to1-baseline` = 31c323b (local only). Decisions D-601+.

## Exit checklist (D-601; PLAN §4 Phase 6 has no exit line, this one is binding)

- Z1. Every unit of batches 1-3 below integrated on `port` with gates G1-G5, or deferred with a reason in DECISIONS.
- Z2. `unsafe` metric (PLAN §3 rule 6): baseline vs final, excluding and including `shim/`, per module; no module grows; 0 MISSING SAFETY.
- Z3. Phase 4/5 carried items: UB-peer_io-001 fixed with a regression test; cross-thread `Cell`s in `completion.rs` fixed; UPSTREAM_BUGS triage done and the "fix" set fixed with regression tests; Miri re-run on the carried list with no new UB.
- Z4. `Result`-based errors, concurrency/API changes and "replace a kept C library" each considered with a recorded decision (pilot where done).
- Z5. Final VR on HEAD: `scripts/ci.sh` PASS; tests passed >= baseline, 0 failed, ignored <= baseline; all Phase 4 differential suites re-run (parsers, lib, peer, rpc-diff, disk-compat, swarm subset, miri, asan smoke) matching the reference except recorded bug-fix differences; `NO_CACHE=1 scripts/docker-ci.sh` PASS on arm64 and amd64.
- Z6. LEDGER/DECISIONS name every module whose 1:1 mapping was dropped; `handover/phase-6.md` written.

## Worker toolkit (D-602)

```
MAIN=/Users/amartins/Desktop/1um/rusty-transmission
U=<unit>                      # e.g. u1
WT=$MAIN/target/wt/p6-$U
git -C $MAIN worktree add -b p6-$U $WT port        # once; reuse if it exists
RUN="timeout 5400 docker run --rm -i --name p6-$U-build -v $WT:/w -v $MAIN/upstream:/w/upstream:ro \
  -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w \
  -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=3 rusty-transmission/dev:latest"
$RUN cargo test -p libtransmission <filter>                       # inner loop
$RUN bash /w/scripts/ci-inner.sh > $MAIN/ci-logs/ci-p6-$U.log 2>&1  # full gate G2 (last line must show CI PASSED)
```
Workers commit on `p6-$U` in `$WT`; deviation / ledger / upstream-bug rows go into `docs/phase6/$U.md` (in the worktree commit), not into the shared files. Integration (main tree, `port`, `target/linux`): cherry-pick, append rows, `scripts/ci.sh`, G3 checks, commit. (Toolkit verified by U0a; corrections recorded there.)

## G3: differential checks per module (Phase 4 suites, run on `port` after integration)

| Modules | Checks |
|---|---|
| benc, variant*, torrent_metainfo, magnet_metainfo, announce_list, quark, utils parsing | `scripts/difftest-parsers.sh` |
| shim fmt/fast_float/utf8/wide/small, observable, clients, utils of show/create/edit/remote | `scripts/difftest-lib.sh` |
| bitfield, clients, peer_mse, crypto_utils*, tr_arc4, handshake, peer_msgs, peer_io, tr_buffer, announcer_http | `scripts/difftest-peer.sh` |
| rpcimpl, rpc_server, variant_json, api_compat, session, torrent, quark | `scripts/rpc-diff.sh` |
| resume, variant*, session settings, stats, blocklist, file_posix, torrent_ctor | `scripts/disk-compat.sh` |
| net, peer_*, bandwidth, tr_utp, tr_udp, tr_dht, tr_lpd, announcer*, web*, webseed, watchdir*, verify, cache, open_files, completion, session, torrent | `scripts/swarm.sh` (relevant scenarios; `list`) |
| modules in `docs/phase4/miri-list.md` | `scripts/miri.sh <module>` |
| any | `scripts/smoke-webui.sh` |

## Units

Status: todo / running (worker) / done (commit, evidence).

### Batch 0 (no code; parallel)
- U0a baseline + toolkit check (haiku): `scripts/ci.sh` on HEAD (tests passed/failed/ignored, unsafe/SAFETY totals excl. shim, plus a shim-only count); prove the worktree toolkit (build + one test in `target/wt/p6-u0`), fix the commands if needed. Out: `docs/phase6/U0-baseline.md`. — todo
- U0b unsafe inventory (haiku): per module, unsafe sites by kind (FFI call, raw-pointer deref, `shim::Global`, Box into/from_raw, raw slice/sv, `unsafe fn`/`impl`, other), worklist flag, test coverage. Out: `docs/phase6/U0-inventory.md` + `.csv`. — todo
- U0c UPSTREAM_BUGS triage (sonnet): each UB-* → fix in P6 (reachable from RPC/network/disk input, Rust panic/UB, real-use impact) / leave (with reason). Out: `docs/phase6/U0-ub-triage.md`. — todo

### Batch 1 (code; stable leaf modules + the two carried fixes; sonnet, worktrees)
- U1 small leaves: bitfield, lru_cache, observable, tr_arc4, error, interned_string, session_id. — todo
- U2 strings/values: tr_strbuf, values, quark, benc, serializer. — todo
- U3 watchdir, watchdir_base, watchdir_generic, watchdir_inotify, platform. — todo
- U4 crypto: crypto_utils, crypto_utils_openssl, peer_mse. — todo
- U5 fix UB-peer_io-001 (`utp_read_drained()` after the pulse-path read; `ci-logs/u11-p4-drained.patch`, `docs/phase4/U11-stall.md` §6) + regression test. — todo
- U6 fix cross-thread `Cell`s in `completion.rs` (verify thread) + regression test. — todo
- I1 integration + G3; D1 `scripts/docker-ci.sh`. — todo

### Batch 2
- U7 parsers: variant_benc, variant_json, api_compat.
- U8 POSIX file layer: file_posix, file, inout, file_capacity; `Result`-based internal errors pilot (public `tr_error` API unchanged) → Z4.
- U9 clients, magnet_metainfo, web_utils, blocklist.
- U10 log, tr_getopt, utils_ev, timer_ev.
- U11 `shim::Global` design study (analysis only): can `unsafe fn get` become safe (thread ownership / Mutex / OnceLock) without re-entrancy deadlocks; per-global access map → decision.
- I2 + D2.

### Batch 3
- U12 UB fixes from the U0c "fix" set (grouped by file; worklist modules bug-fix only).
- U13 `shim::Global` change if U11 says go.
- U14 net, peer_socket, tr_udp, tr_utp (FFI wrappers).
- U15 session_thread, verify, cache, file_piece_map, torrent_files.
- Z4 decisions (concurrency/API, C library replacement).
- I3 + D3, then VR (Z5) and `handover/phase-6.md`.

Large, upstream-churning modules (session, torrent, peer_mgr, rpcimpl, announcer*, web, webseed, peer_msgs, handshake, resume) are deliberately left for a later tranche (G5 / PLAN "refactor stable modules first"), except bug fixes.

## Log
- 2026-11-16: tag `port-1to1-baseline` (31c323b); brief + this plan (D-601, D-602).
