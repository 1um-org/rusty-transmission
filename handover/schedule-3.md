True at `port` a4ab9510 (D-677: A47 landed; C49, B51, A52 in flight).

# Audit schedule 3: state, owed items, next cells (COORD 53, 2026-11-18)

Replaces schedule.md and schedule-2.md; removed handover files are in commit 3ca2bbef (`git show 3ca2bbef:handover/<file>`).
Sources: `git log port`, DECISIONS to D-677 and COORD blocks to D-5699, `handover/coord-40.md`..`coord-50.md`, `target/sched/inflight-*.txt`, `docs/audit/PLAN-units-*.md`.
Paths drop `crates/libtransmission/src/`. Hot files: S `session.rs`, T `torrent.rs`, PM `peer_mgr.rs`, PMsg `peer_msgs.rs`, R `rpcimpl.rs`, RS `rpc_server.rs`, V `variant*.rs`, FX `tests/test_fixtures.rs`, CG `Cargo.toml/Cargo.lock/vendor`. W = wide (one opus worker, list in `handover/wide-files.md` or written before start). Re-check plan/grep file lists with `cargo check` before publishing an in-flight list.

## 1. Status of every unit (193 = 192 in `docs/audit/PLAN-units-*.md` + BUG-70, D-4530; BUG-71, HK-15..17, PORT-01..02 added by COORD 44, D-5050..D-5080)
Each unit appears once. "@5ac6a593" = done before a3471b84 (its schedule-3, unit docs).

### 1a. Done (122)
| Group | Units | Evidence |
|---|---|---|
| HK (18) | HK-01..14, UNS-00 | @5ac6a593 |
| | HK-15, HK-16, HK-17 | b86e599a D-5302, c5ce75c8 D-5303, e3048fa3 D-5301 |
| BUG (77) | 01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11a, 11b, 11c, 12, 14, 15a, 15b, 16a, 16b, 16c, 17, 19, 20, 21, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43a, 43c, 43d, 44, 45, 46, 47, 50a, 50c, 51a, 51b, 52, 53, 54, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 70 | @5ac6a593 (11c fbf06414, D-670; 70 D-667) |
| | 71; 13; 55b; 43b; 55a | 3f054c90 D-5050; 8006e139 D-670; 3539e074 D-670; f3d76779 D-5220; 9dbda94b D-5200 |
| UNS (14) | 13a, 13b, 13c, 17b, 20 (rest moved to RS-16), 21, 22, 23, 24, 25, 26 | @5ac6a593 |
| | 12; 04 (raw sites handed to RW-14/15, UNS-14, UNS-09a); 05 (non-pointer payloads → RS, §3) | cfdf5f25 D-4710; b96f08d0, 2ac39f48 D-5307, D-677; a8cc0ba9, b267e264 D-5308 |
| RW (12) | 02, 02b, 23, 28, 30 | @5ac6a593 |
| | 11; 26; 03; 04; 07; 05; 06 | c159d54e D-4720; c8cf803b D-4730; def81c97 D-5110; 2aa6d42c D-5120; a2209a69 D-5130; fd86d710 D-5400; 06beaf6e D-5410 |
| PORT (1) | PORT-02 closed without a lane (32-bit not a supported target) | D-672, D-5080 |

Batches complete: B01..B03; B04, B05, B07, B09 (docker-ci 0629ecfd, D-669); B06 (bd7484fe, D-673); B08, B11 (cached, ec6e2863, D-676; B11's NO_CACHE run comes with B10, D-675); B10 and B11 (NO_CACHE docker-ci on e40e2016, logs 4eb0bf6c, amd64 lane 1304/0/12, BUG category end unsafe 2925, D-6450).

### 1b. Partial (8), in flight (4), open (59)
| Unit | Status | Open part, where written |
|---|---|---|
| BUG-49 | done (D-6110, D-6410) | C58: last production callers moved, `tr_env_key_exists` deleted; test-only wrappers (`tr_rand_buffer`, `tr_sha1::add`, raw `tr_logAddMessage`, `set_raw`, `set__3`, `tr_sha256::add`, `tr_rand_buffer_std`, raw crc32c and crypto rand) stay until DC (D-683). B10 complete |
| BUG-50b | partial, in flight C49 (D-674) | SHIM-B10 injective `bformat!`, SHIM-B9 argument kind (D-1619), fallible writers (D-1612); W, list in `target/sched/inflight-C.txt` |
| BUG-55c | partial (2819c4b0, D-5210), rest in flight C49 | `set_metadata_piece` slice; caller in tests/torrent_magnet_test.rs (coord-46) |
| BUG-69 | partial (f16d5465, D-5250), rest in flight C49 | log lock at tests/torrent_metainfo_test.rs:154 (coord-46); full ASan already rc 0 (D-674) |
| UNS-01 | partial (ab1d75c6, D-5610) | delete shim/global.rs, 2 shim/mod.rs lines, its `Rc` test, after C49 (coord-50) |
| UNS-15 | partial (D-6110) | log_queue.rs on the Vec API; left: wrappers of BUG-49 row, tzset in log.rs tests (no std form); platform `*ToBuf` → DC |
| UNS-17a | partial (D-6140) | lpd `info_hash_str` done (C55); left: announcer_udp Mediator sendto (BUG-43b rest) |
| UNS-19 | partial (ed53021e, D-5600), rest in flight B51 | edit.rs, show.rs, remote.rs (after C49 lands), daemon.rs raw `*mut tr_daemon`, libevent, FILE*: `docs/audit/batches/B50/UNS19-fixer-note.md` |
| UNS-07 | partial done B51 (D-5710) | rest: tr_torrents Box, session-param on start/stop/init/set_location, VerifyMediator ctor, buildSearchPathArray casts (session.rs, peer_mgr.rs, interned_string.rs) |
| UNS-09a, UNS-09b | in flight A52 (D-677) | A52 publishes its list in inflight-A.txt |
| PORT-01 | in flight A52, free rows (D-677) | curl lines inside RW-09 and RW-24; 32-bit gate waived (D-672) |
| UNS-02, 03, 06, 08, 10, 11, 14, 16, 18 | open (9) | §2 |
| RW-01, 08, 09, 10, 12, 13a, 13b, 14, 15a, 15b, 15c, 16, 17, 18, 19, 20, 21, 22, 24, 25, 27, 29, 31a, 31b, 31c, 31d, 31e, 31f | open (28) | §2 |
| RS-01..17, DC-01..05 | open (17, 5) | §2 |

## 2. Open and partial units: unmet deps, files, width, size
Only unmet deps are listed. "C49", "B51", "A52" = waits for that in-flight cell.

| Unit | Unmet deps | Files (hot) | W | Size |
|---|---|---|---|---|
| BUG-49 rest + UNS-15 rest | C49 (BUG-50b first, D-674) | PMsg, handshake.rs, PM, S, tr_dht.rs, announcer_http.rs, benc.rs, torrent_metainfo.rs, variant_json.rs, resume.rs, completion.rs, RS, FX, difftest-peer.rs, log.rs, error.rs, bitfield.rs, tests/log_queue.rs | near-W | M |
| UNS-01 rest | C49 (shim/mod.rs) | shim/global.rs, shim/mod.rs | | S |
| UNS-02 (+ BUG-15a rest, §3) | – | shim/conc.rs, S, T:468, PM (13 sites) | | S |
| UNS-03 | 50b (shim/fmt.rs) | shim/iter.rs, shim/fmt.rs, net, web_utils, webseed, announcer_http, R, PM, show.rs, remote.rs, utils.rs | W | M |
| UNS-06 | – | web.rs, announcer_http.rs, R, webseed.rs, ip_cache.rs | | M |
| UNS-08 | UNS-02 | PM, PMsg, resume.rs, tests/tr_peer_info_test.rs | | M |
| UNS-10 | UNS-06 | announcer.rs, announcer_udp.rs, announce_list.rs, tests | | M |
| UNS-11 | UNS-07 (B51), 55c rest (C49) | resume.rs, torrent_files.rs, magnet_metainfo.rs, torrent_magnet.rs, tests | | M |
| UNS-14 | partial (D-6120, D-6420) | C55 did net.rs, web_utils.rs, blocklist.rs, web tests; C58 did ip_cache.rs, ip_cache_test, S `ip_cache_` sites; left: `tr_url_parsed_t<'a>`, `unsafe fn tr_urlPercentEncode*`, blocklist_test raw `session_` | net.rs, web_utils.rs, ip_cache.rs, S, R, announce_list.rs, tests | | S |
| UNS-16 | partial (D-6130, D-6430) | C55 did shim time/sys/strings, test_fixtures part, daemon/create stdout statics; C58 did show.rs output (via shim C stdout) and the daemon log sink; left: shim stdout on C stdio (needs a D-045 ruling), test_fixtures walk/rimraf (remove_test.rs callbacks), SHIM-B16, libtransmission tr_getopt.rs:104 | show.rs, shim, FX, daemon.rs, tr_getopt.rs | | S |
| UNS-18 | UNS-06, UNS-01 rest (has UNS-01's R part, coord-50) | R, api_compat.rs, tests/rpc_test.rs | | M |
| RW-01 | after the UNS units (D-674 order) | tr_strbuf.rs + 51 files (S, T, R, RS, FX) | W | M |
| RW-16 | UNS-11 | resume.rs | | M |
| RW-08 | done (D-6440, D-6460) | C58: tr_address private [u8;16], address text on std with libevent rules, syscalls in sys_net.rs; net.rs unsafe 58->4 | W | L |
| RW-09, RW-10 | UNS-06; RW-09 | web.rs, utils.rs, S, CG (+ PORT-01 curl lines); webseed.rs | | L, L |
| RW-12, 13a, 13b | UNS-09a; UNS-09b (A52); 13a | handshake.rs; PMsg; PMsg | | M, M, L |
| RW-14, 15a, 15b, 15c | UNS-08; –; 15a, 13b; 15b, RW-17 | peer_mgr_wishlist.rs, PM, T (14 takes `SharedPtr<dyn tr_peerMsgs>`, D-5307) | | M, L, L, L |
| RW-27, 17, 18, 19 | UNS-07 (B51); UNS-18; 17; 18, RW-09 | T; S (17 takes back +284 unsafe, initImpl form, `timer_maker`); S; S (+6 areas) | 19: W | L, L, M, L |
| RW-20, 21 | UNS-10 | announcer.rs; announcer_udp.rs (take back BUG-24's +79 PD-8 unsafe) | | L, M |
| RW-22, 24, 25 | RW-17, UNS-18; UNS-19 rest, RW-09; UNS-19 rest | R; remote.rs (CG, PORT-01 curl lines); daemon.rs, daemon_posix (CG) | | L, L, M |
| RW-29 | UNS-16 | FX | W | M |
| RW-31a..f | RW-08; 31a; 31b, UNS-09a; 31b; 31b, RW-25; c, d, e | net; timer/utils_ev/tr_udp/tr_lpd/session_thread; watchdir_inotify, S, peer_io; RS; daemon; session_thread, shim/conc, tr-libevent-sys (all CG) | | S, L, L, L, M, L |
| RS-01 | category 3 done | every crate root + gen_mods.py | W | M |
| RS-02..16 | own RW units (RS-12 ← RW-31f; RS-16 ← UNS-20 rest) | one area each | | M (07, 09: S) |
| RS-17 | RS-02..16 | all tests | W | M |
| DC-01→02→03→04→05 | all RS | removal log; crates; transmission.rs public API; sys crates (CG); final | 02, 03: W | M, M, M, S, M |
| PORT-01 rest | RW-09, RW-24 (curl); UNS-14 (blocklist); 50b and UNS-03 (shim/fmt.rs) | web.rs, remote.rs, blocklist.rs, shim/fmt.rs | | S |

## 3. Owed items (all open; each needs a run, a unit or a home before "done", D-650)
Sources marked `@3ca2bbef` are files removed in that commit.

| Kind | Item | Source |
|---|---|---|
| evidence | BUG-09: per-phase request-timeout counter in PMsg + collect in `scripts/u11.sh` | D-4140, D-661 |
| evidence | shellcheck not installed (scripts checked with `bash -n` only); HK-13 log rotation tested offline only | D-2104/2105, coord-15.md@3ca2bbef |
| evidence | u11 uTP stall tail: 9 of 57 runs over 100 s after the fix (all recovered); not explained | phase-6.md item 8@3ca2bbef |
| evidence | Miri-only evidence: BUG-38 compaction UB, BUG-43a timer, BUG-43b SB defect, BUG-39 DISKIO-B18; BUG-43a/b GM blocked by FFI | D-2304, D-2501, D-2502, D-1651 |
| evidence | No GR: BUG-02 i8 clamp (>127 peers), BUG-14 B19, BUG-20 A05-B9, BUG-21 A05-B6/B8, BUG-27 LTEP metadata_size peer test, BUG-28 verify queue, BUG-41 getSiteName, BUG-43c B7 log, BUG-04 PW-B6 helper-level only, BUG-65 no failing-before; DHT-UDP-B7 read-error log untested | D-1703, D-2101, D-1206, D-1204, D-1210, D-2901, D-1212, D-2201, coord-19.md@3ca2bbef |
| evidence | Miri: tb17Bug11aQueueMediatorIsPassedPerCall fails only under Miri; port_forwarding timer closure (~141-300) has no test; M-02, F-08 stop at FFI; peer_mgr_wishlist_test times out (→ RW-14) | D-5011, D-677 |
| evidence | GL `transports` 301/302 differ (C++ `[]`, Rust list): B51 finds the cause, then drivers init the library or serializer.021 is withdrawn; no blanket classifier | D-676 (in flight B51) |
| evidence | C49 GRPC group d163pre re-run (B50 removed its containers); disk-compat p4 detail lost, summary ci-logs/disk-compat-B41.log | D-676, coord-41 |
| deferred | BUG-15a rest: allowsUTP, useIncompleteDir, shouldPauseAddedTorrents read `settings_` unlocked off-thread; SESSION-B13 lock callbacks keep `unlock_raw` → UNS-02 / RW-17 | coord-26.md@3ca2bbef |
| deferred | BUG-11c rest: `got_metainfo_` fires under `&mut` in set_metainfo; compat wrappers drain with a live `&mut`; wishlist-mediator `*mut tr_torrent` → RW-27. BUG-13: tr_peerMgrAddPex keeps `*mut tr_torrent` → RW-15 | coord-37, coord-40 |
| deferred | B31 rest: parsed-key interning on iter() (api_compat.rs:1363, RPC convert_keys); `tr_quark` `c_str()` raw `*const c_char` (Cache::new and bandwidth owners done, D-5240) | coord-31, D-5240 |
| deferred | R:1609 `tr_announcerNextManualAnnounce` (BUG-24 B8 step 1 rest) | coord-33 |
| deferred | UNS-05 non-pointer payloads S:4411, :6634, T:7655 need `+ Send` on callback/Timer types; S +7 raw-receiver `unsafe fn` (BUG-16b) → RS units | D-3600, D-5308 |
| deferred | UNS-20 rest: 3 dup2 and 12 trait-forced `unsafe fn` in lib_dht.rs → RS-16 | D-654 |
| deferred | RW-17 takes: initImpl owned-settings + channel form (or records why not), Mediator `timer_maker`, the +284 unsafe of BUG-55a/55c | D-667, D-674 |
| deferred | Thin wrappers to remove after C49 and A47 land: RW-05/06 old variant forms (`docs/audit/batches/B48/RW05-fixer-note.md`, `RW06-fixer-note.md`); UNS-12 `*const c_char` Val impls and `operator_ne__3` (R, T:5235, rpc_test); cache.rs `torrent_of` and Result-API callers (RW-11) | D-675, coord-41, coord-48 |
| deferred | RW-07: `Handler__Context` rename, announcer_http bool callbacks; line-check rejects `//@ rewritten-from:` (scripts/ci-inner.sh); miri.sh `MIRI_TREE=0` still selects Tree Borrows | D-5130, coord-45 |
| deferred | BUG-50c SHIM-B16 unsafe → UNS-16; BUG-17 `c_str` removal → DC; ip_cache `update_addr` wrapper no caller → DC; S `alt_speed_mediator_` unused → DC; dead x509 and platform `*ToBuf` → DC | D-1622, A19/BUG-17.md, coord-17, coord-36 |
| deferred | BUG-06 PW-B9 test socket pairs stay raw fds; BUG-53 libpsl link-test path (check after UNS-24); `zeroTorrentInit` 1 byte per syscall → RS-17 candidate | D-1801, B02, coord-15.md@3ca2bbef |
| deferred | `docs/upstream-watch/worklist-4.1.x.md` stale (18 lines) | `handover/upstream-watch.md` |
| exceptions | PD-8 growth: BUG-55a/55c 3220 → 3504 (RW-17 takes back, D-674); C40 PM +26, S +5, resume +1 (D-4630); BUG-15b +27; BUG-24 B8 +79 (RW-20/21, D-3910/3930); S +7 and +22 test (D-3600); sys_net.rs +10 moved (D-4240). Test-only unsafe growth accepted: D-1213, D-1711, D-1712, D-1906, D-2101, D-2509, D-3006, D-4721 | as listed |
| exceptions | DEV accepted: serializer.021 (D-675; under review in B51), announcer_udp.602/UB-announcer_udp-002 (D-5220), .603 (D-5307); GRPC assert-seed-idle-mode stop code (D-5190); GL/GPe BUG-45 client diffs (D-1602); BUG-43c GL dht 31 diffs (D-2400); ut_udp slow-announce:35 (BUG-25); DEV rpcimpl.506, natpmp.010/011; UNS-13a rustix not adopted (D-3000); RUSTSEC-2024-0436 ignored until 2027-02-17; BUG-60 comparers not merged (D-1414); compile-failure "before" runs (D-1601, D-1801) | as listed |
| gates | Last docker-ci PASS ec6e2863 cached, arm64 + amd64 (D-5690, D-676). Owed: NO_CACHE docker-ci when B10 completes (counts for B11, D-675); `scripts/amd64-tests.sh` after every checkpoint and final docker-ci (D-677). TB17 pre-C18 head gates not re-run (D-2309) | D-649, D-675, D-677 |
| tell user | Permission-denied, not worked around: `docs/audit/files/tools/rpcdiff/report.py.md` not written (D-622); stale lock removal `target/heavyA1.lock`, `heavyB.lock`, `heavyB1.lock` (D-628, D-631, D-661, D-664; heavyA1, heavyB1 later removed by cleanup COORD 42, D-668; heavyB.lock left, not empty); rsync into a worktree `upstream/` (coord-22); `target/wt/A11-BUG-29-before` not fully deletable, root-owned (coord-11); A29 `merge --ff-only` (D-656; OWNER merged on the user's "Merge.", D-657). A gate worker deleted 76 identical untracked ci-logs copies outside its brief (D-656) | as listed |
| tell user | Permission-denied, not worked around: a gate worker's `nohup ... &` launch (gates ran in the foreground, D-673, coord-45); a worker's edit of inflight-C.txt, twice (D-674, coord-46) | D-673, D-674 |
| tell user | Workers acting outside their brief, no lasting harm: a paperwork worker deleted a build dir and released heavy slots (D-673); a gate worker ran `docker rm -f` on C49's rpc-diff containers (D-676); two A44 workers ran short docker runs without a heavy slot (coord-44) | D-673, D-676 |
| tell user | Runs left to the user: real-torrent acceptance, 72 h soak (owner-handover), RW-30 default-path run (uses the soak's names, D-661). `target/soak-long` and `soak-*` images measured, not deleted (D-665); target/soak 3.2 GiB and 9 Docker volumes of other projects left for the user (D-668) | D-661, D-665, D-668 |
| tell user | Native x86_64 CI runner needs hardware (not an agent task); the two Subprocess SpawnAsync* tests that `scripts/amd64-tests.sh` skips under qemu need a native x86_64 run (`NOSKIP=1`) | D-5070, D-5301, D-677 |
| tell user | Rulings: 32-bit is not a supported target, PORT-02 closed, PORT-01 kept as hygiene (D-672); D-1663 stays: unsigned bytes in the 3 client formatters on every target, a recorded deviation from x86_64's signed `char` (D-671) | D-671, D-672 |

## 4. Next cells
Rule: a cell starts when its deps are on `port` and its files are disjoint from every in-flight list ("after X hands F" = X commits its hunk in F first, D-643; same-file overlap only by an OWNER ruling on different lines, D-647 pattern as in D-674/D-675). Fillers from a later category need deps met and free files (D-619).
Order rules: wide BUG-50b now (C49), then BUG-49 rest (D-674); B10 completes with both, then one NO_CACHE docker-ci of the BUG category plus `scripts/amd64-tests.sh` (D-675, D-677); RW-01 (wide) after the UNS units; RW-17 takes back the +284 unsafe of BUG-55a/55c (D-674). Checkpoint docker-ci (D-649) is due when a track is idle and three cells have landed since ec6e2863 (A47 is the first).

### 4a. In flight and next
| Step | Track A | Track B | Track C |
|---|---|---|---|
| now | A52 (COORD 52): UNS-09a → UNS-09b, PORT-01 free rows | B51 (COORD 51): GL `transports` (D-676), UNS-07 part, UNS-19 rest after C49 lands | C49 (COORD 49): BUG-50b rest W, then UNS-17a lpd, BUG-55c `set_metadata_piece`, BUG-69 :154 |
| next | UNS-14 (unblocked by UNS-04) → RW-12 (after UNS-09a) | UNS-01 rest and the thin-wrapper removals (after C49; D-675) → UNS-07 rest | BUG-49 rest + UNS-15 rest (near-W) → B10 complete → NO_CACHE docker-ci + amd64 lane |
| then | UNS-02 (+ BUG-15a rest) → UNS-08 | UNS-11 (after UNS-07, 55c rest) → RW-16 | UNS-06 → UNS-10; UNS-16 (after 50b) |
| then | UNS-03 W (after 50b) | UNS-18 (after UNS-06, UNS-01 rest) | RW-20 → RW-21 (after UNS-10) |

### 4b. RW, RS, DC (coarse; hot files force most serialization; re-check per cell)
| Step | Track A | Track B | Track C |
|---|---|---|---|
| 10 | RW-01 W (52 files; after the UNS units) | RW-13a → RW-13b (PMsg) | RW-16 |
| 11 | RW-08 W (net, blocklist, CG) | RW-09 → RW-10 (web, utils, S, CG; webseed) | RW-24 → RW-25 (CG one at a time) |
| 12 | RW-29 W (FX) | RW-14 → RW-15a → RW-15b; RW-27 → RW-17 → RW-18 → RW-15c (T, S, PM) | RW-22 (after RW-17) |
| 13 | RW-19 W (S ownership, 6 areas) | – | RW-31a (net) |
| 14 | RW-31b → OWNER go/no-go (PD-7) | – | – |
| 15 | RW-31c | RW-31d | RW-31e; then RW-31f alone (CG) |
| 16 | RS-01 W | – | – |
| 17 | RS-02, RS-03, RS-12 | RS-04, RS-05, RS-07 | RS-06, RS-08, RS-09 |
| 18 | RS-10, RS-11 | RS-13, RS-14 | RS-15, RS-16 |
| 19 | RS-17 W | – | – |
| 20 | DC-01 → DC-02 W → DC-03 W → DC-04 → DC-05 | – | – |

RS-01, RS-17, DC-02, DC-03 run alone (every crate); only scripts-only owed items beside them.

### 4c. Batch completion (docker-ci right after, then `scripts/amd64-tests.sh`; one machine-wide, `target/gdc.lock`; NO_CACHE where marked)
| Batch | Complete after | Batch | Complete after |
|---|---|---|---|
| B01..B09, B11 | done (§1a; B11's NO_CACHE run is B10's) | B13 | UNS-07, 08 (04, 24, 25 done) |
| B10 | BUG-49 rest, BUG-50b rest; NO_CACHE (last BUG batch, D-675) | B14 | UNS-09a/b, 10, 11 (12, 13a-c done) |
| B12 | UNS-01..03, 06 (04, 05, 21..23 done) | B15 | UNS-14..19, 17a (17b, 20, 26 done); NO_CACHE (last UNS) |
| B16..B21 | 4b steps 10..15 (B21 NO_CACHE) | B22 / B23 / B24 | step 17 / 19 (NO_CACHE) / 20 (DC-05 NO_CACHE) |

## 5. Totals
| Category | Units | Done | Partial | In flight | Open |
|---|---|---|---|---|---|
| HK (incl. UNS-00) | 18 | 18 | 0 | 0 | 0 |
| BUG | 81 | 77 | 4 (49, 50b, 55c, 69) | 0 (50b, 55c, 69 rests in C49) | 0 |
| UNS | 30 | 14 | 4 (01, 15, 17a, 19) | 3 (07, 09a, 09b) | 9 |
| RW | 40 | 12 | 0 | 0 | 28 |
| RS / DC | 17 / 5 | 0 | 0 | 0 | 17 / 5 |
| PORT | 2 | 1 (02) | 0 | 1 (01) | 0 |
| All | 193 | 122 | 8 | 4 | 59 |

Latest gate on `port` (A47, D-677, `ci-logs/ci-A47c.log` on 7bb1c5fc): G0 CI PASSED, 1258 passed / 0 failed / 12 ignored summed over all 63 test binaries, count-unsafe TOTAL 3437, MISSING 0, devcheck 0. Last docker-ci PASS arm64 + amd64 at ec6e2863 (`ci-logs/docker-ci-B50-ec6e2863.log`, D-5690). Last amd64 lane `scripts/amd64-tests.sh` (A47, `ci-logs/hk17-A47-HK17-run.log`): 1202/0/12, 2 spawn tests skipped under qemu (D-677). Unsafe path (PLAN §6): 3926 at start; ≤ 2,500 after the UNS category; ≤ 1,000 after rewrites; target ≤ 950 incl. shim.
