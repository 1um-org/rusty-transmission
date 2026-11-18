# Audit schedule 3: state, owed items, next cells (COORD 43, 2026-11-18)

True at `port` a3471b84 (A39 landed). Replaces schedule.md and schedule-2.md. Removed handover files (old COORD handovers 1-30 and 32, phase files, old briefs, schedule.md, schedule-2.md) are in commit 3ca2bbef: `git show 3ca2bbef:handover/<file>`.
Sources: `git log port`, DECISIONS D-614..D-666 and COORD blocks to D-4620, `handover/coord-29.md`..`coord-38.md`, `target/sched/inflight-{A,B,C}.txt`, `docs/audit/PLAN-units-*.md`.
Paths drop `crates/libtransmission/src/`. Hot files: S `session.rs`, T `torrent.rs`, PM `peer_mgr.rs`, PMsg `peer_msgs.rs`, R `rpcimpl.rs`, RS `rpc_server.rs`, V `variant*.rs`, FX `tests/test_fixtures.rs`, CG `Cargo.toml/Cargo.lock/vendor`. W = wide (one opus worker, list in `handover/wide-files.md` or written before start). File lists are plan/grep-derived: re-check with `cargo check` before publishing an in-flight list.

## 1. Status of every unit (193 = 192 in `docs/audit/PLAN-units-*.md` + BUG-70, D-4530; BUG-71, HK-15..17, PORT-01..02 added by COORD 44, D-5050..D-5080)

### 1a. Done (104)
| Group | Units |
|---|---|
| HK (15) | HK-01..14, UNS-00 |
| BUG (73) | 01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11a, 11b, 11c, 12, 14, 15a, 15b, 16a, 16b, 16c, 17, 19, 20, 21, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43a, 43c, 43d, 44, 45, 46, 47, 50a, 50c, 51a, 51b, 52, 53, 54, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 70, 71 |
| UNS (11) | 13a, 13b, 13c, 17b, 20 (rest moved to RS-16), 21, 22, 23, 24, 25, 26 |
| RW (5) | 02, 02b, 23, 28, 30 |

Batches complete: B01, B02, B03 (docker-ci PASS); B04, B05, B07, B09 at 0629ecfd (their docker-ci is B41's run, D-664); B06 at fbf06414 (docker-ci owed, §3).

### 1b. Partial (7), in flight (5), open (77)
| Unit | Status | Open part, where written |
|---|---|---|
| BUG-43b | partial | Mediator `sendto` raw trait signature (trait in announcer.rs, impl session.rs:289, :328) and announcer.rs:341 `handle_message` raw pointers (D-4500) |
| BUG-49 | partial | raw forms kept as thin wrappers until callers move: `docs/audit/batches/C34/BUG-49-fixer-note.md` (D-659) |
| BUG-50b | partial | SHIM-B10 injective `bformat!`, SHIM-B9 argument kind (D-1619), fallible writers at all call sites (D-1612); W, `handover/wide-files.md` |
| BUG-69 | partial | session.rs bug14 tests under `global_state_lock` and port 51413; log-state racers session.rs:4808/5214/5309, rpc_server.rs:2816-2838, tests/c30_tor_regress.rs:216-238, tests/torrent_metainfo_test.rs:154 (D-4570); natpmp 5351 AddrInUse cause. Goal: full `scripts/asan.sh test` rc 0 |
| UNS-05 | done bar §3 (A47, D-5305, D-5308) | non-pointer payloads → RS (§3) only |
| UNS-15 | partial | BUG-49 raw wrappers, tzset, tests/log_queue.rs raw list API; platform `*ToBuf` → DC (coord-36) |
| UNS-17a | partial | lpd `info_hash_str` (built in S:4252); Mediator `sendto` (= BUG-43b rest) |
| UNS-12, RW-11, RW-26 | in flight B41 | `target/sched/inflight-B.txt`; also docker-ci on 0629ecfd |
| BUG-13, BUG-55b | in flight C40 | `target/sched/inflight-C.txt` |
| BUG (2) | open | BUG-55a, 55c |
| UNS (15) | open | UNS-01, 02, 03, 04, 06, 07, 08, 09a, 09b, 10, 11, 14, 16, 18, 19 |
| RW (33), RS (17), DC (5) | open | all except RW-02, 02b, 11, 23, 26, 28, 30 |
| HK-15..17, PORT-01..02 (5) | HK-15..17 done (A47, D-5301..D-5303); PORT-01..02 open | new units of COORD 44 (D-5050..D-5080): HK-15..17 were scripts and image; PORT-01 non-curl rows wait for their hot-file owners (§2) |

## 2. Open and partial units: unmet deps, files, width, size
Only unmet deps are listed. "C40" = waits for track C's cell.

| Unit | Unmet deps | Files (hot) | W | Size |
|---|---|---|---|---|
| BUG-43b rest + UNS-17a rest | C40 (S, announcer.rs) | announcer.rs, announcer_udp.rs, tests/announcer_udp_test.rs, S (impl, lpd info_hash_str) | | S |
| BUG-55a | 13 (C40) | S + callers `target/sched/c34-bug55a-callers.txt` (15 files, 117 fns; R, daemon, utils, tests) | near-W | M |
| BUG-55c | 13 (C40) | file_piece_map.rs, torrent_files.rs, torrent_magnet.rs, resume.rs, announcer list | | S |
| BUG-69 rest | C40 (S) | S bug14 tests, RS, tests/c30_tor_regress.rs, tests/torrent_metainfo_test.rs, port_forwarding_natpmp test | | S |
| BUG-49 rest + UNS-15 rest | C40 (PMsg, PM, S) | PMsg, handshake.rs, PM, S, tr_dht.rs, announcer_http.rs, benc.rs, torrent_metainfo.rs, variant_json.rs, resume.rs, completion.rs, RS, FX, difftest-peer.rs, log.rs, error.rs, bitfield.rs, tests/log_queue.rs | near-W | M |
| BUG-50b rest | none (35 files; S, T, R held by C40) | shim/strings.rs, shim/fmt.rs, shim/mod.rs + 32 call-site files | W | L |
| UNS-01 | – | shim/global.rs, R, PM | | S |
| UNS-02 (+ BUG-15a rest, §3) | – | shim/conc.rs, S, T:468, PM (13 sites) | | S |
| UNS-03 | – | shim/iter.rs, shim/fmt.rs, net, web_utils, webseed, announcer_http, R, PM, show.rs, remote.rs, utils.rs | W | M |
| UNS-04 | done bar raw sites (A47, D-5304, D-5307) | raw sites moved: SharedPtr<dyn tr_peerMsgs> → RW-14/15; tr_peerIo + flush callback → UNS-09a; session.rs ip_cache_ mediators → later RW/UNS units of session.rs, ip_cache.rs | near-W | L |
| UNS-05 rest | done (A47, D-5308) | none; §3 payloads → RS | | – |
| UNS-06 | – | web.rs, announcer_http.rs, R, webseed.rs, ip_cache.rs | | M |
| UNS-07 | 13, UNS-05 | T, resume.rs, R | | L |
| UNS-08 | UNS-02 | PM, PMsg, resume.rs, tests/tr_peer_info_test.rs | | M |
| UNS-09a / 09b | UNS-04 / 09a | peer_socket.rs, peer_io.rs / PMsg, tests handshake, peer_msgs | | M/M |
| UNS-10 | UNS-06 | announcer.rs, announcer_udp.rs, announce_list.rs, tests | | M |
| UNS-11 | 55c, UNS-07 | resume.rs, torrent_files.rs, magnet_metainfo.rs, torrent_magnet.rs, tests | | M |
| UNS-14 | UNS-04 | net.rs, web_utils.rs, ip_cache.rs, blocklist.rs, tests | | M |
| UNS-16 | 50b | shim/{time,sys,gtest,strings}.rs, FX, log.rs, create.rs, show.rs, daemon.rs, tr_getopt.rs (+ BUG-50c SHIM-B16 unsafe, D-1622) | | M |
| UNS-18 | 13, UNS-01, UNS-06 | R, api_compat.rs, tests/rpc_test.rs | | M |
| UNS-19 | UNS-12 (B41) | daemon.rs, utils/src/{create,edit,show,remote}.rs | | M |
| RW-01 | RW category | tr_strbuf.rs + 51 files (S, T, R, RS, FX) | W | M |
| RW-03→04→05→06, RW-07 | UNS-12; –; –; –; – | benc, variant_benc, variant_json, shim/rapidjson, variant.rs, serializer.rs, torrent_metainfo.rs (V) | | M,M,L,M,M |
| RW-16 | UNS-11 | resume.rs | | M |
| RW-08 | UNS-14 | net.rs, blocklist.rs + ripples, CG | W | L |
| RW-09, RW-10 | UNS-06; RW-09, UNS-04 | web.rs, utils.rs, S, CG; webseed.rs | | L, L |
| RW-12, 13a, 13b | UNS-09a; UNS-09b; 13a | handshake.rs; PMsg; PMsg | | M, M, L |
| RW-14, 15a, 15b, 15c | UNS-08; UNS-04; 15a, 13b; 15b, RW-17 | peer_mgr_wishlist.rs, PM, T | | M, L, L, L |
| RW-27, 17, 18, 19 | UNS-07; 55a, UNS-18; 17; 18, RW-09 | T; S; S; S (+6 areas) | 19: W | L, L, M, L |
| RW-20, 21 | UNS-10 | announcer.rs; announcer_udp.rs (take back BUG-24's +79 PD-8 unsafe) | | L, M |
| RW-22, 24, 25 | RW-17, UNS-18; UNS-19, RW-09; UNS-19 | R; remote.rs (CG); daemon.rs, daemon_posix (CG) | | L, L, M |
| RW-29 | UNS-16 | FX | W | M |
| RW-31a..f | RW-08; 31a; 31b, UNS-09a; 31b; 31b, RW-25; c, d, e | net; timer/utils_ev/tr_udp/tr_lpd/session_thread; watchdir_inotify, S, peer_io; RS; daemon; session_thread, shim/conc, tr-libevent-sys (all CG) | | S, L, L, L, M, L |
| RS-01 | category 3 done | every crate root + gen_mods.py | W | M |
| RS-02..16 | own RW units (RS-12 ← RW-31f; RS-16 ← UNS-20 rest) | one area each | | M (07, 09: S) |
| RS-17 | RS-02..16 | all tests | W | M |
| DC-01→02→03→04→05 | all RS | removal log; crates; transmission.rs public API; sys crates (CG); final | 02, 03: W | M, M, M, S, M |
| HK-15 | done (A47, D-5302) | docker/daemon/entrypoint.sh, scripts/docker-smoke.sh, image docs | | S
| HK-16 | done (A47, D-5303) | docker/daemon/Dockerfile, docker/daemon/sbom.jq (new), Dockerfile.dockerignore, scripts/docker-smoke.sh | | M
| HK-17 | done (A47, D-5301) | scripts/docker-ci.sh or scripts/amd64-tests.sh | | S
| PORT-01 | RW-09 and RW-24 take the curl lines; torrent_files after BUG-55c; blocklist after UNS-14; shim/fmt.rs after BUG-50b rest and UNS-03 | web.rs, remote.rs, file_posix.rs, file_capacity.rs, torrent_files.rs, makemeta.rs, blocklist.rs, shim/fmt.rs | | S
| PORT-02 | none (only if the OWNER declares 32-bit in scope) | docker/dev image, scripts/ | | M

## 3. Owed items (all open; each needs a run, a unit or a home before "done", D-650)
Sources marked `@3ca2bbef` are files removed in the next commit.

| Kind | Item | Source |
|---|---|---|
| evidence | Full `scripts/asan.sh test` rc 0 (goal of BUG-69; HK-06 run classified, not green) | BUG-69, D-4570 |
| evidence | BUG-09: per-phase request-timeout counter in PMsg + collect in `scripts/u11.sh` (PMsg held by C40) | D-4140, D-661 |
| evidence | shellcheck not installed (scripts checked with `bash -n` only) | D-2104/2105, coord-29 |
| evidence | HK-13 log rotation tested offline only | coord-15.md@3ca2bbef |
| evidence | u11 uTP stall tail: 9 of 57 runs over 100 s after the fix (all recovered); not explained | phase-6.md item 8@3ca2bbef |
| evidence | Miri-only evidence: BUG-38 compaction UB, BUG-43a timer, BUG-43b SB defect, BUG-39 DISKIO-B18; BUG-43a/b GM blocked by FFI | D-2304, D-2501, D-2502, D-1651 |
| evidence | No GR: BUG-02 i8 clamp (>127 peers), BUG-14 B19, BUG-20 A05-B9, BUG-21 A05-B6/B8, BUG-27 LTEP metadata_size peer test, BUG-28 verify queue, BUG-41 getSiteName, BUG-43c B7 log, BUG-04 PW-B6 helper-level only, BUG-65 no failing-before; DHT-UDP-B7 read-error log untested | D-1703, D-2101, D-1206, D-1204, D-1210, D-2901, D-1212, D-2201, coord-19.md@3ca2bbef |
| deferred | BUG-15a rest: allowsUTP, useIncompleteDir, shouldPauseAddedTorrents read `settings_` unlocked off-thread; SESSION-B13 lock callbacks keep `unlock_raw` → UNS-02 / RW-17 | coord-26.md@3ca2bbef |
| deferred | BUG-11c rest: `got_metainfo_` fires under `&mut` in set_metainfo (from PMsg:3275); compat wrappers drain with a live `&mut` (resume.rs, torrent_ctor.rs, init paths, PMsg, tests/move_test.rs:205); wishlist-mediator `*mut tr_torrent` (C40 BUG-55b) → RW-27 | coord-37 |
| deferred | B31: `Cache::new` unused param (S:8265); bandwidth owners T:4681, :6516, S:7272 still `&mut` forms; parsed-key interning on iter() (api_compat.rs:1363, RPC convert_keys); `tr_quark` `c_str()` raw `*const c_char` | coord-31, D-664 |
| deferred | R:1609 `tr_announcerNextManualAnnounce` (BUG-24 B8 step 1 rest) | coord-33 |
| deferred | UNS-05 non-pointer payloads S:4411, :6634, T:7655 need `+ Send` on callback/Timer types; S +7 raw-receiver `unsafe fn` (BUG-16b) → RS units | coord-32@3ca2bbef, D-3600 |
| deferred | UNS-20 rest: 3 dup2 (difftest-peer.rs, difftest-lib.rs, main.rs) and 12 trait-forced `unsafe fn` in lib_dht.rs → RS-16 | D-654 |
| deferred | initImpl owned-settings + channel form not done (BUG-16b/BUG-12 took `&init_data`): OWNER to rule (RW-17 or drop) | coord-30@3ca2bbef |
| deferred | BUG-50c SHIM-B16 unsafe → UNS-16; BUG-17 `c_str` removal → DC; ip_cache `update_addr` wrapper no caller → DC; S `alt_speed_mediator_` unused → DC; dead x509 and platform `*ToBuf` → DC | D-1622, A19/BUG-17.md, coord-17, coord-36 |
| deferred | BUG-06 PW-B9 test socket pairs stay raw fds; BUG-53 libpsl link-test path (check after UNS-24) | D-1801, B02 |
| deferred | `zeroTorrentInit` writes 1 byte per syscall (RpcTest_idAsync slow under low CPU) → RS-17 candidate | coord-15.md@3ca2bbef |
| deferred | `docs/upstream-watch/worklist-4.1.x.md` stale (18 lines) | `handover/upstream-watch.md` |
| done/units | Portability (`c_long`/`size_t` on 32-bit): PORT-01, PORT-02 (D-5080); clients.rs signed `char` on x86_64: D-5050, BUG-71, HK-17 (owner choice of D-1663 vs signed still open); image extras: OCI labels done (D-5070), PUID/PGID HK-15, SBOM HK-16; cosmetics: closed or ruled (D-5060); native x86_64 CI runner: tell user | D-5050..D-5080 |
| evidence | tb17Bug11aQueueMediatorIsPassedPerCall: Miri-only test-failed (`queue.from_file` returns empty under Miri, not diagnosed); tb17_regress must not enter a Miri gate until it is fixed | D-5011, docs/audit/batches/A44/MIRI.md |
| evidence | port_forwarding timer closure (port_forwarding.rs ~141-300): no test exercises it, so Miri has no evidence; M-02 (announcer_udp_test) and F-08 (web_test) now stop at the FFI call before their retag: unverified | D-5011 |
| evidence | amd64 test suite is not in docker-ci (found by hand as BUG-71): HK-17 | D-5050 |
| exceptions | PD-8 growth: BUG-15b +27 (UNS-05 removes); BUG-24 B8 +79 (RW-20/21 take back, D-3910/3930); S +7 and +22 test (D-3600); sys_net.rs +10 moved (D-4240). Test-only unsafe growth accepted: D-1213, D-1711, D-1712, D-1906, D-2101, D-2509, D-3006. GL/GPe BUG-45 client diffs (D-1602; classifiers should label them); BUG-43c GL dht 31 diffs (D-2400); ut_udp slow-announce:35 differs by BUG-25; UNS-23 gzip CRC fallback DEV rpcimpl.506; UNS-26 DEV natpmp.010/011; UNS-13a rustix not adopted (D-3000); RUSTSEC-2024-0436 ignored until 2027-02-17; BUG-60 comparers not merged (D-1414); compile-failure "before" runs (D-1601, D-1801) | as listed |
| gates | Last docker-ci PASS 28be2fb8 (D-4400). B41 runs it on 0629ecfd (batch run for B04, B05, B07, B09). B06 complete at fbf06414: covered by the next checkpoint. TB17 pre-C18 head gates not re-run (D-2309). Batch docker-ci owed for B08, B10, B11 and later (§4c) | D-649, D-652, D-664 |
| tell user | Permission-denied, not worked around: `docs/audit/files/tools/rpcdiff/report.py.md` not written (D-622); stale lock removal `target/heavyA1.lock`, `heavyB.lock`, `heavyB1.lock` (D-628, D-631, D-661, D-664; left in place); rsync into a worktree `upstream/` (coord-22); `target/wt/A11-BUG-29-before` not fully deletable, root-owned (coord-11); A29 `merge --ff-only` (D-656; OWNER merged on the user's "Merge.", D-657). A gate worker deleted 76 identical untracked ci-logs copies outside its brief (D-656) | as listed |
| tell user | Runs left to the user: real-torrent acceptance, 72 h soak (owner-handover), RW-30 default-path run (uses the soak's names, D-661). `target/soak-long` and `soak-*` images measured, not deleted (D-665) | D-661, D-665 |
| tell user | Native x86_64 CI runner needs hardware (not an agent task) | D-5070 |
| leftovers | Cleanup COORD 42 in flight (D-665): its `handover/coord-42.md` lists what remains. At 3ca2bbef: 105 worktrees, 123 local branches, 4 stashes (TB13-gate-mods, TB13-gate-mods-2, B03 WIP, C10 p4 log edits: ci-log copies), copy roots `target/{a35root-1,a35root-2,a38root-base,a38root-head,a39root-*,b25-gate-copy,b31-*-gate-copy*,c33root-1,g2root}`; 38 GiB free | `git worktree list`, `git branch`, `ls target` |

## 4. Next cells
Rule: a cell starts when its deps are on `port` and its files are disjoint from every in-flight list ("after X hands F" = X commits its hunk in F first, D-643). Fillers from a later category need deps met and free files (D-619). Order on the hot files S/T/R for the rest of the BUG category: BUG-13, BUG-55a, rest of BUG-50b (D-660, D-663).

### 4a. In flight and BUG category rest
| Step | Track A | Track B | Track C |
|---|---|---|---|
| now | idle (A39 landed a3471b84, D-4590) | B41 (COORD 41): docker-ci 0629ecfd, UNS-12, RW-11, RW-26 | C40 (COORD 40): BUG-13, BUG-55b |
| next | Checkpoint docker-ci once B41 and C40 land (D-649; covers B06); A44 done (D-5000..D-5085, paperwork cell); fillers HK-15, HK-16, HK-17 (scripts/image) and PORT-01 non-curl rows after their hot-file owners | UNS-19 (after UNS-12) → RW-03 → RW-04 → RW-05 (V; handler hunks in torrent_metainfo/announcer_http) | BUG-55a (S + callers) → BUG-55c; with BUG-43b rest + UNS-17a rest and BUG-69 rest (S) |
| then | UNS-01 → UNS-02 (+ BUG-15a rest) (R, PM, S after C hands S) | RW-06 → RW-07 → (RW-16 after UNS-11) | BUG-49 rest + UNS-15 rest (near-W; after C40 frees PMsg/PM) |
| last BUG | BUG-50b rest W (35 files; then batch B10 complete with BUG-49 rest) | beside it only outside its list | beside it only outside its list |

### 4b. UNS, RW, RS, DC (coarse; hot files force most serialization; re-check per cell)
| Step | Track A | Track B | Track C |
|---|---|---|---|
| 7 | UNS-03 W | UNS-16 (after 50b) | UNS-05 rest, UNS-06 → UNS-10 |
| 8 | UNS-08 (after UNS-02) | UNS-07 → UNS-11 (after BUG-13, UNS-05) | UNS-18 (R; after UNS-07's R hunk) |
| 9 | UNS-04 → UNS-14 → UNS-09a → UNS-09b | RW-12 → RW-13a → RW-13b (handshake, PMsg) | RW-20 → RW-21 |
| 10 | RW-01 W (52 files) | RW-14 → RW-15a → RW-15b | RW-16 |
| 11 | RW-08 W (net, blocklist, CG) | RW-09 → RW-10 (web, utils, S, CG; webseed) | RW-24 → RW-25 (CG one at a time) |
| 12 | RW-29 W (FX) | RW-27 → RW-17 → RW-18 → RW-15c (T, S, PM) | RW-22 (after RW-17) |
| 13 | RW-19 W (S ownership, 6 areas) | – | RW-31a (net) |
| 14 | RW-31b → OWNER go/no-go (PD-7) | – | – |
| 15 | RW-31c | RW-31d | RW-31e; then RW-31f alone (CG) |
| 16 | RS-01 W | – | – |
| 17 | RS-02, RS-03, RS-12 | RS-04, RS-05, RS-07 | RS-06, RS-08, RS-09 |
| 18 | RS-10, RS-11 | RS-13, RS-14 | RS-15, RS-16 |
| 19 | RS-17 W | – | – |
| 20 | DC-01 → DC-02 W → DC-03 W → DC-04 → DC-05 | – | – |

RS-01, RS-17, DC-02, DC-03 run alone (they touch every crate); only scripts-only owed items may run beside them.

### 4c. Batch completion (docker-ci right after; one machine-wide, `target/gdc.lock`; NO_CACHE where marked)
| Batch | Complete after | Batch | Complete after |
|---|---|---|---|
| B04, B05, B07, B09 | done at 0629ecfd (B41 docker-ci) | B12 | UNS-01..06, 21..23 |
| B06 | done at fbf06414 (next checkpoint) | B13 | UNS-04, 07, 08 (24, 25 done) |
| B08 | BUG-43b rest | B14 | UNS-09a/b, 10, 11, 12 (13a-c done) |
| B10 | BUG-49 rest, BUG-50b rest | B15 | UNS-14..20, 17a (17b, 26 done); NO_CACHE (last UNS) |
| B11 | BUG-13, 55a, 55b, 55c; NO_CACHE (last BUG batch) | B16..B21 | 4b steps 10..15 (B21 NO_CACHE) |
| | | B22 / B23 / B24 | step 17 / 19 (NO_CACHE) / 20 (DC-05 NO_CACHE) |

## 5. Totals
| Category | Units | Done | Partial | In flight | Open |
|---|---|---|---|---|---|
| HK (incl. UNS-00) | 18 | 15 | 0 | 0 | 3 |
| BUG | 81 | 73 | 4 (43b, 49, 50b, 69) | 2 (13, 55b) | 2 (55a, 55c) |
| UNS | 30 | 11 | 3 (05, 15, 17a) | 1 (12) | 15 |
| RW | 40 | 5 | 0 | 2 (11, 26) | 33 |
| RS / DC | 17 / 5 | 0 | 0 | 0 | 17 / 5 |
| PORT | 2 | 0 | 0 | 0 | 2 |
| All | 193 | 104 | 7 | 5 | 77 |

Latest gate on `port` (A39, D-4590, `ci-logs/ci-A39c.log`): CI PASSED, 1182 passed / 0 failed / 12 ignored summed over all test binaries (libtransmission binary 1057), count-unsafe TOTAL 3363, MISSING 0, devcheck 0. Last docker-ci PASS arm64 + amd64 at 28be2fb8. Unsafe path (PLAN §6): 3926 at start; ≤ 2,500 after the UNS category; ≤ 1,000 after rewrites; target ≤ 950 incl. shim.
