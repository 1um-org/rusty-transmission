# Phase 4 handover (differential and integration validation)

Branch `port`. Start 63e6f7a (Phase 3 closed), end at the commit that adds this file. Decisions D-161 to D-1xx. Per-unit log: `handover/phase-4-wip.md`. Brief: `handover/coord-brief-phase-4.md` (X1-X8). Unit outputs: `docs/phase4/`, logs `ci-logs/*-p4*`.

## Exit criteria

| Criterion | Status | Evidence |
|---|---|---|
| X1. Swarm, Rust↔C++ both directions, private tracker, data verified, all PLAN scenarios | **met** | `docker/swarm/`, `tools/swarm/`, `scripts/swarm.sh` (internal networks, local tracker HTTP+UDP, local DHT lab, local web seed). U5 base (rs→ref, ref→rs, ref→ref, rs→rs, mixed seeders/leechers; SHA-256 verified), U7 30 scenarios × 2 (magnet, encryption modes, µTP/TCP, HTTP/UDP trackers, PEX, LPD, DHT, web seeds), U8 9 scenarios × 2 (move, rename, verify with corruption, remove, queueing, speed limits up/down, watch dir, blocklist): `docs/phase4/U5-swarm.md`, `U7-swarm2.md`, `U8-swarm3.md`, D-176. Final rerun on HEAD binaries: `docs/phase4/VR-b.md` (all pass; `u8-watch` harness race fixed in RF10, see below). |
| X2. RPC differential | **met** | `scripts/rpc-diff.sh`, `tools/rpcdiff/`: 2944 requests (every method, legacy + JSON-RPC, malformed, `transmission-remote`-captured, rpc-test seeded), 2942 identical, 2 explained (1-ULP FP-contraction artefact of the aarch64 reference build), 0 Rust bugs; error codes/messages identical (`docs/phase4/U3-rpc.md`, D-165). Rerun on HEAD: VR-b. |
| X3. On-disk compatibility | **met** | `scripts/disk-compat.sh`: settings.json, stats.json, bandwidth-groups.json, queue.json, resume, .torrent/.magnet, blocklist .bin written by either load in the other with the same RPC view, both directions, round trips, 4 cold cases; files byte-identical except clocks and the random password salt (`docs/phase4/U4-disk.md`, D-166). |
| X4. Differential tests/fuzzing: replaced-library rows, Phase 3 fixes, parsers | **met** | Parsers benc/JSON/metainfo/magnet ~10k inputs (+40k exploration), 0 translation errors (`U1-parsers.md`, D-163). Replaced libraries fmt (formatters + show/create/edit/remote whole-program), fast_float, utfcpp, wide-integer, small, sigslot (unused); Phase 3 fixes tr_dht.020, remote.361, session.455 agree (`U9a-replaced-libs.md`). Peer wire: 8 modes, 21455 inputs incl. the real `tr_peerMsgs` dispatcher and handshakes, 0 differences after fixes (`U9b-peer-msgs.md`). D-170, D-175. |
| X5. Sanitizers + Miri on the carried list | **met with stated gaps** | ASan (nightly) on the daemon smoke and the full test suite: 0 memory errors; leaks only the gtest shim's intentional `Box::leak`. Miri via native-lib shims: real aliasing/provenance UB found and fixed (F-01..F-05, N-02, N-03; test-side F-07, F-09), SB UB 167→16, TB 31→4; remaining F-06, F-08 (native-lib limits), N-01 (test-mock re-entrance) accepted (D-164). Gap: most carried items need a `tr_session`, which Miri cannot build (no `fcntl` F_OFD_SETLK, no FFI callbacks); they are covered by ASan only, which does not see aliasing UB (`docs/phase4/U2-memcheck.md`, `miri-list.md`). Final recheck VR-a: fixed tests clean under SB and TB. |
| X6. Soak | **partly met (bounded; one open event)** | 8-hour soak (D-171) instead of multi-day: 2 Rust + 2 reference daemons, ~40 torrents, continuous churn, 7.97 h covered, 480 samples/daemon (`docs/phase4/U6-soak.md`, `U6-soak-results.md`, `ci-logs/soak-p4/`). 1190 completed downloads, 1562 verifies ok, 0 RPC errors, 0 crashes/restarts, all daemons exit 0. No Rust leak (last-6-h RSS slope +0.1/+0.4 MiB/h, fds flat; Rust RSS ~half the reference's). CPU 3.5x the reference, explained by F-U10c-1 (fixed after the soak started; the soak binary predates the fix). **Open:** one Rust-only stall (rs2, L05, 128 KiB left, 2 min 18 s with two complete seeders, 1 in 1190 downloads; suspected request bookkeeping/endgame in `peer_mgr.rs`/`peer_msgs.rs`, plus a piece-speed figure that did not decay) — unit U11 (repro at debug log level; fix + regression test if it reproduces). |
| X7. Real bugs fixed with regression tests; no test weakened; nothing published | **met** | See "Bugs fixed". Tests 741 → 758 passed, 0 failed, 14 ignored; no test weakened (test-side Miri fixes keep assertions, VR2). Only internal Docker networks and locally generated torrents (except X8, not run). |
| X8. Standing acceptance test: real legal multi-file torrent from the public network, Rust daemon in Docker, 100% + verified | **NOT MET** | Spawning the worker for the public download was denied twice by the Claude Code permission classifier ("Unsanctioned Communication", D-168); not worked around. Delivered instead: `scripts/real-torrent.sh` (TORRENT_URL/FILE, EXPECT_INFOHASH, EXPECT_CHECKSUMS, IMPL=rust/ref/both, BIN_DIR/IMAGE for Phase 5) validated by `--local-selftest` on an internal network for both implementations (peer + web seed, peer only, web seed only; checksums equal; clean exit) (`docs/phase4/UA-real-torrent.md`, D-172). The real run needs the user's authorisation of public network access, or a user run of the script. |

Final verification on HEAD (VR-a, `docs/phase4/VR-a.md`): `scripts/ci.sh` CI PASSED; pass-compare 558/558 + 6/6; stubs 0/0; unsafe 4273 / SAFETY 4257 / MISSING 0; devcheck 0; smoke 29 PASS; ASan smoke 0 errors. Later commits (U10d/U10e/RF10) re-ran tests (758 passed), fmt, clippy, line-check, unsafe and devcheck clean.

## Bugs fixed in Phase 4 (all with regression tests)

| Id | Bug | Fix | Test |
|---|---|---|---|
| F-U5-1 | Daemon abort `RefCell already mutably borrowed`: daemon main thread read session bandwidth while the session thread clamped it (upstream reads racily) | `band_` → `Mutex` (DEV bandwidth.006, 7a83ee1) | U9c concurrent-read test (fails pre-fix) + swarm `mixed`/`limit-rs-rs` 5/5 |
| F-U5-2 | LTEP handshake `v` built from a temporary and stored as a view: garbage client name sent to every peer (use-after-free) | static value (DEV peer_msgs.462) | U9c test (fails pre-fix); swarm client_name check |
| A1 | NaN formatted `NaN` instead of `nan`/`-nan` (visible in `transmission-remote -f`) | `shim/fmt.rs` (5e6e3b4) | un-ignored U9a test |
| A2 | `tr_clientForId` wrong client for `-WT`/`M`/`Q` prefixed ids (equal_range replacement) | literal libstdc++ `equal_range` shim (DEV clients.015) | un-ignored U9a test; 1819/1819 |
| F-U10c-1 | MSE Diffie-Hellman 20x slower than upstream (bit-serial bigint division): 5-7x reference CPU with many seeds and peer churn, stalls the event loop | Knuth Algorithm D in `shim::wide` (DEV shim.wide.001, 7009c8e) | U10e `wide_regress` (7 tests incl. release perf guard) |
| Miri F-01..F-05, N-02, N-03 | Stacked/Tree Borrows UB (const_cast pattern, narrow provenance, sockaddr reinterpretation, dirent, global guard) | U2b c742e43, RF2 f4627ae | the named tests under `scripts/miri.sh` |

## Not fully met / open

- **X8 public real-torrent download: not run** (permission denied, D-168). Script ready.
- **Soak: 8 hours instead of multi-day** (D-171), with the pre-U10d binary (its CPU figures include the slow DH). **U11 open:** the Rust-only last-piece stall seen once in the soak is not yet reproduced or explained.
- **Miri coverage:** session-dependent carried items covered by ASan only; `peer_mgr_wishlist_test` times out under Miri; accepted F-06, F-08, N-01.
- **Faithful upstream bugs logged, not fixed** (PLAN §3 rule 4): UB-variant_benc-001 (huge double to benc: Rust panics where C++ overflows a stack buffer; not reachable via RPC), UB-rpc-400/401/402 (negative `alt_speed_time_end` hangs the event loop, empty batch unanswered, infinite ratio written as invalid JSON), UB-session-552 (group limits lost on restart), UB-utils-004 (`tr_num_parse_range` INT_MAX loop). Debug builds abort on faithful `TR_ASSERT`s for some crafted inputs (D-163(c)): ship release builds.
- **Cross-thread `Cell`s in `completion.rs`** written by the verify thread (same as upstream; no panic path): Phase 6.
- Explained differences: 1-ULP JSON doubles vs the aarch64 reference build (FP contraction), `transmission-remote -l` order of equal keys beyond 16 rows.

## What Phase 5 needs (PLAN §4 Phase 5)

- Runtime image (`docker/daemon/Dockerfile`, not yet made): release build of daemon + utils, required shared libs (libcurl, libssl/libcrypto), CA certificates, `upstream/web/public_html` at `TRANSMISSION_WEB_HOME`; amd64 and arm64 (everything so far ran on aarch64 only).
- Smoke tests from the Phase 4 suite against each image: `scripts/smoke-webui.sh` (`BIN_DIR`), `scripts/real-torrent.sh` with `IMAGE=` (local selftest; and the public X8 run once authorised), a short `scripts/swarm.sh rs-to-ref ref-to-rs mixed` (needs an `RS_BIN`/image switch), `scripts/rpc-diff.sh` subset.
- Toolchain: stable 1.100.0 builds; the dev image also carries a pinned nightly for Miri/ASan only.
- Keep the Phase 4 suites runnable: `scripts/difftest-{parsers,lib,peer}.sh`, `rpc-diff.sh`, `disk-compat.sh`, `swarm.sh`, `soak.sh`, `miri.sh`, `asan.sh`.
