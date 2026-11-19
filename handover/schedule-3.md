True at `port` ccb86919 (D-697: A68 landed; A63, B65, B67, C61 gated but not on port; BUG-78 first; RW-31c..f NO-GO; PORT-02 retrofit).

# Audit schedule 3: state, owed items, next cells (COORD 70, 2026-11-19)

Replaces schedule.md and schedule-2.md; removed handover files are in commit 3ca2bbef (`git show 3ca2bbef:handover/<file>`).
Sources: `git log port`, DECISIONS to D-697 and COORD blocks to D-7499, `handover/coord-40.md`..`coord-68.md` (coord-61, 63 untracked in the main checkout; coord-65, 67 on branches B65, B67 and in `target/wt/B67/handover/`), `target/sched/inflight-*.txt`, `docs/audit/PLAN-units-*.md`.
Paths drop `crates/libtransmission/src/`. Hot files: S `session.rs`, T `torrent.rs`, PM `peer_mgr.rs`, PMsg `peer_msgs.rs`, R `rpcimpl.rs`, RS `rpc_server.rs`, V `variant*.rs`, FX `tests/test_fixtures.rs`, CG `Cargo.toml/Cargo.lock/vendor`. W = wide (one opus worker, list in `handover/wide-files.md` or written before start). Re-check plan/grep file lists with `cargo check` before publishing an in-flight list.
No V66 verification report (COORD 66, D-690) is in DECISIONS on `port`: its result is unknown; `target/verify.lock` still exists.

## 1. Status of every unit (203 = 193 of schedule at 7d005f20 + BUG-72, D-688; BUG-73..78 and HK-18, D-692; HK-19, D-693; PORT-02 new, D-695)
Each unit appears once. "@5ac6a593" = done before a3471b84 (its schedule-3, unit docs). The old PORT-02 (32-bit check lane, closed D-672) is PORT-32 since D-7600 (COORD 70); the new PORT-02 is the C-port retrofit (D-695, D-697).

### 1a. Done (151)
| Group | Units | Evidence |
|---|---|---|
| HK (19) | HK-01..14, UNS-00 | @5ac6a593 |
| | HK-15, HK-16, HK-17 | b86e599a D-5302, c5ce75c8 D-5303, e3048fa3 D-5301 |
| | HK-18 (swarm u8 speed checks over whole bandwidth ticks, tolerance 0.05) | A68 e3aaac0e, D-7450, D-7490 |
| BUG (86 of 88) | 01-10, 11a, 11b, 11c, 12, 14, 15a, 15b, 16a-c, 17, 19-21, 23-30, 31-38, 39-42, 43a, 43c, 43d, 44-47, 50a, 50c, 51a, 51b, 52-54, 56-68, 70 | @5ac6a593 (11c fbf06414, D-670; 70 D-667) |
| | 71; 13; 55b; 43b; 55a | 3f054c90 D-5050; 8006e139 D-670; 3539e074 D-670; f3d76779 D-5220; 9dbda94b D-5200 |
| | 49; 50b; 55c; 69 | 915959f0, 3839a956, 230c5ba7, b8ad2f1b (D-6410, D-6450, D-686); f825bcff D-679; 01242024 D-679; 7e5b3b34 D-674, D-5590 |
| | 72 (webseed Drop under the session lock) | B64 bc4e4df6, D-7020, D-7090 |
| | 74, 75 (+75c), 76, 77 | A68 2ca3dcb8 D-7410; 7fad5ac5, 684433b8 D-7420, D-7421; 0223f281 D-7430; e63d6598 D-7440 |
| UNS (23) | 13a, 13b, 13c, 17b, 20 (rest in RS-16, B67), 21, 22, 23, 24, 25, 26 | @5ac6a593 |
| | 12; 04; 05 | cfdf5f25 D-4710; b96f08d0, 2ac39f48 D-5307, D-677; a8cc0ba9, b267e264 D-5308 |
| | 01; 02; 06; 09a; 10; 11; 14; 16 | 82379136 D-6240; 6039827a D-6010; eba5bb3c D-6000; 3bf6728a D-5800; 6bdb0cf4 D-6321 (D-682); 3be44a6d D-6200; 5ea1cd97, a0a479e6, a381b6f0, dc0aa58c D-6420, D-686; 2e352f10, f9bdbbf2, b8ad2f1b D-6430, D-686 |
| | 08 | A59 19c88b5f, D-6510, D-687 |
| RW (22) | 02, 02b, 23, 28, 30 | @5ac6a593 |
| | 11; 26; 03; 04; 07; 05; 06 | c159d54e D-4720; c8cf803b D-4730; def81c97 D-5110; 2aa6d42c D-5120; a2209a69 D-5130; fd86d710 D-5400; 06beaf6e D-5410 |
| | 08; 16; 21; 27 | d9802852, 7dc5fbf2, caf5c1c4, eb100f43 D-6440, D-6460; f4a52a3b, 89b3fd27 D-6210; c3f097b6 D-6320; 8474b7aa D-6220 |
| | 12; 13a; 14 | A59 829e6355 D-6500; 32d8218b D-6520; 75849437 D-6530; D-687 |
| | 09; 10 | B60 2e8076e7 D-6601; e00c6ef3 D-6602; D-688 |
| | 24 | B64 fc645863, D-7010, D-689 (tr-curl-sys removed) |
| PORT (1) | PORT-32 (was PORT-02): closed without a lane (32-bit not a supported target) | D-672, D-5080, D-7600 (COORD 70) |

Batches complete: B10, B11 (NO_CACHE docker-ci on e40e2016, logs 4eb0bf6c, amd64 lane 1304/0/12, D-6450); B01..B09 earlier.

### 1b. Partial (9), gated not on port (14), open (29)
| Unit | Status | Open part, where written |
|---|---|---|
| UNS-07 rest | partial (dbaaa0f2, 02197f94 D-5710, D-678; A59 45d9d5c3, 9c790162 D-6511) | rest in §2 |
| UNS-09b | partial (fefa3176, D-5801, D-681) | rest in §2 |
| UNS-15 | partial (3839a956, 230c5ba7, D-6110; C55 D-6130; C58 D-6430) | rest in §2 |
| UNS-17a | partial (b4b9f128, b40287a8, D-6140) | rest in §2; D-670 conflict settled by D-6911, but D-6911 is on branch A63 only |
| UNS-18 | partial (4b9d6945, d757f100, f3e869e0, D-6300, D-685) | rest in §2 |
| UNS-19 | partial (ed53021e, 00b99944, D-5600, D-6040) | rest in §2 |
| PORT-01 | partial (319b84e3, 64a2186e, D-5802; web.rs rows D-6601; remote.rs rows D-7010) | open rows: blocklist.rs, shim/fmt.rs; 32-bit gate waived (D-672) |
| RW-15a | partial by design (B64 ec3902e4, D-7000, D-689): manager owns swarms by torrent id | RW-15b/c; `tr_swarm` `tor`/`manager` back-pointers stay |
| RW-20 | partial (B60 aedd2a1f D-6610); B65 adds id-keyed state (branch only, D-7100) | raw receivers of announce/scrape/flushCloseMessages/upkeep, `*mut tr_tier` walks; rest in §2 |
| **Gated, not on port** | | |
| BUG-73, RW-13b, RW-17 | gated, not on port: branch A63 89576152 (3 unit commits + gate record on f17b50ac); D-6910, D-6920, D-6930, D-6931, D-6940, D-6990; held by D-693 (§2a) | BUG-78 not yet on A63 (no test_fixtures.rs change in its diff) |
| RS-07, RS-08, RS-09, RS-10, RS-11 (with RW-20 rest, partial) | gated, not on port: branch B65 84896813 (base 07a54259); D-7100..D-7190; G0 ci-B65.log 1432/0/12 | D-694: integrates with B67 as one rebase |
| RS-13, RS-14, RS-16 (with UNS-20 rest) | gated, not on port: branch B67 bcab6863 (contains B65; base B65); D-7300..D-7390; G0 ci-B67.log 1470/0/12 | same rebase as B65 |
| RW-31a, RW-31b, RW-25 | gated, not on port: branch C61 b402ec30 (code 37f5c399 on port 7ef247e7); D-6710, D-6720, D-6730, D-6750; G0 1441/0/12, unsafe 2063 -> 1985 | held: C69 hang experiment, then OWNER ruling (D-694); note `docs/audit/batches/C61/RW-31-gonogo.md` on C61 |
| **Open** | | |
| BUG-78 | open (D-692, D-693): `tr_sessionInit` in tests without `global_state_lock`; no PLAN-units-bugs entry on port | test-code-only fix, added on A63 after its rebase |
| HK-19 | open (D-693): `asan-leaks.py` counts leaks made in test code as harness leaks; the non-lib ASan group re-runs the whole lib in parallel; scripts only; unit in `docs/audit/PLAN-units-hk.md` (COORD 70) | whole unit |
| PORT-02 | open, new (D-695, D-697): retrofit of the done third-party C ports: C line above each ported line, library's own tests reused where they exist, oracle tests kept | whole unit; starts after B65, B67, C61 land |
| UNS-03 | open | whole unit (dep 50b met) |
| RW-01, 15b, 15c, 18, 19, 22, 29, 31c, 31d, 31e, 31f | open (11) | whole units; §2 |
| RS-01..06, 12, 15, 17 (9), DC-01..05 (5) | open | whole units; §2 |

## 2. Open and partial units: unmet deps, files, width, size
Only unmet deps are listed. "A63", "B65", "B67", "C61" = waits for that gated cell to land on `port`.

### 2a. Gated cells: what waits on what
| Cell | Tip | Waits on | Order |
|---|---|---|---|
| A63 | 89576152 | BUG-78 (test-only fix) added after the rebase; full ASan rc 0; `target/verify.lock` until COORD 66 reports (D-693) | first |
| B65 + B67 | 84896813, bcab6863 | A63 on `port`; then one rebase of B67 (contains B65) onto `port`, one gate: G0, full ASan rc 0, their differential gates (D-694) | second |
| C61 | b402ec30 | C69 hang experiment (builds without BUG-72 on C61 and its base, stacks, at least 60 loops on the head), timer lateness comparison, 30-minute soak-like run; then the OWNER's ruling on RW-31a/b (D-694). C69 result: unknown (no record on C61) | after verification |

File holders (from `git diff --name-only port...<branch>`; code files only):
- A63 holds: S, R, T, peer_msgs.rs, bitfield.rs, tests/{bitfield,blocklist,c30_tor_regress,move,peer_msgs,rename,session}_test.rs, crates/daemon/src/daemon.rs (call lines). BUG-78 will add FX, S test module, tests/port_forwarding_natpmp_test.rs, tests/c30_ses_regress.rs, tests/rpc_test.rs set-up lines (inflight-A.txt).
- B65/B67 hold: announcer.rs, announcer_http.rs, announce_list.rs, announcer_common.rs, T, S (call lines), variant*.rs, torrent_{files,magnet,metainfo}.rs, magnet_metainfo.rs, makemeta.rs, verify.rs, block_info.rs, file_piece_map.rs, file_posix.rs, inout.rs, lock_file.rs, open_files.rs, watchdir_base.rs, watchdir_inotify.rs, web_utils.rs, blocklist.rs, mime_types.rs; B67 also: PM, peer_mgr_wishlist.rs, net.rs, utils.rs, log.rs, error*.rs, crypto_utils.rs, clients.rs, bitfield.rs, platform.rs, subprocess.rs, history.rs, tr_arc4.rs, tr_dht.rs, transmission.rs, version.rs, shim/* (all but iter.rs), scripts/*.sh, scripts/lib.sh, scripts/asan.sh, docker/swarm/*, docker/u11/compose.yml, tools/difftest/*, tools/line-check/*, tools/swarm/scen_u8.py, crates/tr-*-sys/build.rs (6), tests b65/b67 golden files.
- C61 holds: sys_net.rs, peer_socket.rs, RS, S (registration lines), timer_ev.rs, tr_udp.rs, tr_lpd.rs, utils_ev.rs, tests/net_test.rs, tests/timer_test.rs, crates/daemon/src/{daemon,daemon_posix}.rs, crates/daemon/tests/rw25_daemon.rs, crates/tr-libevent-sys/build.rs, tools/difftest/src/bin/difftest_peer/session_modes.rs, CG (Cargo.lock, crates/libtransmission/Cargo.toml, vendor/mio, vendor/wasi).
- Overlaps among the gated cells on S, session_modes.rs: whoever lands second rebases (D-683 pattern).

### 2b. Units
| Unit | Unmet deps | Files (hot) | W | Size |
|---|---|---|---|---|
| BUG-78 | – (goes first on A63) | FX, S test module, tests (list above) | | S |
| HK-19 | – | scripts/asan-leaks.py, scripts/asan.sh (B67 edits asan.sh), docs/audit/asan-allow.txt | | S |
| PORT-02 | B65, B67, C61 (hold utils.rs, net.rs, sys_net.rs, shim/*, tests) | utils.rs (wildmat, UNS-22), port_forwarding_natpmp.rs (libnatpmp, UNS-26), net.rs, sys_net.rs (libevent/evutil helpers, RW-08, RW-31a), shim/rapidjson.rs, shim/utf8.rs; checks libpsl (UNS-24), crc32c (D-695) | | M |
| UNS-03 | – (list free; B67 leaves shim/iter.rs, shim/fmt.rs, utils.rs:1267 alone) | shim/iter.rs, shim/fmt.rs, net, web_utils, webseed, announcer_http, R, PM, show.rs, remote.rs, utils.rs | W | M |
| UNS-07 rest | RW-15, RW-19, RW-20 | T, session, `tr_torrents` Box, start/stop/init/set_location | | M |
| UNS-09b rest | RW-13b (A63), RW-15 | PMsg, peer_io.rs, variant.rs, PM, T | | M |
| UNS-15 rest | – | log.rs (tzset; B67 edits log.rs); shim stdout needs a D-045 ruling | | S |
| UNS-17a rest | A63 (D-6911 closes the re-check) | announcer_udp.rs | | S |
| UNS-18 rest | RW-17 (A63), RW-22 | R, S (macro sites) | | M |
| UNS-19 rest | RW-25 (C61) | daemon.rs | | S |
| PORT-01 rest | UNS-03 (shim/fmt.rs); blocklist.rs (B65/B67 hold it) | blocklist.rs, shim/fmt.rs | | S |
| RW-01 | after the UNS units: UNS-03, UNS-07/18/19 rests | tr_strbuf.rs + 51 files (S, T, R, RS, FX) | W | M |
| RW-15b | RW-15a done; RW-13b (A63) | PM, T, PMsg (flush, pulse) | | L |
| RW-15c | RW-15b, RW-17 (A63) | PM, T | | L |
| RW-18 | RW-17 (A63) | S | | M |
| RW-19 | RW-18, RW-09 done; takes RW-27, BUG-11c rests | S (+6 areas) | W | L |
| RW-20 rest | B65 (id-keyed state is there); raw receivers need a deferred transport tick (D-691) | announcer.rs, announcer_udp.rs, announcer_http.rs, T (call lines) | | L |
| RW-22 | RW-17 (A63), UNS-18 rest | R | | L |
| RW-29 | – (UNS-16 met) | FX | W | M |
| RW-31c..f | NO-GO for now (D-694) until RW-31b ruling and the note's three conditions (hang explained, timer lateness equal, 30-minute run or waiver); then order e, c with d, f. 31e: RW-25; 31f: 31c-e. RW-31d: test-first (D-697): the old code's tests (libevent http tests for the paths used, our RPC tests) migrated to Rust and passing on the evhttp build first; the responder then passes them unmodified | c: watchdir_inotify, S, peer_io; d: RS; e: daemon; f: session_thread, shim/conc, tr-libevent-sys (CG) | | L, L, M, L |
| RS-01 | category-3 gate (not evaluable from the record) | every crate root + gen_mods.py | W | M |
| RS-02..06, 15 | own RW units (RS-02 RW-15; RS-04 T; RS-05 S; RS-06 R; RS-15 RW-24 done, RW-25 C61); B65/B67 hold some files | one area each | | M |
| RS-12 | RW-31f (NO-GO) | lib_dht.rs, tr_lpd.rs and others | | M |
| RS-17 | RS-02..16 | all tests | W | M |
| DC-01→02→03→04→05 | all RS | removal log; crates; transmission.rs public API; sys crates (CG); final | 02, 03: W | M, M, M, S, M |

## 3. Owed items (each needs a run, a unit or a home before "done", D-650)
Sources marked `@3ca2bbef` are files removed in that commit. Closed since 7d005f20 are marked "closed" with the D-number.

| Kind | Item | Source |
|---|---|---|
| evidence | BUG-09: per-phase request-timeout counter in PMsg + collect in `scripts/u11.sh` | D-4140, D-661 |
| evidence | shellcheck not installed (scripts checked with `bash -n` only); HK-13 log rotation tested offline only | D-2104/2105, coord-15.md@3ca2bbef |
| evidence | u11 uTP stall tail: 9 of 57 runs over 100 s after the fix; not explained | phase-6.md item 8@3ca2bbef |
| evidence | Miri-only evidence: BUG-38 compaction UB, BUG-43a timer, BUG-43b SB defect, BUG-39 DISKIO-B18; BUG-43a/b GM blocked by FFI | D-2304, D-2501, D-2502, D-1651 |
| evidence | No GR: BUG-02 i8 clamp (>127 peers), BUG-14 B19, BUG-20 A05-B9, BUG-21 A05-B6/B8, BUG-27 LTEP metadata_size peer test, BUG-28 verify queue, BUG-41 getSiteName, BUG-43c B7 log, BUG-04 PW-B6 helper-level only, BUG-65 no failing-before; DHT-UDP-B7 read-error log untested | D-1703, D-2101, D-1206, D-1204, D-1210, D-2901, D-1212, D-2201, coord-19.md@3ca2bbef |
| evidence | Miri: tb17Bug11aQueueMediatorIsPassedPerCall fails only under Miri; port_forwarding timer closure (~141-300) has no test; M-02, F-08 stop at FFI. (peer_mgr_wishlist_test timeout: closed, 42 wishlist tests clean under Miri, D-687) | D-5011, D-677, D-687 |
| evidence | Miri gives no evidence for RW-15a, webseed or peer_mgr session tests: every row stops at `unsupported: fcntl 0x25` in session setup; B65 paths have no Miri run either | D-689, coord-64, coord-65 |
| evidence | BUG-74: no test fails without ASan (the bad read's value is discarded) and Miri cannot run the pinning test (FFI) | coord-68 |
| evidence | 57 unclassified GL rows (difftest-lib pct, range, clients, dht; from BUG-45, BUG-43c; C58 580/574/6): a classifier pass could label them | coord-51, D-6450, D-6460 |
| evidence | RW-08 review lows: tr_dht.rs:637 glibc in6_addr field names (Linux-only crate); net_test 127/128-byte rows all expect "-" | coord-58, D-6460 |
| evidence | GP baseline: replaced by the A59 port run (`ci-logs/difftest-parsers-A59-base.log` lineage, D-6540; closed) | D-684, coord-59 |
| evidence | GPe `bitfield` debug vs release: closed on A63 (BUG-73, D-6910; 0 of 3029 differ); not on port. 114 cases differ from the NDEBUG C++ reference (it keeps the invalid state) | D-6990 |
| evidence | bug25 flake: closed (B60 lock D-6600, A68 ClockPin D-7440, 30/30 under ASan) | D-6600, D-7440 |
| evidence | Unexplained, from C61 gates: hangs (all threads futex_wait) in about 2 of 4 full lib runs before the rebase on B64 (rw13a_parse_every_id in G0 ci-C61r-hung1.log, rw10_webseed in hang-C61-stacks.log), 0 of 32 after; `SessionTest_sessionIdValueSurvivesExpiry` once under ASan; `TimerTest_DISABLED_restartWithDifferentInterval` 379 ms vs 300 ms bound under ASan load. C69 experiment (D-694) result unknown | RW-31-gonogo.md@C61, D-694 |
| evidence | 30-minute soak-like run for RW-31 not done (avoid soak names) | coord-61, D-694 |
| evidence | GA smoke known leaks and 3 flakes on C61 are pre-BUG-74/75; re-check on the rebased C61 (4 rw25 daemon tests failed only under ASan on the ip_cache leak, fixed by A68) | coord-61, D-692 |
| evidence | BUG-78 is the only failing full-ASan group on port (`natpmp_mock_gateway_transcript`, group libtransmission:non-lib; 146/147 pass); goes first on A63 | D-693, D-7490 |
| deferred | HK-19: `asan-leaks.py` classes allocations under /tests/ as harness (can hide test-code leaks); `asan.sh` non-lib selection (`--bins --tests`) re-runs the whole lib in parallel | coord-68, D-693 |
| deferred | peer_io `did_write_wrapper` `front().unwrap()` after `did_write_` is latent (unreachable today); note for RW-14/15 | coord-68 |
| deferred | BUG-15a rest: SESSION-B13 lock callbacks keep `unlock_raw` (session_thread.rs, track C) → RW-31c..f or a small unit after C61 (D-6931) | coord-26.md@3ca2bbef, D-6010, D-6931 |
| deferred | Proposed, not counted: RW-17b (Mediator `timer_maker(&self)`, timer.rs/timer_ev.rs + about 18 files, about 0 unsafe) after C61, B64 and RW-13b land, or RW-19 | D-6931 |
| deferred | RW-17 rest: 34 raw `unsafe fn` (homes RW-18 tr_sessionSet, RW-19), about 70 sites; 11 sess_set!/sess_get! sites; rpcimpl rest → RW-22 | D-6930, D-6931 |
| deferred | RW-13b residual for RW-15b: `flush` and `pulse` use a raw pointer from `&mut self`; `send_ut_pex`, `reply_to_ltep_handshake` stay raw receivers | D-6920 |
| deferred | BUG-11c rest: `got_metainfo_` fires under `&mut` in set_metainfo → RW-15/RW-19. BUG-13: tr_peerMgrAddPex keeps `*mut tr_torrent` → RW-15. (Wishlist mediator view: closed, B64 RW-15a D-7000) | coord-37, coord-40, coord-56, D-6290, D-7000 |
| deferred | B31 rest: parsed-key interning on iter() (api_compat.rs:1363, RPC convert_keys); `tr_quark` `c_str()` raw `*const c_char` | coord-31, D-5240 |
| deferred | Hand-offs: UNS-04 rest (`SharedPtr<dyn tr_peerMsgs>`, peerIo flush) → RW-14/15, RW-12/13a (D-5307, D-5800); UNS-09b rest (peer_io `*mut tr_peerIo` fns, peer_msgs back-pointers, new_cyclic, variant AddDict, tr_peerMgrAddPex/GetNextRequests) → RW-15 (D-5801, D-681); UNS-11 rest (torrent_magnet 5 unsafe, test run_in_session_thread sites) (D-6200, coord-56); RW-16 rest (`load(&mut tr_torrent)` not adopted; resume.rs tr_peerMgrAddPex, resumeDir → RW-15/17; no golden test for legacy time_checked) (D-6210, coord-56) | as listed |
| deferred | Hand-offs: UNS-18 rest (~44 macro-hidden sites; rpcNotify, getTorrents, idle Box, fetch, `*const [u8]`) → RW-22, RW-17 (D-6300, D-685); RW-20 rest (raw receivers of announce/scrape/flush/upkeep, `*mut tr_torrent` add/reset/remove on B65, `*mut tr_tier` walks; UDP completions re-entrant → deferred transport tick; tierAnnounce key reuse after resetTorrent) and R:1609 `tr_announcerNextManualAnnounce` (D-6610, D-691, coord-65, coord-33); RW-27 rests (raw `this` in stop_if_seed_limit_reached, start_in_session_thread, stop_now, rename_path_in_session_thread) → RW-19/RW-20 (coord-56); raw `unique_lock`: peer_io.rs → RW-12/13, rpc_server.rs → RS (webseed.rs: RW-10 done) (coord-54, D-682) | as listed |
| deferred | RW-12 residual: raw `this_ptr` in timer and io callbacks, `Box` into_raw/from_raw, `*mut dyn Mediator`; no reconnect-fallback test (needs a uTP io) | coord-59 |
| deferred | RW-10 rest: webseed Fetch step does not re-check liveness (wasted request, not a race); `request_blocks` trait path enters with the peer manager's `&mut`; no Miri webseed test. RW-09: optional `view()` in web_utils.rs; `WebMediator::run` in session.rs wraps in `AssertSend` | coord-60, coord-64 |
| deferred | RW-24 rest: typed enum Opt, `send_request` → Result, print_field/fmt_limit; session-id header through `List::append(&str)` (DEV remote.1624) | coord-64 |
| deferred | RW-25 rest (C61): residual loopexit race (PLAN status line) | coord-61 |
| deferred | UNS-14 rest: `tr_url_parsed_t<'a>` (announcer.rs, announce_list.rs, web_utils), `unsafe fn tr_urlPercentEncode*`, blocklist_test raw `session_` (23 unsafe; `SessionTest::session()` exists). UNS-16 rest: shim stdout on C stdio (needs a D-045 ruling), test_fixtures depthFirstWalk/rimraf/blockingFileWrite, SHIM-B16, tr_getopt.rs:104, sync() | coord-58, D-6420, D-6430 |
| deferred | BUG-49 test-only wrappers wait for DC (D-683 ruling 1): tr_rand_buffer (test callers), tr_sha1::add, raw tr_logAddMessage, set_raw, set__3, tr_sha256::add, tr_rand_buffer_std, raw crc32c and crypto rand, tr_logGetQueue/FreeQueue | D-683, D-6410, coord-55 |
| deferred | RS skip rule (D-691, D-7102): on a module that keeps the 1:1 `//|` mapping, a simplification that would move code out from under its `//|` lines is skipped. Each RS cell lists its skipped items in `docs/audit/batches/<cell>/RS-skipped.md` (B67: 66 rows; B65: file not seen); the list goes to the user | D-691, coord-67 |
| deferred | RS leftovers: RS-07 `-1` → Option at RPC (R, track A); RS-11 net_test predicate table (C61 file), hot-spot splits (D-7102); RS-10 Result layer, RAII handles, enums (reorder `//|`); RS-09 interned_string std traits (optional) | coord-65 |
| deferred | `tools/u10d/Cargo.lock` is stale (lists tr-curl-sys, drops/gains other crates on regenerate); regenerated by the last cell that changes Cargo files (C61 adds mio, wasi) or by its own unit | D-689, coord-64 |
| deferred | Old worktree `target/wt/B31` still registered (branch B31 is an ancestor of port); `target/heavyB.lock` left alone; remove in the final clean-up | D-685, coord-57, coord-60 |
| deferred | Docker tags `rusty-transmission/transmission:arm64` and `:amd64` left by B67's docker-ci: per-cell images or not, decide with the OWNER | coord-67 |
| deferred | session_ref/session_mut (rpcimpl.rs): safe fns with unbounded lifetimes, accepted; Miri candidates tr_udp.rs:283, announcer.rs:624 | coord-57 |
| deferred | UNS-05 non-pointer payloads S:4411, :6634, T:7655 need `+ Send` on callback/Timer types; S +7 raw-receiver `unsafe fn` (BUG-16b) → RS units | D-3600, D-5308 |
| deferred | UNS-20 rest: B67 made get_nodes/ping_node safe, init/uninit/periodic/search stay `unsafe fn`, dup2 3 → 1 (branch B67 only, D-7320) | D-654, D-7320 |
| deferred | RW-17 takes (closed on A63, not on port): initImpl owned-settings + channel form, about 174 of the +284 unsafe of BUG-55a/55c; Mediator `timer_maker` stays (RW-17b above) | D-667, D-674, D-6930 |
| deferred | Thin wrappers after C49 and A47 land: RW-05/06 old variant forms (`docs/audit/batches/B48/RW05-fixer-note.md`, `RW06-fixer-note.md`); UNS-12 `*const c_char` Val impls and `operator_ne__3` (R, T:5235, rpc_test; kept for DC-03); cache.rs `torrent_of` and Result-API callers (RW-11) | D-675, coord-41, coord-48, D-6511 |
| deferred | RW-07: `Handler__Context` rename, announcer_http bool callbacks; line-check rejects `//@ rewritten-from:` (scripts/ci-inner.sh); miri.sh `MIRI_TREE=0` still selects Tree Borrows | D-5130, coord-45 |
| deferred | BUG-50c SHIM-B16 unsafe (UNS-16 rest row); BUG-17 `c_str` removal → DC; ip_cache `update_addr` wrapper no caller → DC; S `alt_speed_mediator_` unused → DC; dead x509 and platform `*ToBuf` → DC | D-1622, A19/BUG-17.md, coord-17, coord-36 |
| deferred | BUG-06 PW-B9 test socket pairs stay raw fds; BUG-53 libpsl link-test path (check after UNS-24); `zeroTorrentInit` 1 byte per syscall → RS-17 candidate | D-1801, B02, coord-15.md@3ca2bbef |
| deferred | `docs/upstream-watch/worklist-4.1.x.md` stale (18 lines) | `handover/upstream-watch.md` |
| rule | D-695, D-697: every new direct C port is 1:1 with the original line above and the original tests (crate swaps stay); no migration unit removes a test (tests may be added); every changed line of an existing test is listed with its reason in the unit's record; RULEBOOK-OPS.md "Migrations and third-party C" | D-695, D-697 |
| rule | Full ASan on the final head, rc 0, joins every cell gate that changes Rust code (RULEBOOK-OPS "Gates") | D-692 |
| owed (C61) | C61 shows the list of its changed test lines (with reasons) before it integrates; COORD 70 writes it to `docs/audit/batches/P02/c61-test-changes.md` (outside this file; not written by this worker) | D-697 |
| exceptions | PD-8 growth: BUG-55a/55c 3220 → 3504 (RW-17 took about 174 back on A63, D-6930); C40 PM +26, S +5, resume +1 (D-4630); BUG-15b +27; BUG-24 B8 +79 (RW-20/21, D-3910/3930); S +7 and +22 test (D-3600); sys_net.rs +10 moved (D-4240); RW-08 sys_net.rs 10 → 26 with no PD-8 line (D-6460; RW-31a takes the socket FFI). Test-only unsafe growth accepted: D-1213, D-1711, D-1712, D-1906, D-2101, D-2509, D-3006, D-4721 | as listed |
| exceptions | DEV accepted: serializer.021 (D-675; stays after the GL transports fix, D-678), announcer_udp.602/UB-announcer_udp-002 (D-5220), .603 (D-5307); GRPC assert-seed-idle-mode stop code (D-5190); GL/GPe BUG-45 client diffs (D-1602); BUG-43c GL dht 31 diffs (D-2400); ut_udp slow-announce:35 (BUG-25); DEV rpcimpl.506, natpmp.010/011; UNS-13a rustix not adopted (D-3000); RUSTSEC-2024-0436 ignored until 2027-02-17; BUG-60 comparers not merged (D-1414); compile-failure "before" runs (D-1601, D-1801); BUG-76 production unrun leak intended (matches upstream announcer-http.cc, D-7430); BUG-75c allow row for the whole-lib group (D-7421) | as listed |
| gates | Last docker-ci NO_CACHE PASS e40e2016, arm64 + amd64 (D-6450). Last cached docker-ci PASS on both platforms: B64 (D-689); amd64 lane green after `remote_361` moved to the curl call. Owed: checkpoint docker-ci per D-649 and `scripts/amd64-tests.sh` after each (D-677). A68 ran no docker-ci. TB17 pre-C18 head gates not re-run (D-2309) | D-649, D-677, D-6450, D-689 |
| gates | A63, B65, B67, C61 gate logs are not port gates (their branches are not on port); after each rebase D-642 asks for G0 plus the gates whose inputs changed, and D-692 for full ASan rc 0; BUG-78 comes first (D-693) | D-642, D-692, D-693, D-694 |
| tell user | Permission-denied, not worked around: `docs/audit/files/tools/rpcdiff/report.py.md` not written (D-622); stale lock removal `target/heavyA1.lock`, `heavyB.lock`, `heavyB1.lock` (D-628, D-631, D-661, D-664; heavyA1, heavyB1 removed D-668; heavyB.lock left); rsync into a worktree `upstream/` (coord-22); `target/wt/A11-BUG-29-before` not fully deletable, root-owned (coord-11); A29 `merge --ff-only` (D-656; OWNER merged on the user's "Merge.", D-657). A gate worker deleted 76 identical untracked ci-logs copies outside its brief (D-656) | as listed |
| tell user | Permission-denied, not worked around: a gate worker's `nohup ... &` launch (gates ran in the foreground, D-673, coord-45); a worker's edit of inflight-C.txt, twice (D-674, coord-46); `nohup` again in COORD 51 (coord-51); a refused shell `for` loop in COORD 51 (coord-51); a fixer's DEVIATIONS.md edit refused in COORD 60 (paperwork worker wrote the rows, coord-60) | D-673, D-674, coord-51, coord-60 |
| tell user | Workers acting outside their brief, no lasting harm: a paperwork worker deleted a build dir and released heavy slots (D-673); B50 gate worker ran `docker rm -f` on C49's rpc-diff containers (D-676); C49 paperwork worker deleted target/c49root/crates (D-679); C55 fixer deleted test-only wrappers, restored after review (coord-55); two A44 workers ran short docker runs without a heavy slot (coord-44); C61 gate: a worker deleted untracked pre-rebase GS copies (already committed) and another track used heavyC1 (coord-61); B67: RS-14 fixer took heavyB5 once while verify.lock existed, a gate worker started `asan.sh smoke` from the main checkout root (coord-67); B67 assembly commits carried Co-Authored-By (reworded on B67) | D-673, D-676, D-679, coord-44, coord-55, coord-61, coord-67 |
| tell user | Eight commits after the co-author rule carry `Co-Authored-By`: 98eaef7d, 7076b26b, 9296a3f5, f7db88d5, 83945db1, 816a3a51, 061d0e6c, 5bc3581b; not rewritten without the user (D-681) | D-681 |
| tell user | Outage 03:25 to 07:18 stopped COORDs 61, 63, 65; locks `gk`, `heavyB4`, `heavyB5`, `heavyC1` released by the OWNER; `target/verify.lock` is set until COORD 66 reports (D-690). The main checkout's `ci-logs/asan-p4.log` is modified (asan.sh rewrites it; not by A68, coord-68) | D-690, coord-68 |
| tell user | Runs left to the user: real-torrent acceptance, 72 h soak (owner-handover), RW-30 default-path run (D-661). `target/soak-long` and `soak-*` images measured, not deleted (D-665); target/soak 3.2 GiB and 9 Docker volumes of other projects left for the user (D-668) | D-661, D-665, D-668 |
| tell user | Unsafe count: about 44 unsafe sites moved into macros (UNS-18) and the moved-not-removed sites of B60 (8, about 18) and C61 (RW-31b 4 into bridge glue, RW-25 about 28) are not counted as removed; the final report gives the grep count and the macro-hidden count side by side (D-685). DNS stays on `getaddrinfo` (std cannot give the C++ failure text, D-682, D-6321) | D-682, D-685, D-6321, RW-31-gonogo.md@C61 |
| tell user | Open for the user (D-697): RW-31d test-first rule stands; PD-7 GO for RW-31c..f is still open. Full-lib test hangs and the C61 timer lateness are unexplained until C69 reports | D-694, D-697 |
| tell user | Native x86_64 CI runner needs hardware (not an agent task); the two Subprocess SpawnAsync* tests that `scripts/amd64-tests.sh` skips under qemu need a native x86_64 run (`NOSKIP=1`) | D-5070, D-5301, D-677 |
| tell user | Rulings: 32-bit is not a supported target, PORT-32 closed (was PORT-02), PORT-01 kept as hygiene (D-672); D-1663 stays: unsigned bytes in the 3 client formatters on every target, a recorded deviation from x86_64's signed `char` (D-671) | D-671, D-672 |

## 4. Next cells
Rule: a cell starts when its deps are on `port` and its files are disjoint from every in-flight list ("after X hands F": X commits its hunk first, D-643; same-file overlap only by OWNER ruling, D-647). Fillers from a later category need deps met and free files (D-619). Nothing is in flight now: all four tracks hold gated cells (§2a).
Order rules: A63 first (BUG-78, D-693), then B65+B67 (one rebase, one gate), then C61 after the C69 result and the OWNER's ruling. RW-01 (wide) after the UNS units. RW-31c..f NO-GO (D-694), RW-31d test-first (D-697). Checkpoint docker-ci (D-649) is due when a track is idle and three cells have landed since e40e2016.

### 4a. Waiting and proposed cells (after the waiting cells land)
| Step | Track A | Track B | Track C |
|---|---|---|---|
| now | A63: BUG-73, RW-13b, RW-17 + BUG-78 (rebase, gate, full ASan rc 0, integrate first) | B65 + B67 (RW-20 rest part, RS-07..11, RS-13, RS-14, RS-16): one rebase after A63, one gate | C61 (RW-31a/b, RW-25) held; C69 hang experiment (no product code) |
| next | A71 (after A63): RW-15b | B71 (after B65, B67): RW-20 rest + HK-19 | C71 (after B65, B67, C61): PORT-02 retrofit |
| then | A72: RW-18 then RW-15c (after RW-15b); RW-29 W or UNS-03 W when free | RS-15 (after C61), RS-04..06 as files free | RS-02, RS-03 (after RW-15b/c); RW-31c..f only after PD-7 GO |

Proposed file lists (paths under crates/libtransmission/src/ unless noted; re-check with `cargo check`):
- A71 = RW-15b: peer_mgr.rs, torrent.rs, peer_msgs.rs (flush, pulse residual only), tests/rw15a_regress.rs, a new tests/rw15b_regress.rs, tests/mod.rs (its mod line).
- B71 = RW-20 rest + HK-19: announcer.rs, announcer_udp.rs, announcer_http.rs, tests/rw20b_regress.rs, tests/announcer_udp_test.rs, tests/announcer_test.rs; scripts/asan-leaks.py, scripts/asan.sh, docs/audit/asan-allow.txt (scripts only, no Rust). torrent.rs, session.rs: not edited; a forced call-line ripple waits for "A71 hands torrent.rs".
- C71 = PORT-02 (unit in `docs/audit/PLAN-units-rustify-dc.md`, scout `docs/audit/batches/P02/scout.md`): utils.rs (wildmat), port_forwarding_natpmp.rs, net.rs, sys_net.rs and timer_ev.rs (C61 layout), web_utils.rs (libpsl), crypto_utils.rs (crc32c), shim/rapidjson.rs, shim/utf8.rs, their tests (tests/utils_test.rs, tests/port_forwarding_natpmp_test.rs, tests/net_test.rs, tests/timer_test.rs, new tests/port02_*.rs for the libraries' own tests), docs/audit/batches/P02/*, LEDGER.csv. Every sub-item gets the C line above each ported line and the library's tests where they exist (D-697). fast_float and wide-integer wait for an OWNER ruling (own design).
- Overlap check: A71 {peer_mgr, torrent, peer_msgs, rw15 tests} ∩ B71 {announcer*, rw20b tests, asan scripts} = none. A71 ∩ C71 {utils, port_forwarding_natpmp, net, sys_net, timer_ev, web_utils, crypto_utils, shim/rapidjson, shim/utf8, their tests} = none. B71 ∩ C71 = none. No cell edits session.rs, rpcimpl.rs or rpc_server.rs, so A72's RW-18 (session.rs) is the only later cell on S. The three lists are disjoint.
- RW-31c..f: NO-GO for now (D-694). RW-31d: open for the user, test-first (D-697).

### 4b. RS, DC (coarse; hot files force most serialization; re-check per cell)
RS-07..11, 13, 14, 16 are gated (B65, B67). Remaining:
| Step | Track A | Track B | Track C |
|---|---|---|---|
| 1 | RS-01 W | – | – |
| 2 | RS-02 (after RW-15) | RS-04, RS-05, RS-06, RS-15 (after C61) | RS-03 |
| 3 | RS-12 (after RW-31f, NO-GO) | – | – |
| 4 | RS-17 W | – | – |
| 5 | DC-01 → DC-02 W → DC-03 W → DC-04 → DC-05 | – | – |

Track assignments of RS-02..06 and RS-15 are unchanged from the earlier coarse plan except as shown; per-cell file lists are unknown until a cell is cut. RS-01, RS-17, DC-02, DC-03 run alone (every crate); only scripts-only owed items beside them.

### 4c. Batch completion (docker-ci right after, then `scripts/amd64-tests.sh`; one machine-wide, `target/gdc.lock`; NO_CACHE where marked)
| Batch | Complete after | Batch | Complete after |
|---|---|---|---|
| B01..B11 | done (§1a; B10 and B11 with the NO_CACHE run at e40e2016, D-6450) | B13 | UNS-07 rest (partial); UNS-08 done |
| B12 | UNS-03 left | B14 | UNS-09b rest |
| B15 | UNS-15, 17a, 18, 19 rests; NO_CACHE (last UNS) | B16..B21 | §4a RW steps (B21 NO_CACHE) |
| B22 / B23 / B24 | 4b steps 2–3 / 4 (NO_CACHE) / 5 (DC-05 NO_CACHE) | | |

## 5. Totals
| Category | Units | Done | Partial | Gated, not on port | Open |
|---|---|---|---|---|---|
| HK (incl. UNS-00) | 20 | 19 | 0 | 0 | 1 (19) |
| BUG | 88 | 86 | 0 | 1 (73) | 1 (78) |
| UNS | 30 | 23 | 6 (07, 09b, 15, 17a, 18, 19) | 0 | 1 (03) |
| RW | 40 | 22 | 2 (15a, 20) | 5 (13b, 17, 31a, 31b, 25) | 11 (01, 15b, 15c, 18, 19, 22, 29, 31c..f) |
| RS / DC | 17 / 5 | 0 | 0 | 8 (07..11, 13, 14, 16) | 9 / 5 |
| PORT | 3 | 1 (32) | 1 (01) | 0 | 1 (02) |
| All | 203 | 151 | 9 | 14 | 29 |

Check: 151 + 9 + 14 + 29 = 203. Done 138 at 7d005f20 + 13 since (UNS-08, RW-12, 13a, 14, 09, 10, 24, BUG-72, BUG-74..77, HK-18). RW-20 counted partial (B60 on port); its B65 part is on a gated branch.

Latest gate on `port` (A68, D-7490, record 11692ea6, on f41f5529): G0 `ci-logs/ci-A68f.log` CI PASSED, 1418 passed / 0 failed / 12 ignored summed (base ci-B64r.log 1417/0/12), count-unsafe 2063 (= base), MISSING 0, devcheck 0, line-check OK; GPe and GL equal to V66; GS 51/51 PASS; full ASan `ci-logs/asan-A68f-full.log` rc 123, 146 of 147 groups pass, the one failure `natpmp_mock_gateway_transcript` = BUG-78 (D-693). Last NO_CACHE docker-ci PASS arm64 + amd64 at e40e2016 (`ci-logs/docker-ci-C58-e40e2016.log`, logs 4eb0bf6c). Last cached docker-ci PASS B64 (D-689). Last amd64 lane NO_CACHE-era `scripts/amd64-tests.sh` at e40e2016: 1304/0/12; B64 amd64 lane 1414/1/12 then fixed, 5/5. Gated branches' G0 (not on port): A63 1434/0/12 unsafe 1869 (D-6990, pre-rebase), B65 1432/0/12 unsafe 2045, B67 1470/0/12 unsafe 2042, C61 1441/0/12 unsafe 1985. Unsafe path (PLAN §6): 3926 at start; ≤ 2,500 after the UNS category (port is at 2063); ≤ 1,000 after rewrites; target ≤ 950 incl. shim.
