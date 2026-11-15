# Phase 4 WIP (differential and integration validation)

Branch `port`. Start 63e6f7a (Phase 3 closed). Brief: `handover/coord-brief-phase-4.md` (exit criteria X1-X7). Unit outputs go to `docs/phase4/` and `ci-logs/*-p4-*.log`. Decisions from D-161.

Start state: working tree clean at COORD1 start.

## Units (in order; one at a time, each closed before the next)

Bugs found in a unit are fixed inside that unit (fix sub-unit + regression test by a different agent + rerun), before it closes.

| Unit | Content | Exit | Status |
|---|---|---|---|
| U0 | Survey (no code): reference image contents (binaries, build tree, libtransmission static libs/headers usable to build C++ drivers), Rust binaries and how to build them in the dev image, `scripts/smoke-webui.sh` reuse, nightly/Miri/ASan availability in the dev image (offline?), Docker network options; consolidate the carried Miri list into `docs/phase4/miri-list.md` (items, file, test to run) | infra for all | **closed** D-162 (3878cc0) |
| U1 | Parser differential, Rust vs C++: benc, JSON (parse + serialize, byte-for-byte where upstream tests demand), torrent metainfo, magnet. C++ driver built against the reference build tree; Rust driver in the workspace; corpus = upstream test assets + deterministic seeded mutations (bounded); canonical output diff. Script under `scripts/`, results `docs/phase4/U1-parsers.md` | X4 | **closed** D-163 (aff0b2e) |
| U2 | Miri on the carried list (`docs/phase4/miri-list.md`) and ASan (nightly `-Zsanitizer=address`) on the daemon running the smoke script + unit tests where feasible | X5 | **closed** D-164 (daa1de4, c742e43, 1fcc976, 2b7f31e, f4627ae) |
| U3 | RPC differential: both daemons in Docker on a local network, same request sequence (seeded from `tests/libtransmission/rpc-test` cases and `transmission-remote` command lines, every method incl. error cases), JSON diff after normalising volatile fields; every difference fixed or justified `docs/phase4/U3-rpc.md` | X2 | open |
| U4 | On-disk compatibility: config dir (settings.json, resume, torrents, stats.json, dht.dat if any) written by each daemon loaded by the other, both directions; checked via RPC state | X3 | open |
| U5 | Swarm base: Compose file, private local tracker (HTTP + UDP), locally generated torrents (several sizes, single + multi-file), Rust seed → C++ leech and C++ seed → Rust leech over TCP, data verified by hash | X1 | open |
| U6 | Soak start: detached bounded soak on the U5 swarm (many torrents, sampling RSS, fds, CPU of both daemons) with `timeout`; length recorded in DECISIONS | X6 | open |
| U7 | Swarm scenarios 2: magnet, encryption modes (required/preferred/tolerated), µTP-only vs TCP-only, UDP tracker, PEX, LPD, DHT (local bootstrap only), web seeds (local HTTP server) | X1 | open |
| U8 | Swarm scenarios 3: move/rename/verify/remove, queueing, speed limits, watch directory, blocklist | X1 | open |
| U9 | Differential tests for `replaced-library` rows (fmt format specs, rapidjson→serde_json output, fast_float/utfcpp/wide-integer, small containers, sigslot) and the three Phase 3 behaviour fixes (tr_dht.020, remote.361, session.455); peer-message parser differential | X4 | open |
| U10 | Soak collect + analysis; final verification (`scripts/ci.sh`, pass-compare, count-stubs, smoke); `handover/phase-4.md` | all | open |

## Log

(append per unit: worker ids, commits, decisions, evidence paths)
- U0 (haiku, 3878cc0): `docs/phase4/U0-survey.md`, `docs/phase4/miri-list.md`. Reference image keeps build tree `/opt/transmission-build` + source `/opt/transmission-src`; verified C++ driver compile/link recipe in the survey §1; reference daemon answers RPC; python3 in both images; compose v5.1.2 on host; bridge networks work. Dev image: stable 1.100.0 only, no nightly/miri/rust-src, network reachable. Host has no `timeout` (use it inside containers, or `perl -e 'alarm N; exec @ARGV'` on the host). Both images aarch64. Closed D-162.
- U1 (sonnet, aff0b2e): `scripts/difftest-parsers.sh`, `tools/difftest/` (C++ + Rust drivers, corpus generator, repros), `docs/phase4/U1-parsers.md`, `ci-logs/difftest-parsers-p4*.log`. Default run (3000 mutants/mode, seed 20261115): benc 2531/0 differ, json 2590 (12 differ), metainfo 2579/0, magnet 2492/0; 40000-run same classes. Class A (translation bug) 0. Class B: huge double (>=~1e57) serialised to benc: C++ stack overflow UB, Rust bounded + panic (UB-variant_benc-001, DEV variant_benc.005). Class C: 1-ULP JSON double parse difference, aarch64 GCC FMA contraction in the reference build; C++ rebuilt with -ffp-contract=off agrees with Rust. Class D: debug-profile-only faithful TR_ASSERTs (empty/duplicate JSON key, piece length < BlockSize). Closed D-163.
- U2 (sonnet daa1de4): pinned nightly + miri + rust-src in `docker/dev` (stable stays CI toolchain); `scripts/miri.sh` (native-lib `libtrnative.so` + `scripts/miri-native/shims.c`), `scripts/asan.sh`, `scripts/asan-leaks.py`; `docs/phase4/U2-memcheck.md`, `docs/phase4/miri-list.md`, `ci-logs/miri-p4.log`, `ci-logs/asan-p4.log`. ASan: smoke + 700 tests, 0 errors; leaks only gtest-shim `Box::leak`. Miri SB 167 UB over the 28 listed modules. U2b (sonnet c742e43, 1fcc976): fixed F-01 (variant const finders), F-02 (metainfo info-dict pointer), F-03 (net from_sockaddr), F-04 (dirent d_name), F-05 (log/global guard, M-11 RS-3), test-side F-07/F-09, newly unmasked N-02 (clients.rs) N-03 (api_compat); SB UB 167→16, TB 31→4. VR2 (haiku review, 2b7f31e): 21 files OK, 2 findings in net.rs fixed by RF2 (haiku f4627ae; from_sockaddr now `unsafe fn`). Tests 741/0/14, line-check 163, devcheck 0. Remaining (accepted D-164): F-06 announcer_udp mediator wildcard provenance (native-lib), F-08 curl_version_info (native-lib), N-01 ip_cache re-entrant `&mut self` in test mock only. Closed D-164.
