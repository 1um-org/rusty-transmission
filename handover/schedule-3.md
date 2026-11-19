True at `port` 7d005f20 (D-686: C58 landed, BUG category complete; A59, B60, C61 in flight).

# Audit schedule 3: state, owed items, next cells (COORD 62, 2026-11-19)

Replaces schedule.md and schedule-2.md; removed handover files are in commit 3ca2bbef (`git show 3ca2bbef:handover/<file>`).
Sources: `git log port`, DECISIONS to D-686 and COORD blocks to D-6499, `handover/coord-40.md`..`coord-58.md`, `target/sched/inflight-*.txt`, `docs/audit/PLAN-units-*.md`.
Paths drop `crates/libtransmission/src/`. Hot files: S `session.rs`, T `torrent.rs`, PM `peer_mgr.rs`, PMsg `peer_msgs.rs`, R `rpcimpl.rs`, RS `rpc_server.rs`, V `variant*.rs`, FX `tests/test_fixtures.rs`, CG `Cargo.toml/Cargo.lock/vendor`. W = wide (one opus worker, list in `handover/wide-files.md` or written before start). Re-check plan/grep file lists with `cargo check` before publishing an in-flight list.

## 1. Status of every unit (193 = 192 in `docs/audit/PLAN-units-*.md` + BUG-70, D-4530; BUG-71, HK-15..17, PORT-01..02 added by COORD 44, D-5050..D-5080)
Each unit appears once. "@5ac6a593" = done before a3471b84 (its schedule-3, unit docs).

### 1a. Done (138)
| Group | Units | Evidence |
|---|---|---|
| HK (18) | HK-01..14, UNS-00 | @5ac6a593 |
| | HK-15, HK-16, HK-17 | b86e599a D-5302, c5ce75c8 D-5303, e3048fa3 D-5301 |
| BUG (81, all) | 01-10, 11a, 11b, 11c, 12, 14, 15a, 15b, 16a-c, 17, 19-21, 23-30, 31-38, 39-42, 43a, 43c, 43d, 44-47, 50a, 50c, 51a, 51b, 52-54, 56-68, 70 | @5ac6a593 (11c fbf06414, D-670; 70 D-667) |
| | 71; 13; 55b; 43b; 55a | 3f054c90 D-5050; 8006e139 D-670; 3539e074 D-670; f3d76779 D-5220; 9dbda94b D-5200 |
| | 49; 50b; 55c; 69 | 915959f0, 3839a956, 230c5ba7, b8ad2f1b (D-6410, D-6450, D-686); f825bcff D-679; 01242024 D-679; 7e5b3b34 D-674, D-5590 |
| UNS (22) | 13a, 13b, 13c, 17b, 20 (rest in RS-16), 21, 22, 23, 24, 25, 26 | @5ac6a593 |
| | 12; 04; 05 | cfdf5f25 D-4710; b96f08d0, 2ac39f48 D-5307, D-677; a8cc0ba9, b267e264 D-5308 |
| | 01; 02; 06; 09a; 10; 11; 14; 16 | 82379136 D-6240; 6039827a D-6010; eba5bb3c D-6000; 3bf6728a D-5800; 6bdb0cf4 D-6321 (D-682); 3be44a6d D-6200; 5ea1cd97, a0a479e6, a381b6f0, dc0aa58c D-6420, D-686; 2e352f10, f9bdbbf2, b8ad2f1b D-6430, D-686 |
| RW (16) | 02, 02b, 23, 28, 30 | @5ac6a593 |
| | 11; 26; 03; 04; 07; 05; 06 | c159d54e D-4720; c8cf803b D-4730; def81c97 D-5110; 2aa6d42c D-5120; a2209a69 D-5130; fd86d710 D-5400; 06beaf6e D-5410 |
| | 08; 16; 21; 27 | d9802852, 7dc5fbf2, caf5c1c4, eb100f43 D-6440, D-6460; f4a52a3b, 89b3fd27 D-6210; c3f097b6 D-6320; 8474b7aa D-6220 |
| PORT (1) | PORT-02 closed without a lane (32-bit not a supported target) | D-672, D-5080 |

Batches complete: B10, B11 (NO_CACHE docker-ci on e40e2016, logs 4eb0bf6c, amd64 lane 1304/0/12, D-6450); B01..B09 earlier.

### 1b. Partial (6), in flight (11), open (38)
| Unit | Status | Open part, where written |
|---|---|---|
| UNS-09b | partial (fefa3176, D-5801, D-681) | rest in §2 |
| UNS-15 | partial (3839a956, 230c5ba7, D-6110) | rest in §2 |
| UNS-17a | partial (b4b9f128, b40287a8, D-6140) | rest in §2; D-670 conflict, re-check |
| UNS-18 | partial (4b9d6945, d757f100, f3e869e0, D-6300, D-685) | rest in §2 |
| UNS-19 | partial (ed53021e, 00b99944, D-5600, D-6040) | rest in §2 |
| PORT-01 | partial (319b84e3, 64a2186e, D-5802) | rest in §2; 32-bit gate waived (D-672) |
| RW-12, UNS-08, UNS-07 rest, RW-13a, RW-14 | in flight A59 (COORD 59, D-684; target/sched/inflight-A.txt) | none landed; UNS-07 partial dbaaa0f2, 02197f94 (D-5710, D-678); A59 branch cc93b3a2 not on port |
| RW-09, RW-10, RW-20 | in flight B60 (COORD 60, D-685; inflight-B.txt) | RW-09 reviewed 2882d9bc; RW-20 partial 423cccfa (D-6310), id-keyed state rest in B60; bug25 test fix in B60 |
| RW-31a, RW-31b, RW-25 | in flight C61 (COORD 61, D-686) | RW-31b stops at the PD-7 go/no-go note (OWNER) |
| UNS-03 | open | whole unit (dep 50b met) |
| RW-01, 13b, 15a, 15b, 15c, 17, 18, 19, 22, 24, 29, 31c, 31d, 31e, 31f | open (15) | whole units; §2 |
| RS-01..17, DC-01..05 | open (22) | whole units; §2 |

## 2. Open and partial units: unmet deps, files, width, size
Only unmet deps are listed. "A59", "B60", "C61" = waits for that in-flight cell.

| Unit | Unmet deps | Files (hot) | W | Size |
|---|---|---|---|---|
| UNS-03 | – (list free) | shim/iter.rs, shim/fmt.rs, net, web_utils, webseed, announcer_http, R, PM, show.rs, remote.rs, utils.rs | W | M |
| UNS-09b rest | RW-12, RW-13a, RW-13b, RW-14, RW-15 | PMsg, peer_io.rs, variant.rs, PM, T | | M |
| UNS-15 rest | – | log.rs (tzset); platform `*ToBuf` → DC | | S |
| UNS-17a rest | re-check D-670 vs RW-21's announcer_udp.rs rewrite (D-6320); else RS | announcer_udp.rs | | S |
| UNS-18 rest | RW-17, RW-22 | R, S (macro sites) | | M |
| UNS-19 rest | RW-24, RW-25 (C61) | remote.rs, daemon.rs | | M |
| PORT-01 rest | RW-09 (B60), RW-24 (curl); UNS-03 (shim/fmt.rs) | web.rs, remote.rs, shim/fmt.rs | | S |
| RW-01 | after the UNS units: UNS-03, A59's UNS-07/08, UNS-18/19 rests | tr_strbuf.rs + 51 files (S, T, R, RS, FX) | W | M |
| RW-13b | RW-13a (A59) | PMsg | | L |
| RW-15a | – | PM, T | | L |
| RW-15b | RW-15a, RW-13b | PM, T | | L |
| RW-15c | RW-15b, RW-17 | PM, T | | L |
| RW-17 | UNS-18 rest; takes +284 and SESSION-B13 (S setters, initImpl form, `timer_maker`) | S | | L |
| RW-18 | RW-17 | S | | M |
| RW-19 | RW-18, RW-09 (B60); takes RW-27 and BUG-11c rests | S (+6 areas) | W | L |
| RW-22 | RW-17, UNS-18 rest | R | | L |
| RW-24 | RW-09 (B60); UNS-19 rest for daemon | remote.rs (CG, PORT-01 curl lines) | | L |
| RW-29 | – (UNS-16 met) | FX | W | M |
| RW-31c..f | RW-31b (C61), OWNER go/no-go (PD-7, D-686); 31e: RW-25; 31f: 31c-e | c: watchdir_inotify, S, peer_io; d: RS; e: daemon; f: session_thread, shim/conc, tr-libevent-sys (CG) | | L, L, M, L |
| RS-01 | category-3 gate (not evaluable from the record) | every crate root + gen_mods.py | W | M |
| RS-02..16 | own RW units (RS-12 ← RW-31f; RS-16 ← UNS-20 rest, lib_dht.rs) | one area each | | M (07, 09: S) |
| RS-17 | RS-02..16 | all tests | W | M |
| DC-01→02→03→04→05 | all RS | removal log; crates; transmission.rs public API; sys crates (CG); final | 02, 03: W | M, M, M, S, M |

## 3. Owed items (all open; each needs a run, a unit or a home before "done", D-650)
Sources marked `@3ca2bbef` are files removed in that commit.

| Kind | Item | Source |
|---|---|---|
| evidence | BUG-09: per-phase request-timeout counter in PMsg + collect in `scripts/u11.sh` | D-4140, D-661 |
| evidence | shellcheck not installed (scripts checked with `bash -n` only); HK-13 log rotation tested offline only | D-2104/2105, coord-15.md@3ca2bbef |
| evidence | u11 uTP stall tail: 9 of 57 runs over 100 s after the fix; not explained | phase-6.md item 8@3ca2bbef |
| evidence | Miri-only evidence: BUG-38 compaction UB, BUG-43a timer, BUG-43b SB defect, BUG-39 DISKIO-B18; BUG-43a/b GM blocked by FFI | D-2304, D-2501, D-2502, D-1651 |
| evidence | No GR: BUG-02 i8 clamp (>127 peers), BUG-14 B19, BUG-20 A05-B9, BUG-21 A05-B6/B8, BUG-27 LTEP metadata_size peer test, BUG-28 verify queue, BUG-41 getSiteName, BUG-43c B7 log, BUG-04 PW-B6 helper-level only, BUG-65 no failing-before; DHT-UDP-B7 read-error log untested | D-1703, D-2101, D-1206, D-1204, D-1210, D-2901, D-1212, D-2201, coord-19.md@3ca2bbef |
| evidence | Miri: tb17Bug11aQueueMediatorIsPassedPerCall fails only under Miri; port_forwarding timer closure (~141-300) has no test; M-02, F-08 stop at FFI; peer_mgr_wishlist_test times out (→ RW-14, A59) | D-5011, D-677 |
| evidence | 57 unclassified GL rows (difftest-lib pct, range, clients, dht; from BUG-45, BUG-43c; C58 580/574/6): a classifier pass could label them | coord-51, D-6450, D-6460 |
| evidence | RW-08 review lows: tr_dht.rs:637 glibc in6_addr field names (Linux-only crate); net_test 127/128-byte rows all expect "-" | coord-58, D-6460 |
| evidence | GP baseline stale: ci-logs/difftest-parsers-p6-VR.log; refresh from ci-logs/difftest-parsers-A56-base.log (820a8f13) or difftest-parsers-C55base.log | coord-56, coord-55 |
| evidence | bug25 flake: announcer_udp bug25 test fails under filter `announcer_udp` (tests/announcer_udp_test.rs:117 moves the global clock); fix with the shared test lock, not a retry; owed to B60 | D-685, coord-57 |
| deferred | BUG-15a rest: SESSION-B13 lock callbacks keep `unlock_raw` → RW-17 | coord-26.md@3ca2bbef, D-6010 |
| deferred | BUG-11c rest: `got_metainfo_` fires under `&mut` in set_metainfo → RW-15/RW-19; wishlist-mediator `*mut tr_torrent` → RW-15. BUG-13: tr_peerMgrAddPex keeps `*mut tr_torrent` → RW-15 | coord-37, coord-40, coord-56, D-6290 |
| deferred | B31 rest: parsed-key interning on iter() (api_compat.rs:1363, RPC convert_keys); `tr_quark` `c_str()` raw `*const c_char` | coord-31, D-5240 |
| deferred | Hand-offs (none named unless stated): UNS-04 rest (`SharedPtr<dyn tr_peerMsgs>`, peerIo flush) → RW-14/15, RW-12/13a (D-5307, D-5800); UNS-09b rest (peer_io `*mut tr_peerIo` fns, peer_msgs back-pointers, new_cyclic, variant AddDict, tr_peerMgrAddPex/GetNextRequests) → RW-12, 13a/b, 14, 15 (D-5801, D-681); UNS-11 rest (torrent_magnet 5 unsafe, test run_in_session_thread sites) (D-6200, coord-56); RW-16 rest (`load(&mut tr_torrent)` not adopted; resume.rs tr_peerMgrAddPex, resumeDir → RW-15/17; no golden test for legacy time_checked) (D-6210, coord-56) | as listed |
| deferred | Hand-offs: UNS-18 rest (~44 macro-hidden sites; rpcNotify, getTorrents, idle Box, fetch, `*const [u8]`) → RW-22, RW-17 (D-6300, D-685); RW-20 rest (B60: id-keyed state, deferred dispatch, transport seam, raw receivers, `*mut tr_torrent` add/reset/remove) and R:1609 `tr_announcerNextManualAnnounce` (D-6310, D-685, coord-33); RW-27 rests (raw `this` in stop_if_seed_limit_reached, start_in_session_thread, stop_now, rename_path_in_session_thread) → RW-19/RW-20 (coord-56); raw `unique_lock`: announcer.rs → RW-20, peer_io.rs → RW-12/13, rpc_server.rs and webseed.rs → RW-10 and RS (coord-54, D-682) | as listed |
| deferred | UNS-14 rest: `tr_url_parsed_t<'a>` (announcer.rs, announce_list.rs, web_utils), `unsafe fn tr_urlPercentEncode*`, blocklist_test raw `session_` (23 unsafe; `SessionTest::session()` exists). UNS-16 rest: shim stdout on C stdio (needs a D-045 ruling), test_fixtures depthFirstWalk/rimraf/blockingFileWrite, SHIM-B16, tr_getopt.rs:104, sync() | coord-58, D-6420, D-6430 |
| deferred | BUG-49 test-only wrappers wait for DC (D-683 ruling 1): tr_rand_buffer (test callers), tr_sha1::add, raw tr_logAddMessage, set_raw, set__3, tr_sha256::add, tr_rand_buffer_std, raw crc32c and crypto rand, tr_logGetQueue/FreeQueue | D-683, D-6410, coord-55 |
| deferred | Old worktree `target/wt/B31` still registered (branch B31 is an ancestor of port); remove in the final clean-up | D-685, coord-57 |
| deferred | session_ref/session_mut (rpcimpl.rs): safe fns with unbounded lifetimes, accepted; Miri candidates tr_udp.rs:283, announcer.rs:624 | coord-57 |
| deferred | UNS-05 non-pointer payloads S:4411, :6634, T:7655 need `+ Send` on callback/Timer types; S +7 raw-receiver `unsafe fn` (BUG-16b) → RS units | D-3600, D-5308 |
| deferred | UNS-20 rest: 3 dup2 and 12 trait-forced `unsafe fn` in lib_dht.rs → RS-16 | D-654 |
| deferred | RW-17 takes: initImpl owned-settings + channel form (or records why not), Mediator `timer_maker`, the +284 unsafe of BUG-55a/55c | D-667, D-674 |
| deferred | Thin wrappers after C49 and A47 land: RW-05/06 old variant forms (`docs/audit/batches/B48/RW05-fixer-note.md`, `RW06-fixer-note.md`); UNS-12 `*const c_char` Val impls and `operator_ne__3` (R, T:5235, rpc_test); cache.rs `torrent_of` and Result-API callers (RW-11) | D-675, coord-41, coord-48 |
| deferred | RW-07: `Handler__Context` rename, announcer_http bool callbacks; line-check rejects `//@ rewritten-from:` (scripts/ci-inner.sh); miri.sh `MIRI_TREE=0` still selects Tree Borrows | D-5130, coord-45 |
| deferred | BUG-50c SHIM-B16 unsafe (UNS-16 rest row); BUG-17 `c_str` removal → DC; ip_cache `update_addr` wrapper no caller → DC; S `alt_speed_mediator_` unused → DC; dead x509 and platform `*ToBuf` → DC | D-1622, A19/BUG-17.md, coord-17, coord-36 |
| deferred | BUG-06 PW-B9 test socket pairs stay raw fds; BUG-53 libpsl link-test path (check after UNS-24); `zeroTorrentInit` 1 byte per syscall → RS-17 candidate | D-1801, B02, coord-15.md@3ca2bbef |
| deferred | `docs/upstream-watch/worklist-4.1.x.md` stale (18 lines) | `handover/upstream-watch.md` |
| exceptions | PD-8 growth: BUG-55a/55c 3220 → 3504 (RW-17 takes back, D-674); C40 PM +26, S +5, resume +1 (D-4630); BUG-15b +27; BUG-24 B8 +79 (RW-20/21, D-3910/3930); S +7 and +22 test (D-3600); sys_net.rs +10 moved (D-4240); RW-08 sys_net.rs 10 → 26 with no PD-8 line (D-6460; RW-31a takes the socket FFI). Test-only unsafe growth accepted: D-1213, D-1711, D-1712, D-1906, D-2101, D-2509, D-3006, D-4721 | as listed |
| exceptions | DEV accepted: serializer.021 (D-675; stays after the GL transports fix, D-678), announcer_udp.602/UB-announcer_udp-002 (D-5220), .603 (D-5307); GRPC assert-seed-idle-mode stop code (D-5190); GL/GPe BUG-45 client diffs (D-1602); BUG-43c GL dht 31 diffs (D-2400); ut_udp slow-announce:35 (BUG-25); DEV rpcimpl.506, natpmp.010/011; UNS-13a rustix not adopted (D-3000); RUSTSEC-2024-0436 ignored until 2027-02-17; BUG-60 comparers not merged (D-1414); compile-failure "before" runs (D-1601, D-1801) | as listed |
| gates | Last docker-ci PASS e40e2016 NO_CACHE, arm64 + amd64 (D-6450). Owed: checkpoint docker-ci per D-649 and `scripts/amd64-tests.sh` after each (D-677). TB17 pre-C18 head gates not re-run (D-2309) | D-649, D-677, D-6450 |
| gates | A59 not landed: branch tip cc93b3a2 is not on port; its G0 ci-logs/ci-A59.log (rc 0, 1339/0/12, unsafe 2435) is not a port gate | D-684, target/sched/a59-gates.md |
| tell user | Permission-denied, not worked around: `docs/audit/files/tools/rpcdiff/report.py.md` not written (D-622); stale lock removal `target/heavyA1.lock`, `heavyB.lock`, `heavyB1.lock` (D-628, D-631, D-661, D-664; heavyA1, heavyB1 removed D-668; heavyB.lock left); rsync into a worktree `upstream/` (coord-22); `target/wt/A11-BUG-29-before` not fully deletable, root-owned (coord-11); A29 `merge --ff-only` (D-656; OWNER merged on the user's "Merge.", D-657). A gate worker deleted 76 identical untracked ci-logs copies outside its brief (D-656) | as listed |
| tell user | Permission-denied, not worked around: a gate worker's `nohup ... &` launch (gates ran in the foreground, D-673, coord-45); a worker's edit of inflight-C.txt, twice (D-674, coord-46). Denied `nohup` again in COORD 51 (B51 GL worker, not retried; coord-51); a refused shell `for` loop in COORD 51 (coord-51) | D-673, D-674, coord-51 |
| tell user | Workers acting outside their brief, no lasting harm: a paperwork worker deleted a build dir and released heavy slots (D-673); B50 gate worker ran `docker rm -f` on C49's rpc-diff containers (D-676); C49 paperwork worker deleted target/c49root/crates (D-679); C55 fixer deleted test-only wrappers, restored after review (coord-55); two A44 workers ran short docker runs without a heavy slot (coord-44) | D-673, D-676, D-679, coord-44, coord-55 |
| tell user | Eight commits after the co-author rule carry `Co-Authored-By`: 98eaef7d, 7076b26b, 9296a3f5, f7db88d5, 83945db1, 816a3a51, 061d0e6c, 5bc3581b; not rewritten without the user (D-681) | D-681 |
| tell user | Runs left to the user: real-torrent acceptance, 72 h soak (owner-handover), RW-30 default-path run (D-661). `target/soak-long` and `soak-*` images measured, not deleted (D-665); target/soak 3.2 GiB and 9 Docker volumes of other projects left for the user (D-668) | D-661, D-665, D-668 |
| tell user | Unsafe count: about 44 unsafe sites moved into macros (UNS-18) are not counted as removed; final report gives the grep count and the macro-hidden count side by side (D-685). DNS stays on `getaddrinfo` (std cannot give the C++ failure text, D-682, D-6321) | D-682, D-685, D-6321 |
| tell user | Native x86_64 CI runner needs hardware (not an agent task); the two Subprocess SpawnAsync* tests that `scripts/amd64-tests.sh` skips under qemu need a native x86_64 run (`NOSKIP=1`) | D-5070, D-5301, D-677 |
| tell user | Rulings: 32-bit is not a supported target, PORT-02 closed, PORT-01 kept as hygiene (D-672); D-1663 stays: unsigned bytes in the 3 client formatters on every target, a recorded deviation from x86_64's signed `char` (D-671) | D-671, D-672 |

## 4. Next cells
Rule: a cell starts when its deps are on `port` and its files are disjoint from every in-flight list ("after X hands F": X commits its hunk first, D-643; same-file overlap only by OWNER ruling, D-647). Fillers from a later category need deps met and free files (D-619).
Order rules: BUG category done, no B10 rule left. RW-01 (wide) after the UNS units; RW-17 takes +284 unsafe back (BUG-55a/55c, D-674). Checkpoint docker-ci (D-649) is due when a track is idle and three cells have landed since e40e2016.

### 4a. In flight and next
| Step | Track A | Track B | Track C |
|---|---|---|---|
| now | A59 (COORD 59): RW-12, UNS-08 + UNS-07 rest → RW-13a, RW-14 | B60 (COORD 60): RW-09 → RW-10; RW-20 rest + bug25 test fix | C61 (COORD 61): RW-31a → RW-31b (to the PD-7 go/no-go note), RW-25 |
| next | RW-13b → RW-15a → RW-15b (peer track, after A59) | RW-17 when session.rs is free (A59 holds it) → RW-18 | RW-24 after RW-09; RW-31c..f only after the OWNER's go/no-go (D-686) |
| then | RW-29 W, UNS-03 W, RW-01 W when their file lists are free (one wide unit at a time) | RW-19 W → RW-22 → RW-15c | RW-31c / 31d / 31e, then RW-31f alone (CG) |

### 4b. RS, DC (coarse; hot files force most serialization; re-check per cell)
| Step | Track A | Track B | Track C |
|---|---|---|---|
| 1 | RS-01 W | – | – |
| 2 | RS-02, RS-03, RS-12 | RS-04, RS-05, RS-07 | RS-06, RS-08, RS-09 |
| 3 | RS-10, RS-11 | RS-13, RS-14 | RS-15, RS-16 |
| 4 | RS-17 W | – | – |
| 5 | DC-01 → DC-02 W → DC-03 W → DC-04 → DC-05 | – | – |

RS-01, RS-17, DC-02, DC-03 run alone (every crate); only scripts-only owed items beside them.

### 4c. Batch completion (docker-ci right after, then `scripts/amd64-tests.sh`; one machine-wide, `target/gdc.lock`; NO_CACHE where marked)
| Batch | Complete after | Batch | Complete after |
|---|---|---|---|
| B01..B11 | done (§1a; B10 and B11 with the NO_CACHE run at e40e2016, D-6450) | B13 | UNS-07, 08: A59 |
| B12 | UNS-03 left | B14 | UNS-09b rest |
| B15 | UNS-15, 17a, 18, 19 rests; NO_CACHE (last UNS) | B16..B21 | §4a RW steps (B21 NO_CACHE) |
| B22 / B23 / B24 | 4b steps 2–3 / 4 (NO_CACHE) / 5 (DC-05 NO_CACHE) | | |

## 5. Totals
| Category | Units | Done | Partial | In flight | Open |
|---|---|---|---|---|---|
| HK (incl. UNS-00) | 18 | 18 | 0 | 0 | 0 |
| BUG | 81 | 81 | 0 | 0 | 0 |
| UNS | 30 | 22 | 5 (09b, 15, 17a, 18, 19) | 2 (07, 08) | 1 (03) |
| RW | 40 | 16 | 0 | 9 | 15 |
| RS / DC | 17 / 5 | 0 | 0 | 0 | 17 / 5 |
| PORT | 2 | 1 (02) | 1 (01) | 0 | 0 |
| All | 193 | 138 | 6 | 11 | 38 |

Latest gate on `port` (RW-08, D-6460, `ci-logs/ci-C58-RW08r.log` on 47273307): G0 CI PASSED, 1327 passed / 0 failed / 12 ignored summed over all 66 test binaries, count-unsafe TOTAL 2577, MISSING 0, devcheck 0. Unsafe at the BUG category end 2925 (`ci-logs/count-unsafe-C58-e40e2016.log`, D-6450). Last docker-ci PASS (NO_CACHE) arm64 + amd64 at e40e2016 (`ci-logs/docker-ci-C58-e40e2016.log`, logs 4eb0bf6c). Last amd64 lane `scripts/amd64-tests.sh` at e40e2016 (`ci-logs/amd64-tests-C58-e40e2016.log`): 1304/0/12, 66 binaries, 2 spawn tests skipped under qemu. Unsafe path (PLAN §6): 3926 at start; ≤ 2,500 after the UNS category; ≤ 1,000 after rewrites; target ≤ 950 incl. shim.
